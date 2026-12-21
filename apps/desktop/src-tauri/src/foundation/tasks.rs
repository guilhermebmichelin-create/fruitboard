//! Ordered project tasks/checklists with a completion summary
//! (migration 016 slice, ROADMAP Phase 5 item 7).
//!
//! Tasks live on the Board surface beside stage/progress: one ordered
//! checklist per project file plus total/completed counts. The desktop
//! validates the envelope and rejects malformed IDs before touching
//! storage; storage enforces bounds, ordering, and the unknown-file/task
//! mapping. A rejected write never mutates the checklist.

use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{Database, MAX_PROJECT_TASKS_PER_FILE, ProjectTask, TaskList};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_TASK_REQUEST_BYTES: usize = 16 * 1024;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_SAFE_JSON_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListProjectTasksRequest {
    schema_version: u64,
    project_file_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AddProjectTaskRequest {
    schema_version: u64,
    project_file_id: String,
    title: String,
    #[serde(default)]
    notes: Option<String>,
    #[serde(default)]
    due_date_ms: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UpdateProjectTaskRequest {
    schema_version: u64,
    task_id: String,
    /// Non-nullable patch fields: absent leaves the value unchanged, while an
    /// explicit JSON null is rejected instead of silently dropped.
    #[serde(default, deserialize_with = "deserialize_present_non_null")]
    title: Option<String>,
    #[serde(default, deserialize_with = "deserialize_present_non_null")]
    notes: Option<String>,
    /// Tri-state due date: absent leaves it unchanged, null clears it, a
    /// number sets it (validated by the command and storage). `Option` alone
    /// cannot distinguish absent from null, so an explicit deserializer
    /// preserves the middle state.
    #[serde(default, deserialize_with = "deserialize_optional_due_date")]
    due_date_ms: Option<Option<i64>>,
}

/// Non-nullable patch fields distinguish absent (leave unchanged) from an
/// explicit JSON null, which fails deserialization instead of applying a
/// partial update or advancing `updated_at_ms` without changing content.
fn deserialize_present_non_null<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

/// Keeps `{"dueDateMs": null}` distinct from a missing `dueDateMs`:
/// missing means "leave unchanged" (`None`), present null means "clear"
/// (`Some(None)`), and a number means "set" (`Some(Some(_))`).
fn deserialize_optional_due_date<'de, D>(deserializer: D) -> Result<Option<Option<i64>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Option::<i64>::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetTaskCompletedRequest {
    schema_version: u64,
    task_id: String,
    completed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DeleteProjectTaskRequest {
    schema_version: u64,
    task_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReorderProjectTasksRequest {
    schema_version: u64,
    project_file_id: String,
    ordered_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TaskResponse {
    id: String,
    project_file_id: String,
    title: String,
    notes: String,
    completed_at_ms: Option<i64>,
    due_date_ms: Option<i64>,
    rank_key: i64,
    created_at_ms: i64,
    updated_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TaskListResponse {
    project_file_id: String,
    tasks: Vec<TaskResponse>,
    total_count: i64,
    completed_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TaskDeletedResponse {
    task_id: String,
}

pub(crate) struct TaskService {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
}

impl TaskService {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        Self { database, clock }
    }

    fn now_millis(&self) -> i64 {
        i64::try_from(self.clock.now_millis())
            .unwrap_or(MAX_SAFE_JSON_INTEGER)
            .min(MAX_SAFE_JSON_INTEGER)
    }

    fn list(&self, project_file_id: String) -> Result<TaskListResponse, AppError> {
        reject_malformed_id(&project_file_id)?;
        let database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .list_project_tasks(&project_file_id)
            .map_err(map_task_error)
            .map(|list| to_task_list(&list))
    }

    fn add(
        &self,
        project_file_id: String,
        title: String,
        notes: Option<String>,
        due_date_ms: Option<i64>,
    ) -> Result<TaskResponse, AppError> {
        reject_malformed_id(&project_file_id)?;
        validate_due_date(due_date_ms)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .add_project_task(
                &project_file_id,
                &title,
                notes.as_deref().unwrap_or(""),
                due_date_ms,
                self.now_millis(),
            )
            .map_err(map_task_error)
            .map(|task| to_task(&task))
    }

    fn update(
        &self,
        task_id: String,
        title: Option<String>,
        notes: Option<String>,
        due_date_ms: Option<Option<i64>>,
    ) -> Result<TaskResponse, AppError> {
        reject_malformed_id(&task_id)?;
        if let Some(due) = due_date_ms {
            validate_due_date(due)?;
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .update_project_task(
                &task_id,
                title.as_deref(),
                notes.as_deref(),
                due_date_ms,
                self.now_millis(),
            )
            .map_err(map_task_error)
            .map(|task| to_task(&task))
    }

    fn set_completed(&self, task_id: String, completed: bool) -> Result<TaskResponse, AppError> {
        reject_malformed_id(&task_id)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_task_completed(&task_id, completed, self.now_millis())
            .map_err(map_task_error)
            .map(|task| to_task(&task))
    }

    fn delete(&self, task_id: String) -> Result<TaskDeletedResponse, AppError> {
        reject_malformed_id(&task_id)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .delete_project_task(&task_id)
            .map_err(map_task_error)?;
        Ok(TaskDeletedResponse { task_id })
    }

    fn reorder(
        &self,
        project_file_id: String,
        ordered_ids: Vec<String>,
    ) -> Result<TaskListResponse, AppError> {
        reject_malformed_id(&project_file_id)?;
        let within_task_cap =
            i64::try_from(ordered_ids.len()).is_ok_and(|len| len <= MAX_PROJECT_TASKS_PER_FILE);
        if !within_task_cap || ordered_ids.iter().any(|id| !valid_opaque_id(id)) {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .reorder_project_tasks(&project_file_id, &ordered_ids, self.now_millis())
            .map_err(map_task_error)
            .map(|list| to_task_list(&list))
    }
}

/// Malformed IDs fail closed before any storage read: an empty, NUL-bearing,
/// oversized, or non-opaque value (for example a path-shaped string) can never
/// name a task or a project file.
fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn reject_malformed_id(id: &str) -> Result<(), AppError> {
    if !valid_opaque_id(id) {
        return Err(invalid_request());
    }
    Ok(())
}

/// Due dates are user-supplied JSON integers whose value must survive a
/// JavaScript Number round trip; negative or unsafe values are rejected
/// before storage instead of being silently rounded by the renderer.
fn validate_due_date(due_date_ms: Option<i64>) -> Result<(), AppError> {
    if due_date_ms.is_some_and(|stamp| !(0..=MAX_SAFE_JSON_INTEGER).contains(&stamp)) {
        return Err(invalid_request());
    }
    Ok(())
}

/// Bound the decoded request before serde allocation. The ceiling covers the
/// largest valid task request: 2,000 note characters and a 200-character
/// title, both conservatively JSON-escaped up to six bytes per character.
fn bounded_json(value: Option<serde_json::Value>) -> Result<serde_json::Value, AppError> {
    let Some(value) = value else {
        return Err(invalid_request());
    };
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid_request())?;
    if bytes.len() > MAX_TASK_REQUEST_BYTES {
        return Err(invalid_request());
    }
    Ok(value)
}

/// Storage errors on the task surface use fixed Board diagnostics. A
/// `Conflict` here is always a rejected client value (oversize/blank
/// title, oversize notes, negative stamp, over-cap checklist, or a bad
/// reorder), never a scan-root race, so it maps to `invalid_request`.
/// `NotFound` distinguishes an unknown task from an unknown project file.
fn map_task_error(error: fruitboard_storage::StorageError) -> AppError {
    match error {
        fruitboard_storage::StorageError::Busy => {
            AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
        }
        fruitboard_storage::StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardTask)
        }
        fruitboard_storage::StorageError::Conflict => invalid_request(),
        _ => map_storage_error(error),
    }
}

fn to_task(task: &ProjectTask) -> TaskResponse {
    TaskResponse {
        id: task.id.clone(),
        project_file_id: task.project_file_id.clone(),
        title: task.title.clone(),
        notes: task.notes.clone(),
        completed_at_ms: task.completed_at_ms,
        due_date_ms: task.due_date_ms,
        rank_key: task.rank_key,
        created_at_ms: task.created_at_ms,
        updated_at_ms: task.updated_at_ms,
    }
}

fn to_task_list(list: &TaskList) -> TaskListResponse {
    TaskListResponse {
        project_file_id: list.summary.project_file_id.clone(),
        tasks: list.tasks.iter().map(to_task).collect(),
        total_count: list.summary.total_count,
        completed_count: list.summary.completed_count,
    }
}

pub(crate) fn handle_list_project_tasks(
    commands: &CommandRuntime,
    tasks: &TaskService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TaskListResponse> {
    commands.execute("list_project_tasks", move || {
        let request: ListProjectTasksRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        tasks.list(request.project_file_id)
    })
}

pub(crate) fn handle_add_project_task(
    commands: &CommandRuntime,
    tasks: &TaskService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TaskResponse> {
    commands.execute("add_project_task", move || {
        let request: AddProjectTaskRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        tasks.add(
            request.project_file_id,
            request.title,
            request.notes,
            request.due_date_ms,
        )
    })
}

pub(crate) fn handle_update_project_task(
    commands: &CommandRuntime,
    tasks: &TaskService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TaskResponse> {
    commands.execute("update_project_task", move || {
        let request: UpdateProjectTaskRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        tasks.update(
            request.task_id,
            request.title,
            request.notes,
            request.due_date_ms,
        )
    })
}

pub(crate) fn handle_set_task_completed(
    commands: &CommandRuntime,
    tasks: &TaskService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TaskResponse> {
    commands.execute("set_task_completed", move || {
        let request: SetTaskCompletedRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        tasks.set_completed(request.task_id, request.completed)
    })
}

pub(crate) fn handle_delete_project_task(
    commands: &CommandRuntime,
    tasks: &TaskService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TaskDeletedResponse> {
    commands.execute("delete_project_task", move || {
        let request: DeleteProjectTaskRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        tasks.delete(request.task_id)
    })
}

pub(crate) fn handle_reorder_project_tasks(
    commands: &CommandRuntime,
    tasks: &TaskService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TaskListResponse> {
    commands.execute("reorder_project_tasks", move || {
        let request: ReorderProjectTasksRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        tasks.reorder(request.project_file_id, request.ordered_ids)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use serde_json::json;
    use std::path::PathBuf;

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-tasks-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("task test dir");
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

    fn test_service(directory: &TestDirectory) -> TaskService {
        TaskService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("task test db"),
            )),
            Arc::new(FakeClock::new(1_234)),
        )
    }

    fn seed_scan(tasks: &TaskService) -> String {
        use fruitboard_storage::{ScanKind, ScanObservation};
        let database = tasks.database.clone();
        let mut locked = database.lock().unwrap();
        let root = locked
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        locked.begin_scan_session("task-session", 1).unwrap();
        locked.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
        let lease = locked
            .lease_next_scan("task-session", 3, 100)
            .unwrap()
            .unwrap();
        locked
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                4,
            )
            .unwrap();
        locked
            .stage_scan_observations(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                5,
                &[ScanObservation {
                    locator_key: "v1:i:song.flp".to_owned(),
                    relative_path: "song.flp".to_owned(),
                    byte_size: 10,
                    modified_at_ns: 10,
                    identity: None,
                }],
            )
            .unwrap();
        locked
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                6,
            )
            .unwrap();
        let file_id = locked.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        drop(locked);
        file_id
    }

    fn runtime() -> (CommandRuntime, Arc<RecordingLogSink>) {
        let logs = Arc::new(RecordingLogSink::default());
        (
            CommandRuntime::new(
                Arc::new(FakeClock::new(1_234)),
                Arc::new(FakeIdGenerator::new(1)),
                logs.clone(),
            ),
            logs,
        )
    }

    #[test]
    fn task_commands_round_trip_with_summary_and_fixed_diagnostics() {
        let directory = TestDirectory::new();
        let tasks = test_service(&directory);
        let project_file_id = seed_scan(&tasks);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_list_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["tasks"].as_array().unwrap().len(), 0);
        assert_eq!(listed["data"]["totalCount"], 0);
        assert_eq!(listed["data"]["completedCount"], 0);

        let (commands, _) = runtime();
        let added = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "  Mix drums  ",
                "notes": "Kick first",
            })),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");
        assert_eq!(added["data"]["title"], "Mix drums");
        assert_eq!(added["data"]["rankKey"], 0);
        assert_eq!(added["data"]["completedAtMs"], serde_json::Value::Null);
        let task_id = added["data"]["id"].as_str().unwrap().to_owned();

        let (commands, _) = runtime();
        let second = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Master",
                "dueDateMs": 1_700_000_000_000_i64,
            })),
        ))
        .unwrap();
        assert_eq!(second["data"]["rankKey"], 1);
        assert_eq!(second["data"]["dueDateMs"], 1_700_000_000_000_i64);
        let second_id = second["data"]["id"].as_str().unwrap().to_owned();

        let (commands, _) = runtime();
        let completed = serde_json::to_value(handle_set_task_completed(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": task_id,
                "completed": true,
            })),
        ))
        .unwrap();
        assert_eq!(completed["data"]["completedAtMs"], 1234);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_list_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalCount"], 2);
        assert_eq!(listed["data"]["completedCount"], 1);

        // Reorder, edit, then delete the second task.
        let (commands, _) = runtime();
        let reordered = serde_json::to_value(handle_reorder_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "orderedIds": [second_id, task_id],
            })),
        ))
        .unwrap();
        assert_eq!(reordered["data"]["tasks"][0]["id"], second_id);
        assert_eq!(reordered["data"]["tasks"][0]["rankKey"], 0);

        let (commands, _) = runtime();
        let updated = serde_json::to_value(handle_update_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": second_id,
                "notes": "Refined",
                "dueDateMs": null,
            })),
        ))
        .unwrap();
        assert_eq!(updated["data"]["notes"], "Refined");
        assert_eq!(updated["data"]["dueDateMs"], serde_json::Value::Null);

        let (commands, _) = runtime();
        let deleted = serde_json::to_value(handle_delete_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": second_id,
            })),
        ))
        .unwrap();
        assert_eq!(deleted["status"], "ok");
        assert_eq!(deleted["data"]["taskId"], second_id);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_list_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalCount"], 1);
        assert_eq!(listed["data"]["completedCount"], 1);
    }

    #[test]
    fn task_commands_reject_unknown_and_malformed_requests() {
        let directory = TestDirectory::new();
        let tasks = test_service(&directory);
        let project_file_id = seed_scan(&tasks);

        let (commands, _) = runtime();
        let unknown_file = serde_json::to_value(handle_list_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": "missing-file",
            })),
        ))
        .unwrap();
        assert_eq!(unknown_file["error"]["code"], "not_found");

        let (commands, _) = runtime();
        let unknown_task = serde_json::to_value(handle_set_task_completed(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": "missing-task",
                "completed": true,
            })),
        ))
        .unwrap();
        assert_eq!(unknown_task["error"]["code"], "not_found");

        let (commands, _) = runtime();
        let blank_title = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "   ",
            })),
        ))
        .unwrap();
        assert_eq!(blank_title["error"]["code"], "invalid_request");

        let (commands, _) = runtime();
        let nul_id = serde_json::to_value(handle_delete_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": "a\0b",
            })),
        ))
        .unwrap();
        assert_eq!(nul_id["error"]["code"], "invalid_request");

        let (commands, _) = runtime();
        let extra = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Kept?",
                "extra": true,
            })),
        ))
        .unwrap();
        assert_eq!(extra["error"]["code"], "invalid_request");

        // The rejected writes stored nothing: the checklist is still empty.
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_list_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalCount"], 0);
    }

    #[test]
    fn task_update_rejects_null_non_nullable_fields_without_mutation() {
        let directory = TestDirectory::new();
        let clock = Arc::new(FakeClock::new(100));
        let tasks = TaskService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("task test db"),
            )),
            clock.clone(),
        );
        let project_file_id = seed_scan(&tasks);

        let (commands, _) = runtime();
        let added = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Original title",
                "notes": "Original notes",
            })),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");
        let task_id = added["data"]["id"].as_str().unwrap().to_owned();

        clock.set(500);
        for request in [
            json!({
                "schemaVersion": 1,
                "taskId": task_id,
                "title": null,
                "notes": "Mutated notes",
            }),
            json!({
                "schemaVersion": 1,
                "taskId": task_id,
                "title": "Mutated title",
                "notes": null,
            }),
        ] {
            let (commands, _) = runtime();
            let response =
                serde_json::to_value(handle_update_project_task(&commands, &tasks, Some(request)))
                    .unwrap();
            assert_eq!(
                response["error"]["code"], "invalid_request",
                "non-nullable task patch fields must reject explicit null"
            );
        }

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_list_project_tasks(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["tasks"][0]["title"], "Original title");
        assert_eq!(listed["data"]["tasks"][0]["notes"], "Original notes");
        assert_eq!(listed["data"]["tasks"][0]["updatedAtMs"], 100);
    }

    #[test]
    fn task_commands_reject_unsafe_due_dates_and_malformed_ids() {
        let directory = TestDirectory::new();
        let tasks = test_service(&directory);
        let project_file_id = seed_scan(&tasks);
        const UNSAFE_STAMP: i64 = 9_007_199_254_740_992;
        const MAX_SAFE_STAMP: i64 = 9_007_199_254_740_991;

        let (commands, _) = runtime();
        let unsafe_add = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Unsafe due",
                "dueDateMs": UNSAFE_STAMP,
            })),
        ))
        .unwrap();
        assert_eq!(unsafe_add["error"]["code"], "invalid_request");

        let (commands, _) = runtime();
        let added = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Valid task",
            })),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");
        let task_id = added["data"]["id"].as_str().unwrap().to_owned();

        let (commands, _) = runtime();
        let unsafe_update = serde_json::to_value(handle_update_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": task_id,
                "dueDateMs": UNSAFE_STAMP,
            })),
        ))
        .unwrap();
        assert_eq!(unsafe_update["error"]["code"], "invalid_request");

        let (commands, _) = runtime();
        let max_safe_add = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Max safe due",
                "dueDateMs": MAX_SAFE_STAMP,
            })),
        ))
        .unwrap();
        assert_eq!(max_safe_add["status"], "ok");
        assert_eq!(max_safe_add["data"]["dueDateMs"], MAX_SAFE_STAMP);

        for (command, request) in [
            (
                "list",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": "C:\\Private\\project-root",
                }),
            ),
            (
                "list",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": "a".repeat(129),
                }),
            ),
            (
                "add",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": "C:\\Private\\project-root",
                    "title": "Must not be stored",
                }),
            ),
            (
                "delete",
                json!({
                    "schemaVersion": 1,
                    "taskId": "tasks/../../escape",
                }),
            ),
            (
                "complete",
                json!({
                    "schemaVersion": 1,
                    "taskId": "a".repeat(129),
                    "completed": true,
                }),
            ),
            (
                "reorder",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "orderedIds": ["tasks/../../escape"],
                }),
            ),
        ] {
            let (commands, _) = runtime();
            let response = match command {
                "list" => serde_json::to_value(handle_list_project_tasks(
                    &commands,
                    &tasks,
                    Some(request),
                ))
                .unwrap(),
                "add" => {
                    serde_json::to_value(handle_add_project_task(&commands, &tasks, Some(request)))
                        .unwrap()
                }
                "delete" => serde_json::to_value(handle_delete_project_task(
                    &commands,
                    &tasks,
                    Some(request),
                ))
                .unwrap(),
                "complete" => serde_json::to_value(handle_set_task_completed(
                    &commands,
                    &tasks,
                    Some(request),
                ))
                .unwrap(),
                "reorder" => serde_json::to_value(handle_reorder_project_tasks(
                    &commands,
                    &tasks,
                    Some(request),
                ))
                .unwrap(),
                _ => unreachable!(),
            };
            assert_eq!(
                response["error"]["code"], "invalid_request",
                "{command} must reject malformed IDs before storage access"
            );
        }
    }

    #[test]
    fn task_timestamps_are_clamped_to_the_safe_json_integer_range() {
        let directory = TestDirectory::new();
        let tasks = TaskService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("task test db"),
            )),
            Arc::new(FakeClock::new(u64::MAX)),
        );
        let project_file_id = seed_scan(&tasks);
        const MAX_SAFE_STAMP: i64 = 9_007_199_254_740_991;

        let (commands, _) = runtime();
        let added = serde_json::to_value(handle_add_project_task(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Overflow clock",
            })),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");
        assert_eq!(added["data"]["createdAtMs"], MAX_SAFE_STAMP);
        assert_eq!(added["data"]["updatedAtMs"], MAX_SAFE_STAMP);
        let task_id = added["data"]["id"].as_str().unwrap().to_owned();

        let (commands, _) = runtime();
        let completed = serde_json::to_value(handle_set_task_completed(
            &commands,
            &tasks,
            Some(json!({
                "schemaVersion": 1,
                "taskId": task_id,
                "completed": true,
            })),
        ))
        .unwrap();
        assert_eq!(completed["status"], "ok");
        assert_eq!(completed["data"]["completedAtMs"], MAX_SAFE_STAMP);
        assert_eq!(completed["data"]["updatedAtMs"], MAX_SAFE_STAMP);
    }
}
