use super::{
    MAX_ERROR_CODE_BYTES, MAX_OPAQUE_ID_BYTES, MAX_RETRY_CANDIDATE_PAGE_SIZE, MAX_SCAN_HISTORY_ROWS,
};
use crate::{Database, ScanRetryCursor, StorageError};
use rusqlite::params;
use std::path::{Path, PathBuf};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let directory = std::env::temp_dir().join(format!(
            "fruitboard-execution-hardening-{}",
            uuid::Uuid::now_v7()
        ));
        std::fs::create_dir(&directory).expect("test directory creates");
        Self(directory)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn setup() -> (TestDirectory, Database, String) {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).expect("database opens");
    let root = database
        .add_scan_root("Projects", r"C:\Synthetic\Projects")
        .expect("root inserts");
    (directory, database, root.id)
}

#[test]
fn session_and_lease_ids_reject_nul_and_overlong_inputs() {
    let (_directory, mut database, _root_id) = setup();
    let overlong = "s".repeat(MAX_OPAQUE_ID_BYTES + 1);
    for malformed in ["bad\0session", overlong.as_str()] {
        assert!(
            matches!(
                database.begin_scan_session(malformed, 1),
                Err(StorageError::InvalidSchema)
            ),
            "malformed session id must fail closed"
        );
        assert!(
            matches!(
                database.lease_next_scan(malformed, 2, 100),
                Err(StorageError::InvalidSchema)
            ),
            "malformed session id must fail before lookup"
        );
        assert!(
            matches!(
                database.renew_scan_lease("run", malformed, "token", 2, 100),
                Err(StorageError::InvalidSchema)
            ),
            "malformed session id must fail before lease renewal"
        );
        assert!(
            matches!(
                database.finish_scan_run(
                    "run",
                    malformed,
                    "token",
                    2,
                    crate::ScanRunOutcome::Failed,
                ),
                Err(StorageError::InvalidSchema)
            ),
            "malformed session id must fail before finishing"
        );
    }
    let malformed_token = "t".repeat(MAX_OPAQUE_ID_BYTES + 1);
    for token in ["bad\0token", malformed_token.as_str()] {
        assert!(matches!(
            database.renew_scan_lease("run", "session", token, 2, 100),
            Err(StorageError::InvalidSchema)
        ));
        assert!(matches!(
            database.finish_scan_run("run", "session", token, 2, crate::ScanRunOutcome::Failed),
            Err(StorageError::InvalidSchema)
        ));
    }

    let boundary = "s".repeat(MAX_OPAQUE_ID_BYTES);
    let session = database
        .begin_scan_session(&boundary, 1)
        .expect("boundary session id is accepted");
    assert_eq!(session.id, boundary);
    let stored: i64 = database
        .connection
        .query_row("SELECT count(*) FROM scan_session", [], |row| row.get(0))
        .expect("session count");
    assert_eq!(stored, 1, "rejected session ids must leave no rows");
}

#[test]
fn stored_job_and_run_rows_fail_closed_on_malformed_contracts() {
    let (_directory, database, root_id) = setup();
    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('', ?1, 'manual', 'failed', '', 1, 4, 0, 0, 0, 0, 1, 1, NULL)",
            [&root_id],
        )
        .expect("corrupt job row inserts under schema");
    assert!(matches!(
        database.list_scan_jobs(),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.scan_job(""),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.scan_root_status(&root_id),
        Err(StorageError::InvalidSchema)
    ));
    database
        .connection
        .execute("DELETE FROM scan_job", [])
        .expect("corrupt job removes");
    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('job-over-attempt-budget', ?1, 'manual', 'failed', 'chain-over',
                     5, 4, 0, 0, 0, 0, 1, 1, NULL)",
            [&root_id],
        )
        .expect("attempt-over-budget job inserts under schema");
    assert!(
        matches!(database.list_scan_jobs(), Err(StorageError::InvalidSchema)),
        "stored attempt above max_attempts must fail closed"
    );
    assert!(matches!(
        database.scan_job("job-over-attempt-budget"),
        Err(StorageError::InvalidSchema)
    ));
    database
        .connection
        .execute("DELETE FROM scan_job", [])
        .expect("over-budget job removes");

    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('job-1', ?1, 'manual', 'completed', 'chain-1', 1, 4, 0, 0, 0, 0, 1, 1, NULL)",
            [&root_id],
        )
        .expect("valid job inserts");
    for (run_id, attempt, state, finished_at, outcome) in [
        ("run-missing-outcome", 1, "completed", None, None),
        (
            "run-mismatched-outcome",
            2,
            "failed",
            Some(10),
            Some("completed"),
        ),
        (
            "run-running-with-outcome",
            3,
            "running",
            None,
            Some("failed"),
        ),
        ("run-running-with-finished", 4, "running", Some(10), None),
    ] {
        database
            .connection
            .execute(
                "INSERT INTO scan_run
                 (id, scan_job_id, scan_root_id, generation, configuration_revision,
                  retry_chain_id, attempt, session_id, lease_token, state,
                  cancellation_requested, started_at_ms, finished_at_ms,
                  lease_expires_at_ms, outcome, error_code)
                 VALUES (?1, 'job-1', ?2, 0, 0, 'chain-1', ?3, 'session-1', 'token-1',
                         ?4, 0, 1, ?5, 100, ?6, NULL)",
                params![run_id, &root_id, attempt, state, finished_at, outcome],
            )
            .expect("corrupt run row inserts under schema");
        assert!(
            matches!(database.scan_run(run_id), Err(StorageError::InvalidSchema)),
            "corrupt run {run_id} must fail closed"
        );
        assert!(matches!(
            database.list_scan_runs(),
            Err(StorageError::InvalidSchema)
        ));
        assert!(matches!(
            database.latest_scan_run_for_job("job-1"),
            Err(StorageError::InvalidSchema)
        ));
    }
    database
        .connection
        .execute("DELETE FROM scan_run", [])
        .expect("corrupt runs remove");
    database
        .connection
        .execute("DELETE FROM scan_job", [])
        .expect("completed job removes");

    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('status-job', ?1, 'manual', 'completed', 'chain-status', 1, 4, 0,
                     0, 0, 0, 10, 10, NULL)",
            [&root_id],
        )
        .expect("status job inserts");
    database
        .connection
        .execute(
            "INSERT INTO scan_run
             (id, scan_job_id, scan_root_id, generation, configuration_revision,
              retry_chain_id, attempt, session_id, lease_token, state,
              cancellation_requested, started_at_ms, finished_at_ms,
              lease_expires_at_ms, outcome, error_code)
             VALUES ('', 'status-job', ?1, 0, 0, 'chain-status', 1, 'session-1',
                     'token-1', 'completed', 0, 10, 10, 100, 'completed', NULL)",
            [&root_id],
        )
        .expect("empty run id inserts under schema");
    assert!(matches!(
        database.scan_root_status(&root_id),
        Err(StorageError::InvalidSchema)
    ));

    let overlong_code = "e".repeat(MAX_ERROR_CODE_BYTES + 1);
    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('job-bad-error', ?1, 'manual', 'failed', 'chain-1', 1, 4, 0, 0,
                     0, 0, 1, 1, ?2)",
            params![&root_id, overlong_code],
        )
        .expect("overlong error code inserts under schema");
    assert!(matches!(
        database.list_scan_jobs(),
        Err(StorageError::InvalidSchema)
    ));
}

#[test]
fn unrecognized_stored_error_codes_fail_closed_for_jobs_and_runs() {
    let (_directory, database, root_id) = setup();
    let unknown_code = "made_up_error_code";
    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('job-unknown-error', ?1, 'manual', 'failed', 'chain-unknown',
                     1, 4, 0, 0, 0, 0, 1, 1, ?2)",
            params![&root_id, unknown_code],
        )
        .expect("job with an unknown error code inserts under schema");
    database
        .connection
        .execute(
            "INSERT INTO scan_run
             (id, scan_job_id, scan_root_id, generation, configuration_revision,
              retry_chain_id, attempt, session_id, lease_token, state,
              cancellation_requested, started_at_ms, finished_at_ms,
              lease_expires_at_ms, outcome, error_code)
             VALUES ('run-unknown-error', 'job-unknown-error', ?1, 0, 0,
                     'chain-unknown', 1, 'session-unknown', 'token-unknown',
                     'failed', 0, 1, 2, 100, 'failed', ?2)",
            params![&root_id, unknown_code],
        )
        .expect("run with an unknown error code inserts under schema");

    assert!(matches!(
        database.scan_job("job-unknown-error"),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.list_scan_jobs(),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.scan_root_status(&root_id),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.scan_run("run-unknown-error"),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.latest_scan_run_for_job("job-unknown-error"),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.list_scan_runs(),
        Err(StorageError::InvalidSchema)
    ));
}

#[test]
fn retry_candidate_page_rejects_unbounded_limits_and_malformed_cursors() {
    let (_directory, database, _root_id) = setup();
    for limit in [MAX_RETRY_CANDIDATE_PAGE_SIZE + 1, 1_000_000] {
        assert!(
            matches!(
                database.retry_candidate_page(10_000, limit, None),
                Err(StorageError::InvalidSchema)
            ),
            "limit {limit} must fail closed"
        );
    }
    assert!(matches!(
        database.retry_candidate_page(10_000, 0, None),
        Err(StorageError::InvalidSchema)
    ));
    let boundary = database
        .retry_candidate_page(10_000, MAX_RETRY_CANDIDATE_PAGE_SIZE, None)
        .expect("page cap boundary is accepted");
    assert!(boundary.jobs.is_empty());
    assert!(boundary.next_cursor.is_none());

    let valid = ScanRetryCursor {
        created_at_ms: 10,
        id: "job-1".to_owned(),
    };
    assert!(
        database
            .retry_candidate_page(10_000, MAX_RETRY_CANDIDATE_PAGE_SIZE, Some(&valid))
            .expect("valid cursor is accepted")
            .jobs
            .is_empty()
    );
    let boundary_id = "j".repeat(MAX_OPAQUE_ID_BYTES);
    let valid_boundary = ScanRetryCursor {
        created_at_ms: 10,
        id: boundary_id,
    };
    assert!(
        database
            .retry_candidate_page(10_000, MAX_RETRY_CANDIDATE_PAGE_SIZE, Some(&valid_boundary))
            .is_ok()
    );
    let overlong = "j".repeat(MAX_OPAQUE_ID_BYTES + 1);
    for cursor in [
        ScanRetryCursor {
            created_at_ms: 10,
            id: String::new(),
        },
        ScanRetryCursor {
            created_at_ms: 10,
            id: "job\0bad".to_owned(),
        },
        ScanRetryCursor {
            created_at_ms: 10,
            id: overlong,
        },
    ] {
        assert!(matches!(
            database.retry_candidate_page(10_000, MAX_RETRY_CANDIDATE_PAGE_SIZE, Some(&cursor)),
            Err(StorageError::InvalidCursor)
        ));
    }
}

#[test]
fn retry_candidate_page_validates_ineligible_candidates() {
    let (_directory, mut database, root_id) = setup();
    database
        .set_scan_root_enabled_at(&root_id, false, 5)
        .expect("root disables");
    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('corrupt-ineligible', ?1, 'manual', 'failed', '', 1, 4, 0, 0, 0,
                     0, 10, 10, NULL)",
            [&root_id],
        )
        .expect("corrupt ineligible job inserts");
    assert!(
        matches!(
            database.retry_candidate_page(10_000, MAX_RETRY_CANDIDATE_PAGE_SIZE, None),
            Err(StorageError::InvalidSchema)
        ),
        "ineligible candidates must still be validated"
    );
}

#[test]
fn history_reads_fail_closed_beyond_the_row_cap() {
    let (_directory, database, root_id) = setup();
    let last_index = i64::try_from(MAX_SCAN_HISTORY_ROWS - 1).expect("row cap fits");
    database
        .connection
        .execute(
            "WITH RECURSIVE seq(value) AS (
                 SELECT 0
                 UNION ALL
                 SELECT value + 1 FROM seq WHERE value < ?1
             )
             INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             SELECT printf('history-job-%05d', value), ?2, 'manual', 'failed',
                    printf('chain-%05d', value), 1, 4, 0, 0, 0, 0, 1, 1, NULL
             FROM seq",
            params![last_index, &root_id],
        )
        .expect("history jobs insert");
    assert_eq!(
        database
            .list_scan_jobs()
            .expect("exact job cap is readable")
            .len(),
        MAX_SCAN_HISTORY_ROWS
    );
    database
        .connection
        .execute(
            "INSERT INTO scan_job
             (id, scan_root_id, kind, state, retry_chain_id, attempt, max_attempts,
              not_before_ms, priority, follow_up_requested, cancellation_requested,
              created_at_ms, updated_at_ms, last_error_code)
             VALUES ('history-job-extra', ?1, 'manual', 'failed', 'chain-extra', 1, 4,
                     0, 0, 0, 0, 1, 1, NULL)",
            [&root_id],
        )
        .expect("one-over job inserts");
    assert!(matches!(
        database.list_scan_jobs(),
        Err(StorageError::InvalidSchema)
    ));

    database
        .connection
        .execute(
            "WITH RECURSIVE seq(value) AS (
                 SELECT 0
                 UNION ALL
                 SELECT value + 1 FROM seq WHERE value < ?1
             )
             INSERT INTO scan_run
             (id, scan_job_id, scan_root_id, generation, configuration_revision,
              retry_chain_id, attempt, session_id, lease_token, state,
              cancellation_requested, started_at_ms, finished_at_ms,
              lease_expires_at_ms, outcome, error_code)
             SELECT printf('history-run-%05d', value), 'history-job-extra', ?2,
                    0, 0, 'chain-extra', value + 1, 'session-1', 'token-1', 'failed',
                    0, 10, 10, 100, 'failed', NULL
             FROM seq",
            params![last_index, &root_id],
        )
        .expect("history runs insert");
    assert_eq!(
        database
            .list_scan_runs()
            .expect("exact run cap is readable")
            .len(),
        MAX_SCAN_HISTORY_ROWS
    );
    database
        .connection
        .execute(
            "INSERT INTO scan_run
             (id, scan_job_id, scan_root_id, generation, configuration_revision,
              retry_chain_id, attempt, session_id, lease_token, state,
              cancellation_requested, started_at_ms, finished_at_ms,
              lease_expires_at_ms, outcome, error_code)
             VALUES ('history-run-extra', 'history-job-extra', ?1, 0, 0,
                     'chain-extra', 10001, 'session-1', 'token-1', 'failed', 0, 10,
                     10, 100, 'failed', NULL)",
            [&root_id],
        )
        .expect("one-over run inserts");
    assert!(matches!(
        database.list_scan_runs(),
        Err(StorageError::InvalidSchema)
    ));
}
