//! Feature-gated integration tests for the hidden scan console. They drive
//! the real command handlers and the real host over a tempdir database with a
//! scripted fake filesystem port and an injected fake clock — no wall-clock
//! sleeps anywhere. The worker loop is split into `claim_due`/`execute_pending`
//! so tests can interleave commands while a job is durably `running`.

use super::*;
use crate::foundation::scan_console_host::ScanConsoleHost;
use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
use fruitboard_filesystem_enumeration::{
    DirectoryCaseSensitivity, DirectoryCursor, DirectoryEntry, EntryKind, FileMetadata,
    FilesystemQualification, IdentityQualification, OpenedDirectory, PortError, QualifiedIdentity,
    RootMetadata,
};
use fruitboard_scan_execution::{ScanClock, ScanWorker, WorkerConfig};
use serde_json::json;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc as StdArc, mpsc};
use std::time::Duration;

const VOLUME_SERIAL: u64 = 7;
const ROOT_FILE_ID: u128 = 999;
const DEFAULT_MTIME_NS: i128 = 1_700_000_000_000_000_000;
const T0_MS: i64 = 1_700_000_000_000;

#[derive(Clone, Default)]
struct FakeScanClock(Arc<AtomicI64>);

impl FakeScanClock {
    fn new() -> Self {
        Self(Arc::new(AtomicI64::new(T0_MS)))
    }

    fn advance(&self, ms: i64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }
}

impl ScanClock for FakeScanClock {
    fn now_ms(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Clone)]
struct Entry {
    name: String,
    kind: EntryKind,
    size: u64,
    mtime: i128,
    identity: Option<u128>,
    children: Vec<Entry>,
}

impl Entry {
    fn metadata(&self) -> FileMetadata {
        FileMetadata {
            kind: self.kind,
            byte_size: self.size,
            modified_unix_ns: self.mtime,
            identity: self.identity.map(|file_id| QualifiedIdentity {
                volume_serial: VOLUME_SERIAL,
                file_id,
                qualification: IdentityQualification::LocalNtfs,
            }),
            reparse_point: false,
            recall_or_offline: false,
            hardlink_count: None,
        }
    }
}

fn file_entry(name: &str, file_id: u128) -> Entry {
    Entry {
        name: name.to_owned(),
        kind: EntryKind::File,
        size: 1_024,
        mtime: DEFAULT_MTIME_NS,
        identity: Some(file_id),
        children: Vec::new(),
    }
}

fn dir_entry(name: &str, file_id: u128, children: Vec<Entry>) -> Entry {
    Entry {
        name: name.to_owned(),
        kind: EntryKind::Directory,
        size: 0,
        mtime: DEFAULT_MTIME_NS,
        identity: Some(file_id),
        children,
    }
}

fn tree(children: Vec<Entry>) -> Entry {
    Entry {
        name: String::new(),
        kind: EntryKind::Directory,
        size: 0,
        mtime: DEFAULT_MTIME_NS,
        identity: Some(ROOT_FILE_ID),
        children,
    }
}

/// Deterministic `FilesystemPort` over the scripted tree. `offline` scripts a
/// lost/unknown root (PortError::NotFound), which the worker resolves as a
/// failed run with a persisted retry chain.
struct FakePort {
    root: Entry,
    offline: bool,
}

impl FakePort {
    fn new(root: Entry) -> Self {
        Self {
            root,
            offline: false,
        }
    }

    fn offline(root: Entry) -> Self {
        Self {
            root,
            offline: true,
        }
    }
}

impl fruitboard_filesystem_enumeration::FilesystemPort for FakePort {
    fn inspect_root(&mut self, _root: &std::path::Path) -> Result<RootMetadata, PortError> {
        if self.offline {
            return Err(PortError::NotFound);
        }
        Ok(RootMetadata {
            metadata: self.root.metadata(),
            qualification: FilesystemQualification::LocalNtfs,
        })
    }

    fn open_root(&mut self, _root: &std::path::Path) -> Result<OpenedDirectory, PortError> {
        if self.offline {
            return Err(PortError::NotFound);
        }
        Ok(OpenedDirectory {
            metadata: self.root.metadata(),
            case_sensitivity: DirectoryCaseSensitivity::Insensitive,
            cursor: Box::new(FakeCursor {
                directory: self.root.clone(),
                prefix: String::new(),
                index: 0,
            }),
        })
    }
}

struct FakeCursor {
    directory: Entry,
    prefix: String,
    index: usize,
}

impl FakeCursor {
    fn display(&self, name: &str) -> String {
        if self.prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{}\\{}", self.prefix, name)
        }
    }
}

impl DirectoryCursor for FakeCursor {
    fn next_entry(&mut self) -> Result<Option<DirectoryEntry>, PortError> {
        Ok(self.directory.children.get(self.index).map(|child| {
            self.index += 1;
            DirectoryEntry::new(child.name.clone())
        }))
    }

    fn read_metadata(&mut self, entry: &DirectoryEntry) -> Result<FileMetadata, PortError> {
        let name = entry.name.to_string_lossy().into_owned();
        let child = self
            .directory
            .children
            .iter()
            .find(|child| child.name == name)
            .expect("scripted child exists");
        Ok(child.metadata())
    }

    fn open_directory(&mut self, entry: &DirectoryEntry) -> Result<OpenedDirectory, PortError> {
        let name = entry.name.to_string_lossy().into_owned();
        let child = self
            .directory
            .children
            .iter()
            .find(|child| child.name == name)
            .expect("scripted child exists");
        Ok(OpenedDirectory {
            metadata: child.metadata(),
            case_sensitivity: DirectoryCaseSensitivity::Insensitive,
            cursor: Box::new(FakeCursor {
                directory: child.clone(),
                prefix: self.display(&name),
                index: 0,
            }),
        })
    }
}

#[derive(Default)]
struct RecordingEventSink(Mutex<Vec<ScanStatusChangedEvent>>);

impl RecordingEventSink {
    fn events(&self) -> Vec<ScanStatusChangedEvent> {
        self.0.lock().unwrap().clone()
    }
}

impl ScanEventSink for RecordingEventSink {
    fn emit(&self, event: &ScanStatusChangedEvent) {
        self.0.lock().unwrap().push(event.clone());
    }
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(label: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let sequence = NEXT.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!(
            "fruitboard-scan-console-{label}-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("test app-data directory should be created");
        Self(path)
    }

    fn path(&self) -> &PathBuf {
        &self.0
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn test_runtime() -> (CommandRuntime, Arc<RecordingLogSink>) {
    let logs = Arc::new(RecordingLogSink::default());
    let log_sink: Arc<dyn crate::foundation::LogSink> = logs.clone();
    (
        CommandRuntime::new(
            Arc::new(FakeClock::new(1_234)),
            Arc::new(FakeIdGenerator::new(1)),
            log_sink,
        ),
        logs,
    )
}

struct Harness {
    #[allow(dead_code)] // keeps the tempdir alive for the whole test
    directory: TestDirectory,
    database: Arc<Mutex<Database>>,
    service: ScanConsoleService,
    clock: FakeScanClock,
    sink: Arc<RecordingEventSink>,
    root_id: String,
}

impl Harness {
    fn new(label: &str) -> Self {
        Self::with_config(label, WorkerConfig::default())
    }

    fn with_config(label: &str, worker_config: WorkerConfig) -> Self {
        let directory = TestDirectory::new(label);
        let clock = FakeScanClock::new();
        let mut database = Database::open(directory.path()).expect("open durable database");
        let root = database
            .add_scan_root("Synthetic", r"C:\synthetic-root")
            .expect("add synthetic root");
        let worker = ScanWorker::new(worker_config).expect("worker configuration");
        let session_id = worker
            .start_session(&mut database, &clock)
            .expect("start session")
            .id;
        let sink = Arc::new(RecordingEventSink::default());
        let host = Arc::new(ScanConsoleHost::new(
            worker,
            session_id,
            Arc::new(clock.clone()),
            sink.clone(),
            Arc::new(RecordingLogSink::default()),
        ));
        let mut service = ScanConsoleService::new_enabled(
            Arc::new(Mutex::new(database)),
            Arc::new(RecordingLogSink::default()),
        );
        service.clock = Arc::new(clock.clone());
        *service.host.lock().unwrap() = Some(host);
        Self {
            directory,
            database: service.database.clone(),
            service,
            clock,
            sink,
            root_id: root.id,
        }
    }

    fn add_root(&self, display_name: &str, path: &str) -> String {
        self.database
            .lock()
            .unwrap()
            .add_scan_root(display_name, path)
            .expect("add root")
            .id
    }

    fn set_root_enabled(&self, root_id: &str, enabled: bool) {
        self.database
            .lock()
            .unwrap()
            .set_scan_root_enabled(root_id, enabled)
            .expect("set enabled");
    }

    fn host(&self) -> Arc<ScanConsoleHost> {
        self.service
            .host
            .lock()
            .unwrap()
            .clone()
            .expect("host installed")
    }

    fn claim_due(&self) -> bool {
        self.host().claim_due(&self.database)
    }

    fn execute_pending(&self, tree: Entry) {
        let mut port = FakePort::new(tree);
        self.host().execute_pending(&self.database, &mut port);
    }

    fn tick(&self, tree: Entry) {
        self.tick_port(FakePort::new(tree));
    }

    fn tick_port(&self, mut port: FakePort) {
        self.host().tick(&self.database, &mut port);
    }

    /// Simulate a process restart: begin a fresh session over the same
    /// database and install a fresh host (the old host is abandoned exactly
    /// like a crashed process abandons its worker).
    fn restart(&mut self) {
        let mut database = self.database.lock().unwrap();
        let worker = ScanWorker::new(WorkerConfig::default()).expect("worker configuration");
        let session_id = worker
            .start_session(&mut database, &self.clock)
            .expect("restart session")
            .id;
        drop(database);
        let host = Arc::new(ScanConsoleHost::new(
            worker,
            session_id,
            Arc::new(self.clock.clone()),
            self.sink.clone(),
            self.service.logs.clone(),
        ));
        *self.service.host.lock().unwrap() = Some(host);
    }
}

fn scan_now_request(root_id: &str) -> Option<Value> {
    Some(json!({ "schemaVersion": 1, "rootId": root_id }))
}

fn cancel_request(job_id: &str) -> Option<Value> {
    Some(json!({ "schemaVersion": 1, "jobId": job_id }))
}

fn retry_request(job_id: &str) -> Option<Value> {
    Some(json!({ "schemaVersion": 1, "jobId": job_id }))
}

fn statuses_request() -> Option<Value> {
    Some(json!({ "schemaVersion": 1 }))
}

fn page_request(
    root_id: &str,
    limit: u64,
    cursor: Option<&str>,
    snapshot_id: Option<&str>,
) -> Option<Value> {
    Some(json!({
        "schemaVersion": 1,
        "rootId": root_id,
        "limit": limit,
        "cursor": cursor,
        "snapshotId": snapshot_id,
    }))
}

fn ok_data<T: Serialize>(envelope: crate::foundation::CommandEnvelope<T>) -> serde_json::Value {
    let value = serde_json::to_value(envelope).expect("envelope serializes");
    assert_eq!(value["status"], "ok", "{value}");
    value["data"].clone()
}

fn error_code<T: Serialize>(envelope: crate::foundation::CommandEnvelope<T>) -> String {
    let value = serde_json::to_value(envelope).expect("envelope serializes");
    assert_eq!(value["status"], "error", "{value}");
    value["error"]["code"]
        .as_str()
        .expect("error code")
        .to_owned()
}

#[test]
#[cfg(feature = "analysis-jobs")]
fn project_details_displays_approved_saved_sample_text_without_file_resolution_or_logging() {
    use crate::foundation::project_details::handle_get_project_details;
    use fruitboard_flp_parser::supervisor::ProtocolReply;
    use fruitboard_flp_parser::validation::validate_descriptor;
    use fruitboard_flp_parser::{ADAPTER_ID, ADAPTER_VERSION, parse_bytes, sha256_hex};
    let harness = Harness::new("saved-sample-reference");
    let (runtime, logs) = test_runtime();
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/parser-corpus/FIX-FL2026-SAMPLE.flp"),
    )
    .unwrap();
    handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    );
    let mut entry = file_entry("sample.flp", 800);
    entry.size = bytes.len() as u64;
    harness.tick(tree(vec![entry]));
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    let row = &page["records"][0];
    let request = json!({"schemaVersion":1,"rootId":harness.root_id,"locationId":row["locationId"],"expectedByteSize":row["byteSize"],"expectedModifiedAt":row["modifiedAt"]});
    {
        let mut db = harness.database.lock().unwrap();
        let input = db
            .capture_metadata_input(&harness.root_id, row["locationId"].as_str().unwrap())
            .unwrap();
        let capabilities = validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,"fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars"],"maxFileBytes":4194304,"maxEvents":100000,"maxChannels":256,"maxEventBytes":2097152,"maxPatterns":1024,"maxPlaylistClips":1024})).unwrap();
        let mut reply = parse_bytes(&bytes);
        reply["filesystemCreatedAtMs"] =
            json!({"status":"unavailable","reason":"FILESYSTEM_CREATION_TIME_UNAVAILABLE"});
        reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":DEFAULT_MTIME_NS / 1_000_000,"hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
        db.publish_metadata_snapshot(&input, &capabilities, ProtocolReply::Result(reply), T0_MS)
            .unwrap();
    }
    let read = |request| {
        ok_data(handle_get_project_details(
            &runtime,
            &harness.database,
            Some(request),
            true,
        ))
    };
    let first = read(request.clone());
    let expected = "C:\\Users\\Public\\Documents\\FruitboardFixtures\\F12\\fixture-silence.wav";
    assert_eq!(
        first["sampleReferences"],
        json!([{ "position":1,"status":"extracted","value":expected }])
    );
    assert_eq!(read(request.clone())["snapshotId"], first["snapshotId"]);
    assert!(first["sampleReferences"][0].get("exists").is_none());
    assert!(first["sampleReferences"][0].get("resolvedPath").is_none());
    let mut mismatched = request.clone();
    mismatched["expectedByteSize"] = json!("1");
    assert!(read(mismatched).get("sampleReferences").is_none());
    harness.set_root_enabled(&harness.root_id, false);
    assert!(read(request).get("sampleReferences").is_none());
    assert!(!format!("{:?}", logs.events()).contains(expected));
    assert!(!format!("{:?}", logs.events()).contains("fixture-silence"));
}

#[test]
#[cfg(feature = "analysis-jobs")]
fn project_details_resolves_authorized_current_metadata_and_fences_displayed_rows() {
    use crate::foundation::project_details::handle_get_project_details;
    use fruitboard_flp_parser::supervisor::ProtocolReply;
    use fruitboard_flp_parser::validation::validate_descriptor;
    use fruitboard_flp_parser::{ADAPTER_ID, ADAPTER_VERSION, parse_bytes, sha256_hex};
    let harness = Harness::new("project-details");
    let (runtime, logs) = test_runtime();
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/parser-corpus/FIX-FL2026-3XOSC.flp"),
    )
    .unwrap();
    handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    );
    let mut entry = file_entry("sample.flp", 800);
    entry.size = bytes.len() as u64;
    harness.tick(tree(vec![entry.clone()]));
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    let row = &page["records"][0];
    let request = json!({"schemaVersion":1,"rootId":harness.root_id,"locationId":row["locationId"],"expectedByteSize":row["byteSize"],"expectedModifiedAt":row["modifiedAt"]});
    let read = |request: Value| {
        ok_data(handle_get_project_details(
            &runtime,
            &harness.database,
            Some(request),
            true,
        ))
    };
    let empty = read(request.clone());
    assert_eq!(empty["state"], "no_current");
    assert_eq!(
        empty["analysis"],
        json!({"state":"not_reported","attempts":null,"reason":null})
    );
    {
        let mut db = harness.database.lock().unwrap();
        let session = db.start_analysis_session(T0_MS).unwrap();
        db.discover_analysis_jobs(None, fruitboard_storage::MAX_ANALYSIS_BATCH, T0_MS)
            .unwrap();
        drop(db);
        assert_eq!(
            read(request.clone())["analysis"],
            json!({"state":"queued","attempts":0,"reason":null})
        );
        let mut mismatch = request.clone();
        mismatch["expectedByteSize"] = json!("1");
        assert_eq!(read(mismatch)["analysis"]["state"], "not_current");
        let mut db = harness.database.lock().unwrap();
        let lease = db.claim_analysis_job(&session, T0_MS).unwrap().unwrap();
        drop(db);
        assert_eq!(read(request.clone())["analysis"]["state"], "running");
        harness
            .database
            .lock()
            .unwrap()
            .fail_analysis_job(
                &lease,
                fruitboard_storage::AnalysisFailure::SourceUnavailable,
                T0_MS,
            )
            .unwrap();
        assert_eq!(
            read(request.clone())["analysis"],
            json!({"state":"failed","attempts":1,"reason":"source_unavailable"})
        );
    }
    {
        let mut db = harness.database.lock().unwrap();
        let input = db
            .capture_metadata_input(&harness.root_id, row["locationId"].as_str().unwrap())
            .unwrap();
        let capabilities = validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
            "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars"],
            "maxFileBytes":4194304,"maxEvents":100000,"maxChannels":256,"maxEventBytes":2097152,"maxPatterns":1024,"maxPlaylistClips":1024})).unwrap();
        let mut reply = parse_bytes(&bytes);
        reply["filesystemCreatedAtMs"] =
            json!({"status":"unavailable","reason":"FILESYSTEM_CREATION_TIME_UNAVAILABLE"});
        reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":DEFAULT_MTIME_NS / 1_000_000,"hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
        db.publish_metadata_snapshot(&input, &capabilities, ProtocolReply::Result(reply), T0_MS)
            .unwrap();
    }
    let saved_payload = || {
        let db = harness.database.lock().unwrap();
        let input = db
            .capture_metadata_input(&harness.root_id, row["locationId"].as_str().unwrap())
            .unwrap();
        db.current_metadata_snapshot(input.project_file_id())
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap()
            .to_owned()
    };
    let before = saved_payload();
    let projected: Value = serde_json::from_str(&before).unwrap();
    assert_eq!(
        projected["channelNames"]["method"],
        "mixed-extracted-and-sampler-label"
    );
    assert_eq!(
        projected["channelNames"]["items"][0]["method"],
        "sampler-label-for-known-build"
    );
    let details = read(request.clone());
    assert_eq!(before, saved_payload());
    assert_eq!(details["state"], "available");
    assert_eq!(
        details["analysis"],
        json!({"state":"failed","attempts":1,"reason":"source_unavailable"})
    );
    let plugins = &details["pluginReferences"];
    assert_eq!(plugins["coverage"], "top-level-saved-references");
    assert_eq!(plugins["items"].as_array().unwrap().len(), 2);
    assert_eq!(plugins["items"][0]["position"], 1);
    assert_eq!(
        plugins["items"][0]["name"],
        json!({"status":"inferred","value":"Sampler","method":"sampler-default-for-known-build","confidence":"high"})
    );
    assert_eq!(plugins["items"][1]["className"]["value"], "3x Osc");
    assert_eq!(plugins["items"][1]["name"]["value"], "3x Osc");
    assert_eq!(
        plugins["items"][1]["vendor"],
        json!({"status":"unavailable","value":null,"reason":"PLUGIN_VENDOR_NOT_STORED"})
    );
    assert!(!plugins.to_string().contains("path"));
    let events = format!("{:?}", logs.events());
    assert!(!events.contains("3x Osc"));
    assert!(!events.contains("Sampler"));
    assert!(details["warnings"].is_array());
    assert!(details["analysis"].get("jobId").is_none());
    assert!(details["analysis"].get("snapshotId").is_none());
    assert!(!details.to_string().contains("SOURCE_UNAVAILABLE"));
    assert_eq!(details["facts"].as_array().unwrap().len(), 9);
    assert_eq!(details["facts"][0]["value"], "26.1.0.5530");
    assert_eq!(details["channels"].as_array().unwrap().len(), 2);
    assert_eq!(details["channels"][0]["name"]["status"], "inferred");
    assert_eq!(details["channels"][0]["instrument"]["value"], "Sampler");
    assert_eq!(details["channels"][1]["name"]["value"], "Fixture Synth A");
    assert_eq!(details["channels"][1]["instrument"]["value"], "3x Osc");
    assert!(details.get("payloadJson").is_none());
    assert!(!details.to_string().contains("synthetic-root"));
    let mut mismatched = request.clone();
    mismatched["rootId"] = json!(harness.add_root("Other", "D:\\Other"));
    assert_eq!(read(mismatched)["analysis"]["state"], "not_current");
    let mut mismatched = request.clone();
    mismatched["expectedByteSize"] = json!("1");
    let stale = read(mismatched);
    assert_eq!(stale["analysis"]["state"], "not_current");
    assert!(stale.get("pluginReferences").is_none());
    let mut mismatched = request.clone();
    mismatched["expectedModifiedAt"] = json!("2026-01-02T00:00:00Z");
    assert_eq!(read(mismatched)["analysis"]["state"], "not_current");
    harness.set_root_enabled(&harness.root_id, false);
    let disabled = read(request.clone());
    assert_eq!(disabled["analysis"]["state"], "not_current");
    assert!(disabled.get("pluginReferences").is_none());
    harness.set_root_enabled(&harness.root_id, true);
    assert_eq!(read(request.clone())["state"], "no_current");
    handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    );
    entry.size += 1;
    harness.tick(tree(vec![entry]));
    assert_eq!(read(request)["state"], "no_current");
}

#[test]
#[cfg(feature = "analysis-jobs")]
fn project_analysis_explains_negative_parser_snapshots_without_raw_codes() {
    use crate::foundation::project_details::handle_get_project_details;
    use fruitboard_flp_parser::supervisor::ProtocolReply;
    use fruitboard_flp_parser::validation::validate_descriptor;
    use fruitboard_flp_parser::{ADAPTER_ID, ADAPTER_VERSION, parse_bytes, sha256_hex};
    for unsupported in [false, true] {
        let harness = Harness::new("negative-project-analysis");
        let (runtime, _) = test_runtime();
        let mut bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../fixtures/parser-corpus/FIX-FL2026-3XOSC.flp"),
        )
        .unwrap();
        if unsupported {
            let at = bytes
                .windows(b"26.1.0.5530".len())
                .position(|v| v == b"26.1.0.5530")
                .unwrap();
            bytes[at..at + 2].copy_from_slice(b"99");
        }
        handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request(&harness.root_id),
        );
        let mut entry = file_entry("sample.flp", 800);
        entry.size = bytes.len() as u64;
        harness.tick(tree(vec![entry]));
        let page = ok_data(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(&harness.root_id, 10, None, None),
        ));
        let row = &page["records"][0];
        let capabilities = validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,"fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars"],"maxFileBytes":4194304,"maxEvents":100000,"maxChannels":256,"maxEventBytes":2097152,"maxPatterns":1024,"maxPlaylistClips":1024})).unwrap();
        {
            let mut db = harness.database.lock().unwrap();
            let session = db.start_analysis_session(T0_MS).unwrap();
            db.discover_analysis_jobs(None, fruitboard_storage::MAX_ANALYSIS_BATCH, T0_MS)
                .unwrap();
            let lease = db.claim_analysis_job(&session, T0_MS).unwrap().unwrap();
            let mut reply = if unsupported {
                parse_bytes(&bytes)
            } else {
                parse_bytes(b"invalid")
            };
            if unsupported {
                reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":DEFAULT_MTIME_NS / 1_000_000,"hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
            }
            db.complete_analysis_job(
                &lease,
                &capabilities,
                ProtocolReply::Result(reply),
                &sha256_hex(&bytes),
                T0_MS,
            )
            .unwrap();
        }
        let details = ok_data(handle_get_project_details(
            &runtime,
            &harness.database,
            Some(
                json!({"schemaVersion":1,"rootId":harness.root_id,"locationId":row["locationId"],"expectedByteSize":row["byteSize"],"expectedModifiedAt":row["modifiedAt"]}),
            ),
            true,
        ));
        assert_eq!(details["state"], "no_current");
        assert_eq!(
            details["analysisRequest"]["state"],
            if unsupported { "unsupported" } else { "ready" }
        );
        let mut expected = json!({"state":if unsupported {"unsupported"} else {"failed"},"attempts":1,"reason":if unsupported {"unsupported_version"} else {"invalid_file"}});
        if unsupported {
            expected["savedVersion"] = json!("99.1.0.5530");
        }
        assert_eq!(details["analysis"], expected);
        assert!(details.get("facts").is_none());
        assert!(!details.to_string().contains("INVALID_HEADER"));
        assert!(!details.to_string().contains("UNSUPPORTED_SAVED_VERSION"));
        assert_eq!(
            details["analysis"].get("savedVersion").is_some(),
            unsupported
        );
        // A stale displayed fingerprint cannot carry the former diagnostic.
        let stale = ok_data(handle_get_project_details(
            &runtime,
            &harness.database,
            Some(
                json!({"schemaVersion":1,"rootId":harness.root_id,"locationId":row["locationId"],"expectedByteSize":(bytes.len()+1).to_string(),"expectedModifiedAt":row["modifiedAt"]}),
            ),
            true,
        ));
        assert_eq!(stale["analysis"]["state"], "not_current");
        assert!(!stale.to_string().contains("99.1.0.5530"));
    }
}

#[cfg(feature = "analysis-jobs")]
fn scanned_project_for_analysis(
    label: &str,
) -> (
    Harness,
    crate::foundation::CommandRuntime,
    serde_json::Value,
    Vec<u8>,
) {
    let harness = Harness::new(label);
    let (runtime, _) = test_runtime();
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/parser-corpus/FIX-FL2026-3XOSC.flp"),
    )
    .unwrap();
    handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    );
    let mut entry = file_entry("sample.flp", 800);
    entry.size = bytes.len() as u64;
    harness.tick(tree(vec![entry]));
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    let row = &page["records"][0];
    let request = json!({
        "schemaVersion": 1,
        "rootId": harness.root_id,
        "locationId": row["locationId"],
        "expectedByteSize": row["byteSize"],
        "expectedModifiedAt": row["modifiedAt"],
    });
    (harness, runtime, request, bytes)
}

#[cfg(feature = "analysis-jobs")]
fn analysis_capabilities() -> fruitboard_flp_parser::validation::ParserCapabilities {
    use fruitboard_flp_parser::validation::validate_descriptor;
    use fruitboard_flp_parser::{ADAPTER_ID, ADAPTER_VERSION};
    validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,"fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars"],"maxFileBytes":4194304,"maxEvents":100000,"maxChannels":256,"maxEventBytes":2097152,"maxPatterns":1024,"maxPlaylistClips":1024})).unwrap()
}

#[test]
#[cfg(feature = "analysis-jobs")]
fn tampered_complete_analysis_row_fails_closed_through_project_details() {
    use crate::foundation::project_details::handle_get_project_details;
    use fruitboard_flp_parser::supervisor::ProtocolReply;
    use fruitboard_flp_parser::{parse_bytes, sha256_hex};
    let (harness, runtime, request, bytes) =
        scanned_project_for_analysis("tampered-complete-analysis");
    {
        let mut db = harness.database.lock().unwrap();
        let session = db.start_analysis_session(T0_MS).unwrap();
        db.discover_analysis_jobs(None, fruitboard_storage::MAX_ANALYSIS_BATCH, T0_MS)
            .unwrap();
        let lease = db.claim_analysis_job(&session, T0_MS).unwrap().unwrap();
        let mut reply = parse_bytes(&bytes);
        reply["filesystemCreatedAtMs"] =
            json!({"status":"unavailable","reason":"FILESYSTEM_CREATION_TIME_UNAVAILABLE"});
        reply["inputFingerprint"] = json!({
            "size": bytes.len(),
            "modifiedAtMs": DEFAULT_MTIME_NS / 1_000_000,
            "hash": {"algorithm":"sha256","value":sha256_hex(&bytes)}
        });
        let snapshot = db
            .complete_analysis_job(
                &lease,
                &analysis_capabilities(),
                ProtocolReply::Result(reply),
                &sha256_hex(&bytes),
                T0_MS,
            )
            .unwrap();
        assert_eq!(
            snapshot.outcome,
            fruitboard_storage::MetadataOutcome::Complete
        );
    }
    let baseline = ok_data(handle_get_project_details(
        &runtime,
        &harness.database,
        Some(request.clone()),
        true,
    ));
    assert_eq!(baseline["analysis"]["state"], "complete");
    let connection = rusqlite::Connection::open(
        harness
            .directory
            .path()
            .join("storage")
            .join("fruitboard.db"),
    )
    .unwrap();
    connection
        .execute(
            "UPDATE analysis_job SET error_code = 'SOURCE_UNAVAILABLE' WHERE location_id = ?1",
            rusqlite::params![request["locationId"].as_str().unwrap()],
        )
        .unwrap();
    drop(connection);
    let tampered = serde_json::to_value(handle_get_project_details(
        &runtime,
        &harness.database,
        Some(request),
        true,
    ))
    .unwrap();
    assert_eq!(tampered["status"], "error", "{tampered}");
    assert_eq!(tampered["error"]["code"], "internal");
    assert!(!tampered.to_string().contains("SOURCE_UNAVAILABLE"));
}

#[test]
#[cfg(feature = "analysis-jobs")]
fn tampered_failed_and_rejected_snapshot_codes_fail_closed_through_project_details() {
    use crate::foundation::project_details::handle_get_project_details;
    use fruitboard_flp_parser::supervisor::ProtocolReply;
    use fruitboard_flp_parser::{parse_bytes, sha256_hex};
    for rejected in [false, true] {
        let (harness, runtime, request, bytes) = scanned_project_for_analysis(if rejected {
            "tampered-rejected-snapshot"
        } else {
            "tampered-failed-snapshot"
        });
        let snapshot_id = {
            let mut db = harness.database.lock().unwrap();
            let session = db.start_analysis_session(T0_MS).unwrap();
            db.discover_analysis_jobs(None, fruitboard_storage::MAX_ANALYSIS_BATCH, T0_MS)
                .unwrap();
            let lease = db.claim_analysis_job(&session, T0_MS).unwrap().unwrap();
            let reply = if rejected {
                ProtocolReply::Rejected {
                    code: "INVALID_PATH".into(),
                }
            } else {
                ProtocolReply::Result(parse_bytes(b"invalid"))
            };
            let snapshot = db
                .complete_analysis_job(
                    &lease,
                    &analysis_capabilities(),
                    reply,
                    &sha256_hex(&bytes),
                    T0_MS,
                )
                .unwrap();
            assert_eq!(
                snapshot.outcome,
                if rejected {
                    fruitboard_storage::MetadataOutcome::Rejected
                } else {
                    fruitboard_storage::MetadataOutcome::Failed
                }
            );
            snapshot.id
        };
        let baseline = ok_data(handle_get_project_details(
            &runtime,
            &harness.database,
            Some(request.clone()),
            true,
        ));
        assert_eq!(
            baseline["analysis"],
            json!({
                "state": "failed",
                "attempts": 1,
                "reason": if rejected { "source_unavailable" } else { "invalid_file" }
            })
        );
        let connection = rusqlite::Connection::open(
            harness
                .directory
                .path()
                .join("storage")
                .join("fruitboard.db"),
        )
        .unwrap();
        connection
            .execute_batch("DROP TRIGGER metadata_snapshot_no_update;")
            .unwrap();
        for (code, forbidden) in [
            ("CANCELLED", "cancelled"),
            ("SOURCE_CHANGED", "source_changed"),
            ("UNSUPPORTED_SAVED_VERSION", "unsupported_version"),
            ("INPUT_CHANGED", "source_changed"),
            ("PARSER_TRANSPORT", "parser_unavailable"),
            ("SOURCE_UNAVAILABLE", "source_unavailable"),
            ("UNKNOWN", "unclassified"),
        ] {
            connection
                .execute(
                    "UPDATE metadata_snapshot SET parser_code = ?1 WHERE id = ?2",
                    rusqlite::params![code, snapshot_id],
                )
                .unwrap();
            let tampered = serde_json::to_value(handle_get_project_details(
                &runtime,
                &harness.database,
                Some(request.clone()),
                true,
            ))
            .unwrap();
            assert_eq!(tampered["status"], "error", "{code}: {tampered}");
            assert_eq!(tampered["error"]["code"], "internal", "{code}");
            let serialized = tampered.to_string();
            assert!(!serialized.contains(code), "{code}: {serialized}");
            assert!(!serialized.contains(forbidden), "{code}: {serialized}");
        }
    }
}

#[test]
#[cfg(feature = "analysis-jobs")]
fn explicit_analysis_command_fences_displayed_actions_and_preserves_good_facts() {
    use crate::foundation::project_analysis::handle_request_project_analysis;
    use crate::foundation::project_details::handle_get_project_details;
    use fruitboard_flp_parser::supervisor::ProtocolReply;
    use fruitboard_flp_parser::validation::validate_descriptor;
    use fruitboard_flp_parser::{ADAPTER_ID, ADAPTER_VERSION, parse_bytes, sha256_hex};
    let harness = Harness::new("request-project-analysis");
    let (runtime, _) = test_runtime();
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/parser-corpus/FIX-FL2026-3XOSC.flp"),
    )
    .unwrap();
    handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    );
    let mut entry = file_entry("sample.flp", 800);
    entry.size = bytes.len() as u64;
    harness.tick(tree(vec![entry]));
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    let row = &page["records"][0];
    let read_request = json!({"schemaVersion":1,"rootId":harness.root_id,"locationId":row["locationId"],"expectedByteSize":row["byteSize"],"expectedModifiedAt":row["modifiedAt"]});
    let read = |available| {
        ok_data(handle_get_project_details(
            &runtime,
            &harness.database,
            Some(read_request.clone()),
            available,
        ))
    };
    assert_eq!(
        read(false)["analysisRequest"]["state"],
        "runtime_unavailable"
    );
    let mut request = read_request.clone();
    request["requestKey"] = read(true)["analysisRequest"]["requestKey"].clone();
    assert_eq!(
        ok_data(handle_request_project_analysis(
            &runtime,
            &harness.database,
            Some(request.clone()),
            false
        ))["reason"],
        "runtime_unavailable"
    );
    let mut mismatched = request.clone();
    mismatched["expectedByteSize"] = json!("1");
    let result = serde_json::to_value(handle_request_project_analysis(
        &runtime,
        &harness.database,
        Some(mismatched),
        true,
    ))
    .unwrap();
    assert_eq!(result["error"]["code"], "conflict");
    harness.set_root_enabled(&harness.root_id, false);
    harness.set_root_enabled(&harness.root_id, true);
    let result = serde_json::to_value(handle_request_project_analysis(
        &runtime,
        &harness.database,
        Some(request),
        true,
    ))
    .unwrap();
    assert_eq!(result["error"]["code"], "conflict");
    let capabilities=validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,"fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars"],"maxFileBytes":4194304,"maxEvents":100000,"maxChannels":256,"maxEventBytes":2097152,"maxPatterns":1024,"maxPlaylistClips":1024})).unwrap();
    {
        let mut db = harness.database.lock().unwrap();
        let input = db
            .capture_metadata_input(&harness.root_id, row["locationId"].as_str().unwrap())
            .unwrap();
        let mut reply = parse_bytes(&bytes);
        reply["filesystemCreatedAtMs"] =
            json!({"status":"unavailable","reason":"FILESYSTEM_CREATION_TIME_UNAVAILABLE"});
        reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":DEFAULT_MTIME_NS/1_000_000,"hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
        db.publish_metadata_snapshot(&input, &capabilities, ProtocolReply::Result(reply), T0_MS)
            .unwrap();
    }
    let before = read(true);
    let mut request = read_request.clone();
    request["requestKey"] = before["analysisRequest"]["requestKey"].clone();
    assert_eq!(
        ok_data(handle_request_project_analysis(
            &runtime,
            &harness.database,
            Some(request.clone()),
            true
        ))["state"],
        "queued"
    );
    let queued = read(true);
    assert_eq!(queued["analysisRequest"]["state"], "pending");
    assert_eq!(queued["snapshotId"], before["snapshotId"]);
    assert_eq!(queued["facts"], before["facts"]);
    let replay = serde_json::to_value(handle_request_project_analysis(
        &runtime,
        &harness.database,
        Some(request),
        true,
    ))
    .unwrap();
    assert_eq!(replay["error"]["code"], "conflict");
    assert!(!queued.to_string().contains("jobId"));
    assert!(!queued.to_string().contains("lease"));
    assert!(!queued.to_string().contains("synthetic-root"));
}

#[test]
fn scan_now_runs_to_completion_and_statuses_report_contract_fields() {
    let harness = Harness::new("queued-running-completed");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(data["outcome"], "queued");
    assert_eq!(data["rootId"], harness.root_id);
    let job_id = data["jobId"].as_str().expect("job id").to_owned();
    assert!(data["runId"].is_null());

    let queued_status = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(queued_status[0]["state"], "queued");
    assert_eq!(queued_status[0]["jobId"], job_id);
    assert!(queued_status[0]["runId"].is_null());
    assert_eq!(queued_status[0]["retryAvailable"], false);
    assert!(queued_status[0]["lastOutcomeAt"].is_null());

    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data.as_array().expect("statuses").len(), 1);
    let status = &data[0];
    assert_eq!(status["root"]["id"], harness.root_id);
    assert_eq!(status["root"]["displayName"], "Synthetic");
    assert_eq!(status["root"]["canonicalPath"], r"C:\synthetic-root");
    assert_eq!(status["root"]["enabled"], true);
    assert_eq!(status["root"]["availability"], "available");
    assert!(status["root"]["lastErrorCode"].is_null());
    assert_eq!(status["state"], "completed");
    assert_eq!(status["jobId"], job_id);
    assert!(!status["runId"].as_str().expect("run id").is_empty());
    assert_eq!(status["cancellationRequested"], false);
    assert_eq!(status["retryAvailable"], false);
    assert_eq!(status["counters"]["filesObserved"], 2);
    // The flat tree visits only the root directory, so the truthful count
    // is 1 (no longer the fabricated 0 the discarding sink used to report).
    assert_eq!(status["counters"]["directoriesVisited"], 1);
    assert_eq!(status["counters"]["totalFiles"], 2);
    assert_eq!(status["lastSuccessfulScanAt"], "2023-11-14T22:13:20Z");
    assert_eq!(status["lastOutcomeAt"], "2023-11-14T22:13:20Z");
    assert!(status["errorCode"].is_null());

    let status_keys: std::collections::BTreeSet<&str> = status
        .as_object()
        .expect("status object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        status_keys,
        [
            "root",
            "state",
            "jobId",
            "runId",
            "cancellationRequested",
            "retryAvailable",
            "counters",
            "lastSuccessfulScanAt",
            "lastOutcomeAt",
            "errorCode",
            "lastFinishedAttempt",
        ]
        .into_iter()
        .collect()
    );

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["rootId"], harness.root_id);
    assert!(
        page["snapshotId"]
            .as_str()
            .expect("snapshot id")
            .starts_with("{\"v\":1")
    );
    assert!(
        page["nextCursor"].is_null(),
        "no more rows: cursor must be null"
    );
    let records = page["records"].as_array().expect("records");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["locationId"].as_str().expect("id").len(), 36);
    assert_eq!(records[0]["rootId"], harness.root_id);
    assert_eq!(records[0]["rootDisplayName"], "Synthetic");
    assert_eq!(records[0]["rootCanonicalPath"], r"C:\synthetic-root");
    assert_eq!(records[0]["fileName"], "a.flp");
    assert_eq!(records[0]["relativePath"], "a.flp");
    assert_eq!(records[0]["byteSize"], "1024");
    assert_eq!(records[0]["modifiedAt"], "2023-11-14T22:13:20Z");
    assert_eq!(records[0]["presence"], "present");
    assert_eq!(records[1]["fileName"], "b.flp");

    // Events: the command emitted queued; the poll loop emitted running then
    // completed, all carrying root ids, states and counters only.
    let events = harness.sink.events();
    let states: Vec<ScanExecutionState> = events.iter().map(|event| event.roots[0].state).collect();
    assert_eq!(
        states,
        [
            ScanExecutionState::Queued,
            ScanExecutionState::Running,
            ScanExecutionState::Completed
        ]
    );
    assert!(
        events
            .iter()
            .all(|event| event.roots[0].root_id == harness.root_id)
    );
    assert_eq!(events[2].roots[0].counters.files_observed, 2);
    assert_eq!(events[2].roots[0].counters.directories_visited, 1);
}

#[test]
fn cancelling_a_queued_job_clears_previous_terminal_counters_and_error() {
    let harness = Harness::new("cancel-queued-stale");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));
    let completed = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(completed[0]["state"], "completed");
    assert_eq!(completed[0]["counters"]["filesObserved"], 2);

    let queued = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let second_job = queued["jobId"].as_str().expect("job id").to_owned();
    let cancelled = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&second_job),
    ));
    assert_eq!(cancelled["outcome"], "cancelled");

    let events = harness.sink.events();
    let last = events.last().expect("cancelled transition emitted");
    assert_eq!(last.roots[0].state, ScanExecutionState::Cancelled);
    assert_eq!(last.roots[0].counters.files_observed, 0);
    assert_eq!(last.roots[0].counters.directories_visited, 0);
    assert!(last.roots[0].counters.total_files.is_none());

    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(statuses[0]["state"], "cancelled");
    assert_eq!(statuses[0]["counters"]["filesObserved"], 0);
    assert_eq!(statuses[0]["counters"]["directoriesVisited"], 0);
    assert!(statuses[0]["counters"]["totalFiles"].is_null());
    assert_eq!(statuses[0]["errorCode"], "cancelled");

    // A prior failed run's host-cached error must not leak into a queued job
    // that is cancelled before it ever executes.
    let failed_harness = Harness::new("cancel-queued-stale-error");
    let (runtime, _) = test_runtime();
    ok_data(handle_scan_now(
        &runtime,
        &failed_harness.service,
        scan_now_request(&failed_harness.root_id),
    ));
    failed_harness.tick_port(FakePort::offline(tree(vec![])));
    let failed = ok_data(handle_list_scan_statuses(
        &runtime,
        &failed_harness.service,
        statuses_request(),
    ));
    assert_eq!(failed[0]["state"], "failed");
    assert_eq!(failed[0]["errorCode"], "unavailable");

    let queued = ok_data(handle_scan_now(
        &runtime,
        &failed_harness.service,
        scan_now_request(&failed_harness.root_id),
    ));
    let second_job = queued["jobId"].as_str().expect("job id").to_owned();
    ok_data(handle_cancel_scan(
        &runtime,
        &failed_harness.service,
        cancel_request(&second_job),
    ));
    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &failed_harness.service,
        statuses_request(),
    ));
    assert_eq!(statuses[0]["state"], "cancelled");
    assert_eq!(statuses[0]["errorCode"], "cancelled");
}

#[test]
fn cancelling_a_queued_job_is_immediate_and_creates_no_run() {
    let harness = Harness::new("cancel-queued");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();

    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(data["rootId"], harness.root_id);
    assert_eq!(data["jobId"], job_id);
    assert_eq!(data["outcome"], "cancelled");
    assert!(data["runId"].is_null(), "a queued job has no run");

    // No work may be leased for a cancelled job.
    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "cancelled");
    assert!(data[0]["runId"].is_null());
    assert_eq!(data[0]["errorCode"], "cancelled");
    assert!(data[0]["lastSuccessfulScanAt"].is_null());

    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(data["outcome"], "already_cancelled");
}

#[test]
fn cancelling_a_running_job_requests_cancellation_and_never_publishes() {
    let harness = Harness::new("cancel-running");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();

    harness.claim_due();
    let run_id = {
        let database = harness.database.lock().unwrap();
        let runs = database.list_scan_runs().expect("runs");
        runs.iter()
            .find(|run| run.scan_job_id == job_id)
            .expect("leased run")
            .id
            .clone()
    };

    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(data["outcome"], "cancellation_requested");
    assert_eq!(data["runId"], run_id);

    harness.execute_pending(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "cancelled");
    assert_eq!(data[0]["runId"], run_id);
    assert_eq!(data[0]["cancellationRequested"], true);
    assert_eq!(data[0]["errorCode"], "cancelled");

    // Nothing was published: the library stays empty.
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 0);

    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(data["outcome"], "already_cancelled");
}

#[test]
fn cancellation_acknowledges_before_command_write_when_older_periodic_follow_up_exists() {
    let harness = Harness::new("cancel-ack-before-write");
    let (runtime, _) = test_runtime();

    // Preserve committed Library data so the cancellation result also proves
    // that the interrupted attempt never publishes its staged observations.
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("committed.flp", 101)]));
    let committed_before = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));

    let job_id = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ))["jobId"]
        .as_str()
        .expect("job id")
        .to_owned();
    assert!(harness.claim_due(), "the running attempt should be claimed");

    // The real storage background request predates Cancel. It remains only as
    // a follow-up marker until the host mirror/token is accepted below.
    let periodic = harness
        .database
        .lock()
        .unwrap()
        .enqueue_scan(&harness.root_id, ScanKind::Periodic, harness.clock.now_ms())
        .expect("periodic follow-up");
    assert!(periodic.coalesced);
    assert!(periodic.follow_up_requested);

    // This test-only hook is reached after the actual host cancellation mirror
    // is set and before cancel_scan performs its separate durable write. The
    // real worker/native path terminalizes the pending run in that window.
    let host = harness.host();
    let database = harness.database.clone();
    let worker_observed = StdArc::new(AtomicBool::new(false));
    let worker_observed_for_hook = worker_observed.clone();
    *harness.service.cancellation_mirror_hook.lock().unwrap() = Some(StdArc::new(move || {
        let mut port = FakePort::new(tree(vec![file_entry("not-published.flp", 202)]));
        assert!(host.execute_pending(&database, &mut port));
        worker_observed_for_hook.store(true, Ordering::SeqCst);
    }));

    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert!(
        worker_observed.load(Ordering::SeqCst),
        "the mirror/token must be observed before the command reaches its durable write"
    );
    assert_eq!(data["outcome"], "already_cancelled");

    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(statuses[0]["state"], "cancelled");
    assert_eq!(statuses[0]["jobId"], job_id);
    assert_eq!(statuses[0]["cancellationRequested"], true);
    assert_eq!(
        harness
            .database
            .lock()
            .unwrap()
            .list_scan_jobs()
            .unwrap()
            .len(),
        2,
        "the older Periodic follow-up must not create a successor"
    );
    let committed_after = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(committed_after, committed_before);
}

#[test]
fn cancellation_acknowledges_before_command_write_when_older_manual_follow_up_exists() {
    let harness = Harness::new("cancel-ack-before-manual-write");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("committed.flp", 111)]));
    let committed_before = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));

    let job_id = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ))["jobId"]
        .as_str()
        .expect("job id")
        .to_owned();
    assert!(harness.claim_due(), "the running attempt should be claimed");

    // An explicit Manual request is older than the Cancel intent in this
    // ordering. It is a follow-up marker, not permission to defeat Cancel.
    let manual = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(manual["outcome"], "already_running");
    assert_eq!(manual["jobId"], job_id);
    assert!(
        harness
            .database
            .lock()
            .unwrap()
            .scan_job(&job_id)
            .unwrap()
            .follow_up_requested
    );

    let host = harness.host();
    let database = harness.database.clone();
    let worker_observed = StdArc::new(AtomicBool::new(false));
    let worker_observed_for_hook = worker_observed.clone();
    *harness.service.cancellation_mirror_hook.lock().unwrap() = Some(StdArc::new(move || {
        let mut port = FakePort::new(tree(vec![file_entry("not-published.flp", 212)]));
        assert!(host.execute_pending(&database, &mut port));
        worker_observed_for_hook.store(true, Ordering::SeqCst);
    }));

    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert!(worker_observed.load(Ordering::SeqCst));
    assert_eq!(data["outcome"], "already_cancelled");
    assert_eq!(
        harness
            .database
            .lock()
            .unwrap()
            .list_scan_jobs()
            .unwrap()
            .len(),
        2,
        "the older Manual follow-up must not create a successor"
    );
    let status = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(status[0]["state"], "cancelled");
    assert_eq!(status[0]["jobId"], job_id);
    assert_eq!(
        ok_data(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(&harness.root_id, 10, None, None),
        )),
        committed_before
    );
}

#[test]
fn newer_manual_scan_supersedes_cancellation_before_worker_finishes() {
    let harness = Harness::new("manual-after-cancel-mirror");
    let (runtime, _) = test_runtime();
    let job_id = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ))["jobId"]
        .as_str()
        .expect("job id")
        .to_owned();
    assert!(harness.claim_due(), "the running attempt should be claimed");

    // Accept the real host mirror/token first, but leave the command's
    // durable write pending. A newer explicit Manual request is then allowed
    // to supersede this exact cancellation intent.
    harness.host().request_cancellation(&job_id);
    let manual = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(manual["outcome"], "already_running");
    assert_eq!(manual["jobId"], job_id);
    assert!(manual["runId"].is_string());

    let database = harness.database.clone();
    let host = harness.host();
    let mut port = FakePort::new(tree(vec![file_entry("old-attempt.flp", 313)]));
    assert!(host.execute_pending(&database, &mut port));

    let jobs = harness.database.lock().unwrap().list_scan_jobs().unwrap();
    assert_eq!(jobs.len(), 2, "the explicit request creates one successor");
    let old = jobs
        .iter()
        .find(|job| job.id == job_id)
        .expect("old job retained");
    assert_eq!(old.state, ScanJobState::Interrupted);
    assert!(!old.cancellation_requested);
    let successor = jobs
        .iter()
        .find(|job| job.id != job_id)
        .expect("manual successor");
    assert_eq!(successor.state, ScanJobState::Queued);
    let successor_id = successor.id.clone();
    drop(jobs);

    // The original Cancel command is delayed until after the worker has
    // terminalized the superseded attempt. It must not cancel the successor.
    let delayed_cancel = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(delayed_cancel["outcome"], "already_failed");

    // The newer user intent converges exactly once and publishes its own
    // result; the stale cancellation cannot kill that successor.
    harness.tick(tree(vec![file_entry("successor.flp", 314)]));
    let database = harness.database.lock().unwrap();
    assert_eq!(
        database.scan_job(&successor_id).unwrap().state,
        ScanJobState::Completed
    );
    assert_eq!(database.list_scan_jobs().unwrap().len(), 2);
}

#[test]
fn cancellation_after_worker_snapshot_before_finalization_must_not_create_successor() {
    struct ReviewClock {
        calls: AtomicU64,
        hook: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    }

    impl ScanClock for ReviewClock {
        fn now_ms(&self) -> i64 {
            // The second call is resolve_shared, after it sampled the
            // cancellation token and before it reads/finishes the job.
            if self.calls.fetch_add(1, Ordering::SeqCst) == 1
                && let Some(hook) = self.hook.lock().unwrap().take()
            {
                hook();
            }
            T0_MS
        }
    }

    let directory = TestDirectory::new("late-cancel-permanent-regression");
    let clock = Arc::new(ReviewClock {
        calls: AtomicU64::new(100),
        hook: Mutex::new(None),
    });
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Synthetic", r"C:\synthetic-root")
        .unwrap();
    let worker = ScanWorker::new(WorkerConfig::default()).unwrap();
    let session = worker
        .start_session(&mut database, clock.as_ref())
        .unwrap()
        .id;
    let host = Arc::new(ScanConsoleHost::new(
        worker,
        session,
        clock.clone(),
        Arc::new(RecordingEventSink::default()),
        Arc::new(RecordingLogSink::default()),
    ));
    let mut service = ScanConsoleService::new_enabled(
        Arc::new(Mutex::new(database)),
        Arc::new(RecordingLogSink::default()),
    );
    service.clock = clock.clone();
    *service.host.lock().unwrap() = Some(host.clone());
    let (runtime, _) = test_runtime();

    let job_id = ok_data(handle_scan_now(
        &runtime,
        &service,
        scan_now_request(&root.id),
    ))["jobId"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(host.claim_due(&service.database));
    service
        .database
        .lock()
        .unwrap()
        .enqueue_scan(&root.id, ScanKind::Periodic, T0_MS)
        .unwrap();

    let cancel_host = Arc::downgrade(&host);
    let cancel_job = job_id.clone();
    *clock.hook.lock().unwrap() = Some(Box::new(move || {
        // Accept the actual host intent after the worker's cancellation
        // sample, while the command's durable write is still pending.
        cancel_host
            .upgrade()
            .unwrap()
            .request_cancellation(&cancel_job);
    }));
    clock.calls.store(0, Ordering::SeqCst);

    assert!(host.execute_pending(&service.database, &mut FakePort::new(tree(vec![]))));
    assert!(
        clock.hook.lock().unwrap().is_none(),
        "controlled late cancellation must run"
    );
    let reply = ok_data(handle_cancel_scan(
        &runtime,
        &service,
        cancel_request(&job_id),
    ));
    let database = service.database.lock().unwrap();
    let jobs = database.list_scan_jobs().unwrap();
    eprintln!(
        "late cancellation: old={:?}, jobs={}, response={}",
        database.scan_job(&job_id).unwrap().state,
        jobs.len(),
        reply
    );
    assert_eq!(
        jobs.len(),
        1,
        "accepted Cancel before terminalization must not create a successor"
    );
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Cancelled
    );
}

#[test]
fn cancellation_after_worker_snapshot_with_older_manual_follow_up_stays_cancelled() {
    struct ReviewClock {
        calls: AtomicU64,
        hook: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    }

    impl ScanClock for ReviewClock {
        fn now_ms(&self) -> i64 {
            if self.calls.fetch_add(1, Ordering::SeqCst) == 1
                && let Some(hook) = self.hook.lock().unwrap().take()
            {
                hook();
            }
            T0_MS
        }
    }

    let directory = TestDirectory::new("late-cancel-manual-follow-up");
    let clock = Arc::new(ReviewClock {
        calls: AtomicU64::new(100),
        hook: Mutex::new(None),
    });
    let mut database = Database::open(directory.path()).unwrap();
    let root = database
        .add_scan_root("Synthetic", r"C:\synthetic-root")
        .unwrap();
    let worker = ScanWorker::new(WorkerConfig::default()).unwrap();
    let session = worker
        .start_session(&mut database, clock.as_ref())
        .unwrap()
        .id;
    let host = Arc::new(ScanConsoleHost::new(
        worker,
        session,
        clock.clone(),
        Arc::new(RecordingEventSink::default()),
        Arc::new(RecordingLogSink::default()),
    ));
    let mut service = ScanConsoleService::new_enabled(
        Arc::new(Mutex::new(database)),
        Arc::new(RecordingLogSink::default()),
    );
    service.clock = clock.clone();
    *service.host.lock().unwrap() = Some(host.clone());
    let (runtime, _) = test_runtime();

    let job_id = ok_data(handle_scan_now(
        &runtime,
        &service,
        scan_now_request(&root.id),
    ))["jobId"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(host.claim_due(&service.database));
    let follow_up = ok_data(handle_scan_now(
        &runtime,
        &service,
        scan_now_request(&root.id),
    ));
    assert_eq!(follow_up["outcome"], "already_running");
    assert_eq!(follow_up["jobId"], job_id);
    assert!(
        service
            .database
            .lock()
            .unwrap()
            .scan_job(&job_id)
            .unwrap()
            .follow_up_requested
    );

    let cancel_host = Arc::downgrade(&host);
    let cancel_job = job_id.clone();
    *clock.hook.lock().unwrap() = Some(Box::new(move || {
        cancel_host
            .upgrade()
            .unwrap()
            .request_cancellation(&cancel_job);
    }));
    clock.calls.store(0, Ordering::SeqCst);

    assert!(host.execute_pending(&service.database, &mut FakePort::new(tree(vec![]))));
    assert!(clock.hook.lock().unwrap().is_none());
    let delayed_cancel = ok_data(handle_cancel_scan(
        &runtime,
        &service,
        cancel_request(&job_id),
    ));
    assert_eq!(delayed_cancel["outcome"], "already_cancelled");

    let database = service.database.lock().unwrap();
    assert_eq!(database.list_scan_jobs().unwrap().len(), 1);
    assert_eq!(
        database.scan_job(&job_id).unwrap().state,
        ScanJobState::Cancelled
    );
}

#[test]
fn failed_runs_retry_manually_and_through_the_persisted_backoff() {
    let harness = Harness::new("retry-failure");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();

    // An offline root fails the run; the retry chain persists with its budget.
    harness.tick_port(FakePort::offline(tree(vec![file_entry("a.flp", 101)])));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "failed");
    assert_eq!(data[0]["errorCode"], "unavailable");
    assert_eq!(data[0]["retryAvailable"], true);
    let run_id = data[0]["runId"].as_str().expect("run id");
    let database = harness.database.lock().unwrap();
    assert_eq!(
        database
            .scan_run(run_id)
            .expect("failed run")
            .error_code
            .as_deref(),
        Some("unavailable")
    );
    assert_eq!(
        database
            .scan_job(&job_id)
            .expect("failed job")
            .last_error_code
            .as_deref(),
        Some("unavailable")
    );
    drop(database);

    // Manual retry before the persisted backoff eligibility.
    let data = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&job_id),
    ));
    assert_eq!(data["outcome"], "queued");
    assert_eq!(data["jobId"], job_id);
    assert!(data["runId"].is_null());

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "queued");
    assert_eq!(data[0]["jobId"], job_id);
    assert!(data[0]["runId"].is_null());
    assert_eq!(data[0]["retryAvailable"], false);

    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["counters"]["filesObserved"], 1);
    assert!(data[0]["lastSuccessfulScanAt"].is_string());

    // Automatic retry: fail again, advance past the 1 s backoff (+jitter), and
    // one tick both services the retry and executes it.
    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();
    harness.tick_port(FakePort::offline(tree(vec![file_entry("a.flp", 101)])));
    harness.clock.advance(1_300);
    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], job_id);
}

#[test]
fn active_retry_job_wins_over_newer_terminal_history_and_scan_now_coalesces_to_it() {
    let harness = Harness::new("active-job-selection");
    let (runtime, _) = test_runtime();

    // A fails first and remains the retry chain that must become current later.
    let first = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let retry_job_id = first["jobId"].as_str().expect("first job id").to_owned();
    harness.tick_port(FakePort::offline(tree(vec![file_entry("old.flp", 101)])));

    // B is newer and completes successfully, creating newer terminal history
    // without replacing A's persisted retry chain.
    harness.clock.advance(1);
    let newer = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let newer_job_id = newer["jobId"].as_str().expect("newer job id").to_owned();
    assert_ne!(newer_job_id, retry_job_id);
    harness.tick(tree(vec![file_entry("baseline.flp", 201)]));
    let completed = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(completed[0]["state"], "completed");
    assert_eq!(completed[0]["jobId"], newer_job_id);

    // Explicitly requeue A. The active retry, not newer terminal B, is now the
    // root's current state and is the job the renderer can cancel.
    let retried = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&retry_job_id),
    ));
    assert_eq!(retried["outcome"], "queued");
    assert_eq!(retried["jobId"], retry_job_id);
    assert!(retried["runId"].is_null());

    let queued = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(queued[0]["state"], "queued");
    assert_eq!(queued[0]["jobId"], retry_job_id);
    assert!(queued[0]["runId"].is_null());
    assert_eq!(queued[0]["retryAvailable"], false);
    assert!(queued[0]["errorCode"].is_null());

    // The enqueue result identifies A even though B is newer terminal history.
    let coalesced_queued = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(coalesced_queued["outcome"], "already_queued");
    assert_eq!(coalesced_queued["jobId"], retry_job_id);
    assert!(coalesced_queued["runId"].is_null());

    assert!(harness.claim_due(), "retry A should lease");
    let running = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let running_run_id = running[0]["runId"]
        .as_str()
        .expect("running retry run id")
        .to_owned();
    assert_eq!(running[0]["state"], "running");
    assert_eq!(running[0]["jobId"], retry_job_id);

    let coalesced_running = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(coalesced_running["outcome"], "already_running");
    assert_eq!(coalesced_running["jobId"], retry_job_id);
    assert_eq!(coalesced_running["runId"], running_run_id);

    // The running trigger still invalidates A and leaves exactly one queued
    // follow-up. A's interrupted attempt must not publish partial state.
    harness.execute_pending(tree(vec![file_entry("discarded.flp", 301)]));
    let follow_up = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(follow_up[0]["state"], "queued");
    let follow_up_job_id = follow_up[0]["jobId"]
        .as_str()
        .expect("follow-up job id")
        .to_owned();
    assert_ne!(follow_up_job_id, retry_job_id);
    assert!(follow_up[0]["runId"].is_null());

    let baseline = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(baseline["records"].as_array().expect("records").len(), 1);
    assert_eq!(baseline["records"][0]["fileName"], "baseline.flp");
    assert_eq!(baseline["records"][0]["presence"], "present");

    // The follow-up converges on the later authoritative tree.
    harness.clock.advance(1);
    harness.tick(tree(vec![file_entry("final.flp", 302)]));
    let converged = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(converged[0]["state"], "completed");
    assert_eq!(converged[0]["jobId"], follow_up_job_id);
    assert!(
        !converged[0]["runId"]
            .as_str()
            .expect("follow-up run id")
            .is_empty()
    );

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    let records = page["records"].as_array().expect("records");
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["fileName"], "baseline.flp");
    assert_eq!(records[0]["presence"], "missing");
    assert_eq!(records[1]["fileName"], "final.flp");
    assert_eq!(records[1]["presence"], "present");

    let database = harness.database.lock().unwrap();
    assert_eq!(
        database.scan_job(&retry_job_id).expect("retry chain").state,
        ScanJobState::Interrupted
    );
    assert_eq!(
        database
            .scan_job(&newer_job_id)
            .expect("newer history")
            .state,
        ScanJobState::Completed
    );
    assert_eq!(
        database
            .scan_job(&follow_up_job_id)
            .expect("follow-up")
            .state,
        ScanJobState::Completed
    );
}

#[test]
fn retry_running_snapshot_keeps_native_run_id_when_worker_finishes_after_snapshot() {
    let harness = Harness::new("retry-running-snapshot");
    let (runtime, _) = test_runtime();
    let queued = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = queued["jobId"].as_str().expect("job id").to_owned();
    assert!(harness.claim_due(), "scan should lease before retry");

    // The worker is allowed to attempt its terminal write only after the
    // retry handler has acquired the database mutex. It then blocks on that
    // same mutex, so the handler must return the running run id from one
    // coherent snapshot before the worker can finish.
    let (ready_tx, ready_rx) = mpsc::channel();
    let (go_tx, go_rx) = mpsc::channel();
    let (attempting_tx, attempting_rx) = mpsc::channel();
    let (allow_lock_tx, allow_lock_rx) = mpsc::channel();
    let database = harness.database.clone();
    let worker_job_id = job_id.clone();
    let worker = std::thread::spawn(move || {
        ready_tx.send(()).expect("worker ready");
        go_rx.recv().expect("retry acquired database snapshot");
        attempting_tx.send(()).expect("worker lock attempt");
        allow_lock_rx
            .recv()
            .expect("retry read completed before worker lock");
        let mut database = database.lock().unwrap();
        let run = database
            .running_scan_run_for_job(&worker_job_id)
            .expect("running run query")
            .expect("running run");
        database
            .finish_scan_run(
                &run.id,
                &run.session_id,
                &run.lease_token,
                T0_MS + 1,
                fruitboard_storage::ScanRunOutcome::Failed,
            )
            .expect("worker terminal write");
    });
    ready_rx
        .recv_timeout(Duration::from_secs(5))
        .expect("worker ready signal");

    let go_tx = StdArc::new(go_tx);
    let attempting_rx = StdArc::new(std::sync::Mutex::new(attempting_rx));
    let allow_lock_tx = StdArc::new(allow_lock_tx);
    *harness.service.retry_snapshot_hook.lock().unwrap() = Some(StdArc::new({
        let go_tx = go_tx.clone();
        let attempting_rx = attempting_rx.clone();
        let allow_lock_tx = allow_lock_tx.clone();
        move || {
            go_tx.send(()).expect("start worker lock attempt");
            attempting_rx
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .expect("worker attempted lock");
            allow_lock_tx.send(()).expect("allow worker after snapshot");
        }
    }));

    let response = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&job_id),
    ));
    assert_eq!(response["outcome"], "already_running");
    let run_id = response["runId"]
        .as_str()
        .expect("native already_running run id");
    assert!(!run_id.is_empty());

    worker.join().expect("join deterministic worker");
    *harness.service.retry_snapshot_hook.lock().unwrap() = None;
    let database = harness.database.lock().unwrap();
    assert_eq!(
        database.scan_job(&job_id).expect("finished job").state,
        fruitboard_storage::ScanJobState::Failed
    );
    assert_eq!(
        database.scan_run(run_id).expect("returned run").state,
        fruitboard_storage::ScanRunState::Failed
    );
}

#[test]
fn cancelling_older_active_retry_preserves_newer_history_and_library_data() {
    let harness = Harness::new("cancel-active-older-retry");
    let (runtime, _) = test_runtime();

    let first = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let retry_job_id = first["jobId"].as_str().expect("first job id").to_owned();
    harness.tick_port(FakePort::offline(tree(vec![file_entry("old.flp", 401)])));
    let failed_status = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let failed_run_id = failed_status[0]["runId"]
        .as_str()
        .expect("failed run id")
        .to_owned();

    harness.clock.advance(1);
    let newer = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let newer_job_id = newer["jobId"].as_str().expect("newer job id").to_owned();
    harness.tick(tree(vec![file_entry("committed.flp", 402)]));

    ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&retry_job_id),
    ));
    let active = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(active[0]["state"], "queued");
    assert_eq!(active[0]["jobId"], retry_job_id);

    let cancelled = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&retry_job_id),
    ));
    assert_eq!(cancelled["outcome"], "cancelled");
    assert_eq!(cancelled["jobId"], retry_job_id);
    assert_eq!(cancelled["runId"], failed_run_id);

    // With no active job left, deterministic terminal fallback returns newer B;
    // cancellation still changed only the explicitly requested A chain.
    let status = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(status[0]["state"], "completed");
    assert_eq!(status[0]["jobId"], newer_job_id);
    assert_eq!(status[0]["retryAvailable"], false);

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 1);
    assert_eq!(page["records"][0]["fileName"], "committed.flp");
    assert_eq!(page["records"][0]["presence"], "present");

    // Explicit Retry is a new user-requested scan after cancellation. It
    // preserves the cancelled history row but starts a distinct chain, just
    // like Scan now, instead of reviving or rejecting the old job.
    let fresh_retry = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&retry_job_id),
    ));
    assert_ne!(fresh_retry["jobId"], retry_job_id);
    assert_ne!(fresh_retry["jobId"], newer_job_id);
    assert_eq!(fresh_retry["outcome"], "queued");
    assert!(fresh_retry["runId"].is_null());

    // The successor can publish normally without changing the newer terminal
    // history's committed Library result.
    harness.tick(tree(vec![file_entry("committed.flp", 402)]));
    let after_retry = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(after_retry["records"], page["records"]);

    let database = harness.database.lock().unwrap();
    assert_eq!(
        database
            .scan_job(&retry_job_id)
            .expect("cancelled retry")
            .state,
        ScanJobState::Cancelled
    );
    assert_eq!(
        database
            .scan_job(&newer_job_id)
            .expect("newer history")
            .state,
        ScanJobState::Completed
    );
}

#[test]
fn terminal_fallback_is_deterministic_for_equal_timestamps_and_multiple_roots() {
    let harness = Harness::new("equal-timestamps-multiple-roots");
    let (runtime, _) = test_runtime();
    let other_root = harness.add_root("Other", r"C:\synthetic-other");
    let idle_root = harness.add_root("Idle", r"C:\synthetic-idle");

    let first = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let first_job_id = first["jobId"].as_str().expect("first job id").to_owned();
    harness.tick(tree(vec![file_entry("first.flp", 501)]));

    // The fake clock is unchanged, so both terminal jobs have the same
    // created_at_ms. The job id is the deterministic tie-breaker.
    let second = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let second_job_id = second["jobId"].as_str().expect("second job id").to_owned();
    assert_ne!(second_job_id, first_job_id);
    harness.tick(tree(vec![file_entry("second.flp", 502)]));

    let other = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&other_root),
    ));
    let other_job_id = other["jobId"].as_str().expect("other job id").to_owned();
    harness.tick(tree(vec![file_entry("other.flp", 503)]));

    let database = harness.database.lock().unwrap();
    let root_jobs = database
        .list_scan_jobs()
        .expect("jobs")
        .into_iter()
        .filter(|job| job.scan_root_id == harness.root_id)
        .collect::<Vec<_>>();
    assert_eq!(root_jobs.len(), 2);
    assert_eq!(root_jobs[0].created_at_ms, root_jobs[1].created_at_ms);
    let expected_latest = root_jobs
        .iter()
        .max_by(|left, right| {
            left.created_at_ms
                .cmp(&right.created_at_ms)
                .then_with(|| left.id.cmp(&right.id))
        })
        .expect("latest terminal job")
        .id
        .clone();
    drop(database);

    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let root_status = statuses
        .as_array()
        .expect("statuses")
        .iter()
        .find(|status| status["root"]["id"] == harness.root_id)
        .expect("main root status");
    assert_eq!(root_status["state"], "completed");
    assert_eq!(root_status["jobId"], expected_latest);
    let other_status = statuses
        .as_array()
        .expect("statuses")
        .iter()
        .find(|status| status["root"]["id"] == other_root)
        .expect("other root status");
    assert_eq!(other_status["state"], "completed");
    assert_eq!(other_status["jobId"], other_job_id);
    let idle_status = statuses
        .as_array()
        .expect("statuses")
        .iter()
        .find(|status| status["root"]["id"] == idle_root)
        .expect("idle root status");
    assert_eq!(idle_status["state"], "idle");
    assert!(idle_status["jobId"].is_null());
}

#[test]
fn queued_retry_status_stays_valid_while_another_root_is_running() {
    let harness = Harness::new("queued-retry-status");
    let (runtime, _) = test_runtime();

    let failed = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let failed_job_id = failed["jobId"].as_str().expect("failed job id").to_owned();
    harness.tick_port(FakePort::offline(tree(vec![file_entry("a.flp", 101)])));
    let failed_statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let failed_status = failed_statuses
        .as_array()
        .expect("status list")
        .iter()
        .find(|status| status["root"]["id"] == harness.root_id)
        .expect("failed root status");
    let failed_run_id = failed_status["runId"]
        .as_str()
        .expect("failed run id")
        .to_owned();
    assert_eq!(failed_status["state"], "failed");
    assert_eq!(failed_status["retryAvailable"], true);

    // Claim a different root first and park its real worker in filesystem I/O.
    // The retry below must remain queued, and the status command must still
    // serialize a client-readable list for both roots.
    let other_root = harness.add_root("Other", r"C:\synthetic-other");
    let other = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&other_root),
    ));
    let other_job_id = other["jobId"].as_str().expect("other job id").to_owned();
    assert!(
        harness.claim_due(),
        "other root should claim the worker slot"
    );
    let running_statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let running_status = running_statuses
        .as_array()
        .expect("status list")
        .iter()
        .find(|status| status["root"]["id"] == other_root)
        .expect("running root status");
    let running_run_id = running_status["runId"]
        .as_str()
        .expect("running run id")
        .to_owned();
    assert_eq!(running_status["state"], "running");
    assert_eq!(running_status["jobId"], other_job_id);

    let (gate, entered_rx, release_tx) = blocking_gate();
    let host = harness.host();
    let database = harness.database.clone();
    let handle = std::thread::spawn(move || {
        let mut port = BlockingPort::new(tree(vec![file_entry("p001.flp", 201)]), gate);
        host.execute_pending(&database, &mut port)
    });
    entered_rx.recv().expect("other root worker is held");

    let retried = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&failed_job_id),
    ));
    assert_eq!(retried["outcome"], "queued");
    assert_eq!(retried["jobId"], failed_job_id);
    assert!(retried["runId"].is_null());

    let queued_statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let statuses = queued_statuses.as_array().expect("multi-root status list");
    let queued_status = statuses
        .iter()
        .find(|status| status["root"]["id"] == harness.root_id)
        .expect("queued retry status");
    let held_status = statuses
        .iter()
        .find(|status| status["root"]["id"] == other_root)
        .expect("held root status");
    assert_eq!(queued_status["state"], "queued");
    assert_eq!(queued_status["jobId"], failed_job_id);
    assert!(queued_status["runId"].is_null());
    assert_eq!(queued_status["retryAvailable"], false);
    assert_eq!(held_status["state"], "running");
    assert_eq!(held_status["runId"], running_run_id);

    release_tx.send(()).expect("release other root worker");
    assert!(handle.join().expect("join other root worker"));
    let completed_other = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let completed_other_status = completed_other
        .as_array()
        .expect("status list")
        .iter()
        .find(|status| status["root"]["id"] == other_root)
        .expect("completed other root status");
    assert_eq!(completed_other_status["state"], "completed");
    assert_eq!(completed_other_status["runId"], running_run_id);

    assert!(harness.claim_due(), "the queued retry should now lease");
    let leased_retry = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let leased_retry_status = leased_retry
        .as_array()
        .expect("status list")
        .iter()
        .find(|status| status["root"]["id"] == harness.root_id)
        .expect("leased retry status");
    let new_run_id = leased_retry_status["runId"]
        .as_str()
        .expect("new retry run id")
        .to_owned();
    assert_eq!(leased_retry_status["state"], "running");
    assert_eq!(leased_retry_status["jobId"], failed_job_id);
    assert_ne!(new_run_id, failed_run_id);

    harness.execute_pending(tree(vec![file_entry("a.flp", 101)]));
    let completed_retry = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    let completed_retry_status = completed_retry
        .as_array()
        .expect("status list")
        .iter()
        .find(|status| status["root"]["id"] == harness.root_id)
        .expect("completed retry status");
    assert_eq!(completed_retry_status["state"], "completed");
    assert_eq!(completed_retry_status["runId"], new_run_id);
    assert_eq!(completed_retry_status["retryAvailable"], false);

    let database = harness.database.lock().unwrap();
    let retried_job = database.scan_job(&failed_job_id).expect("retried job");
    assert_eq!(retried_job.state, ScanJobState::Completed);
    assert_eq!(
        retried_job.attempt, 2,
        "manual retry keeps the chain budget"
    );
    let runs = database
        .list_scan_runs()
        .expect("durable runs")
        .into_iter()
        .filter(|run| run.scan_job_id == failed_job_id)
        .collect::<Vec<_>>();
    assert_eq!(runs.len(), 2);
    assert!(runs.iter().any(|run| run.id == failed_run_id));
    assert!(runs.iter().any(|run| run.id == new_run_id));
    assert_eq!(
        database
            .scan_run(&failed_run_id)
            .expect("historical failed run")
            .state,
        fruitboard_storage::ScanRunState::Failed
    );
}

#[test]
fn shared_worker_persists_resource_limit_and_status_without_publishing() {
    let mut worker_config = WorkerConfig::default();
    worker_config.enumeration_limits.max_observations = 2;
    let harness = Harness::with_config("shared-resource-limit", worker_config);
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(many_files(2)));
    let committed_before = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(
        committed_before["records"]
            .as_array()
            .expect("records")
            .len(),
        2
    );

    let started = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = started["jobId"].as_str().expect("job id").to_owned();
    harness.tick(tree(many_files(3)));

    let status = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(status[0]["state"], "failed");
    assert_eq!(status[0]["errorCode"], "resource_limit");
    assert_eq!(status[0]["retryAvailable"], true);
    let run_id = status[0]["runId"].as_str().expect("run id");
    let database = harness.database.lock().unwrap();
    assert_eq!(
        database
            .scan_run(run_id)
            .expect("failed run")
            .error_code
            .as_deref(),
        Some("resource_limit")
    );
    assert_eq!(
        database
            .scan_job(&job_id)
            .expect("failed job")
            .last_error_code
            .as_deref(),
        Some("resource_limit")
    );
    drop(database);

    let committed_after = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(
        committed_after, committed_before,
        "a resource-limited shared run cannot publish a partial snapshot"
    );
}

#[test]
fn restart_marks_interrupted_work_and_resumes_it_through_recovery() {
    let mut harness = Harness::new("restart-recovery");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();
    harness.claim_due();
    let run_id = {
        let database = harness.database.lock().unwrap();
        database
            .list_scan_runs()
            .expect("runs")
            .iter()
            .find(|run| run.scan_job_id == job_id)
            .expect("leased run")
            .id
            .clone()
    };

    // "Crash" and restart: a fresh session fences the prior running lease as
    // interrupted and resumes the same job with its persisted attempt budget.
    harness.restart();

    {
        let database = harness.database.lock().unwrap();
        let run = database.scan_run(&run_id).expect("run");
        assert_eq!(run.state, fruitboard_storage::ScanRunState::Interrupted);
        assert_eq!(run.error_code.as_deref(), Some("restart"));
        let job = database.scan_job(&job_id).expect("job");
        assert_eq!(job.state, ScanJobState::Queued);
        assert_eq!(job.attempt, 1, "the retry-chain budget survives restart");
    }

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "queued");
    assert_eq!(data[0]["jobId"], job_id);
    assert!(data[0]["runId"].is_null());
    assert_eq!(data[0]["retryAvailable"], false);

    harness.clock.advance(1_300);
    assert_eq!(data[0]["lastFinishedAttempt"]["state"], "interrupted");
    assert_eq!(data[0]["lastFinishedAttempt"]["jobId"], job_id);
    assert_eq!(data[0]["lastFinishedAttempt"]["runId"], run_id);
    assert_eq!(data[0]["lastFinishedAttempt"]["errorCode"], "conflict");
    assert!(data[0]["lastFinishedAttempt"]["finishedAt"].is_string());
    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["lastFinishedAttempt"]["state"], "completed");
    assert_eq!(data[0]["lastFinishedAttempt"]["runId"], data[0]["runId"]);
    assert!(
        data[0]["runId"].as_str().expect("run id") != run_id,
        "the recovery allocated a fresh run for the resumed attempt"
    );
    {
        // The interrupted run keeps its durable identity and outcome.
        let database = harness.database.lock().unwrap();
        let run = database.scan_run(&run_id).expect("run");
        assert_eq!(run.state, fruitboard_storage::ScanRunState::Interrupted);
        assert_eq!(
            run.outcome,
            Some(fruitboard_storage::ScanRunOutcome::Interrupted)
        );
    }
}

#[test]
fn library_pages_are_snapshot_fenced_against_publication() {
    let harness = Harness::new("page-fencing");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 1, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 1);
    assert_eq!(page["records"][0]["fileName"], "a.flp");
    let snapshot_one = page["snapshotId"].as_str().expect("snapshot id").to_owned();
    let cursor = page["nextCursor"].as_str().expect("next cursor").to_owned();

    // A second publication replaces the committed snapshot.
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
        file_entry("c.flp", 103),
    ]));

    assert_eq!(
        error_code(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(&harness.root_id, 1, Some(&cursor), None),
        )),
        "stale_cursor"
    );
    assert_eq!(
        error_code(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(&harness.root_id, 1, None, Some(&snapshot_one)),
        )),
        "stale_cursor"
    );

    // A fresh pagination reads the new snapshot completely and stably.
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 2, None, None),
    ));
    let snapshot_two = page["snapshotId"].as_str().expect("snapshot id").to_owned();
    assert_ne!(snapshot_two, snapshot_one);
    assert_eq!(page["records"].as_array().expect("records").len(), 2);
    let cursor = page["nextCursor"].as_str().expect("next cursor").to_owned();
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 2, Some(&cursor), None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 1);
    assert_eq!(page["records"][0]["fileName"], "c.flp");
    assert!(page["nextCursor"].is_null());
}

#[test]
fn library_note_search_validates_queries_and_invalidates_filtered_cursors() {
    let harness = Harness::new("note-search-cursor");
    let (runtime, logs) = test_runtime();
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));
    let unfiltered = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 2, None, None),
    ));
    {
        let mut database = harness.database.lock().unwrap();
        for record in unfiltered["records"].as_array().unwrap() {
            database
                .set_project_note(
                    record["projectFileId"].as_str().unwrap(),
                    "privatequerymarker",
                    "**private-note-marker**",
                    0,
                    T0_MS,
                )
                .unwrap();
        }
    }
    let read = |filters: Value, cursor: Option<&str>| {
        handle_get_library_page(
            &runtime,
            &harness.service,
            Some(json!({
                "schemaVersion": 1,
                "rootId": harness.root_id,
                "limit": 1,
                "cursor": cursor,
                "view": {"search": "", "sort": "path", "filters": filters},
            })),
        )
    };
    let search = json!({"noteSearch": "privatequerymarker"});
    let first = ok_data(read(search.clone(), None));
    assert_eq!(first["records"][0]["fileName"], "a.flp");
    assert!(!first.to_string().contains("privatequerymarker"));
    assert!(!first.to_string().contains("private-note-marker"));
    let cursor = first["nextCursor"].as_str().unwrap();
    assert_eq!(
        ok_data(read(search.clone(), Some(cursor)))["records"][0]["fileName"],
        "b.flp"
    );
    assert_eq!(
        error_code(read(json!({"noteSearch": "other"}), Some(cursor))),
        "invalid_cursor"
    );
    for filters in [
        json!({"noteSearch": "privatequerymarker\u{0000}"}),
        json!({"noteSearch": "楽".repeat(161)}),
        json!({"noteSearch": false}),
        json!({"noteSearch": "", "unknown": ""}),
    ] {
        let error = serde_json::to_value(read(filters, None)).unwrap();
        assert_eq!(error["error"]["code"], "invalid_request");
        assert!(!error.to_string().contains("privatequerymarker"));
    }

    harness
        .database
        .lock()
        .unwrap()
        .set_project_note(
            first["records"][0]["projectFileId"].as_str().unwrap(),
            "Changed title",
            "",
            1,
            T0_MS + 1,
        )
        .unwrap();
    assert_eq!(
        error_code(read(search.clone(), Some(cursor))),
        "stale_cursor"
    );
    let restarted = ok_data(read(search, None));
    assert_eq!(restarted["records"][0]["fileName"], "b.flp");
    assert!(restarted["nextCursor"].is_null());
    let events = format!("{:?}", logs.events());
    assert!(!events.contains("privatequerymarker"));
    assert!(!events.contains("private-note-marker"));
}

#[test]
fn library_page_malformed_view_is_invalid_request_before_storage() {
    let harness = Harness::new("library-malformed-view");
    let (runtime, logs) = test_runtime();
    let request = |root_id: &str, view: Value| {
        Some(json!({
            "schemaVersion": 1,
            "rootId": root_id,
            "limit": 10,
            "cursor": null,
            "snapshotId": null,
            "view": view,
        }))
    };
    for view in [
        json!({"search": "a".repeat(161), "sort": "path"}),
        json!({"search": "bad\u{0000}query", "sort": "path"}),
        json!({"search": "", "sort": "path", "createdFrom": "2026-1-1"}),
        json!({"search": "", "sort": "path", "createdTo": "2026/01/01"}),
        json!({"search": "", "sort": "path", "filters": {"query": "name:"}}),
        json!({"search": "", "sort": "path", "filters": {"query": "unknown:value"}}),
    ] {
        let response = serde_json::to_value(handle_get_library_page(
            &runtime,
            &harness.service,
            request(&harness.root_id, view.clone()),
        ))
        .unwrap();
        assert_eq!(
            response["error"]["code"], "invalid_request",
            "malformed view must fail as invalid_request: {view}"
        );
        assert_eq!(response["error"]["message"], "The request was not valid.");
        assert!(!response.to_string().contains("bad"));
    }
    // Malformed request validation precedes root lookup and storage access.
    for view in [
        json!({"search": "", "sort": "path", "filters": {"query": "name:"}}),
        json!({"search": "a".repeat(161), "sort": "path"}),
    ] {
        let response = handle_get_library_page(
            &runtime,
            &harness.service,
            request("missing-root", view.clone()),
        );
        assert_eq!(
            error_code(response),
            "invalid_request",
            "malformed view must not become unknown_root: {view}"
        );
    }
    let events = format!("{:?}", logs.events());
    assert!(!events.contains("bad"));
    assert!(!events.contains("name:"));
}

#[test]
fn library_page_rejects_invalid_or_unbounded_filters_before_storage() {
    let harness = Harness::new("library-filter-boundaries");
    let (runtime, logs) = test_runtime();
    let request = |root_id: &str, view: Value| {
        Some(json!({
            "schemaVersion": 1,
            "rootId": root_id,
            "limit": 10,
            "cursor": null,
            "snapshotId": null,
            "view": view,
        }))
    };
    let valid = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        request(
            &harness.root_id,
            json!({
                "search": "song",
                "sort": "path",
                "filters": {
                    "search": "song",
                    "noteSearch": "mix",
                    "query": "priority:none",
                    "presence": "present",
                    "stageId": "ws_idea",
                    "rating": 5,
                    "priority": "high",
                    "disposition": "normal",
                    "tagMode": "or",
                    "albumMode": "and",
                    "genreMode": "and",
                    "tags": ["Demo"],
                    "albums": [],
                    "genres": []
                }
            }),
        ),
    ));
    assert!(valid["records"].as_array().expect("records").is_empty());

    let invalid_filters = [
        json!({"priority": "urgent"}),
        json!({"presence": "maybe"}),
        json!({"rating": 99}),
        json!({"disposition": "done"}),
        json!({"tagMode": "xor", "tags": ["Demo"]}),
        json!({"albumMode": "xor"}),
        json!({"genreMode": "xor"}),
        json!({"tags": [""]}),
        json!({"tags": [" \nDemo\t "]}),
        json!({"tags": ["bad\u{202e}tag"]}),
        json!({"tags": [format!("{}Demo", " ".repeat(MAX_LIBRARY_TAG_UTF16 + 1))]}),
        json!({"tags": ["😀".repeat(21)]}),
        json!({"tags": (0..65).map(|index| format!("tag-{index}")).collect::<Vec<_>>()}),
        json!({"albums": [""]}),
        json!({"albums": ["\tAlbum\n"]}),
        json!({"albums": [format!("{}Album", " ".repeat(MAX_LIBRARY_FILTER_SEARCH_CHARS + 1))]}),
        json!({"albums": (0..65).map(|index| format!("album-{index}")).collect::<Vec<_>>()}),
        json!({"genres": ["\rGenre\t"]}),
        json!({"genres": [format!("Genre{}", " ".repeat(MAX_LIBRARY_FILTER_SEARCH_CHARS + 1))]}),
        json!({"genres": (0..65).map(|index| format!("genre-{index}")).collect::<Vec<_>>()}),
        json!({"stageId": "ws\nidea"}),
        json!({"search": "x".repeat(161)}),
        json!({"search": "private-filter-marker\n"}),
        json!({"search": "private-filter-marker\u{2028}"}),
        json!({"noteSearch": "private-filter-marker\u{2028}"}),
        json!({"query": "x".repeat(513)}),
        json!({"query": "name:a ".repeat(33)}),
        json!({"query": "name:private-filter-marker\u{2028}"}),
    ];
    for filters in invalid_filters {
        let view = json!({"search": "", "sort": "path", "filters": filters});
        let response = serde_json::to_value(handle_get_library_page(
            &runtime,
            &harness.service,
            request(&harness.root_id, view.clone()),
        ))
        .unwrap();
        assert_eq!(response["status"], "error", "{view}");
        assert_eq!(
            response["error"]["code"], "invalid_request",
            "malformed filters must fail as invalid_request: {view}"
        );
    }
    for view in [
        json!({"search": "private-filter-marker\u{2028}", "sort": "path"}),
        json!({"search": "", "sort": "path", "filters": {"priority": "urgent"}}),
    ] {
        let response = handle_get_library_page(
            &runtime,
            &harness.service,
            request("missing-root", view.clone()),
        );
        assert_eq!(
            error_code(response),
            "invalid_request",
            "malformed view must not become unknown_root: {view}"
        );
    }
    for root_id in ["missing root".to_owned(), "r".repeat(129)] {
        let response = handle_get_library_page(
            &runtime,
            &harness.service,
            request(&root_id, json!({"search": "", "sort": "path"})),
        );
        assert_eq!(
            error_code(response),
            "invalid_request",
            "malformed root id must not reach root lookup"
        );
    }
    let events = format!("{:?}", logs.events());
    assert!(!events.contains("private-filter-marker"));
}

#[test]
fn malformed_and_wrong_root_cursors_return_typed_invalid_cursor() {
    let harness = Harness::new("invalid-cursors");
    let (runtime, _) = test_runtime();
    let other_root = harness.add_root("Other", r"C:\synthetic-other");

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&other_root),
    ));
    harness.tick(tree(vec![
        file_entry("x.flp", 201),
        file_entry("y.flp", 202),
    ]));
    let other_page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&other_root, 1, None, None),
    ));
    let other_cursor = other_page["nextCursor"]
        .as_str()
        .expect("cursor")
        .to_owned();

    for (label, request) in [
        (
            "garbage",
            page_request(&harness.root_id, 10, Some("not-a-token"), None),
        ),
        (
            "truncated json",
            page_request(&harness.root_id, 10, Some("{\"v\":1,\"rootId\":"), None),
        ),
        (
            "wrong version",
            page_request(
                &harness.root_id,
                10,
                Some(
                    "{\"v\":9,\"rootId\":\"x\",\"snapshot\":null,\"locatorKey\":\"k\",\"locationId\":\"l\"}",
                ),
                None,
            ),
        ),
        (
            "wrong root",
            page_request(&harness.root_id, 10, Some(&other_cursor), None),
        ),
        (
            "bad snapshot token",
            page_request(
                &harness.root_id,
                10,
                None,
                Some(
                    "{\"v\":1,\"lastSuccessfulRunId\":\"r\",\"lastSuccessfulGeneration\":\"01\",\"lastSuccessfulAtMs\":\"0\"}",
                ),
            ),
        ),
    ] {
        assert_eq!(
            error_code(handle_get_library_page(&runtime, &harness.service, request)),
            "invalid_cursor",
            "{label}"
        );
    }

    // Unknown root pages surface not_found.
    assert_eq!(
        error_code(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request("missing-root", 10, None, None),
        )),
        "not_found"
    );
}

#[test]
fn scan_now_coalesces_and_rejects_unknown_and_disabled_roots() {
    let harness = Harness::new("coalescing");
    let (runtime, _) = test_runtime();

    let first = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = first["jobId"].as_str().expect("job id").to_owned();
    assert_eq!(first["outcome"], "queued");

    let second = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(second["outcome"], "already_queued");
    assert_eq!(second["jobId"], job_id);

    harness.claim_due();
    let third = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(third["outcome"], "already_running");
    assert_eq!(third["jobId"], job_id);
    assert!(!third["runId"].as_str().expect("run id").is_empty());

    // The trigger during traversal invalidates the attempt and schedules one
    // deduplicated follow-up, which the statuses surface as queued.
    harness.execute_pending(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "queued");
    assert!(!data[0]["jobId"].as_str().expect("job id").is_empty());

    assert_eq!(
        error_code(handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request("missing-root")
        )),
        "not_found"
    );

    let disabled_root = harness.add_root("Disabled", r"C:\synthetic-disabled");
    harness.set_root_enabled(&disabled_root, false);
    assert_eq!(
        error_code(handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request(&disabled_root)
        )),
        "conflict"
    );
}

#[test]
fn changes_during_a_scan_converge_on_the_authoritative_follow_up() {
    // Deterministic convergence proof with no wall-clock sleeps. The
    // claim/execute split is the barrier: the second trigger lands while the
    // first attempt is durably running, the first attempt becomes
    // interrupted without publishing, and the deduplicated follow-up carries
    // the later filesystem state to a full authoritative publication.
    let harness = Harness::new("converge-follow-up");
    let (runtime, _) = test_runtime();

    // Seed one committed baseline: a.flp is present.
    let seed = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let seed_job_id = seed["jobId"].as_str().expect("seed job id").to_owned();
    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], seed_job_id);
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 1);
    assert_eq!(page["records"][0]["fileName"], "a.flp");
    assert_eq!(page["records"][0]["presence"], "present");

    // Start the next scan and hold it durably running.
    harness.clock.advance(1);
    let started = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let running_job_id = started["jobId"].as_str().expect("job id").to_owned();
    assert_ne!(running_job_id, seed_job_id);
    harness.claim_due();
    // A change arriving during traversal is a second trigger while running.
    let retrigger = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(retrigger["outcome"], "already_running");
    assert_eq!(retrigger["jobId"], running_job_id);

    // The running attempt is invalidated and schedules exactly one
    // deduplicated follow-up. Nothing publishes yet, so the committed view
    // still shows a.flp present: triggers alone never decide presence.
    harness.execute_pending(tree(vec![file_entry("a.flp", 101)]));
    let follow_up_id = {
        let database = harness.database.lock().unwrap();
        let running = database.scan_job(&running_job_id).expect("running job");
        assert_eq!(running.state, ScanJobState::Interrupted);
        let jobs = database.list_scan_jobs().expect("jobs");
        assert_eq!(jobs.len(), 3, "seed + interrupted + one follow-up");
        let follow_up = jobs
            .iter()
            .find(|job| job.state == ScanJobState::Queued)
            .expect("one queued follow-up");
        assert_ne!(follow_up.id, running_job_id);
        follow_up.id.clone()
    };
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "queued");
    assert_eq!(data[0]["jobId"], follow_up_id);
    assert!(data[0]["runId"].is_null());
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 1);
    assert_eq!(page["records"][0]["fileName"], "a.flp");
    assert_eq!(page["records"][0]["presence"], "present");

    // The follow-up converges on the later state: a.flp was removed and
    // b.flp was added while the first attempt ran. The authoritative
    // full-root reconciliation marks the unobserved location missing and
    // publishes the added one, rather than deleting history.
    harness.clock.advance(1);
    harness.tick(tree(vec![file_entry("b.flp", 202)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], follow_up_id);
    assert!(!data[0]["runId"].as_str().expect("run id").is_empty());
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    let records = page["records"].as_array().expect("records");
    assert_eq!(records.len(), 2, "removed row retained as missing");
    assert_eq!(records[0]["fileName"], "a.flp");
    assert_eq!(records[0]["presence"], "missing");
    assert_eq!(records[1]["fileName"], "b.flp");
    assert_eq!(records[1]["presence"], "present");
    {
        let database = harness.database.lock().unwrap();
        let follow_up = database.scan_job(&follow_up_id).expect("follow-up job");
        assert_eq!(follow_up.state, ScanJobState::Completed);
    }
}

#[test]
fn disabled_failed_roots_do_not_offer_or_start_recovery() {
    let harness = Harness::new("disabled-failed-recovery");
    let (runtime, _) = test_runtime();
    let started = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = started["jobId"].as_str().expect("job id").to_owned();
    harness.tick_port(FakePort::offline(tree(vec![file_entry("a.flp", 101)])));
    harness.set_root_enabled(&harness.root_id, false);

    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(statuses[0]["state"], "failed");
    assert_eq!(statuses[0]["retryAvailable"], false);
    assert_eq!(statuses[0]["root"]["enabled"], false);

    assert_eq!(
        error_code(handle_retry_scan(
            &runtime,
            &harness.service,
            retry_request(&job_id),
        )),
        "conflict"
    );
    assert_eq!(
        error_code(handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request(&harness.root_id),
        )),
        "conflict"
    );
    let database = harness.database.lock().unwrap();
    let job = database.scan_job(&job_id).expect("failed job");
    assert_eq!(job.state, ScanJobState::Failed);
    assert_eq!(job.attempt, 1);
}

#[test]
fn scan_control_commands_reject_empty_ids_as_invalid_request() {
    let harness = Harness::new("scan-empty-ids");
    let (runtime, logs) = test_runtime();

    let responses = [
        serde_json::to_value(handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request(""),
        ))
        .unwrap(),
        serde_json::to_value(handle_cancel_scan(
            &runtime,
            &harness.service,
            cancel_request(""),
        ))
        .unwrap(),
        serde_json::to_value(handle_retry_scan(
            &runtime,
            &harness.service,
            retry_request(""),
        ))
        .unwrap(),
    ];
    for response in responses {
        assert_eq!(response["status"], "error", "{response}");
        assert_eq!(response["error"]["code"], "invalid_request", "{response}");
        assert_eq!(response["error"]["message"], "The request was not valid.");
    }
    assert_eq!(logs.events().len(), 3);
    assert!(logs.events().iter().all(|event| {
        event.kind == crate::foundation::logging::LogEventKind::Rejected
            && event.error_code == Some(ErrorCode::InvalidRequest)
    }));
    let database = harness.database.lock().unwrap();
    assert!(database.list_scan_jobs().unwrap().is_empty());
}

#[test]
fn scan_commands_reject_non_opaque_ids_and_oversized_requests_before_storage() {
    let harness = Harness::new("scan-request-boundaries");
    let (runtime, _) = test_runtime();

    let malformed_ids = [
        "../root".to_owned(),
        "root/path".to_owned(),
        "root\u{202e}id".to_owned(),
        "root\u{0000}id".to_owned(),
        "a".repeat(129),
    ];
    for id in &malformed_ids {
        let responses = [
            serde_json::to_value(handle_scan_now(
                &runtime,
                &harness.service,
                scan_now_request(id),
            ))
            .unwrap(),
            serde_json::to_value(handle_cancel_scan(
                &runtime,
                &harness.service,
                cancel_request(id),
            ))
            .unwrap(),
            serde_json::to_value(handle_retry_scan(
                &runtime,
                &harness.service,
                retry_request(id),
            ))
            .unwrap(),
            serde_json::to_value(handle_get_library_page(
                &runtime,
                &harness.service,
                page_request(id, 10, None, None),
            ))
            .unwrap(),
        ];
        for response in responses {
            assert_eq!(
                response["error"]["code"], "invalid_request",
                "malformed id must fail closed: {id:?}: {response}"
            );
            assert_eq!(response["error"]["message"], "The request was not valid.");
            assert!(!response.to_string().contains(id.as_str()));
        }
    }

    // The maximum accepted opaque id length still reaches the storage lookup.
    let max_length = "a".repeat(128);
    assert_eq!(
        error_code(handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request(&max_length),
        )),
        "not_found"
    );
    assert_eq!(
        error_code(handle_cancel_scan(
            &runtime,
            &harness.service,
            cancel_request(&max_length),
        )),
        "not_found"
    );
    assert_eq!(
        error_code(handle_retry_scan(
            &runtime,
            &harness.service,
            retry_request(&max_length),
        )),
        "not_found"
    );
    assert_eq!(
        error_code(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(&max_length, 10, None, None),
        )),
        "not_found"
    );

    // A library page request that serializes beyond the bounded request cap
    // fails before decoding the view or touching storage.
    let huge_query = "a".repeat(200_000);
    let response = serde_json::to_value(handle_get_library_page(
        &runtime,
        &harness.service,
        Some(json!({
            "schemaVersion": 1,
            "rootId": harness.root_id,
            "limit": 10,
            "cursor": null,
            "snapshotId": null,
            "view": {"search": "", "sort": "path", "filters": {"query": huge_query}},
        })),
    ))
    .unwrap();
    assert_eq!(response["error"]["code"], "invalid_request", "{response}");
    assert_eq!(response["error"]["message"], "The request was not valid.");
    assert!(!response.to_string().contains("aaaa"));
    let database = harness.database.lock().unwrap();
    assert!(database.list_scan_jobs().unwrap().is_empty());
}

#[test]
fn completed_chains_reject_retry_and_missing_jobs_are_not_found() {
    let harness = Harness::new("terminal-jobs");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();
    harness.tick(tree(vec![file_entry("a.flp", 101)]));

    assert_eq!(
        error_code(handle_retry_scan(
            &runtime,
            &harness.service,
            retry_request(&job_id)
        )),
        "conflict",
        "completed chains are never revived"
    );
    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(data["outcome"], "already_completed");
    assert_eq!(
        error_code(handle_cancel_scan(
            &runtime,
            &harness.service,
            cancel_request("missing-job")
        )),
        "not_found"
    );
    assert_eq!(
        error_code(handle_retry_scan(
            &runtime,
            &harness.service,
            retry_request("missing-job")
        )),
        "not_found"
    );
}

#[test]
fn scan_now_starts_a_fresh_chain_after_cancelled_work() {
    let harness = Harness::new("scan-now-after-cancel");
    let (runtime, _) = test_runtime();

    let first = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let cancelled_job_id = first["jobId"].as_str().expect("job id").to_owned();
    ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&cancelled_job_id),
    ));

    // D2 flag: a cancelled terminal reports no native retry through the
    // status API; recovery is an explicit fresh scan, never a revival.
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "cancelled");
    assert_eq!(data[0]["jobId"], cancelled_job_id);
    assert_eq!(data[0]["retryAvailable"], false);

    harness.clock.advance(1);
    let second = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let fresh_job_id = second["jobId"].as_str().expect("fresh job id");
    assert_ne!(fresh_job_id, cancelled_job_id);
    assert_eq!(second["outcome"], "queued");
    assert!(second["runId"].is_null());

    let database = harness.database.lock().unwrap();
    let cancelled = database.scan_job(&cancelled_job_id).expect("cancelled job");
    let fresh = database.scan_job(fresh_job_id).expect("fresh job");
    assert_eq!(cancelled.state, ScanJobState::Cancelled);
    assert_eq!(fresh.state, ScanJobState::Queued);
    assert_eq!(fresh.attempt, 0, "fresh work starts a new chain");
    assert_ne!(cancelled.retry_chain_id, fresh.retry_chain_id);
}

#[test]
fn page_limit_is_clamped_to_the_contract_bound() {
    let harness = Harness::new("limit-clamp");
    let (runtime, _) = test_runtime();
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
        file_entry("c.flp", 103),
    ]));

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 0, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 1);
    assert!(page["nextCursor"].is_string());

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10_000, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 3);
    assert!(page["nextCursor"].is_null());
}

#[test]
fn idle_roots_report_honest_empty_status() {
    let harness = Harness::new("idle-status");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data.as_array().expect("statuses").len(), 1);
    assert_eq!(data[0]["state"], "idle");
    assert!(data[0]["jobId"].is_null());
    assert!(data[0]["runId"].is_null());
    assert_eq!(data[0]["cancellationRequested"], false);
    assert_eq!(data[0]["counters"]["filesObserved"], 0);
    assert!(data[0]["lastSuccessfulScanAt"].is_null());
    assert!(data[0]["lastOutcomeAt"].is_null());
    assert!(data[0]["errorCode"].is_null());

    let data = ok_data(handle_get_scan_console_state(
        &runtime,
        &harness.service,
        Some(json!({ "schemaVersion": 1 })),
    ));
    assert_eq!(data["enabled"], true);
    assert_eq!(data["runtimeAvailable"], true);
}

#[test]
fn newest_terminal_job_keeps_status_when_retention_prunes_its_run() {
    let harness = Harness::new("retained-terminal-without-run");
    let (runtime, _) = test_runtime();

    let older_job = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let older_job_id = older_job["jobId"].as_str().expect("job id").to_owned();
    harness.clock.advance(10);
    harness.tick_port(FakePort::offline(tree(Vec::new())));

    // B is newer than A and also fails, so its job remains the status row
    // unless the older A chain is explicitly retried after B is terminal.
    harness.clock.advance(1);
    let newest_job = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let newest_job_id = newest_job["jobId"].as_str().expect("job id").to_owned();
    assert_ne!(newest_job_id, older_job_id);
    harness.tick_port(FakePort::offline(tree(Vec::new())));

    let retried = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&older_job_id),
    ));
    assert_eq!(retried["jobId"], older_job_id);
    assert_eq!(retried["outcome"], "queued");
    harness.clock.advance(1);
    harness.tick(tree(vec![file_entry("retry.flp", 303)]));

    let retention = harness
        .database
        .lock()
        .unwrap()
        .prune_terminal_scan_history_with_policy(T0_MS + 1_000, 1, 0)
        .expect("prune old terminal run");
    // The keep window preserves A's later successful retry. Both unreferenced
    // failed runs (A's first attempt and B's newer job) fall outside it.
    assert_eq!(retention.runs_pruned, 2);

    let newest_run = harness
        .database
        .lock()
        .unwrap()
        .latest_scan_run_for_job(&newest_job_id)
        .expect("look up retained job run");
    assert!(newest_run.is_none());

    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(statuses[0]["state"], "failed");
    assert_eq!(statuses[0]["jobId"], newest_job_id);
    assert!(statuses[0]["runId"].is_null());
}

#[test]
fn contained_host_panic_rejects_new_work_but_keeps_library_reads_available() {
    let harness = Harness::new("stopped-host-health");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("Saved.flp", 101)]));

    let failed_job = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let failed_job_id = failed_job["jobId"].as_str().expect("job id").to_owned();
    harness.tick_port(FakePort::offline(tree(Vec::new())));

    let host = harness.host();
    host.run_guarded_thread(
        "scan_console_thread",
        DiagnosticCode::ScanConsoleThreadPanicked,
        || panic!("synthetic lifecycle thread failure"),
    );

    let console_state = ok_data(handle_get_scan_console_state(
        &runtime,
        &harness.service,
        Some(json!({ "schemaVersion": 1 })),
    ));
    assert_eq!(console_state["enabled"], true);
    assert_eq!(console_state["runtimeAvailable"], false);

    let statuses = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(statuses[0]["state"], "failed");
    assert_eq!(statuses[0]["jobId"], failed_job_id);
    assert_eq!(statuses[0]["retryAvailable"], true);

    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"][0]["fileName"], "Saved.flp");

    let jobs_before = harness.database.lock().unwrap().list_scan_jobs().unwrap();
    assert_eq!(
        error_code(handle_scan_now(
            &runtime,
            &harness.service,
            scan_now_request(&harness.root_id),
        )),
        "unavailable"
    );
    assert_eq!(
        error_code(handle_retry_scan(
            &runtime,
            &harness.service,
            retry_request(&failed_job_id),
        )),
        "unavailable"
    );
    let jobs_after = harness.database.lock().unwrap().list_scan_jobs().unwrap();
    assert_eq!(jobs_after.len(), jobs_before.len());
    assert!(
        jobs_after
            .iter()
            .all(|job| job.state != ScanJobState::Queued)
    );
}

#[test]
fn rfc3339_formatter_preserves_nanoseconds_and_trims_zeroes() {
    assert_eq!(unix_ns_to_rfc3339(0), "1970-01-01T00:00:00Z");
    assert_eq!(
        unix_ns_to_rfc3339(1_700_000_000_000_000_000),
        "2023-11-14T22:13:20Z"
    );
    assert_eq!(
        unix_ns_to_rfc3339(1_700_000_000_000_000_000 + 123_456_789),
        "2023-11-14T22:13:20.123456789Z"
    );
    assert_eq!(
        unix_ns_to_rfc3339(1_700_000_000_000_000_000 + 500_000_000),
        "2023-11-14T22:13:20.5Z"
    );
    assert_eq!(unix_ns_to_rfc3339(-1), "1969-12-31T23:59:59.999999999Z");
    assert_eq!(
        unix_ns_to_rfc3339(1_709_164_800_000_000_000),
        "2024-02-29T00:00:00Z"
    );
    assert_eq!(
        unix_ms_to_rfc3339(32_503_680_000_000),
        "3000-01-01T00:00:00Z"
    );
    assert_eq!(unix_ms_to_rfc3339(-1), "1969-12-31T23:59:59.999Z");
}

#[test]
fn opaque_tokens_round_trip_and_reject_malformed_input() {
    let snapshot = LibrarySnapshot {
        last_successful_run_id: Some("run-1".to_owned()),
        last_successful_generation: Some(3),
        last_successful_at_ms: Some(1_700_000_000_000),
    };
    let encoded = encode_snapshot_token(&snapshot);
    assert_eq!(decode_snapshot_token(&encoded).expect("decode"), snapshot);
    assert!(decode_snapshot_token("garbage").is_err());
    assert!(decode_snapshot_token("{\"v\":2,\"lastSuccessfulRunId\":null,\"lastSuccessfulGeneration\":null,\"lastSuccessfulAtMs\":null}").is_err());
    assert!(decode_snapshot_token("{\"v\":1,\"lastSuccessfulRunId\":\"r\",\"lastSuccessfulGeneration\":null,\"lastSuccessfulAtMs\":null}").is_err());

    let cursor = LibraryCursor {
        archive_revision: 7,
        archive_scope: fruitboard_storage::ArchiveScope::Active,
        note_search_revision: None,
        note_search_fingerprint: None,
        scan_root_id: "root-1".to_owned(),
        snapshot: snapshot.clone(),
        locator_key: "v1:i:a.flp".to_owned(),
        location_id: "location-1".to_owned(),
    };
    let view = LibraryView::default();
    let encoded = encode_cursor_token(&cursor, &view);
    let other_view = LibraryView {
        search: "loop".into(),
        ..view.clone()
    };
    assert!(decode_cursor_token(&encoded, "root-1", &other_view).is_err());
    assert_eq!(
        decode_cursor_token(&encoded, "root-1", &view).expect("decode"),
        cursor
    );
    assert!(
        decode_cursor_token(&encoded, "root-2", &view).is_err(),
        "wrong root rejected"
    );
    assert!(decode_cursor_token("{\"v\":1,\"rootId\":\"root-1\",\"snapshot\":null,\"locatorKey\":\"\",\"locationId\":\"l\"}", "root-1", &view).is_err());

    let archive_view = LibraryView {
        archive_scope: fruitboard_storage::ArchiveScope::Archived,
        ..view.clone()
    };
    assert!(decode_cursor_token(&encoded, "root-1", &archive_view).is_err());
    let mut legacy: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    legacy.as_object_mut().unwrap().remove("archiveRevision");
    assert_eq!(
        decode_cursor_token(&legacy.to_string(), "root-1", &view)
            .unwrap()
            .archive_revision,
        -1
    );

    assert_eq!(parse_canonical_i64("0"), Ok(0));
    assert_eq!(parse_canonical_i64("42"), Ok(42));
    assert!(parse_canonical_i64("01").is_err());
    assert!(parse_canonical_i64("-1").is_err());
    assert!(parse_canonical_i64("").is_err());
    assert!(parse_canonical_i64("9_223_372_036_854_775_808").is_err());
}

#[test]
fn events_never_leak_paths_or_tokens() {
    let harness = Harness::new("event-privacy");
    let (runtime, _) = test_runtime();
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("private-project.flp", 101)]));

    for event in harness.sink.events() {
        let serialized = serde_json::to_string(&event).expect("event serializes");
        assert!(!serialized.contains("synthetic-root"));
        assert!(!serialized.contains("private-project"));
        assert!(
            event
                .roots
                .iter()
                .all(|root| root.state != ScanExecutionState::Completed
                    || root.counters.files_observed > 0)
        );
    }
}

fn many_files(count: usize) -> Vec<Entry> {
    (1..=count)
        .map(|index| file_entry(&format!("p{index:03}.flp"), 10_000 + index as u128))
        .collect()
}

/// Deterministic gate that parks the worker inside filesystem I/O (no
/// database lock held) so the main thread can prove statuses/pages stay
/// responsive mid-scan without any wall-clock sleeps.
struct BlockingGate {
    entered: Mutex<Option<mpsc::Sender<()>>>,
    release: Mutex<mpsc::Receiver<()>>,
    fired: AtomicBool,
}

struct BlockingPort {
    root: Entry,
    gate: StdArc<BlockingGate>,
}

impl BlockingPort {
    fn new(root: Entry, gate: StdArc<BlockingGate>) -> Self {
        Self { root, gate }
    }
}

struct BlockingCursor {
    directory: Entry,
    prefix: String,
    index: usize,
    gate: StdArc<BlockingGate>,
}

impl BlockingCursor {
    fn display(&self, name: &str) -> String {
        if self.prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{}\\{}", self.prefix, name)
        }
    }

    fn park_once(&self, name: &str) {
        // Park exactly once while metadata for the first observed file is
        // being read, so the worker is deterministically inside traversal
        // while holding no database lock.
        if name == "p001.flp" && !self.gate.fired.swap(true, Ordering::SeqCst) {
            if let Some(sender) = self.gate.entered.lock().unwrap().take() {
                let _ = sender.send(());
            }
            let _ = self.gate.release.lock().unwrap().recv();
        }
    }
}

impl fruitboard_filesystem_enumeration::FilesystemPort for BlockingPort {
    fn inspect_root(&mut self, _root: &std::path::Path) -> Result<RootMetadata, PortError> {
        Ok(RootMetadata {
            metadata: self.root.metadata(),
            qualification: FilesystemQualification::LocalNtfs,
        })
    }

    fn open_root(&mut self, _root: &std::path::Path) -> Result<OpenedDirectory, PortError> {
        Ok(OpenedDirectory {
            metadata: self.root.metadata(),
            case_sensitivity: DirectoryCaseSensitivity::Insensitive,
            cursor: Box::new(BlockingCursor {
                directory: self.root.clone(),
                prefix: String::new(),
                index: 0,
                gate: self.gate.clone(),
            }),
        })
    }
}

impl DirectoryCursor for BlockingCursor {
    fn next_entry(&mut self) -> Result<Option<DirectoryEntry>, PortError> {
        Ok(self.directory.children.get(self.index).map(|child| {
            self.index += 1;
            DirectoryEntry::new(child.name.clone())
        }))
    }

    fn read_metadata(&mut self, entry: &DirectoryEntry) -> Result<FileMetadata, PortError> {
        let name = entry.name.to_string_lossy().into_owned();
        self.park_once(&name);
        let child = self
            .directory
            .children
            .iter()
            .find(|child| child.name == name)
            .expect("scripted child exists");
        Ok(child.metadata())
    }

    fn open_directory(&mut self, entry: &DirectoryEntry) -> Result<OpenedDirectory, PortError> {
        let name = entry.name.to_string_lossy().into_owned();
        let child = self
            .directory
            .children
            .iter()
            .find(|child| child.name == name)
            .expect("scripted child exists");
        Ok(OpenedDirectory {
            metadata: child.metadata(),
            case_sensitivity: DirectoryCaseSensitivity::Insensitive,
            cursor: Box::new(BlockingCursor {
                directory: child.clone(),
                prefix: self.display(&name),
                index: 0,
                gate: self.gate.clone(),
            }),
        })
    }
}

fn blocking_gate() -> (StdArc<BlockingGate>, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (entered_tx, entered_rx) = mpsc::channel::<()>();
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let gate = StdArc::new(BlockingGate {
        entered: Mutex::new(Some(entered_tx)),
        release: Mutex::new(release_rx),
        fired: AtomicBool::new(false),
    });
    (gate, entered_rx, release_tx)
}

#[test]
fn statuses_and_pages_stay_responsive_mid_scan() {
    let harness = Harness::new("responsive-mid-scan");
    let (runtime, _) = test_runtime();

    // Seed one committed snapshot so pages have stable rows to read back.
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));

    // Queue a multi-batch follow-up (600 files over the 512-record batch
    // bound) and claim it so the job is durably running.
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.claim_due();

    // While durably running (before traversal starts) both reads succeed and
    // still observe the prior committed snapshot.
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "running");
    assert!(data[0]["lastOutcomeAt"].is_null());
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 2);

    // Park the worker inside filesystem I/O on a background thread. The
    // worker holds no database lock while parked, so the main thread's reads
    // must succeed instead of serializing behind the traversal.
    let (gate, entered_rx, release_tx) = blocking_gate();
    let host = harness.host();
    let database = harness.database.clone();
    let handle = std::thread::spawn(move || {
        let mut port = BlockingPort::new(tree(many_files(600)), gate);
        host.execute_pending(&database, &mut port)
    });
    entered_rx.recv().expect("worker parks mid-scan");

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "running");
    assert!(data[0]["lastOutcomeAt"].is_null());
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(
        page["records"].as_array().expect("records").len(),
        2,
        "mid-scan pages still read the prior committed snapshot"
    );

    release_tx.send(()).expect("release worker");
    assert!(handle.join().expect("join worker"), "pending executed");

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    // Progress describes this scan's 600 observations, not the two old rows
    // retained as missing in the durable library snapshot.
    assert_eq!(data[0]["counters"]["filesObserved"], 600);
    assert_eq!(data[0]["counters"]["totalFiles"], 600);
    let page = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page["records"].as_array().expect("records").len(), 10);
}

#[test]
fn running_status_reports_live_file_and_directory_counts() {
    let mut worker_config = WorkerConfig::default();
    worker_config.enumeration_limits.progress_interval = std::time::Duration::ZERO;
    let harness = Harness::with_config("live-file-and-directory-counts", worker_config);
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.claim_due();

    // Park on the subdirectory's first file after the first root observation
    // has been reported.
    let (gate, entered_rx, release_tx) = blocking_gate();
    let host = harness.host();
    let database = harness.database.clone();
    let handle = std::thread::spawn(move || {
        let mut port = BlockingPort::new(
            tree(vec![
                file_entry("before.flp", 500),
                dir_entry("sub", 501, vec![file_entry("p001.flp", 502)]),
            ]),
            gate,
        );
        host.execute_pending(&database, &mut port)
    });
    entered_rx.recv().expect("worker parks mid-scan");

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "running");
    assert_eq!(
        data[0]["counters"]["filesObserved"], 1,
        "live status reports observations discovered so far"
    );
    assert_eq!(
        data[0]["counters"]["directoriesVisited"], 1,
        "live status reports the directories visited so far, not zero"
    );
    assert!(data[0]["counters"]["totalFiles"].is_null());

    release_tx.send(()).expect("release worker");
    assert!(handle.join().expect("join worker"), "pending executed");

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["counters"]["filesObserved"], 2);
    assert_eq!(data[0]["counters"]["directoriesVisited"], 2);
    assert_eq!(data[0]["counters"]["totalFiles"], 2);
}

#[test]
fn cancel_mid_batches_leaves_prior_snapshot_untouched() {
    let mut worker_config = WorkerConfig::default();
    worker_config.enumeration_limits.progress_interval = std::time::Duration::ZERO;
    let harness = Harness::with_config("cancel-mid-batches", worker_config);
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));
    let committed_before = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.claim_due();
    let job_id = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ))[0]["jobId"]
        .as_str()
        .expect("job id")
        .to_owned();
    let run_id = {
        let database = harness.database.lock().unwrap();
        database
            .list_scan_runs()
            .expect("runs")
            .iter()
            .find(|run| run.scan_job_id == job_id)
            .expect("leased run")
            .id
            .clone()
    };

    let (gate, entered_rx, release_tx) = blocking_gate();
    let host = harness.host();
    let database = harness.database.clone();
    let handle = std::thread::spawn(move || {
        let mut entries = vec![file_entry("before.flp", 1_000)];
        entries.extend(many_files(600));
        let mut port = BlockingPort::new(tree(entries), gate);
        host.execute_pending(&database, &mut port)
    });
    entered_rx.recv().expect("worker parks mid-scan");

    // Mirror-first cancel: the in-memory flip never blocks, then the durable
    // commit is the authority. Statuses stay responsive while parked.
    let data = ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&job_id),
    ));
    assert_eq!(data["outcome"], "cancellation_requested");
    assert_eq!(data["runId"], run_id);
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "running");
    assert_eq!(data[0]["cancellationRequested"], true);
    assert_eq!(data[0]["counters"]["filesObserved"], 1);
    assert!(data[0]["counters"]["totalFiles"].is_null());

    release_tx.send(()).expect("release worker");
    assert!(handle.join().expect("join worker"));

    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "cancelled");
    assert_eq!(data[0]["runId"], run_id);
    assert_eq!(data[0]["cancellationRequested"], true);
    assert_eq!(data[0]["errorCode"], "cancelled");
    // The metadata read already in progress when cancellation was requested
    // completes after release, so that second file is honestly counted before
    // the next cooperative cancellation check stops traversal.
    assert_eq!(data[0]["counters"]["filesObserved"], 2);
    assert!(data[0]["counters"]["totalFiles"].is_null());

    // Nothing published: the prior committed snapshot is untouched.
    let committed_after = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(committed_after, committed_before);
}

#[test]
fn restart_drops_in_memory_counters_but_durable_statuses_survive() {
    let mut harness = Harness::new("restart-counters");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));
    let before = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(before[0]["state"], "completed");
    assert_eq!(before[0]["counters"]["filesObserved"], 2);
    assert_eq!(before[0]["counters"]["directoriesVisited"], 1);
    assert_eq!(before[0]["counters"]["totalFiles"], 2);
    let page_before = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page_before["records"].as_array().expect("records").len(), 2);

    harness.restart();

    // Durable statuses survive the restart; the honest in-memory counters
    // reset to zero (documented limitation of this slice). The restart
    // schedules one deduplicated recovery job, so the latest job is queued —
    // the prior publication timestamp and library rows are what survive.
    let after = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(after[0]["state"], "queued");
    assert!(after[0]["lastOutcomeAt"].is_null());
    assert_ne!(after[0]["jobId"], before[0]["jobId"]);
    assert!(after[0]["runId"].is_null());
    assert_eq!(
        after[0]["lastSuccessfulScanAt"],
        before[0]["lastSuccessfulScanAt"]
    );
    assert_eq!(after[0]["counters"]["filesObserved"], 0);
    assert_eq!(after[0]["counters"]["directoriesVisited"], 0);
    assert!(after[0]["counters"]["totalFiles"].is_null());

    let page_after = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, None, None),
    ));
    assert_eq!(page_after, page_before);
}

#[test]
fn retry_after_exhausted_unavailable_starts_a_fresh_chain() {
    let harness = Harness::new("retry-exhausted");
    let (runtime, _) = test_runtime();

    let data = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let job_id = data["jobId"].as_str().expect("job id").to_owned();

    // Exhaust the persisted retry budget (1 initial + 3 automatic retries):
    // four offline failures bring the attempt to its durable maximum.
    for _ in 0..4 {
        harness.tick_port(FakePort::offline(tree(vec![file_entry("a.flp", 101)])));
        let data = ok_data(handle_list_scan_statuses(
            &runtime,
            &harness.service,
            statuses_request(),
        ));
        assert_eq!(data[0]["state"], "failed");
        if data[0]["jobId"].as_str().expect("job id") != job_id {
            panic!("exhaustion must stay on the same retry chain");
        }
        // All but the last failure are still requeueable.
        let failed_attempt = {
            let database = harness.database.lock().unwrap();
            database.scan_job(&job_id).expect("job").attempt
        };
        if failed_attempt < 4 {
            let data = ok_data(handle_retry_scan(
                &runtime,
                &harness.service,
                retry_request(&job_id),
            ));
            assert_eq!(data["outcome"], "queued");
        }
    }
    {
        let database = harness.database.lock().unwrap();
        let job = database.scan_job(&job_id).expect("job");
        assert_eq!(job.state, fruitboard_storage::ScanJobState::Failed);
        assert_eq!(job.attempt, job.max_attempts);
    }
    // D3 flag: the exhausted terminal reports no native retry through the
    // status API; the durable budget is the authority, not the renderer.
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "failed");
    assert_eq!(data[0]["jobId"], job_id);
    assert_eq!(data[0]["retryAvailable"], false);

    // D3 convergence: restoring the root and issuing an explicit Retry
    // supersedes the exhausted chain with a fresh one instead of returning the
    // state-change conflict. The exhausted ledger row is retained, never
    // reset, and the fresh chain converges.
    harness.clock.advance(1);
    let fresh = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&job_id),
    ));
    let fresh_job_id = fresh["jobId"].as_str().expect("fresh job id");
    assert_ne!(fresh_job_id, job_id);
    assert_eq!(fresh["outcome"], "queued");
    assert!(fresh["runId"].is_null());
    {
        let database = harness.database.lock().unwrap();
        let exhausted = database.scan_job(&job_id).expect("exhausted job");
        let successor = database.scan_job(fresh_job_id).expect("fresh job");
        assert_eq!(exhausted.state, ScanJobState::Failed);
        assert_eq!(exhausted.attempt, exhausted.max_attempts);
        assert_eq!(successor.state, ScanJobState::Queued);
        assert_eq!(successor.attempt, 0);
        assert_ne!(exhausted.retry_chain_id, successor.retry_chain_id);
    }
    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], fresh_job_id);
    assert_eq!(data[0]["counters"]["filesObserved"], 1);
}

#[test]
fn retry_after_cancelled_work_starts_a_fresh_chain() {
    let harness = Harness::new("retry-after-cancel");
    let (runtime, _) = test_runtime();

    let first = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let cancelled_job_id = first["jobId"].as_str().expect("job id").to_owned();
    ok_data(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request(&cancelled_job_id),
    ));

    // D2 convergence: the renderer prefers `Scan now` after a cancellation,
    // but an explicit Retry that arrives anyway (stale snapshot or direct
    // API) starts a fresh chain instead of the old state-change conflict.
    harness.clock.advance(1);
    let retried = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&cancelled_job_id),
    ));
    let fresh_job_id = retried["jobId"].as_str().expect("fresh job id");
    assert_ne!(fresh_job_id, cancelled_job_id);
    assert_eq!(retried["outcome"], "queued");
    assert!(retried["runId"].is_null());
    {
        let database = harness.database.lock().unwrap();
        let cancelled = database.scan_job(&cancelled_job_id).expect("cancelled job");
        let fresh = database.scan_job(fresh_job_id).expect("fresh job");
        assert_eq!(cancelled.state, ScanJobState::Cancelled);
        assert_eq!(fresh.state, ScanJobState::Queued);
        assert_eq!(fresh.attempt, 0);
        assert_ne!(cancelled.retry_chain_id, fresh.retry_chain_id);
    }

    harness.tick(tree(vec![file_entry("a.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], fresh_job_id);
}

#[test]
fn retry_after_interrupted_work_starts_a_fresh_chain() {
    // The Cancelled|Interrupted retry arm converges for both states: an
    // explicit Retry against a retained interrupted chain starts a fresh
    // chain instead of the state-change conflict. The interrupted row below
    // comes from a follow-up invalidation (the same terminal row the
    // cancel-then-trigger supersede leaves behind); `retry_scan` matches on
    // the terminal state only, so both provenances converge identically.
    let harness = Harness::new("retry-after-interrupted");
    let (runtime, _) = test_runtime();

    // Seed one committed baseline so the interrupted attempt retains prior
    // results instead of publishing partial state.
    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("seed.flp", 101)]));

    // Hold the next attempt durably running, then land a second explicit
    // trigger while it runs. It coalesces as the deduplicated follow-up.
    harness.clock.advance(1);
    let started = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    let interrupted_job_id = started["jobId"].as_str().expect("job id").to_owned();
    harness.claim_due();
    let retriggered = ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    assert_eq!(retriggered["outcome"], "already_running");
    assert_eq!(retriggered["jobId"], interrupted_job_id);

    // The running attempt ends interrupted and never publishes; exactly one
    // follow-up queues behind it.
    harness.execute_pending(tree(vec![file_entry("seed.flp", 101)]));
    let follow_up_id = {
        let database = harness.database.lock().unwrap();
        let interrupted = database
            .scan_job(&interrupted_job_id)
            .expect("interrupted job");
        assert_eq!(interrupted.state, ScanJobState::Interrupted);
        let jobs = database.list_scan_jobs().expect("jobs");
        assert_eq!(jobs.len(), 3, "seed + interrupted + one follow-up");
        let follow_up = jobs
            .iter()
            .find(|job| job.state == ScanJobState::Queued)
            .expect("one queued follow-up");
        follow_up.id.clone()
    };

    // The follow-up converges; the interrupted row stays terminal.
    harness.clock.advance(1);
    harness.tick(tree(vec![file_entry("seed.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], follow_up_id);

    // Retry against the retained interrupted chain starts a fresh chain
    // instead of the state-change conflict. The interrupted ledger row is
    // retained, never reset, and the fresh chain converges.
    harness.clock.advance(1);
    let retried = ok_data(handle_retry_scan(
        &runtime,
        &harness.service,
        retry_request(&interrupted_job_id),
    ));
    let fresh_job_id = retried["jobId"].as_str().expect("fresh job id");
    assert_ne!(fresh_job_id, interrupted_job_id);
    assert_eq!(retried["outcome"], "queued");
    assert!(retried["runId"].is_null());
    {
        let database = harness.database.lock().unwrap();
        let interrupted = database
            .scan_job(&interrupted_job_id)
            .expect("interrupted job");
        let fresh = database.scan_job(fresh_job_id).expect("fresh job");
        assert_eq!(interrupted.state, ScanJobState::Interrupted);
        assert_eq!(fresh.state, ScanJobState::Queued);
        assert_eq!(fresh.attempt, 0);
        assert_ne!(interrupted.retry_chain_id, fresh.retry_chain_id);
    }
    harness.tick(tree(vec![file_entry("seed.flp", 101)]));
    let data = ok_data(handle_list_scan_statuses(
        &runtime,
        &harness.service,
        statuses_request(),
    ));
    assert_eq!(data[0]["state"], "completed");
    assert_eq!(data[0]["jobId"], fresh_job_id);
}

#[test]
fn durable_specific_scan_errors_map_to_closed_codes() {
    assert_eq!(
        super::map_job_error_code(Some("access_denied")),
        Some(crate::foundation::errors::ErrorCode::AccessDenied)
    );
    assert_eq!(
        super::map_job_error_code(Some("resource_limit")),
        Some(crate::foundation::errors::ErrorCode::ResourceLimit)
    );
    assert_eq!(
        super::map_job_error_code(Some("unsupported")),
        Some(crate::foundation::errors::ErrorCode::Unsupported)
    );
    assert_eq!(
        super::map_job_error_code(Some("unavailable")),
        Some(crate::foundation::errors::ErrorCode::Unavailable)
    );
    assert_eq!(
        super::map_job_error_code(Some("native error: private path")),
        Some(crate::foundation::errors::ErrorCode::Internal)
    );
}

#[test]
fn storage_busy_maps_to_unavailable_without_leaking_diagnostics() {
    use fruitboard_storage::StorageError;
    let scan = map_scan_storage_error(StorageError::Busy);
    assert_eq!(
        scan.user().code,
        crate::foundation::errors::ErrorCode::Unavailable
    );
    assert_eq!(
        scan.diagnostic().diagnostic_code,
        crate::foundation::errors::DiagnosticCode::StorageBusy
    );
    let enqueue = map_enqueue_storage_error(StorageError::Busy);
    assert_eq!(
        enqueue.user().code,
        crate::foundation::errors::ErrorCode::Unavailable
    );
    let page = map_page_storage_error(StorageError::Busy);
    assert_eq!(
        page.user().code,
        crate::foundation::errors::ErrorCode::Unavailable
    );
    // Fixed safe copy only: no SQL, paths, or tokens in the user message.
    for error in [scan, enqueue, page] {
        let serialized = serde_json::to_value(error.user()).expect("user error serializes");
        let text = serialized.to_string();
        assert!(!text.contains("SELECT"));
        assert!(!text.contains("scan_"));
        assert_eq!(
            serialized["message"],
            "The requested service is temporarily unavailable."
        );
    }
}

#[test]
fn cursor_snapshot_mismatch_is_invalid_not_stale() {
    let harness = Harness::new("cursor-mismatch");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
    ]));
    let first = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 1, None, None),
    ));
    let stale_cursor = first["nextCursor"].as_str().expect("cursor").to_owned();
    let stale_snapshot = first["snapshotId"].as_str().expect("snapshot").to_owned();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![
        file_entry("a.flp", 101),
        file_entry("b.flp", 102),
        file_entry("c.flp", 103),
    ]));
    let fresh = ok_data(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 1, None, None),
    ));
    let fresh_snapshot = fresh["snapshotId"].as_str().expect("snapshot").to_owned();
    assert_ne!(fresh_snapshot, stale_snapshot);

    // Old cursor or old snapshot alone against the replaced publication is
    // stale; mixing generations across the two token slots is malformed.
    assert_eq!(
        error_code(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(&harness.root_id, 1, Some(&stale_cursor), None),
        )),
        "stale_cursor"
    );
    assert_eq!(
        error_code(handle_get_library_page(
            &runtime,
            &harness.service,
            page_request(
                &harness.root_id,
                1,
                Some(&stale_cursor),
                Some(&fresh_snapshot),
            ),
        )),
        "invalid_cursor"
    );
}

#[test]
fn error_and_event_payloads_carry_no_paths_tokens_or_sql() {
    let harness = Harness::new("privacy-gaps");
    let (runtime, _) = test_runtime();

    ok_data(handle_scan_now(
        &runtime,
        &harness.service,
        scan_now_request(&harness.root_id),
    ));
    harness.tick(tree(vec![file_entry("secret-project.flp", 101)]));

    // Events carry root ids, states and counters only.
    for event in harness.sink.events() {
        let serialized = serde_json::to_string(&event).expect("event serializes");
        let lowered = serialized.to_lowercase();
        for needle in [
            "secret-project",
            "synthetic-root",
            "c:\\",
            "select",
            "lease",
            "token",
            "bearer",
            "cursor",
            "snapshot",
        ] {
            assert!(
                !lowered.contains(needle),
                "event leaks {needle}: {serialized}"
            );
        }
    }

    // Typed error envelopes carry fixed safe copy only.
    let page_err = serde_json::to_value(handle_get_library_page(
        &runtime,
        &harness.service,
        page_request(&harness.root_id, 10, Some("not-a-token"), None),
    ))
    .expect("envelope serializes");
    let cancel_err = serde_json::to_value(handle_cancel_scan(
        &runtime,
        &harness.service,
        cancel_request("missing-job"),
    ))
    .expect("envelope serializes");
    for serialized in [page_err, cancel_err] {
        let text = serialized.to_string().to_lowercase();
        for needle in ["select", "lease", "token", "c:\\", "secret-project"] {
            assert!(!text.contains(needle), "error leaks {needle}: {text}");
        }
    }
}
