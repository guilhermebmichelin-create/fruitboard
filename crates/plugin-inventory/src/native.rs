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
use crate::traversal::{
    PathListError, PathRejection, RootPath, RootSpec, discover, parse_clap_path_hint,
};
use std::fmt;

/// True only when the concrete Windows source adapter is compiled in.
pub const NATIVE_ADAPTER_AVAILABLE: bool = cfg!(windows);

/// Fixed adapter-level failure code.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeAdapterError {
    Unavailable,
    InvalidBudget,
}

impl NativeAdapterError {
    pub const fn reason_code(self) -> ReasonCode {
        match self {
            Self::Unavailable => ReasonCode::Unreadable,
            Self::InvalidBudget => ReasonCode::InvalidBudget,
        }
    }
}

impl fmt::Display for NativeAdapterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unavailable => "native inventory adapter unavailable",
            Self::InvalidBudget => "invalid inventory budget",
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

struct RootCollector {
    roots: Vec<RootSpec>,
    gaps: Vec<SourceGap>,
    max_roots: usize,
}

impl RootCollector {
    fn new(max_roots: usize) -> Self {
        Self {
            roots: Vec::new(),
            gaps: Vec::new(),
            max_roots,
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
        if self.roots.len() >= self.max_roots {
            self.push_gap(source_kind, ReasonCode::RootLimit);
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

fn push_known_folder_suffix<K: KnownFolderPort>(
    collector: &mut RootCollector,
    known_folders: &mut K,
    folder: KnownFolder,
    suffix: &str,
    source_kind: RootSourceKind,
) {
    match known_folders.resolve_folder_path(folder) {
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

    fn resolve<R: RegistryPort, E: EnvironmentPort>(
        &mut self,
        registry: &mut R,
        environment: &mut E,
    ) -> Result<RootPath, ReasonCode> {
        if let Some(cached) = &self.cached {
            return cached.clone();
        }
        let result = self.resolve_uncached(registry, environment);
        self.cached = Some(result.clone());
        result
    }

    fn resolve_uncached<R: RegistryPort, E: EnvironmentPort>(
        &mut self,
        registry: &mut R,
        environment: &mut E,
    ) -> Result<RootPath, ReasonCode> {
        for (hive, view) in [
            (RegistryHive::CurrentUser, RegistryView::Default),
            (RegistryHive::LocalMachine, RegistryView::Registry64),
            (RegistryHive::LocalMachine, RegistryView::Registry32),
        ] {
            match registry.read_fl_studio_install_path(hive, view) {
                Ok(Some(value)) => {
                    if contains_fl_path_placeholder(value.text()) {
                        return Err(ReasonCode::InvalidRootPath);
                    }
                    let text = expand_registry_text(value, environment)?;
                    return RootPath::parse(&text).map_err(reason_for_path_rejection);
                }
                Ok(None) => {}
                Err(error) => return Err(reason_for_registry_error(error)),
            }
        }
        Err(ReasonCode::InvalidRootPath)
    }
}

fn expand_registry_text<E: EnvironmentPort>(
    value: RegistryValue,
    environment: &mut E,
) -> Result<String, ReasonCode> {
    if value.text().encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
        return Err(ReasonCode::PathLimit);
    }
    if value.is_expand_sz() {
        let expanded = environment
            .expand_environment(value.text(), MAX_ROOT_PATH_UTF16)
            .map_err(reason_for_environment_error)?;
        if expanded.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
            return Err(ReasonCode::PathLimit);
        }
        Ok(expanded)
    } else {
        Ok(value.text().to_owned())
    }
}

fn push_registry_hint<R: RegistryPort, E: EnvironmentPort>(
    collector: &mut RootCollector,
    source_kind: RootSourceKind,
    value: RegistryValue,
    registry: &mut R,
    environment: &mut E,
    fl_install: &mut FlInstallResolver,
    allow_fl_placeholder: bool,
) {
    let mut text = match value.text().encode_utf16().count() <= MAX_ROOT_PATH_UTF16 {
        true => value.text().to_owned(),
        false => {
            collector.push_gap(source_kind, ReasonCode::PathLimit);
            return;
        }
    };
    if allow_fl_placeholder && contains_fl_path_placeholder(&text) {
        match fl_install.resolve(registry, environment) {
            Ok(install_path) => {
                text = replace_fl_path_placeholder(&text, install_path.as_str());
                if text.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
                    collector.push_gap(source_kind, ReasonCode::PathLimit);
                    return;
                }
            }
            Err(reason) => {
                collector.push_gap(source_kind, reason);
                return;
            }
        }
    } else if contains_fl_path_placeholder(&text) {
        // `%FLPath%` is resolved only from the verified FL Studio registry
        // value and never from an incidental environment variable.
        collector.push_gap(source_kind, ReasonCode::InvalidRootPath);
        return;
    }
    let expanded = if value.is_expand_sz() {
        match environment.expand_environment(&text, MAX_ROOT_PATH_UTF16) {
            Ok(expanded) => {
                if expanded.encode_utf16().count() > MAX_ROOT_PATH_UTF16 {
                    collector.push_gap(source_kind, ReasonCode::PathLimit);
                    return;
                }
                expanded
            }
            Err(error) => {
                collector.push_gap(source_kind, reason_for_environment_error(error));
                return;
            }
        }
    } else {
        text
    };
    collector.push_parsed_path(source_kind, &expanded);
}

fn push_registry_value_option<R: RegistryPort, E: EnvironmentPort>(
    collector: &mut RootCollector,
    source_kind: RootSourceKind,
    result: Result<Option<RegistryValue>, RegistryError>,
    registry: &mut R,
    environment: &mut E,
    fl_install: &mut FlInstallResolver,
    allow_fl_placeholder: bool,
) {
    match result {
        Ok(Some(value)) => push_registry_hint(
            collector,
            source_kind,
            value,
            registry,
            environment,
            fl_install,
            allow_fl_placeholder,
        ),
        Ok(None) => {}
        Err(error) => collector.push_gap(source_kind, reason_for_registry_error(error)),
    }
}

/// Resolve standard, registry-hinted, and `CLAP_PATH` roots through injected
/// ports under fixed bounds.
///
/// Missing optional Known Folder bases, registry keys, and `CLAP_PATH` are
/// normal absence. Invalid hints and failed reads become fixed [`SourceGap`]
/// records. Duplicate root spellings are retained; opened-directory identity
/// deduplication happens during traversal.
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
    if !budgets.validate() {
        return Err(ReasonCode::InvalidBudget);
    }
    let mut collector = RootCollector::new(budgets.max_active_roots);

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
        );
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
        );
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
        );
    }

    let mut fl_install = FlInstallResolver::new();

    // VST2 registry hints: current-user view plus explicit local-machine views.
    for (hive, view) in [
        (RegistryHive::CurrentUser, RegistryView::Default),
        (RegistryHive::LocalMachine, RegistryView::Registry64),
        (RegistryHive::LocalMachine, RegistryView::Registry32),
    ] {
        let result = registry.read_vst2_path(hive, view);
        push_registry_value_option(
            &mut collector,
            RootSourceKind::Vst2Registry,
            result,
            registry,
            environment,
            &mut fl_install,
            false,
        );
    }

    // FL Studio shared plugin search-path hints with explicit views.
    for (hive, view) in [
        (RegistryHive::CurrentUser, RegistryView::Default),
        (RegistryHive::LocalMachine, RegistryView::Registry64),
        (RegistryHive::LocalMachine, RegistryView::Registry32),
    ] {
        match registry.read_fl_studio_search_paths(hive, view) {
            Ok(values) => {
                for value in values {
                    push_registry_hint(
                        &mut collector,
                        RootSourceKind::FlStudioRegistry,
                        value,
                        registry,
                        environment,
                        &mut fl_install,
                        true,
                    );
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
    match environment.read_clap_path() {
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

    Ok(ResolvedSources {
        roots: collector.roots,
        gaps: collector.gaps,
    })
}

/// Resolve sources with the concrete Windows ports, or return the fixed
/// unavailable error on non-Windows builds.
pub fn resolve_native_sources(
    budgets: &InventoryBudgets,
) -> Result<ResolvedSources, NativeAdapterError> {
    #[cfg(windows)]
    {
        let mut known_folders = WindowsKnownFolders::new();
        let mut registry = WindowsRegistry::new();
        let mut environment = WindowsEnvironment::new();
        resolve_sources(&mut known_folders, &mut registry, &mut environment, budgets).map_err(
            |reason| match reason {
                ReasonCode::InvalidBudget => NativeAdapterError::InvalidBudget,
                _ => NativeAdapterError::Unavailable,
            },
        )
    }
    #[cfg(not(windows))]
    {
        let _ = budgets;
        Err(NativeAdapterError::Unavailable)
    }
}

/// Run one native refresh: resolve sources, return fixed non-authoritative
/// outcomes for resolution gaps, or delegate to the bounded traversal.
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
    if !budgets.validate() {
        return RefreshReport::non_authoritative(
            RefreshOutcome::Failed,
            ReasonCode::InvalidBudget,
            RefreshCounts::default(),
        );
    }
    let resolved = match resolve_native_sources(budgets) {
        Ok(resolved) => resolved,
        Err(error) => {
            return RefreshReport::non_authoritative(
                RefreshOutcome::Failed,
                error.reason_code(),
                RefreshCounts::default(),
            );
        }
    };
    if let Some(gap) = resolved.gaps().first().copied() {
        let counts = RefreshCounts {
            roots_seen: resolved.roots().len(),
            ..RefreshCounts::default()
        };
        return RefreshReport::non_authoritative(
            resolved_outcome_for_reason(gap.reason),
            gap.reason,
            counts,
        );
    }
    discover(resolved.roots(), budgets, port, cancellation, clock)
}
