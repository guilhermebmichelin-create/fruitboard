//! Sealed, read-only source selection. No filesystem operation or renderer path.
use super::MetadataInput;
use crate::{Database, Result, StorageError};
use rusqlite::params;

#[derive(Clone, PartialEq, Eq)]
pub struct MetadataSource {
    input: MetadataInput,
    root: String,
    path: String,
    identity: (u64, u128),
}

impl MetadataSource {
    pub fn input(&self) -> &MetadataInput {
        &self.input
    }
    pub fn root(&self) -> &str {
        &self.root
    }
    pub fn path(&self) -> &str {
        &self.path
    }
    pub fn identity(&self) -> (u64, u128) {
        self.identity
    }
}
impl Database {
    /// Only enabled local NTFS / present matching sources with qualified IDs.
    /// The host must still qualify the actual held objects before any probes.
    pub fn capture_metadata_source(&self, input: &MetadataInput) -> Result<MetadataSource> {
        if self.capture_metadata_input(&input.root_id, input.location_id())? != *input {
            return Err(StorageError::Conflict);
        }
        let (root, relative, volume, file): (String, String, Option<String>, Option<String>) =
            self.connection.prepare_cached("SELECT r.canonical_path,l.relative_path,l.identity_volume_serial,l.identity_file_id
                FROM file_location l JOIN scan_root r ON r.id=l.scan_root_id
                WHERE r.id=?1 AND l.id=?2")?.query_row(params![input.root_id,input.location_id],
                    |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?)))?;
        // Parse Windows components as text even in portable tests. Never allow
        // a stored locator to replace the configured root grant or name an
        // aliased, reserved, malformed, or overlong native path component.
        validate_stored_source_paths(&root, &relative)?;
        let parts: Vec<_> = relative.split(['\\', '/']).collect();
        let (volume, file) = match (volume, file) {
            (Some(v), Some(f)) => (v, f),
            (None, None) => return Err(StorageError::NotFound),
            _ => return Err(StorageError::InvalidSchema),
        };
        let identity = (
            volume
                .parse::<u64>()
                .map_err(|_| StorageError::InvalidSchema)?,
            file.parse::<u128>()
                .map_err(|_| StorageError::InvalidSchema)?,
        );
        if identity.0.to_string() != volume || identity.1.to_string() != file {
            return Err(StorageError::InvalidSchema);
        }
        let path = format!(
            "{}\\{}",
            root.trim_end_matches(['\\', '/']),
            parts.join("\\")
        );
        Ok(MetadataSource {
            input: input.clone(),
            root,
            path,
            identity,
        })
    }

    /// Includes every root/file/location/publication revision, actual stored
    /// locator and qualified identity, plus the current snapshot's origin fence.
    pub fn metadata_source_current(&self, source: &MetadataSource, snapshot: &str) -> Result<bool> {
        let current = match self.capture_metadata_source(&source.input) {
            Ok(current) => current,
            Err(StorageError::NotFound | StorageError::Conflict | StorageError::InvalidSchema) => {
                return Ok(false);
            }
            Err(error) => return Err(error),
        };
        Ok(current == *source
            && self
                .current_metadata_snapshot_id(source.input.project_file_id())?
                .as_deref()
                == Some(snapshot))
    }
}

pub(crate) fn validate_stored_source_paths(root: &str, relative: &str) -> Result<()> {
    if root.is_empty()
        || root.len() > 32_767
        || root.chars().any(char::is_control)
        || !absolute_windows_root(root)
    {
        return Err(StorageError::InvalidSchema);
    }
    if relative.is_empty() || relative.len() > 32_767 {
        return Err(StorageError::InvalidSchema);
    }
    if relative
        .split(['\\', '/'])
        .any(|component| !valid_stored_component(component))
    {
        return Err(StorageError::InvalidSchema);
    }
    let root_len = root.trim_end_matches(['\\', '/']).len();
    if root_len.saturating_add(1).saturating_add(relative.len()) > 32_767 {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

fn absolute_windows_root(root: &str) -> bool {
    let bytes = root.as_bytes();
    if bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
    {
        return valid_root_components(&root[3..]);
    }
    let Some(rest) = root.strip_prefix(r"\\") else {
        return false;
    };
    if rest.starts_with('\\') {
        return false;
    }
    let mut components = rest.trim_end_matches(['\\', '/']).split(['\\', '/']);
    let Some(server) = components.next() else {
        return false;
    };
    let Some(share) = components.next() else {
        return false;
    };
    valid_stored_component(server)
        && valid_stored_component(share)
        && components.all(valid_stored_component)
}

fn valid_root_components(remainder: &str) -> bool {
    let remainder = remainder.trim_end_matches(['\\', '/']);
    remainder.is_empty() || remainder.split(['\\', '/']).all(valid_stored_component)
}

fn valid_stored_component(component: &str) -> bool {
    !component.is_empty()
        && component != "."
        && component != ".."
        && !component.ends_with('.')
        && !component.ends_with(' ')
        && !component.chars().any(|character| {
            character.is_control() || matches!(character, ':' | '<' | '>' | '"' | '|' | '?' | '*')
        })
        && component.encode_utf16().count() <= 255
        && !reserved_device_name(component)
}

fn reserved_device_name(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metadata::tests::{capabilities, reply, setup};
    use crate::{MIGRATIONS, tests::TestDirectory};
    #[test]
    fn source_is_sealed_by_revisions_qualified_identity_locator_and_current_snapshot() {
        for mutation in [
            "UPDATE scan_root SET configuration_revision=configuration_revision+1",
            "UPDATE project_file SET metadata_revision=metadata_revision+1",
            "UPDATE project_file SET metadata_publication_revision=metadata_publication_revision+1",
            "UPDATE file_location SET metadata_revision=metadata_revision+1",
            "UPDATE file_location SET identity_file_id='9'",
            "UPDATE file_location SET relative_path='other.flp'",
            "UPDATE scan_root SET canonical_path='C:\\Synthetic\\Other'",
            "UPDATE project_file SET current_metadata_snapshot_id=NULL",
            "UPDATE scan_root SET enabled=0",
            "UPDATE file_location SET presence='missing'",
        ] {
            let dir = TestDirectory::new();
            let (mut db, input) = setup(&dir, MIGRATIONS.len());
            db.connection
                .execute(
                    "UPDATE file_location SET identity_volume_serial='7',identity_file_id='3'",
                    [],
                )
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            let saved = db
                .publish_metadata_snapshot(&input, &capabilities(), reply(), 100)
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            let source = db.capture_metadata_source(&input).unwrap();
            assert_eq!(source.identity(), (7, 3));
            assert_eq!(source.path(), "C:\\Synthetic\\Projects\\fixture.flp");
            assert!(db.metadata_source_current(&source, &saved.id).unwrap());
            db.connection.execute(mutation, []).unwrap();
            assert!(
                !db.metadata_source_current(&source, &saved.id).unwrap(),
                "{mutation}"
            );
        }
    }
    #[test]
    fn unqualified_or_escaping_stored_locators_never_become_native_input() {
        for relative in [
            "../private.flp",
            "..\\private.flp",
            "C:\\private.flp",
            "\\private.flp",
            "folder//private.flp",
            "folder\\.\\private.flp",
        ] {
            let dir = TestDirectory::new();
            let (db, input) = setup(&dir, MIGRATIONS.len());
            db.connection.execute("UPDATE file_location SET identity_volume_serial='7',identity_file_id='3',relative_path=?1",[relative]).unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            assert!(db.capture_metadata_source(&input).is_err(), "{relative}");
        }
        let dir = TestDirectory::new();
        let (db, input) = setup(&dir, MIGRATIONS.len());
        assert!(matches!(
            db.capture_metadata_source(&input),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn aliased_reserved_control_invalid_and_overlong_locators_never_become_native_input() {
        let long_ascii = format!("{}.flp", "a".repeat(252));
        let long_unicode = format!("{}.flp", "é".repeat(252));
        let cases = [
            "song.flp.",
            "song.flp ",
            "folder \\song.flp",
            ".. \\private.flp",
            "NUL",
            "con.flp",
            "com1.flp",
            "LPT9",
            "sub/LPT¹.flp",
            "CONIN$.flp",
            "line\nbreak.flp",
            "tab\tname.flp",
            "del\u{7f}.flp",
            "bad?.flp",
            "bad*.flp",
            "bad|name.flp",
            "bad<name>.flp",
            "bad\"name.flp",
            long_ascii.as_str(),
            long_unicode.as_str(),
        ];
        for relative in cases {
            let dir = TestDirectory::new();
            let (db, input) = setup(&dir, MIGRATIONS.len());
            db.connection
                .execute(
                    "UPDATE file_location SET identity_volume_serial='7',identity_file_id='3',relative_path=?1",
                    [relative],
                )
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            assert!(
                matches!(
                    db.capture_metadata_source(&input),
                    Err(StorageError::InvalidSchema)
                ),
                "{relative:?}"
            );
        }
    }

    #[test]
    fn malformed_stored_roots_never_become_native_input() {
        for (root, relative) in [
            (" ", "fixture.flp"),
            ("relative\\root", "fixture.flp"),
            ("C:", "fixture.flp"),
            ("C:\\Synthetic\nProjects", "fixture.flp"),
            ("\\", "fixture.flp"),
        ] {
            let dir = TestDirectory::new();
            let (db, input) = setup(&dir, MIGRATIONS.len());
            db.connection
                .execute("UPDATE scan_root SET canonical_path=?1", [root])
                .unwrap();
            db.connection
                .execute("UPDATE file_location SET relative_path=?1", [relative])
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            assert!(
                matches!(
                    db.capture_metadata_source(&input),
                    Err(StorageError::InvalidSchema)
                ),
                "{root:?}"
            );
        }
    }

    #[test]
    fn malformed_stored_root_components_never_become_native_input() {
        let overlong = format!("C:\\Synthetic\\{}", "r".repeat(256));
        let overlong_unicode = format!("C:\\Synthetic\\{}", "Ǹ".repeat(256));
        for root in [
            "C:\\Synthetic\\Projects.",
            "C:\\Synthetic\\Projects ",
            "C:\\Synthetic\\..\\Other",
            "C:\\Synthetic\\.\\Other",
            "C:\\Synthetic\\\\Projects",
            "C:\\Synthetic\\NUL",
            "C:\\Synthetic\\con.flp",
            "C:\\Synthetic\\COM1",
            "C:\\Synthetic\\bad?name",
            "C:\\Synthetic\\bad*name",
            "C:\\Synthetic\\bad|name",
            "C:\\Synthetic\\bad<name>",
            "C:\\Synthetic\\bad\"name",
            "C:\\Synthetic\\bad:name",
            "C:\\Synthetic\\tab\tname",
            "C:\\Synthetic\\del\u{7f}",
            "\\\\?\\C:\\Synthetic\\Projects",
            "\\\\.\\C:\\Synthetic\\Projects",
            "\\\\?\\UNC\\server\\share\\Projects",
            "\\\\server\\NUL\\share",
            "\\\\server\\share\\folder.",
            "\\\\server\\share\\bad?name",
            overlong.as_str(),
            overlong_unicode.as_str(),
        ] {
            let dir = TestDirectory::new();
            let (db, input) = setup(&dir, MIGRATIONS.len());
            db.connection
                .execute("UPDATE scan_root SET canonical_path=?1", [root])
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            assert!(
                matches!(
                    db.capture_metadata_source(&input),
                    Err(StorageError::InvalidSchema)
                ),
                "{root:?}"
            );
        }
    }

    #[test]
    fn ordinary_stored_roots_with_trailing_separator_and_unc_still_become_native_input() {
        for (root, expected) in [
            (
                "C:\\Synthetic\\Projects",
                "C:\\Synthetic\\Projects\\fixture.flp",
            ),
            (
                "C:\\Synthetic\\Projects\\",
                "C:\\Synthetic\\Projects\\fixture.flp",
            ),
            ("C:\\", "C:\\fixture.flp"),
            (
                "\\\\server\\share\\Projects",
                "\\\\server\\share\\Projects\\fixture.flp",
            ),
            (
                "\\\\server\\share\\Projects\\",
                "\\\\server\\share\\Projects\\fixture.flp",
            ),
        ] {
            let dir = TestDirectory::new();
            let (db, input) = setup(&dir, MIGRATIONS.len());
            db.connection
                .execute("UPDATE scan_root SET canonical_path=?1", [root])
                .unwrap();
            db.connection
                .execute(
                    "UPDATE file_location SET identity_volume_serial='7',identity_file_id='3'",
                    [],
                )
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            let source = db.capture_metadata_source(&input).unwrap();
            assert_eq!(source.path(), expected, "{root:?}");
        }
    }

    #[test]
    fn combined_stored_root_and_locator_length_is_bounded() {
        let dir = TestDirectory::new();
        let (db, input) = setup(&dir, MIGRATIONS.len());
        let root = format!("C:\\{}", "r".repeat(19_000));
        let relative = (0..1_000)
            .map(|index| format!("f{index:019}"))
            .collect::<Vec<_>>()
            .join("\\");
        assert!(root.len() <= 32_767 && relative.len() <= 32_767);
        db.connection
            .execute("UPDATE scan_root SET canonical_path=?1", [&root])
            .unwrap();
        db.connection
            .execute(
                "UPDATE file_location SET identity_volume_serial='7',identity_file_id='3',relative_path=?1",
                [&relative],
            )
            .unwrap();
        let input = db
            .capture_metadata_input(&input.root_id, input.location_id())
            .unwrap();
        assert!(matches!(
            db.capture_metadata_source(&input),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn ordinary_boundary_lenient_locator_names_still_become_native_input() {
        let dir = TestDirectory::new();
        let (db, input) = setup(&dir, MIGRATIONS.len());
        db.connection
            .execute(
                "UPDATE file_location SET identity_volume_serial='7',identity_file_id='3',relative_path=?1",
                ["Projects\\Café (mix)\\console.flp"],
            )
            .unwrap();
        let input = db
            .capture_metadata_input(&input.root_id, input.location_id())
            .unwrap();
        let source = db.capture_metadata_source(&input).unwrap();
        assert_eq!(
            source.path(),
            "C:\\Synthetic\\Projects\\Projects\\Café (mix)\\console.flp"
        );

        let boundary = format!("{}.flp", "é".repeat(251));
        assert_eq!(boundary.encode_utf16().count(), 255);
        db.connection
            .execute("UPDATE file_location SET relative_path=?1", [&boundary])
            .unwrap();
        let input = db
            .capture_metadata_input(&input.root_id, input.location_id())
            .unwrap();
        assert!(db.capture_metadata_source(&input).is_ok());
    }

    #[test]
    fn malformed_stored_sources_make_the_current_check_false_not_error() {
        for mutation in [
            "UPDATE file_location SET identity_file_id='not-a-number'",
            "UPDATE file_location SET relative_path='NUL'",
        ] {
            let dir = TestDirectory::new();
            let (mut db, input) = setup(&dir, MIGRATIONS.len());
            db.connection
                .execute(
                    "UPDATE file_location SET identity_volume_serial='7',identity_file_id='3'",
                    [],
                )
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            let saved = db
                .publish_metadata_snapshot(&input, &capabilities(), reply(), 100)
                .unwrap();
            let input = db
                .capture_metadata_input(&input.root_id, input.location_id())
                .unwrap();
            let source = db.capture_metadata_source(&input).unwrap();
            db.connection
                .execute_batch("DROP TRIGGER file_location_metadata_changed;")
                .unwrap();
            db.connection.execute(mutation, []).unwrap();
            assert!(!db.metadata_source_current(&source, &saved.id).unwrap());
        }
    }
}
