use super::*;
use crate::budgets::{
    DISCOVERY_DEADLINE_MS, InventoryBudgets, MAX_ACTIVE_ROOTS, MAX_CLAP_PATH_HINT_UTF16,
    MAX_ROOT_PATH_UTF16,
};
use crate::model::{
    ArtifactKind, MetadataStatus, ModuleInfoLocation, PluginFormat, RefreshOutcome,
};
use crate::ports::{
    CancellationPort, DirectoryEntry, DirectoryHandle, DirectoryOpen, EntryKind, FileIdentity,
    InventoryPort, MonotonicClock, NextEntry, OpenedDirectory, PortError, SidecarRead,
};
use crate::traversal::RootSpec;
use std::cell::Cell;
use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

#[derive(Default)]
struct FakeKnownFolders {
    paths: BTreeMap<KnownFolder, Result<Option<String>, KnownFolderError>>,
    calls: Vec<KnownFolder>,
    clock_pulse: Option<(Rc<Cell<u64>>, u64)>,
    cancel_pulse: Option<Rc<Cell<bool>>>,
}

impl FakeKnownFolders {
    fn set_path(&mut self, folder: KnownFolder, path: &str) {
        self.paths.insert(folder, Ok(Some(path.to_owned())));
    }

    fn set_error(&mut self, folder: KnownFolder, error: KnownFolderError) {
        self.paths.insert(folder, Err(error));
    }

    fn pulse_clock_after_one_call(&mut self, clock: Rc<Cell<u64>>, delta_ms: u64) {
        self.clock_pulse = Some((clock, delta_ms));
    }

    fn pulse_cancel_after_one_call(&mut self, cancelled: Rc<Cell<bool>>) {
        self.cancel_pulse = Some(cancelled);
    }
}

impl KnownFolderPort for FakeKnownFolders {
    fn resolve_folder_path(
        &mut self,
        folder: KnownFolder,
    ) -> Result<Option<String>, KnownFolderError> {
        self.calls.push(folder);
        if let Some((clock, delta_ms)) = self.clock_pulse.take() {
            clock.set(clock.get() + delta_ms);
        }
        if let Some(cancelled) = self.cancel_pulse.take() {
            cancelled.set(true);
        }
        self.paths.get(&folder).cloned().unwrap_or(Ok(None))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum RegistryCall {
    Vst2(RegistryHive, RegistryView),
    FlSearchPaths(RegistryHive, RegistryView),
    FlInstallPath(RegistryHive, RegistryView),
}

#[derive(Default)]
struct FakeRegistry {
    vst2: BTreeMap<(RegistryHive, RegistryView), Result<Option<RegistryValue>, RegistryError>>,
    fl_paths: BTreeMap<(RegistryHive, RegistryView), Result<Vec<RegistryValue>, RegistryError>>,
    fl_install:
        BTreeMap<(RegistryHive, RegistryView), Result<Option<RegistryValue>, RegistryError>>,
    calls: Vec<RegistryCall>,
}

impl FakeRegistry {
    fn set_vst2(&mut self, hive: RegistryHive, view: RegistryView, value: Option<RegistryValue>) {
        self.vst2.insert((hive, view), Ok(value));
    }

    fn set_vst2_error(&mut self, hive: RegistryHive, view: RegistryView, error: RegistryError) {
        self.vst2.insert((hive, view), Err(error));
    }

    fn set_fl_paths(&mut self, hive: RegistryHive, view: RegistryView, values: Vec<RegistryValue>) {
        self.fl_paths.insert((hive, view), Ok(values));
    }

    fn set_fl_paths_error(&mut self, hive: RegistryHive, view: RegistryView, error: RegistryError) {
        self.fl_paths.insert((hive, view), Err(error));
    }

    fn set_fl_install(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
        value: Option<RegistryValue>,
    ) {
        self.fl_install.insert((hive, view), Ok(value));
    }
}

impl RegistryPort for FakeRegistry {
    fn read_vst2_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        self.calls.push(RegistryCall::Vst2(hive, view));
        self.vst2.get(&(hive, view)).cloned().unwrap_or(Ok(None))
    }

    fn read_fl_studio_search_paths(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Vec<RegistryValue>, RegistryError> {
        self.calls.push(RegistryCall::FlSearchPaths(hive, view));
        self.fl_paths
            .get(&(hive, view))
            .cloned()
            .unwrap_or(Ok(Vec::new()))
    }

    fn read_fl_studio_install_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        self.calls.push(RegistryCall::FlInstallPath(hive, view));
        self.fl_install
            .get(&(hive, view))
            .cloned()
            .unwrap_or(Ok(None))
    }
}

struct FakeEnvironment {
    clap_path: Result<Option<String>, EnvironmentError>,
    expansions: BTreeMap<String, Result<String, EnvironmentError>>,
    expand_calls: Vec<String>,
    read_calls: usize,
}

impl Default for FakeEnvironment {
    fn default() -> Self {
        Self {
            clap_path: Ok(None),
            expansions: BTreeMap::new(),
            expand_calls: Vec::new(),
            read_calls: 0,
        }
    }
}

impl FakeEnvironment {
    fn set_clap_path(&mut self, value: Option<&str>) {
        self.clap_path = Ok(value.map(str::to_owned));
    }

    fn set_clap_error(&mut self, error: EnvironmentError) {
        self.clap_path = Err(error);
    }

    fn set_expansion(&mut self, input: &str, output: Result<&str, EnvironmentError>) {
        self.expansions
            .insert(input.to_owned(), output.map(str::to_owned));
    }
}

impl EnvironmentPort for FakeEnvironment {
    fn read_clap_path(&mut self) -> Result<Option<String>, EnvironmentError> {
        self.read_calls += 1;
        self.clap_path.clone()
    }

    fn expand_environment(
        &mut self,
        input: &str,
        _max_utf16: usize,
    ) -> Result<String, EnvironmentError> {
        self.expand_calls.push(input.to_owned());
        self.expansions
            .get(input)
            .cloned()
            .unwrap_or_else(|| Ok(input.to_owned()))
    }
}

fn resolve(
    known_folders: &mut FakeKnownFolders,
    registry: &mut FakeRegistry,
    environment: &mut FakeEnvironment,
) -> ResolvedSources {
    resolve_sources(
        known_folders,
        registry,
        environment,
        &InventoryBudgets::default(),
    )
    .expect("valid default budget")
}

fn root_pairs(resolved: &ResolvedSources) -> Vec<(RootSourceKind, &str)> {
    resolved
        .roots()
        .iter()
        .map(|root| (root.source_kind(), root.path().as_str()))
        .collect()
}

#[test]
fn standard_known_folder_sources_follow_fixed_paths_and_order() {
    let mut known = FakeKnownFolders::default();
    known.set_path(
        KnownFolder::UserProgramFilesCommon,
        r"C:\Synthetic\UserCommon",
    );
    known.set_path(KnownFolder::ProgramFilesCommon, r"C:\Synthetic\Common");
    known.set_path(
        KnownFolder::ProgramFilesCommonX86,
        r"C:\Synthetic\CommonX86",
    );
    known.set_path(KnownFolder::ProgramFiles, r"C:\Synthetic\ProgramFiles");
    known.set_path(
        KnownFolder::ProgramFilesX86,
        r"C:\Synthetic\ProgramFilesX86",
    );
    let mut registry = FakeRegistry::default();
    let mut environment = FakeEnvironment::default();

    let resolved = resolve(&mut known, &mut registry, &mut environment);

    assert!(!resolved.has_gaps());
    assert_eq!(
        root_pairs(&resolved),
        vec![
            (
                RootSourceKind::Vst3Standard,
                r"C:\Synthetic\UserCommon\VST3"
            ),
            (RootSourceKind::Vst3Standard, r"C:\Synthetic\Common\VST3"),
            (RootSourceKind::Vst3Standard, r"C:\Synthetic\CommonX86\VST3"),
            (
                RootSourceKind::Vst3Standard,
                r"C:\Synthetic\ProgramFiles\VST3"
            ),
            (
                RootSourceKind::Vst3Standard,
                r"C:\Synthetic\ProgramFilesX86\VST3"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFiles\Common Files\VST2"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFilesX86\Common Files\VST2"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFiles\VSTPlugins"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFilesX86\VSTPlugins"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFiles\Steinberg\VSTPlugins"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFilesX86\Steinberg\VSTPlugins"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFiles\Common Files\Steinberg\VST2"
            ),
            (
                RootSourceKind::Vst2Standard,
                r"C:\Synthetic\ProgramFilesX86\Common Files\Steinberg\VST2"
            ),
            (RootSourceKind::ClapStandard, r"C:\Synthetic\Common\CLAP"),
            (RootSourceKind::ClapStandard, r"C:\Synthetic\CommonX86\CLAP"),
            (
                RootSourceKind::ClapStandard,
                r"C:\Synthetic\UserCommon\CLAP"
            ),
        ]
    );
    // Known Folder resolution is injected and invoked; no drive strings are
    // synthesized when a base is missing.
    assert!(!known.calls.is_empty());
    assert_eq!(environment.read_calls, 1);

    let mut missing = FakeKnownFolders::default();
    let resolved_missing = resolve(
        &mut missing,
        &mut FakeRegistry::default(),
        &mut FakeEnvironment::default(),
    );
    assert!(resolved_missing.roots().is_empty());
    assert!(resolved_missing.gaps().is_empty());
}

#[test]
fn known_folder_failures_and_invalid_bases_map_to_fixed_gaps() {
    let mut known = FakeKnownFolders::default();
    known.set_error(KnownFolder::ProgramFiles, KnownFolderError::AccessDenied);
    known.set_path(KnownFolder::ProgramFilesX86, r"\\server\share");
    let resolved = resolve(
        &mut known,
        &mut FakeRegistry::default(),
        &mut FakeEnvironment::default(),
    );
    assert!(resolved.roots().is_empty());
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::Vst3Standard && gap.reason == ReasonCode::AccessDenied
    }));
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::Vst2Standard && gap.reason == ReasonCode::InvalidRootPath
    }));

    let mut too_long = FakeKnownFolders::default();
    too_long.set_error(KnownFolder::ProgramFiles, KnownFolderError::TooLong);
    let resolved_long = resolve(
        &mut too_long,
        &mut FakeRegistry::default(),
        &mut FakeEnvironment::default(),
    );
    assert!(
        resolved_long
            .gaps()
            .iter()
            .any(|gap| gap.reason == ReasonCode::PathLimit)
    );

    let mut unavailable = FakeKnownFolders::default();
    unavailable.set_error(KnownFolder::ProgramFiles, KnownFolderError::Unavailable);
    let resolved_unavailable = resolve(
        &mut unavailable,
        &mut FakeRegistry::default(),
        &mut FakeEnvironment::default(),
    );
    assert!(
        resolved_unavailable
            .gaps()
            .iter()
            .any(|gap| gap.reason == ReasonCode::Unreadable)
    );
}

#[test]
fn registry_hints_use_explicit_views_and_missing_keys_are_normal_absence() {
    let mut registry = FakeRegistry::default();
    registry.set_vst2(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        Some(RegistryValue::new(r"C:\Synthetic\VstUser", false)),
    );
    registry.set_vst2(
        RegistryHive::LocalMachine,
        RegistryView::Registry64,
        Some(RegistryValue::new(r"C:\Synthetic\Vst64", false)),
    );
    registry.set_vst2(
        RegistryHive::LocalMachine,
        RegistryView::Registry32,
        Some(RegistryValue::new(r"C:\Synthetic\Vst32", false)),
    );
    registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        vec![RegistryValue::new(r"C:\Synthetic\FlUser", false)],
    );
    registry.set_fl_paths(
        RegistryHive::LocalMachine,
        RegistryView::Registry64,
        vec![RegistryValue::new(r"C:\Synthetic\Fl64", false)],
    );
    registry.set_fl_paths(
        RegistryHive::LocalMachine,
        RegistryView::Registry32,
        vec![RegistryValue::new(r"C:\Synthetic\Fl32", false)],
    );
    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut registry,
        &mut FakeEnvironment::default(),
    );
    assert!(!resolved.has_gaps());
    assert_eq!(
        root_pairs(&resolved),
        vec![
            (RootSourceKind::Vst2Registry, r"C:\Synthetic\VstUser"),
            (RootSourceKind::Vst2Registry, r"C:\Synthetic\Vst64"),
            (RootSourceKind::Vst2Registry, r"C:\Synthetic\Vst32"),
            (RootSourceKind::FlStudioRegistry, r"C:\Synthetic\FlUser"),
            (RootSourceKind::FlStudioRegistry, r"C:\Synthetic\Fl64"),
            (RootSourceKind::FlStudioRegistry, r"C:\Synthetic\Fl32"),
        ]
    );
    assert_eq!(
        registry.calls,
        vec![
            RegistryCall::Vst2(RegistryHive::CurrentUser, RegistryView::Default),
            RegistryCall::Vst2(RegistryHive::LocalMachine, RegistryView::Registry64),
            RegistryCall::Vst2(RegistryHive::LocalMachine, RegistryView::Registry32),
            RegistryCall::FlSearchPaths(RegistryHive::CurrentUser, RegistryView::Default),
            RegistryCall::FlSearchPaths(RegistryHive::LocalMachine, RegistryView::Registry64),
            RegistryCall::FlSearchPaths(RegistryHive::LocalMachine, RegistryView::Registry32),
        ]
    );
    assert_eq!(RegistryView::Default.view_flags(), 0);
    assert_eq!(RegistryView::Registry32.view_flags(), 0x0200);
    assert_eq!(RegistryView::Registry64.view_flags(), 0x0100);
    assert_ne!(
        RegistryView::Registry32.view_flags(),
        RegistryView::Registry64.view_flags()
    );

    let resolved_absent = resolve(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut FakeEnvironment::default(),
    );
    assert!(resolved_absent.roots().is_empty());
    assert!(resolved_absent.gaps().is_empty());
}

#[test]
fn fl_studio_placeholder_and_expand_sz_resolution_are_bounded_and_verified() {
    let mut registry = FakeRegistry::default();
    registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        vec![
            RegistryValue::new(r"%FLPath%\Plugins\VST", false),
            RegistryValue::new(r"%SyntheticVstRoot%\Legacy", true),
        ],
    );
    registry.set_fl_install(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        Some(RegistryValue::new(r"C:\Synthetic\FL Studio\", false)),
    );
    registry.set_vst2(
        RegistryHive::LocalMachine,
        RegistryView::Registry64,
        Some(RegistryValue::new(r"%SyntheticVstRoot%\Expanded", true)),
    );
    registry.set_vst2(
        RegistryHive::LocalMachine,
        RegistryView::Registry32,
        Some(RegistryValue::new(r"%SyntheticVstRoot%\Literal", false)),
    );
    let mut environment = FakeEnvironment::default();
    environment.set_expansion(
        r"%SyntheticVstRoot%\Legacy",
        Ok(r"C:\Synthetic\ExpandedLegacy"),
    );
    environment.set_expansion(
        r"%SyntheticVstRoot%\Expanded",
        Ok(r"C:\Synthetic\ExpandedVst2"),
    );
    environment.set_expansion(
        r"%SyntheticVstRoot%\Literal",
        Ok(r"C:\Synthetic\ShouldNotBeUsed"),
    );
    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut registry,
        &mut environment,
    );

    assert_eq!(
        root_pairs(&resolved),
        vec![
            (RootSourceKind::Vst2Registry, r"C:\Synthetic\ExpandedVst2"),
            (
                RootSourceKind::FlStudioRegistry,
                r"C:\Synthetic\FL Studio\Plugins\VST"
            ),
            (
                RootSourceKind::FlStudioRegistry,
                r"C:\Synthetic\ExpandedLegacy"
            ),
        ]
    );
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::Vst2Registry && gap.reason == ReasonCode::InvalidRootPath
    }));
    assert!(
        !environment
            .expand_calls
            .contains(&r"%SyntheticVstRoot%\Literal".to_owned())
    );
    assert!(
        !environment
            .expand_calls
            .contains(&r"%FLPath%\Plugins\VST".to_owned())
    );
    assert!(registry.calls.contains(&RegistryCall::FlInstallPath(
        RegistryHive::CurrentUser,
        RegistryView::Default
    )));
}

#[test]
fn unresolved_or_invalid_fl_placeholders_are_fixed_gaps_without_guessing() {
    // Missing install path.
    let mut registry = FakeRegistry::default();
    registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        vec![RegistryValue::new(r"%FLPath%\Plugins\VST", true)],
    );
    let mut environment = FakeEnvironment::default();
    environment.set_expansion(r"%FLPath%\Plugins\VST", Ok(r"C:\Synthetic\EnvSpoof"));
    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut registry,
        &mut environment,
    );
    assert!(resolved.roots().is_empty());
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::FlStudioRegistry
            && gap.reason == ReasonCode::InvalidRootPath
    }));
    assert!(environment.expand_calls.is_empty());

    // Invalid install path (UNC) never yields a root.
    let mut invalid_registry = FakeRegistry::default();
    invalid_registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        vec![RegistryValue::new(r"%FLPath%\Plugins", false)],
    );
    invalid_registry.set_fl_install(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        Some(RegistryValue::new(r"\\server\share", false)),
    );
    let resolved_invalid = resolve(
        &mut FakeKnownFolders::default(),
        &mut invalid_registry,
        &mut FakeEnvironment::default(),
    );
    assert!(resolved_invalid.roots().is_empty());
    assert!(resolved_invalid.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::FlStudioRegistry
            && gap.reason == ReasonCode::InvalidRootPath
    }));
}

#[test]
fn clap_path_parsing_validation_errors_and_bounds_are_fixed() {
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(r"C:\Synthetic\A;C:\Synthetic\B"));
    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut environment,
    );
    assert_eq!(
        root_pairs(&resolved),
        vec![
            (RootSourceKind::ClapPathEnv, r"C:\Synthetic\A"),
            (RootSourceKind::ClapPathEnv, r"C:\Synthetic\B"),
        ]
    );
    assert!(!resolved.has_gaps());

    let too_long_single_path = "C:\\Synthetic\\".to_owned() + &"a".repeat(MAX_ROOT_PATH_UTF16 + 10);
    for (value, expected_reason) in [
        (r"\\server\share".to_owned(), ReasonCode::InvalidRootPath),
        (r"\\?\C:\Synthetic".to_owned(), ReasonCode::InvalidRootPath),
        (r"C:/Synthetic".to_owned(), ReasonCode::InvalidRootPath),
        (
            r"C:\Synthetic\alt:stream".to_owned(),
            ReasonCode::InvalidRootPath,
        ),
        (
            "C:\\Synthetic\\\u{1}".to_owned(),
            ReasonCode::InvalidRootPath,
        ),
        (
            r"%SyntheticRoot%\Plugins".to_owned(),
            ReasonCode::InvalidRootPath,
        ),
        (too_long_single_path, ReasonCode::PathLimit),
    ] {
        let mut env = FakeEnvironment::default();
        env.set_clap_path(Some(&value));
        let result = resolve(
            &mut FakeKnownFolders::default(),
            &mut FakeRegistry::default(),
            &mut env,
        );
        assert!(result.roots().is_empty(), "value must not yield roots");
        assert!(
            result
                .gaps()
                .iter()
                .any(|gap| gap.source_kind == RootSourceKind::ClapPathEnv
                    && gap.reason == expected_reason),
            "unexpected gap for rejected CLAP_PATH"
        );
    }

    let too_many = (0..=MAX_ACTIVE_ROOTS)
        .map(|index| format!(r"C:\Synthetic\P{index}"))
        .collect::<Vec<_>>()
        .join(";");
    let mut env = FakeEnvironment::default();
    env.set_clap_path(Some(&too_many));
    let result = resolve(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut env,
    );
    assert!(result.roots().is_empty());
    assert!(result.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::ClapPathEnv && gap.reason == ReasonCode::RootLimit
    }));

    let too_long = "C:\\".to_owned() + &"a".repeat(MAX_CLAP_PATH_HINT_UTF16 + 1);
    let mut env = FakeEnvironment::default();
    env.set_clap_path(Some(&too_long));
    let result = resolve(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut env,
    );
    assert!(result.roots().is_empty());
    assert!(result.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::ClapPathEnv && gap.reason == ReasonCode::PathLimit
    }));

    // Empty and missing values are normal absence.
    for value in [None, Some("")] {
        let mut env = FakeEnvironment::default();
        env.set_clap_path(value);
        let result = resolve(
            &mut FakeKnownFolders::default(),
            &mut FakeRegistry::default(),
            &mut env,
        );
        assert!(result.roots().is_empty());
        assert!(result.gaps().is_empty());
    }
}

#[test]
fn exact_duplicate_resolved_hints_are_coalesced_without_consuming_root_budget() {
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(
        "C:\\Synthetic\\A;C:\\Synthetic\\A;C:\\Synthetic\\B;C:\\Synthetic\\A\\",
    ));
    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut environment,
    );
    assert!(!resolved.has_gaps());
    assert_eq!(
        root_pairs(&resolved),
        vec![
            (RootSourceKind::ClapPathEnv, r"C:\Synthetic\A"),
            (RootSourceKind::ClapPathEnv, r"C:\Synthetic\B"),
        ]
    );

    // Duplicate FL Studio hint values across views coalesce, while the same
    // path from a different source kind remains a distinct source root.
    let mut registry = FakeRegistry::default();
    registry.set_vst2(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        Some(RegistryValue::new(r"C:\Synthetic\Shared", false)),
    );
    registry.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        vec![
            RegistryValue::new(r"C:\Synthetic\Shared", false),
            RegistryValue::new(r"C:\Synthetic\FlOnly", false),
        ],
    );
    registry.set_fl_paths(
        RegistryHive::LocalMachine,
        RegistryView::Registry64,
        vec![RegistryValue::new(r"C:\Synthetic\FlOnly", false)],
    );
    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut registry,
        &mut FakeEnvironment::default(),
    );
    assert_eq!(
        root_pairs(&resolved),
        vec![
            (RootSourceKind::Vst2Registry, r"C:\Synthetic\Shared"),
            (RootSourceKind::FlStudioRegistry, r"C:\Synthetic\Shared"),
            (RootSourceKind::FlStudioRegistry, r"C:\Synthetic\FlOnly"),
        ]
    );

    // Repeating the single allowed root does not raise a false RootLimit gap.
    let budgets = InventoryBudgets {
        max_active_roots: 1,
        ..InventoryBudgets::default()
    };
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(
        "C:\\Synthetic\\Only;C:\\Synthetic\\Only\\;C:\\Synthetic\\Only",
    ));
    let resolved = resolve_sources(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut environment,
        &budgets,
    )
    .expect("valid lowered budget");
    assert_eq!(
        root_pairs(&resolved),
        vec![(RootSourceKind::ClapPathEnv, r"C:\Synthetic\Only")]
    );
    assert!(!resolved.has_gaps());
}

#[test]
fn root_budget_and_invalid_budget_are_enforced() {
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(r"C:\Synthetic\A;C:\Synthetic\B;C:\Synthetic\C"));
    let budgets = InventoryBudgets {
        max_active_roots: 2,
        ..InventoryBudgets::default()
    };
    let resolved = resolve_sources(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut environment,
        &budgets,
    )
    .unwrap();
    assert_eq!(resolved.roots().len(), 2);
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::ClapPathEnv && gap.reason == ReasonCode::RootLimit
    }));

    let invalid = InventoryBudgets {
        max_active_roots: 0,
        ..InventoryBudgets::default()
    };
    let mut known = FakeKnownFolders::default();
    let mut registry = FakeRegistry::default();
    let mut env = FakeEnvironment::default();
    assert_eq!(
        resolve_sources(&mut known, &mut registry, &mut env, &invalid),
        Err(ReasonCode::InvalidBudget)
    );
    assert!(known.calls.is_empty());
    assert!(registry.calls.is_empty());
    assert_eq!(env.read_calls, 0);
}

#[test]
fn lowered_root_path_budget_rejects_overlong_resolved_roots() {
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(r"C:\Long\Clap;C:\A"));
    let budgets = InventoryBudgets {
        max_active_roots: 1,
        max_root_path_utf16: 4,
        ..InventoryBudgets::default()
    };
    let resolved = resolve_sources(
        &mut FakeKnownFolders::default(),
        &mut FakeRegistry::default(),
        &mut environment,
        &budgets,
    )
    .expect("valid lowered budget");
    assert_eq!(
        root_pairs(&resolved),
        vec![(RootSourceKind::ClapPathEnv, r"C:\A")]
    );
    assert_eq!(resolved.gaps().len(), 1);
    assert_eq!(
        resolved.gaps()[0],
        SourceGap {
            source_kind: RootSourceKind::ClapPathEnv,
            reason: ReasonCode::PathLimit,
        }
    );
}

#[test]
fn resolver_error_vocabulary_maps_to_fixed_reason_codes_and_redacts_values() {
    let mut registry = FakeRegistry::default();
    registry.set_vst2_error(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        RegistryError::AccessDenied,
    );
    registry.set_vst2(
        RegistryHive::LocalMachine,
        RegistryView::Registry64,
        Some(RegistryValue::new(r"C:\Synthetic\SecretVst", false)),
    );
    registry.set_fl_paths_error(
        RegistryHive::LocalMachine,
        RegistryView::Registry32,
        RegistryError::TooLong,
    );
    let mut environment = FakeEnvironment::default();
    environment.set_clap_error(EnvironmentError::AccessDenied);

    let resolved = resolve(
        &mut FakeKnownFolders::default(),
        &mut registry,
        &mut environment,
    );
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::Vst2Registry && gap.reason == ReasonCode::AccessDenied
    }));
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::FlStudioRegistry && gap.reason == ReasonCode::PathLimit
    }));
    assert!(resolved.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::ClapPathEnv && gap.reason == ReasonCode::AccessDenied
    }));
    let debug = format!("{resolved:?}");
    assert!(!debug.contains("Synthetic"));
    assert!(!debug.contains("Secret"));
    let value = RegistryValue::new(r"C:\Synthetic\SecretVst", false);
    assert!(!format!("{value:?}").contains("Secret"));

    let mut registry_invalid = FakeRegistry::default();
    registry_invalid.set_vst2_error(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        RegistryError::InvalidValue,
    );
    registry_invalid.set_fl_paths(
        RegistryHive::CurrentUser,
        RegistryView::Default,
        vec![RegistryValue::new(r"C:\Synthetic\Fl", true)],
    );
    let mut env = FakeEnvironment::default();
    env.set_expansion(r"C:\Synthetic\Fl", Err(EnvironmentError::TooLong));
    env.set_clap_error(EnvironmentError::TooLong);
    let result = resolve(
        &mut FakeKnownFolders::default(),
        &mut registry_invalid,
        &mut env,
    );
    assert!(result.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::Vst2Registry && gap.reason == ReasonCode::InvalidRootPath
    }));
    assert!(result.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::FlStudioRegistry && gap.reason == ReasonCode::PathLimit
    }));
    assert!(result.gaps().iter().any(|gap| {
        gap.source_kind == RootSourceKind::ClapPathEnv && gap.reason == ReasonCode::PathLimit
    }));
}

struct ScriptedPort {
    root: Result<DirectoryOpen, PortError>,
    entries: VecDeque<DirectoryEntry>,
    bundle: Result<DirectoryOpen, PortError>,
    sidecar: Result<SidecarRead, PortError>,
    closed: usize,
    open_root_clock_pulse: Option<(Rc<Cell<u64>>, u64)>,
}

impl ScriptedPort {
    fn root_error(error: PortError) -> Self {
        Self {
            root: Err(error),
            entries: VecDeque::new(),
            bundle: Err(PortError::Unreadable),
            sidecar: Err(PortError::Unreadable),
            closed: 0,
            open_root_clock_pulse: None,
        }
    }

    fn root_entries(entries: Vec<DirectoryEntry>) -> Self {
        Self {
            root: Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                DirectoryHandle::new(1),
                FileIdentity::new(1, 1),
            ))),
            entries: entries.into(),
            bundle: Err(PortError::Unreadable),
            sidecar: Err(PortError::Unreadable),
            closed: 0,
            open_root_clock_pulse: None,
        }
    }

    fn bundle_with_sidecar(sidecar: Result<SidecarRead, PortError>) -> Self {
        Self {
            root: Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                DirectoryHandle::new(1),
                FileIdentity::new(1, 1),
            ))),
            entries: VecDeque::from([DirectoryEntry::new(
                "Test.vst3",
                EntryKind::Directory,
                FileIdentity::new(1, 10),
                0,
                0,
            )]),
            bundle: Ok(DirectoryOpen::Opened(OpenedDirectory::new(
                DirectoryHandle::new(2),
                FileIdentity::new(1, 10),
            ))),
            sidecar,
            closed: 0,
            open_root_clock_pulse: None,
        }
    }

    fn pulse_clock_on_open_root(&mut self, clock: Rc<Cell<u64>>, delta_ms: u64) {
        self.open_root_clock_pulse = Some((clock, delta_ms));
    }
}

impl InventoryPort for ScriptedPort {
    fn open_root(&mut self, _path: &RootPath) -> Result<DirectoryOpen, PortError> {
        if let Some((clock, delta_ms)) = self.open_root_clock_pulse.take() {
            clock.set(clock.get() + delta_ms);
        }
        self.root
    }

    fn next_entry(&mut self, _directory: DirectoryHandle) -> Result<NextEntry, PortError> {
        Ok(self
            .entries
            .pop_front()
            .map_or(NextEntry::End, NextEntry::Entry))
    }

    fn open_child_directory(
        &mut self,
        _parent: DirectoryHandle,
        _name: &str,
    ) -> Result<DirectoryOpen, PortError> {
        self.bundle
    }

    fn close_directory(&mut self, _directory: DirectoryHandle) {
        self.closed += 1;
    }

    fn read_sidecar(
        &mut self,
        _bundle: DirectoryHandle,
        _location: ModuleInfoLocation,
        _max_bytes: usize,
    ) -> Result<SidecarRead, PortError> {
        self.sidecar.clone()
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

#[derive(Clone, Default)]
struct FakeClock(Rc<Cell<u64>>);

impl FakeClock {
    fn new(milliseconds: u64) -> Self {
        Self(Rc::new(Cell::new(milliseconds)))
    }

    fn handle(&self) -> Rc<Cell<u64>> {
        Rc::clone(&self.0)
    }
}

impl MonotonicClock for FakeClock {
    fn now_ms(&self) -> u64 {
        self.0.get()
    }
}

#[derive(Clone, Default)]
struct FakeCancellation(Rc<Cell<bool>>);

impl FakeCancellation {
    fn handle(&self) -> Rc<Cell<bool>> {
        Rc::clone(&self.0)
    }
}

impl CancellationPort for FakeCancellation {
    fn is_cancelled(&self) -> bool {
        self.0.get()
    }
}

struct AlwaysCancelled;

impl CancellationPort for AlwaysCancelled {
    fn is_cancelled(&self) -> bool {
        true
    }
}

fn synthetic_root() -> RootSpec {
    RootSpec::new(RootSourceKind::UserFolder, r"C:\Synthetic\Plugins").unwrap()
}

fn run_scripted(port: &mut ScriptedPort) -> crate::model::RefreshReport {
    crate::traversal::discover(
        &[synthetic_root()],
        &InventoryBudgets::default(),
        port,
        &NeverCancelled,
        &ZeroClock,
    )
}

#[test]
fn injected_port_errors_map_to_fixed_outcomes_and_reason_codes() {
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
        let mut port = ScriptedPort::root_error(error);
        let report = run_scripted(&mut port);
        assert_eq!(report.outcome(), outcome);
        assert_eq!(report.reason(), Some(reason));
        assert!(!report.is_authoritative());
        assert!(report.artifacts().is_empty());
        assert_eq!(port.closed, 0);
    }

    let mut offline = ScriptedPort::root_entries(vec![{
        let mut entry = DirectoryEntry::new(
            "Refused.dll",
            EntryKind::File,
            FileIdentity::new(1, 20),
            4,
            0,
        );
        entry.offline = true;
        entry
    }]);
    let report = run_scripted(&mut offline);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::OfflineOrRecall));
    assert!(report.artifacts().is_empty());
    assert_eq!(offline.closed, 1);

    let mut recall = ScriptedPort::root_entries(vec![{
        let mut entry = DirectoryEntry::new(
            "Refused.clap",
            EntryKind::File,
            FileIdentity::new(1, 21),
            4,
            0,
        );
        entry.recall = true;
        entry
    }]);
    let report = run_scripted(&mut recall);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::OfflineOrRecall));
    assert!(report.artifacts().is_empty());

    let mut reparse = ScriptedPort::root_entries(vec![{
        let mut entry =
            DirectoryEntry::new("Link", EntryKind::Directory, FileIdentity::new(1, 22), 0, 0);
        entry.reparse_point = true;
        entry
    }]);
    let report = run_scripted(&mut reparse);
    assert_eq!(report.outcome(), RefreshOutcome::Partial);
    assert_eq!(report.reason(), Some(ReasonCode::ReparsePoint));
    assert!(report.artifacts().is_empty());
}

#[test]
fn injected_sidecar_races_map_to_fixed_metadata_statuses() {
    let identity = FileIdentity::new(9, 900);
    let cases = [
        (
            Ok(SidecarRead::Read {
                bytes: b"{}".to_vec(),
                initial_identity: identity,
                initial_size: 2,
                final_identity: FileIdentity::new(9, 901),
                final_size: 2,
            }),
            MetadataStatus::Changed,
        ),
        (
            Ok(SidecarRead::Read {
                bytes: b"{}".to_vec(),
                initial_identity: identity,
                initial_size: 2,
                final_identity: identity,
                final_size: 3,
            }),
            MetadataStatus::Changed,
        ),
        (
            Ok(SidecarRead::Read {
                bytes: b"{".to_vec(),
                initial_identity: identity,
                initial_size: 2,
                final_identity: identity,
                final_size: 2,
            }),
            MetadataStatus::Changed,
        ),
        (
            Ok(SidecarRead::TooLarge {
                identity,
                byte_size: 999_999,
            }),
            MetadataStatus::Oversized,
        ),
        (Err(PortError::AccessDenied), MetadataStatus::Unreadable),
        (Err(PortError::Replaced), MetadataStatus::Changed),
    ];

    for (sidecar, expected_status) in cases {
        let mut port = ScriptedPort::bundle_with_sidecar(sidecar);
        let report = run_scripted(&mut port);
        assert_eq!(report.outcome(), RefreshOutcome::Complete);
        assert_eq!(report.artifacts().len(), 1);
        let artifact = &report.artifacts()[0];
        assert_eq!(artifact.format(), PluginFormat::Vst3);
        assert_eq!(artifact.artifact_kind(), ArtifactKind::Bundle);
        assert_eq!(artifact.metadata_status(), expected_status);
        assert_eq!(
            artifact.verification(),
            crate::model::Verification::FilenameOnly
        );
        assert!(artifact.declared_classes().is_empty());
        assert_eq!(port.closed, 2);
    }
}

#[test]
fn native_adapter_availability_matches_target_gate() {
    assert_eq!(NATIVE_ADAPTER_AVAILABLE, cfg!(windows));
    assert_eq!(
        NativeAdapterError::Unavailable.reason_code(),
        ReasonCode::Unreadable
    );
    assert_eq!(
        NativeAdapterError::InvalidBudget.reason_code(),
        ReasonCode::InvalidBudget
    );
    assert!(!format!("{:?}", NativeAdapterError::Unavailable).contains("Synthetic"));
}

#[test]
fn fl_install_placeholder_resolution_uses_explicit_local_machine_views() {
    for (found_view, expected_path) in [
        (RegistryView::Registry64, r"C:\Synthetic\FL64\Plugins"),
        (RegistryView::Registry32, r"C:\Synthetic\FL32\Plugins"),
    ] {
        let mut registry = FakeRegistry::default();
        registry.set_fl_paths(
            RegistryHive::CurrentUser,
            RegistryView::Default,
            vec![RegistryValue::new(r"%FLPath%\Plugins", false)],
        );
        if found_view == RegistryView::Registry64 {
            registry.set_fl_install(
                RegistryHive::LocalMachine,
                RegistryView::Registry64,
                Some(RegistryValue::new(r"C:\Synthetic\FL64", false)),
            );
            registry.set_fl_install(
                RegistryHive::LocalMachine,
                RegistryView::Registry32,
                Some(RegistryValue::new(r"C:\Synthetic\FL32", false)),
            );
        } else {
            registry.set_fl_install(RegistryHive::LocalMachine, RegistryView::Registry64, None);
            registry.set_fl_install(
                RegistryHive::LocalMachine,
                RegistryView::Registry32,
                Some(RegistryValue::new(r"C:\Synthetic\FL32", false)),
            );
        }
        let resolved = resolve(
            &mut FakeKnownFolders::default(),
            &mut registry,
            &mut FakeEnvironment::default(),
        );
        assert_eq!(
            root_pairs(&resolved),
            vec![(RootSourceKind::FlStudioRegistry, expected_path)]
        );
        assert!(registry.calls.contains(&RegistryCall::FlInstallPath(
            RegistryHive::LocalMachine,
            found_view
        )));
        assert!(registry.calls.contains(&RegistryCall::FlInstallPath(
            RegistryHive::CurrentUser,
            RegistryView::Default
        )));
    }
}

#[test]
fn discover_ports_check_cancel_before_and_between_source_queries() {
    let clock = FakeClock::new(0);
    let mut known = FakeKnownFolders::default();
    known.set_path(KnownFolder::ProgramFilesCommon, r"C:\Synthetic\Common");
    let mut registry = FakeRegistry::default();
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(r"C:\Synthetic\Clap"));

    let direct = resolve_sources_with_control(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &AlwaysCancelled,
        &clock,
        0,
    );
    assert_eq!(direct, Err(ReasonCode::Cancelled));
    assert!(known.calls.is_empty());
    assert!(registry.calls.is_empty());
    assert_eq!(environment.read_calls, 0);

    let mut port = ScriptedPort::root_entries(Vec::new());
    let report = discover_with_ports(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &mut port,
        &AlwaysCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(report.reason(), Some(ReasonCode::Cancelled));
    assert!(known.calls.is_empty());
    assert!(registry.calls.is_empty());
    assert_eq!(environment.read_calls, 0);
    assert_eq!(port.closed, 0);

    let cancellation = FakeCancellation::default();
    known.pulse_cancel_after_one_call(cancellation.handle());
    let mut registry_between = FakeRegistry::default();
    let mut env_between = FakeEnvironment::default();
    env_between.set_clap_path(Some(r"C:\Synthetic\Clap"));
    let mut port_between = ScriptedPort::root_entries(Vec::new());
    let report_between = discover_with_ports(
        &mut known,
        &mut registry_between,
        &mut env_between,
        &InventoryBudgets::default(),
        &mut port_between,
        &cancellation,
        &clock,
    );
    assert_eq!(report_between.outcome(), RefreshOutcome::Cancelled);
    assert_eq!(report_between.reason(), Some(ReasonCode::Cancelled));
    assert_eq!(known.calls.len(), 1);
    assert!(registry_between.calls.is_empty());
    assert_eq!(env_between.read_calls, 0);
    assert_eq!(port_between.closed, 0);
}

#[test]
fn slow_source_resolution_returns_limited_time_limit_between_queries() {
    let clock = FakeClock::new(0);
    let mut known = FakeKnownFolders::default();
    known.set_path(KnownFolder::ProgramFilesCommon, r"C:\Synthetic\Common");
    known.pulse_clock_after_one_call(clock.handle(), DISCOVERY_DEADLINE_MS);
    let mut registry = FakeRegistry::default();
    let mut environment = FakeEnvironment::default();
    environment.set_clap_path(Some(r"C:\Synthetic\Clap"));
    let mut port = ScriptedPort::root_entries(Vec::new());

    let report = discover_with_ports(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::TimeLimit));
    assert!(!report.is_authoritative());
    assert!(report.artifacts().is_empty());
    assert_eq!(known.calls.len(), 1);
    assert!(registry.calls.is_empty());
    assert_eq!(environment.read_calls, 0);
    assert_eq!(port.closed, 0);
}

#[test]
fn traversal_inherits_resolution_start_time_for_one_shared_deadline() {
    let clock = FakeClock::new(0);
    let mut known = FakeKnownFolders::default();
    known.set_path(KnownFolder::ProgramFilesCommon, r"C:\Synthetic\Common");
    known.pulse_clock_after_one_call(clock.handle(), DISCOVERY_DEADLINE_MS - 1);
    let mut registry = FakeRegistry::default();
    let mut environment = FakeEnvironment::default();
    let mut port = ScriptedPort::root_entries(Vec::new());
    port.pulse_clock_on_open_root(clock.handle(), 1);

    let report = discover_with_ports(
        &mut known,
        &mut registry,
        &mut environment,
        &InventoryBudgets::default(),
        &mut port,
        &NeverCancelled,
        &clock,
    );
    assert_eq!(report.outcome(), RefreshOutcome::Limited);
    assert_eq!(report.reason(), Some(ReasonCode::TimeLimit));
    assert!(!report.is_authoritative());
    assert!(report.artifacts().is_empty());
    // Resolution completed all 16 Known Folder lookups and 6 registry queries
    // under the shared 60-second deadline; the first traversal open pushed the
    // elapsed time to the boundary and stopped the traversal.
    assert_eq!(known.calls.len(), 16);
    assert_eq!(registry.calls.len(), 6);
    assert_eq!(report.counts().roots_seen, 2);
    assert_eq!(port.closed, 1);
}
