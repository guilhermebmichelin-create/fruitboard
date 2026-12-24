use crate::moduleinfo::{Json5Value, parse_json5};
use crate::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const SYNTHETIC_ROOT: &str = r"C:\Synthetic\Plugins";
const SYNTHETIC_ROOT_B: &str = r"C:\Synthetic\Alternate";

const VALID_MODULEINFO: &str = r#"
{
  // Preferred sidecar with JSON5 syntax and unknown fields.
  Name: '  Alpha Synth  ',
  Version: "1.2.3",
  'Factory Info': {
    Vendor: '  Synthetic Labs  ',
    URL: 'https://example.invalid/private',
    'E-Mail': 'private@example.invalid',
    Flags: { Unicode: true, 'Classes Discardable': false },
  },
  Classes: [
    {
      CID: '{bd58b550-f9e5-634e-9d2e-ff39ea0927b1}',
      Category: 'Audio Module Class',
      Name: '  Alpha  ',
      Vendor: 'Synthetic Labs',
      Version: '1.2.3',
      'Sub Categories': ['Instrument', 'Synth',],
      SDKVersion: 'VST 3.7.5',
      Snapshots: [{ Path: 'Contents/Resources/Private.png' }],
    },
    {
      CID: 'A0B1A6F4005D9B47967177E37A671891',
      Category: 'Component Controller Class',
      Name: 'Hidden Controller',
    },
  ],
  Compatibility: [{ New: 'BD58B550F9E5634E9D2EFF39EA0927B1', Old: [] }],
}
"#;

const LEGACY_MODULEINFO: &str = r#"
{
  "Name": "Legacy Synth",
  "Version": "0.9",
  "Factory Info": { "Vendor": "Legacy Labs" },
  "Classes": [
    {
      "CID": "11111111111111111111111111111111",
      "Category": "Audio Module Class",
      "Name": "Legacy",
      "Vendor": "Legacy Labs",
      "Version": "0.9",
      "Sub Categories": ["Fx"],
    }
  ]
}
"#;

#[derive(Default)]
struct FakeClock(AtomicU64);

impl FakeClock {
    fn new(value: u64) -> Self {
        Self(AtomicU64::new(value))
    }

    fn set(&self, value: u64) {
        self.0.store(value, Ordering::SeqCst);
    }
}

impl MonotonicClock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Default)]
struct FakeCancel(AtomicBool);

impl FakeCancel {
    fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

impl CancellationPort for FakeCancel {
    fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

#[derive(Clone, Eq, PartialEq)]
enum SidecarFixture {
    Missing,
    TooLarge {
        identity: FileIdentity,
        byte_size: u64,
    },
    Read {
        bytes: Vec<u8>,
        initial_identity: FileIdentity,
        initial_size: u64,
        final_identity: FileIdentity,
        final_size: u64,
    },
    Error(PortError),
}

impl SidecarFixture {
    fn text(text: &str, identity: FileIdentity) -> Self {
        Self::Read {
            bytes: text.as_bytes().to_vec(),
            initial_identity: identity,
            initial_size: text.len() as u64,
            final_identity: identity,
            final_size: text.len() as u64,
        }
    }
}

struct FakeDir {
    identity: FileIdentity,
    entries: Vec<DirectoryEntry>,
    sidecars: BTreeMap<u8, SidecarFixture>,
    child_dirs: BTreeMap<String, usize>,
    child_open_errors: BTreeMap<String, PortError>,
    child_missing: BTreeMap<String, bool>,
}

impl FakeDir {
    fn new(identity: FileIdentity) -> Self {
        Self {
            identity,
            entries: Vec::new(),
            sidecars: BTreeMap::new(),
            child_dirs: BTreeMap::new(),
            child_open_errors: BTreeMap::new(),
            child_missing: BTreeMap::new(),
        }
    }
}

struct FakeHandle {
    dir_id: usize,
    cursor: usize,
}

#[derive(Default)]
struct FakePort {
    roots: BTreeMap<String, usize>,
    root_errors: BTreeMap<String, PortError>,
    next_entry_errors: BTreeMap<(usize, usize), PortError>,
    dirs: BTreeMap<usize, FakeDir>,
    handles: BTreeMap<u64, FakeHandle>,
    next_handle: u64,
    events: Vec<String>,
    event_count: usize,
    enumerated_dirs: Vec<usize>,
    opened_bundle_dirs: Vec<(String, usize)>,
    closed_handles: usize,
    double_close: bool,
    cancel_hook: Option<(usize, Arc<FakeCancel>)>,
    clock_hook: Option<(usize, Arc<FakeClock>, u64)>,
}

impl FakePort {
    fn new() -> Self {
        Self {
            next_handle: 1,
            ..Self::default()
        }
    }

    fn create_dir(&mut self, id: usize, identity: FileIdentity) {
        self.dirs.insert(id, FakeDir::new(identity));
    }

    fn add_root(&mut self, path: &str, dir_id: usize) {
        self.roots.insert(path.to_owned(), dir_id);
    }

    fn add_root_error(&mut self, path: &str, error: PortError) {
        self.root_errors.insert(path.to_owned(), error);
    }

    fn set_next_entry_error(&mut self, dir_id: usize, cursor: usize, error: PortError) {
        self.next_entry_errors.insert((dir_id, cursor), error);
    }

    fn add_entry(&mut self, dir_id: usize, entry: DirectoryEntry) {
        self.dirs.get_mut(&dir_id).unwrap().entries.push(entry);
    }

    fn add_child(&mut self, parent: usize, name: &str, child: usize) {
        self.dirs
            .get_mut(&parent)
            .unwrap()
            .child_dirs
            .insert(name.to_owned(), child);
    }

    fn set_sidecar(
        &mut self,
        dir_id: usize,
        location: ModuleInfoLocation,
        fixture: SidecarFixture,
    ) {
        let key = match location {
            ModuleInfoLocation::Resources => 0,
            ModuleInfoLocation::Legacy => 1,
        };
        self.dirs
            .get_mut(&dir_id)
            .unwrap()
            .sidecars
            .insert(key, fixture);
    }

    fn set_child_error(&mut self, parent: usize, name: &str, error: PortError) {
        self.dirs
            .get_mut(&parent)
            .unwrap()
            .child_open_errors
            .insert(name.to_owned(), error);
    }

    fn set_child_missing(&mut self, parent: usize, name: &str) {
        self.dirs
            .get_mut(&parent)
            .unwrap()
            .child_missing
            .insert(name.to_owned(), true);
    }

    fn allocate_handle(&mut self, dir_id: usize) -> DirectoryHandle {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.handles
            .insert(handle, FakeHandle { dir_id, cursor: 0 });
        DirectoryHandle::new(handle)
    }

    fn dir_for_handle(&self, handle: DirectoryHandle) -> Option<usize> {
        self.handles.get(&handle.get()).map(|entry| entry.dir_id)
    }

    fn note(&mut self, event: String) {
        self.events.push(event);
        self.event_count += 1;
        if let Some((index, cancel)) = self.cancel_hook.clone()
            && index == self.event_count
        {
            cancel.cancel();
        }
        if let Some((index, clock, value)) = self.clock_hook.clone()
            && index == self.event_count
        {
            clock.set(value);
        }
    }
}

impl InventoryPort for FakePort {
    fn open_root(&mut self, path: &RootPath) -> Result<DirectoryOpen, PortError> {
        let key = path.as_str().to_owned();
        let result = if let Some(error) = self.root_errors.get(&key).copied() {
            Err(error)
        } else {
            match self.roots.get(&key).copied() {
                None => Ok(DirectoryOpen::Missing),
                Some(dir_id) => {
                    let identity = self.dirs.get(&dir_id).unwrap().identity;
                    let handle = self.allocate_handle(dir_id);
                    Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                        handle, identity,
                    )))
                }
            }
        };
        self.note("open_root".to_owned());
        result
    }

    fn next_entry(&mut self, directory: DirectoryHandle) -> Result<NextEntry, PortError> {
        let Some(handle_key) = self.handles.get(&directory.get()).map(|_| directory.get()) else {
            self.note("next_entry<invalid>".to_owned());
            return Err(PortError::Unreadable);
        };
        let (dir_id, cursor) = {
            let handle = self.handles.get(&handle_key).unwrap();
            (handle.dir_id, handle.cursor)
        };
        if let Some(error) = self.next_entry_errors.get(&(dir_id, cursor)).copied() {
            self.note("next_entry".to_owned());
            return Err(error);
        }
        let (dir_id, result) = {
            let handle = self.handles.get_mut(&handle_key).unwrap();
            let dir_id = handle.dir_id;
            let entry = self
                .dirs
                .get(&dir_id)
                .unwrap()
                .entries
                .get(handle.cursor)
                .cloned();
            if entry.is_some() {
                handle.cursor += 1;
            }
            let result = match entry {
                Some(value) => Ok(NextEntry::Entry(value)),
                None => Ok(NextEntry::End),
            };
            (dir_id, result)
        };
        if !self.enumerated_dirs.contains(&dir_id) {
            self.enumerated_dirs.push(dir_id);
        }
        self.note("next_entry".to_owned());
        result
    }

    fn open_child_directory(
        &mut self,
        parent: DirectoryHandle,
        name: &str,
    ) -> Result<DirectoryOpen, PortError> {
        let Some(parent_id) = self.dir_for_handle(parent) else {
            self.note("open_child<invalid>".to_owned());
            return Err(PortError::Unreadable);
        };
        let result = {
            let dir = self.dirs.get(&parent_id).unwrap();
            if dir.child_missing.get(name).copied().unwrap_or(false) {
                Ok(None)
            } else if let Some(error) = dir.child_open_errors.get(name).copied() {
                Err(error)
            } else if let Some(child_id) = dir.child_dirs.get(name).copied() {
                let identity = self.dirs.get(&child_id).unwrap().identity;
                Ok(Some((child_id, identity)))
            } else {
                let listed_identity = dir
                    .entries
                    .iter()
                    .find(|entry| entry.name == name && entry.kind == EntryKind::Directory)
                    .map(|entry| entry.identity);
                match listed_identity.and_then(|identity| {
                    self.dirs
                        .iter()
                        .find(|(_, directory)| directory.identity == identity)
                        .map(|(dir_id, _)| (*dir_id, identity))
                }) {
                    Some(found) => Ok(Some(found)),
                    None => Ok(None),
                }
            }
        };
        let result = match result {
            Err(error) => Err(error),
            Ok(None) => Ok(DirectoryOpen::Missing),
            Ok(Some((child_id, identity))) => {
                self.opened_bundle_dirs.push((name.to_owned(), child_id));
                let handle = self.allocate_handle(child_id);
                Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                    handle, identity,
                )))
            }
        };
        self.note(format!("open_child:{name}"));
        result
    }

    fn close_directory(&mut self, directory: DirectoryHandle) {
        if self.handles.remove(&directory.get()).is_some() {
            self.closed_handles += 1;
        } else {
            self.double_close = true;
        }
        self.note("close".to_owned());
    }

    fn read_sidecar(
        &mut self,
        bundle: DirectoryHandle,
        location: ModuleInfoLocation,
        _max_bytes: usize,
    ) -> Result<SidecarRead, PortError> {
        let Some(dir_id) = self.dir_for_handle(bundle) else {
            self.note("read_sidecar<invalid>".to_owned());
            return Err(PortError::Unreadable);
        };
        let key = match location {
            ModuleInfoLocation::Resources => 0,
            ModuleInfoLocation::Legacy => 1,
        };
        let fixture = self
            .dirs
            .get(&dir_id)
            .unwrap()
            .sidecars
            .get(&key)
            .cloned()
            .unwrap_or(SidecarFixture::Missing);
        let result = match fixture {
            SidecarFixture::Missing => Ok(SidecarRead::Missing),
            SidecarFixture::TooLarge {
                identity,
                byte_size,
            } => Ok(SidecarRead::TooLarge {
                identity,
                byte_size,
            }),
            SidecarFixture::Read {
                bytes,
                initial_identity,
                initial_size,
                final_identity,
                final_size,
            } => Ok(SidecarRead::Read {
                bytes,
                initial_identity,
                initial_size,
                final_identity,
                final_size,
            }),
            SidecarFixture::Error(error) => Err(error),
        };
        self.note(format!("read_sidecar:{}", location.as_str()));
        result
    }
}

struct Harness {
    port: FakePort,
    clock: Arc<FakeClock>,
    cancel: Arc<FakeCancel>,
    budgets: InventoryBudgets,
}

impl Harness {
    fn new() -> Self {
        Self {
            port: FakePort::new(),
            clock: Arc::new(FakeClock::new(1_000)),
            cancel: Arc::new(FakeCancel::default()),
            budgets: InventoryBudgets::default(),
        }
    }

    fn run(&mut self, roots: &[RootSpec]) -> RefreshReport {
        discover(
            roots,
            &self.budgets,
            &mut self.port,
            self.cancel.as_ref(),
            self.clock.as_ref(),
        )
    }

    fn assert_handles_closed(&self) {
        assert!(self.port.handles.is_empty(), "leaked directory handle");
        assert!(!self.port.double_close, "directory handle closed twice");
    }
}

fn root(kind: RootSourceKind, path: &str) -> RootSpec {
    RootSpec::new(kind, path).unwrap()
}

fn file_entry(name: &str, id: u64) -> DirectoryEntry {
    DirectoryEntry::new(name, EntryKind::File, FileIdentity::new(1, id), 123, 456)
}

fn dir_entry(name: &str, id: u64) -> DirectoryEntry {
    DirectoryEntry::new(name, EntryKind::Directory, FileIdentity::new(1, id), 0, 456)
}

fn read(text: &str) -> SidecarFixture {
    SidecarFixture::text(text, FileIdentity::new(9, 900))
}

#[test]
fn complete_refresh_uses_preferred_metadata_and_never_descends_into_vst3_bundle() {
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Alpha.vst3", 20));
    h.port.add_entry(2, file_entry("Nested.dll", 21));
    h.port
        .set_sidecar(2, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
    h.port
        .set_sidecar(2, ModuleInfoLocation::Legacy, read(LEGACY_MODULEINFO));
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert!(report.is_authoritative());
    assert_eq!(report.reason(), None);
    assert_eq!(report.inventory_version(), INVENTORY_VERSION);
    assert_eq!(report.normalization_version(), NORMALIZATION_VERSION);
    assert_eq!(report.artifacts().len(), 1);
    let artifact = &report.artifacts()[0];
    assert_eq!(artifact.format(), PluginFormat::Vst3);
    assert_eq!(artifact.artifact_kind(), ArtifactKind::Bundle);
    assert_eq!(artifact.display_label().as_str(), "Alpha");
    assert_eq!(artifact.relative_path(), r"Alpha.vst3");
    assert_eq!(artifact.presence(), Presence::Present);
    assert_eq!(artifact.metadata_status(), MetadataStatus::Valid);
    assert_eq!(artifact.verification(), Verification::MetadataBacked);
    assert_eq!(artifact.root_index(), 0);
    assert_eq!(artifact.source_kind(), RootSourceKind::Vst3Standard);
    assert_eq!(artifact.declared_classes().len(), 1);
    let info = artifact.module_info().unwrap();
    assert_eq!(info.location, ModuleInfoLocation::Resources);
    assert_eq!(info.name.as_ref().unwrap().as_str(), "Alpha Synth");
    assert_eq!(info.version.as_ref().unwrap().as_str(), "1.2.3");
    assert_eq!(
        info.factory_vendor.as_ref().unwrap().as_str(),
        "Synthetic Labs"
    );
    let class = &info.classes[0];
    assert_eq!(class.cid.as_str(), "vst3:BD58B550F9E5634E9D2EFF39EA0927B1");
    assert_eq!(class.cid.hex(), "BD58B550F9E5634E9D2EFF39EA0927B1");
    assert_eq!(class.category.as_str(), "Audio Module Class");
    assert_eq!(class.name.as_ref().unwrap().as_str(), "Alpha");
    assert_eq!(class.kind, PluginKind::Instrument);
    assert_eq!(class.sub_categories.len(), 2);
    // Only Resources was requested; legacy was not read because preferred existed.
    assert_eq!(
        h.port
            .events
            .iter()
            .filter(|event| event.starts_with("read_sidecar"))
            .count(),
        1
    );
    assert!(h.port.events.contains(&"read_sidecar:resources".to_owned()));
    // Never enumerate the bundle directory.
    assert!(!h.port.enumerated_dirs.contains(&2));
    h.assert_handles_closed();
    assert_eq!(report.roots().len(), 1);
    assert_eq!(report.roots()[0].status, RootStatus::Scanned);
    assert_eq!(report.counts().candidate_artifacts, 1);
    assert_eq!(report.counts().declared_classes, 1);
}

#[test]
fn legacy_metadata_is_read_only_when_preferred_is_absent() {
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Legacy.vst3", 20));
    h.port
        .set_sidecar(2, ModuleInfoLocation::Legacy, read(LEGACY_MODULEINFO));
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    let info = report.artifacts()[0].module_info().unwrap();
    assert_eq!(info.location, ModuleInfoLocation::Legacy);
    assert_eq!(info.name.as_ref().unwrap().as_str(), "Legacy Synth");
    assert_eq!(info.classes[0].kind, PluginKind::Effect);
    let sidecar_events: Vec<&String> = h
        .port
        .events
        .iter()
        .filter(|event| event.starts_with("read_sidecar"))
        .collect();
    assert_eq!(
        sidecar_events,
        vec!["read_sidecar:resources", "read_sidecar:legacy"]
    );
    h.assert_handles_closed();
}

#[test]
fn preferred_metadata_failure_does_not_fall_back_to_legacy() {
    for fixture in [
        read("{ malformed"),
        SidecarFixture::TooLarge {
            identity: FileIdentity::new(9, 1),
            byte_size: (MAX_MODULEINFO_BYTES as u64) + 1,
        },
        SidecarFixture::Error(PortError::AccessDenied),
    ] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, dir_entry("Broken.vst3", 20));
        h.port
            .set_sidecar(2, ModuleInfoLocation::Resources, fixture);
        h.port
            .set_sidecar(2, ModuleInfoLocation::Legacy, read(LEGACY_MODULEINFO));
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Complete);
        let artifact = &report.artifacts()[0];
        assert_eq!(artifact.verification(), Verification::FilenameOnly);
        assert!(artifact.module_info().is_none());
        assert!(artifact.declared_classes().is_empty());
        assert!(!h.port.events.contains(&"read_sidecar:legacy".to_owned()));
        h.assert_handles_closed();
    }
}

#[test]
fn metadata_statuses_are_fixed_and_never_claim_partial_classes() {
    let cases: Vec<(SidecarFixture, MetadataStatus)> = vec![
        (read("{ broken }"), MetadataStatus::Malformed),
        (
            SidecarFixture::TooLarge {
                identity: FileIdentity::new(9, 1),
                byte_size: (MAX_MODULEINFO_BYTES as u64) + 1,
            },
            MetadataStatus::Oversized,
        ),
        (
            SidecarFixture::Read {
                bytes: VALID_MODULEINFO.as_bytes().to_vec(),
                initial_identity: FileIdentity::new(9, 1),
                initial_size: VALID_MODULEINFO.len() as u64,
                final_identity: FileIdentity::new(9, 2),
                final_size: VALID_MODULEINFO.len() as u64,
            },
            MetadataStatus::Changed,
        ),
        (
            SidecarFixture::Error(PortError::Unreadable),
            MetadataStatus::Unreadable,
        ),
        (
            SidecarFixture::Read {
                bytes: vec![b' '; MAX_MODULEINFO_BYTES + 1],
                initial_identity: FileIdentity::new(9, 1),
                initial_size: (MAX_MODULEINFO_BYTES as u64) + 1,
                final_identity: FileIdentity::new(9, 1),
                final_size: (MAX_MODULEINFO_BYTES as u64) + 1,
            },
            MetadataStatus::Oversized,
        ),
    ];
    for (fixture, expected) in cases {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, dir_entry("Gap.vst3", 20));
        h.port
            .set_sidecar(2, ModuleInfoLocation::Resources, fixture);
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Complete);
        let artifact = &report.artifacts()[0];
        assert_eq!(artifact.metadata_status(), expected);
        assert_eq!(artifact.verification(), Verification::FilenameOnly);
        assert!(artifact.module_info().is_none());
        assert!(artifact.declared_classes().is_empty());
        h.assert_handles_closed();
    }
}

#[test]
fn changed_or_unreadable_sidecar_errors_and_shape_errors_map_to_fixed_statuses() {
    let cases = [
        (
            SidecarFixture::Error(PortError::Offline),
            MetadataStatus::Unreadable,
        ),
        (
            SidecarFixture::Error(PortError::Recall),
            MetadataStatus::Unreadable,
        ),
        (
            SidecarFixture::Error(PortError::ReparsePoint),
            MetadataStatus::Unreadable,
        ),
        (
            SidecarFixture::Error(PortError::AccessDenied),
            MetadataStatus::Unreadable,
        ),
        (
            SidecarFixture::Error(PortError::Replaced),
            MetadataStatus::Changed,
        ),
        (
            SidecarFixture::Read {
                bytes: VALID_MODULEINFO.as_bytes().to_vec(),
                initial_identity: FileIdentity::new(9, 1),
                initial_size: VALID_MODULEINFO.len() as u64,
                final_identity: FileIdentity::new(9, 1),
                final_size: VALID_MODULEINFO.len() as u64 + 1,
            },
            MetadataStatus::Changed,
        ),
        (
            read(r#"{"Name":"x","Name":"y"}"#),
            MetadataStatus::Malformed,
        ),
        (
            read(
                r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class"},{"CID":"11111111111111111111111111111111","Category":"Audio Module Class"}]}"#,
            ),
            MetadataStatus::Malformed,
        ),
        (read(r#"{"Name": 5}"#), MetadataStatus::Malformed),
        (read(r#"{"Factory Info": []}"#), MetadataStatus::Malformed),
        (
            read(r#"{"Classes":[{"CID":"not-a-cid","Category":"Audio Module Class"}]}"#),
            MetadataStatus::Malformed,
        ),
        (
            read(
                r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":"Fx"}]}"#,
            ),
            MetadataStatus::Malformed,
        ),
        (
            read(
                r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":["Fx", 2]}]}"#,
            ),
            MetadataStatus::Malformed,
        ),
        (
            read(
                r#"{"Classes": [ { "CID": "11111111111111111111111111111111", "Category": "Audio Module Class", "Sub Categories": ["Fx"] } ] }"#,
            ),
            MetadataStatus::Valid,
        ),
    ];
    for (fixture, expected) in cases {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, dir_entry("Shape.vst3", 20));
        h.port
            .set_sidecar(2, ModuleInfoLocation::Resources, fixture);
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Complete);
        let artifact = &report.artifacts()[0];
        assert_eq!(artifact.metadata_status(), expected);
        if expected == MetadataStatus::Valid {
            assert_eq!(artifact.verification(), Verification::MetadataBacked);
            assert_eq!(artifact.declared_classes().len(), 1);
        } else {
            assert_eq!(artifact.verification(), Verification::FilenameOnly);
            assert!(artifact.module_info().is_none());
            assert!(artifact.declared_classes().is_empty());
        }
        h.assert_handles_closed();
    }
}

#[test]
fn vst3_bundle_open_gaps_are_artifact_level_coverage_notes() {
    for (error, expected) in [
        (PortError::AccessDenied, MetadataStatus::Unreadable),
        (PortError::Offline, MetadataStatus::Unreadable),
        (PortError::Recall, MetadataStatus::Unreadable),
        (PortError::ReparsePoint, MetadataStatus::Unreadable),
        (PortError::Unreadable, MetadataStatus::Unreadable),
        (PortError::Replaced, MetadataStatus::Changed),
    ] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, dir_entry("GapBundle.vst3", 20));
        h.port.set_child_error(1, "GapBundle.vst3", error);
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Complete);
        assert_eq!(report.artifacts()[0].metadata_status(), expected);
        assert_eq!(
            report.artifacts()[0].verification(),
            Verification::FilenameOnly
        );
        assert!(report.artifacts()[0].module_info().is_none());
        h.assert_handles_closed();
    }

    // Missing directory open after listing: changed metadata gap.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Vanished.vst3", 20));
    h.port.set_child_missing(1, "Vanished.vst3");
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(
        report.artifacts()[0].metadata_status(),
        MetadataStatus::Changed
    );
    h.assert_handles_closed();

    // Identity mismatch between listed entry and opened bundle: changed.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 99));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Swapped.vst3", 20));
    h.port.add_child(1, "Swapped.vst3", 2);
    h.port
        .set_sidecar(2, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(
        report.artifacts()[0].metadata_status(),
        MetadataStatus::Changed
    );
    assert!(report.artifacts()[0].module_info().is_none());
    assert_eq!(
        h.port
            .events
            .iter()
            .filter(|event| event.starts_with("read_sidecar"))
            .count(),
        0
    );
    h.assert_handles_closed();
}

#[test]
fn vst3_single_file_and_vst2_clap_candidates_are_metadata_only() {
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.create_dir(3, FileIdentity::new(1, 21));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("Single.vst3", 31));
    h.port.add_entry(1, file_entry("Bass.dll", 32));
    h.port.add_entry(1, file_entry("Lead.DLL", 33));
    h.port.add_entry(1, file_entry("Drums.CLAP", 34));
    h.port.add_entry(1, dir_entry("Juno.clap", 21));
    h.port.add_child(1, "Juno.clap", 3);
    h.port.add_entry(1, dir_entry("Helper.dll", 20));
    h.port.add_child(1, "Helper.dll", 2);
    h.port.add_entry(2, file_entry("Nested.clap", 35));
    h.port.add_entry(1, file_entry("notes.txt", 36));
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 6);
    let find = |name: &str| {
        report
            .artifacts()
            .iter()
            .find(|artifact| artifact.display_label().as_str() == name)
            .unwrap()
    };

    let single = find("Single");
    assert_eq!(single.format(), PluginFormat::Vst3);
    assert_eq!(single.artifact_kind(), ArtifactKind::File);
    assert_eq!(single.metadata_status(), MetadataStatus::Absent);
    assert_eq!(single.verification(), Verification::FilenameOnly);
    assert!(single.module_info().is_none());

    for (name, format, artifact_kind, path) in [
        ("Bass", PluginFormat::Vst2, ArtifactKind::File, "Bass.dll"),
        ("Lead", PluginFormat::Vst2, ArtifactKind::File, "Lead.DLL"),
        (
            "Drums",
            PluginFormat::Clap,
            ArtifactKind::File,
            "Drums.CLAP",
        ),
        (
            "Juno",
            PluginFormat::Clap,
            ArtifactKind::Bundle,
            "Juno.clap",
        ),
    ] {
        let artifact = find(name);
        assert_eq!(artifact.format(), format);
        assert_eq!(artifact.artifact_kind(), artifact_kind);
        assert_eq!(artifact.metadata_status(), MetadataStatus::NotApplicable);
        assert_eq!(artifact.verification(), Verification::FilenameOnly);
        assert!(artifact.module_info().is_none());
        assert_eq!(artifact.relative_path(), path);
    }
    // Nested.clap was reachable under the non-VST3 Helper.dll directory.
    assert!(find("Nested").relative_path() == r"Helper.dll\Nested.clap");
    // No sidecar read occurs for non-VST3 candidates or single-file VST3.
    assert!(
        !h.port
            .events
            .iter()
            .any(|event| event.starts_with("read_sidecar"))
    );
    // Only real directories were opened as child directories. Files are never
    // opened through the port, and .vst3 single file has no directory handle.
    assert!(
        !h.port
            .opened_bundle_dirs
            .iter()
            .any(|(name, _)| name == "Single.vst3" || name == "Bass.dll")
    );
    h.assert_handles_closed();
}

#[test]
fn missing_optional_roots_are_normal_but_missing_user_folder_is_non_authoritative() {
    let mut h = Harness::new();
    let report = h.run(&[
        root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT),
        root(RootSourceKind::Vst2Registry, r"C:\Synthetic\Hinted"),
        root(RootSourceKind::ClapPathEnv, r"C:\Synthetic\EnvClap"),
    ]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.reason(), None);
    assert!(report.artifacts().is_empty());
    assert_eq!(report.roots().len(), 3);
    assert!(
        report
            .roots()
            .iter()
            .all(|outcome| outcome.status == RootStatus::Missing)
    );
    assert_eq!(report.counts().roots_missing, 3);

    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Good.vst3", 20));
    h.port
        .set_sidecar(2, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
    let report = h.run(&[
        root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT),
        root(RootSourceKind::UserFolder, r"C:\Synthetic\Gone"),
    ]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::MissingRoot));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    h.assert_handles_closed();
}

#[test]
fn root_path_and_clap_path_hint_validation_is_strict_and_os_free() {
    assert_eq!(
        RootPath::parse(SYNTHETIC_ROOT).unwrap().as_str(),
        SYNTHETIC_ROOT
    );
    assert_eq!(
        RootPath::parse(r"C:\Synthetic\Plugins\").unwrap().as_str(),
        SYNTHETIC_ROOT
    );
    assert_eq!(RootPath::parse(r"C:\").unwrap().as_str(), r"C:\");
    assert_eq!(
        RootPath::parse(r"C:\Synthetic\100%").unwrap().as_str(),
        r"C:\Synthetic\100%"
    );
    assert_eq!(
        RootPath::parse(r"C:\Synthetic\$PLUGINS").unwrap().as_str(),
        r"C:\Synthetic\$PLUGINS"
    );
    assert!(RootPath::parse(r"c:\Synthetic\Lower").is_ok());

    let rejected = [
        ("", PathRejection::Empty),
        (r"Synthetic\Plugins", PathRejection::RelativePath),
        (r"C:relative", PathRejection::NotLocalAbsoluteDrivePath),
        (r"C:\Synthetic/Plugins", PathRejection::AlternateSeparator),
        (
            r"\\server\share\Plugins",
            PathRejection::NetworkOrDevicePath,
        ),
        (
            r"\\?\C:\Synthetic\Plugins",
            PathRejection::NetworkOrDevicePath,
        ),
        (
            r"\\.\C:\Synthetic\Plugins",
            PathRejection::NetworkOrDevicePath,
        ),
        (
            r"C:\Synthetic\plugin:stream",
            PathRejection::AlternateDataStream,
        ),
        (
            "C:\\Synthetic\\Plug\nins",
            PathRejection::UnsupportedCharacter,
        ),
        (
            "C:\\Synthetic\\Plug\u{202e}ins",
            PathRejection::UnsupportedCharacter,
        ),
        (
            "C:\\Synthetic\\Plug\0ins",
            PathRejection::UnsupportedCharacter,
        ),
        (
            r"C:\Synthetic\%FLPath%\Plugins",
            PathRejection::UnresolvedPlaceholder,
        ),
        (
            r"C:\Synthetic\%ProgramFiles(x86)%\Plugins",
            PathRejection::UnresolvedPlaceholder,
        ),
        (r"C:\Synthetic\CON", PathRejection::InvalidComponent),
        (r"C:\Synthetic\NUL.txt", PathRejection::InvalidComponent),
        (r"C:\Synthetic\COM1", PathRejection::InvalidComponent),
        (r"C:\Synthetic\PROJEC~1", PathRejection::InvalidComponent),
        (r"C:\Synthetic\trailing.", PathRejection::InvalidComponent),
        (r"C:\Synthetic\trailing ", PathRejection::InvalidComponent),
        (r"C:\Synthetic\bad*name", PathRejection::InvalidComponent),
    ];
    for (value, expected) in rejected {
        assert_eq!(RootPath::parse(value), Err(expected), "{value:?}");
        assert_eq!(
            RootSpec::new(RootSourceKind::UserFolder, value).err(),
            Some(expected)
        );
    }
    let overlong = format!(r"C:\Synthetic\{}", "a".repeat(MAX_ROOT_PATH_UTF16));
    assert_eq!(RootPath::parse(&overlong), Err(PathRejection::TooLong));

    let parsed = parse_clap_path_hint(r"C:\Synthetic\One;C:\Synthetic\Two").unwrap();
    assert_eq!(parsed.len(), 2);
    assert_eq!(parsed[1].as_str(), r"C:\Synthetic\Two");
    let literal_hint = parse_clap_path_hint(r"C:\Synthetic\100%;C:\Synthetic\$Two").unwrap();
    assert_eq!(literal_hint.len(), 2);
    assert_eq!(literal_hint[0].as_str(), r"C:\Synthetic\100%");
    assert_eq!(literal_hint[1].as_str(), r"C:\Synthetic\$Two");
    assert!(parse_clap_path_hint("").unwrap().is_empty());
    assert_eq!(
        parse_clap_path_hint(r"C:\Synthetic\One;;C:\Synthetic\Two"),
        Err(PathListError::EmptyEntry)
    );
    assert_eq!(
        parse_clap_path_hint(r"C:\Synthetic\One;\\server\share"),
        Err(PathListError::InvalidPath(
            PathRejection::NetworkOrDevicePath
        ))
    );
    assert_eq!(
        parse_clap_path_hint(r"C:\Synthetic\One;%FLPath%\VST"),
        Err(PathListError::InvalidPath(
            PathRejection::UnresolvedPlaceholder
        ))
    );
    let many = (0..=MAX_ACTIVE_ROOTS)
        .map(|index| format!(r"C:\Synthetic\P{index}"))
        .collect::<Vec<_>>()
        .join(";");
    assert_eq!(
        parse_clap_path_hint(&many),
        Err(PathListError::TooManyEntries)
    );
    let too_long = format!(r"C:\Synthetic\{}", "a".repeat(MAX_CLAP_PATH_HINT_UTF16));
    assert_eq!(parse_clap_path_hint(&too_long), Err(PathListError::TooLong));
}

#[test]
fn roots_are_deduplicated_by_opened_identity_and_each_handle_is_closed() {
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 777));
    h.port.create_dir(2, FileIdentity::new(1, 778));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_root(SYNTHETIC_ROOT_B, 1);
    h.port.add_root(r"C:\Synthetic\Other", 2);
    h.port.add_entry(1, file_entry("Bass.dll", 31));
    h.port.add_entry(2, file_entry("Lead.clap", 32));
    let report = h.run(&[
        root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT),
        root(RootSourceKind::UserFolder, SYNTHETIC_ROOT_B),
        root(RootSourceKind::ClapStandard, r"C:\Synthetic\Other"),
    ]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.roots().len(), 3);
    assert_eq!(report.roots()[0].status, RootStatus::Scanned);
    assert_eq!(
        report.roots()[1].status,
        RootStatus::Deduplicated { first_index: 0 }
    );
    assert_eq!(report.roots()[2].status, RootStatus::Scanned);
    assert_eq!(report.artifacts().len(), 2);
    assert_eq!(report.counts().roots_deduplicated, 1);
    assert_eq!(report.counts().roots_scanned, 2);
    // Every root open allocated a handle (including the duplicate), all closed.
    assert_eq!(
        h.port
            .events
            .iter()
            .filter(|event| event.as_str() == "open_root")
            .count(),
        3
    );
    h.assert_handles_closed();
}

#[test]
fn overlapping_parent_and_child_roots_are_duplicate_coverage_not_cycles_in_either_order() {
    const CHILD_ROOT: &str = r"C:\Synthetic\Plugins\Sub";

    let build = || {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_root(CHILD_ROOT, 2);
        h.port.add_entry(1, file_entry("Root.dll", 31));
        h.port.add_entry(1, dir_entry("Sub", 20));
        h.port.add_child(1, "Sub", 2);
        h.port.add_entry(2, file_entry("Child.clap", 32));
        h
    };

    // Parent root scanned first, child root second: child root is duplicate
    // coverage already witnessed under root 0.
    let mut parent_first = build();
    let report = parent_first.run(&[
        root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT),
        root(RootSourceKind::UserFolder, CHILD_ROOT),
    ]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.reason(), None);
    assert_eq!(report.artifacts().len(), 2);
    assert_eq!(report.roots().len(), 2);
    assert_eq!(report.roots()[0].status, RootStatus::Scanned);
    assert_eq!(
        report.roots()[0].directory_identity(),
        Some(FileIdentity::new(1, 10))
    );
    assert_eq!(report.roots()[0].path().as_str(), SYNTHETIC_ROOT);
    assert_eq!(
        report.roots()[1].status,
        RootStatus::Deduplicated { first_index: 0 }
    );
    assert_eq!(
        report.roots()[1].directory_identity(),
        Some(FileIdentity::new(1, 20))
    );
    assert_eq!(report.roots()[1].path().as_str(), CHILD_ROOT);
    let root_artifact = report
        .artifacts()
        .iter()
        .find(|artifact| artifact.display_label().as_str() == "Root")
        .unwrap();
    assert_eq!(root_artifact.root_index(), 0);
    assert_eq!(root_artifact.relative_path(), "Root.dll");
    let child_artifact = report
        .artifacts()
        .iter()
        .find(|artifact| artifact.display_label().as_str() == "Child")
        .unwrap();
    assert_eq!(child_artifact.root_index(), 0);
    assert_eq!(child_artifact.relative_path(), r"Sub\Child.clap");
    assert_eq!(report.counts().roots_scanned, 1);
    assert_eq!(report.counts().roots_deduplicated, 1);
    assert_eq!(report.counts().visited_entries, 3);
    assert_eq!(report.counts().candidate_artifacts, 2);
    parent_first.assert_handles_closed();

    // Child root scanned first, parent root second: parent reaches the child
    // directory identity as duplicate coverage, skips only that subtree, and
    // keeps its own sibling artifacts; the child subtree is attributed to root 0.
    let mut child_first = build();
    let report = child_first.run(&[
        root(RootSourceKind::UserFolder, CHILD_ROOT),
        root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT),
    ]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.reason(), None);
    assert_eq!(report.artifacts().len(), 2);
    assert_eq!(report.roots().len(), 2);
    assert_eq!(report.roots()[0].status, RootStatus::Scanned);
    assert_eq!(report.roots()[1].status, RootStatus::Scanned);
    let child_artifact = report
        .artifacts()
        .iter()
        .find(|artifact| artifact.display_label().as_str() == "Child")
        .unwrap();
    assert_eq!(child_artifact.root_index(), 0);
    assert_eq!(child_artifact.relative_path(), "Child.clap");
    let root_artifact = report
        .artifacts()
        .iter()
        .find(|artifact| artifact.display_label().as_str() == "Root")
        .unwrap();
    assert_eq!(root_artifact.root_index(), 1);
    assert_eq!(root_artifact.relative_path(), "Root.dll");
    assert_eq!(report.counts().roots_scanned, 2);
    assert_eq!(report.counts().roots_deduplicated, 0);
    assert_eq!(report.counts().visited_entries, 3);
    assert_eq!(report.counts().candidate_artifacts, 2);
    child_first.assert_handles_closed();
}

#[test]
fn reparse_offline_and_recall_entries_refuse_the_whole_refresh_without_partial_results() {
    for flag in ["reparse", "offline", "recall"] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, dir_entry("Good.vst3", 20));
        h.port
            .set_sidecar(2, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
        let mut refused = file_entry("Link.dll", 33);
        match flag {
            "reparse" => refused.reparse_point = true,
            "offline" => refused.offline = true,
            _ => refused.recall = true,
        }
        h.port.add_entry(1, refused);
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        let (expected_outcome, expected_reason) = match flag {
            "reparse" => (RefreshOutcome::Partial, ReasonCode::ReparsePoint),
            _ => (RefreshOutcome::Partial, ReasonCode::OfflineOrRecall),
        };
        assert_eq!(report.outcome(), expected_outcome);
        assert_eq!(report.reason(), Some(expected_reason));
        assert!(report.artifacts().is_empty());
        assert!(report.roots().is_empty());
        assert_eq!(report.counts().candidate_artifacts, 1);
        h.assert_handles_closed();
    }
}

#[test]
fn root_and_child_port_errors_map_to_fixed_outcomes_and_release_handles() {
    for (error, outcome, reason) in [
        (
            PortError::AccessDenied,
            RefreshOutcome::Partial,
            ReasonCode::AccessDenied,
        ),
        (
            PortError::Offline,
            RefreshOutcome::Partial,
            ReasonCode::OfflineOrRecall,
        ),
        (
            PortError::Recall,
            RefreshOutcome::Partial,
            ReasonCode::OfflineOrRecall,
        ),
        (
            PortError::ReparsePoint,
            RefreshOutcome::Partial,
            ReasonCode::ReparsePoint,
        ),
        (
            PortError::Unreadable,
            RefreshOutcome::Partial,
            ReasonCode::Unreadable,
        ),
        (
            PortError::Replaced,
            RefreshOutcome::Failed,
            ReasonCode::Replaced,
        ),
    ] {
        let mut h = Harness::new();
        h.port.add_root_error(SYNTHETIC_ROOT, error);
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), outcome);
        assert_eq!(report.reason(), Some(reason));
        assert!(report.artifacts().is_empty());
        h.assert_handles_closed();
    }

    for (error, outcome, reason) in [
        (
            PortError::AccessDenied,
            RefreshOutcome::Partial,
            ReasonCode::AccessDenied,
        ),
        (
            PortError::Offline,
            RefreshOutcome::Partial,
            ReasonCode::OfflineOrRecall,
        ),
        (
            PortError::ReparsePoint,
            RefreshOutcome::Partial,
            ReasonCode::ReparsePoint,
        ),
        (
            PortError::Unreadable,
            RefreshOutcome::Partial,
            ReasonCode::Unreadable,
        ),
        (
            PortError::Replaced,
            RefreshOutcome::Failed,
            ReasonCode::Replaced,
        ),
    ] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, file_entry("Bass.dll", 31));
        h.port.add_entry(1, dir_entry("Sub", 20));
        h.port.set_child_error(1, "Sub", error);
        let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), outcome);
        assert_eq!(report.reason(), Some(reason));
        assert!(report.artifacts().is_empty());
        h.assert_handles_closed();
    }

    // Directory open returning Missing after listing is a replaced failure.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Sub", 20));
    h.port.set_child_missing(1, "Sub");
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Failed);
    assert_eq!(report.reason(), Some(ReasonCode::Replaced));
    h.assert_handles_closed();
}

#[test]
fn directory_identity_mismatch_and_cycles_fail_closed_without_loops() {
    // Mismatch between listed entry identity and opened child identity.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 999));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Swapped", 20));
    h.port.add_child(1, "Swapped", 2);
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Failed);
    assert_eq!(report.reason(), Some(ReasonCode::Replaced));
    assert!(report.artifacts().is_empty());
    h.assert_handles_closed();

    // Child directory resolves back to the root identity: cycle, no listing.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Loop", 10));
    h.port.add_child(1, "Loop", 1);
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::CycleDetected));
    assert!(report.artifacts().is_empty());
    assert_eq!(report.counts().visited_entries, 1);
    h.assert_handles_closed();
}

#[test]
fn invalid_entry_names_and_extension_only_candidates_are_coverage_gaps() {
    for name in [
        "",
        ".",
        "..",
        "bad/name",
        "bad\\name",
        "bad:stream",
        "bad*name",
        "trailing.",
        "trailing ",
        "CON",
        "bad\u{202e}name",
    ] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, file_entry(name, 2));
        let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Partial, "{name:?}");
        assert_eq!(
            report.reason(),
            Some(ReasonCode::InvalidEntryName),
            "{name:?}"
        );
        assert!(report.artifacts().is_empty());
        h.assert_handles_closed();
    }
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry(".dll", 2));
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::InvalidEntryName));
    h.assert_handles_closed();
}

#[test]
fn reserved_device_zero_aliases_are_rejected_for_roots_and_entries() {
    for path in [
        r"C:\Synthetic\COM0",
        r"C:\Synthetic\LPT0",
        r"C:\Synthetic\COM0.vst3",
        r"C:\Synthetic\com0.dll",
        r"C:\Synthetic\LPT0 .clap",
    ] {
        assert_eq!(
            RootPath::parse(path),
            Err(PathRejection::InvalidComponent),
            "{path:?}"
        );
        assert_eq!(
            RootSpec::new(RootSourceKind::UserFolder, path).err(),
            Some(PathRejection::InvalidComponent),
            "{path:?}"
        );
    }
    for path in [
        r"C:\Synthetic\COM10",
        r"C:\Synthetic\COM0a",
        r"C:\Synthetic\LPT00",
    ] {
        assert_eq!(RootPath::parse(path).unwrap().as_str(), path);
    }

    for name in ["COM0.dll", "LPT0.vst3", "com0.clap", "COM0 .dll"] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, file_entry(name, 2));
        let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Partial, "{name:?}");
        assert_eq!(
            report.reason(),
            Some(ReasonCode::InvalidEntryName),
            "{name:?}"
        );
        assert!(report.artifacts().is_empty(), "{name:?}");
        h.assert_handles_closed();
    }

    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("COM10.dll", 2));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 1);
    h.assert_handles_closed();
}

#[test]
fn candidate_names_that_normalize_to_an_empty_label_are_coverage_gaps() {
    for name in ["   .dll", "\u{00a0}.clap", "\u{3000}.vst3"] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, file_entry(name, 2));
        let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), RefreshOutcome::Partial, "{name:?}");
        assert_eq!(
            report.reason(),
            Some(ReasonCode::InvalidEntryName),
            "{name:?}"
        );
        assert!(report.artifacts().is_empty(), "{name:?}");
        assert_eq!(report.counts().candidate_artifacts, 0, "{name:?}");
        h.assert_handles_closed();
    }

    // A tightened display-byte budget can truncate the first scalar away too.
    let mut h = Harness::new();
    h.budgets.max_display_text_bytes = 1;
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("\u{1F600}.dll", 2));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::InvalidEntryName));
    assert!(report.artifacts().is_empty());
    assert_eq!(report.counts().candidate_artifacts, 0);
    h.assert_handles_closed();

    // Surrounding whitespace is trimmed, so a non-empty stem still records.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("  Alpha  .dll", 2));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 1);
    assert_eq!(report.artifacts()[0].display_label().as_str(), "Alpha");
    h.assert_handles_closed();
}

#[test]
fn unreadable_entry_enumeration_errors_discard_results_and_close_nested_handles() {
    for (error, outcome, reason) in [
        (
            PortError::AccessDenied,
            RefreshOutcome::Partial,
            ReasonCode::AccessDenied,
        ),
        (
            PortError::Offline,
            RefreshOutcome::Partial,
            ReasonCode::OfflineOrRecall,
        ),
        (
            PortError::Recall,
            RefreshOutcome::Partial,
            ReasonCode::OfflineOrRecall,
        ),
        (
            PortError::ReparsePoint,
            RefreshOutcome::Partial,
            ReasonCode::ReparsePoint,
        ),
        (
            PortError::Unreadable,
            RefreshOutcome::Partial,
            ReasonCode::Unreadable,
        ),
        (
            PortError::Replaced,
            RefreshOutcome::Failed,
            ReasonCode::Replaced,
        ),
    ] {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_entry(1, file_entry("Kept.dll", 2));
        h.port.set_next_entry_error(1, 1, error);
        let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
        assert_eq!(report.outcome(), outcome, "{error:?}");
        assert_eq!(report.reason(), Some(reason), "{error:?}");
        assert!(report.artifacts().is_empty(), "{error:?}");
        assert!(report.roots().is_empty(), "{error:?}");
        assert_eq!(report.counts().candidate_artifacts, 1, "{error:?}");
        assert_eq!(report.counts().visited_entries, 1, "{error:?}");
        h.assert_handles_closed();
    }

    // Immediate enumeration failure with no observations still closes the root.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.set_next_entry_error(1, 0, PortError::Unreadable);
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::Unreadable));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(report.counts().candidate_artifacts, 0);
    assert_eq!(report.counts().visited_entries, 0);
    h.assert_handles_closed();

    // Failure inside a nested directory closes both child and root handles.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Nested", 20));
    h.port.add_child(1, "Nested", 2);
    h.port.add_entry(2, file_entry("Inner.clap", 3));
    h.port.set_next_entry_error(2, 1, PortError::Unreadable);
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::Unreadable));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(report.counts().candidate_artifacts, 1);
    assert_eq!(report.counts().visited_entries, 2);
    h.assert_handles_closed();
}

#[test]
fn invalid_nested_entry_names_discard_partial_artifacts_and_close_handles() {
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("Root.dll", 2));
    h.port.add_entry(1, dir_entry("Nested", 20));
    h.port.add_child(1, "Nested", 2);
    h.port.add_entry(2, file_entry("Inner.clap", 3));
    h.port.add_entry(2, file_entry("bad/name.dll", 4));
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::InvalidEntryName));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(report.counts().candidate_artifacts, 2);
    assert_eq!(report.counts().visited_entries, 4);
    h.assert_handles_closed();
}

#[test]
fn one_bad_sidecar_does_not_suppress_sibling_artifact_metadata() {
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.create_dir(3, FileIdentity::new(1, 30));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Broken.vst3", 20));
    h.port.add_entry(1, dir_entry("Healthy.vst3", 30));
    h.port.set_sidecar(
        2,
        ModuleInfoLocation::Resources,
        SidecarFixture::Error(PortError::Unreadable),
    );
    h.port
        .set_sidecar(3, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 2);
    let broken = report
        .artifacts()
        .iter()
        .find(|artifact| artifact.display_label().as_str() == "Broken")
        .unwrap();
    assert_eq!(broken.metadata_status(), MetadataStatus::Unreadable);
    assert_eq!(broken.verification(), Verification::FilenameOnly);
    assert!(broken.module_info().is_none());
    let healthy = report
        .artifacts()
        .iter()
        .find(|artifact| artifact.display_label().as_str() == "Healthy")
        .unwrap();
    assert_eq!(healthy.metadata_status(), MetadataStatus::Valid);
    assert_eq!(healthy.verification(), Verification::MetadataBacked);
    assert_eq!(healthy.declared_classes().len(), 1);
    assert_eq!(report.counts().declared_classes, 1);
    h.assert_handles_closed();
}

#[test]
fn report_ordering_is_deterministic_by_roots_then_depth_first_entries() {
    let run = || {
        let mut h = Harness::new();
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.create_dir(2, FileIdentity::new(1, 20));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        h.port.add_root(SYNTHETIC_ROOT_B, 1);
        h.port.add_entry(1, file_entry("First.dll", 31));
        h.port.add_entry(1, dir_entry("Nested", 20));
        h.port.add_child(1, "Nested", 2);
        h.port.add_entry(2, file_entry("Inner.clap", 32));
        h.port.add_entry(2, file_entry("Deeper.txt", 34));
        h.port.add_entry(1, file_entry("Last.dll", 33));
        let report = h.run(&[
            root(RootSourceKind::UserFolder, SYNTHETIC_ROOT),
            root(RootSourceKind::UserFolder, SYNTHETIC_ROOT_B),
            root(RootSourceKind::Vst3Standard, r"C:\Synthetic\Missing"),
        ]);
        h.assert_handles_closed();
        report
    };
    let first = run();
    let second = run();
    assert_eq!(first, second);
    assert_eq!(first.outcome(), RefreshOutcome::Complete);
    assert_eq!(
        first
            .artifacts()
            .iter()
            .map(|artifact| artifact.relative_path())
            .collect::<Vec<_>>(),
        vec!["First.dll", r"Nested\Inner.clap", "Last.dll"]
    );
    assert!(
        first
            .artifacts()
            .iter()
            .all(|artifact| artifact.root_index() == 0)
    );
    assert_eq!(first.roots().len(), 3);
    assert_eq!(first.roots()[0].status, RootStatus::Scanned);
    assert_eq!(
        first.roots()[1].status,
        RootStatus::Deduplicated { first_index: 0 }
    );
    assert_eq!(first.roots()[2].status, RootStatus::Missing);
    assert_eq!(first.counts().roots_scanned, 1);
    assert_eq!(first.counts().roots_deduplicated, 1);
    assert_eq!(first.counts().roots_missing, 1);
    assert_eq!(first.counts().candidate_artifacts, 3);
    assert_eq!(first.counts().visited_entries, 5);
}

#[test]
fn count_depth_artifact_path_and_root_budgets_are_enforced_without_partial_results() {
    // Root limit: no port I/O occurs.
    let mut h = Harness::new();
    h.budgets.max_active_roots = 1;
    let report = h.run(&[
        root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT),
        root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT_B),
    ]);
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::RootLimit));
    assert!(report.artifacts().is_empty());
    assert!(h.port.events.is_empty());
    assert_eq!(report.counts().roots_seen, 2);

    // Exact entry budget succeeds; one more entry is limited.
    for (entries, expected_reason) in [(2usize, None), (3usize, Some(ReasonCode::EntryLimit))] {
        let mut h = Harness::new();
        h.budgets.max_visited_entries = 2;
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        for index in 0..entries {
            h.port.add_entry(
                1,
                file_entry(&format!("File{index}.txt"), 100 + index as u64),
            );
        }
        let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
        match expected_reason {
            None => assert_eq!(report.outcome(), RefreshOutcome::Complete),
            Some(reason) => {
                assert_eq!(report.outcome(), RefreshOutcome::Limited);
                assert_eq!(report.reason(), Some(reason));
                assert!(report.artifacts().is_empty());
            }
        }
        h.assert_handles_closed();
    }

    // Depth limit: a directory whose children would exceed depth is refused.
    let mut h = Harness::new();
    h.budgets.max_directory_depth = 2;
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.create_dir(3, FileIdentity::new(1, 30));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("One", 20));
    h.port.add_child(1, "One", 2);
    h.port.add_entry(2, dir_entry("Two", 30));
    h.port.add_child(2, "Two", 3);
    h.port.add_entry(3, file_entry("TooDeep.dll", 40));
    let report = h.run(&[root(RootSourceKind::UserFolder, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::DepthLimit));
    assert!(report.artifacts().is_empty());
    h.assert_handles_closed();

    // Artifact limit: exact budget succeeds; one more candidate is limited
    // before inspecting its metadata.
    for (candidates, expected_reason) in [(2usize, None), (3usize, Some(ReasonCode::ArtifactLimit))]
    {
        let mut h = Harness::new();
        h.budgets.max_candidate_artifacts = 2;
        h.port.create_dir(1, FileIdentity::new(1, 10));
        h.port.add_root(SYNTHETIC_ROOT, 1);
        for index in 0..candidates {
            h.port.add_entry(
                1,
                file_entry(&format!("Plug{index}.dll"), 100 + index as u64),
            );
        }
        let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
        match expected_reason {
            None => {
                assert_eq!(report.outcome(), RefreshOutcome::Complete);
                assert_eq!(report.artifacts().len(), 2);
            }
            Some(reason) => {
                assert_eq!(report.outcome(), RefreshOutcome::Limited);
                assert_eq!(report.reason(), Some(reason));
                assert!(report.artifacts().is_empty());
            }
        }
        h.assert_handles_closed();
    }

    // Aggregate path budget: enough for root + first file, not second file.
    let mut h = Harness::new();
    h.budgets.max_total_path_utf16 = SYNTHETIC_ROOT.encode_utf16().count() + 1 + 7 + 1;
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("One.dll", 2));
    h.port.add_entry(1, file_entry("Two.dll", 3));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::PathLimit));
    assert!(report.artifacts().is_empty());
    h.assert_handles_closed();

    // Lowered per-path budget triggers path_limit before opening a root.
    let mut h = Harness::new();
    h.budgets.max_root_path_utf16 = 4;
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::PathLimit));
    assert!(h.port.events.is_empty());
}

#[test]
fn cooperative_deadline_is_inclusive_at_sixty_seconds_and_releases_handles() {
    // Just before the deadline: complete.
    let mut h = Harness::new();
    h.clock.set(5_000);
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("Bass.dll", 2));
    h.port.clock_hook = Some((
        2, // after next_entry returns the entry
        h.clock.clone(),
        5_000 + DISCOVERY_DEADLINE_MS - 1,
    ));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 1);
    h.assert_handles_closed();

    // Exactly at the deadline after the first I/O call: limited, no artifacts.
    let mut h = Harness::new();
    h.clock.set(5_000);
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("Bass.dll", 2));
    h.port.clock_hook = Some((1, h.clock.clone(), 5_000 + DISCOVERY_DEADLINE_MS));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::TimeLimit));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(report.counts().elapsed_ms, DISCOVERY_DEADLINE_MS);
    assert_eq!(
        h.port
            .events
            .iter()
            .filter(|event| event.starts_with("next_entry"))
            .count(),
        0
    );
    h.assert_handles_closed();

    // Deadline reached during sidecar read discards the artifact and closes the
    // bundle and root handles before publication.
    let mut h = Harness::new();
    h.clock.set(1_000);
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Slow.vst3", 20));
    h.port
        .set_sidecar(2, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
    // Calls: 1 open_root, 2 next_entry (entry), 3 open_child bundle, 4 read_sidecar.
    h.port.clock_hook = Some((4, h.clock.clone(), 1_000 + DISCOVERY_DEADLINE_MS));
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::TimeLimit));
    assert!(report.artifacts().is_empty());
    h.assert_handles_closed();
}

#[test]
fn cooperative_cancellation_boundaries_discard_work_and_release_handles() {
    // Cancelled before start: zero port calls.
    let mut h = Harness::new();
    h.cancel.cancel();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(report.reason(), Some(ReasonCode::Cancelled));
    assert!(h.port.events.is_empty());
    assert!(report.artifacts().is_empty());

    // Cancelled after open_root: root handle is closed and nothing is listed.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("Bass.dll", 2));
    h.port.cancel_hook = Some((1, h.cancel.clone()));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(report.reason(), Some(ReasonCode::Cancelled));
    assert!(report.artifacts().is_empty());
    assert_eq!(
        h.port
            .events
            .iter()
            .filter(|event| event.starts_with("next_entry"))
            .count(),
        0
    );
    h.assert_handles_closed();

    // Cancelled after an artifact was already observed: no partial result.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, file_entry("First.dll", 2));
    h.port.add_entry(1, file_entry("Second.dll", 3));
    // Calls: 1 open_root, 2 next_entry (First), 3 next_entry (Second).
    h.port.cancel_hook = Some((3, h.cancel.clone()));
    let report = h.run(&[root(RootSourceKind::Vst2Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(report.reason(), Some(ReasonCode::Cancelled));
    assert!(report.artifacts().is_empty());
    assert_eq!(report.counts().candidate_artifacts, 1);
    h.assert_handles_closed();

    // Cancelled during sidecar read: bundle and root handles close.
    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Cancel.vst3", 20));
    h.port
        .set_sidecar(2, ModuleInfoLocation::Resources, read(VALID_MODULEINFO));
    h.port.cancel_hook = Some((4, h.cancel.clone()));
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(report.reason(), Some(ReasonCode::Cancelled));
    assert!(report.artifacts().is_empty());
    h.assert_handles_closed();
}

#[test]
fn invalid_budgets_fail_before_any_clock_or_port_work() {
    let mut h = Harness::new();
    h.budgets.max_active_roots = MAX_ACTIVE_ROOTS + 1;
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Failed);
    assert_eq!(report.reason(), Some(ReasonCode::InvalidBudget));
    assert!(report.artifacts().is_empty());
    assert!(h.port.events.is_empty());
    assert_eq!(report.inventory_version(), INVENTORY_VERSION);
    assert_eq!(report.normalization_version(), NORMALIZATION_VERSION);
}

#[test]
fn canonical_uid_normalization_accepts_braces_and_hyphens_only() {
    let expected = "vst3:BD58B550F9E5634E9D2EFF39EA0927B1";
    for input in [
        "BD58B550F9E5634E9D2EFF39EA0927B1",
        "bd58b550f9e5634e9d2eff39ea0927b1",
        "{BD58B550F9E5634E9D2EFF39EA0927B1}",
        "{bd58b550-f9e5-634e-9d2e-ff39ea0927b1}",
        "bd58b550-f9e5-634e-9d2e-ff39ea0927b1",
        "-BD58B550-F9E5-634E-9D2E-FF39EA0927B1-",
    ] {
        let normalized = CanonicalClassUid::parse(input).unwrap();
        assert_eq!(normalized.as_str(), expected, "{input}");
        assert_eq!(normalized.hex(), "BD58B550F9E5634E9D2EFF39EA0927B1");
    }
    for (input, error) in [
        ("", ClassUidError::Empty),
        (
            "vst3:BD58B550F9E5634E9D2EFF39EA0927B1",
            ClassUidError::InvalidCharacter,
        ),
        (
            "BD58B550F9E5634E9D2EFF39EA0927B",
            ClassUidError::WrongLength,
        ),
        (
            "BD58B550F9E5634E9D2EFF39EA0927B1F",
            ClassUidError::WrongLength,
        ),
        (
            "BD58B550F9E5634E9D2EFF39EA0927BX",
            ClassUidError::InvalidCharacter,
        ),
        (
            " BD58B550F9E5634E9D2EFF39EA0927B1",
            ClassUidError::InvalidCharacter,
        ),
        (
            "{BD58B550F9E5634E9D2EFF39EA0927B1",
            ClassUidError::InvalidBraces,
        ),
        (
            "BD58B550F9E5634E9D2EFF39EA0927B1}",
            ClassUidError::InvalidBraces,
        ),
        ("{}", ClassUidError::WrongLength),
    ] {
        assert_eq!(CanonicalClassUid::parse(input), Err(error), "{input:?}");
    }
}

#[test]
fn plugin_kind_is_derived_only_from_explicit_exact_sub_categories() {
    assert_eq!(derive_plugin_kind(["Instrument"]), PluginKind::Instrument);
    assert_eq!(derive_plugin_kind(["Synth"]), PluginKind::Instrument);
    assert_eq!(derive_plugin_kind(["Fx"]), PluginKind::Effect);
    assert_eq!(derive_plugin_kind(["Fx", "Synth"]), PluginKind::Unknown);
    assert_eq!(derive_plugin_kind(["instrument"]), PluginKind::Unknown);
    assert_eq!(derive_plugin_kind(["synth"]), PluginKind::Unknown);
    assert_eq!(derive_plugin_kind(["Effect"]), PluginKind::Unknown);
    assert_eq!(derive_plugin_kind(["Drums"]), PluginKind::Unknown);
    assert_eq!(derive_plugin_kind([] as [&str; 0]), PluginKind::Unknown);

    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("SynthName.vst3", 20));
    let no_subcategories = r#"{"Name":"SynthName Fx","Classes":[{"CID":"22222222222222222222222222222222","Category":"Audio Module Class","Name":"Synth Effect","Vendor":"Fx Vendor"}]}"#;
    h.port
        .set_sidecar(2, ModuleInfoLocation::Resources, read(no_subcategories));
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(
        report.artifacts()[0].declared_classes()[0].kind,
        PluginKind::Unknown
    );
}

#[test]
fn display_text_trimming_bounds_and_inert_escaping_are_display_only() {
    assert_eq!(normalize_display_text("  Alpha\t").as_str(), "Alpha");
    assert_eq!(normalize_display_text("  a  b  ").as_str(), "a  b");
    assert_eq!(
        normalize_display_text("MiXeD.CaSe-1.2").as_str(),
        "MiXeD.CaSe-1.2"
    );
    // No Unicode normalization/folding.
    assert_ne!(
        normalize_display_text("\u{00e9}"),
        normalize_display_text("e\u{0301}")
    );
    let ascii = normalize_display_text(&"a".repeat(300));
    assert_eq!(ascii.as_str(), "a".repeat(MAX_DISPLAY_TEXT_UTF16));
    assert_eq!(ascii.len_bytes(), MAX_DISPLAY_TEXT_UTF16);
    assert_eq!(ascii.len_utf16(), MAX_DISPLAY_TEXT_UTF16);
    let two_byte = normalize_display_text(&"\u{00e9}".repeat(200));
    assert_eq!(two_byte.len_utf16(), MAX_DISPLAY_TEXT_UTF16);
    assert_eq!(two_byte.len_bytes(), MAX_DISPLAY_TEXT_UTF16 * 2);
    let emoji = normalize_display_text(&"\u{1F600}".repeat(100));
    assert_eq!(emoji.len_utf16(), MAX_DISPLAY_TEXT_UTF16);
    assert_eq!(emoji.len_bytes(), MAX_DISPLAY_TEXT_BYTES);
    assert_eq!(emoji.as_str().chars().count(), 64);
    let budgets = InventoryBudgets {
        max_display_text_bytes: 5,
        max_display_text_utf16: 4,
        ..InventoryBudgets::default()
    };
    // 4 UTF-16 units allows two emoji (8 bytes > 5), so truncation stops after
    // one emoji at both limits without splitting a scalar.
    assert_eq!(
        normalize_display_text_with_budgets("\u{1F600}\u{1F600}", &budgets).as_str(),
        "\u{1F600}"
    );

    assert_eq!(escape_inert_text("a\nb\u{202e}c"), "a\\u000ab\\u202ec");
    assert_eq!(
        escape_inert_text(
            "\0\u{007f}\u{0085}\u{061c}\u{200e}\u{200f}\u{2028}\u{2029}\u{2066}\u{2069}"
        ),
        "\\u0000\\u007f\\u0085\\u061c\\u200e\\u200f\\u2028\\u2029\\u2066\\u2069"
    );
    assert_eq!(
        escape_inert_text("<img src=x onerror=alert(1)> \u{00e9}"),
        "<img src=x onerror=alert(1)> \u{00e9}"
    );
}

#[test]
fn json5_parser_supports_bounded_json5_features_without_evaluation() {
    let budgets = InventoryBudgets::default();
    let text = r#"{
        // line comment
        unquoted: 'single\n\x41\u0042\u{1F600}',
        pair: "\uD83D\uDE00",
        continued: "line\
next",
        trailing: [1, +2, -0x1f, .5, 1., 1e2, -2.5E-2, true, false, null,],
        /* block
           comment */
        "nested": { "a": [ { "b": 0 } ] },
    }"#;
    let value = parse_json5(text, &budgets).unwrap();
    let Json5Value::Object(object) = value else {
        panic!("expected object");
    };
    assert_eq!(
        object.get("unquoted"),
        Some(&Json5Value::String("single\nAB\u{1F600}".to_owned()))
    );
    assert_eq!(
        object.get("pair"),
        Some(&Json5Value::String("\u{1F600}".to_owned()))
    );
    assert_eq!(
        object.get("continued"),
        Some(&Json5Value::String("linenext".to_owned()))
    );
    assert!(
        matches!(object.get("trailing"), Some(Json5Value::Array(values)) if values.len() == 10)
    );
    // Keys can use unicode escapes and BOM/Unicode whitespace is accepted.
    let escaped = parse_json5("\u{feff}{\u{004e}ame: \u{00a0}'ok'}", &budgets).unwrap();
    if let Json5Value::Object(object) = escaped {
        assert_eq!(
            object.get("Name"),
            Some(&Json5Value::String("ok".to_owned()))
        );
    } else {
        panic!("expected object");
    }
}

#[test]
fn json5_parser_rejects_non_finite_numbers_and_enforces_hard_bounds() {
    let defaults = InventoryBudgets::default();
    for non_finite in [
        "NaN",
        "Infinity",
        "+Infinity",
        "-Infinity",
        "+NaN",
        "-NaN",
        "{\"x\": NaN}",
        "{\"x\": -Infinity}",
    ] {
        assert_eq!(
            parse_json5(non_finite, &defaults),
            Err(ModuleInfoError::NonFiniteNumber),
            "{non_finite}"
        );
    }
    let malformed = [
        "",
        "{",
        "[1,] trailing",
        "{a:}",
        "{\"a\" 1}",
        "'unterminated",
        "/* unterminated",
        "{\"a\": 01}",
        "{\"a\": .}",
        "{\"a\": 1e}",
        "{\"a\": \"bad\\q\"}",
        "{\"a\": \"line\nbreak\"}",
        "{\"a\": \"\\uD800\"}",
        "{\"a\": \"\\u{110000}\"}",
        "{\"a\": \"\\u{}\"}",
        "{\"a\": \"\\01\"}",
        "{\"a\": 1} extra",
    ];
    for input in malformed {
        let result = parse_json5(input, &defaults);
        assert!(
            matches!(result, Err(ModuleInfoError::InvalidSyntax)),
            "{input:?} -> {result:?}"
        );
    }

    // Depth: two containers allowed at max_depth=2, three rejected.
    let depth_budgets = InventoryBudgets {
        json5_max_depth: 2,
        ..InventoryBudgets::default()
    };
    assert!(parse_json5("{\"a\": [1]}", &depth_budgets).is_ok());
    assert_eq!(
        parse_json5("{\"a\": [{\"b\": 1}]}", &depth_budgets),
        Err(ModuleInfoError::DepthLimit)
    );
    let deeply_nested = format!("{}1{}", "[".repeat(40), "]".repeat(40));
    assert_eq!(
        parse_json5(&deeply_nested, &defaults),
        Err(ModuleInfoError::DepthLimit)
    );

    // Token bound: count every token including punctuation.
    let token_budgets = InventoryBudgets {
        json5_max_tokens: 5,
        ..InventoryBudgets::default()
    };
    assert!(parse_json5("[1,2]", &token_budgets).is_ok());
    assert_eq!(
        parse_json5("[1,2,3]", &token_budgets),
        Err(ModuleInfoError::TokenLimit)
    );

    // String decoded byte bound.
    let string_budgets = InventoryBudgets {
        json5_max_string_bytes: 4,
        ..InventoryBudgets::default()
    };
    assert!(parse_json5("{\"a\":\"abcd\"}", &string_budgets).is_ok());
    assert_eq!(
        parse_json5("{\"a\":\"abcde\"}", &string_budgets),
        Err(ModuleInfoError::StringLimit)
    );
    assert_eq!(
        parse_json5("{\"a\":\"\\u00e9\\u00e9\\u00e9\"}", &string_budgets),
        Err(ModuleInfoError::StringLimit)
    );
    // Unquoted identifier keys obey the same decoded string bound.
    assert!(parse_json5("{abcd:1}", &string_budgets).is_ok());
    assert_eq!(
        parse_json5("{abcde:1}", &string_budgets),
        Err(ModuleInfoError::StringLimit)
    );
    assert_eq!(
        parse_json5("{abcd\\u0065:1}", &string_budgets),
        Err(ModuleInfoError::StringLimit)
    );
    let long_identifier_document = format!("{{{}:1}}", "a".repeat(JSON5_MAX_STRING_BYTES + 1));
    assert_eq!(
        parse_json5(&long_identifier_document, &defaults),
        Err(ModuleInfoError::StringLimit)
    );

    // Numeric literal length, exponent magnitude, and non-finite overflow.
    assert_eq!(
        parse_json5("1e309", &defaults),
        Err(ModuleInfoError::NumericBound)
    );
    assert_eq!(
        parse_json5("1e-309", &defaults),
        Err(ModuleInfoError::NumericBound)
    );
    let number_budgets = InventoryBudgets {
        json5_max_number_chars: 4,
        ..InventoryBudgets::default()
    };
    assert!(parse_json5("1e2", &number_budgets).is_ok());
    assert_eq!(
        parse_json5("12345", &number_budgets),
        Err(ModuleInfoError::NumericBound)
    );

    // Class count and sub-category count.
    let class_budgets = InventoryBudgets {
        max_declared_classes_per_module: 1,
        ..InventoryBudgets::default()
    };
    let two_classes = r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Controller"},{"CID":"22222222222222222222222222222222","Category":"Controller"}]}"#;
    assert_eq!(
        parse_moduleinfo(
            two_classes.as_bytes(),
            ModuleInfoLocation::Resources,
            &class_budgets
        ),
        Err(ModuleInfoError::ClassLimit)
    );
    let sub_budgets = InventoryBudgets {
        max_sub_categories_per_class: 1,
        ..InventoryBudgets::default()
    };
    let two_subcategories = r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":["Fx","Synth"]}]}"#;
    assert_eq!(
        parse_moduleinfo(
            two_subcategories.as_bytes(),
            ModuleInfoLocation::Resources,
            &sub_budgets
        ),
        Err(ModuleInfoError::SubCategoryLimit)
    );
}

#[test]
fn moduleinfo_requires_an_object_and_enforces_sidecar_byte_limit() {
    let budgets = InventoryBudgets::default();
    assert_eq!(
        parse_moduleinfo(b"[]", ModuleInfoLocation::Resources, &budgets),
        Err(ModuleInfoError::InvalidShape)
    );
    assert_eq!(
        parse_moduleinfo(b"\xff\xfe", ModuleInfoLocation::Resources, &budgets),
        Err(ModuleInfoError::InvalidUtf8)
    );
    assert_eq!(
        parse_moduleinfo(br#"{"Name": NaN}"#, ModuleInfoLocation::Resources, &budgets),
        Err(ModuleInfoError::NonFiniteNumber)
    );
    // Duplicate keys anywhere in the document are ambiguous and rejected.
    assert_eq!(
        parse_moduleinfo(
            br#"{"Name":"A","Name":"B"}"#,
            ModuleInfoLocation::Resources,
            &budgets
        ),
        Err(ModuleInfoError::DuplicateKey)
    );
    assert_eq!(
        parse_moduleinfo(
            br#"{"Classes":[{"CID":"11111111111111111111111111111111","CID":"22222222222222222222222222222222","Category":"Audio Module Class"}]}"#,
            ModuleInfoLocation::Resources,
            &budgets
        ),
        Err(ModuleInfoError::DuplicateKey)
    );
    let oversized = vec![b' '; MAX_MODULEINFO_BYTES + 1];
    assert_eq!(
        parse_moduleinfo(&oversized, ModuleInfoLocation::Resources, &budgets),
        Err(ModuleInfoError::ByteLimit)
    );
    let small = InventoryBudgets {
        max_moduleinfo_bytes: 16,
        ..InventoryBudgets::default()
    };
    assert_eq!(
        parse_moduleinfo(
            br#"{"Name":"longer than sixteen"}"#,
            ModuleInfoLocation::Legacy,
            &small
        ),
        Err(ModuleInfoError::ByteLimit)
    );
    // Error status mapping is fixed.
    assert_eq!(
        ModuleInfoError::InvalidSyntax.status(),
        MetadataStatus::Malformed
    );
    assert_eq!(
        ModuleInfoError::DuplicateKey.status(),
        MetadataStatus::Malformed
    );
    assert_eq!(
        ModuleInfoError::NonFiniteNumber.status(),
        MetadataStatus::Malformed
    );
    assert_eq!(
        ModuleInfoError::ByteLimit.status(),
        MetadataStatus::Oversized
    );
    assert_eq!(
        ModuleInfoError::DepthLimit.status(),
        MetadataStatus::Oversized
    );
    assert_eq!(
        ModuleInfoError::TokenLimit.status(),
        MetadataStatus::Oversized
    );
    assert_eq!(
        ModuleInfoError::StringLimit.status(),
        MetadataStatus::Oversized
    );
    assert_eq!(
        ModuleInfoError::NumericBound.status(),
        MetadataStatus::Oversized
    );
    assert_eq!(
        ModuleInfoError::ClassLimit.status(),
        MetadataStatus::Oversized
    );
    assert_eq!(
        ModuleInfoError::SubCategoryLimit.status(),
        MetadataStatus::Oversized
    );
}

#[test]
fn malformed_metadata_never_yields_partial_classes_or_module_fields() {
    let budgets = InventoryBudgets::default();
    // First class is valid, second class is malformed: whole document fails.
    let partial = r#"{
      "Name": "Partial",
      "Classes": [
        {"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Name":"Good"},
        {"CID":"not-valid","Category":"Audio Module Class","Name":"Bad"}
      ]
    }"#;
    assert_eq!(
        parse_moduleinfo(partial.as_bytes(), ModuleInfoLocation::Resources, &budgets),
        Err(ModuleInfoError::InvalidUid)
    );
    // Unknown fields with valid JSON5 shapes are ignored, never exposed.
    let unknown = r#"{
      "Name": "Known",
      "URL": "https://example.invalid/private",
      "E-Mail": "private@example.invalid",
      "Classes": []
    }"#;
    let info =
        parse_moduleinfo(unknown.as_bytes(), ModuleInfoLocation::Resources, &budgets).unwrap();
    assert_eq!(info.name.as_ref().unwrap().as_str(), "Known");
    assert!(info.classes.is_empty());
    assert!(info.factory_vendor.is_none());
}

#[test]
fn escaped_nul_in_extracted_metadata_is_malformed_without_partial_claims() {
    let budgets = InventoryBudgets::default();
    let malformed = [
        r#"{"Name":"Alpha\u0000Beta"}"#,
        r#"{"Version":"1\0.2"}"#,
        r#"{"Factory Info":{"Vendor":"\x00Vendor"}}"#,
        r#"{"Factory Info":{"Vendor":"Vendor\u{0}"}}"#,
        r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Name":"Bad\u0000Name"}]}"#,
        r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Vendor":"Bad\0Vendor"}]}"#,
        r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Version":"1\u{0}"}]}"#,
        r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":["Fx","Bad\u0000Sub"]}]}"#,
    ];
    for document in malformed {
        let result = parse_moduleinfo(document.as_bytes(), ModuleInfoLocation::Resources, &budgets);
        assert_eq!(
            result,
            Err(ModuleInfoError::InvalidShape),
            "document {document:?}"
        );
        assert_eq!(result.unwrap_err().status(), MetadataStatus::Malformed);
    }
    // Discarded unknown fields may contain escaped NUL without blocking valid
    // allowlisted metadata.
    let unknown = parse_moduleinfo(
        br#"{"Name":"Known","URL":"https://example.invalid/\u0000"}"#,
        ModuleInfoLocation::Resources,
        &budgets,
    )
    .expect("unknown NUL field is discarded");
    assert_eq!(unknown.name.as_ref().unwrap().as_str(), "Known");

    let mut h = Harness::new();
    h.port.create_dir(1, FileIdentity::new(1, 10));
    h.port.create_dir(2, FileIdentity::new(1, 20));
    h.port.add_root(SYNTHETIC_ROOT, 1);
    h.port.add_entry(1, dir_entry("Escaped.vst3", 20));
    h.port.set_sidecar(
        2,
        ModuleInfoLocation::Resources,
        read(r#"{"Name":"Bad\u0000Name"}"#),
    );
    let report = h.run(&[root(RootSourceKind::Vst3Standard, SYNTHETIC_ROOT)]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    let artifact = &report.artifacts()[0];
    assert_eq!(artifact.metadata_status(), MetadataStatus::Malformed);
    assert_eq!(artifact.verification(), Verification::FilenameOnly);
    assert!(artifact.module_info().is_none());
    assert!(artifact.declared_classes().is_empty());
    h.assert_handles_closed();
}

#[test]
fn declared_class_duplicate_detection_uses_canonical_uids_and_ignores_non_audio_classes() {
    let budgets = InventoryBudgets::default();
    let controller_and_declared = r#"{
      "Classes": [
        {"CID":"bd58b550-f9e5-634e-9d2e-ff39ea0927b1","Category":"Controller Class","Name":"Ignored"},
        {"CID":"{BD58B550-F9E5-634E-9D2E-FF39EA0927B1}","Category":"Audio Module Class","Name":"Declared","Sub Categories":["Instrument"]}
      ]
    }"#;
    let info = parse_moduleinfo(
        controller_and_declared.as_bytes(),
        ModuleInfoLocation::Resources,
        &budgets,
    )
    .expect("non-audio class sharing a CID is ignored");
    assert_eq!(info.classes.len(), 1);
    assert_eq!(
        info.classes[0].cid.as_str(),
        "vst3:BD58B550F9E5634E9D2EFF39EA0927B1"
    );
    assert_eq!(info.classes[0].name.as_ref().unwrap().as_str(), "Declared");
    assert_eq!(info.classes[0].kind, PluginKind::Instrument);

    let duplicate_declared = r#"{
      "Classes": [
        {"CID":"bd58b550-f9e5-634e-9d2e-ff39ea0927b1","Category":"Audio Module Class"},
        {"CID":"{BD58B550-F9E5-634E-9D2E-FF39EA0927B1}","Category":"Audio Module Class"}
      ]
    }"#;
    assert_eq!(
        parse_moduleinfo(
            duplicate_declared.as_bytes(),
            ModuleInfoLocation::Resources,
            &budgets,
        ),
        Err(ModuleInfoError::DuplicateClassUid)
    );
    assert_eq!(
        ModuleInfoError::DuplicateClassUid.status(),
        MetadataStatus::Malformed
    );

    let duplicate_ignored = r#"{
      "Classes": [
        {"CID":"11111111111111111111111111111111","Category":"Controller Class"},
        {"CID":"11111111111111111111111111111111","Category":"Component Controller Class"}
      ]
    }"#;
    let info = parse_moduleinfo(
        duplicate_ignored.as_bytes(),
        ModuleInfoLocation::Resources,
        &budgets,
    )
    .expect("ignored classes do not claim declared identities");
    assert!(info.classes.is_empty());
}

#[test]
fn moduleinfo_exact_class_and_subcategory_limits_are_inclusive() {
    let one_class = r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":["Fx"]}]}"#;
    let exact_classes = InventoryBudgets {
        max_declared_classes_per_module: 1,
        ..InventoryBudgets::default()
    };
    let info = parse_moduleinfo(
        one_class.as_bytes(),
        ModuleInfoLocation::Resources,
        &exact_classes,
    )
    .expect("exact class limit is accepted");
    assert_eq!(info.classes.len(), 1);
    let two_classes = r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class"},{"CID":"22222222222222222222222222222222","Category":"Audio Module Class"}]}"#;
    assert_eq!(
        parse_moduleinfo(
            two_classes.as_bytes(),
            ModuleInfoLocation::Resources,
            &exact_classes,
        ),
        Err(ModuleInfoError::ClassLimit)
    );

    let exact_subcategories = InventoryBudgets {
        max_sub_categories_per_class: 1,
        ..InventoryBudgets::default()
    };
    let info = parse_moduleinfo(
        one_class.as_bytes(),
        ModuleInfoLocation::Resources,
        &exact_subcategories,
    )
    .expect("exact sub-category limit is accepted");
    assert_eq!(info.classes[0].sub_categories.len(), 1);
    let two_subcategories = r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":["Fx","Synth"]}]}"#;
    assert_eq!(
        parse_moduleinfo(
            two_subcategories.as_bytes(),
            ModuleInfoLocation::Resources,
            &exact_subcategories,
        ),
        Err(ModuleInfoError::SubCategoryLimit)
    );
}

#[test]
fn deterministic_mutation_property_tests_never_panic_or_return_unbounded_metadata() {
    let budgets = InventoryBudgets::default();
    let corpus = [
        VALID_MODULEINFO,
        LEGACY_MODULEINFO,
        r#"{"Name":"A","Classes":[]}"#,
        r#"{"Classes":[{"CID":"11111111111111111111111111111111","Category":"Audio Module Class","Sub Categories":["Fx"]}]}"#,
        "{a:1, b:[true,false,null], c:'x'}",
        "NaN",
    ];
    let injections = [
        '{', '}', '[', ']', ':', ',', '\'', '"', '\\', '/', '*', '\n', '\0', '\u{202e}', 'N', 'a',
        'I', 'n', 'f', '0', '9', '.', '-', '+', 'e',
    ];
    let mut state = 0x9e3779b97f4a7c15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for iteration in 0..2_000 {
        let base = corpus[(next() as usize) % corpus.len()];
        let mut chars: Vec<char> = base.chars().collect();
        let mutation_count = (next() as usize % 4) + 1;
        for _ in 0..mutation_count {
            let action = next() as usize % 4;
            match action {
                0 if !chars.is_empty() => {
                    let index = next() as usize % chars.len();
                    chars.remove(index);
                }
                1 => {
                    let index = next() as usize % (chars.len() + 1);
                    chars.insert(index, injections[(next() as usize) % injections.len()]);
                }
                2 if !chars.is_empty() => {
                    let index = next() as usize % chars.len();
                    chars[index] = injections[(next() as usize) % injections.len()];
                }
                _ => {
                    let index = next() as usize % (chars.len() + 1);
                    let injected = injections[(next() as usize) % injections.len()];
                    chars.insert(index, injected);
                    if !chars.is_empty() {
                        let second = next() as usize % chars.len();
                        chars.remove(second);
                    }
                }
            }
        }
        let mutated: String = chars.into_iter().collect();
        let result = parse_moduleinfo(mutated.as_bytes(), ModuleInfoLocation::Resources, &budgets);
        match result {
            Ok(info) => {
                assert!(info.classes.len() <= MAX_DECLARED_CLASSES_PER_MODULE);
                assert!(info.name.as_ref().is_none_or(|text| {
                    text.len_bytes() <= MAX_DISPLAY_TEXT_BYTES
                        && text.len_utf16() <= MAX_DISPLAY_TEXT_UTF16
                }));
                for class in info.classes {
                    assert!(class.cid.as_str().starts_with("vst3:"));
                    assert_eq!(class.cid.hex().len(), 32);
                    assert!(class.cid.hex().chars().all(|ch| ch.is_ascii_hexdigit()));
                    assert!(class.sub_categories.len() <= MAX_SUB_CATEGORIES_PER_CLASS);
                }
            }
            Err(error) => {
                assert!(matches!(
                    error.status(),
                    MetadataStatus::Malformed | MetadataStatus::Oversized
                ));
            }
        }
        // Keep iteration variable meaningful for failure diagnosis.
        let _ = iteration;
    }

    // Prefix property: every proper prefix of a valid object is malformed.
    let full = br#"{"Name":"Prefix","Classes":[]}"#;
    assert!(parse_moduleinfo(full, ModuleInfoLocation::Resources, &budgets).is_ok());
    for length in 0..full.len() {
        assert!(
            parse_moduleinfo(&full[..length], ModuleInfoLocation::Resources, &budgets).is_err(),
            "prefix length {length} unexpectedly parsed"
        );
    }
}
