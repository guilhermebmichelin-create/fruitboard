//! Phase 7 export enumeration commands (issue #503).
//!
//! Renderer inputs are strict, bounded opaque identities and an opaque page
//! cursor; no path, filename, extension, or fingerprint is accepted as an
//! authority argument. Rust resolves the enabled local NTFS root from SQLite,
//! releases the database guard during metadata-only traversal, and writes
//! results through the typed storage boundary. Diagnostic codes are fixed and
//! path-free. No audio content is read, sniffed, hashed, played, or mutated.

use super::{AppError, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
#[cfg(feature = "media-enumeration")]
use crate::storage_failed;
use crate::{decode_request, invalid_request};
use fruitboard_storage::{Database, ExportCandidatePage};
#[cfg(feature = "media-enumeration")]
use fruitboard_storage::{
    ExportApplySummary, ExportEnumerationFence, ExportUnavailableOutcome, StorageError,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(feature = "media-enumeration")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const MAX_REQUEST_BYTES: usize = 4096;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_CURSOR_BYTES: usize = 256;
#[cfg(feature = "media-enumeration")]
const DEFAULT_PAGE_SIZE: usize = 50;
const MAX_PAGE_SIZE: usize = fruitboard_storage::MAX_EXPORT_PAGE_SIZE;

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct EnumerateRequest {
    schema_version: u64,
    root_id: String,
}

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListRequest {
    schema_version: u64,
    root_id: String,
    #[serde(default)]
    page_size: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EnumerateExportsResponse {
    root_id: String,
    outcome: &'static str,
    authoritative: bool,
    created: usize,
    updated: usize,
    replaced: usize,
    restored: usize,
    missing_marked: usize,
    offline_marked: usize,
    permission_denied_marked: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListExportsResponse {
    root_id: String,
    page: ExportCandidatePage,
}

pub(crate) struct Service {
    database: Arc<Mutex<Database>>,
    #[cfg(feature = "media-enumeration")]
    running: AtomicBool,
}

impl Service {
    pub(crate) fn new(database: Arc<Mutex<Database>>) -> Self {
        Self {
            database,
            #[cfg(feature = "media-enumeration")]
            running: AtomicBool::new(false),
        }
    }

    pub(crate) fn enumerate(
        &self,
        request: EnumerateRequest,
        now_ms: u64,
    ) -> Result<EnumerateExportsResponse, AppError> {
        #[cfg(not(feature = "media-enumeration"))]
        {
            let _ = (&self.database, &request, now_ms);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::MediaEnumerationDisabled,
            ))
        }
        #[cfg(feature = "media-enumeration")]
        {
            self.enumerate_enabled(request, now_ms)
        }
    }

    #[cfg(feature = "media-enumeration")]
    fn enumerate_enabled(
        &self,
        request: EnumerateRequest,
        now_ms: u64,
    ) -> Result<EnumerateExportsResponse, AppError> {
        let now_ms = timestamp_ms(now_ms)?;
        if self
            .running
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::MediaEnumerationBusy,
            ));
        }
        let _running = RunningGuard(&self.running);
        let (canonical_path, fence) = {
            let database = self.database.lock().map_err(|_| storage_failed())?;
            let root = database
                .list_scan_roots()
                .map_err(map_storage_list_error)?
                .into_iter()
                .find(|root| root.id == request.root_id)
                .ok_or_else(|| {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
                })?;
            if !root.enabled || root.mode != fruitboard_storage::ScanRootMode::LocalNtfs {
                return Err(AppError::new(
                    ErrorCode::AccessDenied,
                    DiagnosticCode::MediaRootNotAuthorized,
                ));
            }
            // Capture the freshness fence before traversal (issue #508): the
            // storage transaction revalidates generation/configuration
            // revision, so a run started before a root disable/removal/
            // re-enable or configuration change writes nothing.
            let execution = database
                .scan_root_execution(&request.root_id)
                .map_err(|_| storage_failed())?;
            let fence = ExportEnumerationFence {
                generation: execution.generation,
                configuration_revision: execution.configuration_revision,
            };
            (root.canonical_path, fence)
        };
        let mut port = fruitboard_media_enumeration::WindowsFilesystemPort::new();
        let mut progress = fruitboard_media_enumeration::NoProgress;
        let result = fruitboard_media_enumeration::enumerate_audio_exports(
            &mut port,
            std::path::Path::new(&canonical_path),
            &fruitboard_media_enumeration::ExportEnumerationLimits::default(),
            &fruitboard_media_enumeration::NeverCancelled,
            &mut progress,
        );
        let outcome = result.outcome();
        if !result.is_authoritative() {
            // Issue #508: root-level denied/unavailable outcomes record why
            // exports could not be checked by stamping permission_denied /
            // offline presence. They never mark anything missing, and every
            // other non-authoritative outcome (partial/cancelled/limit/…)
            // writes nothing at all.
            let unavailable = match outcome {
                fruitboard_media_enumeration::ExportEnumerationOutcome::Denied => {
                    Some(ExportUnavailableOutcome::PermissionDenied)
                }
                fruitboard_media_enumeration::ExportEnumerationOutcome::RootUnavailable => {
                    Some(ExportUnavailableOutcome::Offline)
                }
                _ => None,
            };
            let (offline_marked, permission_denied_marked) = match unavailable {
                Some(kind) => {
                    let summary = {
                        let mut database = self.database.lock().map_err(|_| storage_failed())?;
                        database
                            .apply_export_unavailable_outcome(&request.root_id, kind, now_ms, fence)
                            .map_err(map_storage_apply_error)?
                    };
                    match kind {
                        ExportUnavailableOutcome::Offline => (summary.stamped, 0),
                        ExportUnavailableOutcome::PermissionDenied => (0, summary.stamped),
                    }
                }
                None => (0, 0),
            };
            return Ok(EnumerateExportsResponse {
                root_id: request.root_id,
                outcome: outcome.as_code(),
                authoritative: false,
                created: 0,
                updated: 0,
                replaced: 0,
                restored: 0,
                missing_marked: 0,
                offline_marked,
                permission_denied_marked,
            });
        }
        let observations: Vec<fruitboard_storage::ExportObservation> = result
            .candidates()
            .iter()
            .map(|candidate| {
                let format = match candidate.format() {
                    fruitboard_media_enumeration::AudioExportFormat::Wav => {
                        fruitboard_storage::ExportFormat::Wav
                    }
                    fruitboard_media_enumeration::AudioExportFormat::Mp3 => {
                        fruitboard_storage::ExportFormat::Mp3
                    }
                    fruitboard_media_enumeration::AudioExportFormat::Flac => {
                        fruitboard_storage::ExportFormat::Flac
                    }
                };
                fruitboard_storage::ExportObservation {
                    locator: candidate.locator().as_str().to_owned(),
                    locator_key: candidate.locator_key_v1().to_owned(),
                    display_filename: candidate.display_filename().to_owned(),
                    format,
                    byte_size: candidate.byte_size(),
                    modified_at_ns: candidate.modified_at_ns(),
                    identity_volume_serial: candidate.identity().volume_serial().to_owned(),
                    identity_file_id: candidate.identity().file_id().to_owned(),
                    hardlink_count: candidate.hardlink_count(),
                    ambiguous_hardlink: !candidate
                        .hardlink_state()
                        .content_reads_allowed_by_hardlink_policy(),
                }
            })
            .collect();
        let summary = {
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            database
                .apply_export_enumeration_fenced(&request.root_id, &observations, now_ms, fence)
                .map_err(map_storage_apply_error)?
        };
        Ok(response_from_summary(
            request.root_id,
            outcome.as_code(),
            true,
            summary,
        ))
    }

    fn list(&self, request: ListRequest) -> Result<ListExportsResponse, AppError> {
        #[cfg(not(feature = "media-enumeration"))]
        {
            let _ = (&self.database, &request);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::MediaEnumerationDisabled,
            ))
        }
        #[cfg(feature = "media-enumeration")]
        {
            let page_size = request.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
            let database = self.database.lock().map_err(|_| storage_failed())?;
            let page = database
                .list_export_candidates(&request.root_id, page_size, request.cursor.as_deref())
                .map_err(map_storage_list_error)?;
            Ok(ListExportsResponse {
                root_id: request.root_id,
                page,
            })
        }
    }
}

#[cfg(feature = "media-enumeration")]
struct RunningGuard<'a>(&'a AtomicBool);
#[cfg(feature = "media-enumeration")]
impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[cfg(feature = "media-enumeration")]
fn response_from_summary(
    root_id: String,
    outcome: &'static str,
    authoritative: bool,
    summary: ExportApplySummary,
) -> EnumerateExportsResponse {
    EnumerateExportsResponse {
        root_id,
        outcome,
        authoritative,
        created: summary.created,
        updated: summary.updated,
        replaced: summary.replaced,
        restored: summary.restored,
        missing_marked: summary.missing_marked,
        offline_marked: 0,
        permission_denied_marked: 0,
    }
}

#[cfg(feature = "media-enumeration")]
fn map_storage_list_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
        }
        StorageError::InvalidCursor => {
            AppError::new(ErrorCode::InvalidCursor, DiagnosticCode::MediaInvalidCursor)
        }
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::Conflict => AppError::new(
            ErrorCode::AccessDenied,
            DiagnosticCode::MediaRootNotAuthorized,
        ),
        _ => storage_failed(),
    }
}

#[cfg(feature = "media-enumeration")]
fn map_storage_apply_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
        }
        StorageError::Conflict => AppError::new(
            ErrorCode::Conflict,
            DiagnosticCode::MediaEnumerationConflict,
        ),
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        _ => storage_failed(),
    }
}

fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_cursor(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_CURSOR_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))
}

#[cfg(feature = "media-enumeration")]
fn timestamp_ms(now_ms: u64) -> Result<i64, AppError> {
    i64::try_from(now_ms)
        .ok()
        .filter(|value| *value > 0)
        .ok_or_else(invalid_request)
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

pub(crate) fn decode_enumerate_request(value: Option<Value>) -> Result<EnumerateRequest, AppError> {
    let request: EnumerateRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION || !valid_opaque_id(&request.root_id)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

fn decode_list_request(value: Option<Value>) -> Result<ListRequest, AppError> {
    let request: ListRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.root_id)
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

#[cfg(all(test, feature = "media-enumeration"))]
pub(crate) fn handle_enumerate_exports(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<EnumerateExportsResponse> {
    commands.execute("enumerate_exports", || {
        let request = decode_enumerate_request(request)?;
        service.enumerate(request, now_ms)
    })
}

pub(crate) fn handle_list_export_candidates(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<ListExportsResponse> {
    commands.execute("list_export_candidates", || {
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
                "fruitboard-media-exports-{}-{sequence}",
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
    fn strict_requests_reject_paths_extensions_malformed_schema_and_oversize() {
        let valid = json!({"schemaVersion": 1, "rootId": "root-1"});
        assert!(decode_enumerate_request(Some(valid.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("rootId", json!("root/path")),
            ("rootId", json!("root\\path")),
            ("rootId", json!("../root")),
            ("rootId", json!("x".repeat(4000))),
            ("schemaVersion", json!(2)),
            ("locator", json!("exports\\bounce.wav")),
        ] {
            let mut request = valid.clone();
            request[key] = value;
            assert!(
                decode_enumerate_request(Some(request)).is_err(),
                "extra field {key} must reject"
            );
        }
        assert!(decode_enumerate_request(None).is_err());
        assert!(
            decode_enumerate_request(Some(
                json!({"schemaVersion": 1, "rootId": "root-1", "extra": null})
            ))
            .is_err()
        );
        assert!(
            decode_enumerate_request(Some(
                json!({"schemaVersion": 1, "rootId": "x".repeat(5000)})
            ))
            .is_err()
        );

        let list_valid = json!({"schemaVersion": 1, "rootId": "root-1", "pageSize": 100, "cursor": "v1:root-1:0"});
        assert!(decode_list_request(Some(list_valid.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("pageSize", json!(0)),
            ("pageSize", json!(101)),
            ("pageSize", json!("10")),
            ("cursor", json!("v1:root-1:..\\bounce.wav")),
            ("cursor", json!("v1:root-1:0\n")),
            ("schemaVersion", json!(0)),
        ] {
            let mut request = list_valid.clone();
            request[key] = value;
            assert!(
                decode_list_request(Some(request)).is_err(),
                "list field {key} must reject"
            );
        }
        assert!(decode_list_request(None).is_err());
    }

    #[cfg(not(feature = "media-enumeration"))]
    #[test]
    fn default_feature_returns_fixed_disabled_envelope_before_database_work() {
        let directory = TestDirectory::new();
        let database = Arc::new(Mutex::new(
            Database::open(&directory.path().join("app")).unwrap(),
        ));
        let service = Service::new(database);
        let (commands, logs) = runtime();
        let response = handle_list_export_candidates(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": "root-1"})),
        );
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
        let rejected = handle_list_export_candidates(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": "root-1", "path": "C:\\x.wav"})),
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
                !diagnostic.as_str().contains("root-1")
                    && !diagnostic.as_str().contains("x.wav")
                    && !diagnostic.as_str().contains('\\')
            })
        }));
    }

    #[cfg(feature = "media-enumeration")]
    #[test]
    fn enabled_commands_enumerate_persist_page_and_preserve_non_authoritative_state() {
        let directory = TestDirectory::new();
        let project_root = directory.path().join("projects");
        fs::create_dir(&project_root).unwrap();
        let audio = project_root.join("bounce.wav");
        let bytes = b"synthetic metadata-only sentinel bytes";
        fs::write(&audio, bytes).unwrap();
        let database = Arc::new(Mutex::new(
            Database::open(&directory.path().join("app")).unwrap(),
        ));
        let root = {
            let mut guard = database.lock().unwrap();
            guard
                .add_scan_root("Projects", &project_root.to_string_lossy())
                .unwrap()
        };
        let service = Service::new(database.clone());
        let (commands, _logs) = runtime();
        let response = handle_enumerate_exports(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
            2_000,
        );
        match response {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.outcome, "complete");
                assert!(data.authoritative);
                assert_eq!(data.created, 1);
            }
            other => panic!("unexpected enumerate response: {other:?}"),
        }
        let listed = handle_list_export_candidates(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id, "pageSize": 10})),
        );
        match listed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.page.items.len(), 1);
                assert_eq!(data.page.items[0].display_filename, "bounce.wav");
                assert_eq!(
                    data.page.items[0].content_read_policy,
                    fruitboard_storage::ExportContentReadPolicy::RefusedMediaReadGrantRequired
                );
                let json = serde_json::to_string(&data).unwrap();
                assert!(!json.contains("locator"));
                assert!(!json.contains(&project_root.to_string_lossy().to_string()));
            }
            other => panic!("unexpected list response: {other:?}"),
        }

        // A busy gate rejects before filesystem work.
        let (commands, _logs) = runtime();
        let busy = {
            service.running.store(true, Ordering::SeqCst);
            let result = handle_enumerate_exports(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1, "rootId": root.id})),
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

        // A missing root path yields a fixed non-authoritative outcome that
        // stamps offline presence (issue #508) but never marks the export
        // missing and never touches the audio bytes.
        let moved_root = directory.path().join("projects-moved");
        fs::rename(&project_root, &moved_root).unwrap();
        let (commands, _logs) = runtime();
        let non_authoritative = handle_enumerate_exports(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
            4_000,
        );
        match non_authoritative {
            CommandEnvelope::Ok { data, .. } => {
                assert!(!data.authoritative);
                assert_eq!(data.outcome, "root_unavailable");
                assert_eq!(
                    data.created + data.updated + data.replaced + data.restored,
                    0
                );
                assert_eq!(data.missing_marked, 0);
                assert_eq!(data.offline_marked, 1);
                assert_eq!(data.permission_denied_marked, 0);
            }
            other => panic!("unexpected non-authoritative response: {other:?}"),
        }
        let now_offline: bool = database
            .lock()
            .unwrap()
            .list_export_candidates(&root.id, 10, None)
            .unwrap()
            .items
            .first()
            .is_some_and(|item| item.presence == fruitboard_storage::ExportPresence::Offline);
        assert!(now_offline);
        assert_eq!(fs::read(moved_root.join("bounce.wav")).unwrap(), bytes);
        fs::rename(&moved_root, &project_root).unwrap();
        let read_policy = database
            .lock()
            .unwrap()
            .list_export_candidates(&root.id, 10, None)
            .unwrap()
            .items[0]
            .content_read_policy;
        assert_eq!(
            read_policy,
            fruitboard_storage::ExportContentReadPolicy::RefusedNotPresent
        );

        // Checking again after the root is restored recovers the export to
        // present through one authoritative enumeration.
        let recovered = handle_enumerate_exports(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
            6_000,
        );
        match recovered {
            CommandEnvelope::Ok { data, .. } => {
                assert!(data.authoritative);
                assert_eq!(data.outcome, "complete");
                assert_eq!(data.restored, 1);
                assert_eq!(data.missing_marked, 0);
            }
            other => panic!("unexpected recovery response: {other:?}"),
        }
        let restored_present: bool = database
            .lock()
            .unwrap()
            .list_export_candidates(&root.id, 10, None)
            .unwrap()
            .items
            .first()
            .is_some_and(|item| item.presence == fruitboard_storage::ExportPresence::Present);
        assert!(restored_present);
        assert_eq!(fs::read(audio).unwrap(), bytes);

        // Disabled roots and malformed list requests fail with fixed codes.
        {
            let mut guard = database.lock().unwrap();
            guard.set_scan_root_enabled(&root.id, false).unwrap();
        }
        let disabled = handle_enumerate_exports(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
            5_000,
        );
        match disabled {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::AccessDenied);
            }
            other => panic!("expected access denied: {other:?}"),
        }
        let disabled_list = handle_list_export_candidates(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
        );
        match disabled_list {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::AccessDenied);
            }
            other => panic!("expected access denied list: {other:?}"),
        }
        {
            let mut guard = database.lock().unwrap();
            guard.set_scan_root_enabled(&root.id, true).unwrap();
        }
        let bad_cursor = handle_list_export_candidates(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id, "cursor": "v1:other:0"})),
        );
        match bad_cursor {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::InvalidCursor);
            }
            other => panic!("expected invalid cursor: {other:?}"),
        }
    }

    #[cfg(feature = "media-enumeration")]
    #[test]
    fn invalid_clocks_fail_closed_before_enumeration_or_presence_stamps() {
        assert_eq!(timestamp_ms(1).unwrap(), 1);
        assert_eq!(timestamp_ms(i64::MAX as u64).unwrap(), i64::MAX);
        let invalid_clocks = [0, i64::MAX as u64 + 1, u64::MAX];
        for now_ms in invalid_clocks {
            assert!(timestamp_ms(now_ms).is_err());
        }

        let directory = TestDirectory::new();
        let project_root = directory.path().join("projects");
        fs::create_dir(&project_root).unwrap();
        fs::write(
            project_root.join("bounce.wav"),
            b"synthetic metadata-only bytes",
        )
        .unwrap();
        let database = Arc::new(Mutex::new(
            Database::open(&directory.path().join("app")).unwrap(),
        ));
        let root = {
            let mut guard = database.lock().unwrap();
            guard
                .add_scan_root("Projects", &project_root.to_string_lossy())
                .unwrap()
        };
        let service = Service::new(database.clone());
        let (commands, _logs) = runtime();

        for now_ms in invalid_clocks {
            let response = handle_enumerate_exports(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1, "rootId": root.id})),
                now_ms,
            );
            match response {
                CommandEnvelope::Error { error, .. } => {
                    assert_eq!(error.code, ErrorCode::InvalidRequest);
                }
                other => panic!("invalid clock {now_ms} must reject: {other:?}"),
            }
        }
        assert!(
            database
                .lock()
                .unwrap()
                .list_export_candidates(&root.id, 10, None)
                .unwrap()
                .items
                .is_empty()
        );

        let created = handle_enumerate_exports(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
            2_000,
        );
        match created {
            CommandEnvelope::Ok { data, .. } => {
                assert!(data.authoritative);
                assert_eq!(data.created, 1);
            }
            other => panic!("unexpected valid enumerate response: {other:?}"),
        }

        let moved_root = directory.path().join("projects-moved");
        fs::rename(&project_root, &moved_root).unwrap();
        for now_ms in invalid_clocks {
            let response = handle_enumerate_exports(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1, "rootId": root.id})),
                now_ms,
            );
            match response {
                CommandEnvelope::Error { error, .. } => {
                    assert_eq!(error.code, ErrorCode::InvalidRequest);
                }
                other => panic!("invalid clock {now_ms} must reject before stamping: {other:?}"),
            }
        }
        let page = database
            .lock()
            .unwrap()
            .list_export_candidates(&root.id, 10, None)
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(
            page.items[0].presence,
            fruitboard_storage::ExportPresence::Present
        );
        assert_eq!(page.items[0].last_seen_at_ms, Some(2_000));
    }
}
