//! Board workflow commands (migration 012 minimal slice).
//!
//! The Board reuses the Library's committed read model (`file_location` +
//! `project_file` + current `metadata_snapshot`) and adds the manual
//! stage/progress cell. No second source is created: stage defaults to ideia,
//! presence mirrors the Library, and missing files are never hidden.

use super::{AppError, Clock, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, map_storage_error, storage_failed};
use fruitboard_storage::{
    BOARD_CARDS_PER_COLUMN_LIMIT, BoardColumnCount, BoardEntry, BoardScanFreshness, Database,
    WorkflowStage,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct GetBoardRequest {
    schema_version: u64,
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
    progress_percent: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BoardStageResponse {
    id: String,
    name: String,
    rank_key: i64,
    built_in_key: String,
    is_terminal: bool,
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
    bpm: Option<f64>,
    fl_time_ms: Option<String>,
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
    truncated: bool,
    freshness: BoardFreshnessResponse,
}

pub(crate) struct BoardService {
    database: Arc<Mutex<Database>>,
    clock: Arc<dyn Clock>,
}

impl BoardService {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        Self { database, clock }
    }

    fn get_board(&self) -> Result<BoardResponse, AppError> {
        let database = self.database.lock().map_err(|_| storage_failed())?;
        // The database mutex owns the read window, so a publication cannot
        // interleave with this snapshot. `generatedAt` is the snapshot instant,
        // not a claim that the filesystem still matches it.
        let generated_at_ms = i64::try_from(self.clock.now_millis()).unwrap_or(i64::MAX);
        let stages = database.list_workflow_stages().map_err(map_storage_error)?;
        let board = database.read_board().map_err(map_storage_error)?;
        let freshness = database.board_scan_freshness().map_err(map_storage_error)?;
        Ok(to_board_response(
            &stages,
            &board.entries,
            &board.columns,
            board.total_projects,
            board.truncated,
            &freshness,
            generated_at_ms,
        ))
    }

    fn set_stage(
        &self,
        project_file_id: String,
        stage_id: String,
    ) -> Result<BoardProjectResponse, AppError> {
        if project_file_id.is_empty()
            || project_file_id.contains('\0')
            || stage_id.is_empty()
            || stage_id.contains('\0')
        {
            return Err(invalid_request());
        }
        // Distinguish the two typed not_found cases before the atomic write.
        {
            let database = self.database.lock().map_err(|_| storage_failed())?;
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
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_project_stage(&project_file_id, &stage_id)
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                other => map_storage_error(other),
            })?;
        database
            .get_board_entry(&project_file_id)
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                other => map_storage_error(other),
            })
            .map(|entry| to_board_project(&entry))
    }

    fn set_progress(
        &self,
        project_file_id: String,
        progress_percent: i64,
    ) -> Result<BoardProjectResponse, AppError> {
        if project_file_id.is_empty()
            || project_file_id.contains('\0')
            || !(0..=100).contains(&progress_percent)
        {
            return Err(invalid_request());
        }
        let mut database = self.database.lock().map_err(|_| storage_failed())?;
        database
            .set_project_progress(&project_file_id, Some(progress_percent))
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                other => map_storage_error(other),
            })?;
        database
            .get_board_entry(&project_file_id)
            .map_err(|error| match error {
                fruitboard_storage::StorageError::NotFound => {
                    AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownBoardProject)
                }
                other => map_storage_error(other),
            })
            .map(|entry| to_board_project(&entry))
    }
}

fn to_board_response(
    stages: &[WorkflowStage],
    entries: &[BoardEntry],
    columns: &[BoardColumnCount],
    total_projects: i64,
    truncated: bool,
    freshness: &BoardScanFreshness,
    generated_at_ms: i64,
) -> BoardResponse {
    BoardResponse {
        stages: stages
            .iter()
            .map(|stage| BoardStageResponse {
                id: stage.id.clone(),
                name: stage.name.clone(),
                rank_key: stage.rank_key,
                built_in_key: stage.built_in_key.clone(),
                is_terminal: stage.is_terminal,
            })
            .collect(),
        projects: entries.iter().map(to_board_project).collect(),
        counts: stages
            .iter()
            .map(|stage| BoardStageCountResponse {
                stage_id: stage.id.clone(),
                total_count: columns
                    .iter()
                    .find(|column| column.stage_id == stage.id)
                    .map_or(0, |column| column.total_count),
            })
            .collect(),
        total_projects,
        truncated,
        freshness: BoardFreshnessResponse {
            generated_at: super::scan_console::unix_ms_to_rfc3339(generated_at_ms),
            last_successful_scan_at: freshness
                .last_successful_at_ms
                .map(super::scan_console::unix_ms_to_rfc3339),
            last_successful_generation: freshness.last_successful_generation,
            scanned_roots: freshness.scanned_roots,
            total_roots: freshness.total_roots,
            card_limit: BOARD_CARDS_PER_COLUMN_LIMIT,
        },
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
        bpm: entry.bpm,
        fl_time_ms: entry.fl_time_ms.map(|value| value.to_string()),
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
        board.get_board()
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
        board.set_progress(request.project_file_id, request.progress_percent)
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
}
