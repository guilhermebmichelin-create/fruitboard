//! Timestamped per-project journal with revision behavior (migration 015).
//!
//! A journal entry carries its own journal timestamp (`occurred_at_ms`, the
//! date the entry is about) separately from the row's created time
//! (`created_at_ms`), following DATA_MODEL.md "Project management". Every
//! content-changing edit appends a `journal_entry_revision` row, so earlier
//! versions stay readable; the entry row always mirrors the latest revision.
//!
//! Entries are keyed by `project_file_id` (the same interim keying as
//! `project_board_state`), because the Phase 4 logical `project` entity does
//! not exist yet. Rescans publish the same `project_file` row and never write
//! these tables, so entries survive rescans and restarts; deleting the file
//! row cascades its entries and their revisions. Document version 1 is plain
//! text only: no markup is stored or rendered.

use crate::{Database, Result, StorageError};
use serde::{Deserialize, Serialize};

/// Bounds for the v1 plain-text journal body (migration 015). The SQL checks
/// repeat them so a tampered writer cannot store more than the desktop
/// command and the client accept.
pub const MAX_JOURNAL_BODY_CHARS: usize = 20_000;
/// Document version 1: plain-text body, no markup.
pub const JOURNAL_DOCUMENT_VERSION: i64 = 1;
/// Hard ceiling for journal entries returned from one per-project list. The
/// response also reports the exact total, so a capped page never looks
/// complete.
pub const MAX_JOURNAL_ENTRIES_PER_LIST: i64 = 500;
/// Hard ceiling for revisions returned from one entry-history read, with the
/// same exact-total reporting as the entry list.
pub const MAX_JOURNAL_REVISIONS_PER_READ: i64 = 500;

/// One timestamped journal entry for a project file (migration 015).
///
/// `occurred_at_ms` is the journal timestamp (the date the entry is about,
/// editable); `created_at_ms` is the row's creation instant (immutable) and
/// `updated_at_ms` advances on every content revision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub id: String,
    pub project_file_id: String,
    pub occurred_at_ms: i64,
    pub body: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// One preserved version of a journal entry, including the initial creation
/// as revision 1. The latest revision always matches the entry row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalRevision {
    pub id: String,
    pub journal_entry_id: String,
    pub revision_number: i64,
    pub body: String,
    pub occurred_at_ms: i64,
    pub created_at_ms: i64,
}

/// Bounded per-project entry list with an exact total.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalList {
    pub entries: Vec<JournalEntry>,
    pub total_entries: i64,
    pub truncated: bool,
}

/// One entry with its full revision history, oldest first.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalHistory {
    pub entry: JournalEntry,
    pub revisions: Vec<JournalRevision>,
    pub total_revisions: i64,
    pub truncated: bool,
}

fn entry_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<JournalEntry> {
    Ok(JournalEntry {
        id: row.get(0)?,
        project_file_id: row.get(1)?,
        occurred_at_ms: row.get(2)?,
        body: row.get(3)?,
        created_at_ms: row.get(4)?,
        updated_at_ms: row.get(5)?,
    })
}

fn revision_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<JournalRevision> {
    Ok(JournalRevision {
        id: row.get(0)?,
        journal_entry_id: row.get(1)?,
        revision_number: row.get(2)?,
        body: row.get(3)?,
        occurred_at_ms: row.get(4)?,
        created_at_ms: row.get(5)?,
    })
}

fn validate_journal_body(body: &str) -> Result<()> {
    if body.contains('\0')
        || body.chars().count() > MAX_JOURNAL_BODY_CHARS
        || body.trim().is_empty()
    {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn validate_journal_timestamps(occurred_at_ms: i64, now_ms: i64) -> Result<()> {
    if occurred_at_ms < 0 || now_ms < 0 {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

impl Database {
    fn require_journal_entry(
        connection: &rusqlite::Connection,
        entry_id: &str,
    ) -> Result<JournalEntry> {
        if entry_id.is_empty() || entry_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        connection
            .query_row(
                "SELECT id, project_file_id, occurred_at_ms, body, created_at_ms, updated_at_ms
                 FROM journal_entry WHERE id = ?1",
                [entry_id],
                entry_from_row,
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })
    }

    /// Create one journal entry for a project file, recording revision 1.
    /// `now_ms` supplies both `created_at_ms` and the initial `updated_at_ms`.
    pub fn create_journal_entry(
        &mut self,
        project_file_id: &str,
        occurred_at_ms: i64,
        body: &str,
        now_ms: i64,
    ) -> Result<JournalEntry> {
        validate_journal_body(body)?;
        validate_journal_timestamps(occurred_at_ms, now_ms)?;
        self.transaction(|transaction| {
            Self::require_project_file(transaction, project_file_id)?;
            let entry = JournalEntry {
                id: uuid::Uuid::now_v7().to_string(),
                project_file_id: project_file_id.to_owned(),
                occurred_at_ms,
                body: body.to_owned(),
                created_at_ms: now_ms,
                updated_at_ms: now_ms,
            };
            transaction.execute(
                "INSERT INTO journal_entry
                     (id, project_file_id, occurred_at_ms, body, plain_text,
                      document_version, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, ?6)",
                rusqlite::params![
                    entry.id,
                    entry.project_file_id,
                    entry.occurred_at_ms,
                    entry.body,
                    JOURNAL_DOCUMENT_VERSION,
                    entry.created_at_ms,
                ],
            )?;
            transaction.execute(
                "INSERT INTO journal_entry_revision
                     (id, journal_entry_id, revision_number, body, plain_text,
                      occurred_at_ms, created_at_ms)
                 VALUES (?1, ?2, 1, ?3, ?3, ?4, ?5)",
                rusqlite::params![
                    uuid::Uuid::now_v7().to_string(),
                    entry.id,
                    entry.body,
                    entry.occurred_at_ms,
                    entry.created_at_ms,
                ],
            )?;
            Ok(entry)
        })
    }

    /// The bounded per-project entry list, ordered by journal timestamp
    /// (then entry ID for determinism). Unknown files are `NotFound`, so an
    /// empty journal and a missing project stay distinguishable.
    pub fn list_journal_entries(&self, project_file_id: &str) -> Result<JournalList> {
        Self::require_project_file(&self.connection, project_file_id)?;
        let total_entries: i64 = self.connection.query_row(
            "SELECT count(*) FROM journal_entry WHERE project_file_id = ?1",
            [project_file_id],
            |row| row.get(0),
        )?;
        let mut statement = self.connection.prepare(
            "SELECT id, project_file_id, occurred_at_ms, body, created_at_ms, updated_at_ms
             FROM journal_entry
             WHERE project_file_id = ?1
             ORDER BY occurred_at_ms, id
             LIMIT ?2",
        )?;
        let entries = statement
            .query_map(
                rusqlite::params![project_file_id, MAX_JOURNAL_ENTRIES_PER_LIST],
                entry_from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(JournalList {
            truncated: total_entries > entries.len() as i64,
            total_entries,
            entries,
        })
    }

    /// The current state of one journal entry. Unknown IDs are `NotFound`.
    pub fn get_journal_entry(&self, entry_id: &str) -> Result<JournalEntry> {
        Self::require_journal_entry(&self.connection, entry_id)
    }

    /// Replace an entry's journal timestamp and/or body, appending a revision.
    ///
    /// The row's `created_at_ms` never changes; `updated_at_ms` advances to
    /// `now_ms` and the new content becomes the next revision. Saving the
    /// identical timestamp and body is a no-op: the entry (and its history)
    /// is returned unchanged so repeated saves do not pollute revisions.
    pub fn update_journal_entry(
        &mut self,
        entry_id: &str,
        occurred_at_ms: i64,
        body: &str,
        now_ms: i64,
    ) -> Result<JournalEntry> {
        validate_journal_body(body)?;
        validate_journal_timestamps(occurred_at_ms, now_ms)?;
        self.transaction(|transaction| {
            let current = Self::require_journal_entry(transaction, entry_id)?;
            if current.occurred_at_ms == occurred_at_ms && current.body == body {
                return Ok(current);
            }
            let next_number: Option<i64> = transaction.query_row(
                "SELECT max(revision_number) FROM journal_entry_revision
                 WHERE journal_entry_id = ?1",
                [entry_id],
                |row| row.get(0),
            )?;
            let next_number = next_number.unwrap_or(0) + 1;
            transaction.execute(
                "INSERT INTO journal_entry_revision
                     (id, journal_entry_id, revision_number, body, plain_text,
                      occurred_at_ms, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6)",
                rusqlite::params![
                    uuid::Uuid::now_v7().to_string(),
                    entry_id,
                    next_number,
                    body,
                    occurred_at_ms,
                    now_ms,
                ],
            )?;
            transaction.execute(
                "UPDATE journal_entry
                 SET occurred_at_ms = ?1, body = ?2, plain_text = ?2, updated_at_ms = ?3
                 WHERE id = ?4",
                rusqlite::params![occurred_at_ms, body, now_ms, entry_id],
            )?;
            Ok(JournalEntry {
                id: current.id,
                project_file_id: current.project_file_id,
                occurred_at_ms,
                body: body.to_owned(),
                created_at_ms: current.created_at_ms,
                updated_at_ms: now_ms,
            })
        })
    }

    /// One entry with its revision history, oldest first. The latest revision
    /// always matches the entry row. Unknown IDs are `NotFound`.
    pub fn journal_history(&self, entry_id: &str) -> Result<JournalHistory> {
        let entry = Self::require_journal_entry(&self.connection, entry_id)?;
        let total_revisions: i64 = self.connection.query_row(
            "SELECT count(*) FROM journal_entry_revision WHERE journal_entry_id = ?1",
            [entry_id],
            |row| row.get(0),
        )?;
        let mut statement = self.connection.prepare(
            "SELECT id, journal_entry_id, revision_number, body, occurred_at_ms, created_at_ms
             FROM journal_entry_revision
             WHERE journal_entry_id = ?1
             ORDER BY revision_number DESC
             LIMIT ?2",
        )?;
        let mut revisions = statement
            .query_map(
                rusqlite::params![entry_id, MAX_JOURNAL_REVISIONS_PER_READ],
                revision_from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        revisions.reverse();
        Ok(JournalHistory {
            entry,
            truncated: total_revisions > revisions.len() as i64,
            total_revisions,
            revisions,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScanKind;
    use crate::publication::ScanObservation;
    use std::path::{Path, PathBuf};

    struct JournalTestDirectory(PathBuf);
    impl JournalTestDirectory {
        fn new() -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-journal-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for JournalTestDirectory {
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

    fn stage_scan(
        database: &mut Database,
        session_id: &str,
        root_id: &str,
        files: &[(&str, u64, i64)],
        base_ms: i64,
    ) {
        database.begin_scan_session(session_id, base_ms).unwrap();
        database
            .enqueue_scan(root_id, ScanKind::Manual, base_ms + 1)
            .unwrap();
        let lease = database
            .lease_next_scan(session_id, base_ms + 2, base_ms + 100)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                base_ms + 3,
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
                base_ms + 4,
                &observations,
            )
            .unwrap();
        database
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                base_ms + 5,
            )
            .unwrap();
    }

    fn seeded_project_file(database: &mut Database) -> (String, String) {
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(
            database,
            "journal-session",
            &root.id,
            &[("song.flp", 10, 10)],
            1,
        );
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        (root.id, project_file_id)
    }

    #[test]
    fn journal_creates_lists_and_separates_occurred_from_created_time() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);

        // A known file with no entries lists empty without truncation.
        let empty = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(empty.entries.len(), 0);
        assert_eq!(empty.total_entries, 0);
        assert!(!empty.truncated);

        // occurred_at_ms (the journal date) is independent of created_at_ms.
        let first = database
            .create_journal_entry(
                &project_file_id,
                1_700_000_000_000,
                "First sketch.",
                1_700_000_100_000,
            )
            .unwrap();
        let second = database
            .create_journal_entry(
                &project_file_id,
                1_699_000_000_000,
                "Older idea, logged later.",
                1_700_000_200_000,
            )
            .unwrap();
        assert_ne!(first.id, second.id);
        assert_eq!(first.created_at_ms, 1_700_000_100_000);
        assert_eq!(first.updated_at_ms, 1_700_000_100_000);

        // The list orders by journal timestamp, not by creation order.
        let list = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(list.total_entries, 2);
        assert!(!list.truncated);
        assert_eq!(list.entries[0].id, second.id);
        assert_eq!(list.entries[1].id, first.id);

        // The single-entry read matches the list.
        assert_eq!(database.get_journal_entry(&first.id).unwrap(), first);

        // The derived plain text mirrors the v1 body.
        let plain_text: String = database
            .connection
            .query_row(
                "SELECT plain_text FROM journal_entry WHERE id = ?1",
                [&first.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(plain_text, "First sketch.");
        let version: i64 = database
            .connection
            .query_row(
                "SELECT document_version FROM journal_entry WHERE id = ?1",
                [&first.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(version, JOURNAL_DOCUMENT_VERSION);
    }

    #[test]
    fn journal_update_appends_revisions_and_preserves_created_time() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let entry = database
            .create_journal_entry(&project_file_id, 1_700_000_000_000, "Draft.", 10)
            .unwrap();

        // Creation records revision 1 with the initial content.
        let initial = database.journal_history(&entry.id).unwrap();
        assert_eq!(initial.entry, entry);
        assert_eq!(initial.total_revisions, 1);
        assert!(!initial.truncated);
        assert_eq!(initial.revisions.len(), 1);
        assert_eq!(initial.revisions[0].revision_number, 1);
        assert_eq!(initial.revisions[0].body, "Draft.");

        // An edit advances updated_at_ms, keeps created_at_ms, and appends.
        let edited = database
            .update_journal_entry(&entry.id, 1_700_000_050_000, "Draft, refined.", 20)
            .unwrap();
        assert_eq!(edited.id, entry.id);
        assert_eq!(edited.created_at_ms, 10);
        assert_eq!(edited.updated_at_ms, 20);
        assert_eq!(edited.occurred_at_ms, 1_700_000_050_000);
        assert_eq!(edited.body, "Draft, refined.");

        let history = database.journal_history(&entry.id).unwrap();
        assert_eq!(history.entry, edited);
        assert_eq!(history.total_revisions, 2);
        assert_eq!(
            history
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(history.revisions[0].body, "Draft.");
        assert_eq!(history.revisions[1].body, "Draft, refined.");
        assert_eq!(history.revisions[1].occurred_at_ms, 1_700_000_050_000);

        // The latest revision always matches the entry row.
        let latest = history.revisions.last().unwrap();
        assert_eq!(latest.body, history.entry.body);
        assert_eq!(latest.occurred_at_ms, history.entry.occurred_at_ms);

        // Saving identical content is a no-op: no new revision, same stamp.
        let same = database
            .update_journal_entry(&entry.id, 1_700_000_050_000, "Draft, refined.", 30)
            .unwrap();
        assert_eq!(same, edited);
        assert_eq!(
            database.journal_history(&entry.id).unwrap().total_revisions,
            2
        );
    }

    #[test]
    fn journal_rejects_unknown_files_entries_and_invalid_input() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let entry = database
            .create_journal_entry(&project_file_id, 100, "Kept.", 10)
            .unwrap();

        assert!(matches!(
            database.list_journal_entries("missing-file"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.create_journal_entry("missing-file", 100, "Body.", 10),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.get_journal_entry("missing-entry"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.update_journal_entry("missing-entry", 100, "Body.", 10),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.journal_history("missing-entry"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.get_journal_entry(""),
            Err(StorageError::NotFound)
        ));

        // Oversize, NUL, blank, and negative stamps are rejected.
        assert!(matches!(
            database.create_journal_entry(
                &project_file_id,
                100,
                &"x".repeat(MAX_JOURNAL_BODY_CHARS + 1),
                10
            ),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.create_journal_entry(&project_file_id, 100, "has\0nul", 10),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.create_journal_entry(&project_file_id, 100, "   \n ", 10),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.create_journal_entry(&project_file_id, -1, "Body.", 10),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.create_journal_entry(&project_file_id, 100, "Body.", -1),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.update_journal_entry(&entry.id, 100, "", 11),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.update_journal_entry(&entry.id, -5, "Body.", 11),
            Err(StorageError::Conflict)
        ));
        // The exact bound is accepted.
        let at_bounds = database
            .create_journal_entry(
                &project_file_id,
                100,
                &"b".repeat(MAX_JOURNAL_BODY_CHARS),
                11,
            )
            .unwrap();
        assert_eq!(at_bounds.body.chars().count(), MAX_JOURNAL_BODY_CHARS);
        // Rejected writes never reached the tables.
        assert_eq!(
            database
                .list_journal_entries(&project_file_id)
                .unwrap()
                .total_entries,
            2
        );
    }

    #[test]
    fn journal_survives_restart_and_rescan_then_cascades_with_the_file() {
        let directory = JournalTestDirectory::new();
        let (root_id, project_file_id) = {
            let mut database = Database::open(directory.path()).unwrap();
            let ids = seeded_project_file(&mut database);
            database
                .create_journal_entry(&ids.1, 100, "Session notes.", 10)
                .unwrap();
            ids
        };

        // Restart keeps entries and their history.
        let mut database = Database::open(directory.path()).unwrap();
        let list = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(list.total_entries, 1);
        assert_eq!(list.entries[0].body, "Session notes.");
        assert_eq!(
            database
                .journal_history(&list.entries[0].id)
                .unwrap()
                .total_revisions,
            1
        );

        // A rescan publishing the same file never touches the journal.
        stage_scan(
            &mut database,
            "journal-session-2",
            &root_id,
            &[("song.flp", 10, 10)],
            100,
        );
        let after_rescan = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(after_rescan.total_entries, 1);
        assert_eq!(after_rescan.entries[0].body, "Session notes.");

        // Removing the file cascades entries and their revisions.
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
        for table in ["journal_entry", "journal_entry_revision"] {
            let rows: i64 = database
                .connection
                .query_row(&format!("SELECT count(*) FROM {table}"), [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(rows, 0, "cascade should empty {table}");
        }
        assert!(matches!(
            database.list_journal_entries(&project_file_id),
            Err(StorageError::NotFound)
        ));
    }

    #[test]
    fn upgrades_v12_to_latest_preserving_rows_and_enabling_journal() {
        use crate::migrations::MIGRATIONS;
        let directory = JournalTestDirectory::new();
        {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            fixture.set_startup_view(crate::StartupView::Board).unwrap();
            fixture
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
        }
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(database.startup_view().unwrap(), crate::StartupView::Board);
        let root_id = database.list_scan_roots().unwrap()[0].id.clone();
        // The v12 root survives; the new journal tables accept writes.
        stage_scan(
            &mut database,
            "journal-upgrade",
            &root_id,
            &[("song.flp", 10, 10)],
            50,
        );
        let project_file_id = database.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        let entry = database
            .create_journal_entry(&project_file_id, 100, "After upgrade.", 60)
            .unwrap();
        assert_eq!(
            database.get_journal_entry(&entry.id).unwrap().body,
            "After upgrade."
        );
    }
}
