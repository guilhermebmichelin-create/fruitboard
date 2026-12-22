//! Feature-gated scan-console host: the one `ScanWorker`, the started process
//! session, and the poll-loop thread that drive the REAL Windows filesystem
//! port.
//!
//! The host is only compiled with the `scan-console` cargo feature. It shares
//! the single native `Database` owner behind the same `Arc<Mutex<Database>>`
//! as the command layer; filesystem traversal runs with no database lock
//! held and the mutex is acquired only for short per-batch staging
//! transactions (`<=512` records) and for the final atomic publication, so
//! `list_scan_statuses` and `get_library_page` stay responsive mid-scan.
//! The typed command shapes and the durability semantics are the contract;
//! the single-connection design is documented in
//! `docs/review/phase-2-ipc/README.md`.
//!
//! ## Cancellation composition
//!
//! The enumerator polls a [`Cancellation`] between entries and batches; the
//! trait contract forbids blocking. The single SQLite connection cannot be
//! re-entered while the worker holds it, so the host uses a scoped in-memory
//! mirror: the `cancel_scan` command accepts the exact running job; its mirror
//! update may briefly wait for the short intent mutex; it never
//! waits for the database or filesystem traversal, so the scan stops
//! cooperatively. It then commits the durable cancellation flag through
//! storage. Either that command write or the
//! exact-run worker acknowledgement is an acknowledged authority. Between
//! batches the scan-execution staging adapter
//! independently re-reads the durable cancellation flags from storage, so the
//! run can never publish after a durable cancel even if the mirror were lost.
//! The mirror is keyed by job ID and replaced on every claim, so a stale flag
//! can never abort a later run of another chain.
//!
//! ## Deterministic tests
//!
//! The loop is split into `claim_due` and `execute_pending` so tests can stop
//! between the two steps (e.g. cancel a leased running job) without any
//! wall-clock sleeps; `tick` is the production composition.

use super::errors::{DiagnosticCode, ErrorCode};
use super::identifiers::{IdGenerator, IdKind, SystemIdGenerator};
use super::logging::{LogEventKind, LogLevel, LogSink, OperationalLogEvent, SafeDiagnostic};
use super::scan_console::{
    SCAN_CONSOLE_POLL_INTERVAL_MS, ScanEventSink, ScanExecutionState, ScanProgressCounters,
    ScanStatusChangedEvent,
};
use fruitboard_filesystem_enumeration::{
    Cancellation, FilesystemPort, Outcome, WindowsFilesystemPort,
};
use fruitboard_scan_execution::{
    ActiveScan, FinalizationBoundary, ScanClock, ScanExecution, ScanExecutionStatus, ScanProgress,
    ScanWorker,
};
use fruitboard_storage::{
    Database, ScanJobState, ScanRootMode, ScanRunFinalization, ScanRunOutcome, StorageError,
};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

#[cfg(windows)]
use super::watcher_supervisor::{SupervisorSignal, run_native_supervisor};

/// RAII registration of one run's live progress counts. Dropping it
/// (including during panic unwinding) unregisters them so stale counts can
/// never overlay the recorded terminal counters.
struct LiveProgressRegistration<'a> {
    host: &'a ScanConsoleHost,
    root_id: String,
}

impl Drop for LiveProgressRegistration<'_> {
    fn drop(&mut self) {
        self.host.clear_live_progress(&self.root_id);
    }
}

#[derive(Clone)]
struct ActiveCancellation {
    job_id: String,
    run_id: String,
    session_id: String,
    lease_token: String,
    flag: Arc<AtomicBool>,
}

struct PendingCancellation {
    job_id: String,
    run_id: String,
    superseded_by_explicit_request: bool,
}

struct IntentOrderState {
    pending_cancellation: Option<PendingCancellation>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CancellationDecision {
    None,
    Current,
    Superseded,
}

/// A short-lived process-local ordering fence. It is deliberately not a
/// durable generation: the exact run/session/lease on `PendingCancellation`
/// fences stale callbacks, while durable cancellation remains the restart
/// authority. The guard is held only across control acceptance and the short
/// storage transition, never across filesystem traversal.
pub(crate) struct IntentOrderGuard<'a> {
    state: std::sync::MutexGuard<'a, IntentOrderState>,
}

impl IntentOrderGuard<'_> {
    pub(crate) fn mark_explicit_success(&mut self, job_id: &str) {
        if let Some(pending) = self.state.pending_cancellation.as_mut()
            && pending.job_id == job_id
        {
            pending.superseded_by_explicit_request = true;
        }
    }

    pub(crate) fn cancellation_was_superseded_for(&self, job_id: &str) -> bool {
        self.state
            .pending_cancellation
            .as_ref()
            .is_some_and(|pending| {
                pending.job_id == job_id && pending.superseded_by_explicit_request
            })
    }

    pub(crate) fn cancellation_decision_for(
        &self,
        job_id: &str,
        run_id: &str,
    ) -> CancellationDecision {
        match self.state.pending_cancellation.as_ref() {
            Some(pending) if pending.job_id == job_id && pending.run_id == run_id => {
                if pending.superseded_by_explicit_request {
                    CancellationDecision::Superseded
                } else {
                    CancellationDecision::Current
                }
            }
            _ => CancellationDecision::None,
        }
    }
}

/// The claimed-but-not-yet-executed scan of the current poll tick. Tests can
/// drive `claim_due` and `execute_pending` separately so the cancel command
/// can run while the job is durably `running`.
struct PendingScan {
    scan: ActiveScan,
    flag: Arc<AtomicBool>,
    job_id: String,
    root_id: String,
}

/// Cooperative cancellation mirror described in the module docs. The mirror
/// itself is an atomic flag; the host accepts its exact intent under the short
/// ordering mutex before the durable commit.
struct CancellationMirror {
    flag: Arc<AtomicBool>,
    stopping: Arc<AtomicBool>,
}

impl Cancellation for CancellationMirror {
    fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::Relaxed) || self.stopping.load(Ordering::Acquire)
    }
}

/// Tauri event sink: emits the typed `scan-status-changed` event to the
/// renderer. Renderer subscription wiring is a later slice; this only
/// publishes the payload.
pub(crate) struct TauriEventSink {
    app: tauri::AppHandle,
}

impl TauriEventSink {
    pub(crate) fn new(app: tauri::AppHandle) -> Self {
        Self { app }
    }
}

impl ScanEventSink for TauriEventSink {
    fn emit(&self, event: &ScanStatusChangedEvent) {
        use tauri::Emitter;
        let _ = self.app.emit("scan-status-changed", event);
    }
}

/// The host state shared by the command layer and the poll-loop thread.
pub(crate) struct ScanConsoleHost {
    worker: Mutex<ScanWorker>,
    session_id: String,
    clock: Arc<dyn ScanClock + Send + Sync>,
    sink: Arc<dyn ScanEventSink>,
    logs: Arc<dyn LogSink>,
    cancellation: Mutex<Option<ActiveCancellation>>,
    intent_order: Mutex<IntentOrderState>,
    pending: Mutex<Option<PendingScan>>,
    last_counters: Mutex<HashMap<String, ScanProgressCounters>>,
    live_progress: Mutex<HashMap<String, ScanProgress>>,
    last_error: Mutex<HashMap<String, ErrorCode>>,
    worker_signal: Mutex<Option<mpsc::SyncSender<HostSignal>>>,
    #[cfg(windows)]
    watcher_signal: Mutex<Option<mpsc::SyncSender<SupervisorSignal>>>,
    worker_join: Mutex<Option<std::thread::JoinHandle<()>>>,
    #[cfg(windows)]
    watcher_join: Mutex<Option<std::thread::JoinHandle<()>>>,
    lifecycle: Mutex<()>,
    shutdown_requested: Arc<AtomicBool>,
    stopping: Arc<AtomicBool>,
    /// Test-only park armed before `spawn`: the first native poll tick waits
    /// at it before `claim_due`, so the shutdown-race regression test can
    /// deterministically interleave `shutdown` against a poll loop that is
    /// about to take the `lifecycle` lock.
    #[cfg(test)]
    poll_gate: Mutex<Option<mpsc::Receiver<()>>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum HostSignal {
    Wake,
    Shutdown,
}

impl ScanConsoleHost {
    pub(crate) fn new(
        worker: ScanWorker,
        session_id: String,
        clock: Arc<dyn ScanClock + Send + Sync>,
        sink: Arc<dyn ScanEventSink>,
        logs: Arc<dyn LogSink>,
    ) -> Self {
        Self {
            worker: Mutex::new(worker),
            session_id,
            clock,
            sink,
            logs,
            cancellation: Mutex::new(None),
            intent_order: Mutex::new(IntentOrderState {
                pending_cancellation: None,
            }),
            pending: Mutex::new(None),
            last_counters: Mutex::new(HashMap::new()),
            live_progress: Mutex::new(HashMap::new()),
            last_error: Mutex::new(HashMap::new()),
            worker_signal: Mutex::new(None),
            #[cfg(windows)]
            watcher_signal: Mutex::new(None),
            worker_join: Mutex::new(None),
            #[cfg(windows)]
            watcher_join: Mutex::new(None),
            lifecycle: Mutex::new(()),
            shutdown_requested: Arc::new(AtomicBool::new(false)),
            stopping: Arc::new(AtomicBool::new(false)),
            #[cfg(test)]
            poll_gate: Mutex::new(None),
        }
    }

    /// Run one lifecycle thread body with panic containment. A panic is
    /// logged as a fixed diagnostic code (no free text or paths), and the
    /// host stops claiming work instead of silently losing its loop.
    pub(crate) fn run_guarded_thread(
        &self,
        operation: &'static str,
        diagnostic: DiagnosticCode,
        body: impl FnOnce(),
    ) {
        if catch_unwind(AssertUnwindSafe(body)).is_err() {
            self.stopping.store(true, Ordering::Release);
            self.shutdown_requested.store(true, Ordering::Release);
            self.log_thread_panic(operation, diagnostic);
        }
    }

    /// Reports whether this process-local worker may accept new work. A
    /// contained panic leaves the host installed for safe durable reads, but
    /// its stop flags remain set until the application is restarted.
    pub(crate) fn is_operational(&self) -> bool {
        !self.stopping.load(Ordering::Acquire) && !self.shutdown_requested.load(Ordering::Acquire)
    }

    fn log_thread_panic(&self, operation: &'static str, diagnostic: DiagnosticCode) {
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _ = self.logs.write(&OperationalLogEvent {
                timestamp_millis: self.clock.now_ms().max(0) as u64,
                level: LogLevel::Error,
                kind: LogEventKind::ThreadPanicked,
                operation,
                correlation_id: SystemIdGenerator.next_id(IdKind::Correlation),
                job_id: None,
                error_code: None,
                diagnostic: Some(SafeDiagnostic::new(diagnostic.as_str())),
            });
        }));
    }

    #[cfg(test)]
    pub(crate) fn arm_poll_gate(&self) -> mpsc::Sender<()> {
        let (sender, receiver) = mpsc::channel();
        *self
            .poll_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(receiver);
        sender
    }

    #[cfg(test)]
    fn wait_poll_gate(&self) {
        if let Some(receiver) = self
            .poll_gate
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = receiver.recv();
        }
    }

    pub(crate) fn clone_worker(&self) -> ScanWorker {
        self.worker
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub(crate) fn intent_order(&self) -> IntentOrderGuard<'_> {
        IntentOrderGuard {
            state: self
                .intent_order
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        }
    }

    /// Accept a cancellation intent for the exact currently claimed run and
    /// flip its in-memory mirror. This may briefly wait for the short
    /// process-local ordering mutex, but never waits for filesystem traversal;
    /// the intent remains process-local until either the command writes the
    /// durable flag or the worker uses the fenced acknowledgement while
    /// terminalizing the same lease.
    pub(crate) fn request_cancellation(&self, job_id: &str) {
        let mut intent_order = self.intent_order();
        if let Some(active) = self
            .cancellation
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .filter(|active| active.job_id == job_id)
        {
            active.flag.store(true, Ordering::Relaxed);
            intent_order.state.pending_cancellation = Some(PendingCancellation {
                job_id: active.job_id.clone(),
                run_id: active.run_id.clone(),
                superseded_by_explicit_request: false,
            });
        }
    }

    fn register_cancellation(&self, scan: &ActiveScan) -> Arc<AtomicBool> {
        let flag = Arc::new(AtomicBool::new(false));
        *self
            .cancellation
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(ActiveCancellation {
            job_id: scan.leased.run.scan_job_id.clone(),
            run_id: scan.leased.run.id.clone(),
            session_id: scan.leased.run.session_id.clone(),
            lease_token: scan.leased.run.lease_token.clone(),
            flag: flag.clone(),
        });
        flag
    }

    fn clear_cancellation(&self, job_id: &str) {
        let mut intent_order = self.intent_order();
        let mut guard = self
            .cancellation
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if guard.as_ref().is_some_and(|active| active.job_id == job_id) {
            *guard = None;
        }
        if intent_order
            .state
            .pending_cancellation
            .as_ref()
            .is_some_and(|pending| pending.job_id == job_id)
        {
            intent_order.state.pending_cancellation = None;
        }
    }

    /// Emit `scan-status-changed` for one root with its current counters.
    pub(crate) fn emit_transition(&self, root_id: &str, state: ScanExecutionState) {
        let counters = match state {
            ScanExecutionState::Queued | ScanExecutionState::Running => {
                self.active_counters_for(root_id)
            }
            _ => self.terminal_counters_for(root_id),
        };
        self.sink.emit(&ScanStatusChangedEvent::transition(
            root_id.to_owned(),
            state,
            counters,
        ));
    }

    pub(crate) fn terminal_counters_for(&self, root_id: &str) -> ScanProgressCounters {
        self.last_counters
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(root_id)
            .copied()
            .unwrap_or_default()
    }

    pub(crate) fn active_counters_for(&self, root_id: &str) -> ScanProgressCounters {
        self.live_counters_for(root_id).unwrap_or_default()
    }

    /// Clear per-root in-memory outcome state when a queued job terminates
    /// without executing, so it cannot inherit an earlier attempt's counters
    /// or error code.
    pub(super) fn clear_terminal_state(&self, root_id: &str) {
        self.last_counters
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(root_id);
        self.last_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(root_id);
    }

    fn live_counters_for(&self, root_id: &str) -> Option<ScanProgressCounters> {
        self.live_progress
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(root_id)
            .map(|progress| {
                ScanProgressCounters::with_files_observed(progress.observations_discovered())
                    .with_directories_visited(progress.directories_visited())
            })
    }

    fn register_live_progress(
        &self,
        root_id: &str,
        progress: ScanProgress,
    ) -> LiveProgressRegistration<'_> {
        self.live_progress
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(root_id.to_owned(), progress);
        LiveProgressRegistration {
            host: self,
            root_id: root_id.to_owned(),
        }
    }

    fn clear_live_progress(&self, root_id: &str) {
        self.live_progress
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(root_id);
    }

    fn record_counters(
        &self,
        root_id: &str,
        files_observed: Option<u64>,
        directories_visited: Option<u64>,
        total_files: Option<u64>,
    ) {
        if let Some(files_observed) = files_observed {
            let mut counters = ScanProgressCounters::with_files_observed(files_observed)
                .with_directories_visited(directories_visited.unwrap_or(0));
            if let Some(total_files) = total_files {
                counters = counters.with_total_files(total_files);
            }
            self.last_counters
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(root_id.to_owned(), counters);
        }
    }

    /// The last captured scan error code for one root (from the last poll
    /// completion), or `None` when the last run was clean or unobserved.
    pub(crate) fn last_error_for(&self, root_id: &str) -> Option<ErrorCode> {
        self.last_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(root_id)
            .copied()
    }

    fn clear_error(&self, root_id: &str) {
        self.last_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(root_id);
    }

    fn record_error(&self, root_id: &str, error: Option<ErrorCode>) {
        let mut guard = self
            .last_error
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        match error {
            Some(error) => {
                guard.insert(root_id.to_owned(), error);
            }
            None => {
                guard.remove(root_id);
            }
        }
    }

    /// Wake both lifecycle loops immediately after a state transition. Each
    /// channel is capacity-one and wake signals are coalesced, so this never
    /// blocks or grows with an event burst.
    pub(crate) fn wake(&self) {
        if let Some(sender) = self
            .worker_signal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = sender.try_send(HostSignal::Wake);
        }
        #[cfg(windows)]
        if let Some(sender) = self
            .watcher_signal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = sender.try_send(SupervisorSignal::Wake);
        }
    }

    /// Fence an active lease as interrupted, stop both lifecycle loops, and
    /// join them. Repeated calls are idempotent. The durable fence happens
    /// before the global stop flag reaches the traversal cancellation mirror,
    /// so closing the host preserves restart recovery instead of recording a
    /// user cancellation.
    pub(crate) fn shutdown(&self, database: &Mutex<Database>) {
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.shutdown_requested.store(true, Ordering::Release);
        let fence_succeeded = self.fence_active_run(database);
        // Stop the traversal in every case before joining: a failed fence
        // must not make app exit wait for a full scan. `stopping` reaches the
        // traversal mirror, and the control-boundary finalizer records
        // `Interrupted` (never a false user cancellation) when no user
        // intent exists; storage re-upgrades to `Cancelled` whenever durable
        // cancellation flags say so. The user-cancellation mirror is flipped
        // only when the durable outcome is already fenced, so it can no
        // longer influence terminalization.
        self.stopping.store(true, Ordering::Release);
        if fence_succeeded
            && let Some(active) = self
                .cancellation
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
        {
            active.flag.store(true, Ordering::Relaxed);
        }
        if let Some(sender) = self
            .worker_signal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = sender.try_send(HostSignal::Shutdown);
        }
        #[cfg(windows)]
        if let Some(sender) = self
            .watcher_signal
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
        {
            let _ = sender.try_send(SupervisorSignal::Shutdown);
        }
        // Join outside the lifecycle lock: `claim_due` takes that lock as its
        // first action on every poll tick, so holding it across `join`
        // deadlocks against the poll loop (the "start a scan, then close the
        // window" hang).
        drop(_lifecycle);
        if let Some(join) = self
            .worker_join
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = join.join();
        }
        #[cfg(windows)]
        if let Some(join) = self
            .watcher_join
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        {
            let _ = join.join();
        }
    }

    /// Start the scan poll-loop and, on Windows, the independent native
    /// watcher supervisor. The watcher loop must remain live while scan
    /// traversal is executing, so it is intentionally a second joined thread.
    pub(crate) fn spawn(
        self: &Arc<Self>,
        database: Arc<Mutex<Database>>,
    ) -> Result<(), StorageError> {
        let lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.stopping.load(Ordering::Acquire)
            || self.shutdown_requested.load(Ordering::Acquire)
            || self
                .worker_join
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some()
            || {
                #[cfg(windows)]
                {
                    self.watcher_join
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .is_some()
                }
                #[cfg(not(windows))]
                {
                    false
                }
            }
        {
            return Err(StorageError::Conflict);
        }
        let (worker_sender, worker_receiver) = mpsc::sync_channel::<HostSignal>(1);
        *self
            .worker_signal
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(worker_sender);
        #[cfg(windows)]
        let (watcher_sender, watcher_receiver) = mpsc::sync_channel::<SupervisorSignal>(1);
        #[cfg(windows)]
        {
            *self
                .watcher_signal
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(watcher_sender);
            let watcher_database = database.clone();
            let watcher_clock = self.clock.clone();
            let watcher_shutdown_requested = self.shutdown_requested.clone();
            let watcher_host = self.clone();
            let watcher_join = std::thread::Builder::new()
                .name("fruitboard-watcher-supervisor".to_owned())
                .spawn(move || {
                    watcher_host.run_guarded_thread(
                        "watcher_supervisor_thread",
                        DiagnosticCode::WatcherSupervisorThreadPanicked,
                        move || {
                            run_native_supervisor(
                                watcher_database,
                                watcher_clock,
                                watcher_receiver,
                                watcher_shutdown_requested,
                            )
                        },
                    )
                });
            let join = match watcher_join {
                Ok(join) => join,
                Err(_) => {
                    drop(lifecycle);
                    self.shutdown(&database);
                    return Err(StorageError::Io);
                }
            };
            *self
                .watcher_join
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(join);
        }
        let host = self.clone();
        let loop_host = self.clone();
        let worker_database = database.clone();
        let worker_join = std::thread::Builder::new()
            .name("fruitboard-scan-console".to_owned())
            .spawn(move || {
                host.run_guarded_thread(
                    "scan_console_thread",
                    DiagnosticCode::ScanConsoleThreadPanicked,
                    move || {
                        while !loop_host.shutdown_requested.load(Ordering::Acquire) {
                            loop_host.tick_native(&worker_database);
                            match worker_receiver
                                .recv_timeout(Duration::from_millis(SCAN_CONSOLE_POLL_INTERVAL_MS))
                            {
                                Ok(HostSignal::Shutdown)
                                | Err(mpsc::RecvTimeoutError::Disconnected) => {
                                    break;
                                }
                                Ok(HostSignal::Wake) | Err(mpsc::RecvTimeoutError::Timeout) => {}
                            }
                        }
                    },
                )
            });
        let join = match worker_join {
            Ok(join) => join,
            Err(_) => {
                drop(lifecycle);
                self.shutdown(&database);
                return Err(StorageError::Io);
            }
        };
        *self
            .worker_join
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(join);
        drop(lifecycle);
        Ok(())
    }

    /// Service retries, claim the oldest due job, and register the
    /// cancellation mirror. Keeps the claimed scan in `pending` so tests can
    /// interleave commands before execution. Returns whether a scan is due.
    /// Both durable steps are short transactions; no filesystem I/O holds the
    /// database mutex.
    pub(crate) fn claim_due(&self, database: &Mutex<Database>) -> bool {
        let _lifecycle = self
            .lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if self.stopping.load(Ordering::Acquire) || self.shutdown_requested.load(Ordering::Acquire)
        {
            return false;
        }
        let worker = self.clone_worker();
        let Ok(mut db) = database.lock() else {
            return false;
        };
        if self.stopping.load(Ordering::Acquire) || self.shutdown_requested.load(Ordering::Acquire)
        {
            return false;
        }
        if worker
            .service_retries(&mut db, self.clock.as_ref())
            .is_err()
        {
            return false;
        }
        let Some(scan) = (match worker.claim(&mut db, &self.session_id, self.clock.as_ref()) {
            Ok(scan) => scan,
            Err(_) => return false,
        }) else {
            return false;
        };
        let job_id = scan.leased.run.scan_job_id.clone();
        let root_id = scan.leased.run.scan_root_id.clone();
        let flag = self.register_cancellation(&scan);
        // A new attempt has no outcome yet: the previous error no longer
        // describes the current work.
        self.clear_error(&root_id);
        self.emit_transition(&root_id, ScanExecutionState::Running);
        *self.pending.lock().unwrap_or_else(PoisonError::into_inner) = Some(PendingScan {
            scan,
            flag,
            job_id,
            root_id,
        });
        true
    }

    /// Execute the pending scan (if any) and emit its terminal transition.
    /// Filesystem traversal runs with no database mutex held; the worker
    /// acquires short per-batch staging transactions (`<=512` records) and
    /// one final atomic publication transaction, so `list_scan_statuses` and
    /// `get_library_page` stay responsive mid-scan. The worker mutex is also
    /// released during traversal (the worker is cloned before executing).
    pub(crate) fn execute_pending<P: FilesystemPort>(
        &self,
        database: &Mutex<Database>,
        port: &mut P,
    ) -> bool {
        let Some(pending) = self
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return false;
        };
        let worker = self.clone_worker();
        let progress = ScanProgress::new();
        let _live_progress = self.register_live_progress(&pending.root_id, progress.clone());
        let execution = worker.execute_shared_with_finalizer_and_directories_visited(
            database,
            pending.scan,
            port,
            &CancellationMirror {
                flag: pending.flag,
                stopping: self.stopping.clone(),
            },
            self.clock.as_ref(),
            self,
            &progress,
        );
        // Short read for the fenced-state fallback only; every other status
        // maps without touching the database.
        let state = match database.lock() {
            Ok(db) => state_from_execution(&execution, &db),
            Err(_) => state_from_execution_fallback(&execution),
        };
        let files_observed =
            files_observed_from_execution(&execution, progress.observations_discovered());
        let directories_visited = directories_visited_from_execution(&execution);
        let total_files = total_files_from_execution(&execution, files_observed);
        let error = error_for_terminal_state(error_from_execution(&execution), state);
        self.clear_cancellation(&pending.job_id);
        self.record_counters(
            &pending.root_id,
            files_observed,
            directories_visited,
            total_files,
        );
        drop(_live_progress);
        self.record_error(&pending.root_id, error);
        self.emit_transition(&pending.root_id, state);
        true
    }

    /// One test poll tick with an injected filesystem port.
    #[cfg(test)]
    pub(crate) fn tick<P: FilesystemPort>(&self, database: &Mutex<Database>, port: &mut P) {
        self.claim_due(database);
        self.execute_pending(database, port);
    }

    fn tick_native(&self, database: &Mutex<Database>) {
        #[cfg(test)]
        self.wait_poll_gate();
        self.claim_due(database);
        let mode = self
            .pending
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map(|pending| pending.scan.leased.root.mode);
        match mode {
            Some(ScanRootMode::DriveVirtual) => {
                let mut port = WindowsFilesystemPort::new_drive_virtual();
                self.execute_pending(database, &mut port);
            }
            Some(ScanRootMode::LocalNtfs) => {
                let mut port = WindowsFilesystemPort::new();
                self.execute_pending(database, &mut port);
            }
            None => {}
        }
    }

    fn fence_active_run(&self, database: &Mutex<Database>) -> bool {
        let Some(active) = self
            .cancellation
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
        else {
            return true;
        };
        let intent_order = self.intent_order();
        let cancellation_acknowledged = matches!(
            intent_order.cancellation_decision_for(&active.job_id, &active.run_id),
            CancellationDecision::Current
        );
        let outcome = if active.flag.load(Ordering::Relaxed) {
            ScanRunOutcome::Cancelled
        } else {
            ScanRunOutcome::Interrupted
        };
        let Ok(mut database) = database.lock() else {
            return false;
        };
        match database.finish_scan_run_at_control_boundary(
            &active.run_id,
            &active.session_id,
            &active.lease_token,
            self.clock.now_ms(),
            ScanRunFinalization {
                outcome,
                terminal_error_code: None,
                cancellation_acknowledged,
            },
        ) {
            Ok(_) | Err(StorageError::Conflict | StorageError::NotFound) => true,
            Err(_) => false,
        }
    }
}

impl FinalizationBoundary for ScanConsoleHost {
    fn finish_at_control_boundary(
        &self,
        database: &Mutex<Database>,
        scan: &ActiveScan,
        now_ms: i64,
        proposed_outcome: ScanRunOutcome,
        terminal_error_code: Option<&str>,
    ) -> Result<fruitboard_storage::ScanRunState, StorageError> {
        // The intent mutex is the linearization point shared by cancellation,
        // explicit Manual enqueue and this terminal transition. It is held
        // only across the short storage transaction, never across traversal.
        let intent_order = self.intent_order();
        let cancellation_acknowledged = matches!(
            intent_order
                .cancellation_decision_for(&scan.leased.run.scan_job_id, &scan.leased.run.id,),
            CancellationDecision::Current
        );
        // The traversal mirror fires for user cancellation, global stop, and
        // lost lease heartbeats alike, so a proposed `Cancelled` alone never
        // proves user intent. Without a current user intent (accepted
        // control-intent or the exact run's cancellation mirror) the honest
        // terminal state is `Interrupted`; storage re-upgrades to `Cancelled`
        // whenever durable cancellation flags exist, so a durable user
        // cancellation is preserved either way.
        let user_cancellation_current = cancellation_acknowledged
            || self
                .cancellation
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .is_some_and(|active| {
                    active.job_id == scan.leased.run.scan_job_id
                        && active.run_id == scan.leased.run.id
                        && active.flag.load(Ordering::Relaxed)
                });
        let outcome = if proposed_outcome == ScanRunOutcome::Cancelled && !user_cancellation_current
        {
            ScanRunOutcome::Interrupted
        } else {
            proposed_outcome
        };
        let mut database = database.lock().map_err(|_| StorageError::Io)?;
        database.finish_scan_run_at_control_boundary(
            &scan.leased.run.id,
            &scan.leased.run.session_id,
            &scan.leased.run.lease_token,
            now_ms,
            ScanRunFinalization {
                outcome,
                terminal_error_code,
                cancellation_acknowledged,
            },
        )
    }
}

fn state_from_execution(execution: &ScanExecution, database: &Database) -> ScanExecutionState {
    match execution.status {
        ScanExecutionStatus::Published => ScanExecutionState::Completed,
        ScanExecutionStatus::Failed => ScanExecutionState::Failed,
        ScanExecutionStatus::Cancelled => ScanExecutionState::Cancelled,
        ScanExecutionStatus::Interrupted => ScanExecutionState::Interrupted,
        // Another actor already decided this run (reaper, disable/remove,
        // replacement worker): the durable job state is authoritative.
        ScanExecutionStatus::Fenced => match database.scan_job(&execution.job_id) {
            Ok(job) => match job.state {
                ScanJobState::Queued => ScanExecutionState::Queued,
                ScanJobState::Running => ScanExecutionState::Running,
                ScanJobState::Completed => ScanExecutionState::Completed,
                ScanJobState::Cancelled => ScanExecutionState::Cancelled,
                ScanJobState::Failed => ScanExecutionState::Failed,
                ScanJobState::Interrupted => ScanExecutionState::Interrupted,
            },
            Err(_) => ScanExecutionState::Interrupted,
        },
    }
}

/// Fallback when the database mutex itself is poisoned: non-fenced statuses
/// map without the database; a fenced run cannot be resolved, so it reports
/// the honest `interrupted` fallback (same as the unreadable-job branch).
fn state_from_execution_fallback(execution: &ScanExecution) -> ScanExecutionState {
    match execution.status {
        ScanExecutionStatus::Published => ScanExecutionState::Completed,
        ScanExecutionStatus::Failed => ScanExecutionState::Failed,
        ScanExecutionStatus::Cancelled => ScanExecutionState::Cancelled,
        ScanExecutionStatus::Interrupted => ScanExecutionState::Interrupted,
        ScanExecutionStatus::Fenced => ScanExecutionState::Interrupted,
    }
}

/// Derive the reported files-observed counter from this enumeration run.
/// `None` keeps the previous value (fenced runs change nothing).
fn files_observed_from_execution(
    execution: &ScanExecution,
    observations_discovered: u64,
) -> Option<u64> {
    match execution.status {
        ScanExecutionStatus::Fenced => None,
        _ => Some(observations_discovered),
    }
}

/// A total is known only after an authoritative completed traversal. Failed,
/// cancelled, and fenced runs retain their partial count with an unknown total.
fn total_files_from_execution(
    execution: &ScanExecution,
    files_observed: Option<u64>,
) -> Option<u64> {
    match (execution.status, files_observed) {
        (ScanExecutionStatus::Published, Some(total_files)) => Some(total_files),
        _ => None,
    }
}

/// Derive the reported directories-visited counter from one finished
/// execution. `None` keeps the previous value (fenced runs change nothing);
/// every other terminal status reports the count the enumerator actually
/// visited before finishing, cancelling or failing.
fn directories_visited_from_execution(execution: &ScanExecution) -> Option<u64> {
    match execution.status {
        ScanExecutionStatus::Fenced => None,
        _ => Some(execution.directories_visited),
    }
}

/// Map a finished execution to the closed client error-code set. Status is
/// authoritative (a fence-cancelled run has no enumeration outcome); the
/// enumeration outcome refines failures. This is the most specific honest
/// code while the process lives; after a restart the persisted durable
/// diagnostics fall back to the coarser mapping.
fn error_from_execution(execution: &ScanExecution) -> Option<ErrorCode> {
    match execution.status {
        ScanExecutionStatus::Published | ScanExecutionStatus::Fenced => None,
        ScanExecutionStatus::Cancelled => Some(ErrorCode::Cancelled),
        ScanExecutionStatus::Interrupted => Some(ErrorCode::Conflict),
        ScanExecutionStatus::Failed => match execution.enumeration_outcome {
            Some(Outcome::Denied) => Some(ErrorCode::AccessDenied),
            Some(Outcome::UnsupportedFilesystem) => Some(ErrorCode::Unsupported),
            Some(Outcome::ResourceLimit) => Some(ErrorCode::ResourceLimit),
            Some(Outcome::RootUnavailable) => Some(ErrorCode::Unavailable),
            Some(Outcome::Cancelled) => Some(ErrorCode::Cancelled),
            Some(Outcome::Partial | Outcome::Invalid | Outcome::SinkFailed | Outcome::Complete)
            | None => Some(ErrorCode::Internal),
        },
    }
}

/// Keep a terminal state and its client error code consistent. A fenced run
/// has no enumeration outcome of its own, so its durable job state decides
/// the terminal status; that status must still carry its fixed fallback code
/// instead of clearing the previous error.
fn error_for_terminal_state(
    error: Option<ErrorCode>,
    state: ScanExecutionState,
) -> Option<ErrorCode> {
    if error.is_some() {
        return error;
    }
    match state {
        ScanExecutionState::Failed => Some(ErrorCode::Internal),
        ScanExecutionState::Cancelled => Some(ErrorCode::Cancelled),
        ScanExecutionState::Interrupted => Some(ErrorCode::Conflict),
        ScanExecutionState::Idle
        | ScanExecutionState::Queued
        | ScanExecutionState::Running
        | ScanExecutionState::Completed => None,
    }
}

/// Build the production host: begin the process session (fencing prior-session
/// work and scheduling deduplicated recovery) and return the host ready for
/// `spawn`.
pub(crate) fn build_host(
    database: &mut Database,
    clock: Arc<dyn ScanClock + Send + Sync>,
    sink: Arc<dyn ScanEventSink>,
    logs: Arc<dyn LogSink>,
) -> Result<ScanConsoleHost, StorageError> {
    let worker = ScanWorker::new(fruitboard_scan_execution::WorkerConfig::default())
        .map_err(|_| StorageError::InvalidSchema)?;
    let session = worker.start_session(database, clock.as_ref())?;
    Ok(ScanConsoleHost::new(worker, session.id, clock, sink, logs))
}

#[cfg(test)]
#[path = "scan_console_host_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "scan_console_host_recovery_tests.rs"]
mod recovery_tests;
