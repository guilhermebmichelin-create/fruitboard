//! Board workflow state (migration 012 minimal slice).
//!
//! `workflow_stage` holds the five seeded sequencer lanes. Manual
//! stage/progress live in `project_board_state`, keyed by `project_file_id`
//! (the smallest honest identity the shipped schema owns for a discovered
//! file). Extracted facts stay in immutable `metadata_snapshot` payloads;
//! this module only reads two display scalars (base tempo, FL time counter)
//! for the Board cards and never writes them.

use crate::{Database, Result, StorageError};
use serde::{Deserialize, Serialize};

pub const BOARD_STAGE_IDEA: &str = "ws_idea";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowStage {
    pub id: String,
    pub name: String,
    pub rank_key: i64,
    pub built_in_key: String,
    pub is_terminal: bool,
    pub is_archived_stage: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardEntry {
    pub location_id: String,
    pub project_file_id: String,
    pub scan_root_id: String,
    pub root_display_name: String,
    pub root_canonical_path: String,
    pub relative_path: String,
    pub file_name: String,
    pub byte_size: u64,
    pub modified_at_ns: i64,
    pub presence: String,
    pub stage_id: String,
    pub progress_percent: Option<i64>,
    pub bpm: Option<f64>,
    pub fl_time_ms: Option<i64>,
}

fn stage_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorkflowStage> {
    Ok(WorkflowStage {
        id: row.get(0)?,
        name: row.get(1)?,
        rank_key: row.get(2)?,
        built_in_key: row.get(3)?,
        is_terminal: row.get::<_, i64>(4)? == 1,
        is_archived_stage: row.get::<_, i64>(5)? == 1,
    })
}

fn file_name_of(relative_path: &str) -> String {
    relative_path
        .rsplit(['\\', '/'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(relative_path)
        .to_owned()
}

impl Database {
    pub fn list_workflow_stages(&self) -> Result<Vec<WorkflowStage>> {
        let mut statement = self.connection.prepare(
            "SELECT id, name, rank_key, built_in_key, is_terminal, is_archived_stage
             FROM workflow_stage ORDER BY rank_key, id",
        )?;
        let stages = statement
            .query_map([], stage_from_row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(stages)
    }

    fn require_project_file(
        connection: &rusqlite::Connection,
        project_file_id: &str,
    ) -> Result<()> {
        if project_file_id.is_empty() || project_file_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        let exists: i64 = connection.query_row(
            "SELECT count(*) FROM project_file WHERE id = ?1",
            [project_file_id],
            |row| row.get(0),
        )?;
        if exists == 1 {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    fn require_stage(connection: &rusqlite::Connection, stage_id: &str) -> Result<()> {
        if stage_id.is_empty() || stage_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        let exists: i64 = connection.query_row(
            "SELECT count(*) FROM workflow_stage WHERE id = ?1",
            [stage_id],
            |row| row.get(0),
        )?;
        if exists == 1 {
            Ok(())
        } else {
            Err(StorageError::NotFound)
        }
    }

    pub fn set_project_stage(&mut self, project_file_id: &str, stage_id: &str) -> Result<()> {
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            Self::require_stage(transaction, stage_id)?;
            transaction.execute(
                "INSERT INTO project_board_state (project_file_id, workflow_stage_id)
                 VALUES (?1, ?2)
                 ON CONFLICT (project_file_id)
                 DO UPDATE SET workflow_stage_id = excluded.workflow_stage_id",
                rusqlite::params![project_file_id, stage_id],
            )?;
            Ok(())
        })
    }

    pub fn set_project_progress(
        &mut self,
        project_file_id: &str,
        progress_percent: Option<i64>,
    ) -> Result<()> {
        if let Some(value) = progress_percent
            && !(0..=100).contains(&value)
        {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            transaction.execute(
                "INSERT INTO project_board_state
                     (project_file_id, workflow_stage_id, progress_percent)
                 VALUES (?1,
                         COALESCE((SELECT workflow_stage_id FROM project_board_state
                                   WHERE project_file_id = ?1), 'ws_idea'),
                         ?2)
                 ON CONFLICT (project_file_id)
                 DO UPDATE SET progress_percent = excluded.progress_percent",
                rusqlite::params![project_file_id, progress_percent],
            )?;
            // The default stage must exist; a tampered ledger fails closed.
            Self::require_stage(
                transaction,
                &transaction.query_row(
                    "SELECT workflow_stage_id FROM project_board_state WHERE project_file_id = ?1",
                    [project_file_id],
                    |row| row.get::<_, String>(0),
                )?,
            )?;
            Ok(())
        })
    }

    pub fn get_project_board_state(&self, project_file_id: &str) -> Result<(String, Option<i64>)> {
        let (stage, progress): (Option<String>, Option<i64>) = self
            .connection
            .query_row(
                "SELECT workflow_stage_id, progress_percent FROM project_board_state
                 WHERE project_file_id = ?1",
                [project_file_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })?;
        Ok((
            stage.unwrap_or_else(|| BOARD_STAGE_IDEA.to_owned()),
            progress,
        ))
    }

    /// Board read model: every tracked location (present and missing), with
    /// its file-level manual stage/progress (defaulting to ideia) and the
    /// current snapshot's display scalars when available. Detached history
    /// (root removed) is excluded, mirroring the Library per-root read model.
    pub fn list_board_entries(&self) -> Result<Vec<BoardEntry>> {
        let mut statement = self.connection.prepare(
            "SELECT fl.id, fl.project_file_id, fl.scan_root_id,
                    sr.display_name, sr.canonical_path,
                    fl.relative_path, fl.byte_size, fl.modified_at_ns, fl.presence,
                    COALESCE(bs.workflow_stage_id, 'ws_idea'),
                    bs.progress_percent,
                    json_extract(ms.payload_json, '$.baseTempoBpm.value'),
                    json_extract(ms.payload_json, '$.flStudioTimeSpentMs.value')
             FROM file_location AS fl
             JOIN scan_root AS sr ON sr.id = fl.scan_root_id
             JOIN project_file AS pf ON pf.id = fl.project_file_id
             LEFT JOIN project_board_state AS bs ON bs.project_file_id = fl.project_file_id
             LEFT JOIN metadata_snapshot AS ms ON ms.id = pf.current_metadata_snapshot_id
             WHERE fl.scan_root_id IS NOT NULL
             ORDER BY fl.relative_path COLLATE BINARY, fl.id",
        )?;
        let rows = statement.query_map([], |row| {
            let relative_path: String = row.get(5)?;
            Ok(BoardEntry {
                location_id: row.get(0)?,
                project_file_id: row.get(1)?,
                scan_root_id: row.get(2)?,
                root_display_name: row.get(3)?,
                root_canonical_path: row.get(4)?,
                file_name: file_name_of(&relative_path),
                relative_path,
                byte_size: row.get::<_, i64>(6).map(|value| value as u64)?,
                modified_at_ns: row.get(7)?,
                presence: row.get(8)?,
                stage_id: row.get(9)?,
                progress_percent: row.get(10)?,
                bpm: row.get::<_, Option<f64>>(11)?,
                fl_time_ms: row.get::<_, Option<i64>>(12)?,
            })
        })?;
        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }
        Ok(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScanKind;
    use crate::publication::ScanObservation;
    use std::path::{Path, PathBuf};

    struct BoardTestDirectory(PathBuf);
    impl BoardTestDirectory {
        fn new() -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-board-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for BoardTestDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn v1_key(path: &str) -> String {
        let segments = path
            .replace('\\', "/")
            .split('/')
            .map(|segment| format!("i:{segment}"))
            .collect::<Vec<_>>();
        format!("v1:{}", segments.join("/"))
    }

    fn stage_scan(database: &mut Database, root_id: &str, files: &[(&str, u64, i64)]) {
        database.begin_scan_session("board-session", 1).unwrap();
        database.enqueue_scan(root_id, ScanKind::Manual, 2).unwrap();
        let lease = database
            .lease_next_scan("board-session", 3, 100)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                4,
            )
            .unwrap();
        let observations = files
            .iter()
            .map(|(path, size, modified)| ScanObservation {
                locator_key: v1_key(path),
                relative_path: (*path).to_owned(),
                byte_size: *size,
                modified_at_ns: *modified as i128,
                identity: None,
            })
            .collect::<Vec<_>>();
        database
            .stage_scan_observations(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                5,
                &observations,
            )
            .unwrap();
        database
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                6,
            )
            .unwrap();
    }

    #[test]
    fn seeds_five_stable_stages_idempotently() {
        let directory = BoardTestDirectory::new();
        let database = Database::open(directory.path()).unwrap();
        let stages = database.list_workflow_stages().unwrap();
        assert_eq!(stages.len(), 5);
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.id.as_str())
                .collect::<Vec<_>>(),
            vec![
                "ws_idea",
                "ws_sketch",
                "ws_arrangement",
                "ws_mix",
                "ws_finished"
            ]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.name.as_str())
                .collect::<Vec<_>>(),
            vec!["ideia", "esboço", "arranjo", "mix", "finalizada"]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.rank_key)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.built_in_key.as_str())
                .collect::<Vec<_>>(),
            vec!["idea", "sketch", "arrangement", "mix", "finished"]
        );
        assert_eq!(
            stages
                .iter()
                .map(|stage| stage.is_terminal)
                .collect::<Vec<_>>(),
            vec![false, false, false, false, true]
        );
        assert!(stages.iter().all(|stage| !stage.is_archived_stage));
        // Re-running the seed inserts must not duplicate rows.
        database
            .connection
            .execute(
                "INSERT OR IGNORE INTO workflow_stage
                    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                 VALUES ('ws_idea', 'ideia', 0, 'idea', 0, 0)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT OR IGNORE INTO workflow_stage
                    (id, name, rank_key, built_in_key, is_terminal, is_archived_stage)
                 VALUES ('ws_finished', 'finalizada', 4, 'finished', 1, 0)",
                [],
            )
            .unwrap();
        assert_eq!(database.list_workflow_stages().unwrap().len(), 5);
    }

    #[test]
    fn upgrades_v11_to_v12_preserving_rows_and_seeding_stages() {
        use crate::migrations::MIGRATIONS;
        let directory = BoardTestDirectory::new();
        {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..11]).unwrap();
            fixture.set_startup_view(crate::StartupView::Board).unwrap();
            fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
        }
        let database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(database.startup_view().unwrap(), crate::StartupView::Board);
        assert_eq!(database.list_scan_roots().unwrap().len(), 1);
        assert_eq!(database.list_workflow_stages().unwrap().len(), 5);
    }

    #[test]
    fn board_defaults_to_idea_and_validates_stage_progress_and_keys() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);

        let entries = database.list_board_entries().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].stage_id, "ws_idea");
        assert_eq!(entries[0].progress_percent, None);
        assert_eq!(entries[0].presence, "present");
        assert_eq!(entries[0].file_name, "song.flp");

        let project_file_id = entries[0].project_file_id.clone();
        database
            .set_project_stage(&project_file_id, "ws_mix")
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), None)
        );
        database
            .set_project_progress(&project_file_id, Some(40))
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_mix".to_owned(), Some(40))
        );
        // Advancing the stage preserves the manual progress.
        database
            .set_project_stage(&project_file_id, "ws_finished")
            .unwrap();
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_finished".to_owned(), Some(40))
        );

        // Progress bounds are rejected; invalid keys are not found.
        assert!(matches!(
            database.set_project_progress(&project_file_id, Some(101)),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_progress(&project_file_id, Some(-1)),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.set_project_stage(&project_file_id, "ws_unknown"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_stage("missing-file", "ws_idea"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.set_project_progress("missing-file", Some(10)),
            Err(StorageError::NotFound)
        ));
        // The rejected writes left the committed state untouched.
        assert_eq!(
            database.get_project_board_state(&project_file_id).unwrap(),
            ("ws_finished".to_owned(), Some(40))
        );
    }

    #[test]
    fn board_stage_reference_is_restrict_and_file_cascade_cleans_state() {
        let directory = BoardTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(&mut database, &root.id, &[("song.flp", 10, 10)]);
        let project_file_id = database.list_board_entries().unwrap()[0]
            .project_file_id
            .clone();
        database
            .set_project_stage(&project_file_id, "ws_mix")
            .unwrap();
        // A referenced stage cannot be deleted without a replacement.
        assert!(
            database
                .connection
                .execute("DELETE FROM workflow_stage WHERE id = 'ws_mix'", [])
                .is_err()
        );
        // Removing the file cascades its manual cell (locations reference the
        // file, so they are removed first, mirroring the committed teardown).
        database
            .connection
            .execute(
                "DELETE FROM file_location WHERE project_file_id = ?1",
                [&project_file_id],
            )
            .unwrap();
        database
            .connection
            .execute("DELETE FROM project_file WHERE id = ?1", [&project_file_id])
            .unwrap();
        assert!(matches!(
            database.get_project_board_state(&project_file_id),
            Err(StorageError::NotFound)
        ));
    }
}
