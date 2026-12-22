//! Timestamped per-project journal commands (migrations 015 and 025).
//!
//! The journal reuses the Board's committed read model (`project_file` as the
//! interim project identity) and adds timestamped entries with revision
//! history. `occurred_at_ms` is the journal timestamp (the date the entry is
//! about, editable); `created_at_ms` never changes after the insert while
//! `updated_at_ms` advances on every content revision. Migration 025 adds the
//! two-stage delete/history commands: delete keeps the entry restorable in
//! the separate journal-history section, older revisions can be removed
//! without renumbering, and only a deleted entry can be purged with all its
//! revisions. Those removals affect the active database only; earlier
//! backups stay intact. User text never enters logs or diagnostics.

use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{Database, JournalEntry, JournalRevision, MAX_JOURNAL_BODY_CHARS};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_SAFE_JSON_INTEGER: i64 = 9_007_199_254_740_991;
/// Covers the largest valid request: a 20,000-character body conservatively
/// JSON-escaped up to six bytes per character plus schema and identifiers.
const MAX_REQUEST_BYTES: usize = MAX_JOURNAL_BODY_CHARS * 6 + 4096;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetJournalRequest {
    schema_version: u64,
    project_file_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateJournalEntryRequest {
    schema_version: u64,
    project_file_id: String,
    occurred_at_ms: i64,
    body: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UpdateJournalEntryRequest {
    schema_version: u64,
    entry_id: String,
    occurred_at_ms: i64,
    body: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetJournalHistoryRequest {
    schema_version: u64,
    entry_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DeleteJournalEntryRequest {
    schema_version: u64,
    entry_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RestoreJournalEntryRequest {
    schema_version: u64,
    entry_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PurgeJournalEntryRequest {
    schema_version: u64,
    entry_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RemoveJournalRevisionRequest {
    schema_version: u64,
    entry_id: String,
    revision_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JournalEntryResponse {
    id: String,
    project_file_id: String,
    occurred_at_ms: i64,
    body: String,
    created_at_ms: i64,
    updated_at_ms: i64,
    deleted_at_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JournalRevisionResponse {
    id: String,
    journal_entry_id: String,
    revision_number: i64,
    body: String,
    occurred_at_ms: i64,
    created_at_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JournalListResponse {
    entries: Vec<JournalEntryResponse>,
    total_entries: i64,
    truncated: bool,
    deleted_entries: Vec<JournalEntryResponse>,
    deleted_total_entries: i64,
    deleted_truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PurgeJournalEntryResponse {
    entry_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RemoveJournalRevisionResponse {
    revision_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct JournalHistoryResponse {
    entry: JournalEntryResponse,
    revisions: Vec<JournalRevisionResponse>,
    total_revisions: i64,
    truncated: bool,
}

pub(crate) struct JournalService {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
}

impl JournalService {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        Self { database, clock }
    }

    fn now_ms(&self) -> i64 {
        i64::try_from(self.clock.now_millis())
            .unwrap_or(MAX_SAFE_JSON_INTEGER)
            .min(MAX_SAFE_JSON_INTEGER)
    }

    fn get_journal(&self, project_file_id: String) -> Result<JournalListResponse, AppError> {
        if !valid_opaque_id(&project_file_id) {
            return Err(invalid_request());
        }
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let list = database
            .list_journal_entries(&project_file_id)
            .map_err(map_project_journal_error)?;
        Ok(JournalListResponse {
            entries: list
                .entries
                .iter()
                .map(to_journal_entry)
                .collect::<Result<Vec<_>, _>>()?,
            total_entries: list.total_entries,
            truncated: list.truncated,
            deleted_entries: list
                .deleted_entries
                .iter()
                .map(to_journal_entry)
                .collect::<Result<Vec<_>, _>>()?,
            deleted_total_entries: list.deleted_total_entries,
            deleted_truncated: list.deleted_truncated,
        })
    }

    fn create_entry(
        &self,
        project_file_id: String,
        occurred_at_ms: i64,
        body: String,
    ) -> Result<JournalEntryResponse, AppError> {
        if !valid_opaque_id(&project_file_id)
            || !(0..=MAX_SAFE_JSON_INTEGER).contains(&occurred_at_ms)
            || !is_journal_body_valid(&body)
        {
            return Err(invalid_request());
        }
        let now_ms = self.now_ms();
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let entry = database
            .create_journal_entry(&project_file_id, occurred_at_ms, &body, now_ms)
            .map_err(map_project_journal_error)?;
        to_journal_entry(&entry)
    }

    fn update_entry(
        &self,
        entry_id: String,
        occurred_at_ms: i64,
        body: String,
    ) -> Result<JournalEntryResponse, AppError> {
        if !valid_opaque_id(&entry_id)
            || !(0..=MAX_SAFE_JSON_INTEGER).contains(&occurred_at_ms)
            || !is_journal_body_valid(&body)
        {
            return Err(invalid_request());
        }
        let now_ms = self.now_ms();
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let current = database
            .get_journal_entry(&entry_id)
            .map_err(map_journal_error)?;
        validate_journal_entry(&current)?;
        let entry = database
            .update_journal_entry(&entry_id, occurred_at_ms, &body, now_ms)
            .map_err(map_journal_error)?;
        to_journal_entry(&entry)
    }

    fn get_history(&self, entry_id: String) -> Result<JournalHistoryResponse, AppError> {
        if !valid_opaque_id(&entry_id) {
            return Err(invalid_request());
        }
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let history = database
            .journal_history(&entry_id)
            .map_err(map_journal_error)?;
        Ok(JournalHistoryResponse {
            entry: to_journal_entry(&history.entry)?,
            revisions: history
                .revisions
                .iter()
                .map(to_journal_revision)
                .collect::<Result<Vec<_>, _>>()?,
            total_revisions: history.total_revisions,
            truncated: history.truncated,
        })
    }

    fn delete_entry(&self, entry_id: String) -> Result<JournalEntryResponse, AppError> {
        reject_journal_id(&entry_id)?;
        let now_ms = self.now_ms();
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let current = database
            .get_journal_entry(&entry_id)
            .map_err(map_journal_error)?;
        validate_journal_entry(&current)?;
        let entry = database
            .delete_journal_entry(&entry_id, now_ms)
            .map_err(map_journal_error)?;
        to_journal_entry(&entry)
    }

    fn restore_entry(&self, entry_id: String) -> Result<JournalEntryResponse, AppError> {
        reject_journal_id(&entry_id)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let current = database
            .get_journal_entry(&entry_id)
            .map_err(map_journal_error)?;
        validate_journal_entry(&current)?;
        let entry = database
            .restore_journal_entry(&entry_id)
            .map_err(map_journal_error)?;
        to_journal_entry(&entry)
    }

    fn purge_entry(&self, entry_id: String) -> Result<PurgeJournalEntryResponse, AppError> {
        reject_journal_id(&entry_id)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .purge_journal_entry(&entry_id)
            .map_err(map_journal_error)?;
        Ok(PurgeJournalEntryResponse { entry_id })
    }

    fn remove_revision(
        &self,
        entry_id: String,
        revision_id: String,
    ) -> Result<RemoveJournalRevisionResponse, AppError> {
        reject_journal_id(&entry_id)?;
        reject_journal_id(&revision_id)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .remove_journal_revision(&entry_id, &revision_id)
            .map_err(map_journal_error)?;
        Ok(RemoveJournalRevisionResponse { revision_id })
    }
}

/// Malformed IDs fail closed before any storage read or response echo: an
/// empty, NUL-bearing, oversized, path-shaped, or control-bearing value can
/// never name a journal entry, revision, or project file.
fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn reject_journal_id(id: &str) -> Result<(), AppError> {
    if !valid_opaque_id(id) {
        return Err(invalid_request());
    }
    Ok(())
}

fn valid_safe_stamp(value: i64) -> bool {
    (0..=MAX_SAFE_JSON_INTEGER).contains(&value)
}

/// Bound the decoded request before serde allocation. The ceiling covers the
/// largest valid journal request (see `MAX_REQUEST_BYTES`).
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

/// Unknown project files keep `unknown_board_project`; every other journal
/// storage failure uses the fixed journal diagnostics.
fn map_project_journal_error(error: fruitboard_storage::StorageError) -> AppError {
    match error {
        fruitboard_storage::StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
        }
        other => map_journal_error(other),
    }
}

/// Fixed journal diagnostics: unknown entries stay `unknown_journal_entry`;
/// state conflicts (editing a deleted entry, purging an active entry, or
/// removing the current revision) stay retryable `conflict` with a fixed
/// `journal_entry_conflict` diagnostic and never echo IDs or user text.
fn map_journal_error(error: fruitboard_storage::StorageError) -> AppError {
    match error {
        fruitboard_storage::StorageError::Busy => {
            AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
        }
        fruitboard_storage::StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownJournalEntry)
        }
        fruitboard_storage::StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::JournalEntryConflict)
        }
        other => map_storage_error(other),
    }
}

/// The v1 body rule mirrors the storage writer: bounded plain text without
/// NUL, and never blank. Storage rechecks it, so a tampered caller fails
/// closed even if this gate were bypassed.
fn is_journal_body_valid(body: &str) -> bool {
    !body.contains('\0')
        && body.chars().count() <= MAX_JOURNAL_BODY_CHARS
        && !body.trim().is_empty()
}

/// Stored rows are re-validated on read so a tampered database or an older
/// row outside the contract fails closed instead of being projected as a
/// trustworthy journal response.
fn validate_journal_entry(entry: &JournalEntry) -> Result<(), AppError> {
    if !valid_opaque_id(&entry.id)
        || !valid_opaque_id(&entry.project_file_id)
        || !is_journal_body_valid(&entry.body)
        || !valid_safe_stamp(entry.occurred_at_ms)
        || !valid_safe_stamp(entry.created_at_ms)
        || !valid_safe_stamp(entry.updated_at_ms)
        || entry
            .deleted_at_ms
            .is_some_and(|stamp| !valid_safe_stamp(stamp))
    {
        return Err(storage_failed());
    }
    Ok(())
}

fn to_journal_entry(entry: &JournalEntry) -> Result<JournalEntryResponse, AppError> {
    validate_journal_entry(entry)?;
    Ok(JournalEntryResponse {
        id: entry.id.clone(),
        project_file_id: entry.project_file_id.clone(),
        occurred_at_ms: entry.occurred_at_ms,
        body: entry.body.clone(),
        created_at_ms: entry.created_at_ms,
        updated_at_ms: entry.updated_at_ms,
        deleted_at_ms: entry.deleted_at_ms,
    })
}

fn to_journal_revision(revision: &JournalRevision) -> Result<JournalRevisionResponse, AppError> {
    if !valid_opaque_id(&revision.id)
        || !valid_opaque_id(&revision.journal_entry_id)
        || !(1..=MAX_SAFE_JSON_INTEGER).contains(&revision.revision_number)
        || !is_journal_body_valid(&revision.body)
        || !valid_safe_stamp(revision.occurred_at_ms)
        || !valid_safe_stamp(revision.created_at_ms)
    {
        return Err(storage_failed());
    }
    Ok(JournalRevisionResponse {
        id: revision.id.clone(),
        journal_entry_id: revision.journal_entry_id.clone(),
        revision_number: revision.revision_number,
        body: revision.body.clone(),
        occurred_at_ms: revision.occurred_at_ms,
        created_at_ms: revision.created_at_ms,
    })
}

pub(crate) fn handle_get_journal(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<JournalListResponse> {
    commands.execute("get_journal", move || {
        let request: GetJournalRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.get_journal(request.project_file_id)
    })
}

pub(crate) fn handle_create_journal_entry(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<JournalEntryResponse> {
    commands.execute("create_journal_entry", move || {
        let request: CreateJournalEntryRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.create_entry(
            request.project_file_id,
            request.occurred_at_ms,
            request.body,
        )
    })
}

pub(crate) fn handle_update_journal_entry(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<JournalEntryResponse> {
    commands.execute("update_journal_entry", move || {
        let request: UpdateJournalEntryRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.update_entry(request.entry_id, request.occurred_at_ms, request.body)
    })
}

pub(crate) fn handle_get_journal_history(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<JournalHistoryResponse> {
    commands.execute("get_journal_history", move || {
        let request: GetJournalHistoryRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.get_history(request.entry_id)
    })
}

pub(crate) fn handle_delete_journal_entry(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<JournalEntryResponse> {
    commands.execute("delete_journal_entry", move || {
        let request: DeleteJournalEntryRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.delete_entry(request.entry_id)
    })
}

pub(crate) fn handle_restore_journal_entry(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<JournalEntryResponse> {
    commands.execute("restore_journal_entry", move || {
        let request: RestoreJournalEntryRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.restore_entry(request.entry_id)
    })
}

pub(crate) fn handle_purge_journal_entry(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<PurgeJournalEntryResponse> {
    commands.execute("purge_journal_entry", move || {
        let request: PurgeJournalEntryRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.purge_entry(request.entry_id)
    })
}

pub(crate) fn handle_remove_journal_revision(
    commands: &CommandRuntime,
    journal: &JournalService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<RemoveJournalRevisionResponse> {
    commands.execute("remove_journal_revision", move || {
        let request: RemoveJournalRevisionRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        journal.remove_revision(request.entry_id, request.revision_id)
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
                "fruitboard-journal-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("journal test dir");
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

    fn test_service(directory: &TestDirectory, now_ms: u64) -> JournalService {
        JournalService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("journal test db"),
            )),
            Arc::new(FakeClock::new(now_ms)),
        )
    }

    fn seed_scan(journal: &JournalService) -> String {
        use fruitboard_storage::{ScanKind, ScanObservation};
        let database = journal.database.clone();
        let mut locked = database.lock().unwrap();
        let root = locked
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        locked.begin_scan_session("journal-session", 1).unwrap();
        locked.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
        let lease = locked
            .lease_next_scan("journal-session", 3, 100)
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
        let project_file_id = locked.read_board().unwrap().entries[0]
            .project_file_id
            .clone();
        drop(locked);
        project_file_id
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
    fn journal_roundtrips_entries_edits_and_history_with_fixed_diagnostics() {
        let directory = TestDirectory::new();
        let journal = test_service(&directory, 1_700_000_100_000);
        let project_file_id = seed_scan(&journal);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["totalEntries"], 0);
        assert_eq!(listed["data"]["truncated"], false);

        let (commands, _) = runtime();
        let created = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 1_700_000_000_000u64,
                "body": "First sketch.",
            })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        assert_eq!(created["data"]["occurredAtMs"], 1_700_000_000_000u64);
        assert_eq!(created["data"]["body"], "First sketch.");
        assert_eq!(created["data"]["createdAtMs"], 1_700_000_100_000u64);
        assert_eq!(created["data"]["updatedAtMs"], 1_700_000_100_000u64);
        let entry_id = created["data"]["id"].as_str().unwrap().to_owned();

        let (commands, _) = runtime();
        let updated = serde_json::to_value(handle_update_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "entryId": entry_id,
                "occurredAtMs": 1_700_000_050_000u64,
                "body": "First sketch, refined.",
            })),
        ))
        .unwrap();
        assert_eq!(updated["status"], "ok");
        assert_eq!(updated["data"]["body"], "First sketch, refined.");
        assert_eq!(updated["data"]["createdAtMs"], 1_700_000_100_000u64);

        let (commands, _) = runtime();
        let history = serde_json::to_value(handle_get_journal_history(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(history["status"], "ok");
        assert_eq!(history["data"]["totalRevisions"], 2);
        assert_eq!(history["data"]["truncated"], false);
        assert_eq!(history["data"]["revisions"][0]["revisionNumber"], 1);
        assert_eq!(history["data"]["revisions"][0]["body"], "First sketch.");
        assert_eq!(history["data"]["revisions"][1]["revisionNumber"], 2);
        assert_eq!(
            history["data"]["revisions"][1]["body"],
            "First sketch, refined."
        );
    }

    #[test]
    fn journal_rejects_unknown_references_and_invalid_input() {
        let directory = TestDirectory::new();
        let journal = test_service(&directory, 10);
        let project_file_id = seed_scan(&journal);

        let (commands, _) = runtime();
        let unknown_file = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "projectFileId": "missing-file" })),
        ))
        .unwrap();
        assert_eq!(unknown_file["error"]["code"], "not_found");

        let (commands, _) = runtime();
        let unknown_entry = serde_json::to_value(handle_get_journal_history(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": "missing-entry" })),
        ))
        .unwrap();
        assert_eq!(unknown_entry["error"]["code"], "not_found");

        // Fixed diagnostics distinguish an unknown project from an unknown
        // entry; these codes never cross the IPC boundary as free text.
        assert_eq!(
            journal
                .get_journal("missing-file".to_owned())
                .unwrap_err()
                .diagnostic()
                .diagnostic_code
                .as_str(),
            "unknown_board_project"
        );
        assert_eq!(
            journal
                .get_history("missing-entry".to_owned())
                .unwrap_err()
                .diagnostic()
                .diagnostic_code
                .as_str(),
            "unknown_journal_entry"
        );

        // Oversize, blank, NUL, and negative stamps are invalid requests.
        let oversize = "x".repeat(MAX_JOURNAL_BODY_CHARS + 1);
        for request in [
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 100,
                "body": oversize,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 100,
                "body": "   ",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": -1,
                "body": "Body.",
            }),
        ] {
            let (commands, _) = runtime();
            let rejected = serde_json::to_value(handle_create_journal_entry(
                &commands,
                &journal,
                Some(request),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }

        let (commands, _) = runtime();
        let malformed = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 100,
                "body": "Body.",
                "extra": true,
            })),
        ))
        .unwrap();
        assert_eq!(malformed["error"]["code"], "invalid_request");
    }

    #[test]
    fn journal_history_commands_roundtrip_delete_restore_remove_and_purge() {
        let directory = TestDirectory::new();
        let clock = Arc::new(FakeClock::new(1_700_000_100_000));
        let journal = JournalService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("journal test db"),
            )),
            clock.clone(),
        );
        let project_file_id = seed_scan(&journal);

        let (commands, _) = runtime();
        let created = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 1_700_000_000_000u64,
                "body": "First sketch.",
            })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        assert_eq!(created["data"]["deletedAtMs"], serde_json::Value::Null);
        let entry_id = created["data"]["id"].as_str().unwrap().to_owned();

        clock.set(1_700_000_200_000);
        let (commands, _) = runtime();
        let updated = serde_json::to_value(handle_update_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "entryId": entry_id,
                "occurredAtMs": 1_700_000_000_000u64,
                "body": "Second sketch.",
            })),
        ))
        .unwrap();
        assert_eq!(updated["status"], "ok");

        clock.set(1_700_000_300_000);
        let (commands, _) = runtime();
        let deleted = serde_json::to_value(handle_delete_journal_entry(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(deleted["status"], "ok");
        assert_eq!(deleted["data"]["deletedAtMs"], 1_700_000_300_000u64);
        assert_eq!(deleted["data"]["occurredAtMs"], 1_700_000_000_000u64);
        assert_eq!(deleted["data"]["body"], "Second sketch.");

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalEntries"], 0);
        assert_eq!(listed["data"]["entries"], json!([]));
        assert_eq!(listed["data"]["deletedTotalEntries"], 1);
        assert_eq!(listed["data"]["deletedEntries"][0]["id"], entry_id);
        assert_eq!(listed["data"]["deletedTruncated"], false);

        let (commands, _) = runtime();
        let history = serde_json::to_value(handle_get_journal_history(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(history["data"]["totalRevisions"], 2);
        let first_revision_id = history["data"]["revisions"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned();
        let current_revision_id = history["data"]["revisions"][1]["id"]
            .as_str()
            .unwrap()
            .to_owned();

        // Editing a deleted entry is a retryable conflict with a fixed
        // diagnostic and no user text in the error envelope.
        let (commands, _) = runtime();
        let deleted_edit = serde_json::to_value(handle_update_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "entryId": entry_id,
                "occurredAtMs": 1_700_000_000_000u64,
                "body": "Must not be saved.",
            })),
        ))
        .unwrap();
        assert_eq!(deleted_edit["error"]["code"], "conflict");
        assert_eq!(deleted_edit["error"]["retryable"], true);
        assert!(!deleted_edit.to_string().contains("Must not be saved."));
        assert_eq!(
            journal
                .update_entry(
                    entry_id.clone(),
                    1_700_000_000_000,
                    "Must not be saved.".to_owned()
                )
                .unwrap_err()
                .diagnostic()
                .diagnostic_code
                .as_str(),
            "journal_entry_conflict"
        );

        // Remove an older revision without changing the current snapshot.
        let (commands, _) = runtime();
        let removed = serde_json::to_value(handle_remove_journal_revision(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "entryId": entry_id,
                "revisionId": first_revision_id,
            })),
        ))
        .unwrap();
        assert_eq!(removed["status"], "ok");
        assert_eq!(removed["data"]["revisionId"], first_revision_id);
        let (commands, _) = runtime();
        let after_remove = serde_json::to_value(handle_get_journal_history(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(after_remove["data"]["totalRevisions"], 1);
        assert_eq!(after_remove["data"]["revisions"][0]["revisionNumber"], 2);
        assert_eq!(after_remove["data"]["entry"]["body"], "Second sketch.");

        let (commands, _) = runtime();
        let remove_current = serde_json::to_value(handle_remove_journal_revision(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "entryId": entry_id,
                "revisionId": current_revision_id,
            })),
        ))
        .unwrap();
        assert_eq!(remove_current["error"]["code"], "conflict");

        // Restore keeps the journal date and retained revisions.
        let (commands, _) = runtime();
        let restored = serde_json::to_value(handle_restore_journal_entry(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(restored["status"], "ok");
        assert_eq!(restored["data"]["deletedAtMs"], serde_json::Value::Null);
        assert_eq!(restored["data"]["occurredAtMs"], 1_700_000_000_000u64);
        assert_eq!(restored["data"]["body"], "Second sketch.");
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalEntries"], 1);
        assert_eq!(listed["data"]["entries"][0]["id"], entry_id);
        assert_eq!(listed["data"]["deletedTotalEntries"], 0);
        assert_eq!(listed["data"]["deletedEntries"], json!([]));

        // Purge requires the deleted stage and removes the entry with all
        // remaining revisions.
        let (commands, _) = runtime();
        let purge_active = serde_json::to_value(handle_purge_journal_entry(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(purge_active["error"]["code"], "conflict");
        let (commands, _) = runtime();
        let deleted_again = serde_json::to_value(handle_delete_journal_entry(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(deleted_again["status"], "ok");
        let (commands, _) = runtime();
        let purged = serde_json::to_value(handle_purge_journal_entry(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(purged["status"], "ok");
        assert_eq!(purged["data"]["entryId"], entry_id);
        let (commands, _) = runtime();
        let missing_history = serde_json::to_value(handle_get_journal_history(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        ))
        .unwrap();
        assert_eq!(missing_history["error"]["code"], "not_found");
    }

    #[test]
    fn journal_history_commands_reject_unknown_fields_bad_schemas_and_echo_no_user_text() {
        let directory = TestDirectory::new();
        let journal = test_service(&directory, 1_700_000_100_000);
        let project_file_id = seed_scan(&journal);

        let logs = Arc::new(RecordingLogSink::default());
        let commands = CommandRuntime::new(
            Arc::new(FakeClock::new(1_234)),
            Arc::new(FakeIdGenerator::new(1)),
            logs.clone(),
        );
        let secret_body = "PRIVATE JOURNAL TEXT /Users/example/session.flp";
        let created = handle_create_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 100,
                "body": secret_body,
            })),
        );
        let created_value = serde_json::to_value(&created).unwrap();
        let entry_id = created_value["data"]["id"].as_str().unwrap().to_owned();
        let history = handle_get_journal_history(
            &commands,
            &journal,
            Some(json!({ "schemaVersion": 1, "entryId": entry_id })),
        );
        let history_value = serde_json::to_value(&history).unwrap();
        let revision_id = history_value["data"]["revisions"][0]["id"]
            .as_str()
            .unwrap()
            .to_owned();

        // One call of each new command with unknown extra fields, bad schema
        // version, blank/NUL IDs, and missing requests.
        let delete_cases = [
            (
                json!({ "schemaVersion": 1, "entryId": entry_id, "extra": true }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 2, "entryId": entry_id }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "" }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "a\0b" }),
                "invalid_request",
            ),
        ];
        for (request, code) in delete_cases {
            let (commands, _) = runtime();
            let response = serde_json::to_value(handle_delete_journal_entry(
                &commands,
                &journal,
                Some(request),
            ))
            .unwrap();
            assert_eq!(response["error"]["code"], code);
        }
        let missing_delete =
            serde_json::to_value(handle_delete_journal_entry(&commands, &journal, None)).unwrap();
        assert_eq!(missing_delete["error"]["code"], "invalid_request");
        let restore_cases = [
            (
                json!({ "schemaVersion": 1, "entryId": entry_id, "extra": true }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 2, "entryId": entry_id }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "" }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "missing-entry" }),
                "not_found",
            ),
        ];
        for (request, code) in restore_cases {
            let (commands, _) = runtime();
            let response = serde_json::to_value(handle_restore_journal_entry(
                &commands,
                &journal,
                Some(request),
            ))
            .unwrap();
            assert_eq!(response["error"]["code"], code);
        }
        let purge_cases = [
            (
                json!({ "schemaVersion": 1, "entryId": entry_id, "extra": true }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 2, "entryId": entry_id }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "" }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "missing-entry" }),
                "not_found",
            ),
        ];
        for (request, code) in purge_cases {
            let (commands, _) = runtime();
            let response = serde_json::to_value(handle_purge_journal_entry(
                &commands,
                &journal,
                Some(request),
            ))
            .unwrap();
            assert_eq!(response["error"]["code"], code);
        }
        let remove_cases = [
            (
                json!({
                    "schemaVersion": 1,
                    "entryId": entry_id,
                    "revisionId": revision_id,
                    "extra": true,
                }),
                "invalid_request",
            ),
            (
                json!({
                    "schemaVersion": 2,
                    "entryId": entry_id,
                    "revisionId": revision_id,
                }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": entry_id, "revisionId": "" }),
                "invalid_request",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": "missing", "revisionId": revision_id }),
                "not_found",
            ),
            (
                json!({ "schemaVersion": 1, "entryId": entry_id, "revisionId": "missing-revision" }),
                "not_found",
            ),
        ];
        for (request, code) in remove_cases {
            let (commands, _) = runtime();
            let response = serde_json::to_value(handle_remove_journal_revision(
                &commands,
                &journal,
                Some(request),
            ))
            .unwrap();
            assert_eq!(response["error"]["code"], code);
        }

        // Missing request bodies fail closed for each new handler.
        let (missing_commands, _) = runtime();
        for response in [
            serde_json::to_value(handle_restore_journal_entry(
                &missing_commands,
                &journal,
                None,
            ))
            .unwrap(),
            serde_json::to_value(handle_purge_journal_entry(
                &missing_commands,
                &journal,
                None,
            ))
            .unwrap(),
            serde_json::to_value(handle_remove_journal_revision(
                &missing_commands,
                &journal,
                None,
            ))
            .unwrap(),
        ] {
            assert_eq!(response["error"]["code"], "invalid_request");
        }

        // Fixed diagnostics never contain IDs, paths, or user text.
        for error in [
            journal
                .delete_entry("missing-entry".to_owned())
                .unwrap_err(),
            journal
                .restore_entry("missing-entry".to_owned())
                .unwrap_err(),
            journal.purge_entry("missing-entry".to_owned()).unwrap_err(),
            journal
                .remove_revision("missing-entry".to_owned(), revision_id.clone())
                .unwrap_err(),
        ] {
            assert_eq!(error.user().code, ErrorCode::NotFound);
            assert_eq!(
                error.diagnostic().diagnostic_code.as_str(),
                "unknown_journal_entry"
            );
        }
        let conflict = journal.purge_entry(entry_id.clone()).unwrap_err();
        assert_eq!(conflict.user().code, ErrorCode::Conflict);
        assert!(conflict.user().retryable);
        assert_eq!(
            conflict.diagnostic().diagnostic_code.as_str(),
            "journal_entry_conflict"
        );

        // A rejected history command logs only fixed operation and diagnostic
        // fields, and neither the envelope nor the logs echo user text or
        // path-bearing payloads.
        let rejected = serde_json::to_value(handle_delete_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "entryId": entry_id,
                "extra": secret_body,
            })),
        ))
        .unwrap();
        assert_eq!(rejected["error"]["code"], "invalid_request");
        assert!(!rejected.to_string().contains("PRIVATE JOURNAL TEXT"));
        let log_text = format!("{:?}", logs.events());
        assert!(!log_text.contains("PRIVATE JOURNAL TEXT"));
        assert!(!log_text.contains("/Users/example"));
        for event in logs.events() {
            assert!(matches!(
                event.operation,
                "create_journal_entry" | "get_journal_history" | "delete_journal_entry"
            ));
        }
        assert_eq!(
            logs.events()
                .last()
                .and_then(|event| event.diagnostic.as_ref())
                .map(|diagnostic| diagnostic.as_str()),
            Some("request_schema_validation_failed")
        );
    }

    fn assert_error_code<T: serde::Serialize>(
        envelope: CommandEnvelope<T>,
        expected: &str,
        context: &str,
    ) {
        let response = serde_json::to_value(envelope).unwrap();
        assert_eq!(response["error"]["code"], expected, "{context}: {response}");
    }

    #[test]
    fn journal_commands_reject_non_opaque_and_oversize_ids() {
        let directory = TestDirectory::new();
        let journal = test_service(&directory, 1_700_000_100_000);
        let project_file_id = seed_scan(&journal);
        let (commands, _) = runtime();
        let created = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": 100,
                "body": "Valid entry.",
            })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        let entry_id = created["data"]["id"].as_str().unwrap().to_owned();

        let malformed_ids = [
            "../escape".to_owned(),
            "C:\\Private\\song.flp".to_owned(),
            "bad\nid".to_owned(),
            "bad\u{202e}id".to_owned(),
            "x".repeat(129),
        ];
        for id in &malformed_ids {
            let context = format!("malformed id {id:?}");
            assert_error_code(
                handle_get_journal(
                    &commands,
                    &journal,
                    Some(json!({ "schemaVersion": 1, "projectFileId": id })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_create_journal_entry(
                    &commands,
                    &journal,
                    Some(json!({
                        "schemaVersion": 1,
                        "projectFileId": id,
                        "occurredAtMs": 100,
                        "body": "Must not be stored.",
                    })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_update_journal_entry(
                    &commands,
                    &journal,
                    Some(json!({
                        "schemaVersion": 1,
                        "entryId": id,
                        "occurredAtMs": 100,
                        "body": "Must not be stored.",
                    })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_get_journal_history(
                    &commands,
                    &journal,
                    Some(json!({ "schemaVersion": 1, "entryId": id })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_delete_journal_entry(
                    &commands,
                    &journal,
                    Some(json!({ "schemaVersion": 1, "entryId": id })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_restore_journal_entry(
                    &commands,
                    &journal,
                    Some(json!({ "schemaVersion": 1, "entryId": id })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_purge_journal_entry(
                    &commands,
                    &journal,
                    Some(json!({ "schemaVersion": 1, "entryId": id })),
                ),
                "invalid_request",
                &context,
            );
            assert_error_code(
                handle_remove_journal_revision(
                    &commands,
                    &journal,
                    Some(json!({
                        "schemaVersion": 1,
                        "entryId": &entry_id,
                        "revisionId": id,
                    })),
                ),
                "invalid_request",
                &context,
            );
        }

        // Rejected creates never reach storage; the valid entry remains the
        // only journal row.
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalEntries"], 1);
        assert_eq!(listed["data"]["entries"][0]["body"], "Valid entry.");

        // The maximum accepted opaque ID length reaches the storage lookup
        // and is reported as missing rather than rejected at the boundary.
        let max_length_id = "a".repeat(128);
        let (commands, _) = runtime();
        assert_error_code(
            handle_get_journal(
                &commands,
                &journal,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": max_length_id,
                })),
            ),
            "not_found",
            "max-length project id",
        );
        let (commands, _) = runtime();
        assert_error_code(
            handle_get_journal_history(
                &commands,
                &journal,
                Some(json!({
                    "schemaVersion": 1,
                    "entryId": max_length_id,
                })),
            ),
            "not_found",
            "max-length entry id",
        );
    }

    #[test]
    fn journal_rejects_unsafe_json_integers_and_clamps_clock() {
        const MAX_SAFE_STAMP: i64 = 9_007_199_254_740_991;
        const UNSAFE_STAMP: i64 = MAX_SAFE_STAMP + 1;

        let directory = TestDirectory::new();
        let clock = Arc::new(FakeClock::new(1_700_000_100_000));
        let journal = JournalService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("journal test db"),
            )),
            clock,
        );
        let project_file_id = seed_scan(&journal);
        let (commands, _) = runtime();

        assert_error_code(
            handle_create_journal_entry(
                &commands,
                &journal,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "occurredAtMs": UNSAFE_STAMP,
                    "body": "Unsafe pagination stamp.",
                })),
            ),
            "invalid_request",
            "unsafe occurred_at_ms create",
        );
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["totalEntries"], 0);

        let (commands, _) = runtime();
        let created = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "occurredAtMs": MAX_SAFE_STAMP,
                "body": "Boundary stamp.",
            })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        assert_eq!(created["data"]["occurredAtMs"], MAX_SAFE_STAMP);
        let entry_id = created["data"]["id"].as_str().unwrap().to_owned();

        let (commands, _) = runtime();
        assert_error_code(
            handle_update_journal_entry(
                &commands,
                &journal,
                Some(json!({
                    "schemaVersion": 1,
                    "entryId": entry_id,
                    "occurredAtMs": UNSAFE_STAMP,
                    "body": "Must not replace.",
                })),
            ),
            "invalid_request",
            "unsafe occurred_at_ms update",
        );
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["totalEntries"], 1);
        assert_eq!(listed["data"]["entries"][0]["body"], "Boundary stamp.");
        assert_eq!(listed["data"]["entries"][0]["occurredAtMs"], MAX_SAFE_STAMP);

        // A clock beyond i64::MAX saturating to i64::MAX would surface an
        // unsafe JSON integer; clamp it to the safe Number ceiling instead.
        let clamp_directory = TestDirectory::new();
        let clamp_journal = JournalService::new(
            Arc::new(Mutex::new(
                Database::open(clamp_directory.path()).expect("journal test db"),
            )),
            Arc::new(FakeClock::new(u64::MAX)),
        );
        let clamp_project = seed_scan(&clamp_journal);
        let (commands, _) = runtime();
        let clamped = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &clamp_journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": clamp_project,
                "occurredAtMs": 100,
                "body": "Clamped clock.",
            })),
        ))
        .unwrap();
        assert_eq!(clamped["status"], "ok");
        assert_eq!(clamped["data"]["createdAtMs"], MAX_SAFE_STAMP);
        assert_eq!(clamped["data"]["updatedAtMs"], MAX_SAFE_STAMP);
        let clamped_id = clamped["data"]["id"].as_str().unwrap().to_owned();
        let (commands, _) = runtime();
        let deleted = serde_json::to_value(handle_delete_journal_entry(
            &commands,
            &clamp_journal,
            Some(json!({ "schemaVersion": 1, "entryId": clamped_id })),
        ))
        .unwrap();
        assert_eq!(deleted["status"], "ok");
        assert_eq!(deleted["data"]["deletedAtMs"], MAX_SAFE_STAMP);
    }

    #[test]
    fn journal_stored_rows_fail_closed_outside_the_contract() {
        const MAX_SAFE_STAMP: i64 = 9_007_199_254_740_991;
        const UNSAFE_STAMP: i64 = MAX_SAFE_STAMP + 1;

        let directory = TestDirectory::new();
        let journal = test_service(&directory, 10);
        let project_file_id = seed_scan(&journal);

        // A stored row with an unsafe creation stamp (legacy clock saturation
        // or tampering) fails closed for both list and history reads.
        let corrupt = {
            let mut database = journal.database.lock().unwrap();
            database
                .create_journal_entry(&project_file_id, 100, "Unsafe stamp.", UNSAFE_STAMP)
                .unwrap()
        };
        let (commands, _) = runtime();
        assert_error_code(
            handle_get_journal(
                &commands,
                &journal,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                })),
            ),
            "internal",
            "unsafe stored entry timestamp",
        );
        let (commands, _) = runtime();
        assert_error_code(
            handle_get_journal_history(
                &commands,
                &journal,
                Some(json!({ "schemaVersion": 1, "entryId": &corrupt.id })),
            ),
            "internal",
            "unsafe stored history timestamp",
        );
        // Mutating commands validate the stored row before writing so a
        // rejected command leaves the corrupt row unchanged.
        let (commands, _) = runtime();
        assert_error_code(
            handle_delete_journal_entry(
                &commands,
                &journal,
                Some(json!({ "schemaVersion": 1, "entryId": &corrupt.id })),
            ),
            "internal",
            "unsafe stored entry delete",
        );
        {
            let database = journal.database.lock().unwrap();
            let unchanged = database.get_journal_entry(&corrupt.id).unwrap();
            assert_eq!(unchanged.deleted_at_ms, None);
            assert_eq!(unchanged.body, "Unsafe stamp.");
        }
        {
            let mut database = journal.database.lock().unwrap();
            database.delete_journal_entry(&corrupt.id, 200).unwrap();
            database.purge_journal_entry(&corrupt.id).unwrap();
        }
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["totalEntries"], 0);

        // An unsafe revision inside an otherwise safe entry fails the history
        // read closed instead of projecting an unsafe timestamp to the client.
        let entry = {
            let mut database = journal.database.lock().unwrap();
            database
                .create_journal_entry(&project_file_id, 100, "Initial.", 200)
                .unwrap()
        };
        {
            let mut database = journal.database.lock().unwrap();
            database
                .update_journal_entry(&entry.id, 100, "Unsafe revision.", UNSAFE_STAMP)
                .unwrap();
            database
                .update_journal_entry(&entry.id, 100, "Final.", 400)
                .unwrap();
        }
        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_journal(
            &commands,
            &journal,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["totalEntries"], 1);
        assert_eq!(listed["data"]["entries"][0]["body"], "Final.");
        let (commands, _) = runtime();
        assert_error_code(
            handle_get_journal_history(
                &commands,
                &journal,
                Some(json!({ "schemaVersion": 1, "entryId": entry.id })),
            ),
            "internal",
            "unsafe stored revision timestamp",
        );
    }

    #[test]
    fn journal_projections_reject_malformed_stored_rows() {
        const MAX_SAFE_STAMP: i64 = 9_007_199_254_740_991;

        let valid_entry = JournalEntry {
            id: "entry-1".to_owned(),
            project_file_id: "project-1".to_owned(),
            occurred_at_ms: 100,
            body: "Body.".to_owned(),
            created_at_ms: 200,
            updated_at_ms: 200,
            deleted_at_ms: None,
        };
        assert!(to_journal_entry(&valid_entry).is_ok());
        for malformed in [
            JournalEntry {
                id: "bad/id".to_owned(),
                ..valid_entry.clone()
            },
            JournalEntry {
                project_file_id: "bad\0id".to_owned(),
                ..valid_entry.clone()
            },
            JournalEntry {
                body: "   \n ".to_owned(),
                ..valid_entry.clone()
            },
            JournalEntry {
                body: "has\0nul".to_owned(),
                ..valid_entry.clone()
            },
            JournalEntry {
                body: "x".repeat(MAX_JOURNAL_BODY_CHARS + 1),
                ..valid_entry.clone()
            },
            JournalEntry {
                occurred_at_ms: -1,
                ..valid_entry.clone()
            },
            JournalEntry {
                created_at_ms: MAX_SAFE_STAMP + 1,
                ..valid_entry.clone()
            },
            JournalEntry {
                updated_at_ms: MAX_SAFE_STAMP + 1,
                ..valid_entry.clone()
            },
            JournalEntry {
                deleted_at_ms: Some(MAX_SAFE_STAMP + 1),
                ..valid_entry.clone()
            },
        ] {
            assert!(to_journal_entry(&malformed).is_err());
        }

        let valid_revision = JournalRevision {
            id: "revision-1".to_owned(),
            journal_entry_id: "entry-1".to_owned(),
            revision_number: 1,
            body: "Body.".to_owned(),
            occurred_at_ms: 100,
            created_at_ms: 200,
        };
        assert!(to_journal_revision(&valid_revision).is_ok());
        for malformed in [
            JournalRevision {
                id: "bad/revision".to_owned(),
                ..valid_revision.clone()
            },
            JournalRevision {
                journal_entry_id: "entry\0id".to_owned(),
                ..valid_revision.clone()
            },
            JournalRevision {
                revision_number: 0,
                ..valid_revision.clone()
            },
            JournalRevision {
                revision_number: MAX_SAFE_STAMP + 1,
                ..valid_revision.clone()
            },
            JournalRevision {
                body: "   ".to_owned(),
                ..valid_revision.clone()
            },
            JournalRevision {
                body: "bad\0body".to_owned(),
                ..valid_revision.clone()
            },
            JournalRevision {
                occurred_at_ms: -1,
                ..valid_revision.clone()
            },
            JournalRevision {
                created_at_ms: MAX_SAFE_STAMP + 1,
                ..valid_revision.clone()
            },
        ] {
            assert!(to_journal_revision(&malformed).is_err());
        }
    }

    #[test]
    fn journal_request_bound_accepts_maximum_escaped_body() {
        let directory = TestDirectory::new();
        let journal = test_service(&directory, 1_700_000_100_000);
        let project_file_id = seed_scan(&journal);
        let body = "\u{1}".repeat(MAX_JOURNAL_BODY_CHARS);
        let request = json!({
            "schemaVersion": 1,
            "projectFileId": project_file_id,
            "occurredAtMs": 100,
            "body": body,
        });
        let serialized_len = serde_json::to_vec(&request).unwrap().len();
        assert!(serialized_len > 100_000);
        assert!(serialized_len <= MAX_REQUEST_BYTES);

        let (commands, _) = runtime();
        let response = serde_json::to_value(handle_create_journal_entry(
            &commands,
            &journal,
            Some(request),
        ))
        .unwrap();
        assert_eq!(response["status"], "ok", "{response}");
        assert_eq!(response["data"]["body"].as_str(), Some(body.as_str()));
    }
}
