use super::*;
use fs_enum::{
    CancellationToken, DirectoryCaseSensitivity, DirectoryCursor, DirectoryEntry, EntryKind,
    FileMetadata, FilesystemPort, FilesystemQualification, IdentityQualification, NoProgress,
    PortError, QualifiedIdentity, RootMetadata,
};
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Default, Debug)]
struct Counters {
    inspect_root: usize,
    open_root: usize,
    next_entry: usize,
    read_metadata: usize,
    open_directory: usize,
    requested_roots: Vec<PathBuf>,
    content_reads: usize,
}

#[derive(Clone)]
struct FakePort {
    state: Rc<RefCell<FakeState>>,
    counters: Rc<RefCell<Counters>>,
}

struct FakeState {
    qualification: FilesystemQualification,
    root_metadata: FileMetadata,
    root_results: VecDeque<Result<RootMetadata, PortError>>,
    directories: BTreeMap<String, Vec<Result<DirectoryEntry, PortError>>>,
    metadata: BTreeMap<String, Result<FileMetadata, PortError>>,
    open_directory_errors: BTreeMap<String, PortError>,
    case_sensitivity: BTreeMap<String, DirectoryCaseSensitivity>,
    next_directory_id: u128,
    cancel_on_metadata: Option<(String, CancellationToken)>,
}

fn identity(id: u128) -> Option<QualifiedIdentity> {
    Some(QualifiedIdentity {
        volume_serial: 7,
        file_id: id,
        qualification: IdentityQualification::LocalNtfs,
    })
}

fn directory_metadata(id: u128) -> FileMetadata {
    FileMetadata {
        kind: EntryKind::Directory,
        byte_size: 0,
        modified_unix_ns: 100,
        identity: identity(id),
        reparse_point: false,
        recall_or_offline: false,
        hardlink_count: None,
    }
}

fn file_metadata(id: u128, size: u64) -> FileMetadata {
    FileMetadata {
        kind: EntryKind::File,
        byte_size: size,
        modified_unix_ns: 1_700_000_000_000_000_000,
        identity: identity(id),
        reparse_point: false,
        recall_or_offline: false,
        hardlink_count: Some(1),
    }
}

fn root_path() -> PathBuf {
    if cfg!(windows) {
        PathBuf::from(r"C:\synthetic-media-root")
    } else {
        PathBuf::from("/synthetic-media-root")
    }
}

fn join(parent: &str, name: &str) -> String {
    if parent == "." || parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}\\{name}")
    }
}

impl FakePort {
    fn new() -> Self {
        let mut metadata = BTreeMap::new();
        metadata.insert(".".to_owned(), Ok(directory_metadata(900)));
        let mut directories = BTreeMap::new();
        directories.insert(".".to_owned(), Vec::new());
        Self {
            state: Rc::new(RefCell::new(FakeState {
                qualification: FilesystemQualification::LocalNtfs,
                root_metadata: directory_metadata(900),
                root_results: VecDeque::new(),
                directories,
                metadata,
                open_directory_errors: BTreeMap::new(),
                case_sensitivity: BTreeMap::new(),
                next_directory_id: 10,
                cancel_on_metadata: None,
            })),
            counters: Rc::new(RefCell::new(Counters::default())),
        }
    }

    fn counters(&self) -> Rc<RefCell<Counters>> {
        self.counters.clone()
    }

    fn add_directory(&self, path: &str, entries: Vec<Result<DirectoryEntry, PortError>>) {
        let mut state = self.state.borrow_mut();
        if path != "." {
            let id = state.next_directory_id;
            state.next_directory_id += 1;
            state
                .metadata
                .insert(path.to_owned(), Ok(directory_metadata(id)));
        }
        state.directories.insert(path.to_owned(), entries);
    }

    fn add_file(&self, path: &str, metadata: Result<FileMetadata, PortError>) {
        self.state
            .borrow_mut()
            .metadata
            .insert(path.to_owned(), metadata);
    }

    fn add_file_in(&self, directory: &str, name: &str, metadata: Result<FileMetadata, PortError>) {
        self.add_file(&join(directory, name), metadata);
    }

    fn set_qualification(&self, qualification: FilesystemQualification) {
        let mut state = self.state.borrow_mut();
        state.qualification = qualification;
        if qualification == FilesystemQualification::DriveVirtual {
            state.root_metadata.identity = None;
            state.root_metadata.hardlink_count = None;
        }
    }

    fn set_root_recall(&self) {
        self.state.borrow_mut().root_metadata.recall_or_offline = true;
    }

    fn set_root_reparse(&self) {
        self.state.borrow_mut().root_metadata.reparse_point = true;
    }

    fn set_root_no_identity(&self) {
        self.state.borrow_mut().root_metadata.identity = None;
    }

    fn cancel_on_metadata(&self, path: &str, token: CancellationToken) {
        self.state.borrow_mut().cancel_on_metadata = Some((path.to_owned(), token));
    }

    fn set_case_sensitivity(&self, path: &str, sensitivity: DirectoryCaseSensitivity) {
        self.state
            .borrow_mut()
            .case_sensitivity
            .insert(path.to_owned(), sensitivity);
    }

    fn fail_open_directory(&self, path: &str, error: PortError) {
        self.state
            .borrow_mut()
            .open_directory_errors
            .insert(path.to_owned(), error);
    }

    fn queue_root_result(&self, result: Result<RootMetadata, PortError>) {
        self.state.borrow_mut().root_results.push_back(result);
    }

    fn root_metadata_for(&self, state: &FakeState) -> RootMetadata {
        RootMetadata {
            metadata: state.root_metadata.clone(),
            qualification: state.qualification,
        }
    }
}

struct FakeCursor {
    port: FakePort,
    current: String,
    entries: VecDeque<Result<DirectoryEntry, PortError>>,
}

impl DirectoryCursor for FakeCursor {
    fn next_entry(&mut self) -> Result<Option<DirectoryEntry>, PortError> {
        self.port.counters.borrow_mut().next_entry += 1;
        self.entries.pop_front().transpose()
    }

    fn read_metadata(&mut self, entry: &DirectoryEntry) -> Result<FileMetadata, PortError> {
        let name = entry.name.to_string_lossy().into_owned();
        let key = join(&self.current, &name);
        let cancel = {
            let mut state = self.port.state.borrow_mut();
            if let Some((target, token)) = state.cancel_on_metadata.take() {
                if target == key {
                    token.cancel();
                } else {
                    state.cancel_on_metadata = Some((target, token));
                }
            }
            state.metadata.get(&key).cloned()
        };
        self.port.counters.borrow_mut().read_metadata += 1;
        cancel.unwrap_or(Err(PortError::NotFound))
    }

    fn open_directory(
        &mut self,
        entry: &DirectoryEntry,
    ) -> Result<fs_enum::OpenedDirectory, PortError> {
        let name = entry.name.to_string_lossy().into_owned();
        let key = join(&self.current, &name);
        let state = self.port.state.borrow();
        if let Some(error) = state.open_directory_errors.get(&key).copied() {
            return Err(error);
        }
        let metadata = state
            .metadata
            .get(&key)
            .cloned()
            .unwrap_or(Err(PortError::NotFound))?;
        if metadata.kind != EntryKind::Directory {
            return Err(PortError::Other);
        }
        let entries = state
            .directories
            .get(&key)
            .cloned()
            .ok_or(PortError::NotFound)?;
        let case_sensitivity = state
            .case_sensitivity
            .get(&key)
            .copied()
            .unwrap_or_default();
        drop(state);
        self.port.counters.borrow_mut().open_directory += 1;
        Ok(fs_enum::OpenedDirectory {
            metadata,
            case_sensitivity,
            cursor: Box::new(FakeCursor {
                port: self.port.clone(),
                current: key,
                entries: entries.into(),
            }),
        })
    }
}

impl FilesystemPort for FakePort {
    fn inspect_root(&mut self, root: &Path) -> Result<RootMetadata, PortError> {
        let mut counters = self.counters.borrow_mut();
        counters.inspect_root += 1;
        counters.requested_roots.push(root.to_path_buf());
        drop(counters);
        let mut state = self.state.borrow_mut();
        if let Some(result) = state.root_results.pop_front() {
            return result;
        }
        Ok(self.root_metadata_for(&state))
    }

    fn open_root(&mut self, root: &Path) -> Result<fs_enum::OpenedDirectory, PortError> {
        {
            let mut counters = self.counters.borrow_mut();
            counters.open_root += 1;
            counters.requested_roots.push(root.to_path_buf());
        }
        let state = self.state.borrow();
        let root_metadata = state.root_metadata.clone();
        let entries = state
            .directories
            .get(".")
            .cloned()
            .ok_or(PortError::NotFound)?;
        let case_sensitivity = state.case_sensitivity.get(".").copied().unwrap_or_default();
        drop(state);
        Ok(fs_enum::OpenedDirectory {
            metadata: root_metadata,
            case_sensitivity,
            cursor: Box::new(FakeCursor {
                port: self.clone(),
                current: ".".to_owned(),
                entries: entries.into(),
            }),
        })
    }
}

fn entry(name: &str) -> Result<DirectoryEntry, PortError> {
    Ok(DirectoryEntry::new(name))
}

fn enumerate<C: Cancellation>(
    port: &mut FakePort,
    limits: &ExportEnumerationLimits,
    cancellation: &C,
) -> ExportEnumerationResult {
    let root = root_path();
    let mut progress = NoProgress;
    enumerate_audio_exports(port, &root, limits, cancellation, &mut progress)
}

struct NeverCancelled;
impl Cancellation for NeverCancelled {
    fn is_cancelled(&self) -> bool {
        false
    }
}

#[test]
fn enumerates_only_supported_audio_metadata_and_flags_hardlinks() {
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry("mix.wav"),
            entry("song.MP3"),
            entry("master.Flac"),
            entry("sample.ogg"),
            entry("notes.txt"),
            entry("project.flp"),
            entry("huge.wav"),
            entry("alias.wav"),
            entry("unknown.wav"),
            entry("café 日本語 😀.wav"),
            entry("exports"),
        ],
    );
    port.add_file_in(".", "mix.wav", Ok(file_metadata(1, 1024)));
    port.add_file_in(".", "song.MP3", Ok(file_metadata(2, 2048)));
    port.add_file_in(".", "master.Flac", Ok(file_metadata(3, 4096)));
    port.add_file_in(".", "sample.ogg", Ok(file_metadata(4, 512)));
    port.add_file_in(".", "notes.txt", Ok(file_metadata(5, 10)));
    port.add_file_in(".", "project.flp", Ok(file_metadata(6, 20)));
    let mut huge = file_metadata(7, MAX_EXPORT_CANDIDATE_BYTES + 1);
    huge.hardlink_count = Some(1);
    port.add_file_in(".", "huge.wav", Ok(huge));
    let mut alias = file_metadata(8, 100);
    alias.hardlink_count = Some(2);
    port.add_file_in(".", "alias.wav", Ok(alias));
    let mut unknown_links = file_metadata(9, 100);
    unknown_links.hardlink_count = None;
    port.add_file_in(".", "unknown.wav", Ok(unknown_links));
    port.add_file_in(".", "café 日本語 😀.wav", Ok(file_metadata(10, 100)));
    port.add_directory("exports", vec![entry("bounce.flac")]);
    port.add_file_in("exports", "bounce.flac", Ok(file_metadata(11, 300)));

    let counters = port.counters();
    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result.candidates().iter().collect();
    assert_eq!(candidates.len(), 7);
    assert!(candidates.iter().any(|candidate| {
        candidate.locator().as_str() == "exports\\bounce.flac"
            && candidate.format() == AudioExportFormat::Flac
            && candidate.byte_size() == 300
            && candidate.hardlink_state() == HardlinkState::Exclusive
    }));
    let mix = candidates
        .iter()
        .find(|candidate| candidate.display_filename() == "mix.wav")
        .expect("mix candidate");
    assert_eq!(mix.format(), AudioExportFormat::Wav);
    assert_eq!(mix.byte_size(), 1024);
    assert_eq!(mix.modified_at_ns(), 1_700_000_000_000_000_000);
    assert_eq!(mix.identity().volume_serial(), "7");
    assert!(!mix.content_read_eligible());
    let alias = candidates
        .iter()
        .find(|candidate| candidate.display_filename() == "alias.wav")
        .expect("alias candidate");
    assert_eq!(alias.hardlink_count(), Some(2));
    assert_eq!(alias.hardlink_state(), HardlinkState::Ambiguous);
    assert!(
        !alias
            .hardlink_state()
            .content_reads_allowed_by_hardlink_policy()
    );
    let unknown = candidates
        .iter()
        .find(|candidate| candidate.display_filename() == "unknown.wav")
        .expect("unknown link candidate");
    assert_eq!(unknown.hardlink_state(), HardlinkState::Ambiguous);
    assert!(candidates.iter().any(|candidate| {
        candidate.display_filename() == "café 日本語 😀.wav"
            && candidate.identity().file_id() == "10"
    }));
    let reasons: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert!(reasons.contains(&("sample.ogg", ExportExclusionReason::UnsupportedFormat)));
    assert!(reasons.contains(&("huge.wav", ExportExclusionReason::Oversized)));
    assert_eq!(reasons.len(), 2);
    let counters = counters.borrow();
    assert_eq!(counters.content_reads, 0);
    assert_eq!(counters.inspect_root, 2, "initial and final root check");
    assert_eq!(counters.open_root, 1);
    assert!(counters.read_metadata > 0);
    assert!(
        counters
            .requested_roots
            .iter()
            .all(|root| root == &root_path())
    );
}

#[test]
fn every_public_limit_breach_has_a_fixed_non_authoritative_outcome() {
    // Candidate count (total audio-family observations).
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("a.wav"), entry("b.wav"), entry("c.wav")]);
        for (index, name) in ["a.wav", "b.wav", "c.wav"].iter().enumerate() {
            port.add_file_in(".", name, Ok(file_metadata(index as u128 + 1, 10)));
        }
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_candidates: 2,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
        assert!(result.candidates().is_empty());
        assert!(result.exclusions().is_empty());
    }
    // Traversal depth.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("one")]);
        port.add_directory("one", vec![entry("two")]);
        port.add_directory("one\\two", vec![entry("a.wav")]);
        port.add_file_in("one\\two", "a.wav", Ok(file_metadata(1, 10)));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_depth: 2,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
    }
    // Directory count.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("one")]);
        port.add_directory("one", Vec::new());
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_directories: 1,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
    }
    // Entry count.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("a.wav"), entry("b.wav")]);
        port.add_file_in(".", "a.wav", Ok(file_metadata(1, 10)));
        port.add_file_in(".", "b.wav", Ok(file_metadata(2, 10)));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_entries: 1,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
    }
    // Per-path bytes. The root validation must pass while one child path
    // exceeds the configured per-path bound.
    {
        let mut port = FakePort::new();
        let name = format!("{}.wav", "long-file-name-".repeat(4));
        port.add_directory(".", vec![entry(&name)]);
        port.add_file_in(".", &name, Ok(file_metadata(1, 10)));
        let root_bound = root_path().to_string_lossy().len();
        assert!(name.len() > root_bound);
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_path_bytes: root_bound,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
    }
    // Total path bytes.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("aa.wav"), entry("bb.wav")]);
        port.add_file_in(".", "aa.wav", Ok(file_metadata(1, 10)));
        port.add_file_in(".", "bb.wav", Ok(file_metadata(2, 10)));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_total_path_bytes: 8,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
    }
    // Invalid limits fail closed before touching the port.
    {
        let mut port = FakePort::new();
        port.add_directory(".", Vec::new());
        let counters = port.counters();
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits {
                max_depth: 0,
                ..ExportEnumerationLimits::default()
            },
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Invalid);
        assert_eq!(counters.borrow().inspect_root, 0);
        let over_cap = ExportEnumerationLimits {
            max_candidates: MAX_EXPORT_CANDIDATES + 1,
            ..ExportEnumerationLimits::default()
        };
        assert!(!over_cap.validate());
    }
}

#[test]
fn oversized_and_unsupported_candidates_are_excluded_with_fixed_reasons() {
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry("tiny.wav"),
            entry("big.wav"),
            entry("unsupported.aac"),
            entry("unsupported.wave"),
            entry("odd.wav"),
        ],
    );
    port.add_file_in(".", "tiny.wav", Ok(file_metadata(1, 10)));
    port.add_file_in(".", "big.wav", Ok(file_metadata(2, 100)));
    port.add_file_in(".", "unsupported.aac", Ok(file_metadata(3, 10)));
    port.add_file_in(".", "unsupported.wave", Ok(file_metadata(4, 10)));
    let mut odd = file_metadata(5, 10);
    odd.hardlink_count = Some(1);
    port.add_file_in(".", "odd.wav", Ok(odd));
    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits {
            max_candidate_bytes: 50,
            max_path_bytes: MAX_EXPORT_PATH_BYTES,
            ..ExportEnumerationLimits::default()
        },
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.candidates().len(), 2);
    let reasons: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert!(reasons.contains(&("big.wav", ExportExclusionReason::Oversized)));
    assert!(reasons.contains(&("unsupported.aac", ExportExclusionReason::UnsupportedFormat)));
    assert!(reasons.contains(&("unsupported.wave", ExportExclusionReason::UnsupportedFormat)));
}

#[test]
fn non_authoritative_states_return_no_candidates() {
    // Denied metadata read.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("a.wav")]);
        port.add_file_in(".", "a.wav", Err(PortError::AccessDenied));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Denied);
        assert!(!result.is_authoritative());
        assert!(result.candidates().is_empty());
    }
    // Offline/recall candidate placeholder.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("cloud.wav")]);
        let mut cloud = file_metadata(1, 10);
        cloud.recall_or_offline = true;
        port.add_file_in(".", "cloud.wav", Ok(cloud));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Partial);
        assert!(result.candidates().is_empty());
    }
    // Offline/recall root.
    {
        let mut port = FakePort::new();
        port.set_root_recall();
        port.add_directory(".", Vec::new());
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::RootUnavailable);
        assert!(result.candidates().is_empty());
    }
    // Drive virtual candidate mode is never accepted for exports.
    {
        let mut port = FakePort::new();
        port.set_qualification(FilesystemQualification::DriveVirtual);
        port.add_directory(".", vec![entry("a.wav")]);
        port.add_file_in(".", "a.wav", Ok(file_metadata(1, 10)));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(
            result.outcome(),
            ExportEnumerationOutcome::UnsupportedFilesystem
        );
        assert!(result.candidates().is_empty());
    }
    // Missing qualified source identity.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("a.wav")]);
        let mut unqualified = file_metadata(1, 10);
        unqualified.identity = None;
        port.add_file_in(".", "a.wav", Ok(unqualified));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Partial);
        assert!(result.candidates().is_empty());
    }
    // Missing root identity.
    {
        let mut port = FakePort::new();
        port.set_root_no_identity();
        port.add_directory(".", Vec::new());
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Partial);
    }
    // Reparse root.
    {
        let mut port = FakePort::new();
        port.set_root_reparse();
        port.add_directory(".", Vec::new());
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::RootUnavailable);
    }
    // Directory junction/reparse discovered at metadata time is a coverage
    // failure, never a clean exclusion that could mark files missing.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("jump")]);
        let mut jump = directory_metadata(2);
        jump.reparse_point = true;
        port.add_file("jump", Ok(jump));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Partial);
        assert!(result.candidates().is_empty());
    }
    // Leaf reparse file is a policy exclusion and is not enumerated.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("link.wav"), entry("real.wav")]);
        let mut link = file_metadata(1, 10);
        link.reparse_point = true;
        port.add_file_in(".", "link.wav", Ok(link));
        port.add_file_in(".", "real.wav", Ok(file_metadata(2, 10)));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert!(result.is_authoritative());
        assert_eq!(result.candidates().len(), 1);
        assert_eq!(result.candidates()[0].display_filename(), "real.wav");
    }
    // Cooperative cancellation during traversal discards everything.
    {
        let mut port = FakePort::new();
        let token = CancellationToken::new();
        port.add_directory(".", vec![entry("a.wav"), entry("b.wav")]);
        port.add_file_in(".", "a.wav", Ok(file_metadata(1, 10)));
        port.add_file_in(".", "b.wav", Ok(file_metadata(2, 10)));
        port.cancel_on_metadata("a.wav", token.clone());
        let result = enumerate(&mut port, &ExportEnumerationLimits::default(), &token);
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Cancelled);
        assert!(result.candidates().is_empty());
    }
    // Root disappearance at final validation.
    {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("a.wav")]);
        port.add_file_in(".", "a.wav", Ok(file_metadata(1, 10)));
        port.queue_root_result(Ok(RootMetadata {
            metadata: directory_metadata(900),
            qualification: FilesystemQualification::LocalNtfs,
        }));
        port.queue_root_result(Err(PortError::NotFound));
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::RootUnavailable);
        assert!(result.candidates().is_empty());
    }
}

#[test]
fn planted_flp_references_and_unknown_formats_probe_nothing_outside_the_root() {
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry("project.flp"),
            entry("unknown.xyz"),
            entry("bounce.wav"),
        ],
    );
    port.add_file_in(".", "project.flp", Ok(file_metadata(1, 50)));
    port.add_file_in(".", "unknown.xyz", Ok(file_metadata(2, 50)));
    port.add_file_in(".", "bounce.wav", Ok(file_metadata(3, 50)));
    let counters = port.counters();
    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.candidates().len(), 1);
    assert_eq!(result.candidates()[0].display_filename(), "bounce.wav");
    let counters = counters.borrow();
    assert_eq!(counters.content_reads, 0);
    assert_eq!(counters.requested_roots.len(), 3);
    assert!(
        counters
            .requested_roots
            .iter()
            .all(|root| root == &root_path())
    );
}

#[test]
fn many_candidates_and_deep_traversal_stay_bounded() {
    let mut port = FakePort::new();
    let mut root_entries = Vec::new();
    for index in 0..300 {
        let name = format!("export-{index:03}.wav");
        root_entries.push(entry(&name));
        port.add_file_in(".", &name, Ok(file_metadata(index + 1, 10)));
    }
    port.add_directory(".", root_entries);
    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.candidates().len(), 300);

    let mut deep = FakePort::new();
    let mut parent = ".".to_owned();
    deep.add_directory(".", vec![entry("d0")]);
    for index in 0..65 {
        let next = format!("d{index}");
        let child = if index == 0 {
            "d0".to_owned()
        } else {
            format!("d{}", index)
        };
        let key = if parent == "." {
            child.clone()
        } else {
            format!("{parent}\\{child}")
        };
        let next_name = format!("d{}", index + 1);
        if index < 64 {
            deep.add_directory(&key, vec![entry(&next_name)]);
        } else {
            deep.add_directory(&key, Vec::new());
        }
        parent = key;
        let _ = next;
    }
    let result = enumerate(
        &mut deep,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
}

#[test]
fn filename_bounds_and_adr_007_forbidden_forms_fail_closed() {
    for valid in [
        "bounce.wav",
        "exports\\bounce.MP3",
        "a\\b\\c.flac",
        "café 日本語 😀.wav",
    ] {
        let locator = ExportLocator::parse(valid).expect("valid locator");
        assert_eq!(locator.as_str(), valid);
    }
    for (value, expected) in [
        ("", LocatorError::Empty),
        (r"C:\x.wav", LocatorError::DriveOrAlternateStream),
        (r"\x.wav", LocatorError::AbsoluteOrSeparator),
        ("/x.wav", LocatorError::AbsoluteOrSeparator),
        (r"\\server\share\x.wav", LocatorError::AbsoluteOrSeparator),
        (r"\\?\C:\x.wav", LocatorError::AbsoluteOrSeparator),
        (r"\\.\pipe\x.wav", LocatorError::AbsoluteOrSeparator),
        ("x.wav:stream", LocatorError::DriveOrAlternateStream),
        ("x.wav:ads", LocatorError::DriveOrAlternateStream),
        ("exports/bounce.wav", LocatorError::AbsoluteOrSeparator),
        (".\\x.wav", LocatorError::ParentOrCurrent),
        ("..\\x.wav", LocatorError::ParentOrCurrent),
        ("a\\..\\x.wav", LocatorError::ParentOrCurrent),
        ("a\n.wav", LocatorError::ControlOrBidi),
        ("a\u{202e}b.wav", LocatorError::ControlOrBidi),
        ("%FLStudioData%\\x.wav", LocatorError::Placeholder),
        ("$HOME\\x.wav", LocatorError::Placeholder),
        ("*.wav", LocatorError::InvalidCharacter),
        (
            "<img src=x onerror=alert(1)>.wav",
            LocatorError::InvalidCharacter,
        ),
        ("CON.wav", LocatorError::ReservedName),
        ("con.wav", LocatorError::ReservedName),
        ("COM1.wav", LocatorError::ReservedName),
        ("x.wav.", LocatorError::TrailingDotOrSpace),
        ("x.wav ", LocatorError::TrailingDotOrSpace),
        ("X~1.wav", LocatorError::ShortNameAlias),
        ("x.ogg", LocatorError::UnsupportedExtension),
        ("x.aac", LocatorError::UnsupportedExtension),
    ] {
        assert_eq!(
            validate_relative_locator(value),
            Err(expected),
            "unexpected result for {value:?}"
        );
    }
    let too_deep = (0..=MAX_LOCATOR_COMPONENTS)
        .map(|index| format!("d{index}"))
        .chain(std::iter::once("x.wav".to_owned()))
        .collect::<Vec<_>>()
        .join("\\");
    assert_eq!(
        validate_relative_locator(&too_deep),
        Err(LocatorError::TooDeep)
    );
    let too_long = format!("{}.wav", "a".repeat(MAX_LOCATOR_BYTES));
    assert_eq!(
        validate_relative_locator(&too_long),
        Err(LocatorError::TooLong)
    );
    assert!(validate_display_filename("café 日本語 😀.wav").is_ok());
    assert_eq!(
        validate_display_filename("a\u{202e}.wav"),
        Err(LocatorError::ControlOrBidi)
    );
    assert_eq!(
        validate_display_filename("a\n.wav"),
        Err(LocatorError::ControlOrBidi)
    );
    for (value, expected) in [
        ("", LocatorError::Empty),
        ("sub\\bounce.wav", LocatorError::AbsoluteOrSeparator),
        ("sub/bounce.wav", LocatorError::AbsoluteOrSeparator),
        (r"\bounce.wav", LocatorError::AbsoluteOrSeparator),
        ("/bounce.wav", LocatorError::AbsoluteOrSeparator),
        (
            r"\\server\share\bounce.wav",
            LocatorError::AbsoluteOrSeparator,
        ),
        ("CON.wav", LocatorError::ReservedName),
        ("X~1.wav", LocatorError::ShortNameAlias),
        ("x.ogg", LocatorError::UnsupportedExtension),
        ("x.wav:stream", LocatorError::DriveOrAlternateStream),
    ] {
        assert_eq!(
            validate_display_filename(value),
            Err(expected),
            "unexpected display result for {value:?}"
        );
    }
    let max_units_name = format!("{}.wav", "a".repeat(MAX_DISPLAY_FILENAME_UTF16 - 4));
    assert!(validate_display_filename(&max_units_name).is_ok());
    let too_many_units = format!("{}.wav", "a".repeat(MAX_DISPLAY_FILENAME_UTF16 - 3));
    assert_eq!(
        validate_display_filename(&too_many_units),
        Err(LocatorError::TooLong)
    );
    let long_name = format!("{}.wav", "a".repeat(MAX_DISPLAY_FILENAME_BYTES));
    assert_eq!(
        validate_display_filename(&long_name),
        Err(LocatorError::TooLong)
    );
}

#[test]
fn overlong_filenames_are_excluded_with_a_bounded_label() {
    let max_name = format!("{}.wav", "a".repeat(MAX_DISPLAY_FILENAME_UTF16 - 4));
    let long_name = format!("{}.wav", "a".repeat(MAX_DISPLAY_FILENAME_BYTES + 100));
    let mut port = FakePort::new();
    port.add_directory(".", vec![entry(&max_name), entry(&long_name)]);
    port.add_file_in(".", &max_name, Ok(file_metadata(1, 10)));
    port.add_file_in(".", &long_name, Ok(file_metadata(2, 10)));
    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.candidates().len(), 1);
    assert_eq!(result.candidates()[0].display_filename(), max_name);
    assert_eq!(result.exclusions().len(), 1);
    assert_eq!(
        result.exclusions()[0].reason(),
        ExportExclusionReason::FilenameTooLong
    );
    assert!(result.exclusions()[0].label().len() <= MAX_DISPLAY_FILENAME_BYTES);
    assert!(result.exclusions()[0].label().encode_utf16().count() <= MAX_DISPLAY_FILENAME_UTF16);
}

#[test]
fn unsupported_audio_extensions_are_excluded_and_unrelated_files_ignored() {
    let unsupported = [
        "wave", "aac", "ogg", "oga", "opus", "m4a", "mp4", "wma", "aif", "aiff",
    ];
    let unsupported_names: Vec<String> = unsupported
        .iter()
        .enumerate()
        .map(|(index, extension)| {
            if index % 2 == 0 {
                format!("u{index:02}.{}", extension.to_uppercase())
            } else {
                format!("u{index:02}.{extension}")
            }
        })
        .collect();
    let supported_names = ["mix.WAV", "song.Mp3", "master.FLAC", "take.1.WAV"];
    let ignored_names = [
        "notes.txt",
        "project.flp",
        "archive.wav.bak",
        "take.mp3.tmp",
        "noext",
        ".wav",
        "cover.m4b",
    ];
    let mut port = FakePort::new();
    let mut root_entries: Vec<Result<DirectoryEntry, PortError>> = Vec::new();
    for name in unsupported_names
        .iter()
        .map(String::as_str)
        .chain(supported_names.iter().copied())
        .chain(ignored_names.iter().copied())
    {
        root_entries.push(entry(name));
    }
    port.add_directory(".", root_entries);
    for (index, name) in unsupported_names.iter().enumerate() {
        port.add_file_in(".", name, Ok(file_metadata(index as u128 + 1, 10)));
    }
    for (index, name) in supported_names.iter().enumerate() {
        port.add_file_in(".", name, Ok(file_metadata(index as u128 + 100, 20)));
    }
    for (index, name) in ignored_names.iter().enumerate() {
        port.add_file_in(".", name, Ok(file_metadata(index as u128 + 200, 30)));
    }

    let counters = port.counters();
    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| (candidate.display_filename(), candidate.format()))
        .collect();
    assert_eq!(
        candidates,
        vec![
            ("mix.WAV", AudioExportFormat::Wav),
            ("song.Mp3", AudioExportFormat::Mp3),
            ("master.FLAC", AudioExportFormat::Flac),
            ("take.1.WAV", AudioExportFormat::Wav),
        ]
    );
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(exclusions.len(), unsupported_names.len());
    for (exclusion, expected_label) in exclusions.iter().zip(&unsupported_names) {
        assert_eq!(exclusion.0, expected_label);
        assert_eq!(exclusion.1, ExportExclusionReason::UnsupportedFormat);
    }
    for ignored in ignored_names {
        assert!(
            !exclusions.iter().any(|(label, _)| *label == ignored),
            "unrelated file {ignored} must not be recorded as an exclusion"
        );
    }
    assert_eq!(counters.borrow().content_reads, 0);
}

#[test]
fn locator_forbidden_filenames_are_excluded_without_blocking_readable_siblings() {
    let forbidden = [
        ("CON.wav", LocatorError::ReservedName),
        ("X~1.wav", LocatorError::ShortNameAlias),
        ("a\u{202e}.wav", LocatorError::ControlOrBidi),
        ("%FLStudioData%.wav", LocatorError::Placeholder),
        ("$HOME.wav", LocatorError::Placeholder),
        ("COM1.MP3", LocatorError::ReservedName),
    ];
    for (name, expected) in forbidden {
        assert_eq!(validate_relative_locator(name), Err(expected));
    }
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry("CON.wav"),
            entry("good.wav"),
            entry("X~1.wav"),
            entry("a\u{202e}.wav"),
            entry("%FLStudioData%.wav"),
            entry("$HOME.wav"),
            entry("COM1.MP3"),
            entry("clean.FLAC"),
        ],
    );
    for (index, (name, _)) in forbidden.iter().enumerate() {
        port.add_file_in(".", name, Ok(file_metadata(index as u128 + 1, 10)));
    }
    port.add_file_in(".", "good.wav", Ok(file_metadata(100, 10)));
    port.add_file_in(".", "clean.FLAC", Ok(file_metadata(101, 10)));

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    assert_eq!(candidates, vec!["good.wav", "clean.FLAC"]);
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(
        exclusions,
        vec![
            ("CON.wav", ExportExclusionReason::InvalidLocator),
            ("X~1.wav", ExportExclusionReason::InvalidLocator),
            ("a\u{fffd}.wav", ExportExclusionReason::InvalidLocator),
            ("%FLStudioData%.wav", ExportExclusionReason::InvalidLocator),
            ("$HOME.wav", ExportExclusionReason::InvalidLocator),
            ("COM1.MP3", ExportExclusionReason::InvalidLocator),
        ]
    );
}

#[test]
fn alias_policy_exclusions_keep_audio_family_classification_and_order() {
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry("CON.ogg"),
            entry("CON.txt"),
            entry("good.wav"),
            entry("COM1.wav"),
        ],
    );
    for (index, name) in ["CON.ogg", "CON.txt", "good.wav", "COM1.wav"]
        .iter()
        .enumerate()
    {
        port.add_file_in(".", name, Ok(file_metadata(index as u128 + 1, 10)));
    }

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    assert_eq!(candidates, vec!["good.wav"]);
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(
        exclusions,
        vec![
            ("CON.ogg", ExportExclusionReason::UnsupportedFormat),
            ("COM1.wav", ExportExclusionReason::InvalidLocator),
        ]
    );
}

#[test]
fn exclusion_labels_replace_bidi_format_characters_with_safe_text() {
    let unsupported_bidi = "song\u{202e}.OGG";
    let supported_bidi = "loop\u{200d}.wav";
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry(unsupported_bidi),
            entry(supported_bidi),
            entry("clean.wav"),
        ],
    );
    port.add_file_in(".", unsupported_bidi, Ok(file_metadata(1, 10)));
    port.add_file_in(".", supported_bidi, Ok(file_metadata(2, 10)));
    port.add_file_in(".", "clean.wav", Ok(file_metadata(3, 10)));

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    assert_eq!(candidates, vec!["clean.wav"]);
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(
        exclusions,
        vec![
            ("song\u{fffd}.OGG", ExportExclusionReason::UnsupportedFormat),
            ("loop\u{fffd}.wav", ExportExclusionReason::InvalidLocator),
        ]
    );
}

#[test]
fn unicode_line_and_paragraph_separators_fail_closed_and_are_sanitized() {
    for separator in ['\u{2028}', '\u{2029}'] {
        let supported = format!("loop{separator}.wav");
        let unsupported = format!("song{separator}.OGG");
        assert_eq!(
            validate_relative_locator(&supported),
            Err(LocatorError::ControlOrBidi),
            "locator accepted {separator:?}"
        );
        assert_eq!(
            ExportLocator::parse(&supported).err(),
            Some(LocatorError::ControlOrBidi)
        );
        assert_eq!(
            validate_display_filename(&supported),
            Err(LocatorError::ControlOrBidi),
            "display filename accepted {separator:?}"
        );
        assert_eq!(
            validate_display_filename(&unsupported),
            Err(LocatorError::ControlOrBidi)
        );
    }

    let line_audio = "loop\u{2028}.wav";
    let paragraph_unsupported = "song\u{2029}.OGG";
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry(line_audio),
            entry(paragraph_unsupported),
            entry("clean.wav"),
        ],
    );
    port.add_file_in(".", line_audio, Ok(file_metadata(1, 10)));
    port.add_file_in(".", paragraph_unsupported, Ok(file_metadata(2, 10)));
    port.add_file_in(".", "clean.wav", Ok(file_metadata(3, 10)));

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    assert_eq!(candidates, vec!["clean.wav"]);
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(
        exclusions,
        vec![
            ("loop\u{fffd}.wav", ExportExclusionReason::InvalidLocator),
            ("song\u{fffd}.OGG", ExportExclusionReason::UnsupportedFormat),
        ]
    );
}

#[test]
fn zero_link_count_is_reported_as_unreported_ambiguous_metadata() {
    let mut port = FakePort::new();
    port.add_directory(".", vec![entry("zero.wav")]);
    let mut metadata = file_metadata(1, 10);
    metadata.hardlink_count = Some(0);
    port.add_file_in(".", "zero.wav", Ok(metadata));

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    assert_eq!(result.candidates().len(), 1);
    let candidate = &result.candidates()[0];
    assert_eq!(candidate.hardlink_count(), None);
    assert_eq!(candidate.hardlink_state(), HardlinkState::Ambiguous);
    assert!(
        !candidate
            .hardlink_state()
            .content_reads_allowed_by_hardlink_policy()
    );
    assert!(!candidate.content_read_eligible());
}

#[test]
fn duplicate_locator_keys_fail_closed_for_exact_case_and_unicode_aliases() {
    for (label, names) in [
        ("exact duplicate", vec!["dup.wav", "dup.wav"]),
        ("case-insensitive alias", vec!["Same.wav", "same.WAV"]),
        (
            "unicode canonical alias",
            vec!["caf\u{e9}.wav", "cafe\u{301}.wav"],
        ),
        ("unsupported duplicate", vec!["dup.ogg", "dup.ogg"]),
    ] {
        let mut port = FakePort::new();
        port.add_directory(".", names.iter().map(|name| entry(name)).collect());
        for (index, name) in names.iter().enumerate() {
            port.add_file_in(".", name, Ok(file_metadata(index as u128 + 1, 10)));
        }
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(
            result.outcome(),
            ExportEnumerationOutcome::Invalid,
            "{label}"
        );
        assert!(!result.is_authoritative(), "{label}");
        assert!(result.candidates().is_empty(), "{label}");
        assert!(result.exclusions().is_empty(), "{label}");
    }
}

#[test]
fn case_sensitive_directories_and_separate_folders_are_not_duplicates() {
    let mut port = FakePort::new();
    port.set_case_sensitivity(".", DirectoryCaseSensitivity::Sensitive);
    port.add_directory(
        ".",
        vec![entry("Foo.wav"), entry("foo.wav"), entry("a"), entry("b")],
    );
    port.add_file_in(".", "Foo.wav", Ok(file_metadata(1, 10)));
    port.add_file_in(".", "foo.wav", Ok(file_metadata(2, 10)));
    port.add_directory("a", vec![entry("song.wav")]);
    port.add_file_in("a", "song.wav", Ok(file_metadata(3, 10)));
    port.add_directory("b", vec![entry("song.wav")]);
    port.add_file_in("b", "song.wav", Ok(file_metadata(4, 10)));

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let mut labels: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    labels.sort();
    assert_eq!(labels, vec!["Foo.wav", "foo.wav", "song.wav", "song.wav"]);
    let mut locators: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.locator().as_str())
        .collect();
    locators.sort();
    assert_eq!(
        locators,
        vec!["Foo.wav", "a\\song.wav", "b\\song.wav", "foo.wav"]
    );
    let mut keys: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.locator_key_v1())
        .collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 4);
    assert!(keys.contains(&"v1:s:Foo.wav"));
    assert!(keys.contains(&"v1:s:foo.wav"));
}

#[test]
fn results_preserve_deterministic_traversal_order_across_files_and_directories() {
    let mut port = FakePort::new();
    port.add_directory(
        ".",
        vec![
            entry("z.wav"),
            entry("skip.ogg"),
            entry("a.mp3"),
            entry("sub"),
            entry("m.flac"),
        ],
    );
    port.add_file_in(".", "z.wav", Ok(file_metadata(1, 10)));
    port.add_file_in(".", "skip.ogg", Ok(file_metadata(2, 10)));
    port.add_file_in(".", "a.mp3", Ok(file_metadata(3, 10)));
    port.add_file_in(".", "m.flac", Ok(file_metadata(4, 10)));
    port.add_directory("sub", vec![entry("inner.wav"), entry("inner.ogg")]);
    port.add_file_in("sub", "inner.wav", Ok(file_metadata(5, 10)));
    port.add_file_in("sub", "inner.ogg", Ok(file_metadata(6, 10)));

    let result = enumerate(
        &mut port,
        &ExportEnumerationLimits::default(),
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    assert_eq!(result.directories_visited(), 2);
    assert_eq!(result.entries_examined(), 7);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| {
            (
                candidate.display_filename(),
                candidate.locator().as_str(),
                candidate.format(),
            )
        })
        .collect();
    assert_eq!(
        candidates,
        vec![
            ("z.wav", "z.wav", AudioExportFormat::Wav),
            ("a.mp3", "a.mp3", AudioExportFormat::Mp3),
            ("m.flac", "m.flac", AudioExportFormat::Flac),
            ("inner.wav", "sub\\inner.wav", AudioExportFormat::Wav),
        ]
    );
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(
        exclusions,
        vec![
            ("skip.ogg", ExportExclusionReason::UnsupportedFormat),
            ("inner.ogg", ExportExclusionReason::UnsupportedFormat),
        ]
    );
}

#[test]
fn unreadable_entries_are_isolated_and_discarded_without_hiding_sibling_work() {
    // A denied metadata read in the root still lets later siblings and nested
    // directories be examined, then discards everything because the run is not
    // authoritative.
    {
        let mut port = FakePort::new();
        port.add_directory(
            ".",
            vec![
                entry("a.wav"),
                entry("locked.wav"),
                entry("b.wav"),
                entry("sub"),
            ],
        );
        port.add_file_in(".", "a.wav", Ok(file_metadata(1, 10)));
        port.add_file_in(".", "locked.wav", Err(PortError::AccessDenied));
        port.add_file_in(".", "b.wav", Ok(file_metadata(2, 10)));
        port.add_directory("sub", vec![entry("inner.wav")]);
        port.add_file_in("sub", "inner.wav", Ok(file_metadata(3, 10)));
        let counters = port.counters();
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Denied);
        assert!(!result.is_authoritative());
        assert!(result.candidates().is_empty());
        assert!(result.exclusions().is_empty());
        assert_eq!(result.directories_visited(), 0);
        assert_eq!(result.entries_examined(), 0);
        let counters = counters.borrow();
        assert_eq!(counters.content_reads, 0);
        assert_eq!(counters.inspect_root, 2, "initial and final root check");
        assert_eq!(counters.open_root, 1);
        assert_eq!(counters.open_directory, 1);
        assert_eq!(counters.read_metadata, 5);
    }
    // Every unreadable metadata variant maps to the fixed outcome while the
    // following sibling is still read.
    for (error, expected) in [
        (PortError::AccessDenied, ExportEnumerationOutcome::Denied),
        (PortError::NotFound, ExportEnumerationOutcome::Partial),
        (PortError::Other, ExportEnumerationOutcome::Partial),
        (PortError::Unsupported, ExportEnumerationOutcome::Partial),
        (PortError::Changed, ExportEnumerationOutcome::Partial),
    ] {
        let mut port = FakePort::new();
        port.add_directory(".", vec![entry("broken.wav"), entry("ok.wav")]);
        port.add_file_in(".", "broken.wav", Err(error));
        port.add_file_in(".", "ok.wav", Ok(file_metadata(1, 10)));
        let counters = port.counters();
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), expected, "{error:?}");
        assert!(!result.is_authoritative(), "{error:?}");
        assert!(result.candidates().is_empty(), "{error:?}");
        assert!(result.exclusions().is_empty(), "{error:?}");
        assert_eq!(counters.borrow().read_metadata, 2, "{error:?}");
    }
    // A directory that fails to open is isolated from readable siblings and
    // never traverses its hidden subtree.
    for (error, expected) in [
        (PortError::AccessDenied, ExportEnumerationOutcome::Denied),
        (PortError::NotFound, ExportEnumerationOutcome::Partial),
        (PortError::Other, ExportEnumerationOutcome::Partial),
        (PortError::ReparsePoint, ExportEnumerationOutcome::Partial),
    ] {
        let mut port = FakePort::new();
        port.add_directory(
            ".",
            vec![entry("blocked"), entry("okdir"), entry("root.wav")],
        );
        port.add_directory("blocked", vec![entry("hidden.wav")]);
        port.add_file_in("blocked", "hidden.wav", Ok(file_metadata(1, 10)));
        port.fail_open_directory("blocked", error);
        port.add_directory("okdir", vec![entry("ok.wav")]);
        port.add_file_in("okdir", "ok.wav", Ok(file_metadata(2, 10)));
        port.add_file_in(".", "root.wav", Ok(file_metadata(3, 10)));
        let counters = port.counters();
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), expected, "{error:?}");
        assert!(!result.is_authoritative(), "{error:?}");
        assert!(result.candidates().is_empty(), "{error:?}");
        assert!(result.exclusions().is_empty(), "{error:?}");
        let counters = counters.borrow();
        assert_eq!(counters.content_reads, 0, "{error:?}");
        assert_eq!(counters.open_directory, 1, "{error:?}");
        assert_eq!(counters.read_metadata, 4, "{error:?}");
    }
    // A cursor failure stops the current listing after already queued sibling
    // directories, which are still traversed before the run fails closed.
    {
        let mut port = FakePort::new();
        port.add_directory(
            ".",
            vec![
                entry("before.wav"),
                entry("sub"),
                Err(PortError::AccessDenied),
                entry("after.wav"),
            ],
        );
        port.add_file_in(".", "before.wav", Ok(file_metadata(1, 10)));
        port.add_directory("sub", vec![entry("inner.wav")]);
        port.add_file_in("sub", "inner.wav", Ok(file_metadata(2, 10)));
        let counters = port.counters();
        let result = enumerate(
            &mut port,
            &ExportEnumerationLimits::default(),
            &NeverCancelled,
        );
        assert_eq!(result.outcome(), ExportEnumerationOutcome::Denied);
        assert!(!result.is_authoritative());
        assert!(result.candidates().is_empty());
        assert!(result.exclusions().is_empty());
        let counters = counters.borrow();
        assert_eq!(counters.content_reads, 0);
        assert_eq!(counters.open_directory, 1);
        assert_eq!(counters.read_metadata, 3);
    }
}

#[test]
fn candidate_limit_counts_excluded_audio_family_observations_at_the_boundary() {
    fn fixture() -> FakePort {
        let port = FakePort::new();
        port.add_directory(
            ".",
            vec![entry("edge.wav"), entry("big.wav"), entry("blocked.ogg")],
        );
        port.add_file_in(".", "edge.wav", Ok(file_metadata(1, 50)));
        port.add_file_in(".", "big.wav", Ok(file_metadata(2, 51)));
        port.add_file_in(".", "blocked.ogg", Ok(file_metadata(3, 10)));
        port
    }
    let mut exact = fixture();
    let result = enumerate(
        &mut exact,
        &ExportEnumerationLimits {
            max_candidates: 3,
            max_candidate_bytes: 50,
            ..ExportEnumerationLimits::default()
        },
        &NeverCancelled,
    );
    assert!(result.is_authoritative());
    assert_eq!(result.outcome(), ExportEnumerationOutcome::Complete);
    let candidates: Vec<_> = result
        .candidates()
        .iter()
        .map(|candidate| candidate.display_filename())
        .collect();
    assert_eq!(candidates, vec!["edge.wav"]);
    let exclusions: Vec<_> = result
        .exclusions()
        .iter()
        .map(|exclusion| (exclusion.label(), exclusion.reason()))
        .collect();
    assert_eq!(
        exclusions,
        vec![
            ("big.wav", ExportExclusionReason::Oversized),
            ("blocked.ogg", ExportExclusionReason::UnsupportedFormat),
        ]
    );

    let mut over = fixture();
    let result = enumerate(
        &mut over,
        &ExportEnumerationLimits {
            max_candidates: 2,
            max_candidate_bytes: 50,
            ..ExportEnumerationLimits::default()
        },
        &NeverCancelled,
    );
    assert_eq!(result.outcome(), ExportEnumerationOutcome::ResourceLimit);
    assert!(!result.is_authoritative());
    assert!(result.candidates().is_empty());
    assert!(result.exclusions().is_empty());
}
