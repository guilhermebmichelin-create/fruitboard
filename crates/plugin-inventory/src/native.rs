//! Windows read-only inventory source adapter (PP-4 Slice 3).
//!
//! Root-source resolution depends only on injected Known Folder, registry, and
//! environment ports, so it is deterministic on every platform. Concrete OS
//! access lives in the Windows-gated submodules; non-Windows builds expose a
//! fixed unavailable adapter. The adapter stays inactive in application
//! storage, commands, and UI.
//!
//! No paths, filenames, registry values, metadata text, file identities, or
//! raw OS errors are returned as diagnostics. Coverage gaps and errors use the
//! fixed [`ReasonCode`] and [`NativeAdapterError`] vocabularies only.

mod env;
mod fs;
mod known_folders;
mod registry;

#[cfg(test)]
mod tests;

pub use env::{EnvironmentError, EnvironmentPort};
pub use known_folders::{KnownFolder, KnownFolderError, KnownFolderPort};
pub use registry::{RegistryError, RegistryHive, RegistryPort, RegistryValue, RegistryView};

#[cfg(windows)]
pub use env::WindowsEnvironment;
#[cfg(windows)]
pub use fs::WindowsInventoryPort;
#[cfg(windows)]
pub use known_folders::WindowsKnownFolders;
#[cfg(windows)]
pub use registry::WindowsRegistry;

#[cfg(not(windows))]
pub use fs::UnavailableInventoryPort;

use crate::budgets::{InventoryBudgets, MAX_ROOT_PATH_UTF16};
use crate::model::{ReasonCode, RefreshCounts, RefreshOutcome, RefreshReport, RootSourceKind};
use crate::ports::{CancellationPort, InventoryPort, MonotonicClock};
use crate::traversal::{PathListError, PathRejection, RootPath, RootSpec, parse_clap_path_hint};
use std::fmt;

/// True only when the concrete Windows source adapter is compiled in.
pub const NATIVE_ADAPTER_AVAILABLE: bool = cfg!(windows);

/// Fixed adapter-level failure code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeAdapterError {
    Unavailable,
    InvalidBudget,
    Cancelled,
    TimeLimit,
}

impl NativeAdapterError {
    pub const fn reason_code(self) -> ReasonCode {
        match self {
            Self::Unavailable => ReasonCode::Unreadable,
            Self::InvalidBudget => ReasonCode::InvalidBudget,
            Self::Cancelled => ReasonCode::Cancelled,
            Self::TimeLimit => ReasonCode::TimeLimit,
        }
    }

    #[cfg(windows)]
    const fn from_resolution_reason(reason: ReasonCode) -> Self {
        match reason {
            ReasonCode::InvalidBudget => Self::InvalidBudget,
            ReasonCode::Cancelled => Self::Cancelled,
            ReasonCode::TimeLimit => Self::TimeLimit,
            _ => Self::Unavailable,
        }
    }
}

impl fmt::Display for NativeAdapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "native inventory adapter unavailable",
            Self::InvalidBudget => "invalid inventory budget",
            Self::Cancelled => "inventory discovery cancelled",
            Self::TimeLimit => "inventory discovery deadline exceeded",
        })
    }
}

impl std::error::Error for NativeAdapterError {}

/// Fixed coverage-gap record. It carries no path, value, or raw OS error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceGap {
    pub source_kind: RootSourceKind,
    pub reason: ReasonCode,
}

/// Resolved root specs plus fixed coverage gaps from source resolution.
///
/// Any gap is a coverage gap and must keep a refresh non-authoritative; roots
/// are still bounded by the active-root budget.
#[derive(Clone, Eq, PartialEq)]
pub struct ResolvedSources {
    roots: Vec<RootSpec>,
    gaps: Vec<SourceGap>,
}

impl ResolvedSources {
    pub fn roots(&self) -> &[RootSpec] {
        &self.roots
    }

    pub fn gaps(&self) -> &[SourceGap] {
        &self.gaps
    }

    pub fn has_gaps(&self) -> bool {
        !self.gaps.is_empty()
    }
}

impl fmt::Debug for ResolvedSources {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ResolvedSources")
            .field("root_count", &self.roots.len())
            .field("gaps", &self.gaps)
            .finish()
    }
}

struct SourceControl<'a, C: CancellationPort, K: MonotonicClock> {
    cancellation: &'a C,
    clock: &'a K,
    started_ms: u64,
    deadline_ms: u64,
}

impl<C: CancellationPort, K: MonotonicClock> SourceControl<'_, C, K> {
    fn checkpoint(&self) -> Result<(), ReasonCode> {
        if self.cancellation.is_cancelled() {
            return Err(ReasonCode::Cancelled);
        }
        if self.clock.now_ms().saturating_sub(self.started_ms) >= self.deadline_ms {
            return Err(ReasonCode::TimeLimit);
        }
        Ok(())
    }
}

fn is_stop_reason(reason: ReasonCode) -> bool {
    matches!(reason, ReasonCode::Cancelled | ReasonCode::TimeLimit)
}

struct SourceNoCancel;

impl CancellationPort for SourceNoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

struct SourceZeroClock;

impl MonotonicClock for SourceZeroClock {
    fn now_ms(&self) -> u64 {
        0
    }
}

struct RootCollector {
    roots: Vec<RootSpec>,
    gaps: Vec<SourceGap>,
    max_roots: usize,
    max_root_path_utf16: usize,
}

impl RootCollector {
    fn new(max_roots: usize, max_root_path_utf16: usize) -> Self {
        Self {
            roots: Vec::new(),
            gaps: Vec::new(),
            max_roots,
            max_root_path_utf16,
        }
    }

    fn push_gap(&mut self, source_kind: RootSourceKind, reason: ReasonCode) {
        if !self
            .gaps
            .iter()
            .any(|gap| gap.source_kind == source_kind && gap.reason == reason)
        {
            self.gaps.push(SourceGap {
                source_kind,
                reason,
            });
        }
    }

    fn push_root(&mut self, source_kind: RootSourceKind, path: RootPath) {
        if self
            .roots
            .iter()
            .any(|root| root.source_kind() == source_kind && root.path() == &path)
        {
            return;
        }
        if self.roots.len() >= self.max_roots {
            self.push_gap(source_kind, ReasonCode::RootLimit);
            return;
        }
        if path.utf16_len() > self.max_root_path_utf16 {
            self.push_gap(source_kind, ReasonCode::PathLimit);
            return;
        }
        self.roots.push(RootSpec::from_path(source_kind, path));
    }

    fn push_parsed_path(&mut self, source_kind: RootSourceKind, text: &str) {
        match RootPath::parse(text) {
            Ok(path) => self.push_root(source_kind, path),
            Err(rejection) => self.push_gap(source_kind, reason_for_path_rejection(rejection)),
        }
    }
}

fn reason_for_path_rejection(rejection: PathRejection) -> ReasonCode {
    match rejection {
        PathRejection::TooLong => ReasonCode::PathLimit,
        PathRejection::Empty
        | PathRejection::UnsupportedCharacter
        | PathRejection::UnresolvedPlaceholder
        | PathRejection::NetworkOrDevicePath
        | PathRejection::RelativePath
        | PathRejection::NotLocalAbsoluteDrivePath
        | PathRejection::AlternateSeparator
        | PathRejection::AlternateDataStream
        | PathRejection::InvalidComponent => ReasonCode::InvalidRootPath,
    }
}

fn reason_for_known_folder_error(error: KnownFolderError) -> ReasonCode {
    match error {
        KnownFolderError::AccessDenied => ReasonCode::AccessDenied,
        KnownFolderError::TooLong => ReasonCode::PathLimit,
        KnownFolderError::Unavailable => ReasonCode::Unreadable,
    }
}

fn reason_for_registry_error(error: RegistryError) -> ReasonCode {
    match error {
        RegistryError::AccessDenied => ReasonCode::AccessDenied,
        RegistryError::TooLong => ReasonCode::PathLimit,
        RegistryError::InvalidValue => ReasonCode::InvalidRootPath,
        RegistryError::Unavailable => ReasonCode::Unreadable,
    }
}

fn reason_for_environment_error(error: EnvironmentError) -> ReasonCode {
    match error {
        EnvironmentError::AccessDenied => ReasonCode::AccessDenied,
        EnvironmentError::TooLong => ReasonCode::PathLimit,
        EnvironmentError::Unavailable => ReasonCode::Unreadable,
    }
}

fn reason_for_list_error(error: PathListError) -> ReasonCode {
    match error {
        PathListError::TooLong => ReasonCode::PathLimit,
        PathListError::TooManyEntries => ReasonCode::RootLimit,
        PathListError::EmptyEntry => ReasonCode::InvalidRootPath,
        PathListError::InvalidPath(rejection) => reason_for_path_rejection(rejection),
    }
}

fn resolved_outcome_for_reason(reason: ReasonCode) -> RefreshOutcome {
    match reason {
        ReasonCode::RootLimit
        | ReasonCode::DepthLimit
        | ReasonCode::EntryLimit
        | ReasonCode::ArtifactLimit
        | ReasonCode::PathLimit
        | ReasonCode::TimeLimit => RefreshOutcome::Limited,
        ReasonCode::Cancelled => RefreshOutcome::Cancelled,
        ReasonCode::InvalidBudget | ReasonCode::Replaced => RefreshOutcome::Failed,
        ReasonCode::AccessDenied
        | ReasonCode::OfflineOrRecall
        | ReasonCode::ReparsePoint
        | ReasonCode::CycleDetected
        | ReasonCode::Unreadable
        | ReasonCode::MissingRoot
        | ReasonCode::InvalidRootPath
        | ReasonCode::InvalidEntryName => RefreshOutcome::Partial,
    }
}

fn push_known_folder_suffix<K, C, M>(
    collector: &mut RootCollector,
    known_folders: &mut K,
    folder: KnownFolder,
    suffix: &str,
    source_kind: RootSourceKind,
    control: &SourceControl<'_, C, M>,
) -> Result<(), ReasonCode>
where
    K: KnownFolderPort,
    C: CancellationPort,
    M: MonotonicClock,
{
    control.checkpoint()?;
    let result = known_folders.resolve_folder_path(folder);
    control.checkpoint()?;
    match result {
        Ok(Some(base)) => match RootPath::parse(&base) {
            Ok(base_path) => {
                let mut joined = String::from(base_path.as_str());
                if !joined.ends_with('\\') {
                    joined.push('\\');
                }
                joined.push_str(suffix);
                collector.push_parsed_path(source_kind, &joined);
            }
            Err(rejection) => collector.push_gap(source_kind, reason_for_path_rejection(rejection)),
        },
        Ok(None) => {}
        Err(error) => collector.push_gap(source_kind, reason_for_known_folder_error(error)),
    }
    Ok(())
}

fn contains_fl_path_placeholder(text: &str) -> bool {
    text.to_ascii_lowercase().contains("%flpath%")
}

fn replace_fl_path_placeholder(text: &str, replacement: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0usize;
    while let Some(relative) = lower[cursor..].find("%flpath%") {
        let start = cursor + relative;
        output.push_str(&text[cursor..start]);
        output.push_str(replacement);
        cursor = start + "%flpath%".len();
        if replacement.ends_with('\\') && text[cursor..].starts_with('\\') {
            cursor += 1;
        }
    }
    output.push_str(&text[cursor..]);
    output
}

struct FlInstallResolver {
    cached: Option<Result<RootPath, ReasonCode>>,
}

impl FlInstallResolver {
    fn new() -> Self {
        Self { cached: None }
    }

    fn resolve<R, E, C, M>(
        &mut self,
        registry: &mut R,
        environment: &mut E,
        control: &SourceControl<'_, C, M>,
    ) -> Result<RootPath, ReasonCode>
    where
        R: RegistryPort,
        E: EnvironmentPort,
        C: CancellationPort,
        M: MonotonicClock,
    {
        if let Some(cached) = &self.cached {
            control.checkpoint()?;
            return cached.clone();
        }
        match self.resolve_uncached(registry, environment, control) {
            Ok(path) => {
                self.cached = Some(Ok(path.clone()));
                Ok(path)
            }
            Err(reason) if is_stop_reason(reason) => Err(reason),
            Err(reason) => {
                self.cached = Some(Err(reason));
                Err(reason)
            }
        }
    }

    fn resolve_uncached<R, E, C, M>(
        &mut self,
        registry: &mut R,
        environment: &mut E,
        control: &SourceControl<'_, C, M>,
    ) -> Result<RootPath, ReasonCode>
    where
        R: RegistryPort,
        E: EnvironmentPort,
        C: CancellationPort,
        M: MonotonicClock,
    {
        for (hive, view) in [
            (RegistryHive::CurrentUser, RegistryView::Default),
            (RegistryHive::LocalMachine, RegistryView::Registry64),
            (RegistryHive::LocalMachine, RegistryView::Registry32),
        ] {
            control.checkpoint()?;
            let result = registry.read_fl_studio_install_path(hive, view);
            control.checkpoint()?;
            match result {
                Ok(Some(value)) => {
                    if contains_fl_path_placeholder(value.text()) {
                        return Err(ReasonCode::InvalidRootPath);
                    }
                    let text = expand_registry_text(value, environment, control)?;
                    return RootPath::parse(&text).map_err(reason_for_path_rejection);
                }
                Ok(None) => {}
                Err(error) => return Err(reason_for_registry_error(error)),
            }
        }
        Err(ReasonCode::InvalidRootPath)
    }
}

fn expand_registry_text<E, C, M>(
    value: RegistryValue,
    environment: &mut E,
    control: &SourceControl<'_, C, M>,
) -> Result<String, ReasonCode>
where
    E: EnvironmentPort,
    C: CancellationPort,
    M: MonotonicClock,
{
    if value.text().encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
        return Err(ReasonCode::PathLimit);
    }
    if value.is_expand_sz() {
        control.checkpoint()?;
        let result = environment.expand_environment(value.text(), MAX_ROOT_PATH_UTF16);
        control.checkpoint()?;
        let expanded = result.map_err(reason_for_environment_error)?;
        if expanded.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
            return Err(ReasonCode::PathLimit);
        }
        Ok(expanded)
    } else {
        Ok(value.text().to_owned())
    }
}

#[allow(clippy::too_many_arguments)]
fn push_registry_hint<R, E, C, M>(
    collector: &mut RootCollector,
    source_kind: RootSourceKind,
    value: RegistryValue,
    registry: &mut R,
    environment: &mut E,
    fl_install: &mut FlInstallResolver,
    allow_fl_placeholder: bool,
    control: &SourceControl<'_, C, M>,
) -> Result<(), ReasonCode>
where
    R: RegistryPort,
    E: EnvironmentPort,
    C: CancellationPort,
    M: MonotonicClock,
{
    if value.text().encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
        collector.push_gap(source_kind, ReasonCode::PathLimit);
        return Ok(());
    }
    let mut text = value.text().to_owned();
    if allow_fl_placeholder && contains_fl_path_placeholder(&text) {
        control.checkpoint()?;
        let resolved = fl_install.resolve(registry, environment, control);
        control.checkpoint()?;
        match resolved {
            Ok(install_path) => {
                text = replace_fl_path_placeholder(&text, install_path.as_str());
                if text.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
                    collector.push_gap(source_kind, ReasonCode::PathLimit);
                    return Ok(());
                }
            }
            Err(reason) if is_stop_reason(reason) => return Err(reason),
            Err(reason) => {
                collector.push_gap(source_kind, reason);
                return Ok(());
            }
        }
    } else if contains_fl_path_placeholder(&text) {
        // `%FLPath%` is resolved only from the verified FL Studio registry
        // value and never from an incidental environment variable.
        collector.push_gap(source_kind, ReasonCode::InvalidRootPath);
        return Ok(());
    }
    let expanded = if value.is_expand_sz() {
        control.checkpoint()?;
        let result = environment.expand_environment(&text, MAX_ROOT_PATH_UTF16);
        control.checkpoint()?;
        match result {
            Ok(expanded) => {
                if expanded.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
                    collector.push_gap(source_kind, ReasonCode::PathLimit);
                    return Ok(());
                }
                expanded
            }
            Err(error) => {
                collector.push_gap(source_kind, reason_for_environment_error(error));
                return Ok(());
            }
        }
    } else {
        text
    };
    collector.push_parsed_path(source_kind, &expanded);
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn push_registry_value_option<R, E, C, M>(
    collector: &mut RootCollector,
    source_kind: RootSourceKind,
    result: Result<Option<RegistryValue>, RegistryError>,
    registry: &mut R,
    environment: &mut E,
    fl_install: &mut FlInstallResolver,
    allow_fl_placeholder: bool,
    control: &SourceControl<'_, C, M>,
) -> Result<(), ReasonCode>
where
    R: RegistryPort,
    E: EnvironmentPort,
    C: CancellationPort,
    M: MonotonicClock,
{
    match result {
        Ok(Some(value)) => push_registry_hint(
            collector,
            source_kind,
            value,
            registry,
            environment,
            fl_install,
            allow_fl_placeholder,
            control,
        ),
        Ok(None) => Ok(()),
        Err(error) => {
            collector.push_gap(source_kind, reason_for_registry_error(error));
            Ok(())
        }
    }
}

fn resolve_sources_inner<K, R, E, C, M>(
    known_folders: &mut K,
    registry: &mut R,
    environment: &mut E,
    budgets: &InventoryBudgets,
    control: &SourceControl<'_, C, M>,
) -> Result<ResolvedSources, ReasonCode>
where
    K: KnownFolderPort,
    R: RegistryPort,
    E: EnvironmentPort,
    C: CancellationPort,
    M: MonotonicClock,
{
    control.checkpoint()?;
    let mut collector = RootCollector::new(budgets.max_active_roots, budgets.max_root_path_utf16);

    // VST3 standard locations, in spec-priority / FL Studio documented order.
    for (folder, suffix) in [
        (KnownFolder::UserProgramFilesCommon, "VST3"),
        (KnownFolder::ProgramFilesCommon, "VST3"),
        (KnownFolder::ProgramFilesCommonX86, "VST3"),
        (KnownFolder::ProgramFiles, "VST3"),
        (KnownFolder::ProgramFilesX86, "VST3"),
    ] {
        push_known_folder_suffix(
            &mut collector,
            known_folders,
            folder,
            suffix,
            RootSourceKind::Vst3Standard,
            control,
        )?;
    }

    // VST2 standard locations.
    for (folder, suffix) in [
        (KnownFolder::ProgramFiles, r"Common Files\VST2"),
        (KnownFolder::ProgramFilesX86, r"Common Files\VST2"),
        (KnownFolder::ProgramFiles, "VSTPlugins"),
        (KnownFolder::ProgramFilesX86, "VSTPlugins"),
        (KnownFolder::ProgramFiles, r"Steinberg\VSTPlugins"),
        (KnownFolder::ProgramFilesX86, r"Steinberg\VSTPlugins"),
        (KnownFolder::ProgramFiles, r"Common Files\Steinberg\VST2"),
        (KnownFolder::ProgramFilesX86, r"Common Files\Steinberg\VST2"),
    ] {
        push_known_folder_suffix(
            &mut collector,
            known_folders,
            folder,
            suffix,
            RootSourceKind::Vst2Standard,
            control,
        )?;
    }

    // CLAP standard locations.
    for (folder, suffix) in [
        (KnownFolder::ProgramFilesCommon, "CLAP"),
        (KnownFolder::ProgramFilesCommonX86, "CLAP"),
        (KnownFolder::UserProgramFilesCommon, "CLAP"),
    ] {
        push_known_folder_suffix(
            &mut collector,
            known_folders,
            folder,
            suffix,
            RootSourceKind::ClapStandard,
            control,
        )?;
    }

    let mut fl_install = FlInstallResolver::new();

    // VST2 registry hints: current-user view plus explicit local-machine views.
    for (hive, view) in [
        (RegistryHive::CurrentUser, RegistryView::Default),
        (RegistryHive::LocalMachine, RegistryView::Registry64),
        (RegistryHive::LocalMachine, RegistryView::Registry32),
    ] {
        control.checkpoint()?;
        let result = registry.read_vst2_path(hive, view);
        control.checkpoint()?;
        push_registry_value_option(
            &mut collector,
            RootSourceKind::Vst2Registry,
            result,
            registry,
            environment,
            &mut fl_install,
            false,
            control,
        )?;
    }

    // FL Studio shared plugin search-path hints with explicit views.
    for (hive, view) in [
        (RegistryHive::CurrentUser, RegistryView::Default),
        (RegistryHive::LocalMachine, RegistryView::Registry64),
        (RegistryHive::LocalMachine, RegistryView::Registry32),
    ] {
        control.checkpoint()?;
        let result = registry.read_fl_studio_search_paths(hive, view);
        control.checkpoint()?;
        match result {
            Ok(values) => {
                for value in values {
                    control.checkpoint()?;
                    push_registry_hint(
                        &mut collector,
                        RootSourceKind::FlStudioRegistry,
                        value,
                        registry,
                        environment,
                        &mut fl_install,
                        true,
                        control,
                    )?;
                }
            }
            Err(error) => {
                collector.push_gap(
                    RootSourceKind::FlStudioRegistry,
                    reason_for_registry_error(error),
                );
            }
        }
    }

    // CLAP_PATH is a bounded semicolon-separated local path list.
    control.checkpoint()?;
    let clap_result = environment.read_clap_path();
    control.checkpoint()?;
    match clap_result {
        Ok(Some(value)) => match parse_clap_path_hint(&value) {
            Ok(paths) => {
                for path in paths {
                    collector.push_root(RootSourceKind::ClapPathEnv, path);
                }
            }
            Err(error) => {
                collector.push_gap(RootSourceKind::ClapPathEnv, reason_for_list_error(error));
            }
        },
        Ok(None) => {}
        Err(error) => {
            collector.push_gap(
                RootSourceKind::ClapPathEnv,
                reason_for_environment_error(error),
            );
        }
    }

    control.checkpoint()?;
    Ok(ResolvedSources {
        roots: collector.roots,
        gaps: collector.gaps,
    })
}

/// Resolve standard, registry-hinted, and `CLAP_PATH` roots through injected
/// ports under fixed bounds.
///
/// Missing optional Known Folder bases, registry keys, and `CLAP_PATH` are
/// normal absence. Invalid hints and failed reads become fixed [`SourceGap`]
/// records. Exact duplicate resolved `(source kind, path)` pairs are
/// coalesced so repeated hint values neither consume the active-root budget
/// nor emit duplicate root observations; distinct duplicate spellings are
/// still deduplicated by opened-directory identity during traversal.
pub fn resolve_sources<K, R, E>(
    known_folders: &mut K,
    registry: &mut R,
    environment: &mut E,
    budgets: &InventoryBudgets,
) -> Result<ResolvedSources, ReasonCode>
where
    K: KnownFolderPort,
    R: RegistryPort,
    E: EnvironmentPort,
{
    resolve_sources_with_control(
        known_folders,
        registry,
        environment,
        budgets,
        &SourceNoCancel,
        &SourceZeroClock,
        0,
    )
}

/// Check cooperative cancellation and one shared monotonic deadline before
/// and between source queries while resolving roots.
pub fn resolve_sources_with_control<K, R, E, C, M>(
    known_folders: &mut K,
    registry: &mut R,
    environment: &mut E,
    budgets: &InventoryBudgets,
    cancellation: &C,
    clock: &M,
    started_ms: u64,
) -> Result<ResolvedSources, ReasonCode>
where
    K: KnownFolderPort,
    R: RegistryPort,
    E: EnvironmentPort,
    C: CancellationPort,
    M: MonotonicClock,
{
    if !budgets.validate() {
        return Err(ReasonCode::InvalidBudget);
    }
    let control = SourceControl {
        cancellation,
        clock,
        started_ms,
        deadline_ms: budgets.discovery_deadline_ms,
    };
    resolve_sources_inner(known_folders, registry, environment, budgets, &control)
}

/// Resolve sources with the concrete Windows ports under the shared worker
/// start time, or return the fixed unavailable error on non-Windows builds.
pub fn resolve_native_sources<C, M>(
    budgets: &InventoryBudgets,
    cancellation: &C,
    clock: &M,
    started_ms: u64,
) -> Result<ResolvedSources, NativeAdapterError>
where
    C: CancellationPort,
    M: MonotonicClock,
{
    #[cfg(windows)]
    {
        let mut known_folders = WindowsKnownFolders::new();
        let mut registry = WindowsRegistry::new();
        let mut environment = WindowsEnvironment::new();
        resolve_sources_with_control(
            &mut known_folders,
            &mut registry,
            &mut environment,
            budgets,
            cancellation,
            clock,
            started_ms,
        )
        .map_err(NativeAdapterError::from_resolution_reason)
    }
    #[cfg(not(windows))]
    {
        let _ = (cancellation, clock, started_ms);
        if !budgets.validate() {
            Err(NativeAdapterError::InvalidBudget)
        } else {
            Err(NativeAdapterError::Unavailable)
        }
    }
}

/// Run one bounded discovery using injected source ports and one shared
/// worker-start monotonic deadline across source resolution and traversal.
pub fn discover_with_ports<KF, RG, EN, P, C, K>(
    known_folders: &mut KF,
    registry: &mut RG,
    environment: &mut EN,
    budgets: &InventoryBudgets,
    port: &mut P,
    cancellation: &C,
    clock: &K,
) -> RefreshReport
where
    KF: KnownFolderPort,
    RG: RegistryPort,
    EN: EnvironmentPort,
    P: InventoryPort,
    C: CancellationPort,
    K: MonotonicClock,
{
    discover_with_ports_and_roots(
        known_folders,
        registry,
        environment,
        budgets,
        &[],
        port,
        cancellation,
        clock,
    )
}

/// Run one bounded discovery with extra caller-authorized roots (configured
/// user plugin folders) after the resolved standard/hinted sources, sharing
/// one worker-start monotonic deadline across resolution and traversal.
#[allow(clippy::too_many_arguments)]
pub fn discover_with_ports_and_roots<KF, RG, EN, P, C, K>(
    known_folders: &mut KF,
    registry: &mut RG,
    environment: &mut EN,
    budgets: &InventoryBudgets,
    extra_roots: &[RootSpec],
    port: &mut P,
    cancellation: &C,
    clock: &K,
) -> RefreshReport
where
    KF: KnownFolderPort,
    RG: RegistryPort,
    EN: EnvironmentPort,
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
    if cancellation.is_cancelled() {
        return RefreshReport::non_authoritative(
            RefreshOutcome::Cancelled,
            ReasonCode::Cancelled,
            RefreshCounts::default(),
        );
    }
    let started_ms = clock.now_ms();
    let resolved = match resolve_sources_with_control(
        known_folders,
        registry,
        environment,
        budgets,
        cancellation,
        clock,
        started_ms,
    ) {
        Ok(resolved) => resolved,
        Err(reason) => {
            return RefreshReport::non_authoritative(
                resolved_outcome_for_reason(reason),
                reason,
                RefreshCounts::default(),
            );
        }
    };
    if let Some(gap) = resolved.gaps().first().copied() {
        let counts = RefreshCounts {
            roots_seen: resolved.roots().len().saturating_add(extra_roots.len()),
            ..RefreshCounts::default()
        };
        return RefreshReport::non_authoritative(
            resolved_outcome_for_reason(gap.reason),
            gap.reason,
            counts,
        );
    }
    let mut roots = resolved.roots().to_vec();
    roots.extend_from_slice(extra_roots);
    crate::traversal::discover_with_started_ms(
        &roots,
        budgets,
        port,
        cancellation,
        clock,
        started_ms,
    )
}

/// Run one native refresh with the concrete Windows source ports under the
/// shared deadline, or return the fixed unavailable adapter on non-Windows.
pub fn discover_native<P, C, K>(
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
    discover_native_with_extra_roots(budgets, &[], port, cancellation, clock)
}

/// Run one native refresh including extra configured user folders under the
/// shared deadline, or return the fixed unavailable adapter on non-Windows.
pub fn discover_native_with_extra_roots<P, C, K>(
    budgets: &InventoryBudgets,
    extra_roots: &[RootSpec],
    port: &mut P,
    cancellation: &C,
    clock: &K,
) -> RefreshReport
where
    P: InventoryPort,
    C: CancellationPort,
    K: MonotonicClock,
{
    #[cfg(windows)]
    {
        let mut known_folders = WindowsKnownFolders::new();
        let mut registry = WindowsRegistry::new();
        let mut environment = WindowsEnvironment::new();
        discover_with_ports_and_roots(
            &mut known_folders,
            &mut registry,
            &mut environment,
            budgets,
            extra_roots,
            port,
            cancellation,
            clock,
        )
    }
    #[cfg(not(windows))]
    {
        let _ = (extra_roots, port, cancellation, clock);
        if !budgets.validate() {
            RefreshReport::non_authoritative(
                RefreshOutcome::Failed,
                ReasonCode::InvalidBudget,
                RefreshCounts::default(),
            )
        } else {
            RefreshReport::non_authoritative(
                RefreshOutcome::Failed,
                ReasonCode::Unreadable,
                RefreshCounts::default(),
            )
        }
    }
}
