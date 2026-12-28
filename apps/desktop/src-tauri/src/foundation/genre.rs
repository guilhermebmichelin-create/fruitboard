//! Native Genre commands. The renderer receives only bounded project IDs
//! and genre summaries; SQLite remains the only storage authority.

use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{
    Database, MAX_GENRE_DISPLAY_CHARS, MAX_MANUAL_GENRES_PER_PROJECT, ProjectGenre,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const MAX_GENRE_REQUEST_BYTES: usize = 80 * 1024;
const MAX_GENRE_ID_BYTES: usize = 128;
const MAX_SAFE_JSON_INTEGER: i64 = 9_007_199_254_740_991;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetProjectGenreRequest {
    schema_version: u64,
    project_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct SetManualGenresRequest {
    schema_version: u64,
    project_id: String,
    genres: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ManualGenresResponse {
    project_id: String,
    manual_genres: Vec<String>,
}

pub(crate) struct GenreService {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
}

impl GenreService {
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

    fn get(&self, project_id: &str) -> Result<ProjectGenre, AppError> {
        validate_id(project_id)?;
        self.database
            .lock()
            .map_err(|_| storage_failed())?
            .get_project_genre(project_id)
            .map_err(map_genre_error)
    }

    fn set_manual(
        &self,
        project_id: &str,
        genres: Vec<String>,
    ) -> Result<ManualGenresResponse, AppError> {
        validate_id(project_id)?;
        validate_genres(&genres)?;
        let now_ms = self.now_ms()?;
        let manual_genres = self
            .database
            .lock()
            .map_err(|_| storage_failed())?
            .set_manual_genres(project_id, &genres, now_ms)
            .map_err(map_genre_error)?;
        Ok(ManualGenresResponse {
            project_id: project_id.to_owned(),
            manual_genres,
        })
    }
}

fn bounded_json(value: Option<serde_json::Value>) -> Result<serde_json::Value, AppError> {
    let Some(value) = value else {
        return Err(invalid_request());
    };
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid_request())?;
    if bytes.len() > MAX_GENRE_REQUEST_BYTES {
        return Err(invalid_request());
    }
    Ok(value)
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_GENRE_ID_BYTES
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

fn validate_genres(genres: &[String]) -> Result<(), AppError> {
    if genres.len() > MAX_MANUAL_GENRES_PER_PROJECT {
        return Err(invalid_request());
    }
    for genre in genres {
        let trimmed = genre.trim();
        if trimmed.is_empty()
            || trimmed.chars().count() > MAX_GENRE_DISPLAY_CHARS
            || genre.chars().any(char::is_control)
        {
            return Err(invalid_request());
        }
    }
    Ok(())
}

fn map_genre_error(error: fruitboard_storage::StorageError) -> AppError {
    match error {
        fruitboard_storage::StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownGenreProject)
        }
        fruitboard_storage::StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::GenreConflict)
        }
        fruitboard_storage::StorageError::Busy => {
            AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy)
        }
        fruitboard_storage::StorageError::InvalidCursor => invalid_request(),
        other => map_storage_error(other),
    }
}

pub(crate) fn handle_get_project_genre(
    commands: &CommandRuntime,
    genres: &GenreService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ProjectGenre> {
    commands.execute("get_project_genre", move || {
        let request: GetProjectGenreRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        genres.get(&request.project_id)
    })
}

pub(crate) fn handle_set_manual_genres(
    commands: &CommandRuntime,
    genres: &GenreService,
    request: Option<serde_json::Value>,
) -> CommandEnvelope<ManualGenresResponse> {
    commands.execute("set_manual_genres", move || {
        let request: SetManualGenresRequest = decode_request(Some(bounded_json(request)?))?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        genres.set_manual(&request.project_id, request.genres)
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
                "fruitboard-genre-{}-{sequence}",
                std::process::id()
            ));
            std::fs::create_dir(&path).expect("genre test directory");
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

    fn service(directory: &TestDirectory) -> GenreService {
        GenreService::new(
            Arc::new(Mutex::new(
                Database::open(directory.path()).expect("genre test db"),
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

    fn seed_project(genres: &GenreService) -> String {
        let mut database = genres.database.lock().unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Synthetic\\Projects")
            .unwrap();
        database.begin_scan_session("genre-session", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("genre-session", 3, 100)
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
    fn native_genre_commands_round_trip_and_fail_closed() {
        let directory = TestDirectory::new();
        let genres = service(&directory);
        let project_id = seed_project(&genres);

        let missing = serde_json::to_value(handle_get_project_genre(
            &runtime(),
            &genres,
            Some(json!({"schemaVersion": 1, "projectId": "missing"})),
        ))
        .unwrap();
        assert_eq!(missing["error"]["code"], "not_found");

        let set = serde_json::to_value(handle_set_manual_genres(
            &runtime(),
            &genres,
            Some(json!({
                "schemaVersion": 1,
                "projectId": project_id.clone(),
                "genres": ["House", " disco "]
            })),
        ))
        .unwrap();
        assert_eq!(set["status"], "ok");
        assert_eq!(set["data"]["manualGenres"], json!(["House", "disco"]));

        let got = serde_json::to_value(handle_get_project_genre(
            &runtime(),
            &genres,
            Some(json!({"schemaVersion": 1, "projectId": project_id.clone()})),
        ))
        .unwrap();
        assert_eq!(got["status"], "ok");
        assert_eq!(got["data"]["fileGenreStatus"], "unknown");
        assert_eq!(got["data"]["effectiveSource"], "manual");
        assert_eq!(got["data"]["effectiveGenres"], json!(["House", "disco"]));

        for bad in [
            json!({"schemaVersion": 2, "projectId": project_id.clone()}),
            json!({"schemaVersion": 1, "projectId": "bad id!"}),
            json!({"schemaVersion": 1, "projectId": project_id.clone(), "extra": true}),
            json!({"schemaVersion": 1}),
        ] {
            let rejected =
                serde_json::to_value(handle_get_project_genre(&runtime(), &genres, Some(bad)))
                    .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }

        for bad_genres in [
            json!({"schemaVersion": 1, "projectId": project_id.clone(), "genres": ["bad\tgenre"]}),
            json!({"schemaVersion": 1, "projectId": project_id.clone(), "genres": ["  "]}),
            json!({"schemaVersion": 1, "projectId": project_id.clone()}),
            json!({
                "schemaVersion": 1,
                "projectId": project_id.clone(),
                "genres": (0..9).map(|index| format!("genre-{index}")).collect::<Vec<_>>()
            }),
        ] {
            let rejected = serde_json::to_value(handle_set_manual_genres(
                &runtime(),
                &genres,
                Some(bad_genres),
            ))
            .unwrap();
            assert_eq!(rejected["error"]["code"], "invalid_request");
        }

        // Rejected writes left the stored choices untouched.
        let got = serde_json::to_value(handle_get_project_genre(
            &runtime(),
            &genres,
            Some(json!({"schemaVersion": 1, "projectId": project_id})),
        ))
        .unwrap();
        assert_eq!(got["data"]["manualGenres"], json!(["House", "disco"]));
    }
}
