//! Phase 7 export association suggestion and confirmation commands
//! (issues #504 and #505).
//!
//! Renderer inputs are strict, versioned, and contain no paths, scores,
//! evidence text, locators, or raw fingerprints beyond opaque IDs and the
//! displayed path-free fingerprint digest. Rust is the sole association
//! writer through the typed storage boundary. Diagnostic codes are fixed and
//! path-free. Commands never read, write, play, or mutate audio, and never
//! mint a playback capability or media-read grant.

use super::{AppError, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
#[cfg(feature = "export-matcher")]
use crate::storage_failed;
use crate::{decode_request, invalid_request};
use fruitboard_storage::{Database, ExportAssociationPage, ExportAssociationSummary};
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(feature = "export-matcher")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

const MAX_REQUEST_BYTES: usize = 4096;
const MAX_CURSOR_BYTES: usize = 32;
const MAX_OPAQUE_ID_BYTES: usize = 128;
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
    project_file_id: Option<String>,
    #[serde(default)]
    page_size: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DecisionRequest {
    schema_version: u64,
    association_id: String,
    expected_fingerprint: String,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ManualAssociateRequest {
    schema_version: u64,
    project_file_id: String,
    exported_audio_id: String,
    expected_fingerprint: String,
}

#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReconfirmReplacementRequest {
    schema_version: u64,
    association_id: String,
    expected_association_fingerprint: String,
    replacement_exported_audio_id: String,
    expected_replacement_fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ListAssociationsResponse {
    page: ExportAssociationPage,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssociationResponse {
    association: ExportAssociationSummary,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AssociationRemovedResponse {
    association_id: String,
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
        let now_ms = timestamp_ms(now_ms)?;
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
            let page = match request.project_file_id.as_deref() {
                Some(project_file_id) => database
                    .list_project_export_associations(
                        project_file_id,
                        page_size,
                        request.cursor.as_deref(),
                    )
                    .map_err(map_storage_error)?,
                None => database
                    .list_export_associations(page_size, request.cursor.as_deref())
                    .map_err(map_storage_error)?,
            };
            Ok(ListAssociationsResponse { page })
        }
    }

    fn confirm(
        &self,
        request: DecisionRequest,
        now_ms: u64,
    ) -> Result<AssociationResponse, AppError> {
        self.set_decision(request, now_ms, true)
    }

    fn reject(
        &self,
        request: DecisionRequest,
        now_ms: u64,
    ) -> Result<AssociationResponse, AppError> {
        self.set_decision(request, now_ms, false)
    }

    fn set_decision(
        &self,
        request: DecisionRequest,
        now_ms: u64,
        confirmed: bool,
    ) -> Result<AssociationResponse, AppError> {
        #[cfg(not(feature = "export-matcher"))]
        {
            let _ = (&self.database, &request, now_ms, confirmed);
            Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::ExportMatcherDisabled,
            ))
        }
        #[cfg(feature = "export-matcher")]
        {
            let now_ms = timestamp_ms(now_ms)?;
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            let association = if confirmed {
                database
                    .confirm_export_association(
                        &request.association_id,
                        &request.expected_fingerprint,
                        now_ms,
                    )
                    .map_err(map_decision_error)?
            } else {
                database
                    .reject_export_association(
                        &request.association_id,
                        &request.expected_fingerprint,
                        now_ms,
                    )
                    .map_err(map_decision_error)?
            };
            Ok(AssociationResponse { association })
        }
    }

    fn associate_manually(
        &self,
        request: ManualAssociateRequest,
        now_ms: u64,
    ) -> Result<AssociationResponse, AppError> {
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
            let now_ms = timestamp_ms(now_ms)?;
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            let association = database
                .associate_export_manually(
                    &request.project_file_id,
                    &request.exported_audio_id,
                    &request.expected_fingerprint,
                    now_ms,
                )
                .map_err(map_decision_error)?;
            Ok(AssociationResponse { association })
        }
    }

    fn reconfirm_replacement(
        &self,
        request: ReconfirmReplacementRequest,
        now_ms: u64,
    ) -> Result<AssociationResponse, AppError> {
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
            let now_ms = timestamp_ms(now_ms)?;
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            let association = database
                .reconfirm_replaced_export(
                    &request.association_id,
                    &request.expected_association_fingerprint,
                    &request.replacement_exported_audio_id,
                    &request.expected_replacement_fingerprint,
                    now_ms,
                )
                .map_err(map_decision_error)?;
            Ok(AssociationResponse { association })
        }
    }

    fn remove(&self, request: DecisionRequest) -> Result<AssociationRemovedResponse, AppError> {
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
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            let association_id = database
                .remove_export_association(&request.association_id, &request.expected_fingerprint)
                .map_err(map_decision_error)?;
            Ok(AssociationRemovedResponse { association_id })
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

#[cfg(feature = "export-matcher")]
fn map_decision_error(error: fruitboard_storage::StorageError) -> AppError {
    use fruitboard_storage::StorageError;
    match error {
        StorageError::NotFound => AppError::new(
            ErrorCode::NotFound,
            DiagnosticCode::ExportAssociationNotFound,
        ),
        StorageError::Conflict => AppError::new(
            ErrorCode::Conflict,
            DiagnosticCode::ExportAssociationConflict,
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

fn valid_fingerprint(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn valid_cursor(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_CURSOR_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_'))
}

#[cfg(feature = "export-matcher")]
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
            .project_file_id
            .as_deref()
            .is_some_and(|id| !valid_opaque_id(id))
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

fn decode_decision_request(value: Option<Value>) -> Result<DecisionRequest, AppError> {
    let request: DecisionRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.association_id)
        || !valid_fingerprint(&request.expected_fingerprint)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

fn decode_manual_associate_request(
    value: Option<Value>,
) -> Result<ManualAssociateRequest, AppError> {
    let request: ManualAssociateRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.project_file_id)
        || !valid_opaque_id(&request.exported_audio_id)
        || !valid_fingerprint(&request.expected_fingerprint)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

fn decode_reconfirm_replacement_request(
    value: Option<Value>,
) -> Result<ReconfirmReplacementRequest, AppError> {
    let request: ReconfirmReplacementRequest = decode_request(Some(bounded_json(value)?))?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.association_id)
        || !valid_opaque_id(&request.replacement_exported_audio_id)
        || !valid_fingerprint(&request.expected_association_fingerprint)
        || !valid_fingerprint(&request.expected_replacement_fingerprint)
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

pub(crate) fn handle_confirm_export_association(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<AssociationResponse> {
    commands.execute("confirm_export_association", || {
        let request = decode_decision_request(request)?;
        service.confirm(request, now_ms)
    })
}

pub(crate) fn handle_reject_export_association(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<AssociationResponse> {
    commands.execute("reject_export_association", || {
        let request = decode_decision_request(request)?;
        service.reject(request, now_ms)
    })
}

pub(crate) fn handle_associate_export_manually(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<AssociationResponse> {
    commands.execute("associate_export_manually", || {
        let request = decode_manual_associate_request(request)?;
        service.associate_manually(request, now_ms)
    })
}

pub(crate) fn handle_reconfirm_replaced_export(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    now_ms: u64,
) -> CommandEnvelope<AssociationResponse> {
    commands.execute("reconfirm_replaced_export", || {
        let request = decode_reconfirm_replacement_request(request)?;
        service.reconfirm_replacement(request, now_ms)
    })
}

pub(crate) fn handle_remove_export_association(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<AssociationRemovedResponse> {
    commands.execute("remove_export_association", || {
        let request = decode_decision_request(request)?;
        service.remove(request)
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

    fn valid_fp(character: char) -> String {
        std::iter::repeat_n(character, 64).collect()
    }

    #[cfg(feature = "export-matcher")]
    fn expect_ok<T: std::fmt::Debug>(envelope: CommandEnvelope<T>) -> T {
        match envelope {
            CommandEnvelope::Ok { data, .. } => data,
            other => panic!("unexpected error envelope: {other:?}"),
        }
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
        assert!(
            decode_list_request(Some(
                json!({"schemaVersion": 1, "projectFileId": "project-a"})
            ))
            .is_ok()
        );
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("pageSize", json!(0)),
            ("pageSize", json!(101)),
            ("pageSize", json!("10")),
            ("projectFileId", json!("project/path")),
            ("projectFileId", json!("project\\path")),
            ("projectFileId", json!("../project")),
            ("projectFileId", json!("")),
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

        let fingerprint = valid_fp('a');
        let decision = json!({
            "schemaVersion": 1,
            "associationId": "association-1",
            "expectedFingerprint": fingerprint,
        });
        assert!(decode_decision_request(Some(decision.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("associationId", json!("association/1")),
            ("associationId", json!("")),
            ("expectedFingerprint", json!(valid_fp('A'))),
            ("expectedFingerprint", json!("abc")),
            ("expectedFingerprint", json!("a".repeat(65))),
            ("decision", json!("confirmed")),
            ("schemaVersion", json!(2)),
        ] {
            let mut request = decision.clone();
            request[key] = value;
            assert!(
                decode_decision_request(Some(request)).is_err(),
                "decision field {key} must reject"
            );
        }
        let manual = json!({
            "schemaVersion": 1,
            "projectFileId": "project-a",
            "exportedAudioId": "audio-a",
            "expectedFingerprint": fingerprint,
        });
        assert!(decode_manual_associate_request(Some(manual.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("projectFileId", json!("project/a")),
            ("exportedAudioId", json!("audio\\a")),
            ("expectedFingerprint", json!("not-a-fingerprint")),
            ("score", json!(100)),
            ("schemaVersion", json!(0)),
        ] {
            let mut request = manual.clone();
            request[key] = value;
            assert!(
                decode_manual_associate_request(Some(request)).is_err(),
                "manual field {key} must reject"
            );
        }
        let reconfirm = json!({
            "schemaVersion": 1,
            "associationId": "association-1",
            "expectedAssociationFingerprint": valid_fp('b'),
            "replacementExportedAudioId": "audio-b",
            "expectedReplacementFingerprint": valid_fp('c'),
        });
        assert!(decode_reconfirm_replacement_request(Some(reconfirm.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\bounce.wav")),
            ("associationId", json!("association/1")),
            ("replacementExportedAudioId", json!("audio/b")),
            ("expectedAssociationFingerprint", json!("short")),
            ("expectedReplacementFingerprint", json!("f".repeat(65))),
            ("replacementPath", json!("exports\\bounce.wav")),
            ("schemaVersion", json!(3)),
        ] {
            let mut request = reconfirm.clone();
            request[key] = value;
            assert!(
                decode_reconfirm_replacement_request(Some(request)).is_err(),
                "reconfirm field {key} must reject"
            );
        }
        assert!(
            decode_manual_associate_request(Some(
                json!({"schemaVersion": 1, "padding": "x".repeat(5000)})
            ))
            .is_err()
        );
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
        let decision = json!({
            "schemaVersion": 1,
            "associationId": "association-1",
            "expectedFingerprint": valid_fp('a'),
        });
        for envelope in [
            format!(
                "{:?}",
                handle_confirm_export_association(
                    &commands,
                    &service,
                    Some(decision.clone()),
                    2_000
                )
            ),
            format!(
                "{:?}",
                handle_reject_export_association(
                    &commands,
                    &service,
                    Some(decision.clone()),
                    2_000
                )
            ),
            format!(
                "{:?}",
                handle_remove_export_association(&commands, &service, Some(decision.clone()))
            ),
            format!(
                "{:?}",
                handle_associate_export_manually(
                    &commands,
                    &service,
                    Some(json!({
                        "schemaVersion": 1,
                        "projectFileId": "project-a",
                        "exportedAudioId": "audio-a",
                        "expectedFingerprint": valid_fp('a'),
                    })),
                    2_000
                )
            ),
            format!(
                "{:?}",
                handle_reconfirm_replaced_export(
                    &commands,
                    &service,
                    Some(json!({
                        "schemaVersion": 1,
                        "associationId": "association-1",
                        "expectedAssociationFingerprint": valid_fp('a'),
                        "replacementExportedAudioId": "audio-b",
                        "expectedReplacementFingerprint": valid_fp('b'),
                    })),
                    2_000
                )
            ),
        ] {
            assert!(envelope.contains("Unavailable"));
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
    fn setup_with_project() -> (TestDirectory, Arc<Mutex<Database>>, String, String) {
        use fruitboard_storage::{ExportFormat, ExportObservation, ScanKind, ScanObservation};

        let directory = TestDirectory::new();
        let database = Arc::new(Mutex::new(
            Database::open(&directory.path().join("app")).unwrap(),
        ));
        let (root_id, project_file_id) = {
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
            let project_file_id: String = guard
                .query_library(&fruitboard_storage::LibraryQuery {
                    scan_root_id: root.id.clone(),
                    page_size: 10,
                    cursor: None,
                    snapshot: None,
                })
                .unwrap()
                .locations
                .remove(0)
                .project_file_id;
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
            (root.id, project_file_id)
        };
        (directory, database, root_id, project_file_id)
    }

    #[cfg(feature = "export-matcher")]
    #[test]
    fn enabled_commands_confirm_reject_override_associate_reconfirm_and_remove() {
        use fruitboard_storage::{
            ExportAssociationOrigin, ExportAssociationPlaybackGate, ExportAssociationState,
            ExportFormat, ExportObservation, ManualDecisionAction,
        };

        let (directory, database, root_id, project_file_id) = setup_with_project();
        let sentinel = directory.path().join("sentinel.wav");
        fs::write(&sentinel, b"synthetic sentinel bytes").unwrap();
        let sentinel_before = fs::read(&sentinel).unwrap();
        let service = Service::new(database.clone());
        let (commands, logs) = runtime();

        let recompute = handle_recompute_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            2_000,
        );
        match recompute {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.outcome, fruitboard_storage::MatchOutcome::Complete);
                assert_eq!(data.created, 1);
            }
            other => panic!("unexpected recompute response: {other:?}"),
        }
        let listed = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "pageSize": 10,
            })),
        );
        let (association_id, fingerprint) = match listed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.page.items.len(), 1);
                let item = &data.page.items[0];
                assert_eq!(item.state, ExportAssociationState::Suggested);
                assert_eq!(item.origin, ExportAssociationOrigin::Suggestion);
                assert_eq!(
                    item.suggestion.as_ref().unwrap().evidence.presentation,
                    fruitboard_storage::MatchPresentation::Likely
                );
                assert!(item.manual_override_at_ms.is_none());
                assert_eq!(
                    item.playback_gate,
                    ExportAssociationPlaybackGate::NotConfirmed
                );
                assert_eq!(item.fingerprint.len(), 64);
                let json = serde_json::to_string(&data).unwrap();
                assert!(!json.contains("locator"));
                assert!(!json.contains("Assets\\\\Exports"));
                assert!(!json.contains(&root_id));
                assert!(!json.contains("C:\\\\Music"));
                assert!(!json.contains("token"));
                (item.id.clone(), item.fingerprint.clone())
            }
            other => panic!("unexpected list response: {other:?}"),
        };

        // Wrong fingerprint rejects; matching fingerprint confirms explicitly.
        let wrong = handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": valid_fp('0'),
            })),
            2_100,
        );
        assert!(matches!(
            wrong,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::Conflict
        ));
        let confirmed = handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": fingerprint,
            })),
            2_200,
        );
        let confirmed_summary = match confirmed {
            CommandEnvelope::Ok { data, .. } => data.association,
            other => panic!("unexpected confirm response: {other:?}"),
        };
        assert_eq!(confirmed_summary.state, ExportAssociationState::Confirmed);
        assert_eq!(confirmed_summary.manual_override_at_ms, Some(2_200));
        assert_eq!(
            confirmed_summary.manual_provenance.as_ref().unwrap().action,
            ManualDecisionAction::Confirm
        );
        assert_eq!(
            confirmed_summary.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let history = database
            .lock()
            .unwrap()
            .list_export_association_decisions(&association_id)
            .unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].action, ManualDecisionAction::Confirm);

        // Repeated confirmation is idempotent (same timestamp, provenance,
        // history length) across a later clock value.
        let repeated = handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": fingerprint,
            })),
            9_000,
        );
        match repeated {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.association, confirmed_summary);
            }
            other => panic!("unexpected repeated confirm response: {other:?}"),
        }
        assert_eq!(
            database
                .lock()
                .unwrap()
                .list_export_association_decisions(&association_id)
                .unwrap()
                .len(),
            1
        );

        // Explicit override confirmed -> rejected appends history revision 2
        // and preserves the original suggestion provenance.
        let rejected = handle_reject_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": fingerprint,
            })),
            3_000,
        );
        match rejected {
            CommandEnvelope::Ok { data, .. } => {
                let item = data.association;
                assert_eq!(item.state, ExportAssociationState::Rejected);
                assert_eq!(item.manual_override_at_ms, Some(3_000));
                let provenance = item.manual_provenance.as_ref().unwrap();
                assert_eq!(provenance.action, ManualDecisionAction::Reject);
                assert_eq!(
                    provenance.previous_state,
                    Some(ExportAssociationState::Confirmed)
                );
                assert!(provenance.previous_evidence_sha256.is_some());
                assert_eq!(
                    item.suggestion.as_ref().unwrap().algorithm_version,
                    fruitboard_storage::EXPORT_MATCH_ALGORITHM_VERSION
                );
            }
            other => panic!("unexpected reject response: {other:?}"),
        }
        let history = database
            .lock()
            .unwrap()
            .list_export_association_decisions(&association_id)
            .unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[1].revision, 2);
        assert_eq!(history[1].action, ManualDecisionAction::Reject);
        // Confirm again as idempotent after rejection? rejected repeated reject
        // is idempotent; recomputation must preserve the manual rejection.
        let reject_again = handle_reject_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": fingerprint,
            })),
            9_500,
        );
        assert!(matches!(reject_again, CommandEnvelope::Ok { .. }));
        let summary = database
            .lock()
            .unwrap()
            .recompute_export_associations(4_000)
            .unwrap();
        assert_eq!(summary.preserved_manual, 1);
        let after_recompute = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        );
        match after_recompute {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.page.items.len(), 1);
                assert_eq!(data.page.items[0].state, ExportAssociationState::Rejected);
                assert_eq!(data.page.items[0].manual_override_at_ms, Some(3_000));
            }
            other => panic!("unexpected list after recompute: {other:?}"),
        }

        // Manual association picks an enumerated in-root candidate through its
        // opaque ID/fingerprint and records explicit provenance.
        {
            let mut guard = database.lock().unwrap();
            guard
                .apply_export_enumeration(
                    &root_id,
                    &[
                        ExportObservation {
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
                        },
                        ExportObservation {
                            locator: r"Albums\Exports\Other.wav".to_owned(),
                            locator_key: "v1:s:Albums/s:Exports/s:Other.wav".to_owned(),
                            display_filename: "Other.wav".to_owned(),
                            format: ExportFormat::Wav,
                            byte_size: 2_100_000,
                            modified_at_ns: 2_100_000_000_000,
                            identity_volume_serial: "7".to_owned(),
                            identity_file_id: "10".to_owned(),
                            hardlink_count: Some(1),
                            ambiguous_hardlink: false,
                        },
                    ],
                    5_000,
                )
                .unwrap();
        }
        let candidates = database
            .lock()
            .unwrap()
            .list_export_candidates(&root_id, 10, None)
            .unwrap();
        let other = candidates
            .items
            .iter()
            .find(|item| item.display_filename == "Other.wav")
            .unwrap()
            .clone();
        let manual = handle_associate_export_manually(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "exportedAudioId": other.exported_audio_id,
                "expectedFingerprint": other.fingerprint,
            })),
            5_200,
        );
        match manual {
            CommandEnvelope::Ok { data, .. } => {
                let item = data.association;
                assert_eq!(item.state, ExportAssociationState::Confirmed);
                assert_eq!(item.origin, ExportAssociationOrigin::ManualAssociation);
                assert!(item.suggestion.is_none());
                assert_eq!(item.manual_override_at_ms, Some(5_200));
                assert_eq!(
                    item.manual_provenance.as_ref().unwrap().action,
                    ManualDecisionAction::ManualAssociate
                );
                assert_eq!(
                    item.playback_gate,
                    ExportAssociationPlaybackGate::ConfirmedCurrent
                );
            }
            other => panic!("unexpected manual association: {other:?}"),
        }
        let unknown = handle_associate_export_manually(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "exportedAudioId": "missing-audio",
                "expectedFingerprint": valid_fp('a'),
            })),
            5_300,
        );
        assert!(matches!(
            unknown,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::NotFound
        ));

        // Same-path replacement with a different identity preserves the old
        // confirmed association/manual decision and requires explicit
        // re-confirmation before the replacement is confirmed.
        {
            let mut guard = database.lock().unwrap();
            let summary = guard
                .apply_export_enumeration(
                    &root_id,
                    &[ExportObservation {
                        locator: r"Albums\Exports\Song.wav".to_owned(),
                        locator_key: "v1:s:Albums/s:Exports/s:Song.wav".to_owned(),
                        display_filename: "Song.wav".to_owned(),
                        format: ExportFormat::Wav,
                        byte_size: 2_500_000,
                        modified_at_ns: 2_500_000_000_000,
                        identity_volume_serial: "7".to_owned(),
                        identity_file_id: "99".to_owned(),
                        hardlink_count: Some(1),
                        ambiguous_hardlink: false,
                    }],
                    6_000,
                )
                .unwrap();
            assert_eq!(summary.replaced, 1);
        }
        let listed_after_replace = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        );
        let old_summary = match listed_after_replace {
            CommandEnvelope::Ok { data, .. } => data
                .page
                .items
                .iter()
                .find(|item| item.id == association_id)
                .expect("old association must remain")
                .clone(),
            other => panic!("unexpected list after replace: {other:?}"),
        };
        assert_eq!(old_summary.state, ExportAssociationState::Rejected);
        let manual_old = match handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        ) {
            CommandEnvelope::Ok { data, .. } => data
                .page
                .items
                .into_iter()
                .find(|item| item.origin == ExportAssociationOrigin::ManualAssociation)
                .unwrap(),
            other => panic!("unexpected full list: {other:?}"),
        };
        assert_eq!(manual_old.state, ExportAssociationState::Confirmed);
        assert_eq!(
            manual_old.manual_override_at_ms,
            Some(5_200),
            "historical manual decision is preserved"
        );
        let replacement = old_summary
            .replacement
            .expect("old rejected association also records replacement lineage");
        assert!(replacement.identity_changed);
        assert_ne!(
            replacement.previous_fingerprint,
            replacement.replacement_fingerprint
        );
        assert_eq!(
            old_summary.playback_gate,
            ExportAssociationPlaybackGate::NotConfirmed
        );

        // Replace the manually associated export to exercise explicit
        // replacement re-confirmation directly while preserving history.
        {
            let mut guard = database.lock().unwrap();
            guard
                .apply_export_enumeration(
                    &root_id,
                    &[ExportObservation {
                        locator: r"Albums\Exports\Other.wav".to_owned(),
                        locator_key: "v1:s:Albums/s:Exports/s:Other.wav".to_owned(),
                        display_filename: "Other.wav".to_owned(),
                        format: ExportFormat::Wav,
                        byte_size: 2_600_000,
                        modified_at_ns: 2_600_000_000_000,
                        identity_volume_serial: "7".to_owned(),
                        identity_file_id: "100".to_owned(),
                        hardlink_count: Some(1),
                        ambiguous_hardlink: false,
                    }],
                    6_500,
                )
                .unwrap();
        }
        let all = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        let (manual_id, manual_fp, replacement_id, replacement_fp, prior_fp) = match all {
            CommandEnvelope::Ok { data, .. } => {
                let manual = data
                    .page
                    .items
                    .iter()
                    .find(|item| item.origin == ExportAssociationOrigin::ManualAssociation)
                    .unwrap();
                let replacement = manual.replacement.as_ref().unwrap();
                assert!(replacement.identity_changed);
                assert!(replacement.reconfirmed_by_association_id.is_none());
                assert_eq!(
                    manual.playback_gate,
                    ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
                );
                (
                    manual.id.clone(),
                    manual.fingerprint.clone(),
                    replacement.replacement_exported_audio_id.clone(),
                    replacement.replacement_fingerprint.clone(),
                    replacement.previous_fingerprint.clone(),
                )
            }
            other => panic!("unexpected list: {other:?}"),
        };
        assert_eq!(manual_fp, prior_fp);
        let bad_reconfirm = handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": manual_id,
                "expectedAssociationFingerprint": manual_fp,
                "replacementExportedAudioId": replacement_id,
                "expectedReplacementFingerprint": valid_fp('f'),
            })),
            6_600,
        );
        assert!(matches!(
            bad_reconfirm,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::Conflict
        ));
        let reconfirmed = handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": manual_id,
                "expectedAssociationFingerprint": manual_fp,
                "replacementExportedAudioId": replacement_id,
                "expectedReplacementFingerprint": replacement_fp,
            })),
            6_700,
        );
        let reconfirmed_summary = match reconfirmed {
            CommandEnvelope::Ok { data, .. } => data.association,
            other => panic!("unexpected reconfirm response: {other:?}"),
        };
        assert_eq!(reconfirmed_summary.state, ExportAssociationState::Confirmed);
        assert_eq!(
            reconfirmed_summary.origin,
            ExportAssociationOrigin::ReplacementReconfirmation
        );
        assert_eq!(reconfirmed_summary.manual_override_at_ms, Some(6_700));
        assert_eq!(
            reconfirmed_summary
                .manual_provenance
                .as_ref()
                .unwrap()
                .action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            reconfirmed_summary.replaces_association_id.as_deref(),
            Some(manual_id.as_str())
        );
        assert_eq!(
            reconfirmed_summary.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        // Old association and its manual decision remain intact.
        let after_reconfirm = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        match after_reconfirm {
            CommandEnvelope::Ok { data, .. } => {
                let old = data
                    .page
                    .items
                    .iter()
                    .find(|item| item.id == manual_id)
                    .unwrap();
                assert_eq!(old.state, ExportAssociationState::Confirmed);
                assert_eq!(old.manual_override_at_ms, Some(5_200));
                assert_eq!(
                    old.playback_gate,
                    ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
                );
                let replacement = old.replacement.as_ref().unwrap();
                assert_eq!(
                    replacement.reconfirmed_by_association_id.as_deref(),
                    Some(reconfirmed_summary.id.as_str())
                );
            }
            other => panic!("unexpected list after reconfirm: {other:?}"),
        }
        // Repeated re-confirmation is idempotent.
        let repeated_reconfirm = handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": manual_id,
                "expectedAssociationFingerprint": manual_fp,
                "replacementExportedAudioId": replacement_id,
                "expectedReplacementFingerprint": replacement_fp,
            })),
            9_999,
        );
        match repeated_reconfirm {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.association.id, reconfirmed_summary.id);
                assert_eq!(data.association.manual_override_at_ms, Some(6_700));
            }
            other => panic!("unexpected repeated reconfirm: {other:?}"),
        }

        // Removing an association deletes only the association row/decision
        // state; stored audio rows and sentinel bytes are unchanged.
        let removed = handle_remove_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": reconfirmed_summary.id,
                "expectedFingerprint": replacement_fp,
            })),
        );
        match removed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.association_id, reconfirmed_summary.id)
            }
            other => panic!("unexpected remove response: {other:?}"),
        }
        let active_candidates = database
            .lock()
            .unwrap()
            .list_export_candidates(&root_id, 10, None)
            .unwrap()
            .items
            .len();
        assert_eq!(active_candidates, 2);
        assert_eq!(fs::read(&sentinel).unwrap(), sentinel_before);
        assert_eq!(
            database
                .lock()
                .unwrap()
                .list_export_association_decisions(&reconfirmed_summary.id),
            Err(fruitboard_storage::StorageError::NotFound)
        );
        let missing_remove = handle_remove_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": reconfirmed_summary.id,
                "expectedFingerprint": replacement_fp,
            })),
        );
        assert!(matches!(
            missing_remove,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::NotFound
        ));

        // Fixed path-free operations/diagnostics only.
        for event in logs.events() {
            let diagnostic = event
                .diagnostic
                .as_ref()
                .map(|value| value.as_str())
                .unwrap_or_default();
            assert!(!diagnostic.contains("Song"));
            assert!(!diagnostic.contains("Other"));
            assert!(!diagnostic.contains("Albums"));
            assert!(!diagnostic.contains("C:"));
            assert!(!diagnostic.contains("evidence"));
            assert!(!diagnostic.contains(&fingerprint));
            assert!(
                diagnostic.is_empty()
                    || diagnostic.starts_with("export_")
                    || diagnostic == "storage_busy"
                    || diagnostic == "storage_failed"
            );
            assert!(matches!(
                event.operation,
                "recompute_export_associations"
                    | "list_export_associations"
                    | "confirm_export_association"
                    | "reject_export_association"
                    | "associate_export_manually"
                    | "reconfirm_replaced_export"
                    | "remove_export_association"
            ));
        }

        // Conditional auto-approval does not exist: recomputing after all
        // manual decisions preserves them and only ever creates suggestions.
        let summary = database
            .lock()
            .unwrap()
            .recompute_export_associations(8_000)
            .unwrap();
        assert!(summary.authoritative);
        let after_final_recompute = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        match after_final_recompute {
            CommandEnvelope::Ok { data, .. } => {
                assert!(data.page.items.iter().all(|item| {
                    item.state != ExportAssociationState::Confirmed
                        || item.manual_override_at_ms.is_some()
                }));
                assert_eq!(
                    data.page
                        .items
                        .iter()
                        .filter(|item| {
                            item.state == ExportAssociationState::Confirmed
                                && item.origin == ExportAssociationOrigin::ReplacementReconfirmation
                        })
                        .count(),
                    0
                );
            }
            other => panic!("unexpected final list: {other:?}"),
        }
    }

    #[cfg(feature = "export-matcher")]
    #[test]
    fn common_confirmation_does_not_clear_replacement_reconfirmation_through_commands() {
        use fruitboard_storage::{
            ExportAssociationPlaybackGate, ExportAssociationState, ExportFormat, ExportObservation,
        };

        let (_directory, database, root_id, project_file_id) = setup_with_project();
        let service = Service::new(database.clone());
        let (commands, _logs) = runtime();
        let recompute = handle_recompute_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            2_000,
        );
        assert!(matches!(recompute, CommandEnvelope::Ok { .. }));
        let old = match handle_list_export_associations(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ) {
            CommandEnvelope::Ok { data, .. } => data.page.items[0].clone(),
            other => panic!("unexpected list: {other:?}"),
        };
        let confirmed = handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": old.id,
                "expectedFingerprint": old.fingerprint,
            })),
            3_000,
        );
        assert!(matches!(confirmed, CommandEnvelope::Ok { .. }));
        {
            let mut guard = database.lock().unwrap();
            let summary = guard
                .apply_export_enumeration(
                    &root_id,
                    &[ExportObservation {
                        locator: r"Albums\Exports\Song.wav".to_owned(),
                        locator_key: "v1:s:Albums/s:Exports/s:Song.wav".to_owned(),
                        display_filename: "Song.wav".to_owned(),
                        format: ExportFormat::Wav,
                        byte_size: 2_500_000,
                        modified_at_ns: 2_500_000_000_000,
                        identity_volume_serial: "7".to_owned(),
                        identity_file_id: "99".to_owned(),
                        hardlink_count: Some(1),
                        ambiguous_hardlink: false,
                    }],
                    4_000,
                )
                .unwrap();
            assert_eq!(summary.replaced, 1);
        }
        assert!(matches!(
            handle_recompute_export_associations(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1})),
                4_100,
            ),
            CommandEnvelope::Ok { data, .. } if data.created == 1
        ));
        let items = match handle_list_export_associations(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ) {
            CommandEnvelope::Ok { data, .. } => data.page.items,
            other => panic!("unexpected list: {other:?}"),
        };
        let old_row = items.iter().find(|item| item.id == old.id).unwrap();
        let replacement = old_row.replacement.clone().unwrap();
        let suggestion = items
            .iter()
            .find(|item| item.id != old.id && item.state == ExportAssociationState::Suggested)
            .unwrap()
            .clone();
        let common = handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": suggestion.id,
                "expectedFingerprint": suggestion.fingerprint,
            })),
            5_000,
        );
        match common {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.association.state, ExportAssociationState::Confirmed);
                assert_eq!(
                    data.association.playback_gate,
                    ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
                );
                assert!(data.association.replaces_association_id.is_none());
                assert_eq!(
                    data.association
                        .manual_provenance
                        .as_ref()
                        .unwrap()
                        .previous_fingerprint,
                    None
                );
            }
            other => panic!("unexpected common confirmation: {other:?}"),
        }
        let after_common = match handle_list_export_associations(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ) {
            CommandEnvelope::Ok { data, .. } => data.page.items,
            other => panic!("unexpected list: {other:?}"),
        };
        let old_after = after_common.iter().find(|item| item.id == old.id).unwrap();
        assert_eq!(
            old_after.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert!(
            old_after
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .is_none()
        );
        assert_eq!(
            after_common
                .iter()
                .find(|item| item.id == suggestion.id)
                .unwrap()
                .playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        let reconfirmed = handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": old.id,
                "expectedAssociationFingerprint": old.fingerprint,
                "replacementExportedAudioId": replacement.replacement_exported_audio_id,
                "expectedReplacementFingerprint": replacement.replacement_fingerprint,
            })),
            6_000,
        );
        assert!(matches!(
            reconfirmed,
            CommandEnvelope::Ok { data, .. }
                if data.association.id == suggestion.id
                    && data.association.playback_gate
                        == ExportAssociationPlaybackGate::ConfirmedCurrent
        ));
    }

    #[cfg(feature = "export-matcher")]
    #[test]
    fn double_replacement_reconfirmation_binds_to_last_valid_confirmed_ancestor_through_commands() {
        use fruitboard_storage::{
            ExportAssociationPlaybackGate, ExportAssociationState, ExportFormat, ExportObservation,
            ManualDecisionAction,
        };

        fn replacement_observation(
            size: u64,
            modified_at_ns: i64,
            file_id: &str,
        ) -> ExportObservation {
            ExportObservation {
                locator: r"Albums\Exports\Song.wav".to_owned(),
                locator_key: "v1:s:Albums/s:Exports/s:Song.wav".to_owned(),
                display_filename: "Song.wav".to_owned(),
                format: ExportFormat::Wav,
                byte_size: size,
                modified_at_ns,
                identity_volume_serial: "7".to_owned(),
                identity_file_id: file_id.to_owned(),
                hardlink_count: Some(1),
                ambiguous_hardlink: false,
            }
        }

        fn project_items(
            commands: &CommandRuntime,
            service: &Service,
            project_file_id: &str,
        ) -> Vec<fruitboard_storage::ExportAssociationSummary> {
            match handle_list_export_associations(
                commands,
                service,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                })),
            ) {
                CommandEnvelope::Ok { data, .. } => data.page.items,
                other => panic!("unexpected list: {other:?}"),
            }
        }

        let (_directory, database, root_id, project_file_id) = setup_with_project();
        let service = Service::new(database.clone());
        let (commands, _logs) = runtime();
        assert!(matches!(
            handle_recompute_export_associations(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1})),
                2_000,
            ),
            CommandEnvelope::Ok { .. }
        ));
        let old_a = project_items(&commands, &service, &project_file_id).remove(0);
        let confirmed_a = expect_ok(handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": old_a.id,
                "expectedFingerprint": old_a.fingerprint,
            })),
            3_000,
        ))
        .association;
        assert_eq!(
            confirmed_a.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );

        {
            let mut guard = database.lock().unwrap();
            assert_eq!(
                guard
                    .apply_export_enumeration(
                        &root_id,
                        &[replacement_observation(2_500_000, 2_500_000_000_000, "101",)],
                        4_000,
                    )
                    .unwrap()
                    .replaced,
                1
            );
        }
        assert!(matches!(
            handle_recompute_export_associations(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1})),
                4_100,
            ),
            CommandEnvelope::Ok { data, .. } if data.created == 1
        ));
        let suggestion_b = project_items(&commands, &service, &project_file_id)
            .into_iter()
            .find(|item| item.id != old_a.id && item.state == ExportAssociationState::Suggested)
            .unwrap();

        {
            let mut guard = database.lock().unwrap();
            assert_eq!(
                guard
                    .apply_export_enumeration(
                        &root_id,
                        &[replacement_observation(3_000_000, 3_000_000_000_000, "102",)],
                        5_000,
                    )
                    .unwrap()
                    .replaced,
                1
            );
        }
        assert!(matches!(
            handle_recompute_export_associations(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1})),
                5_100,
            ),
            CommandEnvelope::Ok { data, .. } if data.created == 1
        ));
        let after_c = project_items(&commands, &service, &project_file_id);
        let old_a_after_c = after_c.iter().find(|item| item.id == old_a.id).unwrap();
        let replacement_a = old_a_after_c.replacement.as_ref().unwrap();
        let suggestion_c = after_c
            .iter()
            .find(|item| {
                item.id != old_a.id
                    && item.id != suggestion_b.id
                    && item.exported_audio_id != suggestion_b.exported_audio_id
                    && item.state == ExportAssociationState::Suggested
            })
            .unwrap()
            .clone();
        assert_eq!(
            replacement_a.replacement_exported_audio_id,
            suggestion_c.exported_audio_id
        );
        assert_eq!(replacement_a.previous_fingerprint, old_a.fingerprint);
        assert_eq!(
            replacement_a.replacement_fingerprint,
            suggestion_c.fingerprint
        );
        assert!(!replacement_a.replacement_retired);
        assert!(replacement_a.reconfirmed_by_association_id.is_none());

        // Re-confirming against the pending intermediate B is rejected.
        let against_b = handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": old_a.id,
                "expectedAssociationFingerprint": old_a.fingerprint,
                "replacementExportedAudioId": suggestion_b.exported_audio_id,
                "expectedReplacementFingerprint": suggestion_b.fingerprint,
            })),
            5_500,
        );
        assert!(matches!(
            against_b,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::Conflict
        ));

        // Common confirmation of C stays pending against A.
        let common_c = expect_ok(handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": suggestion_c.id,
                "expectedFingerprint": suggestion_c.fingerprint,
            })),
            6_000,
        ))
        .association;
        assert_eq!(
            common_c.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert_eq!(common_c.replaces_association_id, None);
        let old_after_common = project_items(&commands, &service, &project_file_id)
            .into_iter()
            .find(|item| item.id == old_a.id)
            .unwrap();
        assert!(
            old_after_common
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .is_none()
        );

        // Explicit re-confirmation against terminal C links directly to A.
        let reconfirmed = expect_ok(handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": old_a.id,
                "expectedAssociationFingerprint": old_a.fingerprint,
                "replacementExportedAudioId": suggestion_c.exported_audio_id,
                "expectedReplacementFingerprint": suggestion_c.fingerprint,
            })),
            7_000,
        ))
        .association;
        assert_eq!(reconfirmed.id, suggestion_c.id);
        assert_eq!(
            reconfirmed.replaces_association_id.as_deref(),
            Some(old_a.id.as_str())
        );
        assert_eq!(
            reconfirmed.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let provenance = reconfirmed.manual_provenance.as_ref().unwrap();
        assert_eq!(
            provenance.action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            provenance.previous_fingerprint.as_deref(),
            Some(old_a.fingerprint.as_str())
        );
        assert_eq!(
            provenance.replacement_fingerprint.as_deref(),
            Some(suggestion_c.fingerprint.as_str())
        );
        let old_final = project_items(&commands, &service, &project_file_id)
            .into_iter()
            .find(|item| item.id == old_a.id)
            .unwrap();
        assert_eq!(
            old_final
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .as_deref(),
            Some(suggestion_c.id.as_str())
        );
    }

    #[cfg(feature = "export-matcher")]
    #[test]
    fn invalid_clock_values_fail_closed_before_writing_or_mutating_associations() {
        use fruitboard_storage::ExportAssociationState;

        let (_directory, database, _root_id, _project_file_id) = setup_with_project();
        let service = Service::new(database.clone());
        let (commands, _logs) = runtime();
        let invalid_clocks = [0, i64::MAX as u64 + 1, u64::MAX];
        assert_eq!(timestamp_ms(1).unwrap(), 1);
        assert_eq!(timestamp_ms(i64::MAX as u64).unwrap(), i64::MAX);

        for now_ms in invalid_clocks {
            let recompute = handle_recompute_export_associations(
                &commands,
                &service,
                Some(json!({"schemaVersion": 1})),
                now_ms,
            );
            assert!(
                matches!(
                    recompute,
                    CommandEnvelope::Error { error, .. } if error.code == ErrorCode::InvalidRequest
                ),
                "recompute must reject clock {now_ms}"
            );
        }
        let listed = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        match listed {
            CommandEnvelope::Ok { data, .. } => assert!(data.page.items.is_empty()),
            other => panic!("unexpected list response: {other:?}"),
        }

        let recompute = handle_recompute_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            2_000,
        );
        assert!(matches!(recompute, CommandEnvelope::Ok { .. }));
        let listed = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        let (association_id, fingerprint) = match listed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.page.items.len(), 1);
                let item = &data.page.items[0];
                assert_eq!(item.state, ExportAssociationState::Suggested);
                assert!(item.manual_override_at_ms.is_none());
                (item.id.clone(), item.fingerprint.clone())
            }
            other => panic!("unexpected list response: {other:?}"),
        };

        for now_ms in invalid_clocks {
            let decision = json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": fingerprint,
            });
            for response in [
                handle_confirm_export_association(
                    &commands,
                    &service,
                    Some(decision.clone()),
                    now_ms,
                ),
                handle_reject_export_association(&commands, &service, Some(decision), now_ms),
            ] {
                assert!(
                    matches!(
                        response,
                        CommandEnvelope::Error { error, .. } if error.code == ErrorCode::InvalidRequest
                    ),
                    "decision must reject clock {now_ms}"
                );
            }
        }
        let manual = handle_associate_export_manually(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": "project-a",
                "exportedAudioId": "audio-a",
                "expectedFingerprint": valid_fp('a'),
            })),
            u64::MAX,
        );
        assert!(matches!(
            manual,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::InvalidRequest
        ));
        let reconfirm = handle_reconfirm_replaced_export(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": "association-a",
                "expectedAssociationFingerprint": valid_fp('b'),
                "replacementExportedAudioId": "audio-b",
                "expectedReplacementFingerprint": valid_fp('c'),
            })),
            0,
        );
        assert!(matches!(
            reconfirm,
            CommandEnvelope::Error { error, .. } if error.code == ErrorCode::InvalidRequest
        ));

        let listed = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "pageSize": 10})),
        );
        match listed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.page.items.len(), 1);
                assert_eq!(data.page.items[0].state, ExportAssociationState::Suggested);
                assert!(data.page.items[0].manual_override_at_ms.is_none());
            }
            other => panic!("unexpected list response: {other:?}"),
        }

        let confirmed = handle_confirm_export_association(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "associationId": association_id,
                "expectedFingerprint": fingerprint,
            })),
            2_200,
        );
        match confirmed {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.association.state, ExportAssociationState::Confirmed);
                assert_eq!(data.association.manual_override_at_ms, Some(2_200));
            }
            other => panic!("unexpected confirm response: {other:?}"),
        }
    }

    #[cfg(feature = "export-matcher")]
    #[test]
    fn busy_gate_and_cursor_errors_stay_fixed() {
        let (_directory, database, _root_id, _project_file_id) = setup_with_project();
        let service = Service::new(database);
        let (commands, logs) = runtime();
        let bad_cursor = handle_list_export_associations(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "cursor": "v1:bad"})),
        );
        match bad_cursor {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::InvalidCursor);
            }
            other => panic!("expected invalid cursor: {other:?}"),
        }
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
        assert!(
            logs.events()
                .iter()
                .all(|event| event.operation == "list_export_associations"
                    || event.operation == "recompute_export_associations")
        );
    }
}
