use super::*;
use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
use crate::foundation::{CommandEnvelope, CommandRuntime, ErrorCode};
use fruitboard_storage::Database;
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

static NEXT_TEST_DIRECTORY: AtomicU64 = AtomicU64::new(1);

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let sequence = NEXT_TEST_DIRECTORY.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "fruitboard-plugin-inventory-shutdown-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("test directory should be created");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn runtime() -> CommandRuntime {
    let logs = Arc::new(RecordingLogSink::default());
    let sink: Arc<dyn crate::foundation::LogSink> = logs;
    CommandRuntime::new(
        Arc::new(FakeClock::new(1_000)),
        Arc::new(FakeIdGenerator::new(1)),
        sink,
    )
}

fn user_folder_path(directory: &TestDirectory, name: &str) -> PathBuf {
    #[cfg(windows)]
    {
        let path = directory.path().join(name);
        fs::create_dir_all(&path).expect("synthetic plugin folder should be created");
        path
    }
    #[cfg(not(windows))]
    {
        let _ = directory;
        PathBuf::from(format!("C:\\Synthetic\\{name}"))
    }
}

fn assert_error<T>(envelope: CommandEnvelope<T>, expected: ErrorCode) {
    match envelope {
        CommandEnvelope::Error { error, .. } => assert_eq!(error.code, expected),
        CommandEnvelope::Ok { .. } => panic!("expected error envelope for {expected:?}"),
    }
}

#[test]
fn shutdown_refuses_mutating_inventory_commands_without_committing_changes() {
    let directory = TestDirectory::new();
    let database = Arc::new(Mutex::new(Database::open(directory.path()).unwrap()));
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new(1_000));
    let service = Service::new(database.clone(), clock);
    let commands = runtime();

    let first = user_folder_path(&directory, "VST Plugins (x64)");
    let added = handle_add_plugin_search_folder(
        &commands,
        &service,
        Some(json!({"schemaVersion": 1})),
        Some(first),
    );
    let root_id = match added {
        CommandEnvelope::Ok { data, .. } => {
            assert_eq!(data.status, "added");
            data.root.expect("added root summary").id
        }
        other => panic!("unexpected add response: {other:?}"),
    };
    let generation_before = database
        .lock()
        .unwrap()
        .plugin_inventory_generation()
        .unwrap();
    assert_eq!(
        database
            .lock()
            .unwrap()
            .plugin_inventory_user_folders()
            .unwrap()
            .len(),
        1
    );

    service.shutdown();

    let second = user_folder_path(&directory, "Second Plugins");
    assert_error(
        handle_add_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            Some(second),
        ),
        ErrorCode::Internal,
    );
    assert_error(
        handle_remove_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root_id})),
        ),
        ErrorCode::Internal,
    );
    assert_error(
        handle_clear_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1}))),
        ErrorCode::Internal,
    );
    let preflight = preflight_add_plugin_search_folder(&service, Some(json!({"schemaVersion": 1})))
        .expect_err("shutdown service must refuse the picker preflight");
    assert_eq!(preflight.user().code, ErrorCode::Internal);

    let database = database.lock().unwrap();
    assert_eq!(database.plugin_inventory_user_folders().unwrap().len(), 1);
    assert_eq!(
        database.plugin_inventory_generation().unwrap(),
        generation_before
    );
}

#[test]
fn active_service_still_accepts_valid_folder_and_preflight_boundaries() {
    let directory = TestDirectory::new();
    let database = Arc::new(Mutex::new(Database::open(directory.path()).unwrap()));
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new(1_000));
    let service = Service::new(database.clone(), clock);
    let commands = runtime();

    preflight_add_plugin_search_folder(&service, Some(json!({"schemaVersion": 1})))
        .expect("active service should accept a valid add preflight");
    let selected = user_folder_path(&directory, "VST Plugins (x64)");
    let added = handle_add_plugin_search_folder(
        &commands,
        &service,
        Some(json!({"schemaVersion": 1})),
        Some(selected),
    );
    let root_id = match added {
        CommandEnvelope::Ok { data, .. } => {
            assert_eq!(data.status, "added");
            data.root.expect("added root summary").id
        }
        other => panic!("unexpected add response: {other:?}"),
    };
    assert_eq!(
        database
            .lock()
            .unwrap()
            .plugin_inventory_user_folders()
            .unwrap()
            .len(),
        1
    );
    let removed = handle_remove_plugin_search_folder(
        &commands,
        &service,
        Some(json!({"schemaVersion": 1, "rootId": root_id})),
    );
    match removed {
        CommandEnvelope::Ok { data, .. } => assert!(data.removed),
        other => panic!("unexpected remove response: {other:?}"),
    }
    assert!(
        database
            .lock()
            .unwrap()
            .plugin_inventory_user_folders()
            .unwrap()
            .is_empty()
    );
}
