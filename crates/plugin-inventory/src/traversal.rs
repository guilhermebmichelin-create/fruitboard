//! Bounded, platform-independent installed-plugin inventory traversal.
//!
//! The traversal receives already-validated root descriptors and observes
//! directory metadata through the injected `InventoryPort`. It recognizes
//! VST3 `.vst3` files/directories, VST2 `.dll` files, and CLAP `.clap`
//! files/directories; never descends into a `.vst3` bundle; refuses
//! reparse/offline/recall entries; and returns a non-authoritative report with
//! no partial artifacts whenever a coverage gap, cancellation, deadline, or
//! budget limit occurs.

use crate::budgets::{
    InventoryBudgets, MAX_ACTIVE_ROOTS, MAX_CLAP_PATH_HINT_UTF16, MAX_ROOT_PATH_UTF16,
};
use crate::model::{
    ArtifactKind, ArtifactObservation, MetadataStatus, ModuleInfo, ModuleInfoLocation,
    PluginFormat, Presence, ReasonCode, RefreshCounts, RefreshOutcome, RefreshReport, RootOutcome,
    RootSourceKind, RootStatus, Verification,
};
use crate::moduleinfo::parse_moduleinfo;
use crate::normalize::{BoundedText, normalize_display_text_limited};
use crate::ports::{
    CancellationPort, DirectoryEntry, DirectoryHandle, DirectoryOpen, EntryKind, FileIdentity,
    InventoryPort, MonotonicClock, NextEntry, PortError, SidecarRead,
};
use std::collections::HashMap;
use std::fmt;

/// Rejection reason for untrusted root/hint path syntax.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathRejection {
    Empty,
    TooLong,
    UnsupportedCharacter,
    UnresolvedPlaceholder,
    NetworkOrDevicePath,
    RelativePath,
    NotLocalAbsoluteDrivePath,
    AlternateSeparator,
    AlternateDataStream,
    InvalidComponent,
}

/// Validated, bounded local drive path for a root hint.
///
/// Path validation is syntax-only and grants no access. `Debug` redacts the
/// underlying spelling so it cannot leak into logs.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct RootPath(String);

impl RootPath {
    /// Validate an absolute local drive path with backslash separators.
    ///
    /// UNC/device prefixes, relative paths, alternate separators, alternate
    /// data streams, control/bidi characters, environment-placeholder-shaped
    /// `%NAME%` components (for example `%FLPath%`), reserved device names,
    /// short-name `~` spelling, trailing dot/space components, and overlong
    /// paths are rejected. Literal `%` outside a paired placeholder form (for
    /// example `100%`) and literal `$` components are ordinary path text and
    /// are accepted; this crate never expands variables. A single trailing
    /// backslash is canonicalized away except for a drive root such as `C:\`.
    pub fn parse(value: &str) -> Result<Self, PathRejection> {
        if value.is_empty() {
            return Err(PathRejection::Empty);
        }
        if value.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
            return Err(PathRejection::TooLong);
        }
        if value.chars().any(unsafe_path_character) {
            return Err(PathRejection::UnsupportedCharacter);
        }
        if value.starts_with(['\\', '/']) {
            return Err(PathRejection::NetworkOrDevicePath);
        }
        if value.contains('/') {
            return Err(PathRejection::AlternateSeparator);
        }
        if value.split('\\').any(has_percent_placeholder) {
            return Err(PathRejection::UnresolvedPlaceholder);
        }
        let bytes = value.as_bytes();
        if bytes.len() < 2 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' {
            return Err(PathRejection::RelativePath);
        }
        if bytes.len() < 3 || bytes[2] != b'\\' {
            return Err(PathRejection::NotLocalAbsoluteDrivePath);
        }
        if value[3..].contains(':') {
            return Err(PathRejection::AlternateDataStream);
        }
        let tail = &value[3..];
        let (canonical, component_part) = if tail.is_empty() {
            (value.to_owned(), "")
        } else if let Some(trimmed_tail) = tail.strip_suffix('\\') {
            if trimmed_tail.is_empty() {
                return Err(PathRejection::InvalidComponent);
            }
            (format!("{}{}", &value[..3], trimmed_tail), trimmed_tail)
        } else {
            (value.to_owned(), tail)
        };
        if !component_part.is_empty() {
            for component in component_part.split('\\') {
                if component.is_empty()
                    || component == "."
                    || component == ".."
                    || component.encode_utf16().count() > 255
                    || component.ends_with(['.', ' '])
                    || component.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*', '~'])
                    || is_reserved_name(component)
                {
                    return Err(PathRejection::InvalidComponent);
                }
            }
        }
        Ok(Self(canonical))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn utf16_len(&self) -> usize {
        self.0.encode_utf16().count()
    }
}

impl fmt::Debug for RootPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("RootPath(<redacted>)")
    }
}

/// Validated root descriptor supplied to one refresh.
#[derive(Clone, Eq, PartialEq)]
pub struct RootSpec {
    source_kind: RootSourceKind,
    path: RootPath,
}

impl RootSpec {
    pub fn new(source_kind: RootSourceKind, path: &str) -> Result<Self, PathRejection> {
        Ok(Self {
            source_kind,
            path: RootPath::parse(path)?,
        })
    }

    pub fn from_path(source_kind: RootSourceKind, path: RootPath) -> Self {
        Self { source_kind, path }
    }

    pub fn source_kind(&self) -> RootSourceKind {
        self.source_kind
    }

    pub fn path(&self) -> &RootPath {
        &self.path
    }
}

impl fmt::Debug for RootSpec {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RootSpec")
            .field("source_kind", &self.source_kind)
            .field("path", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Rejection reason for a `CLAP_PATH`-shaped semicolon-separated hint list.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PathListError {
    TooLong,
    TooManyEntries,
    EmptyEntry,
    InvalidPath(PathRejection),
}

/// Recognize unresolved `%NAME%`-shaped Windows environment/FL Studio
/// placeholder syntax in one path component. Literal percent characters outside
/// a paired placeholder form remain valid folder-name text, and this crate
/// never expands variables.
fn has_percent_placeholder(component: &str) -> bool {
    let characters: Vec<char> = component.chars().collect();
    let mut index = 0usize;
    while index < characters.len() {
        if characters[index] == '%' {
            let start = index + 1;
            if let Some(&first) = characters.get(start)
                && first.is_ascii_alphabetic()
            {
                let mut cursor = start + 1;
                while let Some(&character) = characters.get(cursor) {
                    if character == '%' {
                        return true;
                    }
                    if character.is_ascii_alphanumeric() || matches!(character, '_' | '(' | ')') {
                        cursor += 1;
                    } else {
                        break;
                    }
                }
            }
        }
        index += 1;
    }
    false
}

/// Parse and validate a bounded `CLAP_PATH` value as semicolon-separated local
/// paths. Empty input means no hint roots. No environment expansion is done
/// here; placeholders remain rejected until a reviewed adapter resolves them.
pub fn parse_clap_path_hint(value: &str) -> Result<Vec<RootPath>, PathListError> {
    if value.is_empty() {
        return Ok(Vec::new());
    }
    if value.encode_utf16().count() > MAX_CLAP_PATH_HINT_UTF16 {
        return Err(PathListError::TooLong);
    }
    let mut paths = Vec::new();
    for entry in value.split(';') {
        if paths.len() >= MAX_ACTIVE_ROOTS {
            return Err(PathListError::TooManyEntries);
        }
        if entry.is_empty() {
            return Err(PathListError::EmptyEntry);
        }
        paths.push(RootPath::parse(entry).map_err(PathListError::InvalidPath)?);
    }
    Ok(paths)
}

/// Run one bounded, cooperative inventory refresh.
///
/// Only `RefreshOutcome::Complete` returns artifacts. Any coverage gap,
/// cancellation, deadline, or budget breach discards provisional artifacts and
/// returns a fixed reason code.
pub fn discover<P, C, K>(
    roots: &[RootSpec],
    budgets: &InventoryBudgets,
    port: &mut P,
    cancellation: &C,
    clock: &K,
) -> RefreshReport
where
    P: InventoryPort,
    C: CancellationPort,
    K: MonotonicClock,
{
    if !budgets.validate() {
        return RefreshReport::non_authoritative(
            RefreshOutcome::Failed,
            ReasonCode::InvalidBudget,
            RefreshCounts::default(),
        );
    }
    let started_ms = clock.now_ms();
    discover_with_started_ms(roots, budgets, port, cancellation, clock, started_ms)
}

/// Run one bounded traversal using a caller-owned worker-start monotonic time.
///
/// The native adapter uses this to keep source resolution and traversal under
/// one shared 60-second deadline instead of restarting the clock after roots
/// are resolved.
pub(crate) fn discover_with_started_ms<P, C, K>(
    roots: &[RootSpec],
    budgets: &InventoryBudgets,
    port: &mut P,
    cancellation: &C,
    clock: &K,
    started_ms: u64,
) -> RefreshReport
where
    P: InventoryPort,
    C: CancellationPort,
    K: MonotonicClock,
{
    if !budgets.validate() {
        return RefreshReport::non_authoritative(
            RefreshOutcome::Failed,
            ReasonCode::InvalidBudget,
            RefreshCounts::default(),
        );
    }
    let mut traversal = Traversal {
        budgets,
        port,
        cancellation,
        clock,
        started_ms,
        last_now_ms: started_ms,
        counts: RefreshCounts::default(),
        covered_by_root: HashMap::new(),
        root_outcomes: Vec::new(),
        artifacts: Vec::new(),
    };
    let result = traversal.run(roots);
    traversal.counts.elapsed_ms = traversal.last_now_ms.saturating_sub(started_ms);
    match result {
        Ok(()) => RefreshReport::complete(
            traversal.counts,
            traversal.artifacts,
            traversal.root_outcomes,
        ),
        Err(stop) => RefreshReport::non_authoritative(stop.outcome, stop.reason, traversal.counts),
    }
}

#[derive(Clone, Copy)]
struct Stop {
    outcome: RefreshOutcome,
    reason: ReasonCode,
}

const fn stop(outcome: RefreshOutcome, reason: ReasonCode) -> Stop {
    Stop { outcome, reason }
}

#[derive(Clone, Copy)]
struct RootContext {
    index: usize,
    source_kind: RootSourceKind,
    prefix_utf16: usize,
}

struct Traversal<'a, P, C, K> {
    budgets: &'a InventoryBudgets,
    port: &'a mut P,
    cancellation: &'a C,
    clock: &'a K,
    started_ms: u64,
    last_now_ms: u64,
    counts: RefreshCounts,
    /// First root index that covered each opened directory identity. Root
    /// deduplication and overlapping parent/child roots use this attribution;
    /// it is not a cycle set. Cycles are detected only against the current
    /// ancestor path while descending one root.
    covered_by_root: HashMap<FileIdentity, usize>,
    root_outcomes: Vec<RootOutcome>,
    artifacts: Vec<ArtifactObservation>,
}

impl<P, C, K> Traversal<'_, P, C, K>
where
    P: InventoryPort,
    C: CancellationPort,
    K: MonotonicClock,
{
    fn run(&mut self, roots: &[RootSpec]) -> Result<(), Stop> {
        self.counts.roots_seen = roots.len();
        self.checkpoint()?;
        if roots.len() > self.budgets.max_active_roots {
            return Err(stop(RefreshOutcome::Limited, ReasonCode::RootLimit));
        }
        for (index, root) in roots.iter().enumerate() {
            self.checkpoint()?;
            let path_utf16 = root.path().utf16_len();
            if path_utf16 > self.budgets.max_root_path_utf16 {
                return Err(stop(RefreshOutcome::Limited, ReasonCode::PathLimit));
            }
            self.add_path_utf16(path_utf16)?;

            let open = self.port.open_root(root.path());
            let after_open = self.checkpoint();
            match open {
                Err(error) => {
                    after_open?;
                    return Err(stop_for_port_error(error));
                }
                Ok(DirectoryOpen::Missing) => {
                    after_open?;
                    if root.source_kind().is_optional_root() {
                        self.counts.roots_missing += 1;
                        self.root_outcomes.push(RootOutcome::new(
                            index,
                            root.source_kind(),
                            RootStatus::Missing,
                            root.path().clone(),
                            None,
                        ));
                        continue;
                    }
                    return Err(stop(RefreshOutcome::Partial, ReasonCode::MissingRoot));
                }
                Ok(DirectoryOpen::Opened(directory)) => {
                    if let Err(stop_value) = after_open {
                        self.port.close_directory(directory.handle());
                        return Err(stop_value);
                    }
                    let identity = directory.identity();
                    if let Some(first_index) = self.covered_by_root.get(&identity).copied() {
                        self.port.close_directory(directory.handle());
                        self.counts.roots_deduplicated += 1;
                        self.root_outcomes.push(RootOutcome::new(
                            index,
                            root.source_kind(),
                            RootStatus::Deduplicated { first_index },
                            root.path().clone(),
                            Some(identity),
                        ));
                        continue;
                    }
                    self.covered_by_root.insert(identity, index);
                    self.counts.roots_scanned += 1;
                    self.root_outcomes.push(RootOutcome::new(
                        index,
                        root.source_kind(),
                        RootStatus::Scanned,
                        root.path().clone(),
                        Some(identity),
                    ));
                    let root_ends_with_separator = root.path().as_str().ends_with('\\');
                    let context = RootContext {
                        index,
                        source_kind: root.source_kind(),
                        prefix_utf16: path_utf16 + usize::from(!root_ends_with_separator),
                    };
                    let mut relative_components = Vec::new();
                    let mut ancestors = vec![identity];
                    let scan_result = self.scan_directory(
                        directory.handle(),
                        0,
                        context,
                        &mut relative_components,
                        &mut ancestors,
                        0,
                    );
                    self.port.close_directory(directory.handle());
                    scan_result?;
                }
            }
        }
        self.checkpoint()?;
        Ok(())
    }

    fn scan_directory(
        &mut self,
        handle: DirectoryHandle,
        depth: usize,
        context: RootContext,
        relative_components: &mut Vec<String>,
        ancestors: &mut Vec<FileIdentity>,
        relative_utf16_len: usize,
    ) -> Result<(), Stop> {
        loop {
            self.checkpoint()?;
            let next = self.port.next_entry(handle);
            self.checkpoint()?;
            match next.map_err(stop_for_port_error)? {
                NextEntry::End => return Ok(()),
                NextEntry::Entry(entry) => {
                    self.counts.visited_entries = self.counts.visited_entries.saturating_add(1);
                    if self.counts.visited_entries > self.budgets.max_visited_entries {
                        return Err(stop(RefreshOutcome::Limited, ReasonCode::EntryLimit));
                    }
                    if entry.reparse_point {
                        return Err(stop(RefreshOutcome::Partial, ReasonCode::ReparsePoint));
                    }
                    if entry.offline || entry.recall {
                        return Err(stop(RefreshOutcome::Partial, ReasonCode::OfflineOrRecall));
                    }
                    if !valid_entry_name(&entry.name) {
                        return Err(stop(RefreshOutcome::Partial, ReasonCode::InvalidEntryName));
                    }
                    let name_utf16 = entry.name.encode_utf16().count();
                    let relative_entry_len = if relative_components.is_empty() {
                        name_utf16
                    } else {
                        relative_utf16_len + 1 + name_utf16
                    };
                    let full_path_len = context.prefix_utf16 + relative_entry_len;
                    if full_path_len > self.budgets.max_root_path_utf16 {
                        return Err(stop(RefreshOutcome::Limited, ReasonCode::PathLimit));
                    }
                    self.add_path_utf16(full_path_len)?;
                    let name = entry.name.as_str();
                    match entry.kind {
                        EntryKind::Directory => {
                            let format = recognize_format(name, EntryKind::Directory);
                            if format == Some(PluginFormat::Vst3) {
                                let display_label = candidate_label(name, self.budgets)?;
                                self.begin_candidate()?;
                                let (metadata_status, module_info) =
                                    self.inspect_vst3_bundle(handle, name, &entry)?;
                                let relative_path = relative_path_string(relative_components, name);
                                self.record_artifact(
                                    context,
                                    &entry,
                                    PluginFormat::Vst3,
                                    ArtifactKind::Bundle,
                                    display_label,
                                    relative_path,
                                    metadata_status,
                                    module_info,
                                );
                                continue;
                            }
                            if format == Some(PluginFormat::Clap) {
                                let display_label = candidate_label(name, self.budgets)?;
                                self.begin_candidate()?;
                                let relative_path = relative_path_string(relative_components, name);
                                self.record_artifact(
                                    context,
                                    &entry,
                                    PluginFormat::Clap,
                                    ArtifactKind::Bundle,
                                    display_label,
                                    relative_path,
                                    MetadataStatus::NotApplicable,
                                    None,
                                );
                            }
                            if depth.saturating_add(2) > self.budgets.max_directory_depth {
                                return Err(stop(RefreshOutcome::Limited, ReasonCode::DepthLimit));
                            }
                            self.checkpoint()?;
                            let open = self.port.open_child_directory(handle, name);
                            let after_open = self.checkpoint();
                            match open {
                                Ok(DirectoryOpen::Opened(child)) => {
                                    if let Err(stop_value) = after_open {
                                        self.port.close_directory(child.handle());
                                        return Err(stop_value);
                                    }
                                    if child.identity() != entry.identity {
                                        self.port.close_directory(child.handle());
                                        return Err(stop(
                                            RefreshOutcome::Failed,
                                            ReasonCode::Replaced,
                                        ));
                                    }
                                    let child_identity = child.identity();
                                    if ancestors.contains(&child_identity) {
                                        self.port.close_directory(child.handle());
                                        return Err(stop(
                                            RefreshOutcome::Partial,
                                            ReasonCode::CycleDetected,
                                        ));
                                    }
                                    if self.covered_by_root.contains_key(&child_identity) {
                                        // The same directory was already covered by another
                                        // scan root (overlapping parent/child roots). Its
                                        // subtree was already observed; skip duplicate work.
                                        self.port.close_directory(child.handle());
                                        continue;
                                    }
                                    self.covered_by_root.insert(child_identity, context.index);
                                    ancestors.push(child_identity);
                                    relative_components.push(name.to_owned());
                                    let result = self.scan_directory(
                                        child.handle(),
                                        depth + 1,
                                        context,
                                        relative_components,
                                        ancestors,
                                        relative_entry_len,
                                    );
                                    relative_components.pop();
                                    ancestors.pop();
                                    self.port.close_directory(child.handle());
                                    result?;
                                }
                                Ok(DirectoryOpen::Missing) => {
                                    after_open?;
                                    return Err(stop(RefreshOutcome::Failed, ReasonCode::Replaced));
                                }
                                Err(error) => {
                                    after_open?;
                                    return Err(stop_for_port_error(error));
                                }
                            }
                        }
                        EntryKind::File => {
                            let Some(format) = recognize_format(name, EntryKind::File) else {
                                continue;
                            };
                            let display_label = candidate_label(name, self.budgets)?;
                            self.begin_candidate()?;
                            let relative_path = relative_path_string(relative_components, name);
                            let (metadata_status, module_info) = match format {
                                PluginFormat::Vst3 => (MetadataStatus::Absent, None),
                                PluginFormat::Vst2 | PluginFormat::Clap => {
                                    (MetadataStatus::NotApplicable, None)
                                }
                            };
                            self.record_artifact(
                                context,
                                &entry,
                                format,
                                ArtifactKind::File,
                                display_label,
                                relative_path,
                                metadata_status,
                                module_info,
                            );
                        }
                        EntryKind::Other => {}
                    }
                }
            }
        }
    }

    fn inspect_vst3_bundle(
        &mut self,
        parent: DirectoryHandle,
        name: &str,
        entry: &DirectoryEntry,
    ) -> Result<(MetadataStatus, Option<ModuleInfo>), Stop> {
        self.checkpoint()?;
        let open = self.port.open_child_directory(parent, name);
        let after_open = self.checkpoint();
        match open {
            Ok(DirectoryOpen::Opened(bundle)) => {
                if let Err(stop_value) = after_open {
                    self.port.close_directory(bundle.handle());
                    return Err(stop_value);
                }
                let handle = bundle.handle();
                let result = if bundle.identity() == entry.identity {
                    self.read_moduleinfo_sidecars(handle)
                } else {
                    Ok((MetadataStatus::Changed, None))
                };
                self.port.close_directory(handle);
                result
            }
            Ok(DirectoryOpen::Missing) => {
                after_open?;
                Ok((MetadataStatus::Changed, None))
            }
            Err(error) => {
                after_open?;
                Ok((metadata_status_for_port_error(error), None))
            }
        }
    }

    fn read_moduleinfo_sidecars(
        &mut self,
        bundle: DirectoryHandle,
    ) -> Result<(MetadataStatus, Option<ModuleInfo>), Stop> {
        match self.read_sidecar_at(bundle, ModuleInfoLocation::Resources)? {
            SidecarEvaluation::Present { status, info } => Ok((status, info)),
            SidecarEvaluation::Missing => {
                match self.read_sidecar_at(bundle, ModuleInfoLocation::Legacy)? {
                    SidecarEvaluation::Present { status, info } => Ok((status, info)),
                    SidecarEvaluation::Missing => Ok((MetadataStatus::Absent, None)),
                }
            }
        }
    }

    fn read_sidecar_at(
        &mut self,
        bundle: DirectoryHandle,
        location: ModuleInfoLocation,
    ) -> Result<SidecarEvaluation, Stop> {
        self.checkpoint()?;
        let result = self
            .port
            .read_sidecar(bundle, location, self.budgets.max_moduleinfo_bytes);
        self.checkpoint()?;
        match result {
            Err(error) => Ok(SidecarEvaluation::Present {
                status: metadata_status_for_port_error(error),
                info: None,
            }),
            Ok(SidecarRead::Missing) => Ok(SidecarEvaluation::Missing),
            Ok(SidecarRead::TooLarge { .. }) => Ok(SidecarEvaluation::Present {
                status: MetadataStatus::Oversized,
                info: None,
            }),
            Ok(SidecarRead::Read {
                bytes,
                initial_identity,
                initial_size,
                final_identity,
                final_size,
            }) => {
                if initial_identity != final_identity || initial_size != final_size {
                    return Ok(SidecarEvaluation::Present {
                        status: MetadataStatus::Changed,
                        info: None,
                    });
                }
                let maximum = self.budgets.max_moduleinfo_bytes as u64;
                if initial_size > maximum || (bytes.len() as u64) > maximum {
                    return Ok(SidecarEvaluation::Present {
                        status: MetadataStatus::Oversized,
                        info: None,
                    });
                }
                if bytes.len() as u64 != initial_size {
                    return Ok(SidecarEvaluation::Present {
                        status: MetadataStatus::Changed,
                        info: None,
                    });
                }
                let (status, info) = match parse_moduleinfo(&bytes, location, self.budgets) {
                    Ok(info) => (MetadataStatus::Valid, Some(info)),
                    Err(error) => (error.status(), None),
                };
                Ok(SidecarEvaluation::Present { status, info })
            }
        }
    }

    fn begin_candidate(&mut self) -> Result<(), Stop> {
        if self.counts.candidate_artifacts >= self.budgets.max_candidate_artifacts {
            return Err(stop(RefreshOutcome::Limited, ReasonCode::ArtifactLimit));
        }
        self.counts.candidate_artifacts = self.counts.candidate_artifacts.saturating_add(1);
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn record_artifact(
        &mut self,
        context: RootContext,
        entry: &DirectoryEntry,
        format: PluginFormat,
        artifact_kind: ArtifactKind,
        display_label: BoundedText,
        relative_path: String,
        metadata_status: MetadataStatus,
        module_info: Option<ModuleInfo>,
    ) {
        let verification =
            if format == PluginFormat::Vst3 && metadata_status == MetadataStatus::Valid {
                Verification::MetadataBacked
            } else {
                Verification::FilenameOnly
            };
        if let Some(info) = module_info.as_ref() {
            self.counts.declared_classes = self
                .counts
                .declared_classes
                .saturating_add(info.classes.len());
        }
        self.artifacts.push(ArtifactObservation {
            root_index: context.index,
            source_kind: context.source_kind,
            format,
            artifact_kind,
            display_label,
            relative_path,
            file_identity: entry.identity,
            byte_size: entry.byte_size,
            modified_at_ns: entry.modified_at_ns,
            presence: Presence::Present,
            verification,
            metadata_status,
            module_info,
        });
    }

    fn add_path_utf16(&mut self, units: usize) -> Result<(), Stop> {
        let next = self.counts.total_path_utf16.saturating_add(units);
        if next > self.budgets.max_total_path_utf16 {
            return Err(stop(RefreshOutcome::Limited, ReasonCode::PathLimit));
        }
        self.counts.total_path_utf16 = next;
        Ok(())
    }

    fn checkpoint(&mut self) -> Result<(), Stop> {
        if self.cancellation.is_cancelled() {
            return Err(stop(RefreshOutcome::Cancelled, ReasonCode::Cancelled));
        }
        let now = self.clock.now_ms();
        self.last_now_ms = now;
        if now.saturating_sub(self.started_ms) >= self.budgets.discovery_deadline_ms {
            return Err(stop(RefreshOutcome::Limited, ReasonCode::TimeLimit));
        }
        Ok(())
    }
}

enum SidecarEvaluation {
    Missing,
    Present {
        status: MetadataStatus,
        info: Option<ModuleInfo>,
    },
}

fn stop_for_port_error(error: PortError) -> Stop {
    match error {
        PortError::AccessDenied => stop(RefreshOutcome::Partial, ReasonCode::AccessDenied),
        PortError::Offline | PortError::Recall => {
            stop(RefreshOutcome::Partial, ReasonCode::OfflineOrRecall)
        }
        PortError::ReparsePoint => stop(RefreshOutcome::Partial, ReasonCode::ReparsePoint),
        PortError::Unreadable => stop(RefreshOutcome::Partial, ReasonCode::Unreadable),
        PortError::Replaced => stop(RefreshOutcome::Failed, ReasonCode::Replaced),
    }
}

fn metadata_status_for_port_error(error: PortError) -> MetadataStatus {
    match error {
        PortError::Replaced => MetadataStatus::Changed,
        PortError::AccessDenied
        | PortError::Offline
        | PortError::Recall
        | PortError::ReparsePoint
        | PortError::Unreadable => MetadataStatus::Unreadable,
    }
}

fn unsafe_path_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

fn valid_entry_name(name: &str) -> bool {
    if name.is_empty() || name == "." || name == ".." {
        return false;
    }
    if name.encode_utf16().count() > 255 {
        return false;
    }
    if name.chars().any(unsafe_path_character) {
        return false;
    }
    if name.ends_with(['.', ' ']) {
        return false;
    }
    if name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*', '~']) {
        return false;
    }
    !is_reserved_name(name)
}

fn is_reserved_name(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

fn recognize_format(name: &str, kind: EntryKind) -> Option<PluginFormat> {
    let (_, extension) = name.rsplit_once('.')?;
    if extension.is_empty() {
        return None;
    }
    match kind {
        EntryKind::File => {
            if extension.eq_ignore_ascii_case("vst3") {
                Some(PluginFormat::Vst3)
            } else if extension.eq_ignore_ascii_case("dll") {
                Some(PluginFormat::Vst2)
            } else if extension.eq_ignore_ascii_case("clap") {
                Some(PluginFormat::Clap)
            } else {
                None
            }
        }
        EntryKind::Directory => {
            if extension.eq_ignore_ascii_case("vst3") {
                Some(PluginFormat::Vst3)
            } else if extension.eq_ignore_ascii_case("clap") {
                Some(PluginFormat::Clap)
            } else {
                None
            }
        }
        EntryKind::Other => None,
    }
}

fn candidate_label(name: &str, budgets: &InventoryBudgets) -> Result<BoundedText, Stop> {
    let (stem, _) = name
        .rsplit_once('.')
        .ok_or_else(|| stop(RefreshOutcome::Partial, ReasonCode::InvalidEntryName))?;
    if stem.is_empty() {
        return Err(stop(RefreshOutcome::Partial, ReasonCode::InvalidEntryName));
    }
    let label = normalize_display_text_limited(
        stem,
        budgets.max_display_text_bytes,
        budgets.max_display_text_utf16,
    );
    if label.is_empty() {
        return Err(stop(RefreshOutcome::Partial, ReasonCode::InvalidEntryName));
    }
    Ok(label)
}

fn relative_path_string(relative_components: &[String], name: &str) -> String {
    let extra = relative_components
        .iter()
        .map(|component| component.len() + 1)
        .sum::<usize>();
    let mut output = String::with_capacity(extra + name.len());
    for component in relative_components {
        output.push_str(component);
        output.push('\\');
    }
    output.push_str(name);
    output
}
