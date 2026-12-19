//! PP-4 Slice 7 synthetic installed-device qualification tests.
//!
//! These tests qualify the merged Slice 2 policy crate, Slice 3 Windows
//! source adapter, and the Slice 5 composed refresh contract
//! (`discover_with_ports_and_roots`) at the public `plugin-inventory`
//! boundary. One synthetic device combines every root source kind
//! (standard folders, VST2 and FL Studio registry hints, `CLAP_PATH`, and
//! an extra user folder) and proves complete-only publication: any gap,
//! cancellation, deadline, or budget breach yields a non-authoritative
//! report with no artifacts to commit.
//!
//! Boundaries held here:
//! - Fixtures are synthetic text metadata only. Candidate `.dll`, `.clap`,
//!   and `.vst3` entries are observed as directory metadata; only the two
//!   allowlisted `moduleinfo.json` sidecar locations are ever read.
//! - No alias merging or saved-reference linkage exists at this boundary.
//!   Distinct artifacts stay distinct even when two bundles declare the
//!   same canonical VST3 class UID in different roots.
//! - Reports and source resolutions stay path-free in `Debug` output.

use fruitboard_plugin_inventory::native::{
    EnvironmentError, EnvironmentPort, KnownFolder, KnownFolderError, KnownFolderPort,
    RegistryError, RegistryHive, RegistryPort, RegistryValue, RegistryView,
    discover_with_ports_and_roots,
};
use fruitboard_plugin_inventory::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

const VALID_MODULEINFO: &str = include_str!("fixtures/moduleinfo-valid.json");
const LEGACY_MODULEINFO: &str = include_str!("fixtures/moduleinfo-legacy.json");
const MALFORMED_MODULEINFO: &str = include_str!("fixtures/moduleinfo-malformed.json");

const VALID_CID: &str = "vst3:BD58B550F9E5634E9D2EFF39EA0927B1";
const LEGACY_CID: &str = "vst3:11111111111111111111111111111111";

#[derive(Default)]
struct QualKnownFolders {
    paths: BTreeMap<KnownFolder, String>,
    calls: Vec<KnownFolder>,
    clock_pulse: Option<(Arc<AtomicU64>, u64)>,
}

impl QualKnownFolders {
    fn set_path(&mut self, folder: KnownFolder, path: &str) {
        self.paths.insert(folder, path.to_owned());
    }

    fn pulse_clock_after_first_call(&mut self, clock: Arc<AtomicU64>, delta_ms: u64) {
        self.clock_pulse = Some((clock, delta_ms));
    }
}

impl KnownFolderPort for QualKnownFolders {
    fn resolve_folder_path(
        &mut self,
        folder: KnownFolder,
    ) -> Result<Option<String>, KnownFolderError> {
        self.calls.push(folder);
        if let Some((clock, delta_ms)) = self.clock_pulse.take() {
            clock.fetch_add(delta_ms, Ordering::SeqCst);
        }
        Ok(self.paths.get(&folder).cloned())
    }
}

#[derive(Default)]
struct QualRegistry {
    vst2: BTreeMap<(RegistryHive, RegistryView), Result<Option<RegistryValue>, RegistryError>>,
    fl_paths: BTreeMap<(RegistryHive, RegistryView), Result<Vec<RegistryValue>, RegistryError>>,
    fl_install:
        BTreeMap<(RegistryHive, RegistryView), Result<Option<RegistryValue>, RegistryError>>,
    calls: usize,
}

impl QualRegistry {
    fn set_vst2(&mut self, hive: RegistryHive, view: RegistryView, path: &str) {
        self.vst2
            .insert((hive, view), Ok(Some(RegistryValue::new(path, false))));
    }

    fn set_vst2_error(&mut self, hive: RegistryHive, view: RegistryView, error: RegistryError) {
        self.vst2.insert((hive, view), Err(error));
    }

    fn set_fl_paths(&mut self, hive: RegistryHive, view: RegistryView, paths: &[&str]) {
        self.fl_paths.insert(
            (hive, view),
            Ok(paths
                .iter()
                .map(|path| RegistryValue::new(*path, false))
                .collect()),
        );
    }

    fn set_fl_install(&mut self, hive: RegistryHive, view: RegistryView, path: &str) {
        self.fl_install
            .insert((hive, view), Ok(Some(RegistryValue::new(path, false))));
    }
}

impl RegistryPort for QualRegistry {
    fn read_vst2_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        self.calls += 1;
        self.vst2.get(&(hive, view)).cloned().unwrap_or(Ok(None))
    }

    fn read_fl_studio_search_paths(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Vec<RegistryValue>, RegistryError> {
        self.calls += 1;
        self.fl_paths
            .get(&(hive, view))
            .cloned()
            .unwrap_or_else(|| Ok(Vec::new()))
    }

    fn read_fl_studio_install_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        self.calls += 1;
        self.fl_install
            .get(&(hive, view))
            .cloned()
            .unwrap_or(Ok(None))
    }
}

#[derive(Default)]
struct QualEnvironment {
    clap_path: Option<String>,
    read_calls: usize,
}

impl QualEnvironment {
    fn with_clap_path(value: Option<&str>) -> Self {
        Self {
            clap_path: value.map(str::to_owned),
            read_calls: 0,
        }
    }

    fn set_clap_path(&mut self, value: Option<String>) {
        self.clap_path = value;
    }
}

impl EnvironmentPort for QualEnvironment {
    fn read_clap_path(&mut self) -> Result<Option<String>, EnvironmentError> {
        self.read_calls += 1;
        Ok(self.clap_path.clone())
    }

    fn expand_environment(
        &mut self,
        input: &str,
        _max_utf16: usize,
    ) -> Result<String, EnvironmentError> {
        Ok(input.to_owned())
    }
}

struct QualClock(Arc<AtomicU64>);

impl QualClock {
    fn at(value: u64) -> Self {
        Self(Arc::new(AtomicU64::new(value)))
    }

    fn counter(&self) -> Arc<AtomicU64> {
        self.0.clone()
    }
}

impl MonotonicClock for QualClock {
    fn now_ms(&self) -> u64 {
        self.0.load(Ordering::SeqCst)
    }
}

struct NeverCancelled;

impl CancellationPort for NeverCancelled {
    fn is_cancelled(&self) -> bool {
        false
    }
}

struct AlwaysCancelled;

impl CancellationPort for AlwaysCancelled {
    fn is_cancelled(&self) -> bool {
        true
    }
}

#[derive(Clone)]
struct QualDir {
    identity: FileIdentity,
    entries: Vec<DirectoryEntry>,
    children: BTreeMap<String, usize>,
    resources_sidecar: Option<SidecarRead>,
    legacy_sidecar: Option<SidecarRead>,
}

impl QualDir {
    fn new(identity: FileIdentity) -> Self {
        Self {
            identity,
            entries: Vec::new(),
            children: BTreeMap::new(),
            resources_sidecar: None,
            legacy_sidecar: None,
        }
    }
}

#[derive(Default)]
struct QualPort {
    dirs: BTreeMap<usize, QualDir>,
    roots: BTreeMap<String, usize>,
    handles: BTreeMap<u64, (usize, usize)>,
    next_handle: u64,
    opened_handles: usize,
    closed_handles: usize,
    opened_root_paths: Vec<String>,
    sidecar_calls: Vec<(ModuleInfoLocation, usize)>,
    clock_pulse_on_open: Option<(Arc<AtomicU64>, u64)>,
}

fn identity(id: u64) -> FileIdentity {
    FileIdentity::new(7, id)
}

fn file_entry(name: &str, id: u64) -> DirectoryEntry {
    DirectoryEntry::new(name, EntryKind::File, identity(id), 0, 0)
}

fn dir_entry(name: &str, id: u64) -> DirectoryEntry {
    DirectoryEntry::new(name, EntryKind::Directory, identity(id), 0, 0)
}

impl QualPort {
    fn new() -> Self {
        Self {
            next_handle: 1,
            ..Self::default()
        }
    }

    fn add_dir(&mut self, id: usize, dir_id: u64) {
        self.dirs.insert(id, QualDir::new(identity(dir_id)));
    }

    fn add_entry(&mut self, dir: usize, entry: DirectoryEntry) {
        self.dirs
            .get_mut(&dir)
            .expect("fixture directory")
            .entries
            .push(entry);
    }

    fn add_child(&mut self, parent: usize, name: &str, child: usize) {
        self.dirs
            .get_mut(&parent)
            .expect("fixture parent directory")
            .children
            .insert(name.to_owned(), child);
    }

    fn set_resources_sidecar(&mut self, bundle: usize, bytes: &str, sidecar_id: u64) {
        self.dirs
            .get_mut(&bundle)
            .expect("fixture bundle")
            .resources_sidecar = Some(SidecarRead::unchanged(
            bytes.as_bytes().to_vec(),
            identity(sidecar_id),
        ));
    }

    fn set_legacy_sidecar(&mut self, bundle: usize, bytes: &str, sidecar_id: u64) {
        self.dirs
            .get_mut(&bundle)
            .expect("fixture bundle")
            .legacy_sidecar = Some(SidecarRead::unchanged(
            bytes.as_bytes().to_vec(),
            identity(sidecar_id),
        ));
    }

    fn add_root(&mut self, path: &str, dir: usize) {
        self.roots.insert(path.to_owned(), dir);
    }

    fn open_dir(&mut self, dir: usize) -> DirectoryOpen {
        let handle = DirectoryHandle::new(self.next_handle);
        self.next_handle += 1;
        self.handles.insert(handle.get(), (dir, 0));
        self.opened_handles += 1;
        DirectoryOpen::Opened(OpenedDirectory::new(handle, self.dirs[&dir].identity))
    }

    fn pulse_clock_on_first_open(&mut self, clock: Arc<AtomicU64>, delta_ms: u64) {
        self.clock_pulse_on_open = Some((clock, delta_ms));
    }

    fn assert_handles_balanced(&self) {
        assert_eq!(
            self.opened_handles, self.closed_handles,
            "every opened directory handle must be closed exactly once"
        );
        assert!(self.handles.is_empty(), "no directory handle may leak");
    }
}

impl InventoryPort for QualPort {
    fn open_root(&mut self, path: &RootPath) -> Result<DirectoryOpen, PortError> {
        if let Some((clock, delta_ms)) = self.clock_pulse_on_open.take() {
            clock.fetch_add(delta_ms, Ordering::SeqCst);
        }
        self.opened_root_paths.push(path.as_str().to_owned());
        match self.roots.get(path.as_str()) {
            Some(dir) => Ok(self.open_dir(*dir)),
            None => Ok(DirectoryOpen::Missing),
        }
    }

    fn next_entry(&mut self, directory: DirectoryHandle) -> Result<NextEntry, PortError> {
        let (dir, cursor) = self
            .handles
            .get(&directory.get())
            .copied()
            .expect("open fixture handle");
        let entries = &self.dirs[&dir].entries;
        if cursor >= entries.len() {
            Ok(NextEntry::End)
        } else {
            self.handles.insert(directory.get(), (dir, cursor + 1));
            Ok(NextEntry::Entry(entries[cursor].clone()))
        }
    }

    fn open_child_directory(
        &mut self,
        parent: DirectoryHandle,
        name: &str,
    ) -> Result<DirectoryOpen, PortError> {
        let (dir, _) = self
            .handles
            .get(&parent.get())
            .copied()
            .expect("open fixture parent handle");
        match self.dirs[&dir].children.get(name) {
            Some(child) => Ok(self.open_dir(*child)),
            None => Ok(DirectoryOpen::Missing),
        }
    }

    fn close_directory(&mut self, directory: DirectoryHandle) {
        if self.handles.remove(&directory.get()).is_some() {
            self.closed_handles += 1;
        }
    }

    fn read_sidecar(
        &mut self,
        bundle: DirectoryHandle,
        location: ModuleInfoLocation,
        max_bytes: usize,
    ) -> Result<SidecarRead, PortError> {
        self.sidecar_calls.push((location, max_bytes));
        let (dir, _) = self
            .handles
            .get(&bundle.get())
            .copied()
            .expect("open fixture bundle handle");
        let stored = match location {
            ModuleInfoLocation::Resources => self.dirs[&dir].resources_sidecar.clone(),
            ModuleInfoLocation::Legacy => self.dirs[&dir].legacy_sidecar.clone(),
        };
        Ok(stored.unwrap_or(SidecarRead::Missing))
    }
}

/// One complete synthetic device plus its injected source ports.
///
/// Resolved roots in order: missing user-common VST3, common VST3, common
/// CLAP, missing user-common CLAP, VST2 registry hint, two FL Studio
/// registry roots (one via the verified `%FLPath%` install value), one
/// present and one missing `CLAP_PATH` root, then the extra user folder.
fn synthetic_device() -> (
    QualKnownFolders,
    QualRegistry,
    QualEnvironment,
    QualPort,
    Vec<RootSpec>,
) {
    let mut known = QualKnownFolders::default();
    known.set_path(KnownFolder::UserProgramFilesCommon, r"C:\Qual\UserCommon");
    known.set_path(KnownFolder::ProgramFilesCommon, r"C:\Qual\Common");

    let mut registry = QualRegistry::default();
    registry.set_vst2(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        r"C:\Qual\VST2Hint",
    );
    registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        &[r"C:\Qual\FLPlugins", r"%FLPath%\Plugins"],
    );
    registry.set_fl_install(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        r"C:\Qual\FL",
    );

    let environment = QualEnvironment::with_clap_path(Some(r"C:\Qual\ClapEnv;C:\Qual\ClapMissing"));

    // Directory ids: 1=VST3 std, 2..6=bundles, 7=Sub, 8=CLAP std, 9=VST2 hint,
    // 10=FL plugins, 11=FL install plugins, 12=CLAP env, 13=user folder,
    // 14=user bundle.
    let mut port = QualPort::new();
    for id in 1..=14usize {
        port.add_dir(id, 100 + id as u64);
    }

    // Standard VST3 root contents.
    port.add_entry(1, dir_entry("Luna.vst3", 102));
    port.add_child(1, "Luna.vst3", 2);
    port.set_resources_sidecar(2, VALID_MODULEINFO, 900);
    port.add_entry(1, dir_entry("Copy.vst3", 103));
    port.add_child(1, "Copy.vst3", 3);
    port.set_resources_sidecar(3, VALID_MODULEINFO, 901);
    port.add_entry(1, dir_entry("Legacy.vst3", 104));
    port.add_child(1, "Legacy.vst3", 4);
    port.set_legacy_sidecar(4, LEGACY_MODULEINFO, 902);
    port.add_entry(1, dir_entry("Broken.vst3", 105));
    port.add_child(1, "Broken.vst3", 5);
    port.set_resources_sidecar(5, MALFORMED_MODULEINFO, 903);
    port.add_entry(1, dir_entry("Bare.vst3", 106));
    port.add_child(1, "Bare.vst3", 6);
    port.add_entry(1, file_entry("Single.vst3", 200));
    port.add_entry(1, dir_entry("Sub", 107));
    port.add_child(1, "Sub", 7);
    port.add_entry(7, file_entry("Nested.dll", 201));

    port.add_entry(8, file_entry("Thing.clap", 202));
    port.add_entry(9, file_entry("Hint.dll", 203));
    port.add_entry(9, file_entry("Notes.txt", 204));
    port.add_entry(10, file_entry("FlEffect.dll", 205));
    port.add_entry(11, file_entry("FlClap.clap", 206));
    port.add_entry(12, file_entry("Env.clap", 207));

    port.add_entry(13, dir_entry("UserSynth.vst3", 114));
    port.add_child(13, "UserSynth.vst3", 14);
    port.set_resources_sidecar(14, LEGACY_MODULEINFO, 905);
    port.add_entry(13, file_entry("User.dll", 208));

    port.add_root(r"C:\Qual\Common\VST3", 1);
    port.add_root(r"C:\Qual\Common\CLAP", 8);
    port.add_root(r"C:\Qual\VST2Hint", 9);
    port.add_root(r"C:\Qual\FLPlugins", 10);
    port.add_root(r"C:\Qual\FL\Plugins", 11);
    port.add_root(r"C:\Qual\ClapEnv", 12);
    port.add_root(r"C:\Qual\UserFolder", 13);

    let extra_roots = vec![
        RootSpec::new(RootSourceKind::UserFolder, r"C:\Qual\UserFolder").expect("valid user root"),
    ];
    (known, registry, environment, port, extra_roots)
}

fn artifact_by_relative_path<'a>(
    report: &'a RefreshReport,
    relative_path: &str,
) -> &'a ArtifactObservation {
    report
        .artifacts()
        .iter()
        .find(|artifact| artifact.relative_path() == relative_path)
        .unwrap_or_else(|| panic!("missing artifact {relative_path}"))
}

fn class_cids(artifact: &ArtifactObservation) -> Vec<&str> {
    artifact
        .declared_classes()
        .iter()
        .map(|class| class.cid.as_str())
        .collect()
}

#[test]
fn composed_synthetic_device_discovers_all_source_kinds_without_merging() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );

    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.reason(), None);
    assert!(report.is_authoritative());
    assert_eq!(report.inventory_version(), INVENTORY_VERSION);
    assert_eq!(report.normalization_version(), NORMALIZATION_VERSION);
    let counts = report.counts();
    assert_eq!(counts.roots_seen, 10);
    assert_eq!(counts.roots_scanned, 7);
    assert_eq!(counts.roots_missing, 3);
    assert_eq!(counts.roots_deduplicated, 0);
    assert_eq!(counts.candidate_artifacts, 14);
    assert_eq!(counts.declared_classes, 4);
    assert_eq!(report.roots().len(), 10);
    assert_eq!(report.artifacts().len(), 14);
    port.assert_handles_balanced();

    // Optional roots absent from the synthetic device are normal absence,
    // recorded per root without blocking the complete refresh.
    assert_eq!(report.roots()[0].status, RootStatus::Missing);
    assert_eq!(report.roots()[0].source_kind, RootSourceKind::Vst3Standard);
    assert_eq!(report.roots()[3].status, RootStatus::Missing);
    assert_eq!(report.roots()[8].status, RootStatus::Missing);
    assert_eq!(report.roots()[8].source_kind, RootSourceKind::ClapPathEnv);
    assert_eq!(report.roots()[9].status, RootStatus::Scanned);
    assert_eq!(report.roots()[9].source_kind, RootSourceKind::UserFolder);
    assert!(
        report
            .artifacts()
            .iter()
            .all(|artifact| artifact.presence() == Presence::Present)
    );

    // Preferred sidecar: trimmed display text, canonical CID, derived kind.
    let luna = artifact_by_relative_path(&report, "Luna.vst3");
    assert_eq!(luna.format(), PluginFormat::Vst3);
    assert_eq!(luna.artifact_kind(), ArtifactKind::Bundle);
    assert_eq!(luna.metadata_status(), MetadataStatus::Valid);
    assert_eq!(luna.verification(), Verification::MetadataBacked);
    assert_eq!(luna.source_kind(), RootSourceKind::Vst3Standard);
    assert_eq!(luna.root_index(), 1);
    let info = luna.module_info().expect("valid module info");
    assert_eq!(info.location, ModuleInfoLocation::Resources);
    assert_eq!(
        info.name.as_ref().map(|text| text.as_str()),
        Some("Qual Synth")
    );
    assert_eq!(
        info.factory_vendor.as_ref().map(|text| text.as_str()),
        Some("Synthetic Labs")
    );
    assert_eq!(class_cids(luna), [VALID_CID]);
    let class = &luna.declared_classes()[0];
    assert_eq!(class.name.as_ref().map(|text| text.as_str()), Some("Qual"));
    assert_eq!(class.kind, PluginKind::Instrument);

    // The second bundle declares the same canonical CID. Both artifacts
    // stay separate observations: no merging, grouping, or aliasing.
    let copy = artifact_by_relative_path(&report, "Copy.vst3");
    assert_eq!(copy.metadata_status(), MetadataStatus::Valid);
    assert_eq!(class_cids(copy), [VALID_CID]);
    assert_ne!(copy.file_identity(), luna.file_identity());
    assert_ne!(copy.relative_path(), luna.relative_path());

    // Legacy sidecar is accepted only because the preferred path is absent.
    let legacy = artifact_by_relative_path(&report, "Legacy.vst3");
    assert_eq!(legacy.metadata_status(), MetadataStatus::Valid);
    assert_eq!(
        legacy.module_info().expect("legacy info").location,
        ModuleInfoLocation::Legacy
    );
    assert_eq!(class_cids(legacy), [LEGACY_CID]);
    assert_eq!(legacy.declared_classes()[0].kind, PluginKind::Effect);

    // Malformed and bare bundles stay present with no partial class claims.
    let broken = artifact_by_relative_path(&report, "Broken.vst3");
    assert_eq!(broken.metadata_status(), MetadataStatus::Malformed);
    assert_eq!(broken.verification(), Verification::FilenameOnly);
    assert!(broken.declared_classes().is_empty());
    assert!(broken.module_info().is_none());
    let bare = artifact_by_relative_path(&report, "Bare.vst3");
    assert_eq!(bare.metadata_status(), MetadataStatus::Absent);
    assert!(bare.declared_classes().is_empty());

    // A single-file VST3 is never opened for metadata.
    let single = artifact_by_relative_path(&report, "Single.vst3");
    assert_eq!(single.artifact_kind(), ArtifactKind::File);
    assert_eq!(single.metadata_status(), MetadataStatus::Absent);
    assert_eq!(single.verification(), Verification::FilenameOnly);

    // Nested filename-only candidates and every hinted source kind.
    let nested = artifact_by_relative_path(&report, r"Sub\Nested.dll");
    assert_eq!(nested.format(), PluginFormat::Vst2);
    assert_eq!(nested.metadata_status(), MetadataStatus::NotApplicable);
    assert_eq!(nested.source_kind(), RootSourceKind::Vst3Standard);
    let thing = artifact_by_relative_path(&report, "Thing.clap");
    assert_eq!(thing.format(), PluginFormat::Clap);
    assert_eq!(thing.source_kind(), RootSourceKind::ClapStandard);
    let hint = artifact_by_relative_path(&report, "Hint.dll");
    assert_eq!(hint.source_kind(), RootSourceKind::Vst2Registry);
    let fl_effect = artifact_by_relative_path(&report, "FlEffect.dll");
    assert_eq!(fl_effect.source_kind(), RootSourceKind::FlStudioRegistry);
    let fl_clap = artifact_by_relative_path(&report, "FlClap.clap");
    assert_eq!(fl_clap.source_kind(), RootSourceKind::FlStudioRegistry);
    let env = artifact_by_relative_path(&report, "Env.clap");
    assert_eq!(env.source_kind(), RootSourceKind::ClapPathEnv);

    // The user-folder bundle reuses the legacy CID from the standard root.
    // Cross-root duplicates remain distinct artifacts with the same CID.
    let user = artifact_by_relative_path(&report, "UserSynth.vst3");
    assert_eq!(user.source_kind(), RootSourceKind::UserFolder);
    assert_eq!(class_cids(user), [LEGACY_CID]);
    assert_ne!(user.file_identity(), legacy.file_identity());
    let user_dll = artifact_by_relative_path(&report, "User.dll");
    assert_eq!(user_dll.verification(), Verification::FilenameOnly);

    // Only allowlisted sidecar locations were read, each under the bound.
    assert_eq!(port.sidecar_calls.len(), 8);
    assert!(
        port.sidecar_calls
            .iter()
            .all(|(_, max_bytes)| *max_bytes == MAX_MODULEINFO_BYTES)
    );
    assert_eq!(
        port.sidecar_calls
            .iter()
            .filter(|(location, _)| *location == ModuleInfoLocation::Legacy)
            .count(),
        2
    );

    // Reports carry no device paths or display text in Debug output.
    let debug = format!("{:?}", report);
    for private in ["Qual", "Luna", "Synth", r"C:\"] {
        assert!(
            !debug.contains(private),
            "report Debug leaked {private:?}: {debug}"
        );
    }
}

#[test]
fn duplicate_root_spellings_deduplicate_by_opened_identity() {
    let mut known = QualKnownFolders::default();
    known.set_path(KnownFolder::ProgramFilesCommon, r"C:\Qual\Common");
    let mut registry = QualRegistry::default();
    let mut environment = QualEnvironment::default();
    let mut port = QualPort::new();
    port.add_dir(1, 101);
    port.add_dir(2, 102);
    port.add_entry(1, dir_entry("Luna.vst3", 102));
    port.add_child(1, "Luna.vst3", 2);
    port.set_resources_sidecar(2, VALID_MODULEINFO, 900);
    // Two different spellings open the same directory identity.
    port.add_root(r"C:\Qual\Common\VST3", 1);
    port.add_root(r"C:\Qual\Alias\VST3", 1);
    let extra = vec![
        RootSpec::new(RootSourceKind::UserFolder, r"C:\Qual\Alias\VST3").expect("valid alias root"),
    ];
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.counts().roots_scanned, 1);
    assert_eq!(report.counts().roots_deduplicated, 1);
    assert_eq!(report.artifacts().len(), 1);
    assert_eq!(report.roots()[1].status, RootStatus::Missing);
    assert!(
        matches!(
            report.roots()[2].status,
            RootStatus::Deduplicated { first_index: 0 }
        ),
        "second spelling must deduplicate to the first root"
    );
    port.assert_handles_balanced();
}

#[test]
fn missing_user_folder_is_non_authoritative_with_no_partial_results() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    port.roots.remove(r"C:\Qual\UserFolder");
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::MissingRoot));
    assert!(!report.is_authoritative());
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(
        port.opened_root_paths.last().map(String::as_str),
        Some(r"C:\Qual\UserFolder")
    );
    port.assert_handles_balanced();
}

#[test]
fn invalid_clap_path_hint_gap_never_opens_roots() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    environment.set_clap_path(Some(r"\\server\share".to_owned()));
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::InvalidRootPath));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(report.counts().roots_seen, 8);
    assert!(
        port.opened_root_paths.is_empty(),
        "a resolution gap must stop before any traversal"
    );
}

#[test]
fn unresolved_fl_placeholder_gap_never_opens_roots() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        &[r"%FLPath%\Plugins"],
    );
    registry.fl_install.clear();
    environment.set_clap_path(None);
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::InvalidRootPath));
    assert!(report.artifacts().is_empty());
    assert!(port.opened_root_paths.is_empty());
}

#[test]
fn registry_access_denied_gap_never_opens_roots() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    registry.set_vst2_error(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        RegistryError::AccessDenied,
    );
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::AccessDenied));
    assert!(report.artifacts().is_empty());
    assert!(port.opened_root_paths.is_empty());
}

#[test]
fn cancellation_and_invalid_budget_fail_before_any_source_or_port_work() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    let clock = QualClock::at(0);
    let cancelled = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &AlwaysCancelled,
        &clock,
    );
    assert_eq!(cancelled.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(cancelled.reason(), Some(ReasonCode::Cancelled));
    assert!(cancelled.artifacts().is_empty());
    assert!(known.calls.is_empty());
    assert_eq!(registry.calls, 0);
    assert_eq!(environment.read_calls, 0);
    assert!(port.opened_root_paths.is_empty());

    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    let budgets = InventoryBudgets {
        max_active_roots: MAX_ACTIVE_ROOTS + 1,
        ..InventoryBudgets::default()
    };
    let invalid = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &budgets,
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(invalid.outcome(), RefreshOutcome::Failed);
    assert_eq!(invalid.reason(), Some(ReasonCode::InvalidBudget));
    assert!(invalid.artifacts().is_empty());
    assert!(known.calls.is_empty());
    assert_eq!(registry.calls, 0);
    assert_eq!(environment.read_calls, 0);
    assert!(port.opened_root_paths.is_empty());
}

#[test]
fn shared_deadline_across_resolution_and_traversal_discards_results() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    let clock = QualClock::at(0);
    // Resolution consumes all but one millisecond of the shared deadline;
    // the first traversal open crosses the inclusive 60-second boundary.
    known.pulse_clock_after_first_call(clock.counter(), DISCOVERY_DEADLINE_MS - 1);
    port.pulse_clock_on_first_open(clock.counter(), 1);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::TimeLimit));
    assert!(!report.is_authoritative());
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    port.assert_handles_balanced();
}

#[test]
fn lowered_artifact_budget_discards_the_whole_refresh() {
    let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
    let budgets = InventoryBudgets {
        max_candidate_artifacts: 2,
        ..InventoryBudgets::default()
    };
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &budgets,
        &extra,
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::ArtifactLimit));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    port.assert_handles_balanced();
}

#[test]
fn repeated_refresh_of_the_same_device_is_deterministic() {
    let run = || {
        let (mut known, mut registry, mut environment, mut port, extra) = synthetic_device();
        let clock = QualClock::at(0);
        discover_with_ports_and_roots(
            &mut known,
            &mut registry,
            &mut environment,
            &InventoryBudgets::default(),
            &extra,
            &mut port,
            &NeverCancelled,
            &clock,
        )
    };
    let first = run();
    let second = run();
    assert_eq!(first.outcome(), RefreshOutcome::Complete);
    assert_eq!(first, second);
}

#[test]
fn empty_device_completes_with_no_roots_or_artifacts() {
    let mut known = QualKnownFolders::default();
    let mut registry = QualRegistry::default();
    let mut environment = QualEnvironment::default();
    let mut port = QualPort::new();
    let clock = QualClock::at(0);
    let report = discover_with_ports_and_roots(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &[],
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert!(report.is_authoritative());
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());
    assert_eq!(report.counts().roots_seen, 0);
}

#[test]
fn public_policy_boundary_trims_without_folding_and_escapes_inert_text() {
    let budgets = InventoryBudgets::default();
    let info = parse_moduleinfo(
        VALID_MODULEINFO.as_bytes(),
        ModuleInfoLocation::Resources,
        &budgets,
    )
    .expect("synthetic valid fixture parses");
    assert_eq!(
        info.name.as_ref().map(|text| text.as_str()),
        Some("Qual Synth")
    );
    assert_eq!(
        info.factory_vendor.as_ref().map(|text| text.as_str()),
        Some("Synthetic Labs")
    );
    let expected_cid = CanonicalClassUid::parse("{bd58b550-f9e5-634e-9d2e-ff39ea0927b1}")
        .expect("braced hyphenated UID parses");
    assert_eq!(info.classes[0].cid, expected_cid);
    assert_eq!(info.classes[0].cid.as_str(), VALID_CID);

    let error = parse_moduleinfo(
        MALFORMED_MODULEINFO.as_bytes(),
        ModuleInfoLocation::Resources,
        &budgets,
    )
    .expect_err("synthetic malformed fixture is rejected");
    assert_eq!(error.status(), MetadataStatus::Malformed);

    // Kind derivation is exact-case only; conflicting entries stay unknown.
    assert_eq!(
        derive_plugin_kind(["Instrument", "Synth"]),
        PluginKind::Instrument
    );
    assert_eq!(derive_plugin_kind(["Fx"]), PluginKind::Effect);
    assert_eq!(
        derive_plugin_kind(["Fx", "Instrument"]),
        PluginKind::Unknown
    );
    assert_eq!(derive_plugin_kind(["instrument"]), PluginKind::Unknown);

    // Control and bidi characters become visible escapes, never raw text.
    let escaped = escape_inert_text("a\u{202e}b\u{0007}c");
    assert!(escaped.contains("\\u202e"), "unexpected escape: {escaped}");
    assert!(escaped.contains("\\u0007"), "unexpected escape: {escaped}");
    assert!(!escaped.contains('\u{202e}'));
}

#[cfg(windows)]
mod windows_device {
    use super::*;
    use fruitboard_plugin_inventory::native::WindowsInventoryPort;
    use std::path::PathBuf;
    use std::sync::atomic::AtomicU64;

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

    struct TempTree {
        root: PathBuf,
    }

    fn accepted_temp_base() -> PathBuf {
        let raw = std::env::temp_dir();
        let mut candidates = Vec::new();
        if let Ok(canonical) = std::fs::canonicalize(&raw) {
            let text = canonical.to_string_lossy();
            if let Some(stripped) = text.strip_prefix(r"\\?\") {
                candidates.push(PathBuf::from(stripped));
            }
            candidates.push(canonical);
        }
        candidates.push(raw);
        for candidate in candidates {
            if candidate
                .to_str()
                .is_some_and(|text| RootPath::parse(text).is_ok())
                && std::fs::create_dir_all(&candidate).is_ok()
            {
                return candidate;
            }
        }
        panic!("no accepted synthetic temporary directory base");
    }

    impl TempTree {
        fn new(label: &str) -> Self {
            let base = accepted_temp_base();
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or(0);
            for _ in 0..128 {
                let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
                let root = base.join(format!("fruitboard-pp4-slice7-{label}-{stamp}-{id}"));
                if std::fs::create_dir(&root).is_ok() {
                    return Self { root };
                }
            }
            panic!("could not create a unique synthetic temporary directory");
        }

        fn file(&self, relative: &str, bytes: &[u8]) -> PathBuf {
            let path = self.root.join(relative);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("synthetic fixture parent");
            }
            std::fs::write(&path, bytes).expect("synthetic fixture file");
            path
        }

        fn dir_string(&self, relative: &str) -> String {
            let path = self.root.join(relative);
            std::fs::create_dir_all(&path).expect("synthetic fixture directory");
            path.to_str()
                .expect("synthetic temp path is UTF-8")
                .to_owned()
        }
    }

    impl Drop for TempTree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn windows_synthetic_device_tree_qualifies_composed_discovery() {
        let tree = TempTree::new("device");
        // Two bundles declare the same CID; a decoy inside one bundle must
        // never be seen because traversal does not descend into bundles.
        tree.file(
            r"Common\VST3\Luna Synth.vst3\Contents\Resources\moduleinfo.json",
            VALID_MODULEINFO.as_bytes(),
        );
        tree.file(
            r"Common\VST3\Luna Synth.vst3\Contents\Resources\Inner.dll",
            b"",
        );
        tree.file(
            r"Common\VST3\Copy Synth.vst3\Contents\Resources\moduleinfo.json",
            VALID_MODULEINFO.as_bytes(),
        );
        tree.file(r"Common\CLAP\Empty CLAP.clap", b"");
        tree.file(r"PF\VSTPlugins\Empty VST2.dll", b"");
        tree.file(r"Hint\Hint.dll", b"");
        tree.file(r"ClapEnv\Env.clap", b"");
        // Legacy sidecar location in the user-folder bundle.
        tree.file(
            r"User\UserSynth.vst3\Contents\moduleinfo.json",
            LEGACY_MODULEINFO.as_bytes(),
        );

        let common = tree.dir_string("Common");
        let program_files = tree.dir_string("PF");
        let mut known = QualKnownFolders::default();
        known.set_path(KnownFolder::ProgramFilesCommon, &common);
        known.set_path(KnownFolder::ProgramFiles, &program_files);

        let mut registry = QualRegistry::default();
        let hint = tree.dir_string("Hint");
        registry.set_vst2(RegistryHive::CurrentUser, RegistryView::Default, &hint);

        let mut environment = QualEnvironment::with_clap_path(Some(&tree.dir_string("ClapEnv")));

        let vst3_standard = format!("{common}\\VST3");
        let user_root = tree.dir_string("User");
        let extra = vec![
            RootSpec::new(RootSourceKind::UserFolder, &user_root).expect("valid user root"),
            // Same directory as the standard VST3 root, spelled with a
            // trailing separator that path validation canonicalizes away.
            RootSpec::new(RootSourceKind::UserFolder, &format!("{vst3_standard}\\"))
                .expect("valid alias root"),
        ];

        let clock = QualClock::at(0);
        let mut port = WindowsInventoryPort::new();
        let report = discover_with_ports_and_roots(
            &mut known,
            &mut registry,
            &mut environment,
            &InventoryBudgets::default(),
            &extra,
            &mut port,
            &NeverCancelled,
            &clock,
        );

        assert_eq!(report.outcome(), RefreshOutcome::Complete);
        assert_eq!(report.reason(), None);
        let counts = report.counts();
        assert_eq!(counts.roots_seen, 11);
        assert_eq!(counts.roots_scanned, 6);
        assert_eq!(counts.roots_missing, 4);
        assert_eq!(counts.roots_deduplicated, 1);
        assert_eq!(counts.candidate_artifacts, 7);
        assert_eq!(counts.declared_classes, 3);
        assert_eq!(report.artifacts().len(), 7);
        assert!(
            matches!(
                report.roots()[10].status,
                RootStatus::Deduplicated { first_index: 0 }
            ),
            "alias spelling of the standard root must deduplicate by identity"
        );

        let luna = artifact_by_relative_path(&report, "Luna Synth.vst3");
        assert_eq!(luna.metadata_status(), MetadataStatus::Valid);
        assert_eq!(class_cids(luna), [VALID_CID]);
        let copy = artifact_by_relative_path(&report, "Copy Synth.vst3");
        assert_eq!(class_cids(copy), [VALID_CID]);
        assert_ne!(copy.file_identity(), luna.file_identity());
        assert!(
            report
                .artifacts()
                .iter()
                .all(|artifact| !artifact.relative_path().contains("Inner")),
            "traversal must never descend into a VST3 bundle"
        );

        let user = artifact_by_relative_path(&report, "UserSynth.vst3");
        assert_eq!(user.source_kind(), RootSourceKind::UserFolder);
        assert_eq!(
            user.module_info().expect("legacy info").location,
            ModuleInfoLocation::Legacy
        );
        assert_eq!(class_cids(user), [LEGACY_CID]);
        assert_eq!(user.declared_classes()[0].kind, PluginKind::Effect);

        for name in ["Empty VST2.dll", "Hint.dll"] {
            let artifact = artifact_by_relative_path(&report, name);
            assert_eq!(artifact.format(), PluginFormat::Vst2, "{name}");
            assert_eq!(artifact.verification(), Verification::FilenameOnly);
            assert_eq!(
                artifact.byte_size(),
                0,
                "{name} placeholder stays zero-byte"
            );
        }
        for name in ["Empty CLAP.clap", "Env.clap"] {
            let artifact = artifact_by_relative_path(&report, name);
            assert_eq!(artifact.format(), PluginFormat::Clap, "{name}");
            assert_eq!(artifact.verification(), Verification::FilenameOnly);
            assert_eq!(
                artifact.byte_size(),
                0,
                "{name} placeholder stays zero-byte"
            );
        }

        // The synthetic fixture files were observed, never consumed: the
        // sidecar and placeholders are unchanged after discovery.
        let sidecar = tree
            .root
            .join(r"Common\VST3\Luna Synth.vst3\Contents\Resources\moduleinfo.json");
        assert_eq!(
            std::fs::read(&sidecar).expect("fixture sidecar remains"),
            VALID_MODULEINFO.as_bytes()
        );
        let placeholder = tree.root.join(r"PF\VSTPlugins\Empty VST2.dll");
        assert_eq!(
            std::fs::metadata(&placeholder)
                .expect("fixture placeholder remains")
                .len(),
            0
        );
    }
}
