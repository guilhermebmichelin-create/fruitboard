//! Static boundary and contract tests for `fruitboard-plugin-inventory`.
//!
//! These tests use only compile-time `include_str!` inputs. They do not touch
//! the host filesystem, registry, environment, processes, or network, and they
//! contain no binary fixture data.

use fruitboard_plugin_inventory::*;

const PURE_PRODUCTION_SOURCES: [(&str, &str); 7] = [
    ("src/lib.rs", include_str!("../src/lib.rs")),
    ("src/budgets.rs", include_str!("../src/budgets.rs")),
    ("src/model.rs", include_str!("../src/model.rs")),
    ("src/ports.rs", include_str!("../src/ports.rs")),
    ("src/traversal.rs", include_str!("../src/traversal.rs")),
    ("src/moduleinfo.rs", include_str!("../src/moduleinfo.rs")),
    ("src/normalize.rs", include_str!("../src/normalize.rs")),
];

const NATIVE_PRODUCTION_SOURCES: [(&str, &str); 5] = [
    ("src/native.rs", include_str!("../src/native.rs")),
    (
        "src/native/known_folders.rs",
        include_str!("../src/native/known_folders.rs"),
    ),
    (
        "src/native/registry.rs",
        include_str!("../src/native/registry.rs"),
    ),
    ("src/native/env.rs", include_str!("../src/native/env.rs")),
    ("src/native/fs.rs", include_str!("../src/native/fs.rs")),
];

const NATIVE_WINDOWS_SOURCES: [(&str, &str); 4] = [
    (
        "src/native/known_folders.rs",
        include_str!("../src/native/known_folders.rs"),
    ),
    (
        "src/native/registry.rs",
        include_str!("../src/native/registry.rs"),
    ),
    ("src/native/env.rs", include_str!("../src/native/env.rs")),
    ("src/native/fs.rs", include_str!("../src/native/fs.rs")),
];

const TEST_SOURCES: [(&str, &str); 2] = [
    ("src/tests.rs", include_str!("../src/tests.rs")),
    (
        "src/native/tests.rs",
        include_str!("../src/native/tests.rs"),
    ),
];

const WINDOWS_SOURCE_TESTS: &str = include_str!("../tests/windows_sources.rs");
const MANIFEST: &str = include_str!("../Cargo.toml");
const WORKSPACE_MANIFEST: &str = include_str!("../../../Cargo.toml");
const README: &str = include_str!("../README.md");

fn assert_absent(haystack: &str, needle: &str, context: &str) {
    assert!(
        !haystack.contains(needle),
        "{context} must not contain forbidden token {needle:?}"
    );
}

#[test]
fn manifest_keeps_portable_dependencies_empty_and_target_gates_windows_sys() {
    assert!(MANIFEST.contains("name = \"fruitboard-plugin-inventory\""));
    assert!(MANIFEST.contains("publish = false"));
    assert!(MANIFEST.contains("edition.workspace = true"));
    assert!(MANIFEST.contains("rust-version.workspace = true"));
    let portable_section = MANIFEST
        .split("[dependencies]")
        .nth(1)
        .expect("[dependencies] section")
        .split("\n[")
        .next()
        .expect("portable dependency section");
    assert!(
        portable_section.trim().is_empty(),
        "portable builds must remain dependency-free"
    );
    let target_section = MANIFEST
        .split("[target.'cfg(windows)'.dependencies]")
        .nth(1)
        .expect("target-gated windows dependency section")
        .split("\n[")
        .next()
        .expect("windows dependency section");
    assert!(target_section.contains("windows-sys = { workspace = true, features = ["));
    for feature in [
        "Win32_Foundation",
        "Win32_Security",
        "Win32_Storage_FileSystem",
        "Win32_System_Com",
        "Win32_System_Environment",
        "Win32_System_IO",
        "Win32_System_Registry",
        "Win32_UI_Shell",
    ] {
        assert!(
            target_section.contains(&format!("\"{feature}\"")),
            "windows-sys feature {feature} must be explicitly declared"
        );
    }
    assert!(
        target_section.trim().lines().count() >= 10,
        "windows-sys feature list must remain the only target dependency"
    );
    assert_absent(target_section, "libloading", "Cargo.toml");
    assert_absent(target_section, "winapi", "Cargo.toml");
    for forbidden in ["libloading", "winapi", "build =", "[[bin]]", "[features]"] {
        assert_absent(MANIFEST, forbidden, "Cargo.toml");
    }
    for feature in [
        "Win32_Foundation",
        "Win32_Security",
        "Win32_Storage_FileSystem",
        "Win32_System_Com",
        "Win32_System_Environment",
        "Win32_System_IO",
        "Win32_System_Registry",
        "Win32_UI_Shell",
    ] {
        assert!(
            WORKSPACE_MANIFEST.contains(&format!("\"{feature}\"")),
            "workspace windows-sys features must include {feature}"
        );
    }
    assert!(WORKSPACE_MANIFEST.contains("windows-sys = { version = \"=0.101.0\", features = ["));
}

#[test]
fn production_sources_expose_no_binary_open_loading_process_shell_network_or_write_api() {
    let forbidden = [
        "std::fs",
        "fs::",
        "File::",
        "OpenOptions",
        "std::process",
        "Command::",
        "std::net",
        "TcpStream",
        "TcpListener",
        "UdpSocket",
        "std::os",
        "std::env",
        "std::io",
        "LoadLibrary",
        "GetProcAddress",
        "libloading",
        "dlopen",
        "dlsym",
        "clap_entry",
        "VSTPluginMain",
        "windows_sys",
        "windows-sys",
        "winapi",
        "unsafe {",
        "extern \"C\"",
        "println!",
        "eprintln!",
        "dbg!",
        "log::",
        "tracing::",
        "write_all",
        "create_dir",
        "remove_file",
        "remove_dir",
        "rename(",
        "include_bytes!",
        "std::time",
    ];
    for (path, source) in PURE_PRODUCTION_SOURCES {
        for token in forbidden {
            assert_absent(source, token, path);
        }
        assert!(
            source.contains("#![forbid(unsafe_code)]")
                || source.contains("#![cfg_attr(not(windows), forbid(unsafe_code))]")
                || path != "src/lib.rs",
            "crate root must forbid unsafe code outside the Windows adapter"
        );
    }
    // The only public functions must not be file, process, network, or write
    // operations. Trait methods in `ports.rs` are the injected authority seam.
    let forbidden_public_fragments = [
        "binary",
        "load",
        "execute",
        "spawn",
        "process",
        "shell",
        "network",
        "socket",
        "write",
        "mutate",
        "delete",
        "remove",
        "rename",
        "create_dir",
        "registry_read",
        "open_file",
    ];
    for (path, source) in PURE_PRODUCTION_SOURCES
        .iter()
        .chain(NATIVE_PRODUCTION_SOURCES.iter())
    {
        for line in source.lines() {
            let trimmed = line.trim_start();
            if !(trimmed.starts_with("pub fn ") || trimmed.starts_with("pub const fn ")) {
                continue;
            }
            let name = trimmed
                .split_whitespace()
                .find(|word| word.contains('('))
                .unwrap_or(trimmed)
                .split('(')
                .next()
                .unwrap_or("");
            for fragment in forbidden_public_fragments {
                assert!(
                    !name.to_ascii_lowercase().contains(fragment),
                    "{path} exposes public function {name:?} containing {fragment:?}"
                );
            }
        }
    }
}

#[test]
fn injected_port_surface_is_only_the_allowlisted_handle_operations() {
    let ports = include_str!("../src/ports.rs");
    let start = ports
        .find("pub trait InventoryPort {")
        .expect("InventoryPort trait");
    let rest = &ports[start..];
    let end = rest.find("\n}").expect("trait closing brace");
    let trait_block = &rest[..end + 2];
    let body_start = trait_block.find('{').unwrap() + 1;
    let body_end = trait_block.rfind('}').unwrap();
    let body = &trait_block[body_start..body_end];
    assert!(
        !body.contains('{'),
        "InventoryPort must declare no default implementation"
    );
    let methods: Vec<&str> = body
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            trimmed
                .strip_prefix("fn ")
                .map(|rest| rest.split('(').next().unwrap_or("").trim())
        })
        .collect();
    assert_eq!(
        methods,
        vec![
            "open_root",
            "next_entry",
            "open_child_directory",
            "close_directory",
            "read_sidecar"
        ]
    );
    assert!(body.contains("path: &RootPath"));
    assert!(body.contains("location: ModuleInfoLocation"));
    assert!(body.contains("max_bytes: usize"));
    for (path, source) in PURE_PRODUCTION_SOURCES
        .iter()
        .chain(NATIVE_PRODUCTION_SOURCES.iter())
    {
        if *path != "src/native/fs.rs" {
            assert_absent(source, "impl InventoryPort for", path);
        }
    }
    let fs_source = include_str!("../src/native/fs.rs");
    assert!(fs_source.contains("impl InventoryPort for WindowsInventoryPort"));
    assert!(fs_source.contains("impl InventoryPort for UnavailableInventoryPort"));
}

#[test]
fn fixtures_are_synthetic_metadata_only_and_no_binary_or_personal_paths_are_embedded() {
    for (path, source) in PURE_PRODUCTION_SOURCES.iter().chain(TEST_SOURCES.iter()) {
        for forbidden in [
            "include_bytes!",
            "std::fs",
            "std::process",
            "std::net",
            "std::os",
            "std::env",
            "LoadLibrary",
            "GetProcAddress",
            "clap_entry",
            "VSTPluginMain",
            "unsafe {",
        ] {
            assert_absent(source, forbidden, path);
        }
    }
    let tests = include_str!("../src/tests.rs");
    for personal_or_registry_prefix in [
        "C:\\Users\\",
        "C:/Users/",
        "/home/",
        "/Users/",
        "HKCU\\",
        "HKLM\\",
        "HKEY_CURRENT_USER",
        "HKEY_LOCAL_MACHINE",
        "Software\\VST",
        "Plugin search paths",
    ] {
        assert_absent(tests, personal_or_registry_prefix, "src/tests.rs");
    }
    // Every path-like fixture uses the synthetic prefix.
    assert!(tests.contains("C:\\Synthetic\\Plugins"));
    assert!(tests.contains("C:\\Synthetic\\Alternate"));
    // The parser decision and license/dependency record is retained in the
    // crate README (in-house parser chosen; no new dependency/license).
    assert!(README.contains("in-house bounded JSON5 parser"));
    assert!(README.contains("zero new\ndependencies"));
}

fn fixed_strings<T: Copy>(values: &[T], to_str: impl Fn(T) -> &'static str) -> Vec<&'static str> {
    values.iter().map(|value| to_str(*value)).collect()
}

#[test]
fn fixed_value_sets_are_closed_and_exact() {
    assert_eq!(
        fixed_strings(PluginFormat::ALL, PluginFormat::as_str),
        ["vst2", "vst3", "clap"]
    );
    assert_eq!(
        fixed_strings(RootSourceKind::ALL, RootSourceKind::as_str),
        [
            "vst3-standard",
            "vst2-standard",
            "vst2-registry",
            "clap-standard",
            "clap-path-env",
            "fl-studio-registry",
            "user-folder",
        ]
    );
    assert_eq!(
        fixed_strings(RefreshOutcome::ALL, RefreshOutcome::as_str),
        ["complete", "partial", "limited", "cancelled", "failed"]
    );
    assert_eq!(
        fixed_strings(ReasonCode::ALL, ReasonCode::as_str),
        [
            "access_denied",
            "offline_or_recall",
            "reparse_point",
            "cycle_detected",
            "unreadable",
            "replaced",
            "missing_root",
            "invalid_root_path",
            "invalid_entry_name",
            "root_limit",
            "depth_limit",
            "entry_limit",
            "artifact_limit",
            "path_limit",
            "time_limit",
            "cancelled",
            "invalid_budget",
        ]
    );
    assert_eq!(
        fixed_strings(MetadataStatus::ALL, MetadataStatus::as_str),
        [
            "not_applicable",
            "valid",
            "absent",
            "malformed",
            "oversized",
            "changed",
            "unreadable",
        ]
    );
    assert_eq!(
        fixed_strings(Verification::ALL, Verification::as_str),
        ["metadata_backed", "filename_only"]
    );
    assert_eq!(
        fixed_strings(Presence::ALL, Presence::as_str),
        ["present", "missing"]
    );
    assert_eq!(
        fixed_strings(ArtifactKind::ALL, ArtifactKind::as_str),
        ["file", "bundle"]
    );
    assert_eq!(
        fixed_strings(PluginKind::ALL, PluginKind::as_str),
        ["instrument", "effect", "unknown"]
    );

    for format in PluginFormat::ALL {
        assert_eq!(PluginFormat::try_from(format.as_str()).unwrap(), *format);
    }
    for outcome in RefreshOutcome::ALL {
        assert_eq!(
            outcome.is_authoritative(),
            *outcome == RefreshOutcome::Complete
        );
        assert_eq!(
            RefreshOutcome::try_from(outcome.as_str()).unwrap(),
            *outcome
        );
    }
    for source_kind in RootSourceKind::ALL {
        assert_eq!(
            source_kind.is_optional_root(),
            *source_kind != RootSourceKind::UserFolder
        );
        assert_eq!(
            RootSourceKind::try_from(source_kind.as_str()).unwrap(),
            *source_kind
        );
    }
    for status in MetadataStatus::ALL {
        assert_eq!(MetadataStatus::try_from(status.as_str()).unwrap(), *status);
    }
    for code in ReasonCode::ALL {
        assert_eq!(ReasonCode::try_from(code.as_str()).unwrap(), *code);
    }
    assert!(PluginFormat::parse("VST3").is_none());
    assert!(RootSourceKind::parse("user folder").is_none());
    assert!(RefreshOutcome::parse("Complete").is_none());
    assert!(ReasonCode::parse("unknown").is_none());
    assert!(MetadataStatus::parse("valid ").is_none());
    assert_eq!(INVENTORY_VERSION, 1);
    assert_eq!(NORMALIZATION_VERSION, 1);
    assert_eq!(
        PREFERRED_MODULEINFO_RELATIVE_PATH,
        r"Contents\Resources\moduleinfo.json"
    );
    assert_eq!(LEGACY_MODULEINFO_RELATIVE_PATH, r"Contents\moduleinfo.json");
    assert_eq!(
        ModuleInfoLocation::Resources.relative_path(),
        PREFERRED_MODULEINFO_RELATIVE_PATH
    );
    assert_eq!(
        ModuleInfoLocation::Legacy.relative_path(),
        LEGACY_MODULEINFO_RELATIVE_PATH
    );
}

#[test]
fn fixed_budget_constants_match_the_planned_bounds() {
    assert_eq!(MAX_ACTIVE_ROOTS, 64);
    assert_eq!(MAX_DIRECTORY_DEPTH, 16);
    assert_eq!(MAX_VISITED_ENTRIES, 100_000);
    assert_eq!(MAX_CANDIDATE_ARTIFACTS, 10_000);
    assert_eq!(MAX_ROOT_PATH_UTF16, 4_096);
    assert_eq!(MAX_TOTAL_PATH_UTF16, 4 * 1024 * 1024);
    assert_eq!(MAX_MODULEINFO_BYTES, 256 * 1024);
    assert_eq!(MAX_DECLARED_CLASSES_PER_MODULE, 256);
    assert_eq!(MAX_DISPLAY_TEXT_BYTES, 256);
    assert_eq!(MAX_DISPLAY_TEXT_UTF16, 128);
    assert_eq!(RENDERER_PAGE_SIZE, 100);
    assert_eq!(DISCOVERY_DEADLINE_MS, 60_000);
    assert_eq!(JSON5_MAX_DEPTH, 32);
    assert_eq!(JSON5_MAX_TOKENS, 65_536);
    assert_eq!(JSON5_MAX_STRING_BYTES, 8 * 1024);
    assert_eq!(JSON5_MAX_NUMBER_CHARS, 64);
    assert_eq!(JSON5_MAX_EXPONENT, 308);
    assert_eq!(MAX_SUB_CATEGORIES_PER_CLASS, 64);
    let defaults = InventoryBudgets::default();
    assert!(defaults.validate());
    assert_eq!(defaults.max_active_roots, MAX_ACTIVE_ROOTS);
    assert_eq!(defaults.renderer_page_size, RENDERER_PAGE_SIZE);
    assert_eq!(defaults.discovery_deadline_ms, DISCOVERY_DEADLINE_MS);
    let mut raised = defaults.clone();
    raised.max_active_roots = MAX_ACTIVE_ROOTS + 1;
    assert!(!raised.validate());
    let mut zero = defaults;
    zero.discovery_deadline_ms = 0;
    assert!(!zero.validate());
}

#[test]
fn root_path_and_hint_validation_are_available_without_os_dependencies() {
    assert!(RootPath::parse(r"C:\Synthetic\Plugins").is_ok());
    assert!(RootPath::parse(r"\\server\share").is_err());
    assert!(
        parse_clap_path_hint(r"C:\Synthetic\A;C:\Synthetic\B")
            .unwrap()
            .len()
            == 2
    );
    let spec = RootSpec::new(RootSourceKind::UserFolder, r"C:\Synthetic\Plugins").unwrap();
    assert_eq!(spec.source_kind(), RootSourceKind::UserFolder);
    assert_eq!(spec.path().as_str(), r"C:\Synthetic\Plugins");
    let debug = format!("{spec:?}");
    assert!(!debug.contains("Synthetic"));
    let path_debug = format!("{:?}", spec.path());
    assert!(!path_debug.contains("Synthetic"));
}

#[test]
fn native_adapter_uses_only_allowlisted_os_modules_and_never_loads_binaries_or_processes() {
    let forbidden = [
        "LoadLibrary",
        "LoadLibraryEx",
        "GetProcAddress",
        "FreeLibrary",
        "libloading",
        "dlopen",
        "dlsym",
        "clap_entry",
        "VSTPluginMain",
        "CoInitialize",
        "CoCreateInstance",
        "COCREATEINSTANCE",
        "ShellExecute",
        "WinExec",
        "CreateProcess",
        "std::process",
        "Command::",
        "std::net",
        "TcpStream",
        "TcpListener",
        "UdpSocket",
        "InternetOpen",
        "URLDownloadToFile",
        "RegSetValue",
        "RegSetKeyValue",
        "RegCreateKey",
        "RegDeleteKey",
        "RegDeleteValue",
        "RegFlushKey",
        "RegLoadKey",
        "RegRestoreKey",
        "RegReplaceKey",
        "AdjustTokenPrivileges",
        "OpenProcessToken",
        "WriteFile",
        "SetFileInformationByHandle",
        "DeleteFile",
        "MoveFile",
        "CopyFile",
        "SetFileAttributes",
        "CreateDirectory",
        "RemoveDirectory",
        "DeviceIoControl",
        "CreateFileMapping",
        "MapViewOfFile",
        "SHSetKnownFolderPath",
        "KF_FLAG_CREATE",
        "KF_FLAG_INIT",
        "WOW6432Node",
        "println!",
        "eprintln!",
        "dbg!",
        "log::",
        "tracing::",
        "include_bytes!",
        "std::fs",
        "std::io",
        "std::os",
        "std::env",
        "std::time",
    ];
    let allowed_modules = [
        "Foundation",
        "Storage::FileSystem",
        "System::Com",
        "System::Environment",
        "System::Registry",
        "UI::Shell",
    ];
    for (file_path, source) in NATIVE_WINDOWS_SOURCES {
        for token in forbidden {
            assert_absent(source, token, file_path);
        }
        let prefix = "windows_sys::Win32::";
        let mut search = source;
        while let Some(index) = search.find(prefix) {
            let rest = &search[index + prefix.len()..];
            let module_path: String = rest
                .chars()
                .take_while(|character| {
                    character.is_ascii_alphanumeric() || *character == '_' || *character == ':'
                })
                .collect();
            assert!(
                allowed_modules.iter().any(|module| {
                    module_path == *module || module_path.starts_with(&format!("{module}::"))
                }),
                "{file_path} imports non-allowlisted Windows module path {module_path:?}"
            );
            let advance = module_path.len().max(1);
            search = &rest[advance..];
        }
    }
    let native_portable = include_str!("../src/native.rs");
    for token in [
        "unsafe",
        "windows_sys",
        "std::process",
        "std::net",
        "std::fs",
        "std::io",
        "std::env",
        "std::os",
        "LoadLibrary",
        "GetProcAddress",
        "println!",
        "eprintln!",
        "dbg!",
        "log::",
        "tracing::",
        "include_bytes!",
    ] {
        assert_absent(native_portable, token, "src/native.rs");
    }
}

#[test]
fn only_allowlisted_sidecar_paths_and_fixed_open_sites_exist_in_the_windows_port() {
    let fs_source = include_str!("../src/native/fs.rs");
    assert_eq!(fs_source.matches("\"Contents\"").count(), 2);
    assert_eq!(fs_source.matches("\"Resources\"").count(), 1);
    assert_eq!(fs_source.matches("\"moduleinfo.json\"").count(), 2);
    assert!(fs_source.contains(
        "const RESOURCES_SIDECAR_COMPONENTS: &[&str] =\n        &[\"Contents\", \"Resources\", \"moduleinfo.json\"];"
    ) || fs_source.contains(
        "const RESOURCES_SIDECAR_COMPONENTS: &[&str] = &[\"Contents\", \"Resources\", \"moduleinfo.json\"];"
    ));
    assert!(fs_source.contains(
        "const LEGACY_SIDECAR_COMPONENTS: &[&str] = &[\"Contents\", \"moduleinfo.json\"];"
    ));
    assert_eq!(fs_source.matches("CreateFileW(").count(), 1);
    assert_eq!(fs_source.matches("fn NtCreateFile(").count(), 1);
    assert_eq!(fs_source.matches("NtCreateFile(").count(), 2);
    assert_eq!(fs_source.matches("ReadFile(").count(), 1);
    for forbidden_api in [
        "OpenFile(",
        "OpenFileById",
        "FindFirstFile",
        "FindNextFile",
        "CreateFile2",
        "ReOpenFile",
        "CreateFileMapping",
        "MapViewOfFile",
        "WriteFile",
        "SetFileInformationByHandle",
        "DeleteFile",
        "MoveFile",
        "CopyFile",
        "CreateDirectory",
        "RemoveDirectory",
        "SetFileAttributes",
        "DeviceIoControl",
        "ShellExecute",
        "CreateProcess",
        "LoadLibrary",
        "GetProcAddress",
    ] {
        assert_absent(fs_source, forbidden_api, "src/native/fs.rs");
    }
    for extension in [".dll", ".clap"] {
        assert_absent(fs_source, extension, "src/native/fs.rs");
    }
    // Candidate formats are never named or opened by the filesystem adapter;
    // only fixed sidecar components are read beneath a bundle handle.
    let sidecar_mentions: Vec<&str> = fs_source
        .match_indices("moduleinfo.json")
        .map(|(index, _)| &fs_source[index..])
        .collect();
    assert_eq!(sidecar_mentions.len(), 2);
}

#[test]
fn non_windows_builds_keep_a_fixed_unavailable_adapter() {
    let native = include_str!("../src/native.rs");
    assert!(native.contains("#[cfg(not(windows))]"));
    assert!(native.contains("NativeAdapterError::Unavailable"));
    assert!(native.contains("pub const NATIVE_ADAPTER_AVAILABLE: bool = cfg!(windows);"));
    let fs_source = include_str!("../src/native/fs.rs");
    assert!(fs_source.contains("#[cfg(not(windows))]"));
    assert!(fs_source.contains("pub struct UnavailableInventoryPort;"));
    assert!(fs_source.contains("Err(PortError::Unreadable)"));
    assert!(fs_source.contains("pub const fn new() -> Self"));
}

#[test]
fn inventory_sources_and_tests_contain_no_personal_paths_or_registry_values() {
    for (path, source) in PURE_PRODUCTION_SOURCES
        .iter()
        .chain(NATIVE_PRODUCTION_SOURCES.iter())
        .chain(TEST_SOURCES.iter())
    {
        for personal in ["C:\\Users\\", "C:/Users/", "/home/", "/Users/"] {
            assert_absent(source, personal, path);
        }
        if *path != "src/native/registry.rs" {
            for registry_fixture in [
                "HKEY_CURRENT_USER",
                "HKEY_LOCAL_MACHINE",
                "HKCU\\",
                "HKLM\\",
            ] {
                assert_absent(source, registry_fixture, path);
            }
        }
    }
    for (path, source) in [
        (
            "src/native/tests.rs",
            include_str!("../src/native/tests.rs"),
        ),
        ("tests/windows_sources.rs", WINDOWS_SOURCE_TESTS),
    ] {
        for forbidden in [
            "C:\\Users\\",
            "C:/Users/",
            "/home/",
            "/Users/",
            "HKEY_CURRENT_USER",
            "HKEY_LOCAL_MACHINE",
            "HKCU\\",
            "HKLM\\",
            "Software\\VST",
            "Plugin search paths",
            "LoadLibrary",
            "GetProcAddress",
            "libloading",
            "dlopen",
            "dlsym",
            "std::process",
            "Command::",
            "std::net",
            "TcpStream",
            "TcpListener",
            "UdpSocket",
            "RegSetValue",
            "RegCreateKey",
            "RegDeleteKey",
            "ShellExecute",
            "CreateProcess",
            "WinExec",
            "AdjustTokenPrivileges",
            "include_bytes!",
        ] {
            assert_absent(source, forbidden, path);
        }
    }
    // Synthetic fixtures use only runtime-created temporary directories and
    // never read personal registry values through the concrete registry port.
    assert!(!WINDOWS_SOURCE_TESTS.contains("WindowsRegistry::new"));
    assert!(!WINDOWS_SOURCE_TESTS.contains("WindowsKnownFolders::new"));
}
