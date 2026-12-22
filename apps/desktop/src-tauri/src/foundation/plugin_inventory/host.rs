//! Feature-gated installed-plugin inventory host: one bounded worker with
//! cooperative cancellation, stale-generation fencing, and native-only paths.

use super::super::clock::Clock;
use super::super::errors::{AppError, DiagnosticCode, ErrorCode};
use super::projection::{
    ActiveRefreshResponse, AddPluginSearchFolderResponse, CancelPluginInventoryRefreshResponse,
    ClearPluginInventoryResponse, GetPluginInventoryResponse, RefreshPluginInventoryResponse,
    RemovePluginSearchFolderResponse, project_add_response, project_get_response,
    project_refresh_response,
};
use super::request::{
    CancelPluginInventoryRefreshRequest, DEFAULT_PAGE_SIZE, GetPluginInventoryRequest,
    RemovePluginSearchFolderRequest,
};
use crate::storage_failed;
use fruitboard_plugin_inventory::native::discover_native_with_extra_roots;
use fruitboard_plugin_inventory::{
    ArtifactKind, CancellationPort, FileIdentity, InventoryBudgets, MetadataStatus,
    ModuleInfoLocation, MonotonicClock, PluginFormat, PluginKind, ReasonCode, RefreshCounts,
    RefreshOutcome, RefreshReport, RootSourceKind, RootSpec, RootStatus, Verification,
};
use fruitboard_storage::{
    Database, PluginInventoryArtifactKind, PluginInventoryArtifactObservation,
    PluginInventoryClassQuery, PluginInventoryDeclaredClassObservation,
    PluginInventoryFileIdentity, PluginInventoryFormat, PluginInventoryKind,
    PluginInventoryMetadataStatus, PluginInventoryModuleInfoSource, PluginInventoryOutcome,
    PluginInventoryOutcomeInput, PluginInventoryQuery, PluginInventoryReasonCode,
    PluginInventoryRefreshCommit, PluginInventoryRefreshCommitResult, PluginInventoryRefreshCounts,
    PluginInventoryRootObservation, PluginInventoryRootSourceKind, PluginInventoryRootStatus,
    PluginInventoryUserFolder, PluginInventoryVerification, StorageError,
};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::thread::JoinHandle;
#[cfg(test)]
use std::time::Duration;

const WORKER_THREAD_NAME: &str = "plugin-inventory-refresh";
const DISCOVERY_DEADLINE_MS: u64 = fruitboard_plugin_inventory::DISCOVERY_DEADLINE_MS;

pub(crate) trait DiscoverySource: Send + Sync {
    fn discover(
        &self,
        user_folders: &[RootSpec],
        cancellation: &dyn CancellationPort,
        clock: &dyn MonotonicClock,
    ) -> RefreshReport;
}

struct DynCancellation<'a>(&'a dyn CancellationPort);

impl CancellationPort for DynCancellation<'_> {
    fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
}

struct DynClock<'a>(&'a dyn MonotonicClock);

impl MonotonicClock for DynClock<'_> {
    fn now_ms(&self) -> u64 {
        self.0.now_ms()
    }
}

struct BoolCancellation<'a>(&'a AtomicBool);

impl CancellationPort for BoolCancellation<'_> {
    fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

struct HostClock<'a>(&'a dyn Clock);

impl MonotonicClock for HostClock<'_> {
    fn now_ms(&self) -> u64 {
        self.0.now_millis()
    }
}

struct NativeDiscoverySource;

impl DiscoverySource for NativeDiscoverySource {
    fn discover(
        &self,
        user_folders: &[RootSpec],
        cancellation: &dyn CancellationPort,
        clock: &dyn MonotonicClock,
    ) -> RefreshReport {
        let budgets = InventoryBudgets::default();
        let cancellation = DynCancellation(cancellation);
        let clock = DynClock(clock);
        #[cfg(windows)]
        let mut port = fruitboard_plugin_inventory::native::WindowsInventoryPort::new();
        #[cfg(not(windows))]
        let mut port = fruitboard_plugin_inventory::native::UnavailableInventoryPort::new();
        discover_native_with_extra_roots(&budgets, user_folders, &mut port, &cancellation, &clock)
    }
}

struct ActiveRefresh {
    request_id: String,
    generation: i64,
    started_at_ms: i64,
    cancel: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

#[derive(Default)]
struct HostState {
    active: Option<ActiveRefresh>,
}

struct HostShared {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
    source: Arc<dyn DiscoverySource>,
    state: Mutex<HostState>,
    idle: Condvar,
    stopping: Arc<AtomicBool>,
}

pub(crate) struct Host {
    shared: Arc<HostShared>,
}

fn worker_failed() -> AppError {
    AppError::new(
        ErrorCode::Internal,
        DiagnosticCode::PluginInventoryWorkerFailed,
    )
}

fn unknown_refresh() -> AppError {
    AppError::new(
        ErrorCode::NotFound,
        DiagnosticCode::PluginInventoryUnknownRefresh,
    )
}

fn folder_unavailable() -> AppError {
    AppError::new(
        ErrorCode::Conflict,
        DiagnosticCode::PluginInventoryFolderUnavailable,
    )
}

fn map_storage_error(error: StorageError) -> AppError {
    match error {
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::InvalidSchema => {
            AppError::new(ErrorCode::Internal, DiagnosticCode::StorageFailed)
        }
        _ => storage_failed(),
    }
}

fn map_query_error(error: StorageError) -> AppError {
    match error {
        StorageError::InvalidCursor => AppError::new(
            ErrorCode::InvalidCursor,
            DiagnosticCode::PluginInventoryInvalidCursor,
        ),
        StorageError::StaleCursor => AppError::new(
            ErrorCode::StaleCursor,
            DiagnosticCode::PluginInventoryStaleCursor,
        ),
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::PluginInventoryNotFound)
        }
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::PluginInventoryConflict)
        }
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        _ => storage_failed(),
    }
}

fn map_remove_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::PluginInventoryNotFound)
        }
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::PluginInventoryConflict)
        }
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        _ => storage_failed(),
    }
}

fn map_add_error(error: StorageError) -> AppError {
    match error {
        StorageError::Conflict => folder_unavailable(),
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        _ => storage_failed(),
    }
}

impl Host {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        Self::with_source(database, clock, Arc::new(NativeDiscoverySource))
    }

    pub(crate) fn with_source(
        database: Arc<Mutex<Database>>,
        clock: Arc<dyn Clock>,
        source: Arc<dyn DiscoverySource>,
    ) -> Self {
        Self {
            shared: Arc::new(HostShared {
                database,
                clock,
                source,
                state: Mutex::new(HostState::default()),
                idle: Condvar::new(),
                stopping: Arc::new(AtomicBool::new(false)),
            }),
        }
    }

    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, HostState>, AppError> {
        self.shared.state.lock().map_err(|_| worker_failed())
    }

    fn active_view(&self) -> Result<Option<ActiveRefreshResponse>, AppError> {
        let state = self.lock_state()?;
        Ok(state.active.as_ref().map(|active| ActiveRefreshResponse {
            request_id: active.request_id.clone(),
            generation: active.generation,
            started_at_ms: active.started_at_ms,
            cancellation_requested: active.cancel.load(Ordering::Acquire),
        }))
    }

    fn cancel_active_worker(&self) {
        let state = self
            .shared
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(active) = state.active.as_ref() {
            active.cancel.store(true, Ordering::Release);
        }
    }

    pub(crate) fn get(
        &self,
        request: GetPluginInventoryRequest,
    ) -> Result<GetPluginInventoryResponse, AppError> {
        let page_size = request.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
        let (generation, latest_refresh, roots, artifacts, classes) = {
            let database = self.shared.database.lock().map_err(|_| storage_failed())?;
            let generation = database
                .plugin_inventory_generation()
                .map_err(map_storage_error)?;
            let latest_refresh = database
                .latest_plugin_inventory_refresh()
                .map_err(map_storage_error)?;
            let roots = database
                .list_plugin_inventory_roots()
                .map_err(map_storage_error)?;
            if let Some(artifact_id) = request.artifact_id.as_deref() {
                let query = PluginInventoryClassQuery { page_size };
                let classes = database
                    .list_plugin_inventory_classes(artifact_id, &query, request.cursor.as_deref())
                    .map_err(map_query_error)?;
                (generation, latest_refresh, roots, None, Some(classes))
            } else {
                let query = PluginInventoryQuery {
                    format: request.format,
                    presence: request.presence,
                    page_size,
                };
                let artifacts = database
                    .list_plugin_inventory(&query, request.cursor.as_deref())
                    .map_err(map_query_error)?;
                (generation, latest_refresh, roots, Some(artifacts), None)
            }
        };
        let active_refresh = self.active_view()?;
        project_get_response(
            generation,
            active_refresh,
            latest_refresh,
            roots,
            artifacts,
            classes,
        )
    }

    pub(crate) fn refresh(&self) -> Result<RefreshPluginInventoryResponse, AppError> {
        let mut state = self.lock_state()?;
        if self.shared.stopping.load(Ordering::Acquire) {
            return Err(worker_failed());
        }
        if state.active.is_some() {
            return Err(AppError::new(
                ErrorCode::Unavailable,
                DiagnosticCode::PluginInventoryBusy,
            ));
        }
        let (generation, user_folders) = {
            let database = self.shared.database.lock().map_err(|_| storage_failed())?;
            let generation = database
                .plugin_inventory_generation()
                .map_err(map_storage_error)?;
            let folders = database
                .plugin_inventory_user_folders()
                .map_err(map_storage_error)?;
            (generation, folders)
        };
        let user_specs = user_folders
            .iter()
            .map(user_folder_root_spec)
            .collect::<Result<Vec<_>, _>>()?;
        let request_id = uuid::Uuid::now_v7().to_string();
        let started_at_ms = i64::try_from(self.shared.clock.now_millis()).unwrap_or(i64::MAX);
        let cancel = Arc::new(AtomicBool::new(false));
        state.active = Some(ActiveRefresh {
            request_id: request_id.clone(),
            generation,
            started_at_ms,
            cancel: cancel.clone(),
            join: None,
        });
        let shared = self.shared.clone();
        let worker_request_id = request_id.clone();
        let join = match std::thread::Builder::new()
            .name(WORKER_THREAD_NAME.to_owned())
            .spawn(move || {
                let result = catch_unwind(AssertUnwindSafe(|| {
                    run_worker(
                        shared.clone(),
                        worker_request_id.clone(),
                        generation,
                        started_at_ms,
                        cancel,
                        user_specs,
                    );
                }));
                if result.is_err() {
                    clear_active(&shared, &worker_request_id);
                }
            }) {
            Ok(handle) => handle,
            Err(_) => {
                state.active = None;
                return Err(worker_failed());
            }
        };
        if let Some(active) = state.active.as_mut() {
            active.join = Some(join);
        }
        project_refresh_response(request_id, generation, started_at_ms)
    }

    pub(crate) fn cancel(
        &self,
        request: CancelPluginInventoryRefreshRequest,
    ) -> Result<CancelPluginInventoryRefreshResponse, AppError> {
        let state = self.lock_state()?;
        let Some(active) = state.active.as_ref() else {
            return Err(unknown_refresh());
        };
        if active.request_id != request.request_id {
            return Err(unknown_refresh());
        }
        active.cancel.store(true, Ordering::Release);
        Ok(CancelPluginInventoryRefreshResponse {
            request_id: request.request_id,
            status: "cancelling",
        })
    }

    pub(crate) fn clear(&self) -> Result<ClearPluginInventoryResponse, AppError> {
        self.cancel_active_worker();
        let mut database = self.shared.database.lock().map_err(|_| storage_failed())?;
        database.clear_plugin_inventory().map_err(map_query_error)?;
        let generation = database
            .plugin_inventory_generation()
            .map_err(map_storage_error)?;
        Ok(ClearPluginInventoryResponse {
            cleared: true,
            generation,
        })
    }

    pub(crate) fn add_search_folder(
        &self,
        selection: Option<PathBuf>,
    ) -> Result<AddPluginSearchFolderResponse, AppError> {
        let Some(path) = selection else {
            return project_add_response("cancelled", None);
        };
        let Some(path) = path.to_str() else {
            return Err(folder_unavailable());
        };
        let root = {
            let mut database = self.shared.database.lock().map_err(|_| storage_failed())?;
            database
                .add_plugin_inventory_user_folder(path)
                .map_err(map_add_error)?
        };
        self.cancel_active_worker();
        project_add_response("added", Some(root))
    }

    pub(crate) fn remove_search_folder(
        &self,
        request: RemovePluginSearchFolderRequest,
    ) -> Result<RemovePluginSearchFolderResponse, AppError> {
        {
            let mut database = self.shared.database.lock().map_err(|_| storage_failed())?;
            database
                .remove_plugin_inventory_user_folder(&request.root_id)
                .map_err(map_remove_error)?;
        }
        self.cancel_active_worker();
        Ok(RemovePluginSearchFolderResponse {
            root_id: request.root_id,
            removed: true,
        })
    }

    pub(crate) fn shutdown(&self) {
        self.shared.stopping.store(true, Ordering::Release);
        let join = {
            let mut state = self
                .shared
                .state
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if let Some(active) = state.active.as_mut() {
                active.cancel.store(true, Ordering::Release);
                active.join.take()
            } else {
                None
            }
        };
        if let Some(join) = join {
            let _ = join.join();
        }
        let mut state = self
            .shared
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        while state.active.is_some() {
            state = self
                .shared
                .idle
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    #[cfg(test)]
    pub(crate) fn wait_for_idle(&self, timeout: Duration) -> bool {
        let state = self
            .shared
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let (state, _) = self
            .shared
            .idle
            .wait_timeout_while(state, timeout, |state| state.active.is_some())
            .unwrap_or_else(PoisonError::into_inner);
        state.active.is_none()
    }
}

fn user_folder_root_spec(folder: &PluginInventoryUserFolder) -> Result<RootSpec, AppError> {
    RootSpec::new(RootSourceKind::UserFolder, folder.path())
        .map_err(|_| AppError::new(ErrorCode::Internal, DiagnosticCode::StorageFailed))
}

fn clear_active(shared: &Arc<HostShared>, request_id: &str) {
    let mut state = shared.state.lock().unwrap_or_else(PoisonError::into_inner);
    if state
        .active
        .as_ref()
        .is_some_and(|active| active.request_id == request_id)
    {
        state.active = None;
        shared.idle.notify_all();
    }
}

fn run_worker(
    shared: Arc<HostShared>,
    request_id: String,
    expected_generation: i64,
    started_at_ms: i64,
    cancel: Arc<AtomicBool>,
    user_specs: Vec<RootSpec>,
) {
    let worker_cancel = BoolCancellation(&cancel);
    let worker_clock = HostClock(shared.clock.as_ref());
    let report = shared
        .source
        .discover(&user_specs, &worker_cancel, &worker_clock);
    let completed_at_ms = i64::try_from(shared.clock.now_millis())
        .unwrap_or(i64::MAX)
        .max(started_at_ms);
    let elapsed_ms = u64::try_from(completed_at_ms.saturating_sub(started_at_ms)).unwrap_or(0);
    if !shared.stopping.load(Ordering::Acquire) {
        let requested_cancel = cancel.load(Ordering::Acquire);
        let deadline_exceeded = elapsed_ms >= DISCOVERY_DEADLINE_MS;
        if requested_cancel && report.is_authoritative() {
            publish_outcome(
                &shared,
                expected_generation,
                started_at_ms,
                completed_at_ms,
                PluginInventoryOutcome::Cancelled,
                PluginInventoryReasonCode::Cancelled,
                report.counts(),
            );
        } else if deadline_exceeded && report.is_authoritative() {
            publish_outcome(
                &shared,
                expected_generation,
                started_at_ms,
                completed_at_ms,
                PluginInventoryOutcome::Limited,
                PluginInventoryReasonCode::TimeLimit,
                report.counts(),
            );
        } else if !report.is_authoritative() {
            let outcome = map_outcome(report.outcome());
            let reason = report
                .reason()
                .map(map_reason)
                .unwrap_or(PluginInventoryReasonCode::Unreadable);
            publish_outcome(
                &shared,
                expected_generation,
                started_at_ms,
                completed_at_ms,
                outcome,
                reason,
                report.counts(),
            );
        } else {
            publish_complete(
                &shared,
                expected_generation,
                started_at_ms,
                completed_at_ms,
                &report,
                &cancel,
            );
        }
    }
    clear_active(&shared, &request_id);
}

fn publish_outcome(
    shared: &Arc<HostShared>,
    expected_generation: i64,
    started_at_ms: i64,
    completed_at_ms: i64,
    outcome: PluginInventoryOutcome,
    reason: PluginInventoryReasonCode,
    counts: &RefreshCounts,
) {
    let Ok(counts) = map_counts(counts) else {
        return;
    };
    let input = PluginInventoryOutcomeInput {
        expected_generation,
        started_at_ms,
        completed_at_ms,
        outcome,
        reason,
        counts,
        inventory_version: fruitboard_storage::PLUGIN_INVENTORY_VERSION,
        normalization_version: fruitboard_storage::PLUGIN_INVENTORY_NORMALIZATION_VERSION,
    };
    if let Ok(mut database) = shared.database.lock() {
        let _ = database.record_plugin_inventory_refresh_outcome(&input);
    }
}

fn publish_complete(
    shared: &Arc<HostShared>,
    expected_generation: i64,
    started_at_ms: i64,
    completed_at_ms: i64,
    report: &RefreshReport,
    cancel: &AtomicBool,
) {
    let commit = match build_commit(expected_generation, started_at_ms, completed_at_ms, report) {
        Ok(commit) => commit,
        Err(_) => {
            publish_outcome(
                shared,
                expected_generation,
                started_at_ms,
                completed_at_ms,
                PluginInventoryOutcome::Failed,
                PluginInventoryReasonCode::Unreadable,
                report.counts(),
            );
            return;
        }
    };
    // Linearize cancellation/shutdown against publication: cancel sets the
    // flag under this state lock, and clear/folder changes advance the
    // committed generation inside SQLite. A refresh therefore either observes
    // cancellation before commit or commits before cancellation wins.
    enum Publication {
        Stopped,
        Cancelled,
        Committed,
        Failed,
    }
    let publication = {
        let _state = shared.state.lock().unwrap_or_else(PoisonError::into_inner);
        if shared.stopping.load(Ordering::Acquire) {
            Publication::Stopped
        } else if cancel.load(Ordering::Acquire) {
            Publication::Cancelled
        } else if let Ok(mut database) = shared.database.lock() {
            if shared.stopping.load(Ordering::Acquire) {
                Publication::Stopped
            } else if cancel.load(Ordering::Acquire) {
                Publication::Cancelled
            } else if matches!(
                database.commit_plugin_inventory_refresh(&commit),
                Ok(PluginInventoryRefreshCommitResult::Committed(_))
            ) {
                Publication::Committed
            } else {
                Publication::Failed
            }
        } else {
            Publication::Failed
        }
    };
    if shared.stopping.load(Ordering::Acquire) {
        return;
    }
    match publication {
        Publication::Stopped | Publication::Committed => {}
        Publication::Cancelled => publish_outcome(
            shared,
            expected_generation,
            started_at_ms,
            completed_at_ms,
            PluginInventoryOutcome::Cancelled,
            PluginInventoryReasonCode::Cancelled,
            report.counts(),
        ),
        Publication::Failed => publish_outcome(
            shared,
            expected_generation,
            started_at_ms,
            completed_at_ms,
            PluginInventoryOutcome::Failed,
            PluginInventoryReasonCode::Unreadable,
            report.counts(),
        ),
    }
}

fn build_commit(
    expected_generation: i64,
    started_at_ms: i64,
    completed_at_ms: i64,
    report: &RefreshReport,
) -> Result<PluginInventoryRefreshCommit, ()> {
    let mut roots = Vec::with_capacity(report.roots().len());
    for (position, outcome) in report.roots().iter().enumerate() {
        if outcome.index != position {
            return Err(());
        }
        roots.push(PluginInventoryRootObservation {
            source_kind: map_source_kind(outcome.source_kind),
            path: outcome.path().as_str().to_owned(),
            directory_identity: outcome.directory_identity().map(map_identity),
            status: map_root_status(outcome.status),
        });
    }
    let mut artifacts = Vec::with_capacity(report.artifacts().len());
    for artifact in report.artifacts() {
        let mut classes = Vec::new();
        if let Some(info) = artifact.module_info() {
            if info.classes.len() > fruitboard_storage::MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE {
                return Err(());
            }
            let metadata_source = map_module_source(info.location);
            for class in &info.classes {
                if class.sub_categories.len()
                    > fruitboard_storage::MAX_PLUGIN_INVENTORY_SUB_CATEGORIES
                {
                    return Err(());
                }
                classes.push(PluginInventoryDeclaredClassObservation {
                    class_key: class.cid.as_str().to_owned(),
                    display_name: class.name.as_ref().map(|text| text.as_str().to_owned()),
                    vendor: class.vendor.as_ref().map(|text| text.as_str().to_owned()),
                    version: class.version.as_ref().map(|text| text.as_str().to_owned()),
                    category: class.category.as_str().to_owned(),
                    sub_categories: class
                        .sub_categories
                        .iter()
                        .map(|text| text.as_str().to_owned())
                        .collect(),
                    kind: map_kind(class.kind),
                    metadata_source,
                });
            }
        }
        artifacts.push(PluginInventoryArtifactObservation {
            root_index: artifact.root_index(),
            format: map_format(artifact.format()),
            artifact_kind: map_artifact_kind(artifact.artifact_kind()),
            display_label: artifact.display_label().as_str().to_owned(),
            relative_path: artifact.relative_path().to_owned(),
            file_identity: map_identity(artifact.file_identity()),
            byte_size: artifact.byte_size(),
            modified_at_ns: artifact.modified_at_ns(),
            verification: map_verification(artifact.verification()),
            metadata_status: map_metadata_status(artifact.metadata_status()),
            classes,
        });
    }
    let counts = map_counts(report.counts())?;
    if report.inventory_version() != fruitboard_storage::PLUGIN_INVENTORY_VERSION
        || report.normalization_version()
            != fruitboard_storage::PLUGIN_INVENTORY_NORMALIZATION_VERSION
    {
        return Err(());
    }
    Ok(PluginInventoryRefreshCommit {
        expected_generation,
        started_at_ms,
        completed_at_ms,
        outcome: PluginInventoryOutcome::Complete,
        reason: None,
        counts,
        inventory_version: fruitboard_storage::PLUGIN_INVENTORY_VERSION,
        normalization_version: fruitboard_storage::PLUGIN_INVENTORY_NORMALIZATION_VERSION,
        roots,
        artifacts,
    })
}

fn map_counts(counts: &RefreshCounts) -> Result<PluginInventoryRefreshCounts, ()> {
    let convert = |value: usize| u64::try_from(value).map_err(|_| ());
    Ok(PluginInventoryRefreshCounts {
        roots_seen: convert(counts.roots_seen)?,
        roots_scanned: convert(counts.roots_scanned)?,
        roots_missing: convert(counts.roots_missing)?,
        roots_deduplicated: convert(counts.roots_deduplicated)?,
        visited_entries: convert(counts.visited_entries)?,
        candidate_artifacts: convert(counts.candidate_artifacts)?,
        declared_classes: convert(counts.declared_classes)?,
        total_path_utf16: convert(counts.total_path_utf16)?,
        elapsed_ms: counts.elapsed_ms,
    })
}

fn map_identity(identity: FileIdentity) -> PluginInventoryFileIdentity {
    PluginInventoryFileIdentity::new(identity.volume(), identity.file())
}

fn map_source_kind(kind: RootSourceKind) -> PluginInventoryRootSourceKind {
    match kind {
        RootSourceKind::Vst3Standard => PluginInventoryRootSourceKind::Vst3Standard,
        RootSourceKind::Vst2Standard => PluginInventoryRootSourceKind::Vst2Standard,
        RootSourceKind::Vst2Registry => PluginInventoryRootSourceKind::Vst2Registry,
        RootSourceKind::ClapStandard => PluginInventoryRootSourceKind::ClapStandard,
        RootSourceKind::ClapPathEnv => PluginInventoryRootSourceKind::ClapPathEnv,
        RootSourceKind::FlStudioRegistry => PluginInventoryRootSourceKind::FlStudioRegistry,
        RootSourceKind::UserFolder => PluginInventoryRootSourceKind::UserFolder,
    }
}

fn map_root_status(status: RootStatus) -> PluginInventoryRootStatus {
    match status {
        RootStatus::Scanned => PluginInventoryRootStatus::Scanned,
        RootStatus::Missing => PluginInventoryRootStatus::Missing,
        RootStatus::Deduplicated { .. } => PluginInventoryRootStatus::Deduplicated,
    }
}

fn map_format(format: PluginFormat) -> PluginInventoryFormat {
    match format {
        PluginFormat::Vst2 => PluginInventoryFormat::Vst2,
        PluginFormat::Vst3 => PluginInventoryFormat::Vst3,
        PluginFormat::Clap => PluginInventoryFormat::Clap,
    }
}

fn map_artifact_kind(kind: ArtifactKind) -> PluginInventoryArtifactKind {
    match kind {
        ArtifactKind::File => PluginInventoryArtifactKind::File,
        ArtifactKind::Bundle => PluginInventoryArtifactKind::Bundle,
    }
}

fn map_verification(verification: Verification) -> PluginInventoryVerification {
    match verification {
        Verification::MetadataBacked => PluginInventoryVerification::MetadataBacked,
        Verification::FilenameOnly => PluginInventoryVerification::FilenameOnly,
    }
}

fn map_metadata_status(status: MetadataStatus) -> PluginInventoryMetadataStatus {
    match status {
        MetadataStatus::NotApplicable => PluginInventoryMetadataStatus::NotApplicable,
        MetadataStatus::Valid => PluginInventoryMetadataStatus::Valid,
        MetadataStatus::Absent => PluginInventoryMetadataStatus::Absent,
        MetadataStatus::Malformed => PluginInventoryMetadataStatus::Malformed,
        MetadataStatus::Oversized => PluginInventoryMetadataStatus::Oversized,
        MetadataStatus::Changed => PluginInventoryMetadataStatus::Changed,
        MetadataStatus::Unreadable => PluginInventoryMetadataStatus::Unreadable,
    }
}

fn map_kind(kind: PluginKind) -> PluginInventoryKind {
    match kind {
        PluginKind::Instrument => PluginInventoryKind::Instrument,
        PluginKind::Effect => PluginInventoryKind::Effect,
        PluginKind::Unknown => PluginInventoryKind::Unknown,
    }
}

fn map_module_source(location: ModuleInfoLocation) -> PluginInventoryModuleInfoSource {
    match location {
        ModuleInfoLocation::Resources => PluginInventoryModuleInfoSource::Resources,
        ModuleInfoLocation::Legacy => PluginInventoryModuleInfoSource::Legacy,
    }
}

fn map_outcome(outcome: RefreshOutcome) -> PluginInventoryOutcome {
    match outcome {
        RefreshOutcome::Complete => PluginInventoryOutcome::Complete,
        RefreshOutcome::Partial => PluginInventoryOutcome::Partial,
        RefreshOutcome::Limited => PluginInventoryOutcome::Limited,
        RefreshOutcome::Cancelled => PluginInventoryOutcome::Cancelled,
        RefreshOutcome::Failed => PluginInventoryOutcome::Failed,
    }
}

fn map_reason(reason: ReasonCode) -> PluginInventoryReasonCode {
    match reason {
        ReasonCode::AccessDenied => PluginInventoryReasonCode::AccessDenied,
        ReasonCode::OfflineOrRecall => PluginInventoryReasonCode::OfflineOrRecall,
        ReasonCode::ReparsePoint => PluginInventoryReasonCode::ReparsePoint,
        ReasonCode::CycleDetected => PluginInventoryReasonCode::CycleDetected,
        ReasonCode::Unreadable => PluginInventoryReasonCode::Unreadable,
        ReasonCode::Replaced => PluginInventoryReasonCode::Replaced,
        ReasonCode::MissingRoot => PluginInventoryReasonCode::MissingRoot,
        ReasonCode::InvalidRootPath => PluginInventoryReasonCode::InvalidRootPath,
        ReasonCode::InvalidEntryName => PluginInventoryReasonCode::InvalidEntryName,
        ReasonCode::RootLimit => PluginInventoryReasonCode::RootLimit,
        ReasonCode::DepthLimit => PluginInventoryReasonCode::DepthLimit,
        ReasonCode::EntryLimit => PluginInventoryReasonCode::EntryLimit,
        ReasonCode::ArtifactLimit => PluginInventoryReasonCode::ArtifactLimit,
        ReasonCode::PathLimit => PluginInventoryReasonCode::PathLimit,
        ReasonCode::TimeLimit => PluginInventoryReasonCode::TimeLimit,
        ReasonCode::Cancelled => PluginInventoryReasonCode::Cancelled,
        ReasonCode::InvalidBudget => PluginInventoryReasonCode::InvalidBudget,
    }
}
