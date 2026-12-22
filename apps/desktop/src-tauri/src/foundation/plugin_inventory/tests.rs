use super::*;
use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
use crate::foundation::{CommandRuntime, ErrorCode};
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
            "fruitboard-plugin-inventory-test-{}-{sequence}",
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

fn runtime() -> (CommandRuntime, Arc<RecordingLogSink>) {
    let logs = Arc::new(RecordingLogSink::default());
    let sink: Arc<dyn crate::foundation::LogSink> = logs.clone();
    (
        CommandRuntime::new(
            Arc::new(FakeClock::new(1_000)),
            Arc::new(FakeIdGenerator::new(1)),
            sink,
        ),
        logs,
    )
}

fn assert_error<T>(envelope: CommandEnvelope<T>, expected: ErrorCode) -> String {
    match envelope {
        CommandEnvelope::Error {
            error,
            correlation_id,
            ..
        } => {
            assert_eq!(error.code, expected);
            correlation_id.as_str().to_owned()
        }
        CommandEnvelope::Ok { .. } => panic!("expected error envelope for {expected:?}"),
    }
}

fn assert_logs_are_fixed_only(logs: &RecordingLogSink) {
    for event in logs.events() {
        assert!(
            event.diagnostic.as_ref().is_none_or(|diagnostic| {
                let text = diagnostic.as_str();
                text.starts_with("plugin_inventory_")
                    || text == "request_schema_validation_failed"
                    || text == "storage_failed"
                    || text == "storage_busy"
                    || text == "unexpected_failure"
                    || text == "command_panicked"
            }),
            "unexpected diagnostic text"
        );
    }
}

#[test]
fn strict_request_decoders_reject_paths_registry_values_extensions_and_oversize() {
    let valid = json!({
        "schemaVersion": 1,
        "format": "vst3",
        "presence": "present",
        "pageSize": 100,
        "cursor": "pi1|0|abcdef0123456789|present|vst3|artifact-1"
    });
    assert!(request::decode_get_request(Some(valid.clone())).is_ok());
    for (key, value) in [
        ("path", json!("C:\\Synthetic\\Private\\Plugins")),
        ("registryValue", json!("C:\\Private\\VSTPlugins")),
        ("extension", json!(".vst3")),
        ("format", json!("VST3")),
        ("presence", json!("offline")),
        ("artifactId", json!("..\\Private.vst3")),
        ("cursor", json!("pi1|0|tag|present|vst3|..\\Private.dll")),
        ("pageSize", json!(0)),
        ("pageSize", json!(101)),
        ("schemaVersion", json!(2)),
    ] {
        let mut probe = valid.clone();
        probe[key] = value;
        assert!(
            request::decode_get_request(Some(probe)).is_err(),
            "field {key} must reject"
        );
    }
    assert!(request::decode_get_request(None).is_err());
    assert!(
        request::decode_get_request(Some(json!({
            "schemaVersion": 1,
            "cursor": "x".repeat(300)
        })))
        .is_err()
    );
    assert!(
        request::decode_get_request(Some(json!({
            "schemaVersion": 1,
            "pageSize": 10,
            "padding": "x".repeat(5000)
        })))
        .is_err()
    );
    let class_request = json!({
        "schemaVersion": 1,
        "artifactId": "artifact-1",
        "pageSize": 10,
        "cursor": "pic1|0|abcdef0123456789|vst3:0123456789ABCDEF0123456789ABCDEF"
    });
    assert!(request::decode_get_request(Some(class_request.clone())).is_ok());
    let mut with_filter = class_request;
    with_filter["format"] = json!("vst3");
    assert!(request::decode_get_request(Some(with_filter)).is_err());

    for request in [
        json!({"schemaVersion": 1}),
        json!({"schemaVersion": 1, "path": "C:\\Private\\Plugins"}),
        json!({"schemaVersion": 1, "registryValue": "C:\\Private"}),
        json!({"schemaVersion": 1, "extension": ".vst3"}),
        json!({"schemaVersion": 2}),
    ] {
        let expected = request.get("path").is_some()
            || request.get("registryValue").is_some()
            || request.get("extension").is_some()
            || request["schemaVersion"] == 2;
        assert_eq!(
            request::decode_refresh_request(Some(request.clone())).is_err(),
            expected
        );
        assert_eq!(
            request::decode_clear_request(Some(request.clone())).is_err(),
            expected
        );
        assert_eq!(
            request::decode_add_request(Some(request)).is_err(),
            expected
        );
    }
    assert!(
        request::decode_cancel_request(Some(json!({
            "schemaVersion": 1,
            "requestId": "request-1"
        })))
        .is_ok()
    );
    for (key, value) in [
        ("requestId", json!("request/1")),
        ("requestId", json!("..\\request")),
        ("requestId", json!("x".repeat(200))),
        ("schemaVersion", json!(2)),
    ] {
        let mut probe = json!({"schemaVersion": 1, "requestId": "request-1"});
        probe[key] = value;
        assert!(request::decode_cancel_request(Some(probe)).is_err());
    }
    assert!(
        request::decode_remove_request(Some(json!({
            "schemaVersion": 1,
            "rootId": "root-1"
        })))
        .is_ok()
    );
    for (key, value) in [
        ("rootId", json!("root\\path")),
        ("rootId", json!("C:\\Private\\Folder")),
        ("rootId", json!("x".repeat(200))),
        ("schemaVersion", json!(2)),
    ] {
        let mut probe = json!({"schemaVersion": 1, "rootId": "root-1"});
        probe[key] = value;
        assert!(request::decode_remove_request(Some(probe)).is_err());
    }
}

#[cfg(not(feature = "plugin-inventory"))]
#[test]
fn default_build_returns_fixed_disabled_envelopes_without_storage_or_picker_work() {
    let directory = TestDirectory::new();
    let database = Arc::new(Mutex::new(Database::open(directory.path()).unwrap()));
    let clock: Arc<dyn Clock> = Arc::new(FakeClock::new(5));
    let service = Service::new(database.clone(), clock);
    let (commands, logs) = runtime();

    assert_error(
        handle_get_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1}))),
        ErrorCode::Unavailable,
    );
    assert_error(
        handle_refresh_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1}))),
        ErrorCode::Unavailable,
    );
    assert_error(
        handle_cancel_plugin_inventory_refresh(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "requestId": "request-1"})),
        ),
        ErrorCode::Unavailable,
    );
    assert_error(
        handle_clear_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1}))),
        ErrorCode::Unavailable,
    );
    let picked = directory.path().join("Private Plugins");
    assert_error(
        handle_add_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            Some(picked),
        ),
        ErrorCode::Unavailable,
    );
    assert_error(
        handle_remove_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": "root-1"})),
        ),
        ErrorCode::Unavailable,
    );
    assert!(
        preflight_add_plugin_search_folder(&service, Some(json!({"schemaVersion": 1}))).is_err()
    );

    assert_error(
        handle_get_plugin_inventory(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "path": "C:\\Private\\Plugins"})),
        ),
        ErrorCode::InvalidRequest,
    );
    assert_error(
        handle_add_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "path": "C:\\Private\\Plugins"})),
            Some(directory.path().join("Private Plugins")),
        ),
        ErrorCode::InvalidRequest,
    );

    let database = database.lock().unwrap();
    assert_eq!(database.plugin_inventory_generation().unwrap(), 0);
    assert!(database.list_plugin_inventory_roots().unwrap().is_empty());
    assert!(database.plugin_inventory_user_folders().unwrap().is_empty());
    drop(database);
    assert_logs_are_fixed_only(&logs);
    for event in logs.events() {
        if let Some(diagnostic) = event.diagnostic {
            assert!(!diagnostic.as_str().contains("Private"));
        }
    }
}

#[cfg(feature = "plugin-inventory")]
mod enabled {
    use super::super::host::DiscoverySource;
    use super::*;
    use fruitboard_plugin_inventory::native::{
        EnvironmentError, EnvironmentPort, KnownFolder, KnownFolderError, KnownFolderPort,
        RegistryError, RegistryHive, RegistryPort, RegistryValue, RegistryView,
        discover_with_ports_and_roots,
    };
    use fruitboard_plugin_inventory::{
        CancellationPort, DirectoryEntry, DirectoryHandle, DirectoryOpen, EntryKind, FileIdentity,
        InventoryBudgets, InventoryPort, ModuleInfoLocation, MonotonicClock, NextEntry,
        OpenedDirectory, PortError, RefreshReport, RootPath, RootSpec, SidecarRead,
    };
    use serde_json::Value;
    use std::collections::BTreeMap;
    use std::sync::PoisonError;
    use std::sync::atomic::AtomicUsize;
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    const ROOT_BASE: &str = r"C:\Synthetic\ProgramFilesCommon";
    const VST3_ROOT: &str = r"C:\Synthetic\ProgramFilesCommon\VST3";
    const VALID_MODULEINFO: &str = r#"{
      Name: 'Private Module Name',
      Version: '9.9.9',
      'Factory Info': {
        Vendor: 'Synthetic Vendor',
        URL: 'https://private.invalid/secret',
        'E-Mail': 'private@example.invalid'
      },
      Classes: [
        {
          CID: '{BD58B550F9E5634E9D2EFF39EA0927B1}',
          Category: 'Audio Module Class',
          Name: 'Alpha Class',
          Vendor: 'Synthetic Vendor',
          Version: '1.2.3',
          'Sub Categories': ['Instrument']
        },
        {
          CID: 'A0B1A6F4005D9B47967177E37A671891',
          Category: 'Component Controller Class',
          Name: 'Hidden Controller'
        }
      ],
      Snapshots: [{ Path: 'Contents/Resources/Private.png' }]
    }"#;

    struct Gate {
        entered: mpsc::Sender<()>,
        release: mpsc::Receiver<()>,
    }

    struct FakeDir {
        identity: FileIdentity,
        entries: Vec<DirectoryEntry>,
        children: BTreeMap<String, usize>,
        sidecar: Option<Vec<u8>>,
    }

    struct FakeInventoryPort {
        roots: BTreeMap<String, usize>,
        root_errors: BTreeMap<String, PortError>,
        dirs: BTreeMap<usize, FakeDir>,
        handles: BTreeMap<u64, (usize, usize)>,
        next_handle: u64,
        gate: Option<Gate>,
    }

    impl FakeInventoryPort {
        fn new() -> Self {
            Self {
                roots: BTreeMap::new(),
                root_errors: BTreeMap::new(),
                dirs: BTreeMap::new(),
                handles: BTreeMap::new(),
                next_handle: 1,
                gate: None,
            }
        }

        fn allocate(&mut self, dir_id: usize) -> DirectoryHandle {
            let handle = self.next_handle;
            self.next_handle += 1;
            self.handles.insert(handle, (dir_id, 0));
            DirectoryHandle::new(handle)
        }

        fn add_standard_tree(&mut self) {
            self.roots.insert(VST3_ROOT.to_owned(), 1);
            let mut root = FakeDir {
                identity: FileIdentity::new(987_654_321, 1_234_567_890),
                entries: Vec::new(),
                children: BTreeMap::new(),
                sidecar: None,
            };
            root.entries.push(DirectoryEntry::new(
                "Alpha.vst3",
                EntryKind::Directory,
                FileIdentity::new(987_654_321, 20),
                0,
                10,
            ));
            root.entries.push(DirectoryEntry::new(
                "AlphaCopy.vst3",
                EntryKind::Directory,
                FileIdentity::new(987_654_321, 21),
                0,
                10,
            ));
            root.entries.push(DirectoryEntry::new(
                "Broken.vst3",
                EntryKind::Directory,
                FileIdentity::new(987_654_321, 22),
                0,
                10,
            ));
            root.entries.push(DirectoryEntry::new(
                "Legacy.dll",
                EntryKind::File,
                FileIdentity::new(987_654_321, 30),
                123,
                10,
            ));
            root.entries.push(DirectoryEntry::new(
                "Clap.clap",
                EntryKind::File,
                FileIdentity::new(987_654_321, 31),
                456,
                10,
            ));
            root.children.insert("Alpha.vst3".to_owned(), 2);
            root.children.insert("AlphaCopy.vst3".to_owned(), 3);
            root.children.insert("Broken.vst3".to_owned(), 4);
            self.dirs.insert(1, root);
            for (id, identity, sidecar) in [
                (2, 20, Some(VALID_MODULEINFO.as_bytes().to_vec())),
                (3, 21, Some(VALID_MODULEINFO.as_bytes().to_vec())),
                (4, 22, None),
            ] {
                self.dirs.insert(
                    id,
                    FakeDir {
                        identity: FileIdentity::new(987_654_321, identity),
                        entries: Vec::new(),
                        children: BTreeMap::new(),
                        sidecar,
                    },
                );
            }
        }

        fn add_user_tree(&mut self, path: &str) {
            self.roots.insert(path.to_owned(), 10);
            self.dirs.insert(
                10,
                FakeDir {
                    identity: FileIdentity::new(987_654_321, 50),
                    entries: vec![DirectoryEntry::new(
                        "UserPlugin.clap",
                        EntryKind::File,
                        FileIdentity::new(987_654_321, 51),
                        88,
                        10,
                    )],
                    children: BTreeMap::new(),
                    sidecar: None,
                },
            );
        }
    }

    impl InventoryPort for FakeInventoryPort {
        fn open_root(&mut self, path: &RootPath) -> Result<DirectoryOpen, PortError> {
            if let Some(gate) = self.gate.take() {
                let _ = gate.entered.send(());
                let deadline = Instant::now() + Duration::from_secs(1);
                while gate.release.recv_timeout(Duration::from_millis(5)).is_err()
                    && Instant::now() < deadline
                {}
            }
            let key = path.as_str().to_owned();
            if let Some(error) = self.root_errors.get(&key).copied() {
                return Err(error);
            }
            match self.roots.get(&key).copied() {
                None => Ok(DirectoryOpen::Missing),
                Some(dir_id) => {
                    let identity = self
                        .dirs
                        .get(&dir_id)
                        .ok_or(PortError::Unreadable)?
                        .identity;
                    let handle = self.allocate(dir_id);
                    Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                        handle, identity,
                    )))
                }
            }
        }

        fn next_entry(&mut self, directory: DirectoryHandle) -> Result<NextEntry, PortError> {
            let (dir_id, cursor) = self
                .handles
                .get_mut(&directory.get())
                .map(|entry| {
                    let value = *entry;
                    entry.1 += 1;
                    value
                })
                .ok_or(PortError::Unreadable)?;
            match self
                .dirs
                .get(&dir_id)
                .and_then(|dir| dir.entries.get(cursor))
                .cloned()
            {
                Some(entry) => Ok(NextEntry::Entry(entry)),
                None => Ok(NextEntry::End),
            }
        }

        fn open_child_directory(
            &mut self,
            parent: DirectoryHandle,
            name: &str,
        ) -> Result<DirectoryOpen, PortError> {
            let (parent_id, _) = self
                .handles
                .get(&parent.get())
                .copied()
                .ok_or(PortError::Unreadable)?;
            let Some(child_id) = self
                .dirs
                .get(&parent_id)
                .and_then(|dir| dir.children.get(name))
                .copied()
            else {
                return Ok(DirectoryOpen::Missing);
            };
            let identity = self
                .dirs
                .get(&child_id)
                .ok_or(PortError::Unreadable)?
                .identity;
            let handle = self.allocate(child_id);
            Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                handle, identity,
            )))
        }

        fn close_directory(&mut self, directory: DirectoryHandle) {
            self.handles.remove(&directory.get());
        }

        fn read_sidecar(
            &mut self,
            bundle: DirectoryHandle,
            _location: ModuleInfoLocation,
            _max_bytes: usize,
        ) -> Result<SidecarRead, PortError> {
            let (dir_id, _) = self
                .handles
                .get(&bundle.get())
                .copied()
                .ok_or(PortError::Unreadable)?;
            match self.dirs.get(&dir_id).and_then(|dir| dir.sidecar.as_ref()) {
                Some(bytes) => Ok(SidecarRead::unchanged(
                    bytes.clone(),
                    FileIdentity::new(777_777, 888_888),
                )),
                None => Ok(SidecarRead::Missing),
            }
        }
    }

    #[derive(Default)]
    struct FakeKnownFolders;

    impl KnownFolderPort for FakeKnownFolders {
        fn resolve_folder_path(
            &mut self,
            folder: KnownFolder,
        ) -> Result<Option<String>, KnownFolderError> {
            Ok(if folder == KnownFolder::ProgramFilesCommon {
                Some(ROOT_BASE.to_owned())
            } else {
                None
            })
        }
    }

    #[derive(Default)]
    struct FakeRegistry;

    impl RegistryPort for FakeRegistry {
        fn read_vst2_path(
            &mut self,
            _hive: RegistryHive,
            _view: RegistryView,
        ) -> Result<Option<RegistryValue>, RegistryError> {
            Ok(None)
        }

        fn read_fl_studio_search_paths(
            &mut self,
            _hive: RegistryHive,
            _view: RegistryView,
        ) -> Result<Vec<RegistryValue>, RegistryError> {
            Ok(Vec::new())
        }

        fn read_fl_studio_install_path(
            &mut self,
            _hive: RegistryHive,
            _view: RegistryView,
        ) -> Result<Option<RegistryValue>, RegistryError> {
            Ok(None)
        }
    }

    #[derive(Default)]
    struct FakeEnvironment;

    impl EnvironmentPort for FakeEnvironment {
        fn read_clap_path(&mut self) -> Result<Option<String>, EnvironmentError> {
            Ok(None)
        }

        fn expand_environment(
            &mut self,
            input: &str,
            _max_utf16: usize,
        ) -> Result<String, EnvironmentError> {
            Ok(input.to_owned())
        }
    }

    struct Fixture {
        known: FakeKnownFolders,
        registry: FakeRegistry,
        environment: FakeEnvironment,
        port: FakeInventoryPort,
    }

    struct InjectedSource {
        fixture: Mutex<Fixture>,
        discover_calls: AtomicUsize,
    }

    impl InjectedSource {
        fn new() -> Arc<Self> {
            let mut port = FakeInventoryPort::new();
            port.add_standard_tree();
            Arc::new(Self {
                fixture: Mutex::new(Fixture {
                    known: FakeKnownFolders,
                    registry: FakeRegistry,
                    environment: FakeEnvironment,
                    port,
                }),
                discover_calls: AtomicUsize::new(0),
            })
        }

        fn with_fixture(&self, operation: impl FnOnce(&mut Fixture)) {
            let mut fixture = self.fixture.lock().unwrap_or_else(PoisonError::into_inner);
            operation(&mut fixture);
        }

        fn block_next_refresh(&self) -> (mpsc::Receiver<()>, mpsc::Sender<()>) {
            let (entered_tx, entered_rx) = mpsc::channel();
            let (release_tx, release_rx) = mpsc::channel();
            self.with_fixture(|fixture| {
                fixture.port.gate = Some(Gate {
                    entered: entered_tx,
                    release: release_rx,
                });
            });
            (entered_rx, release_tx)
        }

        fn set_root_error(&self, path: &str, error: PortError) {
            self.with_fixture(|fixture| {
                fixture.port.root_errors.insert(path.to_owned(), error);
            });
        }

        fn clear_root_error(&self, path: &str) {
            self.with_fixture(|fixture| {
                fixture.port.root_errors.remove(path);
            });
        }

        fn remove_legacy_entry(&self) {
            self.with_fixture(|fixture| {
                if let Some(root) = fixture.port.dirs.get_mut(&1) {
                    root.entries.retain(|entry| entry.name != "Legacy.dll");
                }
            });
        }

        fn add_user_root(&self, path: &str) {
            self.with_fixture(|fixture| fixture.port.add_user_tree(path));
        }

        fn set_legacy_byte_size(&self, byte_size: u64) {
            self.with_fixture(|fixture| {
                let root = fixture.port.dirs.get_mut(&1).expect("standard root");
                let entry = root
                    .entries
                    .iter_mut()
                    .find(|entry| entry.name == "Legacy.dll")
                    .expect("legacy artifact");
                entry.byte_size = byte_size;
            });
        }

        fn discover_calls(&self) -> usize {
            self.discover_calls.load(Ordering::SeqCst)
        }
    }

    impl DiscoverySource for InjectedSource {
        fn discover(
            &self,
            user_folders: &[RootSpec],
            cancellation: &dyn CancellationPort,
            clock: &dyn MonotonicClock,
        ) -> RefreshReport {
            self.discover_calls.fetch_add(1, Ordering::SeqCst);
            struct Cancel<'a>(&'a dyn CancellationPort);
            impl CancellationPort for Cancel<'_> {
                fn is_cancelled(&self) -> bool {
                    self.0.is_cancelled()
                }
            }
            struct Clock<'a>(&'a dyn MonotonicClock);
            impl MonotonicClock for Clock<'_> {
                fn now_ms(&self) -> u64 {
                    self.0.now_ms()
                }
            }
            let mut fixture = self.fixture.lock().unwrap_or_else(PoisonError::into_inner);
            let Fixture {
                known,
                registry,
                environment,
                port,
            } = &mut *fixture;
            discover_with_ports_and_roots(
                known,
                registry,
                environment,
                &InventoryBudgets::default(),
                user_folders,
                port,
                &Cancel(cancellation),
                &Clock(clock),
            )
        }
    }

    fn setup() -> (
        TestDirectory,
        Arc<Mutex<Database>>,
        Arc<InjectedSource>,
        Arc<FakeClock>,
        Service,
    ) {
        let directory = TestDirectory::new();
        let database = Arc::new(Mutex::new(Database::open(directory.path()).unwrap()));
        let clock = Arc::new(FakeClock::new(1_000));
        let clock_port: Arc<dyn Clock> = clock.clone();
        let source = InjectedSource::new();
        let service = Service::with_source(database.clone(), clock_port, source.clone());
        (directory, database, source, clock, service)
    }

    fn start_refresh(commands: &CommandRuntime, service: &Service) -> String {
        match handle_refresh_plugin_inventory(commands, service, Some(json!({"schemaVersion": 1})))
        {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.status, "started");
                data.request_id
            }
            other => panic!("unexpected refresh response: {other:?}"),
        }
    }

    #[allow(clippy::result_large_err)]
    fn get_data(
        commands: &CommandRuntime,
        service: &Service,
        request: Value,
    ) -> Result<GetPluginInventoryResponse, CommandEnvelope<GetPluginInventoryResponse>> {
        match handle_get_plugin_inventory(commands, service, Some(request)) {
            CommandEnvelope::Ok { data, .. } => Ok(data),
            other => Err(other),
        }
    }

    fn assert_no_private_keys(value: &Value) {
        match value {
            Value::Object(map) => {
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
                                | "sourcePath"
                                | "selectedPath"
                        ),
                        "private key {key} must not reach a renderer payload"
                    );
                    assert_no_private_keys(child);
                }
            }
            Value::Array(items) => {
                for item in items {
                    assert_no_private_keys(item);
                }
            }
            _ => {}
        }
    }

    fn assert_no_private_values(text: &str, extra: &[&str]) {
        let mut forbidden = vec![
            ROOT_BASE,
            "ProgramFilesCommon",
            "VST3\\",
            "VSTPlugins",
            "Legacy.dll",
            "Clap.clap",
            "Alpha.vst3",
            "UserPlugin.clap",
            "Contents",
            "moduleinfo.json",
            "private.invalid",
            "private@example.invalid",
            "Private.png",
            "987654321",
            "1234567890",
            "777777",
            "888888",
            "RegistryPrivate",
            "CLAP_PATH",
            "plugin search paths",
            "Image-Line",
            "Steinberg",
        ];
        forbidden.extend_from_slice(extra);
        for forbidden in forbidden {
            assert!(
                !text.contains(forbidden),
                "private value {forbidden:?} must not cross the renderer or log boundary"
            );
        }
    }

    fn user_folder_path(directory: &TestDirectory, name: &str) -> PathBuf {
        #[cfg(windows)]
        {
            let path = directory.path().join(name);
            fs::create_dir_all(&path).unwrap();
            path
        }
        #[cfg(not(windows))]
        {
            let _ = directory;
            PathBuf::from(format!("C:\\Synthetic\\{name}"))
        }
    }

    #[test]
    fn enabled_flow_commits_path_free_bounded_pages_and_preserves_privacy() {
        let (_directory, database, source, _clock, service) = setup();
        let (commands, logs) = runtime();

        let initial =
            get_data(&commands, &service, json!({"schemaVersion": 1})).expect("initial read");
        assert_eq!(initial.generation, 0);
        assert!(initial.active_refresh.is_none());
        assert!(initial.latest_refresh.is_none());
        assert_eq!(
            initial.source_kinds,
            vec![
                "vst3-standard",
                "vst2-standard",
                "vst2-registry",
                "clap-standard",
                "clap-path-env",
                "fl-studio-registry",
                "user-folder",
            ]
        );
        assert!(initial.roots.is_empty());
        assert!(initial.artifacts.unwrap().items.is_empty());
        assert!(initial.classes.is_none());
        assert_eq!(
            source.discover_calls(),
            0,
            "opening/reading inventory must never start discovery"
        );

        let _request_id = start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        assert_eq!(source.discover_calls(), 1);

        let data = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .expect("inventory read");
        let latest = data.latest_refresh.as_ref().expect("latest refresh");
        assert_eq!(
            latest.outcome,
            fruitboard_storage::PluginInventoryOutcome::Complete
        );
        assert!(latest.reason_code.is_none());
        assert_eq!(latest.counts.candidate_artifacts, 5);
        assert_eq!(latest.counts.declared_classes, 2);
        assert_eq!(data.generation, 1);
        assert_eq!(data.roots.len(), 2);
        let page = data.artifacts.as_ref().expect("artifact page");
        assert_eq!(page.items.len(), 5);
        assert!(!page.has_more);
        assert!(page.next_cursor.is_none());
        let alpha = page
            .items
            .iter()
            .find(|item| item.display_label == "Alpha")
            .unwrap();
        assert_eq!(
            alpha.format,
            fruitboard_storage::PluginInventoryFormat::Vst3
        );
        assert_eq!(alpha.vendor.as_deref(), Some("Synthetic Vendor"));
        assert_eq!(alpha.version.as_deref(), Some("1.2.3"));
        assert_eq!(
            alpha.kind,
            fruitboard_storage::PluginInventoryKind::Instrument
        );
        assert_eq!(
            alpha.verification,
            fruitboard_storage::PluginInventoryVerification::MetadataBacked
        );
        assert_eq!(
            alpha.metadata_status,
            fruitboard_storage::PluginInventoryMetadataStatus::Valid
        );
        assert!(alpha.shared_vst3_class);
        let alpha_copy = page
            .items
            .iter()
            .find(|item| item.display_label == "AlphaCopy")
            .unwrap();
        assert!(alpha_copy.shared_vst3_class);
        let broken = page
            .items
            .iter()
            .find(|item| item.display_label == "Broken")
            .unwrap();
        assert_eq!(
            broken.verification,
            fruitboard_storage::PluginInventoryVerification::FilenameOnly
        );
        assert_eq!(
            broken.metadata_status,
            fruitboard_storage::PluginInventoryMetadataStatus::Absent
        );
        assert!(!broken.shared_vst3_class);
        let legacy = page
            .items
            .iter()
            .find(|item| item.display_label == "Legacy")
            .unwrap();
        assert_eq!(
            legacy.format,
            fruitboard_storage::PluginInventoryFormat::Vst2
        );
        assert_eq!(
            legacy.verification,
            fruitboard_storage::PluginInventoryVerification::FilenameOnly
        );
        assert_eq!(
            legacy.metadata_status,
            fruitboard_storage::PluginInventoryMetadataStatus::NotApplicable
        );
        let clap = page
            .items
            .iter()
            .find(|item| item.display_label == "Clap")
            .unwrap();
        assert_eq!(clap.format, fruitboard_storage::PluginInventoryFormat::Clap);
        for item in &page.items {
            assert!(request::valid_opaque_id(&item.id));
            assert!(
                item.display_label.len() <= fruitboard_storage::MAX_PLUGIN_INVENTORY_DISPLAY_BYTES
            );
            assert!(
                item.display_label.encode_utf16().count()
                    <= fruitboard_storage::MAX_PLUGIN_INVENTORY_DISPLAY_UTF16
            );
        }
        let value = serde_json::to_value(&data).unwrap();
        assert_no_private_keys(&value);
        let text = value.to_string();
        assert_no_private_values(&text, &[]);
        assert!(text.len() <= 1024 * 1024);
        assert_logs_are_fixed_only(&logs);
        let log_text = format!("{:?}", logs.events());
        assert_no_private_values(
            &log_text,
            &[
                "Alpha",
                "Alpha Class",
                "AlphaCopy",
                "Broken",
                "Legacy",
                "Clap",
                "Synthetic Vendor",
                "Private Module Name",
            ],
        );
        for event in logs.events() {
            if let Some(diagnostic) = event.diagnostic {
                assert!(!diagnostic.as_str().contains("Alpha"));
                assert!(!diagnostic.as_str().contains("Synthetic"));
            }
        }

        let classes = get_data(
            &commands,
            &service,
            json!({
                "schemaVersion": 1,
                "artifactId": alpha.id,
                "pageSize": 10
            }),
        )
        .expect("class page");
        let class_page = classes.classes.as_ref().expect("class page");
        assert_eq!(class_page.items.len(), 1);
        let class = &class_page.items[0];
        assert_eq!(class.display_name.as_deref(), Some("Alpha Class"));
        assert_eq!(class.vendor.as_deref(), Some("Synthetic Vendor"));
        assert_eq!(class.version.as_deref(), Some("1.2.3"));
        assert_eq!(class.category, "Audio Module Class");
        assert_eq!(class.sub_categories, vec!["Instrument"]);
        assert_eq!(
            class.kind,
            fruitboard_storage::PluginInventoryKind::Instrument
        );
        assert!(class.shared_vst3_class);
        assert!(classes.artifacts.is_none());
        let class_value = serde_json::to_value(&classes).unwrap();
        assert_no_private_keys(&class_value);
        let class_text = class_value.to_string();
        assert_no_private_values(&class_text, &["BD58B550F9E5634E9D2EFF39EA0927B1"]);

        let filtered = get_data(
            &commands,
            &service,
            json!({
                "schemaVersion": 1,
                "format": "vst2",
                "presence": "present",
                "pageSize": 100
            }),
        )
        .expect("filtered page");
        let filtered_items = &filtered.artifacts.as_ref().unwrap().items;
        assert_eq!(filtered_items.len(), 1);
        assert_eq!(filtered_items[0].display_label, "Legacy");
        let missing = get_data(
            &commands,
            &service,
            json!({
                "schemaVersion": 1,
                "presence": "missing",
                "pageSize": 100
            }),
        )
        .expect("missing page");
        assert!(missing.artifacts.as_ref().unwrap().items.is_empty());

        let first_page = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 1}),
        )
        .expect("first page");
        let first_page = first_page.artifacts.unwrap();
        assert_eq!(first_page.items.len(), 1);
        assert!(first_page.has_more);
        let cursor = first_page.next_cursor.clone().unwrap();
        let mut labels = std::collections::BTreeSet::new();
        for item in &first_page.items {
            labels.insert(item.display_label.clone());
        }
        let mut next_cursor = Some(cursor.clone());
        while let Some(cursor) = next_cursor.take() {
            let page = get_data(
                &commands,
                &service,
                json!({"schemaVersion": 1, "pageSize": 1, "cursor": cursor}),
            )
            .expect("continuation page");
            let page = page.artifacts.unwrap();
            for item in &page.items {
                labels.insert(item.display_label.clone());
            }
            next_cursor = page.next_cursor;
        }
        assert_eq!(labels.len(), 5);

        let bad_cursor = handle_get_plugin_inventory(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "cursor": "pi1|0|abcdef0123456789|present|vst3|artifact-1"
            })),
        );
        assert_error(bad_cursor, ErrorCode::InvalidCursor);

        let sync_projection = database
            .lock()
            .unwrap()
            .list_export_association_decision_projection()
            .unwrap();
        let sync_text = serde_json::to_string(&sync_projection).unwrap();
        assert!(!sync_text.contains("Alpha"));
        assert!(!sync_text.contains("Synthetic"));

        // A complete refresh advances the generation and expires the old cursor.
        let old_cursor = cursor;
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let stale = handle_get_plugin_inventory(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "cursor": old_cursor})),
        );
        assert_error(stale, ErrorCode::StaleCursor);
        assert_logs_are_fixed_only(&logs);
    }

    #[test]
    fn non_authoritative_outcomes_preserve_inventory_and_complete_marks_missing() {
        let (_directory, _database, source, clock, service) = setup();
        let (commands, _logs) = runtime();
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let initial = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        assert_eq!(initial.artifacts.as_ref().unwrap().items.len(), 5);
        assert!(
            initial
                .artifacts
                .as_ref()
                .unwrap()
                .items
                .iter()
                .all(|item| item.presence == fruitboard_storage::PluginInventoryPresence::Present)
        );

        source.set_root_error(VST3_ROOT, PortError::AccessDenied);
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let denied = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        let latest = denied.latest_refresh.as_ref().unwrap();
        assert_eq!(
            latest.outcome,
            fruitboard_storage::PluginInventoryOutcome::Partial
        );
        assert_eq!(
            latest.reason_code,
            Some(fruitboard_storage::PluginInventoryReasonCode::AccessDenied)
        );
        assert_eq!(denied.artifacts.as_ref().unwrap().items.len(), 5);
        assert!(
            denied
                .artifacts
                .as_ref()
                .unwrap()
                .items
                .iter()
                .all(|item| item.presence == fruitboard_storage::PluginInventoryPresence::Present)
        );
        let denied_text = serde_json::to_value(&denied).unwrap().to_string();
        assert_no_private_values(&denied_text, &[]);

        // A complete present-root scan may mark an absent artifact missing.
        source.clear_root_error(VST3_ROOT);
        source.remove_legacy_entry();
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let complete = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        assert_eq!(
            complete.latest_refresh.as_ref().unwrap().outcome,
            fruitboard_storage::PluginInventoryOutcome::Complete
        );
        let complete_items = &complete.artifacts.as_ref().unwrap().items;
        assert_eq!(complete_items.len(), 5);
        let legacy = complete_items
            .iter()
            .find(|item| item.display_label == "Legacy")
            .unwrap();
        assert_eq!(
            legacy.presence,
            fruitboard_storage::PluginInventoryPresence::Missing
        );
        assert!(
            complete_items
                .iter()
                .filter(|item| item.display_label != "Legacy")
                .all(|item| item.presence == fruitboard_storage::PluginInventoryPresence::Present)
        );

        // A later non-authoritative outcome keeps the committed presence intact.
        source.set_root_error(VST3_ROOT, PortError::AccessDenied);
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let preserved = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "presence": "missing", "pageSize": 100}),
        )
        .unwrap();
        let missing = &preserved.artifacts.as_ref().unwrap().items;
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0].display_label, "Legacy");

        // The 60-second cooperative deadline keeps previous inventory too.
        source.clear_root_error(VST3_ROOT);
        let (entered, release) = source.block_next_refresh();
        start_refresh(&commands, &service);
        entered
            .recv_timeout(Duration::from_secs(2))
            .expect("worker should enter discovery");
        clock.set(1_000 + 60_000);
        release.send(()).unwrap();
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let limited = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        let latest = limited.latest_refresh.as_ref().unwrap();
        assert_eq!(
            latest.outcome,
            fruitboard_storage::PluginInventoryOutcome::Limited
        );
        assert_eq!(
            latest.reason_code,
            Some(fruitboard_storage::PluginInventoryReasonCode::TimeLimit)
        );
        let limited_items = &limited.artifacts.as_ref().unwrap().items;
        assert_eq!(limited_items.len(), 5);
        assert_eq!(
            limited_items
                .iter()
                .find(|item| item.display_label == "Legacy")
                .unwrap()
                .presence,
            fruitboard_storage::PluginInventoryPresence::Missing
        );
    }

    #[test]
    fn busy_cancel_clear_and_late_reply_fencing_stay_bounded() {
        let (_directory, _database, source, _clock, service) = setup();
        let (commands, _logs) = runtime();
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let cursor_page = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 1}),
        )
        .unwrap();
        let old_cursor = cursor_page.artifacts.unwrap().next_cursor.unwrap();

        let (entered, release) = source.block_next_refresh();
        let request_id = start_refresh(&commands, &service);
        entered
            .recv_timeout(Duration::from_secs(2))
            .expect("worker should enter discovery");
        let busy =
            handle_refresh_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1})));
        assert_error(busy, ErrorCode::Unavailable);
        let unknown = handle_cancel_plugin_inventory_refresh(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "requestId": "different-request"})),
        );
        assert_error(unknown, ErrorCode::NotFound);
        let cancelled = handle_cancel_plugin_inventory_refresh(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "requestId": request_id})),
        );
        match cancelled {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.status, "cancelling");
                assert_eq!(data.request_id, request_id);
            }
            other => panic!("unexpected cancel response: {other:?}"),
        }
        release.send(()).unwrap();
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let after_cancel = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        let latest = after_cancel.latest_refresh.as_ref().unwrap();
        assert_eq!(
            latest.outcome,
            fruitboard_storage::PluginInventoryOutcome::Cancelled
        );
        assert_eq!(
            latest.reason_code,
            Some(fruitboard_storage::PluginInventoryReasonCode::Cancelled)
        );
        assert_eq!(after_cancel.artifacts.as_ref().unwrap().items.len(), 5);

        // Clear while a refresh is blocked advances the generation; the late
        // worker result is discarded and cannot repopulate the cleared state.
        let (entered, release) = source.block_next_refresh();
        let _late_request_id = start_refresh(&commands, &service);
        entered
            .recv_timeout(Duration::from_secs(2))
            .expect("worker should enter discovery");
        let cleared =
            handle_clear_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1})));
        let cleared_generation = match cleared {
            CommandEnvelope::Ok { data, .. } => {
                assert!(data.cleared);
                data.generation
            }
            other => panic!("unexpected clear response: {other:?}"),
        };
        release.send(()).unwrap();
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let after_clear = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        assert_eq!(after_clear.generation, cleared_generation);
        assert!(after_clear.latest_refresh.is_none());
        assert!(after_clear.roots.is_empty());
        assert!(after_clear.artifacts.as_ref().unwrap().items.is_empty());
        let stale = handle_get_plugin_inventory(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "cursor": old_cursor})),
        );
        assert_error(stale, ErrorCode::StaleCursor);
    }

    #[test]
    fn folder_add_and_remove_stay_opaque_and_canonicalized() {
        let (directory, database, source, _clock, service) = setup();
        let (commands, logs) = runtime();
        let cancelled = handle_add_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            None,
        );
        match cancelled {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.status, "cancelled");
                assert!(data.root.is_none());
            }
            other => panic!("unexpected cancelled picker response: {other:?}"),
        }
        assert_eq!(
            database
                .lock()
                .unwrap()
                .plugin_inventory_generation()
                .unwrap(),
            0
        );

        let selected = user_folder_path(&directory, "UserPlugins");
        let added = handle_add_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            Some(selected.clone()),
        );
        let root = match added {
            CommandEnvelope::Ok { data, .. } => {
                assert_eq!(data.status, "added");
                data.root.expect("added root summary")
            }
            other => panic!("unexpected add response: {other:?}"),
        };
        assert_eq!(
            root.source_kind,
            fruitboard_storage::PluginInventoryRootSourceKind::UserFolder
        );
        assert_eq!(root.display_label, "UserPlugins");
        assert!(root.active);
        let added_value = serde_json::to_value(&root).unwrap();
        assert_no_private_keys(&added_value);
        let added_text = added_value.to_string();
        assert_no_private_values(&added_text, &[]);
        assert!(!added_text.contains(selected.to_string_lossy().as_ref()));

        let stored_path = {
            let database = database.lock().unwrap();
            let folders = database.plugin_inventory_user_folders().unwrap();
            assert_eq!(folders.len(), 1);
            folders[0].path().to_owned()
        };
        source.add_user_root(&stored_path);
        let duplicate = handle_add_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1})),
            Some(selected.clone()),
        );
        assert_error(duplicate, ErrorCode::Conflict);

        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let data = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        let page = data.artifacts.as_ref().unwrap();
        assert_eq!(page.items.len(), 6);
        assert!(
            page.items
                .iter()
                .any(|item| item.display_label == "UserPlugin")
        );
        let text = serde_json::to_value(&data).unwrap().to_string();
        assert_no_private_values(&text, &[]);
        let user_root = data
            .roots
            .iter()
            .find(|candidate| {
                candidate.source_kind
                    == fruitboard_storage::PluginInventoryRootSourceKind::UserFolder
            })
            .unwrap();
        assert_eq!(user_root.id, root.id);

        let removed = handle_remove_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
        );
        match removed {
            CommandEnvelope::Ok { data, .. } => {
                assert!(data.removed);
                assert_eq!(data.root_id, root.id);
            }
            other => panic!("unexpected remove response: {other:?}"),
        }
        let after_remove = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        assert_eq!(after_remove.artifacts.as_ref().unwrap().items.len(), 5);
        assert!(
            !after_remove
                .artifacts
                .as_ref()
                .unwrap()
                .items
                .iter()
                .any(|item| item.display_label == "UserPlugin")
        );
        assert!(
            !after_remove
                .roots
                .iter()
                .any(|candidate| candidate.id == root.id)
        );
        let unknown = handle_remove_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": root.id})),
        );
        assert_error(unknown, ErrorCode::NotFound);
        #[cfg(windows)]
        assert!(selected.exists(), "removing a folder must not touch files");
        assert_logs_are_fixed_only(&logs);
        let log_text = format!("{:?}", logs.events());
        assert!(!log_text.contains("UserPlugins"));
        assert!(!log_text.contains("Synthetic"));
    }

    #[test]
    fn failure_envelopes_and_logs_never_echo_private_inputs_or_metadata() {
        let (_directory, _database, _source, _clock, service) = setup();
        let (commands, logs) = runtime();
        let private_values = [
            "Private Module Name",
            "Alpha",
            "Alpha Class",
            "Synthetic Vendor",
            "C:\\Synthetic\\Private\\Alpha.vst3",
            "C:\\Private\\VSTPlugins",
            "987654321",
            "Hidden Controller",
            "moduleinfo.json",
        ];
        let rejected = handle_get_plugin_inventory(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "path": "C:\\Synthetic\\Private\\Alpha.vst3",
                "registryValue": "C:\\Private\\VSTPlugins",
                "pluginName": "Private Module Name",
                "displayLabel": "Alpha",
                "vendor": "Synthetic Vendor",
                "fileIdentity": "987654321",
                "rawMetadata": "moduleinfo.json",
                "format": "vst3",
                "presence": "present"
            })),
        );
        match rejected {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::InvalidRequest);
                let serialized = serde_json::to_string(&error).unwrap();
                for private in private_values {
                    assert!(!serialized.contains(private));
                }
            }
            other => panic!("expected invalid request error: {other:?}"),
        }
        let bad_cancel = handle_cancel_plugin_inventory_refresh(
            &commands,
            &service,
            Some(json!({
                "schemaVersion": 1,
                "requestId": "C:\\Synthetic\\Private\\Alpha.vst3"
            })),
        );
        assert_error(bad_cancel, ErrorCode::InvalidRequest);
        let missing = handle_remove_plugin_search_folder(
            &commands,
            &service,
            Some(json!({"schemaVersion": 1, "rootId": "unknown-root"})),
        );
        match missing {
            CommandEnvelope::Error { error, .. } => {
                assert_eq!(error.code, ErrorCode::NotFound);
                let serialized = serde_json::to_string(&error).unwrap();
                assert!(!serialized.contains("unknown-root"));
                for private in private_values {
                    assert!(!serialized.contains(private));
                }
            }
            other => panic!("expected not found error: {other:?}"),
        }
        assert_logs_are_fixed_only(&logs);
        let log_text = format!("{:?}", logs.events());
        for private in private_values {
            assert!(
                !log_text.contains(private),
                "failure log leaked private value {private:?}"
            );
        }
        assert!(!log_text.contains("unknown-root"));
    }

    #[test]
    fn projection_rejects_malformed_active_refresh_state() {
        use super::projection::{ActiveRefreshResponse, project_get_response};
        let valid = ActiveRefreshResponse {
            request_id: "request-1".to_owned(),
            generation: 0,
            started_at_ms: 1_000,
            cancellation_requested: false,
        };
        let page = fruitboard_storage::PluginInventoryPage {
            items: Vec::new(),
            next_cursor: None,
            has_more: false,
        };
        let project = |active: Option<ActiveRefreshResponse>| {
            project_get_response(0, active, None, Vec::new(), Some(page.clone()), None)
        };
        assert!(project(Some(valid.clone())).is_ok());
        for active in [
            ActiveRefreshResponse {
                request_id: "C:\\Synthetic\\Private\\Plugins".to_owned(),
                ..valid.clone()
            },
            ActiveRefreshResponse {
                request_id: String::new(),
                ..valid.clone()
            },
            ActiveRefreshResponse {
                request_id: "x".repeat(200),
                ..valid.clone()
            },
            ActiveRefreshResponse {
                generation: -1,
                ..valid.clone()
            },
            ActiveRefreshResponse {
                started_at_ms: -1,
                ..valid.clone()
            },
        ] {
            assert!(
                project(Some(active)).is_err(),
                "malformed active refresh state must fail closed"
            );
        }
    }

    #[test]
    fn rejected_commit_records_failed_outcome_instead_of_silent_loss() {
        let (_directory, _database, source, _clock, service) = setup();
        let (commands, logs) = runtime();
        source.set_legacy_byte_size(u64::MAX);
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let data = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .expect("inventory read");
        let latest = data
            .latest_refresh
            .as_ref()
            .expect("rejected commit must leave a failed refresh outcome");
        assert_eq!(
            latest.outcome,
            fruitboard_storage::PluginInventoryOutcome::Failed
        );
        assert_eq!(
            latest.reason_code,
            Some(fruitboard_storage::PluginInventoryReasonCode::Unreadable)
        );
        assert_eq!(data.generation, 0);
        assert!(data.roots.is_empty());
        assert!(data.artifacts.as_ref().unwrap().items.is_empty());
        let text = serde_json::to_value(&data).unwrap().to_string();
        assert_no_private_values(&text, &[]);
        assert_logs_are_fixed_only(&logs);
    }

    #[test]
    fn shutdown_cancels_the_active_worker_without_commit_or_deadlock() {
        let (_directory, _database, source, _clock, service) = setup();
        let (commands, _logs) = runtime();
        start_refresh(&commands, &service);
        assert!(service.wait_for_idle(Duration::from_secs(5)));
        let before = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        let latest_before = before.latest_refresh.clone().unwrap();

        let (entered, _release) = source.block_next_refresh();
        let _request_id = start_refresh(&commands, &service);
        entered
            .recv_timeout(Duration::from_secs(2))
            .expect("worker should enter discovery");
        service.shutdown();
        let after = get_data(
            &commands,
            &service,
            json!({"schemaVersion": 1, "pageSize": 100}),
        )
        .unwrap();
        assert_eq!(after.latest_refresh, Some(latest_before));
        assert_eq!(after.artifacts.unwrap().items.len(), 5);
        assert!(after.active_refresh.is_none());
        let rejected =
            handle_refresh_plugin_inventory(&commands, &service, Some(json!({"schemaVersion": 1})));
        assert_error(rejected, ErrorCode::Internal);
    }
}
