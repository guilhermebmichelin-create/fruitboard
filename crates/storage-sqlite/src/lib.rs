//! Native-only SQLite ownership. No connection, SQL executor, or path is sent to IPC.
mod activity;
#[cfg(feature = "analysis-jobs")]
mod analysis;
mod associations;
mod error;
#[cfg(feature = "analysis-jobs")]
pub use analysis::{
    AnalysisCursor, AnalysisFailure, AnalysisLease, AnalysisRequest, AnalysisRequestBlock,
    AnalysisRequestOutcome, AnalysisSource, AnalysisState, AnalysisStatus, MAX_ANALYSIS_BATCH,
};
mod execution;
mod exports;
mod files;
mod genre;
#[cfg(feature = "parser-metadata")]
mod metadata;
mod migrations;
#[cfg(feature = "parser-metadata")]
pub use metadata::{
    MAX_METADATA_JSON_BYTES, MAX_METADATA_PAGE_SIZE, MetadataCursor, MetadataInput,
    MetadataOutcome, MetadataPage, MetadataSnapshot, MetadataSnapshotHeader, MetadataSource,
    decode_metadata_payload,
};
mod board;
#[cfg(feature = "parser-metadata")]
mod plugin_explorer;
mod plugin_inventory;
pub use activity::{
    ActivityActor, ActivityCursor, ActivityEvent, ActivityEventType, ActivityPage,
    MAX_ACTIVITY_PAGE_SIZE, MAX_ACTIVITY_PAYLOAD_BYTES,
};
pub use associations::{
    CURRENT_EXPORT_MATCH_ALGORITHM_VERSION, ExportAssociationApplySummary,
    ExportAssociationDecisionProjection, ExportAssociationDecisionRecord, ExportAssociationOrigin,
    ExportAssociationPage, ExportAssociationPlaybackGate, ExportAssociationReplacement,
    ExportAssociationState, ExportAssociationSuggestion, ExportAssociationSummary,
    ExportPlaybackSubject, MANUAL_ASSOCIATION_ALGORITHM_VERSION,
    MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS, MAX_EXPORT_ASSOCIATION_DECISIONS,
    MAX_EXPORT_ASSOCIATION_PAGE_SIZE, ManualDecisionAction, ManualDecisionProvenance,
    ManualDecisionSource, REPLACEMENT_RECONFIRMATION_ALGORITHM_VERSION,
};
pub use board::{
    ArchiveScope, BOARD_CARDS_PER_COLUMN_LIMIT, BOARD_STAGE_IDEA, BoardColumnCount, BoardEntry,
    BoardFieldUpdate, BoardFilters, BoardQuickFields, BoardRead, BoardScanFreshness,
    MAX_BOARD_STAGE_NAME_CHARS, MAX_BOARD_STAGES, MAX_PROJECT_NOTE_BODY_CHARS,
    MAX_PROJECT_NOTE_PLAIN_TEXT_CHARS, MAX_PROJECT_NOTE_REVISIONS_PER_READ,
    MAX_PROJECT_NOTE_TITLE_CHARS, MAX_TAGS_PER_FILE, PROJECT_NOTE_DOCUMENT_VERSION, ProjectNote,
    ProjectNoteHistory, ProjectNoteRevision, WorkflowStage, normalize_tag_name,
    note_search_fingerprint, parse_board_query, valid_note_search,
};
pub use fruitboard_export_matcher::{
    EXPORT_MATCH_ALGORITHM_VERSION, ExportMatcher, MatchAmbiguity, MatchEvidence,
    MatchEvidenceClause, MatchEvidenceCode, MatchLimits, MatchNameClassification, MatchOutcome,
    MatchPresentation, MatchReviewState,
};
pub use plugin_inventory::{
    MAX_PLUGIN_INVENTORY_ARTIFACTS, MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE,
    MAX_PLUGIN_INVENTORY_DISPLAY_BYTES, MAX_PLUGIN_INVENTORY_DISPLAY_UTF16,
    MAX_PLUGIN_INVENTORY_PAGE_SIZE, MAX_PLUGIN_INVENTORY_RELATIVE_PATH_UTF16,
    MAX_PLUGIN_INVENTORY_RESPONSE_BYTES, MAX_PLUGIN_INVENTORY_ROOT_PATH_UTF16,
    MAX_PLUGIN_INVENTORY_ROOTS, MAX_PLUGIN_INVENTORY_SUB_CATEGORIES,
    MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES, PLUGIN_INVENTORY_NORMALIZATION_VERSION,
    PLUGIN_INVENTORY_VERSION, PluginInventoryArtifactKind, PluginInventoryArtifactObservation,
    PluginInventoryArtifactSummary, PluginInventoryClassPage, PluginInventoryClassQuery,
    PluginInventoryClassView, PluginInventoryDeclaredClassObservation, PluginInventoryFileIdentity,
    PluginInventoryFormat, PluginInventoryKind, PluginInventoryMetadataStatus,
    PluginInventoryModuleInfoSource, PluginInventoryOutcome, PluginInventoryOutcomeInput,
    PluginInventoryPage, PluginInventoryPresence, PluginInventoryQuery, PluginInventoryReasonCode,
    PluginInventoryRefreshCommit, PluginInventoryRefreshCommitResult, PluginInventoryRefreshCounts,
    PluginInventoryRefreshSummary, PluginInventoryRootObservation, PluginInventoryRootSourceKind,
    PluginInventoryRootStatus, PluginInventoryRootSummary, PluginInventoryUserFolder,
    PluginInventoryVerification,
};
mod journal;
mod media;
pub use journal::{
    JOURNAL_DOCUMENT_VERSION, JournalEntry, JournalHistory, JournalList, JournalRevision,
    MAX_JOURNAL_BODY_CHARS, MAX_JOURNAL_ENTRIES_PER_LIST, MAX_JOURNAL_REVISIONS_PER_READ,
};
mod tasks;
pub use tasks::{
    MAX_PROJECT_TASK_NOTES_CHARS, MAX_PROJECT_TASK_TITLE_CHARS, MAX_PROJECT_TASKS_PER_FILE,
    ProjectTask, TaskList, TaskSummary,
};
mod publication;
mod releases;
mod saved_facts;
mod versions;
#[cfg(feature = "parser-metadata")]
pub use plugin_explorer::{
    ExplorerEntry, ExplorerMetadata, ExplorerRead, MAX_EXPLORER_ENTRIES, MAX_EXPLORER_INPUT_BYTES,
};

pub use error::{DatabaseDetail, Result, StorageError};
pub use execution::{
    DEFAULT_SCAN_MAX_ATTEMPTS, EnqueueResult, LeasedScan, MAX_RETENTION_ROWS_PER_PASS,
    MAX_TERMINAL_RUNS_PER_ROOT, RetentionOutcome, ScanJob, ScanJobState, ScanKind,
    ScanRetryCandidatePage, ScanRetryCursor, ScanRootExecution, ScanRootStatus, ScanRun,
    ScanRunFinalization, ScanRunOutcome, ScanRunState, ScanSession, TERMINAL_HISTORY_MAX_AGE_MS,
};
pub use exports::{
    ExportApplySummary, ExportCandidatePage, ExportCandidateSummary, ExportContentReadPolicy,
    ExportEnumerationFence, ExportFormat, ExportObservation, ExportPresence,
    ExportUnavailableOutcome, ExportUnavailableSummary, MAX_EXPORT_OBSERVATIONS_PER_APPLY,
    MAX_EXPORT_PAGE_SIZE,
};
use files::{Location, check_path, private_directory, private_file};
pub use genre::{MAX_GENRE_DISPLAY_CHARS, MAX_MANUAL_GENRES_PER_PROJECT, ProjectGenre};
use migrations::{MIGRATIONS, Migration};
pub use publication::{
    EncodedIdentity, FilePresence, LibraryCursor, LibraryPage, LibraryQuery, LibrarySnapshot,
    LibrarySort, LibraryView, MAX_LIBRARY_PAGE_SIZE, MAX_STAGED_BATCH_RECORDS,
    MAX_STAGED_PATH_BYTES, MAX_STAGED_RECORDS, PublishedLocation, SavedCompactFacts,
    ScanObservation, ScanPublication, ScanRootPublication, ScanStageState, ScanStaging,
};
pub use releases::{
    MAX_RELEASE_NOTES_UTF16_UNITS, MAX_RELEASE_PAGE_SIZE, MAX_RELEASE_TRACK_AUDIO_CANDIDATES,
    MAX_RELEASE_TRACKS, ProjectRelease, ProjectReleasePage, Release, ReleaseCompletionSummary,
    ReleaseKind, ReleaseListScope, ReleasePage, ReleaseTrack, ReleaseTrackAudioCandidate,
    ReleaseTrackAudioCandidates, ReleaseTrackList,
};
mod covers;
pub use covers::{
    AssetBackupInfo, AssetRestoreReport, CoverThumbnail, MAX_COVER_BYTES, MAX_COVER_DIMENSION,
    MAX_COVER_PIXELS, MAX_THUMBNAIL_CACHE_BYTES, MAX_THUMBNAIL_CACHE_ENTRIES, ReleaseCover,
};
use rusqlite::{
    Connection, OpenFlags, TransactionBehavior,
    backup::{Backup, StepResult},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::Duration;
pub use versions::{
    MAX_PROJECT_VERSION_IDS, ProjectVersionPicks, ReleaseTrackVersion, ReleaseTrackVersionList,
};

pub fn sqlite_version() -> &'static str {
    rusqlite::version()
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SqlitePolicy {
    minimum_wal_safe_version: String,
    approved_fixed_backports: Vec<String>,
}
#[derive(Deserialize)]
struct Policy {
    sqlite: SqlitePolicy,
}

fn parse_version(value: &str) -> Option<[u64; 3]> {
    let parts = value
        .split('.')
        .map(str::parse)
        .collect::<std::result::Result<Vec<u64>, _>>()
        .ok()?;
    parts.try_into().ok()
}

/// Validates one committed policy document. A malformed or incomplete policy
/// is a broken repository/build input, distinct from an embedded SQLite
/// runtime that is below the policy floor.
fn verify_policy(policy_json: &str) -> Result<()> {
    let policy: Policy =
        serde_json::from_str(policy_json).map_err(|_| StorageError::InvalidSchema)?;
    let current = parse_version(sqlite_version()).ok_or(StorageError::UnsupportedSqlite)?;
    let minimum = parse_version(&policy.sqlite.minimum_wal_safe_version)
        .ok_or(StorageError::InvalidSchema)?;
    if current >= minimum
        || policy
            .sqlite
            .approved_fixed_backports
            .iter()
            .any(|v| parse_version(v) == Some(current))
    {
        Ok(())
    } else {
        Err(StorageError::UnsupportedSqlite)
    }
}

/// Reads the same committed policy as the JavaScript verification gate.
pub fn verify_embedded_version() -> Result<()> {
    verify_policy(include_str!("../../../tools/toolchain-policy.json"))?;
    // SAFETY: The compile-option name is a static NUL-terminated C string.
    if unsafe { rusqlite::ffi::sqlite3_compileoption_used(c"ENABLE_FTS5".as_ptr()) } == 0 {
        return Err(StorageError::UnsupportedSqlite);
    }
    Ok(())
}

fn connect(path: &Path, read_only: bool) -> Result<Connection> {
    check_path(path)?;
    let flags = if read_only {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    } else {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    };
    let connection = Connection::open_with_flags(
        path,
        flags | OpenFlags::SQLITE_OPEN_NO_MUTEX | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )?;
    connection.busy_timeout(Duration::from_secs(2))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    connection.pragma_update(None, "trusted_schema", false)?;
    let journal: String = connection.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    if journal != "delete" {
        return Err(StorageError::UnsupportedJournal);
    }
    if !read_only {
        connection.pragma_update(None, "synchronous", "FULL")?;
    }
    publication::register_library_functions(&connection)?;
    Ok(connection)
}

fn copy_database(source: &Connection, destination: &mut Connection) -> Result<()> {
    let backup = Backup::new(source, destination)?;
    // This slice owns one connection and tiny data. A bounded single step avoids
    // an unbounded retry loop if another process holds SQLite locks. Only lock
    // contention is retryable; any other outcome means the copy did not finish.
    match backup.step(-1)? {
        StepResult::Done => Ok(()),
        StepResult::Busy | StepResult::Locked => Err(StorageError::Busy),
        _ => Err(StorageError::Io),
    }
}

fn read_startup_view(connection: &Connection) -> Result<StartupView> {
    let value: String = connection.query_row(
        "SELECT startup_view FROM app_settings WHERE singleton = 1",
        [],
        |row| row.get(0),
    )?;
    StartupView::parse(&value)
}

fn backup_into(connection: &Connection, directory: &Path) -> Result<PathBuf> {
    migrations::validate_integrity(connection)?;
    private_directory(directory)?;
    let stem = uuid::Uuid::now_v7();
    let pending = directory.join(format!("{stem}.pending.db"));
    let finished = directory.join(format!("{stem}.backup.db"));
    private_file(&pending, true)?;
    {
        let mut destination = connect(&pending, false)?;
        copy_database(connection, &mut destination)?;
        migrations::validate_integrity(&destination)?;
    }
    // Publish only a completed, checked backup; interrupted .pending files are
    // never candidates for recovery and are retained for explicit maintenance.
    std::fs::rename(&pending, &finished)?;
    Ok(finished)
}

/// The schema's UNIQUE constraint on `scan_root.canonical_path` is the
/// authoritative duplicate guard. A uniqueness failure is reported as a
/// conflict instead of letting an opaque database error escape.
fn scan_root_write_error(error: rusqlite::Error) -> StorageError {
    match error.sqlite_extended_error_code() {
        Some(
            rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE | rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY,
        ) => StorageError::Conflict,
        _ => error.into(),
    }
}

/// One native owner per application-data directory. Put this behind a Mutex
/// in the desktop host; SQL and connection access remain private to the crate.
pub struct Database {
    connection: Connection,
    location: Location,
    history_retention: execution::HistoryRetentionCursor,
}

impl Database {
    /// app_data is resolved by the native platform, never supplied by the renderer.
    pub fn open(app_data: &Path) -> Result<Self> {
        Self::open_with_migrations(app_data, MIGRATIONS)
    }

    fn open_with_migrations(app_data: &Path, migrations: &[Migration]) -> Result<Self> {
        verify_embedded_version()?;
        let location = Location::acquire(app_data)?;
        private_file(&location.database(), false)?;
        let mut connection = connect(&location.database(), false)?;
        let current = migrations::version(&connection, migrations)?;
        if current < migrations.len() {
            if current > 0 {
                backup_into(&connection, &location.directory.join("backups"))?;
            }
            migrations::apply(&mut connection, migrations)
                .map_err(|_| StorageError::MigrationFailed)?;
        }
        let database = Self {
            connection,
            location,
            history_retention: Default::default(),
        };
        database.startup_view()?;
        Ok(database)
    }

    pub fn schema_version(&self) -> Result<usize> {
        migrations::version(&self.connection, MIGRATIONS)
    }

    /// A consistent SQLite snapshot; returns a native-only location, not an IPC value.
    pub fn create_backup(&mut self) -> Result<PathBuf> {
        backup_into(&self.connection, &self.location.directory.join("backups"))
    }

    /// Restore into a fresh application-data location. The source database and
    /// backup are preserved, including when the original database is corrupt.
    /// The destination must contain neither the database nor its journal/WAL/SHM.
    /// Selecting/adopting that location belongs to a future native recovery UI.
    pub fn recover_to(backup: &Path, new_app_data: &Path) -> Result<Self> {
        verify_embedded_version()?;
        if !backup
            .file_name()
            .is_some_and(|name| name.to_string_lossy().ends_with(".backup.db"))
        {
            return Err(StorageError::InvalidBackup);
        }
        let source = connect(backup, true).map_err(|_| StorageError::InvalidBackup)?;
        migrations::validate_integrity(&source).map_err(|_| StorageError::InvalidBackup)?;
        if migrations::version(&source, MIGRATIONS).map_err(|_| StorageError::InvalidBackup)? == 0 {
            return Err(StorageError::InvalidBackup);
        }
        read_startup_view(&source).map_err(|_| StorageError::InvalidBackup)?;
        let location = Location::acquire(new_app_data)?;
        location.ensure_recovery_destination_empty()?;
        let pending = location
            .directory
            .join(format!("{}.recovery.pending.db", uuid::Uuid::now_v7()));
        private_file(&pending, true)?;
        let mut connection = connect(&pending, false)?;
        copy_database(&source, &mut connection)?;
        migrations::validate_integrity(&connection)?;
        if migrations::version(&connection, MIGRATIONS)? < MIGRATIONS.len() {
            migrations::apply(&mut connection, MIGRATIONS)
                .map_err(|_| StorageError::MigrationFailed)?;
        }
        execution::invalidate_inflight_after_recovery(&mut connection, execution::wall_clock_ms())?;
        drop(connection);
        std::fs::rename(&pending, location.database())?;
        let connection = connect(&location.database(), false)?;
        Ok(Self {
            connection,
            location,
            history_retention: Default::default(),
        })
    }

    // Repository operations added in #16 use this one atomic writer boundary.
    // No caller outside this crate can execute arbitrary SQL through it.
    fn transaction<T>(
        &mut self,
        operation: impl FnOnce(&rusqlite::Transaction<'_>) -> Result<T>,
    ) -> Result<T> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let result = operation(&transaction)?;
        transaction.commit()?;
        Ok(result)
    }

    pub fn startup_view(&self) -> Result<StartupView> {
        read_startup_view(&self.connection)
    }

    pub fn set_startup_view(&mut self, view: StartupView) -> Result<()> {
        self.transaction(|transaction| {
            let changed = transaction.execute(
                "UPDATE app_settings SET startup_view = ?1 WHERE singleton = 1",
                [view.as_str()],
            )?;
            if changed != 1 {
                return Err(StorageError::InvalidSchema);
            }
            Ok(())
        })
    }

    pub fn last_fl_studio_install_id(&self) -> Result<Option<String>> {
        self.connection
            .query_row(
                "SELECT last_fl_studio_install_id FROM app_settings WHERE singleton = 1",
                [],
                |row| row.get(0),
            )
            .map_err(Into::into)
    }

    pub fn set_last_fl_studio_install_id(&mut self, install_id: &str) -> Result<()> {
        if !valid_fl_studio_install_id(install_id) {
            return Err(StorageError::InvalidSchema);
        }
        self.transaction(|transaction| {
            let changed = transaction.execute(
                "UPDATE app_settings
                 SET last_fl_studio_install_id = ?1
                 WHERE singleton = 1",
                [install_id],
            )?;
            if changed != 1 {
                return Err(StorageError::InvalidSchema);
            }
            Ok(())
        })
    }

    pub fn list_scan_roots(&self) -> Result<Vec<ScanRoot>> {
        let mut statement = self.connection.prepare(
            "SELECT sr.id, sr.display_name, sr.canonical_path, sr.enabled,
                    sr.availability, sr.last_error_code, sr.mode, g.granted_at_ms
             FROM scan_root AS sr
             LEFT JOIN scan_root_media_grant AS g ON g.scan_root_id = sr.id
             ORDER BY sr.rowid",
        )?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, Option<i64>>(7)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(Self::scan_root_from_tuple).collect()
    }

    pub fn add_scan_root(&mut self, display_name: &str, canonical_path: &str) -> Result<ScanRoot> {
        self.add_scan_root_with_mode(display_name, canonical_path, ScanRootMode::LocalNtfs)
    }

    pub fn add_scan_root_with_mode(
        &mut self,
        display_name: &str,
        canonical_path: &str,
        mode: ScanRootMode,
    ) -> Result<ScanRoot> {
        if display_name.is_empty() || canonical_path.is_empty() {
            return Err(StorageError::InvalidSchema);
        }
        self.transaction(|transaction| {
            let root = ScanRoot {
                id: uuid::Uuid::now_v7().to_string(),
                display_name: display_name.to_owned(),
                canonical_path: canonical_path.to_owned(),
                mode,
                enabled: true,
                availability: ScanRootAvailability::Available,
                last_error_code: None,
                media_read_granted: false,
                media_read_granted_at_ms: None,
            };
            transaction
                .execute(
                    "INSERT INTO scan_root
                     (id, display_name, canonical_path, enabled, availability, last_error_code, mode)
                     VALUES (?1, ?2, ?3, 1, ?4, NULL, ?5)",
                    rusqlite::params![
                        &root.id,
                        &root.display_name,
                        &root.canonical_path,
                        root.availability.as_str(),
                        root.mode.as_str()
                    ],
                )
                .map_err(scan_root_write_error)?;
            Ok(root)
        })
    }
    pub(crate) fn validate_media_read_grant_timestamp(
        granted_at_ms: Option<i64>,
    ) -> Result<Option<i64>> {
        if granted_at_ms.is_some_and(|timestamp| timestamp <= 0) {
            return Err(StorageError::InvalidSchema);
        }
        Ok(granted_at_ms)
    }

    fn scan_root_from_tuple(
        row: (
            String,
            String,
            String,
            i64,
            String,
            Option<String>,
            String,
            Option<i64>,
        ),
    ) -> Result<ScanRoot> {
        let (
            id,
            display_name,
            canonical_path,
            enabled,
            availability,
            last_error_code,
            mode,
            media_read_granted_at_ms,
        ) = row;
        let media_read_granted_at_ms =
            Self::validate_media_read_grant_timestamp(media_read_granted_at_ms)?;
        Ok(ScanRoot {
            id,
            display_name,
            canonical_path,
            mode: ScanRootMode::parse(&mode)?,
            enabled: enabled == 1,
            availability: ScanRootAvailability::parse(&availability)?,
            last_error_code,
            media_read_granted: media_read_granted_at_ms.is_some(),
            media_read_granted_at_ms,
        })
    }

    fn select_scan_root(transaction: &rusqlite::Transaction<'_>, id: &str) -> Result<ScanRoot> {
        let row = transaction
            .query_row(
                "SELECT sr.id, sr.display_name, sr.canonical_path, sr.enabled,
                        sr.availability, sr.last_error_code, sr.mode, g.granted_at_ms
                 FROM scan_root AS sr
                 LEFT JOIN scan_root_media_grant AS g ON g.scan_root_id = sr.id
                 WHERE sr.id = ?1",
                [id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, i64>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, Option<String>>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, Option<i64>>(7)?,
                    ))
                },
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => StorageError::NotFound,
                _ => error.into(),
            })?;
        Self::scan_root_from_tuple(row)
    }

    pub fn set_scan_root_display_name(&mut self, id: &str, display_name: &str) -> Result<ScanRoot> {
        if display_name.is_empty() {
            return Err(StorageError::InvalidSchema);
        }
        self.transaction(|transaction| {
            let changed = transaction.execute(
                "UPDATE scan_root SET display_name = ?1 WHERE id = ?2",
                rusqlite::params![display_name, id],
            )?;
            if changed != 1 {
                return Err(StorageError::NotFound);
            }
            Self::select_scan_root(transaction, id)
        })
    }
}

fn valid_fl_studio_install_id(value: &str) -> bool {
    value.len() == 20
        && value.starts_with("fls-")
        && value[4..]
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StartupView {
    Home,
    Library,
    Board,
    Preferences,
}

impl StartupView {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "home" => Ok(Self::Home),
            "library" => Ok(Self::Library),
            "board" => Ok(Self::Board),
            "preferences" => Ok(Self::Preferences),
            _ => Err(StorageError::InvalidSchema),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Library => "library",
            Self::Board => "board",
            Self::Preferences => "preferences",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanRootAvailability {
    Available,
    Unavailable,
    Unknown,
}

impl ScanRootAvailability {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "available" => Ok(Self::Available),
            "unavailable" => Ok(Self::Unavailable),
            "unknown" => Ok(Self::Unknown),
            _ => Err(StorageError::InvalidSchema),
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            Self::Available => "available",
            Self::Unavailable => "unavailable",
            Self::Unknown => "unknown",
        }
    }
}

/// How the configured root is enumerated and reconciled. `DriveVirtual`
/// deliberately has weaker absence semantics: successful scans may update
/// observed files but never infer that unobserved files disappeared.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ScanRootMode {
    LocalNtfs,
    DriveVirtual,
}

impl ScanRootMode {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "local_ntfs" => Ok(Self::LocalNtfs),
            "drive_virtual" => Ok(Self::DriveVirtual),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    const fn as_str(self) -> &'static str {
        match self {
            Self::LocalNtfs => "local_ntfs",
            Self::DriveVirtual => "drive_virtual",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanRoot {
    pub id: String,
    pub display_name: String,
    pub canonical_path: String,
    pub mode: ScanRootMode,
    pub enabled: bool,
    pub availability: ScanRootAvailability,
    pub last_error_code: Option<String>,
    /// A1 (issue #506): explicit media-read authority is separate from
    /// scanner configuration. Existing roots have no grant until the owner
    /// records one; the grant has no effect while the root is disabled.
    pub media_read_granted: bool,
    pub media_read_granted_at_ms: Option<i64>,
}

#[cfg(test)]
mod tests;
