//! Per-project semantic timeline (migration 016 read side).
//!
//! The timeline is history, not state: board stage/progress changes and
//! completed-scan file transitions recorded atomically with their mutation.
//! This module only reads the committed `activity_event` ledger through the
//! one native database owner. Payloads carry small closed vocabularies (stage
//! IDs, progress numbers) and never paths or extracted facts.

use super::{AppError, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{ActivityCursor, Database, MAX_ACTIVITY_PAGE_SIZE};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct TimelineCursorRequest {
    occurred_at_ms: String,
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetProjectTimelineRequest {
    schema_version: u64,
    project_file_id: String,
    cursor: Option<TimelineCursorRequest>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TimelineEventResponse {
    id: String,
    project_file_id: String,
    event_type: String,
    occurred_at: String,
    actor: String,
    detail: TimelineDetail,
    source_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub(crate) enum TimelineDetail {
    StageChanged {
        #[serde(rename = "fromStageId")]
        from_stage_id: String,
        #[serde(rename = "toStageId")]
        to_stage_id: String,
    },
    ProgressChanged {
        #[serde(rename = "fromProgress")]
        from_progress: Option<i64>,
        #[serde(rename = "toProgress")]
        to_progress: Option<i64>,
    },
    ScanEvent {},
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TimelineResponse {
    events: Vec<TimelineEventResponse>,
    total_count: i64,
    has_more: bool,
}

pub(crate) struct TimelineService {
    database: Arc<Mutex<Database>>,
}

impl TimelineService {
    pub(crate) fn new(database: Arc<Mutex<Database>>) -> Self {
        Self { database }
    }

    fn get_timeline(
        &self,
        project_file_id: String,
        cursor: Option<TimelineCursorRequest>,
    ) -> Result<TimelineResponse, AppError> {
        if project_file_id.is_empty() || project_file_id.contains('\0') {
            return Err(invalid_request());
        }
        let cursor = cursor
            .map(|request| {
                if request.id.is_empty() || request.id.contains('\0') {
                    return Err(invalid_request());
                }
                let occurred_at_ms = parse_cursor_ms(&request.occurred_at_ms)?;
                Ok::<_, AppError>(ActivityCursor {
                    occurred_at_ms,
                    id: request.id,
                })
            })
            .transpose()?;
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let page = database
            .list_activity_events(&project_file_id, cursor.as_ref(), MAX_ACTIVITY_PAGE_SIZE)
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                fruitboard_storage::StorageError::InvalidCursor => invalid_request(),
                other => map_storage_error(other),
            })?;
        let mut events = Vec::with_capacity(page.events.len());
        for event in &page.events {
            events.push(TimelineEventResponse {
                id: event.id.clone(),
                project_file_id: event.project_file_id.clone(),
                event_type: event.event_type.as_str().to_owned(),
                occurred_at: super::scan_console::unix_ms_to_rfc3339(event.occurred_at_ms),
                actor: event.actor.as_str().to_owned(),
                detail: timeline_detail(event.event_type, &event.payload_json)?,
                source_id: event.source_entity_id.clone(),
            });
        }
        Ok(TimelineResponse {
            events,
            total_count: page.total_count,
            has_more: page.has_more,
        })
    }
}

/// Canonical unsigned decimal milliseconds: the cursor round-trips the exact
/// committed stamp without floating-point or calendar parsing.
fn parse_cursor_ms(value: &str) -> Result<i64, AppError> {
    if value.is_empty()
        || (value.len() > 1 && value.starts_with('0'))
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(invalid_request());
    }
    let parsed: i64 = value.parse().map_err(|_| invalid_request())?;
    if parsed <= 0 {
        return Err(invalid_request());
    }
    Ok(parsed)
}

/// A tampered payload fails the whole read closed: timeline entries are
/// committed history and must not be guessed or partially rendered.
fn timeline_detail(
    event_type: fruitboard_storage::ActivityEventType,
    payload_json: &str,
) -> Result<TimelineDetail, AppError> {
    use fruitboard_storage::ActivityEventType as Kind;
    let payload: serde_json::Value =
        serde_json::from_str(payload_json).map_err(|_| storage_failed())?;
    let object = payload.as_object().ok_or_else(storage_failed)?;
    match event_type {
        Kind::StageChanged => {
            let from = stage_id_field(object, "from")?;
            let to = stage_id_field(object, "to")?;
            Ok(TimelineDetail::StageChanged {
                from_stage_id: from,
                to_stage_id: to,
            })
        }
        Kind::ProgressChanged => {
            let from = progress_field(object, "from")?;
            let to = progress_field(object, "to")?;
            Ok(TimelineDetail::ProgressChanged {
                from_progress: from,
                to_progress: to,
            })
        }
        Kind::Discovered | Kind::ScanMissing | Kind::ScanRestored => {
            Ok(TimelineDetail::ScanEvent {})
        }
    }
}

fn stage_id_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<String, AppError> {
    match object.get(name) {
        Some(serde_json::Value::String(value))
            if !value.is_empty() && !value.contains('\0') && value.len() <= 128 =>
        {
            Ok(value.clone())
        }
        _ => Err(storage_failed()),
    }
}

fn progress_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<Option<i64>, AppError> {
    match object.get(name) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(serde_json::Value::Number(value)) => {
            let parsed = value.as_i64().ok_or_else(storage_failed)?;
            if (0..=100).contains(&parsed) {
                Ok(Some(parsed))
            } else {
                Err(storage_failed())
            }
        }
        _ => Err(storage_failed()),
    }
}

pub(crate) fn handle_get_project_timeline(
    commands: &CommandRuntime,
    timeline: &TimelineService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<TimelineResponse> {
    commands.execute("get_project_timeline", move || {
        let request: GetProjectTimelineRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        timeline.get_timeline(request.project_file_id, request.cursor)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use fruitboard_storage::{ActivityActor, ScanKind, ScanObservation};
    use serde_json::json;
    use std::path::PathBuf;

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-timeline-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("timeline test dir");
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

    fn test_service(directory: &TestDirectory) -> TimelineService {
        TimelineService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("timeline test db"),
        )))
    }

    fn seed_file(service: &TimelineService) -> String {
        let database = service.database.clone();
        let mut locked = database.lock().unwrap();
        let root = locked
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        locked.begin_scan_session("timeline-session", 100).unwrap();
        locked
            .enqueue_scan(&root.id, ScanKind::Manual, 101)
            .unwrap();
        let lease = locked
            .lease_next_scan("timeline-session", 102, 100)
            .unwrap()
            .unwrap();
        locked
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                103,
            )
            .unwrap();
        locked
            .stage_scan_observations(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                104,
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
                105,
            )
            .unwrap();
        let file_id = locked.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        locked
            .set_project_stage(&file_id, "ws_mix", 200, ActivityActor::LocalUser)
            .unwrap();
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
    fn timeline_returns_newest_first_with_stage_detail_and_source_run() {
        let directory = TestDirectory::new();
        let timeline = test_service(&directory);
        let project_file_id = seed_file(&timeline);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_project_timeline(
            &commands,
            &timeline,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["totalCount"], 2);
        assert_eq!(listed["data"]["hasMore"], false);
        let events = listed["data"]["events"].as_array().unwrap();
        assert_eq!(events.len(), 2);
        assert_eq!(events[0]["eventType"], "stage_changed");
        assert_eq!(events[0]["actor"], "local_user");
        assert_eq!(events[0]["occurredAt"], "1970-01-01T00:00:00.2Z");
        assert_eq!(
            events[0]["detail"],
            json!({ "fromStageId": "ws_idea", "toStageId": "ws_mix" })
        );
        assert_eq!(events[0]["sourceId"], serde_json::Value::Null);
        assert_eq!(events[1]["eventType"], "discovered");
        assert_eq!(events[1]["actor"], "scanner");
        assert_eq!(events[1]["detail"], json!({}));
        assert!(
            events[1]["sourceId"]
                .as_str()
                .is_some_and(|id| !id.is_empty())
        );
    }

    #[test]
    fn timeline_cursor_pages_forward_and_rejects_malformed_input() {
        let directory = TestDirectory::new();
        let timeline = test_service(&directory);
        let project_file_id = seed_file(&timeline);

        let (commands, _) = runtime();
        let first = serde_json::to_value(handle_get_project_timeline(
            &commands,
            &timeline,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "cursor": {
                    "occurredAtMs": "104",
                    "id": "x",
                },
            })),
        ))
        .unwrap();
        assert_eq!(first["status"], "ok");
        assert_eq!(first["data"]["events"].as_array().unwrap().len(), 0);
        assert_eq!(first["data"]["totalCount"], 2);

        // A cursor older than every entry addresses an empty page while
        // still reporting the exact total.
        let malformed = [
            Some(json!({ "schemaVersion": 1 })),
            Some(json!({ "schemaVersion": 1, "projectFileId": "" })),
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "cursor": { "occurredAtMs": "0", "id": "event" },
            })),
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "cursor": { "occurredAtMs": "007", "id": "event" },
            })),
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "cursor": { "occurredAtMs": "200", "id": "" },
            })),
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "cursor": { "occurredAtMs": "200" },
            })),
        ];
        for request in malformed {
            let (commands, _) = runtime();
            let response =
                serde_json::to_value(handle_get_project_timeline(&commands, &timeline, request))
                    .unwrap();
            assert_eq!(response["error"]["code"], "invalid_request");
        }

        let (commands, _) = runtime();
        let unknown = serde_json::to_value(handle_get_project_timeline(
            &commands,
            &timeline,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": "missing-file",
            })),
        ))
        .unwrap();
        assert_eq!(unknown["error"]["code"], "not_found");

        // The full cursor cycle: first entry's key addresses the second page.
        let (commands, _) = runtime();
        let full = serde_json::to_value(handle_get_project_timeline(
            &commands,
            &timeline,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        let head = &full["data"]["events"][0];
        let (commands, _) = runtime();
        let next = serde_json::to_value(handle_get_project_timeline(
            &commands,
            &timeline,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "cursor": {
                    "occurredAtMs": "200",
                    "id": head["id"],
                },
            })),
        ))
        .unwrap();
        assert_eq!(next["status"], "ok");
        assert_eq!(next["data"]["events"].as_array().unwrap().len(), 1);
        assert_eq!(next["data"]["events"][0]["eventType"], "discovered");
    }
}
