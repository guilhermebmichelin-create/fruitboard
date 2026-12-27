//! Device-local release records and ordered project membership (migration 033).
//!
//! New discoveries start with one logical project per `project_file`. The
//! release tables reference that stable project identity through
//! `project_file.project_id`, leaving later explicit grouping work free to
//! move a file without changing its release contract.

use crate::{Database, Result, StorageError};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_RELEASE_TRACKS: usize = 500;
pub const MAX_RELEASE_PAGE_SIZE: usize = 100;
const MAX_RELEASE_TITLE_CHARS: usize = 200;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_RELEASE_CURSOR_BYTES: usize = 32;
const MAX_RELEASE_CURSOR_OFFSET: usize = 1_000_000;
const MAX_SAFE_TRACK_RANK: i64 = 9_007_199_254_740_991;
type RawReleaseRow = (String, String, String, String, Option<i64>, i64, i64);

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
    pub archived: bool,
    pub ready: bool,
    pub blocking_reasons: Vec<String>,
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
    let fetch_limit =
        i64::try_from(MAX_RELEASE_TRACKS + 1).map_err(|_| StorageError::InvalidSchema)?;
    let mut statement = connection.prepare(
        "SELECT rt.id, rt.project_id, rt.rank_key,
            EXISTS (
                SELECT 1
                FROM project_file AS pf
                JOIN project_board_state AS bs ON bs.project_file_id = pf.id
                WHERE pf.project_id = rt.project_id AND bs.archived_at_ms IS NOT NULL
            ),
            EXISTS (
                SELECT 1
                FROM project_file AS pf
                JOIN project_board_state AS bs ON bs.project_file_id = pf.id
                JOIN workflow_stage AS ws ON ws.id = bs.workflow_stage_id
                WHERE pf.project_id = rt.project_id AND ws.built_in_key = 'finished'
            ),
            EXISTS (
                SELECT 1
                FROM project_file AS pf
                JOIN file_location AS fl ON fl.project_file_id = pf.id
                WHERE pf.project_id = rt.project_id
                    AND fl.scan_root_id IS NOT NULL AND fl.presence = 'present'
            )
         FROM release_track AS rt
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
        let ready = !archived && finalized && source_available;
        let mut blocking_reasons = Vec::with_capacity(2);
        if archived {
            blocking_reasons.push("Archived".to_owned());
        } else {
            if !finalized {
                blocking_reasons.push("Stage not terminal".to_owned());
            }
            if !source_available {
                blocking_reasons.push("Source missing or unavailable".to_owned());
            }
        }
        Ok(ReleaseTrack {
            id,
            project_id,
            rank_key,
            track_number: rank_key + 1,
            archived,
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
    fn read_release(&self, release_id: &str) -> Result<Release> {
        validate_id(release_id)?;
        let raw: Option<RawReleaseRow> = self
            .connection
            .query_row(
                "SELECT id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms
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
                    ))
                },
            )
            .optional()?;
        let Some((id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms)) = raw
        else {
            return Err(StorageError::NotFound);
        };
        let kind = ReleaseKind::parse(&kind).ok_or(StorageError::InvalidSchema)?;
        let tracks = collect_tracks(&self.connection, release_id)?;
        Ok(Release {
            id,
            title,
            kind,
            notes,
            archived_at_ms,
            created_at_ms,
            updated_at_ms,
            completion: summarize(&tracks)?,
        })
    }

    /// Creates a release with no tracks and a release-scoped empty notes field.
    /// Notes remain a distinct release field; their product write bound is not
    /// chosen in this slice.
    pub fn create_release(
        &mut self,
        title: &str,
        kind: ReleaseKind,
        now_ms: i64,
    ) -> Result<Release> {
        let title = validated_title(title)?;
        check_timestamp(now_ms)?;
        let id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            transaction.execute(
                "INSERT INTO \"release\"
                    (id, title, kind, notes, archived_at_ms, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, '', NULL, ?4, ?4)",
                rusqlite::params![id, title, kind.as_str(), now_ms],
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
        validate_id(release_id)?;
        let title = validated_title(title)?;
        check_timestamp(now_ms)?;
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            transaction.execute(
                "UPDATE \"release\" SET title = ?1, updated_at_ms = ?2
                 WHERE id = ?3 AND title IS NOT ?1",
                rusqlite::params![title, now_ms, release_id],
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

    /// Returns a bounded release page ordered by creation time and stable ID.
    pub fn list_releases(&self, page_size: usize, cursor: Option<&str>) -> Result<ReleasePage> {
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
            let mut statement = self.connection.prepare(
                "SELECT id FROM \"release\"
                 ORDER BY created_at_ms, id
                 LIMIT ?1 OFFSET ?2",
            )?;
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
        validate_id(release_id)?;
        validate_id(project_id)?;
        check_timestamp(now_ms)?;
        let track_id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            require_release(transaction, release_id)?;
            require_project(transaction, project_id)?;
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

    /// Returns a bounded page of the releases containing one project. Track
    /// numbers are counted within each release without materializing all of the
    /// project's memberships or any release's complete track list.
    pub fn list_project_releases(
        &self,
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
            "SELECT count(*) FROM release_track WHERE project_id = ?1",
            [project_id],
            |row| row.get(0),
        )?;
        let fetch_limit = i64::try_from(page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
        let offset_i64 = i64::try_from(offset).map_err(|_| StorageError::InvalidCursor)?;
        let memberships = {
            let mut statement = self.connection.prepare(
                "SELECT rt.release_id, rt.rank_key,
                        (SELECT count(*)
                         FROM release_track AS ordered
                         WHERE ordered.release_id = rt.release_id
                           AND (ordered.rank_key < rt.rank_key
                                OR (ordered.rank_key = rt.rank_key AND ordered.id <= rt.id)))
                 FROM release_track AS rt
                 JOIN \"release\" AS r ON r.id = rt.release_id
                 WHERE rt.project_id = ?1
                 ORDER BY r.created_at_ms, r.id
                 LIMIT ?2 OFFSET ?3",
            )?;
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
    use crate::board::BoardFilters;
    use crate::tests::TestDirectory;
    use rusqlite::params;
    use std::collections::BTreeSet;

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
                albums: vec![second.id],
                album_mode: "or".to_owned(),
                ..BoardFilters::default()
            })
            .unwrap();
        assert!(archived_filter.entries.is_empty());
    }
}
