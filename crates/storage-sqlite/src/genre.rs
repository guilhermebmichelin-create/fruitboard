//! Manual Genre choices and effective-genre resolution (migration 036).
//!
//! Manual choices live on the logical project, separately from ordinary
//! per-file Tags, and survive current-version switches. The saved FLP Genre
//! of the current version wins while present and non-blank (owner answer
//! Q8/D13, 2026-12-27); manual choices stay underneath and become effective
//! again when the file supplies no genre. Unknown analysis (no snapshot, an
//! older snapshot without the genre key, or an unsupported extraction) is
//! never collapsed into a confirmed empty field.

use crate::{Database, Result, StorageError};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

/// Maximum manual Genre choices stored per logical project.
pub const MAX_MANUAL_GENRES_PER_PROJECT: usize = 8;
/// Maximum display/normalized length of one Genre choice, in characters.
pub const MAX_GENRE_DISPLAY_CHARS: usize = 80;
const MAX_ID_BYTES: usize = 128;
const MAX_FILE_GENRE_UTF16_UNITS: usize = 4095;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectGenre {
    pub project_id: String,
    /// `present`, `confirmed-empty`, or `unknown` for the current file's
    /// saved Genre analysis. `unknown` preserves the distinction between
    /// "no analysis" and "analysis found an empty field".
    pub file_genre_status: String,
    /// Trimmed saved Genre when `file_genre_status` is `present`.
    pub file_genre: Option<String>,
    /// Manual choices in stored order; empty when none were set.
    pub manual_genres: Vec<String>,
    /// `file` when the saved Genre wins, `manual` when manual choices are
    /// effective, or `none` when neither exists.
    pub effective_source: String,
    pub effective_genres: Vec<String>,
}

fn validate_id(value: &str) -> Result<()> {
    if value.is_empty() || value.len() > MAX_ID_BYTES || value.chars().any(char::is_control) {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn check_timestamp(now_ms: i64) -> Result<()> {
    if now_ms < 0 {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn require_project(connection: &rusqlite::Connection, project_id: &str) -> Result<()> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM project WHERE id = ?1)",
        [project_id],
        |row| row.get(0),
    )?;
    if exists {
        Ok(())
    } else {
        Err(StorageError::NotFound)
    }
}

/// Trims and validates one manual choice, returning display and normalized
/// forms. Surrounding whitespace is display-trimmed; control characters
/// anywhere in the input reject the choice.
fn normalize_genre(value: &str) -> Option<(String, String)> {
    if value.chars().any(char::is_control) {
        return None;
    }
    let display = value.trim();
    if display.is_empty() || display.chars().count() > MAX_GENRE_DISPLAY_CHARS {
        return None;
    }
    let normalized = display.to_lowercase();
    if normalized.is_empty() || normalized.chars().count() > MAX_GENRE_DISPLAY_CHARS {
        return None;
    }
    Some((display.to_owned(), normalized))
}

fn manual_genres(connection: &rusqlite::Connection, project_id: &str) -> Result<Vec<String>> {
    let mut statement = connection.prepare(
        "SELECT display_name FROM project_manual_genre
         WHERE project_id = ?1 ORDER BY rowid",
    )?;
    let names = statement
        .query_map([project_id], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(names)
}

/// Resolves the file whose saved Genre counts as the current file's Genre:
/// the explicit current pick, else the project's only file. Multiple files
/// without a pick have no current file, so the result is `None` (unknown).
fn current_file_id(connection: &rusqlite::Connection, project_id: &str) -> Result<Option<String>> {
    let selected: Option<String> = connection
        .query_row(
            "SELECT current_project_file_id
             FROM project_version_selection WHERE project_id = ?1",
            [project_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    if selected.is_some() {
        return Ok(selected);
    }
    let mut statement = connection.prepare(
        "SELECT id FROM project_file WHERE project_id = ?1 ORDER BY created_at_ms, id LIMIT 2",
    )?;
    let files = statement
        .query_map([project_id], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(match files.as_slice() {
        [file_id] => Some(file_id.clone()),
        _ => None,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum FileGenre {
    Unknown,
    ConfirmedEmpty,
    Present(String),
}

/// Classifies one saved snapshot payload. This is the single definition of
/// present / confirmed-empty / unknown shared by the genre read and the
/// SQL filter projection (`fb_genre_present`), so both cannot drift.
fn file_genre_from_payload(payload: &str) -> FileGenre {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(payload) else {
        return FileGenre::Unknown;
    };
    let Some(field) = value.get("genre").filter(|field| field.is_object()) else {
        return FileGenre::Unknown;
    };
    match field["status"].as_str() {
        Some("extracted") => {
            let Some(text) = field["value"].as_str() else {
                return FileGenre::Unknown;
            };
            if text.encode_utf16().count() > MAX_FILE_GENRE_UTF16_UNITS
                || text.chars().any(char::is_control)
            {
                return FileGenre::Unknown;
            }
            let trimmed = text.trim();
            if trimmed.is_empty() {
                FileGenre::ConfirmedEmpty
            } else {
                FileGenre::Present(trimmed.to_owned())
            }
        }
        Some("unavailable") if field["reason"] == "GENRE_NOT_STORED" => FileGenre::ConfirmedEmpty,
        _ => FileGenre::Unknown,
    }
}

/// Normalized (trimmed, lowercased) present saved Genre for one payload, or
/// `None` for confirmed-empty and unknown payloads. Backs the
/// `fb_genre_present` SQL function used by Board/Library filtering; a
/// malformed payload yields `None` for that row only, never an error.
pub(crate) fn present_genre_normalized(payload: &str) -> Option<String> {
    match file_genre_from_payload(payload) {
        FileGenre::Present(value) => Some(value.to_lowercase()),
        FileGenre::ConfirmedEmpty | FileGenre::Unknown => None,
    }
}

fn file_genre(connection: &rusqlite::Connection, project_id: &str) -> Result<FileGenre> {
    let Some(file_id) = current_file_id(connection, project_id)? else {
        return Ok(FileGenre::Unknown);
    };
    let payload: Option<String> = connection
        .query_row(
            "SELECT ms.payload_json
             FROM project_file AS pf
             JOIN metadata_snapshot AS ms ON ms.id = pf.current_metadata_snapshot_id
             WHERE pf.id = ?1",
            [&file_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    Ok(match payload {
        Some(payload) => file_genre_from_payload(&payload),
        None => FileGenre::Unknown,
    })
}

impl Database {
    /// Reads the manual Genre choices and the effective Genre for one
    /// logical project. An unknown project is `NotFound`.
    pub fn get_project_genre(&self, project_id: &str) -> Result<ProjectGenre> {
        validate_id(project_id)?;
        require_project(&self.connection, project_id)?;
        let manual = manual_genres(&self.connection, project_id)?;
        let (file_genre_status, file_genre_value) = match file_genre(&self.connection, project_id)?
        {
            FileGenre::Present(value) => ("present".to_owned(), Some(value)),
            FileGenre::ConfirmedEmpty => ("confirmed-empty".to_owned(), None),
            FileGenre::Unknown => ("unknown".to_owned(), None),
        };
        let (effective_source, effective_genres) = if let Some(value) = &file_genre_value {
            ("file".to_owned(), vec![value.clone()])
        } else if manual.is_empty() {
            ("none".to_owned(), Vec::new())
        } else {
            ("manual".to_owned(), manual.clone())
        };
        Ok(ProjectGenre {
            project_id: project_id.to_owned(),
            file_genre_status,
            file_genre: file_genre_value,
            manual_genres: manual,
            effective_source,
            effective_genres,
        })
    }

    /// Replaces the manual Genre choices for one logical project. An empty
    /// slice clears them. Invalid choices, duplicates beyond normalization,
    /// or more than the per-project cap are `Conflict` and change nothing.
    pub fn set_manual_genres(
        &mut self,
        project_id: &str,
        genres: &[String],
        now_ms: i64,
    ) -> Result<Vec<String>> {
        validate_id(project_id)?;
        check_timestamp(now_ms)?;
        let mut choices: Vec<(String, String)> = Vec::new();
        for genre in genres {
            let Some(choice) = normalize_genre(genre) else {
                return Err(StorageError::Conflict);
            };
            if !choices
                .iter()
                .any(|(_, normalized)| *normalized == choice.1)
            {
                choices.push(choice);
            }
            if choices.len() > MAX_MANUAL_GENRES_PER_PROJECT {
                return Err(StorageError::Conflict);
            }
        }
        self.transaction(|transaction| {
            require_project(transaction, project_id)?;
            transaction.execute(
                "DELETE FROM project_manual_genre WHERE project_id = ?1",
                [project_id],
            )?;
            for (display, normalized) in &choices {
                transaction.execute(
                    "INSERT INTO project_manual_genre
                        (project_id, normalized_name, display_name, created_at_ms)
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![project_id, normalized, display, now_ms],
                )?;
            }
            Ok(())
        })?;
        manual_genres(&self.connection, project_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-storage-genre-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("genre test directory");
            Self(path)
        }

        fn path(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn insert_project_file(database: &Database, id: &str) {
        database
            .connection
            .execute(
                "INSERT INTO project_file
                    (id, display_filename, extension, byte_size, modified_at_ms,
                     created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, '.flp', 1, 1, 1, 1)",
                rusqlite::params![id, format!("{id}.flp")],
            )
            .unwrap();
    }

    fn set_saved_genre(database: &Database, file_id: &str, unique: &str, genre_json: &str) {
        let snapshot_id = format!("snapshot-{unique}");
        let payload = format!(r#"{{"genre":{genre_json}}}"#);
        database
            .connection
            .execute(
                "INSERT INTO metadata_snapshot
                    (id, project_file_id, input_root_id, input_location_id,
                     input_root_revision, input_file_revision, input_location_revision,
                     input_byte_size, input_modified_at_ns, input_content_sha256,
                     adapter_id, adapter_version, protocol_version,
                     parser_schema_version, projection_version, outcome, payload_json,
                     parsed_at_ms)
                 VALUES (?1, ?2, 'root', 'loc', 0, 0, 0, 1, 1, ?3,
                         'rust-flp-parser', '0.1.12', 1, 3, 1, 'partial', ?4, 1)",
                rusqlite::params![snapshot_id, file_id, "a".repeat(64), payload],
            )
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = ?1 WHERE id = ?2",
                rusqlite::params![snapshot_id, file_id],
            )
            .unwrap();
    }

    #[test]
    fn manual_genres_replace_clear_and_survive_reopen() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "genre-file");
        let saved = database
            .set_manual_genres(
                "genre-file",
                &["House".to_owned(), " disco ".to_owned(), "HOUSE".to_owned()],
                10,
            )
            .unwrap();
        assert_eq!(saved, vec!["House", "disco"]);
        drop(database);

        let mut reopened = Database::open(directory.path()).unwrap();
        let genre = reopened.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.manual_genres, vec!["House", "disco"]);
        assert_eq!(genre.effective_source, "manual");
        assert_eq!(genre.effective_genres, vec!["House", "disco"]);
        assert_eq!(genre.file_genre_status, "unknown");

        let cleared = reopened.set_manual_genres("genre-file", &[], 11).unwrap();
        assert!(cleared.is_empty());
        let genre = reopened.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.effective_source, "none");
        assert!(genre.effective_genres.is_empty());
    }

    #[test]
    fn manual_genre_writes_reject_invalid_choices_without_partial_write() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "genre-file");
        database
            .set_manual_genres("genre-file", &["House".to_owned()], 10)
            .unwrap();
        for invalid in [
            vec!["".to_owned()],
            vec!["  ".to_owned()],
            vec!["bad\tgenre".to_owned()],
            vec!["x".repeat(81)],
            (0..9).map(|index| format!("genre-{index}")).collect(),
        ] {
            assert_eq!(
                database.set_manual_genres("genre-file", &invalid, 11),
                Err(StorageError::Conflict)
            );
            assert_eq!(
                database
                    .get_project_genre("genre-file")
                    .unwrap()
                    .manual_genres,
                vec!["House"]
            );
        }
        assert_eq!(
            database.set_manual_genres("missing", &["House".to_owned()], 11),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.get_project_genre("missing"),
            Err(StorageError::NotFound)
        );
    }

    #[test]
    fn file_genre_wins_then_manual_returns_when_saved_genre_clears() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "genre-file");
        database
            .set_manual_genres("genre-file", &["House".to_owned(), "Disco".to_owned()], 10)
            .unwrap();

        // No snapshot yet: analysis unknown, manual choices effective.
        let genre = database.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.file_genre_status, "unknown");
        assert_eq!(genre.effective_genres, vec!["House", "Disco"]);

        // A later FLP Genre wins while present; manual choices stay stored.
        set_saved_genre(
            &database,
            "genre-file",
            "techno",
            r#"{"status":"extracted","value":" Techno "}"#,
        );
        let genre = database.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.file_genre_status, "present");
        assert_eq!(genre.file_genre.as_deref(), Some("Techno"));
        assert_eq!(genre.effective_source, "file");
        assert_eq!(genre.effective_genres, vec!["Techno"]);
        assert_eq!(genre.manual_genres, vec!["House", "Disco"]);

        // A confirmed-empty saved field returns to the manual choices.
        set_saved_genre(
            &database,
            "genre-file",
            "blank",
            r#"{"status":"extracted","value":""}"#,
        );
        let genre = database.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.file_genre_status, "confirmed-empty");
        assert_eq!(genre.effective_source, "manual");
        assert_eq!(genre.effective_genres, vec!["House", "Disco"]);
    }

    #[test]
    fn switching_the_current_pick_switches_the_file_genre_only() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "first-file");
        database
            .connection
            .execute(
                "INSERT INTO project_file
                    (id, project_id, display_filename, extension, byte_size,
                     modified_at_ms, created_at_ms, updated_at_ms)
                 VALUES ('second-file', 'first-file', 'second.flp', '.flp', 1, 1, 2, 2)",
                [],
            )
            .unwrap();
        set_saved_genre(
            &database,
            "first-file",
            "first",
            r#"{"status":"extracted","value":"House"}"#,
        );
        set_saved_genre(
            &database,
            "second-file",
            "second",
            r#"{"status":"extracted","value":"Techno"}"#,
        );
        database
            .set_manual_genres("first-file", &["Ambient".to_owned()], 10)
            .unwrap();

        // Two files and no explicit pick: no current file, genre unknown.
        let genre = database.get_project_genre("first-file").unwrap();
        assert_eq!(genre.file_genre_status, "unknown");
        assert_eq!(genre.effective_genres, vec!["Ambient"]);

        database
            .set_project_version_picks("first-file", Some("second-file"), None, 11)
            .unwrap();
        let genre = database.get_project_genre("first-file").unwrap();
        assert_eq!(genre.file_genre.as_deref(), Some("Techno"));
        assert_eq!(genre.manual_genres, vec!["Ambient"]);

        database
            .set_project_version_picks("first-file", Some("first-file"), None, 12)
            .unwrap();
        let genre = database.get_project_genre("first-file").unwrap();
        assert_eq!(genre.file_genre.as_deref(), Some("House"));
    }

    #[test]
    fn absent_and_unsupported_saved_genres_stay_unknown_not_confirmed_empty() {
        let directory = TestDirectory::new();
        let database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "genre-file");

        set_saved_genre(
            &database,
            "genre-file",
            "unsupported",
            r#"{"status":"unsupported","reason":"FIELD_NOT_IN_PROFILE"}"#,
        );
        let genre = database.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.file_genre_status, "unknown");

        // An older snapshot without the genre key at all is also unknown.
        database
            .connection
            .execute(
                "INSERT INTO metadata_snapshot
                    (id, project_file_id, input_root_id, input_location_id,
                     input_root_revision, input_file_revision, input_location_revision,
                     input_byte_size, input_modified_at_ns, input_content_sha256,
                     adapter_id, adapter_version, protocol_version,
                     parser_schema_version, projection_version, outcome, payload_json,
                     parsed_at_ms)
                 VALUES ('snapshot-old', 'genre-file', 'root', 'loc', 0, 0, 0, 1, 1, ?1,
                         'rust-flp-parser', '0.1.11', 1, 3, 1, 'partial', '{}', 2)",
                ["b".repeat(64)],
            )
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = 'snapshot-old'
                 WHERE id = 'genre-file'",
                [],
            )
            .unwrap();
        let genre = database.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.file_genre_status, "unknown");

        set_saved_genre(
            &database,
            "genre-file",
            "not-stored",
            r#"{"status":"unavailable","reason":"GENRE_NOT_STORED"}"#,
        );
        let genre = database.get_project_genre("genre-file").unwrap();
        assert_eq!(genre.file_genre_status, "confirmed-empty");
    }
}
