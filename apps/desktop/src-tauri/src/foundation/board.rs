//! Board workflow commands (migrations 012-014 slice: lanes, stage
//! configuration, and the persistent project note, plus the file-scoped
//! quick-fields cell in migration 017).
//!
//! The Board reuses the Library's committed read model (`file_location` +
//! `project_file` + current `metadata_snapshot`) and adds the manual
//! stage/progress cell. No second source is created: stage defaults to the idea
//! lane (stored as ideia), presence mirrors the Library, and missing files are
//! never hidden. The note commands read/write the one user-authored note per
//! project file; note text crosses only this typed boundary and is never
//! logged.

use super::scan_console::{CompactFactsResponse, to_compact_facts_response};
use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{
    BOARD_CARDS_PER_COLUMN_LIMIT, BoardEntry, BoardFieldUpdate, BoardFilters, BoardRead,
    BoardScanFreshness, Database, MAX_BOARD_STAGE_NAME_CHARS, MAX_BOARD_STAGES,
    MAX_PROJECT_NOTE_BODY_CHARS, MAX_PROJECT_NOTE_TITLE_CHARS, ProjectNote, ProjectNoteHistory,
    ProjectNoteRevision, StorageError, WorkflowStage, normalize_tag_name, parse_board_query,
    valid_note_search,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_BOARD_ID_BYTES: usize = 128;
const MAX_BOARD_FILTER_QUERY_CHARS: usize = 512;
const MAX_BOARD_FILTER_TERMS: usize = 32;
const MAX_BOARD_FILTER_VALUES: usize = 64;
const MAX_BOARD_FILTER_SEARCH_CHARS: usize = 160;
/// Mirrors the storage `MAX_TAG_DISPLAY_LEN` and client tag contract.
const MAX_BOARD_TAG_LENGTH: usize = 40;
const MAX_SAFE_JSON_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetBoardRequest {
    schema_version: u64,
    #[serde(default)]
    filters: BoardFilters,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetProjectArchiveRequest {
    schema_version: u64,
    project_file_id: String,
    archived: bool,
}

#[derive(Serialize)]
pub(crate) struct ProjectArchiveResponse {
    archived: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetProjectStageRequest {
    schema_version: u64,
    project_file_id: String,
    stage_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetProjectProgressRequest {
    schema_version: u64,
    project_file_id: String,
    // Explicit null clears progress; an absent field stays invalid (see
    // `deserialize_present_nullable`), so omission never reads as a clear.
    #[serde(default, deserialize_with = "deserialize_present_nullable")]
    progress_percent: Option<Option<i64>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateBoardStageRequest {
    schema_version: u64,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetProjectNoteRequest {
    schema_version: u64,
    project_file_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetProjectDetailRequest {
    schema_version: u64,
    project_file_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetBoardFieldsRequest {
    schema_version: u64,
    project_file_id: String,
    #[serde(default, deserialize_with = "deserialize_present_nullable")]
    rating: Option<Option<i64>>,
    #[serde(default, deserialize_with = "deserialize_present_non_null")]
    priority: Option<String>,
    #[serde(default, deserialize_with = "deserialize_present_non_null")]
    is_favorite: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_present_non_null")]
    disposition: Option<String>,
}

/// Double-option helper: a missing field stays `None` (absent), while an
/// explicit JSON null becomes `Some(None)` (clear the rating). Plain
/// `Option<Option<T>>` would fold both cases into `None`, making it
/// impossible to clear a rating through this command.
fn deserialize_present_nullable<'de, D>(deserializer: D) -> Result<Option<Option<i64>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    Ok(Some(Option::<i64>::deserialize(deserializer)?))
}

/// Non-nullable patch fields use the same "absent vs present" distinction, but
/// an explicit JSON null is rejected during deserialization instead of being
/// dropped and silently applying the remaining fields.
fn deserialize_present_non_null<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RenameBoardStageRequest {
    schema_version: u64,
    stage_id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReorderBoardStagesRequest {
    schema_version: u64,
    stage_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DeleteBoardStageRequest {
    schema_version: u64,
    stage_id: String,
    replacement_stage_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetProjectNoteRequest {
    schema_version: u64,
    project_file_id: String,
    title: String,
    body: String,
    base_revision: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetProjectNoteHistoryRequest {
    schema_version: u64,
    project_file_id: String,
    #[serde(default)]
    before_revision: Option<i64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RestoreProjectNoteRevisionRequest {
    schema_version: u64,
    project_file_id: String,
    revision_number: i64,
    base_revision: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetBoardTagsRequest {
    schema_version: u64,
    project_file_id: String,
    tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardStageResponse {
    id: String,
    name: String,
    rank_key: i64,
    // `null` for custom stages. `is_archived_stage` is deliberately not part
    // of this response: the column stays in storage for the later archived
    // stage semantics, but no board behavior reads it yet, so exposing a
    // flag the client cannot act on would only imply a feature that does
    // not exist. Seeded and custom stages are created non-archived.
    built_in_key: Option<String>,
    is_terminal: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardStagesResponse {
    stages: Vec<BoardStageResponse>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardProjectResponse {
    location_id: String,
    project_file_id: String,
    root_id: String,
    root_display_name: String,
    file_name: String,
    relative_path: String,
    byte_size: String,
    modified_at: String,
    presence: String,
    stage_id: String,
    progress_percent: Option<i64>,
    rating: Option<i64>,
    priority: String,
    is_favorite: bool,
    disposition: String,
    tags: Vec<String>,
    bpm: Option<f64>,
    fl_time_ms: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    compact_facts: Option<CompactFactsResponse>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardStageCountResponse {
    stage_id: String,
    total_count: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardFreshnessResponse {
    generated_at: String,
    last_successful_scan_at: Option<String>,
    last_successful_generation: Option<i64>,
    scanned_roots: i64,
    total_roots: i64,
    card_limit: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardResponse {
    stages: Vec<BoardStageResponse>,
    projects: Vec<BoardProjectResponse>,
    counts: Vec<BoardStageCountResponse>,
    total_projects: i64,
    matched_projects: i64,
    truncated: bool,
    freshness: BoardFreshnessResponse,
}

/// Project Detail read model: the current board entry, every committed
/// location sharing the project file, the configured stages, and the same
/// scan freshness the Board reports. Composed from the existing storage
/// reads; it stores nothing new.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectDetailResponse {
    project: BoardProjectResponse,
    versions: Vec<BoardProjectResponse>,
    stages: Vec<BoardStageResponse>,
    freshness: BoardFreshnessResponse,
}

/// One project file's persistent structured note (heading plus body) and its
/// latest revision metadata. `updated_at_ms` is null exactly when the note
/// was never saved (`revision_number` 0); a cleared note keeps its clear
/// revision number and timestamp with empty title/body.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectNoteResponse {
    project_file_id: String,
    title: String,
    body: String,
    updated_at_ms: Option<i64>,
    revision_number: i64,
    document_version: i64,
}

/// One immutable project note revision snapshot in a history page.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectNoteRevisionResponse {
    id: String,
    project_file_id: String,
    revision_number: i64,
    title: String,
    body: String,
    document_version: i64,
    created_at_ms: i64,
}

/// One newest-first page of note revision history with the exact total.
/// `has_more`/`next_before_revision` continue paging; the 500-row ceiling is
/// per read, never a cap on accessible history.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectNoteHistoryResponse {
    note: ProjectNoteResponse,
    revisions: Vec<ProjectNoteRevisionResponse>,
    total_revisions: i64,
    has_more: bool,
    next_before_revision: Option<i64>,
}

pub(crate) struct BoardService {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
}

impl BoardService {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        Self { database, clock }
    }

    fn now_ms(&self) -> Result<i64, AppError> {
        bounded_now_ms(self.clock.now_millis())
    }

    fn get_board(&self, filters: &BoardFilters) -> Result<BoardResponse, AppError> {
        let database = self.database.lock().map_err(|_| storage_failed())?;
        // The database mutex owns the read window, so a publication cannot
        // interleave with this snapshot. `generatedAt` is the snapshot instant,
        // not a claim that the filesystem still matches it.
        let generated_at_ms = self.now_ms()?;
        let stages = database.list_workflow_stages().map_err(map_storage_error)?;
        let board = database
            .read_board_filtered(filters)
            .map_err(map_storage_error)?;
        let total_projects = database
            .board_scope_total(filters.archive_scope)
            .map_err(map_storage_error)?;
        let freshness = database.board_scan_freshness().map_err(map_storage_error)?;
        Ok(to_board_response(
            &stages,
            &board,
            total_projects,
            &freshness,
            generated_at_ms,
        ))
    }

    fn set_stage(
        &self,
        project_file_id: String,
        stage_id: String,
    ) -> Result<BoardProjectResponse, AppError> {
        validate_board_id(&project_file_id)?;
        validate_stage_id(&stage_id)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        // Check stage and visible project under the same lock as the write so a
        // concurrent stage delete or detached project cannot mutate state and
        // only fail while building the response.
        if !database
            .list_workflow_stages()
            .map_err(map_storage_error)?
            .iter()
            .any(|stage| stage.id == stage_id)
        {
            return Err(AppError::new(
                ErrorCode::NotFound,
                DiagnosticCode::UnknownBoardStage,
            ));
        }
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)?;
        let occurred_at_ms = self.now_ms()?;
        database
            .set_project_stage(
                &project_file_id,
                &stage_id,
                occurred_at_ms,
                fruitboard_storage::ActivityActor::LocalUser,
            )
            .map_err(map_board_project_error)?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)
            .map(|entry| to_board_project(&entry))
    }

    fn set_progress(
        &self,
        project_file_id: String,
        progress_percent: Option<i64>,
    ) -> Result<BoardProjectResponse, AppError> {
        validate_board_id(&project_file_id)?;
        if matches!(progress_percent, Some(value) if !(0..=100).contains(&value)) {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)?;
        let occurred_at_ms = self.now_ms()?;
        database
            .set_project_progress(
                &project_file_id,
                progress_percent,
                occurred_at_ms,
                fruitboard_storage::ActivityActor::LocalUser,
            )
            .map_err(map_board_project_error)?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)
            .map(|entry| to_board_project(&entry))
    }

    fn create_stage(&self, name: String) -> Result<BoardStagesResponse, AppError> {
        let name = validate_stage_name(&name)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .create_workflow_stage(&name)
            .map_err(map_stage_config_error)?;
        let stages = database.list_workflow_stages().map_err(map_storage_error)?;
        Ok(to_board_stages_response(&stages))
    }

    fn rename_stage(
        &self,
        stage_id: String,
        name: String,
    ) -> Result<BoardStagesResponse, AppError> {
        validate_stage_id(&stage_id)?;
        let name = validate_stage_name(&name)?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .rename_workflow_stage(&stage_id, &name)
            .map_err(map_stage_config_error)?;
        let stages = database.list_workflow_stages().map_err(map_storage_error)?;
        Ok(to_board_stages_response(&stages))
    }

    fn reorder_stages(&self, stage_ids: Vec<String>) -> Result<BoardStagesResponse, AppError> {
        if stage_ids.is_empty() || stage_ids.len() > MAX_BOARD_STAGES {
            return Err(invalid_request());
        }
        for stage_id in &stage_ids {
            validate_stage_id(stage_id)?;
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let stages = database
            .reorder_workflow_stages(&stage_ids)
            .map_err(map_stage_config_error)?;
        Ok(to_board_stages_response(&stages))
    }

    fn delete_stage(
        &self,
        stage_id: String,
        replacement_stage_id: Option<String>,
    ) -> Result<BoardStagesResponse, AppError> {
        validate_stage_id(&stage_id)?;
        if let Some(replacement) = &replacement_stage_id {
            validate_stage_id(replacement)?;
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        let occurred_at_ms = self.now_ms()?;
        database
            .delete_workflow_stage(
                &stage_id,
                replacement_stage_id.as_deref(),
                occurred_at_ms,
                fruitboard_storage::ActivityActor::LocalUser,
            )
            .map_err(map_stage_config_error)?;
        let stages = database.list_workflow_stages().map_err(map_storage_error)?;
        Ok(to_board_stages_response(&stages))
    }

    fn get_project_detail(
        &self,
        project_file_id: String,
    ) -> Result<ProjectDetailResponse, AppError> {
        validate_board_id(&project_file_id)?;
        let database = self.database.lock().map_err(|_| storage_failed())?;
        let generated_at_ms = self.now_ms()?;
        // Board detail deliberately requires a live scan-root location; an
        // unknown project and a known detached project both report not_found.
        let current = database
            .get_board_entry(&project_file_id)
            .map_err(map_project_detail_error)?;
        let versions = database
            .list_project_board_entries(&project_file_id)
            .map_err(map_storage_error)?;
        let stages = database.list_workflow_stages().map_err(map_storage_error)?;
        let freshness = database.board_scan_freshness().map_err(map_storage_error)?;
        Ok(ProjectDetailResponse {
            project: to_board_project(&current),
            versions: versions.iter().map(to_board_project).collect(),
            stages: stages.iter().map(to_board_stage).collect(),
            freshness: to_board_freshness(&freshness, generated_at_ms),
        })
    }

    fn get_note(&self, project_file_id: String) -> Result<ProjectNoteResponse, AppError> {
        validate_board_id(&project_file_id)?;
        let database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .get_project_note(&project_file_id)
            .map(|note| to_note_response(&note))
            .map_err(map_note_error)
    }

    fn set_note(
        &self,
        project_file_id: String,
        title: String,
        body: String,
        base_revision: i64,
        updated_at_ms: i64,
    ) -> Result<ProjectNoteResponse, AppError> {
        validate_board_id(&project_file_id)?;
        if title.contains('\0')
            || body.contains('\0')
            || utf16_len(&title) > MAX_PROJECT_NOTE_TITLE_CHARS
            || utf16_len(&body) > MAX_PROJECT_NOTE_BODY_CHARS
            || base_revision < 0
            || !(0..=MAX_SAFE_JSON_INTEGER).contains(&updated_at_ms)
        {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_project_note(
                &project_file_id,
                &title,
                &body,
                base_revision,
                updated_at_ms,
            )
            .map(|note| to_note_response(&note))
            .map_err(map_note_error)
    }

    fn get_note_history(
        &self,
        project_file_id: String,
        before_revision: Option<i64>,
    ) -> Result<ProjectNoteHistoryResponse, AppError> {
        validate_board_id(&project_file_id)?;
        if before_revision.is_some_and(|before| before < 1) {
            return Err(invalid_request());
        }
        let database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .get_project_note_history(&project_file_id, before_revision)
            .map(|history| to_note_history_response(&history))
            .map_err(map_note_error)
    }

    fn restore_note_revision(
        &self,
        project_file_id: String,
        revision_number: i64,
        base_revision: i64,
        updated_at_ms: i64,
    ) -> Result<ProjectNoteResponse, AppError> {
        validate_board_id(&project_file_id)?;
        if revision_number < 1
            || base_revision < 0
            || !(0..=MAX_SAFE_JSON_INTEGER).contains(&updated_at_ms)
        {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .restore_project_note_revision(
                &project_file_id,
                revision_number,
                base_revision,
                updated_at_ms,
            )
            .map(|note| to_note_response(&note))
            .map_err(map_note_error)
    }

    fn set_fields(
        &self,
        project_file_id: String,
        update: BoardFieldUpdate,
    ) -> Result<BoardProjectResponse, AppError> {
        validate_board_id(&project_file_id)?;
        if update.rating.is_none()
            && update.priority.is_none()
            && update.is_favorite.is_none()
            && update.disposition.is_none()
        {
            return Err(invalid_request());
        }
        if let Some(Some(value)) = update.rating
            && !(1..=5).contains(&value)
        {
            return Err(invalid_request());
        }
        if let Some(priority) = update.priority.as_deref()
            && !matches!(priority, "none" | "low" | "medium" | "high")
        {
            return Err(invalid_request());
        }
        if let Some(disposition) = update.disposition.as_deref()
            && !matches!(disposition, "normal" | "abandoned" | "deprecated")
        {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)?;
        database
            .set_project_fields(&project_file_id, &update)
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                fruitboard_storage::StorageError::Conflict => invalid_request(),
                other => map_storage_error(other),
            })?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)
            .map(|entry| to_board_project(&entry))
    }

    fn set_tags(
        &self,
        project_file_id: String,
        tags: Vec<String>,
    ) -> Result<BoardProjectResponse, AppError> {
        validate_board_id(&project_file_id)?;
        if tags.len() > fruitboard_storage::MAX_TAGS_PER_FILE
            || tags.iter().any(|tag| !valid_board_tag(tag))
        {
            return Err(invalid_request());
        }
        // Reject duplicate normalized names before the atomic replace.
        {
            let mut seen = std::collections::HashSet::new();
            for tag in &tags {
                let key = normalize_tag_name(tag).ok_or_else(invalid_request)?;
                if !seen.insert(key) {
                    return Err(invalid_request());
                }
            }
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)?;
        database
            .set_project_tags(&project_file_id, &tags)
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                fruitboard_storage::StorageError::Conflict => invalid_request(),
                other => map_storage_error(other),
            })?;
        database
            .get_board_entry(&project_file_id)
            .map_err(map_board_project_error)
            .map(|entry| to_board_project(&entry))
    }
}

fn validate_board_id(value: &str) -> Result<(), AppError> {
    if valid_board_id(value) {
        Ok(())
    } else {
        Err(invalid_request())
    }
}

fn valid_board_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_BOARD_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn validate_stage_id(stage_id: &str) -> Result<(), AppError> {
    validate_board_id(stage_id)
}

fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

fn safe_now_ms(commands: &CommandRuntime) -> Result<i64, AppError> {
    bounded_now_ms(commands.now_millis())
}

fn bounded_now_ms(now_millis: u64) -> Result<i64, AppError> {
    let now = i64::try_from(now_millis).map_err(|_| storage_failed())?;
    if now > MAX_SAFE_JSON_INTEGER {
        return Err(storage_failed());
    }
    Ok(now)
}

fn valid_board_tag(tag: &str) -> bool {
    let Some(normalized) = normalize_tag_name(tag) else {
        return false;
    };
    utf16_len(tag.trim()) <= MAX_BOARD_TAG_LENGTH && utf16_len(&normalized) <= MAX_BOARD_TAG_LENGTH
}

fn map_board_project_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
        }
        other => map_storage_error(other),
    }
}

fn valid_filter_mode(mode: &str) -> bool {
    matches!(mode, "" | "and" | "or")
}

fn validate_board_filters(filters: &BoardFilters) -> Result<(), AppError> {
    if filters.search.chars().count() > MAX_BOARD_FILTER_SEARCH_CHARS
        || filters.search.chars().any(char::is_control)
        || !valid_note_search(&filters.note_search)
    {
        return Err(invalid_request());
    }
    if filters.query.chars().count() > MAX_BOARD_FILTER_QUERY_CHARS
        || filters.query.chars().any(char::is_control)
    {
        return Err(invalid_request());
    }
    let Some(terms) = parse_board_query(&filters.query) else {
        return Err(invalid_request());
    };
    if terms.len() > MAX_BOARD_FILTER_TERMS {
        return Err(invalid_request());
    }
    if filters
        .presence
        .as_deref()
        .is_some_and(|value| !matches!(value, "present" | "missing"))
        || filters
            .stage_id
            .as_deref()
            .is_some_and(|id| !valid_board_id(id))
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
    if filters.tags.len() > MAX_BOARD_FILTER_VALUES
        || filters.tags.iter().any(|tag| !valid_board_tag(tag))
    {
        return Err(invalid_request());
    }
    if filters.albums.len() > MAX_BOARD_FILTER_VALUES
        || filters
            .albums
            .iter()
            .any(|release_id| !valid_board_id(release_id))
    {
        return Err(invalid_request());
    }
    if filters.genres.len() > MAX_BOARD_FILTER_VALUES
        || filters.genres.iter().any(|genre| {
            let trimmed = genre.trim();
            trimmed.is_empty()
                || trimmed.chars().count() > MAX_BOARD_FILTER_SEARCH_CHARS
                || trimmed.chars().any(char::is_control)
        })
    {
        return Err(invalid_request());
    }
    Ok(())
}

fn validate_stage_name(name: &str) -> Result<String, AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.chars().count() > MAX_BOARD_STAGE_NAME_CHARS
        || trimmed.chars().any(char::is_control)
    {
        Err(invalid_request())
    } else {
        Ok(trimmed.to_owned())
    }
}

/// Fixed diagnostic mapping for stage configuration. Storage errors carry no
/// paths or SQL, and neither do the envelopes built here.
fn map_stage_config_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardStage)
        }
        StorageError::StageInUse => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::BoardStageInUse)
        }
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::BoardStageConflict)
        }
        StorageError::InvalidSchema => invalid_request(),
        other => map_storage_error(other),
    }
}

/// Unknown project files keep the Board's fixed not-found diagnostic on the
/// Project Detail read; every other storage failure uses the shared mapping.
fn map_project_detail_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
        }
        other => map_storage_error(other),
    }
}

fn to_board_freshness(
    freshness: &BoardScanFreshness,
    generated_at_ms: i64,
) -> BoardFreshnessResponse {
    BoardFreshnessResponse {
        generated_at: super::scan_console::unix_ms_to_rfc3339(generated_at_ms),
        last_successful_scan_at: freshness
            .last_successful_at_ms
            .map(super::scan_console::unix_ms_to_rfc3339),
        last_successful_generation: freshness.last_successful_generation,
        scanned_roots: freshness.scanned_roots,
        total_roots: freshness.total_roots,
        card_limit: BOARD_CARDS_PER_COLUMN_LIMIT,
    }
}

fn map_note_error(error: fruitboard_storage::StorageError) -> AppError {
    match error {
        fruitboard_storage::StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
        }
        fruitboard_storage::StorageError::RevisionNotFound => AppError::new(
            ErrorCode::NotFound,
            DiagnosticCode::UnknownProjectNoteRevision,
        ),
        // A stale base revision is a conflict, not an invalid request: the
        // client keeps the draft and offers explicit reload/reapply actions.
        fruitboard_storage::StorageError::StaleRevision => AppError::new(
            ErrorCode::Conflict,
            DiagnosticCode::ProjectNoteRevisionConflict,
        ),
        // The storage writer repeats the bounds; a conflict there is the
        // same fixed invalid-request surface the command validates first.
        fruitboard_storage::StorageError::Conflict => invalid_request(),
        other => map_storage_error(other),
    }
}

fn to_board_stage(stage: &WorkflowStage) -> BoardStageResponse {
    BoardStageResponse {
        id: stage.id.clone(),
        name: stage.name.clone(),
        rank_key: stage.rank_key,
        built_in_key: stage.built_in_key.clone(),
        is_terminal: stage.is_terminal,
    }
}

fn to_board_stages_response(stages: &[WorkflowStage]) -> BoardStagesResponse {
    BoardStagesResponse {
        stages: stages.iter().map(to_board_stage).collect(),
    }
}

fn to_note_response(note: &ProjectNote) -> ProjectNoteResponse {
    ProjectNoteResponse {
        project_file_id: note.project_file_id.clone(),
        title: note.title.clone(),
        body: note.body.clone(),
        updated_at_ms: note.updated_at_ms,
        revision_number: note.revision_number,
        document_version: note.document_version,
    }
}

fn to_note_revision_response(revision: &ProjectNoteRevision) -> ProjectNoteRevisionResponse {
    ProjectNoteRevisionResponse {
        id: revision.id.clone(),
        project_file_id: revision.project_file_id.clone(),
        revision_number: revision.revision_number,
        title: revision.title.clone(),
        body: revision.body.clone(),
        document_version: revision.document_version,
        created_at_ms: revision.created_at_ms,
    }
}

fn to_note_history_response(history: &ProjectNoteHistory) -> ProjectNoteHistoryResponse {
    ProjectNoteHistoryResponse {
        note: to_note_response(&history.note),
        revisions: history
            .revisions
            .iter()
            .map(to_note_revision_response)
            .collect(),
        total_revisions: history.total_revisions,
        has_more: history.has_more,
        next_before_revision: history.next_before_revision,
    }
}

fn to_board_response(
    stages: &[WorkflowStage],
    board: &BoardRead,
    total_projects: i64,
    freshness: &BoardScanFreshness,
    generated_at_ms: i64,
) -> BoardResponse {
    BoardResponse {
        stages: stages.iter().map(to_board_stage).collect(),
        projects: board.entries.iter().map(to_board_project).collect(),
        counts: stages
            .iter()
            .map(|stage| BoardStageCountResponse {
                stage_id: stage.id.clone(),
                total_count: board
                    .columns
                    .iter()
                    .find(|column| column.stage_id == stage.id)
                    .map_or(0, |column| column.total_count),
            })
            .collect(),
        total_projects,
        matched_projects: board.total_projects,
        truncated: board.truncated,
        freshness: to_board_freshness(freshness, generated_at_ms),
    }
}

fn to_board_project(entry: &BoardEntry) -> BoardProjectResponse {
    BoardProjectResponse {
        location_id: entry.location_id.clone(),
        project_file_id: entry.project_file_id.clone(),
        root_id: entry.scan_root_id.clone(),
        root_display_name: entry.root_display_name.clone(),
        file_name: entry.file_name.clone(),
        relative_path: entry.relative_path.clone(),
        byte_size: entry.byte_size.to_string(),
        modified_at: super::scan_console::unix_ns_to_rfc3339(entry.modified_at_ns),
        presence: entry.presence.clone(),
        stage_id: entry.stage_id.clone(),
        progress_percent: entry.progress_percent,
        rating: entry.rating,
        priority: entry.priority.clone(),
        is_favorite: entry.is_favorite,
        disposition: entry.disposition.clone(),
        tags: entry.tags.clone(),
        bpm: entry.bpm,
        fl_time_ms: entry.fl_time_ms.map(|value| value.to_string()),
        compact_facts: entry.compact.as_ref().map(to_compact_facts_response),
    }
}

pub(crate) fn handle_get_board(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardResponse> {
    commands.execute("get_board", move || {
        let request: GetBoardRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        validate_board_filters(&request.filters)?;
        board.get_board(&request.filters)
    })
}

pub(crate) fn handle_get_project_detail(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectDetailResponse> {
    commands.execute("get_project_detail", move || {
        let request: GetProjectDetailRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.get_project_detail(request.project_file_id)
    })
}

pub(crate) fn handle_set_project_archived(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectArchiveResponse> {
    commands.execute("set_project_archived", move || {
        let request: SetProjectArchiveRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION
            || !valid_board_id(&request.project_file_id)
        {
            return Err(invalid_request());
        }
        let now_ms = safe_now_ms(commands)?;
        let mut database = board.database.lock().map_err(|_| storage_failed())?;
        // Detached files (all locations belong to a removed root) are not
        // Board-visible; archive/unarchive must not mutate hidden state or
        // bump the shared archive revision.
        database
            .get_board_entry(&request.project_file_id)
            .map_err(map_project_detail_error)?;
        database
            .set_project_archived(&request.project_file_id, request.archived, now_ms)
            .map_err(map_project_detail_error)?;
        Ok(ProjectArchiveResponse {
            archived: request.archived,
        })
    })
}

pub(crate) fn handle_set_board_stage(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardProjectResponse> {
    commands.execute("set_board_stage", move || {
        let request: SetProjectStageRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.set_stage(request.project_file_id, request.stage_id)
    })
}

pub(crate) fn handle_set_board_progress(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardProjectResponse> {
    commands.execute("set_board_progress", move || {
        let request: SetProjectProgressRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        // Absent is not a clear: only an explicit null reaches the service.
        let progress_percent = request.progress_percent.ok_or_else(invalid_request)?;
        board.set_progress(request.project_file_id, progress_percent)
    })
}

pub(crate) fn handle_create_board_stage(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardStagesResponse> {
    commands.execute("create_board_stage", move || {
        let request: CreateBoardStageRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.create_stage(request.name)
    })
}

pub(crate) fn handle_rename_board_stage(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardStagesResponse> {
    commands.execute("rename_board_stage", move || {
        let request: RenameBoardStageRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.rename_stage(request.stage_id, request.name)
    })
}

pub(crate) fn handle_reorder_board_stages(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardStagesResponse> {
    commands.execute("reorder_board_stages", move || {
        let request: ReorderBoardStagesRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.reorder_stages(request.stage_ids)
    })
}

pub(crate) fn handle_delete_board_stage(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardStagesResponse> {
    commands.execute("delete_board_stage", move || {
        let request: DeleteBoardStageRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.delete_stage(request.stage_id, request.replacement_stage_id)
    })
}

pub(crate) fn handle_get_project_note(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectNoteResponse> {
    commands.execute("get_project_note", move || {
        let request: GetProjectNoteRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.get_note(request.project_file_id)
    })
}

pub(crate) fn handle_set_project_note(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectNoteResponse> {
    commands.execute("set_project_note", move || {
        let request: SetProjectNoteRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        let updated_at_ms = safe_now_ms(commands)?;
        board.set_note(
            request.project_file_id,
            request.title,
            request.body,
            request.base_revision,
            updated_at_ms,
        )
    })
}

pub(crate) fn handle_get_project_note_history(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectNoteHistoryResponse> {
    commands.execute("get_project_note_history", move || {
        let request: GetProjectNoteHistoryRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.get_note_history(request.project_file_id, request.before_revision)
    })
}

pub(crate) fn handle_restore_project_note_revision(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectNoteResponse> {
    commands.execute("restore_project_note_revision", move || {
        let request: RestoreProjectNoteRevisionRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        let updated_at_ms = safe_now_ms(commands)?;
        board.restore_note_revision(
            request.project_file_id,
            request.revision_number,
            request.base_revision,
            updated_at_ms,
        )
    })
}

pub(crate) fn handle_set_board_fields(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardProjectResponse> {
    commands.execute("set_board_fields", move || {
        let request: SetBoardFieldsRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.set_fields(
            request.project_file_id,
            BoardFieldUpdate {
                rating: request.rating,
                priority: request.priority,
                is_favorite: request.is_favorite,
                disposition: request.disposition,
            },
        )
    })
}

pub(crate) fn handle_set_board_tags(
    commands: &CommandRuntime,
    board: &BoardService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<BoardProjectResponse> {
    commands.execute("set_board_tags", move || {
        let request: SetBoardTagsRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        board.set_tags(request.project_file_id, request.tags)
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
                "fruitboard-board-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("board test dir");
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

    fn test_service(directory: &TestDirectory) -> BoardService {
        BoardService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("board test db"),
            )),
            Arc::new(FakeClock::new(1_234)),
        )
    }

    fn seed_scan(board: &BoardService) -> String {
        use fruitboard_storage::{ScanKind, ScanObservation};
        let database = board.database.clone();
        let mut locked = database.lock().unwrap();
        let root = locked
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        locked.begin_scan_session("board-session", 1).unwrap();
        locked.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
        let lease = locked
            .lease_next_scan("board-session", 3, 100)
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
    fn archive_command_validates_the_request_and_separates_board_totals() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let (commands, _) = runtime();
        let set_archived = |request| {
            serde_json::to_value(handle_set_project_archived(
                &commands,
                &board,
                Some(request),
            ))
            .unwrap()
        };
        for invalid in [
            json!({"schemaVersion": 2, "projectFileId": project_file_id, "archived": true}),
            json!({"schemaVersion": 1, "projectFileId": project_file_id}),
            json!({"schemaVersion": 1, "projectFileId": "C:/private.flp", "archived": true}),
            json!({"schemaVersion": 1, "projectFileId": "p".repeat(129), "archived": true}),
        ] {
            assert_eq!(set_archived(invalid)["error"]["code"], "invalid_request");
        }
        assert_eq!(
            set_archived(json!({"schemaVersion": 1, "projectFileId": "unknown", "archived": true}))
                ["error"]["code"],
            "not_found"
        );
        let change = |archived| {
            set_archived(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "archived": archived,
            }))
        };
        let read = |scope| {
            serde_json::to_value(handle_get_board(
                &commands,
                &board,
                Some(json!({"schemaVersion": 1, "filters": {"archiveScope": scope}})),
            ))
            .unwrap()
        };
        let archived = change(true);
        assert_eq!(archived["schemaVersion"], 1);
        assert_eq!(archived["data"]["archived"], true);
        assert_eq!(read("active")["data"]["totalProjects"], 0);
        assert_eq!(read("archived")["data"]["totalProjects"], 1);

        assert_eq!(change(false)["data"]["archived"], false);
        assert_eq!(read("active")["data"]["totalProjects"], 1);
        assert_eq!(read("archived")["data"]["totalProjects"], 0);
    }

    #[test]
    fn board_note_search_validates_requests_and_keeps_query_and_note_text_private() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let (commands, logs) = runtime();
        let saved = serde_json::to_value(handle_set_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Café",
                "body": "**arrangement** private-note-marker",
                "baseRevision": 0,
            })),
        ))
        .unwrap();
        assert_eq!(saved["status"], "ok");

        let read = |filters| {
            serde_json::to_value(handle_get_board(
                &commands,
                &board,
                Some(json!({"schemaVersion": 1, "filters": filters})),
            ))
            .unwrap()
        };
        let matching = read(json!({"noteSearch": "arrangement CAFE", "search": "song"}));
        assert_eq!(matching["schemaVersion"], 1);
        assert_eq!(matching["data"]["matchedProjects"], 1);
        assert_eq!(
            matching["data"]["projects"][0]["projectFileId"],
            project_file_id
        );
        assert!(!matching.to_string().contains("private-note-marker"));
        assert_eq!(
            read(json!({"noteSearch": "!!!"}))["data"]["matchedProjects"],
            0
        );
        assert_eq!(read(json!({}))["data"]["matchedProjects"], 1);
        for filters in [
            json!({"noteSearch": "private-query-marker\n"}),
            json!({"noteSearch": "楽".repeat(161)}),
            json!({"noteSearch": 123}),
            json!({"noteSearch": "", "unknown": ""}),
        ] {
            let error = read(filters);
            assert_eq!(error["error"]["code"], "invalid_request");
            assert!(!error.to_string().contains("private-query-marker"));
        }
        let events = format!("{:?}", logs.events());
        for private in ["arrangement", "private-query-marker", "private-note-marker"] {
            assert!(!events.contains(private));
        }
    }

    #[test]
    fn project_detail_composes_current_versions_stages_and_freshness() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);

        let (commands, _) = runtime();
        let detail = serde_json::to_value(handle_get_project_detail(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(detail["status"], "ok");
        assert_eq!(detail["data"]["project"]["projectFileId"], project_file_id);
        assert_eq!(detail["data"]["project"]["fileName"], "song.flp");
        assert_eq!(detail["data"]["project"]["stageId"], "ws_idea");
        let versions = detail["data"]["versions"].as_array().unwrap();
        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0]["fileName"], "song.flp");
        assert_eq!(detail["data"]["stages"].as_array().unwrap().len(), 5);
        assert_eq!(
            detail["data"]["freshness"]["generatedAt"],
            "1970-01-01T00:00:01.234Z"
        );
        assert_eq!(detail["data"]["freshness"]["cardLimit"], 100);

        let (commands, _) = runtime();
        let unknown = serde_json::to_value(handle_get_project_detail(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": "missing-file",
            })),
        ))
        .unwrap();
        assert_eq!(unknown["error"]["code"], "not_found");

        let (commands, _) = runtime();
        let malformed = serde_json::to_value(handle_get_project_detail(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "extra": true,
            })),
        ))
        .unwrap();
        assert_eq!(malformed["error"]["code"], "invalid_request");
    }

    #[test]
    fn board_lists_default_idea_and_advances_with_persistence() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_board(
            &commands,
            &board,
            Some(json!({ "schemaVersion": 1 })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(listed["data"]["stages"].as_array().unwrap().len(), 5);
        assert_eq!(listed["data"]["projects"].as_array().unwrap().len(), 1);
        assert_eq!(listed["data"]["projects"][0]["stageId"], "ws_idea");
        assert_eq!(
            listed["data"]["projects"][0]["rating"],
            serde_json::Value::Null
        );
        assert_eq!(listed["data"]["projects"][0]["priority"], "none");
        assert_eq!(listed["data"]["projects"][0]["isFavorite"], false);
        assert_eq!(listed["data"]["projects"][0]["disposition"], "normal");
        assert_eq!(listed["data"]["projects"][0]["tags"], serde_json::json!([]));
        assert_eq!(listed["data"]["counts"][0]["stageId"], "ws_idea");
        assert_eq!(listed["data"]["counts"][0]["totalCount"], 1);
        assert_eq!(listed["data"]["totalProjects"], 1);
        assert_eq!(listed["data"]["truncated"], false);
        assert_eq!(
            listed["data"]["freshness"]["generatedAt"],
            "1970-01-01T00:00:01.234Z"
        );
        assert_eq!(
            listed["data"]["freshness"]["lastSuccessfulScanAt"],
            "1970-01-01T00:00:00.006Z"
        );
        assert_eq!(listed["data"]["freshness"]["lastSuccessfulGeneration"], 1);
        assert_eq!(listed["data"]["freshness"]["scannedRoots"], 1);
        assert_eq!(listed["data"]["freshness"]["totalRoots"], 1);
        assert_eq!(listed["data"]["freshness"]["cardLimit"], 100);

        let (commands, _) = runtime();
        let advanced = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": "ws_sketch",
            })),
        ))
        .unwrap();
        assert_eq!(advanced["status"], "ok");
        assert_eq!(advanced["data"]["stageId"], "ws_sketch");

        // Progress is untouched by a stage advance (no demo +18 rule).
        let (commands, _) = runtime();
        let progressed = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": 40,
            })),
        ))
        .unwrap();
        assert_eq!(progressed["data"]["progressPercent"], 40);

        let (commands, _) = runtime();
        let again = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": "ws_arrangement",
            })),
        ))
        .unwrap();
        assert_eq!(again["data"]["stageId"], "ws_arrangement");
        assert_eq!(again["data"]["progressPercent"], 40);
    }

    #[test]
    fn board_rejects_unknown_stage_project_and_out_of_range_progress() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);

        let (commands, _) = runtime();
        let unknown_stage = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": "ws_unknown",
            })),
        ))
        .unwrap();
        assert_eq!(unknown_stage["error"]["code"], "not_found");

        let (commands, _) = runtime();
        let unknown_project = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": "missing-file",
                "stageId": "ws_idea",
            })),
        ))
        .unwrap();
        assert_eq!(unknown_project["error"]["code"], "not_found");

        for progress in [101, -1, 1000] {
            let (commands, _) = runtime();
            let rejected = serde_json::to_value(handle_set_board_progress(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "progressPercent": progress,
                })),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }

        let (commands, _) = runtime();
        let malformed = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": "ws_idea",
                "extra": true,
            })),
        ))
        .unwrap();
        assert_eq!(malformed["error"]["code"], "invalid_request");
    }

    #[test]
    fn board_progress_null_clears_and_reads_back_unset_not_zero() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);

        // Set a value first so the clear has something to remove.
        let (commands, _) = runtime();
        let set = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": 40,
            })),
        ))
        .unwrap();
        assert_eq!(set["status"], "ok");
        assert_eq!(set["data"]["progressPercent"], 40);

        // An explicit null clears progress instead of erroring, and the
        // response reads back as null (unset), not 0.
        let (commands, _) = runtime();
        let cleared = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": null,
            })),
        ))
        .unwrap();
        assert_eq!(cleared["status"], "ok");
        assert_eq!(cleared["data"]["progressPercent"], serde_json::Value::Null);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_board(
            &commands,
            &board,
            Some(json!({ "schemaVersion": 1 })),
        ))
        .unwrap();
        assert_eq!(listed["status"], "ok");
        assert_eq!(
            listed["data"]["projects"][0]["progressPercent"],
            serde_json::Value::Null
        );

        // Omitting the field is not a clear: the request is invalid and the
        // stored value is untouched (still unset, never silently rewritten).
        let (commands, _) = runtime();
        let absent = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(absent["error"]["code"], "invalid_request");

        // An explicit 0 stays distinct from the cleared null.
        let (commands, _) = runtime();
        let zeroed = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": 0,
            })),
        ))
        .unwrap();
        assert_eq!(zeroed["status"], "ok");
        assert_eq!(zeroed["data"]["progressPercent"], 0);
    }

    #[test]
    fn board_stage_configuration_crud_reorder_and_safe_delete() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);

        // Create appends a custom stage with a null built-in key.
        let (commands, _) = runtime();
        let created = serde_json::to_value(handle_create_board_stage(
            &commands,
            &board,
            Some(json!({ "schemaVersion": 1, "name": "revisão" })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        let stages = created["data"]["stages"].as_array().unwrap();
        assert_eq!(stages.len(), 6);
        let custom = stages.last().unwrap();
        assert_eq!(custom["name"], "revisão");
        assert_eq!(custom["builtInKey"], serde_json::Value::Null);
        assert_eq!(custom["rankKey"], 5);
        let custom_id = custom["id"].as_str().unwrap().to_owned();

        // Renaming a built-in keeps its built-in key.
        let (commands, _) = runtime();
        let renamed = serde_json::to_value(handle_rename_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageId": "ws_mix",
                "name": "mixagem",
            })),
        ))
        .unwrap();
        assert_eq!(renamed["status"], "ok");
        let mix = renamed["data"]["stages"]
            .as_array()
            .unwrap()
            .iter()
            .find(|stage| stage["id"] == "ws_mix")
            .unwrap();
        assert_eq!(mix["name"], "mixagem");
        assert_eq!(mix["builtInKey"], "mix");

        // Reorder the custom stage to the front; ranks renumber densely.
        let ordered = vec![
            custom_id.clone(),
            "ws_idea".to_owned(),
            "ws_sketch".to_owned(),
            "ws_arrangement".to_owned(),
            "ws_mix".to_owned(),
            "ws_finished".to_owned(),
        ];
        let (commands, _) = runtime();
        let reordered = serde_json::to_value(handle_reorder_board_stages(
            &commands,
            &board,
            Some(json!({ "schemaVersion": 1, "stageIds": ordered })),
        ))
        .unwrap();
        assert_eq!(reordered["status"], "ok");
        let stages = reordered["data"]["stages"].as_array().unwrap();
        assert_eq!(stages[0]["id"], custom_id);
        assert_eq!(stages[0]["rankKey"], 0);
        assert_eq!(stages[5]["rankKey"], 5);

        // Move the seeded project into the custom stage, then prove the
        // delete rules through the same envelope surface the client sees.
        let (commands, _) = runtime();
        let moved = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": custom_id,
            })),
        ))
        .unwrap();
        assert_eq!(moved["status"], "ok");

        let (commands, _) = runtime();
        let in_use = serde_json::to_value(handle_delete_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageId": custom_id,
                "replacementStageId": null,
            })),
        ))
        .unwrap();
        assert_eq!(in_use["error"]["code"], "conflict");

        let (commands, _) = runtime();
        let deleted = serde_json::to_value(handle_delete_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageId": custom_id,
                "replacementStageId": "ws_idea",
            })),
        ))
        .unwrap();
        assert_eq!(deleted["status"], "ok");
        assert_eq!(deleted["data"]["stages"].as_array().unwrap().len(), 5);

        let (commands, _) = runtime();
        let listed = serde_json::to_value(handle_get_board(
            &commands,
            &board,
            Some(json!({ "schemaVersion": 1 })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["projects"][0]["stageId"], "ws_idea");
    }

    #[test]
    fn board_stage_configuration_rejects_invalid_requests() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        seed_scan(&board);

        for request in [
            json!({ "schemaVersion": 1, "name": "   " }),
            json!({ "schemaVersion": 1, "name": "x".repeat(81) }),
            json!({ "schemaVersion": 1, "name": "ok", "extra": true }),
            json!({ "schemaVersion": 2, "name": "ok" }),
        ] {
            let (commands, _) = runtime();
            let rejected =
                serde_json::to_value(handle_create_board_stage(&commands, &board, Some(request)))
                    .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }

        let (commands, _) = runtime();
        let unknown_rename = serde_json::to_value(handle_rename_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageId": "ws_unknown",
                "name": "nome",
            })),
        ))
        .unwrap();
        assert_eq!(unknown_rename["error"]["code"], "not_found");

        let (commands, _) = runtime();
        let incomplete_reorder = serde_json::to_value(handle_reorder_board_stages(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageIds": ["ws_idea", "ws_sketch"],
            })),
        ))
        .unwrap();
        assert_eq!(incomplete_reorder["error"]["code"], "conflict");

        let (commands, _) = runtime();
        let unknown_delete = serde_json::to_value(handle_delete_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageId": "ws_unknown",
                "replacementStageId": null,
            })),
        ))
        .unwrap();
        assert_eq!(unknown_delete["error"]["code"], "not_found");
    }

    #[test]
    fn project_note_get_set_clear_history_restore_roundtrip_with_fixed_diagnostics() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let logs = Arc::new(RecordingLogSink::default());
        let commands = CommandRuntime::new(
            Arc::new(FakeClock::new(1_234)),
            Arc::new(FakeIdGenerator::new(1)),
            logs.clone(),
        );

        // A known file with no note yet reads as never saved: revision 0,
        // document version 2, null timestamp.
        let empty = serde_json::to_value(handle_get_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(empty["status"], "ok");
        assert_eq!(empty["data"]["title"], "");
        assert_eq!(empty["data"]["body"], "");
        assert!(empty["data"]["updatedAtMs"].is_null());
        assert_eq!(empty["data"]["revisionNumber"], 0);
        assert_eq!(empty["data"]["documentVersion"], 2);

        // The fake clock stamps the save deterministically and baseRevision 0
        // creates revision 1.
        let saved = serde_json::to_value(handle_set_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Bassline ideas",
                "body": "Second bar needs a shorter tail.",
                "baseRevision": 0,
            })),
        ))
        .unwrap();
        assert_eq!(saved["status"], "ok");
        assert_eq!(saved["data"]["title"], "Bassline ideas");
        assert_eq!(saved["data"]["updatedAtMs"], 1_234);
        assert_eq!(saved["data"]["revisionNumber"], 1);
        assert_eq!(saved["data"]["documentVersion"], 2);

        let loaded = serde_json::to_value(handle_get_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(loaded["data"]["body"], "Second bar needs a shorter tail.");

        // History page carries the current note, full snapshot, and version.
        let history = serde_json::to_value(handle_get_project_note_history(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(history["status"], "ok");
        assert_eq!(history["data"]["note"], saved["data"]);
        assert_eq!(history["data"]["totalRevisions"], 1);
        assert_eq!(history["data"]["hasMore"], false);
        assert!(history["data"]["nextBeforeRevision"].is_null());
        assert_eq!(history["data"]["revisions"][0]["revisionNumber"], 1);
        assert_eq!(history["data"]["revisions"][0]["title"], "Bassline ideas");
        assert_eq!(
            history["data"]["revisions"][0]["body"],
            "Second bar needs a shorter tail."
        );
        assert_eq!(history["data"]["revisions"][0]["documentVersion"], 2);
        assert_eq!(history["data"]["revisions"][0]["createdAtMs"], 1_234);

        // A second save appends revision 2.
        let second = serde_json::to_value(handle_set_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Bassline ideas",
                "body": "Second bar needs a shorter tail. Keep the closure.",
                "baseRevision": 1,
            })),
        ))
        .unwrap();
        assert_eq!(second["status"], "ok");
        assert_eq!(second["data"]["revisionNumber"], 2);

        // Saving a blank heading and body clears the current row but keeps the
        // clear revision with a timestamp, distinct from never saved.
        let cleared = serde_json::to_value(handle_set_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "",
                "body": "",
                "baseRevision": 2,
            })),
        ))
        .unwrap();
        assert_eq!(cleared["status"], "ok");
        assert_eq!(cleared["data"]["title"], "");
        assert_eq!(cleared["data"]["body"], "");
        assert_eq!(cleared["data"]["updatedAtMs"], 1_234);
        assert_eq!(cleared["data"]["revisionNumber"], 3);
        assert_eq!(cleared["data"]["documentVersion"], 2);

        // Restore revision 1 as a new revision 4.
        let restored = serde_json::to_value(handle_restore_project_note_revision(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "revisionNumber": 1,
                "baseRevision": 3,
            })),
        ))
        .unwrap();
        assert_eq!(restored["status"], "ok");
        assert_eq!(restored["data"]["title"], "Bassline ideas");
        assert_eq!(restored["data"]["body"], "Second bar needs a shorter tail.");
        assert_eq!(restored["data"]["revisionNumber"], 4);
        assert_eq!(restored["data"]["updatedAtMs"], 1_234);

        // A continuation cursor returns the older page with the exact total.
        let older = serde_json::to_value(handle_get_project_note_history(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "beforeRevision": 3,
            })),
        ))
        .unwrap();
        assert_eq!(older["status"], "ok");
        assert_eq!(older["data"]["totalRevisions"], 4);
        assert_eq!(older["data"]["hasMore"], false);
        assert_eq!(
            older["data"]["revisions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|revision| revision["revisionNumber"].as_i64().unwrap())
                .collect::<Vec<_>>(),
            vec![2, 1]
        );

        // Stale saves, clears, and restores reject with a conflict envelope
        // and fixed diagnostic, leaving the latest note untouched.
        for (handler, request) in [
            (
                "set",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "title": "Stale draft",
                    "body": "Should not persist",
                    "baseRevision": 3,
                }),
            ),
            (
                "clear",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "title": "",
                    "body": "",
                    "baseRevision": 2,
                }),
            ),
            (
                "restore",
                json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "revisionNumber": 2,
                    "baseRevision": 2,
                }),
            ),
        ] {
            let envelope = match handler {
                "set" => {
                    serde_json::to_value(handle_set_project_note(&commands, &board, Some(request)))
                }
                "clear" => {
                    serde_json::to_value(handle_set_project_note(&commands, &board, Some(request)))
                }
                _ => serde_json::to_value(handle_restore_project_note_revision(
                    &commands,
                    &board,
                    Some(request),
                )),
            }
            .unwrap();
            assert_eq!(envelope["error"]["code"], "conflict", "{handler}");
        }
        let stale_error = board
            .set_note(
                project_file_id.clone(),
                "Stale".to_owned(),
                "Draft".to_owned(),
                3,
                2_000,
            )
            .unwrap_err();
        assert_eq!(
            stale_error.diagnostic().diagnostic_code.as_str(),
            "project_note_revision_conflict"
        );
        assert_eq!(
            board
                .get_note(project_file_id.clone())
                .unwrap()
                .revision_number,
            4
        );
        let unknown_revision = board
            .restore_note_revision(project_file_id.clone(), 99, 4, 2_000)
            .unwrap_err();
        assert_eq!(unknown_revision.user().code, ErrorCode::NotFound);
        assert_eq!(
            unknown_revision.diagnostic().diagnostic_code.as_str(),
            "unknown_project_note_revision"
        );

        // Unknown files are the fixed not_found envelope on all note commands.
        for envelope in [
            serde_json::to_value(handle_get_project_note(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": "missing-file",
                })),
            ))
            .unwrap(),
            serde_json::to_value(handle_get_project_note_history(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": "missing-file",
                })),
            ))
            .unwrap(),
            serde_json::to_value(handle_set_project_note(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": "missing-file",
                    "title": "T",
                    "body": "B",
                    "baseRevision": 0,
                })),
            ))
            .unwrap(),
            serde_json::to_value(handle_restore_project_note_revision(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": "missing-file",
                    "revisionNumber": 1,
                    "baseRevision": 0,
                })),
            ))
            .unwrap(),
        ] {
            assert_eq!(envelope["error"]["code"], "not_found");
        }

        // Oversize text, missing/negative base revisions, unknown fields, and
        // wrong schema versions are invalid_request and never log note text.
        let oversize_body = "x".repeat(MAX_PROJECT_NOTE_BODY_CHARS + 1);
        for request in [
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "T",
                "body": oversize_body,
                "baseRevision": 4,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "T",
                "body": "B",
                "baseRevision": -1,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "T",
                "body": "B",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Secret note text",
                "body": "B",
                "baseRevision": 4,
                "extra": true,
            }),
            json!({
                "schemaVersion": 2,
                "projectFileId": project_file_id,
                "title": "T",
                "body": "B",
                "baseRevision": 4,
            }),
        ] {
            let rejected =
                serde_json::to_value(handle_set_project_note(&commands, &board, Some(request)))
                    .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        for request in [
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "beforeRevision": 0,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "extra": true,
            }),
            json!({
                "schemaVersion": 2,
                "projectFileId": project_file_id,
            }),
        ] {
            let rejected = serde_json::to_value(handle_get_project_note_history(
                &commands,
                &board,
                Some(request),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        for request in [
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "revisionNumber": 0,
                "baseRevision": 4,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "revisionNumber": 1,
                "baseRevision": -1,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "revisionNumber": 1,
                "baseRevision": 4,
                "extra": true,
            }),
            json!({
                "schemaVersion": 2,
                "projectFileId": project_file_id,
                "revisionNumber": 1,
                "baseRevision": 4,
            }),
        ] {
            let rejected = serde_json::to_value(handle_restore_project_note_revision(
                &commands,
                &board,
                Some(request),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        let wrong_version = serde_json::to_value(handle_get_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 2,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(wrong_version["error"]["code"], "invalid_request");

        // User note text never reaches diagnostic/log records.
        let events = format!("{:?}", logs.events());
        assert!(!events.contains("Bassline ideas"));
        assert!(!events.contains("Second bar needs a shorter tail"));
        assert!(!events.contains("Secret note text"));
        assert!(!events.contains("Should not persist"));
    }

    #[test]
    fn board_fields_and_tags_update_and_validate() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);

        let (commands, _) = runtime();
        let updated = serde_json::to_value(handle_set_board_fields(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "rating": 4,
                "priority": "high",
                "isFavorite": true,
                "disposition": "abandoned",
            })),
        ))
        .unwrap();
        assert_eq!(updated["status"], "ok");
        assert_eq!(updated["data"]["rating"], 4);
        assert_eq!(updated["data"]["priority"], "high");
        assert_eq!(updated["data"]["isFavorite"], true);
        assert_eq!(updated["data"]["disposition"], "abandoned");

        let (commands, _) = runtime();
        let tagged = serde_json::to_value(handle_set_board_tags(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "tags": ["Demo", "live"],
            })),
        ))
        .unwrap();
        assert_eq!(tagged["status"], "ok");
        assert_eq!(tagged["data"]["tags"], json!(["Demo", "live"]));

        // Clearing the rating keeps the other quick fields.
        let (commands, _) = runtime();
        let cleared = serde_json::to_value(handle_set_board_fields(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "rating": null,
            })),
        ))
        .unwrap();
        assert_eq!(cleared["data"]["rating"], serde_json::Value::Null);
        assert_eq!(cleared["data"]["priority"], "high");

        // An omitted rating leaves the cleared state alone (partial update).
        let (commands, _) = runtime();
        let partial = serde_json::to_value(handle_set_board_fields(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "priority": "low",
            })),
        ))
        .unwrap();
        assert_eq!(partial["status"], "ok");
        assert_eq!(partial["data"]["rating"], serde_json::Value::Null);
        assert_eq!(partial["data"]["priority"], "low");

        // Invalid values and duplicate normalized tags fail closed.
        for payload in [
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "rating": 6,
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "priority": "urgent",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "disposition": "done",
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            }),
        ] {
            let (commands, _) = runtime();
            let rejected =
                serde_json::to_value(handle_set_board_fields(&commands, &board, Some(payload)))
                    .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        for payload in [
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "tags": ["Demo", " demo "],
            }),
            json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "tags": [""],
            }),
        ] {
            let (commands, _) = runtime();
            let rejected =
                serde_json::to_value(handle_set_board_tags(&commands, &board, Some(payload)))
                    .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }

        let (commands, _) = runtime();
        let unknown = serde_json::to_value(handle_set_board_tags(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": "missing-file",
                "tags": ["Demo"],
            })),
        ))
        .unwrap();
        assert_eq!(unknown["error"]["code"], "not_found");
    }

    #[test]
    fn board_mutations_reject_detached_projects_without_writing() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let root_id = {
            let database = board.database.lock().unwrap();
            database.list_scan_roots().unwrap()[0].id.clone()
        };
        let (commands, _) = runtime();
        let initial = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": 25,
            })),
        ))
        .unwrap();
        assert_eq!(initial["status"], "ok");
        board
            .database
            .lock()
            .unwrap()
            .remove_scan_root_at(&root_id, 1_000)
            .unwrap();
        let before_fields = board
            .database
            .lock()
            .unwrap()
            .get_project_board_fields(&project_file_id)
            .unwrap();

        let (commands, _) = runtime();
        let progress = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": 40,
            })),
        ))
        .unwrap();
        assert_eq!(progress["error"]["code"], "not_found");
        assert_eq!(
            board
                .database
                .lock()
                .unwrap()
                .get_project_board_state(&project_file_id)
                .unwrap(),
            ("ws_idea".to_owned(), Some(25))
        );

        let (commands, _) = runtime();
        let stage = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": "ws_sketch",
            })),
        ))
        .unwrap();
        assert_eq!(stage["error"]["code"], "not_found");
        assert_eq!(
            board
                .database
                .lock()
                .unwrap()
                .get_project_board_state(&project_file_id)
                .unwrap(),
            ("ws_idea".to_owned(), Some(25))
        );

        let (commands, _) = runtime();
        let fields = serde_json::to_value(handle_set_board_fields(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "rating": 5,
            })),
        ))
        .unwrap();
        assert_eq!(fields["error"]["code"], "not_found");
        assert_eq!(
            board
                .database
                .lock()
                .unwrap()
                .get_project_board_fields(&project_file_id)
                .unwrap(),
            before_fields
        );

        let (commands, _) = runtime();
        let tags = serde_json::to_value(handle_set_board_tags(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "tags": ["Demo"],
            })),
        ))
        .unwrap();
        assert_eq!(tags["error"]["code"], "not_found");
        assert_eq!(
            board
                .database
                .lock()
                .unwrap()
                .get_project_board_fields(&project_file_id)
                .unwrap(),
            before_fields
        );

        let (commands, _) = runtime();
        for archived in [true, false] {
            let archive = serde_json::to_value(handle_set_project_archived(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "archived": archived,
                })),
            ))
            .unwrap();
            assert_eq!(archive["error"]["code"], "not_found", "archived {archived}");
        }
    }

    #[test]
    fn board_fields_reject_explicit_null_without_partial_update() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let (commands, _) = runtime();
        let seeded = serde_json::to_value(handle_set_board_fields(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "rating": 4,
                "priority": "high",
                "isFavorite": true,
                "disposition": "abandoned",
            })),
        ))
        .unwrap();
        assert_eq!(seeded["status"], "ok");

        for field in ["priority", "isFavorite", "disposition"] {
            let mut payload = json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "rating": 3,
            });
            payload[field] = serde_json::Value::Null;
            let (commands, _) = runtime();
            let rejected =
                serde_json::to_value(handle_set_board_fields(&commands, &board, Some(payload)))
                    .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
            let persisted = board
                .database
                .lock()
                .unwrap()
                .get_project_board_fields(&project_file_id)
                .unwrap();
            assert_eq!(persisted.rating, Some(4), "rating after null {field}");
            assert_eq!(persisted.priority, "high");
            assert!(persisted.is_favorite);
            assert_eq!(persisted.disposition, "abandoned");
        }
    }

    #[test]
    fn board_note_and_tag_bounds_match_utf16_client_contract() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let (commands, _) = runtime();
        for (title, body) in [
            ("😀".repeat(101), "ok".to_owned()),
            ("Title".to_owned(), "😀".repeat(20_001)),
        ] {
            let rejected = serde_json::to_value(handle_set_project_note(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "title": title,
                    "body": body,
                    "baseRevision": 0,
                })),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        let rejected_tag = serde_json::to_value(handle_set_board_tags(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "tags": ["😀".repeat(21)],
            })),
        ))
        .unwrap();
        assert_eq!(rejected_tag["error"]["code"], "invalid_request");

        let accepted_note = serde_json::to_value(handle_set_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "😀".repeat(100),
                "body": "ok",
                "baseRevision": 0,
            })),
        ))
        .unwrap();
        assert_eq!(accepted_note["status"], "ok");
        let accepted_tags = serde_json::to_value(handle_set_board_tags(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "tags": ["😀".repeat(20)],
            })),
        ))
        .unwrap();
        assert_eq!(accepted_tags["status"], "ok");
    }

    #[test]
    fn board_filters_reject_invalid_or_unbounded_values() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let _project_file_id = seed_scan(&board);
        let (commands, _) = runtime();
        let read = |filters: serde_json::Value| {
            serde_json::to_value(handle_get_board(
                &commands,
                &board,
                Some(json!({"schemaVersion": 1, "filters": filters})),
            ))
            .unwrap()
        };
        let valid = read(json!({
            "search": "song",
            "presence": "present",
            "tags": ["Demo"],
            "tagMode": "or",
            "query": "priority:none",
            "rating": 5,
            "priority": "none",
            "disposition": "normal",
            "albumMode": "and",
            "genreMode": "and",
        }));
        assert_eq!(valid["status"], "ok");

        for filters in [
            json!({"priority": "urgent"}),
            json!({"presence": "maybe"}),
            json!({"rating": 99}),
            json!({"disposition": "done"}),
            json!({"tagMode": "xor", "tags": ["Demo"]}),
            json!({"albumMode": "xor"}),
            json!({"genreMode": "xor"}),
            json!({"tags": [""]}),
            json!({"tags": ["😀".repeat(21)]}),
            json!({"stageId": "ws\nidea"}),
            json!({"search": "x".repeat(161)}),
            json!({"search": "private\nmarker"}),
            json!({"query": "x ".repeat(257)}),
            json!({"tags": (0..65).map(|index| format!("tag-{index}")).collect::<Vec<_>>()}),
            json!({"albums": (0..65).map(|index| format!("album-{index}")).collect::<Vec<_>>()}),
            json!({"albums": [""]}),
            json!({"albums": ["album\nid"]}),
            json!({"albums": ["a".repeat(129)]}),
            json!({"genres": (0..65).map(|index| format!("genre-{index}")).collect::<Vec<_>>()}),
        ] {
            let error = read(filters);
            assert_eq!(error["status"], "error");
            assert_eq!(error["error"]["code"], "invalid_request");
        }
    }

    #[test]
    fn board_ids_reject_malformed_opaque_values() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let (commands, _) = runtime();
        for id in [
            "project/path".to_owned(),
            "project\\path".to_owned(),
            "project\npath".to_owned(),
            "p".repeat(129),
        ] {
            let note = serde_json::to_value(handle_get_project_note(
                &commands,
                &board,
                Some(json!({"schemaVersion": 1, "projectFileId": id})),
            ))
            .unwrap();
            assert_eq!(note["error"]["code"], "invalid_request");
            let progress = serde_json::to_value(handle_set_board_progress(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": id,
                    "progressPercent": 40,
                })),
            ))
            .unwrap();
            assert_eq!(progress["error"]["code"], "invalid_request");
            let tags = serde_json::to_value(handle_set_board_tags(
                &commands,
                &board,
                Some(json!({"schemaVersion": 1, "projectFileId": id, "tags": []})),
            ))
            .unwrap();
            assert_eq!(tags["error"]["code"], "invalid_request");
            let archived = serde_json::to_value(handle_set_project_archived(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": id,
                    "archived": true,
                })),
            ))
            .unwrap();
            assert_eq!(archived["error"]["code"], "invalid_request");
        }
        for stage_id in ["ws/idea".to_owned(), "ws\nidea".to_owned(), "s".repeat(129)] {
            let rejected = serde_json::to_value(handle_set_board_stage(
                &commands,
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "projectFileId": project_file_id,
                    "stageId": stage_id,
                })),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        let unknown = serde_json::to_value(handle_get_project_note(
            &commands,
            &board,
            Some(json!({"schemaVersion": 1, "projectFileId": "missing-file"})),
        ))
        .unwrap();
        assert_eq!(unknown["error"]["code"], "not_found");
    }

    #[test]
    fn board_note_timestamps_reject_unsafe_json_integers() {
        let directory = TestDirectory::new();
        let board = test_service(&directory);
        let project_file_id = seed_scan(&board);
        let logs = Arc::new(RecordingLogSink::default());
        let commands = CommandRuntime::new(
            Arc::new(FakeClock::new(9_007_199_254_740_992)),
            Arc::new(FakeIdGenerator::new(1)),
            logs,
        );
        let rejected = serde_json::to_value(handle_set_project_note(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "title": "Title",
                "body": "Body",
                "baseRevision": 0,
            })),
        ))
        .unwrap();
        assert_eq!(rejected["status"], "error");
        assert_eq!(rejected["error"]["code"], "internal");
        let saved = board
            .database
            .lock()
            .unwrap()
            .get_project_note(&project_file_id)
            .unwrap();
        assert_eq!(saved.revision_number, 0);
        assert_eq!(saved.updated_at_ms, None);
    }

    #[test]
    fn board_clocks_accept_the_exact_safe_integer_boundary_and_fail_closed_above_it() {
        let directory = TestDirectory::new();
        let clock = Arc::new(FakeClock::new(MAX_SAFE_JSON_INTEGER as u64));
        let board = BoardService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("board test db"),
            )),
            clock.clone(),
        );
        let commands = CommandRuntime::new(
            clock.clone(),
            Arc::new(FakeIdGenerator::new(1)),
            Arc::new(RecordingLogSink::default()),
        );
        let project_file_id = seed_scan(&board);

        // Exact boundary is a legitimate timestamp for every board command.
        let archive = serde_json::to_value(handle_set_project_archived(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "archived": true,
            })),
        ))
        .unwrap();
        assert_eq!(archive["status"], "ok");
        assert_eq!(archive["data"]["archived"], true);

        let staged = serde_json::to_value(handle_set_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "stageId": "ws_sketch",
            })),
        ))
        .unwrap();
        assert_eq!(staged["status"], "ok");
        assert_eq!(staged["data"]["stageId"], "ws_sketch");

        let progressed = serde_json::to_value(handle_set_board_progress(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
                "progressPercent": 40,
            })),
        ))
        .unwrap();
        assert_eq!(progressed["status"], "ok");
        assert_eq!(progressed["data"]["progressPercent"], 40);

        let deleted = serde_json::to_value(handle_delete_board_stage(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "stageId": "ws_arrangement",
                "replacementStageId": null,
            })),
        ))
        .unwrap();
        assert_eq!(deleted["status"], "ok");
        assert_eq!(deleted["data"]["stages"].as_array().unwrap().len(), 4);

        // One past the JS-safe integer boundary and a saturated u64 clock must
        // fail closed before writing, never pass i64::MAX or truncate.
        for overflow in [9_007_199_254_740_992_u64, u64::MAX] {
            clock.set(overflow);
            let cases = [
                serde_json::to_value(handle_set_project_archived(
                    &commands,
                    &board,
                    Some(json!({
                        "schemaVersion": 1,
                        "projectFileId": project_file_id,
                        "archived": false,
                    })),
                ))
                .unwrap(),
                serde_json::to_value(handle_set_board_stage(
                    &commands,
                    &board,
                    Some(json!({
                        "schemaVersion": 1,
                        "projectFileId": project_file_id,
                        "stageId": "ws_idea",
                    })),
                ))
                .unwrap(),
                serde_json::to_value(handle_set_board_progress(
                    &commands,
                    &board,
                    Some(json!({
                        "schemaVersion": 1,
                        "projectFileId": project_file_id,
                        "progressPercent": 80,
                    })),
                ))
                .unwrap(),
                serde_json::to_value(handle_delete_board_stage(
                    &commands,
                    &board,
                    Some(json!({
                        "schemaVersion": 1,
                        "stageId": "ws_mix",
                        "replacementStageId": null,
                    })),
                ))
                .unwrap(),
                serde_json::to_value(handle_get_board(
                    &commands,
                    &board,
                    Some(json!({"schemaVersion": 1})),
                ))
                .unwrap(),
                serde_json::to_value(handle_get_project_detail(
                    &commands,
                    &board,
                    Some(json!({
                        "schemaVersion": 1,
                        "projectFileId": project_file_id,
                    })),
                ))
                .unwrap(),
            ];
            for envelope in cases {
                assert_eq!(envelope["status"], "error", "{overflow} {envelope}");
                assert_eq!(envelope["error"]["code"], "internal", "{overflow}");
            }
        }

        // Rejected commands left the boundary-stamped state untouched.
        clock.set(1_234);
        let detail = serde_json::to_value(handle_get_project_detail(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "projectFileId": project_file_id,
            })),
        ))
        .unwrap();
        assert_eq!(detail["status"], "ok");
        assert_eq!(detail["data"]["project"]["stageId"], "ws_sketch");
        assert_eq!(detail["data"]["project"]["progressPercent"], 40);
        assert_eq!(detail["data"]["stages"].as_array().unwrap().len(), 4);
        let archived = serde_json::to_value(handle_get_board(
            &commands,
            &board,
            Some(json!({
                "schemaVersion": 1,
                "filters": {"archiveScope": "archived"},
            })),
        ))
        .unwrap();
        assert_eq!(archived["data"]["totalProjects"], 1);
    }
}
