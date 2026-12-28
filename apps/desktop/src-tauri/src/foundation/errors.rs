use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidRequest,
    Cancelled,
    NotFound,
    Conflict,
    Unavailable,
    Internal,
    /// Scan/Library console: the location could not be accessed.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    AccessDenied,
    /// Scan/Library console: the operation is not supported for this location.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    Unsupported,
    /// Scan/Library console: the operation exceeded a resource limit.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    ResourceLimit,
    /// Library pages: the committed snapshot changed since the cursor.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    StaleCursor,
    /// Library pages: the cursor or snapshot token is malformed or wrong-root.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    InvalidCursor,
}

impl ErrorCode {
    fn user_message(self) -> &'static str {
        match self {
            Self::InvalidRequest => "The request was not valid.",
            Self::Cancelled => "The operation was cancelled.",
            Self::NotFound => "The requested item is no longer available.",
            Self::Conflict => "The request could not be completed because its state changed.",
            Self::Unavailable => "The requested service is temporarily unavailable.",
            Self::Internal => "Fruitboard could not complete the request.",
            Self::AccessDenied => "The requested location could not be accessed.",
            Self::Unsupported => "The requested operation is not supported for this location.",
            Self::ResourceLimit => "The operation exceeded a resource limit.",
            Self::StaleCursor => "The list changed; start again from the first page.",
            Self::InvalidCursor => "The page continuation is not valid; start from the first page.",
        }
    }

    fn retryable(self) -> bool {
        matches!(self, Self::Conflict | Self::Unavailable)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DiagnosticCode {
    CommandPanicked,
    RequestSchemaValidationFailed,
    StorageBusy,
    StorageFailed,
    ScanRootConflict,
    UnknownScanRoot,
    /// The scan console is compiled out (feature disabled); every console
    /// command returns the fixed unavailable envelope.
    #[cfg_attr(feature = "scan-console", allow(dead_code))]
    ScanConsoleDisabled,
    /// The scan request conflicted with durable queue state.
    ScanJobConflict,
    /// A cancel/retry referenced an unknown job.
    UnknownScanJob,
    /// A library cursor/snapshot token is malformed or wrong-root.
    InvalidLibraryCursor,
    /// A library cursor/snapshot refers to a replaced committed snapshot.
    StaleLibraryCursor,
    /// An open action named a project location the database cannot resolve.
    UnknownProjectLocation,
    /// The resolved project file no longer exists at its stored location.
    ProjectFileMissing,
    /// The resolved path is outside its authorized root or is a link/reparse.
    ProjectPathNotAuthorized,
    /// The displayed fingerprint no longer matches the stored project source.
    ProjectSourceChanged,
    /// No usable FL Studio association exists for `.flp` files.
    FlStudioAssociationMissing,
    /// The fixed OS program for an open action could not be started.
    OsOpenFailed,
    /// Open actions are not implemented for this operating system.
    #[cfg_attr(windows, allow(dead_code))]
    OpenActionUnsupportedPlatform,
    /// The scan-console poll-loop thread panicked and was contained; the
    /// host stopped claiming work.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    ScanConsoleThreadPanicked,
    /// A scan command arrived after the process-local scan host had stopped.
    #[cfg_attr(not(feature = "scan-console"), allow(dead_code))]
    ScanConsoleStopped,
    /// The watcher supervisor thread panicked and was contained; the host
    /// stopped claiming work.
    #[cfg_attr(not(all(feature = "scan-console", windows)), allow(dead_code))]
    WatcherSupervisorThreadPanicked,
    /// A board stage reference does not exist.
    UnknownBoardStage,
    /// A board project reference does not exist.
    UnknownBoardProject,
    /// A board task reference does not exist.
    UnknownBoardTask,
    /// A board stage deletion was rejected because projects still reference
    /// the stage and no replacement stage was supplied.
    BoardStageInUse,
    /// A board stage configuration conflicted with the current stage set
    /// (for example deleting the last stage or a stale reorder list).
    BoardStageConflict,
    /// A release or logical project referenced by a release command is unknown.
    UnknownRelease,
    /// Release membership was duplicated or a reorder did not match its live tracks.
    ReleaseConflict,
    /// A picked cover image is not a supported or decodable JPEG/PNG/WebP.
    CoverImageUnsupported,
    /// A picked cover image exceeded the byte or pixel safety bounds.
    CoverImageTooLarge,
    /// A logical project referenced by a Genre command is unknown.
    UnknownGenreProject,
    /// A manual Genre write conflicted with the stored choices or bounds.
    GenreConflict,
    /// A journal entry reference does not exist.
    UnknownJournalEntry,
    /// A journal action conflicted with the entry's current state (for example
    /// editing a deleted entry, purging an active entry, or removing the
    /// current revision).
    JournalEntryConflict,
    /// A project note revision snapshot does not exist.
    UnknownProjectNoteRevision,
    /// A project note save, clear, or restore carried a stale base revision.
    ProjectNoteRevisionConflict,
    /// Export enumeration commands are compiled out in default builds.
    #[cfg_attr(feature = "media-enumeration", allow(dead_code))]
    MediaEnumerationDisabled,
    /// Another bounded export enumeration is already running.
    #[cfg_attr(not(feature = "media-enumeration"), allow(dead_code))]
    MediaEnumerationBusy,
    /// The root is missing, disabled, or not a qualified local NTFS root.
    #[cfg_attr(not(feature = "media-enumeration"), allow(dead_code))]
    MediaRootNotAuthorized,
    /// An export candidate page cursor is malformed or wrong-root.
    #[cfg_attr(not(feature = "media-enumeration"), allow(dead_code))]
    MediaInvalidCursor,
    /// Export enumeration state changed or an observation conflicted.
    #[cfg_attr(not(feature = "media-enumeration"), allow(dead_code))]
    MediaEnumerationConflict,
    /// Export matcher commands are compiled out in default builds.
    #[cfg_attr(feature = "export-matcher", allow(dead_code))]
    ExportMatcherDisabled,
    /// Another bounded export matcher pass is already running.
    #[cfg_attr(not(feature = "export-matcher"), allow(dead_code))]
    ExportMatcherBusy,
    /// Export matcher state changed or an observation conflicted.
    #[cfg_attr(not(feature = "export-matcher"), allow(dead_code))]
    ExportMatcherConflict,
    /// An association page cursor is malformed or invalid.
    #[cfg_attr(not(feature = "export-matcher"), allow(dead_code))]
    ExportMatcherInvalidCursor,
    /// An explicit association decision references an unknown association.
    #[cfg_attr(not(feature = "export-matcher"), allow(dead_code))]
    ExportAssociationNotFound,
    /// An explicit association decision conflicted with changed state,
    /// identity/fingerprint, or an ineligible replacement.
    #[cfg_attr(not(feature = "export-matcher"), allow(dead_code))]
    ExportAssociationConflict,
    /// Media playback commands are compiled out in default builds.
    #[cfg_attr(feature = "media-playback", allow(dead_code))]
    MediaPlaybackDisabled,
    /// The root has no explicit media-read grant (A1).
    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    MediaReadGrantRequired,
    /// The association gate does not permit playback right now.
    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    MediaNotConfirmed,
    /// The displayed fingerprint no longer matches the stored source.
    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    MediaSourceChanged,
    /// The file content does not match the supported WAV/MP3/FLAC matrix.
    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    MediaFormatUnsupported,
    /// The export exceeds the supported playback size bound.
    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    MediaFileTooLarge,
    /// The native media authority refused the resolved file.
    #[cfg_attr(not(feature = "media-playback"), allow(dead_code))]
    MediaAuthorityRefused,
    /// Installed-plugin inventory commands are compiled out in default builds.
    #[cfg_attr(feature = "plugin-inventory", allow(dead_code))]
    PluginInventoryDisabled,
    /// One bounded inventory refresh worker is already active.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryBusy,
    /// An inventory page cursor is malformed or bound to another query.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryInvalidCursor,
    /// An inventory cursor refers to a replaced committed generation.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryStaleCursor,
    /// An inventory root or artifact identity was not found.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryNotFound,
    /// A cancel named no matching active inventory refresh request.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryUnknownRefresh,
    /// An inventory folder configuration or refresh request conflicted.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryConflict,
    /// A selected plugin folder could not be validated, canonicalized, or stored.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryFolderUnavailable,
    /// The bounded inventory worker could not start or stopped unexpectedly.
    #[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
    PluginInventoryWorkerFailed,
    #[allow(
        dead_code,
        reason = "reserved for adapters added after the command foundation"
    )]
    UnexpectedFailure,
}

impl DiagnosticCode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::CommandPanicked => "command_panicked",
            Self::RequestSchemaValidationFailed => "request_schema_validation_failed",
            Self::StorageBusy => "storage_busy",
            Self::StorageFailed => "storage_failed",
            Self::ScanRootConflict => "scan_root_conflict",
            Self::UnknownScanRoot => "unknown_scan_root",
            Self::ScanConsoleDisabled => "scan_console_disabled",
            Self::ScanJobConflict => "scan_job_conflict",
            Self::UnknownScanJob => "unknown_scan_job",
            Self::InvalidLibraryCursor => "invalid_library_cursor",
            Self::StaleLibraryCursor => "stale_library_cursor",
            Self::UnknownProjectLocation => "unknown_project_location",
            Self::ProjectFileMissing => "project_file_missing",
            Self::ProjectPathNotAuthorized => "project_path_not_authorized",
            Self::ProjectSourceChanged => "project_source_changed",
            Self::FlStudioAssociationMissing => "fl_studio_association_missing",
            Self::OsOpenFailed => "os_open_failed",
            Self::OpenActionUnsupportedPlatform => "open_action_unsupported_platform",
            Self::ScanConsoleThreadPanicked => "scan_console_thread_panicked",
            Self::ScanConsoleStopped => "scan_console_stopped",
            Self::UnknownBoardStage => "unknown_board_stage",
            Self::UnknownBoardProject => "unknown_board_project",
            Self::UnknownBoardTask => "unknown_board_task",
            Self::BoardStageInUse => "board_stage_in_use",
            Self::BoardStageConflict => "board_stage_conflict",
            Self::UnknownRelease => "unknown_release",
            Self::ReleaseConflict => "release_conflict",
            Self::CoverImageUnsupported => "cover_image_unsupported",
            Self::CoverImageTooLarge => "cover_image_too_large",
            Self::UnknownGenreProject => "unknown_genre_project",
            Self::GenreConflict => "genre_conflict",
            Self::UnknownJournalEntry => "unknown_journal_entry",
            Self::JournalEntryConflict => "journal_entry_conflict",
            Self::UnknownProjectNoteRevision => "unknown_project_note_revision",
            Self::ProjectNoteRevisionConflict => "project_note_revision_conflict",
            Self::WatcherSupervisorThreadPanicked => "watcher_supervisor_thread_panicked",
            Self::MediaEnumerationDisabled => "media_enumeration_disabled",
            Self::MediaEnumerationBusy => "media_enumeration_busy",
            Self::MediaRootNotAuthorized => "media_root_not_authorized",
            Self::MediaInvalidCursor => "media_invalid_cursor",
            Self::MediaEnumerationConflict => "media_enumeration_conflict",
            Self::ExportMatcherDisabled => "export_matcher_disabled",
            Self::ExportMatcherBusy => "export_matcher_busy",
            Self::ExportMatcherConflict => "export_matcher_conflict",
            Self::ExportMatcherInvalidCursor => "export_matcher_invalid_cursor",
            Self::ExportAssociationNotFound => "export_association_not_found",
            Self::ExportAssociationConflict => "export_association_conflict",
            Self::MediaPlaybackDisabled => "media_playback_disabled",
            Self::MediaReadGrantRequired => "media_read_grant_required",
            Self::MediaNotConfirmed => "media_not_confirmed",
            Self::MediaSourceChanged => "media_source_changed",
            Self::MediaFormatUnsupported => "media_format_unsupported",
            Self::MediaFileTooLarge => "media_file_too_large",
            Self::MediaAuthorityRefused => "media_authority_refused",
            Self::PluginInventoryDisabled => "plugin_inventory_disabled",
            Self::PluginInventoryBusy => "plugin_inventory_busy",
            Self::PluginInventoryInvalidCursor => "plugin_inventory_invalid_cursor",
            Self::PluginInventoryStaleCursor => "plugin_inventory_stale_cursor",
            Self::PluginInventoryNotFound => "plugin_inventory_not_found",
            Self::PluginInventoryUnknownRefresh => "plugin_inventory_unknown_refresh",
            Self::PluginInventoryConflict => "plugin_inventory_conflict",
            Self::PluginInventoryFolderUnavailable => "plugin_inventory_folder_unavailable",
            Self::PluginInventoryWorkerFailed => "plugin_inventory_worker_failed",
            Self::UnexpectedFailure => "unexpected_failure",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserFacingError {
    pub code: ErrorCode,
    pub message: &'static str,
    pub retryable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticError {
    pub code: ErrorCode,
    pub diagnostic_code: DiagnosticCode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppError {
    user: UserFacingError,
    diagnostic: DiagnosticError,
}

impl AppError {
    pub(crate) fn new(code: ErrorCode, diagnostic_code: DiagnosticCode) -> Self {
        Self {
            user: UserFacingError {
                code,
                message: code.user_message(),
                retryable: code.retryable(),
            },
            diagnostic: DiagnosticError {
                code,
                diagnostic_code,
            },
        }
    }

    pub(crate) fn invalid_request(diagnostic_code: DiagnosticCode) -> Self {
        Self::new(ErrorCode::InvalidRequest, diagnostic_code)
    }

    #[allow(
        dead_code,
        reason = "the first fallible product adapter lands after this foundation"
    )]
    pub(crate) fn unknown<Source>(_source: Source) -> Self {
        Self::new(ErrorCode::Internal, DiagnosticCode::UnexpectedFailure)
    }

    pub(crate) fn command_panicked() -> Self {
        Self::new(ErrorCode::Internal, DiagnosticCode::CommandPanicked)
    }

    pub fn user(&self) -> &UserFacingError {
        &self.user
    }

    pub fn diagnostic(&self) -> &DiagnosticError {
        &self.diagnostic
    }

    pub fn into_user(self) -> UserFacingError {
        self.user
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::FakeError;
    use serde_json::json;

    #[test]
    fn stable_error_catalog_serializes_exactly() {
        let expected = [
            (
                ErrorCode::InvalidRequest,
                "invalid_request",
                "The request was not valid.",
                false,
            ),
            (
                ErrorCode::Cancelled,
                "cancelled",
                "The operation was cancelled.",
                false,
            ),
            (
                ErrorCode::NotFound,
                "not_found",
                "The requested item is no longer available.",
                false,
            ),
            (
                ErrorCode::Conflict,
                "conflict",
                "The request could not be completed because its state changed.",
                true,
            ),
            (
                ErrorCode::Unavailable,
                "unavailable",
                "The requested service is temporarily unavailable.",
                true,
            ),
            (
                ErrorCode::Internal,
                "internal",
                "Fruitboard could not complete the request.",
                false,
            ),
            (
                ErrorCode::AccessDenied,
                "access_denied",
                "The requested location could not be accessed.",
                false,
            ),
            (
                ErrorCode::Unsupported,
                "unsupported",
                "The requested operation is not supported for this location.",
                false,
            ),
            (
                ErrorCode::ResourceLimit,
                "resource_limit",
                "The operation exceeded a resource limit.",
                false,
            ),
            (
                ErrorCode::StaleCursor,
                "stale_cursor",
                "The list changed; start again from the first page.",
                false,
            ),
            (
                ErrorCode::InvalidCursor,
                "invalid_cursor",
                "The page continuation is not valid; start from the first page.",
                false,
            ),
        ];

        for (code, serialized_code, message, retryable) in expected {
            let error = AppError::new(code, DiagnosticCode::UnexpectedFailure);

            assert_eq!(
                serde_json::to_value(error.user()).expect("user error should serialize"),
                json!({
                    "code": serialized_code,
                    "message": message,
                    "retryable": retryable,
                })
            );
        }
    }

    #[test]
    fn user_error_serialization_excludes_diagnostics() {
        let error = AppError::new(ErrorCode::Unavailable, DiagnosticCode::UnexpectedFailure);

        assert_eq!(
            serde_json::to_value(error.user()).expect("user error should serialize"),
            json!({
                "code": "unavailable",
                "message": "The requested service is temporarily unavailable.",
                "retryable": true,
            })
        );
    }

    #[test]
    fn unknown_errors_map_to_the_stable_internal_code() {
        let error = AppError::unknown(FakeError::new("unexpected adapter failure"));

        assert_eq!(error.user().code, ErrorCode::Internal);
        assert_eq!(
            error.user().message,
            "Fruitboard could not complete the request."
        );
        assert_eq!(
            error.diagnostic().diagnostic_code,
            DiagnosticCode::UnexpectedFailure
        );
        assert_ne!(
            error.diagnostic().diagnostic_code.as_str(),
            "unexpected adapter failure"
        );
    }
}
