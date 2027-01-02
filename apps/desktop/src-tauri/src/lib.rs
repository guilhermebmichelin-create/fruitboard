// MSVC prints routine import-library creation on stdout for the required
// `cdylib` target; rustc otherwise promotes that informational line to a warning.
#![cfg_attr(target_env = "msvc", allow(linker_messages))]

mod data_directory;
pub mod foundation;

#[cfg(feature = "packaging-smoke")]
use foundation::packaging_smoke::{SmokeConfiguration, SmokeMode};

use data_directory::{
    CAPTURE_DATA_DIR_ENV, resolve_app_data_directory, validate_capture_log_directory,
};
use foundation::activity::{TimelineResponse, TimelineService, handle_get_project_timeline};
use foundation::board::{
    BoardProjectResponse, BoardResponse, BoardService, BoardStagesResponse, ProjectArchiveResponse,
    ProjectDetailResponse, ProjectNoteHistoryResponse, ProjectNoteResponse,
    handle_create_board_stage, handle_delete_board_stage, handle_get_board,
    handle_get_project_detail, handle_get_project_note, handle_get_project_note_history,
    handle_rename_board_stage, handle_reorder_board_stages, handle_restore_project_note_revision,
    handle_set_board_fields, handle_set_board_progress, handle_set_board_stage,
    handle_set_board_tags, handle_set_project_archived, handle_set_project_note,
};
use foundation::genre::{
    GenreService, ManualGenresResponse, handle_get_project_genre, handle_set_manual_genres,
};
use foundation::journal::{
    JournalEntryResponse, JournalHistoryResponse, JournalListResponse, JournalService,
    PurgeJournalEntryResponse, RemoveJournalRevisionResponse, handle_create_journal_entry,
    handle_delete_journal_entry, handle_get_journal, handle_get_journal_history,
    handle_purge_journal_entry, handle_remove_journal_revision, handle_restore_journal_entry,
    handle_update_journal_entry,
};
use foundation::media_associations::{
    AssociationRemovedResponse, AssociationResponse, ListAssociationsResponse,
    handle_associate_export_manually, handle_confirm_export_association,
    handle_list_export_associations, handle_reconfirm_replaced_export,
    handle_reject_export_association, handle_remove_export_association,
};
use foundation::media_exports::{
    EnumerateExportsResponse, ListExportsResponse, handle_list_export_candidates,
};
use foundation::media_playback::{
    CreateSessionResponse, MediaGrantResponse, StopSessionResponse,
    handle_grant_scan_root_media_read, handle_revoke_scan_root_media_read,
    handle_stop_export_playback_session,
};
use foundation::plugin_inventory::{
    AddPluginSearchFolderResponse, CancelPluginInventoryRefreshResponse,
    ClearPluginInventoryResponse, GetPluginInventoryResponse, RefreshPluginInventoryResponse,
    RemovePluginSearchFolderResponse,
};
use foundation::releases::{
    PickedCover, ProjectReleaseListResponse, ReleaseCoverPickResponse,
    ReleaseCoverThumbnailResponse, ReleaseDeletedResponse, ReleaseListResponse,
    ReleaseMembershipRemovedResponse, ReleaseService, handle_add_project_to_release,
    handle_archive_release, handle_branch_release_version, handle_create_release,
    handle_delete_release, handle_get_project_version_picks, handle_get_release_cover_thumbnail,
    handle_list_project_releases, handle_list_release_track_audio,
    handle_list_release_track_versions, handle_list_release_tracks, handle_list_releases,
    handle_pick_release_cover, handle_remove_release_cover, handle_remove_release_membership,
    handle_rename_release, handle_reorder_release_tracks, handle_set_project_version_picks,
    handle_set_release_audio_requirement, handle_set_release_track_version,
    handle_undo_remove_release_membership,
};
use foundation::scan_console::{
    CancelScanResult, LibraryPageResponse, ScanConsoleService, ScanConsoleState, ScanStartResult,
    ScanStatus, handle_cancel_scan, handle_get_library_page, handle_get_scan_console_state,
    handle_list_scan_statuses, handle_retry_scan, handle_scan_now,
};
use foundation::tasks::{
    TaskDeletedResponse, TaskListResponse, TaskResponse, TaskService, handle_add_project_task,
    handle_delete_project_task, handle_list_project_tasks, handle_reorder_project_tasks,
    handle_set_task_completed, handle_update_project_task,
};
use foundation::{
    AppError, COMMAND_SCHEMA_VERSION, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode,
    ErrorCode, IdGenerator, SystemClock, SystemIdGenerator, default_log_sink,
};
use fruitboard_storage::{
    Database, ExportAssociationApplySummary, Release, ReleaseTrack, ReleaseTrackList, ScanRoot,
    ScanRootMode, StartupView, StorageError,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tauri_plugin_dialog::DialogExt;

const SAFE_NATIVE_PANIC_MESSAGE: &str = "Fruitboard contained an unexpected native failure.";

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct AppHealth {
    status: &'static str,
    runtime: &'static str,
    version: &'static str,
    media_playback_available: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetStartupViewRequest {
    schema_version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetStartupViewRequest {
    schema_version: u64,
    startup_view: StartupView,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct StartupViewPreference {
    startup_view: StartupView,
}

struct PreferencesService {
    database: Arc<Mutex<Database>>,
}

impl PreferencesService {
    fn new(database: Arc<Mutex<Database>>) -> Self {
        Self { database }
    }

    fn get_startup_view(&self) -> Result<StartupViewPreference, AppError> {
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let startup_view = database.startup_view().map_err(map_storage_error)?;
        Ok(StartupViewPreference { startup_view })
    }

    fn set_startup_view(
        &self,
        startup_view: StartupView,
    ) -> Result<StartupViewPreference, AppError> {
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_startup_view(startup_view)
            .map_err(map_storage_error)?;
        Ok(StartupViewPreference { startup_view })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateBackupNowRequest {
    schema_version: u64,
}

/// Only the finished backup file name crosses IPC. The native storage path
/// stays in Rust, matching `Database::create_backup`'s contract that the
/// location is not an IPC value, so no private directory can leak to the
/// renderer through this response.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct CreateBackupNowResponse {
    backup_file_name: String,
}

struct BackupService {
    database: Arc<Mutex<Database>>,
}

impl BackupService {
    fn new(database: Arc<Mutex<Database>>) -> Self {
        Self { database }
    }

    fn create_backup_now(&self) -> Result<CreateBackupNowResponse, AppError> {
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        // BR-3: the backup carries the owned cover images (and their
        // hashed manifest) beside the database snapshot; thumbnails and
        // originals never travel. The response shape is unchanged.
        let backup_path = database
            .create_backup_with_assets()
            .map_err(map_storage_error)?
            .database_backup_path;
        let backup_file_name = backup_path
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| name.ends_with(".backup.db") && !name.contains(['/', '\\']))
            .ok_or_else(storage_failed)?
            .to_owned();
        Ok(CreateBackupNowResponse { backup_file_name })
    }
}

struct ScanRootsService {
    database: Arc<Mutex<Database>>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanRootSelection {
    selected_path: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanRootRemoved {
    id: String,
}

const MAX_SCAN_ROOT_DISPLAY_NAME_CHARS: usize = 200;

/// Trim and validate a renderer-supplied scan-root label before storage.
/// Empty, control-bearing, or oversized names are rejected instead of being
/// persisted and echoed by `list_scan_roots`.
fn bounded_scan_root_display_name(display_name: &str) -> Option<String> {
    let trimmed = display_name.trim();
    if trimmed.is_empty()
        || trimmed
            .chars()
            .take(MAX_SCAN_ROOT_DISPLAY_NAME_CHARS + 1)
            .count()
            > MAX_SCAN_ROOT_DISPLAY_NAME_CHARS
        || trimmed.chars().any(char::is_control)
    {
        return None;
    }
    Some(trimmed.to_owned())
}

impl ScanRootsService {
    fn new(database: Arc<Mutex<Database>>) -> Self {
        Self { database }
    }

    fn list_scan_roots(&self) -> Result<Vec<ScanRoot>, AppError> {
        let database = self.database.lock().map_err(|_| storage_failed())?;
        database.list_scan_roots().map_err(map_storage_error)
    }

    fn add_scan_root(
        &self,
        display_name: String,
        path: String,
        mode: Option<ScanRootMode>,
    ) -> Result<ScanRoot, AppError> {
        let display_name =
            bounded_scan_root_display_name(&display_name).ok_or_else(invalid_request)?;
        let canonical = canonical_scan_root(&path).ok_or_else(invalid_request)?;
        let mode = mode.unwrap_or(ScanRootMode::LocalNtfs);
        if mode == ScanRootMode::DriveVirtual && !is_drive_letter_path(&canonical) {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        for existing in database.list_scan_roots().map_err(map_storage_error)? {
            if roots_overlap(&existing.canonical_path, &canonical) {
                return Err(AppError::new(
                    ErrorCode::Conflict,
                    DiagnosticCode::ScanRootConflict,
                ));
            }
        }
        database
            .add_scan_root_with_mode(&display_name, &canonical, mode)
            .map_err(map_storage_error)
    }

    fn remove_scan_root(&self, id: String) -> Result<ScanRootRemoved, AppError> {
        if id.is_empty() {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database.remove_scan_root(&id).map_err(map_storage_error)?;
        Ok(ScanRootRemoved { id })
    }

    fn set_scan_root_display_name(
        &self,
        id: String,
        display_name: String,
    ) -> Result<ScanRoot, AppError> {
        if id.is_empty() {
            return Err(invalid_request());
        }
        let display_name =
            bounded_scan_root_display_name(&display_name).ok_or_else(invalid_request)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_scan_root_display_name(&id, &display_name)
            .map_err(map_storage_error)
    }

    fn set_scan_root_enabled(&self, id: String, enabled: bool) -> Result<ScanRoot, AppError> {
        if id.is_empty() {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_scan_root_enabled(&id, enabled)
            .map_err(map_storage_error)
    }
}

fn is_drive_letter_path(path: &str) -> bool {
    let bytes = path.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
        && !path.starts_with("\\\\")
}

/// Resolve a renderer-supplied path to the canonical directory form stored for
/// scan roots. Canonicalization resolves aliases and reparse points, so two
/// alias paths map to one stored root and are rejected as duplicates.
/// Returns None for missing paths, non-directories, and oversized input.
fn canonical_scan_root(path: &str) -> Option<String> {
    if path.is_empty() || path.len() > 32_767 {
        return None;
    }
    let canonical = std::fs::canonicalize(path).ok()?;
    if !canonical.is_dir() {
        return None;
    }
    let text = canonical.to_string_lossy().into_owned();
    if let Some(unc) = text.strip_prefix(r"\\?\UNC\") {
        return Some(format!(r"\\{unc}"));
    }
    Some(text.strip_prefix(r"\\?\").unwrap_or(&text).to_owned())
}

/// Duplicate and ancestor/descendant roots are rejected so reconciliation
/// stays unambiguous. Comparison is separator-aware and case-insensitive on
/// Windows, where the filesystem preserves case but ignores it. Trailing
/// separators are normalized so volume roots such as `C:\` cover their
/// children in both insertion orders.
fn roots_overlap(first: &str, second: &str) -> bool {
    fn normalize(path: &str) -> String {
        let trimmed = path.trim_end_matches(|character: char| {
            character == std::path::MAIN_SEPARATOR
                || (cfg!(windows) && (character == '/' || character == '\\'))
        });
        if trimmed.is_empty() {
            return std::path::MAIN_SEPARATOR.to_string();
        }
        #[cfg(windows)]
        return trimmed.to_lowercase();
        #[cfg(not(windows))]
        return trimmed.to_owned();
    }

    fn covers(parent: &str, child: &str) -> bool {
        if child == parent {
            return true;
        }
        let separator = std::path::MAIN_SEPARATOR;
        if parent == separator.to_string() {
            return child.starts_with(separator);
        }
        child.strip_prefix(parent).is_some_and(|rest| {
            rest.chars().next().is_some_and(|character| {
                character == separator || (cfg!(windows) && (character == '/' || character == '\\'))
            })
        })
    }
    let (first, second) = (normalize(first), normalize(second));
    covers(&first, &second) || covers(&second, &first)
}

struct NativeFoundation {
    commands: CommandRuntime,
    preferences: PreferencesService,
    backup: BackupService,
    scan_roots: ScanRootsService,
    scan_console: ScanConsoleService,
    board: BoardService,
    releases: ReleaseService,
    genres: GenreService,
    journal: JournalService,
    tasks: TaskService,
    timeline: TimelineService,
    sample_checks: foundation::sample_check::Service,
    media_exports: Arc<foundation::media_exports::Service>,
    media_associations: Arc<foundation::media_associations::Service>,
    media_playback: Arc<foundation::media_playback::Service>,
    plugin_inventory: Arc<foundation::plugin_inventory::Service>,
    #[cfg(feature = "packaging-smoke")]
    shutdown_diagnostics: Option<foundation::shutdown_diagnostics::ShutdownDiagnostics>,
    #[cfg(feature = "analysis-jobs")]
    analysis: foundation::analysis_host::AnalysisHost,
}

impl NativeFoundation {
    fn new(
        log_directory: Option<PathBuf>,
        data_directory: &std::path::Path,
        #[cfg(feature = "packaging-smoke")] shutdown_diagnostics: Option<
            foundation::shutdown_diagnostics::ShutdownDiagnostics,
        >,
    ) -> Result<Self, StorageError> {
        let clock: Arc<dyn Clock> = Arc::new(SystemClock);
        let ids: Arc<dyn IdGenerator> = Arc::new(SystemIdGenerator);
        let logs = default_log_sink(log_directory, clock.clone());
        let database = Arc::new(Mutex::new(Database::open(data_directory)?));

        #[cfg(feature = "scan-console")]
        let scan_console = ScanConsoleService::new_enabled(database.clone(), logs.clone());
        #[cfg(not(feature = "scan-console"))]
        let scan_console = ScanConsoleService::new(database.clone());

        Ok(Self {
            commands: CommandRuntime::new(clock.clone(), ids, logs),
            preferences: PreferencesService::new(database.clone()),
            backup: BackupService::new(database.clone()),
            scan_roots: ScanRootsService::new(database.clone()),
            scan_console,
            board: BoardService::new(database.clone(), clock.clone()),
            releases: ReleaseService::new(database.clone(), clock.clone()),
            genres: GenreService::new(database.clone(), clock.clone()),
            journal: JournalService::new(database.clone(), clock.clone()),
            tasks: TaskService::new(database.clone(), clock.clone()),
            timeline: TimelineService::new(database.clone()),
            sample_checks: foundation::sample_check::Service::new(database.clone()),
            media_exports: Arc::new(foundation::media_exports::Service::new(database.clone())),
            media_associations: Arc::new(foundation::media_associations::Service::new(
                database.clone(),
            )),
            media_playback: Arc::new(foundation::media_playback::Service::new(database.clone())),
            plugin_inventory: Arc::new(foundation::plugin_inventory::Service::new(
                database.clone(),
                clock,
            )),
            #[cfg(feature = "packaging-smoke")]
            shutdown_diagnostics,
            #[cfg(feature = "analysis-jobs")]
            analysis: foundation::analysis_host::AnalysisHost::new(database),
        })
    }

    fn shutdown(&self) {
        // Playback sessions are ephemeral native state; shutdown revokes
        // them in every composition (A8 lifecycle).
        self.media_playback.revoke_all_sessions();
        self.plugin_inventory.shutdown();
        #[cfg(feature = "packaging-smoke")]
        foundation::shutdown_diagnostics::run_shutdown(
            self.shutdown_diagnostics.as_ref(),
            || self.sample_checks.shutdown(),
            #[cfg(feature = "analysis-jobs")]
            || self.analysis.shutdown(),
            || self.scan_console.shutdown(),
        );
        #[cfg(not(feature = "packaging-smoke"))]
        {
            self.sample_checks.shutdown();
            #[cfg(feature = "analysis-jobs")]
            self.analysis.shutdown();
            self.scan_console.shutdown();
        }
    }
}

fn invalid_request() -> AppError {
    AppError::invalid_request(DiagnosticCode::RequestSchemaValidationFailed)
}

fn decode_request<Request: DeserializeOwned>(request: Option<Value>) -> Result<Request, AppError> {
    request
        .and_then(|value| serde_json::from_value(value).ok())
        .ok_or_else(invalid_request)
}

fn storage_failed() -> AppError {
    AppError::new(ErrorCode::Internal, DiagnosticCode::StorageFailed)
}

fn map_storage_error(error: StorageError) -> AppError {
    match error {
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::ScanRootConflict)
        }
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownScanRoot)
        }
        // A newer schema needs a compatible application rather than a retry; a
        // failed migration is a terminal local failure. Neither branch exposes
        // the database path, SQL, or the raw backend error.
        StorageError::NewerSchema => {
            AppError::new(ErrorCode::Unsupported, DiagnosticCode::StorageFailed)
        }
        StorageError::MigrationFailed => {
            AppError::new(ErrorCode::Internal, DiagnosticCode::StorageFailed)
        }
        _ => storage_failed(),
    }
}

fn handle_get_app_health(
    commands: &CommandRuntime,
    request: Option<Value>,
) -> CommandEnvelope<AppHealth> {
    commands.execute("get_app_health", move || {
        let valid_request = request.is_some_and(|value| {
            value.as_object().is_some_and(|object| {
                object.len() == 1
                    && object.get("schemaVersion").and_then(Value::as_u64)
                        == Some(COMMAND_SCHEMA_VERSION)
            })
        });

        if !valid_request {
            return Err(AppError::invalid_request(
                DiagnosticCode::RequestSchemaValidationFailed,
            ));
        }

        Ok(AppHealth {
            status: "ok",
            runtime: "desktop",
            version: env!("CARGO_PKG_VERSION"),
            media_playback_available: cfg!(feature = "media-playback"),
        })
    })
}

#[tauri::command]
fn get_app_health(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<AppHealth> {
    handle_get_app_health(&state.commands, request)
}

fn handle_get_startup_view(
    commands: &CommandRuntime,
    preferences: &PreferencesService,
    request: Option<Value>,
) -> CommandEnvelope<StartupViewPreference> {
    commands.execute("get_startup_view", move || {
        let request: GetStartupViewRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        preferences.get_startup_view()
    })
}

fn handle_set_startup_view(
    commands: &CommandRuntime,
    preferences: &PreferencesService,
    request: Option<Value>,
) -> CommandEnvelope<StartupViewPreference> {
    commands.execute("set_startup_view", move || {
        let request: SetStartupViewRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        preferences.set_startup_view(request.startup_view)
    })
}

#[tauri::command]
fn get_startup_view(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<StartupViewPreference> {
    handle_get_startup_view(&state.commands, &state.preferences, request)
}

#[tauri::command]
fn set_startup_view(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<StartupViewPreference> {
    handle_set_startup_view(&state.commands, &state.preferences, request)
}

fn handle_create_backup_now(
    commands: &CommandRuntime,
    backup: &BackupService,
    request: Option<Value>,
) -> CommandEnvelope<CreateBackupNowResponse> {
    commands.execute("create_backup_now", move || {
        let request: CreateBackupNowRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        backup.create_backup_now()
    })
}

#[tauri::command]
fn create_backup_now(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<CreateBackupNowResponse> {
    handle_create_backup_now(&state.commands, &state.backup, request)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListScanRootsRequest {
    schema_version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AddScanRootRequest {
    schema_version: u64,
    display_name: String,
    path: String,
    #[serde(default)]
    mode: Option<ScanRootMode>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RemoveScanRootRequest {
    schema_version: u64,
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetScanRootDisplayNameRequest {
    schema_version: u64,
    id: String,
    display_name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetScanRootEnabledRequest {
    schema_version: u64,
    id: String,
    enabled: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PickScanRootRequest {
    schema_version: u64,
}

fn handle_list_scan_roots(
    commands: &CommandRuntime,
    scan_roots: &ScanRootsService,
    request: Option<Value>,
) -> CommandEnvelope<Vec<ScanRoot>> {
    commands.execute("list_scan_roots", move || {
        let request: ListScanRootsRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan_roots.list_scan_roots()
    })
}

fn handle_add_scan_root(
    commands: &CommandRuntime,
    scan_roots: &ScanRootsService,
    request: Option<Value>,
) -> CommandEnvelope<ScanRoot> {
    commands.execute("add_scan_root", move || {
        let request: AddScanRootRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan_roots.add_scan_root(request.display_name, request.path, request.mode)
    })
}

fn handle_remove_scan_root(
    commands: &CommandRuntime,
    scan_roots: &ScanRootsService,
    request: Option<Value>,
) -> CommandEnvelope<ScanRootRemoved> {
    commands.execute("remove_scan_root", move || {
        let request: RemoveScanRootRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan_roots.remove_scan_root(request.id)
    })
}

fn handle_set_scan_root_display_name(
    commands: &CommandRuntime,
    scan_roots: &ScanRootsService,
    request: Option<Value>,
) -> CommandEnvelope<ScanRoot> {
    commands.execute("set_scan_root_display_name", move || {
        let request: SetScanRootDisplayNameRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan_roots.set_scan_root_display_name(request.id, request.display_name)
    })
}

fn handle_set_scan_root_enabled(
    commands: &CommandRuntime,
    scan_roots: &ScanRootsService,
    request: Option<Value>,
) -> CommandEnvelope<ScanRoot> {
    commands.execute("set_scan_root_enabled", move || {
        let request: SetScanRootEnabledRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        scan_roots.set_scan_root_enabled(request.id, request.enabled)
    })
}

fn handle_pick_scan_root(
    commands: &CommandRuntime,
    request: Option<Value>,
    select_folder: impl FnOnce() -> Option<String>,
) -> CommandEnvelope<ScanRootSelection> {
    commands.execute("pick_scan_root", move || {
        let request: PickScanRootRequest = decode_request(request)?;
        if request.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        // Cancellation is an ordinary no-change outcome: a closed dialog
        // yields a null selection, never an error and never a mutation.
        Ok(ScanRootSelection {
            selected_path: select_folder(),
        })
    })
}

#[tauri::command]
fn list_scan_roots(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Vec<ScanRoot>> {
    handle_list_scan_roots(&state.commands, &state.scan_roots, request)
}

fn notify_scan_configuration_changed<T>(
    scan_console: &ScanConsoleService,
    response: &CommandEnvelope<T>,
) {
    if matches!(response, CommandEnvelope::Ok { .. }) {
        // The root command has returned from its database transaction before
        // this wake is sent. The supervisor can therefore reconfigure native
        // handles without extending the command's database critical section.
        scan_console.configuration_changed();
    }
}

#[tauri::command]
fn add_scan_root(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanRoot> {
    let response = handle_add_scan_root(&state.commands, &state.scan_roots, request);
    notify_scan_configuration_changed(&state.scan_console, &response);
    response
}

#[tauri::command]
fn remove_scan_root(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanRootRemoved> {
    let response = handle_remove_scan_root(&state.commands, &state.scan_roots, request);
    notify_scan_configuration_changed(&state.scan_console, &response);
    response
}

#[tauri::command]
fn set_scan_root_display_name(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanRoot> {
    let response = handle_set_scan_root_display_name(&state.commands, &state.scan_roots, request);
    notify_scan_configuration_changed(&state.scan_console, &response);
    response
}

#[tauri::command]
fn set_scan_root_enabled(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanRoot> {
    let response = handle_set_scan_root_enabled(&state.commands, &state.scan_roots, request);
    notify_scan_configuration_changed(&state.scan_console, &response);
    response
}

#[tauri::command]
async fn pick_scan_root(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<ScanRootSelection> {
    // Reject malformed callers before opening any UI.
    let schema_valid = decode_request::<PickScanRootRequest>(request.clone())
        .is_ok_and(|parsed| parsed.schema_version == COMMAND_SCHEMA_VERSION);
    if !schema_valid {
        let state = app.state::<NativeFoundation>();
        return handle_pick_scan_root(&state.commands, request, || Option::<String>::None);
    }
    // The blocking folder dialog must never run on the main thread: async
    // commands are polled off-thread, the picker itself is isolated on a
    // dedicated blocking thread, and native state is borrowed from the owned
    // app handle only after the final await.
    let dialog_app = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .blocking_pick_folder()
            .and_then(|picked| picked.simplified().into_path().ok())
            .map(|path| path.to_string_lossy().into_owned())
    })
    .await;
    let state = app.state::<NativeFoundation>();
    match picked {
        Ok(selection) => handle_pick_scan_root(&state.commands, request, || selection),
        Err(_) => state.commands.execute("pick_scan_root", || {
            Err::<ScanRootSelection, AppError>(AppError::command_panicked())
        }),
    }
}

#[tauri::command]
fn scan_now(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanStartResult> {
    handle_scan_now(&state.commands, &state.scan_console, request)
}

#[tauri::command]
fn cancel_scan(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<CancelScanResult> {
    handle_cancel_scan(&state.commands, &state.scan_console, request)
}

#[tauri::command]
fn retry_scan(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanStartResult> {
    handle_retry_scan(&state.commands, &state.scan_console, request)
}

#[tauri::command]
fn list_scan_statuses(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Vec<ScanStatus>> {
    handle_list_scan_statuses(&state.commands, &state.scan_console, request)
}

#[tauri::command]
fn get_library_page(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<LibraryPageResponse> {
    handle_get_library_page(&state.commands, &state.scan_console, request)
}

#[tauri::command]
fn get_project_details(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::project_details::ProjectDetails> {
    #[cfg(feature = "analysis-jobs")]
    let runtime_available = state.analysis.is_available();
    #[cfg(not(feature = "analysis-jobs"))]
    let runtime_available = false;
    foundation::project_details::handle_get_project_details(
        &state.commands,
        &state.preferences.database,
        request,
        runtime_available,
    )
}

#[tauri::command]
fn get_plugin_explorer(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::plugin_explorer::Response> {
    foundation::plugin_explorer::handle_get_plugin_explorer(
        &state.commands,
        &state.preferences.database,
        request,
    )
}

#[tauri::command]
fn get_plugin_inventory(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<GetPluginInventoryResponse> {
    foundation::plugin_inventory::handle_get_plugin_inventory(
        &state.commands,
        state.plugin_inventory.as_ref(),
        request,
    )
}

#[tauri::command]
async fn refresh_plugin_inventory(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<RefreshPluginInventoryResponse> {
    let decoded = foundation::plugin_inventory::decode_refresh_request(request);
    let service = app.state::<NativeFoundation>().plugin_inventory.clone();
    let result = match decoded {
        Err(error) => Err(error),
        Ok(()) => tauri::async_runtime::spawn_blocking(move || service.refresh())
            .await
            .unwrap_or_else(|_| Err(AppError::command_panicked())),
    };
    app.state::<NativeFoundation>()
        .commands
        .execute("refresh_plugin_inventory", || result)
}

#[tauri::command]
fn cancel_plugin_inventory_refresh(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<CancelPluginInventoryRefreshResponse> {
    foundation::plugin_inventory::handle_cancel_plugin_inventory_refresh(
        &state.commands,
        state.plugin_inventory.as_ref(),
        request,
    )
}

#[tauri::command]
fn clear_plugin_inventory(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ClearPluginInventoryResponse> {
    foundation::plugin_inventory::handle_clear_plugin_inventory(
        &state.commands,
        state.plugin_inventory.as_ref(),
        request,
    )
}

#[tauri::command]
async fn add_plugin_search_folder(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<AddPluginSearchFolderResponse> {
    let preflight = {
        let state = app.state::<NativeFoundation>();
        foundation::plugin_inventory::preflight_add_plugin_search_folder(
            state.plugin_inventory.as_ref(),
            request.clone(),
        )
    };
    if let Err(error) = preflight {
        let state = app.state::<NativeFoundation>();
        return state.commands.execute("add_plugin_search_folder", || {
            Err::<AddPluginSearchFolderResponse, AppError>(error)
        });
    }
    let dialog_app = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .blocking_pick_folder()
            .and_then(|picked| picked.simplified().into_path().ok())
    })
    .await;
    let state = app.state::<NativeFoundation>();
    match picked {
        Ok(selection) => foundation::plugin_inventory::handle_add_plugin_search_folder(
            &state.commands,
            state.plugin_inventory.as_ref(),
            request,
            selection,
        ),
        Err(_) => state.commands.execute("add_plugin_search_folder", || {
            Err::<AddPluginSearchFolderResponse, AppError>(AppError::command_panicked())
        }),
    }
}

#[tauri::command]
fn remove_plugin_search_folder(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<RemovePluginSearchFolderResponse> {
    foundation::plugin_inventory::handle_remove_plugin_search_folder(
        &state.commands,
        state.plugin_inventory.as_ref(),
        request,
    )
}

#[tauri::command]
fn request_project_analysis(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::project_analysis::Response> {
    #[cfg(feature = "analysis-jobs")]
    let runtime_available = state.analysis.is_available();
    #[cfg(not(feature = "analysis-jobs"))]
    let runtime_available = false;
    foundation::project_analysis::handle_request_project_analysis(
        &state.commands,
        &state.preferences.database,
        request,
        runtime_available,
    )
}

#[tauri::command]
fn open_in_fl_studio(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::open_actions::OpenActionResult> {
    foundation::open_actions::handle_open_in_fl_studio(
        &state.commands,
        &state.preferences.database,
        request,
        &foundation::open_actions::SystemLauncher,
    )
}

#[tauri::command]
fn get_fl_studio_versions(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::open_actions::FlStudioVersionListResult> {
    foundation::open_actions::handle_get_fl_studio_versions(
        &state.commands,
        &state.preferences.database,
        request,
    )
}

#[tauri::command]
fn open_containing_folder(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::open_actions::OpenActionResult> {
    foundation::open_actions::handle_open_containing_folder(
        &state.commands,
        &state.preferences.database,
        request,
        &foundation::open_actions::SystemLauncher,
    )
}

#[tauri::command]
fn get_scan_console_state(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ScanConsoleState> {
    handle_get_scan_console_state(&state.commands, &state.scan_console, request)
}

#[tauri::command]
async fn enumerate_exports(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<EnumerateExportsResponse> {
    let (now_ms, service, decoded) = {
        let state = app.state::<NativeFoundation>();
        (
            state.commands.now_millis(),
            state.media_exports.clone(),
            foundation::media_exports::decode_enumerate_request(request),
        )
    };
    let result = match decoded {
        Err(error) => Err(error),
        Ok(request) => {
            tauri::async_runtime::spawn_blocking(move || service.enumerate(request, now_ms))
                .await
                .unwrap_or_else(|_| Err(AppError::command_panicked()))
        }
    };
    app.state::<NativeFoundation>()
        .commands
        .execute("enumerate_exports", || result)
}

#[tauri::command]
fn list_export_candidates(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ListExportsResponse> {
    handle_list_export_candidates(&state.commands, &state.media_exports, request)
}

#[tauri::command]
async fn recompute_export_associations(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<ExportAssociationApplySummary> {
    let (now_ms, service, decoded) = {
        let state = app.state::<NativeFoundation>();
        (
            state.commands.now_millis(),
            state.media_associations.clone(),
            foundation::media_associations::decode_recompute_request(request),
        )
    };
    let result = match decoded {
        Err(error) => Err(error),
        Ok(request) => {
            tauri::async_runtime::spawn_blocking(move || service.recompute(request, now_ms))
                .await
                .unwrap_or_else(|_| Err(AppError::command_panicked()))
        }
    };
    app.state::<NativeFoundation>()
        .commands
        .execute("recompute_export_associations", || result)
}

#[tauri::command]
fn list_export_associations(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ListAssociationsResponse> {
    handle_list_export_associations(&state.commands, &state.media_associations, request)
}

#[tauri::command]
fn confirm_export_association(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<AssociationResponse> {
    let now_ms = state.commands.now_millis();
    handle_confirm_export_association(&state.commands, &state.media_associations, request, now_ms)
}

#[tauri::command]
fn reject_export_association(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<AssociationResponse> {
    let now_ms = state.commands.now_millis();
    handle_reject_export_association(&state.commands, &state.media_associations, request, now_ms)
}

#[tauri::command]
fn associate_export_manually(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<AssociationResponse> {
    let now_ms = state.commands.now_millis();
    handle_associate_export_manually(&state.commands, &state.media_associations, request, now_ms)
}

#[tauri::command]
fn reconfirm_replaced_export(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<AssociationResponse> {
    let now_ms = state.commands.now_millis();
    handle_reconfirm_replaced_export(&state.commands, &state.media_associations, request, now_ms)
}

#[tauri::command]
fn remove_export_association(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<AssociationRemovedResponse> {
    handle_remove_export_association(&state.commands, &state.media_associations, request)
}

#[tauri::command]
fn grant_scan_root_media_read(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<MediaGrantResponse> {
    let now_ms = state.commands.now_millis();
    handle_grant_scan_root_media_read(&state.commands, &state.media_playback, request, now_ms)
}

#[tauri::command]
fn revoke_scan_root_media_read(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<MediaGrantResponse> {
    handle_revoke_scan_root_media_read(&state.commands, &state.media_playback, request)
}

#[tauri::command]
async fn create_export_playback_session(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<CreateSessionResponse> {
    let (now_ms, service, decoded) = {
        let state = app.state::<NativeFoundation>();
        (
            state.commands.now_millis(),
            state.media_playback.clone(),
            foundation::media_playback::decode_create_session_request(request),
        )
    };
    let result = match decoded {
        Err(error) => Err(error),
        Ok(request) => {
            tauri::async_runtime::spawn_blocking(move || service.create_session(request, now_ms))
                .await
                .unwrap_or_else(|_| Err(AppError::command_panicked()))
        }
    };
    app.state::<NativeFoundation>()
        .commands
        .execute("create_export_playback_session", || result)
}

#[tauri::command]
fn stop_export_playback_session(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<StopSessionResponse> {
    handle_stop_export_playback_session(&state.commands, &state.media_playback, request)
}

#[tauri::command]
fn get_project_timeline(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TimelineResponse> {
    handle_get_project_timeline(&state.commands, &state.timeline, request)
}

#[tauri::command]
fn set_project_archived(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectArchiveResponse> {
    handle_set_project_archived(&state.commands, &state.board, request)
}

#[tauri::command]
fn get_board(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardResponse> {
    handle_get_board(&state.commands, &state.board, request)
}

#[tauri::command]
fn create_release(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Release> {
    handle_create_release(&state.commands, &state.releases, request)
}

#[tauri::command]
fn rename_release(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Release> {
    handle_rename_release(&state.commands, &state.releases, request)
}

#[tauri::command]
fn archive_release(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Release> {
    handle_archive_release(&state.commands, &state.releases, request)
}

#[tauri::command]
fn delete_release(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseDeletedResponse> {
    handle_delete_release(&state.commands, &state.releases, request)
}

#[tauri::command]
fn list_releases(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseListResponse> {
    handle_list_releases(&state.commands, &state.releases, request)
}

#[tauri::command]
fn add_project_to_release(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseTrack> {
    handle_add_project_to_release(&state.commands, &state.releases, request)
}

#[tauri::command]
fn remove_release_membership(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseMembershipRemovedResponse> {
    handle_remove_release_membership(&state.commands, &state.releases, request)
}

#[tauri::command]
fn reorder_release_tracks(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseTrackList> {
    handle_reorder_release_tracks(&state.commands, &state.releases, request)
}

#[tauri::command]
fn list_release_tracks(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseTrackList> {
    handle_list_release_tracks(&state.commands, &state.releases, request)
}

#[tauri::command]
fn list_project_releases(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectReleaseListResponse> {
    handle_list_project_releases(&state.commands, &state.releases, request)
}

#[tauri::command]
fn get_project_version_picks(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<fruitboard_storage::ProjectVersionPicks> {
    handle_get_project_version_picks(&state.commands, &state.releases, request)
}

#[tauri::command]
fn set_project_version_picks(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<fruitboard_storage::ProjectVersionPicks> {
    handle_set_project_version_picks(&state.commands, &state.releases, request)
}

#[tauri::command]
fn set_release_track_version(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseTrack> {
    handle_set_release_track_version(&state.commands, &state.releases, request)
}

#[tauri::command]
fn branch_release_version(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseTrack> {
    handle_branch_release_version(&state.commands, &state.releases, request)
}

#[tauri::command]
fn list_release_track_versions(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<fruitboard_storage::ReleaseTrackVersionList> {
    handle_list_release_track_versions(&state.commands, &state.releases, request)
}

#[tauri::command]
fn set_release_audio_requirement(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Release> {
    handle_set_release_audio_requirement(&state.commands, &state.releases, request)
}

#[tauri::command]
fn undo_remove_release_membership(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseTrack> {
    handle_undo_remove_release_membership(&state.commands, &state.releases, request)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PickReleaseCoverPeek {
    schema_version: u64,
    release_id: String,
}

/// Reads one picked cover file with the storage byte bound enforced while
/// reading, so an oversized pick is reported without loading it whole.
fn read_picked_cover(path: &std::path::Path) -> PickedCover {
    use std::io::Read as _;
    let Ok(mut file) = std::fs::File::open(path) else {
        return PickedCover::Unreadable;
    };
    let limit = fruitboard_storage::MAX_COVER_BYTES as u64;
    let mut bytes = Vec::new();
    match file.by_ref().take(limit + 1).read_to_end(&mut bytes) {
        Ok(_) if bytes.len() as u64 > limit => PickedCover::TooLarge,
        Ok(_) => PickedCover::Bytes(bytes),
        Err(_) => PickedCover::Unreadable,
    }
}

#[tauri::command]
async fn pick_release_cover(
    request: Option<Value>,
    app: tauri::AppHandle,
) -> CommandEnvelope<ReleaseCoverPickResponse> {
    // Reject malformed callers before opening any UI.
    let schema_valid =
        decode_request::<PickReleaseCoverPeek>(request.clone()).is_ok_and(|parsed| {
            parsed.schema_version == COMMAND_SCHEMA_VERSION
                && !parsed.release_id.is_empty()
                && parsed.release_id.len() <= 128
                && parsed
                    .release_id
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
        });
    if !schema_valid {
        let state = app.state::<NativeFoundation>();
        return handle_pick_release_cover(
            &state.commands,
            &state.releases,
            request,
            PickedCover::Cancelled,
        );
    }
    // The blocking file dialog must never run on the main thread: async
    // commands are polled off-thread, the picker itself is isolated on a
    // dedicated blocking thread, and native state is borrowed from the
    // owned app handle only after the final await. The picked bytes are
    // consumed natively; no filesystem path crosses to the renderer.
    let dialog_app = app.clone();
    let picked = tauri::async_runtime::spawn_blocking(move || {
        let selected = dialog_app
            .dialog()
            .file()
            .add_filter("Cover image", &["jpg", "jpeg", "png", "webp"])
            .blocking_pick_file();
        match selected.and_then(|picked| picked.simplified().into_path().ok()) {
            Some(path) => read_picked_cover(&path),
            None => PickedCover::Cancelled,
        }
    })
    .await;
    let state = app.state::<NativeFoundation>();
    match picked {
        Ok(picked) => handle_pick_release_cover(&state.commands, &state.releases, request, picked),
        Err(_) => state.commands.execute("pick_release_cover", || {
            Err::<ReleaseCoverPickResponse, AppError>(AppError::command_panicked())
        }),
    }
}

#[tauri::command]
fn remove_release_cover(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<Release> {
    handle_remove_release_cover(&state.commands, &state.releases, request)
}

#[tauri::command]
fn get_release_cover_thumbnail(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ReleaseCoverThumbnailResponse> {
    handle_get_release_cover_thumbnail(&state.commands, &state.releases, request)
}

#[tauri::command]
fn get_project_genre(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<fruitboard_storage::ProjectGenre> {
    handle_get_project_genre(&state.commands, &state.genres, request)
}

#[tauri::command]
fn set_manual_genres(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ManualGenresResponse> {
    handle_set_manual_genres(&state.commands, &state.genres, request)
}

#[tauri::command]
fn list_release_track_audio(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<fruitboard_storage::ReleaseTrackAudioCandidates> {
    handle_list_release_track_audio(&state.commands, &state.releases, request)
}

#[tauri::command]
fn get_project_detail(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectDetailResponse> {
    handle_get_project_detail(&state.commands, &state.board, request)
}

#[tauri::command]
fn list_project_tasks(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TaskListResponse> {
    handle_list_project_tasks(&state.commands, &state.tasks, request)
}

#[tauri::command]
fn add_project_task(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TaskResponse> {
    handle_add_project_task(&state.commands, &state.tasks, request)
}

#[tauri::command]
fn update_project_task(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TaskResponse> {
    handle_update_project_task(&state.commands, &state.tasks, request)
}

#[tauri::command]
fn set_task_completed(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TaskResponse> {
    handle_set_task_completed(&state.commands, &state.tasks, request)
}

#[tauri::command]
fn delete_project_task(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TaskDeletedResponse> {
    handle_delete_project_task(&state.commands, &state.tasks, request)
}

#[tauri::command]
fn reorder_project_tasks(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<TaskListResponse> {
    handle_reorder_project_tasks(&state.commands, &state.tasks, request)
}

#[tauri::command]
fn set_board_stage(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardProjectResponse> {
    handle_set_board_stage(&state.commands, &state.board, request)
}

#[tauri::command]
fn set_board_progress(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardProjectResponse> {
    handle_set_board_progress(&state.commands, &state.board, request)
}

#[tauri::command]
fn create_board_stage(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardStagesResponse> {
    handle_create_board_stage(&state.commands, &state.board, request)
}

#[tauri::command]
fn rename_board_stage(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardStagesResponse> {
    handle_rename_board_stage(&state.commands, &state.board, request)
}

#[tauri::command]
fn reorder_board_stages(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardStagesResponse> {
    handle_reorder_board_stages(&state.commands, &state.board, request)
}

#[tauri::command]
fn delete_board_stage(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardStagesResponse> {
    handle_delete_board_stage(&state.commands, &state.board, request)
}

#[tauri::command]
fn get_project_note(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectNoteResponse> {
    handle_get_project_note(&state.commands, &state.board, request)
}

#[tauri::command]
fn set_project_note(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectNoteResponse> {
    handle_set_project_note(&state.commands, &state.board, request)
}

#[tauri::command]
fn get_project_note_history(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectNoteHistoryResponse> {
    handle_get_project_note_history(&state.commands, &state.board, request)
}

#[tauri::command]
fn restore_project_note_revision(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<ProjectNoteResponse> {
    handle_restore_project_note_revision(&state.commands, &state.board, request)
}

#[tauri::command]
fn get_journal(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<JournalListResponse> {
    handle_get_journal(&state.commands, &state.journal, request)
}

#[tauri::command]
fn create_journal_entry(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<JournalEntryResponse> {
    handle_create_journal_entry(&state.commands, &state.journal, request)
}

#[tauri::command]
fn update_journal_entry(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<JournalEntryResponse> {
    handle_update_journal_entry(&state.commands, &state.journal, request)
}

#[tauri::command]
fn get_journal_history(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<JournalHistoryResponse> {
    handle_get_journal_history(&state.commands, &state.journal, request)
}

#[tauri::command]
fn delete_journal_entry(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<JournalEntryResponse> {
    handle_delete_journal_entry(&state.commands, &state.journal, request)
}

#[tauri::command]
fn restore_journal_entry(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<JournalEntryResponse> {
    handle_restore_journal_entry(&state.commands, &state.journal, request)
}

#[tauri::command]
fn purge_journal_entry(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<PurgeJournalEntryResponse> {
    handle_purge_journal_entry(&state.commands, &state.journal, request)
}

#[tauri::command]
fn remove_journal_revision(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<RemoveJournalRevisionResponse> {
    handle_remove_journal_revision(&state.commands, &state.journal, request)
}

#[tauri::command]
fn set_board_fields(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardProjectResponse> {
    handle_set_board_fields(&state.commands, &state.board, request)
}

#[tauri::command]
fn set_board_tags(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<BoardProjectResponse> {
    handle_set_board_tags(&state.commands, &state.board, request)
}

#[tauri::command]
async fn check_saved_samples(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> Result<CommandEnvelope<foundation::sample_check::Response>, ()> {
    #[cfg(feature = "analysis-jobs")]
    let now = state.commands.now_millis();
    #[cfg(not(feature = "analysis-jobs"))]
    let now = 0;
    let prepared = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        state.sample_checks.begin(request, now)
    }))
    .unwrap_or_else(|_| Err(AppError::command_panicked()));
    let result = match prepared {
        Ok(foundation::sample_check::Prepared::Immediate(response)) => Ok(response),
        #[cfg(feature = "analysis-jobs")]
        Ok(foundation::sample_check::Prepared::Worker(ticket)) => {
            tauri::async_runtime::spawn_blocking(move || ticket.wait())
                .await
                .map_err(|_| AppError::command_panicked())
        }
        Err(error) => Err(error),
    };
    Ok(state.commands.execute("check_saved_samples", || result))
}

#[tauri::command]
fn cancel_sample_check(
    request: Option<Value>,
    state: tauri::State<'_, NativeFoundation>,
) -> CommandEnvelope<foundation::sample_check::Response> {
    state.sample_checks.cancel(&state.commands, request)
}

fn install_safe_panic_hook() {
    static INSTALL: std::sync::Once = std::sync::Once::new();

    INSTALL.call_once(|| {
        std::panic::set_hook(Box::new(|_| {
            eprintln!("{SAFE_NATIVE_PANIC_MESSAGE}");
        }));
    });
}

// The media protocol serves audio subresources. It must never become a
// top-level document, even through a URL with a different port or host case.
fn allows_navigation(url: &tauri::Url) -> bool {
    use foundation::media_playback::{MEDIA_HOST, MEDIA_SCHEME};

    let host = url.host_str().unwrap_or_default().trim_end_matches('.');
    url.scheme() != MEDIA_SCHEME && !host.eq_ignore_ascii_case(MEDIA_HOST)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() -> tauri::Result<()> {
    install_safe_panic_hook();

    let builder = tauri::Builder::default();
    let builder = builder.plugin(
        tauri::plugin::Builder::<tauri::Wry>::new("media-navigation-guard")
            .on_navigation(|_, url| allows_navigation(url))
            .build(),
    );
    #[cfg(feature = "packaging-smoke")]
    let builder = builder.plugin(tauri_plugin_shell::init());
    let builder = builder.plugin(tauri_plugin_dialog::init());
    // Dedicated media protocol (issue #506): opaque per-session tokens
    // only, never paths. Requests bypass the command permission list, so
    // the handler carries its own session/origin authorization.
    let builder = builder.register_uri_scheme_protocol(
        foundation::media_playback::MEDIA_SCHEME,
        |context, request| {
            let app = context.app_handle();
            let (service, now_ms) = {
                let state = app.state::<NativeFoundation>();
                (state.media_playback.clone(), state.commands.now_millis())
            };
            foundation::media_playback::respond_to_protocol_request(
                &service,
                &request,
                now_ms,
                context.webview_label(),
            )
        },
    );

    let app = builder
        .setup(|app| {
            let capture_data_directory = std::env::var_os(CAPTURE_DATA_DIR_ENV);
            let capture_isolated = capture_data_directory.is_some();
            let platform_data_directory = app.path().app_local_data_dir()?;
            let data_directory =
                resolve_app_data_directory(platform_data_directory, capture_data_directory)?;
            let log_directory = if capture_isolated {
                Some(validate_capture_log_directory(&data_directory)?)
            } else {
                app.path().app_log_dir().ok()
            };

            #[cfg(feature = "packaging-smoke")]
            let smoke_configuration = SmokeConfiguration::from_environment();
            #[cfg(feature = "packaging-smoke")]
            let smoke_request = smoke_configuration.smoke_request;
            #[cfg(feature = "packaging-smoke")]
            let shutdown_diagnostics = smoke_configuration.shutdown_diagnostics;

            let foundation = NativeFoundation::new(
                log_directory,
                &data_directory,
                #[cfg(feature = "packaging-smoke")]
                shutdown_diagnostics,
            )
            .inspect_err(|error| {
                // StorageError is a closed set of fixed codes, without a raw
                // SQLite/io source, SQL statement, or filesystem path.
                eprintln!("{error}");
            })?;

            #[cfg(feature = "packaging-smoke")]
            let smoke = smoke_request.map(|request| {
                let storage = foundation
                    .preferences
                    .get_startup_view()
                    .map(|before| {
                        let after = match request.mode {
                            SmokeMode::Seed => foundation
                                .preferences
                                .set_startup_view(StartupView::Library)?,
                            SmokeMode::Verify | SmokeMode::ParserMissing => {
                                foundation.preferences.get_startup_view()?
                            }
                        };
                        if request.mode != SmokeMode::Seed
                            && before.startup_view != StartupView::Library
                        {
                            return Err(storage_failed());
                        }
                        let mut database = foundation
                            .preferences
                            .database
                            .lock()
                            .map_err(|_| storage_failed())?;
                        let stage = match request.mode {
                            SmokeMode::Seed => database
                                .create_workflow_stage("Smoke preservation stage")
                                .map_err(map_storage_error)?,
                            SmokeMode::Verify | SmokeMode::ParserMissing => database
                                .list_workflow_stages()
                                .map_err(map_storage_error)?
                                .into_iter()
                                .find(|stage| {
                                    stage.name == "Smoke preservation stage"
                                        && stage.built_in_key.is_none()
                                })
                                .ok_or_else(storage_failed)?,
                        };
                        Ok((before.startup_view, after.startup_view, stage.id))
                    })
                    .and_then(|value| value)
                    .map_err(|_| "storage_preservation_failed");
                (request, storage)
            });

            app.manage(foundation);

            #[cfg(feature = "scan-console")]
            app.state::<NativeFoundation>()
                .scan_console
                .initialize(app.handle().clone())
                .inspect_err(|error| {
                    // StorageError is a closed set of fixed codes, without a raw
                    // SQLite/io source, SQL statement, or filesystem path.
                    eprintln!("{error}");
                })?;

            #[cfg(feature = "packaging-smoke")]
            if let Some((request, storage)) = smoke {
                foundation::packaging_smoke::schedule(app.handle().clone(), request, storage);
            }
            #[cfg(feature = "analysis-jobs")]
            app.state::<NativeFoundation>()
                .analysis
                .start(&std::env::current_exe().map_err(|_| StorageError::Io)?)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_health,
            get_startup_view,
            set_startup_view,
            create_backup_now,
            list_scan_roots,
            add_scan_root,
            remove_scan_root,
            pick_scan_root,
            set_scan_root_display_name,
            set_scan_root_enabled,
            scan_now,
            cancel_scan,
            retry_scan,
            list_scan_statuses,
            get_library_page,
            get_project_details,
            get_plugin_explorer,
            get_plugin_inventory,
            refresh_plugin_inventory,
            cancel_plugin_inventory_refresh,
            clear_plugin_inventory,
            add_plugin_search_folder,
            remove_plugin_search_folder,
            request_project_analysis,
            check_saved_samples,
            cancel_sample_check,
            enumerate_exports,
            list_export_candidates,
            recompute_export_associations,
            list_export_associations,
            confirm_export_association,
            reject_export_association,
            associate_export_manually,
            reconfirm_replaced_export,
            remove_export_association,
            grant_scan_root_media_read,
            revoke_scan_root_media_read,
            create_export_playback_session,
            stop_export_playback_session,
            get_scan_console_state,
            get_board,
            create_release,
            rename_release,
            archive_release,
            delete_release,
            list_releases,
            add_project_to_release,
            remove_release_membership,
            reorder_release_tracks,
            list_release_tracks,
            list_project_releases,
            get_project_version_picks,
            set_project_version_picks,
            set_release_track_version,
            branch_release_version,
            list_release_track_versions,
            set_release_audio_requirement,
            undo_remove_release_membership,
            pick_release_cover,
            remove_release_cover,
            get_release_cover_thumbnail,
            list_release_track_audio,
            get_project_genre,
            set_manual_genres,
            set_project_archived,
            get_project_detail,
            set_board_stage,
            set_board_progress,
            get_project_note,
            set_project_note,
            get_project_note_history,
            restore_project_note_revision,
            get_journal,
            create_journal_entry,
            update_journal_entry,
            get_journal_history,
            delete_journal_entry,
            restore_journal_entry,
            purge_journal_entry,
            remove_journal_revision,
            list_project_tasks,
            add_project_task,
            update_project_task,
            set_task_completed,
            delete_project_task,
            reorder_project_tasks,
            set_board_fields,
            set_board_tags,
            get_project_timeline,
            open_in_fl_studio,
            get_fl_studio_versions,
            open_containing_folder,
            create_board_stage,
            rename_board_stage,
            reorder_board_stages,
            delete_board_stage
        ])
        .build(tauri::generate_context!())?;
    app.run(|app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            app_handle.state::<NativeFoundation>().shutdown();
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use crate::foundation::{ErrorCode, LogSink};
    use serde_json::json;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    const PANIC_HOOK_PROBE: &str = "FRUITBOARD_SAFE_PANIC_HOOK_PROBE";
    static NEXT_STORAGE_TEST: AtomicU64 = AtomicU64::new(1);

    #[test]
    fn navigation_keeps_app_origins_available() {
        for address in [
            "http://tauri.localhost",
            "https://tauri.localhost",
            "tauri://localhost",
            "http://127.0.0.1:1420",
        ] {
            let url = tauri::Url::parse(address).expect("test URL should parse");
            assert!(allows_navigation(&url));
        }
    }

    #[test]
    fn navigation_blocks_media_origin_and_scheme() {
        let host = foundation::media_playback::MEDIA_HOST;
        let scheme = foundation::media_playback::MEDIA_SCHEME;
        for address in [
            format!("http://{host}/play"),
            format!("https://{}.:443/play", host.to_uppercase()),
            format!("http://{host}:1234/other"),
            format!("{scheme}://localhost/play"),
            format!("{scheme}:play"),
        ] {
            let url = tauri::Url::parse(&address).expect("test URL should parse");
            assert!(!allows_navigation(&url));
        }
    }

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let sequence = NEXT_STORAGE_TEST.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-command-storage-test-{}-{sequence}",
                std::process::id()
            ));
            fs::create_dir(&path).expect("test app-data directory should be created");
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

    fn test_preferences(directory: &TestDirectory) -> PreferencesService {
        PreferencesService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("test database should open"),
        )))
    }

    fn test_backup(directory: &TestDirectory) -> BackupService {
        BackupService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("test database should open"),
        )))
    }

    fn test_scan_roots(directory: &TestDirectory) -> ScanRootsService {
        ScanRootsService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("test database should open"),
        )))
    }

    fn test_runtime() -> (CommandRuntime, Arc<RecordingLogSink>) {
        let logs = Arc::new(RecordingLogSink::default());
        let log_sink: Arc<dyn LogSink> = logs.clone();
        (
            CommandRuntime::new(
                Arc::new(FakeClock::new(1_234)),
                Arc::new(FakeIdGenerator::new(1)),
                log_sink,
            ),
            logs,
        )
    }

    #[test]
    fn health_command_matches_the_client_envelope() {
        let (runtime, _) = test_runtime();
        let response = handle_get_app_health(
            &runtime,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );

        assert_eq!(
            serde_json::to_value(response).expect("health response should serialize"),
            json!({
                "status": "ok",
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "correlationId": "correlation_00000000000000000000000000000001",
                "data": {
                    "status": "ok",
                    "runtime": "desktop",
                    "version": env!("CARGO_PKG_VERSION"),
                    "mediaPlaybackAvailable": cfg!(feature = "media-playback"),
                },
            })
        );
    }

    #[test]
    fn safe_panic_hook_omits_the_panic_payload() {
        if std::env::var_os(PANIC_HOOK_PROBE).is_some() {
            install_safe_panic_hook();
            let outcome = std::panic::catch_unwind(|| {
                panic!("Bearer secret C:\\Users\\producer\\private.flp")
            });
            assert!(outcome.is_err());
            return;
        }

        let output = std::process::Command::new(
            std::env::current_exe().expect("the test executable should have a path"),
        )
        .args([
            "--exact",
            "tests::safe_panic_hook_omits_the_panic_payload",
            "--nocapture",
        ])
        .env(PANIC_HOOK_PROBE, "1")
        .output()
        .expect("the panic-hook probe should run");
        let combined = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        assert!(output.status.success(), "probe failed: {combined}");
        assert!(combined.contains(SAFE_NATIVE_PANIC_MESSAGE));
        assert!(!combined.contains("Bearer secret"));
        assert!(!combined.contains("private.flp"));
    }

    #[test]
    fn malformed_health_requests_fail_closed_without_logging_input() {
        let malformed = [
            None,
            Some(Value::Null),
            Some(json!({})),
            Some(json!({ "schemaVersion": 0 })),
            Some(json!({ "schemaVersion": 1, "extra": true })),
            Some(json!({
                "access_token": "secret",
                "path": "C:\\Users\\producer\\private.flp",
                "payload": [0, 1, 2, 3],
            })),
        ];

        for request in malformed {
            let (runtime, logs) = test_runtime();
            let response = handle_get_app_health(&runtime, request);
            let serialized = serde_json::to_value(response).expect("health error should serialize");

            assert_eq!(serialized["status"], "error");
            assert_eq!(serialized["error"]["code"], "invalid_request");
            assert_eq!(logs.events()[0].error_code, Some(ErrorCode::InvalidRequest));
            let events = logs.events();
            let diagnostic = events[0]
                .diagnostic
                .as_ref()
                .expect("rejected request should have a safe diagnostic");
            assert_eq!(diagnostic.as_str(), "request_schema_validation_failed");
        }
    }

    #[test]
    fn startup_view_commands_persist_through_a_database_restart() {
        let directory = TestDirectory::new();

        {
            let preferences = test_preferences(&directory);
            let (runtime, logs) = test_runtime();
            let response = handle_set_startup_view(
                &runtime,
                &preferences,
                Some(json!({
                    "schemaVersion": COMMAND_SCHEMA_VERSION,
                    "startupView": "library",
                })),
            );

            assert_eq!(
                serde_json::to_value(response).expect("set response should serialize"),
                json!({
                    "status": "ok",
                    "schemaVersion": COMMAND_SCHEMA_VERSION,
                    "correlationId": "correlation_00000000000000000000000000000001",
                    "data": { "startupView": "library" },
                })
            );
            assert_eq!(logs.events()[0].operation, "set_startup_view");
        }

        let preferences = PreferencesService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("test database should reopen"),
        )));
        let (runtime, logs) = test_runtime();
        let response = handle_get_startup_view(
            &runtime,
            &preferences,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );

        assert_eq!(
            serde_json::to_value(response).expect("get response should serialize"),
            json!({
                "status": "ok",
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "correlationId": "correlation_00000000000000000000000000000001",
                "data": { "startupView": "library" },
            })
        );
        assert_eq!(logs.events()[0].operation, "get_startup_view");
    }

    #[test]
    fn malformed_preference_requests_fail_closed_without_mutating_storage() {
        let directory = TestDirectory::new();
        let preferences = test_preferences(&directory);
        let malformed_set_requests = [
            None,
            Some(Value::Null),
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
            Some(json!({
                "schemaVersion": 0,
                "startupView": "library",
            })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "startupView": "private/path.flp",
            })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "startupView": "library",
                "extra": "Bearer secret",
            })),
        ];

        for request in malformed_set_requests {
            let (runtime, logs) = test_runtime();
            let response = handle_set_startup_view(&runtime, &preferences, request);
            let serialized =
                serde_json::to_value(response).expect("invalid response should serialize");

            assert_eq!(serialized["error"]["code"], "invalid_request");
            assert!(!serialized.to_string().contains("private/path.flp"));
            assert_eq!(logs.events()[0].operation, "set_startup_view");
            assert_eq!(
                logs.events()[0]
                    .diagnostic
                    .as_ref()
                    .map(|diagnostic| diagnostic.as_str()),
                Some("request_schema_validation_failed")
            );
        }

        let (runtime, _) = test_runtime();
        let invalid_get = handle_get_startup_view(
            &runtime,
            &preferences,
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "extra": true,
            })),
        );
        assert_eq!(
            serde_json::to_value(invalid_get).expect("invalid response should serialize")["error"]
                ["code"],
            "invalid_request"
        );
        assert_eq!(
            preferences
                .get_startup_view()
                .expect("preference should remain readable")
                .startup_view,
            StartupView::Home
        );
    }

    #[test]
    fn create_backup_now_command_creates_a_verified_restorable_backup() {
        let directory = TestDirectory::new();
        let backup = test_backup(&directory);
        let (runtime, logs) = test_runtime();
        let response = handle_create_backup_now(
            &runtime,
            &backup,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );
        let serialized = serde_json::to_value(response).expect("backup response should serialize");

        assert_eq!(serialized["status"], "ok");
        assert_eq!(
            serialized["schemaVersion"].as_u64(),
            Some(COMMAND_SCHEMA_VERSION)
        );
        assert_eq!(
            serialized["correlationId"],
            "correlation_00000000000000000000000000000001"
        );
        let backup_file_name = serialized["data"]["backupFileName"]
            .as_str()
            .expect("backup file name should be present");
        assert!(backup_file_name.ends_with(".backup.db"));
        assert!(!backup_file_name.contains(['/', '\\']));
        // Only the file name crosses IPC; the native directory never does.
        assert!(
            !serialized
                .to_string()
                .contains(&directory.path().to_string_lossy().replace('\\', "\\\\"))
        );
        assert_eq!(logs.events()[0].operation, "create_backup_now");

        let backup_path = directory
            .path()
            .join("storage/backups")
            .join(backup_file_name);
        assert!(backup_path.exists(), "finished backup should exist");
        let pending_left: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
            .expect("backups directory should exist")
            .flatten()
            .filter(|entry| entry.path().to_string_lossy().ends_with(".pending.db"))
            .collect();
        assert!(
            pending_left.is_empty(),
            "no pending backup may remain published"
        );

        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backup_path, recovered_directory.path())
            .expect("backup should restore into a fresh location");
        assert_eq!(
            recovered.startup_view().expect("recovered view"),
            StartupView::Home
        );
        assert!(
            backup_path.exists(),
            "restore must preserve the backup file"
        );
    }

    #[test]
    fn create_backup_now_also_carries_owned_cover_images() {
        let directory = TestDirectory::new();
        let backup = test_backup(&directory);
        // Seed one owned cover through the same database the service holds.
        const TINY_PNG: [u8; 68] = [
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00,
            0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78,
            0x9c, 0x63, 0x60, 0x00, 0x02, 0x00, 0x00, 0x05, 0x00, 0x01, 0x7a, 0x5e, 0xab, 0x3f,
            0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ];
        {
            let mut database = backup.database.lock().unwrap();
            let release = database
                .create_release("Covered", fruitboard_storage::ReleaseKind::Album, 100)
                .unwrap();
            database
                .set_release_cover_from_bytes(&release.id, &TINY_PNG, 110)
                .unwrap();
        }

        let (runtime, _) = test_runtime();
        let response = handle_create_backup_now(
            &runtime,
            &backup,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );
        let serialized = serde_json::to_value(response).expect("backup response should serialize");
        assert_eq!(serialized["status"], "ok");
        let backup_file_name = serialized["data"]["backupFileName"]
            .as_str()
            .expect("backup file name should be present");
        let stem = backup_file_name
            .strip_suffix(".backup.db")
            .expect("backup stem");
        let assets_dir = directory
            .path()
            .join("storage/backups")
            .join(format!("{stem}.assets"));
        assert!(
            assets_dir.join("manifest.json").is_file(),
            "asset manifest travels with the backup"
        );
        let image_files = fs::read_dir(&assets_dir)
            .unwrap()
            .flatten()
            .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "png"))
            .count();
        assert_eq!(image_files, 1, "the owned image travels, thumbnails do not");
    }

    #[test]
    fn malformed_backup_now_requests_fail_closed_without_creating_a_backup() {
        let directory = TestDirectory::new();
        let backup = test_backup(&directory);
        let malformed = [
            None,
            Some(Value::Null),
            Some(json!({})),
            Some(json!({ "schemaVersion": 0 })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "path": "C:\\Users\\producer\\private.flp",
            })),
        ];

        for request in malformed {
            let (runtime, logs) = test_runtime();
            let response = handle_create_backup_now(&runtime, &backup, request);
            let serialized =
                serde_json::to_value(response).expect("invalid response should serialize");

            assert_eq!(serialized["status"], "error");
            assert_eq!(serialized["error"]["code"], "invalid_request");
            assert!(!serialized.to_string().contains("private.flp"));
            assert_eq!(logs.events()[0].operation, "create_backup_now");
            assert_eq!(
                logs.events()[0]
                    .diagnostic
                    .as_ref()
                    .map(|diagnostic| diagnostic.as_str()),
                Some("request_schema_validation_failed")
            );
        }

        let backups_directory = directory.path().join("storage/backups");
        if backups_directory.exists() {
            assert_eq!(
                fs::read_dir(&backups_directory)
                    .expect("backups directory should list")
                    .count(),
                0,
                "malformed requests must not create backups"
            );
        }
    }

    #[test]
    fn storage_failures_map_to_fixed_user_and_diagnostic_codes() {
        let busy = map_storage_error(StorageError::Busy);
        assert_eq!(busy.user().code, ErrorCode::Unavailable);
        assert_eq!(busy.diagnostic().diagnostic_code.as_str(), "storage_busy");

        let conflict = map_storage_error(StorageError::Conflict);
        assert_eq!(conflict.user().code, ErrorCode::Conflict);
        assert_eq!(
            conflict.diagnostic().diagnostic_code.as_str(),
            "scan_root_conflict"
        );

        let missing = map_storage_error(StorageError::NotFound);
        assert_eq!(missing.user().code, ErrorCode::NotFound);
        assert_eq!(
            missing.diagnostic().diagnostic_code.as_str(),
            "unknown_scan_root"
        );

        for error in [
            StorageError::Io,
            StorageError::InvalidSchema,
            StorageError::Database(fruitboard_storage::DatabaseDetail::Sqlite(None)),
            StorageError::Database(fruitboard_storage::DatabaseDetail::Io(
                std::io::ErrorKind::PermissionDenied,
            )),
        ] {
            let mapped = map_storage_error(error);
            assert_eq!(mapped.user().code, ErrorCode::Internal);
            assert_eq!(
                mapped.diagnostic().diagnostic_code.as_str(),
                "storage_failed"
            );
        }

        let newer = map_storage_error(StorageError::NewerSchema);
        assert_eq!(newer.user().code, ErrorCode::Unsupported);
        assert!(!newer.user().retryable);
        assert_eq!(
            newer.diagnostic().diagnostic_code.as_str(),
            "storage_failed"
        );

        let migration = map_storage_error(StorageError::MigrationFailed);
        assert_eq!(migration.user().code, ErrorCode::Internal);
        assert!(!migration.user().retryable);
        assert_eq!(
            migration.diagnostic().diagnostic_code.as_str(),
            "storage_failed"
        );
    }

    fn test_root_directory(directory: &TestDirectory, name: &str) -> PathBuf {
        let path = directory.path().join(name);
        fs::create_dir(&path).expect("test scan root directory should exist");
        path
    }

    fn add_root_request(display_name: &str, path: &std::path::Path) -> Option<Value> {
        Some(json!({
            "schemaVersion": COMMAND_SCHEMA_VERSION,
            "displayName": display_name,
            "path": path.to_string_lossy(),
        }))
    }

    #[test]
    fn scan_root_commands_round_trip_and_persist_across_restart() {
        let directory = TestDirectory::new();
        let root_path = test_root_directory(&directory, "music");
        let root_id;

        {
            let scan_roots = test_scan_roots(&directory);
            let (runtime, logs) = test_runtime();
            let response =
                handle_add_scan_root(&runtime, &scan_roots, add_root_request("Music", &root_path));
            let serialized = serde_json::to_value(response).expect("add response should serialize");
            assert_eq!(serialized["status"], "ok");
            assert_eq!(serialized["data"]["displayName"], "Music");
            assert_eq!(logs.events()[0].operation, "add_scan_root");
            root_id = serialized["data"]["id"]
                .as_str()
                .expect("added root should have an id")
                .to_owned();

            let (runtime, _) = test_runtime();
            let listed = handle_list_scan_roots(
                &runtime,
                &scan_roots,
                Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
            );
            let serialized = serde_json::to_value(listed).expect("list response should serialize");
            assert_eq!(serialized["data"].as_array().expect("roots").len(), 1);
        }

        let scan_roots = ScanRootsService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("test database should reopen"),
        )));
        let (runtime, _) = test_runtime();
        let response = handle_remove_scan_root(
            &runtime,
            &scan_roots,
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": root_id,
            })),
        );
        let serialized = serde_json::to_value(response).expect("remove response should serialize");
        assert_eq!(serialized["status"], "ok");
        assert_eq!(serialized["data"]["id"], root_id);

        let (runtime, _) = test_runtime();
        let listed = handle_list_scan_roots(
            &runtime,
            &scan_roots,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );
        assert_eq!(
            serde_json::to_value(listed).expect("list response should serialize")["data"]
                .as_array()
                .expect("roots")
                .len(),
            0
        );
        // Removal drops configuration only; the source directory survives.
        assert!(root_path.is_dir());
    }

    #[test]
    fn scan_root_duplicates_overlaps_and_unknown_paths_fail_closed() {
        let directory = TestDirectory::new();
        let root_path = test_root_directory(&directory, "music");
        let child_path = root_path.join("sub");
        fs::create_dir(&child_path).expect("test child directory should exist");
        let scan_roots = test_scan_roots(&directory);
        let (runtime, _) = test_runtime();
        handle_add_scan_root(&runtime, &scan_roots, add_root_request("Music", &root_path));

        let duplicate = handle_add_scan_root(
            &test_runtime().0,
            &scan_roots,
            add_root_request("Music again", &root_path),
        );
        let serialized = serde_json::to_value(duplicate).expect("duplicate error should serialize");
        assert_eq!(serialized["status"], "error");
        assert_eq!(serialized["error"]["code"], "conflict");

        let child = handle_add_scan_root(
            &test_runtime().0,
            &scan_roots,
            add_root_request("Child", &child_path),
        );
        assert_eq!(
            serde_json::to_value(child).expect("overlap error should serialize")["error"]["code"],
            "conflict"
        );

        let missing = handle_add_scan_root(
            &test_runtime().0,
            &scan_roots,
            add_root_request("Missing", &directory.path().join("absent")),
        );
        let serialized = serde_json::to_value(missing).expect("missing error should serialize");
        assert_eq!(serialized["error"]["code"], "invalid_request");
        assert!(!serialized.to_string().contains("absent"));

        let file_path = directory.path().join("file.flp");
        fs::write(&file_path, b"placeholder").expect("test file should exist");
        let not_directory = handle_add_scan_root(
            &test_runtime().0,
            &scan_roots,
            add_root_request("File", &file_path),
        );
        assert_eq!(
            serde_json::to_value(not_directory).expect("file error should serialize")["error"]["code"],
            "invalid_request"
        );

        let unnamed = handle_add_scan_root(
            &test_runtime().0,
            &scan_roots,
            add_root_request("   ", &root_path),
        );
        assert_eq!(
            serde_json::to_value(unnamed).expect("name error should serialize")["error"]["code"],
            "invalid_request"
        );

        let unknown = handle_remove_scan_root(
            &test_runtime().0,
            &scan_roots,
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": "missing-root-id",
            })),
        );
        assert_eq!(
            serde_json::to_value(unknown).expect("unknown error should serialize")["error"]["code"],
            "not_found"
        );

        let malformed = [
            None,
            Some(Value::Null),
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "displayName": "Music",
                "path": root_path.to_string_lossy(),
                "extra": true,
            })),
        ];
        for request in malformed {
            let (runtime, logs) = test_runtime();
            let response = handle_add_scan_root(&runtime, &scan_roots, request);
            assert_eq!(
                serde_json::to_value(response).expect("error should serialize")["error"]["code"],
                "invalid_request"
            );
            assert_eq!(logs.events()[0].operation, "add_scan_root");
        }

        let (runtime, _) = test_runtime();
        let listed = handle_list_scan_roots(
            &runtime,
            &scan_roots,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );
        assert_eq!(
            serde_json::to_value(listed).expect("list should serialize")["data"]
                .as_array()
                .expect("roots")
                .len(),
            1
        );
    }

    #[test]
    fn roots_overlap_compares_separator_aware_paths() {
        assert!(roots_overlap("/media/music", "/media/music"));
        assert!(roots_overlap("/media/music", "/media/music/flp"));
        assert!(roots_overlap("/media/music/flp", "/media/music"));
        assert!(!roots_overlap("/media/music", "/media/music-backup"));
        assert!(!roots_overlap("/media/music", "/media/other"));
        assert!(roots_overlap("/media/music/", "/media/music/flp"));
        assert!(roots_overlap("/media/music", "/media/music/"));
        #[cfg(windows)]
        {
            assert!(roots_overlap(r"\\server\share", r"\\server\share\projects"));
            assert!(roots_overlap(r"\\server\share\projects", r"\\server\share"));
            assert!(!roots_overlap(r"\\server\share", r"\\server\other"));
        }
        let separator = std::path::MAIN_SEPARATOR;
        let root = separator.to_string();
        let child = format!("{separator}media");
        assert!(roots_overlap(&root, &child));
        assert!(roots_overlap(&child, &root));
        #[cfg(unix)]
        assert!(!roots_overlap(r"/tmp/a", r"/tmp/a\b"));
        #[cfg(windows)]
        {
            assert!(roots_overlap("C:\\Music", "c:\\music\\flp"));
            assert!(roots_overlap("C:\\Music", "C:\\MUSIC"));
            assert!(roots_overlap("C:\\", "C:\\Music"));
            assert!(roots_overlap("C:\\Music", "C:\\"));
            assert!(roots_overlap("C:\\Music\\", "C:\\Music\\flp"));
            assert!(!roots_overlap("C:\\Music", "D:\\Music"));
        }
    }

    #[test]
    fn pick_cancellation_returns_null_without_mutation_or_dialog_error() {
        let directory = TestDirectory::new();
        let scan_roots = test_scan_roots(&directory);

        let (runtime, logs) = test_runtime();
        let cancelled = handle_pick_scan_root(
            &runtime,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
            || Option::<String>::None,
        );
        let serialized = serde_json::to_value(cancelled).expect("cancel response should serialize");
        assert_eq!(serialized["status"], "ok");
        assert_eq!(serialized["data"]["selectedPath"], Value::Null);
        assert_eq!(logs.events()[0].operation, "pick_scan_root");
        assert!(scan_roots.list_scan_roots().unwrap().is_empty());

        let (runtime, _) = test_runtime();
        let picked = handle_pick_scan_root(
            &runtime,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
            || Some("C:\\Music".to_owned()),
        );
        assert_eq!(
            serde_json::to_value(picked).expect("pick response should serialize")["data"]["selectedPath"],
            "C:\\Music"
        );

        let called = std::cell::Cell::new(false);
        let (runtime, _) = test_runtime();
        let rejected = handle_pick_scan_root(&runtime, Some(json!({ "schemaVersion": 0 })), || {
            called.set(true);
            Option::<String>::None
        });
        assert_eq!(
            serde_json::to_value(rejected).expect("error should serialize")["error"]["code"],
            "invalid_request"
        );
        assert!(!called.get());
    }

    #[test]
    fn scan_root_display_names_reject_controls_and_oversized_input() {
        let directory = TestDirectory::new();
        let root_path = test_root_directory(&directory, "music");
        let scan_roots = test_scan_roots(&directory);
        let overlong = "x".repeat(MAX_SCAN_ROOT_DISPLAY_NAME_CHARS + 1);

        for invalid in [
            "Line\nBreak".to_owned(),
            "Tab\tName".to_owned(),
            "Nul\0Name".to_owned(),
            "Escape\u{1b}Name".to_owned(),
            overlong.clone(),
        ] {
            let (runtime, _) = test_runtime();
            let response = handle_add_scan_root(
                &runtime,
                &scan_roots,
                add_root_request(&invalid, &root_path),
            );
            assert_eq!(
                serde_json::to_value(response).expect("add error should serialize")["error"]["code"],
                "invalid_request",
                "accepted invalid display name {invalid:?}"
            );
        }
        assert!(
            scan_roots.list_scan_roots().unwrap().is_empty(),
            "rejected names must not be stored"
        );

        let max_name = "é".repeat(MAX_SCAN_ROOT_DISPLAY_NAME_CHARS);
        let padded = format!(" {max_name} ");
        let (runtime, _) = test_runtime();
        let added =
            handle_add_scan_root(&runtime, &scan_roots, add_root_request(&padded, &root_path));
        let serialized = serde_json::to_value(added).expect("add should serialize");
        assert_eq!(serialized["status"], "ok");
        assert_eq!(serialized["data"]["displayName"], max_name);
        let root_id = serialized["data"]["id"]
            .as_str()
            .expect("added root should have an id")
            .to_owned();

        for invalid in [
            "Line\nBreak".to_owned(),
            "Carriage\rReturn".to_owned(),
            "Nul\0Name".to_owned(),
            overlong,
        ] {
            let (runtime, _) = test_runtime();
            let response = handle_set_scan_root_display_name(
                &runtime,
                &scan_roots,
                Some(json!({
                    "schemaVersion": COMMAND_SCHEMA_VERSION,
                    "id": root_id,
                    "displayName": invalid,
                })),
            );
            assert_eq!(
                serde_json::to_value(response).expect("rename error should serialize")["error"]["code"],
                "invalid_request",
                "accepted invalid rename {invalid:?}"
            );
        }

        let listed = scan_roots.list_scan_roots().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].display_name, max_name);
    }

    #[test]
    fn scan_root_settings_round_trip_and_persist_across_restart() {
        let directory = TestDirectory::new();
        let root_path = test_root_directory(&directory, "music");
        let root_id;

        {
            let scan_roots = test_scan_roots(&directory);
            let (runtime, _) = test_runtime();
            let added =
                handle_add_scan_root(&runtime, &scan_roots, add_root_request("Music", &root_path));
            root_id = serde_json::to_value(added).expect("add should serialize")["data"]["id"]
                .as_str()
                .expect("added root should have an id")
                .to_owned();

            let (runtime, logs) = test_runtime();
            let renamed = handle_set_scan_root_display_name(
                &runtime,
                &scan_roots,
                Some(json!({
                    "schemaVersion": COMMAND_SCHEMA_VERSION,
                    "id": root_id,
                    "displayName": "Released Music",
                })),
            );
            let serialized = serde_json::to_value(renamed).expect("rename should serialize");
            assert_eq!(serialized["status"], "ok");
            assert_eq!(serialized["data"]["displayName"], "Released Music");
            assert_eq!(logs.events()[0].operation, "set_scan_root_display_name");

            let (runtime, logs) = test_runtime();
            let disabled = handle_set_scan_root_enabled(
                &runtime,
                &scan_roots,
                Some(json!({
                    "schemaVersion": COMMAND_SCHEMA_VERSION,
                    "id": root_id,
                    "enabled": false,
                })),
            );
            let serialized = serde_json::to_value(disabled).expect("disable should serialize");
            assert_eq!(serialized["data"]["enabled"], false);
            assert_eq!(logs.events()[0].operation, "set_scan_root_enabled");
        }

        let scan_roots = ScanRootsService::new(Arc::new(Mutex::new(
            Database::open(directory.path()).expect("test database should reopen"),
        )));
        let (runtime, _) = test_runtime();
        let listed = handle_list_scan_roots(
            &runtime,
            &scan_roots,
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
        );
        let roots = serde_json::to_value(listed).expect("list should serialize")["data"]
            .as_array()
            .expect("roots")
            .clone();
        assert_eq!(roots.len(), 1);
        assert_eq!(roots[0]["displayName"], "Released Music");
        assert_eq!(roots[0]["enabled"], false);
    }

    #[test]
    fn scan_root_settings_reject_malformed_and_unknown_requests() {
        let directory = TestDirectory::new();
        let root_path = test_root_directory(&directory, "music");
        let scan_roots = test_scan_roots(&directory);
        let (runtime, _) = test_runtime();
        handle_add_scan_root(&runtime, &scan_roots, add_root_request("Music", &root_path));

        let malformed_names = [
            None,
            Some(Value::Null),
            Some(json!({ "schemaVersion": COMMAND_SCHEMA_VERSION })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": "missing-root-id",
                "displayName": "Name",
            })),
            Some(json!({
                "schemaVersion": 0,
                "id": "missing-root-id",
                "displayName": "Name",
            })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": "",
                "displayName": "Name",
            })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": "missing-root-id",
                "displayName": "   ",
            })),
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": "missing-root-id",
                "displayName": "Name",
                "extra": true,
            })),
        ];
        for request in malformed_names {
            let (runtime, _) = test_runtime();
            let response = handle_set_scan_root_display_name(&runtime, &scan_roots, request);
            let serialized = serde_json::to_value(response).expect("error should serialize");
            assert_eq!(serialized["status"], "error");
            assert!(
                ["invalid_request", "not_found"]
                    .contains(&serialized["error"]["code"].as_str().expect("error code"))
            );
            assert!(
                !serialized.to_string().contains("missing-root-id")
                    || serialized["error"]["code"] == "not_found"
            );
        }

        let (runtime, _) = test_runtime();
        let toggled = handle_set_scan_root_enabled(
            &runtime,
            &scan_roots,
            Some(json!({
                "schemaVersion": COMMAND_SCHEMA_VERSION,
                "id": "missing-root-id",
                "enabled": false,
            })),
        );
        assert_eq!(
            serde_json::to_value(toggled).expect("error should serialize")["error"]["code"],
            "not_found"
        );
    }
}
