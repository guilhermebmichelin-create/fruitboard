//! Scan-console IPC for the Phase 2 filesystem-only journey.
//!
//! This module exposes the durable scan worker (`crates/scan-execution`) and
//! the typed Library read model through Tauri commands shaped EXACTLY to the
//! client seam the draft PR #63 defined (`apps/client/src/library/contracts.ts`
//! on `feat/phase-2-library-scan-ui`), so a future native adapter maps 1:1:
//!
//! - `scan_now`, `cancel_scan`, `retry_scan`, `list_scan_statuses`,
//!   `get_library_page`, `get_scan_console_state`.
//! - `scan-status-changed` events after state transitions and poll-loop run
//!   completions. The renderer reconciles durable reads after attaching and
//!   when it regains focus.
//!
//! The commands are always registered so the client contract is stable. With
//! the `scan-console` cargo feature off, every console command returns the
//! typed `unavailable`/`scan_console_disabled` envelope and
//! `get_scan_console_state` reports `{enabled: false, runtimeAvailable: false}`;
//! scanner crates are excluded in that configuration. Standard builds enable
//! the feature, and the same command reports whether its process-local
//! worker is still available. A contained lifecycle panic keeps committed
//! Library reads available but requires an application restart before more
//! scans can be accepted. The host (`scan_console_host`) owns the one worker,
//! the process session and the poll-loop thread, all sharing the single native
//! `Database` owner behind the same `Mutex` as the rest of the command layer.
//!
//! Safety and privacy rules (never relaxed):
//!
//! - Errors carry fixed codes and fixed safe copy only. SQL, lease tokens,
//!   correlation tokens, and absolute paths never enter an error payload.
//!   `rootCanonicalPath` appears only inside the `root` management fields of
//!   `ScanStatus` and the Library page records, per the client contract.
//! - Library pages are root-scoped and snapshot-fenced exactly like the
//!   storage contract: a page request carries `(cursor, snapshotId)`; a
//!   replaced committed snapshot returns the typed `stale_cursor` error; a
//!   malformed or wrong-root token returns `invalid_cursor`.
//! - No file contents are read, hashed, hydrated, or parsed anywhere in this
//!   module. The worker only ever performs metadata traversal through the
//!   typed enumeration crate.

use super::command::CommandRuntime;
use super::errors::{AppError, DiagnosticCode, ErrorCode};
use fruitboard_storage::{
    BoardFilters, Database, FilePresence, LibraryCursor, LibrarySnapshot, LibraryView,
    PublishedLocation, SavedCompactFacts, ScanRoot, StorageError, normalize_tag_name,
    note_search_fingerprint, parse_board_query, valid_note_search,
};
#[cfg(feature = "scan-console")]
use fruitboard_storage::{
    LibraryQuery, MAX_LIBRARY_PAGE_SIZE, ScanJob, ScanJobState, ScanKind, ScanRootPublication,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
#[cfg(feature = "scan-console")]
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Maximum accepted size of an opaque cursor/snapshot token. Bounds decode
/// cost; the storage boundary enforces the real key/location bounds.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
const MAX_OPAQUE_TOKEN_BYTES: usize = 64 * 1024;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_REQUEST_BYTES: usize = 4096;
/// Library page requests can carry both bounded opaque tokens plus the view.
const MAX_LIBRARY_PAGE_REQUEST_BYTES: usize = MAX_OPAQUE_TOKEN_BYTES * 2 + 4096;

/// The worker poll loop sleeps this long between idle ticks; action events
/// wake it immediately through a channel, so there is no busy spin.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) const SCAN_CONSOLE_POLL_INTERVAL_MS: u64 = 1_000;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) enum ScanExecutionState {
    Idle,
    Queued,
    Running,
    Completed,
    Cancelled,
    Failed,
    Interrupted,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) enum ScanStartOutcome {
    Queued,
    AlreadyQueued,
    AlreadyRunning,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) enum CancelScanOutcome {
    Cancelled,
    CancellationRequested,
    AlreadyCancelled,
    AlreadyCompleted,
    AlreadyFailed,
    #[allow(
        dead_code,
        reason = "kept for exact parity with the client CancelScanOutcome union"
    )]
    NotFound,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanProgressCounters {
    files_observed: u64,
    directories_visited: u64,
    total_files: Option<u64>,
}

impl ScanProgressCounters {
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    pub(crate) fn with_files_observed(files_observed: u64) -> Self {
        Self {
            files_observed,
            directories_visited: 0,
            total_files: None,
        }
    }

    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    pub(crate) fn with_directories_visited(mut self, directories_visited: u64) -> Self {
        self.directories_visited = directories_visited;
        self
    }

    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    pub(crate) fn with_total_files(mut self, total_files: u64) -> Self {
        self.total_files = Some(total_files);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanStartResult {
    root_id: String,
    job_id: String,
    run_id: Option<String>,
    outcome: ScanStartOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CancelScanResult {
    root_id: String,
    job_id: String,
    run_id: Option<String>,
    outcome: CancelScanOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanStatus {
    root: ScanRoot,
    state: ScanExecutionState,
    job_id: Option<String>,
    run_id: Option<String>,
    cancellation_requested: bool,
    /// Native-authoritative retry action. A false value for terminal work
    /// means the renderer must start a new explicit scan instead of reviving
    /// this job or guessing at its retry budget.
    retry_available: bool,
    counters: ScanProgressCounters,
    last_successful_scan_at: Option<String>,
    last_outcome_at: Option<String>,
    /// Closed client code set only (`access_denied` | `unavailable` |
    /// `unsupported` | `resource_limit` | `conflict` | `not_found` |
    /// `cancelled` | `internal`). Fixed mapping; raw diagnostics never leak.
    error_code: Option<ErrorCode>,
    last_finished_attempt: Option<FinishedScanAttempt>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FinishedScanAttempt {
    job_id: String,
    run_id: String,
    state: ScanExecutionState,
    finished_at: String,
    error_code: Option<ErrorCode>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LibraryFilePresence {
    Present,
    Missing,
}

/// Bounded compact-facts projection carried by Library and Board reads.
/// Absent on older payloads; clients treat absence as unverified evidence,
/// never as zero.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CompactFactsResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    base_tempo_bpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    base_tempo_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    channel_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pattern_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    patterns_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mixer_insert_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    mixer_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    snapshot_outcome: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance_state: Option<String>,
}

pub(super) fn to_compact_facts_response(facts: &SavedCompactFacts) -> CompactFactsResponse {
    CompactFactsResponse {
        base_tempo_bpm: facts.base_tempo_bpm,
        base_tempo_status: facts.base_tempo_status.clone(),
        channel_count: facts.channel_count,
        pattern_count: facts.pattern_count,
        patterns_status: facts.patterns_status.clone(),
        mixer_insert_count: facts.mixer_insert_count,
        mixer_status: facts.mixer_status.clone(),
        snapshot_outcome: facts.snapshot_outcome.clone(),
        provenance_state: facts.provenance_state.clone(),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PublishedFileLocation {
    project_file_id: String,
    location_id: String,
    root_id: String,
    root_display_name: String,
    root_canonical_path: String,
    file_name: String,
    relative_path: String,
    /// Canonical unsigned decimal string (§2.1 of the integration contract);
    /// never a JSON number.
    byte_size: String,
    /// UTC RFC 3339 with nanosecond precision retained.
    modified_at: String,
    presence: LibraryFilePresence,
    #[serde(skip_serializing_if = "Option::is_none")]
    compact_facts: Option<CompactFactsResponse>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LibraryPageResponse {
    root_id: String,
    snapshot_id: String,
    records: Vec<PublishedFileLocation>,
    next_cursor: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ScanConsoleState {
    enabled: bool,
    runtime_available: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) struct ScanStatusChangedRoot {
    root_id: String,
    state: ScanExecutionState,
    counters: ScanProgressCounters,
}

/// Typed `scan-status-changed` event payload: root ids, states and counters
/// only — never paths, tokens, SQL, or diagnostic details.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) struct ScanStatusChangedEvent {
    roots: Vec<ScanStatusChangedRoot>,
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
impl ScanStatusChangedEvent {
    pub(crate) fn transition(
        root_id: String,
        state: ScanExecutionState,
        counters: ScanProgressCounters,
    ) -> Self {
        Self {
            roots: vec![ScanStatusChangedRoot {
                root_id,
                state,
                counters,
            }],
        }
    }
}

/// Emits the typed status event. Production uses the Tauri app handle; tests
/// record events in memory. Implementations must not block for long.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) trait ScanEventSink: Send + Sync {
    fn emit(&self, event: &ScanStatusChangedEvent);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ScanNowRequest {
    schema_version: u64,
    root_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CancelScanRequest {
    schema_version: u64,
    job_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RetryScanRequest {
    schema_version: u64,
    job_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListScanStatusesRequest {
    schema_version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetLibraryPageRequest {
    schema_version: u64,
    root_id: String,
    /// Requested page size. The native boundary clamps to 1..=200 per the
    /// client seam (`LibraryPageRequest.limit`); out-of-range values never
    /// reach storage.
    limit: u64,
    /// Opaque continuation token; null starts the current committed snapshot.
    cursor: Option<String>,
    /// Opaque committed-snapshot identity; null means "current". When both
    /// are present the storage contract requires them to agree.
    snapshot_id: Option<String>,
    #[serde(default)]
    view: LibraryView,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetScanConsoleStateRequest {
    schema_version: u64,
}

/// One console service for the process. It shares the single native database
/// owner (`Arc<Mutex<Database>>`) with the rest of the command layer; with
/// `scan-console` enabled it also owns the host (worker + session + poll-loop
/// thread) from `scan_console_host`. The host is installed during Tauri
/// `setup` (it needs the app handle for events), so command handlers observe
/// it as always present.
pub(crate) struct ScanConsoleService {
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    database: Arc<Mutex<Database>>,
    #[cfg(feature = "scan-console")]
    clock: Arc<dyn fruitboard_scan_execution::ScanClock + Send + Sync>,
    #[cfg(feature = "scan-console")]
    logs: Arc<dyn super::logging::LogSink>,
    #[cfg(feature = "scan-console")]
    host: Mutex<Option<Arc<super::scan_console_host::ScanConsoleHost>>>,
    #[cfg(feature = "scan-console")]
    initialization_started: AtomicBool,
    #[cfg(all(test, feature = "scan-console"))]
    retry_snapshot_hook: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    #[cfg(all(test, feature = "scan-console"))]
    cancellation_mirror_hook: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

#[cfg(not(feature = "scan-console"))]
impl ScanConsoleService {
    pub(crate) fn new(database: Arc<Mutex<Database>>) -> Self {
        Self { database }
    }

    fn scan_console_disabled() -> AppError {
        AppError::new(ErrorCode::Unavailable, DiagnosticCode::ScanConsoleDisabled)
    }

    pub(crate) fn scan_now(&self, _root_id: String) -> Result<ScanStartResult, AppError> {
        Err(Self::scan_console_disabled())
    }

    fn cancel_scan(&self, _job_id: String) -> Result<CancelScanResult, AppError> {
        Err(Self::scan_console_disabled())
    }

    fn retry_scan(&self, _job_id: String) -> Result<ScanStartResult, AppError> {
        Err(Self::scan_console_disabled())
    }

    fn list_scan_statuses(&self) -> Result<Vec<ScanStatus>, AppError> {
        Err(Self::scan_console_disabled())
    }

    fn get_library_page(
        &self,
        _root_id: String,
        _limit: u64,
        _cursor: Option<String>,
        _snapshot_id: Option<String>,
        _view: LibraryView,
    ) -> Result<LibraryPageResponse, AppError> {
        Err(Self::scan_console_disabled())
    }

    fn get_scan_console_state(&self) -> Result<ScanConsoleState, AppError> {
        Ok(ScanConsoleState {
            enabled: false,
            runtime_available: false,
        })
    }

    /// Configuration mutations have no watcher side effect when the feature
    /// is disabled. The command remains a recoverable unavailable surface.
    pub(crate) fn configuration_changed(&self) {}

    pub(crate) fn shutdown(&self) {}
}

#[cfg(feature = "scan-console")]
impl ScanConsoleService {
    pub(crate) fn new_enabled(
        database: Arc<Mutex<Database>>,
        logs: Arc<dyn super::logging::LogSink>,
    ) -> Self {
        Self {
            database,
            clock: Arc::new(fruitboard_scan_execution::SystemClock),
            logs,
            host: Mutex::new(None),
            initialization_started: AtomicBool::new(false),
            #[cfg(all(test, feature = "scan-console"))]
            retry_snapshot_hook: Mutex::new(None),
            #[cfg(all(test, feature = "scan-console"))]
            cancellation_mirror_hook: Mutex::new(None),
        }
    }

    /// Begin the process session, install the host, and spawn the poll-loop
    /// thread. Runs once during Tauri `setup`; storage failure aborts startup.
    pub(crate) fn initialize(
        &self,
        app: tauri::AppHandle,
    ) -> Result<(), fruitboard_storage::StorageError> {
        if self.initialization_started.swap(true, Ordering::AcqRel) {
            return Err(fruitboard_storage::StorageError::Conflict);
        }
        let mut database = self
            .database
            .lock()
            .map_err(|_| fruitboard_storage::StorageError::Io)?;
        let host = super::scan_console_host::build_host(
            &mut database,
            self.clock.clone(),
            Arc::new(super::scan_console_host::TauriEventSink::new(app)),
            self.logs.clone(),
        )?;
        drop(database);
        let host = Arc::new(host);
        host.spawn(self.database.clone())?;
        *self
            .host
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(host.clone());
        Ok(())
    }

    fn stopped_error() -> AppError {
        AppError::new(ErrorCode::Unavailable, DiagnosticCode::ScanConsoleStopped)
    }

    fn host(&self) -> Result<Arc<super::scan_console_host::ScanConsoleHost>, AppError> {
        self.host
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
            .ok_or_else(Self::stopped_error)
    }

    fn operational_host(&self) -> Result<Arc<super::scan_console_host::ScanConsoleHost>, AppError> {
        let host = self.host()?;
        if host.is_operational() {
            Ok(host)
        } else {
            Err(Self::stopped_error())
        }
    }

    /// Wake the independent watcher and scan lifecycle loops after a durable
    /// root mutation. Callers invoke this only after releasing the database
    /// mutex, so configuration acknowledgement never waits on host work.
    pub(crate) fn configuration_changed(&self) {
        if let Some(host) = self
            .host
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
        {
            host.wake();
        }
    }

    pub(crate) fn shutdown(&self) {
        let host = self
            .host
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .take();
        if let Some(host) = host {
            host.shutdown(&self.database);
        }
    }

    pub(crate) fn scan_now(&self, root_id: String) -> Result<ScanStartResult, AppError> {
        if !valid_opaque_id(&root_id) {
            return Err(invalid_request());
        }
        self.enqueue_scan(&root_id, ScanKind::Manual)
    }

    /// Queue `kind` for `root_id` and report the durable result. Shared by the
    /// explicit Scan now command and the Retry fresh-chain fallback so both
    /// converge identically (the enqueue dedups onto any active slot and wakes
    /// the host when new work is queued).
    fn enqueue_scan(&self, root_id: &str, kind: ScanKind) -> Result<ScanStartResult, AppError> {
        let host = self.operational_host()?;
        let mut intent_order = host.intent_order();
        if !host.is_operational() {
            return Err(Self::stopped_error());
        }
        self.enqueue_scan_with_order(&host, &mut intent_order, root_id, kind)
    }

    fn enqueue_scan_with_order(
        &self,
        host: &Arc<super::scan_console_host::ScanConsoleHost>,
        intent_order: &mut super::scan_console_host::IntentOrderGuard<'_>,
        root_id: &str,
        kind: ScanKind,
    ) -> Result<ScanStartResult, AppError> {
        if !host.is_operational() {
            return Err(Self::stopped_error());
        }
        let worker = host.clone_worker();
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        if !host.is_operational() {
            return Err(Self::stopped_error());
        }
        let result = worker
            .request_scan(&mut database, root_id, kind, self.clock.as_ref())
            .map_err(map_enqueue_storage_error)?;
        if kind == ScanKind::Manual && result.coalesced {
            intent_order.mark_explicit_success(&result.job_id);
        }
        // The enqueue transaction is authoritative about which retry chain
        // accepted this request. Looking up the newest-created job by root can
        // select a newer terminal history row while an older retry is queued
        // or running, turning a successful coalesce into a false conflict.
        let job = database
            .scan_job(&result.job_id)
            .map_err(map_enqueue_storage_error)?;
        let run_id = database
            .running_scan_run_for_job(&job.id)
            .map_err(map_scan_storage_error)?
            .map(|run| run.id);
        let (outcome, state) = if !result.coalesced && job.state == ScanJobState::Queued {
            (ScanStartOutcome::Queued, Some(ScanExecutionState::Queued))
        } else {
            match job.state {
                ScanJobState::Queued => (ScanStartOutcome::AlreadyQueued, None),
                ScanJobState::Running => (ScanStartOutcome::AlreadyRunning, None),
                // The enqueue committed but the durable state already moved
                // on (a worker finished the coalesced attempt); report the
                // closed conflict instead of guessing.
                _ => return Err(scan_job_conflict()),
            }
        };
        if let Some(state) = state {
            host.emit_transition(root_id, state);
            host.wake();
        }
        Ok(ScanStartResult {
            root_id: root_id.to_owned(),
            job_id: job.id,
            run_id,
            outcome,
        })
    }

    fn cancel_scan(&self, job_id: String) -> Result<CancelScanResult, AppError> {
        if !valid_opaque_id(&job_id) {
            return Err(invalid_request());
        }
        let host = self.host()?;
        // The in-memory cancellation mirror is accepted under the short
        // process-local intent mutex and never needs the database, so the
        // running traversal stops at its next cooperative check. The command's
        // durable write or the exact-run worker acknowledgement is the
        // acknowledged authority.
        host.request_cancellation(&job_id);
        #[cfg(all(test, feature = "scan-console"))]
        if let Some(hook) = self
            .cancellation_mirror_hook
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
        {
            // Test-only seam: the hook runs after the real host mirror/token
            // is accepted and before this command acquires the database.
            hook();
        }
        let intent_order = host.intent_order();
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let job = database.scan_job(&job_id).map_err(map_scan_storage_error)?;
        let state = if intent_order.cancellation_was_superseded_for(&job_id) {
            // A newer explicit Manual request was accepted while this cancel
            // command was waiting. Do not let the stale command reassert its
            // flag over that request; the worker's exact-run fence will finish
            // the old attempt through the normal follow-up transition.
            job.state
        } else {
            database
                .cancel_scan_job(&job_id, self.clock.as_ref().now_ms())
                .map_err(map_scan_storage_error)?
        };
        let run_id = database
            .latest_scan_run_for_job(&job_id)
            .map_err(map_scan_storage_error)?
            .map(|run| run.id);
        // The pre-cancel job state decides the outcome; the write result
        // reconciles the worker commit race (a running attempt that the
        // worker finished or cancelled first).
        let (outcome, emitted) = match (job.state, state) {
            (ScanJobState::Queued, ScanJobState::Cancelled) => (
                CancelScanOutcome::Cancelled,
                Some(ScanExecutionState::Cancelled),
            ),
            (ScanJobState::Running, ScanJobState::Running) => {
                (CancelScanOutcome::CancellationRequested, None)
            }
            (ScanJobState::Running, ScanJobState::Completed) => {
                (CancelScanOutcome::AlreadyCompleted, None)
            }
            (ScanJobState::Running, ScanJobState::Cancelled) => {
                (CancelScanOutcome::AlreadyCancelled, None)
            }
            (ScanJobState::Running, ScanJobState::Failed) => {
                (CancelScanOutcome::AlreadyFailed, None)
            }
            (ScanJobState::Running, ScanJobState::Interrupted) => {
                (CancelScanOutcome::AlreadyFailed, None)
            }
            (ScanJobState::Cancelled, _) => (CancelScanOutcome::AlreadyCancelled, None),
            (ScanJobState::Completed, _) => (CancelScanOutcome::AlreadyCompleted, None),
            (ScanJobState::Failed | ScanJobState::Interrupted, _) => {
                (CancelScanOutcome::AlreadyFailed, None)
            }
            _ => return Err(scan_job_conflict()),
        };
        if let Some(state) = emitted {
            if outcome == CancelScanOutcome::Cancelled && job.state == ScanJobState::Queued {
                host.clear_terminal_state(&job.scan_root_id);
            }
            host.emit_transition(&job.scan_root_id, state);
            host.wake();
        }
        Ok(CancelScanResult {
            root_id: job.scan_root_id,
            job_id,
            run_id,
            outcome,
        })
    }

    fn retry_scan(&self, job_id: String) -> Result<ScanStartResult, AppError> {
        if !valid_opaque_id(&job_id) {
            return Err(invalid_request());
        }
        let host = self.operational_host()?;
        let mut intent_order = host.intent_order();
        if !host.is_operational() {
            return Err(Self::stopped_error());
        }
        // The job row, its running attempt, and a failed-chain requeue are
        // one database snapshot. Holding one guard across those reads closes
        // the old gap where a worker could finish between the job read and
        // the run read, producing `already_running` with `runId: null`.
        let (job, running_run_id, failed_requeued) = {
            let mut database = self.database.lock().map_err(|_| storage_failed())?;
            if !host.is_operational() {
                return Err(Self::stopped_error());
            }
            let job = database.scan_job(&job_id).map_err(map_scan_storage_error)?;
            #[cfg(all(test, feature = "scan-console"))]
            if let Some(hook) = self
                .retry_snapshot_hook
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone()
            {
                // Test-only synchronization seam: the hook runs while the
                // database guard is held and is never compiled into a
                // production binary or renderer command.
                hook();
            }
            let running_run_id = if job.state == ScanJobState::Running {
                database
                    .running_scan_run_for_job(&job_id)
                    .map_err(map_scan_storage_error)?
                    .map(|run| run.id)
            } else {
                None
            };
            let failed_requeued = if job.state == ScanJobState::Failed {
                database
                    .retry_failed_scan_job(&job_id, self.clock.as_ref().now_ms())
                    .map_err(map_scan_storage_error)?
            } else {
                false
            };
            (job, running_run_id, failed_requeued)
        };
        match job.state {
            ScanJobState::Queued => Ok(ScanStartResult {
                root_id: job.scan_root_id,
                job_id,
                run_id: None,
                outcome: ScanStartOutcome::AlreadyQueued,
            }),
            ScanJobState::Running => Ok(ScanStartResult {
                root_id: job.scan_root_id,
                run_id: running_run_id,
                job_id,
                outcome: ScanStartOutcome::AlreadyRunning,
            }),
            ScanJobState::Failed => {
                if failed_requeued {
                    let root_id = job.scan_root_id;
                    host.emit_transition(&root_id, ScanExecutionState::Queued);
                    host.wake();
                    return Ok(ScanStartResult {
                        root_id,
                        job_id,
                        run_id: None,
                        outcome: ScanStartOutcome::Queued,
                    });
                }
                // The specific failed chain cannot be revived as-is: its
                // persisted budget is exhausted or a newer attempt already
                // owns the active slot. Start a fresh chain exactly like an
                // explicit scan so Retry converges instead of dead-ending on
                // the safe conflict; the failed row is retained, never reset.
                self.enqueue_scan_with_order(
                    &host,
                    &mut intent_order,
                    &job.scan_root_id,
                    ScanKind::Manual,
                )
            }
            // Cancelled and interrupted chains are never revived. An explicit
            // Retry supersedes them with fresh work instead of returning the
            // state-change conflict, because the user's action is a new scan
            // request, not a request to roll the durable ledger back.
            ScanJobState::Cancelled | ScanJobState::Interrupted => self.enqueue_scan_with_order(
                &host,
                &mut intent_order,
                &job.scan_root_id,
                ScanKind::Manual,
            ),
            // Completed work has nothing to retry; the renderer offers the
            // explicit `Scan now` action for it.
            ScanJobState::Completed => Err(scan_job_conflict()),
        }
    }

    fn list_scan_statuses(&self) -> Result<Vec<ScanStatus>, AppError> {
        let host = self.host()?;
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let roots = database.list_scan_roots().map_err(map_scan_storage_error)?;
        let mut statuses = Vec::with_capacity(roots.len());
        for root in roots {
            let selected = database
                .scan_root_status(&root.id)
                .map_err(map_scan_storage_error)?;
            let job = selected.as_ref().map(|status| &status.job);
            let run_id = selected
                .as_ref()
                .and_then(|status| status.run_id.as_deref());
            let last_finished_attempt = database
                .latest_finished_scan_run_for_root(&root.id)
                .map_err(map_scan_storage_error)?
                .map(|run| {
                    use fruitboard_storage::ScanRunState;
                    let state = match run.state {
                        ScanRunState::Completed => ScanExecutionState::Completed,
                        ScanRunState::Failed => ScanExecutionState::Failed,
                        ScanRunState::Cancelled => ScanExecutionState::Cancelled,
                        ScanRunState::Interrupted => ScanExecutionState::Interrupted,
                        ScanRunState::Running => unreachable!("terminal-only query"),
                    };
                    FinishedScanAttempt {
                        job_id: run.scan_job_id,
                        run_id: run.id,
                        state,
                        finished_at: unix_ms_to_rfc3339(
                            run.finished_at_ms.expect("validated finish"),
                        ),
                        error_code: map_job_error_code(run.error_code.as_deref()),
                    }
                });
            let mut status = build_scan_status(&database, &host, root, job, run_id);
            status.last_finished_attempt = last_finished_attempt;
            statuses.push(status);
        }
        Ok(statuses)
    }

    fn get_library_page(
        &self,
        root_id: String,
        limit: u64,
        cursor: Option<String>,
        snapshot_id: Option<String>,
        view: LibraryView,
    ) -> Result<LibraryPageResponse, AppError> {
        if !valid_opaque_id(&root_id) {
            return Err(invalid_request());
        }
        let page_size = usize::try_from(limit.clamp(1, MAX_LIBRARY_PAGE_SIZE as u64))
            .map_err(|_| invalid_request())?;
        let cursor = cursor
            .map(|token| decode_cursor_token(&token, &root_id, &view).map_err(map_cursor_reject))
            .transpose()?;
        let snapshot = snapshot_id
            .map(|token| decode_snapshot_token(&token).map_err(map_cursor_reject))
            .transpose()?;
        // The storage contract binds a cursor to its committed snapshot; the
        // client seam's request carries no snapshot field, so a plain cursor
        // implicitly echoes the snapshot it was minted against. Storage then
        // returns stale_cursor when that snapshot was replaced, or
        // invalid_cursor when an explicit snapshot disagrees.
        let snapshot = match (&cursor, &snapshot) {
            (Some(cursor), None) => Some(cursor.snapshot.clone()),
            _ => snapshot,
        };
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let root = database
            .list_scan_roots()
            .map_err(map_scan_storage_error)?
            .into_iter()
            .find(|root| root.id == root_id)
            .ok_or_else(unknown_root)?;
        let page = database
            .browse_library(
                &LibraryQuery {
                    scan_root_id: root_id.clone(),
                    page_size,
                    cursor,
                    snapshot,
                },
                &view,
            )
            .map_err(map_page_storage_error)?;
        let records = page
            .locations
            .iter()
            .map(|location| to_published_file_location(location, &root))
            .collect();
        // The storage page always carries a next cursor when rows exist; the
        // client seam treats `nextCursor: null` as the end of the list, so the
        // adapter only exposes one while more rows are pending.
        let next_cursor = if page.has_more {
            page.next_cursor
                .as_ref()
                .map(|cursor| encode_cursor_token(cursor, &view))
        } else {
            None
        };
        Ok(LibraryPageResponse {
            root_id,
            snapshot_id: encode_snapshot_token(&page.snapshot),
            records,
            next_cursor,
        })
    }

    fn get_scan_console_state(&self) -> Result<ScanConsoleState, AppError> {
        let runtime_available = self
            .host
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .is_some_and(|host| host.is_operational());
        Ok(ScanConsoleState {
            enabled: true,
            runtime_available,
        })
    }
}

#[cfg(feature = "scan-console")]
impl Drop for ScanConsoleService {
    fn drop(&mut self) {
        self.shutdown();
    }
}

#[cfg(feature = "scan-console")]
fn build_scan_status(
    database: &Database,
    host: &super::scan_console_host::ScanConsoleHost,
    root: ScanRoot,
    job: Option<&ScanJob>,
    run_id: Option<&str>,
) -> ScanStatus {
    let retry_available = job.is_some_and(|job| {
        job.state == ScanJobState::Failed && job.attempt < job.max_attempts && root.enabled
    });
    let state = match job {
        None => ScanExecutionState::Idle,
        Some(job) => match job.state {
            ScanJobState::Queued => ScanExecutionState::Queued,
            ScanJobState::Running => ScanExecutionState::Running,
            ScanJobState::Completed => ScanExecutionState::Completed,
            ScanJobState::Cancelled => ScanExecutionState::Cancelled,
            ScanJobState::Failed => ScanExecutionState::Failed,
            ScanJobState::Interrupted => ScanExecutionState::Interrupted,
        },
    };
    let counters = match state {
        ScanExecutionState::Queued | ScanExecutionState::Running => {
            host.active_counters_for(&root.id)
        }
        _ => host.terminal_counters_for(&root.id),
    };
    let last_successful_scan_at = database
        .scan_root_publication(&root.id)
        .ok()
        .and_then(|publication: ScanRootPublication| publication.last_successful_at_ms)
        .map(unix_ms_to_rfc3339);
    // An active job's updated_at is its queue/lease timestamp, not an outcome.
    let last_outcome_at = match state {
        ScanExecutionState::Queued | ScanExecutionState::Running | ScanExecutionState::Idle => None,
        _ => job.map(|job| unix_ms_to_rfc3339(job.updated_at_ms)),
    };
    let error_code = match state {
        // A queued/running attempt has not produced an outcome yet.
        ScanExecutionState::Queued | ScanExecutionState::Running | ScanExecutionState::Idle => None,
        _ => host
            .last_error_for(&root.id)
            .or_else(|| map_job_error_code(job.and_then(|job| job.last_error_code.as_deref()))),
    };
    ScanStatus {
        root,
        state,
        job_id: job.map(|job| job.id.clone()),
        run_id: run_id.map(str::to_owned),
        cancellation_requested: job.is_some_and(|job| job.cancellation_requested),
        retry_available,
        counters,
        last_successful_scan_at,
        last_outcome_at,
        error_code,
        last_finished_attempt: None,
    }
}

/// Fixed-code mapping for the durable job diagnostics. Unknown codes become
/// the safe internal code; the raw string never crosses the boundary.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn map_job_error_code(code: Option<&str>) -> Option<ErrorCode> {
    match code {
        None => None,
        Some("cancelled" | "cancellation_requested") => Some(ErrorCode::Cancelled),
        Some("worker_failed") => Some(ErrorCode::Internal),
        Some("access_denied") => Some(ErrorCode::AccessDenied),
        Some("resource_limit") => Some(ErrorCode::ResourceLimit),
        Some("unsupported") => Some(ErrorCode::Unsupported),
        Some("unavailable") => Some(ErrorCode::Unavailable),
        Some("worker_interrupted" | "follow_up_requested" | "root_invalidated" | "restart") => {
            Some(ErrorCode::Conflict)
        }
        Some("retry_exhausted") => Some(ErrorCode::ResourceLimit),
        Some(_) => Some(ErrorCode::Internal),
    }
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(super) fn to_published_file_location(
    location: &PublishedLocation,
    root: &ScanRoot,
) -> PublishedFileLocation {
    PublishedFileLocation {
        project_file_id: location.project_file_id.clone(),
        location_id: location.id.clone(),
        root_id: root.id.clone(),
        root_display_name: root.display_name.clone(),
        root_canonical_path: root.canonical_path.clone(),
        file_name: file_name_of(&location.relative_path),
        relative_path: location.relative_path.clone(),
        byte_size: location.byte_size.to_string(),
        modified_at: unix_ns_to_rfc3339(location.modified_at_ns),
        presence: match location.presence {
            FilePresence::Present => LibraryFilePresence::Present,
            FilePresence::Missing => LibraryFilePresence::Missing,
        },
        compact_facts: location.compact.as_ref().map(to_compact_facts_response),
    }
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn file_name_of(relative_path: &str) -> String {
    relative_path
        .rsplit(['\\', '/'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(relative_path)
        .to_owned()
}

/// Opaque cursor token encoding. The client round-trips these strings
/// verbatim; the encoding is internal and versioned. `i64` values are
/// canonical decimal strings so no value could exceed JavaScript's
/// exact-integer range if a future consumer ever parsed one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
struct SnapshotToken {
    #[serde(rename = "v")]
    version: u64,
    last_successful_run_id: Option<String>,
    last_successful_generation: Option<String>,
    last_successful_at_ms: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
struct CursorToken {
    #[serde(default)]
    archive_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note_search_revision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    note_search_fingerprint: Option<[u8; 32]>,
    #[serde(rename = "v")]
    version: u64,
    root_id: String,
    snapshot: SnapshotToken,
    locator_key: String,
    location_id: String,
    #[serde(default)]
    view: LibraryView,
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
const OPAQUE_TOKEN_VERSION: u64 = 1;

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn encode_snapshot_token(snapshot: &LibrarySnapshot) -> String {
    serde_json::to_string(&SnapshotToken {
        version: OPAQUE_TOKEN_VERSION,
        last_successful_run_id: snapshot.last_successful_run_id.clone(),
        last_successful_generation: snapshot
            .last_successful_generation
            .map(|value| value.to_string()),
        last_successful_at_ms: snapshot
            .last_successful_at_ms
            .map(|value| value.to_string()),
    })
    .expect("the opaque snapshot token always serializes")
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn encode_cursor_token(cursor: &LibraryCursor, view: &LibraryView) -> String {
    serde_json::to_string(&CursorToken {
        archive_revision: Some(cursor.archive_revision.to_string()),
        note_search_revision: cursor
            .note_search_revision
            .map(|revision| revision.to_string()),
        note_search_fingerprint: cursor.note_search_fingerprint,
        version: OPAQUE_TOKEN_VERSION,
        root_id: cursor.scan_root_id.clone(),
        snapshot: SnapshotToken {
            version: OPAQUE_TOKEN_VERSION,
            last_successful_run_id: cursor.snapshot.last_successful_run_id.clone(),
            last_successful_generation: cursor
                .snapshot
                .last_successful_generation
                .map(|value| value.to_string()),
            last_successful_at_ms: cursor
                .snapshot
                .last_successful_at_ms
                .map(|value| value.to_string()),
        },
        locator_key: cursor.locator_key.clone(),
        location_id: cursor.location_id.clone(),
        view: cursor_view(view),
    })
    .expect("the opaque cursor token always serializes")
}

// The cursor binds note search by fingerprint so its view carries only the
// existing filter data.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn cursor_view(view: &LibraryView) -> LibraryView {
    let mut view = view.clone();
    if let Some(filters) = &mut view.filters {
        filters.note_search.clear();
    }
    view
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn decode_snapshot_token(token: &str) -> Result<LibrarySnapshot, ()> {
    if token.len() > MAX_OPAQUE_TOKEN_BYTES {
        return Err(());
    }
    let token: SnapshotToken = serde_json::from_str(token).map_err(|_| ())?;
    if token.version != OPAQUE_TOKEN_VERSION {
        return Err(());
    }
    if token
        .last_successful_run_id
        .as_deref()
        .is_some_and(|id| id.is_empty())
    {
        return Err(());
    }
    let generation = token
        .last_successful_generation
        .as_deref()
        .map(parse_canonical_i64)
        .transpose()?;
    let at_ms = token
        .last_successful_at_ms
        .as_deref()
        .map(parse_canonical_i64)
        .transpose()?;
    // The committed snapshot is all-or-none: a token must not mix present and
    // absent fields, mirroring storage's own valid_snapshot rule.
    let fields = [
        token.last_successful_run_id.as_deref().map(|_| ()),
        generation.map(|_| ()),
        at_ms.map(|_| ()),
    ];
    if !(fields.iter().all(Option::is_some) || fields.iter().all(Option::is_none)) {
        return Err(());
    }
    Ok(LibrarySnapshot {
        last_successful_run_id: token.last_successful_run_id,
        last_successful_generation: generation,
        last_successful_at_ms: at_ms,
    })
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn decode_cursor_token(
    token: &str,
    root_id: &str,
    view: &LibraryView,
) -> Result<LibraryCursor, ()> {
    if token.len() > MAX_OPAQUE_TOKEN_BYTES {
        return Err(());
    }
    let token: CursorToken = serde_json::from_str(token).map_err(|_| ())?;
    if token.version != OPAQUE_TOKEN_VERSION
        || token.view != cursor_view(view)
        || token.note_search_fingerprint
            != view
                .filters
                .as_ref()
                .and_then(|filters| note_search_fingerprint(&filters.note_search))
        || token.note_search_revision.is_some() != token.note_search_fingerprint.is_some()
        || token.root_id != root_id
        || token.locator_key.is_empty()
        || token.location_id.is_empty()
    {
        return Err(());
    }
    Ok(LibraryCursor {
        // Previously issued cursors have no revision and expire on upgrade.
        archive_revision: token
            .archive_revision
            .as_deref()
            .map(parse_canonical_i64)
            .transpose()?
            .unwrap_or(-1),
        archive_scope: token.view.archive_scope,
        note_search_revision: token
            .note_search_revision
            .as_deref()
            .map(parse_canonical_i64)
            .transpose()?,
        note_search_fingerprint: token.note_search_fingerprint,
        scan_root_id: token.root_id,
        snapshot: decode_snapshot_token(&serde_json::to_string(&token.snapshot).map_err(|_| ())?)?,
        locator_key: token.locator_key,
        location_id: token.location_id,
    })
}

/// Canonical unsigned decimal `i64` (generations and millisecond stamps are
/// never negative). Rejects signs, leading zeroes, empty and non-digit text.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn parse_canonical_i64(value: &str) -> Result<i64, ()> {
    if value.is_empty()
        || (value.len() > 1 && value.starts_with('0'))
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(());
    }
    value.parse::<i64>().map_err(|_| ())
}

const MAX_LIBRARY_FILTER_QUERY_CHARS: usize = 512;
const MAX_LIBRARY_FILTER_TERMS: usize = 32;
const MAX_LIBRARY_FILTER_VALUES: usize = 64;
const MAX_LIBRARY_FILTER_SEARCH_CHARS: usize = 160;
const MAX_LIBRARY_TAG_UTF16: usize = 40;

fn unsafe_filter_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

fn valid_filter_text(value: &str, max_chars: usize) -> bool {
    value.chars().count() <= max_chars && !value.chars().any(unsafe_filter_character)
}

fn valid_filter_mode(mode: &str) -> bool {
    matches!(mode, "" | "and" | "or")
}

fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

fn valid_library_tag(tag: &str) -> bool {
    if utf16_len(tag) > MAX_LIBRARY_TAG_UTF16 || tag.chars().any(unsafe_filter_character) {
        return false;
    }
    let Some(normalized) = normalize_tag_name(tag) else {
        return false;
    };
    utf16_len(tag.trim()) <= MAX_LIBRARY_TAG_UTF16
        && utf16_len(&normalized) <= MAX_LIBRARY_TAG_UTF16
}

fn validate_library_filters(filters: &BoardFilters) -> Result<(), AppError> {
    if !valid_filter_text(&filters.search, MAX_LIBRARY_FILTER_SEARCH_CHARS)
        || !valid_note_search(&filters.note_search)
        || filters.note_search.chars().any(unsafe_filter_character)
    {
        return Err(invalid_request());
    }
    if !valid_filter_text(&filters.query, MAX_LIBRARY_FILTER_QUERY_CHARS) {
        return Err(invalid_request());
    }
    let Some(terms) = parse_board_query(&filters.query) else {
        return Err(invalid_request());
    };
    if terms.len() > MAX_LIBRARY_FILTER_TERMS {
        return Err(invalid_request());
    }
    if filters
        .presence
        .as_deref()
        .is_some_and(|value| !matches!(value, "present" | "missing"))
        || filters
            .stage_id
            .as_deref()
            .is_some_and(|id| !valid_opaque_id(id))
        || filters
            .rating
            .is_some_and(|value| !(1..=5).contains(&value))
        || filters
            .priority
            .as_deref()
            .is_some_and(|value| !matches!(value, "none" | "low" | "medium" | "high"))
        || filters
            .disposition
            .as_deref()
            .is_some_and(|value| !matches!(value, "normal" | "abandoned" | "deprecated"))
    {
        return Err(invalid_request());
    }
    if !valid_filter_mode(&filters.tag_mode)
        || !valid_filter_mode(&filters.album_mode)
        || !valid_filter_mode(&filters.genre_mode)
    {
        return Err(invalid_request());
    }
    if filters.tags.len() > MAX_LIBRARY_FILTER_VALUES
        || filters.tags.iter().any(|tag| !valid_library_tag(tag))
    {
        return Err(invalid_request());
    }
    if filters.albums.len() > MAX_LIBRARY_FILTER_VALUES
        || filters
            .albums
            .iter()
            .any(|release_id| !valid_opaque_id(release_id))
    {
        return Err(invalid_request());
    }
    if filters.genres.len() > MAX_LIBRARY_FILTER_VALUES
        || filters.genres.iter().any(|genre| {
            !valid_filter_text(genre, MAX_LIBRARY_FILTER_SEARCH_CHARS) || genre.trim().is_empty()
        })
    {
        return Err(invalid_request());
    }
    Ok(())
}

/// Canonical `YYYY-MM-DD` shape accepted by the storage Library date filters.
fn valid_library_date(value: &str) -> bool {
    value.len() == 10
        && value.bytes().enumerate().all(|(index, byte)| {
            if matches!(index, 4 | 7) {
                byte == b'-'
            } else {
                byte.is_ascii_digit()
            }
        })
}

/// UTC RFC 3339 from Unix seconds plus a nanosecond fraction, retaining up to
/// nine fractional digits with trailing zeroes trimmed (matching the client's
/// `modifiedAt` parser).
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn rfc3339_from_seconds(seconds: i64, nanos: u32) -> String {
    let days = seconds.div_euclid(86_400);
    let time_of_day = seconds.rem_euclid(86_400);
    let (hour, minute, second) = (
        time_of_day / 3_600,
        (time_of_day % 3_600) / 60,
        time_of_day % 60,
    );
    let (year, month, day) = civil_from_days(days);
    let fraction = if nanos == 0 {
        String::new()
    } else {
        let mut digits = format!("{nanos:09}");
        while digits.ends_with('0') {
            digits.pop();
        }
        format!(".{digits}")
    };
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{fraction}Z")
}

/// UTC RFC 3339 from Unix nanoseconds.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) fn unix_ns_to_rfc3339(nanoseconds: i64) -> String {
    rfc3339_from_seconds(
        nanoseconds.div_euclid(1_000_000_000),
        nanoseconds.rem_euclid(1_000_000_000) as u32,
    )
}

/// UTC RFC 3339 from Unix milliseconds without narrowing through i64
/// nanoseconds (which would saturate at 2262).
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
pub(crate) fn unix_ms_to_rfc3339(milliseconds: i64) -> String {
    rfc3339_from_seconds(
        milliseconds.div_euclid(1_000),
        (milliseconds.rem_euclid(1_000) as u32) * 1_000_000,
    )
}

/// Days to civil date (Howard Hinnant's algorithm); deterministic for the
/// full i64 day range.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (year, month as u32, day as u32)
}

fn invalid_request() -> AppError {
    AppError::invalid_request(DiagnosticCode::RequestSchemaValidationFailed)
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn storage_failed() -> AppError {
    AppError::new(ErrorCode::Internal, DiagnosticCode::StorageFailed)
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn unknown_root() -> AppError {
    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn unknown_scan_job() -> AppError {
    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanJob)
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn scan_job_conflict() -> AppError {
    AppError::new(ErrorCode::Conflict, DiagnosticCode::ScanJobConflict)
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn map_cursor_reject(_: ()) -> AppError {
    AppError::new(
        ErrorCode::InvalidCursor,
        DiagnosticCode::InvalidLibraryCursor,
    )
}

/// Storage errors from scan-control operations. Fixed codes only; raw storage
/// diagnostics never cross the boundary.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn map_scan_storage_error(error: StorageError) -> AppError {
    match error {
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::NotFound => unknown_scan_job(),
        StorageError::Conflict => scan_job_conflict(),
        _ => storage_failed(),
    }
}

/// Storage errors from enqueueing a scan: `NotFound` means the root is
/// unknown, never a job.
#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn map_enqueue_storage_error(error: StorageError) -> AppError {
    match error {
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::NotFound => unknown_root(),
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::ScanRootConflict)
        }
        _ => storage_failed(),
    }
}

#[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
fn map_page_storage_error(error: StorageError) -> AppError {
    match error {
        StorageError::InvalidCursor => AppError::new(
            ErrorCode::InvalidCursor,
            DiagnosticCode::InvalidLibraryCursor,
        ),
        StorageError::StaleCursor => {
            AppError::new(ErrorCode::StaleCursor, DiagnosticCode::StaleLibraryCursor)
        }
        StorageError::NotFound => unknown_root(),
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::Conflict => scan_job_conflict(),
        StorageError::InvalidSchema => invalid_request(),
        _ => storage_failed(),
    }
}

fn decode_request<Request: DeserializeOwned>(request: Option<Value>) -> Result<Request, AppError> {
    request
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(invalid_request)
}

/// Opaque identifiers are bounded ASCII tokens; paths, controls, separators,
/// and oversized values fail closed before any host or storage work.
fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

/// Bound the decoded request value before serde allocation.
fn bounded_json(value: Option<Value>, max_bytes: usize) -> Result<Value, AppError> {
    let Some(value) = value else {
        return Err(invalid_request());
    };
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid_request())?;
    if bytes.len() > max_bytes {
        return Err(invalid_request());
    }
    Ok(value)
}

pub(crate) fn handle_scan_now(
    commands: &CommandRuntime,
    scan: &ScanConsoleService,
    request: Option<Value>,
) -> super::CommandEnvelope<ScanStartResult> {
    commands.execute("scan_now", move || {
        let request: ScanNowRequest =
            decode_request(Some(bounded_json(request, MAX_REQUEST_BYTES)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION
            || !valid_opaque_id(&request.root_id)
        {
            return Err(invalid_request());
        }
        scan.scan_now(request.root_id)
    })
}

pub(crate) fn handle_cancel_scan(
    commands: &CommandRuntime,
    scan: &ScanConsoleService,
    request: Option<Value>,
) -> super::CommandEnvelope<CancelScanResult> {
    commands.execute("cancel_scan", move || {
        let request: CancelScanRequest =
            decode_request(Some(bounded_json(request, MAX_REQUEST_BYTES)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION
            || !valid_opaque_id(&request.job_id)
        {
            return Err(invalid_request());
        }
        scan.cancel_scan(request.job_id)
    })
}

pub(crate) fn handle_retry_scan(
    commands: &CommandRuntime,
    scan: &ScanConsoleService,
    request: Option<Value>,
) -> super::CommandEnvelope<ScanStartResult> {
    commands.execute("retry_scan", move || {
        let request: RetryScanRequest =
            decode_request(Some(bounded_json(request, MAX_REQUEST_BYTES)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION
            || !valid_opaque_id(&request.job_id)
        {
            return Err(invalid_request());
        }
        scan.retry_scan(request.job_id)
    })
}

pub(crate) fn handle_list_scan_statuses(
    commands: &CommandRuntime,
    scan: &ScanConsoleService,
    request: Option<Value>,
) -> super::CommandEnvelope<Vec<ScanStatus>> {
    commands.execute("list_scan_statuses", move || {
        let request: ListScanStatusesRequest =
            decode_request(Some(bounded_json(request, MAX_REQUEST_BYTES)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan.list_scan_statuses()
    })
}

pub(crate) fn handle_get_library_page(
    commands: &CommandRuntime,
    scan: &ScanConsoleService,
    request: Option<Value>,
) -> super::CommandEnvelope<LibraryPageResponse> {
    commands.execute("get_library_page", move || {
        let request: GetLibraryPageRequest =
            decode_request(Some(bounded_json(request, MAX_LIBRARY_PAGE_REQUEST_BYTES)?))?;
        let malformed_view = !valid_opaque_id(&request.root_id)
            || !valid_filter_text(&request.view.search, MAX_LIBRARY_FILTER_SEARCH_CHARS)
            || request
                .view
                .created_from
                .as_deref()
                .is_some_and(|date| !valid_library_date(date))
            || request
                .view
                .created_to
                .as_deref()
                .is_some_and(|date| !valid_library_date(date))
            || request
                .view
                .filters
                .as_ref()
                .is_some_and(|filters| validate_library_filters(filters).is_err());
        if request.schema_version != super::COMMAND_SCHEMA_VERSION || malformed_view {
            return Err(invalid_request());
        }
        scan.get_library_page(
            request.root_id,
            request.limit,
            request.cursor,
            request.snapshot_id,
            request.view,
        )
    })
}

pub(crate) fn handle_get_scan_console_state(
    commands: &CommandRuntime,
    scan: &ScanConsoleService,
    request: Option<Value>,
) -> super::CommandEnvelope<ScanConsoleState> {
    commands.execute("get_scan_console_state", move || {
        let request: GetScanConsoleStateRequest =
            decode_request(Some(bounded_json(request, MAX_REQUEST_BYTES)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan.get_scan_console_state()
    })
}

#[cfg(all(test, feature = "scan-console"))]
mod tests;
