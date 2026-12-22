use super::{
    validate_device_local_root_path, validate_relative_path, validate_user_folder_input_path,
};
use crate::{
    Database, PLUGIN_INVENTORY_NORMALIZATION_VERSION, PLUGIN_INVENTORY_VERSION,
    PluginInventoryArtifactKind, PluginInventoryArtifactObservation, PluginInventoryFileIdentity,
    PluginInventoryFormat, PluginInventoryMetadataStatus, PluginInventoryOutcome,
    PluginInventoryRefreshCommit, PluginInventoryRefreshCounts, PluginInventoryRootObservation,
    PluginInventoryRootSourceKind, PluginInventoryRootStatus, PluginInventoryVerification,
    StorageError,
};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn device_local_root_paths_reject_win32_alias_reserved_and_control_spellings() {
    let overlong_component = format!("C:\\Synthetic\\{}", "a".repeat(256));
    for path in [
        "C:\\Synthetic\\CON",
        "C:\\Synthetic\\nul.txt",
        "C:\\Synthetic\\COM1",
        "C:\\Synthetic\\LPT\u{00b9}",
        "C:\\Synthetic\\trailing.",
        "C:\\Synthetic\\trailing ",
        "C:\\Synthetic\\PROJEC~1",
        "C:\\Synthetic\\bad*name",
        "C:\\Synthetic\\bad?name",
        "C:\\Synthetic\\bad/name",
        "C:\\Synthetic\\bad\u{202e}name",
        "C:\\Synthetic\\bad\u{2028}name",
        "C:\\Synthetic\\%FLPath%",
        "C:\\Synthetic\\.\\nested",
        "C:\\Synthetic\\..\\nested",
        overlong_component.as_str(),
    ] {
        assert!(
            validate_device_local_root_path(path).is_err(),
            "root path must be rejected: {path:?}"
        );
    }
}

#[test]
fn device_local_root_paths_accept_valid_local_drive_spellings() {
    for path in [
        "C:\\",
        "C:\\Synthetic",
        "C:\\Synthetic\\Plugins",
        "C:\\Synthetic\\Plugins\\",
        "c:\\Synthetic\\Plugins",
        "C:\\Synthetic\\100%",
        "C:\\Synthetic\\$Two",
        "C:\\Synthetic\\Plug In",
    ] {
        assert!(
            validate_device_local_root_path(path).is_ok(),
            "root path must remain valid: {path:?}"
        );
    }
}

#[test]
fn relative_artifact_paths_reject_aliases_reserved_and_control_spellings() {
    let overlong_component = format!("sub\\{}", "a".repeat(256));
    for path in [
        "sub\\CON",
        "sub\\nul.txt",
        "COM1",
        "LPT\u{00b9}",
        "trailing.",
        "trailing ",
        "PROJEC~1",
        "bad*name",
        "bad?name",
        "bad\u{202e}name",
        "bad\u{200e}name",
        "bad\u{2028}name",
        "bad\u{0007}",
        "sub\\..\\escape",
        "sub//x",
        "sub/Good.dll",
        "\\rooted",
        "trailing\\",
        overlong_component.as_str(),
    ] {
        assert!(
            validate_relative_path(path).is_err(),
            "relative path must be rejected: {path:?}"
        );
    }
}

#[test]
fn relative_artifact_paths_accept_normal_nested_components() {
    for path in [
        "Good.dll",
        "sub\\Good.dll",
        "Vendor\\My Plug-in.vst3",
        "Vendor\\100%\\Good.dll",
        "Vendor\\$folder\\x.clap",
    ] {
        assert!(
            validate_relative_path(path).is_ok(),
            "relative path must remain valid: {path:?}"
        );
    }
}

#[test]
fn refresh_commit_rejects_reserved_root_alias() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).expect("database opens");
    let root = PluginInventoryRootObservation {
        source_kind: PluginInventoryRootSourceKind::Vst3Standard,
        path: "C:\\Synthetic\\CON".to_owned(),
        directory_identity: Some(PluginInventoryFileIdentity::new(1, 1)),
        status: PluginInventoryRootStatus::Scanned,
    };
    let commit = complete_commit(vec![root], Vec::new());

    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit),
        Err(StorageError::Conflict)
    ));
    assert_eq!(database.plugin_inventory_generation().unwrap(), 0);
}

#[test]
fn refresh_commit_rejects_reserved_artifact_relative_path() {
    let directory = TestDirectory::new();
    let mut database = Database::open(directory.path()).expect("database opens");
    let root = PluginInventoryRootObservation {
        source_kind: PluginInventoryRootSourceKind::Vst3Standard,
        path: "C:\\Synthetic\\VST3".to_owned(),
        directory_identity: Some(PluginInventoryFileIdentity::new(1, 1)),
        status: PluginInventoryRootStatus::Scanned,
    };
    let artifact = PluginInventoryArtifactObservation {
        root_index: 0,
        format: PluginInventoryFormat::Vst2,
        artifact_kind: PluginInventoryArtifactKind::File,
        display_label: "Good".to_owned(),
        relative_path: "sub\\CON".to_owned(),
        file_identity: PluginInventoryFileIdentity::new(1, 2),
        byte_size: 1,
        modified_at_ns: 1,
        verification: PluginInventoryVerification::FilenameOnly,
        metadata_status: PluginInventoryMetadataStatus::NotApplicable,
        classes: Vec::new(),
    };
    let commit = complete_commit(vec![root], vec![artifact]);

    assert!(matches!(
        database.commit_plugin_inventory_refresh(&commit),
        Err(StorageError::Conflict)
    ));
    assert_eq!(database.plugin_inventory_generation().unwrap(), 0);
}

#[test]
fn user_folder_input_guard_allows_short_name_while_stored_root_stays_strict() {
    let short = "C:\\Synthetic\\RUNNER~1\\AppData\\Local\\Temp";
    assert!(validate_user_folder_input_path(short).is_ok());
    assert!(validate_device_local_root_path(short).is_err());
    assert!(validate_user_folder_input_path("\\\\server\\share\\plugins").is_err());
    assert!(validate_user_folder_input_path("\\\\?\\C:\\Synthetic\\Plugins").is_err());
}

#[cfg(windows)]
#[test]
fn user_folder_add_accepts_8_3_short_name_and_stores_canonical_long_path() {
    let directory = TestDirectory::new();
    let long = directory.path().to_path_buf();
    let short = windows_short_path(&long);
    let long_text = long.to_string_lossy().into_owned();
    assert!(
        short != long_text && short.contains('~'),
        "Windows 8.3 short-name alias unavailable for {long_text}; got {short}"
    );

    let mut database = Database::open(directory.path()).expect("database opens");
    let root = database
        .add_plugin_inventory_user_folder(&short)
        .expect("short-name user folder should canonicalize");
    let folders = database
        .plugin_inventory_user_folders()
        .expect("user folders read");
    assert_eq!(folders.len(), 1);
    let stored = folders
        .iter()
        .find(|folder| folder.id() == root.id)
        .expect("added folder is stored");
    let expected = long
        .canonicalize()
        .expect("long temp path canonicalizes")
        .to_string_lossy()
        .into_owned();
    let expected = expected
        .strip_prefix(r"\\?\")
        .unwrap_or(&expected)
        .trim_end_matches('\\');
    assert!(
        stored.path().eq_ignore_ascii_case(expected),
        "stored={} expected={}",
        stored.path(),
        expected
    );
    database
        .remove_plugin_inventory_user_folder(&root.id)
        .expect("added folder removes");
}

#[cfg(windows)]
fn windows_short_path(path: &Path) -> String {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use windows_sys::Win32::Storage::FileSystem::GetShortPathNameW;

    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut buffer = vec![0u16; 32_768];
    let length = unsafe {
        GetShortPathNameW(
            wide.as_ptr(),
            buffer.as_mut_ptr(),
            buffer.len().try_into().expect("buffer length fits u32"),
        )
    };
    assert!(length > 0 && (length as usize) < buffer.len());
    OsString::from_wide(&buffer[..length as usize])
        .to_string_lossy()
        .into_owned()
}

fn complete_commit(
    roots: Vec<PluginInventoryRootObservation>,
    artifacts: Vec<PluginInventoryArtifactObservation>,
) -> PluginInventoryRefreshCommit {
    let roots_seen = roots.len() as u64;
    let roots_scanned = roots
        .iter()
        .filter(|root| root.status == PluginInventoryRootStatus::Scanned)
        .count() as u64;
    PluginInventoryRefreshCommit {
        expected_generation: 0,
        started_at_ms: 10,
        completed_at_ms: 20,
        outcome: PluginInventoryOutcome::Complete,
        reason: None,
        counts: PluginInventoryRefreshCounts {
            roots_seen,
            roots_scanned,
            roots_missing: 0,
            roots_deduplicated: 0,
            visited_entries: 0,
            candidate_artifacts: artifacts.len() as u64,
            declared_classes: 0,
            total_path_utf16: 0,
            elapsed_ms: 10,
        },
        inventory_version: PLUGIN_INVENTORY_VERSION,
        normalization_version: PLUGIN_INVENTORY_NORMALIZATION_VERSION,
        roots,
        artifacts,
    }
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "fruitboard-plugin-inventory-path-validation-{}-{}",
            std::process::id(),
            uuid::Uuid::now_v7()
        ));
        fs::create_dir(&path).expect("test directory should be unique");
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
