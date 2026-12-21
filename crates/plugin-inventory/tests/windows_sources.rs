#![cfg(windows)]

use fruitboard_plugin_inventory::native::{
    EnvironmentError, EnvironmentPort, KnownFolder, KnownFolderError, KnownFolderPort,
    RegistryError, RegistryHive, RegistryPort, RegistryValue, RegistryView, ResolvedSources,
    WindowsInventoryPort, resolve_sources,
};
use fruitboard_plugin_inventory::*;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU64, Ordering};
use windows_sys::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
    OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

const PREFERRED_MODULEINFO: &str = r#"{
  Name: 'Preferred Synth',
  Version: '1.0',
  'Factory Info': { Vendor: 'Synthetic Labs' },
  Classes: [{
    CID: 'BD58B550F9E5634E9D2EFF39EA0927B1',
    Category: 'Audio Module Class',
    Name: 'Preferred',
    'Sub Categories': ['Instrument']
  }]
}"#;

const LEGACY_MODULEINFO: &str = r#"{
  Name: 'Legacy Synth',
  Version: '0.9',
  'Factory Info': { Vendor: 'Legacy Labs' },
  Classes: [{
    CID: '11111111111111111111111111111111',
    Category: 'Audio Module Class',
    Name: 'Legacy',
    'Sub Categories': ['Fx']
  }]
}"#;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(1);

struct TempTree {
    root: PathBuf,
}

fn accepted_temp_base() -> PathBuf {
    let raw = std::env::temp_dir();
    let mut candidates = Vec::new();
    // The CI runner can expose a short-name temp path (for example with a
    // `~` profile component), which the inventory path policy rejects. Resolve
    // the existing temp directory to its long spelling before using it as a
    // synthetic root base.
    if let Ok(canonical) = std::fs::canonicalize(&raw) {
        let text = canonical.to_string_lossy();
        if let Some(stripped) = text.strip_prefix(r"\\?\") {
            candidates.push(PathBuf::from(stripped));
        }
        candidates.push(canonical);
    }
    candidates.push(raw);
    for variable in ["LOCALAPPDATA", "USERPROFILE"] {
        if let Some(value) = std::env::var_os(variable) {
            let path = PathBuf::from(value);
            candidates.push(path.join("AppData").join("Local").join("Temp"));
            candidates.push(path.join("Temp"));
        }
    }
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
            let root = base.join(format!("fruitboard-pp4-slice3-{label}-{stamp}-{id}"));
            if std::fs::create_dir(&root).is_ok() {
                return Self { root };
            }
        }
        panic!("could not create a unique synthetic temporary directory");
    }

    fn root(&self) -> &Path {
        &self.root
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    fn directory(&self, relative: &str) -> PathBuf {
        let path = self.path(relative);
        std::fs::create_dir_all(&path).expect("synthetic fixture directory");
        path
    }

    fn file(&self, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = self.path(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("synthetic fixture parent");
        }
        std::fs::write(&path, bytes).expect("synthetic fixture file");
        path
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        remove_tree(&self.root);
    }
}

fn remove_tree(path: &Path) {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
        return;
    };
    let is_reparse = metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    if is_reparse {
        let _ = std::fs::remove_dir(path);
        let _ = std::fs::remove_file(path);
        return;
    }
    if metadata.is_dir() {
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                remove_tree(&entry.path());
            }
        }
        let _ = std::fs::remove_dir(path);
    } else {
        let _ = std::fs::remove_file(path);
    }
}

fn wide_path(path: &Path) -> Vec<u16> {
    path.as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn write_u16(buffer: &mut [u8], offset: usize, value: u16) {
    buffer[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
}

fn write_u32(buffer: &mut [u8], offset: usize, value: u32) {
    buffer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn create_junction(link: &Path, target: &Path) {
    std::fs::create_dir(link).expect("junction directory");
    let target_wide = std::fs::canonicalize(target)
        .expect("canonical synthetic target")
        .to_string_lossy()
        .into_owned();
    let target_text = target_wide
        .strip_prefix(r"\\?\")
        .unwrap_or(&target_wide)
        .to_owned();
    let substitute = format!(r"\??\{target_text}");
    let substitute_wide: Vec<u16> = substitute.encode_utf16().collect();
    let print_wide: Vec<u16> = target_text.encode_utf16().collect();
    let substitute_bytes = substitute_wide.len() * 2;
    let print_bytes = print_wide.len() * 2;
    let path_bytes = substitute_bytes + 2 + print_bytes + 2;
    let reparse_data_length = 8 + path_bytes;
    let total = 8 + reparse_data_length;
    let mut buffer = vec![0u8; total];
    write_u32(&mut buffer, 0, 0xA000_0003); // IO_REPARSE_TAG_MOUNT_POINT
    write_u16(&mut buffer, 4, reparse_data_length as u16);
    write_u16(&mut buffer, 6, 0);
    write_u16(&mut buffer, 8, 0);
    write_u16(&mut buffer, 10, substitute_bytes as u16);
    write_u16(&mut buffer, 12, (substitute_bytes + 2) as u16);
    write_u16(&mut buffer, 14, print_bytes as u16);
    let mut cursor = 16usize;
    for unit in substitute_wide
        .iter()
        .chain(std::iter::once(&0u16))
        .chain(print_wide.iter())
        .chain(std::iter::once(&0u16))
    {
        buffer[cursor..cursor + 2].copy_from_slice(&unit.to_le_bytes());
        cursor += 2;
    }
    let link_wide = wide_path(link);
    // SAFETY: synthetic test helper opens the created directory to attach a
    // mount-point reparse buffer and closes it below.
    let handle = unsafe {
        CreateFileW(
            link_wide.as_ptr(),
            GENERIC_WRITE,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    };
    assert!(
        handle != INVALID_HANDLE_VALUE && !handle.is_null(),
        "open junction path failed: {}",
        unsafe { GetLastError() }
    );
    let mut returned = 0u32;
    // SAFETY: buffer is a valid mount-point reparse structure and the handle
    // is open for write attributes.
    let succeeded = unsafe {
        DeviceIoControl(
            handle,
            0x0009_00A4, // FSCTL_SET_REPARSE_POINT
            buffer.as_ptr().cast::<c_void>(),
            buffer.len() as u32,
            null_mut(),
            0,
            &mut returned,
            null_mut(),
        )
    };
    let error = if succeeded == 0 {
        Some(unsafe { GetLastError() })
    } else {
        None
    };
    // SAFETY: `handle` is a valid owned handle.
    unsafe {
        CloseHandle(handle);
    }
    if let Some(error) = error {
        panic!("set junction reparse point failed: {error}");
    }
    let attributes = std::fs::symlink_metadata(link)
        .expect("junction metadata")
        .file_attributes();
    assert_ne!(attributes & FILE_ATTRIBUTE_REPARSE_POINT, 0);
}

struct ExclusiveFile {
    handle: HANDLE,
}

impl ExclusiveFile {
    fn hold(path: &Path) -> Self {
        let wide = wide_path(path);
        // SAFETY: synthetic test helper opens one fixture file with no sharing
        // and closes it on drop.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_READ,
                0,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        assert!(
            handle != INVALID_HANDLE_VALUE && !handle.is_null(),
            "exclusive fixture open failed: {}",
            unsafe { GetLastError() }
        );
        Self { handle }
    }
}

impl Drop for ExclusiveFile {
    fn drop(&mut self) {
        // SAFETY: this wrapper owns the handle.
        unsafe {
            CloseHandle(self.handle);
        }
    }
}

struct MapKnownFolders {
    paths: BTreeMap<KnownFolder, String>,
}

impl MapKnownFolders {
    fn single(folder: KnownFolder, path: &Path) -> Self {
        let mut paths = BTreeMap::new();
        paths.insert(
            folder,
            path.to_str().expect("synthetic temp path UTF-8").to_owned(),
        );
        Self { paths }
    }

    fn many(entries: &[(KnownFolder, PathBuf)]) -> Self {
        let mut paths = BTreeMap::new();
        for (folder, path) in entries {
            paths.insert(
                *folder,
                path.to_str().expect("synthetic temp path UTF-8").to_owned(),
            );
        }
        Self { paths }
    }
}

impl KnownFolderPort for MapKnownFolders {
    fn resolve_folder_path(
        &mut self,
        folder: KnownFolder,
    ) -> Result<Option<String>, KnownFolderError> {
        Ok(self.paths.get(&folder).cloned())
    }
}

struct EmptyRegistry;

impl RegistryPort for EmptyRegistry {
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

struct EmptyEnvironment;

impl EnvironmentPort for EmptyEnvironment {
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

struct ZeroClock;

impl MonotonicClock for ZeroClock {
    fn now_ms(&self) -> u64 {
        0
    }
}

struct NeverCancelled;

impl CancellationPort for NeverCancelled {
    fn is_cancelled(&self) -> bool {
        false
    }
}

fn resolve_with_known_folders(known: &mut MapKnownFolders) -> ResolvedSources {
    resolve_sources(
        known,
        &mut EmptyRegistry,
        &mut EmptyEnvironment,
        &InventoryBudgets::default(),
    )
    .expect("valid default budget")
}

fn discover_roots(roots: &[RootSpec]) -> RefreshReport {
    let mut port = WindowsInventoryPort::new();
    discover(
        roots,
        &InventoryBudgets::default(),
        &mut port,
        &NeverCancelled,
        &ZeroClock,
    )
}

fn artifact_by_path<'a>(report: &'a RefreshReport, relative_path: &str) -> &'a ArtifactObservation {
    report
        .artifacts()
        .iter()
        .find(|artifact| artifact.relative_path() == relative_path)
        .unwrap_or_else(|| panic!("missing artifact fixture"))
}

#[test]
fn known_folder_fixture_tree_resolves_and_scans_all_standard_roots() {
    let tree = TempTree::new("known-folders");
    let user_common = tree.directory("UserCommon");
    let common = tree.directory("Common");
    let common_x86 = tree.directory("CommonX86");
    let program_files = tree.directory("ProgramFiles");
    let program_files_x86 = tree.directory("ProgramFilesX86");

    for relative in [
        r"UserCommon\VST3",
        r"UserCommon\CLAP",
        r"Common\VST3",
        r"Common\CLAP",
        r"CommonX86\VST3",
        r"CommonX86\CLAP",
        r"ProgramFiles\VST3",
        r"ProgramFiles\Common Files\VST2",
        r"ProgramFiles\VSTPlugins",
        r"ProgramFiles\Steinberg\VSTPlugins",
        r"ProgramFiles\Common Files\Steinberg\VST2",
        r"ProgramFilesX86\VST3",
        r"ProgramFilesX86\Common Files\VST2",
        r"ProgramFilesX86\VSTPlugins",
        r"ProgramFilesX86\Steinberg\VSTPlugins",
        r"ProgramFilesX86\Common Files\Steinberg\VST2",
    ] {
        tree.directory(relative);
    }

    tree.file(
        r"UserCommon\VST3\Synth.vst3\Contents\Resources\moduleinfo.json",
        PREFERRED_MODULEINFO.as_bytes(),
    );
    tree.file(r"ProgramFiles\VSTPlugins\Legacy.dll", b"");
    tree.file(r"Common\CLAP\Thing.clap", b"");

    let mut known = MapKnownFolders::many(&[
        (KnownFolder::UserProgramFilesCommon, user_common),
        (KnownFolder::ProgramFilesCommon, common),
        (KnownFolder::ProgramFilesCommonX86, common_x86),
        (KnownFolder::ProgramFiles, program_files),
        (KnownFolder::ProgramFilesX86, program_files_x86),
    ]);
    let resolved = resolve_with_known_folders(&mut known);
    assert!(!resolved.has_gaps());
    assert_eq!(resolved.roots().len(), 16);
    let report = discover_roots(resolved.roots());
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.counts().roots_scanned, 16);
    assert_eq!(report.roots().len(), 16);
    assert!(
        report
            .roots()
            .iter()
            .all(|root| root.status == RootStatus::Scanned)
    );
    assert_eq!(report.artifacts().len(), 3);
    let synth = artifact_by_path(&report, "Synth.vst3");
    assert_eq!(synth.format(), PluginFormat::Vst3);
    assert_eq!(synth.metadata_status(), MetadataStatus::Valid);
    let legacy = artifact_by_path(&report, "Legacy.dll");
    assert_eq!(legacy.format(), PluginFormat::Vst2);
    assert_eq!(legacy.verification(), Verification::FilenameOnly);
    let thing = artifact_by_path(&report, "Thing.clap");
    assert_eq!(thing.format(), PluginFormat::Clap);
    assert_eq!(thing.verification(), Verification::FilenameOnly);

    let missing = resolve_sources(
        &mut MapKnownFolders {
            paths: BTreeMap::new(),
        },
        &mut EmptyRegistry,
        &mut EmptyEnvironment,
        &InventoryBudgets::default(),
    )
    .expect("valid budget");
    assert!(missing.roots().is_empty());
    assert!(missing.gaps().is_empty());
}

#[test]
fn vst3_sidecar_preference_fallback_and_filename_only_candidates_are_metadata_only() {
    let tree = TempTree::new("candidates");
    tree.directory(r"VST3");
    tree.directory(r"CLAP");
    tree.file(
        r"VST3\Preferred.vst3\Contents\Resources\moduleinfo.json",
        PREFERRED_MODULEINFO.as_bytes(),
    );
    tree.file(
        r"VST3\Preferred.vst3\Contents\moduleinfo.json",
        LEGACY_MODULEINFO.as_bytes(),
    );
    tree.file(
        r"VST3\Legacy.vst3\Contents\moduleinfo.json",
        LEGACY_MODULEINFO.as_bytes(),
    );
    tree.file(r"VST3\NoMeta.vst3\Contents\readme.txt", b"metadata absent");
    tree.file(r"VST3\Single.vst3", b"");
    tree.file(r"VST3\Helper.dll", b"");
    tree.file(r"VST3\BundleNeverDescend.vst3\Contents\Inner.dll", b"");
    tree.file(
        r"VST3\Oversized.vst3\Contents\Resources\moduleinfo.json",
        &vec![b' '; MAX_MODULEINFO_BYTES + 1],
    );
    tree.file(r"CLAP\Plug.clap", b"");
    tree.directory(r"CLAP\Bundle.clap");

    let mut known = MapKnownFolders::single(KnownFolder::ProgramFilesCommon, tree.root());
    let resolved = resolve_with_known_folders(&mut known);
    let report = discover_roots(resolved.roots());
    assert_eq!(report.outcome(), RefreshOutcome::Complete);

    let preferred = artifact_by_path(&report, "Preferred.vst3");
    assert_eq!(preferred.format(), PluginFormat::Vst3);
    assert_eq!(preferred.artifact_kind(), ArtifactKind::Bundle);
    assert_eq!(preferred.metadata_status(), MetadataStatus::Valid);
    assert_eq!(preferred.verification(), Verification::MetadataBacked);
    let info = preferred.module_info().expect("preferred moduleinfo");
    assert_eq!(info.location, ModuleInfoLocation::Resources);
    assert_eq!(
        info.name.as_ref().map(BoundedText::as_str),
        Some("Preferred Synth")
    );
    assert_eq!(preferred.declared_classes().len(), 1);
    assert_eq!(
        preferred.declared_classes()[0].cid.as_str(),
        "vst3:BD58B550F9E5634E9D2EFF39EA0927B1"
    );

    let legacy = artifact_by_path(&report, "Legacy.vst3");
    assert_eq!(legacy.metadata_status(), MetadataStatus::Valid);
    let legacy_info = legacy.module_info().expect("legacy moduleinfo");
    assert_eq!(legacy_info.location, ModuleInfoLocation::Legacy);
    assert_eq!(
        legacy_info.name.as_ref().map(BoundedText::as_str),
        Some("Legacy Synth")
    );

    let no_meta = artifact_by_path(&report, "NoMeta.vst3");
    assert_eq!(no_meta.metadata_status(), MetadataStatus::Absent);
    assert_eq!(no_meta.verification(), Verification::FilenameOnly);
    assert!(no_meta.declared_classes().is_empty());

    let oversized = artifact_by_path(&report, "Oversized.vst3");
    assert_eq!(oversized.metadata_status(), MetadataStatus::Oversized);
    assert_eq!(oversized.verification(), Verification::FilenameOnly);
    assert!(oversized.declared_classes().is_empty());

    let single = artifact_by_path(&report, "Single.vst3");
    assert_eq!(single.artifact_kind(), ArtifactKind::File);
    assert_eq!(single.metadata_status(), MetadataStatus::Absent);
    assert_eq!(single.verification(), Verification::FilenameOnly);

    let helper = artifact_by_path(&report, "Helper.dll");
    assert_eq!(helper.format(), PluginFormat::Vst2);
    assert_eq!(helper.artifact_kind(), ArtifactKind::File);
    assert_eq!(helper.metadata_status(), MetadataStatus::NotApplicable);
    assert_eq!(helper.verification(), Verification::FilenameOnly);
    assert_eq!(helper.display_label().as_str(), "Helper");

    let plug = artifact_by_path(&report, "Plug.clap");
    assert_eq!(plug.format(), PluginFormat::Clap);
    assert_eq!(plug.metadata_status(), MetadataStatus::NotApplicable);
    assert_eq!(plug.verification(), Verification::FilenameOnly);

    let clap_bundle = artifact_by_path(&report, "Bundle.clap");
    assert_eq!(clap_bundle.format(), PluginFormat::Clap);
    assert_eq!(clap_bundle.artifact_kind(), ArtifactKind::Bundle);
    assert_eq!(clap_bundle.metadata_status(), MetadataStatus::NotApplicable);

    assert!(
        report
            .artifacts()
            .iter()
            .all(|artifact| !artifact.relative_path().contains("Inner"))
    );
    assert_eq!(
        report.counts().candidate_artifacts,
        report.artifacts().len()
    );
}

#[test]
fn metadata_only_traversal_never_opens_candidate_binaries() {
    let tree = TempTree::new("metadata-only");
    tree.directory(r"VST3");
    tree.directory(r"CLAP");
    tree.file(
        r"VST3\Locked.vst3\Contents\Resources\moduleinfo.json",
        PREFERRED_MODULEINFO.as_bytes(),
    );
    let inner_dll = tree.file(r"VST3\Locked.vst3\Contents\x64\Locked.dll", b"binary");
    let clap = tree.file(r"CLAP\Locked.clap", b"binary");
    let single_vst3 = tree.file(r"VST3\LockedSingle.vst3", b"binary");
    let _held_inner = ExclusiveFile::hold(&inner_dll);
    let _held_clap = ExclusiveFile::hold(&clap);
    let _held_single = ExclusiveFile::hold(&single_vst3);

    let mut known = MapKnownFolders::single(KnownFolder::ProgramFilesCommon, tree.root());
    let resolved = resolve_with_known_folders(&mut known);
    let report = discover_roots(resolved.roots());
    assert_eq!(report.outcome(), RefreshOutcome::Complete);

    let bundle = artifact_by_path(&report, "Locked.vst3");
    assert_eq!(bundle.metadata_status(), MetadataStatus::Valid);
    assert_eq!(bundle.verification(), Verification::MetadataBacked);
    let clap_artifact = artifact_by_path(&report, "Locked.clap");
    assert_eq!(
        clap_artifact.metadata_status(),
        MetadataStatus::NotApplicable
    );
    assert_eq!(clap_artifact.verification(), Verification::FilenameOnly);
    let single = artifact_by_path(&report, "LockedSingle.vst3");
    assert_eq!(single.metadata_status(), MetadataStatus::Absent);
    assert_eq!(single.verification(), Verification::FilenameOnly);
    assert!(
        report
            .artifacts()
            .iter()
            .all(|artifact| !artifact.relative_path().contains("Locked.dll"))
    );
}

#[test]
fn held_sidecar_is_artifact_level_unreadable_metadata_without_partial_classes() {
    let tree = TempTree::new("held-sidecar");
    let sidecar = tree.file(
        r"VST3\Locked.vst3\Contents\Resources\moduleinfo.json",
        PREFERRED_MODULEINFO.as_bytes(),
    );
    let _held = ExclusiveFile::hold(&sidecar);
    let mut known = MapKnownFolders::single(KnownFolder::ProgramFilesCommon, tree.root());
    let resolved = resolve_with_known_folders(&mut known);
    let report = discover_roots(resolved.roots());
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    let artifact = artifact_by_path(&report, "Locked.vst3");
    assert_eq!(artifact.format(), PluginFormat::Vst3);
    assert_eq!(artifact.artifact_kind(), ArtifactKind::Bundle);
    assert_eq!(artifact.metadata_status(), MetadataStatus::Unreadable);
    assert_eq!(artifact.verification(), Verification::FilenameOnly);
    assert!(artifact.module_info().is_none());
    assert!(artifact.declared_classes().is_empty());
    assert_eq!(report.counts().declared_classes, 0);
}

#[test]
fn reparse_junctions_and_cycles_are_refused_without_following_or_hydrating() {
    let tree = TempTree::new("reparse");
    let target = tree.directory("Outside");
    tree.file(r"Outside\Hidden.dll", b"");
    let root = tree.directory("Root");
    let link = root.join("Link");
    create_junction(&link, &target);

    let root_text = root.to_str().expect("synthetic UTF-8 root");
    let spec = RootSpec::new(RootSourceKind::UserFolder, root_text).unwrap();
    let report = discover_roots(&[spec]);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::ReparsePoint));
    assert!(report.artifacts().is_empty());
    assert!(report.roots().is_empty());

    let cycle_root = tree.directory("CycleRoot");
    let cycle_link = cycle_root.join("Self");
    create_junction(&cycle_link, &cycle_root);
    let cycle_spec = RootSpec::new(
        RootSourceKind::UserFolder,
        cycle_root.to_str().expect("synthetic UTF-8 cycle root"),
    )
    .unwrap();
    let cycle_report = discover_roots(&[cycle_spec]);
    assert_eq!(cycle_report.outcome(), RefreshOutcome::Partial);
    assert_eq!(cycle_report.reason(), Some(ReasonCode::ReparsePoint));
    assert!(cycle_report.artifacts().is_empty());

    let junction_root = tree.path("RootJunction");
    create_junction(&junction_root, &target);
    let junction_spec = RootSpec::new(
        RootSourceKind::UserFolder,
        junction_root
            .to_str()
            .expect("synthetic UTF-8 junction root"),
    )
    .unwrap();
    let junction_report = discover_roots(&[junction_spec]);
    assert_eq!(junction_report.outcome(), RefreshOutcome::Partial);
    assert_eq!(junction_report.reason(), Some(ReasonCode::ReparsePoint));
    assert!(junction_report.artifacts().is_empty());
}

#[test]
fn reparse_sidecar_directory_is_unreadable_metadata_not_followed() {
    let tree = TempTree::new("sidecar-reparse");
    let sidecar_target = tree.directory("ExternalMetadata");
    tree.file(
        r"ExternalMetadata\moduleinfo.json",
        PREFERRED_MODULEINFO.as_bytes(),
    );
    tree.directory(r"Root\Reparse.vst3\Contents");
    create_junction(
        &tree.path(r"Root\Reparse.vst3\Contents\Resources"),
        &sidecar_target,
    );
    let root_text = tree
        .path("Root")
        .to_str()
        .expect("synthetic UTF-8 root")
        .to_owned();
    let spec = RootSpec::new(RootSourceKind::UserFolder, &root_text).unwrap();
    let report = discover_roots(&[spec]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 1);
    let artifact = &report.artifacts()[0];
    assert_eq!(artifact.format(), PluginFormat::Vst3);
    assert_eq!(artifact.metadata_status(), MetadataStatus::Unreadable);
    assert_eq!(artifact.verification(), Verification::FilenameOnly);
    assert!(artifact.declared_classes().is_empty());
}

#[test]
fn roots_are_deduplicated_by_opened_identity_and_optional_missing_is_normal() {
    let tree = TempTree::new("dedupe");
    tree.file(r"Dedupe\Demo.dll", b"");
    let root = tree.path("Dedupe");
    let root_text = root.to_str().expect("synthetic UTF-8 root").to_owned();
    let alternate_case = root_text.to_lowercase();
    assert_ne!(root_text, alternate_case);
    let roots = [
        RootSpec::new(RootSourceKind::UserFolder, &root_text).unwrap(),
        RootSpec::new(RootSourceKind::UserFolder, &alternate_case).unwrap(),
    ];
    let report = discover_roots(&roots);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.roots().len(), 2);
    assert_eq!(report.roots()[0].status, RootStatus::Scanned);
    assert_eq!(
        report.roots()[1].status,
        RootStatus::Deduplicated { first_index: 0 }
    );
    assert_eq!(report.counts().roots_scanned, 1);
    assert_eq!(report.counts().roots_deduplicated, 1);
    assert_eq!(report.artifacts().len(), 1);

    let missing = tree.path("MissingOptional");
    let missing_spec = RootSpec::new(
        RootSourceKind::Vst3Standard,
        missing.to_str().expect("synthetic UTF-8 missing path"),
    )
    .unwrap();
    let optional_report = discover_roots(&[missing_spec]);
    assert_eq!(optional_report.outcome(), RefreshOutcome::Complete);
    assert_eq!(optional_report.roots()[0].status, RootStatus::Missing);
    assert_eq!(optional_report.counts().roots_missing, 1);

    let user_missing = tree.path("MissingUser");
    let user_spec = RootSpec::new(
        RootSourceKind::UserFolder,
        user_missing.to_str().expect("synthetic UTF-8 user path"),
    )
    .unwrap();
    let user_report = discover_roots(&[user_spec]);
    assert_eq!(user_report.outcome(), RefreshOutcome::Partial);
    assert_eq!(user_report.reason(), Some(ReasonCode::MissingRoot));
    assert!(user_report.artifacts().is_empty());
}

#[test]
fn windows_port_reads_allowlisted_sidecar_directly() {
    let tree = TempTree::new("debug-sidecar");
    tree.file(
        r"VST3\Preferred.vst3\Contents\Resources\moduleinfo.json",
        PREFERRED_MODULEINFO.as_bytes(),
    );
    let root_text = tree.path("VST3").to_str().unwrap().to_owned();
    let root = RootPath::parse(&root_text).unwrap();
    let mut port = WindowsInventoryPort::new();
    let opened = port.open_root(&root).unwrap();
    assert!(matches!(opened, DirectoryOpen::Opened(_)));
    let DirectoryOpen::Opened(root_dir) = opened else {
        panic!("root missing");
    };
    let entry = match port.next_entry(root_dir.handle()).unwrap() {
        NextEntry::Entry(entry) => entry,
        NextEntry::End => panic!("no entry"),
    };
    let bundle = port
        .open_child_directory(root_dir.handle(), &entry.name)
        .unwrap();
    let DirectoryOpen::Opened(bundle_dir) = bundle else {
        panic!("bundle missing");
    };
    assert_eq!(bundle_dir.identity(), entry.identity);
    match port
        .read_sidecar(
            bundle_dir.handle(),
            ModuleInfoLocation::Resources,
            MAX_MODULEINFO_BYTES,
        )
        .unwrap()
    {
        SidecarRead::Read { bytes, .. } => assert_eq!(bytes.len(), PREFERRED_MODULEINFO.len()),
        SidecarRead::Missing | SidecarRead::TooLarge { .. } => {
            panic!("expected a bounded sidecar read")
        }
    }
    port.close_directory(bundle_dir.handle());
    port.close_directory(root_dir.handle());
}

#[test]
fn large_directory_enumeration_reads_all_handle_relative_batches() {
    let tree = TempTree::new("large-dir");
    let root = tree.directory("Many");
    for index in 0..420 {
        let name = format!("Candidate-{index:04}-{}.dll", "x".repeat(96));
        std::fs::write(root.join(name), b"").expect("synthetic candidate");
    }
    let spec = RootSpec::new(
        RootSourceKind::UserFolder,
        root.to_str().expect("synthetic UTF-8 root"),
    )
    .unwrap();
    let report = discover_roots(&[spec]);
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    assert_eq!(report.artifacts().len(), 420);
    assert_eq!(report.counts().candidate_artifacts, 420);
    assert!(report.counts().visited_entries >= 420);
}

struct FlStudioRegistryFixture {
    search_paths: Vec<RegistryValue>,
    install_path: Option<RegistryValue>,
}

impl RegistryPort for FlStudioRegistryFixture {
    fn read_vst2_path(
        &mut self,
        _hive: RegistryHive,
        _view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        Ok(None)
    }

    fn read_fl_studio_search_paths(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Vec<RegistryValue>, RegistryError> {
        if hive == RegistryHive::CurrentUser && view == RegistryView::Default {
            Ok(self.search_paths.clone())
        } else {
            Ok(Vec::new())
        }
    }

    fn read_fl_studio_install_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        if hive == RegistryHive::CurrentUser && view == RegistryView::Default {
            Ok(self.install_path.clone())
        } else {
            Ok(None)
        }
    }
}

#[test]
fn fl_studio_registry_fixture_resolves_placeholder_and_scans_synthetic_roots() {
    let tree = TempTree::new("fl-registry-fixture");
    tree.file(r"FlRoot\Plugins\Synth.dll", b"");
    tree.file(r"FlDirect\Legacy.clap", b"");
    let fl_root = tree.path("FlRoot");
    let fl_direct = tree.path("FlDirect");
    let mut registry = FlStudioRegistryFixture {
        search_paths: vec![
            RegistryValue::new(
                fl_direct
                    .to_str()
                    .expect("synthetic UTF-8 fixture root")
                    .to_owned(),
                false,
            ),
            RegistryValue::new(r"%FLPath%\Plugins", false),
        ],
        install_path: Some(RegistryValue::new(
            fl_root
                .to_str()
                .expect("synthetic UTF-8 fixture root")
                .to_owned(),
            false,
        )),
    };
    let resolved = resolve_sources(
        &mut MapKnownFolders {
            paths: BTreeMap::new(),
        },
        &mut registry,
        &mut EmptyEnvironment,
        &InventoryBudgets::default(),
    )
    .expect("valid budget");
    assert!(!resolved.has_gaps());
    assert_eq!(resolved.roots().len(), 2);
    assert!(
        resolved
            .roots()
            .iter()
            .all(|root| root.source_kind() == RootSourceKind::FlStudioRegistry)
    );
    let report = discover_roots(resolved.roots());
    assert_eq!(report.outcome(), RefreshOutcome::Complete);
    let synth = artifact_by_path(&report, "Synth.dll");
    assert_eq!(synth.source_kind(), RootSourceKind::FlStudioRegistry);
    assert_eq!(synth.format(), PluginFormat::Vst2);
    assert_eq!(synth.verification(), Verification::FilenameOnly);
    let legacy = artifact_by_path(&report, "Legacy.clap");
    assert_eq!(legacy.source_kind(), RootSourceKind::FlStudioRegistry);
    assert_eq!(legacy.format(), PluginFormat::Clap);
    assert_eq!(legacy.verification(), Verification::FilenameOnly);
}
