//! Per-project semantic timeline (migration 018 read side).
//!
//! The timeline is history, not state: board stage/progress changes and
//! completed-scan file transitions recorded atomically with their mutation.
//! This module only reads the committed `activity_event` ledger through the
//! one native database owner. Payloads carry small closed vocabularies (stage
//! IDs, progress numbers) and never paths or extracted facts.

use super::{AppError, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{ActivityCursor, ActivityEvent, Database, MAX_ACTIVITY_PAGE_SIZE};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_REQUEST_BYTES: usize = 4096;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const ACTIVITY_PAYLOAD_VERSION: i64 = 1;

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
        if !valid_opaque_id(&project_file_id) {
            return Err(invalid_request());
        }
        let cursor = cursor
            .map(|request| {
                if !valid_opaque_id(&request.id) {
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
            validate_event_row(&project_file_id, event)?;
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

fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn bounded_json(value: Option<serde_json::Value>) -> Result<serde_json::Value, AppError> {
    let Some(value) = value else {
        return Err(invalid_request());
    };
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid_request())?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(invalid_request());
    }
    Ok(value)
}

fn validate_event_row(project_file_id: &str, event: &ActivityEvent) -> Result<(), AppError> {
    if !valid_opaque_id(&event.id)
        || event.project_file_id != project_file_id
        || event.occurred_at_ms <= 0
        || event
            .source_entity_id
            .as_deref()
            .is_some_and(|id| !valid_opaque_id(id))
    {
        return Err(storage_failed());
    }
    Ok(())
}

/// Canonical unsigned decimal milliseconds: the cursor round-trips the exact
/// committed stamp without floating-point or calendar parsing.
fn parse_cursor_ms(value: &str) -> Result<i64, AppError> {
    if value.is_empty()
        || value.len() > 19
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

fn require_exact_keys(
    object: &serde_json::Map<String, serde_json::Value>,
    keys: &[&str],
) -> Result<(), AppError> {
    if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
        return Err(storage_failed());
    }
    Ok(())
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
    if object.get("v").and_then(serde_json::Value::as_i64) != Some(ACTIVITY_PAYLOAD_VERSION) {
        return Err(storage_failed());
    }
    match event_type {
        Kind::StageChanged => {
            require_exact_keys(object, &["v", "from", "to"])?;
            let from = stage_id_field(object, "from")?;
            let to = stage_id_field(object, "to")?;
            Ok(TimelineDetail::StageChanged {
                from_stage_id: from,
                to_stage_id: to,
            })
        }
        Kind::ProgressChanged => {
            require_exact_keys(object, &["v", "from", "to"])?;
            let from = progress_field(object, "from")?;
            let to = progress_field(object, "to")?;
            Ok(TimelineDetail::ProgressChanged {
                from_progress: from,
                to_progress: to,
            })
        }
        Kind::Discovered | Kind::ScanMissing | Kind::ScanRestored => {
            require_exact_keys(object, &["v"])?;
            Ok(TimelineDetail::ScanEvent {})
        }
    }
}

// Stage IDs are opaque `ws_*` identifiers, never paths or display text, so
// they must satisfy the same predicate as every other timeline ID.
fn stage_id_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<String, AppError> {
    match object.get(name) {
        Some(serde_json::Value::String(value)) if valid_opaque_id(value) => Ok(value.clone()),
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
        let request: GetProjectTimelineRequest = decode_request(Some(bounded_json(request)?))?;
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

    #[test]
    fn timeline_rejects_non_opaque_and_oversize_request_identities() {
        let directory = TestDirectory::new();
        let timeline = test_service(&directory);
        let project_file_id = seed_file(&timeline);

        let oversized_id = "x".repeat(129);
        for request in [
            json!({
                "schemaVersion": 1,
                "projectFileId": "../other",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": "C:\\Projects\\song.flp",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": "project\u{202e}flp",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": oversized_id,
            }),
        ] {
            let (commands, _) = runtime();
            let response = serde_json::to_value(handle_get_project_timeline(
                &commands,
                &timeline,
                Some(request),
            ))
            .unwrap();
            assert_eq!(response["error"]["code"], "invalid_request");
        }

        for cursor_id in [
            json!("../event"),
            json!("event/path"),
            json!("event\u{202e}id"),
            json!(oversized_id),
        ] {
            let (commands, _) = runtime();
            let response = serde_json::to_value(handle_get_project_timeline(
                &commands,
                &timeline,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "cursor": {
                        "occurredAtMs": "200",
                        "id": cursor_id,
                    },
                })),
            ))
            .unwrap();
            assert_eq!(response["error"]["code"], "invalid_request");
        }

        // The maximum accepted opaque ID length remains valid and reaches the
        // storage lookup instead of being rejected at the command boundary.
        let (commands, _) = runtime();
        let max_length = "a".repeat(128);
        let unknown = serde_json::to_value(handle_get_project_timeline(
            &commands,
            &timeline,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": max_length,
            })),
        ))
        .unwrap();
        assert_eq!(unknown["error"]["code"], "not_found");
    }

    #[test]
    fn timeline_rejects_tampered_or_unsupported_payload_shapes() {
        use fruitboard_storage::ActivityEventType as Kind;

        for (kind, payload) in [
            (Kind::StageChanged, r#"{"from":"ws_a","to":"ws_b"}"#),
            (Kind::StageChanged, r#"{"v":2,"from":"ws_a","to":"ws_b"}"#),
            (
                Kind::StageChanged,
                r#"{"v":1,"from":"ws_a","to":"ws_b","extra":"private"}"#,
            ),
            (Kind::StageChanged, r#"{"v":1,"from":"ws_a"}"#),
            (
                Kind::StageChanged,
                r#"{"v":1,"from":"C:\\Private\\song.flp","to":"ws_mix"}"#,
            ),
            (
                Kind::StageChanged,
                r#"{"v":1,"from":"ws_idea","to":"../ws_mix"}"#,
            ),
            (
                Kind::StageChanged,
                r#"{"v":1,"from":"ws idea","to":"ws_mix"}"#,
            ),
            (
                Kind::StageChanged,
                r#"{"v":1,"from":"ws_idea\nline","to":"ws_mix"}"#,
            ),
            (
                Kind::StageChanged,
                r#"{"v":1,"from":"ws_idea\u202e","to":"ws_mix"}"#,
            ),
            (
                Kind::ProgressChanged,
                r#"{"v":1,"from":1,"to":2,"extra":true}"#,
            ),
            (Kind::ProgressChanged, r#"{"from":1,"to":2}"#),
            (Kind::ProgressChanged, r#"{"v":1,"from":-1,"to":2}"#),
            (Kind::Discovered, r#"{"v":1,"extra":true}"#),
            (Kind::ScanMissing, r#"{"v":0}"#),
            (
                Kind::ScanRestored,
                r#"{"v":1,"path":"C:\\Private\\song.flp"}"#,
            ),
            (Kind::Discovered, r#"[1,2,3]"#),
        ] {
            assert!(
                timeline_detail(kind, payload).is_err(),
                "payload {payload} for {kind:?} must fail closed"
            );
        }

        let oversize_stage_id = format!(r#"{{"v":1,"from":"{}","to":"ws_mix"}}"#, "x".repeat(129));
        assert!(
            timeline_detail(Kind::StageChanged, &oversize_stage_id).is_err(),
            "oversize stage ID must fail closed"
        );

        assert_eq!(
            timeline_detail(
                Kind::StageChanged,
                r#"{"v":1,"from":"ws_idea","to":"ws_mix"}"#,
            )
            .unwrap(),
            TimelineDetail::StageChanged {
                from_stage_id: "ws_idea".to_owned(),
                to_stage_id: "ws_mix".to_owned(),
            }
        );
        // Custom stages are `ws_{uuid-v7}`: hyphens stay valid opaque IDs.
        assert_eq!(
            timeline_detail(
                Kind::StageChanged,
                r#"{"v":1,"from":"ws_idea","to":"ws_0192a1b2-1234-7abc-8def-0123456789ab"}"#,
            )
            .unwrap(),
            TimelineDetail::StageChanged {
                from_stage_id: "ws_idea".to_owned(),
                to_stage_id: "ws_0192a1b2-1234-7abc-8def-0123456789ab".to_owned(),
            }
        );
        assert_eq!(
            timeline_detail(Kind::ProgressChanged, r#"{"v":1,"from":null,"to":40}"#).unwrap(),
            TimelineDetail::ProgressChanged {
                from_progress: None,
                to_progress: Some(40),
            }
        );
        assert_eq!(
            timeline_detail(Kind::Discovered, r#"{"v":1}"#).unwrap(),
            TimelineDetail::ScanEvent {}
        );

        let valid_event = ActivityEvent {
            id: "event-1".to_owned(),
            project_file_id: "project-a".to_owned(),
            event_type: Kind::Discovered,
            occurred_at_ms: 200,
            actor: ActivityActor::Scanner,
            payload_json: r#"{"v":1}"#.to_owned(),
            source_entity_id: Some("run-1".to_owned()),
        };
        assert!(validate_event_row("project-a", &valid_event).is_ok());
        for tampered in [
            ActivityEvent {
                id: "../event".to_owned(),
                ..valid_event.clone()
            },
            ActivityEvent {
                id: "x".repeat(129),
                ..valid_event.clone()
            },
            ActivityEvent {
                project_file_id: "other-project".to_owned(),
                ..valid_event.clone()
            },
            ActivityEvent {
                occurred_at_ms: 0,
                ..valid_event.clone()
            },
            ActivityEvent {
                source_entity_id: Some("C:\\Private\\run".to_owned()),
                ..valid_event.clone()
            },
        ] {
            assert!(validate_event_row("project-a", &tampered).is_err());
        }
    }
}
