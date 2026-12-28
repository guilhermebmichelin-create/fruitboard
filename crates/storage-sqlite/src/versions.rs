//! Explicit project and release version selections (migration 034).

use crate::{Database, Result, StorageError};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

pub const MAX_PROJECT_VERSION_IDS: usize = 500;
const MAX_ID_BYTES: usize = 128;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectVersionPicks {
    pub project_id: String,
    pub current_project_file_id: Option<String>,
    pub final_export_association_id: Option<String>,
    pub updated_at_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrackVersion {
    pub project_file_id: String,
    pub selected: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrackVersionList {
    pub release_id: String,
    pub project_id: String,
    pub versions: Vec<ReleaseTrackVersion>,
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

fn selected_source_file(connection: &rusqlite::Connection, project_id: &str) -> Result<String> {
    let selected: Option<String> = connection
        .query_row(
            "SELECT current_project_file_id
             FROM project_version_selection WHERE project_id = ?1",
            [project_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    if let Some(selected) = selected {
        return Ok(selected);
    }

    let files = {
        let mut statement = connection.prepare(
            "SELECT id FROM project_file WHERE project_id = ?1 ORDER BY created_at_ms, id LIMIT 2",
        )?;
        statement
            .query_map([project_id], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    match files.as_slice() {
        [file_id] => Ok(file_id.clone()),
        [] => Err(StorageError::NotFound),
        _ => Err(StorageError::Conflict),
    }
}

fn branch_file_is_unedited(connection: &rusqlite::Connection, file_id: &str) -> Result<()> {
    let has_editable_rows: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM project_note WHERE project_file_id = ?1)
             OR EXISTS(SELECT 1 FROM project_note_revision WHERE project_file_id = ?1)
             OR EXISTS(SELECT 1 FROM project_task WHERE project_file_id = ?1)
             OR EXISTS(SELECT 1 FROM project_file_tag WHERE project_file_id = ?1)
             OR EXISTS(SELECT 1 FROM journal_entry WHERE project_file_id = ?1)",
        [file_id],
        |row| row.get(0),
    )?;
    if has_editable_rows {
        return Err(StorageError::Conflict);
    }

    let has_non_default_board_state: bool = connection.query_row(
        "SELECT EXISTS(
            SELECT 1 FROM project_board_state
            WHERE project_file_id = ?1
              AND NOT (
                  workflow_stage_id = 'ws_idea'
                  AND progress_percent IS NULL
                  AND rating IS NULL
                  AND priority = 'none'
                  AND is_favorite = 0
                  AND disposition = 'normal'
                  AND archived_at_ms IS NULL
              )
        )",
        [file_id],
        |row| row.get(0),
    )?;
    if has_non_default_board_state {
        Err(StorageError::Conflict)
    } else {
        Ok(())
    }
}

fn copy_editable_state(
    connection: &rusqlite::Connection,
    source_file_id: &str,
    branch_file_id: &str,
) -> Result<()> {
    connection.execute(
        "DELETE FROM project_board_state WHERE project_file_id = ?1",
        [branch_file_id],
    )?;
    connection.execute(
        "INSERT INTO project_board_state
            (project_file_id, workflow_stage_id, progress_percent, rating,
             priority, is_favorite, disposition, archived_at_ms)
         SELECT ?1, workflow_stage_id, progress_percent, rating,
                priority, is_favorite, disposition, archived_at_ms
         FROM project_board_state WHERE project_file_id = ?2",
        rusqlite::params![branch_file_id, source_file_id],
    )?;

    connection.execute(
        "INSERT INTO project_note
            (project_file_id, title, body, plain_text, document_version, updated_at_ms)
         SELECT ?1, title, body, plain_text, document_version, updated_at_ms
         FROM project_note WHERE project_file_id = ?2",
        rusqlite::params![branch_file_id, source_file_id],
    )?;

    let note_revisions = {
        let mut statement = connection.prepare(
            "SELECT revision_number, title, body, plain_text, document_version, created_at_ms
             FROM project_note_revision WHERE project_file_id = ?1
             ORDER BY revision_number",
        )?;
        statement
            .query_map([source_file_id], |row| {
                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (revision_number, title, body, plain_text, document_version, created_at_ms) in
        note_revisions
    {
        connection.execute(
            "INSERT INTO project_note_revision
                (id, project_file_id, revision_number, title, body, plain_text,
                 document_version, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![
                uuid::Uuid::now_v7().to_string(),
                branch_file_id,
                revision_number,
                title,
                body,
                plain_text,
                document_version,
                created_at_ms
            ],
        )?;
    }

    let tasks = {
        let mut statement = connection.prepare(
            "SELECT title, notes, completed_at_ms, due_date_ms, rank_key,
                    created_at_ms, updated_at_ms
             FROM project_task WHERE project_file_id = ?1 ORDER BY rank_key, id",
        )?;
        statement
            .query_map([source_file_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, Option<i64>>(2)?,
                    row.get::<_, Option<i64>>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (title, notes, completed_at_ms, due_date_ms, rank_key, created_at_ms, updated_at_ms) in
        tasks
    {
        connection.execute(
            "INSERT INTO project_task
                (id, project_file_id, title, notes, completed_at_ms, due_date_ms,
                 rank_key, created_at_ms, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                uuid::Uuid::now_v7().to_string(),
                branch_file_id,
                title,
                notes,
                completed_at_ms,
                due_date_ms,
                rank_key,
                created_at_ms,
                updated_at_ms
            ],
        )?;
    }
    connection.execute(
        "INSERT INTO project_file_tag (project_file_id, tag_id)
         SELECT ?1, tag_id FROM project_file_tag WHERE project_file_id = ?2",
        rusqlite::params![branch_file_id, source_file_id],
    )?;

    let journal_entries = {
        let mut statement = connection.prepare(
            "SELECT id, occurred_at_ms, body, plain_text, document_version,
                    created_at_ms, updated_at_ms, deleted_at_ms
             FROM journal_entry WHERE project_file_id = ?1 ORDER BY created_at_ms, id",
        )?;
        statement
            .query_map([source_file_id], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, Option<i64>>(7)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    for (
        old_entry_id,
        occurred_at_ms,
        body,
        plain_text,
        document_version,
        created_at_ms,
        updated_at_ms,
        deleted_at_ms,
    ) in journal_entries
    {
        let new_entry_id = uuid::Uuid::now_v7().to_string();
        connection.execute(
            "INSERT INTO journal_entry
                (id, project_file_id, occurred_at_ms, body, plain_text, document_version,
                 created_at_ms, updated_at_ms, deleted_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                new_entry_id,
                branch_file_id,
                occurred_at_ms,
                body,
                plain_text,
                document_version,
                created_at_ms,
                updated_at_ms,
                deleted_at_ms
            ],
        )?;
        let revisions = {
            let mut statement = connection.prepare(
                "SELECT revision_number, body, plain_text, occurred_at_ms, created_at_ms
                 FROM journal_entry_revision WHERE journal_entry_id = ?1
                 ORDER BY revision_number",
            )?;
            statement
                .query_map([old_entry_id], |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, i64>(4)?,
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        for (revision_number, body, plain_text, occurred_at_ms, created_at_ms) in revisions {
            connection.execute(
                "INSERT INTO journal_entry_revision
                    (id, journal_entry_id, revision_number, body, plain_text,
                     occurred_at_ms, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![
                    uuid::Uuid::now_v7().to_string(),
                    new_entry_id,
                    revision_number,
                    body,
                    plain_text,
                    occurred_at_ms,
                    created_at_ms
                ],
            )?;
        }
    }
    Ok(())
}

impl Database {
    /// Reads explicit project current-FLP and final-export picks. A missing row
    /// means neither pick has been made; the read never infers one from age.
    pub fn get_project_version_picks(&self, project_id: &str) -> Result<ProjectVersionPicks> {
        validate_id(project_id)?;
        require_project(&self.connection, project_id)?;
        let picks = self
            .connection
            .query_row(
                "SELECT current_project_file_id, final_export_association_id, updated_at_ms
                 FROM project_version_selection WHERE project_id = ?1",
                [project_id],
                |row| {
                    Ok((
                        row.get::<_, Option<String>>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, i64>(2)?,
                    ))
                },
            )
            .optional()?;
        let (current_project_file_id, final_export_association_id, updated_at_ms) = picks
            .map_or((None, None, None), |(current, final_export, updated)| {
                (current, final_export, Some(updated))
            });
        Ok(ProjectVersionPicks {
            project_id: project_id.to_owned(),
            current_project_file_id,
            final_export_association_id,
            updated_at_ms,
        })
    }

    /// Stores the two independent project picks. Clearing both removes the
    /// row, preserving the distinction between an explicit selection and the
    /// legacy one-file default.
    pub fn set_project_version_picks(
        &mut self,
        project_id: &str,
        current_project_file_id: Option<&str>,
        final_export_association_id: Option<&str>,
        now_ms: i64,
    ) -> Result<ProjectVersionPicks> {
        validate_id(project_id)?;
        if let Some(file_id) = current_project_file_id {
            validate_id(file_id)?;
        }
        if let Some(association_id) = final_export_association_id {
            validate_id(association_id)?;
        }
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_project(transaction, project_id)?;
            if let Some(file_id) = current_project_file_id {
                let belongs: bool = transaction.query_row(
                    "SELECT EXISTS(
                        SELECT 1 FROM project_file WHERE id = ?1 AND project_id = ?2
                    )",
                    rusqlite::params![file_id, project_id],
                    |row| row.get(0),
                )?;
                if !belongs {
                    return Err(StorageError::Conflict);
                }
            }
            if let Some(association_id) = final_export_association_id {
                let belongs: bool = transaction.query_row(
                    "SELECT EXISTS(
                        SELECT 1
                        FROM export_association AS ea
                        JOIN project_file AS pf ON pf.id = ea.project_file_id
                        WHERE ea.id = ?1 AND pf.project_id = ?2
                    )",
                    rusqlite::params![association_id, project_id],
                    |row| row.get(0),
                )?;
                if !belongs {
                    return Err(StorageError::Conflict);
                }
            }
            if current_project_file_id.is_none() && final_export_association_id.is_none() {
                transaction.execute(
                    "DELETE FROM project_version_selection WHERE project_id = ?1",
                    [project_id],
                )?;
            } else {
                transaction.execute(
                    "INSERT INTO project_version_selection
                        (project_id, current_project_file_id, final_export_association_id,
                         updated_at_ms)
                     VALUES (?1, ?2, ?3, ?4)
                     ON CONFLICT(project_id) DO UPDATE SET
                        current_project_file_id = excluded.current_project_file_id,
                        final_export_association_id = excluded.final_export_association_id,
                        updated_at_ms = excluded.updated_at_ms",
                    rusqlite::params![
                        project_id,
                        current_project_file_id,
                        final_export_association_id,
                        now_ms
                    ],
                )?;
            }
            Ok(())
        })?;
        self.get_project_version_picks(project_id)
    }

    /// Returns only the versions explicitly associated with one release track.
    pub fn list_release_track_versions(
        &self,
        release_id: &str,
        project_id: &str,
    ) -> Result<Vec<ReleaseTrackVersion>> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        let track_id: Option<String> = self
            .connection
            .query_row(
                "SELECT id FROM release_track WHERE release_id = ?1 AND project_id = ?2",
                rusqlite::params![release_id, project_id],
                |row| row.get(0),
            )
            .optional()?;
        let track_id = track_id.ok_or(StorageError::NotFound)?;
        let mut statement = self.connection.prepare(
            "SELECT project_file_id, is_selected
             FROM release_track_version WHERE release_track_id = ?1
             ORDER BY created_at_ms, project_file_id LIMIT ?2",
        )?;
        let versions = statement
            .query_map(
                rusqlite::params![track_id, (MAX_PROJECT_VERSION_IDS + 1) as i64],
                |row| {
                    Ok(ReleaseTrackVersion {
                        project_file_id: row.get(0)?,
                        selected: row.get(1)?,
                    })
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if versions.len() > MAX_PROJECT_VERSION_IDS {
            return Err(StorageError::InvalidSchema);
        }
        Ok(versions)
    }

    /// Selects an already associated version for one album track. A null value
    /// clears the album choice without changing any other release.
    pub fn set_release_track_version(
        &mut self,
        release_id: &str,
        project_id: &str,
        project_file_id: Option<&str>,
        now_ms: i64,
    ) -> Result<Vec<ReleaseTrackVersion>> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        if let Some(file_id) = project_file_id {
            validate_id(file_id)?;
        }
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            let track_id: Option<String> = transaction
                .query_row(
                    "SELECT id FROM release_track WHERE release_id = ?1 AND project_id = ?2",
                    rusqlite::params![release_id, project_id],
                    |row| row.get(0),
                )
                .optional()?;
            let track_id = track_id.ok_or(StorageError::NotFound)?;
            if let Some(file_id) = project_file_id {
                let is_member: bool = transaction.query_row(
                    "SELECT EXISTS(
                        SELECT 1 FROM release_track_version
                        WHERE release_track_id = ?1 AND project_file_id = ?2
                    )",
                    rusqlite::params![track_id, file_id],
                    |row| row.get(0),
                )?;
                if !is_member {
                    return Err(StorageError::Conflict);
                }
            }
            transaction.execute(
                "UPDATE release_track_version SET is_selected = 0
                 WHERE release_track_id = ?1 AND is_selected = 1",
                [&track_id],
            )?;
            if let Some(file_id) = project_file_id {
                transaction.execute(
                    "UPDATE release_track_version SET is_selected = 1
                     WHERE release_track_id = ?1 AND project_file_id = ?2",
                    rusqlite::params![track_id, file_id],
                )?;
            }
            transaction.execute(
                "UPDATE release_track SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, track_id],
            )?;
            transaction.execute(
                "UPDATE \"release\" SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })?;
        self.list_release_track_versions(release_id, project_id)
    }

    /// Branches an unedited discovered file into one release track. Editable
    /// state is copied from the selected current file; activity, locations,
    /// parser observations and file-specific export decisions stay attached to
    /// their original file IDs. The new version is added only to this release.
    pub fn branch_release_version(
        &mut self,
        release_id: &str,
        project_id: &str,
        branch_project_file_id: &str,
        now_ms: i64,
    ) -> Result<Vec<ReleaseTrackVersion>> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        validate_id(branch_project_file_id)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            let track_id: Option<String> = transaction
                .query_row(
                    "SELECT id FROM release_track WHERE release_id = ?1 AND project_id = ?2",
                    rusqlite::params![release_id, project_id],
                    |row| row.get(0),
                )
                .optional()?;
            let track_id = track_id.ok_or(StorageError::NotFound)?;

            let branch_project_id: Option<String> = transaction
                .query_row(
                    "SELECT project_id FROM project_file WHERE id = ?1",
                    [branch_project_file_id],
                    |row| row.get(0),
                )
                .optional()?;
            let branch_project_id = branch_project_id.ok_or(StorageError::NotFound)?;
            if branch_project_id == project_id {
                return Err(StorageError::Conflict);
            }
            let source_file_id = selected_source_file(transaction, project_id)?;

            let source_file_count: i64 = transaction.query_row(
                "SELECT count(*) FROM project_file WHERE project_id = ?1",
                [&branch_project_id],
                |row| row.get(0),
            )?;
            if source_file_count != 1 {
                return Err(StorageError::Conflict);
            }
            let branch_has_release_track: bool = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM release_track WHERE project_id = ?1)",
                [&branch_project_id],
                |row| row.get(0),
            )?;
            let branch_has_picks: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM project_version_selection WHERE project_id = ?1
                )",
                [&branch_project_id],
                |row| row.get(0),
            )?;
            if branch_has_release_track || branch_has_picks {
                return Err(StorageError::Conflict);
            }
            branch_file_is_unedited(transaction, branch_project_file_id)?;

            let duplicate: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM release_track_version
                    WHERE release_track_id = ?1 AND project_file_id = ?2
                )",
                rusqlite::params![track_id, branch_project_file_id],
                |row| row.get(0),
            )?;
            if duplicate {
                return Err(StorageError::Conflict);
            }
            let current_version_count: i64 = transaction.query_row(
                "SELECT count(*) FROM release_track_version WHERE release_track_id = ?1",
                [&track_id],
                |row| row.get(0),
            )?;
            if current_version_count < 0
                || current_version_count as usize >= MAX_PROJECT_VERSION_IDS
            {
                return Err(StorageError::Conflict);
            }

            copy_editable_state(transaction, &source_file_id, branch_project_file_id)?;
            transaction.execute(
                "UPDATE project_file SET project_id = ?1 WHERE id = ?2",
                rusqlite::params![project_id, branch_project_file_id],
            )?;
            transaction.execute(
                "DELETE FROM project WHERE id = ?1
                 AND NOT EXISTS (SELECT 1 FROM project_file WHERE project_id = ?1)",
                [&branch_project_id],
            )?;
            transaction.execute(
                "INSERT INTO release_track_version
                    (release_track_id, project_file_id, is_selected, created_at_ms)
                 VALUES (?1, ?2, 0, ?3)",
                rusqlite::params![track_id, branch_project_file_id, now_ms],
            )?;
            transaction.execute(
                "UPDATE \"release\" SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })?;
        self.list_release_track_versions(release_id, project_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ReleaseKind, migrations::MIGRATIONS};
    use std::path::PathBuf;

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-storage-versions-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("version test directory");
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

    #[test]
    fn project_version_picks_survive_database_reopen() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "persistent-file");
        database
            .connection
            .execute(
                "INSERT INTO exported_audio
                    (id, display_filename, format, byte_size, modified_at_ns,
                     created_at_ms, updated_at_ms)
                 VALUES ('persistent-audio', 'persistent.wav', 'wav', 1, 1, 1, 1)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO export_association
                    (id, project_file_id, exported_audio_id, state, score,
                     algorithm_version, evidence_json, created_at_ms, updated_at_ms)
                 VALUES ('persistent-association', 'persistent-file', 'persistent-audio',
                         'suggested', 50, 'test', '{}', 1, 1)",
                [],
            )
            .unwrap();

        let saved = database
            .set_project_version_picks(
                "persistent-file",
                Some("persistent-file"),
                Some("persistent-association"),
                42,
            )
            .unwrap();
        assert_eq!(saved.updated_at_ms, Some(42));
        drop(database);

        let reopened = Database::open(directory.path()).unwrap();
        let loaded = reopened
            .get_project_version_picks("persistent-file")
            .unwrap();
        assert_eq!(
            loaded.current_project_file_id.as_deref(),
            Some("persistent-file")
        );
        assert_eq!(
            loaded.final_export_association_id.as_deref(),
            Some("persistent-association")
        );
        assert_eq!(loaded.updated_at_ms, Some(42));
    }

    #[test]
    fn project_picks_and_album_versions_are_independent_and_branch_state_is_copied() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "source-file");
        insert_project_file(&database, "branch-file");
        let source_release = database.create_release("EP", ReleaseKind::Ep, 10).unwrap();
        let other_release = database
            .create_release("Compilation", ReleaseKind::Collection, 11)
            .unwrap();
        database
            .add_project_to_release(&source_release.id, "source-file", 12)
            .unwrap();
        database
            .add_project_to_release(&other_release.id, "source-file", 13)
            .unwrap();

        database
            .connection
            .execute(
                "INSERT INTO project_board_state
                    (project_file_id, workflow_stage_id, progress_percent, rating,
                     priority, is_favorite, disposition, archived_at_ms)
                 VALUES ('source-file', 'ws_finished', 100, 5, 'high', 1, 'normal', NULL)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO project_note
                    (project_file_id, title, body, plain_text, document_version, updated_at_ms)
                 VALUES ('source-file', 'Main', 'Keep this', 'Main Keep this', 1, 20)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO project_note_revision
                    (id, project_file_id, revision_number, title, body, plain_text,
                     document_version, created_at_ms)
                 VALUES ('source-note-rev', 'source-file', 1, 'Main', 'Keep this',
                         'Main Keep this', 1, 20)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO tag (id, display_name, normalized_name)
                 VALUES ('tag-house', 'House', 'house')",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO project_file_tag (project_file_id, tag_id)
                 VALUES ('source-file', 'tag-house')",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO project_task
                    (id, project_file_id, title, notes, rank_key, created_at_ms, updated_at_ms)
                 VALUES ('source-task', 'source-file', 'Mix', 'Keep notes', 0, 20, 20)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO journal_entry
                    (id, project_file_id, occurred_at_ms, body, plain_text, document_version,
                     created_at_ms, updated_at_ms)
                 VALUES ('source-entry', 'source-file', 21, 'First', 'First', 1, 21, 21)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO journal_entry_revision
                    (id, journal_entry_id, revision_number, body, plain_text,
                     occurred_at_ms, created_at_ms)
                 VALUES ('source-entry-rev', 'source-entry', 1, 'First', 'First', 21, 21)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO activity_event
                    (id, project_file_id, event_type, occurred_at_ms, actor, payload_json)
                 VALUES ('source-event', 'source-file', 'discovered', 21, 'scanner', '{}')",
                [],
            )
            .unwrap();
        let root = database
            .add_scan_root("Versions", "C:\\Synthetic\\VersionRoot")
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO file_location
                    (id, project_file_id, scan_root_id, detached_scan_root_id,
                     normalized_path, relative_path, byte_size, modified_at_ms,
                     presence, created_at_ms, updated_at_ms)
                 VALUES ('branch-location', 'branch-file', ?1, NULL, 'branch.flp',
                         'branch.flp', 1, 1, 'present', 1, 1)",
                [&root.id],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO exported_audio
                    (id, display_filename, format, byte_size, modified_at_ns,
                     created_at_ms, updated_at_ms)
                 VALUES ('final-audio', 'final.wav', 'wav', 1, 1, 1, 1)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO export_association
                    (id, project_file_id, exported_audio_id, state, score,
                     algorithm_version, evidence_json, created_at_ms, updated_at_ms)
                 VALUES ('final-association', 'source-file', 'final-audio', 'suggested',
                         50, 'test', '{}', 1, 1)",
                [],
            )
            .unwrap();

        let picks = database
            .set_project_version_picks("source-file", Some("source-file"), None, 22)
            .unwrap();
        assert_eq!(
            picks.current_project_file_id.as_deref(),
            Some("source-file")
        );
        assert_eq!(picks.final_export_association_id, None);

        let track = database
            .list_release_tracks(&source_release.id)
            .unwrap()
            .tracks
            .remove(0);
        let branch_versions = database
            .branch_release_version(&source_release.id, "source-file", "branch-file", 23)
            .unwrap();
        assert_eq!(branch_versions.len(), 2);
        assert!(
            branch_versions
                .iter()
                .any(|version| { version.project_file_id == "source-file" && version.selected })
        );
        assert!(
            branch_versions
                .iter()
                .any(|version| { version.project_file_id == "branch-file" && !version.selected })
        );

        let source_track = database
            .list_release_tracks(&source_release.id)
            .unwrap()
            .tracks
            .remove(0);
        assert_eq!(source_track.id, track.id);
        assert_eq!(source_track.rank_key, track.rank_key);
        assert_eq!(
            source_track.selected_project_file_id.as_deref(),
            Some("source-file")
        );
        assert_eq!(source_track.version_count, 2);
        let other_track = database
            .list_release_tracks(&other_release.id)
            .unwrap()
            .tracks
            .remove(0);
        assert_eq!(other_track.version_count, 1);
        assert_eq!(
            other_track.selected_project_file_id.as_deref(),
            Some("source-file")
        );

        let branch_project_id: String = database
            .connection
            .query_row(
                "SELECT project_id FROM project_file WHERE id = 'branch-file'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(branch_project_id, "source-file");
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM project_board_state
                     WHERE project_file_id = 'branch-file' AND workflow_stage_id = 'ws_finished'
                       AND progress_percent = 100 AND rating = 5 AND priority = 'high'
                       AND is_favorite = 1 AND archived_at_ms IS NULL",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT body FROM project_note WHERE project_file_id = 'branch-file'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .unwrap(),
            "Keep this"
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM project_note_revision
                     WHERE project_file_id = 'branch-file' AND revision_number = 1",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM project_task WHERE project_file_id = 'branch-file'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM project_file_tag WHERE project_file_id = 'branch-file'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM journal_entry_revision AS jr
                     JOIN journal_entry AS je ON je.id = jr.journal_entry_id
                     WHERE je.project_file_id = 'branch-file' AND jr.revision_number = 1",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM activity_event WHERE project_file_id = 'source-file'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM activity_event WHERE project_file_id = 'branch-file'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            0
        );

        let updated_picks = database
            .set_project_version_picks(
                "source-file",
                Some("branch-file"),
                Some("final-association"),
                25,
            )
            .unwrap();
        assert_eq!(
            updated_picks.current_project_file_id.as_deref(),
            Some("branch-file")
        );
        assert_eq!(
            updated_picks.final_export_association_id.as_deref(),
            Some("final-association")
        );
        let selected_track = database
            .list_release_tracks(&source_release.id)
            .unwrap()
            .tracks
            .remove(0);
        assert!(selected_track.ready);
        assert_eq!(
            selected_track.selected_project_file_id.as_deref(),
            Some("source-file")
        );
        database
            .set_release_track_version(&source_release.id, "source-file", Some("branch-file"), 26)
            .unwrap();
        assert_eq!(
            database
                .list_release_tracks(&source_release.id)
                .unwrap()
                .tracks[0]
                .selected_project_file_id
                .as_deref(),
            Some("branch-file")
        );
        assert_eq!(
            database
                .list_release_tracks(&other_release.id)
                .unwrap()
                .tracks[0]
                .selected_project_file_id
                .as_deref(),
            Some("source-file")
        );
        assert_eq!(
            database
                .get_project_version_picks("source-file")
                .unwrap()
                .current_project_file_id
                .as_deref(),
            Some("branch-file")
        );
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT project_file_id FROM export_association WHERE id = 'final-association'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .unwrap(),
            "source-file"
        );
    }

    #[test]
    fn migration_034_preserves_project_and_release_identity_and_file_aliases() {
        let directory = TestDirectory::new();
        // Explicitly stop at migration 033 so the 034 backfill below is the
        // upgrade under test, independent of later migrations.
        let old = Database::open_with_migrations(directory.path(), &MIGRATIONS[..33]).unwrap();
        insert_project_file(&old, "legacy-file");
        old.connection
            .execute(
                "INSERT INTO file_location
                    (id, project_file_id, scan_root_id, detached_scan_root_id,
                     normalized_path, relative_path, byte_size, modified_at_ms,
                     presence, created_at_ms, updated_at_ms)
                 VALUES
                    ('alias-a', 'legacy-file', NULL, 'detached-root-a', 'a.flp', 'a.flp',
                     1, 1, 'present', 1, 1),
                    ('alias-b', 'legacy-file', NULL, 'detached-root-b', 'b.flp', 'b.flp',
                     1, 1, 'present', 1, 1)",
                [],
            )
            .unwrap();
        let release_id = "legacy-release";
        old.connection
            .execute(
                "INSERT INTO \"release\"
                    (id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms)
                 VALUES (?1, 'Legacy', 'album', '', NULL, 10, 10)",
                [release_id],
            )
            .unwrap();
        old.connection
            .execute(
                "INSERT INTO release_track
                    (id, release_id, project_id, rank_key, created_at_ms, updated_at_ms)
                 VALUES ('legacy-track', ?1, 'legacy-file', 7, 11, 11)",
                [release_id],
            )
            .unwrap();
        drop(old);

        let upgraded = Database::open(directory.path()).unwrap();
        assert_eq!(upgraded.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            upgraded
                .connection
                .query_row(
                    "SELECT project_id FROM project_file WHERE id = 'legacy-file'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .unwrap(),
            "legacy-file"
        );
        let upgraded_track = upgraded.list_release_tracks(release_id).unwrap().tracks[0].clone();
        assert_eq!(upgraded_track.id, "legacy-track");
        assert_eq!(upgraded_track.rank_key, 7);
        assert_eq!(upgraded_track.version_count, 1);
        assert_eq!(
            upgraded_track.selected_project_file_id.as_deref(),
            Some("legacy-file")
        );
        assert_eq!(
            upgraded
                .connection
                .query_row(
                    "SELECT count(*) FROM file_location WHERE project_file_id = 'legacy-file'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            2
        );
    }
}
