//! Phase 7 suggestion-only export association commands (issue #504).
//!
//! Renderer inputs are strict, versioned, and contain no paths, scores,
//! evidence text, or locators. Rust is the sole matcher writer through the
//! typed storage boundary. Diagnostic codes are fixed and path-free. Matching
//! performs no filesystem or audio work and never confirms, plays, or mints a
//! media capability.

use super::{AppError, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
#[cfg(feature = "export-matcher")]
use crate::storage_failed;
use crate::{decode_request, invalid_request};
use fruitboard_storage::{Database, ExportAssociationPage};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(feature = "export-matcher")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const MAX_REQUEST_BYTES: usize = 4096;
const MAX_CURSOR_BYTES: usize = 32;
#[cfg_attr(not(feature = "export-matcher"), allow(dead_code))]
const DEFAULT_PAGE_SIZE: usize = 50;
const MAX_PAGE_SIZE: usize = fruitboard_storage::MAX_EXPORT_ASSOCIATION_PAGE_SIZE;

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RecomputeAssociationsRequest {
    schema_version: u64,
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListAssociationsRequest {
    schema_version: u64,
    #[serde(default)]
    page_size: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAssociationsResponse {
    page: ExportAssociationPage,
}

pub(crate) struct Service {
    database: Arc<Mutex<Database>>,
    #[cfg(feature = "export-matcher")]
    running: AtomicBool,
}

impl Service {
    pub(crate) fn new(database: Arc<Mutex<Database>>) -> Self {
        Self {
            database,
            #[cfg(feature = "export-matcher")]
            running: AtomicBool::new(false),
        }
    }

    pub(crate) fn recompute(
        &self,
        request: RecomputeAssociationsRequest,
        now_ms: u64,
    ) -> Result<fruitboard_storage::ExportAssociationApplySummary, AppError> {
        #[cfg(not(feature = "export-matcher"))]
        {
            let _ = (&self.database, &request, now_ms);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::ExportMatcherDisabled,
            ))
        }
        #[cfg(feature = "export-matcher")]
        {
            let _ = request;
            self.recompute_enabled(now_ms)
        }
    }

    #[cfg(feature = "export-matcher")]
    fn recompute_enabled(
        &self,
        now_ms: u64,
    ) -> Result<fruitboard_storage::ExportAssociationApplySummary, AppError> {
        if self
            .running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::ExportMatcherBusy,
            ));
        }
        let _running = RunningGuard(&self.running);
        let now_ms = i64::try_from(now_ms).unwrap_or(i64::MAX).max(1);
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .recompute_export_associations(now_ms)
            .map_err(map_storage_error)
    }

    fn list(&self, request: ListAssociationsRequest) -> Result<ListAssociationsResponse, AppError> {
        #[cfg(not(feature = "export-matcher"))]
        {
            let _ = (&self.database, &request);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::ExportMatcherDisabled,
            ))
        }
        #[cfg(feature = "export-matcher")]
        {
            let page_size = request.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
            let database = self.database.lock().map_err(|_| storage_failed())?;
            let page = database
                .list_export_associations(page_size, request.cursor.as_deref())
                .map_err(map_storage_error)?;
            Ok(ListAssociationsResponse { page })
        }
    }
}

#[cfg(feature = "export-matcher")]
struct RunningGuard<'a>(&'a AtomicBool);
#[cfg(feature = "export-matcher")]
impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(feature = "export-matcher")]
fn map_storage_error(error: fruitboard_storage::StorageError) -> AppError {
    use fruitboard_storage::StorageError;
    match error {
        StorageError::InvalidCursor => AppError::new(
            ErrorCode::InvalidCursor,
            DiagnosticCode::ExportMatcherInvalidCursor,
        ),
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::ExportMatcherConflict)
        }
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        _ => storage_failed(),
    }
}

fn valid_cursor(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_CURSOR_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))
}

fn bounded_json(value: Option<Value>) -> Result<Value, AppError> {
    if value
        .as_ref()
        .and_then(|inner| serde_json::to_vec(inner).ok())
        .is_none_or(|bytes| bytes.len() > MAX_REQUEST_BYTES)
    {
        return Err(invalid_request());
    }
    Ok(value.expect("bounded_json rejects None"))
}

pub(crate) fn decode_recompute_request(
    value: Option<Value>,
) -> Result<RecomputeAssociationsRequest, AppError> {
    let request: RecomputeAssociationsRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION {
        return Err(invalid_request());
    }
    Ok(request)
}

fn decode_list_request(value: Option<Value>) -> Result<ListAssociationsRequest, AppError> {
    let request: ListAssociationsRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || request
            .page_size
            .is_some_and(|size| size == 0 || size > MAX_PAGE_SIZE)
        || request
            .cursor
            .as_deref()
            .is_some_and(|cursor| !valid_cursor(cursor))
    {
        return Err(invalid_request());
    }
    Ok(request)
}

#[cfg(test)]
pub(crate) fn handle_recompute_export_associations(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<fruitboard_storage::ExportAssociationApplySummary> {
    commands.execute("recompute_export_associations", || {
        let request = decode_recompute_request(request)?;
        service.recompute(request, now_ms)
    })
}

pub(crate) fn handle_list_export_associations(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<ListAssociationsResponse> {
    commands.execute("list_export_associations", || {
        let request = decode_list_request(request)?;
        service.list(request)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use serde_json::json;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            let sequence = NEXT.fetch_add(1, AtomicOrdering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-media-associations-{}-{sequence}",
                std::process::id()
            ));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &std::path::Path {
            &self.0
        }
    }
    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn runtime() -> (CommandRuntime, Arc<RecordingLogSink>) {
        let logs = Arc::new(RecordingLogSink::default());
        (
            CommandRuntime::new(
                Arc::new(FakeClock::new(1_000)),
                Arc::new(FakeIdGenerator::new(1)),
                logs.clone(),
            ),
            logs,
        )
    }

    #[test]
    fn strict_requests_reject_paths_scores_evidence_and_oversize_shapes() {
        assert!(decode_recompute_request(Some(json!({"schemaVersion": 1}))).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("score", json!(99)),
            ("evidence", json!("C:\\Private\\bounce.wav")),
            ("algorithmVersion", json!("injected-v9")),
            ("schemaVersion", json!(2)),
            ("schemaVersion", json!("1")),
            ("projectFileId", json!("project-a")),
            ("extra", json!(null)),
        ] {
            let mut request = json!({"schemaVersion": 1});
            request[key] = value;
            assert!(
                decode_recompute_request(Some(request)).is_err(),
                "recompute field {key} must reject"
            );
        }
        assert!(decode_recompute_request(None).is_err());
        assert!(
            decode_recompute_request(Some(
                json!({"schemaVersion": 1, "padding": "x".repeat(5000)})
            ))
            .is_err()
        );

        let valid = json!({"schemaVersion": 1, "pageSize": 100, "cursor": "v1:100"});
        assert!(decode_list_request(Some(valid.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("pageSize", json!(0)),
            ("pageSize", json!(101)),
            ("pageSize", json!("10")),
            ("cursor", json!("v1:..\\bounce.wav")),
            ("cursor", json!("v1:100\n")),
            ("schemaVersion", json!(0)),
            ("score", json!(50)),
        ] {
            let mut request = valid.clone();
            request[key] = value;
            assert!(
                decode_list_request(Some(request)).is_err(),
                "list field {key} must reject"
            );
        }
        assert!(decode_list_request(None).is_err());
    }

    #[cfg(not(feature = "export-matcher"))]
    #[test]
    fn default_feature_returns_fixed_disabled_envelopes_before_database_work() {
        let directory = TestDirectory::new();
        let database = Arc::new(Mutex::new(
            Database::open(&directory.path().join("app")).unwrap(),
        ));
        let service = Service::new(database);
        let (commands, logs) = runtime();
        let response =
            handle_list_export_associations(&commands, &service, Some(json!({"schemaVersion": 1})));
        match response {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::Unavailable);
                assert_eq!(
                    error.message,
                    "The requested service is temporarily unavailable."
                );
            }
            _ => panic!("expected fixed disabled error envelope"),
        }
        let recompute = handle_recompute_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            2_000,
        );
        match recompute {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::Unavailable);
            }
            _ => panic!("expected fixed disabled recompute envelope"),
        }
        let rejected = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "path": "C:\\x.wav"})),
        );
        match rejected {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::InvalidRequest);
            }
            _ => panic!("expected strict request rejection"),
        }
        let events = logs.events();
        assert!(events.iter().all(|event| {
            event.diagnostic.as_ref().is_none_or(|diagnostic| {
                !diagnostic.as_str().contains("x.wav")
                    && !diagnostic.as_str().contains('\\')
                    && !diagnostic.as_str().contains("export_matcher_disabled\0")
            })
        }));
    }

    #[cfg(feature = "export-matcher")]
    #[test]
    fn enabled_commands_recompute_list_and_never_auto_confirm_or_leak_paths() {
        use fruitboard_storage::{ExportFormat, ExportObservation, ScanKind, ScanObservation};

        let directory = TestDirectory::new();
        let database = Arc::new(Mutex::new(
            Database::open(&directory.path().join("app")).unwrap(),
        ));
        let root_id = {
            let mut guard = database.lock().unwrap();
            let root = guard
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            guard.begin_scan_session("assoc-session", 1).unwrap();
            guard.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
            let lease = guard
                .lease_next_scan("assoc-session", 3, 100)
                .unwrap()
                .unwrap();
            guard
                .begin_scan_staging(
                    &lease.run.id,
                    &lease.run.session_id,
                    &lease.run.lease_token,
                    4,
                )
                .unwrap();
            guard
                .stage_scan_observations(
                    &lease.run.id,
                    &lease.run.session_id,
                    &lease.run.lease_token,
                    5,
                    &[ScanObservation {
                        locator_key: "v1:s:Albums/s:Song.flp".to_owned(),
                        relative_path: r"Albums\Song.flp".to_owned(),
                        byte_size: 10,
                        modified_at_ns: 1_000_000_000,
                        identity: None,
                    }],
                )
                .unwrap();
            guard
                .publish_scan_run(
                    &lease.run.id,
                    &lease.run.session_id,
                    &lease.run.lease_token,
                    6,
                )
                .unwrap();
            guard
                .apply_export_enumeration(
                    &root.id,
                    &[ExportObservation {
                        locator: r"Albums\Exports\Song.wav".to_owned(),
                        locator_key: "v1:s:Albums/s:Exports/s:Song.wav".to_owned(),
                        display_filename: "Song.wav".to_owned(),
                        format: ExportFormat::Wav,
                        byte_size: 2_000_000,
                        modified_at_ns: 2_000_000_000_000,
                        identity_volume_serial: "7".to_owned(),
                        identity_file_id: "9".to_owned(),
                        hardlink_count: Some(1),
                        ambiguous_hardlink: false,
                    }],
                    7,
                )
                .unwrap();
            assert!(
                guard
                    .list_export_associations(10, None)
                    .unwrap()
                    .items
                    .is_empty()
            );
            root.id.clone()
        };

        let service = Service::new(database);
        let (commands, logs) = runtime();
        let response = handle_recompute_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            2_000,
        );
        let summary = match response {
            CommandEnvelope::Ok { data, .. } => data,
            other => panic!("unexpected recompute response: {other:?}"),
        };
        assert_eq!(summary.outcome, fruitboard_storage::MatchOutcome::Complete);
        assert!(summary.authoritative);
        assert_eq!(summary.created, 1);
        assert_eq!(
            summary.algorithm_version,
            fruitboard_storage::EXPORT_MATCH_ALGORITHM_VERSION
        );

        let listed = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        match listed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.page.items.len(), 1);
                let item = &data.page.items[0];
                assert_eq!(
                    item.state,
                    fruitboard_storage::ExportAssociationState::Suggested
                );
                assert_eq!(item.project_display_filename, "Song.flp");
                assert_eq!(item.export_display_filename, "Song.wav");
                assert_eq!(
                    item.evidence.presentation,
                    fruitboard_storage::MatchPresentation::Likely
                );
                assert!(item.evidence.requires_explicit_confirmation);
                assert!(item.manual_override_at_ms.is_none());
                let json = serde_json::to_string(&data).unwrap();
                assert!(!json.contains("locator"));
                assert!(!json.contains("Assets\\\\Exports"));
                assert!(!json.contains(&root_id));
                assert!(!json.contains("\"confirmed\""));
                assert!(!json.contains("\"rejected\""));
                assert!(!json.contains("playback"));
                assert!(!json.contains("token"));
            }
            other => panic!("unexpected list response: {other:?}"),
        }

        let bad_cursor = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "cursor": "v1:999"})),
        );
        match bad_cursor {
            CommandEnvelope::Ok { data, .. } => assert!(data.page.items.is_empty()),
            other => panic!("unexpected empty page response: {other:?}"),
        }
        let malformed_cursor = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "cursor": "v1:bad"})),
        );
        match malformed_cursor {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::InvalidCursor);
            }
            other => panic!("expected invalid cursor: {other:?}"),
        }
        for event in logs.events() {
            let diagnostic = event
                .diagnostic
                .as_ref()
                .map(|value| value.as_str())
                .unwrap_or_default();
            assert!(!diagnostic.contains("Song"));
            assert!(!diagnostic.contains("Albums"));
            assert!(!diagnostic.contains("C:"));
            assert!(!diagnostic.contains("v1:"));
            assert!(!diagnostic.contains("evidence"));
            assert!(diagnostic.is_empty() || diagnostic == "export_matcher_invalid_cursor");
        }

        // Busy gate rejects before matcher/database work.
        let (commands, _logs) = runtime();
        let busy = {
            service.running.store(true, Ordering::SeqCst);
            let result = handle_recompute_export_associations(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1})),
                3_000,
            );
            service.running.store(false, Ordering::SeqCst);
            result
        };
        match busy {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::Unavailable);
            }
            other => panic!("expected busy envelope: {other:?}"),
        }
    }
}
