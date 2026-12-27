//! Native release commands. The renderer receives only bounded IDs and
//! release/track summaries; SQLite remains the only storage authority.

use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{
    Database, MAX_RELEASE_TRACKS, ProjectRelease, Release, ReleaseKind, ReleaseTrack,
    ReleaseTrackList,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_RELEASE_REQUEST_BYTES: usize = 80 * 1024;
const MAX_RELEASE_ID_BYTES: usize = 128;
const MAX_RELEASE_TITLE_CHARS: usize = 200;
const MAX_SAFE_JSON_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct CreateReleaseRequest {
    schema_version: u64,
    title: String,
    kind: ReleaseKind,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RenameReleaseRequest {
    schema_version: u64,
    release_id: String,
    title: String,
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
struct SchemaVersionRequest {
    schema_version: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ReleaseListResponse {
    releases: Vec<Release>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AddProjectToReleaseRequest {
    schema_version: u64,
    release_id: String,
    project_id: String,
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
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectReleaseListResponse {
    releases: Vec<ProjectRelease>,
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

    fn create(&self, title: &str, kind: ReleaseKind) -> Result<Release, AppError> {
        validate_title(title)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .create_release(title, kind, now_ms)
            .map_err(map_release_error)
    }

    fn rename(&self, release_id: &str, title: &str) -> Result<Release, AppError> {
        validate_id(release_id)?;
        validate_title(title)?;
        let now_ms = self.now_ms()?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .rename_release(release_id, title, now_ms)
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

    fn list(&self) -> Result<ReleaseListResponse, AppError> {
        let releases = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .list_releases()
            .map_err(map_release_error)?;
        Ok(ReleaseListResponse { releases })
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

    fn project_releases(&self, project_id: &str) -> Result<ProjectReleaseListResponse, AppError> {
        validate_id(project_id)?;
        let releases = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .list_project_releases(project_id)
            .map_err(map_release_error)?;
        Ok(ProjectReleaseListResponse { releases })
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
        releases.create(&request.title, request.kind)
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
        releases.rename(&request.release_id, &request.title)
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

pub(crate) fn handle_list_releases(
    commands: &CommandRuntime,
    releases: &ReleaseService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ReleaseListResponse> {
    commands.execute("list_releases", move || {
        let request: SchemaVersionRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        releases.list()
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
        releases.add(&request.release_id, &request.project_id)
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
        releases.project_releases(&request.project_id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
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
        let listed_releases = serde_json::to_value(handle_list_releases(
            &runtime(),
            &releases,
            Some(json!({"schemaVersion": 1})),
        ))
        .unwrap();
        assert_eq!(
            listed_releases["data"]["releases"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            listed_releases["data"]["releases"][0]["archivedAtMs"],
            1_234
        );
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
}
