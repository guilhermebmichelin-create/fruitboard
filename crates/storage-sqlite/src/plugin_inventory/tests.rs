use super::*;
use crate::plugin_inventory::query::{
    CLASS_AGGREGATE_SQL_PREFIX, artifact_page_query, class_aggregate_query, class_key_page_query,
};
use crate::tests::TestDirectory;
use crate::{Database, MIGRATIONS, ScanRootMode, StartupView};
use rusqlite::params;
use rusqlite::types::Value as SqlValue;
use serde_json::Value as JsonValue;

const CLASS_KEY_A: &str = "vst3:0123456789ABCDEF0123456789ABCDEF";
const CLASS_KEY_B: &str = "vst3:FEDCBA9876543210FEDCBA9876543210";

fn identity(volume: u64, file: u64) -> PluginInventoryFileIdentity {
    PluginInventoryFileIdentity::new(volume, file)
}

fn user_folder_fixture(directory: &TestDirectory, name: &str) -> String {
    #[cfg(windows)]
    {
        let path = directory.path().join(name);
        std::fs::create_dir_all(&path).unwrap();
        let canonical = std::fs::canonicalize(&path).unwrap();
        let text = canonical.to_string_lossy().into_owned();
        text.strip_prefix(r"\\?\")
            .unwrap_or(&text)
            .trim_end_matches('\\')
            .to_owned()
    }
    #[cfg(not(windows))]
    {
        let _ = directory;
        format!("C:\\Synthetic\\{name}")
    }
}

fn scanned_root(
    source_kind: PluginInventoryRootSourceKind,
    path: &str,
    volume: u64,
    file: u64,
) -> PluginInventoryRootObservation {
    PluginInventoryRootObservation {
        source_kind,
        path: path.to_owned(),
        directory_identity: Some(identity(volume, file)),
        status: PluginInventoryRootStatus::Scanned,
    }
}

fn missing_root(
    source_kind: PluginInventoryRootSourceKind,
    path: &str,
) -> PluginInventoryRootObservation {
    PluginInventoryRootObservation {
        source_kind,
        path: path.to_owned(),
        directory_identity: None,
        status: PluginInventoryRootStatus::Missing,
    }
}

fn deduplicated_root(
    source_kind: PluginInventoryRootSourceKind,
    path: &str,
    volume: u64,
    file: u64,
) -> PluginInventoryRootObservation {
    PluginInventoryRootObservation {
        source_kind,
        path: path.to_owned(),
        directory_identity: Some(identity(volume, file)),
        status: PluginInventoryRootStatus::Deduplicated,
    }
}

fn declared_class(
    class_key: &str,
    kind: PluginInventoryKind,
) -> PluginInventoryDeclaredClassObservation {
    PluginInventoryDeclaredClassObservation {
        class_key: class_key.to_owned(),
        display_name: Some("Synthetic Class".to_owned()),
        vendor: Some("Synthetic Vendor".to_owned()),
        version: Some("1.2.3".to_owned()),
        category: "Audio Module Class".to_owned(),
        sub_categories: vec!["Instrument".to_owned()],
        kind,
        metadata_source: PluginInventoryModuleInfoSource::Resources,
    }
}

fn vst3_artifact(
    root_index: usize,
    label: &str,
    relative_path: &str,
    volume: u64,
    file: u64,
    classes: Vec<PluginInventoryDeclaredClassObservation>,
) -> PluginInventoryArtifactObservation {
    let metadata_status = if classes.is_empty() {
        PluginInventoryMetadataStatus::Absent
    } else {
        PluginInventoryMetadataStatus::Valid
    };
    PluginInventoryArtifactObservation {
        root_index,
        format: PluginInventoryFormat::Vst3,
        artifact_kind: PluginInventoryArtifactKind::Bundle,
        display_label: label.to_owned(),
        relative_path: relative_path.to_owned(),
        file_identity: identity(volume, file),
        byte_size: 0,
        modified_at_ns: 10,
        verification: if classes.is_empty() {
            PluginInventoryVerification::FilenameOnly
        } else {
            PluginInventoryVerification::MetadataBacked
        },
        metadata_status,
        classes,
    }
}

fn filename_artifact(
    root_index: usize,
    format: PluginInventoryFormat,
    label: &str,
    relative_path: &str,
    volume: u64,
    file: u64,
) -> PluginInventoryArtifactObservation {
    PluginInventoryArtifactObservation {
        root_index,
        format,
        artifact_kind: PluginInventoryArtifactKind::File,
        display_label: label.to_owned(),
        relative_path: relative_path.to_owned(),
        file_identity: identity(volume, file),
        byte_size: 1024,
        modified_at_ns: 10,
        verification: PluginInventoryVerification::FilenameOnly,
        metadata_status: PluginInventoryMetadataStatus::NotApplicable,
        classes: Vec::new(),
    }
}

fn commit_input(
    expected_generation: i64,
    roots: Vec<PluginInventoryRootObservation>,
    artifacts: Vec<PluginInventoryArtifactObservation>,
) -> PluginInventoryRefreshCommit {
    let counts = PluginInventoryRefreshCounts {
        roots_seen: roots.len() as u64,
        roots_scanned: roots
            .iter()
            .filter(|root| root.status == PluginInventoryRootStatus::Scanned)
            .count() as u64,
        roots_missing: roots
            .iter()
            .filter(|root| root.status == PluginInventoryRootStatus::Missing)
            .count() as u64,
        roots_deduplicated: roots
            .iter()
            .filter(|root| root.status == PluginInventoryRootStatus::Deduplicated)
            .count() as u64,
        visited_entries: 10,
        candidate_artifacts: artifacts.len() as u64,
        declared_classes: artifacts.iter().map(|item| item.classes.len() as u64).sum(),
        total_path_utf16: 100,
        elapsed_ms: 5,
    };
    PluginInventoryRefreshCommit {
        expected_generation,
        started_at_ms: 100,
        completed_at_ms: 200,
        outcome: PluginInventoryOutcome::Complete,
        reason: None,
        counts,
        inventory_version: PLUGIN_INVENTORY_VERSION,
        normalization_version: PLUGIN_INVENTORY_NORMALIZATION_VERSION,
        roots,
        artifacts,
    }
}

fn commit_complete(
    database: &mut Database,
    expected_generation: i64,
    roots: Vec<PluginInventoryRootObservation>,
    artifacts: Vec<PluginInventoryArtifactObservation>,
) -> PluginInventoryRefreshSummary {
    match database
        .commit_plugin_inventory_refresh(&commit_input(expected_generation, roots, artifacts))
        .unwrap()
    {
        PluginInventoryRefreshCommitResult::Committed(summary) => summary,
        other => panic!("expected committed summary, got {other:?}"),
    }
}

fn row_counts(database: &Database) -> (i64, i64, i64, i64, i64) {
    let count = |table: &str| -> i64 {
        database
            .connection
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap()
    };
    let generation = database
        .connection
        .query_row(
            "SELECT generation FROM plugin_inventory_state WHERE singleton = 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    (
        count("plugin_inventory_root"),
        count("plugin_inventory_refresh"),
        count("plugin_inventory_artifact"),
        count("plugin_inventory_class"),
        generation,
    )
}

fn all_items(
    database: &Database,
    query: &PluginInventoryQuery,
) -> Vec<PluginInventoryArtifactSummary> {
    let mut items = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = database
            .list_plugin_inventory(query, cursor.as_deref())
            .unwrap();
        let next = page.next_cursor.clone();
        items.extend(page.items);
        match next {
            Some(value) => cursor = Some(value),
            None => break,
        }
    }
    items
}

fn plan_details(database: &Database, sql: &str, args: &[SqlValue]) -> Vec<String> {
    let mut statement = database
        .connection
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap();
    statement
        .query_map(rusqlite::params_from_iter(args.iter()), |row| {
            row.get::<_, String>(3)
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
}

fn assert_no_private_keys(value: &JsonValue) {
    match value {
        JsonValue::Object(map) => {
            for (key, child) in map {
                assert!(
                    !matches!(
                        key.as_str(),
                        "path"
                            | "relativePath"
                            | "rootId"
                            | "directoryIdentity"
                            | "fileIdentity"
                            | "canonicalUid"
                            | "classUid"
                            | "rawMetadata"
                            | "rawMetadataJson"
                            | "registryValue"
                    ),
                    "private key {key} must not reach a read model"
                );
                assert_no_private_keys(child);
            }
        }
        JsonValue::Array(items) => {
            for item in items {
                assert_no_private_keys(item);
            }
        }
        _ => {}
    }
}

#[test]
fn migration_027_upgrade_backup_recovery_preserve_existing_data() {
    let directory = TestDirectory::new();
    // Later migrations (for example 028 project-note rich formatting) may
    // follow 027; build the pre-027 fixture from the ledger slice before it
    // rather than assuming 027 is positionally last.
    let migration_027_index = MIGRATIONS
        .iter()
        .position(|migration| migration.name == "027_plugin_inventory")
        .expect("migration 027 is registered");
    assert_eq!(migration_027_index + 1, 27);
    {
        let mut fixture =
            Database::open_with_migrations(directory.path(), &MIGRATIONS[..migration_027_index])
                .unwrap();
        fixture.set_startup_view(StartupView::Library).unwrap();
        fixture
            .add_scan_root_with_mode(
                "Saved root",
                "C:\\Synthetic\\Saved",
                ScanRootMode::DriveVirtual,
            )
            .unwrap();
    }
    let mut database = Database::open(directory.path()).unwrap();
    assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(MIGRATIONS[migration_027_index].name, "027_plugin_inventory");
    assert_eq!(database.startup_view().unwrap(), StartupView::Library);
    assert_eq!(database.list_scan_roots().unwrap().len(), 1);
    assert_eq!(
        database.list_scan_roots().unwrap()[0].display_name,
        "Saved root"
    );
    assert_eq!(row_counts(&database), (0, 0, 0, 0, 0));
    assert!(
        database
            .latest_plugin_inventory_refresh()
            .unwrap()
            .is_none()
    );

    for index in [
        "plugin_inventory_artifact_page_presence",
        "plugin_inventory_artifact_page_format",
        "plugin_inventory_artifact_root_identity",
        "plugin_inventory_class_artifact_key",
        "plugin_inventory_class_key_artifact",
        "plugin_inventory_root_source_order",
        "plugin_inventory_refresh_latest",
        "plugin_inventory_refresh_complete_generation",
    ] {
        let found: i64 = database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_schema WHERE type = 'index' AND name = ?1",
                [index],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(found, 1, "missing explicit index {index}");
    }

    let backups = std::fs::read_dir(directory.path().join("storage/backups"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with(".backup.db"))
        .collect::<Vec<_>>();
    assert_eq!(
        backups.len(),
        1,
        "upgrade must create one pre-migration backup"
    );
    let recovered_directory = TestDirectory::new();
    let recovered = Database::recover_to(&backups[0], recovered_directory.path()).unwrap();
    assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
    assert_eq!(recovered.startup_view().unwrap(), StartupView::Library);
    assert_eq!(
        recovered.list_scan_roots().unwrap()[0].display_name,
        "Saved root"
    );
    assert_eq!(row_counts(&recovered), (0, 0, 0, 0, 0));

    let fresh_backup = database.create_backup().unwrap();
    let second_recovered_directory = TestDirectory::new();
    let second = Database::recover_to(&fresh_backup, second_recovered_directory.path()).unwrap();
    assert_eq!(second.schema_version().unwrap(), MIGRATIONS.len());
}

#[test]
fn schema_constraints_reject_invalid_inventory_rows() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let connection = &mut database.connection;

    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_state (singleton, generation) VALUES (2, 0)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute("UPDATE plugin_inventory_state SET generation = -1", [])
            .is_err()
    );
    assert!(connection
        .execute(
            "INSERT INTO plugin_inventory_root (id, source_kind, path, display_label, active, last_outcome)
             VALUES ('r1', 'unknown', 'C:\\Synthetic', 'Synthetic', 1, NULL)",
            [],
        )
        .is_err());
    assert!(connection
        .execute(
            "INSERT INTO plugin_inventory_root (id, source_kind, path, display_label, active, last_outcome)
             VALUES ('r2', 'vst3-standard', 'C:\\Synthetic', 'Synthetic', 1, 'scanned')",
            [],
        )
        .is_err());
    assert!(connection
        .execute(
            "INSERT INTO plugin_inventory_root
             (id, source_kind, path, display_label, directory_volume_serial, directory_file_id, active, last_outcome)
             VALUES ('r3', 'vst3-standard', 'C:\\Synthetic', 'Synthetic', '01', '2', 1, 'scanned')",
            [],
        )
        .is_err());
    assert!(connection
        .execute(
            "INSERT INTO plugin_inventory_root
             (id, source_kind, path, display_label, directory_volume_serial, directory_file_id, active, last_outcome)
             VALUES ('r4', 'user-folder', 'C:\\Synthetic', 'Synthetic', NULL, NULL, 0, NULL)",
            [],
        )
        .is_err());
    assert!(connection
        .execute(
            "INSERT INTO plugin_inventory_root
             (id, source_kind, path, display_label, directory_volume_serial, directory_file_id, active, last_outcome)
             VALUES ('r5', 'vst3-standard', 'C:\\Synthetic', 'Synthetic', '1', '2', 1, 'scanned')",
            [],
        )
        .is_ok());
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_root
             (id, source_kind, path, display_label, active, last_outcome)
             VALUES ('r6', 'vst3-standard', 'C:\\Synthetic', 'Other', 0, 'missing')",
                [],
            )
            .is_err()
    );

    assert!(connection
        .execute(
            "INSERT INTO plugin_inventory_refresh
             (id, generation, outcome, reason_code, started_at_ms, completed_at_ms,
              roots_seen, roots_scanned, roots_missing, roots_deduplicated, visited_entries,
              candidate_artifacts, declared_classes, total_path_utf16, elapsed_ms,
              budget_exceeded, inventory_version, normalization_version)
             VALUES ('f1', 1, 'complete', 'access_denied', 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1)",
            [],
        )
        .is_err());
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_refresh
             (id, generation, outcome, reason_code, started_at_ms, completed_at_ms,
              roots_seen, roots_scanned, roots_missing, roots_deduplicated, visited_entries,
              candidate_artifacts, declared_classes, total_path_utf16, elapsed_ms,
              budget_exceeded, inventory_version, normalization_version)
             VALUES ('f2', 1, 'failed', NULL, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_refresh
             (id, generation, outcome, reason_code, started_at_ms, completed_at_ms,
              roots_seen, roots_scanned, roots_missing, roots_deduplicated, visited_entries,
              candidate_artifacts, declared_classes, total_path_utf16, elapsed_ms,
              budget_exceeded, inventory_version, normalization_version)
             VALUES ('f3', 1, 'limited', 'entry_limit', 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_refresh
             (id, generation, outcome, reason_code, started_at_ms, completed_at_ms,
              roots_seen, roots_scanned, roots_missing, roots_deduplicated, visited_entries,
              candidate_artifacts, declared_classes, total_path_utf16, elapsed_ms,
              budget_exceeded, inventory_version, normalization_version)
             VALUES ('f4', 1, 'complete', NULL, 5, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_refresh
             (id, generation, outcome, reason_code, started_at_ms, completed_at_ms,
              roots_seen, roots_scanned, roots_missing, roots_deduplicated, visited_entries,
              candidate_artifacts, declared_classes, total_path_utf16, elapsed_ms,
              budget_exceeded, inventory_version, normalization_version)
             VALUES ('f5', 1, 'complete', NULL, 1, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 1)",
                [],
            )
            .is_err()
    );

    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_artifact
             (id, root_id, format, artifact_kind, display_label, relative_path,
              identity_volume_serial, identity_file_id, byte_size, modified_at_ns,
              verification, metadata_status, presence,
              first_seen_generation, last_seen_generation)
             VALUES ('a1', 'missing-root', 'vst2', 'file', 'Label', 'Synth.dll', '1', '2',
                     1, 1, 'filename_only', 'not_applicable', 'present', 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_artifact
             (id, root_id, format, artifact_kind, display_label, relative_path,
              identity_volume_serial, identity_file_id, byte_size, modified_at_ns,
              verification, metadata_status, presence,
              first_seen_generation, last_seen_generation)
             VALUES ('a2', 'r5', 'vst2', 'file', 'Label', 'Synth.dll', '1', '2',
                     1, 1, 'metadata_backed', 'not_applicable', 'present', 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_artifact
             (id, root_id, format, artifact_kind, display_label, relative_path,
              identity_volume_serial, identity_file_id, byte_size, modified_at_ns,
              verification, metadata_status, presence,
              first_seen_generation, last_seen_generation)
             VALUES ('a3', 'r5', 'vst3', 'bundle', 'Label', 'Synth.vst3', '1', '2',
                     1, 1, 'filename_only', 'valid', 'present', 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_artifact
             (id, root_id, format, artifact_kind, display_label, relative_path,
              identity_volume_serial, identity_file_id, byte_size, modified_at_ns,
              verification, metadata_status, presence,
              first_seen_generation, last_seen_generation)
             VALUES ('a4', 'r5', 'vst3', 'bundle', 'Label', 'Synth.vst3', '1', '2',
                     1, 1, 'filename_only', 'valid', 'present', 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_artifact
             (id, root_id, format, artifact_kind, display_label, relative_path,
              identity_volume_serial, identity_file_id, byte_size, modified_at_ns,
              verification, metadata_status, presence,
              first_seen_generation, last_seen_generation)
             VALUES ('a5', 'r5', 'vst3', 'bundle', 'Label', 'Synth.vst3', '1', '2',
                     1, 1, 'filename_only', 'absent', 'present', 1, 1)",
                [],
            )
            .is_ok()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_class
             (id, artifact_id, format, class_key, display_name, vendor, version,
              category, sub_categories_json, kind, metadata_source,
              inventory_version, normalization_version)
             VALUES ('c1', 'a5', 'vst3', 'vst3:0123456789abcdef0123456789abcdef',
                     NULL, NULL, NULL, 'Audio Module Class', '[]', 'unknown', 'resources', 1, 1)",
                [],
            )
            .is_err()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_class
             (id, artifact_id, format, class_key, display_name, vendor, version,
              category, sub_categories_json, kind, metadata_source,
              inventory_version, normalization_version)
             VALUES ('c2', 'a5', 'vst3', ?1,
                     NULL, NULL, NULL, 'Audio Module Class', '[]', 'unknown', 'resources', 1, 1)",
                [CLASS_KEY_A],
            )
            .is_ok()
    );
    assert!(
        connection
            .execute(
                "INSERT INTO plugin_inventory_class
             (id, artifact_id, format, class_key, display_name, vendor, version,
              category, sub_categories_json, kind, metadata_source,
              inventory_version, normalization_version)
             VALUES ('c3', 'a5', 'vst3', ?1,
                     NULL, NULL, NULL, 'Audio Module Class', '[]', 'unknown', 'resources', 1, 1)",
                [CLASS_KEY_A],
            )
            .is_err()
    );
}

#[test]
fn complete_commit_persists_roots_artifacts_and_classes_and_serves_path_free_reads() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let user_plugins_path = user_folder_fixture(&directory, "UserPlugins");
    let user_folder = database
        .add_plugin_inventory_user_folder(&user_plugins_path)
        .unwrap();
    assert!(user_folder.active);
    assert_eq!(
        user_folder.source_kind,
        PluginInventoryRootSourceKind::UserFolder
    );
    assert_eq!(user_folder.display_label, "UserPlugins");
    assert_eq!(user_folder.last_outcome, None);
    assert_eq!(database.plugin_inventory_generation().unwrap(), 1);

    let roots = vec![
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Common\\VST3",
            1,
            10,
        ),
        scanned_root(
            PluginInventoryRootSourceKind::Vst2Standard,
            "C:\\Synthetic\\Common\\VST2",
            1,
            20,
        ),
        missing_root(
            PluginInventoryRootSourceKind::ClapStandard,
            "C:\\Synthetic\\Common\\CLAP",
        ),
        deduplicated_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Duplicate\\VST3",
            1,
            10,
        ),
        scanned_root(
            PluginInventoryRootSourceKind::UserFolder,
            &user_plugins_path,
            1,
            30,
        ),
    ];
    let artifacts = vec![
        vst3_artifact(
            0,
            "Synth",
            "Synth.vst3",
            1,
            100,
            vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
        ),
        filename_artifact(
            1,
            PluginInventoryFormat::Vst2,
            "Legacy",
            "Legacy.dll",
            1,
            200,
        ),
        filename_artifact(4, PluginInventoryFormat::Clap, "Clap", "Clap.clap", 1, 300),
    ];
    let summary = commit_complete(&mut database, 1, roots, artifacts);
    assert_eq!(summary.generation, 2);
    assert_eq!(summary.outcome, PluginInventoryOutcome::Complete);
    assert!(!summary.budget_exceeded);
    assert_eq!(summary.counts.candidate_artifacts, 3);
    assert_eq!(summary.counts.declared_classes, 1);
    assert_eq!(database.plugin_inventory_generation().unwrap(), 2);
    assert_eq!(
        database.latest_plugin_inventory_refresh().unwrap().unwrap(),
        summary
    );
    assert_eq!(row_counts(&database), (5, 1, 3, 1, 2));

    let roots_view = database.list_plugin_inventory_roots().unwrap();
    assert_eq!(roots_view.len(), 5);
    let root_kinds = roots_view
        .iter()
        .map(|root| root.source_kind)
        .collect::<Vec<_>>();
    let mut sorted_kinds = root_kinds.clone();
    sorted_kinds.sort_by_key(|kind| kind.as_str());
    assert_eq!(root_kinds, sorted_kinds);
    let missing = roots_view
        .iter()
        .find(|root| root.source_kind == PluginInventoryRootSourceKind::ClapStandard)
        .unwrap();
    assert!(!missing.active);
    assert_eq!(
        missing.last_outcome,
        Some(PluginInventoryRootStatus::Missing)
    );
    let user = roots_view
        .iter()
        .find(|root| root.source_kind == PluginInventoryRootSourceKind::UserFolder)
        .unwrap();
    assert_eq!(user.id, user_folder.id);
    assert!(user.active);
    assert_eq!(user.last_outcome, Some(PluginInventoryRootStatus::Scanned));

    let query = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 100,
    };
    let page = database.list_plugin_inventory(&query, None).unwrap();
    assert_eq!(page.items.len(), 3);
    assert!(!page.has_more);
    assert!(page.next_cursor.is_none());
    let synth = page
        .items
        .iter()
        .find(|item| item.display_label == "Synth")
        .unwrap();
    assert_eq!(synth.format, PluginInventoryFormat::Vst3);
    assert_eq!(synth.vendor.as_deref(), Some("Synthetic Vendor"));
    assert_eq!(synth.version.as_deref(), Some("1.2.3"));
    assert_eq!(synth.kind, PluginInventoryKind::Instrument);
    assert_eq!(synth.class_count, 1);
    assert_eq!(
        synth.verification,
        PluginInventoryVerification::MetadataBacked
    );
    assert!(!synth.shared_vst3_class);
    let legacy = page
        .items
        .iter()
        .find(|item| item.display_label == "Legacy")
        .unwrap();
    assert_eq!(legacy.vendor, None);
    assert_eq!(legacy.version, None);
    assert_eq!(legacy.kind, PluginInventoryKind::Unknown);
    assert_eq!(legacy.class_count, 0);

    let class = database
        .plugin_inventory_class(&synth.id, CLASS_KEY_A)
        .unwrap();
    assert_eq!(class.category, "Audio Module Class");
    assert_eq!(class.kind, PluginInventoryKind::Instrument);
    assert_eq!(
        class.metadata_source,
        PluginInventoryModuleInfoSource::Resources
    );
    assert_eq!(class.display_name.as_deref(), Some("Synthetic Class"));
    assert!(!class.shared_vst3_class);
    assert!(matches!(
        database.plugin_inventory_class(&synth.id, CLASS_KEY_B),
        Err(StorageError::NotFound)
    ));
    assert!(matches!(
        database.plugin_inventory_class("unknown-artifact", CLASS_KEY_A),
        Err(StorageError::NotFound)
    ));

    let roots_json = serde_json::to_value(&roots_view).unwrap();
    let page_json = serde_json::to_value(&page).unwrap();
    let class_json = serde_json::to_value(&class).unwrap();
    let refresh_json = serde_json::to_value(&summary).unwrap();
    for value in [&roots_json, &page_json, &class_json, &refresh_json] {
        assert_no_private_keys(value);
        let text = value.to_string();
        assert!(!text.contains("C:\\\\Synthetic"));
        assert!(!text.contains("VST3\\\\"));
        assert!(!text.contains("9988776655"));
    }
}

#[test]
fn non_authoritative_commit_outcomes_write_nothing_and_outcome_history_is_fenced() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let artifact = vst3_artifact(
        0,
        "Synth",
        "Synth.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Effect)],
    );
    commit_complete(&mut database, 0, vec![root], vec![artifact]);
    let before = row_counts(&database);
    let latest_before = database.latest_plugin_inventory_refresh().unwrap().unwrap();
    let page_before = database
        .list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 100,
            },
            None,
        )
        .unwrap();

    for (outcome, reason) in [
        (
            PluginInventoryOutcome::Partial,
            PluginInventoryReasonCode::AccessDenied,
        ),
        (
            PluginInventoryOutcome::Limited,
            PluginInventoryReasonCode::EntryLimit,
        ),
        (
            PluginInventoryOutcome::Cancelled,
            PluginInventoryReasonCode::Cancelled,
        ),
        (
            PluginInventoryOutcome::Failed,
            PluginInventoryReasonCode::InvalidBudget,
        ),
    ] {
        let input = PluginInventoryRefreshCommit {
            expected_generation: before.4,
            started_at_ms: 300,
            completed_at_ms: 400,
            outcome,
            reason: Some(reason),
            counts: PluginInventoryRefreshCounts {
                roots_seen: 1,
                roots_scanned: 0,
                roots_missing: 1,
                roots_deduplicated: 0,
                visited_entries: 2,
                candidate_artifacts: 0,
                declared_classes: 0,
                total_path_utf16: 20,
                elapsed_ms: 3,
            },
            inventory_version: 1,
            normalization_version: 1,
            roots: Vec::new(),
            artifacts: Vec::new(),
        };
        assert_eq!(
            database.commit_plugin_inventory_refresh(&input).unwrap(),
            PluginInventoryRefreshCommitResult::NotCommitted { outcome }
        );
        assert_eq!(row_counts(&database), before);
        assert_eq!(
            database.latest_plugin_inventory_refresh().unwrap().unwrap(),
            latest_before
        );
        assert_eq!(
            database
                .list_plugin_inventory(
                    &PluginInventoryQuery {
                        format: None,
                        presence: None,
                        page_size: 100,
                    },
                    None,
                )
                .unwrap(),
            page_before
        );
    }

    let mut malformed = commit_input(before.4, Vec::new(), Vec::new());
    malformed.outcome = PluginInventoryOutcome::Partial;
    malformed.reason = None;
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&malformed),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), before);

    let mut nonempty = commit_input(
        before.4,
        vec![scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\VST3",
            1,
            10,
        )],
        Vec::new(),
    );
    nonempty.outcome = PluginInventoryOutcome::Failed;
    nonempty.reason = Some(PluginInventoryReasonCode::InvalidBudget);
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&nonempty),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), before);

    let recorded = database
        .record_plugin_inventory_refresh_outcome(&PluginInventoryOutcomeInput {
            expected_generation: before.4,
            started_at_ms: 500,
            completed_at_ms: 600,
            outcome: PluginInventoryOutcome::Limited,
            reason: PluginInventoryReasonCode::TimeLimit,
            counts: PluginInventoryRefreshCounts {
                roots_seen: 1,
                roots_scanned: 0,
                roots_missing: 1,
                roots_deduplicated: 0,
                visited_entries: 50_000,
                candidate_artifacts: 100,
                declared_classes: 0,
                total_path_utf16: 1000,
                elapsed_ms: 60_000,
            },
            inventory_version: 1,
            normalization_version: 1,
        })
        .unwrap();
    assert!(recorded.budget_exceeded);
    assert_eq!(
        recorded.reason_code,
        Some(PluginInventoryReasonCode::TimeLimit)
    );
    assert_eq!(recorded.generation, before.4);
    assert_eq!(database.plugin_inventory_generation().unwrap(), before.4);
    assert_eq!(row_counts(&database).0, before.0);
    assert_eq!(row_counts(&database).2, before.2);
    assert_eq!(row_counts(&database).3, before.3);
    assert_eq!(row_counts(&database).1, before.1 + 1);
    assert_eq!(
        database.latest_plugin_inventory_refresh().unwrap().unwrap(),
        recorded
    );
    let page_after = database
        .list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 100,
            },
            None,
        )
        .unwrap();
    assert_eq!(page_after, page_before);

    assert!(matches!(
        database.record_plugin_inventory_refresh_outcome(&PluginInventoryOutcomeInput {
            expected_generation: 0,
            started_at_ms: 1,
            completed_at_ms: 2,
            outcome: PluginInventoryOutcome::Failed,
            reason: PluginInventoryReasonCode::Replaced,
            counts: PluginInventoryRefreshCounts::default(),
            inventory_version: 1,
            normalization_version: 1,
        }),
        Err(StorageError::Conflict)
    ));
    assert!(matches!(
        database.record_plugin_inventory_refresh_outcome(&PluginInventoryOutcomeInput {
            expected_generation: before.4,
            started_at_ms: 1,
            completed_at_ms: 2,
            outcome: PluginInventoryOutcome::Complete,
            reason: PluginInventoryReasonCode::Replaced,
            counts: PluginInventoryRefreshCounts::default(),
            inventory_version: 1,
            normalization_version: 1,
        }),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database).1, before.1 + 1);
}

#[test]
fn missing_is_marked_only_when_a_still_present_root_was_authoritatively_scanned() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root_a = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\RootA",
        1,
        1,
    );
    let root_b = scanned_root(
        PluginInventoryRootSourceKind::Vst2Standard,
        "C:\\Synthetic\\RootB",
        1,
        2,
    );
    let artifact_a = vst3_artifact(
        0,
        "Alpha",
        "Alpha.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    let artifact_b = filename_artifact(1, PluginInventoryFormat::Vst2, "Beta", "Beta.dll", 1, 200);
    commit_complete(
        &mut database,
        0,
        vec![root_a, root_b],
        vec![artifact_a, artifact_b],
    );
    let before_items = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    );
    let alpha_id = before_items
        .iter()
        .find(|item| item.display_label == "Alpha")
        .unwrap()
        .id
        .clone();
    let beta_id = before_items
        .iter()
        .find(|item| item.display_label == "Beta")
        .unwrap()
        .id
        .clone();

    let summary = commit_complete(
        &mut database,
        1,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst3Standard,
                "C:\\Synthetic\\RootA",
                1,
                1,
            ),
            missing_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\RootB",
            ),
        ],
        Vec::new(),
    );
    assert_eq!(summary.generation, 2);
    let by_id = |database: &Database, presence: PluginInventoryPresence| {
        all_items(
            database,
            &PluginInventoryQuery {
                format: None,
                presence: Some(presence),
                page_size: 100,
            },
        )
    };
    let present = by_id(&database, PluginInventoryPresence::Present);
    assert_eq!(present.len(), 1);
    assert_eq!(
        present[0].id, beta_id,
        "missing root must not infer absence"
    );
    let missing = by_id(&database, PluginInventoryPresence::Missing);
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].id, alpha_id);
    assert_eq!(
        missing[0].metadata_status,
        PluginInventoryMetadataStatus::Valid
    );
    assert!(
        !database
            .plugin_inventory_class(&alpha_id, CLASS_KEY_A)
            .unwrap()
            .shared_vst3_class
    );

    let restored = commit_complete(
        &mut database,
        2,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst3Standard,
                "C:\\Synthetic\\RootA",
                1,
                1,
            ),
            missing_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\RootB",
            ),
        ],
        vec![vst3_artifact(
            0,
            "Alpha restored",
            "Alpha.vst3",
            1,
            100,
            vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
        )],
    );
    assert_eq!(restored.generation, 3);
    let present = by_id(&database, PluginInventoryPresence::Present);
    assert_eq!(present.len(), 2);
    assert!(present.iter().any(|item| item.id == alpha_id));
    assert!(present.iter().any(|item| item.id == beta_id));
    assert!(by_id(&database, PluginInventoryPresence::Missing).is_empty());
}

#[test]
fn duplicate_class_key_artifacts_stay_separate_and_shared_flag_excludes_missing_rows() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let alpha = vst3_artifact(
        0,
        "Alpha",
        "Alpha.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    let beta = vst3_artifact(
        0,
        "Beta",
        "Beta.vst3",
        1,
        101,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    let gamma = vst3_artifact(
        0,
        "Gamma",
        "Gamma.vst3",
        1,
        102,
        vec![declared_class(CLASS_KEY_B, PluginInventoryKind::Effect)],
    );
    commit_complete(
        &mut database,
        0,
        vec![root.clone()],
        vec![alpha, beta, gamma],
    );
    let query = PluginInventoryQuery {
        format: Some(PluginInventoryFormat::Vst3),
        presence: Some(PluginInventoryPresence::Present),
        page_size: 100,
    };
    let items = all_items(&database, &query);
    assert_eq!(items.len(), 3);
    let alpha_item = items
        .iter()
        .find(|item| item.display_label == "Alpha")
        .unwrap();
    let beta_item = items
        .iter()
        .find(|item| item.display_label == "Beta")
        .unwrap();
    let gamma_item = items
        .iter()
        .find(|item| item.display_label == "Gamma")
        .unwrap();
    assert_ne!(alpha_item.id, beta_item.id);
    assert!(alpha_item.shared_vst3_class);
    assert!(beta_item.shared_vst3_class);
    assert!(!gamma_item.shared_vst3_class);
    assert!(
        database
            .plugin_inventory_class(&alpha_item.id, CLASS_KEY_A)
            .unwrap()
            .shared_vst3_class
    );
    assert!(
        database
            .plugin_inventory_class(&beta_item.id, CLASS_KEY_A)
            .unwrap()
            .shared_vst3_class
    );
    assert!(
        !database
            .plugin_inventory_class(&gamma_item.id, CLASS_KEY_B)
            .unwrap()
            .shared_vst3_class
    );
    let class_page = database
        .list_plugin_inventory_classes(
            &alpha_item.id,
            &PluginInventoryClassQuery { page_size: 100 },
            None,
        )
        .unwrap();
    assert_eq!(class_page.items.len(), 1);
    assert!(class_page.items[0].shared_vst3_class);

    commit_complete(
        &mut database,
        1,
        vec![scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\VST3",
            1,
            10,
        )],
        vec![vst3_artifact(
            0,
            "Alpha",
            "Alpha.vst3",
            1,
            100,
            vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
        )],
    );
    let present_items = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: Some(PluginInventoryPresence::Present),
            page_size: 100,
        },
    );
    assert_eq!(present_items.len(), 1);
    assert_eq!(present_items[0].id, alpha_item.id);
    assert!(
        !present_items[0].shared_vst3_class,
        "a present/missing pair is not a shared-class pair"
    );
    let missing_items = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: Some(PluginInventoryPresence::Missing),
            page_size: 100,
        },
    );
    assert_eq!(missing_items.len(), 2);
    assert!(missing_items.iter().all(|item| !item.shared_vst3_class));
    let beta_missing = missing_items
        .iter()
        .find(|item| item.id == beta_item.id)
        .unwrap();
    assert!(!beta_missing.shared_vst3_class);
    assert!(
        !database
            .plugin_inventory_class(&beta_item.id, CLASS_KEY_A)
            .unwrap()
            .shared_vst3_class
    );

    // Duplicate CID within one artifact is malformed and rolls back entirely.
    let before = row_counts(&database);
    let invalid = vst3_artifact(
        0,
        "Invalid",
        "Invalid.vst3",
        1,
        200,
        vec![
            declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument),
            declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument),
        ],
    );
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            2,
            vec![scanned_root(
                PluginInventoryRootSourceKind::Vst3Standard,
                "C:\\Synthetic\\VST3",
                1,
                10,
            )],
            vec![invalid],
        )),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), before);
}

#[test]
fn root_identity_reconciliation_preserves_ids_and_recomputes_auto_roots() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let user_path = user_folder_fixture(&directory, "User");
    let user = database
        .add_plugin_inventory_user_folder(&user_path)
        .unwrap();
    let roots = vec![
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\V3",
            9,
            1,
        ),
        scanned_root(PluginInventoryRootSourceKind::UserFolder, &user_path, 9, 2),
    ];
    let artifacts = vec![
        filename_artifact(0, PluginInventoryFormat::Clap, "One", "One.clap", 9, 100),
        filename_artifact(1, PluginInventoryFormat::Clap, "Two", "Two.clap", 9, 200),
    ];
    commit_complete(&mut database, 1, roots, artifacts);
    let roots_first = database.list_plugin_inventory_roots().unwrap();
    let auto_id = roots_first
        .iter()
        .find(|root| root.source_kind == PluginInventoryRootSourceKind::Vst3Standard)
        .unwrap()
        .id
        .clone();
    let user_id = roots_first
        .iter()
        .find(|root| root.source_kind == PluginInventoryRootSourceKind::UserFolder)
        .unwrap()
        .id
        .clone();
    assert_eq!(user_id, user.id);
    let items_first = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    );
    let mut ids_first = items_first
        .iter()
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();
    ids_first.sort();

    commit_complete(
        &mut database,
        2,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst3Standard,
                "C:\\Synthetic\\RenamedV3",
                9,
                1,
            ),
            scanned_root(PluginInventoryRootSourceKind::UserFolder, &user_path, 9, 2),
        ],
        vec![
            filename_artifact(
                0,
                PluginInventoryFormat::Clap,
                "One renamed",
                "One.clap",
                9,
                100,
            ),
            filename_artifact(
                1,
                PluginInventoryFormat::Clap,
                "Two renamed",
                "Two.clap",
                9,
                200,
            ),
        ],
    );
    let roots_second = database.list_plugin_inventory_roots().unwrap();
    assert!(roots_second.iter().any(|root| root.id == auto_id));
    assert!(roots_second.iter().any(|root| root.id == user_id));
    let auto_second = roots_second.iter().find(|root| root.id == auto_id).unwrap();
    assert_eq!(auto_second.display_label, "RenamedV3");
    let items_second = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    );
    let mut ids_second = items_second
        .iter()
        .map(|item| item.id.clone())
        .collect::<Vec<_>>();
    ids_second.sort();
    assert_eq!(
        ids_first, ids_second,
        "root/identity reconciliation preserves artifact IDs"
    );
    assert!(
        items_second
            .iter()
            .any(|item| item.display_label == "One renamed")
    );
    assert!(
        items_second
            .iter()
            .any(|item| item.display_label == "Two renamed")
    );

    // Dropping the auto root from the recomputed source set removes its
    // derived observations; the user-folder row and its artifact survive.
    commit_complete(
        &mut database,
        3,
        vec![scanned_root(
            PluginInventoryRootSourceKind::UserFolder,
            &user_path,
            9,
            2,
        )],
        vec![filename_artifact(
            0,
            PluginInventoryFormat::Clap,
            "Two renamed",
            "Two.clap",
            9,
            200,
        )],
    );
    let roots_third = database.list_plugin_inventory_roots().unwrap();
    assert_eq!(roots_third.len(), 1);
    assert_eq!(roots_third[0].id, user_id);
    let items_third = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    );
    assert_eq!(items_third.len(), 1);
    assert_eq!(items_third[0].display_label, "Two renamed");
    assert_eq!(row_counts(&database).1, 3);
}

#[test]
fn deduplicated_root_transition_supersedes_old_artifacts_without_duplicates() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    commit_complete(
        &mut database,
        0,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\First",
                5,
                5,
            ),
            deduplicated_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\Second",
                5,
                5,
            ),
        ],
        vec![filename_artifact(
            0,
            PluginInventoryFormat::Vst2,
            "One",
            "One.dll",
            5,
            100,
        )],
    );
    assert_eq!(row_counts(&database).2, 1);
    commit_complete(
        &mut database,
        1,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\Second",
                5,
                5,
            ),
            deduplicated_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\First",
                5,
                5,
            ),
        ],
        vec![filename_artifact(
            0,
            PluginInventoryFormat::Vst2,
            "One",
            "One.dll",
            5,
            100,
        )],
    );
    let items = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    );
    assert_eq!(
        items.len(),
        1,
        "deduplicated root must not leave a duplicate artifact"
    );
    assert_eq!(items[0].display_label, "One");
    assert_eq!(row_counts(&database).2, 1);
    let roots = database.list_plugin_inventory_roots().unwrap();
    assert_eq!(roots.len(), 2);
    assert!(roots.iter().any(|root| {
        root.last_outcome == Some(PluginInventoryRootStatus::Scanned)
            && root.display_label == "Second"
    }));
    assert!(roots.iter().any(|root| {
        root.last_outcome == Some(PluginInventoryRootStatus::Deduplicated)
            && root.display_label == "First"
    }));
}

#[test]
fn duplicate_root_identity_and_invalid_root_observations_are_rejected() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let before = row_counts(&database);
    let duplicate_scanned = vec![
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\One",
            3,
            1,
        ),
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Two",
            3,
            1,
        ),
    ];
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(0, duplicate_scanned, Vec::new())),
        Err(StorageError::Conflict)
    ));
    let premature_dedup = vec![
        deduplicated_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\One",
            3,
            1,
        ),
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Two",
            3,
            1,
        ),
    ];
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(0, premature_dedup, Vec::new())),
        Err(StorageError::Conflict)
    ));
    let user_missing = vec![missing_root(
        PluginInventoryRootSourceKind::UserFolder,
        "C:\\Synthetic\\User",
    )];
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(0, user_missing, Vec::new())),
        Err(StorageError::Conflict)
    ));
    let unconfigured_user = vec![scanned_root(
        PluginInventoryRootSourceKind::UserFolder,
        "C:\\Synthetic\\User",
        3,
        1,
    )];
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(0, unconfigured_user, Vec::new())),
        Err(StorageError::Conflict)
    ));
    let missing_with_identity = vec![PluginInventoryRootObservation {
        source_kind: PluginInventoryRootSourceKind::ClapStandard,
        path: "C:\\Synthetic\\CLAP".to_owned(),
        directory_identity: Some(identity(1, 1)),
        status: PluginInventoryRootStatus::Missing,
    }];
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            0,
            missing_with_identity,
            Vec::new()
        )),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), before);
}

#[test]
fn clear_and_folder_removal_preserve_user_configuration_and_saved_tables() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    database.set_startup_view(StartupView::Board).unwrap();
    database
        .add_scan_root_with_mode("Saved", "C:\\Synthetic\\Saved", ScanRootMode::DriveVirtual)
        .unwrap();
    let user_a_path = user_folder_fixture(&directory, "UserA");
    let user_b_path = user_folder_fixture(&directory, "UserB");
    let user_a = database
        .add_plugin_inventory_user_folder(&user_a_path)
        .unwrap();
    let user_b = database
        .add_plugin_inventory_user_folder(&user_b_path)
        .unwrap();
    assert!(matches!(
        database.add_plugin_inventory_user_folder(&user_a_path),
        Err(StorageError::Conflict)
    ));
    assert!(matches!(
        database.add_plugin_inventory_user_folder("\\\\server\\share\\plugins"),
        Err(StorageError::Conflict)
    ));
    assert!(matches!(
        database.add_plugin_inventory_user_folder("relative\\plugins"),
        Err(StorageError::Conflict)
    ));

    commit_complete(
        &mut database,
        2,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst3Standard,
                "C:\\Synthetic\\Common\\VST3",
                1,
                10,
            ),
            scanned_root(
                PluginInventoryRootSourceKind::UserFolder,
                &user_a_path,
                1,
                20,
            ),
            scanned_root(
                PluginInventoryRootSourceKind::UserFolder,
                &user_b_path,
                1,
                30,
            ),
        ],
        vec![
            filename_artifact(0, PluginInventoryFormat::Clap, "Auto", "Auto.clap", 1, 100),
            filename_artifact(1, PluginInventoryFormat::Clap, "A", "A.clap", 1, 200),
            filename_artifact(2, PluginInventoryFormat::Clap, "B", "B.clap", 1, 300),
        ],
    );
    let auto_id = database
        .list_plugin_inventory_roots()
        .unwrap()
        .into_iter()
        .find(|root| root.source_kind == PluginInventoryRootSourceKind::Vst3Standard)
        .unwrap()
        .id;
    let cursor_page = database
        .list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 1,
            },
            None,
        )
        .unwrap();
    let saved_cursor = cursor_page.next_cursor.unwrap();

    database
        .remove_plugin_inventory_user_folder(&user_a.id)
        .unwrap();
    assert_eq!(database.plugin_inventory_generation().unwrap(), 4);
    assert!(matches!(
        database.list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 10,
            },
            Some(&saved_cursor),
        ),
        Err(StorageError::StaleCursor)
    ));
    assert!(matches!(
        database.remove_plugin_inventory_user_folder(&auto_id),
        Err(StorageError::Conflict)
    ));
    assert!(matches!(
        database.remove_plugin_inventory_user_folder("unknown-root"),
        Err(StorageError::NotFound)
    ));
    let roots_after_remove = database.list_plugin_inventory_roots().unwrap();
    assert_eq!(roots_after_remove.len(), 2);
    assert!(roots_after_remove.iter().all(|root| root.id != user_a.id));
    assert!(roots_after_remove.iter().any(|root| root.id == user_b.id));
    assert_eq!(row_counts(&database).2, 2);
    assert_eq!(database.startup_view().unwrap(), StartupView::Board);
    assert_eq!(database.list_scan_roots().unwrap().len(), 1);
    assert_eq!(row_counts(&database).1, 1);

    database.clear_plugin_inventory().unwrap();
    assert_eq!(database.plugin_inventory_generation().unwrap(), 5);
    let roots_after_clear = database.list_plugin_inventory_roots().unwrap();
    assert_eq!(roots_after_clear.len(), 1);
    assert_eq!(roots_after_clear[0].id, user_b.id);
    assert_eq!(roots_after_clear[0].display_label, "UserB");
    assert!(roots_after_clear[0].active);
    assert_eq!(roots_after_clear[0].last_outcome, None);
    assert_eq!(row_counts(&database), (1, 0, 0, 0, 5));
    assert!(
        database
            .latest_plugin_inventory_refresh()
            .unwrap()
            .is_none()
    );
    assert!(
        database
            .list_plugin_inventory(
                &PluginInventoryQuery {
                    format: None,
                    presence: None,
                    page_size: 100,
                },
                None,
            )
            .unwrap()
            .items
            .is_empty()
    );
    assert_eq!(database.startup_view().unwrap(), StartupView::Board);
    assert_eq!(database.list_scan_roots().unwrap().len(), 1);

    let cleared_cursor = database.list_plugin_inventory_classes(
        &user_b.id,
        &PluginInventoryClassQuery { page_size: 100 },
        None,
    );
    assert!(matches!(cleared_cursor, Err(StorageError::NotFound)));

    let summary = commit_complete(
        &mut database,
        5,
        vec![scanned_root(
            PluginInventoryRootSourceKind::UserFolder,
            &user_b_path,
            1,
            30,
        )],
        vec![filename_artifact(
            0,
            PluginInventoryFormat::Clap,
            "B",
            "B.clap",
            1,
            300,
        )],
    );
    assert_eq!(summary.generation, 6);
    assert_eq!(row_counts(&database), (1, 1, 1, 0, 6));
    database.clear_plugin_inventory().unwrap();
    assert_eq!(database.plugin_inventory_generation().unwrap(), 7);
}

#[test]
fn adding_a_user_folder_advances_generation_and_fences_pending_previous_config_results() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let user_a_path = user_folder_fixture(&directory, "UserA");
    let user_b_path = user_folder_fixture(&directory, "UserB");
    let user_a = database
        .add_plugin_inventory_user_folder(&user_a_path)
        .unwrap();
    assert_eq!(database.plugin_inventory_generation().unwrap(), 1);
    let root_a = scanned_root(
        PluginInventoryRootSourceKind::UserFolder,
        &user_a_path,
        1,
        20,
    );
    let summary = commit_complete(
        &mut database,
        1,
        vec![root_a.clone()],
        vec![
            filename_artifact(0, PluginInventoryFormat::Clap, "One", "One.clap", 1, 100),
            filename_artifact(0, PluginInventoryFormat::Clap, "Two", "Two.clap", 1, 101),
        ],
    );
    assert_eq!(summary.generation, 2);
    assert_eq!(database.plugin_inventory_generation().unwrap(), 2);
    let query = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 1,
    };
    let cursor = database
        .list_plugin_inventory(&query, None)
        .unwrap()
        .next_cursor
        .unwrap();
    assert_eq!(row_counts(&database), (1, 1, 2, 0, 2));

    // A pending result captured generation 2 before the configuration change.
    let pending_generation = database.plugin_inventory_generation().unwrap();
    let user_b = database
        .add_plugin_inventory_user_folder(&user_b_path)
        .unwrap();
    assert_eq!(database.plugin_inventory_generation().unwrap(), 3);
    assert_eq!(row_counts(&database), (2, 1, 2, 0, 3));
    let roots = database.list_plugin_inventory_roots().unwrap();
    assert_eq!(roots.len(), 2);
    let saved_a = roots.iter().find(|root| root.id == user_a.id).unwrap();
    assert_eq!(
        saved_a.last_outcome,
        Some(PluginInventoryRootStatus::Scanned)
    );
    let saved_b = roots.iter().find(|root| root.id == user_b.id).unwrap();
    assert_eq!(saved_b.last_outcome, None);
    assert!(saved_b.active);
    assert_eq!(
        database
            .latest_plugin_inventory_refresh()
            .unwrap()
            .unwrap()
            .generation,
        2
    );
    assert_eq!(
        all_items(&database, &query)
            .iter()
            .map(|item| item.display_label.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        ["One", "Two"].into_iter().collect()
    );
    assert!(matches!(
        database.list_plugin_inventory(&query, Some(&cursor)),
        Err(StorageError::StaleCursor)
    ));

    let stale_outcome = PluginInventoryOutcomeInput {
        expected_generation: pending_generation,
        started_at_ms: 300,
        completed_at_ms: 400,
        outcome: PluginInventoryOutcome::Cancelled,
        reason: PluginInventoryReasonCode::Cancelled,
        counts: PluginInventoryRefreshCounts::default(),
        inventory_version: 1,
        normalization_version: 1,
    };
    assert!(matches!(
        database.record_plugin_inventory_refresh_outcome(&stale_outcome),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), (2, 1, 2, 0, 3));
    assert_eq!(
        database
            .latest_plugin_inventory_refresh()
            .unwrap()
            .unwrap()
            .generation,
        2
    );

    let stale_commit = commit_input(pending_generation, vec![root_a], Vec::new());
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&stale_commit),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), (2, 1, 2, 0, 3));

    let recorded = database
        .record_plugin_inventory_refresh_outcome(&PluginInventoryOutcomeInput {
            expected_generation: 3,
            started_at_ms: 500,
            completed_at_ms: 600,
            outcome: PluginInventoryOutcome::Partial,
            reason: PluginInventoryReasonCode::AccessDenied,
            counts: PluginInventoryRefreshCounts::default(),
            inventory_version: 1,
            normalization_version: 1,
        })
        .unwrap();
    assert_eq!(recorded.generation, 3);
    assert_eq!(
        database.latest_plugin_inventory_refresh().unwrap().unwrap(),
        recorded
    );
    assert_eq!(row_counts(&database), (2, 2, 2, 0, 3));
}

#[test]
fn query_paging_filters_and_generation_aware_cursors_are_bounded_and_deterministic() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst2Standard,
        "C:\\Synthetic\\Plugins",
        1,
        10,
    );
    let mut artifacts = Vec::with_capacity(105);
    for index in 0_u64..105 {
        let format = if index % 2 == 0 {
            PluginInventoryFormat::Vst2
        } else {
            PluginInventoryFormat::Clap
        };
        artifacts.push(filename_artifact(
            0,
            format,
            &format!("Plugin {index:03}"),
            &format!("Plugin{index:03}.{}", format.as_str()),
            1,
            1000 + index,
        ));
    }
    commit_complete(&mut database, 0, vec![root.clone()], artifacts.clone());

    let page_size_100 = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 100,
    };
    assert!(matches!(
        database.list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 0,
            },
            None,
        ),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 101,
            },
            None,
        ),
        Err(StorageError::InvalidSchema)
    ));
    let first = database
        .list_plugin_inventory(&page_size_100, None)
        .unwrap();
    assert_eq!(first.items.len(), 100);
    assert!(first.has_more);
    let first_cursor = first.next_cursor.clone().unwrap();
    assert!(first_cursor.len() <= 256);
    assert_eq!(
        first,
        database
            .list_plugin_inventory(&page_size_100, None)
            .unwrap(),
        "repeated first page is deterministic"
    );
    let second = database
        .list_plugin_inventory(&page_size_100, Some(&first_cursor))
        .unwrap();
    assert_eq!(second.items.len(), 5);
    assert!(!second.has_more);
    assert!(second.next_cursor.is_none());
    let mut combined = first.items.clone();
    combined.extend(second.items.clone());
    assert_eq!(combined.len(), 105);
    let ordered = combined
        .iter()
        .map(|item| {
            (
                item.presence.as_str(),
                item.format.as_str(),
                item.id.as_str(),
            )
        })
        .collect::<Vec<_>>();
    let mut sorted = ordered.clone();
    sorted.sort();
    assert_eq!(ordered, sorted);
    assert_eq!(
        combined
            .iter()
            .map(|item| item.display_label.as_str())
            .collect::<std::collections::BTreeSet<_>>()
            .len(),
        105
    );

    // A second complete commit preserves IDs and marks every third artifact
    // missing, giving filters both present/missing rows to paginate over.
    let second_commit_artifacts = artifacts
        .iter()
        .enumerate()
        .filter(|(index, _)| index % 3 != 0)
        .map(|(_, artifact)| PluginInventoryArtifactObservation {
            root_index: artifact.root_index,
            format: artifact.format,
            artifact_kind: artifact.artifact_kind,
            display_label: artifact.display_label.clone(),
            relative_path: artifact.relative_path.clone(),
            file_identity: artifact.file_identity,
            byte_size: artifact.byte_size,
            modified_at_ns: artifact.modified_at_ns,
            verification: artifact.verification,
            metadata_status: artifact.metadata_status,
            classes: Vec::new(),
        })
        .collect::<Vec<_>>();
    commit_complete(
        &mut database,
        1,
        vec![root.clone()],
        second_commit_artifacts,
    );
    assert!(matches!(
        database.list_plugin_inventory(&page_size_100, Some(&first_cursor)),
        Err(StorageError::StaleCursor)
    ));

    let present_vst2 = PluginInventoryQuery {
        format: Some(PluginInventoryFormat::Vst2),
        presence: Some(PluginInventoryPresence::Present),
        page_size: 20,
    };
    let page_one = database.list_plugin_inventory(&present_vst2, None).unwrap();
    assert_eq!(page_one.items.len(), 20);
    assert!(page_one.has_more);
    let cursor_one = page_one.next_cursor.clone().unwrap();
    assert!(matches!(
        database.list_plugin_inventory(
            &PluginInventoryQuery {
                format: Some(PluginInventoryFormat::Clap),
                presence: Some(PluginInventoryPresence::Present),
                page_size: 20,
            },
            Some(&cursor_one),
        ),
        Err(StorageError::InvalidCursor)
    ));
    assert!(matches!(
        database.list_plugin_inventory(
            &PluginInventoryQuery {
                format: Some(PluginInventoryFormat::Vst2),
                presence: Some(PluginInventoryPresence::Missing),
                page_size: 20,
            },
            Some(&cursor_one),
        ),
        Err(StorageError::InvalidCursor)
    ));
    let all_filtered = all_items(&database, &present_vst2);
    let expected_present_vst2 = (0_u64..105)
        .filter(|index| index % 3 != 0 && index % 2 == 0)
        .count();
    assert_eq!(all_filtered.len(), expected_present_vst2);
    assert!(all_filtered.iter().all(|item| {
        item.format == PluginInventoryFormat::Vst2
            && item.presence == PluginInventoryPresence::Present
    }));
    let mut seen_ids = std::collections::BTreeSet::new();
    for page in [&page_one] {
        for item in &page.items {
            assert!(seen_ids.insert(item.id.clone()));
        }
    }
    assert!(
        seen_ids.len() == 20,
        "filtered pagination starts at first match"
    );
    assert!(
        all_filtered.len() > page_one.items.len(),
        "matches continue beyond the first filtered page"
    );

    let all_present = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: Some(PluginInventoryPresence::Present),
            page_size: 100,
        },
    );
    assert_eq!(all_present.len(), 70);
    let all_missing = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: Some(PluginInventoryPresence::Missing),
            page_size: 100,
        },
    );
    assert_eq!(all_missing.len(), 35);
    assert!(
        all_missing
            .iter()
            .all(|item| item.presence == PluginInventoryPresence::Missing)
    );
    let clap_missing = all_items(
        &database,
        &PluginInventoryQuery {
            format: Some(PluginInventoryFormat::Clap),
            presence: Some(PluginInventoryPresence::Missing),
            page_size: 100,
        },
    );
    assert!(clap_missing.iter().all(|item| {
        item.format == PluginInventoryFormat::Clap
            && item.presence == PluginInventoryPresence::Missing
    }));

    let malformed_cursors = [
        "",
        "garbage",
        "pi2|2|abcdef0123456789|present|vst2|abc",
        "pi1|3|abcdef0123456789|present|vst2|abc",
        "pi1|2|wrong|present|vst2|abc",
        "pi1|2|abcdef0123456789|present|bad|abc",
        "pi1|2|abcdef0123456789|present|vst2|bad id",
        "pi1|2|abcdef0123456789|present|vst2|",
    ];
    for cursor in malformed_cursors {
        assert!(
            matches!(
                database.list_plugin_inventory(&page_size_100, Some(cursor)),
                Err(StorageError::InvalidCursor | StorageError::StaleCursor)
            ),
            "cursor {cursor:?} must be rejected"
        );
    }
    assert!(matches!(
        database.list_plugin_inventory(&page_size_100, Some(&"x".repeat(300))),
        Err(StorageError::InvalidCursor)
    ));

    // Recording a non-authoritative outcome keeps the committed generation, so
    // a valid page cursor still works; the next complete commit expires it.
    database
        .record_plugin_inventory_refresh_outcome(&PluginInventoryOutcomeInput {
            expected_generation: 2,
            started_at_ms: 700,
            completed_at_ms: 800,
            outcome: PluginInventoryOutcome::Cancelled,
            reason: PluginInventoryReasonCode::Cancelled,
            counts: PluginInventoryRefreshCounts::default(),
            inventory_version: 1,
            normalization_version: 1,
        })
        .unwrap();
    let resumable = database
        .list_plugin_inventory(&present_vst2, Some(&cursor_one))
        .unwrap();
    assert!(!resumable.items.is_empty());
    assert!(
        resumable
            .items
            .iter()
            .all(|item| item.format == PluginInventoryFormat::Vst2
                && item.presence == PluginInventoryPresence::Present)
    );
    commit_complete(&mut database, 2, vec![root], Vec::new());
    assert!(matches!(
        database.list_plugin_inventory(&present_vst2, Some(&cursor_one)),
        Err(StorageError::StaleCursor)
    ));
}

#[test]
fn class_key_lookup_pages_filters_and_flags_only_distinct_present_artifacts() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let a1 = vst3_artifact(
        0,
        "A1",
        "A1.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    let a2 = vst3_artifact(
        0,
        "A2",
        "A2.vst3",
        1,
        101,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    let a3 = vst3_artifact(
        0,
        "A3",
        "A3.vst3",
        1,
        102,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    let b1 = vst3_artifact(
        0,
        "B1",
        "B1.vst3",
        1,
        103,
        vec![declared_class(CLASS_KEY_B, PluginInventoryKind::Effect)],
    );
    let plain = filename_artifact(0, PluginInventoryFormat::Vst2, "Plain", "Plain.dll", 1, 104);
    commit_complete(
        &mut database,
        0,
        vec![root.clone()],
        vec![a1, a2, a3, b1, plain],
    );
    let before_missing = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    );
    let a1_id = before_missing
        .iter()
        .find(|item| item.display_label == "A1")
        .unwrap()
        .id
        .clone();
    let a2_id = before_missing
        .iter()
        .find(|item| item.display_label == "A2")
        .unwrap()
        .id
        .clone();
    let a3_id = before_missing
        .iter()
        .find(|item| item.display_label == "A3")
        .unwrap()
        .id
        .clone();
    let b1_id = before_missing
        .iter()
        .find(|item| item.display_label == "B1")
        .unwrap()
        .id
        .clone();

    commit_complete(
        &mut database,
        1,
        vec![root],
        vec![
            vst3_artifact(
                0,
                "A1",
                "A1.vst3",
                1,
                100,
                vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
            ),
            vst3_artifact(
                0,
                "A2",
                "A2.vst3",
                1,
                101,
                vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
            ),
            vst3_artifact(
                0,
                "B1",
                "B1.vst3",
                1,
                103,
                vec![declared_class(CLASS_KEY_B, PluginInventoryKind::Effect)],
            ),
            filename_artifact(0, PluginInventoryFormat::Vst2, "Plain", "Plain.dll", 1, 104),
        ],
    );

    let class_key_query = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 2,
    };
    let first = database
        .list_plugin_inventory_by_class_key(CLASS_KEY_A, &class_key_query, None)
        .unwrap();
    assert_eq!(first.items.len(), 2);
    assert!(first.has_more);
    let cursor = first.next_cursor.clone().unwrap();
    assert!(
        database
            .list_plugin_inventory_by_class_key(CLASS_KEY_A, &class_key_query, Some(&cursor))
            .is_ok()
    );
    assert!(matches!(
        database.list_plugin_inventory_by_class_key(CLASS_KEY_B, &class_key_query, Some(&cursor)),
        Err(StorageError::InvalidCursor)
    ));
    let filtered_query = PluginInventoryQuery {
        format: None,
        presence: Some(PluginInventoryPresence::Present),
        page_size: 2,
    };
    assert!(matches!(
        database.list_plugin_inventory_by_class_key(CLASS_KEY_A, &filtered_query, Some(&cursor)),
        Err(StorageError::InvalidCursor)
    ));
    let mut all_a = first.items.clone();
    all_a.extend(
        database
            .list_plugin_inventory_by_class_key(CLASS_KEY_A, &class_key_query, Some(&cursor))
            .unwrap()
            .items,
    );
    let second_page = database
        .list_plugin_inventory_by_class_key(CLASS_KEY_A, &class_key_query, Some(&cursor))
        .unwrap();
    assert!(!second_page.has_more);
    assert_eq!(all_a.len(), 3);
    let mut expected_ids = vec![a1_id.clone(), a2_id.clone(), a3_id.clone()];
    expected_ids.sort();
    let mut actual_ids = all_a.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    actual_ids.sort();
    assert_eq!(actual_ids, expected_ids);
    for item in &all_a {
        if item.id == a3_id {
            assert_eq!(item.presence, PluginInventoryPresence::Missing);
            assert!(!item.shared_vst3_class);
        } else {
            assert_eq!(item.presence, PluginInventoryPresence::Present);
            assert!(item.shared_vst3_class);
        }
    }

    let present_a = all_items_by_class_key(
        &database,
        CLASS_KEY_A,
        &PluginInventoryQuery {
            format: Some(PluginInventoryFormat::Vst3),
            presence: Some(PluginInventoryPresence::Present),
            page_size: 1,
        },
    );
    assert_eq!(present_a.len(), 2);
    assert!(present_a.iter().all(|item| item.shared_vst3_class));
    assert_eq!(
        present_a
            .iter()
            .map(|item| item.id.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        [a1_id.as_str(), a2_id.as_str()].into_iter().collect()
    );
    let missing_a = all_items_by_class_key(
        &database,
        CLASS_KEY_A,
        &PluginInventoryQuery {
            format: None,
            presence: Some(PluginInventoryPresence::Missing),
            page_size: 100,
        },
    );
    assert_eq!(missing_a.len(), 1);
    assert_eq!(missing_a[0].id, a3_id);
    assert!(!missing_a[0].shared_vst3_class);
    let wrong_format = all_items_by_class_key(
        &database,
        CLASS_KEY_A,
        &PluginInventoryQuery {
            format: Some(PluginInventoryFormat::Vst2),
            presence: None,
            page_size: 100,
        },
    );
    assert!(wrong_format.is_empty());
    let unknown_class_key = all_items_by_class_key(
        &database,
        "vst3:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        &class_key_query,
    );
    assert!(unknown_class_key.is_empty());
    assert!(matches!(
        database.list_plugin_inventory_by_class_key("vst3:lowercase", &class_key_query, None,),
        Err(StorageError::InvalidSchema)
    ));

    assert!(
        database
            .plugin_inventory_class(&a1_id, CLASS_KEY_A)
            .unwrap()
            .shared_vst3_class
    );
    assert!(
        !database
            .plugin_inventory_class(&a3_id, CLASS_KEY_A)
            .unwrap()
            .shared_vst3_class
    );
    assert!(
        !database
            .plugin_inventory_class(&b1_id, CLASS_KEY_B)
            .unwrap()
            .shared_vst3_class
    );
    assert!(matches!(
        database.plugin_inventory_class(&a1_id, CLASS_KEY_B),
        Err(StorageError::NotFound)
    ));

    // Class paging uses at most 100 per page with limit + 1 continuation.
    let many_classes = (0_u32..105)
        .map(|index| declared_class(&format!("vst3:{index:032X}"), PluginInventoryKind::Effect))
        .collect::<Vec<_>>();
    commit_complete(
        &mut database,
        2,
        vec![scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\VST3",
            1,
            10,
        )],
        vec![vst3_artifact(0, "Many", "Many.vst3", 1, 500, many_classes)],
    );
    let many_id = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    )
    .into_iter()
    .find(|item| item.display_label == "Many")
    .unwrap()
    .id;
    let class_query = PluginInventoryClassQuery { page_size: 100 };
    let class_first = database
        .list_plugin_inventory_classes(&many_id, &class_query, None)
        .unwrap();
    assert_eq!(class_first.items.len(), 100);
    assert!(class_first.has_more);
    let class_cursor = class_first.next_cursor.clone().unwrap();
    let class_second = database
        .list_plugin_inventory_classes(&many_id, &class_query, Some(&class_cursor))
        .unwrap();
    assert_eq!(class_second.items.len(), 5);
    assert!(!class_second.has_more);
    assert!(matches!(
        database.list_plugin_inventory_classes(&a1_id, &class_query, Some(&class_cursor)),
        Err(StorageError::InvalidCursor)
    ));
    assert!(matches!(
        database.list_plugin_inventory_classes(
            &many_id,
            &PluginInventoryClassQuery { page_size: 101 },
            None,
        ),
        Err(StorageError::InvalidSchema)
    ));
    assert!(matches!(
        database.list_plugin_inventory_classes("unknown-artifact", &class_query, None),
        Err(StorageError::NotFound)
    ));
}

fn all_items_by_class_key(
    database: &Database,
    class_key: &str,
    query: &PluginInventoryQuery,
) -> Vec<PluginInventoryArtifactSummary> {
    let mut items = Vec::new();
    let mut cursor: Option<String> = None;
    loop {
        let page = database
            .list_plugin_inventory_by_class_key(class_key, query, cursor.as_deref())
            .unwrap();
        let next = page.next_cursor.clone();
        items.extend(page.items);
        match next {
            Some(value) => cursor = Some(value),
            None => break,
        }
    }
    items
}

#[test]
fn query_plans_use_explicit_indexes_and_response_sizes_stay_bounded() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let artifact = vst3_artifact(
        0,
        "Synth",
        "Synth.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    commit_complete(&mut database, 0, vec![root], vec![artifact]);

    let artifact_plan = {
        let (sql, args) = artifact_page_query(None, None, None, 101);
        plan_details(&database, &sql, &args)
    };
    assert!(
        artifact_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_artifact_page_presence")),
        "primary page must use its explicit composite index: {artifact_plan:?}"
    );
    assert!(
        !artifact_plan.iter().any(|detail| detail == "SCAN a"
            || (detail.starts_with("SCAN a ") && !detail.contains("USING INDEX"))),
        "primary page must not table-scan artifacts: {artifact_plan:?}"
    );
    let format_plan = {
        let (sql, args) = artifact_page_query(Some(PluginInventoryFormat::Vst3), None, None, 101);
        plan_details(&database, &sql, &args)
    };
    assert!(
        format_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_artifact_page_format")),
        "format-filtered page must use the format/presence/id index: {format_plan:?}"
    );
    assert!(
        !format_plan.iter().any(|detail| detail == "SCAN a"
            || (detail.starts_with("SCAN a ") && !detail.contains("USING INDEX"))),
        "format-filtered page must not table-scan artifacts: {format_plan:?}"
    );
    let presence_plan = {
        let (sql, args) =
            artifact_page_query(None, Some(PluginInventoryPresence::Present), None, 101);
        plan_details(&database, &sql, &args)
    };
    assert!(
        presence_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_artifact_page_presence")),
        "presence-filtered page must use the presence/format/id index: {presence_plan:?}"
    );
    let class_key_plan = {
        let (sql, args) = class_key_page_query(CLASS_KEY_A, None, None, None, 101);
        plan_details(&database, &sql, &args)
    };
    assert!(
        class_key_plan.iter().any(|detail| {
            detail.contains("SEARCH declared USING")
                && detail.contains("plugin_inventory_class_key_artifact")
        }),
        "class-key page must look up class_key through the class-key index: {class_key_plan:?}"
    );
    assert!(
        class_key_plan
            .iter()
            .any(|detail| detail.starts_with("SEARCH a USING") && detail.contains("id=?")),
        "class-key page must resolve artifacts by indexed primary key: {class_key_plan:?}"
    );
    let continuation_plan = {
        let cursor = super::query::DecodedArtifactCursor {
            presence: PluginInventoryPresence::Present,
            format: PluginInventoryFormat::Vst3,
            id: "artifact-id".to_owned(),
        };
        let (sql, args) = artifact_page_query(None, None, Some(&cursor), 101);
        plan_details(&database, &sql, &args)
    };
    assert!(
        continuation_plan.iter().any(|detail| {
            detail.starts_with("SEARCH a USING INDEX plugin_inventory_artifact_page_presence")
        }),
        "keyset continuation must seek through the page index: {continuation_plan:?}"
    );
    let aggregate_ids = vec!["artifact-a".to_owned(), "artifact-b".to_owned()];
    let (aggregate_sql, aggregate_args) = class_aggregate_query(&aggregate_ids);
    assert!(aggregate_sql.starts_with(CLASS_AGGREGATE_SQL_PREFIX));
    let aggregate_plan = plan_details(&database, &aggregate_sql, &aggregate_args);
    assert!(
        aggregate_plan.iter().any(|detail| {
            detail.contains("SEARCH c USING")
                && detail.contains("plugin_inventory_class_artifact_key")
        }),
        "class aggregate must use the artifact/class-key index: {aggregate_plan:?}"
    );
    let lookup_plan = plan_details(
        &database,
        "SELECT id FROM plugin_inventory_artifact
         WHERE root_id = ?1 AND identity_volume_serial = ?2 AND identity_file_id = ?3",
        &[
            SqlValue::Text("root".to_owned()),
            SqlValue::Text("1".to_owned()),
            SqlValue::Text("2".to_owned()),
        ],
    );
    assert!(
        lookup_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_artifact_root_identity")),
        "artifact root/identity lookup must use its unique index: {lookup_plan:?}"
    );
    let class_lookup_plan = plan_details(
        &database,
        "SELECT id FROM plugin_inventory_class
         WHERE artifact_id = ?1 AND class_key = ?2",
        &[
            SqlValue::Text("artifact".to_owned()),
            SqlValue::Text(CLASS_KEY_A.to_owned()),
        ],
    );
    assert!(
        class_lookup_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_class_artifact_key")),
        "artifact/class-key class lookup must use its unique index: {class_lookup_plan:?}"
    );
    let root_order_plan = plan_details(
        &database,
        "SELECT id FROM plugin_inventory_root ORDER BY source_kind, id LIMIT 65",
        &[],
    );
    assert!(
        root_order_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_root_source_order")),
        "root query must use ordered source-kind index: {root_order_plan:?}"
    );
    let latest_plan = plan_details(
        &database,
        "SELECT id FROM plugin_inventory_refresh
         ORDER BY generation DESC, completed_at_ms DESC, id DESC LIMIT 1",
        &[],
    );
    assert!(
        latest_plan
            .iter()
            .any(|detail| detail.contains("plugin_inventory_refresh_latest")),
        "latest refresh lookup must use its explicit index: {latest_plan:?}"
    );
    let artifact_page = database
        .list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 100,
            },
            None,
        )
        .unwrap();
    assert!(
        serde_json::to_vec(&artifact_page).unwrap().len() <= MAX_PLUGIN_INVENTORY_RESPONSE_BYTES
    );

    // Worst-case bounded page: 100 artifacts with max-size bounded display
    // text and declared metadata must still serialize within the response cap.
    let mut roots = vec![scanned_root(
        PluginInventoryRootSourceKind::Vst2Standard,
        "C:\\Synthetic\\Wide",
        2,
        1,
    )];
    roots.push(scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\WideV3",
        2,
        2,
    ));
    let long_label = "\u{0001}".repeat(128);
    let long_vendor = "\u{0002}".repeat(128);
    let long_version = "\u{0003}".repeat(128);
    let mut wide_artifacts = Vec::new();
    for index in 0_u64..100 {
        let mut class = declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument);
        class.display_name = Some(long_label.clone());
        class.vendor = Some(long_vendor.clone());
        class.version = Some(long_version.clone());
        class.sub_categories = vec![long_label.clone(); 64];
        wide_artifacts.push(vst3_artifact(
            1,
            &long_label,
            &format!("Plugin{index:03}.vst3"),
            2,
            1000 + index,
            vec![class],
        ));
    }
    commit_complete(&mut database, 1, roots, wide_artifacts);
    let wide_page = database
        .list_plugin_inventory(
            &PluginInventoryQuery {
                format: None,
                presence: None,
                page_size: 100,
            },
            None,
        )
        .unwrap();
    assert_eq!(wide_page.items.len(), 100);
    let serialized = serde_json::to_vec(&wide_page).unwrap();
    assert!(serialized.len() <= MAX_PLUGIN_INVENTORY_RESPONSE_BYTES);
    assert_no_private_keys(&serde_json::to_value(&wide_page).unwrap());
    let class_page = database
        .list_plugin_inventory_classes(
            &wide_page.items[0].id,
            &PluginInventoryClassQuery { page_size: 100 },
            None,
        )
        .unwrap();
    assert!(serde_json::to_vec(&class_page).unwrap().len() <= MAX_PLUGIN_INVENTORY_RESPONSE_BYTES);
    let roots_json = serde_json::to_value(database.list_plugin_inventory_roots().unwrap()).unwrap();
    assert!(
        serde_json::to_vec(&database.latest_plugin_inventory_refresh().unwrap())
            .unwrap()
            .len()
            <= MAX_PLUGIN_INVENTORY_RESPONSE_BYTES
    );
    assert_no_private_keys(&roots_json);
}

#[test]
fn request_shapes_and_bounds_are_validated_without_partial_writes() {
    assert!(
        serde_json::from_str::<PluginInventoryQuery>(
            r#"{"format":"vst3","presence":"present","pageSize":10,"path":"C:\\private"}"#,
        )
        .is_err()
    );
    assert!(
        serde_json::from_str::<PluginInventoryClassQuery>(
            r#"{"pageSize":10,"artifactPath":"C:\\private"}"#,
        )
        .is_err()
    );

    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let before = row_counts(&database);
    let too_long_root = format!("C:\\{}", "a".repeat(4097));
    let invalid_roots = [
        "\\\\server\\share",
        "C:relative",
        "C:\\bad\\..\\escape",
        "C:\\bad\\component:stream",
        "C:\\bad\\control\u{0007}",
        too_long_root.as_str(),
    ];
    for path in invalid_roots {
        let root = PluginInventoryRootObservation {
            source_kind: PluginInventoryRootSourceKind::Vst3Standard,
            path: path.to_owned(),
            directory_identity: Some(identity(1, 1)),
            status: PluginInventoryRootStatus::Scanned,
        };
        assert!(matches!(
            database.commit_plugin_inventory_refresh(&commit_input(0, vec![root], Vec::new())),
            Err(StorageError::Conflict)
        ));
    }

    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let mut invalid_artifact =
        filename_artifact(0, PluginInventoryFormat::Vst2, "Bad", "Bad.dll", 1, 100);
    invalid_artifact.display_label = "A".repeat(129);
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            0,
            vec![root.clone()],
            vec![invalid_artifact],
        )),
        Err(StorageError::Conflict)
    ));

    let mut invalid_path =
        filename_artifact(0, PluginInventoryFormat::Vst2, "Good", "Good.dll", 1, 101);
    invalid_path.relative_path = "sub/Good.dll".to_owned();
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            0,
            vec![root.clone()],
            vec![invalid_path],
        )),
        Err(StorageError::Conflict)
    ));

    let mut invalid_class = declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument);
    invalid_class.class_key = "vst3:not-a-key".to_owned();
    let invalid_vst3 = vst3_artifact(0, "Bad class", "BadClass.vst3", 1, 102, vec![invalid_class]);
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            0,
            vec![root.clone()],
            vec![invalid_vst3],
        )),
        Err(StorageError::Conflict)
    ));

    let mut too_many_subcategories = declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument);
    too_many_subcategories.sub_categories = vec!["Fx".to_owned(); 65];
    let invalid_vst3 = vst3_artifact(
        0,
        "Bad subcats",
        "BadSubcats.vst3",
        1,
        103,
        vec![too_many_subcategories],
    );
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            0,
            vec![root.clone()],
            vec![invalid_vst3],
        )),
        Err(StorageError::Conflict)
    ));

    let mut bad_versions = commit_input(0, vec![root.clone()], Vec::new());
    bad_versions.inventory_version = 2;
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&bad_versions),
        Err(StorageError::Conflict)
    ));
    let mut bad_reason = commit_input(0, vec![root.clone()], Vec::new());
    bad_reason.reason = Some(PluginInventoryReasonCode::AccessDenied);
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&bad_reason),
        Err(StorageError::Conflict)
    ));
    let mut bad_timestamps = commit_input(0, vec![root.clone()], Vec::new());
    bad_timestamps.completed_at_ms = 1;
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&bad_timestamps),
        Err(StorageError::Conflict)
    ));
    let duplicate_root_paths = vec![
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Same",
            1,
            1,
        ),
        scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Same",
            1,
            2,
        ),
    ];
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(
            0,
            duplicate_root_paths,
            Vec::new(),
        )),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database), before);
    let invalid_user_paths = ["C:\\bad\u{0000}path", "C:/forward/slash", "C:\\"];
    assert!(
        database
            .add_plugin_inventory_user_folder(invalid_user_paths[0])
            .is_err()
    );
    assert!(
        database
            .add_plugin_inventory_user_folder(invalid_user_paths[1])
            .is_err()
    );
    assert!(
        database
            .add_plugin_inventory_user_folder(invalid_user_paths[2])
            .is_ok()
    );
}

#[test]
fn user_folder_paths_are_canonicalized_at_storage_time_and_not_debug_exposed() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let canonical = user_folder_fixture(&directory, "CanonicalFolder");
    let with_trailing_separator = format!("{canonical}\\");
    let root = database
        .add_plugin_inventory_user_folder(&with_trailing_separator)
        .unwrap();
    assert_eq!(root.display_label, "CanonicalFolder");
    let stored = database.plugin_inventory_user_folders().unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].id(), root.id);
    assert_eq!(stored[0].path(), canonical);
    let debug = format!("{:?}", stored[0]);
    assert!(!debug.contains("CanonicalFolder"));
    assert!(!debug.contains("Synthetic"));
    assert!(matches!(
        database.add_plugin_inventory_user_folder(&canonical),
        Err(StorageError::Conflict)
    ));
    #[cfg(windows)]
    {
        let switched_drive = format!("{}{}", canonical[..1].to_ascii_lowercase(), &canonical[1..]);
        assert!(matches!(
            database.add_plugin_inventory_user_folder(&switched_drive),
            Err(StorageError::Conflict)
        ));
    }
}

#[test]
fn nested_deduplicated_root_contract_accepts_covered_descendants_only() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    commit_complete(
        &mut database,
        0,
        vec![
            scanned_root(
                PluginInventoryRootSourceKind::Vst2Standard,
                "C:\\Synthetic\\Plugins",
                1,
                10,
            ),
            deduplicated_root(
                PluginInventoryRootSourceKind::ClapStandard,
                "C:\\Synthetic\\Plugins\\Sub",
                1,
                20,
            ),
        ],
        vec![filename_artifact(
            0,
            PluginInventoryFormat::Clap,
            "Sub",
            "Sub\\Sub.clap",
            1,
            200,
        )],
    );
    assert_eq!(row_counts(&database).2, 1);
    let roots = database.list_plugin_inventory_roots().unwrap();
    assert!(roots.iter().any(|root| {
        root.last_outcome == Some(PluginInventoryRootStatus::Deduplicated)
            && root.display_label == "Sub"
    }));

    let directory_b = TestDirectory::new();
    let mut database_b = Database::open(directory_b.path()).unwrap();
    let before = row_counts(&database_b);
    assert!(matches!(
        database_b.commit_plugin_inventory_refresh(&commit_input(
            0,
            vec![
                scanned_root(
                    PluginInventoryRootSourceKind::Vst2Standard,
                    "C:\\Synthetic\\One",
                    1,
                    10,
                ),
                deduplicated_root(
                    PluginInventoryRootSourceKind::Vst2Standard,
                    "C:\\Synthetic\\Two",
                    1,
                    20,
                ),
            ],
            Vec::new(),
        )),
        Err(StorageError::Conflict)
    ));
    assert_eq!(row_counts(&database_b), before);
}

#[test]
fn class_pages_chunk_valid_wide_rows_within_the_response_ceiling() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\WideClasses",
        1,
        10,
    );
    let long_text = "\u{0001}".repeat(128);
    let classes = (0_u32..100)
        .map(|index| {
            let mut class = declared_class(
                &format!("vst3:{index:032X}"),
                PluginInventoryKind::Instrument,
            );
            class.display_name = Some(long_text.clone());
            class.vendor = Some(long_text.clone());
            class.version = Some(long_text.clone());
            class.sub_categories = vec![long_text.clone(); 64];
            class
        })
        .collect::<Vec<_>>();
    commit_complete(
        &mut database,
        0,
        vec![root],
        vec![vst3_artifact(0, "Wide", "Wide.vst3", 1, 100, classes)],
    );
    let artifact_id = all_items(
        &database,
        &PluginInventoryQuery {
            format: None,
            presence: None,
            page_size: 100,
        },
    )[0]
    .id
    .clone();
    let query = PluginInventoryClassQuery { page_size: 100 };
    let mut seen = std::collections::BTreeSet::new();
    let mut cursor: Option<String> = None;
    let mut pages = 0usize;
    loop {
        let page = database
            .list_plugin_inventory_classes(&artifact_id, &query, cursor.as_deref())
            .unwrap();
        assert!(!page.items.is_empty());
        assert!(serde_json::to_vec(&page).unwrap().len() <= MAX_PLUGIN_INVENTORY_RESPONSE_BYTES);
        if page.has_more {
            assert!(page.items.len() < 100);
            assert!(page.next_cursor.is_some());
        } else {
            assert!(page.next_cursor.is_none());
        }
        for item in page.items {
            assert!(seen.insert(item.id));
        }
        pages += 1;
        cursor = page.next_cursor;
        if cursor.is_none() {
            break;
        }
    }
    assert_eq!(seen.len(), 100);
    assert!(pages > 1);
}

#[test]
fn sync_projection_omits_all_plugin_inventory_state() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let before = database
        .list_export_association_decision_projection()
        .unwrap();
    commit_complete(
        &mut database,
        0,
        vec![scanned_root(
            PluginInventoryRootSourceKind::Vst2Standard,
            "C:\\Synthetic\\SyncOmission",
            1,
            10,
        )],
        vec![filename_artifact(
            0,
            PluginInventoryFormat::Vst2,
            "PrivateInventoryLabel",
            "PrivateInventoryLabel.dll",
            1,
            100,
        )],
    );
    let after = database
        .list_export_association_decision_projection()
        .unwrap();
    assert_eq!(before.len(), after.len());
    let serialized = serde_json::to_string(&after).unwrap();
    assert!(!serialized.contains("PrivateInventoryLabel"));
    assert!(!serialized.contains("SyncOmission"));
    assert!(!serialized.contains("plugin_inventory"));
}

#[test]
fn tampered_read_rows_fail_closed() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let artifact = vst3_artifact(
        0,
        "Synth",
        "Synth.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    commit_complete(&mut database, 0, vec![root], vec![artifact]);
    let query = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 100,
    };
    let page = database.list_plugin_inventory(&query, None).unwrap();
    let artifact_id = page.items[0].id.clone();
    database
        .connection
        .execute(
            "UPDATE plugin_inventory_artifact SET display_label = ?1 WHERE id = ?2",
            params!["A".repeat(129), artifact_id],
        )
        .unwrap();
    assert!(matches!(
        database.list_plugin_inventory(&query, None),
        Err(StorageError::InvalidSchema)
    ));
    database
        .connection
        .execute(
            "UPDATE plugin_inventory_artifact SET display_label = 'Synth' WHERE id = ?1",
            [&artifact_id],
        )
        .unwrap();
    database
        .connection
        .execute(
            "UPDATE plugin_inventory_class SET sub_categories_json = 'not json' WHERE artifact_id = ?1",
            [&artifact_id],
        )
        .unwrap();
    assert!(matches!(
        database.plugin_inventory_class(&artifact_id, CLASS_KEY_A),
        Err(StorageError::InvalidSchema)
    ));
}

#[test]
fn stored_root_activity_must_match_source_kind_and_outcome() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    commit_complete(
        &mut database,
        0,
        vec![scanned_root(
            PluginInventoryRootSourceKind::Vst3Standard,
            "C:\\Synthetic\\Root",
            1,
            10,
        )],
        Vec::new(),
    );
    let root_id = database.list_plugin_inventory_roots().unwrap()[0]
        .id
        .clone();
    let update_root = |database: &Database,
                       active: i64,
                       last_outcome: Option<&str>,
                       volume: Option<&str>,
                       file: Option<&str>| {
        database
            .connection
            .execute(
                "UPDATE plugin_inventory_root
                 SET active = ?1, last_outcome = ?2,
                     directory_volume_serial = ?3, directory_file_id = ?4
                 WHERE id = ?5",
                params![active, last_outcome, volume, file, &root_id],
            )
            .unwrap();
    };

    // Scanned auto roots are active; tampered inactive or missing rows fail.
    update_root(&database, 0, Some("scanned"), Some("1"), Some("10"));
    assert!(matches!(
        database.list_plugin_inventory_roots(),
        Err(StorageError::InvalidSchema)
    ));
    update_root(&database, 1, Some("missing"), None, None);
    assert!(matches!(
        database.list_plugin_inventory_roots(),
        Err(StorageError::InvalidSchema)
    ));
    // An inactive missing observation and a restored scanned row are valid.
    update_root(&database, 0, Some("missing"), None, None);
    assert!(!database.list_plugin_inventory_roots().unwrap()[0].active);
    update_root(&database, 1, Some("scanned"), Some("1"), Some("10"));
    assert!(database.list_plugin_inventory_roots().unwrap()[0].active);
    // Auto-discovered roots only exist after a refresh outcome was recorded.
    update_root(&database, 1, None, None, None);
    assert!(matches!(
        database.list_plugin_inventory_roots(),
        Err(StorageError::InvalidSchema)
    ));
    update_root(&database, 1, Some("scanned"), Some("1"), Some("10"));

    // Configured user folders are always active and cannot record a missing
    // observation, which the refresh contract forbids for that source kind.
    database
        .connection
        .execute(
            "INSERT INTO plugin_inventory_root
             (id, source_kind, path, display_label, active, last_outcome)
             VALUES ('user-root', 'user-folder', 'C:\\Synthetic\\User', 'User', 1, NULL)",
            [],
        )
        .unwrap();
    let roots = database.list_plugin_inventory_roots().unwrap();
    let user = roots.iter().find(|root| root.id == "user-root").unwrap();
    assert!(user.active);
    assert_eq!(user.last_outcome, None);
    database
        .connection
        .execute(
            "UPDATE plugin_inventory_root SET last_outcome = 'missing' WHERE id = 'user-root'",
            [],
        )
        .unwrap();
    assert!(matches!(
        database.list_plugin_inventory_roots(),
        Err(StorageError::InvalidSchema)
    ));
    database
        .connection
        .execute(
            "UPDATE plugin_inventory_root
             SET last_outcome = 'scanned',
                 directory_volume_serial = '1', directory_file_id = '2'
             WHERE id = 'user-root'",
            [],
        )
        .unwrap();
    let roots = database.list_plugin_inventory_roots().unwrap();
    let user = roots.iter().find(|root| root.id == "user-root").unwrap();
    assert!(user.active);
    assert_eq!(user.last_outcome, Some(PluginInventoryRootStatus::Scanned));
}

#[test]
fn aliased_root_path_spellings_are_rejected() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    for second in ["c:\\plugins\\", "C:\\Plugins\\"] {
        let roots = vec![
            missing_root(PluginInventoryRootSourceKind::Vst3Standard, "C:\\Plugins"),
            missing_root(PluginInventoryRootSourceKind::Vst3Standard, second),
        ];
        assert!(
            matches!(
                database.commit_plugin_inventory_refresh(&commit_input(0, roots, vec![])),
                Err(StorageError::Conflict)
            ),
            "aliased root spelling {second:?} must be rejected"
        );
    }
    assert_eq!(database.plugin_inventory_generation().unwrap(), 0);
    assert!(database.list_plugin_inventory_roots().unwrap().is_empty());
}

#[test]
fn over_cap_stored_roots_fail_closed_on_commit() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    for index in 0..(MAX_PLUGIN_INVENTORY_ROOTS + 1) {
        database
            .connection
            .execute(
                "INSERT INTO plugin_inventory_root
                 (id, source_kind, path, display_label,
                  directory_volume_serial, directory_file_id, active, last_outcome)
                 VALUES (?1, 'vst3-standard', ?2, 'label', NULL, NULL, 1, NULL)",
                params![
                    format!("root{index}"),
                    format!("C:\\Synthetic\\Root{index}")
                ],
            )
            .unwrap();
    }
    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit_input(0, vec![], vec![])),
        Err(StorageError::InvalidSchema)
    ));
    assert_eq!(database.plugin_inventory_generation().unwrap(), 0);
    let stored: i64 = database
        .connection
        .query_row("SELECT COUNT(*) FROM plugin_inventory_root", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(stored, (MAX_PLUGIN_INVENTORY_ROOTS + 1) as i64);
}

#[test]
fn oversized_stored_sub_categories_bytes_fail_closed() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let artifact = vst3_artifact(
        0,
        "Synth",
        "Synth.vst3",
        1,
        100,
        vec![declared_class(CLASS_KEY_A, PluginInventoryKind::Instrument)],
    );
    commit_complete(&mut database, 0, vec![root], vec![artifact]);
    let query = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 100,
    };
    let page = database.list_plugin_inventory(&query, None).unwrap();
    let artifact_id = page.items[0].id.clone();
    // 64 entries at the exact display bound (256 bytes / 128 UTF-16 units
    // each), encoded with 4-byte characters and space padding so the stored
    // byte length exceeds the bound while the character count still
    // satisfies the SQL length CHECK.
    let entry = "\u{1F600}".repeat(64);
    let quoted = format!("\"{entry}\"");
    let mut json = format!("[{}]", vec![quoted; 64].join(","));
    while json.len() <= MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES {
        json.push(' ');
    }
    assert!(json.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES);
    assert!(json.chars().count() <= 131_072);
    database
        .connection
        .execute(
            "UPDATE plugin_inventory_class SET sub_categories_json = ?1 WHERE artifact_id = ?2",
            params![json, artifact_id],
        )
        .unwrap();
    assert!(matches!(
        database.plugin_inventory_class(&artifact_id, CLASS_KEY_A),
        Err(StorageError::InvalidSchema)
    ));
}

#[test]
fn filename_only_artifact_with_class_rows_fails_closed() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).unwrap();
    let root = scanned_root(
        PluginInventoryRootSourceKind::Vst3Standard,
        "C:\\Synthetic\\VST3",
        1,
        10,
    );
    let artifact = vst3_artifact(0, "Synth", "Synth.vst3", 1, 100, vec![]);
    commit_complete(&mut database, 0, vec![root], vec![artifact]);
    let query = PluginInventoryQuery {
        format: None,
        presence: None,
        page_size: 100,
    };
    let page = database.list_plugin_inventory(&query, None).unwrap();
    let artifact_id = page.items[0].id.clone();
    assert_eq!(page.items[0].class_count, 0);
    database
        .connection
        .execute(
            "INSERT INTO plugin_inventory_class
             (id, artifact_id, format, class_key, display_name, vendor,
              version, category, sub_categories_json, kind, metadata_source,
              inventory_version, normalization_version)
             VALUES ('tampered-class', ?1, 'vst3', ?2, NULL, NULL, NULL,
                     'Audio Module Class', '[]', 'unknown', 'resources', 1, 1)",
            params![artifact_id, CLASS_KEY_B],
        )
        .unwrap();
    assert!(matches!(
        database.list_plugin_inventory(&query, None),
        Err(StorageError::InvalidSchema)
    ));
}
