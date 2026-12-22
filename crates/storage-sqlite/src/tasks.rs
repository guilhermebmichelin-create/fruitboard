//! Ordered tasks/checklists per project with a completion summary
//! (migration 016, ROADMAP Phase 5 item 7).
//!
//! Follows DATA_MODEL.md "Project management" (`task`): per-project ordered
//! rows with a title, notes, completion timestamp, due date, and rank key.
//! Category is deferred there, so no category column or filter exists here.
//! Keying reuses the shipped `project_file_id` identity (the same interim
//! keying as `project_board_state` and the note/journal slices) because the
//! Phase 4 logical `project` entity does not exist yet. All locations of
//! the same file share one checklist; rescans publish the same
//! `project_file` row and never write this table, while deleting the file
//! row cascades its tasks away.
//!
//! Ordering is an explicit dense `rank_key` per project. New tasks append
//! after the current maximum; `reorder_project_tasks` rewrites the whole
//! project's ranks in one transaction. Deletes leave ranks sparse; reads
//! order by `(rank_key, id)` so the sequence stays correct without
//! compaction. The completion summary is a query, not stored state: total
//! and completed counts derived from `completed_at_ms` (open is their
//! difference) and returned with every list and mutation reply.

use crate::{Database, Result, StorageError};
use serde::{Deserialize, Serialize};

/// Longest accepted task title, in characters. Mirrors the note heading
/// bound (migration 014); the SQL check repeats it.
pub const MAX_PROJECT_TASK_TITLE_CHARS: usize = 200;
/// Longest accepted task notes, in characters. A chosen v1 bound: the
/// logical model is silent, and checklists annotate rather than document.
pub const MAX_PROJECT_TASK_NOTES_CHARS: usize = 2000;
/// Most tasks stored for one project file. A chosen v1 read/IPC bound:
/// checklists stay small, and a bounded list keeps every list reply and
/// reorder transaction proportional to one project.
pub const MAX_PROJECT_TASKS_PER_FILE: i64 = 200;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectTask {
    pub id: String,
    pub project_file_id: String,
    pub title: String,
    pub notes: String,
    pub completed_at_ms: Option<i64>,
    pub due_date_ms: Option<i64>,
    pub rank_key: i64,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// The completion summary for one project's checklist: total tasks and how
/// many are completed. Open tasks are `total_count - completed_count`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSummary {
    pub project_file_id: String,
    pub total_count: i64,
    pub completed_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskList {
    pub tasks: Vec<ProjectTask>,
    pub summary: TaskSummary,
}

fn task_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ProjectTask> {
    Ok(ProjectTask {
        id: row.get(0)?,
        project_file_id: row.get(1)?,
        title: row.get(2)?,
        notes: row.get(3)?,
        completed_at_ms: row.get(4)?,
        due_date_ms: row.get(5)?,
        rank_key: row.get(6)?,
        created_at_ms: row.get(7)?,
        updated_at_ms: row.get(8)?,
    })
}

/// Validate a stored row against the same contract every writer enforces.
/// A damaged or externally edited database must fail closed instead of
/// surfacing malformed task text or timestamps to clients.
fn validate_stored_task(task: &ProjectTask) -> Result<()> {
    let title_too_long = task
        .title
        .chars()
        .take(MAX_PROJECT_TASK_TITLE_CHARS + 1)
        .count()
        > MAX_PROJECT_TASK_TITLE_CHARS;
    let notes_too_long = task
        .notes
        .chars()
        .take(MAX_PROJECT_TASK_NOTES_CHARS + 1)
        .count()
        > MAX_PROJECT_TASK_NOTES_CHARS;
    if task.id.is_empty()
        || task.id.contains('\0')
        || task.project_file_id.is_empty()
        || task.project_file_id.contains('\0')
        || task.title.is_empty()
        || task.title.contains('\0')
        || task.title.trim() != task.title
        || title_too_long
        || task.notes.contains('\0')
        || notes_too_long
        || task.completed_at_ms.is_some_and(|stamp| stamp < 0)
        || task.due_date_ms.is_some_and(|stamp| stamp < 0)
        || task.rank_key < 0
        || task.created_at_ms < 0
        || task.updated_at_ms < 0
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

fn require_project_file(connection: &rusqlite::Connection, project_file_id: &str) -> Result<()> {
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

fn check_title(title: &str) -> Result<String> {
    let trimmed = title.trim();
    if trimmed.is_empty()
        || trimmed.contains('\0')
        || trimmed.chars().count() > MAX_PROJECT_TASK_TITLE_CHARS
    {
        return Err(StorageError::Conflict);
    }
    Ok(trimmed.to_owned())
}

fn check_notes(notes: &str) -> Result<()> {
    if notes.contains('\0') || notes.chars().count() > MAX_PROJECT_TASK_NOTES_CHARS {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn check_optional_stamp(value: Option<i64>) -> Result<()> {
    if value.is_some_and(|stamp| stamp < 0) {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn summarize(project_file_id: &str, tasks: &[ProjectTask]) -> TaskSummary {
    TaskSummary {
        project_file_id: project_file_id.to_owned(),
        total_count: tasks.len() as i64,
        completed_count: tasks
            .iter()
            .filter(|task| task.completed_at_ms.is_some())
            .count() as i64,
    }
}

impl Database {
    fn select_task(connection: &rusqlite::Connection, task_id: &str) -> Result<ProjectTask> {
        if task_id.is_empty() || task_id.contains('\0') {
            return Err(StorageError::NotFound);
        }
        let task = connection
            .query_row(
                "SELECT id, project_file_id, title, notes, completed_at_ms,
                        due_date_ms, rank_key, created_at_ms, updated_at_ms
                 FROM project_task WHERE id = ?1",
                [task_id],
                task_from_row,
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                other => other.into(),
            })?;
        validate_stored_task(&task)?;
        Ok(task)
    }

    fn collect_tasks(
        connection: &rusqlite::Connection,
        project_file_id: &str,
    ) -> Result<Vec<ProjectTask>> {
        let mut statement = connection.prepare(
            "SELECT id, project_file_id, title, notes, completed_at_ms,
                    due_date_ms, rank_key, created_at_ms, updated_at_ms
             FROM project_task WHERE project_file_id = ?1
             ORDER BY rank_key, id
             LIMIT ?2",
        )?;
        // Fetch one row past the write cap so an over-cap stored set fails
        // closed without materializing an unbounded result.
        let tasks = statement
            .query_map(
                rusqlite::params![project_file_id, MAX_PROJECT_TASKS_PER_FILE + 1],
                task_from_row,
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if tasks.len() as i64 > MAX_PROJECT_TASKS_PER_FILE {
            return Err(StorageError::InvalidSchema);
        }
        for task in &tasks {
            validate_stored_task(task)?;
        }
        Ok(tasks)
    }

    /// The ordered checklist for one project file plus its completion
    /// summary. Unknown files are `NotFound`; a known file without tasks
    /// reads as an empty list with a zero summary.
    pub fn list_project_tasks(&self, project_file_id: &str) -> Result<TaskList> {
        require_project_file(&self.connection, project_file_id)?;
        let tasks = Self::collect_tasks(&self.connection, project_file_id)?;
        let summary = summarize(project_file_id, &tasks);
        Ok(TaskList { tasks, summary })
    }

    /// Append one task after the current maximum rank. `now_ms` stamps both
    /// creation and update; the completion stamp starts unset (open).
    pub fn add_project_task(
        &mut self,
        project_file_id: &str,
        title: &str,
        notes: &str,
        due_date_ms: Option<i64>,
        now_ms: i64,
    ) -> Result<ProjectTask> {
        let title = check_title(title)?;
        check_notes(notes)?;
        check_optional_stamp(due_date_ms)?;
        if now_ms < 0 {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            require_project_file(transaction, project_file_id)?;
            let count: i64 = transaction.query_row(
                "SELECT count(*) FROM project_task WHERE project_file_id = ?1",
                [project_file_id],
                |row| row.get(0),
            )?;
            if count >= MAX_PROJECT_TASKS_PER_FILE {
                return Err(StorageError::Conflict);
            }
            let rank: Option<i64> = transaction.query_row(
                "SELECT max(rank_key) FROM project_task WHERE project_file_id = ?1",
                [project_file_id],
                |row| row.get(0),
            )?;
            let rank_key = match rank {
                None => 0,
                Some(max) if max < 0 => return Err(StorageError::InvalidSchema),
                Some(max) => max.checked_add(1).ok_or(StorageError::Conflict)?,
            };
            let task = ProjectTask {
                id: uuid::Uuid::now_v7().to_string(),
                project_file_id: project_file_id.to_owned(),
                title,
                notes: notes.to_owned(),
                completed_at_ms: None,
                due_date_ms,
                rank_key,
                created_at_ms: now_ms,
                updated_at_ms: now_ms,
            };
            transaction.execute(
                "INSERT INTO project_task
                     (id, project_file_id, title, notes, completed_at_ms,
                      due_date_ms, rank_key, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, NULL, ?5, ?6, ?7, ?7)",
                rusqlite::params![
                    task.id,
                    task.project_file_id,
                    task.title,
                    task.notes,
                    task.due_date_ms,
                    task.rank_key,
                    task.created_at_ms,
                ],
            )?;
            Ok(task)
        })
    }

    /// Edit a task's title, notes, and/or due date in one transaction.
    /// `None` leaves a field unchanged; `Some(None)` clears the due date.
    /// Completion is never changed here; use `set_task_completed`.
    pub fn update_project_task(
        &mut self,
        task_id: &str,
        title: Option<&str>,
        notes: Option<&str>,
        due_date_ms: Option<Option<i64>>,
        now_ms: i64,
    ) -> Result<ProjectTask> {
        let title = title.map(check_title).transpose()?;
        if let Some(notes) = notes {
            check_notes(notes)?;
        }
        if let Some(due) = due_date_ms {
            check_optional_stamp(due)?;
        }
        if now_ms < 0 {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            let current = Self::select_task(transaction, task_id)?;
            let next = ProjectTask {
                title: title.unwrap_or(current.title),
                notes: notes.unwrap_or(&current.notes).to_owned(),
                due_date_ms: due_date_ms.unwrap_or(current.due_date_ms),
                updated_at_ms: now_ms,
                ..current
            };
            transaction.execute(
                "UPDATE project_task
                 SET title = ?1, notes = ?2, due_date_ms = ?3, updated_at_ms = ?4
                 WHERE id = ?5",
                rusqlite::params![
                    next.title,
                    next.notes,
                    next.due_date_ms,
                    next.updated_at_ms,
                    next.id,
                ],
            )?;
            Ok(next)
        })
    }

    /// Mark a task completed (`completed_at_ms` becomes `now_ms`) or reopen
    /// it (`completed_at_ms` is cleared). Either way `updated_at_ms`
    /// advances; rank and content are untouched.
    pub fn set_task_completed(
        &mut self,
        task_id: &str,
        completed: bool,
        now_ms: i64,
    ) -> Result<ProjectTask> {
        if now_ms < 0 {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            let current = Self::select_task(transaction, task_id)?;
            let next = ProjectTask {
                completed_at_ms: if completed { Some(now_ms) } else { None },
                updated_at_ms: now_ms,
                ..current
            };
            transaction.execute(
                "UPDATE project_task
                 SET completed_at_ms = ?1, updated_at_ms = ?2
                 WHERE id = ?3",
                rusqlite::params![next.completed_at_ms, next.updated_at_ms, next.id],
            )?;
            Ok(next)
        })
    }

    /// Delete one task. Remaining ranks stay sparse; reads still order by
    /// `(rank_key, id)`, so no compaction pass is needed.
    pub fn delete_project_task(&mut self, task_id: &str) -> Result<()> {
        self.transaction(|transaction| {
            Self::select_task(transaction, task_id)?;
            transaction.execute("DELETE FROM project_task WHERE id = ?1", [task_id])?;
            Ok(())
        })
    }

    /// Rewrite one project's checklist order from the client's ordered task
    /// IDs, assigning dense ranks 0, 1, 2, ... in a single transaction. The
    /// ID list must contain exactly the project's current task IDs, each
    /// once; anything else is rejected without touching the table.
    pub fn reorder_project_tasks(
        &mut self,
        project_file_id: &str,
        ordered_ids: &[String],
        now_ms: i64,
    ) -> Result<TaskList> {
        if ordered_ids.len() > MAX_PROJECT_TASKS_PER_FILE as usize {
            return Err(StorageError::Conflict);
        }
        if now_ms < 0 {
            return Err(StorageError::Conflict);
        }
        if ordered_ids
            .iter()
            .any(|id| id.is_empty() || id.contains('\0'))
        {
            return Err(StorageError::NotFound);
        }
        self.transaction(|transaction| {
            require_project_file(transaction, project_file_id)?;
            let current = Self::collect_tasks(transaction, project_file_id)?;
            if current.len() != ordered_ids.len() {
                return Err(StorageError::Conflict);
            }
            {
                let mut seen = std::collections::HashSet::with_capacity(ordered_ids.len());
                for id in ordered_ids {
                    if !seen.insert(id) {
                        return Err(StorageError::Conflict);
                    }
                    if !current.iter().any(|task| &task.id == id) {
                        return Err(StorageError::NotFound);
                    }
                }
            }
            for (rank, id) in ordered_ids.iter().enumerate() {
                transaction.execute(
                    "UPDATE project_task
                     SET rank_key = ?1, updated_at_ms = ?2
                     WHERE id = ?3 AND project_file_id = ?4",
                    rusqlite::params![rank as i64, now_ms, id, project_file_id],
                )?;
            }
            let tasks = Self::collect_tasks(transaction, project_file_id)?;
            let summary = summarize(project_file_id, &tasks);
            Ok(TaskList { tasks, summary })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ScanKind;
    use crate::publication::ScanObservation;
    use std::path::{Path, PathBuf};

    struct TaskTestDirectory(PathBuf);
    impl TaskTestDirectory {
        fn new() -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-tasks-{}", uuid::Uuid::now_v7()));
            std::fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TaskTestDirectory {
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
        stage_scan_with_session(database, root_id, files, "task-session", 1);
    }

    fn stage_scan_with_session(
        database: &mut Database,
        root_id: &str,
        files: &[(&str, u64, i64)],
        session_id: &str,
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

    fn seeded_project_file(database: &mut Database) -> String {
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        stage_scan(database, &root.id, &[("song.flp", 10, 10)]);
        database
            .connection
            .query_row("SELECT id FROM project_file", [], |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn empty_checklist_reads_zero_summary_and_appends_in_rank_order() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);

        let empty = database.list_project_tasks(&project_file_id).unwrap();
        assert!(empty.tasks.is_empty());
        assert_eq!(
            empty.summary,
            TaskSummary {
                project_file_id: project_file_id.clone(),
                total_count: 0,
                completed_count: 0,
            }
        );

        let first = database
            .add_project_task(&project_file_id, "  Mix drums  ", "Kick first", None, 100)
            .unwrap();
        assert_eq!(first.title, "Mix drums");
        assert_eq!(first.notes, "Kick first");
        assert_eq!(first.rank_key, 0);
        assert_eq!(first.completed_at_ms, None);
        assert_eq!((first.created_at_ms, first.updated_at_ms), (100, 100));

        let second = database
            .add_project_task(&project_file_id, "Master", "", Some(1_700_000_000_000), 200)
            .unwrap();
        assert_eq!(second.rank_key, 1);
        assert_eq!(second.due_date_ms, Some(1_700_000_000_000));

        let listed = database.list_project_tasks(&project_file_id).unwrap();
        assert_eq!(
            listed
                .tasks
                .iter()
                .map(|task| task.id.as_str())
                .collect::<Vec<_>>(),
            vec![first.id.as_str(), second.id.as_str()]
        );
        assert_eq!(listed.summary.total_count, 2);
        assert_eq!(listed.summary.completed_count, 0);
    }

    #[test]
    fn completion_toggle_drives_summary_and_update_edits_content() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        let first = database
            .add_project_task(&project_file_id, "One", "", None, 10)
            .unwrap();
        let second = database
            .add_project_task(&project_file_id, "Two", "", None, 11)
            .unwrap();

        let done = database.set_task_completed(&first.id, true, 50).unwrap();
        assert_eq!(done.completed_at_ms, Some(50));
        assert_eq!(done.updated_at_ms, 50);
        assert_eq!(done.title, "One");

        let listed = database.list_project_tasks(&project_file_id).unwrap();
        assert_eq!(listed.summary.total_count, 2);
        assert_eq!(listed.summary.completed_count, 1);

        let reopened = database.set_task_completed(&first.id, false, 60).unwrap();
        assert_eq!(reopened.completed_at_ms, None);
        assert_eq!(
            database
                .list_project_tasks(&project_file_id)
                .unwrap()
                .summary
                .completed_count,
            0
        );

        // Completion never touches content or rank.
        let edited = database
            .update_project_task(&second.id, Some("Two (refined)"), Some("Notes"), None, 70)
            .unwrap();
        assert_eq!(edited.title, "Two (refined)");
        assert_eq!(edited.notes, "Notes");
        assert_eq!(edited.rank_key, second.rank_key);
        assert_eq!(edited.created_at_ms, second.created_at_ms);
        assert_eq!(edited.updated_at_ms, 70);

        let cleared = database
            .update_project_task(&second.id, None, None, Some(None), 71)
            .unwrap();
        assert_eq!(cleared.due_date_ms, None);
        let dated = database
            .update_project_task(&second.id, None, None, Some(Some(5)), 72)
            .unwrap();
        assert_eq!(dated.due_date_ms, Some(5));
    }

    #[test]
    fn reorder_rewrites_dense_ranks_and_rejects_bad_orders() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        let ids = ["a", "b", "c"]
            .iter()
            .map(|title| {
                database
                    .add_project_task(&project_file_id, title, "", None, 10)
                    .unwrap()
                    .id
            })
            .collect::<Vec<_>>();

        let reversed = database
            .reorder_project_tasks(
                &project_file_id,
                &ids.iter().rev().cloned().collect::<Vec<_>>(),
                20,
            )
            .unwrap();
        assert_eq!(
            reversed
                .tasks
                .iter()
                .map(|task| task.id.as_str())
                .collect::<Vec<_>>(),
            ids.iter().rev().map(String::as_str).collect::<Vec<_>>()
        );
        assert_eq!(
            reversed
                .tasks
                .iter()
                .map(|task| task.rank_key)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );

        // Duplicate, missing, foreign, and short orders are rejected and the
        // committed order is untouched.
        let mut duplicated = vec![ids[0].clone(), ids[0].clone(), ids[1].clone()];
        assert!(matches!(
            database.reorder_project_tasks(&project_file_id, &duplicated, 21),
            Err(StorageError::Conflict)
        ));
        duplicated = vec![ids[0].clone(), "missing-task".to_owned(), ids[1].clone()];
        assert!(matches!(
            database.reorder_project_tasks(&project_file_id, &duplicated, 21),
            Err(StorageError::NotFound)
        ));
        let short = vec![ids[0].clone()];
        assert!(matches!(
            database.reorder_project_tasks(&project_file_id, &short, 21),
            Err(StorageError::Conflict)
        ));
        let over_cap = vec![String::new(); MAX_PROJECT_TASKS_PER_FILE as usize + 1];
        assert!(matches!(
            database.reorder_project_tasks(&project_file_id, &over_cap, 21),
            Err(StorageError::Conflict)
        ));
        let listed = database.list_project_tasks(&project_file_id).unwrap();
        assert_eq!(
            listed
                .tasks
                .iter()
                .map(|task| task.rank_key)
                .collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
    }

    #[test]
    fn task_writes_reject_unknown_files_bad_ids_and_bad_values() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        let other = {
            let root = database.add_scan_root("Other", "C:\\Music\\Other").unwrap();
            stage_scan_with_session(
                &mut database,
                &root.id,
                &[("other.flp", 10, 10)],
                "task-session-other",
                100,
            );
            database
                .connection
                .query_row(
                    "SELECT id FROM project_file WHERE id != ?1",
                    [&project_file_id],
                    |row| row.get::<_, String>(0),
                )
                .unwrap()
        };
        let foreign = database
            .add_project_task(&other, "Foreign", "", None, 10)
            .unwrap();

        assert!(matches!(
            database.list_project_tasks("missing-file"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.add_project_task("missing-file", "T", "", None, 10),
            Err(StorageError::NotFound)
        ));
        for bad_title in [
            "",
            "   ",
            "T\0T",
            &"x".repeat(MAX_PROJECT_TASK_TITLE_CHARS + 1),
        ] {
            assert!(
                matches!(
                    database.add_project_task(&project_file_id, bad_title, "", None, 10),
                    Err(StorageError::Conflict)
                ),
                "title rejected: {bad_title:?}"
            );
        }
        assert!(matches!(
            database.add_project_task(
                &project_file_id,
                "T",
                &"x".repeat(MAX_PROJECT_TASK_NOTES_CHARS + 1),
                None,
                10
            ),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.add_project_task(&project_file_id, "T", "", Some(-1), 10),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.add_project_task(&project_file_id, "T", "", None, -1),
            Err(StorageError::Conflict)
        ));
        // The rejected writes stored nothing.
        assert!(
            database
                .list_project_tasks(&project_file_id)
                .unwrap()
                .tasks
                .is_empty()
        );

        let task = database
            .add_project_task(&project_file_id, "Kept", "", None, 10)
            .unwrap();
        assert!(matches!(
            database.set_task_completed("missing-task", true, 11),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.delete_project_task("missing-task"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.update_project_task(&task.id, Some(""), None, None, 11),
            Err(StorageError::Conflict)
        ));
        // A task from another project is not reorderable into this one.
        assert!(matches!(
            database.reorder_project_tasks(&project_file_id, std::slice::from_ref(&foreign.id), 11),
            Err(StorageError::NotFound)
        ));
        // The one kept row is unchanged.
        assert_eq!(
            database
                .list_project_tasks(&project_file_id)
                .unwrap()
                .tasks
                .len(),
            1
        );
    }

    #[test]
    fn checklist_is_capped_survives_rescan_and_cascades_with_the_file() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        for index in 0..MAX_PROJECT_TASKS_PER_FILE {
            database
                .add_project_task(&project_file_id, &format!("Task {index}"), "", None, 10)
                .unwrap();
        }
        assert!(matches!(
            database.add_project_task(&project_file_id, "One too many", "", None, 10),
            Err(StorageError::Conflict)
        ));

        // Restart plus a rescan publishing the same file never touches tasks.
        let root_id: String = database
            .connection
            .query_row(
                "SELECT scan_root_id FROM file_location WHERE project_file_id = ?1 LIMIT 1",
                [&project_file_id],
                |row| row.get(0),
            )
            .unwrap();
        drop(database);
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(
            database
                .list_project_tasks(&project_file_id)
                .unwrap()
                .summary
                .total_count,
            MAX_PROJECT_TASKS_PER_FILE
        );
        stage_scan_with_session(
            &mut database,
            &root_id,
            &[("song.flp", 10, 10)],
            "task-session-rescan",
            100,
        );
        assert_eq!(
            database
                .list_project_tasks(&project_file_id)
                .unwrap()
                .summary
                .total_count,
            MAX_PROJECT_TASKS_PER_FILE
        );

        // Deleting a task keeps the rest ordered; deleting the file row
        // cascades the whole checklist away.
        let listed = database.list_project_tasks(&project_file_id).unwrap();
        let victim = listed.tasks[0].id.clone();
        database.delete_project_task(&victim).unwrap();
        let after = database.list_project_tasks(&project_file_id).unwrap();
        assert_eq!(after.summary.total_count, MAX_PROJECT_TASKS_PER_FILE - 1);
        assert!(after.tasks.iter().all(|task| task.id != victim));
        let ranks = after
            .tasks
            .iter()
            .map(|task| task.rank_key)
            .collect::<Vec<_>>();
        let mut sorted = ranks.clone();
        sorted.sort_unstable();
        assert_eq!(ranks, sorted);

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
            database.list_project_tasks(&project_file_id),
            Err(StorageError::NotFound)
        ));
    }

    fn reset_stored_task(database: &mut Database, task: &ProjectTask) {
        database
            .connection
            .execute(
                "UPDATE project_task
                 SET title = ?1, notes = ?2, completed_at_ms = ?3,
                     due_date_ms = ?4, rank_key = ?5, created_at_ms = ?6,
                     updated_at_ms = ?7
                 WHERE id = ?8",
                rusqlite::params![
                    task.title,
                    task.notes,
                    task.completed_at_ms,
                    task.due_date_ms,
                    task.rank_key,
                    task.created_at_ms,
                    task.updated_at_ms,
                    task.id,
                ],
            )
            .unwrap();
    }

    fn insert_stored_tasks(
        database: &mut Database,
        project_file_id: &str,
        count: usize,
    ) -> Vec<String> {
        let ids = (0..count)
            .map(|index| format!("stored-task-{index:04}"))
            .collect::<Vec<_>>();
        let transaction = database.connection.transaction().unwrap();
        for (rank, id) in ids.iter().enumerate() {
            transaction
                .execute(
                    "INSERT INTO project_task
                         (id, project_file_id, title, notes, completed_at_ms,
                          due_date_ms, rank_key, created_at_ms, updated_at_ms)
                     VALUES (?1, ?2, ?3, '', NULL, NULL, ?4, 10, 10)",
                    rusqlite::params![
                        id,
                        project_file_id,
                        format!("Task {rank}"),
                        i64::try_from(rank).unwrap(),
                    ],
                )
                .unwrap();
        }
        transaction.commit().unwrap();
        ids
    }

    #[test]
    fn title_limit_measures_the_trimmed_stored_title() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);

        let max_title = "é".repeat(MAX_PROJECT_TASK_TITLE_CHARS);
        let padded = format!(" \t{max_title}\r\n ");
        let added = database
            .add_project_task(&project_file_id, &padded, "", None, 10)
            .expect("surrounding whitespace is trimmed before the character bound");
        assert_eq!(added.title, max_title);
        assert_eq!(added.title.chars().count(), MAX_PROJECT_TASK_TITLE_CHARS);

        let updated_title = format!("\n{}\t", "b".repeat(MAX_PROJECT_TASK_TITLE_CHARS));
        let updated = database
            .update_project_task(&added.id, Some(&updated_title), None, None, 20)
            .unwrap();
        assert_eq!(updated.title, "b".repeat(MAX_PROJECT_TASK_TITLE_CHARS));

        assert!(matches!(
            database.add_project_task(
                &project_file_id,
                &format!(" {}", "x".repeat(MAX_PROJECT_TASK_TITLE_CHARS + 1)),
                "",
                None,
                30
            ),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.update_project_task(&added.id, Some(&format!("{max_title}x")), None, None, 31),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.add_project_task(&project_file_id, " \t", "", None, 32),
            Err(StorageError::Conflict)
        ));
        assert!(matches!(
            database.add_project_task(
                &project_file_id,
                &format!("  {}  ", "x".repeat(MAX_PROJECT_TASK_TITLE_CHARS + 1)),
                "",
                None,
                33
            ),
            Err(StorageError::Conflict)
        ));
        assert_eq!(
            database
                .list_project_tasks(&project_file_id)
                .unwrap()
                .tasks
                .len(),
            1
        );
    }

    #[test]
    fn task_list_read_cap_fails_closed_on_over_cap_stored_rows() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);

        let count = usize::try_from(MAX_PROJECT_TASKS_PER_FILE).unwrap();
        let ids = insert_stored_tasks(&mut database, &project_file_id, count);
        let listed = database.list_project_tasks(&project_file_id).unwrap();
        assert_eq!(listed.tasks.len(), ids.len());
        assert_eq!(listed.summary.total_count, MAX_PROJECT_TASKS_PER_FILE);

        database
            .connection
            .execute(
                "INSERT INTO project_task
                     (id, project_file_id, title, notes, completed_at_ms,
                      due_date_ms, rank_key, created_at_ms, updated_at_ms)
                 VALUES ('stored-task-over-cap', ?1, 'Overflow', '', NULL, NULL, ?2, 10, 10)",
                rusqlite::params![project_file_id, MAX_PROJECT_TASKS_PER_FILE],
            )
            .unwrap();
        assert!(matches!(
            database.list_project_tasks(&project_file_id),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn task_reorder_rejects_over_cap_stored_rows_without_mutating() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);

        let count = usize::try_from(MAX_PROJECT_TASKS_PER_FILE).unwrap() + 1;
        let ids = insert_stored_tasks(&mut database, &project_file_id, count);
        let reversed = ids.iter().rev().cloned().collect::<Vec<_>>();
        assert!(matches!(
            database.reorder_project_tasks(&project_file_id, &reversed, 50),
            Err(StorageError::InvalidSchema)
        ));
        let (rank, updated_at): (i64, i64) = database
            .connection
            .query_row(
                "SELECT rank_key, updated_at_ms FROM project_task WHERE id = ?1",
                [&ids[0]],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!((rank, updated_at), (0, 10));
    }

    #[test]
    fn malformed_stored_task_rows_fail_closed_without_mutation() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        let added = database
            .add_project_task(&project_file_id, "Baseline", "Baseline notes", Some(5), 10)
            .unwrap();
        let baseline = database.set_task_completed(&added.id, true, 20).unwrap();

        // A same-user SQLite writer or damaged schema can bypass the table
        // CHECK constraints; cover both CHECK-allowed NUL/untrimmed values and
        // CHECK-forbidden empty/overlong/negative values.
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON")
            .unwrap();
        let overlong_title = "x".repeat(MAX_PROJECT_TASK_TITLE_CHARS + 1);
        let overlong_notes = "n".repeat(MAX_PROJECT_TASK_NOTES_CHARS + 1);
        let cases = [
            ("empty title", "title", ""),
            ("whitespace title", "title", "   "),
            ("overlong title", "title", overlong_title.as_str()),
            ("overlong notes", "notes", overlong_notes.as_str()),
        ];
        for (label, column, value) in cases {
            reset_stored_task(&mut database, &baseline);
            database
                .connection
                .execute(
                    &format!("UPDATE project_task SET {column} = ?1 WHERE id = ?2"),
                    rusqlite::params![value, baseline.id],
                )
                .unwrap();
            assert!(
                matches!(
                    database.list_project_tasks(&project_file_id),
                    Err(StorageError::InvalidSchema)
                ),
                "list accepted {label}"
            );
            assert!(
                matches!(
                    database.update_project_task(&baseline.id, None, Some("Attempted"), None, 30),
                    Err(StorageError::InvalidSchema)
                ),
                "update accepted {label}"
            );
            assert!(
                matches!(
                    database.set_task_completed(&baseline.id, false, 40),
                    Err(StorageError::InvalidSchema)
                ),
                "completion accepted {label}"
            );
            let (notes, updated_at): (String, i64) = database
                .connection
                .query_row(
                    "SELECT notes, updated_at_ms FROM project_task WHERE id = ?1",
                    [&baseline.id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            let expected_notes = if column == "notes" {
                value
            } else {
                baseline.notes.as_str()
            };
            assert_eq!(notes.as_str(), expected_notes, "update mutated {label}");
            assert_eq!(
                updated_at, baseline.updated_at_ms,
                "completion mutated {label}"
            );
        }

        for (label, column, value) in [
            ("NUL title", "title", "Bad\0Title"),
            ("NUL notes", "notes", "Bad\0Notes"),
            ("padded title", "title", " padded "),
        ] {
            reset_stored_task(&mut database, &baseline);
            database
                .connection
                .execute(
                    &format!("UPDATE project_task SET {column} = ?1 WHERE id = ?2"),
                    rusqlite::params![value, baseline.id],
                )
                .unwrap();
            assert!(
                matches!(
                    database.list_project_tasks(&project_file_id),
                    Err(StorageError::InvalidSchema)
                ),
                "list accepted {label}"
            );
        }

        for (label, column) in [
            ("completed stamp", "completed_at_ms"),
            ("due stamp", "due_date_ms"),
            ("rank", "rank_key"),
            ("created stamp", "created_at_ms"),
            ("updated stamp", "updated_at_ms"),
        ] {
            reset_stored_task(&mut database, &baseline);
            database
                .connection
                .execute(
                    &format!("UPDATE project_task SET {column} = -1 WHERE id = ?1"),
                    [&baseline.id],
                )
                .unwrap();
            assert!(
                matches!(
                    database.list_project_tasks(&project_file_id),
                    Err(StorageError::InvalidSchema)
                ),
                "list accepted negative {label}"
            );
            assert!(
                matches!(
                    database.update_project_task(&baseline.id, None, Some("Attempted"), None, 30),
                    Err(StorageError::InvalidSchema)
                ),
                "update accepted negative {label}"
            );
            let (notes, updated_at): (String, i64) = database
                .connection
                .query_row(
                    "SELECT notes, updated_at_ms FROM project_task WHERE id = ?1",
                    [&baseline.id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap();
            assert_eq!(notes, baseline.notes, "update mutated negative {label}");
            if column != "updated_at_ms" {
                assert_eq!(
                    updated_at, baseline.updated_at_ms,
                    "update mutated stamp for negative {label}"
                );
            }
        }

        reset_stored_task(&mut database, &baseline);
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = OFF")
            .unwrap();
        assert_eq!(
            database.list_project_tasks(&project_file_id).unwrap().tasks,
            vec![baseline]
        );
    }

    #[test]
    fn stored_task_exact_boundaries_remain_readable() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        let title = "é".repeat(MAX_PROJECT_TASK_TITLE_CHARS);
        let notes = "n".repeat(MAX_PROJECT_TASK_NOTES_CHARS);
        let added = database
            .add_project_task(&project_file_id, &title, &notes, Some(i64::MAX), 10)
            .unwrap();
        let completed = database
            .set_task_completed(&added.id, true, i64::MAX)
            .unwrap();
        assert_eq!(completed.title, title);
        assert_eq!(completed.notes, notes);
        assert_eq!(completed.due_date_ms, Some(i64::MAX));
        assert_eq!(completed.completed_at_ms, Some(i64::MAX));
        let listed = database.list_project_tasks(&project_file_id).unwrap();
        assert_eq!(listed.tasks, vec![completed]);
        assert_eq!(listed.summary.total_count, 1);
        assert_eq!(listed.summary.completed_count, 1);
    }

    #[test]
    fn task_rank_ceiling_and_negative_stored_rank_fail_closed_on_append() {
        let directory = TaskTestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let project_file_id = seeded_project_file(&mut database);
        let first = database
            .add_project_task(&project_file_id, "First", "", None, 10)
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_task SET rank_key = ?1 WHERE id = ?2",
                rusqlite::params![i64::MAX, first.id],
            )
            .unwrap();
        assert!(matches!(
            database.add_project_task(&project_file_id, "Overflow", "", None, 20),
            Err(StorageError::Conflict)
        ));
        let count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM project_task", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);

        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON")
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_task SET rank_key = -1 WHERE id = ?1",
                [&first.id],
            )
            .unwrap();
        assert!(matches!(
            database.add_project_task(&project_file_id, "Negative", "", None, 30),
            Err(StorageError::InvalidSchema)
        ));
        let count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM project_task", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);
        assert!(matches!(
            database.list_project_tasks(&project_file_id),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn upgrades_v12_to_latest_with_empty_checklists() {
        use crate::migrations::MIGRATIONS;
        let directory = TaskTestDirectory::new();
        let project_file_id = {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..12]).unwrap();
            fixture.set_startup_view(crate::StartupView::Board).unwrap();
            seeded_project_file(&mut fixture)
        };
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(database.startup_view().unwrap(), crate::StartupView::Board);
        let listed = database.list_project_tasks(&project_file_id).unwrap();
        assert!(listed.tasks.is_empty());
        assert_eq!(listed.summary.total_count, 0);
        let added = database
            .add_project_task(&project_file_id, "After upgrade", "", None, 20)
            .unwrap();
        assert_eq!(added.rank_key, 0);
    }
}
