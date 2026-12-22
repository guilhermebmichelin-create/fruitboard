//! Timestamped per-project journal with revision behavior (migrations 015 and 025).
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
//!
//! Migration 025 adds two-stage deletion (NQ-10/J3): deleting stamps
//! `deleted_at_ms` and moves the entry with its revisions into the separate
//! journal-history section; restore clears the stamp while preserving the
//! journal date and retained revisions. An older revision can be removed
//! without renumbering the others or changing the current snapshot, and a
//! deleted entry can be purged with all remaining revisions. Those removals
//! affect only the active database; earlier backups stay intact.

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

/// One timestamped journal entry for a project file (migrations 015 and 025).
///
/// `occurred_at_ms` is the journal timestamp (the date the entry is about,
/// editable); `created_at_ms` is the row's creation instant (immutable) and
/// `updated_at_ms` advances on every content revision. `deleted_at_ms` is the
/// tombstone stamp: `None` for an active entry, `Some` while it waits in the
/// separate journal-history section for restore or purge.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub id: String,
    pub project_file_id: String,
    pub occurred_at_ms: i64,
    pub body: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub deleted_at_ms: Option<i64>,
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

/// Bounded per-project entry list with exact totals. `entries` holds active
/// entries only; deleted entries are reported separately in
/// `deleted_entries` so active totals and the merged timeline never include
/// them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalList {
    pub entries: Vec<JournalEntry>,
    pub total_entries: i64,
    pub truncated: bool,
    pub deleted_entries: Vec<JournalEntry>,
    pub deleted_total_entries: i64,
    pub deleted_truncated: bool,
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
        deleted_at_ms: row.get(6)?,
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

fn validate_stored_journal_entry(entry: &JournalEntry) -> Result<()> {
    if entry.id.is_empty()
        || entry.id.contains('\0')
        || entry.project_file_id.is_empty()
        || entry.project_file_id.contains('\0')
        || validate_journal_body(&entry.body).is_err()
        || entry.occurred_at_ms < 0
        || entry.created_at_ms < 0
        || entry.updated_at_ms < 0
        || entry.deleted_at_ms.is_some_and(|deleted| deleted < 0)
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

fn validate_stored_journal_revision(revision: &JournalRevision) -> Result<()> {
    if revision.id.is_empty()
        || revision.id.contains('\0')
        || revision.journal_entry_id.is_empty()
        || revision.journal_entry_id.contains('\0')
        || revision.revision_number < 1
        || validate_journal_body(&revision.body).is_err()
        || revision.occurred_at_ms < 0
        || revision.created_at_ms < 0
    {
        return Err(StorageError::InvalidSchema);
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
        let entry = connection
            .query_row(
                "SELECT id, project_file_id, occurred_at_ms, body, created_at_ms, updated_at_ms,
                        deleted_at_ms
                 FROM journal_entry WHERE id = ?1",
                [entry_id],
                entry_from_row,
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })?;
        validate_stored_journal_entry(&entry)?;
        Ok(entry)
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
                deleted_at_ms: None,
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

    /// The bounded per-project entry list. Active entries are ordered by
    /// journal timestamp (then entry ID for determinism) and counted in
    /// `total_entries`; deleted entries are returned separately newest
    /// tombstone first and counted in `deleted_total_entries`. Unknown files
    /// are `NotFound`, so an empty journal and a missing project stay
    /// distinguishable.
    pub fn list_journal_entries(&self, project_file_id: &str) -> Result<JournalList> {
        Self::require_project_file(&self.connection, project_file_id)?;
        let total_entries: i64 = self.connection.query_row(
            "SELECT count(*) FROM journal_entry
             WHERE project_file_id = ?1 AND deleted_at_ms IS NULL",
            [project_file_id],
            |row| row.get(0),
        )?;
        let mut statement = self.connection.prepare(
            "SELECT id, project_file_id, occurred_at_ms, body, created_at_ms, updated_at_ms,
                    deleted_at_ms
             FROM journal_entry
             WHERE project_file_id = ?1 AND deleted_at_ms IS NULL
             ORDER BY occurred_at_ms, id
             LIMIT ?2",
        )?;
        let entries = statement
            .query_map(
                rusqlite::params![project_file_id, MAX_JOURNAL_ENTRIES_PER_LIST],
                entry_from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for entry in &entries {
            validate_stored_journal_entry(entry)?;
        }
        let deleted_total_entries: i64 = self.connection.query_row(
            "SELECT count(*) FROM journal_entry
             WHERE project_file_id = ?1 AND deleted_at_ms IS NOT NULL",
            [project_file_id],
            |row| row.get(0),
        )?;
        let mut deleted_statement = self.connection.prepare(
            "SELECT id, project_file_id, occurred_at_ms, body, created_at_ms, updated_at_ms,
                    deleted_at_ms
             FROM journal_entry
             WHERE project_file_id = ?1 AND deleted_at_ms IS NOT NULL
             ORDER BY deleted_at_ms DESC, id
             LIMIT ?2",
        )?;
        let deleted_entries = deleted_statement
            .query_map(
                rusqlite::params![project_file_id, MAX_JOURNAL_ENTRIES_PER_LIST],
                entry_from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for entry in &deleted_entries {
            validate_stored_journal_entry(entry)?;
        }
        Ok(JournalList {
            truncated: total_entries > entries.len() as i64,
            total_entries,
            entries,
            deleted_truncated: deleted_total_entries > deleted_entries.len() as i64,
            deleted_total_entries,
            deleted_entries,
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
            if current.deleted_at_ms.is_some() {
                return Err(StorageError::Conflict);
            }
            if current.occurred_at_ms == occurred_at_ms && current.body == body {
                return Ok(current);
            }
            let next_number: Option<i64> = transaction.query_row(
                "SELECT max(revision_number) FROM journal_entry_revision
                 WHERE journal_entry_id = ?1",
                [entry_id],
                |row| row.get(0),
            )?;
            // Migration 015 bounds revision numbers only from below
            // (`>= 1`), so a stored row can sit at the i64 ceiling. Fail
            // closed there instead of overflowing (debug panic) or
            // wrapping to a negative number that the CHECK rejects as a
            // generic database error.
            let next_number = next_number
                .unwrap_or(0)
                .checked_add(1)
                .filter(|number| *number >= 1)
                .ok_or(StorageError::Conflict)?;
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
                deleted_at_ms: None,
            })
        })
    }

    /// Stage 1 delete (NQ-10/J3): stamp `deleted_at_ms` so the entry and all
    /// its revisions leave the active list, totals and merged timeline while
    /// remaining restorable from the separate journal-history section.
    /// Deleting an unknown entry is `NotFound`; deleting an already deleted
    /// entry is `Conflict`; negative stamps are `Conflict`. The content and
    /// revision history are untouched, and no activity event is written.
    pub fn delete_journal_entry(&mut self, entry_id: &str, now_ms: i64) -> Result<JournalEntry> {
        validate_journal_timestamps(0, now_ms)?;
        self.transaction(|transaction| {
            let current = Self::require_journal_entry(transaction, entry_id)?;
            if current.deleted_at_ms.is_some() {
                return Err(StorageError::Conflict);
            }
            transaction.execute(
                "UPDATE journal_entry
                 SET deleted_at_ms = ?1
                 WHERE id = ?2 AND deleted_at_ms IS NULL",
                rusqlite::params![now_ms, entry_id],
            )?;
            Ok(JournalEntry {
                deleted_at_ms: Some(now_ms),
                ..current
            })
        })
    }

    /// Restore a deleted entry to the active journal. The journal date,
    /// content, timestamps and every retained revision are preserved; only
    /// the tombstone stamp is cleared. An unknown entry is `NotFound`; an
    /// already active entry is `Conflict`.
    pub fn restore_journal_entry(&mut self, entry_id: &str) -> Result<JournalEntry> {
        self.transaction(|transaction| {
            let current = Self::require_journal_entry(transaction, entry_id)?;
            if current.deleted_at_ms.is_none() {
                return Err(StorageError::Conflict);
            }
            transaction.execute(
                "UPDATE journal_entry
                 SET deleted_at_ms = NULL
                 WHERE id = ?1 AND deleted_at_ms IS NOT NULL",
                [entry_id],
            )?;
            Ok(JournalEntry {
                deleted_at_ms: None,
                ..current
            })
        })
    }

    /// Stage 2 delete: purge a deleted entry together with every remaining
    /// revision. Active entries cannot be purged directly (`Conflict`): they
    /// must first move to history so deletion stays two-stage. This removes
    /// text from the active database only; earlier schema backups remain
    /// intact and can restore the entry on recovery. No activity event is
    /// written.
    pub fn purge_journal_entry(&mut self, entry_id: &str) -> Result<()> {
        self.transaction(|transaction| {
            let current = Self::require_journal_entry(transaction, entry_id)?;
            if current.deleted_at_ms.is_none() {
                return Err(StorageError::Conflict);
            }
            transaction.execute(
                "DELETE FROM journal_entry WHERE id = ?1 AND deleted_at_ms IS NOT NULL",
                [entry_id],
            )?;
            Ok(())
        })
    }

    /// Remove one older revision from an entry's history without renumbering
    /// the remaining revisions or changing the entry's current snapshot.
    /// The latest revision (which mirrors the entry row) cannot be removed
    /// here: delete the entry to history and purge it to remove the last
    /// saved text. Unknown entries/revisions are `NotFound`; the current
    /// revision is `Conflict`.
    pub fn remove_journal_revision(&mut self, entry_id: &str, revision_id: &str) -> Result<()> {
        self.transaction(|transaction| {
            let _entry = Self::require_journal_entry(transaction, entry_id)?;
            if revision_id.is_empty() || revision_id.contains('\0') {
                return Err(StorageError::NotFound);
            }
            let revision = transaction
                .query_row(
                    "SELECT id, journal_entry_id, revision_number, body, occurred_at_ms,
                            created_at_ms
                     FROM journal_entry_revision
                     WHERE id = ?1 AND journal_entry_id = ?2",
                    rusqlite::params![revision_id, entry_id],
                    revision_from_row,
                )
                .map_err(|error| match error {
                    rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                    other => other.into(),
                })?;
            validate_stored_journal_revision(&revision)?;
            let revision_number = revision.revision_number;
            let latest_number: i64 = transaction.query_row(
                "SELECT max(revision_number) FROM journal_entry_revision
                 WHERE journal_entry_id = ?1",
                [entry_id],
                |row| row.get::<_, Option<i64>>(0).map(|value| value.unwrap_or(0)),
            )?;
            if revision_number >= latest_number {
                return Err(StorageError::Conflict);
            }
            transaction.execute(
                "DELETE FROM journal_entry_revision
                 WHERE id = ?1 AND journal_entry_id = ?2",
                rusqlite::params![revision_id, entry_id],
            )?;
            Ok(())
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
        for revision in &revisions {
            validate_stored_journal_revision(revision)?;
        }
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
        // This helper also seeds pre-upgrade databases.
        let project_file_id = database
            .connection
            .query_row(
                "SELECT project_file_id FROM file_location
                 WHERE scan_root_id = ?1 AND relative_path = 'song.flp'",
                [&root.id],
                |row| row.get(0),
            )
            .unwrap();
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
    fn malformed_stored_journal_bodies_fail_closed_on_read() {
        for body in ["has\0nul", "   \n "] {
            let directory = JournalTestDirectory::new();
            let mut database = Database::open(directory.path()).unwrap();
            let (_, project_file_id) = seeded_project_file(&mut database);
            let entry = database
                .create_journal_entry(&project_file_id, 100, "Valid body.", 10)
                .unwrap();
            database
                .connection
                .execute(
                    "UPDATE journal_entry SET body = ?1 WHERE id = ?2",
                    rusqlite::params![body, entry.id],
                )
                .unwrap();
            assert!(matches!(
                database.get_journal_entry(&entry.id),
                Err(StorageError::InvalidSchema)
            ));
            assert!(matches!(
                database.list_journal_entries(&project_file_id),
                Err(StorageError::InvalidSchema)
            ));
            assert!(matches!(
                database.journal_history(&entry.id),
                Err(StorageError::InvalidSchema)
            ));
            assert!(matches!(
                database.update_journal_entry(&entry.id, 100, "Replacement.", 20),
                Err(StorageError::InvalidSchema)
            ));
            assert!(matches!(
                database.delete_journal_entry(&entry.id, 20),
                Err(StorageError::InvalidSchema)
            ));

            // Deleted entries are validated on the history-section read too.
            let deleted = database
                .create_journal_entry(&project_file_id, 200, "Deleted body.", 40)
                .unwrap();
            database.delete_journal_entry(&deleted.id, 30).unwrap();
            database
                .connection
                .execute(
                    "UPDATE journal_entry SET body = ?1 WHERE id = ?2",
                    rusqlite::params![body, deleted.id],
                )
                .unwrap();
            assert!(matches!(
                database.list_journal_entries(&project_file_id),
                Err(StorageError::InvalidSchema)
            ));
            assert!(matches!(
                database.restore_journal_entry(&deleted.id),
                Err(StorageError::InvalidSchema)
            ));

            // Every returned revision body is validated before it is exposed.
            let revision_entry = database
                .create_journal_entry(&project_file_id, 300, "Revision body.", 50)
                .unwrap();
            let history = database.journal_history(&revision_entry.id).unwrap();
            database
                .connection
                .execute(
                    "UPDATE journal_entry_revision SET body = ?1 WHERE id = ?2",
                    rusqlite::params![body, history.revisions[0].id],
                )
                .unwrap();
            assert!(matches!(
                database.journal_history(&revision_entry.id),
                Err(StorageError::InvalidSchema)
            ));
        }
    }

    #[test]
    fn invalid_stored_journal_fields_fail_closed_on_read() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let entry = database
            .create_journal_entry(&project_file_id, 100, "Valid body.", 10)
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON;")
            .unwrap();

        for sql in [
            "UPDATE journal_entry SET occurred_at_ms = -1 WHERE id = ?1",
            "UPDATE journal_entry SET created_at_ms = -1 WHERE id = ?1",
            "UPDATE journal_entry SET updated_at_ms = -1 WHERE id = ?1",
            "UPDATE journal_entry SET deleted_at_ms = -1 WHERE id = ?1",
            "UPDATE journal_entry SET body = printf('%020001d', 0) WHERE id = ?1",
        ] {
            database.connection.execute(sql, [&entry.id]).unwrap();
            assert!(
                matches!(
                    database.get_journal_entry(&entry.id),
                    Err(StorageError::InvalidSchema)
                ),
                "sql={sql}"
            );
            assert!(
                matches!(
                    database.list_journal_entries(&project_file_id),
                    Err(StorageError::InvalidSchema)
                ),
                "sql={sql}"
            );
            database
                .connection
                .execute(
                    "UPDATE journal_entry
                     SET occurred_at_ms = 100, created_at_ms = 10, updated_at_ms = 10,
                         deleted_at_ms = NULL, body = 'Valid body.'
                     WHERE id = ?1",
                    [&entry.id],
                )
                .unwrap();
        }

        for sql in [
            "UPDATE journal_entry_revision SET revision_number = 0 WHERE journal_entry_id = ?1",
            "UPDATE journal_entry_revision SET occurred_at_ms = -1 WHERE journal_entry_id = ?1",
            "UPDATE journal_entry_revision SET created_at_ms = -1 WHERE journal_entry_id = ?1",
            "UPDATE journal_entry_revision SET body = printf('%020001d', 0)
             WHERE journal_entry_id = ?1",
        ] {
            database.connection.execute(sql, [&entry.id]).unwrap();
            assert!(
                matches!(
                    database.journal_history(&entry.id),
                    Err(StorageError::InvalidSchema)
                ),
                "sql={sql}"
            );
            database
                .connection
                .execute(
                    "UPDATE journal_entry_revision
                     SET revision_number = 1, occurred_at_ms = 100, created_at_ms = 10,
                         body = 'Valid body.'
                     WHERE journal_entry_id = ?1",
                    [&entry.id],
                )
                .unwrap();
        }
    }

    #[test]
    fn journal_update_fails_closed_when_latest_revision_number_is_at_the_ceiling() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let entry = database
            .create_journal_entry(&project_file_id, 100, "Draft.", 10)
            .unwrap();

        // A stored row at the i64 ceiling satisfies migration 015
        // (`revision_number >= 1`, unique), so this state is reachable
        // without breaking any SQL check.
        database
            .connection
            .execute(
                "UPDATE journal_entry_revision SET revision_number = ?1
                 WHERE journal_entry_id = ?2",
                rusqlite::params![i64::MAX, entry.id],
            )
            .unwrap();

        // Saving identical content stays a no-op: it needs no new number.
        let same = database
            .update_journal_entry(&entry.id, 100, "Draft.", 20)
            .unwrap();
        assert_eq!(same, entry);

        // A content-changing save fails closed instead of overflowing:
        // debug builds must not panic and release builds must not wrap
        // into a negative revision number.
        assert!(matches!(
            database.update_journal_entry(&entry.id, 100, "Changed.", 30),
            Err(StorageError::Conflict)
        ));

        // The failed save changed nothing.
        assert_eq!(database.get_journal_entry(&entry.id).unwrap(), entry);
        assert_eq!(
            database.journal_history(&entry.id).unwrap().total_revisions,
            1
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

    #[test]
    fn journal_delete_moves_to_history_and_restore_preserves_date_and_revisions() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let activity_before: i64 = database
            .connection
            .query_row("SELECT count(*) FROM activity_event", [], |row| row.get(0))
            .unwrap();
        let entry = database
            .create_journal_entry(&project_file_id, 1_700_000_000_000, "Draft.", 10)
            .unwrap();
        let edited = database
            .update_journal_entry(
                &entry.id,
                1_700_000_050_000,
                "Draft, refined.\nSecond line.",
                20,
            )
            .unwrap();
        let final_text = "Final, with punctuation: \"quoted\", commas, and lines.\nSecond line.";
        let edited_again = database
            .update_journal_entry(&entry.id, 1_700_000_090_000, final_text, 30)
            .unwrap();

        // Stage 1: move to the separate history section.
        let deleted = database.delete_journal_entry(&entry.id, 500).unwrap();
        assert_eq!(deleted.deleted_at_ms, Some(500));
        assert_eq!(deleted.occurred_at_ms, edited_again.occurred_at_ms);
        assert_eq!(deleted.body, final_text);
        assert_eq!(deleted.created_at_ms, edited.created_at_ms);
        assert_eq!(deleted.updated_at_ms, edited_again.updated_at_ms);

        // Active totals/timeline feed no longer include the tombstone; the
        // separate deleted section reports it with its exact total.
        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 0);
        assert!(listed.entries.is_empty());
        assert!(!listed.truncated);
        assert_eq!(listed.deleted_total_entries, 1);
        assert!(!listed.deleted_truncated);
        assert_eq!(listed.deleted_entries, vec![deleted.clone()]);

        // Revisions stay intact and readable while deleted.
        let history = database.journal_history(&entry.id).unwrap();
        assert_eq!(history.entry, deleted);
        assert_eq!(history.total_revisions, 3);
        assert_eq!(
            history
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );

        // Deleted entries reject edits, repeated deletes, direct purge, and
        // negative/missing targets; nothing changed on rejection.
        assert!(matches!(
            database.update_journal_entry(&entry.id, 100, "Changed.", 600),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.delete_journal_entry(&entry.id, 600),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.delete_journal_entry(&entry.id, -1),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.delete_journal_entry("missing-entry", 600),
            Err(StorageError::NotFound)
        ));
        assert_eq!(
            database.journal_history(&entry.id).unwrap().total_revisions,
            3
        );

        // Restore clears only the tombstone: journal date, content, stamps,
        // and retained revisions are preserved.
        let restored = database.restore_journal_entry(&entry.id).unwrap();
        assert_eq!(restored.deleted_at_ms, None);
        assert_eq!(restored.occurred_at_ms, edited_again.occurred_at_ms);
        assert_eq!(restored.body, final_text);
        assert_eq!(restored.created_at_ms, edited_again.created_at_ms);
        assert_eq!(restored.updated_at_ms, edited_again.updated_at_ms);
        assert_eq!(
            database.journal_history(&entry.id).unwrap().revisions,
            history.revisions
        );
        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 1);
        assert_eq!(listed.entries, vec![restored.clone()]);
        assert_eq!(listed.deleted_total_entries, 0);
        assert!(listed.deleted_entries.is_empty());
        assert!(matches!(
            database.restore_journal_entry(&entry.id),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.restore_journal_entry("missing-entry"),
            Err(StorageError::NotFound)
        ));

        // Stage 2: active entries cannot be purged directly; deleted entries
        // purge the row and every remaining revision together.
        assert!(matches!(
            database.purge_journal_entry(&entry.id),
            Err(StorageError::Conflict)
        ));
        assert_eq!(
            database.journal_history(&entry.id).unwrap().total_revisions,
            3
        );
        database.delete_journal_entry(&entry.id, 700).unwrap();
        database.purge_journal_entry(&entry.id).unwrap();
        assert!(matches!(
            database.get_journal_entry(&entry.id),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.journal_history(&entry.id),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.purge_journal_entry(&entry.id),
            Err(StorageError::NotFound)
        ));
        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 0);
        assert_eq!(listed.deleted_total_entries, 0);
        let revision_rows: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM journal_entry_revision WHERE journal_entry_id = ?1",
                [&entry.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(revision_rows, 0);
        let activity_rows: i64 = database
            .connection
            .query_row("SELECT count(*) FROM activity_event", [], |row| row.get(0))
            .unwrap();
        assert_eq!(
            activity_rows, activity_before,
            "journal actions must emit no activity events"
        );
    }

    #[test]
    fn journal_remove_revision_keeps_numbering_and_current_snapshot() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let entry = database
            .create_journal_entry(&project_file_id, 1_700_000_000_000, "One.", 10)
            .unwrap();
        database
            .update_journal_entry(&entry.id, 1_700_000_010_000, "Two.", 20)
            .unwrap();
        let current = database
            .update_journal_entry(&entry.id, 1_700_000_020_000, "Three.", 30)
            .unwrap();
        let history = database.journal_history(&entry.id).unwrap();
        assert_eq!(
            history
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![1, 2, 3]
        );
        let latest = history.revisions[2].clone();

        // Remove an older revision: the remaining numbers stay sparse and the
        // current snapshot, stamps, and totals are unchanged.
        let oldest = history.revisions[0].clone();
        database
            .remove_journal_revision(&entry.id, &oldest.id)
            .unwrap();
        assert_eq!(database.get_journal_entry(&entry.id).unwrap(), current);
        let after = database.journal_history(&entry.id).unwrap();
        assert_eq!(after.entry, current);
        assert_eq!(after.total_revisions, 2);
        assert_eq!(
            after
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![2, 3]
        );
        assert_eq!(after.revisions[1], latest);

        // The latest/current revision cannot be removed here; the rejected
        // delete leaves the history untouched.
        assert!(matches!(
            database.remove_journal_revision(&entry.id, &latest.id),
            Err(StorageError::Conflict)
        ));
        assert_eq!(
            database.journal_history(&entry.id).unwrap().revisions,
            after.revisions
        );

        // A new edit appends the next number after the highest remaining
        // revision rather than reusing or renumbering removed ones.
        let next = database
            .update_journal_entry(&entry.id, 1_700_000_030_000, "Four.", 40)
            .unwrap();
        let after_edit = database.journal_history(&entry.id).unwrap();
        assert_eq!(after_edit.entry, next);
        assert_eq!(
            after_edit
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![2, 3, 4]
        );

        // Identical saves stay no-ops, and unknown/mismatched revisions are
        // NotFound without touching rows.
        assert_eq!(
            database
                .update_journal_entry(&entry.id, 1_700_000_030_000, "Four.", 50)
                .unwrap(),
            next
        );
        assert_eq!(
            database.journal_history(&entry.id).unwrap().total_revisions,
            3
        );
        let other = database
            .create_journal_entry(&project_file_id, 1_700_000_040_000, "Other.", 60)
            .unwrap();
        let other_history = database.journal_history(&other.id).unwrap();
        assert!(matches!(
            database.remove_journal_revision(&entry.id, &other_history.revisions[0].id),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.remove_journal_revision(&entry.id, "missing-revision"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.remove_journal_revision(&entry.id, ""),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.remove_journal_revision(&other.id, &other_history.revisions[0].id),
            Err(StorageError::Conflict)
        ));
        assert_eq!(
            database.journal_history(&other.id).unwrap().total_revisions,
            1
        );

        // Older revisions of a deleted entry can still be removed while the
        // current snapshot stays restorable until purge.
        database.delete_journal_entry(&entry.id, 70).unwrap();
        let deleted_history = database.journal_history(&entry.id).unwrap();
        database
            .remove_journal_revision(&entry.id, &deleted_history.revisions[0].id)
            .unwrap();
        let retained = database.journal_history(&entry.id).unwrap();
        assert_eq!(retained.entry.deleted_at_ms, Some(70));
        assert_eq!(retained.entry.body, "Four.");
        assert_eq!(
            retained
                .revisions
                .iter()
                .map(|revision| revision.revision_number)
                .collect::<Vec<_>>(),
            vec![3, 4]
        );
        let restored = database.restore_journal_entry(&entry.id).unwrap();
        assert_eq!(restored.body, "Four.");
        assert_eq!(restored.occurred_at_ms, 1_700_000_030_000);
        assert_eq!(
            database.journal_history(&entry.id).unwrap().total_revisions,
            2
        );
    }

    #[test]
    fn journal_deleted_entries_survive_restart_rescan_and_cascade_with_the_file() {
        let directory = JournalTestDirectory::new();
        let (root_id, project_file_id, entry_id) = {
            let mut database = Database::open(directory.path()).unwrap();
            let (root_id, project_file_id) = seeded_project_file(&mut database);
            let entry = database
                .create_journal_entry(&project_file_id, 100, "Session notes.", 10)
                .unwrap();
            database
                .update_journal_entry(&entry.id, 100, "Session notes, edited.", 20)
                .unwrap();
            database.delete_journal_entry(&entry.id, 30).unwrap();
            (root_id, project_file_id, entry.id)
        };

        // Restart keeps the tombstone and its revisions in history.
        let mut database = Database::open(directory.path()).unwrap();
        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 0);
        assert_eq!(listed.deleted_total_entries, 1);
        assert_eq!(listed.deleted_entries[0].id, entry_id);
        assert_eq!(
            database.journal_history(&entry_id).unwrap().total_revisions,
            2
        );

        // A rescan publishing the same file never touches active or deleted
        // journal rows.
        stage_scan(
            &mut database,
            "journal-session-deleted",
            &root_id,
            &[("song.flp", 10, 10)],
            100,
        );
        let after_rescan = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(after_rescan.total_entries, 0);
        assert_eq!(after_rescan.deleted_total_entries, 1);
        assert_eq!(after_rescan.deleted_entries[0].id, entry_id);

        // Removing the file row cascades both the tombstone and its revisions.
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
    }

    #[test]
    fn journal_list_bounds_apply_separately_to_active_and_deleted_entries() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let over_bound = MAX_JOURNAL_ENTRIES_PER_LIST + 1;
        for index in 0..over_bound {
            let active_id = format!("active-{index:03}");
            database
                .connection
                .execute(
                    "INSERT INTO journal_entry
                         (id, project_file_id, occurred_at_ms, body, plain_text,
                          document_version, created_at_ms, updated_at_ms)
                     VALUES (?1, ?2, ?3, 'active body', 'active body', 1, 10, 10)",
                    rusqlite::params![active_id, project_file_id, index],
                )
                .unwrap();
            let deleted_id = format!("deleted-{index:03}");
            database
                .connection
                .execute(
                    "INSERT INTO journal_entry
                         (id, project_file_id, occurred_at_ms, body, plain_text,
                          document_version, created_at_ms, updated_at_ms, deleted_at_ms)
                     VALUES (?1, ?2, ?3, 'deleted body', 'deleted body', 1, 10, 10, ?4)",
                    rusqlite::params![deleted_id, project_file_id, index, 1000 + index],
                )
                .unwrap();
        }

        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, over_bound);
        assert_eq!(listed.entries.len(), MAX_JOURNAL_ENTRIES_PER_LIST as usize);
        assert!(listed.truncated);
        assert_eq!(listed.entries[0].id, "active-000");
        assert_eq!(listed.entries[499].id, "active-499");
        assert!(
            listed
                .entries
                .iter()
                .all(|entry| entry.deleted_at_ms.is_none())
        );

        assert_eq!(listed.deleted_total_entries, over_bound);
        assert_eq!(
            listed.deleted_entries.len(),
            MAX_JOURNAL_ENTRIES_PER_LIST as usize
        );
        assert!(listed.deleted_truncated);
        // Newest tombstones come first; the oldest one falls outside the bound.
        assert_eq!(listed.deleted_entries[0].id, "deleted-500");
        assert_eq!(listed.deleted_entries[499].id, "deleted-001");
        assert!(
            listed
                .deleted_entries
                .iter()
                .all(|entry| entry.deleted_at_ms.is_some())
        );
    }

    #[test]
    fn journal_history_removals_leave_earlier_backups_recoverable() {
        let directory = JournalTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let (_, project_file_id) = seeded_project_file(&mut database);
        let entry = database
            .create_journal_entry(&project_file_id, 1_700_000_000_000, "Original text.", 10)
            .unwrap();
        database
            .update_journal_entry(&entry.id, 1_700_000_000_000, "Refined text.", 20)
            .unwrap();
        database
            .update_journal_entry(&entry.id, 1_700_000_000_000, "Final text.", 30)
            .unwrap();
        let history = database.journal_history(&entry.id).unwrap();
        let backup = database.create_backup().unwrap();
        let backup_before = std::fs::read(&backup).unwrap();

        // Remove one older revision, purge the deleted entry and all remaining
        // revisions from the active database.
        database
            .remove_journal_revision(&entry.id, &history.revisions[0].id)
            .unwrap();
        database.delete_journal_entry(&entry.id, 40).unwrap();
        database
            .remove_journal_revision(&entry.id, &history.revisions[1].id)
            .unwrap();
        database.purge_journal_entry(&entry.id).unwrap();
        assert!(matches!(
            database.get_journal_entry(&entry.id),
            Err(StorageError::NotFound)
        ));
        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 0);
        assert_eq!(listed.deleted_total_entries, 0);
        assert_eq!(std::fs::read(&backup).unwrap(), backup_before);

        // Restoring the earlier backup brings the entry and every removed
        // revision back; the active database's history removals are not
        // promises about backup copies.
        let recovered_directory = JournalTestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        let restored_list = recovered.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(restored_list.total_entries, 1);
        assert_eq!(restored_list.entries[0].id, entry.id);
        assert_eq!(restored_list.entries[0].body, "Final text.");
        assert_eq!(restored_list.entries[0].deleted_at_ms, None);
        let restored_history = recovered.journal_history(&entry.id).unwrap();
        assert_eq!(restored_history.total_revisions, 3);
        assert_eq!(
            restored_history
                .revisions
                .iter()
                .map(|revision| revision.body.as_str())
                .collect::<Vec<_>>(),
            vec!["Original text.", "Refined text.", "Final text."]
        );
    }

    #[test]
    fn upgrades_v24_to_latest_preserving_journal_entries_and_enabling_history() {
        use crate::migrations::MIGRATIONS;
        let directory = JournalTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..24]).unwrap();
            let (_, project_file_id) = seeded_project_file(&mut fixture);
            fixture
                .connection
                .execute(
                    "INSERT INTO journal_entry
                         (id, project_file_id, occurred_at_ms, body, plain_text,
                          document_version, created_at_ms, updated_at_ms)
                     VALUES ('legacy-entry', ?1, 100, 'Legacy body.', 'Legacy body.', 1, 10, 20)",
                    [&project_file_id],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO journal_entry_revision
                         (id, journal_entry_id, revision_number, body, plain_text,
                          occurred_at_ms, created_at_ms)
                     VALUES ('legacy-rev-1', 'legacy-entry', 1, 'Legacy body.',
                             'Legacy body.', 100, 10)",
                    [],
                )
                .unwrap();
            project_file_id
        };

        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let listed = database.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 1);
        assert_eq!(listed.entries[0].id, "legacy-entry");
        assert_eq!(listed.entries[0].deleted_at_ms, None);
        assert_eq!(listed.deleted_total_entries, 0);
        assert_eq!(
            database
                .journal_history("legacy-entry")
                .unwrap()
                .total_revisions,
            1
        );

        // The migrated row participates in the new two-stage flow.
        let edited = database
            .update_journal_entry("legacy-entry", 100, "Legacy body, edited.", 30)
            .unwrap();
        assert_eq!(edited.deleted_at_ms, None);
        let deleted = database.delete_journal_entry("legacy-entry", 40).unwrap();
        assert_eq!(deleted.deleted_at_ms, Some(40));
        assert_eq!(
            database
                .list_journal_entries(&project_file_id)
                .unwrap()
                .deleted_total_entries,
            1
        );
        let restored = database.restore_journal_entry("legacy-entry").unwrap();
        assert_eq!(restored.deleted_at_ms, None);
        assert_eq!(restored.occurred_at_ms, 100);
    }

    #[test]
    fn journal_migration_025_rolls_back_on_failure_and_backup_recovers() {
        use crate::migrations::{MIGRATIONS, Migration};
        let directory = JournalTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..24]).unwrap();
            let (_, project_file_id) = seeded_project_file(&mut fixture);
            fixture
                .connection
                .execute(
                    "INSERT INTO journal_entry
                         (id, project_file_id, occurred_at_ms, body, plain_text,
                          document_version, created_at_ms, updated_at_ms)
                     VALUES ('legacy-entry', ?1, 100, 'Legacy body.', 'Legacy body.', 1, 10, 20)",
                    [&project_file_id],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO journal_entry_revision
                         (id, journal_entry_id, revision_number, body, plain_text,
                          occurred_at_ms, created_at_ms)
                     VALUES ('legacy-rev-1', 'legacy-entry', 1, 'Legacy body.',
                             'Legacy body.', 100, 10)",
                    [],
                )
                .unwrap();
            project_file_id
        };

        // A failure in the actual migration 025 transaction rolls back the
        // tombstone column, index, ledger, and version; the v24 fixture and
        // its journal rows stay intact.
        let failing_sql: &'static str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_table_rollback_probe VALUES (1);",
                MIGRATIONS[24].sql
            )
            .into_boxed_str(),
        );
        let mut failing = MIGRATIONS[..24].to_vec();
        failing.push(Migration {
            name: MIGRATIONS[24].name,
            sql: failing_sql,
        });
        assert!(matches!(
            Database::open_with_migrations(directory.path(), &failing),
            Err(StorageError::MigrationFailed)
        ));
        {
            let raw =
                rusqlite::Connection::open(directory.path().join("storage/fruitboard.db")).unwrap();
            let version: i64 = raw
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .unwrap();
            assert_eq!(version, 24);
            let ledger: i64 = raw
                .query_row("SELECT count(*) FROM schema_migration", [], |row| {
                    row.get(0)
                })
                .unwrap();
            assert_eq!(ledger, 24);
            let tombstone_columns: i64 = raw
                .query_row(
                    "SELECT count(*) FROM pragma_table_info('journal_entry')
                     WHERE name = 'deleted_at_ms'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(tombstone_columns, 0);
            let rows: i64 = raw
                .query_row("SELECT count(*) FROM journal_entry", [], |row| row.get(0))
                .unwrap();
            assert_eq!(rows, 1);
        }

        // The pre-migration backup remains restorable and upgrades to the
        // latest schema with the journal history rows preserved.
        let backup = std::fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .find(|path| path.to_string_lossy().ends_with(".backup.db"))
            .expect("pre-migration backup");
        let recovered_directory = JournalTestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
        let listed = recovered.list_journal_entries(&project_file_id).unwrap();
        assert_eq!(listed.total_entries, 1);
        assert_eq!(listed.entries[0].id, "legacy-entry");
        assert_eq!(
            recovered
                .journal_history("legacy-entry")
                .unwrap()
                .total_revisions,
            1
        );

        // The original v24 database also upgrades cleanly on the next open.
        let upgraded = Database::open(directory.path()).unwrap();
        assert_eq!(upgraded.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            upgraded
                .list_journal_entries(&project_file_id)
                .unwrap()
                .total_entries,
            1
        );
    }
}
