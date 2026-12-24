use super::*;
use crate::execution::wall_clock_ms;
use crate::publication::{
    SELECT_OBSERVED_IDENTITY_CANDIDATES, SELECT_OBSERVED_ROOT_LOCATIONS, StagedObservation,
    select_previous_locations,
};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

pub(super) struct TestDirectory(PathBuf);
impl TestDirectory {
    pub(super) fn new() -> Self {
        let directory =
            std::env::temp_dir().join(format!("fruitboard-storage-{}", uuid::Uuid::now_v7()));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }
    pub(super) fn path(&self) -> &Path {
        &self.0
    }
    fn database(&self) -> PathBuf {
        self.0.join("storage/fruitboard.db")
    }
}
impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn upgraded_migrations(sql: &'static str) -> Vec<Migration> {
    let mut migrations = MIGRATIONS.to_vec();
    migrations.push(Migration {
        name: "004_test_only",
        sql,
    });
    migrations
}

fn publish_empty_scan(database: &mut Database, lease: &LeasedScan, now_ms: i64) {
    database
        .begin_scan_staging(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            now_ms,
        )
        .unwrap();
    database
        .publish_scan_run(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            now_ms,
        )
        .unwrap();
}

fn publish_observations(
    database: &mut Database,
    lease: &LeasedScan,
    now_ms: i64,
    observations: &[ScanObservation],
) {
    database
        .stage_scan_observations(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            now_ms,
            observations,
        )
        .unwrap();
    database
        .publish_scan_run(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            now_ms + 1,
        )
        .unwrap();
}

/// Map a fixture display path to a valid insensitive `LocatorKeyV1`.
/// This emulates the enumerator folding an insensitive component (§1.1);
/// case-sensitive and mixed-mode keys use `exact_observation` explicitly.
fn v1_key(path: &str) -> String {
    let segments = path
        .replace('\\', "/")
        .split('/')
        .map(|segment| format!("i:{segment}"))
        .collect::<Vec<_>>();
    format!("v1:{}", segments.join("/"))
}

fn staged_observation(
    path: &str,
    byte_size: u64,
    modified_at_ns: i128,
    identity: Option<&str>,
) -> ScanObservation {
    ScanObservation {
        locator_key: v1_key(path),
        relative_path: path.to_owned(),
        byte_size,
        modified_at_ns,
        identity: identity.map(|label| EncodedIdentity {
            volume_serial: "1".to_owned(),
            file_id: label
                .bytes()
                .fold(1_u128, |value, byte| value * 257 + u128::from(byte))
                .to_string(),
        }),
    }
}

fn exact_observation(
    locator_key: &str,
    relative_path: &str,
    byte_size: u64,
    modified_at_ns: i128,
    identity: Option<EncodedIdentity>,
) -> ScanObservation {
    ScanObservation {
        locator_key: locator_key.to_owned(),
        relative_path: relative_path.to_owned(),
        byte_size,
        modified_at_ns,
        identity,
    }
}

#[test]
fn embedded_runtime_passes_the_shared_policy() {
    println!("Embedded SQLite runtime: {}", sqlite_version());
    verify_embedded_version().unwrap();
}

#[test]
fn dropping_database_releases_ownership_with_a_duplicated_lock_handle() {
    let directory = TestDirectory::new();
    let database = Database::open(directory.path()).unwrap();
    // Models the shared open file description inherited by another test's
    // fork before its child reaches exec on Unix. The duplicate stays alive.
    let inherited = database.location._lock.try_clone().unwrap();
    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::Busy)
    ));
    drop(database);
    let reopened = Database::open(directory.path()).unwrap();
    // Closing a stale inherited handle must not release the new owner's lock.
    drop(inherited);
    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::Busy)
    ));
    drop(reopened);
    Database::open(directory.path()).unwrap();
}

#[test]
fn creates_latest_and_reopens_without_reseeding_settings() {
    let directory = TestDirectory::new();
    {
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            database
                .connection
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_schema
                     WHERE type = 'index' AND name = 'file_location_root_live_identity'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1,
            "the current schema includes the root-scoped live identity index"
        );
        assert_eq!(database.startup_view().unwrap(), StartupView::Home);
        database.set_startup_view(StartupView::Library).unwrap();
    }
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(database.startup_view().unwrap(), StartupView::Library);
    assert!(!directory.path().join("storage/backups").exists());
}

#[test]
fn last_fl_studio_choice_persists_and_rejects_malformed_ids() {
    let directory = TestDirectory::new();
    {
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.last_fl_studio_install_id().unwrap(), None);
        database
            .set_last_fl_studio_install_id("fls-0123456789abcdef")
            .unwrap();
        assert_eq!(
            database.set_last_fl_studio_install_id("C:\\Program Files\\FL64.exe"),
            Err(StorageError::InvalidSchema)
        );
    }
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(
        database.last_fl_studio_install_id().unwrap().as_deref(),
        Some("fls-0123456789abcdef")
    );
}

#[test]
fn scan_root_mode_defaults_existing_roots_and_survives_restart() {
    let directory = TestDirectory::new();
    {
        // Build a schema at the previous release boundary, then add a legacy
        // root before applying migration 007.
        let database = Database::open_with_migrations(directory.path(), &MIGRATIONS[..6]).unwrap();
        database
            .connection
            .execute(
                "INSERT INTO scan_root (id, display_name, canonical_path)
                 VALUES ('legacy-root', 'Legacy', 'C:\\Music\\Legacy')",
                [],
            )
            .unwrap();
    }
    let mut database = Database::open(directory.path()).unwrap();
    let roots = database.list_scan_roots().unwrap();
    assert_eq!(roots[0].mode, ScanRootMode::LocalNtfs);
    let drive = database
        .add_scan_root_with_mode(
            "Drive",
            "G:\\My Drive\\Projects",
            ScanRootMode::DriveVirtual,
        )
        .unwrap();
    assert_eq!(drive.mode, ScanRootMode::DriveVirtual);
    drop(database);
    let database = Database::open(directory.path()).unwrap();
    let roots = database.list_scan_roots().unwrap();
    assert_eq!(roots[0].mode, ScanRootMode::LocalNtfs);
    assert_eq!(roots[1].mode, ScanRootMode::DriveVirtual);
    assert_eq!(
        serde_json::to_value(&roots[1]).unwrap()["mode"],
        "driveVirtual"
    );
}

#[test]
fn virtual_drive_publication_updates_observed_files_without_marking_unseen_missing() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root_with_mode(
            "Drive",
            "G:\\My Drive\\Projects",
            ScanRootMode::DriveVirtual,
        )
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let initial = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    assert_eq!(initial.root.mode, ScanRootMode::DriveVirtual);
    publish_observations(
        &mut database,
        &initial,
        4,
        &[staged_observation("old.flp", 10, 10, None)],
    );

    database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let follow_up = database
        .lease_next_scan("session-1", 11, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &follow_up,
        12,
        &[staged_observation("new.flp", 20, 20, None)],
    );
    let rows = database.list_published_locations(&root.id).unwrap();
    let old = rows
        .iter()
        .find(|row| row.relative_path == "old.flp")
        .unwrap();
    let new = rows
        .iter()
        .find(|row| row.relative_path == "new.flp")
        .unwrap();
    assert_eq!(old.presence, FilePresence::Present);
    assert_eq!(new.presence, FilePresence::Present);
}

#[test]
fn same_timestamp_publications_emit_scan_missing_only_for_rows_that_flip() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();

    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &first,
        4,
        &[
            staged_observation("a.flp", 10, 10, None),
            staged_observation("b.flp", 11, 11, None),
        ],
    );
    let b = database
        .connection
        .query_row(
            "SELECT project_file_id FROM file_location WHERE relative_path = 'b.flp'",
            [],
            |row| row.get::<_, String>(0),
        )
        .unwrap();

    // b.flp flips present -> missing during this publication.
    const MISSING_AT_MS: i64 = 100;
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let second = database
        .lease_next_scan("session-1", 11, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &second.run.id,
            &second.run.session_id,
            &second.run.lease_token,
            12,
            &[staged_observation("a.flp", 10, 10, None)],
        )
        .unwrap();
    database
        .publish_scan_run(
            &second.run.id,
            &second.run.session_id,
            &second.run.lease_token,
            MISSING_AT_MS,
        )
        .unwrap();

    // The next publication completes within the same wall-clock millisecond.
    // b.flp was already missing and did not transition again, so the timeline
    // must not record a second scanner-missing event.
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 20)
        .unwrap();
    let third = database
        .lease_next_scan("session-1", 21, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &third.run.id,
            &third.run.session_id,
            &third.run.lease_token,
            22,
            &[staged_observation("a.flp", 10, 10, None)],
        )
        .unwrap();
    database
        .publish_scan_run(
            &third.run.id,
            &third.run.session_id,
            &third.run.lease_token,
            MISSING_AT_MS,
        )
        .unwrap();

    let page = database
        .list_activity_events(&b, None, MAX_ACTIVITY_PAGE_SIZE)
        .unwrap();
    assert_eq!(page.total_count, 2);
    assert_eq!(page.events[0].event_type, ActivityEventType::ScanMissing);
    assert_eq!(page.events[1].event_type, ActivityEventType::Discovered);
}

#[test]
fn publication_reads_observed_paths_and_live_identity_summaries_from_indexes() {
    const MISSING_HISTORY: usize = 12_000;
    const LIVE_ALIASES: usize = 1_025;

    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    let other_root = database
        .add_scan_root("Other", "D:\\Synthetic\\Other")
        .unwrap();

    database.begin_scan_session("session-1", 100_000).unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 100_001)
        .unwrap();
    let lease = database
        .lease_next_scan("session-1", 100_002, 1_000)
        .unwrap()
        .unwrap();

    {
        let transaction = database.connection.unchecked_transaction().unwrap();
        let mut project_file = transaction
            .prepare(
                "INSERT INTO project_file
                 (id, display_filename, extension, byte_size, modified_at_ms,
                  modified_at_ns, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, 'flp', 1, 10, 10, 10, 10)",
            )
            .unwrap();
        let mut location = transaction
            .prepare(
                "INSERT INTO file_location
                 (id, project_file_id, scan_root_id, detached_scan_root_id,
                  normalized_path, locator_key, relative_path, byte_size,
                  modified_at_ms, modified_at_ns, identity_volume_serial,
                  identity_file_id, presence, last_seen_scan_run_id,
                  last_seen_at_ms, created_at_ms, updated_at_ms)
                 VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?4, 1, 10, 10,
                         ?6, ?7, ?8, NULL, NULL, 10, 10)",
            )
            .unwrap();

        for index in 0..MISSING_HISTORY {
            let project_id = format!("old-project-{index:05}");
            let relative_path = format!("old-{index:05}.flp");
            let locator_key = format!("v1:i:{relative_path}");
            project_file
                .execute(rusqlite::params![&project_id, &relative_path])
                .unwrap();
            location
                .execute(rusqlite::params![
                    format!("old-location-{index:05}"),
                    &project_id,
                    &root.id,
                    &relative_path,
                    &locator_key,
                    (index + 100).to_string(),
                    (index + 1).to_string(),
                    "missing",
                ])
                .unwrap();
        }

        project_file
            .execute(rusqlite::params!["alias-project", "restore.flp"])
            .unwrap();
        for index in 0..LIVE_ALIASES {
            let relative_path = format!("alias-{index:04}.flp");
            location
                .execute(rusqlite::params![
                    format!("alias-location-{index:04}"),
                    "alias-project",
                    &root.id,
                    &relative_path,
                    format!("v1:i:{relative_path}"),
                    "7",
                    "999",
                    "present",
                ])
                .unwrap();
        }
        location
            .execute(rusqlite::params![
                "restore-location",
                "alias-project",
                &root.id,
                "restore.flp",
                "v1:i:restore.flp",
                "7",
                "999",
                "missing",
            ])
            .unwrap();

        project_file
            .execute(rusqlite::params!["foreign-project", "foreign.flp"])
            .unwrap();
        location
            .execute(rusqlite::params![
                "foreign-location",
                "foreign-project",
                &other_root.id,
                "foreign.flp",
                "v1:i:foreign.flp",
                "7",
                "999",
                "present",
            ])
            .unwrap();
        drop(location);
        drop(project_file);
        transaction.commit().unwrap();
    }

    let observation = exact_observation(
        "v1:i:restore.flp",
        "restore.flp",
        7,
        100,
        Some(EncodedIdentity {
            volume_serial: "7".to_owned(),
            file_id: "999".to_owned(),
        }),
    );
    database
        .stage_scan_observations(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            100_003,
            std::slice::from_ref(&observation),
        )
        .unwrap();

    let transaction = database.connection.unchecked_transaction().unwrap();
    let previous = select_previous_locations(
        &transaction,
        &root.id,
        &[StagedObservation {
            locator_key: observation.locator_key.clone(),
            relative_path: observation.relative_path.clone(),
            byte_size: observation.byte_size as i64,
            modified_at_ns: observation.modified_at_ns as i64,
            identity: observation.identity.clone(),
        }],
    )
    .unwrap();
    assert_eq!(
        previous.exact_locations.len(),
        1,
        "12,000 unrelated missing paths do not enter publication planning"
    );
    assert_eq!(
        transaction
            .query_row(
                "SELECT presence FROM file_location WHERE id = ?1",
                [previous.exact_locations[0].id.as_str()],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
        "missing",
        "exact-path continuity selected the previously missing row"
    );
    let identity = crate::publication::QualifiedIdentity {
        volume_serial: "7".to_owned(),
        file_id: "999".to_owned(),
    };
    let candidate_ids = previous.identity_candidates.get(&identity).unwrap();
    assert_eq!(
        candidate_ids.len(),
        1,
        "all live aliases summarize to their single physical record"
    );
    assert!(candidate_ids.contains("alias-project"));

    let (exact_path_plan, identity_plan) = {
        let explain = |sql: &str| {
            let mut statement = transaction
                .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                .unwrap();
            statement
                .query_map([&root.id], |row| row.get::<_, String>(3))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };
        (
            explain(SELECT_OBSERVED_ROOT_LOCATIONS),
            explain(SELECT_OBSERVED_IDENTITY_CANDIDATES),
        )
    };
    assert!(
        exact_path_plan.iter().any(|detail| {
            detail.contains(
                "SEARCH location USING INDEX file_location_active_locator (scan_root_id=? AND locator_key=?)",
            )
        }),
        "exact paths must be key lookups: {exact_path_plan:?}"
    );
    let exact_observation_loop = exact_path_plan
        .iter()
        .position(|detail| detail.contains("SCAN observed"))
        .expect("the bounded current-path table drives exact-path lookup");
    let exact_location_loop = exact_path_plan
        .iter()
        .position(|detail| {
            detail.contains("SEARCH location USING INDEX file_location_active_locator")
        })
        .expect("the exact-path row uses its root-and-locator index");
    assert!(
        exact_observation_loop < exact_location_loop,
        "exact observations must be outer rows and prior locations indexed inner rows: {exact_path_plan:?}"
    );
    assert!(
        identity_plan.iter().any(|detail| {
            detail.contains("SEARCH location USING COVERING INDEX file_location_root_live_identity")
                && detail.contains(
                    "scan_root_id=? AND presence=? AND identity_volume_serial=? AND identity_file_id=?",
                )
        }),
        "identity lookup must seek by root, state, and both identity parts: {identity_plan:?}"
    );
    let identity_observation_loop = identity_plan
        .iter()
        .position(|detail| detail.contains("SCAN observed_identity"))
        .expect("the bounded current-identity table drives candidate lookup");
    let identity_location_loop = identity_plan
        .iter()
        .position(|detail| {
            detail.contains("SEARCH location USING COVERING INDEX file_location_root_live_identity")
        })
        .expect("identity candidates use the root-leading live index");
    assert!(
        identity_observation_loop < identity_location_loop,
        "current identities must be outer rows and candidates indexed inner rows: {identity_plan:?}"
    );
    assert!(
        exact_path_plan
            .iter()
            .chain(identity_plan.iter())
            .all(|detail| !detail.contains("SCAN location")),
        "publication must not scan the full location table"
    );
    transaction.commit().unwrap();

    let publication = database
        .publish_scan_run(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            100_004,
        )
        .unwrap();
    assert_eq!(
        publication.location_count,
        (MISSING_HISTORY + LIVE_ALIASES + 1) as i64,
        "the public count still includes the full retained history"
    );
    let (project_file_id, presence): (String, String) = database
        .connection
        .query_row(
            "SELECT project_file_id, presence FROM file_location
             WHERE scan_root_id = ?1 AND locator_key = 'v1:i:restore.flp'",
            [&root.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(project_file_id, "alias-project");
    assert_eq!(presence, "present", "the exact missing path is restored");
    assert_eq!(
        database
            .connection
            .query_row(
                "SELECT presence FROM file_location WHERE id = 'foreign-location'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
        "present",
        "the same identity in another root is not treated as a local candidate"
    );
}

#[test]
fn upgrades_every_supported_fixture_and_preserves_existing_rows() {
    // v0 (empty), v1 (settings), and v2 (scan roots) are the supported set.
    // Fixtures are generated from committed SQL, never private binary databases.
    for version in 0..=MIGRATIONS.len() {
        let directory = TestDirectory::new();
        if version == 0 {
            fs::create_dir(directory.path().join("storage")).unwrap();
            Connection::open(directory.database())
                .unwrap()
                .close()
                .unwrap();
        } else {
            let mut fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..version]).unwrap();
            fixture.set_startup_view(StartupView::Board).unwrap();
        }
        let latest = Database::open(directory.path()).unwrap();
        assert_eq!(latest.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            latest.startup_view().unwrap(),
            if version == 0 {
                StartupView::Home
            } else {
                StartupView::Board
            }
        );
    }
}

#[test]
fn migration_rejects_legacy_timestamp_that_cannot_be_converted() {
    let directory = TestDirectory::new();
    let fixture = Database::open_with_migrations(directory.path(), &MIGRATIONS[..4]).unwrap();
    fixture
        .connection
        .execute(
            "INSERT INTO project_file
             (id, display_filename, extension, byte_size, modified_at_ms,
              created_at_ms, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
            rusqlite::params![
                "legacy-project",
                "legacy.flp",
                ".flp",
                1_i64,
                i64::MAX,
                1_i64
            ],
        )
        .unwrap();
    drop(fixture);

    assert!(matches!(
        Database::open_with_migrations(directory.path(), MIGRATIONS),
        Err(StorageError::MigrationFailed)
    ));
    let fixture = Database::open_with_migrations(directory.path(), &MIGRATIONS[..4]).unwrap();
    assert_eq!(fixture.schema_version().unwrap(), 4);
    assert_eq!(
        fixture
            .connection
            .query_row(
                "SELECT modified_at_ms FROM project_file WHERE id = ?1",
                ["legacy-project"],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        i64::MAX
    );
}

#[test]
fn future_upgrade_creates_a_restorable_pre_migration_backup() {
    let directory = TestDirectory::new();
    {
        let mut database = Database::open(directory.path()).unwrap();
        database.set_startup_view(StartupView::Preferences).unwrap();
    }
    let migrations = upgraded_migrations("ALTER TABLE app_settings ADD COLUMN test_value TEXT;");
    let database = Database::open_with_migrations(directory.path(), &migrations).unwrap();
    assert_eq!(
        migrations::version(&database.connection, &migrations).unwrap(),
        migrations.len()
    );
    let backups: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(backups.len(), 1);
    let recovered_directory = TestDirectory::new();
    let recovered = Database::recover_to(&backups[0], recovered_directory.path()).unwrap();
    assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(recovered.startup_view().unwrap(), StartupView::Preferences);
}

#[test]
fn failed_migration_rolls_back_schema_data_and_ledger() {
    let directory = TestDirectory::new();
    {
        let mut database = Database::open(directory.path()).unwrap();
        database.set_startup_view(StartupView::Library).unwrap();
        database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
    }
    let before = fs::read(directory.database()).unwrap();
    let migrations = upgraded_migrations(
        "UPDATE app_settings SET startup_view = 'board';
         CREATE TABLE should_rollback (id INTEGER);
         INSERT INTO missing_table VALUES (1);",
    );
    assert!(matches!(
        Database::open_with_migrations(directory.path(), &migrations),
        Err(StorageError::MigrationFailed)
    ));
    assert_eq!(fs::read(directory.database()).unwrap(), before);
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(database.startup_view().unwrap(), StartupView::Library);
    assert_eq!(database.list_scan_roots().unwrap().len(), 1);
    let count: i64 = database
        .connection
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name = 'should_rollback'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn foreign_keys_and_repository_transactions_enforce_atomic_changes() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    database
        .connection
        .execute_batch(
            "CREATE TABLE test_parent (id INTEGER PRIMARY KEY);
         CREATE TABLE test_child (parent INTEGER REFERENCES test_parent(id));",
        )
        .unwrap();
    let result: Result<()> = database.transaction(|transaction| {
        transaction.execute("UPDATE app_settings SET startup_view = ?1", ["board"])?;
        transaction.execute("INSERT INTO test_child VALUES (?1)", [99])?;
        Ok(())
    });
    assert!(result.is_err());
    assert_eq!(database.startup_view().unwrap(), StartupView::Home);
    database
        .transaction(|transaction| {
            transaction.execute("INSERT INTO test_parent VALUES (?1)", [99])?;
            transaction.execute("INSERT INTO test_child VALUES (?1)", [99])?;
            Ok(())
        })
        .unwrap();
    assert!(
        database
            .connection
            .execute("DELETE FROM test_parent", [])
            .is_err()
    );
}

#[test]
fn schema_rejects_invalid_settings_and_duplicates() {
    let directory = TestDirectory::new();
    let database = Database::open(directory.path()).unwrap();
    assert!(
        database
            .connection
            .execute(
                "UPDATE app_settings SET startup_view = ?1",
                ["private/path"]
            )
            .is_err()
    );
    assert!(
        database
            .connection
            .execute("INSERT INTO app_settings VALUES (2, 'home')", [])
            .is_err()
    );
    assert_eq!(database.startup_view().unwrap(), StartupView::Home);
}

#[test]
fn unknown_newer_and_tampered_schemas_fail_without_rewriting() {
    for sql in [
        "PRAGMA user_version = 99;",
        "UPDATE schema_migration SET sql = 'changed';",
        "DELETE FROM schema_migration;",
        "PRAGMA application_id = 0;",
        "DROP TABLE app_settings;",
    ] {
        let directory = TestDirectory::new();
        {
            let database = Database::open(directory.path()).unwrap();
            database.connection.execute_batch(sql).unwrap();
        }
        let before = fs::read(directory.database()).unwrap();
        assert!(Database::open(directory.path()).is_err());
        assert_eq!(fs::read(directory.database()).unwrap(), before);
    }
}

#[test]
fn refuses_unrecognized_unversioned_databases() {
    let directory = TestDirectory::new();
    fs::create_dir(directory.path().join("storage")).unwrap();
    {
        let connection = Connection::open(directory.database()).unwrap();
        connection
            .execute_batch("CREATE TABLE unrelated (id INTEGER);")
            .unwrap();
    }
    let before = fs::read(directory.database()).unwrap();
    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::InvalidSchema)
    ));
    assert_eq!(fs::read(directory.database()).unwrap(), before);
}

#[test]
fn uses_delete_journaling_full_durability_and_one_native_owner() {
    let directory = TestDirectory::new();
    let database = Database::open(directory.path()).unwrap();
    let journal: String = database
        .connection
        .pragma_query_value(None, "journal_mode", |row| row.get(0))
        .unwrap();
    let durability: i64 = database
        .connection
        .pragma_query_value(None, "synchronous", |row| row.get(0))
        .unwrap();
    assert_eq!(journal, "delete");
    assert_eq!(durability, 2);
    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::Busy)
    ));
    drop(database);
    let connection = Connection::open(directory.database()).unwrap();
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .unwrap();
    drop(connection);
    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::UnsupportedJournal)
    ));
}

#[test]
fn backup_recovers_committed_state_after_original_corruption_without_overwriting_it() {
    let directory = TestDirectory::new();
    let backup = {
        let mut database = Database::open(directory.path()).unwrap();
        database.set_startup_view(StartupView::Library).unwrap();
        database.create_backup().unwrap()
    };
    fs::write(directory.database(), b"synthetic corruption").unwrap();
    assert!(Database::open(directory.path()).is_err());
    let recovered_directory = TestDirectory::new();
    {
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.startup_view().unwrap(), StartupView::Library);
    }
    assert_eq!(
        fs::read(directory.database()).unwrap(),
        b"synthetic corruption"
    );
    let reopened = Database::open(recovered_directory.path()).unwrap();
    assert_eq!(reopened.startup_view().unwrap(), StartupView::Library);
    assert!(backup.exists());
}

#[test]
fn recovery_fences_inflight_execution_before_publishing_the_destination() {
    let source_directory = TestDirectory::new();
    let (backup, run_id, job_id, chain, generation) = {
        let mut database = Database::open(source_directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("source-session", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("source-session", 3, 100)
            .unwrap()
            .unwrap();
        let backup = database.create_backup().unwrap();
        (
            backup,
            lease.run.id,
            lease.job.id,
            lease.job.retry_chain_id,
            lease.run.generation,
        )
    };
    let destination = TestDirectory::new();
    let mut recovered = Database::recover_to(&backup, destination.path()).unwrap();
    assert_eq!(
        recovered.scan_run(&run_id).unwrap().state,
        ScanRunState::Interrupted
    );
    let interrupted = recovered.scan_job(&job_id).unwrap();
    assert_eq!(interrupted.state, ScanJobState::Queued);
    assert_eq!(interrupted.retry_chain_id, chain);
    assert_eq!(interrupted.attempt, 1);
    assert!(
        recovered
            .list_scan_jobs()
            .unwrap()
            .iter()
            .all(|job| job.state != ScanJobState::Running)
    );
    let resume_at = interrupted.not_before_ms;
    recovered
        .begin_scan_session("destination-session", resume_at)
        .unwrap();
    let resumed = recovered
        .lease_next_scan("destination-session", resume_at, 100)
        .unwrap()
        .unwrap();
    assert_eq!(resumed.job.id, job_id);
    assert_eq!(resumed.job.retry_chain_id, chain);
    assert_eq!(resumed.job.attempt, 2);
    assert!(resumed.run.generation > generation);
}

#[test]
fn invalid_or_incomplete_backups_and_existing_destinations_are_preserved() {
    let directory = TestDirectory::new();
    let backup = Database::open(directory.path())
        .unwrap()
        .create_backup()
        .unwrap();
    let before = fs::read(&backup).unwrap();
    assert!(Database::recover_to(&backup, directory.path()).is_err());
    assert_eq!(fs::read(&backup).unwrap(), before);
    let target = TestDirectory::new();
    let incomplete = directory.path().join("interrupted.pending.db");
    fs::write(&incomplete, &before).unwrap();
    assert!(matches!(
        Database::recover_to(&incomplete, target.path()),
        Err(StorageError::InvalidBackup)
    ));
    let invalid = directory.path().join("invalid.backup.db");
    fs::write(&invalid, b"not sqlite").unwrap();
    assert!(matches!(
        Database::recover_to(&invalid, target.path()),
        Err(StorageError::InvalidBackup)
    ));
    assert!(!target.database().exists());
}

#[test]
fn raw_sqlite_and_io_errors_never_escape_in_storage_diagnostics() {
    let source = rusqlite::Error::InvalidParameterName("private project.flp".into());
    let safe = StorageError::from(source);
    assert_eq!(safe, StorageError::Database(DatabaseDetail::Sqlite(None)));
    assert_eq!(safe.to_string(), "storage_database_failed");
    assert!(!format!("{safe:?}").contains("private"));
    assert!(std::error::Error::source(&safe).is_none());

    let constraint = StorageError::from(rusqlite::Error::SqliteFailure(
        rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE),
        Some("UNIQUE constraint failed: scan_root.canonical_path".to_owned()),
    ));
    assert_eq!(
        constraint,
        StorageError::Database(DatabaseDetail::Sqlite(Some(
            rusqlite::ErrorCode::ConstraintViolation
        )))
    );
    assert_eq!(constraint.to_string(), "storage_database_failed");
    assert!(!format!("{constraint:?}").contains("scan_root"));
    assert!(std::error::Error::source(&constraint).is_none());

    let io = StorageError::from(std::io::Error::new(
        std::io::ErrorKind::PermissionDenied,
        r"C:\Users\example\private\fruitboard.db",
    ));
    assert_eq!(
        io,
        StorageError::Database(DatabaseDetail::Io(std::io::ErrorKind::PermissionDenied))
    );
    assert_eq!(io.to_string(), "storage_database_failed");
    assert!(!format!("{io:?}").contains("example"));
    assert!(std::error::Error::source(&io).is_none());
}

#[test]
fn lock_contention_is_busy_while_other_lock_failures_keep_their_kind() {
    assert_eq!(
        crate::files::lock_failure(std::fs::TryLockError::WouldBlock),
        StorageError::Busy
    );
    assert_eq!(
        crate::files::lock_failure(std::fs::TryLockError::Error(std::io::Error::from(
            std::io::ErrorKind::PermissionDenied
        ))),
        StorageError::Database(DatabaseDetail::Io(std::io::ErrorKind::PermissionDenied))
    );
}

#[test]
fn malformed_policy_is_distinct_from_an_unsupported_runtime() {
    assert!(matches!(
        verify_policy(r#"{"schemaVersion": 1}"#),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        verify_policy(
            r#"{"sqlite":{"minimumWalSafeVersion":"9999.0.0","approvedFixedBackports":[]}}"#
        ),
        Err(StorageError::UnsupportedSqlite)
    ));
    assert!(verify_policy(include_str!("../../../tools/toolchain-policy.json")).is_ok());
}

#[test]
fn scan_root_canonical_path_uniqueness_is_enforced_by_the_schema() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();

    // The repository relies on the UNIQUE constraint added by migration 002
    // instead of a separate pre-check and reports duplicates as a conflict.
    assert!(matches!(
        database.add_scan_root("Again", "C:\\Music\\Projects"),
        Err(StorageError::Conflict)
    ));

    // A direct writer proves the guard is the schema, not only the repository.
    let direct = database.transaction(|transaction| {
        transaction
            .execute(
                "INSERT INTO scan_root
                 (id, display_name, canonical_path, enabled, availability, last_error_code)
                 VALUES ('direct-writer', 'Direct', 'C:\\Music\\Projects', 1, 'available', NULL)",
                [],
            )
            .map_err(scan_root_write_error)?;
        Ok(())
    });
    assert!(matches!(direct, Err(StorageError::Conflict)));
    assert_eq!(database.list_scan_roots().unwrap().len(), 1);
}

fn assert_recovery_rejects_existing_artifact(name: &str) {
    let source_directory = TestDirectory::new();
    let backup = {
        let mut database = Database::open(source_directory.path()).unwrap();
        database.set_startup_view(StartupView::Library).unwrap();
        database.create_backup().unwrap()
    };
    let backup_before = fs::read(&backup).unwrap();
    let source_before = fs::read(source_directory.database()).unwrap();
    for contents in [b"".as_slice(), b"existing recovery evidence".as_slice()] {
        let destination = TestDirectory::new();
        let storage = destination.path().join("storage");
        fs::create_dir(&storage).unwrap();
        fs::write(storage.join("owner.lock"), b"existing owner lock").unwrap();
        fs::write(storage.join(name), contents).unwrap();
        assert!(
            matches!(
                Database::recover_to(&backup, destination.path()),
                Err(StorageError::UnsafeLocation)
            ),
            "recovery must refuse {name}, including when empty"
        );
        assert_eq!(fs::read(storage.join(name)).unwrap(), contents);
        assert_eq!(
            fs::read(storage.join("owner.lock")).unwrap(),
            b"existing owner lock"
        );
        assert_eq!(
            fs::read_dir(&storage).unwrap().count(),
            2,
            "rejection must not create a staged or published database"
        );
        assert_eq!(fs::read(&backup).unwrap(), backup_before);
        assert_eq!(
            fs::read(source_directory.database()).unwrap(),
            source_before
        );
    }
}

#[test]
fn recovery_rejects_an_existing_database_without_changing_files() {
    assert_recovery_rejects_existing_artifact("fruitboard.db");
}

#[test]
fn recovery_rejects_an_orphan_journal_without_changing_files() {
    assert_recovery_rejects_existing_artifact("fruitboard.db-journal");
}

#[test]
fn recovery_rejects_an_orphan_wal_without_changing_files() {
    assert_recovery_rejects_existing_artifact("fruitboard.db-wal");
}

#[test]
fn recovery_rejects_an_orphan_shm_without_changing_files() {
    assert_recovery_rejects_existing_artifact("fruitboard.db-shm");
}

#[test]
fn recovery_rejects_a_hot_journal_that_would_replace_library_with_home() {
    let source_directory = TestDirectory::new();
    let (backup, journal) = {
        let mut database = Database::open(source_directory.path()).unwrap();
        let transaction = database.connection.transaction().unwrap();
        transaction
            .execute("UPDATE app_settings SET startup_view = 'board'", [])
            .unwrap();
        transaction.cache_flush().unwrap();
        // Capture a valid rollback journal containing Home before rolling back.
        // Only generated test files are copied; no live product database is used.
        let journal = fs::read(
            source_directory
                .path()
                .join("storage/fruitboard.db-journal"),
        )
        .unwrap();
        transaction.rollback().unwrap();
        database.set_startup_view(StartupView::Library).unwrap();
        (database.create_backup().unwrap(), journal)
    };
    let backup_before = fs::read(&backup).unwrap();
    let source_before = fs::read(source_directory.database()).unwrap();

    // Independently prove this fixture is dangerous: SQLite replays the journal
    // against the offline Library backup and silently returns Home.
    let replay_control = TestDirectory::new();
    fs::create_dir(replay_control.path().join("storage")).unwrap();
    fs::copy(&backup, replay_control.database()).unwrap();
    let control_journal = replay_control.path().join("storage/fruitboard.db-journal");
    fs::write(&control_journal, &journal).unwrap();
    let control = Connection::open(replay_control.database()).unwrap();
    assert_eq!(read_startup_view(&control).unwrap(), StartupView::Home);
    assert!(!control_journal.exists());

    let destination = TestDirectory::new();
    let storage = destination.path().join("storage");
    fs::create_dir(&storage).unwrap();
    fs::write(storage.join("owner.lock"), b"existing owner lock").unwrap();
    let orphan = storage.join("fruitboard.db-journal");
    fs::write(&orphan, &journal).unwrap();
    assert!(matches!(
        Database::recover_to(&backup, destination.path()),
        Err(StorageError::UnsafeLocation)
    ));
    assert_eq!(fs::read(&orphan).unwrap(), journal);
    assert_eq!(fs::read_dir(&storage).unwrap().count(), 2);
    assert!(!destination.database().exists());
    assert_eq!(fs::read(&backup).unwrap(), backup_before);
    assert_eq!(
        fs::read(source_directory.database()).unwrap(),
        source_before
    );
}

#[test]
fn backup_failure_prevents_migration_from_touching_original_data() {
    let directory = TestDirectory::new();
    Database::open(directory.path()).unwrap();
    let before = fs::read(directory.database()).unwrap();
    fs::write(
        directory.path().join("storage/backups"),
        b"blocked destination",
    )
    .unwrap();
    let migrations = upgraded_migrations("UPDATE app_settings SET startup_view = 'board';");
    assert!(Database::open_with_migrations(directory.path(), &migrations).is_err());
    assert_eq!(fs::read(directory.database()).unwrap(), before);
}

#[test]
fn a_migration_that_removes_required_settings_rolls_back_before_commit() {
    let directory = TestDirectory::new();
    Database::open(directory.path()).unwrap();
    let before = fs::read(directory.database()).unwrap();
    let migrations = upgraded_migrations("DELETE FROM app_settings;");
    assert!(matches!(
        Database::open_with_migrations(directory.path(), &migrations),
        Err(StorageError::MigrationFailed)
    ));
    assert_eq!(fs::read(directory.database()).unwrap(), before);
}

#[test]
fn unicode_application_data_locations_round_trip() {
    let directory = TestDirectory::new();
    let nested = directory.path().join("Espaço 音楽");
    let mut database = Database::open(&nested).unwrap();
    database.set_startup_view(StartupView::Board).unwrap();
    let backup = database.create_backup().unwrap();
    let restored = Database::recover_to(&backup, &directory.path().join("Recuperação")).unwrap();
    assert_eq!(restored.startup_view().unwrap(), StartupView::Board);
}

#[test]
fn rejects_relative_locations_and_preexisting_links() {
    assert!(matches!(
        Database::open(Path::new("relative")),
        Err(StorageError::UnsafeLocation)
    ));
    #[cfg(unix)]
    {
        let directory = TestDirectory::new();
        let outside = TestDirectory::new();
        std::os::unix::fs::symlink(outside.path(), directory.path().join("storage")).unwrap();
        assert!(matches!(
            Database::open(directory.path()),
            Err(StorageError::UnsafeLocation)
        ));
        assert!(!outside.path().join("fruitboard.db").exists());
    }
}

#[cfg(any(unix, windows))]
#[test]
fn rejects_a_hardlinked_database_before_sqlite_without_changing_original_bytes() {
    let directory = TestDirectory::new();
    let outside = TestDirectory::new();
    {
        let mut database = Database::open(outside.path()).unwrap();
        database.set_startup_view(StartupView::Board).unwrap();
    }
    let original = outside.database();
    let before = fs::read(&original).unwrap();
    fs::create_dir(directory.path().join("storage")).unwrap();
    fs::hard_link(&original, directory.database()).unwrap();

    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::UnsafeLocation)
    ));
    assert_eq!(fs::read(&original).unwrap(), before);
    assert_eq!(fs::read(directory.database()).unwrap(), before);
    assert!(!directory.path().join("storage/backups").exists());
}

#[cfg(any(unix, windows))]
#[test]
fn rejects_a_hardlinked_owner_lock_without_changing_original_bytes_or_permissions() {
    let directory = TestDirectory::new();
    let outside = TestDirectory::new();
    let original = outside.path().join("original.lock");
    fs::write(&original, b"outside owner lock must stay untouched").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&original, fs::Permissions::from_mode(0o644)).unwrap();
    }
    fs::create_dir(directory.path().join("storage")).unwrap();
    fs::hard_link(&original, directory.path().join("storage/owner.lock")).unwrap();

    assert!(matches!(
        Database::open(directory.path()),
        Err(StorageError::UnsafeLocation)
    ));
    assert_eq!(
        fs::read(&original).unwrap(),
        b"outside owner lock must stay untouched"
    );
    assert!(!directory.database().exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&original).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }
}

#[cfg(any(unix, windows))]
#[test]
fn rejects_a_hardlinked_backup_before_creating_the_recovery_destination() {
    let directory = TestDirectory::new();
    let outside = TestDirectory::new();
    let backup = {
        let mut database = Database::open(directory.path()).unwrap();
        database.set_startup_view(StartupView::Library).unwrap();
        database.create_backup().unwrap()
    };
    let before = fs::read(&backup).unwrap();
    let alias = outside.path().join("linked.backup.db");
    fs::hard_link(&backup, &alias).unwrap();
    let destination = outside.path().join("recovered");

    assert!(matches!(
        Database::recover_to(&alias, &destination),
        Err(StorageError::InvalidBackup)
    ));
    assert_eq!(fs::read(&backup).unwrap(), before);
    assert_eq!(fs::read(&alias).unwrap(), before);
    assert!(!destination.exists());
}

#[cfg(any(unix, windows))]
#[test]
fn opened_file_guard_rejects_a_late_hardlink_before_permission_changes_or_writes() {
    let directory = TestDirectory::new();
    let outside = TestDirectory::new();
    let original = outside.path().join("original.db");
    fs::write(&original, b"outside file must stay untouched").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&original, fs::Permissions::from_mode(0o644)).unwrap();
    }
    let leaf = directory.path().join("owned.db");
    let result = crate::files::private_file_before_open(&leaf, false, || {
        // Add the link after check_path has passed. Only the validation of
        // the actual opened file can catch this change before Unix chmod.
        fs::hard_link(&original, &leaf).unwrap();
    });

    assert!(matches!(result, Err(StorageError::UnsafeLocation)));
    assert_eq!(
        fs::read(&original).unwrap(),
        b"outside file must stay untouched"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&original).unwrap().permissions().mode() & 0o777,
            0o644
        );
    }
}

#[cfg(unix)]
#[test]
fn unix_database_and_backup_permissions_are_private() {
    use std::os::unix::fs::PermissionsExt;
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let backup = database.create_backup().unwrap();
    assert_eq!(
        fs::metadata(directory.path().join("storage"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    for path in [directory.database(), backup] {
        assert_eq!(
            fs::metadata(path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
}

#[test]
fn killed_migration_recovers_the_original_committed_database() {
    const ENVIRONMENT: &str = "FRUITBOARD_MIGRATION_CRASH_TEST";
    if let Some(directory) = std::env::var_os(ENVIRONMENT) {
        let mut database = Database::open(Path::new(&directory)).unwrap();
        database.create_backup().unwrap();
        // Enough pages to spill dirty pages into the database before COMMIT,
        // requiring a real hot-journal recovery when the process is terminated.
        database
            .connection
            .pragma_update(None, "cache_size", 5)
            .unwrap();
        let migrations = upgraded_migrations(
            "UPDATE app_settings SET startup_view = 'board';
             CREATE TABLE interrupted (id INTEGER PRIMARY KEY, value BLOB);
             WITH RECURSIVE n(x) AS (VALUES(1) UNION ALL SELECT x+1 FROM n WHERE x<100)
             INSERT INTO interrupted SELECT x, zeroblob(4096) FROM n;",
        );
        migrations::apply_observed(&mut database.connection, &migrations, || {
            println!("MIGRATION_READY_TO_TERMINATE");
            std::io::stdout().flush().unwrap();
            loop {
                std::thread::park();
            }
        })
        .unwrap();
        unreachable!();
    }
    let directory = TestDirectory::new();
    {
        let mut database = Database::open(directory.path()).unwrap();
        database.set_startup_view(StartupView::Library).unwrap();
    }
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::killed_migration_recovers_the_original_committed_database",
            "--nocapture",
        ])
        .env(ENVIRONMENT, directory.path())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (send, receive) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if line.unwrap().contains("MIGRATION_READY_TO_TERMINATE") {
                let _ = send.send(());
                break;
            }
        }
    });
    let ready = receive.recv_timeout(Duration::from_secs(30));
    let _ = child.kill();
    let status = child.wait().unwrap();
    reader.join().unwrap();
    ready.expect("child must reach the uncommitted migration");
    assert!(!status.success());
    assert!(
        directory
            .path()
            .join("storage/fruitboard.db-journal")
            .exists()
    );
    let recovered = Database::open(directory.path()).unwrap();
    assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(recovered.startup_view().unwrap(), StartupView::Library);
    migrations::validate_integrity(&recovered.connection).unwrap();
    assert!(
        recovered
            .connection
            .prepare("SELECT * FROM interrupted")
            .is_err()
    );
}

#[test]
fn scan_roots_add_list_remove_and_persist_across_restart() {
    let directory = TestDirectory::new();
    let first_id;
    let second_id;
    {
        let mut database = Database::open(directory.path()).unwrap();
        assert!(database.list_scan_roots().unwrap().is_empty());

        let first = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        let second = database.add_scan_root("Loops", "D:\\Loops").unwrap();
        assert_ne!(first.id, second.id);
        for root in [&first, &second] {
            assert!(root.enabled);
            assert_eq!(root.availability, ScanRootAvailability::Available);
            assert_eq!(root.last_error_code, None);
        }
        first_id = first.id.clone();
        second_id = second.id.clone();

        let listed = database.list_scan_roots().unwrap();
        assert_eq!(
            listed
                .iter()
                .map(|root| root.id.clone())
                .collect::<Vec<_>>(),
            vec![first_id.clone(), second_id.clone()]
        );

        database.remove_scan_root(&first_id).unwrap();
        assert_eq!(database.list_scan_roots().unwrap().len(), 1);
    }
    let database = Database::open(directory.path()).unwrap();
    let listed = database.list_scan_roots().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, second_id);
    assert_eq!(listed[0].display_name, "Loops");
    assert_eq!(listed[0].canonical_path, "D:\\Loops");
}

#[test]
fn scan_roots_reject_duplicates_blank_inputs_and_unknown_removals() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();

    assert!(matches!(
        database.add_scan_root("Again", "C:\\Music\\Projects"),
        Err(StorageError::Conflict)
    ));
    assert!(database.list_scan_roots().unwrap().len() == 1);
    for (name, path) in [("", "C:\\Other"), ("Name", ""), ("", "")] {
        assert!(matches!(
            database.add_scan_root(name, path),
            Err(StorageError::InvalidSchema)
        ));
    }
    assert!(matches!(
        database.remove_scan_root("missing-root-id"),
        Err(StorageError::NotFound)
    ));
    assert!(database.list_scan_roots().unwrap().len() == 1);
}

fn corrupt_scan_root_media_grant_timestamp(database: &Database, root_id: &str, timestamp_ms: i64) {
    database
        .connection
        .execute_batch("PRAGMA ignore_check_constraints = ON")
        .unwrap();
    database
        .connection
        .execute(
            "UPDATE scan_root_media_grant SET granted_at_ms = ?1 WHERE scan_root_id = ?2",
            rusqlite::params![timestamp_ms, root_id],
        )
        .unwrap();
    database
        .connection
        .execute_batch("PRAGMA ignore_check_constraints = OFF")
        .unwrap();
}

#[test]
fn list_scan_roots_refuses_non_positive_media_grant_timestamps() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.grant_scan_root_media_read(&root.id, 1).unwrap();
    corrupt_scan_root_media_grant_timestamp(&database, &root.id, 0);

    assert!(matches!(
        database.list_scan_roots(),
        Err(StorageError::InvalidSchema)
    ));
}

#[test]
fn select_scan_root_refuses_non_positive_media_grant_timestamps() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.grant_scan_root_media_read(&root.id, 1).unwrap();
    corrupt_scan_root_media_grant_timestamp(&database, &root.id, -1);

    assert!(matches!(
        database.set_scan_root_display_name(&root.id, "Renamed"),
        Err(StorageError::InvalidSchema)
    ));
    let stored_name: String = database
        .connection
        .query_row(
            "SELECT display_name FROM scan_root WHERE id = ?1",
            [&root.id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        stored_name, "Projects",
        "the failed read rolls back the edit"
    );
}

#[test]
fn scan_root_schema_enforces_bounds_and_survives_backup_recovery() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    assert!(
        database
            .connection
            .execute(
                "INSERT INTO scan_root
                 (id, display_name, canonical_path, enabled, availability, last_error_code)
                 VALUES ('x', 'Bad', 'C:\\Bad', 2, 'available', NULL)",
                []
            )
            .is_err()
    );
    assert!(
        database
            .connection
            .execute(
                "INSERT INTO scan_root
                 (id, display_name, canonical_path, enabled, availability, last_error_code)
                 VALUES ('y', 'Bad', 'C:\\Bad', 1, 'scanning', NULL)",
                []
            )
            .is_err()
    );
    assert!(
        database
            .connection
            .execute(
                "INSERT INTO scan_root
                 (id, display_name, canonical_path, enabled, availability, last_error_code)
                 VALUES ('z', 'Bad', 'C:\\Music\\Projects', 1, 'available', NULL)",
                []
            )
            .is_err()
    );

    let backup = database.create_backup().unwrap();
    let recovered_directory = TestDirectory::new();
    let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
    let listed = recovered.list_scan_roots().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].display_name, "Projects");
    assert_eq!(listed[0].canonical_path, "C:\\Music\\Projects");
}

#[test]
fn upgrade_from_v1_preserves_preferences_and_starts_empty_roots() {
    let directory = TestDirectory::new();
    {
        let mut fixture =
            Database::open_with_migrations(directory.path(), &MIGRATIONS[..1]).unwrap();
        fixture.set_startup_view(StartupView::Board).unwrap();
    }
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(database.startup_view().unwrap(), StartupView::Board);
    assert!(database.list_scan_roots().unwrap().is_empty());
}

#[test]
fn scan_root_settings_update_atomically_and_persist_across_restart() {
    let directory = TestDirectory::new();
    let root_id;
    {
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        root_id = root.id.clone();

        let renamed = database
            .set_scan_root_display_name(&root_id, "Released Projects")
            .unwrap();
        assert_eq!(renamed.id, root_id);
        assert_eq!(renamed.display_name, "Released Projects");
        assert_eq!(renamed.canonical_path, "C:\\Music\\Projects");

        let disabled = database.set_scan_root_enabled(&root_id, false).unwrap();
        assert!(!disabled.enabled);
        assert_eq!(disabled.display_name, "Released Projects");
        let enabled = database.set_scan_root_enabled(&root_id, true).unwrap();
        assert!(enabled.enabled);
    }
    let database = Database::open(directory.path()).unwrap();
    let listed = database.list_scan_roots().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].display_name, "Released Projects");
    assert!(listed[0].enabled);
}

#[test]
fn scan_root_settings_reject_unknown_ids_and_blank_names() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();

    assert!(matches!(
        database.set_scan_root_display_name("missing-root-id", "Name"),
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        database.set_scan_root_enabled("missing-root-id", false),
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        database.set_scan_root_display_name(&root.id, ""),
        Err(StorageError::InvalidSchema)
    ));

    let unchanged = database.list_scan_roots().unwrap();
    assert_eq!(unchanged.len(), 1);
    assert_eq!(unchanged[0].display_name, "Projects");
    assert!(unchanged[0].enabled);
}

#[test]
fn durable_scan_jobs_coalesce_and_schedule_one_follow_up() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 10).unwrap();

    let first = database
        .enqueue_scan(&root.id, ScanKind::Manual, 20)
        .unwrap();
    assert!(!first.coalesced);
    let lease = database
        .lease_next_scan("session-1", 21, 100)
        .unwrap()
        .unwrap();
    let second = database
        .enqueue_scan(&root.id, ScanKind::Periodic, 21)
        .unwrap();
    assert!(second.coalesced);
    assert!(second.follow_up_requested);
    assert_eq!(first.job_id, second.job_id);
    let third = database
        .enqueue_scan(&root.id, ScanKind::Manual, 22)
        .unwrap();
    assert!(third.coalesced);
    assert!(third.follow_up_requested);
    assert_eq!(third.job_id, first.job_id);

    assert_eq!(lease.job.attempt, 1);
    assert_eq!(
        database
            .finish_scan_run(
                &lease.run.id,
                "session-1",
                &lease.run.lease_token,
                23,
                ScanRunOutcome::Completed,
            )
            .unwrap(),
        ScanRunState::Interrupted
    );

    let finished_run = database.scan_run(&lease.run.id).unwrap();
    assert_eq!(finished_run.state, ScanRunState::Interrupted);
    assert_eq!(finished_run.outcome, Some(ScanRunOutcome::Interrupted));
    assert_eq!(
        finished_run.error_code.as_deref(),
        Some("follow_up_requested")
    );
    let jobs = database.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    assert_eq!(jobs[0].state, ScanJobState::Interrupted);
    assert!(jobs[0].follow_up_requested);
    assert_eq!(jobs[1].state, ScanJobState::Queued);
    assert_eq!(jobs[1].kind, ScanKind::Manual);
    let follow_up = database
        .lease_next_scan("session-1", jobs[1].not_before_ms, 100)
        .unwrap()
        .unwrap();
    assert_eq!(follow_up.job.id, jobs[1].id);
    assert!(follow_up.run.generation > lease.run.generation);
    publish_empty_scan(&mut database, &follow_up, jobs[1].not_before_ms + 1);
    assert_eq!(
        database.scan_run(&follow_up.run.id).unwrap().state,
        ScanRunState::Completed
    );
}

#[test]
fn finish_scan_run_with_error_persists_closed_diagnostics_and_rejects_arbitrary_values() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("diagnostic-session", 1)
        .unwrap();

    let failed_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let failed_lease = database
        .lease_next_scan("diagnostic-session", 3, 100)
        .unwrap()
        .unwrap();
    assert_eq!(
        database
            .finish_scan_run_with_error(
                &failed_lease.run.id,
                "diagnostic-session",
                &failed_lease.run.lease_token,
                4,
                ScanRunOutcome::Failed,
                Some("resource_limit"),
            )
            .unwrap(),
        ScanRunState::Failed
    );
    assert_eq!(
        database
            .scan_run(&failed_lease.run.id)
            .unwrap()
            .error_code
            .as_deref(),
        Some("resource_limit")
    );
    assert_eq!(
        database
            .scan_job(&failed_job.job_id)
            .unwrap()
            .last_error_code
            .as_deref(),
        Some("resource_limit")
    );

    // A diagnostic override cannot alter a successful publication, even when
    // a caller supplies a valid failure diagnostic for compatibility.
    let completed_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 5)
        .unwrap();
    let completed_lease = database
        .lease_next_scan("diagnostic-session", 6, 100)
        .unwrap()
        .unwrap();
    database
        .begin_scan_staging(
            &completed_lease.run.id,
            "diagnostic-session",
            &completed_lease.run.lease_token,
            7,
        )
        .unwrap();
    assert_eq!(
        database
            .finish_scan_run_with_error(
                &completed_lease.run.id,
                "diagnostic-session",
                &completed_lease.run.lease_token,
                8,
                ScanRunOutcome::Completed,
                Some("resource_limit"),
            )
            .unwrap(),
        ScanRunState::Completed
    );
    assert_eq!(
        database
            .scan_run(&completed_lease.run.id)
            .unwrap()
            .error_code,
        None
    );
    assert_eq!(
        database
            .scan_job(&completed_job.job_id)
            .unwrap()
            .last_error_code,
        None
    );

    let invalid_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 9)
        .unwrap();
    let invalid_lease = database
        .lease_next_scan("diagnostic-session", 10, 100)
        .unwrap()
        .unwrap();
    assert!(matches!(
        database.finish_scan_run_with_error(
            &invalid_lease.run.id,
            "diagnostic-session",
            &invalid_lease.run.lease_token,
            11,
            ScanRunOutcome::Failed,
            Some("native error: C:\\private\\project.flp"),
        ),
        Err(StorageError::InvalidSchema)
    ));
    let untouched_run = database.scan_run(&invalid_lease.run.id).unwrap();
    assert_eq!(untouched_run.state, ScanRunState::Running);
    assert_eq!(untouched_run.error_code, None);
    let untouched_job = database.scan_job(&invalid_job.job_id).unwrap();
    assert_eq!(untouched_job.state, ScanJobState::Running);
    assert_eq!(untouched_job.last_error_code, None);
}

#[test]
fn finish_scan_run_with_error_keeps_cancellation_follow_up_and_stale_fences_authoritative() {
    let cancellation_directory = TestDirectory::new();
    let mut cancellation_db = Database::open(cancellation_directory.path()).unwrap();
    let cancellation_root = cancellation_db
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    cancellation_db
        .begin_scan_session("cancellation-session", 1)
        .unwrap();
    cancellation_db
        .enqueue_scan(&cancellation_root.id, ScanKind::Manual, 2)
        .unwrap();
    let cancellation_lease = cancellation_db
        .lease_next_scan("cancellation-session", 3, 100)
        .unwrap()
        .unwrap();
    cancellation_db
        .request_scan_cancellation(&cancellation_lease.run.id, 4)
        .unwrap();
    assert_eq!(
        cancellation_db
            .finish_scan_run_with_error(
                &cancellation_lease.run.id,
                "cancellation-session",
                &cancellation_lease.run.lease_token,
                5,
                ScanRunOutcome::Failed,
                Some("resource_limit"),
            )
            .unwrap(),
        ScanRunState::Cancelled
    );
    assert_eq!(
        cancellation_db
            .scan_run(&cancellation_lease.run.id)
            .unwrap()
            .error_code
            .as_deref(),
        Some("cancelled")
    );
    assert_eq!(
        cancellation_db
            .scan_job(&cancellation_lease.job.id)
            .unwrap()
            .last_error_code
            .as_deref(),
        Some("cancelled")
    );

    let follow_up_directory = TestDirectory::new();
    let mut follow_up_db = Database::open(follow_up_directory.path()).unwrap();
    let follow_up_root = follow_up_db
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    follow_up_db
        .begin_scan_session("follow-up-session", 1)
        .unwrap();
    follow_up_db
        .enqueue_scan(&follow_up_root.id, ScanKind::Manual, 2)
        .unwrap();
    let follow_up_lease = follow_up_db
        .lease_next_scan("follow-up-session", 3, 100)
        .unwrap()
        .unwrap();
    follow_up_db
        .enqueue_scan(&follow_up_root.id, ScanKind::Periodic, 4)
        .unwrap();
    assert_eq!(
        follow_up_db
            .finish_scan_run_with_error(
                &follow_up_lease.run.id,
                "follow-up-session",
                &follow_up_lease.run.lease_token,
                5,
                ScanRunOutcome::Failed,
                Some("resource_limit"),
            )
            .unwrap(),
        ScanRunState::Interrupted
    );
    assert_eq!(
        follow_up_db
            .scan_run(&follow_up_lease.run.id)
            .unwrap()
            .error_code
            .as_deref(),
        Some("follow_up_requested")
    );
    assert_eq!(
        follow_up_db
            .scan_job(&follow_up_lease.job.id)
            .unwrap()
            .last_error_code
            .as_deref(),
        Some("follow_up_requested")
    );
    assert_eq!(follow_up_db.list_scan_jobs().unwrap().len(), 2);

    let stale_directory = TestDirectory::new();
    let mut stale_db = Database::open(stale_directory.path()).unwrap();
    let stale_root = stale_db
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    stale_db.begin_scan_session("stale-session", 1).unwrap();
    stale_db
        .enqueue_scan(&stale_root.id, ScanKind::Manual, 2)
        .unwrap();
    let stale_lease = stale_db
        .lease_next_scan("stale-session", 3, 100)
        .unwrap()
        .unwrap();
    assert!(matches!(
        stale_db.finish_scan_run_with_error(
            &stale_lease.run.id,
            "stale-session",
            "stale-token",
            4,
            ScanRunOutcome::Failed,
            Some("resource_limit"),
        ),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        stale_db.scan_run(&stale_lease.run.id).unwrap().state,
        ScanRunState::Running
    );
    assert_eq!(
        stale_db.scan_run(&stale_lease.run.id).unwrap().error_code,
        None
    );
    assert_eq!(
        stale_db
            .scan_job(&stale_lease.job.id)
            .unwrap()
            .last_error_code,
        None
    );

    // An expired lease is fenced just as strictly as a replaced token: the
    // late diagnostic cannot terminally write the run or publish a stage.
    assert!(matches!(
        stale_db.finish_scan_run_with_error(
            &stale_lease.run.id,
            "stale-session",
            &stale_lease.run.lease_token,
            104,
            ScanRunOutcome::Failed,
            Some("resource_limit"),
        ),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        stale_db.scan_run(&stale_lease.run.id).unwrap().state,
        ScanRunState::Running
    );
    assert_eq!(
        stale_db.scan_run(&stale_lease.run.id).unwrap().error_code,
        None
    );

    stale_db
        .set_scan_root_enabled_at(&stale_root.id, false, 105)
        .unwrap();
    assert!(matches!(
        stale_db.finish_scan_run_with_error(
            &stale_lease.run.id,
            "stale-session",
            &stale_lease.run.lease_token,
            106,
            ScanRunOutcome::Failed,
            Some("resource_limit"),
        ),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        stale_db
            .scan_run(&stale_lease.run.id)
            .unwrap()
            .error_code
            .as_deref(),
        Some("root_invalidated")
    );
    assert_eq!(
        stale_db
            .scan_job(&stale_lease.job.id)
            .unwrap()
            .last_error_code
            .as_deref(),
        Some("root_invalidated")
    );
    assert!(
        stale_db
            .list_published_locations(&stale_root.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn execution_finish_transition_matrix_covers_outcomes_followups_and_cancellation() {
    #[derive(Clone, Copy)]
    struct FinishCase {
        name: &'static str,
        outcome: ScanRunOutcome,
        follow_up: bool,
        durable_cancellation: bool,
    }

    // Cross every finish outcome with the two invalidation sources and the
    // presence of a coalesced follow-up. The budget loop below runs this
    // complete matrix once with remaining budget and once at the boundary.
    let cases = [
        FinishCase {
            name: "completed_plain",
            outcome: ScanRunOutcome::Completed,
            follow_up: false,
            durable_cancellation: false,
        },
        FinishCase {
            name: "completed_follow_up",
            outcome: ScanRunOutcome::Completed,
            follow_up: true,
            durable_cancellation: false,
        },
        FinishCase {
            name: "failed_plain",
            outcome: ScanRunOutcome::Failed,
            follow_up: false,
            durable_cancellation: false,
        },
        FinishCase {
            name: "failed_follow_up",
            outcome: ScanRunOutcome::Failed,
            follow_up: true,
            durable_cancellation: false,
        },
        FinishCase {
            name: "cancelled_plain",
            outcome: ScanRunOutcome::Cancelled,
            follow_up: false,
            durable_cancellation: false,
        },
        FinishCase {
            name: "cancelled_follow_up",
            outcome: ScanRunOutcome::Cancelled,
            follow_up: true,
            durable_cancellation: false,
        },
        FinishCase {
            name: "interrupted_plain",
            outcome: ScanRunOutcome::Interrupted,
            follow_up: false,
            durable_cancellation: false,
        },
        FinishCase {
            name: "interrupted_follow_up",
            outcome: ScanRunOutcome::Interrupted,
            follow_up: true,
            durable_cancellation: false,
        },
        FinishCase {
            name: "durable_cancel_completed_plain",
            outcome: ScanRunOutcome::Completed,
            follow_up: false,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_completed_follow_up",
            outcome: ScanRunOutcome::Completed,
            follow_up: true,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_failed_plain",
            outcome: ScanRunOutcome::Failed,
            follow_up: false,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_failed_follow_up",
            outcome: ScanRunOutcome::Failed,
            follow_up: true,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_cancelled_plain",
            outcome: ScanRunOutcome::Cancelled,
            follow_up: false,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_cancelled_follow_up",
            outcome: ScanRunOutcome::Cancelled,
            follow_up: true,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_interrupted_plain",
            outcome: ScanRunOutcome::Interrupted,
            follow_up: false,
            durable_cancellation: true,
        },
        FinishCase {
            name: "durable_cancel_interrupted_follow_up",
            outcome: ScanRunOutcome::Interrupted,
            follow_up: true,
            durable_cancellation: true,
        },
    ];

    for case in cases {
        for (budget_index, max_attempts) in [DEFAULT_SCAN_MAX_ATTEMPTS, 1].into_iter().enumerate() {
            let directory = TestDirectory::new();
            let mut database = Database::open(directory.path()).unwrap();
            let root = database
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            database
                .begin_scan_session("finish-matrix-session", 1)
                .unwrap();
            let queued_at = 2;
            let job_id = database
                .enqueue_scan(&root.id, ScanKind::Manual, queued_at)
                .unwrap()
                .job_id;
            if max_attempts != DEFAULT_SCAN_MAX_ATTEMPTS {
                database
                    .connection
                    .execute(
                        "UPDATE scan_job SET max_attempts = ?1 WHERE id = ?2",
                        rusqlite::params![max_attempts, &job_id],
                    )
                    .unwrap();
            }
            let lease = database
                .lease_next_scan("finish-matrix-session", 3, 100)
                .unwrap()
                .unwrap();
            if case.follow_up {
                assert!(
                    database
                        .enqueue_scan(&root.id, ScanKind::Periodic, 4)
                        .unwrap()
                        .coalesced,
                    "{} budget {budget_index} must coalesce",
                    case.name
                );
            }
            if case.durable_cancellation {
                database
                    .request_scan_cancellation(&lease.run.id, 5)
                    .unwrap();
            }

            // A cancellation request clears the pending follow-up, so a
            // follow-up still set at finish is newer than the last durable
            // cancellation and supersedes it: the attempt ends interrupted
            // and a fresh successor is queued. The setup requests the durable
            // cancellation after the trigger, so those cases have their
            // follow-up cleared and the cancellation wins.
            let follow_up_invalidates = case.follow_up && !case.durable_cancellation;
            let cancellation_wins = !follow_up_invalidates
                && (case.durable_cancellation || case.outcome == ScanRunOutcome::Cancelled);
            let expected_outcome = if follow_up_invalidates {
                ScanRunOutcome::Interrupted
            } else if cancellation_wins {
                ScanRunOutcome::Cancelled
            } else {
                case.outcome
            };
            let expected_state = match expected_outcome {
                ScanRunOutcome::Completed => ScanRunState::Completed,
                ScanRunOutcome::Failed => ScanRunState::Failed,
                ScanRunOutcome::Cancelled => ScanRunState::Cancelled,
                ScanRunOutcome::Interrupted => ScanRunState::Interrupted,
            };
            let expected_job_state = match expected_state {
                ScanRunState::Completed => ScanJobState::Completed,
                ScanRunState::Failed => ScanJobState::Failed,
                ScanRunState::Cancelled => ScanJobState::Cancelled,
                ScanRunState::Interrupted => ScanJobState::Interrupted,
                ScanRunState::Running => ScanJobState::Running,
            };
            assert_eq!(
                if expected_outcome == ScanRunOutcome::Completed {
                    publish_empty_scan(&mut database, &lease, 6);
                    ScanRunState::Completed
                } else {
                    database
                        .finish_scan_run(
                            &lease.run.id,
                            "finish-matrix-session",
                            &lease.run.lease_token,
                            6,
                            case.outcome,
                        )
                        .unwrap()
                },
                expected_state,
                "{} budget {budget_index}",
                case.name
            );

            let run = database.scan_run(&lease.run.id).unwrap();
            assert_eq!(run.state, expected_state);
            assert_eq!(run.outcome, Some(expected_outcome));
            assert_eq!(run.attempt, 1);
            assert_eq!(run.retry_chain_id, lease.job.retry_chain_id);
            assert_eq!(run.cancellation_requested, cancellation_wins);
            let jobs = database.list_scan_jobs().unwrap();
            let queued_jobs = jobs
                .iter()
                .filter(|job| job.state == ScanJobState::Queued)
                .collect::<Vec<_>>();
            assert_eq!(
                jobs.len(),
                if follow_up_invalidates { 2 } else { 1 },
                "{} budget {budget_index} total jobs",
                case.name
            );
            assert_eq!(
                queued_jobs.len(),
                usize::from(follow_up_invalidates),
                "{} budget {budget_index} queued jobs",
                case.name
            );
            let original = database.scan_job(&job_id).unwrap();
            assert_eq!(original.state, expected_job_state);
            assert_eq!(original.retry_chain_id, lease.job.retry_chain_id);
            assert_eq!(original.attempt, 1);
            assert_eq!(original.not_before_ms, queued_at);
            assert_eq!(original.cancellation_requested, cancellation_wins);

            if follow_up_invalidates {
                let follow_up = queued_jobs[0];
                assert_ne!(follow_up.id, job_id);
                assert_ne!(follow_up.retry_chain_id, lease.job.retry_chain_id);
                assert_eq!(follow_up.attempt, 0);
                assert_eq!(follow_up.not_before_ms, 6);
                let resumed = database
                    .lease_next_scan("finish-matrix-session", follow_up.not_before_ms, 100)
                    .unwrap()
                    .unwrap();
                assert_eq!(resumed.job.id, follow_up.id);
                assert_eq!(resumed.job.attempt, 1);
                assert!(resumed.run.generation > lease.run.generation);
                publish_empty_scan(&mut database, &resumed, 7);
                assert_eq!(
                    database.scan_run(&resumed.run.id).unwrap().state,
                    ScanRunState::Completed
                );
            }
        }
    }
}

#[test]
fn pending_follow_up_supersedes_a_worker_cancellation_across_restart_and_backup_recovery() {
    let source_directory = TestDirectory::new();
    let (backup, root_id, run_id, job_id, chain, successor_id, successor_chain) = {
        let mut database = Database::open(source_directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let job_id = job.job_id.clone();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Periodic, 4)
            .unwrap();
        // The worker reports its local cancellation, but the durable trigger
        // was never cleared by a cancellation request and is therefore the
        // newer instruction: the attempt ends interrupted and the successor
        // is scheduled instead of being dropped.
        assert_eq!(
            database
                .finish_scan_run(
                    &lease.run.id,
                    "session-1",
                    &lease.run.lease_token,
                    5,
                    ScanRunOutcome::Cancelled,
                )
                .unwrap(),
            ScanRunState::Interrupted
        );
        let run = database.scan_run(&lease.run.id).unwrap();
        assert_eq!(run.outcome, Some(ScanRunOutcome::Interrupted));
        assert_eq!(run.error_code.as_deref(), Some("follow_up_requested"));
        assert!(!run.cancellation_requested);
        let job = database.scan_job(&job_id).unwrap();
        assert_eq!(job.state, ScanJobState::Interrupted);
        assert!(!job.cancellation_requested);
        let jobs = database.list_scan_jobs().unwrap();
        assert_eq!(jobs.len(), 2, "the trigger starts exactly one successor");
        let successor = jobs
            .iter()
            .find(|candidate| candidate.id != job_id)
            .expect("successor job");
        assert_eq!(successor.state, ScanJobState::Queued);
        assert_eq!(successor.attempt, 0, "the successor starts a fresh chain");
        assert_ne!(successor.retry_chain_id, job.retry_chain_id);
        (
            database.create_backup().unwrap(),
            root.id,
            run.id,
            job_id,
            job.retry_chain_id,
            successor.id.clone(),
            successor.retry_chain_id.clone(),
        )
    };

    // Restart: the superseded attempt stays terminally interrupted; the
    // successor is the only continuation and recovery does not duplicate it.
    let mut restarted = Database::open(source_directory.path()).unwrap();
    restarted.begin_scan_session("session-2", 6).unwrap();
    let jobs = restarted.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2, "restart never revives the interrupted chain");
    let superseded = restarted.scan_job(&job_id).unwrap();
    assert_eq!(superseded.state, ScanJobState::Interrupted);
    assert_eq!(superseded.retry_chain_id, chain);
    assert_eq!(
        restarted.scan_run(&run_id).unwrap().state,
        ScanRunState::Interrupted
    );
    assert_eq!(
        restarted.scan_job(&successor_id).unwrap().state,
        ScanJobState::Queued
    );
    assert_eq!(
        restarted.scan_job(&successor_id).unwrap().retry_chain_id,
        successor_chain
    );
    let resumed = restarted
        .lease_next_scan("session-2", 6, 100)
        .unwrap()
        .unwrap();
    assert_eq!(resumed.job.id, successor_id);
    assert_eq!(resumed.root.id, root_id);

    // Backup recovery preserves exactly the same split.
    let destination = TestDirectory::new();
    let mut recovered = Database::recover_to(&backup, destination.path()).unwrap();
    recovered
        .begin_scan_session("recovered-session", wall_clock_ms())
        .unwrap();
    assert_eq!(recovered.list_scan_jobs().unwrap().len(), 2);
    assert_eq!(
        recovered.scan_job(&job_id).unwrap().state,
        ScanJobState::Interrupted
    );
    assert_eq!(
        recovered.scan_job(&successor_id).unwrap().state,
        ScanJobState::Queued
    );
    assert_eq!(
        recovered.scan_run(&run_id).unwrap().state,
        ScanRunState::Interrupted
    );
}

#[test]
fn exhausted_worker_failure_chain_is_not_recovered_by_diagnostic() {
    let directory = TestDirectory::new();
    let (root_id, job_id, run_id, chain) = {
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        let job_id = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap()
            .job_id;
        database
            .connection
            .execute(
                "UPDATE scan_job SET max_attempts = 1 WHERE id = ?1",
                [&job_id],
            )
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        assert_eq!(lease.job.attempt, 1);
        database
            .finish_scan_run(
                &lease.run.id,
                "session-1",
                &lease.run.lease_token,
                4,
                ScanRunOutcome::Failed,
            )
            .unwrap();
        let job = database.scan_job(&job_id).unwrap();
        assert_eq!(job.state, ScanJobState::Failed);
        assert_eq!(job.attempt, 1);
        assert_eq!(job.max_attempts, 1);
        assert_eq!(job.last_error_code.as_deref(), Some("worker_failed"));
        (root.id, job.id, lease.run.id, job.retry_chain_id)
    };

    let mut database = Database::open(directory.path()).unwrap();
    database.begin_scan_session("session-2", 5).unwrap();
    let jobs = database.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 1);
    let exhausted = database.scan_job(&job_id).unwrap();
    assert_eq!(exhausted.state, ScanJobState::Failed);
    assert_eq!(exhausted.retry_chain_id, chain);
    assert_eq!(exhausted.attempt, 1);
    assert_eq!(exhausted.max_attempts, 1);
    assert_eq!(exhausted.last_error_code.as_deref(), Some("worker_failed"));
    assert!(
        database
            .lease_next_scan("session-2", 5, 100)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        database.scan_run(&run_id).unwrap().state,
        ScanRunState::Failed
    );
    let explicit = database
        .enqueue_scan(&root_id, ScanKind::Manual, 6)
        .unwrap();
    assert!(!explicit.coalesced);
    assert_ne!(explicit.job_id, job_id);
    let explicit_lease = database
        .lease_next_scan("session-2", 6, 100)
        .unwrap()
        .unwrap();
    assert_eq!(explicit_lease.job.id, explicit.job_id);
    assert_eq!(explicit_lease.job.attempt, 1);
    assert_ne!(explicit_lease.job.retry_chain_id, chain);
}

#[test]
fn execution_recovery_transition_matrix_covers_restart_and_backup() {
    #[derive(Clone, Copy)]
    enum RecoveryPath {
        Restart,
        Backup,
    }

    #[derive(Clone, Copy)]
    struct RecoveryCase {
        name: &'static str,
        path: RecoveryPath,
        max_attempts: i64,
    }

    // An active attempt is recovered through both durable boundaries, with a
    // remaining budget and at the exhausted boundary. Recovery must preserve
    // one chain and its current attempt rather than creating a fresh request.
    let cases = [
        RecoveryCase {
            name: "restart_remaining_budget",
            path: RecoveryPath::Restart,
            max_attempts: DEFAULT_SCAN_MAX_ATTEMPTS,
        },
        RecoveryCase {
            name: "restart_exhausted_budget",
            path: RecoveryPath::Restart,
            max_attempts: 1,
        },
        RecoveryCase {
            name: "backup_remaining_budget",
            path: RecoveryPath::Backup,
            max_attempts: DEFAULT_SCAN_MAX_ATTEMPTS,
        },
        RecoveryCase {
            name: "backup_exhausted_budget",
            path: RecoveryPath::Backup,
            max_attempts: 1,
        },
    ];

    for case in cases {
        let source_directory = TestDirectory::new();
        let (backup, run_id, job_id, chain, first_generation) = {
            let mut database = Database::open(source_directory.path()).unwrap();
            let root = database
                .add_scan_root("Projects", "C:\\Music\\Projects")
                .unwrap();
            database.begin_scan_session("source-session", 1).unwrap();
            let job_id = database
                .enqueue_scan(&root.id, ScanKind::Manual, 2)
                .unwrap()
                .job_id;
            if case.max_attempts != DEFAULT_SCAN_MAX_ATTEMPTS {
                database
                    .connection
                    .execute(
                        "UPDATE scan_job SET max_attempts = ?1 WHERE id = ?2",
                        rusqlite::params![case.max_attempts, &job_id],
                    )
                    .unwrap();
            }
            let lease = database
                .lease_next_scan("source-session", 3, 100)
                .unwrap()
                .unwrap();
            let backup = match case.path {
                RecoveryPath::Restart => None,
                RecoveryPath::Backup => Some(database.create_backup().unwrap()),
            };
            (
                backup,
                lease.run.id,
                job_id,
                lease.job.retry_chain_id,
                lease.run.generation,
            )
        };

        let destination_directory = match case.path {
            RecoveryPath::Restart => None,
            RecoveryPath::Backup => Some(TestDirectory::new()),
        };
        let (mut database, backup_before, backup_after) = match case.path {
            RecoveryPath::Restart => (Database::open(source_directory.path()).unwrap(), None, None),
            RecoveryPath::Backup => {
                let before = wall_clock_ms();
                let database = Database::recover_to(
                    backup.as_ref().unwrap(),
                    destination_directory.as_ref().unwrap().path(),
                )
                .unwrap();
                let after = wall_clock_ms();
                (database, Some(before), Some(after))
            }
        };
        let session_now = match case.path {
            RecoveryPath::Restart => 20,
            RecoveryPath::Backup => wall_clock_ms(),
        };
        database
            .begin_scan_session("recovery-matrix-session", session_now)
            .unwrap();

        let run = database.scan_run(&run_id).unwrap();
        assert_eq!(
            run.state,
            ScanRunState::Interrupted,
            "{} run state",
            case.name
        );
        assert_eq!(run.outcome, Some(ScanRunOutcome::Interrupted));
        assert_eq!(run.retry_chain_id, chain);
        assert_eq!(run.attempt, 1);
        let jobs = database.list_scan_jobs().unwrap();
        let queued_jobs = jobs
            .iter()
            .filter(|job| job.state == ScanJobState::Queued)
            .collect::<Vec<_>>();
        let expected_requeued = case.max_attempts > 1;
        assert_eq!(jobs.len(), 1, "{} total jobs", case.name);
        assert_eq!(
            queued_jobs.len(),
            usize::from(expected_requeued),
            "{} queued jobs",
            case.name
        );
        let recovered_job = database.scan_job(&job_id).unwrap();
        assert_eq!(recovered_job.retry_chain_id, chain);
        assert_eq!(recovered_job.attempt, 1);
        assert_eq!(recovered_job.max_attempts, case.max_attempts);

        if expected_requeued {
            assert_eq!(recovered_job.state, ScanJobState::Queued);
            if let RecoveryPath::Restart = case.path {
                assert_eq!(recovered_job.not_before_ms, session_now + 1_000);
            }
            if let (RecoveryPath::Backup, Some(before), Some(after)) =
                (case.path, backup_before, backup_after)
            {
                assert!(recovered_job.not_before_ms >= before + 1_000);
                assert!(recovered_job.not_before_ms <= after + 1_000);
            }
            assert!(
                database
                    .lease_next_scan(
                        "recovery-matrix-session",
                        recovered_job.not_before_ms - 1,
                        100,
                    )
                    .unwrap()
                    .is_none(),
                "{} must wait for its persisted eligibility time",
                case.name
            );
            let resumed = database
                .lease_next_scan("recovery-matrix-session", recovered_job.not_before_ms, 100)
                .unwrap()
                .unwrap();
            assert_eq!(resumed.job.id, job_id);
            assert_eq!(resumed.job.retry_chain_id, chain);
            assert_eq!(resumed.job.attempt, 2);
            assert!(resumed.run.generation > first_generation);
        } else {
            assert_eq!(recovered_job.state, ScanJobState::Failed);
            assert_eq!(
                recovered_job.last_error_code.as_deref(),
                Some("retry_exhausted")
            );
            assert!(
                database
                    .lease_next_scan("recovery-matrix-session", session_now, 100)
                    .unwrap()
                    .is_none(),
                "{} must not create implicit work",
                case.name
            );
        }
    }
}

#[test]
fn durable_lease_policy_starts_with_one_global_worker() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let first = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    let second = database.add_scan_root("Loops", "C:\\Music\\Loops").unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .enqueue_scan(&first.id, ScanKind::Manual, 2)
        .unwrap();
    database
        .enqueue_scan(&second.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    assert!(
        database
            .lease_next_scan("session-1", 4, 100)
            .unwrap()
            .is_none()
    );
    publish_empty_scan(&mut database, &lease, 5);
    let next = database
        .lease_next_scan("session-1", 6, 100)
        .unwrap()
        .unwrap();
    assert_eq!(next.root.id, second.id);
}

#[test]
fn failed_attempt_can_be_explicitly_retried_with_a_fresh_run() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    let job_id = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap()
        .job_id;
    let first = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    let chain = first.job.retry_chain_id.clone();
    assert_eq!(
        database
            .finish_scan_run(
                &first.run.id,
                "session-1",
                &first.run.lease_token,
                4,
                ScanRunOutcome::Failed,
            )
            .unwrap(),
        ScanRunState::Failed
    );
    assert!(database.retry_failed_scan_job(&job_id, 5).unwrap());
    let second = database
        .lease_next_scan("session-1", 6, 100)
        .unwrap()
        .unwrap();
    assert_ne!(first.run.id, second.run.id);
    assert_eq!(second.job.retry_chain_id, chain);
    assert_eq!(second.job.attempt, 2);
    assert!(second.run.generation > first.run.generation);
    publish_empty_scan(&mut database, &second, 7);
    assert_eq!(
        database.scan_run(&second.run.id).unwrap().state,
        ScanRunState::Completed
    );
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 8)
        .unwrap();
    let third = database
        .lease_next_scan("session-1", 9, 100)
        .unwrap()
        .unwrap();
    assert_eq!(third.job.attempt, 1);
    assert!(third.run.generation > second.run.generation);
    publish_empty_scan(&mut database, &third, 10);
    assert_eq!(
        database.scan_run(&third.run.id).unwrap().state,
        ScanRunState::Completed
    );
}

#[test]
fn expired_and_restarted_workers_are_fenced_and_retry_attempts_persist() {
    let directory = TestDirectory::new();
    let root = {
        let mut database = Database::open(directory.path()).unwrap();
        database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap()
    };
    let (first_run_id, first_token, first_job_id) = {
        let mut database = Database::open(directory.path()).unwrap();
        database.begin_scan_session("session-1", 10).unwrap();
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 11)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 12, 3)
            .unwrap()
            .unwrap();
        (lease.run.id, lease.run.lease_token, job.job_id)
    };
    {
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.reap_expired_scan_leases(15).unwrap(), 1);
        assert_eq!(
            database.scan_run(&first_run_id).unwrap().state,
            ScanRunState::Interrupted
        );
        assert!(matches!(
            database.finish_scan_run(
                &first_run_id,
                "session-1",
                &first_token,
                16,
                ScanRunOutcome::Completed,
            ),
            Err(StorageError::Conflict)
        ));
        assert_eq!(database.scan_job(&first_job_id).unwrap().attempt, 1);
    }
    {
        let mut database = Database::open(directory.path()).unwrap();
        database.begin_scan_session("session-2", 20).unwrap();
        let lease = database
            .lease_next_scan("session-2", 1_020, 3)
            .unwrap()
            .unwrap();
        assert_eq!(lease.job.id, first_job_id);
        assert_eq!(lease.job.attempt, 2);
        assert_eq!(database.scan_job(&first_job_id).unwrap().attempt, 2);
    }
}

#[test]
fn retry_budget_is_exhausted_without_resetting_after_reopen() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    let job_id = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap()
        .job_id;

    let first = database
        .lease_next_scan("session-1", 3, 1)
        .unwrap()
        .unwrap();
    assert_eq!(first.job.attempt, 1);
    database.reap_expired_scan_leases(4).unwrap();
    let second = database
        .lease_next_scan("session-1", 1_004, 1)
        .unwrap()
        .unwrap();
    assert_eq!(second.job.attempt, 2);
    database.reap_expired_scan_leases(1_005).unwrap();
    let third = database
        .lease_next_scan("session-1", 3_005, 1)
        .unwrap()
        .unwrap();
    assert_eq!(third.job.attempt, 3);
    database.reap_expired_scan_leases(3_006).unwrap();
    let fourth = database
        .lease_next_scan("session-1", 7_006, 1)
        .unwrap()
        .unwrap();
    assert_eq!(fourth.job.attempt, 4);
    database.reap_expired_scan_leases(7_007).unwrap();
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert!(!database.retry_failed_scan_job(&job_id, 3_007).unwrap());
    drop(database);

    let database = Database::open(directory.path()).unwrap();
    let job = database.scan_job(&job_id).unwrap();
    assert_eq!(job.attempt, 4);
    assert_eq!(job.max_attempts, DEFAULT_SCAN_MAX_ATTEMPTS);
    assert_eq!(job.state, ScanJobState::Failed);
}

#[test]
fn restart_requeues_the_interrupted_attempt_without_resetting_its_chain() {
    let directory = TestDirectory::new();
    let root = {
        let mut database = Database::open(directory.path()).unwrap();
        database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap()
    };
    let (run_id, token, job_id, chain, first_generation) = {
        let mut database = Database::open(directory.path()).unwrap();
        database.begin_scan_session("session-a", 10).unwrap();
        let lease = database.lease_next_scan("session-a", 11, 100).unwrap();
        // No job was explicitly queued, so the first session has no work.
        assert!(lease.is_none());
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 12)
            .unwrap();
        let lease = database
            .lease_next_scan("session-a", 13, 100)
            .unwrap()
            .unwrap();
        assert_eq!(lease.job.id, job.job_id);
        (
            lease.run.id,
            lease.run.lease_token,
            job.job_id,
            lease.job.retry_chain_id,
            lease.run.generation,
        )
    };

    let mut database = Database::open(directory.path()).unwrap();
    database.begin_scan_session("session-b", 20).unwrap();
    assert_eq!(
        database.scan_run(&run_id).unwrap().state,
        ScanRunState::Interrupted
    );
    assert!(matches!(
        database.finish_scan_run(&run_id, "session-a", &token, 21, ScanRunOutcome::Completed,),
        Err(StorageError::Conflict)
    ));
    let requeued = database.scan_job(&job_id).unwrap();
    assert_eq!(requeued.state, ScanJobState::Queued);
    assert_eq!(requeued.retry_chain_id, chain);
    assert_eq!(requeued.attempt, 1);
    assert_eq!(requeued.not_before_ms, 1_020);
    let recovery = database
        .lease_next_scan("session-b", 1_020, 100)
        .unwrap()
        .unwrap();
    assert_eq!(recovery.job.id, job_id);
    assert_eq!(recovery.job.kind, ScanKind::Manual);
    assert_eq!(recovery.job.retry_chain_id, chain);
    assert_eq!(recovery.job.attempt, 2);
    assert!(recovery.run.generation > first_generation);
    assert_eq!(recovery.root.id, root.id);
}

#[test]
fn restart_adds_recovery_only_for_roots_without_eligible_work() {
    let directory = TestDirectory::new();
    let (active_root, active_job) = {
        let mut database = Database::open(directory.path()).unwrap();
        let active_root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        let _idle_root = database.add_scan_root("Loops", "C:\\Music\\Loops").unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        let active_job = database
            .enqueue_scan(&active_root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        assert_eq!(lease.root.id, active_root.id);
        (active_root, active_job)
    };

    let mut database = Database::open(directory.path()).unwrap();
    database.begin_scan_session("session-2", 20).unwrap();
    let jobs = database.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    let active = database.scan_job(&active_job.job_id).unwrap();
    assert_eq!(active.state, ScanJobState::Queued);
    assert_eq!(active.kind, ScanKind::Manual);
    let recovery = jobs.iter().find(|job| job.id != active_job.job_id).unwrap();
    assert_eq!(
        recovery.scan_root_id,
        database.list_scan_roots().unwrap()[1].id
    );
    assert_eq!(recovery.kind, ScanKind::Recovery);
    assert_eq!(recovery.state, ScanJobState::Queued);
    assert_eq!(active.scan_root_id, active_root.id);
}

#[test]
fn restart_leaves_interrupted_drive_virtual_job_failed_until_explicit_retry() {
    let directory = TestDirectory::new();
    let (root_id, job_id, run_id) = {
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root_with_mode(
                "Drive",
                "G:\\My Drive\\Projects",
                ScanRootMode::DriveVirtual,
            )
            .unwrap();
        database.begin_scan_session("drive-session-1", 1).unwrap();
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("drive-session-1", 3, 100)
            .unwrap()
            .unwrap();
        (root.id, job.job_id, lease.run.id)
    };

    let mut database = Database::open(directory.path()).unwrap();
    database.begin_scan_session("drive-session-2", 20).unwrap();
    assert_eq!(
        database.scan_run(&run_id).unwrap().state,
        ScanRunState::Interrupted
    );
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert_eq!(
        database
            .list_scan_jobs()
            .unwrap()
            .iter()
            .filter(|job| job.scan_root_id == root_id)
            .count(),
        1,
        "restart must not create an implicit recovery job for DriveVirtual"
    );
    assert!(database.retry_failed_scan_job(&job_id, 21).unwrap());
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Queued
    );
}

#[test]
fn expired_drive_virtual_lease_fails_without_automatic_requeue() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root_with_mode(
            "Drive",
            "G:\\My Drive\\Projects",
            ScanRootMode::DriveVirtual,
        )
        .unwrap();
    database
        .begin_scan_session("drive-lease-session", 1)
        .unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("drive-lease-session", 3, 100)
        .unwrap()
        .unwrap();

    assert_eq!(database.reap_expired_scan_leases(103).unwrap(), 1);
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert!(database.retry_failed_scan_job(&job.job_id, 104).unwrap());
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Queued
    );
    assert_eq!(
        database.scan_run(&lease.run.id).unwrap().state,
        ScanRunState::Interrupted
    );
}

#[test]
fn repeated_active_restarts_exhaust_one_persisted_retry_chain() {
    let directory = TestDirectory::new();
    let (root_id, job_id, mut previous_run_id, mut previous_token, chain, mut previous_generation) = {
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        (
            root.id,
            job.job_id,
            lease.run.id,
            lease.run.lease_token,
            lease.job.retry_chain_id,
            lease.run.generation,
        )
    };

    let mut restart_at = 10;
    for session_number in 2..=4 {
        let session_id = format!("session-{session_number}");
        let mut database = Database::open(directory.path()).unwrap();
        database
            .begin_scan_session(&session_id, restart_at)
            .unwrap();
        assert_eq!(
            database.scan_run(&previous_run_id).unwrap().state,
            ScanRunState::Interrupted
        );
        let queued = database.scan_job(&job_id).unwrap();
        assert_eq!(queued.state, ScanJobState::Queued);
        assert_eq!(queued.retry_chain_id, chain);
        assert_eq!(queued.attempt, session_number as i64 - 1);
        assert_eq!(queued.max_attempts, DEFAULT_SCAN_MAX_ATTEMPTS);
        let lease_at = queued.not_before_ms;
        let lease = database
            .lease_next_scan(&session_id, lease_at, 100)
            .unwrap()
            .unwrap();
        assert_eq!(lease.root.id, root_id);
        assert_eq!(lease.job.id, job_id);
        assert_eq!(lease.job.retry_chain_id, chain);
        assert_eq!(lease.job.attempt, session_number as i64);
        assert!(lease.run.generation > previous_generation);
        previous_run_id = lease.run.id;
        previous_token = lease.run.lease_token;
        previous_generation = lease.run.generation;
        restart_at = lease_at + 1;
    }

    let mut database = Database::open(directory.path()).unwrap();
    database
        .begin_scan_session("session-6", restart_at)
        .unwrap();
    assert_eq!(
        database.scan_run(&previous_run_id).unwrap().state,
        ScanRunState::Interrupted
    );
    let exhausted = database.scan_job(&job_id).unwrap();
    assert_eq!(exhausted.state, ScanJobState::Failed);
    assert_eq!(exhausted.attempt, DEFAULT_SCAN_MAX_ATTEMPTS);
    assert_eq!(exhausted.retry_chain_id, chain);
    assert_eq!(
        exhausted.last_error_code.as_deref(),
        Some("retry_exhausted")
    );
    assert!(
        database
            .lease_next_scan("session-6", restart_at, 100)
            .unwrap()
            .is_none()
    );
    assert_eq!(database.list_scan_jobs().unwrap().len(), 1);
    let terminal_before = database.scan_run(&previous_run_id).unwrap();
    assert_eq!(
        database
            .request_scan_cancellation(&previous_run_id, restart_at + 1)
            .unwrap(),
        ScanRunState::Interrupted
    );
    assert_eq!(
        database.scan_run(&previous_run_id).unwrap(),
        terminal_before
    );
    assert!(matches!(
        database.finish_scan_run(
            &previous_run_id,
            "session-4",
            &previous_token,
            restart_at + 2,
            ScanRunOutcome::Completed,
        ),
        Err(StorageError::Conflict)
    ));
}

#[test]
fn pending_follow_up_survives_restart_and_invalidates_the_resumed_attempt() {
    let directory = TestDirectory::new();
    let (root_id, job_id, chain) = {
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Periodic, 4)
            .unwrap();
        (root.id, job.job_id, lease.job.retry_chain_id)
    };

    let mut database = Database::open(directory.path()).unwrap();
    database.begin_scan_session("session-2", 20).unwrap();
    let queued = database.scan_job(&job_id).unwrap();
    assert_eq!(queued.state, ScanJobState::Queued);
    assert!(queued.follow_up_requested);
    assert_eq!(queued.retry_chain_id, chain);
    let resumed = database
        .lease_next_scan("session-2", queued.not_before_ms, 100)
        .unwrap()
        .unwrap();
    assert_eq!(resumed.root.id, root_id);
    assert_eq!(resumed.job.id, job_id);
    assert_eq!(resumed.job.attempt, 2);
    assert!(resumed.job.follow_up_requested);
    assert_eq!(
        database
            .finish_scan_run(
                &resumed.run.id,
                "session-2",
                &resumed.run.lease_token,
                queued.not_before_ms + 1,
                ScanRunOutcome::Completed,
            )
            .unwrap(),
        ScanRunState::Interrupted
    );
    let jobs = database.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    assert_eq!(jobs[0].state, ScanJobState::Interrupted);
    assert_eq!(jobs[1].state, ScanJobState::Queued);
    assert_eq!(jobs[1].kind, ScanKind::Manual);
    assert_ne!(jobs[1].retry_chain_id, chain);
}

/// S5 disposition pin (issue #107 / PR #106 S5 PARTIAL).
///
/// Reproduces the exact installed S5 shape from `s5-db-copy.db`: a running
/// attempt is invalidated during traversal by a coalesced trigger
/// (`already_running`, same `follow_up_requested` flag the watcher path
/// uses), finishes as `interrupted`/`follow_up_requested` with a fresh
/// queued successor, and *then* the process is killed before the successor
/// runs. Restart must keep the old job terminally interrupted and lease the
/// successor; it must not resurrect the old job merely because the IDs
/// differ. Genuine crash recovery (run still `running` at restart, error
/// `restart`, same job requeued) is covered separately by
/// `restart_requeues_the_interrupted_attempt_without_resetting_its_chain`.
#[test]
fn kill_after_follow_up_invalidation_keeps_successor_and_leaves_old_interrupted() {
    let directory = TestDirectory::new();
    let (root_id, old_job_id, old_run_id, successor_job_id) = {
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 10).unwrap();
        let first = database
            .enqueue_scan(&root.id, ScanKind::Manual, 20)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 21, 100)
            .unwrap()
            .unwrap();
        // The S5 harness's own `scan_now` coalesced as `already_running`;
        // this sets the same `follow_up_requested` flag a watcher hint sets.
        let coalesced = database
            .enqueue_scan(&root.id, ScanKind::Periodic, 22)
            .unwrap();
        assert!(coalesced.coalesced);
        assert_eq!(coalesced.job_id, first.job_id);
        // The worker finishes after the trigger: invalidated, non-authoritative,
        // with a fresh queued follow-up (S5's `...9cf5...` -> `...abb4...`).
        assert_eq!(
            database
                .finish_scan_run(
                    &lease.run.id,
                    "session-1",
                    &lease.run.lease_token,
                    23,
                    ScanRunOutcome::Completed,
                )
                .unwrap(),
            ScanRunState::Interrupted
        );
        let finished_run = database.scan_run(&lease.run.id).unwrap();
        assert_eq!(
            finished_run.error_code.as_deref(),
            Some("follow_up_requested")
        );
        let jobs = database.list_scan_jobs().unwrap();
        assert_eq!(jobs.len(), 2);
        assert_eq!(jobs[0].id, first.job_id);
        assert_eq!(jobs[0].state, ScanJobState::Interrupted);
        assert_eq!(
            database
                .scan_job(&jobs[0].id)
                .unwrap()
                .last_error_code
                .as_deref(),
            Some("follow_up_requested")
        );
        assert_eq!(jobs[1].state, ScanJobState::Queued);
        (
            root.id,
            jobs[0].id.clone(),
            lease.run.id.clone(),
            jobs[1].id.clone(),
        )
    };

    // Hard kill after the finish: no `running` lease remains, exactly like
    // `s5-db-copy.db` (0 running runs, target interrupted, successor queued).
    // Reopen and start a new session without touching the successor.
    let mut database = Database::open(directory.path()).unwrap();
    database.begin_scan_session("session-2", 30).unwrap();

    // The invalidated job stays terminally interrupted; it is not requeued.
    let old_job = database.scan_job(&old_job_id).unwrap();
    assert_eq!(old_job.state, ScanJobState::Interrupted);
    assert_eq!(
        old_job.last_error_code.as_deref(),
        Some("follow_up_requested")
    );
    let old_run = database.scan_run(&old_run_id).unwrap();
    assert_eq!(old_run.state, ScanRunState::Interrupted);
    assert_eq!(old_run.error_code.as_deref(), Some("follow_up_requested"));

    // No duplicate recovery job is created next to the queued successor.
    let jobs = database.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2);
    let successor = database.scan_job(&successor_job_id).unwrap();
    assert_eq!(successor.state, ScanJobState::Queued);

    // The successor is the leaseable continuation, not the old job.
    let leased = database
        .lease_next_scan("session-2", successor.not_before_ms, 100)
        .unwrap()
        .unwrap();
    assert_eq!(leased.job.id, successor_job_id);
    assert_eq!(leased.root.id, root_id);
    assert_ne!(leased.job.retry_chain_id, old_job.retry_chain_id);
}

#[test]
fn cancellation_and_trigger_order_respects_manual_vs_background_intent() {
    fn exercise(kind: ScanKind, cancel_first: bool) {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        let job_id = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap()
            .job_id;
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();

        if cancel_first {
            database
                .request_scan_cancellation(&lease.run.id, 4)
                .unwrap();
        }
        let trigger = database.enqueue_scan(&root.id, kind, 5).unwrap();
        assert!(trigger.coalesced);
        assert_eq!(trigger.job_id, job_id);
        assert_eq!(
            trigger.follow_up_requested,
            !cancel_first || kind == ScanKind::Manual
        );
        if !cancel_first {
            database
                .request_scan_cancellation(&lease.run.id, 6)
                .unwrap();
        }

        let expected_successor = cancel_first && kind == ScanKind::Manual;
        let job_before_finish = database.scan_job(&job_id).unwrap();
        let run_before_finish = database.scan_run(&lease.run.id).unwrap();
        assert_eq!(job_before_finish.follow_up_requested, expected_successor);
        assert_eq!(
            job_before_finish.cancellation_requested,
            !expected_successor
        );
        assert_eq!(
            run_before_finish.cancellation_requested,
            !expected_successor
        );

        let expected_state = if expected_successor {
            ScanRunState::Interrupted
        } else {
            ScanRunState::Cancelled
        };
        assert_eq!(
            database
                .finish_scan_run(
                    &lease.run.id,
                    "session-1",
                    &lease.run.lease_token,
                    7,
                    ScanRunOutcome::Cancelled,
                )
                .unwrap(),
            expected_state
        );
        let run = database.scan_run(&lease.run.id).unwrap();
        assert_eq!(run.state, expected_state);
        assert_eq!(
            run.outcome,
            Some(if expected_successor {
                ScanRunOutcome::Interrupted
            } else {
                ScanRunOutcome::Cancelled
            })
        );
        assert_eq!(run.cancellation_requested, !expected_successor);

        let jobs = database.list_scan_jobs().unwrap();
        assert_eq!(jobs.len(), if expected_successor { 2 } else { 1 });
        if expected_successor {
            let successor = jobs
                .iter()
                .find(|candidate| candidate.id != job_id)
                .expect("manual trigger successor");
            assert_eq!(successor.state, ScanJobState::Queued);
            assert_eq!(successor.kind, ScanKind::Manual);
        }
    }

    // Both arrival orders are covered for the explicit Manual request and the
    // Periodic watcher request. Only Manual may supersede cancel-then-trigger;
    // a trigger-then-cancel pair is cancelled in either case.
    for (kind, cancel_first) in [
        (ScanKind::Manual, true),
        (ScanKind::Periodic, true),
        (ScanKind::Manual, false),
        (ScanKind::Periodic, false),
    ] {
        exercise(kind, cancel_first);
    }
}

#[test]
fn cooperative_cancellation_acknowledgement_wins_over_older_background_follow_up() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    let job_id = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap()
        .job_id;
    let lease = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();

    // This Periodic request is older than the cancellation intent, but the
    // command's separate durable write has not happened yet. The fenced
    // acknowledgement is the worker's terminal transaction in that window.
    let follow_up = database
        .enqueue_scan(&root.id, ScanKind::Periodic, 4)
        .unwrap();
    assert!(follow_up.coalesced);
    assert!(follow_up.follow_up_requested);
    assert!(database.scan_job(&job_id).unwrap().follow_up_requested);
    assert!(!database.scan_job(&job_id).unwrap().cancellation_requested);

    assert_eq!(
        database
            .finish_scan_run_after_cooperative_cancellation(
                &lease.run.id,
                "session-1",
                &lease.run.lease_token,
                5,
                None,
            )
            .unwrap(),
        ScanRunState::Cancelled
    );
    let run = database.scan_run(&lease.run.id).unwrap();
    assert_eq!(run.outcome, Some(ScanRunOutcome::Cancelled));
    assert!(run.cancellation_requested);
    let job = database.scan_job(&job_id).unwrap();
    assert_eq!(job.state, ScanJobState::Cancelled);
    assert!(job.cancellation_requested);
    assert!(!job.follow_up_requested);
    assert_eq!(database.list_scan_jobs().unwrap().len(), 1);

    // The command's late durable write is now a terminal no-op and cannot
    // revive or roll back the cancelled attempt.
    assert_eq!(
        database
            .request_scan_cancellation(&lease.run.id, 6)
            .unwrap(),
        ScanRunState::Cancelled
    );
    assert_eq!(database.list_scan_jobs().unwrap().len(), 1);
}

#[test]
fn explicit_trigger_after_cancellation_supersedes_the_stale_cancel_and_schedules_a_successor() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    let job_id = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap()
        .job_id;
    let lease = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    // The user cancels the running attempt...
    database
        .request_scan_cancellation(&lease.run.id, 4)
        .unwrap();
    // ...and a newer explicit trigger (Scan now / Retry) arrives while the
    // worker is still finishing the cancelled attempt.
    let trigger = database
        .enqueue_scan(&root.id, ScanKind::Manual, 5)
        .unwrap();
    assert!(trigger.coalesced);
    assert_eq!(trigger.job_id, job_id);
    assert!(trigger.follow_up_requested);

    // The worker observes its cancellation mirror and reports the local
    // cancellation; the newer durable trigger wins the ordering and the
    // attempt ends interrupted instead of cancelled.
    assert_eq!(
        database
            .finish_scan_run(
                &lease.run.id,
                "session-1",
                &lease.run.lease_token,
                6,
                ScanRunOutcome::Cancelled,
            )
            .unwrap(),
        ScanRunState::Interrupted
    );
    let run = database.scan_run(&lease.run.id).unwrap();
    assert_eq!(run.outcome, Some(ScanRunOutcome::Interrupted));
    assert_eq!(run.error_code.as_deref(), Some("follow_up_requested"));
    assert!(!run.cancellation_requested);
    let superseded = database.scan_job(&job_id).unwrap();
    assert_eq!(superseded.state, ScanJobState::Interrupted);
    assert!(!superseded.cancellation_requested);

    let jobs = database.list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2, "exactly one fresh successor");
    let successor = jobs
        .iter()
        .find(|candidate| candidate.id != job_id)
        .expect("successor job");
    assert_eq!(successor.state, ScanJobState::Queued);
    assert_eq!(successor.attempt, 0);
    assert_ne!(successor.retry_chain_id, superseded.retry_chain_id);
    let leased = database
        .lease_next_scan("session-1", successor.not_before_ms, 100)
        .unwrap()
        .unwrap();
    assert_eq!(leased.job.id, successor.id);
}

#[test]
fn pending_follow_up_is_suppressed_by_cancellation_disable_and_removal() {
    {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Periodic, 4)
            .unwrap();
        database
            .request_scan_cancellation(&lease.run.id, 5)
            .unwrap();
        assert_eq!(
            database
                .finish_scan_run(
                    &lease.run.id,
                    "session-1",
                    &lease.run.lease_token,
                    6,
                    ScanRunOutcome::Completed,
                )
                .unwrap(),
            ScanRunState::Cancelled
        );
        assert_eq!(database.list_scan_jobs().unwrap().len(), 1);
    }
    {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Periodic, 4)
            .unwrap();
        database
            .set_scan_root_enabled_at(&root.id, false, 5)
            .unwrap();
        assert_eq!(database.list_scan_jobs().unwrap().len(), 1);
        assert_eq!(
            database.scan_run(&lease.run.id).unwrap().state,
            ScanRunState::Cancelled
        );
    }
    {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("session-1", 1).unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", 3, 100)
            .unwrap()
            .unwrap();
        database
            .enqueue_scan(&root.id, ScanKind::Periodic, 4)
            .unwrap();
        database.remove_scan_root_at(&root.id, 5).unwrap();
        assert_eq!(database.list_scan_jobs().unwrap().len(), 1);
        assert_eq!(
            database.scan_run(&lease.run.id).unwrap().state,
            ScanRunState::Cancelled
        );
    }
}

#[test]
fn expired_or_replaced_tokens_and_sessions_cannot_renew_or_finish() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("session-1", 3, 10)
        .unwrap()
        .unwrap();
    assert!(matches!(
        database.renew_scan_lease(
            &lease.run.id,
            "other-session",
            &lease.run.lease_token,
            4,
            10,
        ),
        Err(StorageError::Conflict)
    ));
    assert!(matches!(
        database.renew_scan_lease(&lease.run.id, "session-1", "replaced-token", 4, 10,),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        database
            .renew_scan_lease(&lease.run.id, "session-1", &lease.run.lease_token, 4, 10,)
            .unwrap(),
        14
    );
    assert!(matches!(
        database.finish_scan_run(
            &lease.run.id,
            "session-1",
            "replaced-token",
            5,
            ScanRunOutcome::Completed,
        ),
        Err(StorageError::Conflict)
    ));
}

#[test]
fn cancellation_ordering_is_durable_and_late_cancel_cannot_roll_back() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let cancelled = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    assert_eq!(
        database
            .request_scan_cancellation(&cancelled.run.id, 4)
            .unwrap(),
        ScanRunState::Running
    );
    assert_eq!(
        database
            .finish_scan_run(
                &cancelled.run.id,
                "session-1",
                &cancelled.run.lease_token,
                5,
                ScanRunOutcome::Completed,
            )
            .unwrap(),
        ScanRunState::Cancelled
    );
    assert_eq!(
        database
            .request_scan_cancellation(&cancelled.run.id, 6)
            .unwrap(),
        ScanRunState::Cancelled
    );

    database
        .enqueue_scan(&root.id, ScanKind::Manual, 7)
        .unwrap();
    let completed = database
        .lease_next_scan("session-1", 8, 100)
        .unwrap()
        .unwrap();
    publish_empty_scan(&mut database, &completed, 9);
    assert_eq!(
        database.scan_run(&completed.run.id).unwrap().state,
        ScanRunState::Completed
    );
    assert_eq!(
        database
            .request_scan_cancellation(&completed.run.id, 10)
            .unwrap(),
        ScanRunState::Completed
    );
}

#[test]
fn disabling_and_removing_roots_invalidate_work_and_readding_gets_new_identity() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    let initial = database.scan_root_execution(&root.id).unwrap();
    assert_eq!((initial.configuration_revision, initial.generation), (0, 0));
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    let disabled = database
        .set_scan_root_enabled_at(&root.id, false, 4)
        .unwrap();
    assert!(!disabled.enabled);
    assert_eq!(
        (
            database
                .scan_root_execution(&root.id)
                .unwrap()
                .configuration_revision,
            database.scan_root_execution(&root.id).unwrap().generation
        ),
        (1, 2)
    );
    assert_eq!(
        database.scan_run(&lease.run.id).unwrap().state,
        ScanRunState::Cancelled
    );
    assert!(matches!(
        database.finish_scan_run(
            &lease.run.id,
            "session-1",
            &lease.run.lease_token,
            5,
            ScanRunOutcome::Completed,
        ),
        Err(StorageError::Conflict)
    ));
    let enabled = database
        .set_scan_root_enabled_at(&root.id, true, 6)
        .unwrap();
    assert!(enabled.enabled);
    let current = database.scan_root_execution(&root.id).unwrap();
    assert_eq!((current.configuration_revision, current.generation), (2, 3));

    database.remove_scan_root_at(&root.id, 7).unwrap();
    assert!(matches!(
        database.scan_root_execution(&root.id),
        Err(StorageError::NotFound)
    ));
    let replacement = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    assert_ne!(replacement.id, root.id);
    assert_eq!(
        database
            .scan_root_execution(&replacement.id)
            .unwrap()
            .generation,
        0
    );
}

#[test]
fn migration_to_execution_schema_preserves_roots_preferences_and_defaults() {
    let directory = TestDirectory::new();
    {
        let mut fixture =
            Database::open_with_migrations(directory.path(), &MIGRATIONS[..2]).unwrap();
        fixture.set_startup_view(StartupView::Board).unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_root (id, display_name, canonical_path)
                 VALUES ('legacy-projects-root', 'Projects', 'C:\\Music\\Projects')",
                [],
            )
            .unwrap();
    }
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(database.startup_view().unwrap(), StartupView::Board);
    let root = &database.list_scan_roots().unwrap()[0];
    let execution = database.scan_root_execution(&root.id).unwrap();
    assert_eq!(
        (execution.configuration_revision, execution.generation),
        (0, 0)
    );
}

#[test]
fn staging_is_invisible_until_atomic_publication_and_tracks_aliases() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("publication-session", 1)
        .unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("publication-session", 3, 100)
        .unwrap()
        .unwrap();
    // Completing with no stage row is "no open stage" (`NotFound`), distinct
    // from the stale-lease `Conflict`; either way no completed row precedes
    // publication.
    assert!(matches!(
        database.finish_scan_run(
            &lease.run.id,
            "publication-session",
            &lease.run.lease_token,
            4,
            ScanRunOutcome::Completed,
        ),
        Err(StorageError::NotFound)
    ));
    let observations = [
        staged_observation("a.flp", 10, 20, Some("file-1")),
        staged_observation("b.flp", 10, 20, Some("file-1")),
    ];
    let staging = database
        .stage_scan_observations(
            &lease.run.id,
            "publication-session",
            &lease.run.lease_token,
            4,
            &observations,
        )
        .unwrap();
    assert_eq!(staging.state, ScanStageState::Open);
    assert_eq!(staging.record_count, 2);
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        database.scan_run(&lease.run.id).unwrap().state,
        ScanRunState::Running
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Running
    );

    let publication = database
        .publish_scan_run(
            &lease.run.id,
            "publication-session",
            &lease.run.lease_token,
            5,
        )
        .unwrap();
    assert_eq!(publication.location_count, 2);
    assert_eq!(
        database.scan_run(&lease.run.id).unwrap().state,
        ScanRunState::Completed
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    let locations = database.list_published_locations(&root.id).unwrap();
    assert_eq!(locations.len(), 2);
    let marker = database.scan_root_publication(&root.id).unwrap();
    assert!(
        locations
            .iter()
            .all(|location| location.presence == FilePresence::Present)
    );
    assert_eq!(locations[0].project_file_id, locations[1].project_file_id);
    assert_eq!(
        marker.last_successful_run_id.as_deref(),
        Some(lease.run.id.as_str())
    );
    assert_eq!(
        marker.last_successful_generation,
        Some(lease.run.generation)
    );
    assert_eq!(marker.last_successful_at_ms, Some(5));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Published
    );
}

#[test]
fn publication_marks_missing_and_restores_each_alias_without_collapsing_it() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("presence-session", 1).unwrap();

    let _first_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("presence-session", 3, 100)
        .unwrap()
        .unwrap();
    let initial = [
        staged_observation("a.flp", 10, 20, Some("same")),
        staged_observation("b.flp", 10, 20, Some("same")),
    ];
    database
        .stage_scan_observations(
            &first.run.id,
            "presence-session",
            &first.run.lease_token,
            4,
            &initial,
        )
        .unwrap();
    database
        .publish_scan_run(&first.run.id, "presence-session", &first.run.lease_token, 5)
        .unwrap();
    let initial_locations = database.list_published_locations(&root.id).unwrap();
    let shared_file = initial_locations[0].project_file_id.clone();

    let second_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let second = database
        .lease_next_scan("presence-session", 7, 100)
        .unwrap()
        .unwrap();
    assert_eq!(second.job.id, second_job.job_id);
    database
        .stage_scan_observations(
            &second.run.id,
            "presence-session",
            &second.run.lease_token,
            8,
            &[staged_observation("b.flp", 10, 20, Some("same"))],
        )
        .unwrap();
    database
        .publish_scan_run(
            &second.run.id,
            "presence-session",
            &second.run.lease_token,
            9,
        )
        .unwrap();
    let missing = database.list_published_locations(&root.id).unwrap();
    assert_eq!(missing.len(), 2);
    let a = missing
        .iter()
        .find(|location| location.locator_key == v1_key("a.flp"))
        .unwrap();
    let b = missing
        .iter()
        .find(|location| location.locator_key == v1_key("b.flp"))
        .unwrap();
    assert_eq!(a.presence, FilePresence::Missing);
    assert_eq!(b.presence, FilePresence::Present);
    assert_eq!(b.project_file_id, shared_file);

    let third_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let third = database
        .lease_next_scan("presence-session", 11, 100)
        .unwrap()
        .unwrap();
    assert_eq!(third.job.id, third_job.job_id);
    let restored = [
        staged_observation("a.flp", 10, 20, Some("same")),
        staged_observation("b.flp", 10, 20, Some("same")),
    ];
    database
        .stage_scan_observations(
            &third.run.id,
            "presence-session",
            &third.run.lease_token,
            12,
            &restored,
        )
        .unwrap();
    database
        .publish_scan_run(
            &third.run.id,
            "presence-session",
            &third.run.lease_token,
            13,
        )
        .unwrap();
    let restored_locations = database.list_published_locations(&root.id).unwrap();
    assert!(
        restored_locations
            .iter()
            .all(|location| location.presence == FilePresence::Present)
    );
    assert!(
        restored_locations
            .iter()
            .all(|location| location.project_file_id == shared_file)
    );
}

#[test]
fn repeated_publication_at_same_timestamp_does_not_duplicate_missing_events() {
    fn publish(
        database: &mut Database,
        root_id: &str,
        session_id: &str,
        observations: &[ScanObservation],
        now_ms: i64,
    ) {
        database
            .enqueue_scan(root_id, ScanKind::Manual, now_ms)
            .unwrap();
        let lease = database
            .lease_next_scan(session_id, now_ms, 1_000)
            .unwrap()
            .unwrap();
        database
            .begin_scan_staging(&lease.run.id, session_id, &lease.run.lease_token, now_ms)
            .unwrap();
        database
            .stage_scan_observations(
                &lease.run.id,
                session_id,
                &lease.run.lease_token,
                now_ms,
                observations,
            )
            .unwrap();
        database
            .publish_scan_run(&lease.run.id, session_id, &lease.run.lease_token, now_ms)
            .unwrap();
    }

    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("same-instant-publication", 1)
        .unwrap();
    let a = staged_observation("a.flp", 10, 20, None);
    let b = staged_observation("b.flp", 11, 21, None);

    publish(
        &mut database,
        &root.id,
        "same-instant-publication",
        &[a.clone(), b],
        500,
    );
    publish(
        &mut database,
        &root.id,
        "same-instant-publication",
        std::slice::from_ref(&a),
        500,
    );
    publish(
        &mut database,
        &root.id,
        "same-instant-publication",
        std::slice::from_ref(&a),
        500,
    );

    let b_file = database
        .list_published_locations(&root.id)
        .unwrap()
        .into_iter()
        .find(|location| location.relative_path == "b.flp")
        .unwrap()
        .project_file_id;
    let events = database
        .list_activity_events(&b_file, None, crate::MAX_ACTIVITY_PAGE_SIZE)
        .unwrap();
    assert_eq!(events.total_count, 2);
    assert_eq!(
        events
            .events
            .iter()
            .filter(|event| event.event_type == ActivityEventType::ScanMissing)
            .count(),
        1
    );
}

#[test]
fn historical_missing_identity_is_not_reused_by_a_new_path() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("historical-session", 1)
        .unwrap();

    let first_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("historical-session", 3, 100)
        .unwrap()
        .unwrap();
    assert_eq!(first.job.id, first_job.job_id);
    publish_observations(
        &mut database,
        &first,
        4,
        &[staged_observation("old.flp", 1, 1, Some("identity-x"))],
    );
    let old = database
        .list_published_locations(&root.id)
        .unwrap()
        .into_iter()
        .find(|location| location.locator_key == v1_key("old.flp"))
        .unwrap();

    let empty_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let empty = database
        .lease_next_scan("historical-session", 7, 100)
        .unwrap()
        .unwrap();
    assert_eq!(empty.job.id, empty_job.job_id);
    publish_empty_scan(&mut database, &empty, 8);
    assert_eq!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .iter()
            .find(|location| location.locator_key == v1_key("old.flp"))
            .unwrap()
            .presence,
        FilePresence::Missing
    );

    let replacement_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let replacement = database
        .lease_next_scan("historical-session", 11, 100)
        .unwrap()
        .unwrap();
    assert_eq!(replacement.job.id, replacement_job.job_id);
    publish_observations(
        &mut database,
        &replacement,
        12,
        &[staged_observation("new.flp", 1, 1, Some("identity-x"))],
    );

    let locations = database.list_published_locations(&root.id).unwrap();
    let new = locations
        .iter()
        .find(|location| location.locator_key == v1_key("new.flp"))
        .unwrap();
    assert_eq!(new.presence, FilePresence::Present);
    assert_ne!(new.project_file_id, old.project_file_id);
    assert_eq!(
        locations
            .iter()
            .find(|location| location.locator_key == v1_key("old.flp"))
            .unwrap()
            .project_file_id,
        old.project_file_id
    );
}

#[test]
fn same_scan_rename_replacement_and_surviving_aliases_are_order_independent() {
    fn run_scan(observations: &[ScanObservation]) -> Vec<PublishedLocation> {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database
            .begin_scan_session("association-session", 1)
            .unwrap();

        let initial_job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let initial = database
            .lease_next_scan("association-session", 3, 100)
            .unwrap()
            .unwrap();
        assert_eq!(initial.job.id, initial_job.job_id);
        publish_observations(
            &mut database,
            &initial,
            4,
            &[
                staged_observation("old.flp", 1, 1, Some("identity-x")),
                staged_observation("survivor.flp", 1, 1, Some("identity-x")),
                staged_observation("replace.flp", 1, 1, Some("identity-x")),
            ],
        );

        let next_job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 6)
            .unwrap();
        let next = database
            .lease_next_scan("association-session", 7, 100)
            .unwrap()
            .unwrap();
        assert_eq!(next.job.id, next_job.job_id);
        publish_observations(&mut database, &next, 8, observations);
        database.list_published_locations(&root.id).unwrap()
    }

    let ordered = [
        staged_observation("moved.flp", 1, 1, Some("identity-x")),
        staged_observation("replace.flp", 2, 2, Some("identity-y")),
        staged_observation("survivor.flp", 1, 1, Some("identity-x")),
    ];
    let reversed = [ordered[2].clone(), ordered[1].clone(), ordered[0].clone()];
    let first = run_scan(&ordered);
    let second = run_scan(&reversed);

    let project_for = |locations: &[PublishedLocation], path: &str| {
        locations
            .iter()
            .find(|location| location.locator_key == v1_key(path))
            .unwrap()
            .project_file_id
            .clone()
    };
    let old_project = project_for(&first, "old.flp");
    assert_eq!(
        first
            .iter()
            .find(|location| location.locator_key == v1_key("old.flp"))
            .unwrap()
            .presence,
        FilePresence::Missing
    );
    assert_eq!(project_for(&first, "moved.flp"), old_project);
    assert_eq!(project_for(&first, "survivor.flp"), old_project);
    assert_ne!(project_for(&first, "replace.flp"), old_project);

    let canonical = |locations: &[PublishedLocation]| {
        let mut project_groups = Vec::<String>::new();
        locations
            .iter()
            .map(|location| {
                let group = project_groups
                    .iter()
                    .position(|id| id == &location.project_file_id)
                    .unwrap_or_else(|| {
                        project_groups.push(location.project_file_id.clone());
                        project_groups.len() - 1
                    });
                (location.locator_key.clone(), location.presence, group)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(canonical(&first), canonical(&second));
}

#[test]
fn archive_upgrade_scopes_board_and_library_before_paging_and_preserves_manual_state() {
    use crate::{ActivityActor, ArchiveScope, BoardFieldUpdate, BoardFilters};

    let directory = TestDirectory::new();
    let (root_id, project_id) = {
        let mut db = Database::open_with_migrations(directory.path(), &MIGRATIONS[..28]).unwrap();
        let root = db.add_scan_root("Projects", "C:\\Music\\Projects").unwrap();
        db.begin_scan_session("archive-test", 1).unwrap();
        db.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
        let lease = db.lease_next_scan("archive-test", 3, 100).unwrap().unwrap();
        publish_observations(
            &mut db,
            &lease,
            4,
            &[
                staged_observation("a.flp", 10, 2, Some("shared")),
                staged_observation("b.flp", 10, 2, Some("shared")),
                staged_observation("c.flp", 20, 3, None),
            ],
        );
        let rows = db.list_published_locations(&root.id).unwrap();
        let project_id = rows[0].project_file_id.clone();
        assert_eq!(rows[1].project_file_id, project_id);
        assert_ne!(rows[2].project_file_id, project_id);
        db.set_project_stage(&project_id, "ws_mix", 10, ActivityActor::LocalUser)
            .unwrap();
        db.set_project_progress(&project_id, Some(40), 11, ActivityActor::LocalUser)
            .unwrap();
        db.set_project_fields(
            &project_id,
            &BoardFieldUpdate {
                disposition: Some("deprecated".into()),
                is_favorite: Some(true),
                ..Default::default()
            },
        )
        .unwrap();
        db.set_project_tags(&project_id, &["Demo".into()]).unwrap();
        db.set_project_note(&project_id, "Keep", "This note", 0, 12)
            .unwrap();
        db.add_project_task(&project_id, "Mix it", "", None, 13)
            .unwrap();
        (root.id, project_id)
    };

    let mut db = Database::open(directory.path()).unwrap();
    assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(
        fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .count(),
        1
    );
    let board = db.read_board().unwrap();
    let note = db.get_project_note(&project_id).unwrap();
    let tasks = db.list_project_tasks(&project_id).unwrap();
    assert_eq!(board.total_projects, 3);
    let archived_filters = BoardFilters {
        archive_scope: ArchiveScope::Archived,
        ..Default::default()
    };
    assert_eq!(db.board_scope_total(ArchiveScope::Archived).unwrap(), 0);

    let first_query = LibraryQuery {
        scan_root_id: root_id,
        page_size: 1,
        cursor: None,
        snapshot: None,
    };
    let first = db.query_library(&first_query).unwrap();
    let next_query = LibraryQuery {
        cursor: first.next_cursor,
        snapshot: Some(first.snapshot),
        ..first_query.clone()
    };
    let archived_view = LibraryView {
        archive_scope: ArchiveScope::Archived,
        ..Default::default()
    };
    assert!(matches!(
        db.browse_library(&next_query, &archived_view),
        Err(StorageError::InvalidCursor)
    ));

    db.set_project_archived(&project_id, true, 20).unwrap();
    assert!(matches!(
        db.query_library(&next_query),
        Err(StorageError::StaleCursor)
    ));
    let active = db.query_library(&first_query).unwrap();
    assert_eq!(active.locations[0].relative_path, "c.flp");
    assert!(!active.has_more);
    assert_eq!(db.read_board().unwrap().total_projects, 1);

    let archived = db.browse_library(&first_query, &archived_view).unwrap();
    assert_eq!(archived.locations[0].relative_path, "a.flp");
    assert!(archived.has_more);
    let archive_next = LibraryQuery {
        cursor: archived.next_cursor,
        snapshot: Some(archived.snapshot),
        ..first_query
    };
    db.set_project_archived(&project_id, true, 21).unwrap();
    let recorded: i64 = db
        .connection
        .query_row(
            "SELECT archived_at_ms FROM project_board_state WHERE project_file_id = ?1",
            [&project_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(recorded, 20);
    assert_eq!(
        db.browse_library(&archive_next, &archived_view)
            .unwrap()
            .locations[0]
            .relative_path,
        "b.flp",
    );
    let archived_board = db.read_board_filtered(&archived_filters).unwrap();
    assert_eq!(archived_board.total_projects, 2);
    assert_eq!(archived_board.columns[0].stage_id, "ws_mix");
    assert_eq!(archived_board.columns[0].total_count, 2);
    assert_eq!(db.board_scope_total(ArchiveScope::Archived).unwrap(), 2);

    db.set_project_archived(&project_id, false, 22).unwrap();
    assert!(matches!(
        db.browse_library(&archive_next, &archived_view),
        Err(StorageError::StaleCursor)
    ));
    assert_eq!(db.read_board().unwrap(), board);
    assert_eq!(db.get_project_note(&project_id).unwrap(), note);
    assert_eq!(db.list_project_tasks(&project_id).unwrap(), tasks);
}

#[test]
fn note_search_upgrade_backfills_only_current_notes_and_retries_atomically() {
    let directory = TestDirectory::new();
    let (root_id, active_id, archived_id, cleared_id, observations, active_note, history) = {
        let mut db = Database::open_with_migrations(directory.path(), &MIGRATIONS[..29]).unwrap();
        let root = db.add_scan_root("Projects", "C:\\Music\\Projects").unwrap();
        db.begin_scan_session("note-search", 1).unwrap();
        db.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
        let lease = db.lease_next_scan("note-search", 3, 100).unwrap().unwrap();
        let mut files = vec![
            staged_observation("a-cleared.flp", 1, 1, None),
            staged_observation("a-never-saved.flp", 1, 1, None),
        ];
        // Both scopes have duplicate locations beyond the Board cap.
        for num in 0..=BOARD_CARDS_PER_COLUMN_LIMIT {
            files.push(staged_observation(
                &format!("active/{num:03}.flp"),
                2,
                2,
                Some("active"),
            ));
            files.push(staged_observation(
                &format!("archive/{num:03}.flp"),
                3,
                3,
                Some("archive"),
            ));
        }
        publish_observations(&mut db, &lease, 4, &files);
        let rows = db.list_published_locations(&root.id).unwrap();
        let find = |path: &str| {
            rows.iter()
                .find(|row| row.relative_path == path)
                .unwrap()
                .project_file_id
                .clone()
        };
        let active_id = find("active/000.flp");
        let archived_id = find("archive/000.flp");
        let cleared_id = find("a-cleared.flp");
        assert_eq!(find("active/100.flp"), active_id);

        // A retained v1 revision can be restored after the upgrade.
        db.connection.execute(
            "INSERT INTO project_note_revision
             (id, project_file_id, revision_number, title, body, plain_text, document_version, created_at_ms)
             VALUES ('legacy-note', ?1, 1, '', '## inherited', '## inherited', 1, 8)",
            [&active_id],
        ).unwrap();
        let active_note = db
            .set_project_note(&active_id, "Café", "## Visible\n**東京** OR blue", 1, 9)
            .unwrap();
        let max_body = "é ".repeat(MAX_PROJECT_NOTE_BODY_CHARS / 2);
        db.set_project_note(&archived_id, "Café", &max_body, 0, 10)
            .unwrap();
        db.set_project_archived(&archived_id, true, 11).unwrap();
        db.set_project_note(&cleared_id, "Café", "clearedtext", 0, 12)
            .unwrap();
        db.set_project_note(&cleared_id, "", "", 1, 13).unwrap();
        db.create_journal_entry(&active_id, 14, "journalonly", 14)
            .unwrap();
        let history = db.get_project_note_history(&active_id, None).unwrap();
        (
            root.id,
            active_id,
            archived_id,
            cleared_id,
            files,
            active_note,
            history,
        )
    };

    let before = fs::read(directory.database()).unwrap();
    // Fail after the real FTS backfill, exercising the same transaction and retry.
    let failure = upgraded_migrations("INSERT INTO missing_note_search_table VALUES (1);");
    assert!(matches!(
        Database::open_with_migrations(directory.path(), &failure),
        Err(StorageError::MigrationFailed),
    ));
    assert_eq!(fs::read(directory.database()).unwrap(), before);
    {
        let old = Database::open_with_migrations(directory.path(), &MIGRATIONS[..29]).unwrap();
        assert_eq!(old.schema_version().unwrap(), 29);
    }
    for backup in fs::read_dir(directory.path().join("storage/backups")).unwrap() {
        let backup = Connection::open(backup.unwrap().path()).unwrap();
        assert_eq!(migrations::version(&backup, MIGRATIONS).unwrap(), 29);
        migrations::validate_integrity(&backup).unwrap();
    }

    let mut db = Database::open(directory.path()).unwrap();
    assert_eq!(db.schema_version().unwrap(), MIGRATIONS.len());
    assert!(
        fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .count()
            >= 1
    );
    assert_eq!(db.get_project_note(&active_id).unwrap(), active_note);
    assert_eq!(
        db.get_project_note_history(&active_id, None).unwrap(),
        history
    );
    assert_eq!(db.get_project_note(&cleared_id).unwrap().revision_number, 2);
    assert_note_search_index(&db, 2);

    let board_filters = |note_search: &str, archive_scope| BoardFilters {
        note_search: note_search.to_owned(),
        archive_scope,
        ..Default::default()
    };
    let search = |db: &Database, text: &str| {
        db.read_board_filtered(&board_filters(text, ArchiveScope::Active))
    };
    for text in [
        "CAFE",
        "東京 visible",
        "'blue' (OR) 東京",
        "blue OR",
        "visible AND blue",
    ] {
        let expected = if text == "visible AND blue" {
            0
        } else {
            BOARD_CARDS_PER_COLUMN_LIMIT + 1
        };
        assert_eq!(
            search(&db, text).unwrap().total_projects,
            expected,
            "{text}"
        );
    }
    for text in [
        "none",
        "café* nonexistent",
        "caf",
        "!! \" * ()",
        "journalonly",
        "inherited",
        "clearedtext",
    ] {
        assert_eq!(search(&db, text).unwrap().total_projects, 0, "{text}");
    }
    for text in ["\t", "\0", &"界".repeat(161)] {
        assert!(matches!(
            search(&db, text),
            Err(StorageError::InvalidSchema)
        ));
    }
    assert_eq!(
        search(&db, "  ").unwrap().total_projects,
        BOARD_CARDS_PER_COLUMN_LIMIT + 3
    );
    let query = LibraryQuery {
        scan_root_id: root_id.clone(),
        page_size: 17,
        cursor: None,
        snapshot: None,
    };
    let library_view = |note_search: &str, archive_scope| LibraryView {
        archive_scope,
        filters: Some(board_filters(note_search, archive_scope)),
        ..Default::default()
    };
    for (scope, id) in [
        (ArchiveScope::Active, &active_id),
        (ArchiveScope::Archived, &archived_id),
    ] {
        let board = db
            .read_board_filtered(&board_filters("cafe", scope))
            .unwrap();
        assert_eq!(board.total_projects, BOARD_CARDS_PER_COLUMN_LIMIT + 1);
        assert_eq!(board.columns[0].total_count, board.total_projects);
        assert_eq!(
            board.entries.len(),
            usize::try_from(BOARD_CARDS_PER_COLUMN_LIMIT).unwrap()
        );
        assert!(board.entries.iter().all(|row| &row.project_file_id == id));

        let mut next = query.clone();
        let mut seen = std::collections::BTreeSet::new();
        loop {
            let page = db
                .browse_library(&next, &library_view("cafe", scope))
                .unwrap();
            assert!(page.locations.iter().all(|row| &row.project_file_id == id));
            assert!(page.locations.iter().all(|row| seen.insert(row.id.clone())));
            if !page.has_more {
                break;
            }
            next.cursor = page.next_cursor;
            next.snapshot = Some(page.snapshot);
        }
        assert_eq!(seen.len(), usize::try_from(board.total_projects).unwrap());
    }

    let view = library_view("cafe", ArchiveScope::Active);
    let composed = LibraryView {
        search: "active\\100".into(),
        presence: Some(FilePresence::Present),
        sort: LibrarySort::Largest,
        ..view.clone()
    };
    let result = db.browse_library(&query, &composed).unwrap();
    assert_eq!(result.locations.len(), 1);
    assert_eq!(result.locations[0].relative_path, "active/100.flp");
    assert!(!result.has_more);
    let first = db.browse_library(&query, &view).unwrap();
    let next = LibraryQuery {
        cursor: first.next_cursor,
        snapshot: Some(first.snapshot),
        ..query.clone()
    };
    for changed in [
        library_view("blue", ArchiveScope::Active),
        library_view("cafe", ArchiveScope::Archived),
    ] {
        assert!(matches!(
            db.browse_library(&next, &changed),
            Err(StorageError::InvalidCursor)
        ));
    }
    let same = db
        .set_project_note(&active_id, &active_note.title, &active_note.body, 2, 15)
        .unwrap();
    assert_eq!(same, active_note);
    assert!(matches!(
        db.set_project_note(&active_id, "staletext", "", 1, 16),
        Err(StorageError::StaleRevision)
    ));
    let rolled_back: Result<()> = db.transaction(|tx| {
        tx.execute(
            "UPDATE project_note SET plain_text = 'rolledback' WHERE project_file_id = ?1",
            [&active_id],
        )?;
        Err(StorageError::Conflict)
    });
    assert_eq!(rolled_back, Err(StorageError::Conflict));
    assert!(db.browse_library(&next, &view).is_ok());
    for text in ["staletext", "rolledback"] {
        assert_eq!(search(&db, text).unwrap().total_projects, 0);
    }

    db.set_project_note(&active_id, "Café", "## Visible\n*東京* OR blue", 2, 17)
        .unwrap();
    assert!(matches!(
        db.browse_library(&next, &view),
        Err(StorageError::StaleCursor)
    ));
    assert_eq!(
        search(&db, "blue").unwrap().total_projects,
        BOARD_CARDS_PER_COLUMN_LIMIT + 1
    );
    db.set_project_note(&active_id, "Changed", "newtext", 3, 18)
        .unwrap();
    assert_eq!(search(&db, "blue").unwrap().total_projects, 0);
    db.set_project_note(&active_id, "", "", 4, 19).unwrap();
    assert_eq!(search(&db, "newtext").unwrap().total_projects, 0);
    assert_note_search_index(&db, 1);
    db.restore_project_note_revision(&active_id, 1, 5, 20)
        .unwrap();
    assert_eq!(
        search(&db, "inherited").unwrap().total_projects,
        BOARD_CARDS_PER_COLUMN_LIMIT + 1
    );
    db.restore_project_note_revision(&active_id, 2, 6, 21)
        .unwrap();
    assert_eq!(search(&db, "inherited").unwrap().total_projects, 0);
    assert_note_search_index(&db, 2);
    let first = db.browse_library(&query, &view).unwrap();
    let next = LibraryQuery {
        cursor: first.next_cursor,
        snapshot: Some(first.snapshot),
        ..query.clone()
    };
    db.set_project_archived(&active_id, true, 22).unwrap();
    assert_eq!(search(&db, "cafe").unwrap().total_projects, 0);
    assert!(matches!(
        db.browse_library(&next, &view),
        Err(StorageError::StaleCursor)
    ));
    let archived_view = library_view("cafe", ArchiveScope::Archived);
    let archived = db.browse_library(&query, &archived_view).unwrap();
    let archive_next = LibraryQuery {
        cursor: archived.next_cursor,
        snapshot: Some(archived.snapshot),
        ..query
    };
    db.set_project_archived(&active_id, false, 23).unwrap();
    assert!(matches!(
        db.browse_library(&archive_next, &archived_view),
        Err(StorageError::StaleCursor)
    ));
    drop(db);

    let mut db = Database::open(directory.path()).unwrap();
    db.begin_scan_session("note-search-reopen", 30).unwrap();
    db.enqueue_scan(&root_id, ScanKind::Manual, 31).unwrap();
    let lease = db
        .lease_next_scan("note-search-reopen", 32, 100)
        .unwrap()
        .unwrap();
    publish_observations(&mut db, &lease, 33, &observations);
    assert_eq!(
        search(&db, "blue").unwrap().total_projects,
        BOARD_CARDS_PER_COLUMN_LIMIT + 1
    );
    db.connection
        .execute(
            "DELETE FROM file_location WHERE project_file_id = ?1",
            [&active_id],
        )
        .unwrap();
    db.connection
        .execute("DELETE FROM project_file WHERE id = ?1", [&active_id])
        .unwrap();
    assert_note_search_index(&db, 1);
    assert_eq!(search(&db, "blue").unwrap().total_projects, 0);
}

fn assert_note_search_index(db: &Database, expected: i64) {
    migrations::validate_integrity(&db.connection).unwrap();
    db.connection
        .execute(
            "INSERT INTO project_note_fts (project_note_fts) VALUES ('integrity-check')",
            [],
        )
        .unwrap();
    let (indexed, notes, matching): (i64, i64, i64) = db
        .connection
        .query_row(
            "SELECT (SELECT count(*) FROM project_note_fts),
                (SELECT count(*) FROM project_note),
                (SELECT count(*) FROM project_note_fts f JOIN project_note n
                 ON f.rowid = n.rowid AND f.plain_text = n.plain_text)",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((indexed, notes, matching), (expected, expected, expected));
}

#[test]
fn library_view_filters_and_sorts_before_paging() {
    let directory = TestDirectory::new();
    let mut db = Database::open(directory.path()).unwrap();
    let root = db.add_scan_root("Projects", "C:\\Music\\Projects").unwrap();
    db.begin_scan_session("browse", 1).unwrap();
    let rows = [
        staged_observation("aaa/zeta.flp", 50, 9, None),
        ScanObservation {
            locator_key: "v1:i:zzz/i:m%C3%BAsica_100%25.flp".into(),
            ..staged_observation("zzz/MÚSICA_100%.flp", 100, 5, None)
        },
        staged_observation("zzz/alpha.flp", 100, 12, None),
    ];
    for (time, observations) in [(2, &rows[..]), (20, &rows[1..])] {
        db.enqueue_scan(&root.id, ScanKind::Manual, time).unwrap();
        let lease = db
            .lease_next_scan("browse", time + 1, 100)
            .unwrap()
            .unwrap();
        publish_observations(&mut db, &lease, time + 2, observations);
    }
    let query = LibraryQuery {
        scan_root_id: root.id,
        page_size: 1,
        cursor: None,
        snapshot: None,
    };
    let view = LibraryView {
        sort: LibrarySort::Name,
        ..Default::default()
    };
    let first = db.browse_library(&query, &view).unwrap();
    assert_eq!(first.locations[0].relative_path, rows[2].relative_path);
    let next = LibraryQuery {
        cursor: first.next_cursor,
        snapshot: Some(first.snapshot),
        ..query.clone()
    };
    assert_eq!(
        db.browse_library(&next, &view).unwrap().locations[0].relative_path,
        rows[1].relative_path
    );
    for (sort, expected) in [(LibrarySort::Newest, 2), (LibrarySort::Oldest, 1)] {
        let result = db
            .browse_library(
                &query,
                &LibraryView {
                    sort,
                    ..Default::default()
                },
            )
            .unwrap();
        assert_eq!(
            result.locations[0].relative_path,
            rows[expected].relative_path
        );
    }
    let view = LibraryView {
        sort: LibrarySort::Largest,
        presence: Some(FilePresence::Present),
        search: "ZZZ".into(),
        ..Default::default()
    };
    let first = db.browse_library(&query, &view).unwrap();
    assert_eq!(first.locations[0].byte_size, 100);
    let next = LibraryQuery {
        cursor: first.next_cursor,
        snapshot: Some(first.snapshot),
        ..query.clone()
    };
    let second = db.browse_library(&next, &view).unwrap();
    assert_ne!(first.locations[0].id, second.locations[0].id);
    assert!(!second.has_more);
    let named = LibraryView {
        search: "ZZZ\\música_100%".into(),
        ..view.clone()
    };
    assert_eq!(
        db.browse_library(&query, &named).unwrap().locations[0].relative_path,
        rows[1].relative_path
    );
    let missing = LibraryView {
        presence: Some(FilePresence::Missing),
        ..Default::default()
    };
    assert_eq!(
        db.browse_library(&query, &missing).unwrap().locations[0].relative_path,
        rows[0].relative_path
    );
    let all = db
        .browse_library(
            &LibraryQuery {
                page_size: 10,
                ..query.clone()
            },
            &LibraryView::default(),
        )
        .unwrap();
    for location in all
        .locations
        .iter()
        .filter(|location| location.relative_path.starts_with("zzz/"))
    {
        db.set_project_rating(&location.project_file_id, Some(4))
            .unwrap();
    }
    let rating_view = LibraryView {
        filters: Some(crate::board::BoardFilters {
            rating: Some(4),
            ..Default::default()
        }),
        ..Default::default()
    };
    let first = db.browse_library(&query, &rating_view).unwrap();
    assert_eq!(first.locations[0].relative_path, rows[2].relative_path);
    assert!(first.has_more);
    let second = db
        .browse_library(
            &LibraryQuery {
                cursor: first.next_cursor,
                snapshot: Some(first.snapshot),
                ..query.clone()
            },
            &rating_view,
        )
        .unwrap();
    assert_eq!(second.locations[0].relative_path, rows[1].relative_path);
    assert!(!second.has_more);
}

#[test]
fn library_and_board_reads_project_saved_compact_facts_with_status_gating() {
    let directory = TestDirectory::new();
    let mut db = Database::open(directory.path()).unwrap();
    let root = db.add_scan_root("Projects", "C:\\Music\\Projects").unwrap();
    db.begin_scan_session("browse", 1).unwrap();
    let rows = [
        staged_observation("alpha.flp", 100, 5, None),
        staged_observation("beta.flp", 100, 6, None),
        staged_observation("gamma.flp", 100, 7, None),
    ];
    db.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
    let lease = db.lease_next_scan("browse", 3, 100).unwrap().unwrap();
    publish_observations(&mut db, &lease, 4, &rows);
    let query = LibraryQuery {
        scan_root_id: root.id.clone(),
        page_size: 10,
        cursor: None,
        snapshot: None,
    };
    let page = db.browse_library(&query, &LibraryView::default()).unwrap();
    assert_eq!(page.locations.len(), 3);
    assert!(
        page.locations
            .iter()
            .all(|location| location.compact.is_none())
    );
    let file_id = |name: &str| {
        page.locations
            .iter()
            .find(|location| location.relative_path == name)
            .unwrap()
            .project_file_id
            .clone()
    };
    let location_id = |name: &str| {
        page.locations
            .iter()
            .find(|location| location.relative_path == name)
            .unwrap()
            .id
            .clone()
    };
    let sha = "a".repeat(64);
    // Alpha: complete-ish partial snapshot with extracted saved values.
    let alpha_payload = serde_json::json!({
        "projectionVersion": 1,
        "projectCreatedLocal": {"status": "extracted", "value": "2026-03-31T12:00:00.000"},
        "baseTempoBpm": {"status": "extracted", "value": 140.0},
        "channelCount": 12,
        "patterns": {"status": "extracted", "count": 7, "items": []},
        "mixerInserts": {
            "count": {"status": "extracted", "coverage": "full", "value": 16},
            "names": {"status": "extracted", "items": []}
        },
        "provenance": {
            "state": "unverified-partial",
            "savedEra": "FL2024_TO_2025",
            "warning": "UNVERIFIED_SAVED_BUILD",
            "profileBuild": "25.1.3.4922"
        }
    })
    .to_string();
    // Beta: unavailable/unsupported evidence must not surface stale values.
    let beta_payload = serde_json::json!({
        "projectionVersion": 1,
        "baseTempoBpm": {"status": "unavailable", "reason": "BASE_TEMPO_ABSENT", "value": 99.0},
        "flStudioTimeSpentMs": {"status": "unavailable", "reason": "PROJECT_TIME_SPENT_INVALID", "value": 3600000},
        "channelCount": 999,
        "patterns": {"status": "unavailable", "reason": "no_stored_patterns"},
        "mixerInserts": {"status": "unsupported", "reason": "MIXER_INSERTS_NOT_ADVERTISED"}
    })
    .to_string();
    for (file, name, payload) in [
        (file_id("alpha.flp"), "alpha.flp", alpha_payload),
        (file_id("beta.flp"), "beta.flp", beta_payload),
    ] {
        db.connection
            .execute(
                "INSERT INTO metadata_snapshot (
                     id, project_file_id, input_root_id, input_location_id,
                     input_root_revision, input_file_revision, input_location_revision,
                     input_byte_size, input_modified_at_ns, input_content_sha256,
                     adapter_id, adapter_version, protocol_version,
                     parser_schema_version, projection_version, outcome,
                     payload_json, parsed_at_ms)
                 VALUES (?1, ?2, ?3, ?4, 0, 0, 0, 100, 5, ?5,
                         'rust-flp-parser', '1', 1, 1, 1, 'partial', ?6, 10)",
                rusqlite::params![
                    format!("snapshot-{name}"),
                    file,
                    root.id,
                    location_id(name),
                    sha,
                    payload
                ],
            )
            .unwrap();
        db.connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = ?1 WHERE id = ?2",
                rusqlite::params![format!("snapshot-{name}"), file],
            )
            .unwrap();
    }
    let page = db.browse_library(&query, &LibraryView::default()).unwrap();
    let creation_view = LibraryView {
        created_from: Some("2026-03-01".into()),
        created_to: Some("2026-03-31".into()),
        sort: LibrarySort::CreatedNewest,
        ..Default::default()
    };
    let filtered = db.browse_library(&query, &creation_view).unwrap();
    assert_eq!(filtered.locations.len(), 1);
    assert_eq!(filtered.locations[0].relative_path, "alpha.flp");
    let alpha = page
        .locations
        .iter()
        .find(|location| location.relative_path == "alpha.flp")
        .unwrap();
    let compact = alpha.compact.as_ref().expect("alpha compact facts");
    assert_eq!(compact.base_tempo_bpm, Some(140.0));
    assert_eq!(compact.base_tempo_status.as_deref(), Some("extracted"));
    assert_eq!(compact.channel_count, Some(12));
    assert_eq!(compact.pattern_count, Some(7));
    assert_eq!(compact.patterns_status.as_deref(), Some("extracted"));
    assert_eq!(compact.mixer_insert_count, Some(16));
    assert_eq!(compact.mixer_status.as_deref(), Some("extracted"));
    assert_eq!(compact.snapshot_outcome.as_deref(), Some("partial"));
    assert_eq!(
        compact.provenance_state.as_deref(),
        Some("unverified-partial")
    );
    let beta = page
        .locations
        .iter()
        .find(|location| location.relative_path == "beta.flp")
        .unwrap();
    let compact = beta.compact.as_ref().expect("beta compact facts");
    assert_eq!(compact.base_tempo_bpm, None);
    assert_eq!(compact.base_tempo_status.as_deref(), Some("unavailable"));
    assert_eq!(compact.channel_count, None);
    assert_eq!(compact.pattern_count, None);
    assert_eq!(compact.patterns_status.as_deref(), Some("unavailable"));
    assert_eq!(compact.mixer_insert_count, None);
    assert_eq!(compact.mixer_status.as_deref(), Some("unsupported"));
    let gamma = page
        .locations
        .iter()
        .find(|location| location.relative_path == "gamma.flp")
        .unwrap();
    assert!(gamma.compact.is_none());

    // The same bounded projection rides the Board reads for the same file.
    let board = db.read_board().unwrap();
    let alpha_entry = board
        .entries
        .iter()
        .find(|entry| entry.file_name == "alpha.flp")
        .unwrap();
    let compact = alpha_entry.compact.as_ref().expect("board compact facts");
    assert_eq!(compact.base_tempo_bpm, Some(140.0));
    assert_eq!(compact.channel_count, Some(12));
    assert_eq!(compact.pattern_count, Some(7));
    assert_eq!(compact.mixer_insert_count, Some(16));
    assert_eq!(alpha_entry.bpm, Some(140.0));
    let beta_entry = board
        .entries
        .iter()
        .find(|entry| entry.file_name == "beta.flp")
        .unwrap();
    let compact = beta_entry.compact.as_ref().expect("beta board facts");
    assert_eq!(compact.base_tempo_bpm, None);
    assert_eq!(beta_entry.bpm, None);
    assert_eq!(beta_entry.fl_time_ms, None);
    let single = db.get_board_entry(&alpha_entry.project_file_id).unwrap();
    assert_eq!(single.compact.as_ref().unwrap().pattern_count, Some(7));
    let locations = db
        .list_project_board_entries(&alpha_entry.project_file_id)
        .unwrap();
    assert_eq!(locations.len(), 1);
    assert_eq!(
        locations[0].compact.as_ref().unwrap().mixer_insert_count,
        Some(16)
    );
}

#[test]
fn malformed_fl21_rows_cannot_expose_unqualified_facts_on_board_or_library() {
    use serde_json::json;

    let directory = TestDirectory::new();
    let mut db = Database::open(directory.path()).unwrap();
    let root = db.add_scan_root("Projects", r"C:\Music\Projects").unwrap();
    db.begin_scan_session("fl21-scope", 1).unwrap();
    let names = [
        "fl21-clean.flp",
        "fl21-malformed.flp",
        "fl21-markerless.flp",
        "fl21-mismatched-build.flp",
        "fl21-duplicate-version.flp",
        "fl21-reverse.flp",
        "broken.flp",
        "types.flp",
        "other-types.flp",
        "fl21-surrogate.flp",
        "other-surrogate.flp",
        "other-era.flp",
    ];
    let observations = names.map(|name| staged_observation(name, 100, 5, None));
    db.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
    let lease = db.lease_next_scan("fl21-scope", 3, 100).unwrap().unwrap();
    publish_observations(&mut db, &lease, 4, &observations);
    let query = LibraryQuery {
        scan_root_id: root.id.clone(),
        page_size: names.len(),
        cursor: None,
        snapshot: None,
    };

    let sha = "a".repeat(64);
    let clean_fl21 = json!({
        "projectionVersion": 1,
        "contentSha256": sha,
        "savedVersion": "21.2.2.3914",
        "baseTempoBpm": {"status": "extracted", "value": 130.0},
        "channelCount": 1,
        "channelNames": {"status": "extracted", "items": [{"status": "extracted", "value": "Channel 1"}]},
        "sampleReferences": {"status": "extracted", "items": [{"status": "extracted", "value": r"C:\Samples\Example.wav"}]},
        "provenance": {
            "state": "promoted-profile",
            "contract": "era-profile-promotion-v1",
            "profileId": "FL21",
            "profileVersion": 1,
            "savedEra": "FL21_TO_23",
            "profileBuild": "21.2.2.3914"
        }
    });
    let mut planted = clean_fl21.clone();
    planted["flStudioTimeSpentMs"] = json!({"status": "extracted", "value": 3600000});
    planted["projectCreatedLocal"] =
        json!({"status": "extracted", "value": "2026-03-31T12:00:00.000"});
    planted["patterns"] = json!({"status": "extracted", "count": 7});
    planted["mixerInserts"] = json!({"count": {"status": "extracted", "value": 16}});
    let mut markerless = planted.clone();
    markerless.as_object_mut().unwrap().remove("provenance");
    let mut mismatched = planted.clone();
    mismatched["savedVersion"] = json!("26.1.0.5530");
    let mut other_era = markerless.clone();
    other_era["savedVersion"] = json!("26.1.0.5530");
    other_era["projectCreatedLocal"]["value"] = json!("2026-03-15T12:00:00.000");
    let duplicate_version = format!(
        "{{\"savedVersion\":\"26.1.0.5530\",{}",
        &markerless.to_string()[1..]
    );

    let page = db.browse_library(&query, &LibraryView::default()).unwrap();
    for (name, payload) in names.into_iter().zip([
        clean_fl21.to_string(),
        planted.to_string(),
        markerless.to_string(),
        mismatched.to_string(),
        duplicate_version,
        format!(
            "{{\"savedVersion\":\"21.2.2.3914\",{}",
            &other_era.to_string()[1..]
        ),
        json!({"savedVersion":"21.2.2.3914","channelCount":"broken",
            "baseTempoBpm":{"status":"extracted","value":"broken"}})
        .to_string(),
        json!({"savedVersion":"21.2.2.3914","channelCount":true,
            "baseTempoBpm":{"status":false,"value":true},"provenance":{"state":4}})
        .to_string(),
        json!({"savedVersion":"26.1.0.5530","channelCount":1.5,
            "baseTempoBpm":{"status":1,"value":[]},
            "patterns":{"status":false,"count":false},
            "mixerInserts":{"count":{"status":4,"value":1.2}},
            "flStudioTimeSpentMs":{"value":9223372036854775808_u64},
            "projectCreatedLocal":{"status":"extracted","value":123}})
        .to_string(),
        r#"{"savedVersion":"21.2.2.3914","baseTempoBpm":{"status":"\ud800"}}"#.to_owned(),
        r#"{"savedVersion":"26.1.0.5530","patterns":{"status":"\udfff"},
            "mixerInserts":{"count":{"status":"\ud800"},"status":"\udfff"},
            "provenance":{"state":"\ud800"},
            "projectCreatedLocal":{"status":"extracted","value":"\udfff"}}"#
            .to_owned(),
        other_era.to_string(),
    ]) {
        let location = page
            .locations
            .iter()
            .find(|row| row.relative_path == name)
            .unwrap();
        db.connection
            .execute(
                "INSERT INTO metadata_snapshot (
                 id, project_file_id, input_root_id, input_location_id,
                 input_root_revision, input_file_revision, input_location_revision,
                 input_byte_size, input_modified_at_ns, input_content_sha256,
                 adapter_id, adapter_version, protocol_version, parser_schema_version,
                 projection_version, outcome, payload_json, parsed_at_ms)
             VALUES (?1, ?2, ?3, ?4, 0, 0, 0, 100, 5, ?5,
                     'rust-flp-parser', '1', 1, 1, 1, 'partial', ?6, 10)",
                rusqlite::params![
                    name,
                    location.project_file_id,
                    root.id,
                    location.id,
                    sha,
                    payload
                ],
            )
            .unwrap();
        db.connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = ?1 WHERE id = ?2",
                rusqlite::params![name, location.project_file_id],
            )
            .unwrap();
    }

    let valid = |name: &str| {
        !matches!(name, "broken.flp" | "types.flp" | "other-types.flp")
            && !name.ends_with("surrogate.flp")
    };
    let check_compact = |name: &str, facts: &SavedCompactFacts| {
        assert_eq!(facts.base_tempo_bpm, valid(name).then_some(130.0), "{name}");
        assert_eq!(facts.channel_count, valid(name).then_some(1), "{name}");
        if name.ends_with("types.flp") || name.ends_with("surrogate.flp") {
            assert_eq!(facts.base_tempo_status, None);
            assert_eq!(facts.provenance_state, None);
        }
        let other_era = name == "other-era.flp";
        assert_eq!(facts.pattern_count, other_era.then_some(7), "{name}");
        assert_eq!(
            facts.patterns_status.as_deref(),
            other_era.then_some("extracted"),
            "{name}"
        );
        assert_eq!(facts.mixer_insert_count, other_era.then_some(16), "{name}");
        assert_eq!(
            facts.mixer_status.as_deref(),
            other_era.then_some("extracted"),
            "{name}"
        );
    };
    let check_board = |entry: &BoardEntry| {
        let name = entry.file_name.as_str();
        assert_eq!(entry.bpm, valid(name).then_some(130.0), "{name}");
        assert_eq!(
            entry.fl_time_ms,
            (name == "other-era.flp").then_some(3600000),
            "{name}"
        );
        check_compact(name, entry.compact.as_ref().unwrap());
    };
    let board = db.read_board().unwrap();
    assert_eq!(board.entries.len(), names.len());
    for entry in &board.entries {
        check_board(entry);
        check_board(&db.get_board_entry(&entry.project_file_id).unwrap());
        let locations = db
            .list_project_board_entries(&entry.project_file_id)
            .unwrap();
        assert_eq!(locations.len(), 1);
        check_board(&locations[0]);
    }

    let library = db.browse_library(&query, &LibraryView::default()).unwrap();
    assert_eq!(library.locations.len(), names.len());
    for row in &library.locations {
        check_compact(&row.relative_path, row.compact.as_ref().unwrap());
    }
    for view in [
        LibraryView {
            created_from: Some("2026-03-01".into()),
            ..Default::default()
        },
        LibraryView {
            created_to: Some("2026-03-31".into()),
            ..Default::default()
        },
    ] {
        let filtered = db.browse_library(&query, &view).unwrap();
        assert_eq!(filtered.locations.len(), 1);
        assert_eq!(filtered.locations[0].relative_path, "other-era.flp");
    }
    for sort in [LibrarySort::CreatedOldest, LibrarySort::CreatedNewest] {
        let view = LibraryView {
            sort,
            ..Default::default()
        };
        let mut query = LibraryQuery {
            page_size: 2,
            ..query.clone()
        };
        let mut ordered = Vec::new();
        loop {
            let page = db.browse_library(&query, &view).unwrap();
            ordered.extend(page.locations.into_iter().map(|row| row.relative_path));
            if !page.has_more {
                break;
            }
            query.cursor = page.next_cursor;
            query.snapshot = Some(page.snapshot);
            assert!(ordered.len() < names.len(), "cursor did not advance");
        }
        assert_eq!(ordered.len(), names.len());
        assert_eq!(
            ordered
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            names.len()
        );
        let dated = if sort == LibrarySort::CreatedOldest {
            ordered.last()
        } else {
            ordered.first()
        };
        assert_eq!(dated.map(String::as_str), Some("other-era.flp"), "{sort:?}");
    }
}

#[test]
fn library_query_is_bounded_cursored_and_snapshot_stable() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("library-session", 1).unwrap();
    let first_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("library-session", 3, 100)
        .unwrap()
        .unwrap();
    assert_eq!(first.job.id, first_job.job_id);
    publish_observations(
        &mut database,
        &first,
        4,
        &[
            staged_observation("a.flp", 1, 1, None),
            staged_observation("b.flp", 1, 1, None),
            staged_observation("c.flp", 1, 1, None),
        ],
    );

    let page_one = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 2,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(
        page_one
            .locations
            .iter()
            .map(|location| location.locator_key.clone())
            .collect::<Vec<_>>(),
        vec![v1_key("a.flp"), v1_key("b.flp")]
    );
    assert!(page_one.has_more);
    let cursor = page_one.next_cursor.clone().unwrap();

    let page_two = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 2,
            cursor: Some(cursor),
            snapshot: Some(page_one.snapshot.clone()),
        })
        .unwrap();
    assert_eq!(page_two.locations.len(), 1);
    assert_eq!(page_two.locations[0].locator_key, v1_key("c.flp"));
    assert!(!page_two.has_more);
    assert!(page_two.next_cursor.is_some());

    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: MAX_LIBRARY_PAGE_SIZE + 1,
            cursor: None,
            snapshot: None,
        }),
        Err(StorageError::InvalidSchema)
    ));
    let mut stale_snapshot = page_one.snapshot.clone();
    stale_snapshot.last_successful_at_ms = Some(999);
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 2,
            cursor: None,
            snapshot: Some(stale_snapshot),
        }),
        Err(StorageError::StaleCursor)
    ));

    let next_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let next = database
        .lease_next_scan("library-session", 7, 100)
        .unwrap()
        .unwrap();
    assert_eq!(next.job.id, next_job.job_id);
    publish_observations(
        &mut database,
        &next,
        8,
        &[staged_observation("d.flp", 1, 1, None)],
    );
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root.id,
            page_size: 2,
            cursor: Some(page_one.next_cursor.unwrap()),
            snapshot: Some(page_one.snapshot),
        }),
        Err(StorageError::StaleCursor)
    ));
}

#[test]
fn library_cursor_survives_failed_and_cancelled_runs() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("cursor-outcome-session", 1)
        .unwrap();

    let initial_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let initial = database
        .lease_next_scan("cursor-outcome-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &initial,
        4,
        &[
            staged_observation("a.flp", 1, 1, None),
            staged_observation("b.flp", 1, 1, None),
        ],
    );
    assert_eq!(
        database.scan_job(&initial_job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    let first_page = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 1,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    let cursor = first_page.next_cursor.clone().unwrap();
    let snapshot = first_page.snapshot.clone();

    let failed_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let failed = database
        .lease_next_scan("cursor-outcome-session", 7, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &failed.run.id,
            "cursor-outcome-session",
            &failed.run.lease_token,
            8,
            &[staged_observation("failed.flp", 1, 1, None)],
        )
        .unwrap();
    assert_eq!(
        database
            .finish_scan_run(
                &failed.run.id,
                "cursor-outcome-session",
                &failed.run.lease_token,
                9,
                ScanRunOutcome::Failed,
            )
            .unwrap(),
        ScanRunState::Failed
    );
    assert_eq!(
        database.scan_job(&failed_job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    let after_failed = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 1,
            cursor: Some(cursor.clone()),
            snapshot: Some(snapshot.clone()),
        })
        .unwrap();
    assert_eq!(after_failed.snapshot, snapshot);
    assert_eq!(after_failed.locations.len(), 1);
    assert_eq!(after_failed.locations[0].locator_key, v1_key("b.flp"));
    assert!(!after_failed.has_more);

    let cancelled_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let cancelled = database
        .lease_next_scan("cursor-outcome-session", 11, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &cancelled.run.id,
            "cursor-outcome-session",
            &cancelled.run.lease_token,
            12,
            &[staged_observation("cancelled.flp", 1, 1, None)],
        )
        .unwrap();
    assert_eq!(
        database
            .request_scan_cancellation(&cancelled.run.id, 13)
            .unwrap(),
        ScanRunState::Running
    );
    assert_eq!(
        database
            .finish_scan_run(
                &cancelled.run.id,
                "cursor-outcome-session",
                &cancelled.run.lease_token,
                14,
                ScanRunOutcome::Cancelled,
            )
            .unwrap(),
        ScanRunState::Cancelled
    );
    assert_eq!(
        database.scan_job(&cancelled_job.job_id).unwrap().state,
        ScanJobState::Cancelled
    );
    let after_cancelled = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id,
            page_size: 1,
            cursor: Some(cursor),
            snapshot: Some(after_failed.snapshot.clone()),
        })
        .unwrap();
    assert_eq!(after_cancelled.snapshot, after_failed.snapshot);
    assert_eq!(after_cancelled.locations.len(), 1);
    assert_eq!(after_cancelled.locations[0].locator_key, v1_key("b.flp"));
    assert!(!after_cancelled.has_more);
}

#[test]
fn publication_rejects_stale_or_cancelled_runs_without_touching_committed_rows() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("fence-session", 1).unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("fence-session", 3, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &lease.run.id,
            "fence-session",
            &lease.run.lease_token,
            4,
            &[staged_observation("stale.flp", 1, 1, None)],
        )
        .unwrap();
    assert!(matches!(
        database.publish_scan_run(&lease.run.id, "fence-session", "stale-token", 5),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Open
    );
    database
        .request_scan_cancellation(&lease.run.id, 5)
        .unwrap();
    assert!(matches!(
        database.publish_scan_run(&lease.run.id, "fence-session", &lease.run.lease_token, 6),
        Err(StorageError::Conflict)
    ));
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Discarded
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Running
    );

    let next = database
        .enqueue_scan(&root.id, ScanKind::Manual, 7)
        .unwrap();
    assert!(next.coalesced);
    database.cancel_scan_job(&job.job_id, 8).unwrap();
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Running
    );
}

#[test]
fn publication_rolls_back_visible_rows_and_ledger_on_apply_failure() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("rollback-session", 1).unwrap();
    let first_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("rollback-session", 3, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &first.run.id,
            "rollback-session",
            &first.run.lease_token,
            4,
            &[staged_observation("old.flp", 1, 1, None)],
        )
        .unwrap();
    database
        .publish_scan_run(&first.run.id, "rollback-session", &first.run.lease_token, 5)
        .unwrap();
    let committed_before = database.list_published_locations(&root.id).unwrap();
    let marker_before = database.scan_root_publication(&root.id).unwrap();

    let second_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let second = database
        .lease_next_scan("rollback-session", 7, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &second.run.id,
            "rollback-session",
            &second.run.lease_token,
            8,
            &[staged_observation("new.flp", 2, 2, None)],
        )
        .unwrap();
    database
        .connection
        .execute_batch(
            "CREATE TRIGGER fail_publication_project_file
             BEFORE INSERT ON project_file
             BEGIN SELECT RAISE(ABORT, 'injected publication failure'); END;",
        )
        .unwrap();
    assert!(matches!(
        database.publish_scan_run(
            &second.run.id,
            "rollback-session",
            &second.run.lease_token,
            9,
        ),
        Err(StorageError::Database(_))
    ));
    database
        .connection
        .execute_batch("DROP TRIGGER fail_publication_project_file;")
        .unwrap();
    assert_eq!(
        database.list_published_locations(&root.id).unwrap(),
        committed_before
    );
    assert_eq!(
        database.scan_root_publication(&root.id).unwrap(),
        marker_before
    );
    assert_eq!(
        database.scan_run(&second.run.id).unwrap().state,
        ScanRunState::Running
    );
    assert_eq!(
        database.scan_job(&second_job.job_id).unwrap().state,
        ScanJobState::Running
    );
    assert_eq!(
        database.scan_staging(&second.run.id).unwrap().state,
        ScanStageState::Open
    );
    database
        .publish_scan_run(
            &second.run.id,
            "rollback-session",
            &second.run.lease_token,
            10,
        )
        .unwrap();
    let committed_after = database.list_published_locations(&root.id).unwrap();
    assert_eq!(committed_after.len(), 2);
    assert!(
        committed_after
            .iter()
            .any(|location| location.locator_key == v1_key("old.flp"))
    );
    assert!(
        committed_after
            .iter()
            .any(|location| location.locator_key == v1_key("new.flp"))
    );
    assert_eq!(
        database.scan_job(&first_job.job_id).unwrap().state,
        ScanJobState::Completed
    );
}

#[test]
fn recovery_discards_open_staging_and_root_removal_detaches_history() {
    let source_directory = TestDirectory::new();
    let (backup, root_id, run_id) = {
        let mut database = Database::open(source_directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        database.begin_scan_session("recovery-session", 1).unwrap();
        let _job = database
            .enqueue_scan(&root.id, ScanKind::Manual, 2)
            .unwrap();
        let lease = database
            .lease_next_scan("recovery-session", 3, 100)
            .unwrap()
            .unwrap();
        database
            .stage_scan_observations(
                &lease.run.id,
                "recovery-session",
                &lease.run.lease_token,
                4,
                &[staged_observation("history.flp", 1, 1, Some("history"))],
            )
            .unwrap();
        let backup = database.create_backup().unwrap();
        (backup, root.id, lease.run.id)
    };
    let recovered_directory = TestDirectory::new();
    let mut recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
    assert_eq!(
        recovered.scan_staging(&run_id).unwrap().state,
        ScanStageState::Discarded
    );
    assert_eq!(
        recovered.scan_run(&run_id).unwrap().state,
        ScanRunState::Interrupted
    );
    assert!(
        recovered
            .list_published_locations(&root_id)
            .unwrap()
            .is_empty()
    );

    let root = recovered.list_scan_roots().unwrap().remove(0);
    recovered.begin_scan_session("detach-session", 20).unwrap();
    let job = recovered
        .enqueue_scan(&root.id, ScanKind::Manual, 21)
        .unwrap();
    let queued = recovered.scan_job(&job.job_id).unwrap();
    let lease = recovered
        .lease_next_scan("detach-session", queued.not_before_ms, 100)
        .unwrap()
        .unwrap();
    let staged_at = queued.not_before_ms + 1;
    recovered
        .stage_scan_observations(
            &lease.run.id,
            "detach-session",
            &lease.run.lease_token,
            staged_at,
            &[staged_observation("history.flp", 1, 1, Some("history"))],
        )
        .unwrap();
    recovered
        .publish_scan_run(
            &lease.run.id,
            "detach-session",
            &lease.run.lease_token,
            staged_at + 1,
        )
        .unwrap();
    recovered
        .remove_scan_root_at(&root.id, staged_at + 2)
        .unwrap();
    let detached = recovered.list_detached_locations().unwrap();
    assert_eq!(detached.len(), 1);
    assert_eq!(detached[0].scan_root_id, None);
    assert_eq!(
        detached[0].detached_scan_root_id.as_deref(),
        Some(root.id.as_str())
    );
    assert_eq!(detached[0].presence, FilePresence::Present);
    assert_eq!(
        recovered.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Completed
    );

    let replacement = recovered
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    assert_ne!(replacement.id, root.id);
    assert!(
        recovered
            .list_published_locations(&replacement.id)
            .unwrap()
            .is_empty()
    );
    assert_eq!(recovered.list_detached_locations().unwrap().len(), 1);
}

#[test]
fn conflicting_duplicates_across_batches_invalidate_prior_staging() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("conflict-session", 1).unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("conflict-session", 3, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &lease.run.id,
            "conflict-session",
            &lease.run.lease_token,
            4,
            &[staged_observation("same.flp", 1, 1, Some("first"))],
        )
        .unwrap();

    assert!(matches!(
        database.stage_scan_observations(
            &lease.run.id,
            "conflict-session",
            &lease.run.lease_token,
            5,
            &[staged_observation("same.flp", 2, 1, Some("second"))],
        ),
        Err(StorageError::StagingRejected)
    ));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Discarded
    );
    assert_eq!(
        database
            .scan_run(&lease.run.id)
            .unwrap()
            .error_code
            .as_deref(),
        Some("staging_rejected")
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert!(matches!(
        database.publish_scan_run(&lease.run.id, "conflict-session", &lease.run.lease_token, 6,),
        Err(StorageError::Conflict)
    ));
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn retryable_staging_sql_failure_keeps_the_prior_stage_open() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("retryable-stage-session", 1)
        .unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("retryable-stage-session", 3, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &lease.run.id,
            "retryable-stage-session",
            &lease.run.lease_token,
            4,
            &[staged_observation("first.flp", 1, 1, None)],
        )
        .unwrap();
    database
        .connection
        .execute_batch(
            "CREATE TRIGGER fail_stage_insert
             BEFORE INSERT ON scan_stage_observation
             BEGIN SELECT RAISE(ABORT, 'injected staging failure'); END;",
        )
        .unwrap();
    assert!(matches!(
        database.stage_scan_observations(
            &lease.run.id,
            "retryable-stage-session",
            &lease.run.lease_token,
            5,
            &[staged_observation("second.flp", 1, 1, None)],
        ),
        Err(StorageError::Database(_))
    ));
    database
        .connection
        .execute_batch("DROP TRIGGER fail_stage_insert;")
        .unwrap();
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Open
    );
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().record_count,
        1
    );
    database
        .stage_scan_observations(
            &lease.run.id,
            "retryable-stage-session",
            &lease.run.lease_token,
            6,
            &[staged_observation("second.flp", 1, 1, None)],
        )
        .unwrap();
    database
        .publish_scan_run(
            &lease.run.id,
            "retryable-stage-session",
            &lease.run.lease_token,
            7,
        )
        .unwrap();
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    assert_eq!(
        database.list_published_locations(&root.id).unwrap().len(),
        2
    );
}

#[test]
fn staging_batches_enforce_record_and_path_budgets_before_writing() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("quota-session", 1).unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("quota-session", 3, 100)
        .unwrap()
        .unwrap();

    let mut next_index = 0usize;
    for batch in 0..(MAX_STAGED_RECORDS as usize / MAX_STAGED_BATCH_RECORDS) {
        let observations: Vec<_> = (0..MAX_STAGED_BATCH_RECORDS)
            .map(|offset| {
                let index = next_index + offset;
                staged_observation(&format!("bounded-{batch}-{index}.flp"), 1, 1, None)
            })
            .collect();
        database
            .stage_scan_observations(
                &lease.run.id,
                "quota-session",
                &lease.run.lease_token,
                6 + batch as i64,
                &observations,
            )
            .unwrap();
        next_index += MAX_STAGED_BATCH_RECORDS;
    }
    let remainder = MAX_STAGED_RECORDS as usize % MAX_STAGED_BATCH_RECORDS;
    let observations: Vec<_> = (0..remainder)
        .map(|offset| {
            staged_observation(
                &format!("bounded-remainder-{}.flp", next_index + offset),
                1,
                1,
                None,
            )
        })
        .collect();
    database
        .stage_scan_observations(
            &lease.run.id,
            "quota-session",
            &lease.run.lease_token,
            100,
            &observations,
        )
        .unwrap();
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().record_count,
        MAX_STAGED_RECORDS
    );

    assert!(matches!(
        database.stage_scan_observations(
            &lease.run.id,
            "quota-session",
            &lease.run.lease_token,
            101,
            &[staged_observation("over-budget.flp", 1, 1, None)],
        ),
        Err(StorageError::StagingRejected)
    ));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Discarded
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn staging_path_budget_after_prior_batch_is_terminal() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("path-quota-session", 1)
        .unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("path-quota-session", 3, 100)
        .unwrap()
        .unwrap();

    let prefix = "p".repeat(32_000);
    let prior_batch: Vec<_> = (0..65)
        .map(|index| staged_observation(&format!("{prefix}-{index}"), 1, 1, None))
        .collect();
    database
        .stage_scan_observations(
            &lease.run.id,
            "path-quota-session",
            &lease.run.lease_token,
            4,
            &prior_batch,
        )
        .unwrap();
    assert!(database.scan_staging(&lease.run.id).unwrap().path_bytes < MAX_STAGED_PATH_BYTES);

    assert!(matches!(
        database.stage_scan_observations(
            &lease.run.id,
            "path-quota-session",
            &lease.run.lease_token,
            5,
            &[staged_observation(
                &format!("{prefix}-overflow"),
                1,
                1,
                None
            )],
        ),
        Err(StorageError::StagingRejected)
    ));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Discarded
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn integration_locator_keys_preserve_case_renames_and_case_sensitive_aliases() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("locator-session", 1).unwrap();

    let first_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("locator-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &first,
        4,
        &[exact_observation(
            "v1:i:projects/i:foo.flp",
            "Projects\\Foo.flp",
            10,
            1_000_000_001,
            Some(EncodedIdentity {
                volume_serial: "7".to_owned(),
                file_id: "9".to_owned(),
            }),
        )],
    );
    let before = database.list_published_locations(&root.id).unwrap();
    let before_id = before[0].id.clone();
    let before_project = before[0].project_file_id.clone();

    let second_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    assert_ne!(first_job.job_id, second_job.job_id);
    let second = database
        .lease_next_scan("locator-session", 7, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &second,
        8,
        &[exact_observation(
            "v1:i:projects/i:foo.flp",
            "Projects\\foo.flp",
            10,
            1_000_000_999,
            Some(EncodedIdentity {
                volume_serial: "7".to_owned(),
                file_id: "9".to_owned(),
            }),
        )],
    );
    let renamed = database.list_published_locations(&root.id).unwrap();
    assert_eq!(renamed.len(), 1);
    assert_eq!(renamed[0].id, before_id);
    assert_eq!(renamed[0].project_file_id, before_project);
    assert_eq!(renamed[0].relative_path, "Projects\\foo.flp");
    assert_eq!(renamed[0].presence, FilePresence::Present);

    // The storage boundary receives distinct keys for a Windows
    // case-sensitive directory; it does not infer that mode from spelling.
    let third_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let third = database
        .lease_next_scan("locator-session", 11, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &third,
        12,
        &[
            exact_observation("v1:s:Projects/s:Foo.flp", "Projects\\Foo.flp", 1, 1, None),
            exact_observation("v1:s:Projects/s:foo.flp", "Projects\\foo.flp", 1, 1, None),
        ],
    );
    let locations = database.list_published_locations(&root.id).unwrap();
    assert_eq!(locations.len(), 3);
    assert_eq!(
        locations
            .iter()
            .map(|location| location.locator_key.as_str())
            .collect::<Vec<_>>(),
        [
            "v1:i:projects/i:foo.flp",
            "v1:s:Projects/s:Foo.flp",
            "v1:s:Projects/s:foo.flp"
        ]
    );
    assert_eq!(
        database.scan_job(&third_job.job_id).unwrap().state,
        ScanJobState::Completed
    );
}

#[test]
fn integration_identity_timestamp_and_numeric_bounds_are_checked() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("numeric-session", 1).unwrap();
    let maximum_identity = EncodedIdentity {
        volume_serial: u64::MAX.to_string(),
        file_id: u128::MAX.to_string(),
    };
    let encoded = serde_json::to_value(&maximum_identity).unwrap();
    assert_eq!(encoded["volumeSerial"], u64::MAX.to_string());
    assert_eq!(encoded["fileId"], u128::MAX.to_string());
    let observation_json = serde_json::to_value(exact_observation(
        "v1:i:encoded/i:json",
        "json.flp",
        u64::MAX,
        i128::MAX,
        None,
    ))
    .unwrap();
    assert_eq!(observation_json["modifiedAtNs"], i128::MAX.to_string());
    assert_eq!(observation_json["byteSize"], u64::MAX.to_string());
    assert!(observation_json["byteSize"].is_string());
    assert!(observation_json["modifiedAtNs"].is_string());

    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("numeric-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &first,
        4,
        &[exact_observation(
            "v1:i:encoded/i:one",
            "one.flp",
            i64::MAX as u64,
            i64::MIN as i128,
            Some(maximum_identity.clone()),
        )],
    );
    let committed = database.list_published_locations(&root.id).unwrap();
    assert_eq!(committed[0].byte_size, i64::MAX as u64);
    assert_eq!(committed[0].modified_at_ns, i64::MIN);
    assert_eq!(committed[0].identity, Some(maximum_identity.clone()));

    let second_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let second = database
        .lease_next_scan("numeric-session", 7, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &second,
        8,
        &[exact_observation(
            "v1:i:encoded/i:one",
            "one.flp",
            i64::MAX as u64,
            i64::MIN as i128 + 1,
            Some(maximum_identity.clone()),
        )],
    );
    assert_eq!(
        database.list_published_locations(&root.id).unwrap()[0].modified_at_ns,
        i64::MIN + 1
    );
    assert_eq!(
        database.scan_job(&second_job.job_id).unwrap().state,
        ScanJobState::Completed
    );

    let out_of_range_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 10)
        .unwrap();
    let out_of_range = database
        .lease_next_scan("numeric-session", 11, 100)
        .unwrap()
        .unwrap();
    assert!(matches!(
        database.stage_scan_observations(
            &out_of_range.run.id,
            "numeric-session",
            &out_of_range.run.lease_token,
            12,
            &[exact_observation(
                "v1:i:encoded/i:one",
                "one.flp",
                i64::MAX as u64 + 1,
                i64::MAX as i128 + 1,
                Some(maximum_identity.clone()),
            )],
        ),
        Err(StorageError::StagingRejected)
    ));
    assert_eq!(
        database.scan_job(&out_of_range_job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert_eq!(
        database.list_published_locations(&root.id).unwrap()[0].modified_at_ns,
        i64::MIN + 1
    );

    let malformed_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 14)
        .unwrap();
    let malformed = database
        .lease_next_scan("numeric-session", 15, 100)
        .unwrap()
        .unwrap();
    assert!(matches!(
        database.stage_scan_observations(
            &malformed.run.id,
            "numeric-session",
            &malformed.run.lease_token,
            16,
            &[exact_observation(
                "v1:i:encoded/i:bad",
                "bad.flp",
                1,
                1,
                Some(EncodedIdentity {
                    volume_serial: "01".to_owned(),
                    file_id: "340282366920938463463374607431768211456".to_owned(),
                }),
            )],
        ),
        Err(StorageError::StagingRejected)
    ));
    assert_eq!(
        database.scan_job(&malformed_job.job_id).unwrap().state,
        ScanJobState::Failed
    );
}

#[test]
fn publication_round_trips_maximum_modified_at_ns() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("maximum-timestamp-session", 1)
        .unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("maximum-timestamp-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &lease,
        4,
        &[exact_observation(
            "v1:i:maximum.flp",
            "maximum.flp",
            1,
            i64::MAX as i128,
            None,
        )],
    );

    let locations = database.list_published_locations(&root.id).unwrap();
    assert_eq!(locations.len(), 1);
    assert_eq!(locations[0].modified_at_ns, i64::MAX);
    let page = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id,
            page_size: 1,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(page.locations[0].modified_at_ns, i64::MAX);
}

#[test]
fn integration_library_pages_are_root_scoped_and_snapshot_bound() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root_a = database.add_scan_root("A", "C:\\Music\\A").unwrap();
    let root_b = database.add_scan_root("B", "C:\\Music\\B").unwrap();
    database
        .begin_scan_session("library-contract-session", 1)
        .unwrap();

    let a_job = database
        .enqueue_scan(&root_a.id, ScanKind::Manual, 2)
        .unwrap();
    let a = database
        .lease_next_scan("library-contract-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &a,
        4,
        &[
            staged_observation("a.flp", 1, 1, None),
            staged_observation("b.flp", 1, 1, None),
        ],
    );
    assert_eq!(
        database.scan_job(&a_job.job_id).unwrap().state,
        ScanJobState::Completed
    );

    let b_job = database
        .enqueue_scan(&root_b.id, ScanKind::Manual, 6)
        .unwrap();
    let b = database
        .lease_next_scan("library-contract-session", 7, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &b,
        8,
        &[staged_observation("only-b.flp", 1, 1, None)],
    );
    assert_eq!(
        database.scan_job(&b_job.job_id).unwrap().state,
        ScanJobState::Completed
    );

    let page_a = database
        .query_library(&LibraryQuery {
            scan_root_id: root_a.id.clone(),
            page_size: 1,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    let cursor_a = page_a.next_cursor.clone().unwrap();
    let page_b = database
        .query_library(&LibraryQuery {
            scan_root_id: root_b.id.clone(),
            page_size: 1,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(page_b.scan_root_id, root_b.id);
    assert_eq!(page_b.locations.len(), 1);
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root_b.id.clone(),
            page_size: 1,
            cursor: Some(cursor_a.clone()),
            snapshot: Some(page_a.snapshot.clone()),
        }),
        Err(StorageError::InvalidCursor)
    ));
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root_a.id.clone(),
            page_size: 1,
            cursor: Some(cursor_a.clone()),
            snapshot: None,
        }),
        Err(StorageError::InvalidCursor)
    ));
    let mut malformed_cursor = cursor_a.clone();
    malformed_cursor.locator_key.push('\0');
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root_a.id.clone(),
            page_size: 1,
            cursor: Some(malformed_cursor),
            snapshot: Some(page_a.snapshot.clone()),
        }),
        Err(StorageError::InvalidCursor)
    ));

    // Publishing another root does not change root A's committed snapshot.
    database
        .enqueue_scan(&root_b.id, ScanKind::Manual, 10)
        .unwrap();
    let b_follow_up = database
        .lease_next_scan("library-contract-session", 11, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &b_follow_up,
        12,
        &[staged_observation("only-b.flp", 2, 2, None)],
    );
    assert_eq!(
        database
            .query_library(&LibraryQuery {
                scan_root_id: root_a.id.clone(),
                page_size: 1,
                cursor: Some(cursor_a.clone()),
                snapshot: Some(page_a.snapshot.clone()),
            })
            .unwrap()
            .locations
            .len(),
        1
    );

    // A publication in the queried root expires the old cursor atomically.
    database
        .enqueue_scan(&root_a.id, ScanKind::Manual, 14)
        .unwrap();
    let a_follow_up = database
        .lease_next_scan("library-contract-session", 15, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &a_follow_up,
        16,
        &[
            staged_observation("a.flp", 1, 1, None),
            staged_observation("b.flp", 1, 1, None),
        ],
    );
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root_a.id.clone(),
            page_size: 1,
            cursor: Some(cursor_a),
            snapshot: Some(page_a.snapshot),
        }),
        Err(StorageError::StaleCursor)
    ));
    let restarted = database
        .query_library(&LibraryQuery {
            scan_root_id: root_a.id,
            page_size: 200,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(restarted.locations.len(), 2);
}

#[test]
fn integration_cancellation_uses_job_before_lease_and_run_after_lease() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("cancel-contract-session", 1)
        .unwrap();

    let queued = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    assert!(matches!(
        database.scan_run(&queued.job_id),
        Err(StorageError::NotFound)
    ));
    assert_eq!(
        database.cancel_scan_job(&queued.job_id, 3).unwrap(),
        ScanJobState::Cancelled
    );
    assert!(
        database
            .lease_next_scan("cancel-contract-session", 4, 100)
            .unwrap()
            .is_none()
    );

    let leased_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 5)
        .unwrap();
    let leased = database
        .lease_next_scan("cancel-contract-session", 6, 100)
        .unwrap()
        .unwrap();
    assert_eq!(leased.run.scan_job_id, leased_job.job_id);
    assert_ne!(leased.run.id, leased_job.job_id);
    database
        .begin_scan_staging(
            &leased.run.id,
            "cancel-contract-session",
            &leased.run.lease_token,
            7,
        )
        .unwrap();
    database
        .stage_scan_observations(
            &leased.run.id,
            "cancel-contract-session",
            &leased.run.lease_token,
            8,
            &[staged_observation("cancelled.flp", 1, 1, None)],
        )
        .unwrap();
    assert_eq!(
        database.cancel_scan_job(&leased_job.job_id, 9).unwrap(),
        ScanJobState::Running
    );
    assert!(matches!(
        database.publish_scan_run(
            &leased.run.id,
            "cancel-contract-session",
            &leased.run.lease_token,
            10,
        ),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        database
            .finish_scan_run(
                &leased.run.id,
                "cancel-contract-session",
                &leased.run.lease_token,
                11,
                ScanRunOutcome::Cancelled,
            )
            .unwrap(),
        ScanRunState::Cancelled
    );
    assert_eq!(
        database.scan_job(&leased_job.job_id).unwrap().state,
        ScanJobState::Cancelled
    );
    assert_eq!(
        database.scan_run(&leased.run.id).unwrap().state,
        ScanRunState::Cancelled
    );
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );

    // Commit order decides the race: publication committed before cancellation
    // stays completed and the late cancellation reports that outcome.
    let final_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 12)
        .unwrap();
    let decided = database
        .lease_next_scan("cancel-contract-session", 13, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &decided,
        14,
        &[staged_observation("final.flp", 1, 1, None)],
    );
    assert_eq!(
        database.scan_job(&final_job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    assert_eq!(
        database.cancel_scan_job(&final_job.job_id, 15).unwrap(),
        ScanJobState::Completed
    );
    assert_eq!(
        database.list_published_locations(&root.id).unwrap().len(),
        1
    );
}

#[test]
fn integration_canonical_decimal_and_locator_key_shape_are_enforced() {
    // JSON DTO: canonical decimal strings round-trip; numbers, leading zeros,
    // explicit signs, and partial identities never parse.
    let valid = serde_json::json!({
        "locatorKey": "v1:i:projects/i:a.flp",
        "relativePath": "Projects\\a.flp",
        "byteSize": "18446744073709551615",
        "modifiedAtNs": "-1700000000000000000",
        "identity": {"volumeSerial": "7", "fileId": "9"},
    });
    let parsed: ScanObservation = serde_json::from_value(valid).unwrap();
    assert_eq!(parsed.byte_size, u64::MAX);
    assert_eq!(parsed.modified_at_ns, -1_700_000_000_000_000_000);

    let observation = |byte_size: serde_json::Value,
                       modified_at_ns: serde_json::Value,
                       identity: serde_json::Value| {
        serde_json::json!({
            "locatorKey": "v1:i:projects/i:a.flp",
            "relativePath": "a.flp",
            "byteSize": byte_size,
            "modifiedAtNs": modified_at_ns,
            "identity": identity,
        })
    };
    let full_identity = serde_json::json!({"volumeSerial": "7", "fileId": "9"});
    for invalid in [
        observation(
            serde_json::json!(1),
            serde_json::json!("1"),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("01"),
            serde_json::json!("1"),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("+1"),
            serde_json::json!("1"),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("-1"),
            serde_json::json!("1"),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("1"),
            serde_json::json!(1),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("1"),
            serde_json::json!("+1"),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("1"),
            serde_json::json!("-0"),
            full_identity.clone(),
        ),
        observation(
            serde_json::json!("1"),
            serde_json::json!("1"),
            serde_json::json!({"volumeSerial": "7"}),
        ),
        observation(
            serde_json::json!("1"),
            serde_json::json!("1"),
            serde_json::json!({"volumeSerial": "07", "fileId": "9"}),
        ),
        observation(
            serde_json::json!("1"),
            serde_json::json!("1"),
            serde_json::json!({"volumeSerial": "7", "fileId": "340282366920938463463374607431768211456"}),
        ),
    ] {
        assert!(
            serde_json::from_value::<ScanObservation>(invalid).is_err(),
            "non-canonical JSON observation must not parse"
        );
    }

    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("shape-session", 1).unwrap();

    fn attempt(
        database: &mut Database,
        root_id: &str,
        at: i64,
        observations: Vec<ScanObservation>,
    ) -> (String, std::result::Result<ScanStaging, StorageError>) {
        let job_id = database
            .enqueue_scan(root_id, ScanKind::Manual, at)
            .unwrap()
            .job_id;
        let lease = database
            .lease_next_scan("shape-session", at + 1, 100)
            .unwrap()
            .unwrap();
        let result = database.stage_scan_observations(
            &lease.run.id,
            "shape-session",
            &lease.run.lease_token,
            at + 2,
            &observations,
        );
        (job_id, result)
    }

    // Baseline: mixed-mode and percent-encoded (NFC Unicode) keys are valid.
    let baseline_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let baseline = database
        .lease_next_scan("shape-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &baseline,
        4,
        &[
            exact_observation(
                "v1:i:shared/s:BuildOutput/i:artifact.flp",
                "artifact.flp",
                3,
                3,
                None,
            ),
            exact_observation("v1:i:caf%C3%A9.flp", "caf\u{e9}.flp", 4, 4, None),
            exact_observation("v1:i:lower%c3%a9.flp", "lower-caf\u{e9}.flp", 5, 5, None),
        ],
    );
    assert_eq!(
        database.scan_job(&baseline_job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    let committed = database.list_published_locations(&root.id).unwrap();
    assert_eq!(committed.len(), 3);

    // Every malformed key rejects its run without touching committed rows.
    let invalid_keys = [
        "Projects/foo.flp",
        "ci:projects:foo.flp",
        "v1:",
        "v1:i:",
        "v1:x:foo.flp",
        "v1:i:foo/bar",
        "v1:i:a//i:b",
        "v1:i:a\\b",
        "v1:i:caf\u{e9}.flp",
        "v1:i:bad%2.flp",
        "v1:i:bad%zz.flp",
        "v1:i:ok.flp%",
    ];
    let mut at = 10_i64;
    for key in invalid_keys {
        let (job_id, result) = attempt(
            &mut database,
            &root.id,
            at,
            vec![exact_observation(key, "a.flp", 1, 1, None)],
        );
        assert!(
            matches!(result, Err(StorageError::StagingRejected)),
            "key must reject: {key}"
        );
        assert_eq!(
            database.scan_job(&job_id).unwrap().state,
            ScanJobState::Failed
        );
        at += 4;
    }

    // Over-length keys reject; the exact 32 KiB maximum stages cleanly.
    let over_key = format!("v1:i:{}", "a".repeat(32_768 - 4));
    assert_eq!(over_key.len(), 32_769);
    let (job_id, result) = attempt(
        &mut database,
        &root.id,
        at,
        vec![exact_observation(&over_key, "a.flp", 1, 1, None)],
    );
    assert!(matches!(result, Err(StorageError::StagingRejected)));
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Failed
    );
    at += 4;

    let max_key = format!("v1:i:{}", "a".repeat(32_768 - 5));
    assert_eq!(max_key.len(), 32_768);
    database
        .enqueue_scan(&root.id, ScanKind::Manual, at)
        .unwrap();
    let max_lease = database
        .lease_next_scan("shape-session", at + 1, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &max_lease.run.id,
            "shape-session",
            &max_lease.run.lease_token,
            at + 2,
            &[exact_observation(&max_key, "max.flp", 1, 1, None)],
        )
        .unwrap();
    database
        .finish_scan_run(
            &max_lease.run.id,
            "shape-session",
            &max_lease.run.lease_token,
            at + 3,
            ScanRunOutcome::Cancelled,
        )
        .unwrap();
    at += 4;

    // u64::MAX is valid JSON but exceeds the SQLite i64 byte-size boundary.
    let (job_id, result) = attempt(
        &mut database,
        &root.id,
        at,
        vec![exact_observation(
            "v1:i:projects/i:big.flp",
            "big.flp",
            u64::MAX,
            1,
            None,
        )],
    );
    assert!(matches!(result, Err(StorageError::StagingRejected)));
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Failed
    );
    at += 4;

    // Duplicate keys in one batch reject the whole run with no partial rows.
    let duplicate = exact_observation("v1:i:projects/i:dup.flp", "dup.flp", 1, 1, None);
    let (job_id, result) = attempt(
        &mut database,
        &root.id,
        at,
        vec![duplicate.clone(), duplicate],
    );
    assert!(matches!(result, Err(StorageError::StagingRejected)));
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Failed
    );

    assert_eq!(
        database.list_published_locations(&root.id).unwrap(),
        committed
    );
}

#[test]
fn integration_staging_is_never_visible_to_library_reads() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("invisible-session", 1).unwrap();

    let first_job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let first = database
        .lease_next_scan("invisible-session", 3, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &first,
        4,
        &[staged_observation("visible.flp", 1, 1, None)],
    );
    assert_eq!(
        database.scan_job(&first_job.job_id).unwrap().state,
        ScanJobState::Completed
    );

    let page = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 200,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(page.locations.len(), 1);
    let cursor = page.next_cursor.clone().unwrap();
    let snapshot = page.snapshot.clone();

    // Queued (unleased, unpublished) work does not expire the cursor.
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 6)
        .unwrap();
    let queued = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 200,
            cursor: Some(cursor.clone()),
            snapshot: Some(snapshot.clone()),
        })
        .unwrap();
    assert_eq!(queued.snapshot, snapshot);
    assert!(queued.locations.is_empty());
    assert!(!queued.has_more);

    // Staged-but-unpublished observations are invisible to every read shape.
    let staged = database
        .lease_next_scan("invisible-session", 7, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &staged.run.id,
            "invisible-session",
            &staged.run.lease_token,
            8,
            &[staged_observation("staged.flp", 2, 2, None)],
        )
        .unwrap();
    let reread = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 200,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(reread.snapshot, snapshot);
    assert_eq!(reread.locations.len(), 1);
    assert_eq!(reread.locations[0].locator_key, v1_key("visible.flp"));
    database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 200,
            cursor: Some(cursor.clone()),
            snapshot: Some(snapshot.clone()),
        })
        .unwrap();

    // Publication expires the old cursor atomically; restart sees both rows.
    database
        .publish_scan_run(
            &staged.run.id,
            "invisible-session",
            &staged.run.lease_token,
            9,
        )
        .unwrap();
    assert!(matches!(
        database.query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 200,
            cursor: Some(cursor),
            snapshot: Some(snapshot),
        }),
        Err(StorageError::StaleCursor)
    ));
    let restarted = database
        .query_library(&LibraryQuery {
            scan_root_id: root.id.clone(),
            page_size: 200,
            cursor: None,
            snapshot: None,
        })
        .unwrap();
    assert_eq!(restarted.locations.len(), 2);
}

#[test]
fn migration_quarantines_legacy_keys_and_first_v1_scan_retains_projects() {
    let directory = TestDirectory::new();
    let root_id = "legacy-projects-root".to_owned();
    {
        let fixture = Database::open_with_migrations(directory.path(), &MIGRATIONS[..4]).unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_root (id, display_name, canonical_path)
                 VALUES ('legacy-projects-root', 'Projects', 'C:\\Music\\Projects')",
                [],
            )
            .unwrap();
        // Populated v4 database: legacy display-ish paths, millisecond
        // timestamps, and unbounded legacy identities, including one Unicode
        // path and one non-canonical identity.
        fixture
            .connection
            .execute(
                "INSERT INTO project_file
                 (id, display_filename, extension, byte_size, modified_at_ms,
                  created_at_ms, updated_at_ms)
                 VALUES ('project-foo', 'Foo.flp', '.flp', 10, 1700000000000, 1, 1),
                        ('project-cafe', 'cafe.flp', '.flp', 20, 1700000001000, 1, 1),
                        ('project-bad', 'bad.flp', '.flp', 30, 1700000002000, 1, 1)",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO file_location
                 (id, project_file_id, scan_root_id, detached_scan_root_id,
                  normalized_path, relative_path, byte_size, modified_at_ms,
                  volume_id, filesystem_file_id, presence,
                  last_seen_scan_run_id, last_seen_at_ms, created_at_ms, updated_at_ms)
                 VALUES ('location-foo', 'project-foo', ?1, NULL,
                    'Projects\\Foo.flp', 'Projects\\Foo.flp', 10, 1700000000000,
                    7, '9', 'present', NULL, NULL, 1, 1),
                        ('location-cafe', 'project-cafe', ?1, NULL,
                    'Projets\\caf\u{e9}.flp', 'Projets\\caf\u{e9}.flp',
                    20, 1700000001000,
                    7, '123456789012345678901234567890', 'present', NULL, NULL, 1, 1),
                        ('location-bad', 'project-bad', ?1, NULL,
                    'Projects\\bad.flp', 'Projects\\bad.flp', 30, 1700000002000,
                    7, '007', 'present', NULL, NULL, 1, 1)",
                [&root_id],
            )
            .unwrap();
        drop(fixture);
    }

    let mut database = Database::open(directory.path()).unwrap();
    assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
    let migrated = database.list_published_locations(&root_id).unwrap();
    assert_eq!(migrated.len(), 3);

    // Legacy keys are quarantined, never promoted to v1:.
    let foo = migrated
        .iter()
        .find(|location| location.id == "location-foo")
        .unwrap();
    assert_eq!(foo.locator_key, "v0:legacy:Projects\\Foo.flp");
    assert_eq!(foo.relative_path, "Projects\\Foo.flp");
    assert_eq!(foo.modified_at_ns, 1_700_000_000_000_000_000);
    assert_eq!(
        foo.identity,
        Some(EncodedIdentity {
            volume_serial: "7".to_owned(),
            file_id: "9".to_owned(),
        })
    );
    let kept: String = database
        .connection
        .query_row(
            "SELECT normalized_path FROM file_location WHERE id = 'location-foo'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(kept, "Projects\\Foo.flp");

    // Non-ASCII legacy paths migrate without failing.
    let cafe = migrated
        .iter()
        .find(|location| location.id == "location-cafe")
        .unwrap();
    assert_eq!(cafe.locator_key, "v0:legacy:Projets\\caf\u{e9}.flp");
    assert_eq!(
        cafe.identity,
        Some(EncodedIdentity {
            volume_serial: "7".to_owned(),
            file_id: "123456789012345678901234567890".to_owned(),
        })
    );

    // Non-canonical historical identity becomes unavailable evidence.
    let bad = migrated
        .iter()
        .find(|location| location.id == "location-bad")
        .unwrap();
    assert_eq!(bad.locator_key, "v0:legacy:Projects\\bad.flp");
    assert_eq!(bad.identity, None);

    // First V1 scan: disjoint key space mints new locationIds, while the
    // qualified-identity evidence retains the project associations,
    // including across a case-only rename and a Unicode respelling.
    database
        .begin_scan_session("quarantine-session", 10)
        .unwrap();
    database
        .enqueue_scan(&root_id, ScanKind::Manual, 11)
        .unwrap();
    let lease = database
        .lease_next_scan("quarantine-session", 12, 100)
        .unwrap()
        .unwrap();
    publish_observations(
        &mut database,
        &lease,
        13,
        &[
            exact_observation(
                "v1:i:projects/i:foo.flp",
                "Projects\\foo.flp",
                11,
                1_700_000_001_000_000_000,
                Some(EncodedIdentity {
                    volume_serial: "7".to_owned(),
                    file_id: "9".to_owned(),
                }),
            ),
            exact_observation(
                "v1:i:projets/i:caf%C3%A9.flp",
                "Projets\\caf\u{e9}.flp",
                21,
                1_700_000_002_000_000_000,
                Some(EncodedIdentity {
                    volume_serial: "7".to_owned(),
                    file_id: "123456789012345678901234567890".to_owned(),
                }),
            ),
        ],
    );

    let after = database.list_published_locations(&root_id).unwrap();
    assert_eq!(after.len(), 5);
    let new_foo = after
        .iter()
        .find(|location| location.locator_key == "v1:i:projects/i:foo.flp")
        .unwrap();
    assert_ne!(new_foo.id, "location-foo");
    assert_eq!(new_foo.project_file_id, "project-foo");
    assert_eq!(new_foo.relative_path, "Projects\\foo.flp");
    assert_eq!(new_foo.presence, FilePresence::Present);
    let new_cafe = after
        .iter()
        .find(|location| location.locator_key == "v1:i:projets/i:caf%C3%A9.flp")
        .unwrap();
    assert_ne!(new_cafe.id, "location-cafe");
    assert_eq!(new_cafe.project_file_id, "project-cafe");
    assert_eq!(new_cafe.relative_path, "Projets\\caf\u{e9}.flp");
    for legacy_id in ["location-foo", "location-cafe", "location-bad"] {
        let legacy = after
            .iter()
            .find(|location| location.id == legacy_id)
            .unwrap();
        assert_eq!(legacy.presence, FilePresence::Missing);
        assert!(legacy.locator_key.starts_with("v0:legacy:"));
    }
}

#[test]
fn completed_delegation_publishes_a_non_empty_stage_and_splits_error_codes() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database.begin_scan_session("delegate-session", 1).unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("delegate-session", 3, 100)
        .unwrap()
        .unwrap();

    // Completing a run that has no stage row at all is "no open stage"
    // (`NotFound`), not a stale-lease `Conflict`.
    assert!(matches!(
        database.finish_scan_run(
            &lease.run.id,
            "delegate-session",
            &lease.run.lease_token,
            4,
            ScanRunOutcome::Completed,
        ),
        Err(StorageError::NotFound)
    ));

    // A stale token still reports the fence as `Conflict`.
    database
        .begin_scan_staging(&lease.run.id, "delegate-session", &lease.run.lease_token, 4)
        .unwrap();
    assert!(matches!(
        database.finish_scan_run(
            &lease.run.id,
            "delegate-session",
            "wrong-token",
            5,
            ScanRunOutcome::Completed,
        ),
        Err(StorageError::Conflict)
    ));

    // Delegation must publish a NON-EMPTY open stage, not just an empty one.
    database
        .stage_scan_observations(
            &lease.run.id,
            "delegate-session",
            &lease.run.lease_token,
            6,
            &[staged_observation("delegated.flp", 7, 7, Some("delegated"))],
        )
        .unwrap();
    assert_eq!(
        database
            .finish_scan_run(
                &lease.run.id,
                "delegate-session",
                &lease.run.lease_token,
                7,
                ScanRunOutcome::Completed,
            )
            .unwrap(),
        ScanRunState::Completed
    );
    let published = database.list_published_locations(&root.id).unwrap();
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].relative_path, "delegated.flp");
    assert_eq!(published[0].presence, FilePresence::Present);
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Published
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    assert_eq!(
        database
            .scan_root_publication(&root.id)
            .unwrap()
            .last_successful_run_id
            .as_deref(),
        Some(lease.run.id.as_str())
    );
}

#[test]
fn publication_fences_an_expired_lease_before_applying() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("expired-lease-session", 1)
        .unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("expired-lease-session", 3, 10)
        .unwrap()
        .unwrap();
    assert_eq!(lease.run.lease_expires_at_ms, 13);
    database
        .stage_scan_observations(
            &lease.run.id,
            "expired-lease-session",
            &lease.run.lease_token,
            4,
            &[staged_observation("expired.flp", 1, 1, None)],
        )
        .unwrap();

    // At the boundary the lease is already expired: `lease_expires_at_ms <=
    // now`. Both staging and publication must refuse, and the open stage
    // must survive untouched until a renewed lease takes over.
    assert!(matches!(
        database.stage_scan_observations(
            &lease.run.id,
            "expired-lease-session",
            &lease.run.lease_token,
            13,
            &[staged_observation("after-expiry.flp", 1, 1, None)],
        ),
        Err(StorageError::Conflict)
    ));
    assert!(matches!(
        database.publish_scan_run(
            &lease.run.id,
            "expired-lease-session",
            &lease.run.lease_token,
            13,
        ),
        Err(StorageError::Conflict)
    ));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Open
    );
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().record_count,
        1
    );
    assert_eq!(
        database.scan_run(&lease.run.id).unwrap().state,
        ScanRunState::Running
    );
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );

    // A renewed lease publishes the surviving stage normally.
    database
        .renew_scan_lease(
            &lease.run.id,
            "expired-lease-session",
            &lease.run.lease_token,
            12,
            10,
        )
        .unwrap();
    database
        .publish_scan_run(
            &lease.run.id,
            "expired-lease-session",
            &lease.run.lease_token,
            15,
        )
        .unwrap();
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Completed
    );
    assert_eq!(
        database.list_published_locations(&root.id).unwrap().len(),
        1
    );
}

#[test]
fn single_call_staging_over_the_batch_record_limit_is_rejected_without_writing() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("batch-limit-session", 1)
        .unwrap();
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("batch-limit-session", 3, 100)
        .unwrap()
        .unwrap();

    let observations: Vec<_> = (0..=MAX_STAGED_BATCH_RECORDS)
        .map(|index| staged_observation(&format!("over-limit-{index}.flp"), 1, 1, None))
        .collect();
    assert_eq!(observations.len(), MAX_STAGED_BATCH_RECORDS + 1);
    assert!(matches!(
        database.stage_scan_observations(
            &lease.run.id,
            "batch-limit-session",
            &lease.run.lease_token,
            4,
            &observations,
        ),
        Err(StorageError::StagingRejected)
    ));
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().state,
        ScanStageState::Discarded
    );
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().record_count,
        0
    );
    assert_eq!(
        database
            .scan_run(&lease.run.id)
            .unwrap()
            .error_code
            .as_deref(),
        Some("staging_rejected")
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Failed
    );
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn staging_rejects_invalid_relative_path_fixtures_terminally() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Music\\Projects")
        .unwrap();
    database
        .begin_scan_session("relative-path-session", 1)
        .unwrap();

    let fixtures = [
        ("dot_dot", ".."),
        ("leading_slash", "/escape.flp"),
        ("empty", ""),
        ("nul", "bad\u{0}name.flp"),
        ("colon", "with:colon.flp"),
    ];
    let mut at = 2;
    for (name, relative_path) in fixtures {
        let job = database
            .enqueue_scan(&root.id, ScanKind::Manual, at)
            .unwrap();
        let lease = database
            .lease_next_scan("relative-path-session", at, 100)
            .unwrap()
            .unwrap();
        assert!(
            matches!(
                database.stage_scan_observations(
                    &lease.run.id,
                    "relative-path-session",
                    &lease.run.lease_token,
                    at,
                    &[exact_observation("v1:i:bad.flp", relative_path, 1, 1, None)],
                ),
                Err(StorageError::StagingRejected)
            ),
            "fixture {name} must be rejected"
        );
        assert_eq!(
            database.scan_staging(&lease.run.id).unwrap().state,
            ScanStageState::Discarded,
            "fixture {name} must terminate its stage"
        );
        assert_eq!(
            database.scan_job(&job.job_id).unwrap().state,
            ScanJobState::Failed
        );
        at += 2;
    }

    // A well-formed relative_path still stages normally.
    let job = database
        .enqueue_scan(&root.id, ScanKind::Manual, at)
        .unwrap();
    let lease = database
        .lease_next_scan("relative-path-session", at, 100)
        .unwrap()
        .unwrap();
    database
        .stage_scan_observations(
            &lease.run.id,
            "relative-path-session",
            &lease.run.lease_token,
            at,
            &[staged_observation("good.flp", 1, 1, None)],
        )
        .unwrap();
    assert_eq!(
        database.scan_staging(&lease.run.id).unwrap().record_count,
        1
    );
    assert_eq!(
        database.scan_job(&job.job_id).unwrap().state,
        ScanJobState::Running
    );
    assert!(
        database
            .list_published_locations(&root.id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn migration_005_timestamp_guards_cover_locations_and_staging() {
    // A legacy file_location row whose millisecond timestamp cannot be
    // converted to nanoseconds must abort migration 005.
    let location_directory = TestDirectory::new();
    {
        let fixture =
            Database::open_with_migrations(location_directory.path(), &MIGRATIONS[..4]).unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO project_file
                 (id, display_filename, extension, byte_size, modified_at_ms,
                  created_at_ms, updated_at_ms)
                 VALUES ('project-guard', 'Guard.flp', '.flp', 1, 1, 1, 1)",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_root (id, display_name, canonical_path)
                 VALUES ('root-guard', 'Guard', 'C:\\Guard')",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO file_location
                 (id, project_file_id, scan_root_id, detached_scan_root_id,
                  normalized_path, relative_path, byte_size, modified_at_ms,
                  presence, created_at_ms, updated_at_ms)
                 VALUES ('location-guard', 'project-guard', 'root-guard', NULL,
                    'Guard.flp', 'Guard.flp', 1, ?1, 'present', 1, 1)",
                rusqlite::params![i64::MAX],
            )
            .unwrap();
        drop(fixture);
    }
    assert!(matches!(
        Database::open_with_migrations(location_directory.path(), MIGRATIONS),
        Err(StorageError::MigrationFailed)
    ));

    // The same bound applies to legacy scan_stage_observation rows.
    let stage_directory = TestDirectory::new();
    {
        let fixture =
            Database::open_with_migrations(stage_directory.path(), &MIGRATIONS[..4]).unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_root (id, display_name, canonical_path)
                 VALUES ('root-guard', 'Guard', 'C:\\Guard')",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_job
                 (id, scan_root_id, kind, retry_chain_id, not_before_ms,
                  created_at_ms, updated_at_ms)
                 VALUES ('job-guard', 'root-guard', 'manual', 'chain-guard', 1, 1, 1)",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_run
                 (id, scan_job_id, scan_root_id, generation, configuration_revision,
                  retry_chain_id, attempt, session_id, lease_token, started_at_ms,
                  lease_expires_at_ms)
                 VALUES ('run-guard', 'job-guard', 'root-guard', 0, 0, 'chain-guard',
                    1, 'session-guard', 'token-guard', 1, 100)",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_stage
                 (run_id, scan_root_id, generation, configuration_revision,
                  session_id, lease_token, created_at_ms, updated_at_ms)
                 VALUES ('run-guard', 'root-guard', 0, 0, 'session-guard',
                    'token-guard', 1, 1)",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_stage_observation
                 (run_id, normalized_path, relative_path, byte_size, modified_at_ms)
                 VALUES ('run-guard', 'guard.flp', 'guard.flp', 1, ?1)",
                rusqlite::params![i64::MIN],
            )
            .unwrap();
        drop(fixture);
    }
    assert!(matches!(
        Database::open_with_migrations(stage_directory.path(), MIGRATIONS),
        Err(StorageError::MigrationFailed)
    ));
}

#[test]
fn migration_005_keeps_only_canonical_u128_file_ids_at_the_39_digit_boundary() {
    let directory = TestDirectory::new();
    let root_id;
    {
        let fixture = Database::open_with_migrations(directory.path(), &MIGRATIONS[..4]).unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO project_file
                 (id, display_filename, extension, byte_size, modified_at_ms,
                  created_at_ms, updated_at_ms)
                 VALUES ('project-max', 'Max.flp', '.flp', 1, 1, 1, 1),
                        ('project-overflow', 'Overflow.flp', '.flp', 1, 1, 1, 1),
                        ('project-wide', 'Wide.flp', '.flp', 1, 1, 1, 1)",
                [],
            )
            .unwrap();
        fixture
            .connection
            .execute(
                "INSERT INTO scan_root (id, display_name, canonical_path)
                 VALUES ('root-boundary', 'Boundary', 'C:\\Boundary')",
                [],
            )
            .unwrap();
        root_id = "root-boundary".to_owned();
        // u128::MAX is exactly 39 digits and canonical: it must survive.
        // u128::MAX + 1 is also 39 digits but out of range: it must be
        // dropped. A 40-digit value is out of range by length.
        fixture
            .connection
            .execute(
                "INSERT INTO file_location
                 (id, project_file_id, scan_root_id, detached_scan_root_id,
                  normalized_path, relative_path, byte_size, modified_at_ms,
                  volume_id, filesystem_file_id, presence,
                  created_at_ms, updated_at_ms)
                 VALUES ('location-max', 'project-max', ?1, NULL,
                    'Max.flp', 'Max.flp', 1, 1, 7,
                    '340282366920938463463374607431768211455', 'present', 1, 1),
                        ('location-overflow', 'project-overflow', ?1, NULL,
                    'Overflow.flp', 'Overflow.flp', 1, 1, 7,
                    '340282366920938463463374607431768211456', 'present', 1, 1),
                        ('location-wide', 'project-wide', ?1, NULL,
                    'Wide.flp', 'Wide.flp', 1, 1, 7,
                    '9999999999999999999999999999999999999999', 'present', 1, 1)",
                [&root_id],
            )
            .unwrap();
        drop(fixture);
    }

    let database = Database::open(directory.path()).unwrap();
    let locations = database.list_published_locations(&root_id).unwrap();
    assert_eq!(locations.len(), 3);
    let max = locations
        .iter()
        .find(|location| location.id == "location-max")
        .unwrap();
    assert_eq!(
        max.identity,
        Some(EncodedIdentity {
            volume_serial: "7".to_owned(),
            file_id: "340282366920938463463374607431768211455".to_owned(),
        })
    );
    for legacy_id in ["location-overflow", "location-wide"] {
        let dropped = locations
            .iter()
            .find(|location| location.id == legacy_id)
            .unwrap();
        assert_eq!(dropped.identity, None, "{legacy_id} must be quarantined");
    }
}

#[test]
fn targeted_retry_and_status_reads_bound_history_without_dropping_rows() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let active_root = database
        .add_scan_root("Active", "C:\\Synthetic\\Active")
        .unwrap();
    let terminal_root = database
        .add_scan_root("Terminal", "C:\\Synthetic\\Terminal")
        .unwrap();
    let retry_roots = (0..3)
        .map(|index| {
            database
                .add_scan_root(
                    &format!("Retry {index}"),
                    &format!("C:\\Synthetic\\Retry{index}"),
                )
                .unwrap()
        })
        .collect::<Vec<_>>();

    let insert_job = |database: &Database,
                      id: &str,
                      root_id: &str,
                      state: &str,
                      created_at_ms: i64,
                      updated_at_ms: i64| {
        database
            .connection
            .execute(
                "INSERT INTO scan_job
                 (id, scan_root_id, kind, state, retry_chain_id, attempt,
                  max_attempts, not_before_ms, priority, follow_up_requested,
                  cancellation_requested, created_at_ms, updated_at_ms,
                  last_error_code)
                 VALUES (?1, ?2, 'manual', ?3, ?4, ?5, 4, ?6, 0, 0, 0,
                         ?7, ?8, ?9)",
                rusqlite::params![
                    id,
                    root_id,
                    state,
                    format!("chain-{id}"),
                    if state == "queued" { 0 } else { 1 },
                    updated_at_ms,
                    created_at_ms,
                    updated_at_ms,
                    if state == "failed" {
                        Some("worker_failed")
                    } else {
                        None
                    },
                ],
            )
            .unwrap();
    };

    // A large terminal history is retained, but an older active retry must
    // still be the selected status job. Queued status deliberately has no run
    // identity even when older runs exist for the same root.
    insert_job(&database, "active-retry", &active_root.id, "queued", 10, 10);
    for index in 0..128 {
        let job_id = format!("active-terminal-{index:03}");
        insert_job(
            &database,
            &job_id,
            &active_root.id,
            "completed",
            100 + index,
            100 + index,
        );
    }
    let active_status = database.scan_root_status(&active_root.id).unwrap().unwrap();
    assert_eq!(active_status.job.id, "active-retry");
    assert_eq!(active_status.job.state, ScanJobState::Queued);
    assert_eq!(active_status.run_id, None);

    insert_job(
        &database,
        "terminal-status",
        &terminal_root.id,
        "completed",
        10,
        10,
    );
    for (run_id, started_at_ms, attempt) in [
        ("terminal-run-old", 20_i64, 1_i64),
        ("terminal-run-new", 30, 2),
    ] {
        database
            .connection
            .execute(
                "INSERT INTO scan_run
                 (id, scan_job_id, scan_root_id, generation,
                  configuration_revision, retry_chain_id, attempt,
                  session_id, lease_token, state, cancellation_requested,
                  started_at_ms, finished_at_ms, lease_expires_at_ms,
                  outcome, error_code)
                 VALUES (?1, 'terminal-status', ?2, 0, 0, 'chain-terminal',
                         ?4, 'status-session', ?3, 'completed', 0, ?5, ?5,
                         ?5, 'completed', NULL)",
                rusqlite::params![
                    run_id,
                    terminal_root.id,
                    format!("token-{run_id}"),
                    attempt,
                    started_at_ms,
                ],
            )
            .unwrap();
    }
    let terminal_status = database
        .scan_root_status(&terminal_root.id)
        .unwrap()
        .unwrap();
    assert_eq!(terminal_status.job.id, "terminal-status");
    assert_eq!(terminal_status.run_id.as_deref(), Some("terminal-run-new"));
    assert!(
        database
            .latest_finished_scan_run_for_root(&active_root.id)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        database
            .latest_finished_scan_run_for_root(&terminal_root.id)
            .unwrap()
            .unwrap()
            .id,
        "terminal-run-new"
    );
    assert_eq!(
        database
            .latest_scan_run_for_job("terminal-status")
            .unwrap()
            .unwrap()
            .id,
        "terminal-run-new"
    );

    crate::execution::reset_test_read_counts();
    let _ = database.list_scan_jobs().unwrap();
    let _ = database.list_scan_runs().unwrap();
    let legacy_rows = crate::execution::test_read_counts();
    crate::execution::reset_test_read_counts();
    let _ = database.scan_root_status(&active_root.id).unwrap();
    let _ = database.scan_root_status(&terminal_root.id).unwrap();
    let _ = database.latest_scan_run_for_job("terminal-status").unwrap();
    let _ = database
        .latest_finished_scan_run_for_root(&terminal_root.id)
        .unwrap();
    let targeted_rows = crate::execution::test_read_counts();
    println!(
        "history-independent read evidence: legacy job/run objects = {:?}; targeted job/run objects = {:?}",
        legacy_rows, targeted_rows
    );
    assert_eq!(legacy_rows, (130, 2));
    assert_eq!(targeted_rows, (2, 2));

    // Retry candidates are returned as one bounded page, while the keyset
    // reaches a later root on the next page instead of materializing all
    // terminal history.
    for (index, root) in retry_roots.iter().enumerate() {
        insert_job(
            &database,
            &format!("retry-candidate-{index}"),
            &root.id,
            "failed",
            1 + index as i64,
            0,
        );
    }
    let first_page = database.retry_candidate_page(10_000, 2, None).unwrap();
    assert_eq!(
        first_page
            .jobs
            .iter()
            .map(|job| job.id.as_str())
            .collect::<Vec<_>>(),
        ["retry-candidate-0", "retry-candidate-1"]
    );
    let second_page = database
        .retry_candidate_page(10_000, 2, first_page.next_cursor.as_ref())
        .unwrap();
    assert_eq!(
        second_page
            .jobs
            .iter()
            .map(|job| job.id.as_str())
            .collect::<Vec<_>>(),
        ["retry-candidate-2"]
    );

    let retry_first_query = crate::execution::retry_candidate_query(false);
    let retry_first_plan = database
        .connection
        .prepare(&format!("EXPLAIN QUERY PLAN {}", retry_first_query))
        .unwrap()
        .query_map(rusqlite::params![10_000_i64, 2_i64], |row| {
            row.get::<_, String>(3)
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    let retry_continuation_query = crate::execution::retry_candidate_query(true);
    let retry_continuation_plan = database
        .connection
        .prepare(&format!("EXPLAIN QUERY PLAN {}", retry_continuation_query))
        .unwrap()
        .query_map(
            rusqlite::params![10_000_i64, 1_i64, "retry-candidate-0", 2_i64],
            |row| row.get::<_, String>(3),
        )
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    println!(
        "retry first query plan: {retry_first_plan:?}; continuation plan: {retry_continuation_plan:?}"
    );
    assert!(
        retry_first_plan
            .iter()
            .any(|detail| detail.contains("scan_job_retry_order"))
            && retry_first_plan
                .iter()
                .any(|detail| detail.contains("examined")),
        "first retry plan should bound the examined window: {retry_first_plan:?}"
    );
    assert!(
        retry_continuation_plan
            .iter()
            .any(|detail| detail.contains("SEARCH j USING INDEX scan_job_retry_order")),
        "continuation retry plan should seek from the cursor: {retry_continuation_plan:?}"
    );
    let status_plan = database
        .connection
        .prepare(&format!(
            "EXPLAIN QUERY PLAN {}",
            crate::execution::SCAN_ROOT_STATUS_QUERY
        ))
        .unwrap()
        .query_map([active_root.id.as_str()], |row| row.get::<_, String>(3))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    println!("status query plan: {status_plan:?}");
    assert!(
        status_plan.iter().any(|detail| detail.contains("scan_job")),
        "status plan should use the root-scoped job query: {status_plan:?}"
    );
    assert!(
        status_plan.iter().any(|detail| detail.contains("scan_run")),
        "status plan should use the selected-job run lookup: {status_plan:?}"
    );

    let retained_jobs: i64 = database
        .connection
        .query_row("SELECT count(*) FROM scan_job", [], |row| row.get(0))
        .unwrap();
    assert_eq!(retained_jobs, 1 + 128 + 1 + 3);
}

#[test]
fn retry_candidates_keep_durable_budget_root_and_slot_filters() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let eligible_root = database
        .add_scan_root("Eligible", "C:\\Synthetic\\Eligible")
        .unwrap();
    let exhausted_root = database
        .add_scan_root("Exhausted", "C:\\Synthetic\\Exhausted")
        .unwrap();
    let cancelled_root = database
        .add_scan_root("Cancelled", "C:\\Synthetic\\Cancelled")
        .unwrap();
    let disabled_root = database
        .add_scan_root("Disabled", "C:\\Synthetic\\Disabled")
        .unwrap();
    let occupied_root = database
        .add_scan_root("Occupied", "C:\\Synthetic\\Occupied")
        .unwrap();
    let removed_root = database
        .add_scan_root("Removed", "C:\\Synthetic\\Removed")
        .unwrap();
    let future_root = database
        .add_scan_root("Future", "C:\\Synthetic\\Future")
        .unwrap();
    let drive_retryable_root = database
        .add_scan_root_with_mode(
            "Drive retryable",
            "G:\\My Drive\\Retryable",
            ScanRootMode::DriveVirtual,
        )
        .unwrap();
    let drive_exhausted_root = database
        .add_scan_root_with_mode(
            "Drive exhausted",
            "G:\\My Drive\\Exhausted",
            ScanRootMode::DriveVirtual,
        )
        .unwrap();

    database
        .set_scan_root_enabled_at(&disabled_root.id, false, 10)
        .unwrap();
    database
        .enqueue_scan(&occupied_root.id, ScanKind::Manual, 10)
        .unwrap();

    let insert_job = |database: &Database,
                      id: &str,
                      root_id: &str,
                      state: &str,
                      attempt: i64,
                      cancellation_requested: i64,
                      updated_at_ms: i64| {
        database
            .connection
            .execute(
                "INSERT INTO scan_job
                 (id, scan_root_id, kind, state, retry_chain_id, attempt,
                  max_attempts, not_before_ms, priority, follow_up_requested,
                  cancellation_requested, created_at_ms, updated_at_ms,
                  last_error_code)
                 VALUES (?1, ?2, 'manual', ?3, ?4, ?5, 4, ?6, 0, 0,
                         ?7, ?6, ?6, 'worker_failed')",
                rusqlite::params![
                    id,
                    root_id,
                    state,
                    format!("chain-{id}"),
                    attempt,
                    updated_at_ms,
                    cancellation_requested,
                ],
            )
            .unwrap();
    };

    insert_job(
        &database,
        "retry-eligible",
        &eligible_root.id,
        "failed",
        1,
        0,
        0,
    );
    insert_job(
        &database,
        "retry-exhausted",
        &exhausted_root.id,
        "failed",
        4,
        0,
        0,
    );
    insert_job(
        &database,
        "retry-cancelled-state",
        &cancelled_root.id,
        "cancelled",
        1,
        1,
        0,
    );
    insert_job(
        &database,
        "retry-disabled-root",
        &disabled_root.id,
        "failed",
        1,
        0,
        0,
    );
    insert_job(
        &database,
        "retry-occupied-root",
        &occupied_root.id,
        "failed",
        1,
        0,
        0,
    );
    insert_job(
        &database,
        "retry-removed-root",
        &removed_root.id,
        "failed",
        1,
        0,
        0,
    );
    insert_job(
        &database,
        "retry-future",
        &future_root.id,
        "failed",
        1,
        0,
        20_000,
    );
    insert_job(
        &database,
        "retry-drive-manual-only",
        &drive_retryable_root.id,
        "failed",
        1,
        0,
        0,
    );
    insert_job(
        &database,
        "retry-drive-exhausted",
        &drive_exhausted_root.id,
        "failed",
        4,
        0,
        0,
    );
    database.remove_scan_root_at(&removed_root.id, 11).unwrap();

    let page = database.retry_candidate_page(10_000, 64, None).unwrap();
    assert_eq!(
        page.jobs
            .iter()
            .map(|job| job.id.as_str())
            .collect::<Vec<_>>(),
        ["retry-eligible"]
    );
    assert!(
        database
            .list_scan_jobs()
            .unwrap()
            .iter()
            .any(|job| job.id == "retry-exhausted"),
        "history remains durable even when it is not a retry candidate"
    );
    assert!(
        database
            .retry_failed_scan_job("retry-drive-manual-only", 10_001)
            .unwrap()
    );
    assert_eq!(
        database.scan_job("retry-drive-manual-only").unwrap().state,
        ScanJobState::Queued,
        "an explicit user retry remains available for a DriveVirtual root"
    );
    assert_eq!(
        database.scan_job("retry-drive-exhausted").unwrap().state,
        ScanJobState::Failed,
        "an exhausted virtual job remains durable and terminal"
    );
}

fn insert_failed_retry_history(
    database: &mut Database,
    root_id: &str,
    prefix: &str,
    count: usize,
    created_offset: i64,
) {
    database.connection.execute_batch("BEGIN").unwrap();
    for index in 0..count {
        let id = format!("{prefix}-{index:06}");
        database
            .connection
            .execute(
                "INSERT INTO scan_job
                 (id, scan_root_id, kind, state, retry_chain_id, attempt,
                  max_attempts, not_before_ms, priority, follow_up_requested,
                  cancellation_requested, created_at_ms, updated_at_ms,
                  last_error_code)
                 VALUES (?1, ?2, 'manual', 'failed', ?3, 1, 4, 0, 0, 0, 0,
                         ?4, 0, 'worker_failed')",
                rusqlite::params![
                    id,
                    root_id,
                    format!("chain-{id}"),
                    created_offset + index as i64
                ],
            )
            .unwrap();
    }
    database.connection.execute_batch("COMMIT").unwrap();
}

fn assert_filtered_retry_window_is_bounded(configure: impl FnOnce(&mut Database, &str)) {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Filtered history", "C:\\Synthetic\\Filtered")
        .unwrap();
    insert_failed_retry_history(&mut database, &root.id, "filtered", 10_000, 0);
    configure(&mut database, &root.id);

    crate::execution::reset_test_read_counts();
    let page = database.retry_candidate_page(10_000, 64, None).unwrap();
    assert!(page.jobs.is_empty());
    assert!(page.next_cursor.is_some());
    assert_eq!(
        crate::execution::test_retry_window_rows(),
        64,
        "the raw retry window must stop at the per-pass bound"
    );
}

#[test]
fn retry_candidate_window_bounds_filtered_history_and_seeks_continuations() {
    assert_filtered_retry_window_is_bounded(|database, root_id| {
        database
            .set_scan_root_enabled_at(root_id, false, 10_000)
            .unwrap();
    });
    assert_filtered_retry_window_is_bounded(|database, root_id| {
        database
            .enqueue_scan(root_id, ScanKind::Manual, 10_000)
            .unwrap();
    });
    assert_filtered_retry_window_is_bounded(|database, root_id| {
        database.remove_scan_root_at(root_id, 10_000).unwrap();
    });

    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Seekable history", "C:\\Synthetic\\Seekable")
        .unwrap();
    insert_failed_retry_history(&mut database, &root.id, "seekable", 10_000, 0);
    let after = ScanRetryCursor {
        created_at_ms: 9_990,
        id: "seekable-009990".to_owned(),
    };
    crate::execution::reset_test_read_counts();
    let tail = database
        .retry_candidate_page(10_000, 64, Some(&after))
        .unwrap();
    assert_eq!(tail.jobs.len(), 9);
    assert!(tail.next_cursor.is_none());
    assert_eq!(crate::execution::test_retry_window_rows(), 9);

    // A full page of rejected roots must advance the cursor. The later
    // eligible root is reached on the next call instead of being starved by
    // the disabled front page.
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let front_root = database
        .add_scan_root("Disabled front", "C:\\Synthetic\\Front")
        .unwrap();
    let later_root = database
        .add_scan_root("Eligible later", "C:\\Synthetic\\Later")
        .unwrap();
    insert_failed_retry_history(&mut database, &front_root.id, "front", 64, 0);
    insert_failed_retry_history(&mut database, &later_root.id, "later", 1, 64);
    database
        .set_scan_root_enabled_at(&front_root.id, false, 10_000)
        .unwrap();

    crate::execution::reset_test_read_counts();
    let first = database.retry_candidate_page(10_000, 64, None).unwrap();
    assert!(first.jobs.is_empty());
    assert!(first.next_cursor.is_some());
    assert_eq!(crate::execution::test_retry_window_rows(), 64);
    crate::execution::reset_test_read_counts();
    let second = database
        .retry_candidate_page(10_000, 64, first.next_cursor.as_ref())
        .unwrap();
    assert_eq!(
        second
            .jobs
            .iter()
            .map(|job| job.id.as_str())
            .collect::<Vec<_>>(),
        ["later-000000"]
    );
    assert_eq!(crate::execution::test_retry_window_rows(), 1);
}

#[test]
fn prune_terminal_scan_history_keeps_the_policy_window() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();

    // Old and mid history: failed terminal runs. The mid run publishes one
    // committed location before finishing.
    let mut old_mid_ids = Vec::new();
    for (start, publish) in [(100_i64, false), (300, true)] {
        database
            .enqueue_scan(&root.id, ScanKind::Manual, start)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", start + 1, 100)
            .unwrap()
            .unwrap();
        if publish {
            publish_observations(
                &mut database,
                &lease,
                start + 2,
                &[staged_observation("keep.flp", 10, 10, None)],
            );
        } else {
            database
                .finish_scan_run(
                    &lease.run.id,
                    &lease.run.session_id,
                    &lease.run.lease_token,
                    start + 3,
                    ScanRunOutcome::Failed,
                )
                .unwrap();
        }
        old_mid_ids.push(lease.run.id);
    }

    // A fresh terminal run inside the age window.
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 999_500)
        .unwrap();
    let fresh_lease = database
        .lease_next_scan("session-1", 999_501, 100)
        .unwrap()
        .unwrap();
    database
        .finish_scan_run(
            &fresh_lease.run.id,
            &fresh_lease.run.session_id,
            &fresh_lease.run.lease_token,
            999_502,
            ScanRunOutcome::Failed,
        )
        .unwrap();

    // A second root whose history is all newer than the age cutoff: its
    // older run is outside the count window but must survive the cutoff.
    let recent = database
        .add_scan_root("Recent", "C:\\Synthetic\\Recent")
        .unwrap();
    let mut recent_ids = Vec::new();
    for start in [998_000_i64, 999_000] {
        database
            .enqueue_scan(&recent.id, ScanKind::Manual, start)
            .unwrap();
        let lease = database
            .lease_next_scan("session-1", start + 1, 100)
            .unwrap()
            .unwrap();
        database
            .finish_scan_run(
                &lease.run.id,
                &lease.run.session_id,
                &lease.run.lease_token,
                start + 2,
                ScanRunOutcome::Failed,
            )
            .unwrap();
        recent_ids.push(lease.run.id);
    }

    // Active work survives: a queued job on the first root and a running
    // run on a third root.
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 999_600)
        .unwrap();
    let archive = database
        .add_scan_root("Archive", "D:\\Synthetic\\Archive")
        .unwrap();
    database
        .enqueue_scan(&archive.id, ScanKind::Manual, 900_000)
        .unwrap();
    let running = database
        .lease_next_scan("session-1", 900_001, 5_000_000)
        .unwrap()
        .unwrap();

    // Keep the newest 1 terminal run per root and anything newer than
    // 500_000. The published mid run remains protected by its references.
    let outcome = database
        .prune_terminal_scan_history_with_policy(1_000_000, 1, 500_000)
        .unwrap();
    assert_eq!(
        outcome,
        RetentionOutcome {
            runs_pruned: 1,
            jobs_pruned: 1,
            runs_examined: 2,
            jobs_examined: 2,
        }
    );

    let runs = database.list_scan_runs().unwrap();
    let run_ids = runs.iter().map(|run| run.id.as_str()).collect::<Vec<_>>();
    assert!(!run_ids.contains(&old_mid_ids[0].as_str()));
    assert!(run_ids.contains(&old_mid_ids[1].as_str()));
    assert!(run_ids.contains(&fresh_lease.run.id.as_str()));
    assert!(run_ids.contains(&recent_ids[0].as_str()));
    assert!(run_ids.contains(&recent_ids[1].as_str()));
    assert!(run_ids.contains(&running.run.id.as_str()));

    let jobs = database.list_scan_jobs().unwrap();
    assert!(
        jobs.iter()
            .all(|job| job.state != ScanJobState::Queued || job.scan_root_id == root.id),
        "queued work is never pruned"
    );
    assert!(
        jobs.iter().any(|job| job.id == running.run.scan_job_id),
        "the running job survives"
    );
    assert!(
        jobs.iter().any(|job| job.id == fresh_lease.run.scan_job_id),
        "the newest job of the root survives"
    );

    // Library rows survive history pruning.
    let rows = database.list_published_locations(&root.id).unwrap();
    let location = rows
        .iter()
        .find(|row| row.relative_path == "keep.flp")
        .unwrap();
    assert_eq!(
        location.last_seen_scan_run_id.as_deref(),
        Some(old_mid_ids[1].as_str())
    );
    assert_eq!(
        database
            .scan_root_publication(&root.id)
            .unwrap()
            .last_successful_run_id,
        Some(old_mid_ids[1].clone())
    );
    assert!(
        database
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM scan_stage WHERE run_id = ?1)",
                [&old_mid_ids[1]],
                |row| row.get::<_, bool>(0)
            )
            .unwrap()
    );
    assert_eq!(
        database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM scan_stage_observation WHERE run_id = ?1",
                [&old_mid_ids[1]],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        0 // Publication already cleared observations; retention changes nothing.
    );
}

#[test]
fn prune_terminal_scan_history_with_policy_rejects_nonsense_values() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    assert_eq!(
        database.prune_terminal_scan_history_with_policy(1, 0, 1),
        Err(StorageError::InvalidSchema)
    );
    assert_eq!(
        database.prune_terminal_scan_history_with_policy(1, 1, -1),
        Err(StorageError::InvalidSchema)
    );
    assert_eq!(
        database.prune_terminal_scan_history_with_policy(1, 10_001, 1),
        Err(StorageError::InvalidSchema)
    );
    // A now_ms that cannot produce a valid cutoff is refused rather than
    // silently pruning with a wrapped-around window.
    assert_eq!(
        database.prune_terminal_scan_history_with_policy(0, 1, 1_000),
        Err(StorageError::InvalidSchema)
    );
}

#[test]
fn begin_scan_session_runs_bounded_history_retention() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();

    // 205 old terminal runs on one root, created directly so the test stays
    // fast; the default policy keeps the newest 200 per root.
    {
        let transaction = database.connection.unchecked_transaction().unwrap();
        transaction
            .execute(
                "INSERT INTO scan_job (id, scan_root_id, kind, state, retry_chain_id, attempt,
                        max_attempts, not_before_ms, priority, created_at_ms, updated_at_ms)
                 VALUES ('bulk-job', ?1, 'manual', 'failed', 'bulk-chain', 1, 4, 0, 0, 5, 5)",
                [&root.id],
            )
            .unwrap();
        for index in 0..205_i64 {
            transaction
                .execute(
                    "INSERT INTO scan_run (id, scan_job_id, scan_root_id, generation,
                            configuration_revision, retry_chain_id, attempt, session_id,
                            lease_token, state, started_at_ms, finished_at_ms,
                            lease_expires_at_ms, outcome)
                     VALUES (?1, 'bulk-job', ?2, 1, 0, 'bulk-chain', ?4, 'session-1',
                             'bulk-lease', 'failed', ?3, ?3, ?3, 'failed')",
                    rusqlite::params![
                        format!("bulk-run-{index:03}"),
                        root.id,
                        index + 10,
                        index + 1
                    ],
                )
                .unwrap();
        }
        transaction.commit().unwrap();
    }

    // One restart session with a realistic clock (older than the 30-day
    // cutoff) triggers the retention pass from the recovery seam.
    let now_ms = 4_000_000_000_i64;
    database.begin_scan_session("session-2", now_ms).unwrap();

    let runs = database.list_scan_runs().unwrap();
    assert_eq!(
        runs.len(),
        200,
        "the newest 200 terminal runs per root survive the default policy"
    );
    let oldest_survivor = runs.iter().map(|run| run.started_at_ms).min().unwrap();
    assert_eq!(oldest_survivor, 15, "the five oldest runs were pruned");
    // The bulk job stays because its surviving runs still reference it and
    // because it is the newest job of its root.
    assert!(
        database
            .list_scan_jobs()
            .unwrap()
            .iter()
            .any(|job| job.id == "bulk-job")
    );
}

#[test]
fn history_and_retention_queries_stay_set_based_and_index_seeking() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .enqueue_scan(&root.id, ScanKind::Manual, 2)
        .unwrap();
    let lease = database
        .lease_next_scan("session-1", 3, 100)
        .unwrap()
        .unwrap();
    database
        .finish_scan_run(
            &lease.run.id,
            &lease.run.session_id,
            &lease.run.lease_token,
            4,
            ScanRunOutcome::Failed,
        )
        .unwrap();

    let explain = |sql: String, params: &[&dyn rusqlite::ToSql]| -> Vec<String> {
        database
            .connection
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap()
            .query_map(params, |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap()
    };

    // The history readers are single set-based statements; the plans must
    // not grow per-id lookups.
    let jobs_plan = explain(crate::execution::list_scan_jobs_query(), &[]);
    let runs_plan = explain(crate::execution::list_scan_runs_query(), &[]);
    println!("list_scan_jobs plan: {jobs_plan:?}");
    println!("list_scan_runs plan: {runs_plan:?}");
    assert!(jobs_plan.iter().all(|detail| !detail.contains("SEARCH")));
    assert!(runs_plan.iter().all(|detail| !detail.contains("SEARCH")));

    let latest_finished_plan = explain(
        crate::execution::latest_finished_scan_run_query(),
        &[&root.id],
    );
    assert!(
        latest_finished_plan
            .iter()
            .any(|detail| detail.contains("SEARCH scan_run USING INDEX scan_run_retention_root")),
        "latest finished attempt must seek the root's terminal index: {latest_finished_plan:?}"
    );
    assert!(
        latest_finished_plan
            .iter()
            .all(|detail| !detail.contains("TEMP B-TREE") && !detail.starts_with("SCAN"))
    );

    // The retention run selection is index-assisted on the terminal-state
    // subset instead of scanning every run.
    let retention_runs_plan = explain(
        crate::execution::RETENTION_RUNS_QUERY.to_owned(),
        &[&i64::MIN, &"", &10_i64, &64_i64],
    );
    println!("retention runs plan: {retention_runs_plan:?}");
    assert!(
        retention_runs_plan
            .iter()
            .any(|detail| detail.contains("SEARCH scan_run USING INDEX scan_run_retention_age")),
        "retention run selection should seek a scan_run index: {retention_runs_plan:?}"
    );

    assert!(
        retention_runs_plan
            .iter()
            .all(|detail| !detail.contains("TEMP B-TREE"))
    );
    let keep_plan = explain(
        crate::execution::RETENTION_KEEP_QUERY.to_owned(),
        &[&root.id, &199_i64],
    );
    println!("retention keep plan: {keep_plan:?}");
    assert!(
        keep_plan.iter().any(|detail| {
            detail.contains("SEARCH scan_run USING INDEX scan_run_retention_root")
                || detail.contains("SEARCH scan_run USING COVERING INDEX scan_run_retention_root")
        }),
        "retention keep window must seek the root's terminal index: {keep_plan:?}"
    );
    assert!(
        keep_plan
            .iter()
            .all(|detail| !detail.contains("TEMP B-TREE"))
    );
    let retention_jobs_plan = explain(
        crate::execution::RETENTION_JOBS_QUERY.to_owned(),
        &[&i64::MIN, &"", &10_i64, &64_i64],
    );
    println!("retention jobs plan: {retention_jobs_plan:?}");
    assert!(
        retention_jobs_plan
            .iter()
            .any(|detail| detail.contains("SEARCH scan_job USING INDEX scan_job_retention_age")),
        "retention job selection should seek a scan_job index: {retention_jobs_plan:?}"
    );
    assert!(
        retention_jobs_plan
            .iter()
            .all(|detail| !detail.contains("TEMP B-TREE"))
    );
}

fn insert_retention_history(database: &mut Database, root_id: &str, count: usize) {
    let transaction = database.connection.unchecked_transaction().unwrap();
    for index in 0..count {
        let job_id = format!("history-job-{index:05}");
        let run_id = format!("history-run-{index:05}");
        // Equal timestamps exercise the id tie-breaker in every keyset seek.
        transaction
            .execute(
                "INSERT INTO scan_job(id, scan_root_id, kind, state, retry_chain_id, attempt,
                                  max_attempts, not_before_ms, created_at_ms, updated_at_ms)
             VALUES (?1, ?2, 'manual', 'failed', 'chain', 4, 4, 0, 10, 10)",
                rusqlite::params![job_id, root_id],
            )
            .unwrap();
        transaction.execute(
            "INSERT INTO scan_run(id, scan_job_id, scan_root_id, generation, configuration_revision,
                                  retry_chain_id, attempt, session_id, lease_token, state,
                                  started_at_ms, finished_at_ms, lease_expires_at_ms, outcome)
             VALUES (?1, ?2, ?3, 1, 0, 'chain', 4, 'session-1', 'lease', 'failed', 10, 10, 10, 'failed')",
            rusqlite::params![run_id, job_id, root_id],
        ).unwrap();
    }
    transaction.commit().unwrap();
}

#[test]
fn retention_protects_root_location_and_stage_references_independently() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    insert_retention_history(&mut database, &root.id, 80);
    database
        .connection
        .execute(
            "UPDATE scan_root SET last_successful_run_id = 'history-run-00000' WHERE id = ?1",
            [&root.id],
        )
        .unwrap();
    database.connection.execute(
        "INSERT INTO scan_stage(run_id, scan_root_id, generation, configuration_revision, session_id,
                                lease_token, state, created_at_ms, updated_at_ms)
         VALUES ('history-run-00001', ?1, 1, 0, 'session-1', 'lease', 'open', 10, 10)", [&root.id],
    ).unwrap();
    database.connection.execute(
        "INSERT INTO scan_stage(run_id, scan_root_id, generation, configuration_revision, session_id,
                                lease_token, state, record_count, path_bytes, created_at_ms, updated_at_ms)
         VALUES ('history-run-00003', ?1, 1, 0, 'session-1', 'lease', 'discarded', 1, 20, 10, 10)", [&root.id],
    ).unwrap();
    database
        .connection
        .execute(
            "INSERT INTO scan_stage_observation
         (run_id, normalized_path, locator_key, relative_path, byte_size,
          modified_at_ms, modified_at_ns, identity_volume_serial, identity_file_id)
         VALUES ('history-run-00003', 'staged.flp', 'v1:i:staged.flp',
                 'staged.flp', 1, 10, 10, NULL, NULL)",
            [],
        )
        .unwrap();
    database.connection.execute_batch(
        "INSERT INTO project_file(id, display_filename, extension, byte_size, modified_at_ms, created_at_ms, updated_at_ms)
         VALUES ('file', 'keep.flp', 'flp', 1, 10, 10, 10);",
    ).unwrap();
    database.connection.execute(
        "INSERT INTO file_location(id, project_file_id, scan_root_id, normalized_path, relative_path,
                                   byte_size, modified_at_ms, created_at_ms, updated_at_ms,
                                   locator_key, last_seen_scan_run_id)
         VALUES ('location', 'file', ?1, 'keep.flp', 'keep.flp', 1, 10, 10, 10,
                 'v1:i:keep.flp', 'history-run-00002')", [&root.id],
    ).unwrap();
    let outcome = database
        .prune_terminal_scan_history_with_policy(4_000_000_000, 1, 1_000)
        .unwrap();
    assert_eq!(outcome.runs_examined, MAX_RETENTION_ROWS_PER_PASS);
    assert_eq!(outcome.runs_pruned, MAX_RETENTION_ROWS_PER_PASS - 4);
    for id in [
        "history-run-00000",
        "history-run-00001",
        "history-run-00002",
        "history-run-00003",
    ] {
        assert!(
            database.scan_run(id).is_ok(),
            "referenced run {id} survives"
        );
    }
    assert_eq!(
        database
            .scan_root_publication(&root.id)
            .unwrap()
            .last_successful_run_id
            .as_deref(),
        Some("history-run-00000")
    );
    assert_eq!(
        database.list_published_locations(&root.id).unwrap()[0]
            .last_seen_scan_run_id
            .as_deref(),
        Some("history-run-00002")
    );
    assert_eq!(
        database
            .connection
            .query_row(
                "SELECT state FROM scan_stage WHERE run_id = 'history-run-00001'",
                [],
                |row| row.get::<_, String>(0)
            )
            .unwrap(),
        "open"
    );
    assert_eq!(
        database
            .connection
            .query_row(
                "SELECT state FROM scan_stage WHERE run_id = 'history-run-00003'",
                [],
                |row| row.get::<_, String>(0)
            )
            .unwrap(),
        "discarded",
        "a finalized header with observations is retained"
    );
    assert_eq!(
        database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM scan_stage_observation WHERE run_id = 'history-run-00003'",
                [],
                |row| row.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}

#[test]
fn finalized_stage_cleanup_rolls_back_when_the_run_delete_fails() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    insert_retention_history(&mut database, &root.id, 2);
    database
        .connection
        .execute(
            "INSERT INTO scan_stage(run_id, scan_root_id, generation,
                                    configuration_revision, session_id, lease_token,
                                    state, created_at_ms, updated_at_ms)
             VALUES ('history-run-00000', ?1, 1, 0, 'session-1', 'lease',
                     'discarded', 10, 10)",
            [&root.id],
        )
        .unwrap();
    database
        .connection
        .execute_batch(
            "CREATE TRIGGER fail_retained_run_delete
             BEFORE DELETE ON scan_run
             WHEN OLD.id = 'history-run-00000'
             BEGIN
                 SELECT RAISE(ABORT, 'injected_retention_delete_failure');
             END;",
        )
        .unwrap();

    assert!(
        database
            .prune_terminal_scan_history_with_policy(1_000, 1, 100)
            .is_err()
    );
    assert!(database.scan_run("history-run-00000").is_ok());
    assert_eq!(
        database
            .connection
            .query_row(
                "SELECT state FROM scan_stage WHERE run_id = 'history-run-00000'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap(),
        "discarded",
        "header cleanup rolls back with the run deletion"
    );
}

#[test]
fn bounded_retention_advances_past_protected_rows_and_idle_polls_drain_history() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Projects", "C:\\Synthetic\\Projects")
        .unwrap();
    database.begin_scan_session("session-1", 1).unwrap();
    database
        .set_scan_root_enabled_at(&root.id, false, 2)
        .unwrap();
    insert_retention_history(&mut database, &root.id, 5_000);
    for index in 0..MAX_RETENTION_ROWS_PER_PASS {
        database
            .connection
            .execute(
                "INSERT INTO scan_stage(run_id, scan_root_id, generation, configuration_revision,
                                    session_id, lease_token, state, created_at_ms, updated_at_ms)
             VALUES (?1, ?2, 1, 0, 'session-1', 'lease', 'open', 10, 10)",
                rusqlite::params![format!("history-run-{index:05}"), root.id],
            )
            .unwrap();
    }
    let now = 4_000_000_000;
    let first = database.prune_terminal_scan_history(now).unwrap();
    assert_eq!(first.runs_examined, MAX_RETENTION_ROWS_PER_PASS);
    assert_eq!(first.jobs_examined, MAX_RETENTION_ROWS_PER_PASS);
    assert_eq!(
        first.runs_pruned, 0,
        "protected first window must still advance"
    );
    let second = database.prune_terminal_scan_history(now).unwrap();
    assert_eq!(second.runs_pruned, MAX_RETENTION_ROWS_PER_PASS);
    assert_eq!(second.jobs_pruned, MAX_RETENTION_ROWS_PER_PASS);
    for _ in 0..100 {
        assert!(
            database
                .lease_next_scan("session-1", now, 100)
                .unwrap()
                .is_none()
        );
    }
    let retained = MAX_RETENTION_ROWS_PER_PASS + MAX_TERMINAL_RUNS_PER_ROOT as usize;
    assert_eq!(database.list_scan_runs().unwrap().len(), retained);
    assert_eq!(database.list_scan_jobs().unwrap().len(), retained);
    assert_eq!(
        database
            .connection
            .query_row("SELECT COUNT(*) FROM scan_stage", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        MAX_RETENTION_ROWS_PER_PASS as i64
    );
}
