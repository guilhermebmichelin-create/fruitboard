//! Device-local release records and ordered project membership (migration 033).
//!
//! New discoveries start with one logical project per `project_file`. The
//! release tables reference that stable project identity through
//! `project_file.project_id`, leaving later explicit grouping work free to
//! move a file without changing its release contract.

use crate::{Database, ExportFormat, ExportPresence, Result, StorageError};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_RELEASE_TRACKS: usize = 500;
/// Owner Q7/RL-2b liner-notes bound, counted in UTF-16 code units like the
/// client contract. Migration 037 mirrors it at the SQLite layer as a
/// character-count CHECK (characters never exceed UTF-16 units).
pub const MAX_RELEASE_NOTES_UTF16_UNITS: usize = 20_000;
pub const MAX_RELEASE_PAGE_SIZE: usize = 100;
pub const MAX_RELEASE_TRACK_AUDIO_CANDIDATES: usize = 100;
const MAX_RELEASE_TITLE_CHARS: usize = 200;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_RELEASE_CURSOR_BYTES: usize = 32;
const MAX_RELEASE_CURSOR_OFFSET: usize = 1_000_000;
const MAX_SAFE_TRACK_RANK: i64 = 9_007_199_254_740_991;
type RawReleaseRow = (String, String, String, String, Option<i64>, i64, i64, i64);

/// Archive scope for release indexes. `All` preserves the earlier listing
/// behavior; `Active` is the normal index view and `Archived` the archive view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseListScope {
    #[default]
    All,
    Active,
    Archived,
}

impl ReleaseListScope {
    /// Static fragment applied to a `"release"` table aliased `r`.
    fn predicate(self) -> &'static str {
        match self {
            Self::All => "1 = 1",
            Self::Active => "r.archived_at_ms IS NULL",
            Self::Archived => "r.archived_at_ms IS NOT NULL",
        }
    }

    /// Static fragment applied to an unaliased `"release"` table.
    fn predicate_unaliased(self) -> &'static str {
        match self {
            Self::All => "1 = 1",
            Self::Active => "archived_at_ms IS NULL",
            Self::Archived => "archived_at_ms IS NOT NULL",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseKind {
    Album,
    Ep,
    Soundtrack,
    Collection,
}

impl ReleaseKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Album => "album",
            Self::Ep => "ep",
            Self::Soundtrack => "soundtrack",
            Self::Collection => "collection",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "album" => Some(Self::Album),
            "ep" => Some(Self::Ep),
            "soundtrack" => Some(Self::Soundtrack),
            "collection" => Some(Self::Collection),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseCompletionSummary {
    pub total_tracks: i64,
    pub active_tracks: i64,
    pub ready_tracks: i64,
    pub not_ready_tracks: i64,
    pub archived_tracks: i64,
    pub is_ready: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: String,
    pub title: String,
    pub kind: ReleaseKind,
    pub notes: String,
    pub archived_at_ms: Option<i64>,
    /// Per-release opt-in (owner D7, 2026-12-27): when true a track also
    /// needs a present export association to be ready. Initially off, so a
    /// ready track without audio stays ready.
    pub requires_audio: bool,
    /// Owned cover (step 7): `None` when the release has no cover; when
    /// present, `available` is false if the owned copy is missing.
    pub cover: Option<crate::covers::ReleaseCover>,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
    pub completion: ReleaseCompletionSummary,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleasePage {
    pub releases: Vec<Release>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrack {
    pub id: String,
    pub project_id: String,
    pub rank_key: i64,
    pub track_number: i64,
    pub version_count: i64,
    pub selected_project_file_id: Option<String>,
    pub archived: bool,
    /// The release's opt-in audio rule, copied onto each track so a read is
    /// self-contained. It never affects a track in a release that has the
    /// rule off, even when the same song is in both releases (owner Q1).
    pub audio_required: bool,
    /// Any present suggested or confirmed export association on one of this
    /// track's album-version files. Rejected associations never count.
    pub has_audio: bool,
    pub has_confirmed_audio: bool,
    pub has_suggested_audio: bool,
    pub ready: bool,
    pub blocking_reasons: Vec<String>,
}

/// One dated export candidate of a release track with its review state.
/// Path-free: filenames are the bounded display labels already stored for
/// exports, never locators.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrackAudioCandidate {
    pub association_id: String,
    pub project_file_id: String,
    pub exported_audio_id: String,
    pub export_display_filename: String,
    pub format: ExportFormat,
    /// `suggested`, `confirmed` or `rejected`.
    pub state: String,
    pub presence: ExportPresence,
    /// Present means the best location is present, non-retired and attached
    /// to a scan root. This mirrors the source-availability rule.
    pub present: bool,
    pub exported_modified_at_ns: i64,
    pub association_updated_at_ms: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrackAudioCandidates {
    pub release_id: String,
    pub project_id: String,
    pub candidates: Vec<ReleaseTrackAudioCandidate>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReleaseTrackList {
    pub release: Release,
    pub tracks: Vec<ReleaseTrack>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectRelease {
    pub release: Release,
    pub rank_key: i64,
    pub track_number: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectReleasePage {
    pub releases: Vec<ProjectRelease>,
    pub total_count: i64,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

fn validate_id(value: &str) -> Result<()> {
    if value.is_empty() || value.len() > MAX_OPAQUE_ID_BYTES || value.chars().any(char::is_control)
    {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn decode_release_cursor(cursor: &str) -> Result<usize> {
    if cursor.is_empty() || cursor.len() > MAX_RELEASE_CURSOR_BYTES {
        return Err(StorageError::InvalidCursor);
    }
    let Some(rest) = cursor.strip_prefix("v1:") else {
        return Err(StorageError::InvalidCursor);
    };
    if rest.is_empty()
        || rest.len() > 7
        || !rest.bytes().all(|byte| byte.is_ascii_digit())
        || (rest.len() > 1 && rest.starts_with('0'))
    {
        return Err(StorageError::InvalidCursor);
    }
    let offset = rest
        .parse::<usize>()
        .map_err(|_| StorageError::InvalidCursor)?;
    if offset > MAX_RELEASE_CURSOR_OFFSET {
        return Err(StorageError::InvalidCursor);
    }
    Ok(offset)
}

fn next_release_cursor(offset: usize, item_count: usize, has_more: bool) -> Result<Option<String>> {
    if !has_more {
        return Ok(None);
    }
    let next_offset = offset
        .checked_add(item_count)
        .filter(|offset| *offset <= MAX_RELEASE_CURSOR_OFFSET)
        .ok_or(StorageError::InvalidCursor)?;
    Ok(Some(format!("v1:{next_offset}")))
}

fn validated_title(value: &str) -> Result<String> {
    let title = value.trim();
    if title.is_empty()
        || title.chars().count() > MAX_RELEASE_TITLE_CHARS
        || title.chars().any(char::is_control)
    {
        return Err(StorageError::Conflict);
    }
    Ok(title.to_owned())
}

fn validate_notes(notes: &str) -> Result<()> {
    if notes.contains('\0') || notes.encode_utf16().count() > MAX_RELEASE_NOTES_UTF16_UNITS {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn check_timestamp(now_ms: i64) -> Result<()> {
    if now_ms < 0 {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn require_release(connection: &rusqlite::Connection, release_id: &str) -> Result<()> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM \"release\" WHERE id = ?1)",
        [release_id],
        |row| row.get(0),
    )?;
    if exists {
        Ok(())
    } else {
        Err(StorageError::NotFound)
    }
}

fn require_project(connection: &rusqlite::Connection, project_id: &str) -> Result<()> {
    let exists: bool = connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM project WHERE id = ?1)",
        [project_id],
        |row| row.get(0),
    )?;
    if exists {
        Ok(())
    } else {
        Err(StorageError::NotFound)
    }
}

fn collect_tracks(
    connection: &rusqlite::Connection,
    release_id: &str,
) -> Result<Vec<ReleaseTrack>> {
    let requires_audio: i64 = connection.query_row(
        "SELECT requires_audio FROM \"release\" WHERE id = ?1",
        [release_id],
        |row| row.get(0),
    )?;
    let audio_required = match requires_audio {
        0 => false,
        1 => true,
        _ => return Err(StorageError::InvalidSchema),
    };
    let fetch_limit =
        i64::try_from(MAX_RELEASE_TRACKS + 1).map_err(|_| StorageError::InvalidSchema)?;
    let mut statement = connection.prepare(
        "SELECT rt.id, rt.project_id, rt.rank_key,
            CASE WHEN pvs.current_project_file_id IS NULL THEN EXISTS (
                    SELECT 1
                    FROM project_file AS pf
                    JOIN project_board_state AS bs ON bs.project_file_id = pf.id
                    WHERE pf.project_id = rt.project_id AND bs.archived_at_ms IS NOT NULL
                ) ELSE EXISTS (
                    SELECT 1 FROM project_board_state AS bs
                    WHERE bs.project_file_id = pvs.current_project_file_id
                        AND bs.archived_at_ms IS NOT NULL
                ) END,
            CASE WHEN pvs.current_project_file_id IS NULL THEN EXISTS (
                    SELECT 1
                    FROM project_file AS pf
                    JOIN project_board_state AS bs ON bs.project_file_id = pf.id
                    JOIN workflow_stage AS ws ON ws.id = bs.workflow_stage_id
                    WHERE pf.project_id = rt.project_id AND ws.built_in_key = 'finished'
                ) ELSE EXISTS (
                    SELECT 1
                    FROM project_board_state AS bs
                    JOIN workflow_stage AS ws ON ws.id = bs.workflow_stage_id
                    WHERE bs.project_file_id = pvs.current_project_file_id
                        AND ws.built_in_key = 'finished'
                ) END,
            CASE WHEN pvs.current_project_file_id IS NULL THEN EXISTS (
                    SELECT 1
                    FROM project_file AS pf
                    JOIN file_location AS fl ON fl.project_file_id = pf.id
                    WHERE pf.project_id = rt.project_id
                        AND fl.scan_root_id IS NOT NULL AND fl.presence = 'present'
                ) ELSE EXISTS (
                    SELECT 1
                    FROM file_location AS fl
                    WHERE fl.project_file_id = pvs.current_project_file_id
                        AND fl.scan_root_id IS NOT NULL AND fl.presence = 'present'
                ) END,
            (SELECT rtv.project_file_id FROM release_track_version AS rtv
             WHERE rtv.release_track_id = rt.id AND rtv.is_selected = 1),
            (SELECT count(*) FROM release_track_version AS rtv
             WHERE rtv.release_track_id = rt.id),
            EXISTS (
                SELECT 1
                FROM release_track_version AS rtv
                JOIN export_association AS ea
                  ON ea.project_file_id = rtv.project_file_id AND ea.state = 'confirmed'
                JOIN export_location AS el ON el.exported_audio_id = ea.exported_audio_id
                WHERE rtv.release_track_id = rt.id
                  AND el.retired_at_ms IS NULL AND el.presence = 'present'
                  AND el.scan_root_id IS NOT NULL
            ),
            EXISTS (
                SELECT 1
                FROM release_track_version AS rtv
                JOIN export_association AS ea
                  ON ea.project_file_id = rtv.project_file_id AND ea.state = 'suggested'
                JOIN export_location AS el ON el.exported_audio_id = ea.exported_audio_id
                WHERE rtv.release_track_id = rt.id
                  AND el.retired_at_ms IS NULL AND el.presence = 'present'
                  AND el.scan_root_id IS NOT NULL
            )
         FROM release_track AS rt
         LEFT JOIN project_version_selection AS pvs ON pvs.project_id = rt.project_id
         WHERE rt.release_id = ?1
         ORDER BY rt.rank_key, rt.id
         LIMIT ?2",
    )?;
    let rows = statement.query_map(rusqlite::params![release_id, fetch_limit], |row| {
        let id: String = row.get(0)?;
        let project_id: String = row.get(1)?;
        let rank_key: i64 = row.get(2)?;
        let archived: bool = row.get(3)?;
        let finalized: bool = row.get(4)?;
        let source_available: bool = row.get(5)?;
        let selected_project_file_id: Option<String> = row.get(6)?;
        let version_count: i64 = row.get(7)?;
        let has_confirmed_audio: bool = row.get(8)?;
        let has_suggested_audio: bool = row.get(9)?;
        // Owner Q2 (2026-12-27): a present suggested export satisfies the
        // audio requirement when confirmed audio is missing; a suggestion is
        // never demoted below a present confirmed association either way.
        let has_audio = has_confirmed_audio || has_suggested_audio;
        let ready = !archived && finalized && source_available && (!audio_required || has_audio);
        let mut blocking_reasons = Vec::with_capacity(3);
        if archived {
            blocking_reasons.push("Archived".to_owned());
        } else {
            if !finalized {
                blocking_reasons.push("Stage not terminal".to_owned());
            }
            if !source_available {
                blocking_reasons.push("Source missing or unavailable".to_owned());
            }
            if audio_required && !has_audio {
                blocking_reasons.push("Audio missing or unavailable".to_owned());
            }
        }
        Ok(ReleaseTrack {
            id,
            project_id,
            rank_key,
            track_number: rank_key + 1,
            version_count,
            selected_project_file_id,
            archived,
            audio_required,
            has_audio,
            has_confirmed_audio,
            has_suggested_audio,
            ready,
            blocking_reasons,
        })
    })?;
    let mut tracks = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    if tracks.len() > MAX_RELEASE_TRACKS {
        return Err(StorageError::InvalidSchema);
    }
    // Rank keys preserve ordering across removals; displayed track numbers
    // remain the dense 1..N sequence specified by the release contract.
    for (index, track) in tracks.iter_mut().enumerate() {
        track.track_number = i64::try_from(index + 1).map_err(|_| StorageError::InvalidSchema)?;
        if track.version_count < 0 || track.version_count as usize > crate::MAX_PROJECT_VERSION_IDS
        {
            return Err(StorageError::InvalidSchema);
        }
    }
    Ok(tracks)
}

fn summarize(tracks: &[ReleaseTrack]) -> Result<ReleaseCompletionSummary> {
    let total_tracks = i64::try_from(tracks.len()).map_err(|_| StorageError::InvalidSchema)?;
    let archived_tracks = tracks.iter().filter(|track| track.archived).count();
    let active_tracks = tracks.len().saturating_sub(archived_tracks);
    let ready_tracks = tracks.iter().filter(|track| track.ready).count();
    let not_ready_tracks = active_tracks.saturating_sub(ready_tracks);
    Ok(ReleaseCompletionSummary {
        total_tracks,
        active_tracks: i64::try_from(active_tracks).map_err(|_| StorageError::InvalidSchema)?,
        ready_tracks: i64::try_from(ready_tracks).map_err(|_| StorageError::InvalidSchema)?,
        not_ready_tracks: i64::try_from(not_ready_tracks)
            .map_err(|_| StorageError::InvalidSchema)?,
        archived_tracks: i64::try_from(archived_tracks).map_err(|_| StorageError::InvalidSchema)?,
        // P8-D9: zero-track and all-archived releases are not ready.
        is_ready: active_tracks > 0 && not_ready_tracks == 0,
    })
}

impl Database {
    pub(crate) fn read_release(&self, release_id: &str) -> Result<Release> {
        validate_id(release_id)?;
        let raw: Option<RawReleaseRow> = self
            .connection
            .query_row(
                "SELECT id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms,
                        requires_audio
                 FROM \"release\" WHERE id = ?1",
                [release_id],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                    ))
                },
            )
            .optional()?;
        let Some((
            id,
            title,
            kind,
            notes,
            archived_at_ms,
            created_at_ms,
            updated_at_ms,
            requires_audio,
        )) = raw
        else {
            return Err(StorageError::NotFound);
        };
        let kind = ReleaseKind::parse(&kind).ok_or(StorageError::InvalidSchema)?;
        let requires_audio = match requires_audio {
            0 => false,
            1 => true,
            _ => return Err(StorageError::InvalidSchema),
        };
        let tracks = collect_tracks(&self.connection, release_id)?;
        let cover =
            crate::covers::cover_projection(&self.connection, &self.location.directory, &id)?;
        Ok(Release {
            id,
            title,
            kind,
            notes,
            archived_at_ms,
            requires_audio,
            cover,
            created_at_ms,
            updated_at_ms,
            completion: summarize(&tracks)?,
        })
    }

    /// Creates a release with no tracks and a release-scoped empty notes field.
    pub fn create_release(
        &mut self,
        title: &str,
        kind: ReleaseKind,
        now_ms: i64,
    ) -> Result<Release> {
        self.create_release_with_notes(title, kind, "", now_ms)
    }

    pub fn create_release_with_notes(
        &mut self,
        title: &str,
        kind: ReleaseKind,
        notes: &str,
        now_ms: i64,
    ) -> Result<Release> {
        validate_notes(notes)?;
        let title = validated_title(title)?;
        check_timestamp(now_ms)?;
        let id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            transaction.execute(
                "INSERT INTO \"release\"
                    (id, title, kind, notes, archived_at_ms, requires_audio,
                     created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?5, NULL, 0, ?4, ?4)",
                rusqlite::params![id, title, kind.as_str(), now_ms, notes],
            )?;
            Ok(())
        })?;
        self.read_release(&id)
    }

    pub fn rename_release(
        &mut self,
        release_id: &str,
        title: &str,
        now_ms: i64,
    ) -> Result<Release> {
        self.edit_release(release_id, title, None, None, now_ms)
    }

    /// A title-only edit keeps the existing kind and liner notes.
    pub fn edit_release(
        &mut self,
        release_id: &str,
        title: &str,
        kind: Option<ReleaseKind>,
        notes: Option<&str>,
        now_ms: i64,
    ) -> Result<Release> {
        if let Some(notes) = notes {
            validate_notes(notes)?;
        }
        validate_id(release_id)?;
        let title = validated_title(title)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            transaction.execute(
                "UPDATE \"release\" SET title = ?1, updated_at_ms = ?2,
                    kind = coalesce(?4, kind), notes = coalesce(?5, notes)
                 WHERE id = ?3 AND (title IS NOT ?1 OR kind IS NOT coalesce(?4, kind)
                                    OR notes IS NOT coalesce(?5, notes))",
                rusqlite::params![
                    title,
                    now_ms,
                    release_id,
                    kind.map(ReleaseKind::as_str),
                    notes
                ],
            )?;
            Ok(())
        })?;
        self.read_release(release_id)
    }

    /// Album archival is release-scoped and never changes project state.
    pub fn set_release_archived(
        &mut self,
        release_id: &str,
        archived: bool,
        now_ms: i64,
    ) -> Result<Release> {
        validate_id(release_id)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            if archived {
                transaction.execute(
                    "UPDATE \"release\"
                     SET archived_at_ms = ?1, updated_at_ms = ?1
                     WHERE id = ?2 AND archived_at_ms IS NULL",
                    rusqlite::params![now_ms, release_id],
                )?;
            } else {
                transaction.execute(
                    "UPDATE \"release\"
                     SET archived_at_ms = NULL, updated_at_ms = ?1
                     WHERE id = ?2 AND archived_at_ms IS NOT NULL",
                    rusqlite::params![now_ms, release_id],
                )?;
            }
            Ok(())
        })?;
        self.read_release(release_id)
    }

    /// Sets the per-release opt-in audio requirement (owner Q1). The flag is
    /// release-scoped: toggling it never changes another release containing
    /// the same song, and completion re-derives on the next read.
    pub fn set_release_requires_audio(
        &mut self,
        release_id: &str,
        requires_audio: bool,
        now_ms: i64,
    ) -> Result<Release> {
        validate_id(release_id)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            transaction.execute(
                "UPDATE \"release\" SET requires_audio = ?1, updated_at_ms = ?2
                 WHERE id = ?3 AND requires_audio IS NOT ?1",
                rusqlite::params![i64::from(requires_audio), now_ms, release_id],
            )?;
            Ok(())
        })?;
        self.read_release(release_id)
    }

    /// Deletes one release. The migration's `ON DELETE CASCADE` removes only
    /// that release's membership rows; logical projects and other releases stay.
    pub fn delete_release(&mut self, release_id: &str) -> Result<()> {
        validate_id(release_id)?;
        self.transaction(|transaction| {
            let changed =
                transaction.execute("DELETE FROM \"release\" WHERE id = ?1", [release_id])?;
            if changed != 1 {
                return Err(StorageError::NotFound);
            }
            Ok(())
        })
    }

    /// Returns a bounded release page ordered by creation time and stable ID,
    /// across active and archived releases.
    pub fn list_releases(&self, page_size: usize, cursor: Option<&str>) -> Result<ReleasePage> {
        self.list_releases_in_scope(ReleaseListScope::All, page_size, cursor)
    }

    /// Returns a bounded release page restricted to one archive scope.
    /// `Active` excludes archived releases from the page (and therefore from
    /// any index totals derived from it); `Archived` returns only the archive.
    pub fn list_releases_in_scope(
        &self,
        scope: ReleaseListScope,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ReleasePage> {
        if page_size == 0 || page_size > MAX_RELEASE_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        let offset = match cursor {
            Some(value) => decode_release_cursor(value)?,
            None => 0,
        };
        let fetch_limit = i64::try_from(page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
        let offset_i64 = i64::try_from(offset).map_err(|_| StorageError::InvalidCursor)?;
        let ids = {
            let sql = format!(
                "SELECT id FROM \"release\" WHERE {}
                 ORDER BY created_at_ms, id
                 LIMIT ?1 OFFSET ?2",
                scope.predicate_unaliased()
            );
            let mut statement = self.connection.prepare(&sql)?;
            statement
                .query_map(rusqlite::params![fetch_limit, offset_i64], |row| {
                    row.get::<_, String>(0)
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let has_more = ids.len() > page_size;
        let mut releases = Vec::with_capacity(ids.len().min(page_size));
        for id in ids.into_iter().take(page_size) {
            releases.push(self.read_release(&id)?);
        }
        let next_cursor = next_release_cursor(offset, releases.len(), has_more)?;
        Ok(ReleasePage {
            releases,
            next_cursor,
            has_more,
        })
    }

    /// Adds one live membership at the end of the release's ordered track list.
    pub fn add_project_to_release(
        &mut self,
        release_id: &str,
        project_id: &str,
        now_ms: i64,
    ) -> Result<ReleaseTrack> {
        self.append_release_track(release_id, project_id, None, now_ms)
    }

    /// The picker names a file, but membership is unique per logical song.
    pub fn add_file_to_release(
        &mut self,
        release_id: &str,
        file_id: &str,
        now_ms: i64,
    ) -> Result<ReleaseTrack> {
        validate_id(file_id)?;
        let project_id: String = self
            .connection
            .query_row(
                "SELECT project_id FROM project_file WHERE id = ?1",
                [file_id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(StorageError::NotFound)?;
        self.append_release_track(release_id, &project_id, Some(file_id), now_ms)
    }

    fn append_release_track(
        &mut self,
        release_id: &str,
        project_id: &str,
        selected_file: Option<&str>,
        now_ms: i64,
    ) -> Result<ReleaseTrack> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        check_timestamp(now_ms)?;
        let track_id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            require_project(transaction, project_id)?;
            let project_file_count: i64 = transaction.query_row(
                "SELECT count(*) FROM project_file WHERE project_id = ?1",
                [project_id],
                |row| row.get(0),
            )?;
            if project_file_count == 0 {
                return Err(StorageError::InvalidSchema);
            }
            if project_file_count as usize > crate::MAX_PROJECT_VERSION_IDS {
                return Err(StorageError::Conflict);
            }
            let duplicate: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM release_track WHERE release_id = ?1 AND project_id = ?2
                 )",
                rusqlite::params![release_id, project_id],
                |row| row.get(0),
            )?;
            if duplicate {
                return Err(StorageError::Conflict);
            }
            let (count, max_rank): (i64, Option<i64>) = transaction.query_row(
                "SELECT count(*), max(rank_key) FROM release_track WHERE release_id = ?1",
                [release_id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            if count < 0 || count as usize >= MAX_RELEASE_TRACKS {
                return Err(StorageError::Conflict);
            }
            let rank_key = match max_rank {
                None => 0,
                Some(max) if (0..MAX_SAFE_TRACK_RANK).contains(&max) => max + 1,
                Some(_) => return Err(StorageError::InvalidSchema),
            };
            transaction.execute(
                "INSERT INTO release_track
                    (id, release_id, project_id, rank_key, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
                rusqlite::params![track_id, release_id, project_id, rank_key, now_ms],
            )?;
            let version_count = transaction.execute(
                "INSERT INTO release_track_version
                    (release_track_id, project_file_id, is_selected, created_at_ms)
                 SELECT ?1, pf.id,
                    CASE
                        WHEN ?4 IS NOT NULL THEN pf.id = ?4
                        WHEN pvs.current_project_file_id = pf.id THEN 1
                        WHEN pvs.current_project_file_id IS NULL
                            AND (SELECT count(*) FROM project_file AS only_file
                                 WHERE only_file.project_id = pf.project_id) = 1
                        THEN 1
                        ELSE 0
                    END,
                    ?2
                 FROM project_file AS pf
                 LEFT JOIN project_version_selection AS pvs ON pvs.project_id = pf.project_id
                 WHERE pf.project_id = ?3",
                rusqlite::params![track_id, now_ms, project_id, selected_file],
            )?;
            if version_count == 0 {
                return Err(StorageError::InvalidSchema);
            }
            transaction.execute(
                "UPDATE \"release\" SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })?;
        collect_tracks(&self.connection, release_id)?
            .into_iter()
            .find(|track| track.project_id == project_id)
            .ok_or(StorageError::InvalidSchema)
    }

    /// Physically removes only the membership. A later add appends at the end.
    /// Before deleting, the track's stable ID, rank, stamps and album-version
    /// rows are snapshotted into `release_track_removal` in the same
    /// transaction, so `undo_remove_project_from_release` can restore the
    /// exact prior position instead of appending.
    pub fn remove_project_from_release(
        &mut self,
        release_id: &str,
        project_id: &str,
        now_ms: i64,
    ) -> Result<()> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            require_project(transaction, project_id)?;
            let track: Option<(String, i64, i64, i64)> = transaction
                .query_row(
                    "SELECT id, rank_key, created_at_ms, updated_at_ms
                     FROM release_track WHERE release_id = ?1 AND project_id = ?2",
                    rusqlite::params![release_id, project_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()?;
            let Some((track_id, rank_key, created_at_ms, updated_at_ms)) = track else {
                return Err(StorageError::NotFound);
            };
            let versions = {
                let mut statement = transaction.prepare(
                    "SELECT project_file_id, is_selected, created_at_ms
                     FROM release_track_version WHERE release_track_id = ?1
                     ORDER BY created_at_ms, project_file_id",
                )?;
                statement
                    .query_map([&track_id], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, bool>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            transaction.execute(
                "INSERT INTO release_track_removal
                     (release_id, project_id, track_id, rank_key, created_at_ms,
                      updated_at_ms, removed_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(release_id, project_id) DO UPDATE SET
                     track_id = excluded.track_id,
                     rank_key = excluded.rank_key,
                     created_at_ms = excluded.created_at_ms,
                     updated_at_ms = excluded.updated_at_ms,
                     removed_at_ms = excluded.removed_at_ms",
                rusqlite::params![
                    release_id,
                    project_id,
                    track_id,
                    rank_key,
                    created_at_ms,
                    updated_at_ms,
                    now_ms
                ],
            )?;
            transaction.execute(
                "DELETE FROM release_track_removal_version
                 WHERE release_id = ?1 AND project_id = ?2",
                rusqlite::params![release_id, project_id],
            )?;
            for (project_file_id, is_selected, version_created_at_ms) in &versions {
                transaction.execute(
                    "INSERT INTO release_track_removal_version
                         (release_id, project_id, project_file_id, is_selected, created_at_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![
                        release_id,
                        project_id,
                        project_file_id,
                        is_selected,
                        version_created_at_ms
                    ],
                )?;
            }
            let changed = transaction.execute(
                "DELETE FROM release_track WHERE release_id = ?1 AND project_id = ?2",
                rusqlite::params![release_id, project_id],
            )?;
            if changed != 1 {
                return Err(StorageError::NotFound);
            }
            transaction.execute(
                "UPDATE \"release\" SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })
    }

    /// Restores the most recently removed membership of one project from its
    /// removal stash: the original track ID, rank key, creation stamp and
    /// album-version rows come back, and the stash is consumed. Undo fails
    /// without a partial write when no removal is stashed, when a live
    /// membership for the project exists again, or when the original rank
    /// has since been taken (for example by an intervening reorder).
    pub fn undo_remove_project_from_release(
        &mut self,
        release_id: &str,
        project_id: &str,
        now_ms: i64,
    ) -> Result<ReleaseTrack> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            require_project(transaction, project_id)?;
            let stash: Option<(String, i64, i64, i64)> = transaction
                .query_row(
                    "SELECT track_id, rank_key, created_at_ms, updated_at_ms
                     FROM release_track_removal
                     WHERE release_id = ?1 AND project_id = ?2",
                    rusqlite::params![release_id, project_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .optional()?;
            let Some((track_id, rank_key, created_at_ms, _updated_at_ms)) = stash else {
                return Err(StorageError::NotFound);
            };
            let live: bool = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM release_track WHERE release_id = ?1 AND project_id = ?2)
                    OR EXISTS(SELECT 1 FROM release_track WHERE release_id = ?1 AND rank_key = ?3)
                    OR EXISTS(SELECT 1 FROM release_track WHERE id = ?4)",
                rusqlite::params![release_id, project_id, rank_key, track_id],
                |row| row.get(0),
            )?;
            if live {
                return Err(StorageError::Conflict);
            }
            let versions = {
                let mut statement = transaction.prepare(
                    "SELECT project_file_id, is_selected, created_at_ms
                     FROM release_track_removal_version
                     WHERE release_id = ?1 AND project_id = ?2
                     ORDER BY created_at_ms, project_file_id",
                )?;
                statement
                    .query_map(rusqlite::params![release_id, project_id], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, bool>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            if versions.is_empty() || versions.len() > crate::MAX_PROJECT_VERSION_IDS {
                return Err(StorageError::InvalidSchema);
            }
            for (project_file_id, _, _) in &versions {
                let belongs: bool = transaction.query_row(
                    "SELECT EXISTS(
                        SELECT 1 FROM project_file WHERE id = ?1 AND project_id = ?2
                     )",
                    rusqlite::params![project_file_id, project_id],
                    |row| row.get(0),
                )?;
                if !belongs {
                    return Err(StorageError::Conflict);
                }
            }
            transaction.execute(
                "INSERT INTO release_track
                     (id, release_id, project_id, rank_key, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![track_id, release_id, project_id, rank_key, created_at_ms, now_ms],
            )?;
            for (project_file_id, is_selected, version_created_at_ms) in &versions {
                transaction.execute(
                    "INSERT INTO release_track_version
                         (release_track_id, project_file_id, is_selected, created_at_ms)
                     VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![track_id, project_file_id, is_selected, version_created_at_ms],
                )?;
            }
            transaction.execute(
                "DELETE FROM release_track_removal WHERE release_id = ?1 AND project_id = ?2",
                rusqlite::params![release_id, project_id],
            )?;
            transaction.execute(
                "UPDATE \"release\" SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })?;
        collect_tracks(&self.connection, release_id)?
            .into_iter()
            .find(|track| track.project_id == project_id)
            .ok_or(StorageError::InvalidSchema)
    }

    /// Reorders the exact current membership set atomically. Duplicate, missing,
    /// foreign, oversized, or partial lists fail before any rank is changed.
    pub fn reorder_release_tracks(
        &mut self,
        release_id: &str,
        project_ids: &[String],
        now_ms: i64,
    ) -> Result<ReleaseTrackList> {
        validate_id(release_id)?;
        check_timestamp(now_ms)?;
        if project_ids.len() > MAX_RELEASE_TRACKS {
            return Err(StorageError::Conflict);
        }
        for project_id in project_ids {
            validate_id(project_id)?;
        }
        let requested = project_ids.iter().cloned().collect::<BTreeSet<_>>();
        if requested.len() != project_ids.len() {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            // Fetch at most one sentinel row past the cap so an over-cap
            // release is rejected below without materializing every stored
            // membership first.
            let fetch_limit =
                i64::try_from(MAX_RELEASE_TRACKS + 1).map_err(|_| StorageError::InvalidSchema)?;
            let current = {
                let mut statement = transaction.prepare(
                    "SELECT id, project_id, created_at_ms
                         FROM release_track WHERE release_id = ?1
                         LIMIT ?2",
                )?;
                statement
                    .query_map(rusqlite::params![release_id, fetch_limit], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            let current_ids = current
                .iter()
                .map(|(_, project_id, _)| project_id.clone())
                .collect::<BTreeSet<_>>();
            if current.len() > MAX_RELEASE_TRACKS || current_ids != requested {
                return Err(StorageError::Conflict);
            }
            if current.is_empty() {
                return Ok(());
            }
            let versions = {
                let mut statement = transaction.prepare(
                    "SELECT release_track_id, project_file_id, is_selected, created_at_ms
                     FROM release_track_version
                     WHERE release_track_id IN (
                         SELECT id FROM release_track WHERE release_id = ?1
                     )",
                )?;
                statement
                    .query_map([release_id], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, bool>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    })?
                    .collect::<rusqlite::Result<Vec<_>>>()?
            };
            transaction.execute(
                "DELETE FROM release_track WHERE release_id = ?1",
                [release_id],
            )?;
            let records = current
                .into_iter()
                .map(|(id, project_id, created_at_ms)| (project_id, (id, created_at_ms)))
                .collect::<BTreeMap<_, _>>();
            for (rank, project_id) in project_ids.iter().enumerate() {
                let (id, created_at_ms) =
                    records.get(project_id).ok_or(StorageError::InvalidSchema)?;
                transaction.execute(
                    "INSERT INTO release_track
                        (id, release_id, project_id, rank_key, created_at_ms, updated_at_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    rusqlite::params![
                        id,
                        release_id,
                        project_id,
                        rank as i64,
                        created_at_ms,
                        now_ms
                    ],
                )?;
                for (track_id, file_id, selected, version_created_at_ms) in
                    versions.iter().filter(|(track_id, _, _, _)| track_id == id)
                {
                    transaction.execute(
                        "INSERT INTO release_track_version
                            (release_track_id, project_file_id, is_selected, created_at_ms)
                         VALUES (?1, ?2, ?3, ?4)",
                        rusqlite::params![track_id, file_id, selected, version_created_at_ms],
                    )?;
                }
            }
            transaction.execute(
                "UPDATE \"release\" SET updated_at_ms = ?1 WHERE id = ?2",
                rusqlite::params![now_ms, release_id],
            )?;
            Ok(())
        })?;
        self.list_release_tracks(release_id)
    }

    pub fn list_release_tracks(&self, release_id: &str) -> Result<ReleaseTrackList> {
        let release = self.read_release(release_id)?;
        let tracks = collect_tracks(&self.connection, release_id)?;
        Ok(ReleaseTrackList { release, tracks })
    }

    /// Lists every dated export candidate associated with one track's
    /// album-version files, with its review state. Presence follows the best
    /// stored location (non-retired first, then newest), matching the
    /// association read model. Bounded to
    /// `MAX_RELEASE_TRACK_AUDIO_CANDIDATES` rows.
    pub fn list_release_track_audio_candidates(
        &self,
        release_id: &str,
        project_id: &str,
    ) -> Result<ReleaseTrackAudioCandidates> {
        validate_id(release_id)?;
        validate_id(project_id)?;
        let track_id: Option<String> = self
            .connection
            .query_row(
                "SELECT id FROM release_track WHERE release_id = ?1 AND project_id = ?2",
                rusqlite::params![release_id, project_id],
                |row| row.get(0),
            )
            .optional()?;
        let track_id = track_id.ok_or(StorageError::NotFound)?;
        let fetch_limit = i64::try_from(MAX_RELEASE_TRACK_AUDIO_CANDIDATES + 1)
            .map_err(|_| StorageError::InvalidSchema)?;
        let candidates = self.collect_audio_candidates(&track_id, fetch_limit)?;
        Ok(ReleaseTrackAudioCandidates {
            release_id: release_id.to_owned(),
            project_id: project_id.to_owned(),
            candidates,
        })
    }

    fn collect_audio_candidates(
        &self,
        track_id: &str,
        fetch_limit: i64,
    ) -> Result<Vec<ReleaseTrackAudioCandidate>> {
        let mut statement = self.connection.prepare(
            "SELECT ea.id, ea.project_file_id, ea.exported_audio_id,
                    epo.display_filename, epo.format, ea.state,
                    epo.modified_at_ns, ea.updated_at_ms
             FROM release_track_version AS rtv
             JOIN export_association AS ea ON ea.project_file_id = rtv.project_file_id
             JOIN exported_audio AS epo ON epo.id = ea.exported_audio_id
             WHERE rtv.release_track_id = ?1
             ORDER BY CASE ea.state
                          WHEN 'confirmed' THEN 0
                          WHEN 'suggested' THEN 1
                          ELSE 2
                      END,
                      epo.modified_at_ns DESC,
                      ea.updated_at_ms DESC,
                      ea.id COLLATE BINARY
             LIMIT ?2",
        )?;
        let associations = statement
            .query_map(rusqlite::params![track_id, fetch_limit], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, i64>(6)?,
                    row.get::<_, i64>(7)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if associations.len() > MAX_RELEASE_TRACK_AUDIO_CANDIDATES {
            return Err(StorageError::InvalidSchema);
        }
        let mut candidates = Vec::with_capacity(associations.len());
        for (
            association_id,
            project_file_id,
            exported_audio_id,
            export_display_filename,
            format_text,
            state,
            exported_modified_at_ns,
            association_updated_at_ms,
        ) in associations
        {
            if !matches!(state.as_str(), "suggested" | "confirmed" | "rejected") {
                return Err(StorageError::InvalidSchema);
            }
            let format = ExportFormat::parse(&format_text)?;
            let best: Option<(String, Option<i64>, Option<String>)> = self
                .connection
                .query_row(
                    "SELECT presence, retired_at_ms, scan_root_id
                     FROM export_location WHERE exported_audio_id = ?1
                     ORDER BY (retired_at_ms IS NULL) DESC,
                              COALESCE(retired_at_ms, created_at_ms) DESC,
                              created_at_ms DESC,
                              id COLLATE BINARY
                     LIMIT 1",
                    [&exported_audio_id],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
                )
                .optional()?;
            let (presence, present) = match best {
                Some((presence_text, retired_at_ms, scan_root_id)) => {
                    let presence = ExportPresence::parse(&presence_text)?;
                    (
                        presence,
                        presence == ExportPresence::Present
                            && retired_at_ms.is_none()
                            && scan_root_id.is_some(),
                    )
                }
                None => (ExportPresence::Missing, false),
            };
            candidates.push(ReleaseTrackAudioCandidate {
                association_id,
                project_file_id,
                exported_audio_id,
                export_display_filename,
                format,
                state,
                presence,
                present,
                exported_modified_at_ns,
                association_updated_at_ms,
            });
        }
        Ok(candidates)
    }

    /// Returns a bounded page of the releases containing one project, across
    /// active and archived releases. Track numbers are counted within each
    /// release without materializing all of the project's memberships or any
    /// release's complete track list.
    pub fn list_project_releases(
        &self,
        project_id: &str,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ProjectReleasePage> {
        self.list_project_releases_in_scope(ReleaseListScope::All, project_id, page_size, cursor)
    }

    /// Returns a bounded page of one project's releases restricted to one
    /// archive scope; `total_count` counts only that scope.
    pub fn list_project_releases_in_scope(
        &self,
        scope: ReleaseListScope,
        project_id: &str,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ProjectReleasePage> {
        validate_id(project_id)?;
        if page_size == 0 || page_size > MAX_RELEASE_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        require_project(&self.connection, project_id)?;
        let offset = match cursor {
            Some(value) => decode_release_cursor(value)?,
            None => 0,
        };
        let total_count: i64 = self.connection.query_row(
            &format!(
                "SELECT count(*) FROM release_track AS rt
                 JOIN \"release\" AS r ON r.id = rt.release_id
                 WHERE rt.project_id = ?1 AND {}",
                scope.predicate()
            ),
            [project_id],
            |row| row.get(0),
        )?;
        let fetch_limit = i64::try_from(page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
        let offset_i64 = i64::try_from(offset).map_err(|_| StorageError::InvalidCursor)?;
        let memberships = {
            let sql = format!(
                "SELECT rt.release_id, rt.rank_key,
                        (SELECT count(*)
                         FROM release_track AS ordered
                         WHERE ordered.release_id = rt.release_id
                           AND (ordered.rank_key < rt.rank_key
                                OR (ordered.rank_key = rt.rank_key AND ordered.id <= rt.id)))
                 FROM release_track AS rt
                 JOIN \"release\" AS r ON r.id = rt.release_id
                 WHERE rt.project_id = ?1 AND {}
                 ORDER BY r.created_at_ms, r.id
                 LIMIT ?2 OFFSET ?3",
                scope.predicate()
            );
            let mut statement = self.connection.prepare(&sql)?;
            statement
                .query_map(
                    rusqlite::params![project_id, fetch_limit, offset_i64],
                    |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, i64>(1)?,
                            row.get::<_, i64>(2)?,
                        ))
                    },
                )?
                .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let has_more = memberships.len() > page_size;
        let mut releases = Vec::with_capacity(memberships.len().min(page_size));
        for (release_id, rank_key, track_number) in memberships.into_iter().take(page_size) {
            releases.push(ProjectRelease {
                release: self.read_release(&release_id)?,
                rank_key,
                track_number,
            });
        }
        let next_cursor = next_release_cursor(offset, releases.len(), has_more)?;
        Ok(ProjectReleasePage {
            releases,
            total_count,
            next_cursor,
            has_more,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{
        BoardFilters, MAX_BOARD_ALBUM_FILTER_VALUES, MAX_BOARD_GENRE_FILTER_CHARS,
        MAX_BOARD_GENRE_FILTER_VALUES,
    };
    use crate::migrations::MIGRATIONS;
    use crate::tests::TestDirectory;
    use rusqlite::params;
    use std::collections::{BTreeMap, BTreeSet};

    fn insert_project_file(database: &Database, id: &str, at_ms: i64) {
        database
            .connection
            .execute(
                "INSERT INTO project_file
                    (id, display_filename, extension, byte_size, modified_at_ms,
                     modified_at_ns, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, 'flp', 1, ?3, ?3, ?3, ?3)",
                params![id, format!("{id}.flp"), at_ms],
            )
            .unwrap();
    }

    fn insert_location(database: &Database, root_id: &str, project_file_id: &str, presence: &str) {
        let path = format!("{project_file_id}.flp");
        database
            .connection
            .execute(
                "INSERT INTO file_location
                    (id, project_file_id, scan_root_id, detached_scan_root_id,
                     normalized_path, locator_key, relative_path, byte_size,
                     modified_at_ms, modified_at_ns, identity_volume_serial,
                     identity_file_id, presence, last_seen_scan_run_id,
                     last_seen_at_ms, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?4, 1, 10, 10,
                         NULL, NULL, ?6, NULL, 10, 10, 10)",
                params![
                    format!("location-{project_file_id}"),
                    project_file_id,
                    root_id,
                    path,
                    format!("v1:i:{project_file_id}.flp"),
                    presence,
                ],
            )
            .unwrap();
    }

    fn set_board_state(database: &Database, project_file_id: &str, stage_id: &str, archived: bool) {
        database
            .connection
            .execute(
                "INSERT INTO project_board_state
                    (project_file_id, workflow_stage_id, archived_at_ms)
                 VALUES (?1, ?2, ?3)",
                params![project_file_id, stage_id, archived.then_some(10_i64)],
            )
            .unwrap();
    }

    #[test]
    fn release_listing_is_bounded_and_uses_continuation_cursors() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        for index in 0..3 {
            database
                .create_release(&format!("Release {index}"), ReleaseKind::Album, 100 + index)
                .unwrap();
        }

        let first = database.list_releases(2, None).unwrap();
        assert_eq!(first.releases.len(), 2);
        assert!(first.has_more);
        let cursor = first.next_cursor.as_deref().unwrap();
        assert_eq!(cursor, "v1:2");
        let second = database.list_releases(2, Some(cursor)).unwrap();
        assert_eq!(second.releases.len(), 1);
        assert!(!second.has_more);
        assert_eq!(second.next_cursor, None);

        assert_eq!(
            database.list_releases(0, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_releases(MAX_RELEASE_PAGE_SIZE + 1, None),
            Err(StorageError::InvalidSchema)
        );
        for cursor in ["", "v1:", "v2:0", "v1:01", "v1:1000001"] {
            assert_eq!(
                database.list_releases(10, Some(cursor)),
                Err(StorageError::InvalidCursor)
            );
        }
    }

    #[test]
    fn project_release_listing_is_bounded_and_reports_total_count() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "project-one", 10);
        for index in 0..3 {
            let release = database
                .create_release(&format!("Release {index}"), ReleaseKind::Album, 100 + index)
                .unwrap();
            database
                .add_project_to_release(&release.id, "project-one", 200 + index)
                .unwrap();
        }

        let first = database
            .list_project_releases("project-one", 2, None)
            .unwrap();
        assert_eq!(first.releases.len(), 2);
        assert_eq!(first.total_count, 3);
        assert!(first.has_more);
        assert_eq!(first.next_cursor.as_deref(), Some("v1:2"));
        let second = database
            .list_project_releases("project-one", 2, first.next_cursor.as_deref())
            .unwrap();
        assert_eq!(second.releases.len(), 1);
        assert!(
            first
                .releases
                .iter()
                .all(|release| release.release.id != second.releases[0].release.id)
        );
        assert_eq!(second.total_count, 3);
        assert!(!second.has_more);
        assert_eq!(second.next_cursor, None);

        assert_eq!(
            database.list_project_releases("project-one", 0, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_project_releases("project-one", MAX_RELEASE_PAGE_SIZE + 1, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_project_releases("project-one", 10, Some("v1:01")),
            Err(StorageError::InvalidCursor)
        );
    }

    #[test]
    fn release_track_overflow_is_rejected_after_fetching_only_the_sentinel_row() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let release = database
            .create_release("Over the track cap", ReleaseKind::Album, 100)
            .unwrap();
        for index in 0..=MAX_RELEASE_TRACKS {
            let project_id = format!("overflow-project-{index}");
            database
                .connection
                .execute(
                    "INSERT INTO project (id, display_name, created_at_ms, updated_at_ms)
                     VALUES (?1, ?1, 0, 0)",
                    [&project_id],
                )
                .unwrap();
            database
                .connection
                .execute(
                    "INSERT INTO release_track
                        (id, release_id, project_id, rank_key, created_at_ms, updated_at_ms)
                     VALUES (?1, ?2, ?3, ?4, 0, 0)",
                    params![
                        format!("overflow-track-{index}"),
                        release.id,
                        project_id,
                        index as i64
                    ],
                )
                .unwrap();
        }
        let stored_count: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM release_track WHERE release_id = ?1",
                [&release.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_count, (MAX_RELEASE_TRACKS + 1) as i64);
        assert_eq!(
            database.list_release_tracks(&release.id),
            Err(StorageError::InvalidSchema)
        );
    }

    #[test]
    fn reorder_over_cap_tracks_is_rejected_after_fetching_only_the_sentinel_row() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let release = database
            .create_release("Reorder over the track cap", ReleaseKind::Album, 100)
            .unwrap();
        for index in 0..=MAX_RELEASE_TRACKS {
            let project_id = format!("reorder-overflow-project-{index}");
            database
                .connection
                .execute(
                    "INSERT INTO project (id, display_name, created_at_ms, updated_at_ms)
                     VALUES (?1, ?1, 0, 0)",
                    [&project_id],
                )
                .unwrap();
            database
                .connection
                .execute(
                    "INSERT INTO release_track
                        (id, release_id, project_id, rank_key, created_at_ms, updated_at_ms)
                     VALUES (?1, ?2, ?3, ?4, 0, 0)",
                    params![
                        format!("reorder-overflow-track-{index}"),
                        release.id,
                        project_id,
                        index as i64
                    ],
                )
                .unwrap();
        }
        let requested = (0..MAX_RELEASE_TRACKS)
            .rev()
            .map(|index| format!("reorder-overflow-project-{index}"))
            .collect::<Vec<_>>();
        assert_eq!(
            database.reorder_release_tracks(&release.id, &requested, 101),
            Err(StorageError::Conflict)
        );
        let stored_count: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM release_track WHERE release_id = ?1",
                [&release.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_count, (MAX_RELEASE_TRACKS + 1) as i64);
        let first_rank: i64 = database
            .connection
            .query_row(
                "SELECT rank_key FROM release_track WHERE id = 'reorder-overflow-track-0'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(first_rank, 0);
    }

    #[test]
    fn deleting_release_cascades_only_its_memberships() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "project-one", 10);
        let deleted = database
            .create_release("Deleted", ReleaseKind::Album, 100)
            .unwrap();
        let kept = database
            .create_release("Kept", ReleaseKind::Ep, 101)
            .unwrap();
        database
            .add_project_to_release(&deleted.id, "project-one", 102)
            .unwrap();
        database
            .add_project_to_release(&kept.id, "project-one", 103)
            .unwrap();

        database.delete_release(&deleted.id).unwrap();
        assert_eq!(
            database.list_release_tracks(&deleted.id),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.list_release_tracks(&kept.id).unwrap().tracks.len(),
            1
        );
        assert_eq!(
            database
                .list_project_releases("project-one", MAX_RELEASE_PAGE_SIZE, None)
                .unwrap()
                .releases
                .len(),
            1
        );
        let project_count: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM project WHERE id = 'project-one'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(project_count, 1);
        assert_eq!(
            database.delete_release(&deleted.id),
            Err(StorageError::NotFound)
        );
    }

    #[test]
    fn migration_backfills_the_logical_project_spine_and_defaults_new_files() {
        let connection = rusqlite::Connection::open_in_memory().unwrap();
        connection
            .execute_batch(
                "CREATE TABLE project_file (
                    id TEXT PRIMARY KEY,
                    display_filename TEXT NOT NULL,
                    created_at_ms INTEGER NOT NULL,
                    updated_at_ms INTEGER NOT NULL
                 ) STRICT;
                 INSERT INTO project_file VALUES ('existing-file', 'Existing.flp', 10, 12);",
            )
            .unwrap();
        connection
            .execute_batch(include_str!("../migrations/033_release_albums.sql"))
            .unwrap();
        let existing_project: String = connection
            .query_row(
                "SELECT project_id FROM project_file WHERE id = 'existing-file'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(existing_project, "existing-file");

        connection
            .execute(
                "INSERT INTO project_file VALUES ('new-file', 'New.flp', 20, 21, NULL)",
                [],
            )
            .unwrap();
        let project: (String, String) = connection
            .query_row(
                "SELECT pf.project_id, p.display_name
                 FROM project_file AS pf JOIN project AS p ON p.id = pf.project_id
                 WHERE pf.id = 'new-file'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(project, ("new-file".to_owned(), "New.flp".to_owned()));
    }

    #[test]
    fn membership_appends_readds_at_end_and_reorder_rejects_without_partial_write() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        for (index, id) in ["project-a", "project-b", "project-c"].iter().enumerate() {
            insert_project_file(&database, id, 10 + index as i64);
        }
        let release = database
            .create_release("Shared title", ReleaseKind::Album, 100)
            .unwrap();
        let second = database
            .create_release("Shared title", ReleaseKind::Ep, 101)
            .unwrap();
        assert_ne!(release.id, second.id);

        database
            .add_project_to_release(&release.id, "project-a", 102)
            .unwrap();
        database
            .add_project_to_release(&release.id, "project-b", 103)
            .unwrap();
        database
            .add_project_to_release(&release.id, "project-c", 104)
            .unwrap();
        database
            .add_project_to_release(&second.id, "project-a", 105)
            .unwrap();
        assert_eq!(
            database.add_project_to_release(&release.id, "project-a", 106),
            Err(StorageError::Conflict)
        );

        database
            .remove_project_from_release(&release.id, "project-b", 106)
            .unwrap();
        let readded = database
            .add_project_to_release(&release.id, "project-b", 107)
            .unwrap();
        assert_eq!(readded.rank_key, 3);
        assert_eq!(readded.track_number, 3);
        let before = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(
            before
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.track_number))
                .collect::<Vec<_>>(),
            [("project-a", 1), ("project-c", 2), ("project-b", 3)]
        );
        let project_release = database
            .list_project_releases("project-b", MAX_RELEASE_PAGE_SIZE, None)
            .unwrap()
            .releases
            .into_iter()
            .find(|membership| membership.release.id == release.id)
            .unwrap();
        assert_eq!(project_release.track_number, 3);

        let duplicate_order = vec![
            "project-c".to_owned(),
            "project-c".to_owned(),
            "project-a".to_owned(),
            "project-b".to_owned(),
        ];
        assert_eq!(
            database.reorder_release_tracks(&release.id, &duplicate_order, 108),
            Err(StorageError::Conflict)
        );
        assert_eq!(database.list_release_tracks(&release.id).unwrap(), before);

        let valid_order = vec![
            "project-c".to_owned(),
            "project-b".to_owned(),
            "project-a".to_owned(),
        ];
        let reordered = database
            .reorder_release_tracks(&release.id, &valid_order, 109)
            .unwrap();
        assert_eq!(
            reordered
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.rank_key))
                .collect::<Vec<_>>(),
            [("project-c", 0), ("project-b", 1), ("project-a", 2)]
        );
        assert_eq!(
            database
                .list_project_releases("project-a", MAX_RELEASE_PAGE_SIZE, None)
                .unwrap()
                .releases
                .len(),
            2
        );
    }

    #[test]
    fn completion_is_derived_from_finalized_source_and_project_archive_state() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        insert_project_file(&database, "ready", 10);
        insert_project_file(&database, "no-source", 11);
        insert_project_file(&database, "archived", 12);
        insert_project_file(&database, "not-finalized", 13);
        insert_location(&database, &root.id, "ready", "present");
        insert_location(&database, &root.id, "archived", "present");
        insert_location(&database, &root.id, "not-finalized", "present");
        set_board_state(&database, "ready", "ws_finished", false);
        set_board_state(&database, "no-source", "ws_finished", false);
        set_board_state(&database, "archived", "ws_finished", true);
        set_board_state(&database, "not-finalized", "ws_mix", false);

        let release = database
            .create_release("Read through current state", ReleaseKind::Album, 100)
            .unwrap();
        for project_id in ["ready", "no-source", "archived", "not-finalized"] {
            database
                .add_project_to_release(&release.id, project_id, 101)
                .unwrap();
        }
        let tracks = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(tracks.release.completion.total_tracks, 4);
        assert_eq!(tracks.release.completion.active_tracks, 3);
        assert_eq!(tracks.release.completion.ready_tracks, 1);
        assert_eq!(tracks.release.completion.not_ready_tracks, 2);
        assert_eq!(tracks.release.completion.archived_tracks, 1);
        assert!(!tracks.release.completion.is_ready);
        let no_source = tracks
            .tracks
            .iter()
            .find(|track| track.project_id == "no-source")
            .unwrap();
        assert_eq!(
            no_source.blocking_reasons,
            ["Source missing or unavailable"]
        );
        let archived_track = tracks
            .tracks
            .iter()
            .find(|track| track.project_id == "archived")
            .unwrap();
        assert_eq!(archived_track.blocking_reasons, ["Archived"]);

        let empty = database
            .create_release("Empty", ReleaseKind::Album, 102)
            .unwrap();
        assert_eq!(empty.completion.total_tracks, 0);
        assert!(!empty.completion.is_ready);

        let all_archived = database
            .create_release("All archived", ReleaseKind::Album, 102)
            .unwrap();
        database
            .add_project_to_release(&all_archived.id, "archived", 102)
            .unwrap();
        let archived_summary = database
            .list_release_tracks(&all_archived.id)
            .unwrap()
            .release
            .completion;
        assert_eq!(archived_summary.total_tracks, 1);
        assert_eq!(archived_summary.active_tracks, 0);
        assert_eq!(archived_summary.archived_tracks, 1);
        assert!(!archived_summary.is_ready);

        database
            .set_release_archived(&release.id, true, 103)
            .unwrap();
        let project_archived: Option<i64> = database
            .connection
            .query_row(
                "SELECT archived_at_ms FROM project_board_state WHERE project_file_id = 'ready'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(project_archived, None);
        assert_eq!(
            database
                .list_release_tracks(&release.id)
                .unwrap()
                .tracks
                .len(),
            4
        );
    }

    #[test]
    fn board_album_filters_use_release_ids_and_active_memberships() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        for id in ["project-a", "project-b", "project-c"] {
            insert_project_file(&database, id, 10);
            insert_location(&database, &root.id, id, "present");
        }
        let first = database
            .create_release("First", ReleaseKind::Album, 100)
            .unwrap();
        let second = database
            .create_release("Second", ReleaseKind::Album, 101)
            .unwrap();
        for project_id in ["project-a", "project-b"] {
            database
                .add_project_to_release(&first.id, project_id, 102)
                .unwrap();
        }
        for project_id in ["project-a", "project-c"] {
            database
                .add_project_to_release(&second.id, project_id, 103)
                .unwrap();
        }

        let matching = database
            .read_board_filtered(&BoardFilters {
                albums: vec![first.id.clone(), second.id.clone()],
                album_mode: "and".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert_eq!(
            matching
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["project-a".to_owned()])
        );

        let matching_any = database
            .read_board_filtered(&BoardFilters {
                albums: vec![first.id.clone(), second.id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert_eq!(matching_any.entries.len(), 3);

        database
            .set_release_archived(&second.id, true, 104)
            .unwrap();
        let archived_filter = database
            .read_board_filtered(&BoardFilters {
                albums: vec![second.id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert!(archived_filter.entries.is_empty());

        database
            .set_release_archived(&second.id, false, 105)
            .unwrap();
        let restored_filter = database
            .read_board_filtered(&BoardFilters {
                albums: vec![second.id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert_eq!(
            restored_filter
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["project-a".to_owned(), "project-c".to_owned()])
        );

        for albums in [
            vec![String::new()],
            vec!["album\nid".to_owned()],
            vec!["a".repeat(129)],
            (0..=MAX_BOARD_ALBUM_FILTER_VALUES)
                .map(|index| format!("album-{index}"))
                .collect(),
        ] {
            assert_eq!(
                database.read_board_filtered(&BoardFilters {
                    albums,
                    album_mode: "or".to_owned(),
                    ..BoardFilters::default()
                }),
                Err(StorageError::InvalidSchema)
            );
        }
        assert_eq!(
            database.read_board_filtered(&BoardFilters {
                album_mode: "xor".to_owned(),
                ..BoardFilters::default()
            }),
            Err(StorageError::InvalidSchema)
        );
    }

    fn set_saved_genre(database: &Database, file_id: &str, unique: &str, genre_json: &str) {
        let snapshot_id = format!("snapshot-{unique}");
        let payload = format!(r#"{{"genre":{genre_json}}}"#);
        database
            .connection
            .execute(
                "INSERT INTO metadata_snapshot
                    (id, project_file_id, input_root_id, input_location_id,
                     input_root_revision, input_file_revision, input_location_revision,
                     input_byte_size, input_modified_at_ns, input_content_sha256,
                     adapter_id, adapter_version, protocol_version,
                     parser_schema_version, projection_version, outcome, payload_json,
                     parsed_at_ms)
                 VALUES (?1, ?2, 'root', 'loc', 0, 0, 0, 1, 1, ?3,
                         'rust-flp-parser', '0.1.12', 1, 3, 1, 'partial', ?4, 1)",
                params![snapshot_id, file_id, "a".repeat(64), payload],
            )
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = ?1 WHERE id = ?2",
                params![snapshot_id, file_id],
            )
            .unwrap();
    }

    #[test]
    fn board_genre_filters_use_effective_genre_and_compose_with_albums_and_tags() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        for id in [
            "manual-house",
            "file-techno",
            "tag-only-house",
            "second-album",
        ] {
            insert_project_file(&database, id, 10);
            insert_location(&database, &root.id, id, "present");
        }
        let first = database
            .create_release("First", ReleaseKind::Album, 100)
            .unwrap();
        let second = database
            .create_release("Second", ReleaseKind::Album, 101)
            .unwrap();
        for project_id in ["manual-house", "file-techno", "second-album"] {
            database
                .add_project_to_release(&first.id, project_id, 102)
                .unwrap();
        }
        database
            .add_project_to_release(&second.id, "second-album", 103)
            .unwrap();

        database
            .set_manual_genres(
                "manual-house",
                &["House".to_owned(), "Disco".to_owned()],
                110,
            )
            .unwrap();
        database
            .set_manual_genres("file-techno", &["House".to_owned()], 110)
            .unwrap();
        database
            .set_manual_genres("tag-only-house", &["Ambient".to_owned()], 110)
            .unwrap();
        database
            .set_manual_genres("second-album", &["House".to_owned()], 110)
            .unwrap();
        // The saved file Genre wins over manual choices while present.
        set_saved_genre(
            &database,
            "file-techno",
            "techno",
            r#"{"status":"extracted","value":" Techno "}"#,
        );
        database
            .set_project_tags("manual-house", &["live".to_owned()])
            .unwrap();
        database
            .set_project_tags("file-techno", &["live".to_owned()])
            .unwrap();
        database
            .set_project_tags("tag-only-house", &["house".to_owned()])
            .unwrap();

        let board_ids = |filters: &BoardFilters| {
            database
                .read_board_filtered(filters)
                .unwrap()
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>()
        };

        // Manual House matches; the file-Genre project does not match its
        // underneath manual House, and the tag named "house" is a separate
        // category that does not satisfy a Genre selection.
        assert_eq!(
            board_ids(&BoardFilters {
                genres: vec!["house".to_owned()],
                genre_mode: "and".to_owned(),
                ..BoardFilters::default()
            }),
            BTreeSet::from(["manual-house".to_owned(), "second-album".to_owned()])
        );
        assert_eq!(
            board_ids(&BoardFilters {
                genres: vec![" TECHNO ".to_owned()],
                genre_mode: "and".to_owned(),
                ..BoardFilters::default()
            }),
            BTreeSet::from(["file-techno".to_owned()])
        );
        // All/any within the Genre category.
        assert_eq!(
            board_ids(&BoardFilters {
                genres: vec!["house".to_owned(), "disco".to_owned()],
                genre_mode: "and".to_owned(),
                ..BoardFilters::default()
            }),
            BTreeSet::from(["manual-house".to_owned()])
        );
        assert_eq!(
            board_ids(&BoardFilters {
                genres: vec!["house".to_owned(), "disco".to_owned()],
                genre_mode: "or".to_owned(),
                ..BoardFilters::default()
            }),
            BTreeSet::from(["manual-house".to_owned(), "second-album".to_owned()])
        );
        // AND across Album, Genre and Tags categories.
        assert_eq!(
            board_ids(&BoardFilters {
                albums: vec![first.id.clone()],
                album_mode: "and".to_owned(),
                genres: vec!["house".to_owned()],
                genre_mode: "and".to_owned(),
                tags: vec!["live".to_owned()],
                tag_mode: "and".to_owned(),
                ..BoardFilters::default()
            }),
            BTreeSet::from(["manual-house".to_owned()])
        );
        // The identical name in the Tags category matches only its owner.
        assert_eq!(
            board_ids(&BoardFilters {
                tags: vec!["house".to_owned()],
                tag_mode: "and".to_owned(),
                ..BoardFilters::default()
            }),
            BTreeSet::from(["tag-only-house".to_owned()])
        );
        // Empty selections are no-ops in every category and mode.
        let unfiltered = database
            .read_board_filtered(&BoardFilters::default())
            .unwrap();
        assert_eq!(unfiltered.total_projects, 4);
        assert_eq!(unfiltered.entries.len(), 4);
        assert_eq!(
            database
                .read_board_filtered(&BoardFilters {
                    genres: Vec::new(),
                    genre_mode: "or".to_owned(),
                    ..BoardFilters::default()
                })
                .unwrap()
                .total_projects,
            4
        );
        // A song in two albums is counted once under an OR album selection.
        let two_albums = BoardFilters {
            albums: vec![first.id.clone(), second.id.clone()],
            album_mode: "or".to_owned(),
            genres: vec!["house".to_owned()],
            genre_mode: "and".to_owned(),
            ..BoardFilters::default()
        };
        let two_albums_read = database.read_board_filtered(&two_albums).unwrap();
        assert_eq!(two_albums_read.total_projects, 2);
        assert_eq!(two_albums_read.entries.len(), 2);
        // Archived albums stay excluded from the combined filter, and
        // restoring the album re-includes its memberships.
        let _ = board_ids;
        database
            .set_release_archived(&second.id, true, 104)
            .unwrap();
        let board_ids = |filters: &BoardFilters| {
            database
                .read_board_filtered(filters)
                .unwrap()
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(
            board_ids(&BoardFilters {
                albums: vec![second.id.clone()],
                album_mode: "or".to_owned(),
                genres: vec!["house".to_owned()],
                ..BoardFilters::default()
            }),
            BTreeSet::new()
        );
        let _ = board_ids;
        database
            .set_release_archived(&second.id, false, 105)
            .unwrap();
        let board_ids = |filters: &BoardFilters| {
            database
                .read_board_filtered(filters)
                .unwrap()
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>()
        };
        assert_eq!(
            board_ids(&BoardFilters {
                albums: vec![first.id.clone(), second.id.clone()],
                album_mode: "and".to_owned(),
                genres: vec!["house".to_owned()],
                ..BoardFilters::default()
            }),
            BTreeSet::from(["second-album".to_owned()])
        );
        // Board and root-scoped Library agree for the same scope and filters.
        let library_filters = BoardFilters {
            genres: vec!["house".to_owned()],
            genre_mode: "or".to_owned(),
            ..BoardFilters::default()
        };
        let board_set = board_ids(&library_filters);
        let page = database
            .browse_library(
                &crate::LibraryQuery {
                    scan_root_id: root.id.clone(),
                    page_size: 100,
                    cursor: None,
                    snapshot: None,
                },
                &crate::LibraryView {
                    filters: Some(library_filters),
                    ..crate::LibraryView::default()
                },
            )
            .unwrap();
        assert_eq!(
            page.locations
                .iter()
                .map(|location| location.project_file_id.clone())
                .collect::<BTreeSet<_>>(),
            board_set
        );
        // A confirmed-empty saved Genre returns to the manual choices; an
        // unsupported analysis is unknown and also leaves them effective.
        set_saved_genre(
            &database,
            "file-techno",
            "blank",
            r#"{"status":"extracted","value":""}"#,
        );
        assert!(
            board_ids(&BoardFilters {
                genres: vec!["techno".to_owned()],
                ..BoardFilters::default()
            })
            .is_empty()
        );
        assert_eq!(
            board_ids(&BoardFilters {
                genres: vec!["house".to_owned()],
                ..BoardFilters::default()
            }),
            BTreeSet::from([
                "file-techno".to_owned(),
                "manual-house".to_owned(),
                "second-album".to_owned()
            ])
        );
        set_saved_genre(
            &database,
            "file-techno",
            "unsupported",
            r#"{"status":"unsupported","reason":"FIELD_NOT_IN_PROFILE"}"#,
        );
        assert_eq!(
            board_ids(&BoardFilters {
                genres: vec!["house".to_owned()],
                ..BoardFilters::default()
            }),
            BTreeSet::from([
                "file-techno".to_owned(),
                "manual-house".to_owned(),
                "second-album".to_owned()
            ])
        );
        // Malformed or unbounded Genre selections fail closed at storage.
        for genres in [
            vec![String::new()],
            vec!["  ".to_owned()],
            vec!["bad\tgenre".to_owned()],
            vec!["x".repeat(MAX_BOARD_GENRE_FILTER_CHARS + 1)],
            (0..=MAX_BOARD_GENRE_FILTER_VALUES)
                .map(|index| format!("genre-{index}"))
                .collect(),
        ] {
            assert_eq!(
                database.read_board_filtered(&BoardFilters {
                    genres,
                    genre_mode: "or".to_owned(),
                    ..BoardFilters::default()
                }),
                Err(StorageError::InvalidSchema)
            );
        }
        assert_eq!(
            database.read_board_filtered(&BoardFilters {
                genre_mode: "xor".to_owned(),
                ..BoardFilters::default()
            }),
            Err(StorageError::InvalidSchema)
        );
    }

    #[test]
    fn empty_release_index_and_project_without_memberships_read_empty_pages() {
        let directory = TestDirectory::new();
        let database = Database::open(directory.path()).unwrap();
        insert_project_file(&database, "project-one", 10);

        assert_eq!(
            database.list_releases(MAX_RELEASE_PAGE_SIZE, None).unwrap(),
            ReleasePage {
                releases: Vec::new(),
                next_cursor: None,
                has_more: false,
            }
        );
        assert_eq!(
            database
                .list_project_releases("project-one", MAX_RELEASE_PAGE_SIZE, None)
                .unwrap(),
            ProjectReleasePage {
                releases: Vec::new(),
                total_count: 0,
                next_cursor: None,
                has_more: false,
            }
        );
    }

    #[test]
    fn completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        let renamed = database
            .rename_workflow_stage("ws_finished", "Delivered")
            .unwrap();
        assert_eq!(renamed.built_in_key.as_deref(), Some("finished"));
        let lookalike_stage = database.create_workflow_stage("Finalized").unwrap();
        assert_eq!(lookalike_stage.built_in_key, None);

        for id in [
            "ready-a",
            "ready-b",
            "archived-a",
            "archived-b",
            "mixed-ready",
            "mixed-blocked",
            "lookalike",
        ] {
            insert_project_file(&database, id, 10);
        }
        for id in [
            "ready-a",
            "ready-b",
            "archived-a",
            "archived-b",
            "mixed-ready",
        ] {
            insert_location(&database, &root.id, id, "present");
        }
        insert_location(&database, &root.id, "mixed-blocked", "missing");
        insert_location(&database, &root.id, "lookalike", "present");
        set_board_state(&database, "ready-a", "ws_finished", false);
        set_board_state(&database, "ready-b", "ws_finished", false);
        set_board_state(&database, "archived-a", "ws_finished", true);
        set_board_state(&database, "archived-b", "ws_finished", true);
        set_board_state(&database, "mixed-ready", "ws_finished", false);
        set_board_state(&database, "mixed-blocked", "ws_mix", false);
        set_board_state(&database, "lookalike", &lookalike_stage.id, false);

        let ready = database
            .create_release("Ready", ReleaseKind::Album, 100)
            .unwrap();
        for id in ["ready-a", "ready-b", "archived-a"] {
            database.add_project_to_release(&ready.id, id, 101).unwrap();
        }
        let ready_tracks = database.list_release_tracks(&ready.id).unwrap();
        assert_eq!(
            ready_tracks
                .tracks
                .iter()
                .map(|track| (
                    track.project_id.as_str(),
                    track.ready,
                    track.blocking_reasons.clone()
                ))
                .collect::<Vec<_>>(),
            [
                ("ready-a", true, vec![]),
                ("ready-b", true, vec![]),
                ("archived-a", false, vec!["Archived".to_owned()]),
            ]
        );
        assert_eq!(
            ready_tracks.release.completion,
            ReleaseCompletionSummary {
                total_tracks: 3,
                active_tracks: 2,
                ready_tracks: 2,
                not_ready_tracks: 0,
                archived_tracks: 1,
                is_ready: true,
            }
        );

        let not_ready = database
            .create_release("Not ready", ReleaseKind::Album, 102)
            .unwrap();
        for id in ["mixed-ready", "mixed-blocked"] {
            database
                .add_project_to_release(&not_ready.id, id, 103)
                .unwrap();
        }
        let not_ready_tracks = database.list_release_tracks(&not_ready.id).unwrap();
        let mixed_blocked = not_ready_tracks
            .tracks
            .iter()
            .find(|track| track.project_id == "mixed-blocked")
            .unwrap();
        assert!(!mixed_blocked.ready);
        assert_eq!(
            mixed_blocked.blocking_reasons,
            ["Stage not terminal", "Source missing or unavailable"]
        );
        assert_eq!(
            not_ready_tracks.release.completion,
            ReleaseCompletionSummary {
                total_tracks: 2,
                active_tracks: 2,
                ready_tracks: 1,
                not_ready_tracks: 1,
                archived_tracks: 0,
                is_ready: false,
            }
        );

        let lookalike_release = database
            .create_release("Lookalike only", ReleaseKind::Album, 104)
            .unwrap();
        database
            .add_project_to_release(&lookalike_release.id, "lookalike", 105)
            .unwrap();
        let lookalike_tracks = database.list_release_tracks(&lookalike_release.id).unwrap();
        assert!(!lookalike_tracks.tracks[0].ready);
        assert_eq!(
            lookalike_tracks.tracks[0].blocking_reasons,
            ["Stage not terminal"]
        );

        let all_archived = database
            .create_release("All archived", ReleaseKind::Album, 106)
            .unwrap();
        for id in ["archived-a", "archived-b"] {
            database
                .add_project_to_release(&all_archived.id, id, 107)
                .unwrap();
        }
        let archived_tracks = database.list_release_tracks(&all_archived.id).unwrap();
        assert_eq!(
            archived_tracks
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.track_number))
                .collect::<Vec<_>>(),
            [("archived-a", 1), ("archived-b", 2)]
        );
        assert_eq!(
            archived_tracks.release.completion,
            ReleaseCompletionSummary {
                total_tracks: 2,
                active_tracks: 0,
                ready_tracks: 0,
                not_ready_tracks: 0,
                archived_tracks: 2,
                is_ready: false,
            }
        );
    }

    #[test]
    fn completion_refreshes_after_stage_source_and_archive_changes_without_rewriting_memberships() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        for id in ["ready", "unfinished"] {
            insert_project_file(&database, id, 10);
        }
        insert_location(&database, &root.id, "ready", "present");
        insert_location(&database, &root.id, "unfinished", "missing");
        set_board_state(&database, "ready", "ws_finished", false);
        set_board_state(&database, "unfinished", "ws_mix", false);
        let release = database
            .create_release("Derived", ReleaseKind::Album, 100)
            .unwrap();
        database
            .add_project_to_release(&release.id, "ready", 101)
            .unwrap();
        database
            .add_project_to_release(&release.id, "unfinished", 102)
            .unwrap();
        let read_stored_memberships = |database: &Database| {
            let mut statement = database
                .connection
                .prepare(
                    "SELECT id, project_id, rank_key, created_at_ms, updated_at_ms
                     FROM release_track WHERE release_id = ?1 ORDER BY rank_key",
                )
                .unwrap();
            statement
                .query_map([&release.id], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<Vec<(String, String, i64, i64, i64)>>>()
                .unwrap()
        };
        let membership_rows = read_stored_memberships(&database);

        let before = database
            .list_release_tracks(&release.id)
            .unwrap()
            .release
            .completion;
        assert_eq!(before.ready_tracks, 1);
        assert_eq!(before.not_ready_tracks, 1);
        assert!(!before.is_ready);

        database
            .connection
            .execute(
                "UPDATE file_location SET presence = 'present'
                 WHERE project_file_id = 'unfinished'",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_board_state SET workflow_stage_id = 'ws_finished'
                 WHERE project_file_id = 'unfinished'",
                [],
            )
            .unwrap();
        let fixed = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(fixed.release.completion.ready_tracks, 2);
        assert_eq!(fixed.release.completion.not_ready_tracks, 0);
        assert!(fixed.release.completion.is_ready);
        assert!(fixed.tracks.iter().all(|track| track.ready));

        database
            .connection
            .execute(
                "UPDATE project_board_state SET archived_at_ms = 55
                 WHERE project_file_id = 'ready'",
                [],
            )
            .unwrap();
        let one_archived = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(one_archived.release.completion.active_tracks, 1);
        assert_eq!(one_archived.release.completion.ready_tracks, 1);
        assert_eq!(one_archived.release.completion.archived_tracks, 1);
        assert!(one_archived.release.completion.is_ready);

        database
            .connection
            .execute(
                "UPDATE file_location SET presence = 'missing'
                 WHERE project_file_id = 'unfinished'",
                [],
            )
            .unwrap();
        let lost_source = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(lost_source.release.completion.active_tracks, 1);
        assert_eq!(lost_source.release.completion.ready_tracks, 0);
        assert_eq!(lost_source.release.completion.not_ready_tracks, 1);
        assert_eq!(lost_source.release.completion.archived_tracks, 1);
        assert!(!lost_source.release.completion.is_ready);
        let unfinished = lost_source
            .tracks
            .iter()
            .find(|track| track.project_id == "unfinished")
            .unwrap();
        assert_eq!(
            unfinished.blocking_reasons,
            ["Source missing or unavailable"]
        );

        database
            .connection
            .execute(
                "UPDATE file_location
                 SET presence = 'present', scan_root_id = NULL,
                     detached_scan_root_id = ?1
                 WHERE project_file_id = 'unfinished'",
                [&root.id],
            )
            .unwrap();
        let detached = database.list_release_tracks(&release.id).unwrap();
        assert!(!detached.release.completion.is_ready);
        assert_eq!(detached.release.completion.ready_tracks, 0);

        database
            .connection
            .execute(
                "UPDATE file_location
                 SET scan_root_id = ?1, detached_scan_root_id = NULL
                 WHERE project_file_id = 'unfinished'",
                [&root.id],
            )
            .unwrap();
        let recovered = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(recovered.release.completion.active_tracks, 1);
        assert_eq!(recovered.release.completion.ready_tracks, 1);
        assert_eq!(recovered.release.completion.archived_tracks, 1);
        assert!(recovered.release.completion.is_ready);

        database
            .connection
            .execute(
                "UPDATE project_board_state SET archived_at_ms = NULL
                 WHERE project_file_id = 'ready'",
                [],
            )
            .unwrap();
        let restored = database.list_release_tracks(&release.id).unwrap();
        assert_eq!(restored.release.completion.active_tracks, 2);
        assert_eq!(restored.release.completion.ready_tracks, 2);
        assert_eq!(restored.release.completion.archived_tracks, 0);
        assert!(restored.release.completion.is_ready);
        assert_eq!(read_stored_memberships(&database), membership_rows);
    }

    #[test]
    fn reorder_validates_exact_memberships_preserves_track_ids_and_isolates_other_releases() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        for (index, id) in ["project-a", "project-b", "project-c", "project-d"]
            .iter()
            .enumerate()
        {
            insert_project_file(&database, id, 10 + index as i64);
        }
        let first = database
            .create_release("First", ReleaseKind::Album, 100)
            .unwrap();
        let second = database
            .create_release("Second", ReleaseKind::Ep, 101)
            .unwrap();
        for id in ["project-a", "project-b", "project-c"] {
            database.add_project_to_release(&first.id, id, 102).unwrap();
        }
        for id in ["project-a", "project-d"] {
            database
                .add_project_to_release(&second.id, id, 103)
                .unwrap();
        }
        let before = database.list_release_tracks(&first.id).unwrap();
        let other_before = database.list_release_tracks(&second.id).unwrap();
        let created_before: BTreeMap<String, i64> = {
            let mut statement = database
                .connection
                .prepare("SELECT id, created_at_ms FROM release_track WHERE release_id = ?1")
                .unwrap();
            statement
                .query_map([&first.id], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };

        for invalid in [
            vec!["project-c".to_owned(), "project-a".to_owned()],
            vec![
                "project-c".to_owned(),
                "project-a".to_owned(),
                "project-b".to_owned(),
                "project-d".to_owned(),
            ],
            vec![
                "project-c".to_owned(),
                "project-a".to_owned(),
                "project-z".to_owned(),
            ],
            vec![
                "project-c".to_owned(),
                "project-c".to_owned(),
                "project-a".to_owned(),
            ],
        ] {
            assert_eq!(
                database.reorder_release_tracks(&first.id, &invalid, 150),
                Err(StorageError::Conflict)
            );
            assert_eq!(database.list_release_tracks(&first.id).unwrap(), before);
            assert_eq!(
                database.list_release_tracks(&second.id).unwrap(),
                other_before
            );
        }

        let valid = vec![
            "project-c".to_owned(),
            "project-a".to_owned(),
            "project-b".to_owned(),
        ];
        let reordered = database
            .reorder_release_tracks(&first.id, &valid, 200)
            .unwrap();
        assert_eq!(
            reordered
                .tracks
                .iter()
                .map(|track| (
                    track.project_id.as_str(),
                    track.rank_key,
                    track.track_number
                ))
                .collect::<Vec<_>>(),
            [
                ("project-c", 0, 1),
                ("project-a", 1, 2),
                ("project-b", 2, 3)
            ]
        );
        for original in &before.tracks {
            let moved = reordered
                .tracks
                .iter()
                .find(|track| track.project_id == original.project_id)
                .unwrap();
            assert_eq!(moved.id, original.id);
        }
        let stored_after: Vec<(String, String, i64, i64, i64)> = {
            let mut statement = database
                .connection
                .prepare(
                    "SELECT id, project_id, rank_key, created_at_ms, updated_at_ms
                     FROM release_track WHERE release_id = ?1 ORDER BY rank_key",
                )
                .unwrap();
            statement
                .query_map([&first.id], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                })
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        assert_eq!(
            stored_after
                .iter()
                .map(|(_, project_id, rank, _, _)| (project_id.as_str(), *rank))
                .collect::<Vec<_>>(),
            [("project-c", 0), ("project-a", 1), ("project-b", 2)]
        );
        for (id, _, _, created_at_ms, updated_at_ms) in &stored_after {
            assert_eq!(created_before.get(id), Some(created_at_ms));
            assert_eq!(*updated_at_ms, 200);
        }
        assert_eq!(
            database.list_release_tracks(&second.id).unwrap(),
            other_before
        );

        database
            .remove_project_from_release(&first.id, "project-a", 201)
            .unwrap();
        let after_remove = database.list_release_tracks(&first.id).unwrap();
        assert_eq!(
            after_remove
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.track_number))
                .collect::<Vec<_>>(),
            [("project-c", 1), ("project-b", 2)]
        );
        assert_eq!(
            database.list_release_tracks(&second.id).unwrap(),
            other_before
        );
        assert_eq!(
            database.remove_project_from_release(&first.id, "project-a", 202),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.remove_project_from_release(&first.id, "project-d", 203),
            Err(StorageError::NotFound)
        );
        let readded = database
            .add_project_to_release(&first.id, "project-a", 204)
            .unwrap();
        assert_eq!(readded.rank_key, 3);
        assert_eq!(readded.track_number, 3);
        assert_eq!(
            database.list_release_tracks(&second.id).unwrap(),
            other_before
        );
    }

    #[test]
    fn album_metadata_survives_reopen_and_invalid_edits_are_atomic() {
        let directory = TestDirectory::new();
        let id = {
            let mut database = Database::open(directory.path()).unwrap();
            let album = database
                .create_release_with_notes("First", ReleaseKind::Album, "A\nB", 1)
                .unwrap();
            database
                .edit_release(
                    &album.id,
                    "New title",
                    Some(ReleaseKind::Ep),
                    Some("𝄞\nA"),
                    2,
                )
                .unwrap();
            assert!(
                database
                    .edit_release(&album.id, "Lost", None, Some(&"𝄞".repeat(10_001)), 3)
                    .is_err()
            );
            album.id
        };
        let database = Database::open(directory.path()).unwrap();
        let album = database.read_release(&id).unwrap();
        assert_eq!(album.title, "New title");
        assert_eq!(album.notes, "𝄞\nA");
        assert_eq!(album.kind, ReleaseKind::Ep);
    }

    #[test]
    fn release_notes_bounds_hold_across_restart_restore_and_leave_project_notes_intact() {
        let directory = TestDirectory::new();
        // Exactly 20,000 UTF-16 units in 10,000 astral characters: the Rust
        // bound counts UTF-16 units, so this is at (not over) the limit even
        // though SQLite `length()` would only count 10,000 characters.
        let exact_limit = "𝄞".repeat(10_000);
        assert_eq!(exact_limit.encode_utf16().count(), 20_000);
        let over_utf16 = "𝄞".repeat(10_001);
        let over_ascii = "x".repeat(20_001);
        let multiline = "  first line  \nsecond\tline\n\ntrailing\n";
        let (release_id, project_note_before) = {
            let mut database = Database::open(directory.path()).unwrap();
            insert_project_file(&database, "noted-project", 10);
            database
                .set_project_note(
                    "noted-project",
                    "Project heading",
                    "Project body\nkept",
                    0,
                    50,
                )
                .unwrap();
            let project_note_before = database.get_project_note("noted-project").unwrap();

            // Empty by default; multiline text is stored verbatim, untrimmed.
            let album = database
                .create_release("Notes album", ReleaseKind::Album, 100)
                .unwrap();
            assert_eq!(album.notes, "");
            let album = database
                .edit_release(&album.id, "Notes album", None, Some(multiline), 101)
                .unwrap();
            assert_eq!(album.notes, multiline);

            // Over-limit and NUL-containing writes fail atomically: title,
            // kind, and the stored notes all stay as they were.
            for rejected in [&over_utf16, &over_ascii, &"a\0b".to_owned()] {
                assert_eq!(
                    database.edit_release(
                        &album.id,
                        "Lost title",
                        Some(ReleaseKind::Ep),
                        Some(rejected),
                        102,
                    ),
                    Err(StorageError::Conflict)
                );
                let kept = database.read_release(&album.id).unwrap();
                assert_eq!(kept.title, "Notes album");
                assert_eq!(kept.kind, ReleaseKind::Album);
                assert_eq!(kept.notes, multiline);
            }

            // The SQLite layer enforces its own character bound underneath
            // the Rust UTF-16 validation: a raw 20,001-character insert is
            // rejected, while exactly 20,000 characters is accepted.
            assert!(
                database
                    .connection
                    .execute(
                        "INSERT INTO \"release\"
                            (id, title, kind, notes, archived_at_ms, requires_audio,
                             created_at_ms, updated_at_ms)
                         VALUES ('raw-over', 'Raw', 'album', ?1, NULL, 0, 1, 1)",
                        [&over_ascii],
                    )
                    .is_err()
            );
            database
                .connection
                .execute(
                    "INSERT INTO \"release\"
                        (id, title, kind, notes, archived_at_ms, requires_audio,
                         created_at_ms, updated_at_ms)
                     VALUES ('raw-exact', 'Raw', 'album', ?1, NULL, 0, 1, 1)",
                    ["x".repeat(20_000)],
                )
                .unwrap();
            assert_eq!(
                database.read_release("raw-exact").unwrap().notes.len(),
                20_000
            );
            database
                .connection
                .execute("DELETE FROM \"release\" WHERE id = 'raw-exact'", [])
                .unwrap();

            // Exact-limit and empty edits succeed; the project note is never
            // touched by release-note writes.
            let album = database
                .edit_release(&album.id, "Notes album", None, Some(&exact_limit), 103)
                .unwrap();
            assert_eq!(album.notes, exact_limit);
            let album = database
                .edit_release(&album.id, "Notes album", None, Some(""), 104)
                .unwrap();
            assert_eq!(album.notes, "");
            assert_eq!(
                database.get_project_note("noted-project").unwrap(),
                project_note_before
            );
            database
                .edit_release(&album.id, "Notes album", None, Some(multiline), 105)
                .unwrap();
            (album.id, project_note_before)
        };

        // Restart: notes and the project note read back exactly as saved.
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.read_release(&release_id).unwrap().notes, multiline);
        assert_eq!(
            database.get_project_note("noted-project").unwrap(),
            project_note_before
        );

        // Backup/restore into a fresh location carries the same bytes.
        let backup = database.create_backup().unwrap();
        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(
            recovered.read_release(&release_id).unwrap().notes,
            multiline
        );
        assert_eq!(
            recovered.get_project_note("noted-project").unwrap(),
            project_note_before
        );
    }

    #[test]
    fn release_notes_bound_upgrade_preserves_releases_tracks_and_removal_stash() {
        let directory = TestDirectory::new();
        let (album_id, removed_id) = {
            // Build the database at schema 36, before the notes-bound
            // migration, with rows in every release table the rebuild of
            // "release" must not disturb.
            let mut database =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..36]).unwrap();
            assert_eq!(database.schema_version().unwrap(), 36);
            insert_project_file(&database, "upgrade-project", 10);

            let album = database
                .create_release_with_notes(
                    "Upgrade album",
                    ReleaseKind::Album,
                    "kept notes\nline 2",
                    100,
                )
                .unwrap();
            database
                .set_release_requires_audio(&album.id, true, 101)
                .unwrap();
            database
                .add_project_to_release(&album.id, "upgrade-project", 102)
                .unwrap();

            let removed = database
                .create_release_with_notes(
                    "Removed album",
                    ReleaseKind::Ep,
                    &"x".repeat(20_000),
                    110,
                )
                .unwrap();
            database
                .add_project_to_release(&removed.id, "upgrade-project", 111)
                .unwrap();
            database
                .remove_project_from_release(&removed.id, "upgrade-project", 112)
                .unwrap();
            database
                .set_release_archived(&removed.id, true, 113)
                .unwrap();
            (album.id, removed.id)
        };

        // Opening with the full migration set applies 037 and 038 over the data.
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), 38);

        let album = database.read_release(&album_id).unwrap();
        assert_eq!(album.title, "Upgrade album");
        assert_eq!(album.kind, ReleaseKind::Album);
        assert_eq!(album.notes, "kept notes\nline 2");
        assert!(album.requires_audio);
        assert_eq!(album.archived_at_ms, None);
        let tracks = database.list_release_tracks(&album_id).unwrap();
        assert_eq!(tracks.tracks.len(), 1);
        assert_eq!(tracks.tracks[0].project_id, "upgrade-project");

        let removed = database.read_release(&removed_id).unwrap();
        assert_eq!(removed.notes.len(), 20_000);
        assert_eq!(removed.archived_at_ms, Some(113));
        assert!(
            database
                .list_release_tracks(&removed_id)
                .unwrap()
                .tracks
                .is_empty()
        );

        // The removal stash survived the rebuild: undo still restores the
        // exact membership on the archived release.
        let restored = database
            .undo_remove_project_from_release(&removed_id, "upgrade-project", 200)
            .unwrap();
        assert_eq!(restored.project_id, "upgrade-project");
        assert_eq!(restored.track_number, 1);
    }

    #[test]
    fn release_order_archive_state_and_derived_completion_survive_reopen() {
        let directory = TestDirectory::new();
        let (active_id, archived_id, track_ids_before) = {
            let mut database = Database::open(directory.path()).unwrap();
            let root = database
                .add_scan_root("Projects", "C:\\Synthetic\\Projects")
                .unwrap();
            for (index, id) in ["first", "second", "third"].iter().enumerate() {
                insert_project_file(&database, id, 10 + index as i64);
                insert_location(&database, &root.id, id, "present");
            }
            set_board_state(&database, "first", "ws_finished", false);
            set_board_state(&database, "second", "ws_finished", false);
            set_board_state(&database, "third", "ws_finished", true);
            let active = database
                .create_release("Active", ReleaseKind::Album, 100)
                .unwrap();
            for id in ["first", "second", "third"] {
                database
                    .add_project_to_release(&active.id, id, 110)
                    .unwrap();
            }
            let order = vec!["third".to_owned(), "second".to_owned(), "first".to_owned()];
            database
                .reorder_release_tracks(&active.id, &order, 111)
                .unwrap();
            let archived = database
                .create_release("Archived", ReleaseKind::Ep, 120)
                .unwrap();
            database
                .add_project_to_release(&archived.id, "first", 121)
                .unwrap();
            database
                .set_release_archived(&archived.id, true, 122)
                .unwrap();
            let track_ids = database
                .list_release_tracks(&active.id)
                .unwrap()
                .tracks
                .into_iter()
                .map(|track| (track.project_id, track.id))
                .collect::<Vec<_>>();
            (active.id, archived.id, track_ids)
        };

        let mut database = Database::open(directory.path()).unwrap();
        let releases = database.list_releases(MAX_RELEASE_PAGE_SIZE, None).unwrap();
        assert_eq!(
            releases
                .releases
                .iter()
                .map(|release| release.id.as_str())
                .collect::<Vec<_>>(),
            [active_id.as_str(), archived_id.as_str()]
        );
        assert_eq!(
            releases
                .releases
                .iter()
                .find(|release| release.id == archived_id)
                .unwrap()
                .archived_at_ms,
            Some(122)
        );
        let active_tracks = database.list_release_tracks(&active_id).unwrap();
        assert_eq!(
            active_tracks
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.track_number, track.ready))
                .collect::<Vec<_>>(),
            [("third", 1, false), ("second", 2, true), ("first", 3, true)]
        );
        assert_eq!(
            active_tracks
                .tracks
                .iter()
                .map(|track| (track.project_id.clone(), track.id.clone()))
                .collect::<Vec<_>>(),
            track_ids_before
        );
        assert_eq!(
            active_tracks.release.completion,
            ReleaseCompletionSummary {
                total_tracks: 3,
                active_tracks: 2,
                ready_tracks: 2,
                not_ready_tracks: 0,
                archived_tracks: 1,
                is_ready: true,
            }
        );
        let archived_tracks = database.list_release_tracks(&archived_id).unwrap();
        assert_eq!(archived_tracks.release.archived_at_ms, Some(122));
        assert_eq!(archived_tracks.tracks.len(), 1);

        let active_filter = database
            .read_board_filtered(&BoardFilters {
                albums: vec![active_id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert_eq!(
            active_filter
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["first".to_owned(), "second".to_owned()])
        );
        let archived_filter = database
            .read_board_filtered(&BoardFilters {
                albums: vec![archived_id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert!(archived_filter.entries.is_empty());

        database
            .set_release_archived(&archived_id, false, 200)
            .unwrap();
        let restored_filter = database
            .read_board_filtered(&BoardFilters {
                albums: vec![archived_id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert_eq!(
            restored_filter
                .entries
                .iter()
                .map(|entry| entry.project_file_id.clone())
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(["first".to_owned()])
        );
        assert_eq!(
            database
                .list_releases(MAX_RELEASE_PAGE_SIZE, None)
                .unwrap()
                .releases
                .iter()
                .find(|release| release.id == archived_id)
                .unwrap()
                .archived_at_ms,
            None
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn insert_export_association(
        database: &Database,
        root_id: &str,
        association_id: &str,
        audio_id: &str,
        project_file_id: &str,
        filename: &str,
        format: &str,
        state: &str,
        presence: &str,
        modified_at_ns: i64,
    ) {
        database
            .connection
            .execute(
                "INSERT INTO exported_audio
                     (id, display_filename, format, byte_size, modified_at_ns,
                      created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, 100, ?4, 1, 1)",
                params![audio_id, filename, format, modified_at_ns],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO export_location
                     (id, exported_audio_id, scan_root_id, detached_scan_root_id,
                      locator, locator_key, byte_size, modified_at_ns,
                      identity_volume_serial, identity_file_id, hardlink_count,
                      ambiguous_hardlink, presence, last_seen_at_ms,
                      created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, NULL, ?4, ?5, 100, ?6, '7', '42', 1, 0, ?7,
                         1, 1, 1)",
                params![
                    format!("location-{audio_id}"),
                    audio_id,
                    root_id,
                    filename,
                    format!("v1:i:{filename}"),
                    modified_at_ns,
                    presence,
                ],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO export_association
                     (id, project_file_id, exported_audio_id, state, score,
                      algorithm_version, evidence_json, manual_override_at_ms,
                      created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, 50, 'test', '{}', ?5, 1, 2)",
                params![
                    association_id,
                    project_file_id,
                    audio_id,
                    state,
                    (state != "suggested").then_some(2_i64),
                ],
            )
            .unwrap();
    }

    #[test]
    fn archive_scopes_filter_release_and_project_lists_independently_of_project_archive() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        insert_project_file(&database, "song", 10);
        insert_location(&database, &root.id, "song", "present");
        set_board_state(&database, "song", "ws_finished", false);

        let first_active = database
            .create_release("First active", ReleaseKind::Album, 100)
            .unwrap();
        let archived_mid = database
            .create_release("Archived mid", ReleaseKind::Ep, 101)
            .unwrap();
        let second_active = database
            .create_release("Second active", ReleaseKind::Album, 102)
            .unwrap();
        let third_active = database
            .create_release("Third active", ReleaseKind::Album, 103)
            .unwrap();
        for release in [&first_active, &archived_mid, &second_active, &third_active] {
            database
                .add_project_to_release(&release.id, "song", 110)
                .unwrap();
        }
        database
            .set_release_archived(&archived_mid.id, true, 111)
            .unwrap();

        let active_page = database
            .list_releases_in_scope(ReleaseListScope::Active, 2, None)
            .unwrap();
        assert_eq!(
            active_page
                .releases
                .iter()
                .map(|release| release.id.as_str())
                .collect::<Vec<_>>(),
            [first_active.id.as_str(), second_active.id.as_str()]
        );
        assert!(active_page.has_more);
        let active_rest = database
            .list_releases_in_scope(
                ReleaseListScope::Active,
                2,
                active_page.next_cursor.as_deref(),
            )
            .unwrap();
        assert_eq!(
            active_rest
                .releases
                .iter()
                .map(|release| release.id.as_str())
                .collect::<Vec<_>>(),
            [third_active.id.as_str()]
        );
        assert!(!active_rest.has_more);

        let archived_page = database
            .list_releases_in_scope(ReleaseListScope::Archived, MAX_RELEASE_PAGE_SIZE, None)
            .unwrap();
        assert_eq!(
            archived_page
                .releases
                .iter()
                .map(|release| release.id.as_str())
                .collect::<Vec<_>>(),
            [archived_mid.id.as_str()]
        );
        assert_eq!(
            database
                .list_releases_in_scope(ReleaseListScope::All, MAX_RELEASE_PAGE_SIZE, None)
                .unwrap()
                .releases
                .len(),
            4
        );

        let project_active = database
            .list_project_releases_in_scope(
                ReleaseListScope::Active,
                "song",
                MAX_RELEASE_PAGE_SIZE,
                None,
            )
            .unwrap();
        assert_eq!(project_active.total_count, 3);
        assert_eq!(project_active.releases.len(), 3);
        let project_archived = database
            .list_project_releases_in_scope(
                ReleaseListScope::Archived,
                "song",
                MAX_RELEASE_PAGE_SIZE,
                None,
            )
            .unwrap();
        assert_eq!(project_archived.total_count, 1);
        assert_eq!(project_archived.releases[0].release.id, archived_mid.id);
        assert_eq!(
            database
                .list_project_releases("song", MAX_RELEASE_PAGE_SIZE, None)
                .unwrap()
                .total_count,
            4
        );

        // Archiving the project alone does not archive any release: the
        // track turns Archived and board active scope empties, while the
        // release stays in the active release index.
        database
            .connection
            .execute(
                "UPDATE project_board_state SET archived_at_ms = 55
                 WHERE project_file_id = 'song'",
                [],
            )
            .unwrap();
        let first_tracks = database.list_release_tracks(&first_active.id).unwrap();
        assert_eq!(first_tracks.release.archived_at_ms, None);
        assert_eq!(first_tracks.tracks[0].blocking_reasons, ["Archived"]);
        assert_eq!(
            database
                .list_releases_in_scope(ReleaseListScope::Active, MAX_RELEASE_PAGE_SIZE, None,)
                .unwrap()
                .releases
                .len(),
            3
        );
        let board_active = database
            .read_board_filtered(&BoardFilters {
                albums: vec![first_active.id.clone()],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert!(board_active.entries.is_empty());

        // Archiving the release alone does not archive the project: restoring
        // the project makes its track ready again in the archived release.
        database
            .connection
            .execute(
                "UPDATE project_board_state SET archived_at_ms = NULL
                 WHERE project_file_id = 'song'",
                [],
            )
            .unwrap();
        let archived_tracks = database.list_release_tracks(&archived_mid.id).unwrap();
        assert!(archived_tracks.tracks[0].ready);
        assert!(!archived_tracks.tracks[0].archived);
    }

    #[test]
    fn undo_remove_restores_rank_track_id_and_album_version_choice() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        for (index, id) in ["project-a", "project-b", "project-c"].iter().enumerate() {
            insert_project_file(&database, id, 10 + index as i64);
        }
        let release = database
            .create_release("Undo", ReleaseKind::Album, 100)
            .unwrap();
        for id in ["project-a", "project-b", "project-c"] {
            database
                .add_project_to_release(&release.id, id, 101)
                .unwrap();
        }
        let before = database.list_release_tracks(&release.id).unwrap();
        let track_b = before
            .tracks
            .iter()
            .find(|track| track.project_id == "project-b")
            .unwrap()
            .clone();

        // Give project-b a second album version and select it, so undo must
        // restore version rows, not just the membership row.
        insert_project_file(&database, "project-b-v2", 20);
        database
            .connection
            .execute(
                "UPDATE project_file SET project_id = 'project-b'
                 WHERE id = 'project-b-v2'",
                [],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO release_track_version
                     (release_track_id, project_file_id, is_selected, created_at_ms)
                 VALUES (?1, 'project-b-v2', 0, 102)",
                [&track_b.id],
            )
            .unwrap();
        database
            .set_release_track_version(&release.id, "project-b", Some("project-b-v2"), 103)
            .unwrap();

        database
            .remove_project_from_release(&release.id, "project-b", 104)
            .unwrap();
        assert_eq!(
            database.undo_remove_project_from_release(&release.id, "project-a", 105),
            Err(StorageError::NotFound)
        );
        let restored = database
            .undo_remove_project_from_release(&release.id, "project-b", 106)
            .unwrap();
        assert_eq!(restored.id, track_b.id);
        assert_eq!(restored.rank_key, 1);
        assert_eq!(restored.track_number, 2);
        assert_eq!(
            restored.selected_project_file_id.as_deref(),
            Some("project-b-v2")
        );
        assert_eq!(restored.version_count, 2);
        assert_eq!(
            database
                .list_release_tracks(&release.id)
                .unwrap()
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.rank_key))
                .collect::<Vec<_>>(),
            [("project-a", 0), ("project-b", 1), ("project-c", 2)]
        );
        // The stash is consumed by a successful undo.
        assert_eq!(
            database.undo_remove_project_from_release(&release.id, "project-b", 107),
            Err(StorageError::NotFound)
        );

        // Undo conflicts while a re-added live membership exists, and the
        // conflict changes nothing.
        database
            .remove_project_from_release(&release.id, "project-b", 108)
            .unwrap();
        let readded = database
            .add_project_to_release(&release.id, "project-b", 109)
            .unwrap();
        assert_eq!(readded.track_number, 3);
        assert_eq!(
            database.undo_remove_project_from_release(&release.id, "project-b", 110),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database
                .list_release_tracks(&release.id)
                .unwrap()
                .tracks
                .iter()
                .map(|track| track.project_id.as_str())
                .collect::<Vec<_>>(),
            ["project-a", "project-c", "project-b"]
        );

        // Undo also conflicts when an intervening reorder took the rank.
        insert_project_file(&database, "project-d", 30);
        let second = database
            .create_release("Undo collision", ReleaseKind::Album, 120)
            .unwrap();
        for id in ["project-a", "project-b", "project-c", "project-d"] {
            database
                .add_project_to_release(&second.id, id, 121)
                .unwrap();
        }
        database
            .remove_project_from_release(&second.id, "project-b", 122)
            .unwrap();
        let order = vec![
            "project-c".to_owned(),
            "project-a".to_owned(),
            "project-d".to_owned(),
        ];
        database
            .reorder_release_tracks(&second.id, &order, 123)
            .unwrap();
        assert_eq!(
            database.undo_remove_project_from_release(&second.id, "project-b", 124),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database
                .list_release_tracks(&second.id)
                .unwrap()
                .tracks
                .iter()
                .map(|track| track.project_id.as_str())
                .collect::<Vec<_>>(),
            ["project-c", "project-a", "project-d"]
        );
    }

    #[test]
    fn remove_then_undo_survives_close_and_reopen() {
        let directory = TestDirectory::new();
        let release_id;
        let track_b_id;
        {
            let mut database = Database::open(directory.path()).unwrap();
            for (index, id) in ["project-a", "project-b", "project-c"].iter().enumerate() {
                insert_project_file(&database, id, 10 + index as i64);
            }
            let release = database
                .create_release("Undo reopen", ReleaseKind::Album, 100)
                .unwrap();
            release_id = release.id.clone();
            for id in ["project-a", "project-b", "project-c"] {
                database
                    .add_project_to_release(&release.id, id, 101)
                    .unwrap();
            }
            track_b_id = database
                .list_release_tracks(&release.id)
                .unwrap()
                .tracks
                .iter()
                .find(|track| track.project_id == "project-b")
                .unwrap()
                .id
                .clone();
            database
                .remove_project_from_release(&release.id, "project-b", 104)
                .unwrap();
            assert_eq!(
                database
                    .list_release_tracks(&release.id)
                    .unwrap()
                    .tracks
                    .iter()
                    .map(|track| track.project_id.as_str())
                    .collect::<Vec<_>>(),
                ["project-a", "project-c"]
            );
        }

        // The removal stash persists across close/reopen: the membership is
        // still absent, and undo restores the exact prior track and rank.
        let mut reopened = Database::open(directory.path()).unwrap();
        assert_eq!(
            reopened
                .list_release_tracks(&release_id)
                .unwrap()
                .tracks
                .iter()
                .map(|track| track.project_id.as_str())
                .collect::<Vec<_>>(),
            ["project-a", "project-c"]
        );
        let restored = reopened
            .undo_remove_project_from_release(&release_id, "project-b", 105)
            .unwrap();
        assert_eq!(restored.id, track_b_id);
        assert_eq!(restored.rank_key, 1);
        assert_eq!(restored.track_number, 2);
        assert_eq!(
            reopened
                .list_release_tracks(&release_id)
                .unwrap()
                .tracks
                .iter()
                .map(|track| (track.project_id.as_str(), track.rank_key))
                .collect::<Vec<_>>(),
            [("project-a", 0), ("project-b", 1), ("project-c", 2)]
        );
        assert_eq!(
            reopened.undo_remove_project_from_release(&release_id, "project-b", 106),
            Err(StorageError::NotFound)
        );
        drop(reopened);

        let again = Database::open(directory.path()).unwrap();
        assert_eq!(
            again
                .list_release_tracks(&release_id)
                .unwrap()
                .tracks
                .iter()
                .map(|track| track.project_id.as_str())
                .collect::<Vec<_>>(),
            ["project-a", "project-b", "project-c"]
        );
    }

    #[test]
    fn audio_requirement_is_per_release_and_a_present_suggestion_satisfies_it() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        for id in ["song", "silent", "rejected-only", "late-audio"] {
            insert_project_file(&database, id, 10);
            insert_location(&database, &root.id, id, "present");
            set_board_state(&database, id, "ws_finished", false);
        }
        // song: confirmed WAV currently missing, suggested MP3 present (Q2).
        insert_export_association(
            &database,
            &root.id,
            "song-confirmed",
            "song-wav",
            "song",
            "song.wav",
            "wav",
            "confirmed",
            "missing",
            300,
        );
        insert_export_association(
            &database,
            &root.id,
            "song-suggested",
            "song-mp3",
            "song",
            "song.mp3",
            "mp3",
            "suggested",
            "present",
            200,
        );
        insert_export_association(
            &database,
            &root.id,
            "rejected-association",
            "rejected-mp3",
            "rejected-only",
            "rejected.mp3",
            "mp3",
            "rejected",
            "present",
            100,
        );
        insert_export_association(
            &database,
            &root.id,
            "late-association",
            "late-wav",
            "late-audio",
            "late.wav",
            "wav",
            "confirmed",
            "missing",
            400,
        );

        let delivery = database
            .create_release("Delivery", ReleaseKind::Album, 100)
            .unwrap();
        assert!(!delivery.requires_audio);
        let sketch = database
            .create_release("Sketch", ReleaseKind::Collection, 101)
            .unwrap();
        database
            .set_release_requires_audio(&delivery.id, true, 102)
            .unwrap();
        for id in ["song", "silent", "rejected-only", "late-audio"] {
            database
                .add_project_to_release(&delivery.id, id, 103)
                .unwrap();
            database
                .add_project_to_release(&sketch.id, id, 104)
                .unwrap();
        }

        let delivery_tracks = database.list_release_tracks(&delivery.id).unwrap();
        assert!(delivery_tracks.release.requires_audio);
        let by_project = |project_id: &str| {
            delivery_tracks
                .tracks
                .iter()
                .find(|track| track.project_id == project_id)
                .unwrap()
                .clone()
        };
        let song = by_project("song");
        assert!(song.audio_required);
        assert!(song.has_suggested_audio);
        assert!(!song.has_confirmed_audio);
        assert!(song.has_audio);
        assert!(song.ready);
        assert!(song.blocking_reasons.is_empty());

        let silent = by_project("silent");
        assert!(!silent.has_audio);
        assert!(!silent.ready);
        assert_eq!(silent.blocking_reasons, ["Audio missing or unavailable"]);

        let rejected_only = by_project("rejected-only");
        assert!(!rejected_only.has_audio);
        assert!(!rejected_only.ready);
        assert_eq!(
            rejected_only.blocking_reasons,
            ["Audio missing or unavailable"]
        );

        let late = by_project("late-audio");
        assert!(!late.ready);
        assert_eq!(late.blocking_reasons, ["Audio missing or unavailable"]);
        assert_eq!(delivery_tracks.release.completion.ready_tracks, 1);
        assert_eq!(delivery_tracks.release.completion.not_ready_tracks, 3);
        assert!(!delivery_tracks.release.completion.is_ready);

        // Q1: the same songs in the sketch collection are unaffected, and a
        // ready track with no audio at all still passes there (D7 off).
        let sketch_tracks = database.list_release_tracks(&sketch.id).unwrap();
        assert!(!sketch_tracks.release.requires_audio);
        assert!(
            sketch_tracks
                .tracks
                .iter()
                .all(|track| !track.audio_required && track.ready)
        );

        // Dated candidates with review states for the mixed-audio track.
        let candidates = database
            .list_release_track_audio_candidates(&delivery.id, "song")
            .unwrap();
        assert_eq!(candidates.candidates.len(), 2);
        let confirmed = &candidates.candidates[0];
        assert_eq!(confirmed.association_id, "song-confirmed");
        assert_eq!(confirmed.state, "confirmed");
        assert_eq!(confirmed.format, crate::ExportFormat::Wav);
        assert_eq!(confirmed.presence, crate::ExportPresence::Missing);
        assert!(!confirmed.present);
        assert_eq!(confirmed.exported_modified_at_ns, 300);
        let suggested = &candidates.candidates[1];
        assert_eq!(suggested.association_id, "song-suggested");
        assert_eq!(suggested.state, "suggested");
        assert_eq!(suggested.format, crate::ExportFormat::Mp3);
        assert_eq!(suggested.presence, crate::ExportPresence::Present);
        assert!(suggested.present);
        assert_eq!(suggested.exported_modified_at_ns, 200);
        assert_eq!(
            database
                .list_release_track_audio_candidates(&delivery.id, "silent")
                .unwrap()
                .candidates
                .len(),
            0
        );
        assert_eq!(
            database.list_release_track_audio_candidates(&delivery.id, "missing"),
            Err(StorageError::NotFound)
        );

        // Audio refresh without membership rewrite: the confirmed WAV
        // reappears and the track becomes ready on the next read.
        let memberships_before: Vec<(String, i64)> = delivery_tracks
            .tracks
            .iter()
            .map(|track| (track.id.clone(), track.rank_key))
            .collect();
        database
            .connection
            .execute(
                "UPDATE export_location SET presence = 'present'
                 WHERE exported_audio_id = 'late-wav'",
                [],
            )
            .unwrap();
        let refreshed = database.list_release_tracks(&delivery.id).unwrap();
        let late_after = refreshed
            .tracks
            .iter()
            .find(|track| track.project_id == "late-audio")
            .unwrap();
        assert!(late_after.has_confirmed_audio && late_after.has_audio && late_after.ready);
        assert_eq!(
            refreshed
                .tracks
                .iter()
                .map(|track| (track.id.clone(), track.rank_key))
                .collect::<Vec<_>>(),
            memberships_before
        );

        // Toggling the requirement off again frees the remaining tracks in
        // this release only.
        database
            .set_release_requires_audio(&delivery.id, false, 200)
            .unwrap();
        let relaxed = database.list_release_tracks(&delivery.id).unwrap();
        assert!(relaxed.tracks.iter().all(|track| track.ready));
        assert!(relaxed.release.completion.is_ready);
        assert!(
            database
                .list_release_tracks(&sketch.id)
                .unwrap()
                .tracks
                .iter()
                .all(|track| track.ready)
        );
    }
}
