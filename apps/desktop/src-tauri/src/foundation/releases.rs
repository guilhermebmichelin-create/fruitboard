//! Native release commands. The renderer receives only bounded IDs and
//! release/track summaries; SQLite remains the only storage authority.

use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};
use fruitboard_storage::{
    CoverThumbnail, Database, MAX_RELEASE_NOTES_UTF16_UNITS, MAX_RELEASE_PAGE_SIZE,
    MAX_RELEASE_TRACKS, ProjectRelease, ProjectReleasePage, ProjectVersionPicks, Release,
    ReleaseKind, ReleaseListScope, ReleaseTrack, ReleaseTrackAudioCandidates, ReleaseTrackList,
    ReleaseTrackVersionList,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_RELEASE_REQUEST_BYTES: usize = 80 * 1024;
const MAX_RELEASE_ID_BYTES: usize = 128;
const MAX_RELEASE_TITLE_CHARS: usize = 200;
const MAX_SAFE_JSON_INTEGER: i64 = 9_007_199_254_740_991;
const DEFAULT_RELEASE_PAGE_SIZE: usize = 50;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateReleaseRequest {
    schema_version: u64,
    title: String,
    kind: ReleaseKind,
    #[serde(default)]
    notes: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RenameReleaseRequest {
    schema_version: u64,
    release_id: String,
    title: String,
    kind: Option<ReleaseKind>,
    notes: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ArchiveReleaseRequest {
    schema_version: u64,
    release_id: String,
    archived: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct DeleteReleaseRequest {
    schema_version: u64,
    release_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListReleasesRequest {
    schema_version: u64,
    /// `active`, `archived` or `all`. Omitted reads the active index, so an
    /// archived release is hidden from active lists until explicitly asked.
    #[serde(default)]
    archive_scope: Option<ReleaseListScope>,
    #[serde(default)]
    page_size: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetReleaseAudioRequirementRequest {
    schema_version: u64,
    release_id: String,
    requires_audio: bool,
}

/// The active index scope used when a list request omits `archiveScope`.
fn default_list_scope(scope: Option<ReleaseListScope>) -> ReleaseListScope {
    scope.unwrap_or(ReleaseListScope::Active)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseDeletedResponse {
    release_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseListResponse {
    releases: Vec<Release>,
    next_cursor: Option<String>,
    has_more: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AddProjectToReleaseRequest {
    schema_version: u64,
    release_id: String,
    project_id: Option<String>,
    project_file_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RemoveReleaseMembershipRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseMembershipRemovedResponse {
    release_id: String,
    project_id: String,
    removed: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ReorderReleaseTracksRequest {
    schema_version: u64,
    release_id: String,
    project_ids: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListReleaseTracksRequest {
    schema_version: u64,
    release_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListProjectReleasesRequest {
    schema_version: u64,
    project_id: String,
    #[serde(default)]
    archive_scope: Option<ReleaseListScope>,
    #[serde(default)]
    page_size: Option<usize>,
    #[serde(default)]
    cursor: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct UndoRemoveReleaseMembershipRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListReleaseTrackAudioRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetProjectVersionPicksRequest {
    schema_version: u64,
    project_id: String,
}

// Keep this as a required enum field so serde rejects omitted replacement
// fields; an explicit JSON null still means that the pick is cleared.
#[derive(Deserialize)]
#[serde(untagged)]
enum RequiredNullableString {
    Value(String),
    Clear(()),
}

impl RequiredNullableString {
    fn as_deref(&self) -> Option<&str> {
        match self {
            Self::Value(value) => Some(value),
            Self::Clear(()) => None,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetProjectVersionPicksRequest {
    schema_version: u64,
    project_id: String,
    current_project_file_id: RequiredNullableString,
    final_export_association_id: RequiredNullableString,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetReleaseTrackVersionRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
    project_file_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct BranchReleaseVersionRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
    branch_project_file_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ListReleaseTrackVersionsRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct PickReleaseCoverRequest {
    schema_version: u64,
    release_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RemoveReleaseCoverRequest {
    schema_version: u64,
    release_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetReleaseCoverThumbnailRequest {
    schema_version: u64,
    release_id: String,
}

/// Outcome of the native cover picker, produced in the desktop host so
/// the handler stays testable without a dialog. Cancellation and unreadable
/// picks are ordinary outcomes, never storage mutations.
pub(crate) enum PickedCover {
    Cancelled,
    Bytes(Vec<u8>),
    TooLarge,
    Unreadable,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseCoverPickResponse {
    cancelled: bool,
    release: Option<Release>,
}

/// Preview exchange for one owned cover: `present` carries a bounded PNG
/// thumbnail as base64; `missing` means the owned copy is gone or corrupt
/// (placeholder semantics); `none` means the release has no cover.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseCoverThumbnailResponse {
    release_id: String,
    state: String,
    media_type: Option<String>,
    data_base64: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectReleaseListResponse {
    releases: Vec<ProjectRelease>,
    total_count: i64,
    next_cursor: Option<String>,
    has_more: bool,
}

pub(crate) struct ReleaseService {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
}

impl ReleaseService {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        Self { database, clock }
    }

    fn now_ms(&self) -> Result<i64, AppError> {
        let now = i64::try_from(self.clock.now_millis()).map_err(|_| storage_failed())?;
        if !(0..=MAX_SAFE_JSON_INTEGER).contains(&now) {
            return Err(storage_failed());
        }
        Ok(now)
    }

    #[cfg(test)]
    fn create(&self, title: &str, kind: ReleaseKind) -> Result<Release, AppError> {
        self.create_with_notes(title, kind, "")
    }

    fn create_with_notes(
        &self,
        title: &str,
        kind: ReleaseKind,
        notes: &str,
    ) -> Result<Release, AppError> {
        validate_title(title)?;
        validate_notes(notes)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .create_release_with_notes(title, kind, notes, now_ms)
            .map_err(map_release_error)
    }

    fn rename(
        &self,
        release_id: &str,
        title: &str,
        kind: Option<ReleaseKind>,
        notes: Option<&str>,
    ) -> Result<Release, AppError> {
        validate_id(release_id)?;
        validate_title(title)?;
        if let Some(notes) = notes {
            validate_notes(notes)?;
        }
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .edit_release(release_id, title, kind, notes, now_ms)
            .map_err(map_release_error)
    }

    fn archive(&self, release_id: &str, archived: bool) -> Result<Release, AppError> {
        validate_id(release_id)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .set_release_archived(release_id, archived, now_ms)
            .map_err(map_release_error)
    }

    fn delete(&self, release_id: &str) -> Result<ReleaseDeletedResponse, AppError> {
        validate_id(release_id)?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .delete_release(release_id)
            .map_err(map_release_error)?;
        Ok(ReleaseDeletedResponse {
            release_id: release_id.to_owned(),
        })
    }

    fn set_requires_audio(
        &self,
        release_id: &str,
        requires_audio: bool,
    ) -> Result<Release, AppError> {
        validate_id(release_id)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .set_release_requires_audio(release_id, requires_audio, now_ms)
            .map_err(map_release_error)
    }

    fn pick_cover(
        &self,
        release_id: &str,
        picked: PickedCover,
    ) -> Result<ReleaseCoverPickResponse, AppError> {
        validate_id(release_id)?;
        match picked {
            // Cancellation is an ordinary no-change outcome: a closed
            // dialog yields a cancelled response, never a mutation.
            PickedCover::Cancelled => Ok(ReleaseCoverPickResponse {
                cancelled: true,
                release: None,
            }),
            PickedCover::TooLarge => Err(AppError::new(
                ErrorCode::ResourceLimit,
                DiagnosticCode::CoverImageTooLarge,
            )),
            PickedCover::Unreadable => Err(storage_failed()),
            PickedCover::Bytes(bytes) => {
                let now_ms = self.now_ms()?;
                let release = self
                    .database
                    .lock()
                    .map_err(|_| storage_failed())?
                    .set_release_cover_from_bytes(release_id, &bytes, now_ms)
                    .map_err(map_release_error)?;
                Ok(ReleaseCoverPickResponse {
                    cancelled: false,
                    release: Some(release),
                })
            }
        }
    }

    fn remove_cover(&self, release_id: &str) -> Result<Release, AppError> {
        validate_id(release_id)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .remove_release_cover(release_id, now_ms)
            .map_err(map_release_error)
    }

    fn cover_thumbnail(&self, release_id: &str) -> Result<ReleaseCoverThumbnailResponse, AppError> {
        validate_id(release_id)?;
        let thumbnail = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .release_cover_thumbnail(release_id)
            .map_err(map_release_error)?;
        let (state, media_type, data_base64) = match thumbnail {
            CoverThumbnail::NoCover => ("none", None, None),
            CoverThumbnail::MissingAsset => ("missing", None, None),
            CoverThumbnail::Png(bytes) => (
                "present",
                Some("png".to_owned()),
                Some(BASE64_STANDARD.encode(bytes)),
            ),
        };
        Ok(ReleaseCoverThumbnailResponse {
            release_id: release_id.to_owned(),
            state: state.to_owned(),
            media_type,
            data_base64,
        })
    }

    fn list(
        &self,
        scope: ReleaseListScope,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ReleaseListResponse, AppError> {
        if page_size == 0 || page_size > MAX_RELEASE_PAGE_SIZE {
            return Err(invalid_request());
        }
        let page = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .list_releases_in_scope(scope, page_size, cursor)
            .map_err(map_release_error)?;
        Ok(ReleaseListResponse {
            releases: page.releases,
            next_cursor: page.next_cursor,
            has_more: page.has_more,
        })
    }

    fn add(&self, release_id: &str, project_id: &str) -> Result<ReleaseTrack, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .add_project_to_release(release_id, project_id, now_ms)
            .map_err(map_release_error)
    }

    fn remove(
        &self,
        release_id: &str,
        project_id: &str,
    ) -> Result<ReleaseMembershipRemovedResponse, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .remove_project_from_release(release_id, project_id, now_ms)
            .map_err(map_release_error)?;
        Ok(ReleaseMembershipRemovedResponse {
            release_id: release_id.to_owned(),
            project_id: project_id.to_owned(),
            removed: true,
        })
    }

    fn reorder(
        &self,
        release_id: &str,
        project_ids: &[String],
    ) -> Result<ReleaseTrackList, AppError> {
        validate_id(release_id)?;
        if project_ids.len() > MAX_RELEASE_TRACKS || project_ids.iter().any(|id| !valid_id(id)) {
            return Err(invalid_request());
        }
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .reorder_release_tracks(release_id, project_ids, now_ms)
            .map_err(map_release_error)
    }

    fn list_tracks(&self, release_id: &str) -> Result<ReleaseTrackList, AppError> {
        validate_id(release_id)?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .list_release_tracks(release_id)
            .map_err(map_release_error)
    }

    fn undo_remove(&self, release_id: &str, project_id: &str) -> Result<ReleaseTrack, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .undo_remove_project_from_release(release_id, project_id, now_ms)
            .map_err(map_release_error)
    }

    fn list_track_audio(
        &self,
        release_id: &str,
        project_id: &str,
    ) -> Result<ReleaseTrackAudioCandidates, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .list_release_track_audio_candidates(release_id, project_id)
            .map_err(map_release_error)
    }

    fn project_releases(
        &self,
        scope: ReleaseListScope,
        project_id: &str,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ProjectReleaseListResponse, AppError> {
        validate_id(project_id)?;
        if page_size == 0 || page_size > MAX_RELEASE_PAGE_SIZE {
            return Err(invalid_request());
        }
        let page: ProjectReleasePage = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .list_project_releases_in_scope(scope, project_id, page_size, cursor)
            .map_err(map_release_error)?;
        Ok(ProjectReleaseListResponse {
            releases: page.releases,
            total_count: page.total_count,
            next_cursor: page.next_cursor,
            has_more: page.has_more,
        })
    }

    fn set_project_version_picks(
        &self,
        project_id: &str,
        current_project_file_id: Option<&str>,
        final_export_association_id: Option<&str>,
    ) -> Result<ProjectVersionPicks, AppError> {
        validate_id(project_id)?;
        if current_project_file_id.is_some_and(|id| !valid_id(id))
            || final_export_association_id.is_some_and(|id| !valid_id(id))
        {
            return Err(invalid_request());
        }
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .set_project_version_picks(
                project_id,
                current_project_file_id,
                final_export_association_id,
                now_ms,
            )
            .map_err(map_release_error)
    }

    fn project_version_picks(&self, project_id: &str) -> Result<ProjectVersionPicks, AppError> {
        validate_id(project_id)?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .get_project_version_picks(project_id)
            .map_err(map_release_error)
    }

    fn set_track_version(
        &self,
        release_id: &str,
        project_id: &str,
        project_file_id: Option<&str>,
    ) -> Result<ReleaseTrack, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        if project_file_id.is_some_and(|id| !valid_id(id)) {
            return Err(invalid_request());
        }
        let now_ms = self.now_ms()?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_release_track_version(release_id, project_id, project_file_id, now_ms)
            .map_err(map_release_error)?;
        database
            .list_release_tracks(release_id)
            .map_err(map_release_error)?
            .tracks
            .into_iter()
            .find(|track| track.project_id == project_id)
            .ok_or_else(storage_failed)
    }

    fn branch_version(
        &self,
        release_id: &str,
        project_id: &str,
        branch_project_file_id: &str,
    ) -> Result<ReleaseTrack, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        validate_id(branch_project_file_id)?;
        let now_ms = self.now_ms()?;
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .branch_release_version(release_id, project_id, branch_project_file_id, now_ms)
            .map_err(map_release_error)?;
        database
            .list_release_tracks(release_id)
            .map_err(map_release_error)?
            .tracks
            .into_iter()
            .find(|track| track.project_id == project_id)
            .ok_or_else(storage_failed)
    }

    fn list_track_versions(
        &self,
        release_id: &str,
        project_id: &str,
    ) -> Result<ReleaseTrackVersionList, AppError> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        let versions = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .list_release_track_versions(release_id, project_id)
            .map_err(map_release_error)?;
        Ok(ReleaseTrackVersionList {
            release_id: release_id.to_owned(),
            project_id: project_id.to_owned(),
            versions,
        })
    }
}

fn bounded_json(value: Option<serde_json::Value>) -> Result<serde_json::Value, AppError> {
    let Some(value) = value else {
        return Err(invalid_request());
    };
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid_request())?;
    if bytes.len() > MAX_RELEASE_REQUEST_BYTES {
        return Err(invalid_request());
    }
    Ok(value)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_RELEASE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn validate_id(value: &str) -> Result<(), AppError> {
    if valid_id(value) {
        Ok(())
    } else {
        Err(invalid_request())
    }
}

fn validate_notes(value: &str) -> Result<(), AppError> {
    if value.contains('\0') || value.encode_utf16().count() > MAX_RELEASE_NOTES_UTF16_UNITS {
        return Err(invalid_request());
    }
    Ok(())
}

fn validate_title(value: &str) -> Result<(), AppError> {
    let title = value.trim();
    if title.is_empty()
        || title.chars().count() > MAX_RELEASE_TITLE_CHARS
        || title.chars().any(char::is_control)
    {
        Err(invalid_request())
    } else {
        Ok(())
    }
}

fn map_release_error(error: fruitboard_storage::StorageError) -> AppError {
    match error {
        fruitboard_storage::StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownRelease)
        }
        fruitboard_storage::StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::ReleaseConflict)
        }
        fruitboard_storage::StorageError::Busy => {
            AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
        }
        fruitboard_storage::StorageError::InvalidCoverImage => AppError::new(
            ErrorCode::Unsupported,
            DiagnosticCode::CoverImageUnsupported,
        ),
        fruitboard_storage::StorageError::CoverImageTooLarge => {
            AppError::new(ErrorCode::ResourceLimit, DiagnosticCode::CoverImageTooLarge)
        }
        fruitboard_storage::StorageError::InvalidCursor => invalid_request(),
        other => map_storage_error(other),
    }
}

pub(crate) fn handle_create_release(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<Release> {
    commands.execute("create_release", move || {
        let request: CreateReleaseRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.create_with_notes(&request.title, request.kind, &request.notes)
    })
}

pub(crate) fn handle_rename_release(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<Release> {
    commands.execute("rename_release", move || {
        let request: RenameReleaseRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.rename(
            &request.release_id,
            &request.title,
            request.kind,
            request.notes.as_deref(),
        )
    })
}

pub(crate) fn handle_archive_release(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<Release> {
    commands.execute("archive_release", move || {
        let request: ArchiveReleaseRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.archive(&request.release_id, request.archived)
    })
}

pub(crate) fn handle_delete_release(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseDeletedResponse> {
    commands.execute("delete_release", move || {
        let request: DeleteReleaseRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.delete(&request.release_id)
    })
}

pub(crate) fn handle_set_release_audio_requirement(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<Release> {
    commands.execute("set_release_audio_requirement", move || {
        let request: SetReleaseAudioRequirementRequest =
            decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.set_requires_audio(&request.release_id, request.requires_audio)
    })
}

pub(crate) fn handle_list_releases(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseListResponse> {
    commands.execute("list_releases", move || {
        let request: ListReleasesRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.list(
            default_list_scope(request.archive_scope),
            request.page_size.unwrap_or(DEFAULT_RELEASE_PAGE_SIZE),
            request.cursor.as_deref(),
        )
    })
}

pub(crate) fn handle_add_project_to_release(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrack> {
    commands.execute("add_project_to_release", move || {
        let request: AddProjectToReleaseRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        match (request.project_id, request.project_file_id) {
            (Some(project), None) => releases.add(&request.release_id, &project),
            (None, Some(file)) => {
                validate_id(&request.release_id)?;
                validate_id(&file)?;
                let now_ms = releases.now_ms()?;
                releases
                    .database
                    .lock()
                    .map_err(|_| storage_failed())?
                    .add_file_to_release(&request.release_id, &file, now_ms)
                    .map_err(map_release_error)
            }
            _ => Err(invalid_request()),
        }
    })
}

pub(crate) fn handle_remove_release_membership(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseMembershipRemovedResponse> {
    commands.execute("remove_release_membership", move || {
        let request: RemoveReleaseMembershipRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.remove(&request.release_id, &request.project_id)
    })
}

pub(crate) fn handle_reorder_release_tracks(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrackList> {
    commands.execute("reorder_release_tracks", move || {
        let request: ReorderReleaseTracksRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.reorder(&request.release_id, &request.project_ids)
    })
}

pub(crate) fn handle_list_release_tracks(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrackList> {
    commands.execute("list_release_tracks", move || {
        let request: ListReleaseTracksRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.list_tracks(&request.release_id)
    })
}

pub(crate) fn handle_list_project_releases(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectReleaseListResponse> {
    commands.execute("list_project_releases", move || {
        let request: ListProjectReleasesRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.project_releases(
            default_list_scope(request.archive_scope),
            &request.project_id,
            request.page_size.unwrap_or(DEFAULT_RELEASE_PAGE_SIZE),
            request.cursor.as_deref(),
        )
    })
}

pub(crate) fn handle_undo_remove_release_membership(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrack> {
    commands.execute("undo_remove_release_membership", move || {
        let request: UndoRemoveReleaseMembershipRequest =
            decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.undo_remove(&request.release_id, &request.project_id)
    })
}

pub(crate) fn handle_list_release_track_audio(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrackAudioCandidates> {
    commands.execute("list_release_track_audio", move || {
        let request: ListReleaseTrackAudioRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.list_track_audio(&request.release_id, &request.project_id)
    })
}

pub(crate) fn handle_get_project_version_picks(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectVersionPicks> {
    commands.execute("get_project_version_picks", move || {
        let request: GetProjectVersionPicksRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.project_version_picks(&request.project_id)
    })
}

pub(crate) fn handle_set_project_version_picks(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectVersionPicks> {
    commands.execute("set_project_version_picks", move || {
        let request: SetProjectVersionPicksRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.set_project_version_picks(
            &request.project_id,
            request.current_project_file_id.as_deref(),
            request.final_export_association_id.as_deref(),
        )
    })
}

pub(crate) fn handle_set_release_track_version(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrack> {
    commands.execute("set_release_track_version", move || {
        let request: SetReleaseTrackVersionRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.set_track_version(
            &request.release_id,
            &request.project_id,
            request.project_file_id.as_deref(),
        )
    })
}

pub(crate) fn handle_branch_release_version(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrack> {
    commands.execute("branch_release_version", move || {
        let request: BranchReleaseVersionRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.branch_version(
            &request.release_id,
            &request.project_id,
            &request.branch_project_file_id,
        )
    })
}

pub(crate) fn handle_list_release_track_versions(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseTrackVersionList> {
    commands.execute("list_release_track_versions", move || {
        let request: ListReleaseTrackVersionsRequest =
            decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.list_track_versions(&request.release_id, &request.project_id)
    })
}

pub(crate) fn handle_pick_release_cover(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
    picked: PickedCover,
) -> CommandEnvelope<ReleaseCoverPickResponse> {
    commands.execute("pick_release_cover", move || {
        let request: PickReleaseCoverRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.pick_cover(&request.release_id, picked)
    })
}

pub(crate) fn handle_remove_release_cover(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<Release> {
    commands.execute("remove_release_cover", move || {
        let request: RemoveReleaseCoverRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.remove_cover(&request.release_id)
    })
}

pub(crate) fn handle_get_release_cover_thumbnail(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseCoverThumbnailResponse> {
    commands.execute("get_release_cover_thumbnail", move || {
        let request: GetReleaseCoverThumbnailRequest =
            decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.cover_thumbnail(&request.release_id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::board::{BoardService, handle_get_board};
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use fruitboard_storage::{ScanKind, ScanObservation};
    use serde_json::json;
    use std::path::PathBuf;

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
            let sequence = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "fruitboard-releases-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("release test directory");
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

    fn service(directory: &TestDirectory) -> ReleaseService {
        ReleaseService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("release test db"),
            )),
            Arc::new(FakeClock::new(1_234)),
        )
    }

    fn runtime() -> CommandRuntime {
        CommandRuntime::new(
            Arc::new(FakeClock::new(1_234)),
            Arc::new(FakeIdGenerator::new(1)),
            Arc::new(RecordingLogSink::default()),
        )
    }

    fn seed_project(releases: &ReleaseService) -> String {
        let mut database = releases.database.lock().unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        database.begin_scan_session("release-session", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("release-session", 3, 100)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                4,
            )
            .unwrap();
        database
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
        database
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                6,
            )
            .unwrap();
        database.read_board().unwrap().entries[0]
            .project_file_id
            .clone()
    }

    fn seed_project_and_branch_file(releases: &ReleaseService) -> (String, String) {
        let mut database = releases.database.lock().unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        database.begin_scan_session("release-session", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("release-session", 3, 100)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                4,
            )
            .unwrap();
        database
            .stage_scan_observations(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                5,
                &[
                    ScanObservation {
                        locator_key: "v1:i:song.flp".to_owned(),
                        relative_path: "song.flp".to_owned(),
                        byte_size: 10,
                        modified_at_ns: 10,
                        identity: None,
                    },
                    ScanObservation {
                        locator_key: "v1:i:branch.flp".to_owned(),
                        relative_path: "branch.flp".to_owned(),
                        byte_size: 11,
                        modified_at_ns: 11,
                        identity: None,
                    },
                ],
            )
            .unwrap();
        database
            .publish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                6,
            )
            .unwrap();
        let board = database.read_board().unwrap();
        let source = board
            .entries
            .iter()
            .find(|entry| entry.file_name == "song.flp")
            .unwrap()
            .project_file_id
            .clone();
        let branch = board
            .entries
            .iter()
            .find(|entry| entry.file_name == "branch.flp")
            .unwrap()
            .project_file_id
            .clone();
        (source, branch)
    }

    #[test]
    fn native_commands_round_trip_releases_memberships_and_summary() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let project_id = seed_project(&releases);

        let created = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "title": "  First album  ",
                "notes": "Original liner notes",
                "kind": "album"
            })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        assert_eq!(created["data"]["title"], "First album");
        assert_eq!(created["data"]["kind"], "album");
        assert_eq!(created["data"]["completion"]["isReady"], false);
        let release_id = created["data"]["id"].as_str().unwrap().to_owned();

        let renamed = serde_json::to_value(handle_rename_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "title": "Renamed album"
            })),
        ))
        .unwrap();
        assert_eq!(renamed["data"]["title"], "Renamed album");
        assert_eq!(renamed["data"]["notes"], "Original liner notes");
        let edit = |notes: &str| {
            serde_json::to_value(handle_rename_release(
                &runtime(),
                &releases,
                Some(json!({"schemaVersion": 1, "releaseId": release_id,
                    "title": "Renamed album", "kind": "ep", "notes": notes})),
            ))
            .unwrap()
        };
        let limit = "𝄞".repeat(10_000);
        let edited = edit(&limit);
        assert_eq!(edited["data"]["kind"], "ep");
        assert_eq!(edited["data"]["notes"], limit);
        assert_ne!(edit(&format!("{limit}x"))["status"], "ok");
        assert_eq!(edit("")["data"]["notes"], "");

        let archived = serde_json::to_value(handle_archive_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "archived": true
            })),
        ))
        .unwrap();
        assert_eq!(archived["data"]["archivedAtMs"], 1_234);
        let active_releases = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1})),
        ))
        .unwrap();
        assert_eq!(active_releases["status"], "ok");
        assert!(
            active_releases["data"]["releases"]
                .as_array()
                .unwrap()
                .is_empty()
        );
        for scope in ["archived", "all"] {
            let listed_releases = serde_json::to_value(handle_list_releases(
                &runtime(),
                &releases,
                Some(json!({"schemaVersion": 1, "archiveScope": scope})),
            ))
            .unwrap();
            assert_eq!(
                listed_releases["data"]["releases"]
                    .as_array()
                    .unwrap()
                    .len(),
                1,
                "scope {scope}"
            );
            assert_eq!(
                listed_releases["data"]["releases"][0]["archivedAtMs"],
                1_234
            );
        }
        let bad_scope = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "archiveScope": "everything"})),
        ))
        .unwrap();
        assert_eq!(bad_scope["error"]["code"], "invalid_request");
        let unarchived = serde_json::to_value(handle_archive_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "archived": false
            })),
        ))
        .unwrap();
        assert_eq!(unarchived["data"]["archivedAtMs"], serde_json::Value::Null);

        let added = serde_json::to_value(handle_add_project_to_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");
        assert_eq!(added["data"]["rankKey"], 0);
        assert_eq!(added["data"]["trackNumber"], 1);

        let listed = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(listed["data"]["tracks"].as_array().unwrap().len(), 1);
        assert_eq!(listed["data"]["release"]["completion"]["activeTracks"], 1);

        let listed_project = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(
            listed_project["data"]["releases"].as_array().unwrap().len(),
            1
        );

        let reordered = serde_json::to_value(handle_reorder_release_tracks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "projectIds": [project_id.clone()]
            })),
        ))
        .unwrap();
        assert_eq!(reordered["data"]["tracks"][0]["rankKey"], 0);

        let duplicate = serde_json::to_value(handle_add_project_to_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(duplicate["error"]["code"], "conflict");

        let removed = serde_json::to_value(handle_remove_release_membership(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(removed["data"]["removed"], true);
        let after_remove = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id
            })),
        ))
        .unwrap();
        assert!(
            after_remove["data"]["tracks"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn release_notes_over_limit_create_and_edit_leave_stored_notes_unchanged() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        // Exactly 20,000 UTF-16 units; one more unit is over the limit.
        let exact_limit = "𝄞".repeat(10_000);
        let over_limit = format!("{exact_limit}x");

        let rejected_create = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "title": "Notes album",
                "kind": "album",
                "notes": over_limit
            })),
        ))
        .unwrap();
        assert_eq!(rejected_create["error"]["code"], "invalid_request");

        let created = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "title": "Notes album",
                "kind": "album",
                "notes": exact_limit.clone()
            })),
        ))
        .unwrap();
        assert_eq!(created["status"], "ok");
        assert_eq!(created["data"]["notes"], exact_limit);
        let release_id = created["data"]["id"].as_str().unwrap().to_owned();

        let rejected_edit = serde_json::to_value(handle_rename_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "title": "Lost title",
                "notes": over_limit
            })),
        ))
        .unwrap();
        assert_eq!(rejected_edit["error"]["code"], "invalid_request");

        // The rejected saves changed nothing: the next read still returns
        // the exact-limit notes under the original title.
        let listed = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": release_id})),
        ))
        .unwrap();
        assert_eq!(listed["data"]["release"]["title"], "Notes album");
        assert_eq!(listed["data"]["release"]["notes"], exact_limit);
    }

    #[test]
    fn native_version_commands_keep_project_and_album_picks_separate() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let (project_id, branch_file_id) = seed_project_and_branch_file(&releases);
        let ep = releases.create("EP", ReleaseKind::Ep).unwrap();
        let compilation = releases
            .create("Compilation", ReleaseKind::Collection)
            .unwrap();
        releases.add(&ep.id, &project_id).unwrap();
        releases.add(&compilation.id, &project_id).unwrap();
        let branch = serde_json::to_value(handle_branch_release_version(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": ep.id.clone(),
                "projectId": project_id.clone(),
                "branchProjectFileId": branch_file_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(branch["status"], "ok");
        assert_eq!(branch["data"]["versionCount"], 2);
        assert_eq!(branch["data"]["selectedProjectFileId"], project_id);
        let versions = serde_json::to_value(handle_list_release_track_versions(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": ep.id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(versions["status"], "ok");
        assert_eq!(versions["data"]["versions"].as_array().unwrap().len(), 2);

        let picks = serde_json::to_value(handle_set_project_version_picks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone(),
                "currentProjectFileId": branch_file_id.clone(),
                "finalExportAssociationId": null
            })),
        ))
        .unwrap();
        assert_eq!(picks["status"], "ok");
        assert_eq!(picks["data"]["currentProjectFileId"], branch_file_id);

        let album_pick = serde_json::to_value(handle_set_release_track_version(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": ep.id.clone(),
                "projectId": project_id.clone(),
                "projectFileId": branch_file_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(album_pick["status"], "ok");
        assert_eq!(album_pick["data"]["selectedProjectFileId"], branch_file_id);

        let other_album = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": compilation.id
            })),
        ))
        .unwrap();
        assert_eq!(other_album["data"]["tracks"][0]["versionCount"], 1);
        assert_eq!(
            other_album["data"]["tracks"][0]["selectedProjectFileId"],
            project_id
        );
    }

    #[test]
    fn native_project_version_picks_read_after_reopen_and_reject_omitted_replacement_fields() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let project_id = seed_project(&releases);
        let selected = serde_json::to_value(handle_set_project_version_picks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone(),
                "currentProjectFileId": project_id.clone(),
                "finalExportAssociationId": null
            })),
        ))
        .unwrap();
        assert_eq!(selected["status"], "ok");
        drop(releases);

        let reopened = service(&directory);
        let read = serde_json::to_value(handle_get_project_version_picks(
            &runtime(),
            &reopened,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(read["status"], "ok");
        assert_eq!(read["data"]["currentProjectFileId"], project_id);
        assert_eq!(
            read["data"]["finalExportAssociationId"],
            serde_json::Value::Null
        );

        let missing_final_pick = serde_json::to_value(handle_set_project_version_picks(
            &runtime(),
            &reopened,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone(),
                "currentProjectFileId": null
            })),
        ))
        .unwrap();
        assert_eq!(missing_final_pick["error"]["code"], "invalid_request");

        let missing_current_pick = serde_json::to_value(handle_set_project_version_picks(
            &runtime(),
            &reopened,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone(),
                "finalExportAssociationId": null
            })),
        ))
        .unwrap();
        assert_eq!(missing_current_pick["error"]["code"], "invalid_request");

        let after_rejected_updates = serde_json::to_value(handle_get_project_version_picks(
            &runtime(),
            &reopened,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(
            after_rejected_updates["data"]["currentProjectFileId"],
            project_id
        );
        assert_eq!(
            after_rejected_updates["data"]["finalExportAssociationId"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn release_list_command_enforces_bounded_pages_and_cursor_shape() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        releases.create("First", ReleaseKind::Album).unwrap();
        releases.create("Second", ReleaseKind::Ep).unwrap();

        let first = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "pageSize": 1})),
        ))
        .unwrap();
        assert_eq!(first["status"], "ok");
        assert_eq!(first["data"]["releases"].as_array().unwrap().len(), 1);
        assert_eq!(first["data"]["hasMore"], true);
        let cursor = first["data"]["nextCursor"].as_str().unwrap();

        let second = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "pageSize": 1, "cursor": cursor})),
        ))
        .unwrap();
        assert_eq!(second["data"]["releases"].as_array().unwrap().len(), 1);
        assert_eq!(second["data"]["hasMore"], false);
        assert_eq!(second["data"]["nextCursor"], serde_json::Value::Null);

        for page_size in [0, MAX_RELEASE_PAGE_SIZE + 1] {
            let rejected = serde_json::to_value(handle_list_releases(
                &runtime(),
                &releases,
                Some(json!({"schemaVersion": 1, "pageSize": page_size})),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        let bad_cursor = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "cursor": "v1:01"})),
        ))
        .unwrap();
        assert_eq!(bad_cursor["error"]["code"], "invalid_request");
    }

    #[test]
    fn adding_a_picked_file_resolves_membership_and_selects_that_version() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let file = seed_project(&releases);
        let release = releases.create("Record", ReleaseKind::Album).unwrap();
        let added = serde_json::to_value(handle_add_project_to_release(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion":1,
                "releaseId": release.id, "projectFileId": file})),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");
        assert_eq!(added["data"]["selectedProjectFileId"], file);
        assert_eq!(added["data"]["projectId"], file);
    }

    #[test]
    fn project_release_list_command_enforces_bounded_pages_and_reports_total() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let project_id = seed_project(&releases);
        for index in 0..3 {
            let release = releases
                .create(&format!("Release {index}"), ReleaseKind::Album)
                .unwrap();
            releases.add(&release.id, &project_id).unwrap();
        }

        let first = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id,
                "pageSize": 2
            })),
        ))
        .unwrap();
        assert_eq!(first["status"], "ok");
        assert_eq!(first["data"]["releases"].as_array().unwrap().len(), 2);
        assert_eq!(first["data"]["totalCount"], 3);
        assert_eq!(first["data"]["hasMore"], true);
        let cursor = first["data"]["nextCursor"].as_str().unwrap();

        let second = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id,
                "pageSize": 2,
                "cursor": cursor
            })),
        ))
        .unwrap();
        assert_eq!(second["data"]["releases"].as_array().unwrap().len(), 1);
        let second_release_id = second["data"]["releases"][0]["release"]["id"]
            .as_str()
            .unwrap();
        assert!(
            first["data"]["releases"]
                .as_array()
                .unwrap()
                .iter()
                .all(|release| release["release"]["id"].as_str() != Some(second_release_id))
        );
        assert_eq!(second["data"]["totalCount"], 3);
        assert_eq!(second["data"]["hasMore"], false);
        assert_eq!(second["data"]["nextCursor"], serde_json::Value::Null);

        for page_size in [0, MAX_RELEASE_PAGE_SIZE + 1] {
            let rejected = serde_json::to_value(handle_list_project_releases(
                &runtime(),
                &releases,
                Some(json!({
                    "schemaVersion": 1,
                    "projectId": project_id,
                    "pageSize": page_size
                })),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }
        let bad_cursor = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id,
                "cursor": "v1:01"
            })),
        ))
        .unwrap();
        assert_eq!(bad_cursor["error"]["code"], "invalid_request");
    }

    #[test]
    fn delete_release_command_cascades_only_release_memberships() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let project_id = seed_project(&releases);
        let first = releases.create("Delete", ReleaseKind::Album).unwrap();
        let second = releases.create("Keep", ReleaseKind::Ep).unwrap();
        for release_id in [&first.id, &second.id] {
            let added = serde_json::to_value(handle_add_project_to_release(
                &runtime(),
                &releases,
                Some(json!({
                    "schemaVersion": 1,
                    "releaseId": release_id,
                    "projectId": project_id,
                })),
            ))
            .unwrap();
            assert_eq!(added["status"], "ok");
        }

        let deleted = serde_json::to_value(handle_delete_release(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": first.id})),
        ))
        .unwrap();
        assert_eq!(deleted["status"], "ok");
        assert_eq!(deleted["data"]["releaseId"], first.id);

        let deleted_tracks = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": first.id})),
        ))
        .unwrap();
        assert_eq!(deleted_tracks["error"]["code"], "not_found");
        let kept_tracks = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": second.id})),
        ))
        .unwrap();
        assert_eq!(kept_tracks["data"]["tracks"].as_array().unwrap().len(), 1);
        let project_releases = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "projectId": project_id})),
        ))
        .unwrap();
        assert_eq!(
            project_releases["data"]["releases"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            project_releases["data"]["releases"][0]["release"]["id"],
            second.id
        );
        assert_eq!(
            releases
                .database
                .lock()
                .unwrap()
                .read_board()
                .unwrap()
                .entries
                .len(),
            1
        );
    }

    #[test]
    fn malformed_release_contracts_fail_closed() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let invalid_kind = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "title": "Album",
                "kind": "playlist"
            })),
        ))
        .unwrap();
        assert_eq!(invalid_kind["error"]["code"], "invalid_request");

        let blank_title = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "title": "  ",
                "kind": "album"
            })),
        ))
        .unwrap();
        assert_eq!(blank_title["error"]["code"], "invalid_request");

        let oversized_reorder = serde_json::to_value(handle_reorder_release_tracks(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": "release-1",
                "projectIds": (0..=MAX_RELEASE_TRACKS)
                    .map(|index| format!("project-{index}"))
                    .collect::<Vec<_>>()
            })),
        ))
        .unwrap();
        assert_eq!(oversized_reorder["error"]["code"], "invalid_request");
    }

    #[test]
    fn release_commands_handle_empty_indexes_and_stable_error_diagnostics() {
        let directory = TestDirectory::new();
        let releases = service(&directory);

        let empty = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1})),
        ))
        .unwrap();
        assert_eq!(empty["status"], "ok");
        assert!(empty["data"]["releases"].as_array().unwrap().is_empty());
        assert_eq!(empty["data"]["hasMore"], false);
        assert_eq!(empty["data"]["nextCursor"], serde_json::Value::Null);

        let missing_tracks = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": "missing-release"})),
        ))
        .unwrap();
        assert_eq!(missing_tracks["error"]["code"], "not_found");
        let missing = releases.list_tracks("missing-release").unwrap_err();
        assert_eq!(missing.user().code, ErrorCode::NotFound);
        assert_eq!(
            missing.diagnostic().diagnostic_code,
            DiagnosticCode::UnknownRelease
        );

        let project_id = seed_project(&releases);
        let release = releases.create("First", ReleaseKind::Album).unwrap();
        let missing_project = releases.add(&release.id, "missing-project").unwrap_err();
        assert_eq!(missing_project.user().code, ErrorCode::NotFound);
        assert_eq!(
            missing_project.diagnostic().diagnostic_code,
            DiagnosticCode::UnknownRelease
        );
        releases.add(&release.id, &project_id).unwrap();
        let duplicate = releases.add(&release.id, &project_id).unwrap_err();
        assert_eq!(duplicate.user().code, ErrorCode::Conflict);
        assert_eq!(
            duplicate.diagnostic().diagnostic_code,
            DiagnosticCode::ReleaseConflict
        );

        let mismatch = releases
            .reorder(&release.id, &["other-project".to_owned()])
            .unwrap_err();
        assert_eq!(mismatch.user().code, ErrorCode::Conflict);
        assert_eq!(
            mismatch.diagnostic().diagnostic_code,
            DiagnosticCode::ReleaseConflict
        );
        let stored = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": release.id})),
        ))
        .unwrap();
        assert_eq!(stored["data"]["tracks"].as_array().unwrap().len(), 1);
        assert_eq!(stored["data"]["tracks"][0]["projectId"], project_id);
    }

    #[test]
    fn album_archive_hides_from_board_filter_and_restore_returns_it() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let project_id = seed_project(&releases);
        let board = BoardService::new(releases.database.clone(), Arc::new(FakeClock::new(1_234)));
        let created = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "title": "Board filter album",
                "kind": "album"
            })),
        ))
        .unwrap();
        let release_id = created["data"]["id"].as_str().unwrap().to_owned();
        let added = serde_json::to_value(handle_add_project_to_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "projectId": project_id
            })),
        ))
        .unwrap();
        assert_eq!(added["status"], "ok");

        let read_board = || {
            serde_json::to_value(handle_get_board(
                &runtime(),
                &board,
                Some(json!({
                    "schemaVersion": 1,
                    "filters": {
                        "albums": [release_id.clone()],
                        "albumMode": "or"
                    }
                })),
            ))
            .unwrap()
        };
        let matching = read_board();
        assert_eq!(matching["status"], "ok");
        assert_eq!(matching["data"]["projects"].as_array().unwrap().len(), 1);
        assert_eq!(matching["data"]["matchedProjects"], 1);

        let archived = serde_json::to_value(handle_archive_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "archived": true
            })),
        ))
        .unwrap();
        assert_eq!(archived["status"], "ok");
        let hidden = read_board();
        assert_eq!(hidden["status"], "ok");
        assert!(hidden["data"]["projects"].as_array().unwrap().is_empty());
        assert_eq!(hidden["data"]["matchedProjects"], 0);

        let restored = serde_json::to_value(handle_archive_release(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": release_id.clone(),
                "archived": false
            })),
        ))
        .unwrap();
        assert_eq!(restored["status"], "ok");
        let returned = read_board();
        assert_eq!(returned["status"], "ok");
        assert_eq!(returned["data"]["projects"].as_array().unwrap().len(), 1);
        assert_eq!(returned["data"]["matchedProjects"], 1);
    }

    #[test]
    fn native_audio_requirement_undo_and_archive_scopes_round_trip() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let project_id = seed_project(&releases);
        let delivery = releases.create("Delivery", ReleaseKind::Album).unwrap();
        let sketch = releases.create("Sketch", ReleaseKind::Collection).unwrap();
        releases.add(&delivery.id, &project_id).unwrap();
        releases.add(&sketch.id, &project_id).unwrap();

        let required = serde_json::to_value(handle_set_release_audio_requirement(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": delivery.id.clone(),
                "requiresAudio": true
            })),
        ))
        .unwrap();
        assert_eq!(required["status"], "ok");
        assert_eq!(required["data"]["requiresAudio"], true);

        let tracks = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": delivery.id})),
        ))
        .unwrap();
        let track = &tracks["data"]["tracks"][0];
        assert_eq!(track["audioRequired"], true);
        assert_eq!(track["hasAudio"], false);
        assert_eq!(track["hasConfirmedAudio"], false);
        assert_eq!(track["hasSuggestedAudio"], false);
        assert!(
            track["blockingReasons"]
                .as_array()
                .unwrap()
                .iter()
                .any(|reason| reason == "Audio missing or unavailable")
        );
        let sketch_tracks = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "releaseId": sketch.id})),
        ))
        .unwrap();
        assert_eq!(sketch_tracks["data"]["release"]["requiresAudio"], false);
        assert_eq!(sketch_tracks["data"]["tracks"][0]["audioRequired"], false);
        assert!(
            !sketch_tracks["data"]["tracks"][0]["blockingReasons"]
                .as_array()
                .unwrap()
                .iter()
                .any(|reason| reason == "Audio missing or unavailable")
        );

        let removed = serde_json::to_value(handle_remove_release_membership(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": delivery.id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(removed["data"]["removed"], true);
        let undone = serde_json::to_value(handle_undo_remove_release_membership(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": delivery.id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(undone["status"], "ok");
        assert_eq!(undone["data"]["rankKey"], 0);
        assert_eq!(undone["data"]["trackNumber"], 1);
        assert_eq!(undone["data"]["projectId"], project_id);
        let undone_again = serde_json::to_value(handle_undo_remove_release_membership(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": delivery.id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(undone_again["error"]["code"], "not_found");

        let audio = serde_json::to_value(handle_list_release_track_audio(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": delivery.id.clone(),
                "projectId": project_id.clone()
            })),
        ))
        .unwrap();
        assert_eq!(audio["status"], "ok");
        assert!(audio["data"]["candidates"].as_array().unwrap().is_empty());
        let missing_audio = serde_json::to_value(handle_list_release_track_audio(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "releaseId": delivery.id.clone(),
                "projectId": "missing-project"
            })),
        ))
        .unwrap();
        assert_eq!(missing_audio["error"]["code"], "not_found");

        releases.archive(&delivery.id, true).unwrap();
        let active_project = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "projectId": project_id.clone()})),
        ))
        .unwrap();
        assert_eq!(active_project["data"]["totalCount"], 1);
        assert_eq!(
            active_project["data"]["releases"][0]["release"]["id"],
            sketch.id
        );
        let archived_project = serde_json::to_value(handle_list_project_releases(
            &runtime(),
            &releases,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id,
                "archiveScope": "archived"
            })),
        ))
        .unwrap();
        assert_eq!(archived_project["data"]["totalCount"], 1);
        assert_eq!(
            archived_project["data"]["releases"][0]["release"]["id"],
            delivery.id
        );
    }

    /// Verified 1x1 transparent PNG fixture, used as picked-cover bytes.
    const TINY_PNG: [u8; 68] = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f,
        0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60,
        0x00, 0x02, 0x00, 0x00, 0x05, 0x00, 0x01, 0x7a, 0x5e, 0xab, 0x3f, 0x00, 0x00, 0x00, 0x00,
        0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];

    fn pick_cover_request(release_id: &str) -> serde_json::Value {
        json!({"schemaVersion": 1, "releaseId": release_id})
    }

    #[test]
    fn pick_release_cover_stores_owned_copy_and_cancel_keeps_it() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let created = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "title": "Cover album", "kind": "album"})),
        ))
        .unwrap();
        let release_id = created["data"]["id"].as_str().unwrap().to_owned();

        let picked = serde_json::to_value(handle_pick_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
            PickedCover::Bytes(TINY_PNG.to_vec()),
        ))
        .unwrap();
        assert_eq!(picked["status"], "ok");
        assert_eq!(picked["data"]["cancelled"], false);
        let cover = &picked["data"]["release"]["cover"];
        assert_eq!(cover["mediaType"], "png");
        assert_eq!(cover["available"], true);
        assert!(
            cover["warnings"]
                .as_array()
                .expect("advisory warnings")
                .iter()
                .any(|warning| warning == "cover_below_recommended_size")
        );

        // Cancelling a later pick changes nothing.
        let cancelled = serde_json::to_value(handle_pick_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
            PickedCover::Cancelled,
        ))
        .unwrap();
        assert_eq!(cancelled["data"]["cancelled"], true);
        assert_eq!(cancelled["data"]["release"], serde_json::Value::Null);
        let listed = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1})),
        ))
        .unwrap();
        assert_eq!(listed["data"]["releases"][0]["cover"]["available"], true);
    }

    #[test]
    fn pick_release_cover_rejects_unsafe_bytes_and_oversize_without_touching_cover() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let created = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "title": "Safe album", "kind": "album"})),
        ))
        .unwrap();
        let release_id = created["data"]["id"].as_str().unwrap().to_owned();
        let set = serde_json::to_value(handle_pick_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
            PickedCover::Bytes(TINY_PNG.to_vec()),
        ))
        .unwrap();
        assert_eq!(set["status"], "ok");

        let invalid = serde_json::to_value(handle_pick_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
            PickedCover::Bytes(b"definitely not an image".to_vec()),
        ))
        .unwrap();
        assert_eq!(invalid["error"]["code"], "unsupported");

        let too_large = serde_json::to_value(handle_pick_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
            PickedCover::TooLarge,
        ))
        .unwrap();
        assert_eq!(too_large["error"]["code"], "resource_limit");

        // Both failures retained the previously picked cover.
        let thumbnail = serde_json::to_value(handle_get_release_cover_thumbnail(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
        ))
        .unwrap();
        assert_eq!(thumbnail["data"]["state"], "present");
        assert_eq!(thumbnail["data"]["mediaType"], "png");
        assert!(!thumbnail["data"]["dataBase64"].as_str().unwrap().is_empty());
    }

    #[test]
    fn remove_release_cover_clears_only_the_selected_release() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let mut ids = Vec::new();
        for title in ["First", "Second"] {
            let created = serde_json::to_value(handle_create_release(
                &runtime(),
                &releases,
                Some(json!({"schemaVersion": 1, "title": title, "kind": "album"})),
            ))
            .unwrap();
            let release_id = created["data"]["id"].as_str().unwrap().to_owned();
            let picked = serde_json::to_value(handle_pick_release_cover(
                &runtime(),
                &releases,
                Some(pick_cover_request(&release_id)),
                PickedCover::Bytes(TINY_PNG.to_vec()),
            ))
            .unwrap();
            assert_eq!(picked["status"], "ok");
            ids.push(release_id);
        }

        let removed = serde_json::to_value(handle_remove_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&ids[0])),
        ))
        .unwrap();
        assert_eq!(removed["status"], "ok");
        assert_eq!(removed["data"]["cover"], serde_json::Value::Null);

        let other = serde_json::to_value(handle_get_release_cover_thumbnail(
            &runtime(),
            &releases,
            Some(pick_cover_request(&ids[1])),
        ))
        .unwrap();
        assert_eq!(
            other["data"]["state"], "present",
            "shared image stays with the other album"
        );
    }

    #[test]
    fn cover_thumbnail_reports_none_then_missing() {
        let directory = TestDirectory::new();
        let releases = service(&directory);
        let created = serde_json::to_value(handle_create_release(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1, "title": "Thumb album", "kind": "album"})),
        ))
        .unwrap();
        let release_id = created["data"]["id"].as_str().unwrap().to_owned();

        let none = serde_json::to_value(handle_get_release_cover_thumbnail(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
        ))
        .unwrap();
        assert_eq!(none["data"]["state"], "none");
        assert_eq!(none["data"]["dataBase64"], serde_json::Value::Null);

        let picked = serde_json::to_value(handle_pick_release_cover(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
            PickedCover::Bytes(TINY_PNG.to_vec()),
        ))
        .unwrap();
        assert_eq!(picked["status"], "ok");

        // Lose the owned copy: the thumbnail degrades to missing, and the
        // release read flags the cover unavailable instead of failing.
        let assets = directory.path().join("storage").join("assets");
        let asset = std::fs::read_dir(&assets)
            .unwrap()
            .next()
            .expect("one owned asset")
            .unwrap()
            .path();
        std::fs::remove_file(&asset).unwrap();
        let missing = serde_json::to_value(handle_get_release_cover_thumbnail(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
        ))
        .unwrap();
        assert_eq!(missing["data"]["state"], "missing");
        let listed = serde_json::to_value(handle_list_release_tracks(
            &runtime(),
            &releases,
            Some(pick_cover_request(&release_id)),
        ))
        .unwrap();
        assert_eq!(listed["data"]["release"]["cover"]["available"], false);
    }
}
