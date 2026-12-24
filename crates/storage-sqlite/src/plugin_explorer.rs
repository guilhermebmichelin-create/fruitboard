//! Bounded root-scoped saved metadata read. No filesystem or parser authority.
use crate::metadata::{
    CURRENT_SNAPSHOT_FROM, HEADER_COLUMNS, bounded_payload_column, read_snapshot,
};
use crate::publication::{LOCATION_COLUMNS, published_location_from_row};
use crate::{
    Database, FilePresence, MetadataOutcome, MetadataSnapshot, PublishedLocation, Result, ScanRoot,
    ScanRootMode, StorageError,
};

pub const MAX_EXPLORER_ENTRIES: usize = 2_000;
pub const MAX_EXPLORER_INPUT_BYTES: usize = 8 * 1024 * 1024;
const MAX_EXPLORER_ID_BYTES: usize = 128;
const MAX_EXPLORER_HEADER_TEXT_BYTES: usize = 64;

fn valid_explorer_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_EXPLORER_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_sha256(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn validate_explorer_snapshot(snapshot: &MetadataSnapshot, project_file_id: &str) -> Result<()> {
    snapshot.validate_payload()?;
    let header = snapshot.header();
    let adapter_version_valid = !header.adapter_version.is_empty()
        && header.adapter_version.len() <= MAX_EXPLORER_HEADER_TEXT_BYTES
        && header
            .adapter_version
            .bytes()
            .all(|byte| byte.is_ascii_graphic());
    if !valid_explorer_id(&header.id)
        || !valid_explorer_id(&header.project_file_id)
        || header.project_file_id != project_file_id
        || !valid_explorer_id(&header.input_root_id)
        || !valid_explorer_id(&header.input_location_id)
        || header.input_root_revision < 0
        || header.input_file_revision < 0
        || header.input_location_revision < 0
        || header.input_modified_at_ns < 0
        || header.adapter_id != fruitboard_flp_parser::ADAPTER_ID
        || !adapter_version_valid
        || header.protocol_version == 0
        || header.parser_schema_version == 0
        || header.parsed_at_ms < 0
        || header
            .input_content_sha256
            .as_deref()
            .is_some_and(|hash| !valid_sha256(hash))
    {
        return Err(StorageError::InvalidSchema);
    }
    match header.outcome {
        MetadataOutcome::Complete | MetadataOutcome::Partial => {
            if header.input_content_sha256.is_none()
                || header.parser_code.is_some()
                || header.unsupported_saved_version.is_some()
            {
                return Err(StorageError::InvalidSchema);
            }
        }
        // A persisted unsupported/failed/rejected snapshot is history only;
        // the current pointer must never present it as live project metadata.
        MetadataOutcome::Unsupported | MetadataOutcome::Failed | MetadataOutcome::Rejected => {
            return Err(StorageError::InvalidSchema);
        }
    }
    Ok(())
}

// Private saved values intentionally have no Debug or Serialize implementation.
pub enum ExplorerRead {
    Unavailable,
    Limited,
    Ready {
        root: ScanRoot,
        entries: Vec<ExplorerEntry>,
    },
}
pub struct ExplorerEntry {
    pub location: PublishedLocation,
    pub metadata: ExplorerMetadata,
}
pub enum ExplorerMetadata {
    Current(Box<MetadataSnapshot>),
    Missing,
    Stale,
    NoAnalysis,
}

impl Database {
    /// Read one consistent database snapshot. No partial result is returned
    /// when the entry or accumulated metadata-input budget is exceeded.
    pub fn read_plugin_explorer(&self, root_id: &str) -> Result<ExplorerRead> {
        if !valid_explorer_id(root_id) {
            return Err(StorageError::InvalidSchema);
        }
        let tx = self.connection.unchecked_transaction()?;
        let root = Self::select_scan_root(&tx, root_id)?;
        if root.id != root_id {
            return Err(StorageError::InvalidSchema);
        }
        if !root.enabled || root.mode != ScanRootMode::LocalNtfs {
            return Ok(ExplorerRead::Unavailable);
        }
        let locations = {
            let mut statement = tx.prepare(&format!(
                "{LOCATION_COLUMNS} WHERE scan_root_id = ?1
                 ORDER BY locator_key COLLATE BINARY, id LIMIT ?2"
            ))?;
            statement
                .query_map(
                    rusqlite::params![root_id, (MAX_EXPLORER_ENTRIES + 1) as i64],
                    published_location_from_row,
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        if locations.len() > MAX_EXPLORER_ENTRIES {
            return Ok(ExplorerRead::Limited);
        }
        let entries = {
            let payload = bounded_payload_column();
            // The scalar lookup uses the same origin fences as single-project
            // reads. Starting from a bounded, ordered root lets SQLite resolve
            // all present locations without per-location client queries.
            let mut statement = tx.prepare(&format!(
                "SELECT {HEADER_COLUMNS}, {payload},
                    requested.id AS requested_id, candidate.id IS NOT NULL AS has_candidate,
                    snapshot.id IS NOT NULL AS has_snapshot,
                    requested_root.configuration_revision AS root_revision,
                    requested.metadata_revision AS location_revision,
                    candidate.metadata_revision AS file_revision,
                    candidate.metadata_publication_revision AS publication_revision
                 FROM file_location AS requested
                 JOIN scan_root AS requested_root ON requested_root.id = requested.scan_root_id
                 LEFT JOIN project_file AS candidate ON candidate.id = requested.project_file_id
                    AND requested.presence = 'present'
                    AND requested.byte_size = candidate.byte_size
                    AND requested.modified_at_ns = candidate.modified_at_ns
                    AND requested.modified_at_ns >= 0
                 LEFT JOIN metadata_snapshot AS snapshot ON snapshot.id = (
                    SELECT snapshot.id {CURRENT_SNAPSHOT_FROM} AND file.id = candidate.id
                 )
                 WHERE requested.scan_root_id = ?1
                 ORDER BY requested.locator_key COLLATE BINARY, requested.id LIMIT ?2"
            ))?;
            let mut rows =
                statement.query(rusqlite::params![root_id, MAX_EXPLORER_ENTRIES as i64])?;
            let mut input_bytes = 0_usize;
            let mut entries = Vec::with_capacity(locations.len());
            for location in locations {
                if !valid_explorer_id(&location.id)
                    || !valid_explorer_id(&location.project_file_id)
                    || location.scan_root_id.as_deref() != Some(root_id)
                {
                    return Err(StorageError::InvalidSchema);
                }
                let row = rows.next()?.ok_or(StorageError::InvalidSchema)?;
                if row.get::<_, String>("requested_id")? != location.id {
                    return Err(StorageError::InvalidSchema);
                }
                let metadata = if location.presence == FilePresence::Missing {
                    ExplorerMetadata::Missing
                } else if !row.get::<_, bool>("has_candidate")? {
                    ExplorerMetadata::Stale
                } else {
                    for column in [
                        "root_revision",
                        "location_revision",
                        "file_revision",
                        "publication_revision",
                    ] {
                        if row.get::<_, i64>(column)? < 0 {
                            return Err(StorageError::InvalidSchema);
                        }
                    }
                    if row.get::<_, bool>("has_snapshot")? {
                        // Both the requested location and the snapshot already
                        // match the file fingerprint via the two joins above.
                        let snapshot = read_snapshot(row)?;
                        validate_explorer_snapshot(&snapshot, &location.project_file_id)?;
                        input_bytes += snapshot.payload_json().map_or(0, str::len);
                        if input_bytes > MAX_EXPLORER_INPUT_BYTES {
                            return Ok(ExplorerRead::Limited);
                        }
                        ExplorerMetadata::Current(Box::new(snapshot))
                    } else if self
                        .metadata_snapshot_page(&location.project_file_id, None, 1)?
                        .items
                        .is_empty()
                    {
                        ExplorerMetadata::NoAnalysis
                    } else {
                        ExplorerMetadata::Stale
                    }
                };
                entries.push(ExplorerEntry { location, metadata });
            }
            entries
        };
        tx.rollback()?;
        Ok(ExplorerRead::Ready { root, entries })
    }
}

#[cfg(test)]
mod input_budget_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use crate::MIGRATIONS;
    use crate::metadata::tests::{capabilities, reply, setup};
    use crate::tests::TestDirectory;
    use fruitboard_flp_parser::ADAPTER_ID;

    #[test]
    fn explorer_root_inputs_reject_control_characters_and_overlong_ids() {
        let directory = TestDirectory::new();
        let (database, input) = setup(&directory, MIGRATIONS.len());

        for malformed in [
            "bad\tid".to_owned(),
            "bad\nid".to_owned(),
            "bad\u{7f}id".to_owned(),
            "bad id".to_owned(),
            "bad/id".to_owned(),
            "bad\\id".to_owned(),
            "bad\u{202e}id".to_owned(),
            "bad\u{2028}id".to_owned(),
            "bäd".to_owned(),
            "x".repeat(129),
        ] {
            assert!(
                matches!(
                    database.read_plugin_explorer(&malformed),
                    Err(StorageError::InvalidSchema)
                ),
                "malformed root id must fail closed: {malformed:?}"
            );
        }
        assert!(matches!(
            database.read_plugin_explorer("unknown"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.read_plugin_explorer(&input.root_id).unwrap(),
            ExplorerRead::Ready { .. }
        ));
    }

    #[test]
    fn explorer_current_snapshot_header_and_outcome_contract_fail_closed() {
        let directory = TestDirectory::new();
        let (mut database, input) = setup(&directory, MIGRATIONS.len());
        let header = database
            .publish_metadata_snapshot(&input, &capabilities(), reply(), 100)
            .unwrap();
        let original = database.metadata_snapshot(&header.id).unwrap().unwrap();
        let original_payload = original.payload_json().unwrap().to_owned();
        let content_sha256 = header.input_content_sha256.clone().unwrap();
        database
            .connection
            .execute_batch(
                "DROP TRIGGER metadata_snapshot_no_update;
                 PRAGMA ignore_check_constraints = ON;",
            )
            .unwrap();

        let restore = |database: &Database| {
            database
                .connection
                .execute(
                    "UPDATE metadata_snapshot
                     SET adapter_id = ?1, adapter_version = ?2,
                         protocol_version = ?3, parser_schema_version = ?4,
                         parsed_at_ms = ?5, outcome = 'complete',
                         parser_code = NULL, unsupported_saved_version = NULL,
                         input_content_sha256 = ?6, payload_json = ?7
                     WHERE id = ?8",
                    rusqlite::params![
                        ADAPTER_ID,
                        &header.adapter_version,
                        header.protocol_version as i64,
                        header.parser_schema_version as i64,
                        header.parsed_at_ms,
                        &content_sha256,
                        &original_payload,
                        &header.id,
                    ],
                )
                .unwrap();
        };

        let malformed_updates = [
            "UPDATE metadata_snapshot SET adapter_id = 'wrong-adapter' WHERE id = ?1",
            "UPDATE metadata_snapshot SET adapter_version = '' WHERE id = ?1",
            "UPDATE metadata_snapshot SET adapter_version = 'bad\tversion' WHERE id = ?1",
            "UPDATE metadata_snapshot SET adapter_version = 'bad version' WHERE id = ?1",
            "UPDATE metadata_snapshot SET adapter_version = 'bad\u{202e}version' WHERE id = ?1",
            "UPDATE metadata_snapshot SET adapter_version = '版本' WHERE id = ?1",
            "UPDATE metadata_snapshot SET protocol_version = 0 WHERE id = ?1",
            "UPDATE metadata_snapshot SET parser_schema_version = 0 WHERE id = ?1",
            "UPDATE metadata_snapshot SET parsed_at_ms = -1 WHERE id = ?1",
            "UPDATE metadata_snapshot SET parser_code = 'UNEXPECTED' WHERE id = ?1",
            "UPDATE metadata_snapshot SET unsupported_saved_version = '99.1' WHERE id = ?1",
            "UPDATE metadata_snapshot
             SET outcome = 'failed', input_content_sha256 = NULL,
                 parser_code = 'FAILED', unsupported_saved_version = NULL,
                 payload_json = NULL
             WHERE id = ?1",
            "UPDATE metadata_snapshot
             SET outcome = 'unsupported', input_content_sha256 = NULL,
                 parser_code = NULL, unsupported_saved_version = '99.1',
                 payload_json = NULL
             WHERE id = ?1",
        ];
        for update_sql in malformed_updates {
            database
                .connection
                .execute(update_sql, [&header.id])
                .unwrap();
            assert!(
                matches!(
                    database.read_plugin_explorer(&input.root_id),
                    Err(StorageError::InvalidSchema)
                ),
                "malformed snapshot header must fail closed: {update_sql}"
            );
            restore(&database);
        }

        let long_version = "v".repeat(65);
        database
            .connection
            .execute(
                "UPDATE metadata_snapshot SET adapter_version = ?1 WHERE id = ?2",
                rusqlite::params![long_version, &header.id],
            )
            .unwrap();
        assert!(matches!(
            database.read_plugin_explorer(&input.root_id),
            Err(StorageError::InvalidSchema)
        ));
        restore(&database);

        let invalid_hash = "z".repeat(64);
        database
            .connection
            .execute(
                "UPDATE metadata_snapshot
                 SET input_content_sha256 = ?1,
                     payload_json = json_set(payload_json, '$.contentSha256', ?1)
                 WHERE id = ?2",
                rusqlite::params![invalid_hash, &header.id],
            )
            .unwrap();
        assert!(matches!(
            database.read_plugin_explorer(&input.root_id),
            Err(StorageError::InvalidSchema)
        ));
        restore(&database);

        assert!(matches!(
            database.read_plugin_explorer(&input.root_id).unwrap(),
            ExplorerRead::Ready { .. }
        ));
    }

    #[test]
    fn explorer_stored_location_identity_contract_fails_closed() {
        let directory = TestDirectory::new();
        let (database, input) = setup(&directory, MIGRATIONS.len());
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON;")
            .unwrap();

        for malformed_id in [
            "bad\tid".to_owned(),
            "bad id".to_owned(),
            "bad/id".to_owned(),
            "bad\\id".to_owned(),
            "bad\u{202e}id".to_owned(),
            "bad\u{2028}id".to_owned(),
            "bäd".to_owned(),
            "x".repeat(129),
        ] {
            database
                .connection
                .execute(
                    "UPDATE file_location SET id = ?1 WHERE id = 'location'",
                    [&malformed_id],
                )
                .unwrap();
            assert!(
                matches!(
                    database.read_plugin_explorer(&input.root_id),
                    Err(StorageError::InvalidSchema)
                ),
                "malformed location id must fail closed: {malformed_id:?}"
            );
            database
                .connection
                .execute(
                    "UPDATE file_location SET id = 'location' WHERE id = ?1",
                    [&malformed_id],
                )
                .unwrap();
        }
        assert!(matches!(
            database.read_plugin_explorer(&input.root_id).unwrap(),
            ExplorerRead::Ready { .. }
        ));
    }
}
