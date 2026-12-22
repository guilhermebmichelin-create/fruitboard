//! Explicit OS open actions for one current Library project.
//!
//! The renderer sends only the Library identity (root/location IDs plus the
//! displayed byte-size/modified-at fingerprint) and, optionally, an opaque
//! installed-version ID; it never sends a path. Native code resolves the
//! stored source in the database, revalidates it on held read-only handles
//! inside its authorized scan root, and only then starts a fixed OS program
//! with the validated path as its single argument. No shell string is ever
//! built, no FLP byte is read or written by Fruitboard, and a missing file
//! stays a reversible database state: nothing is deleted or hidden here.
use super::{AppError, CommandEnvelope, CommandRuntime, DiagnosticCode, ErrorCode};
use crate::{decode_request, invalid_request, storage_failed};
use fruitboard_storage::{Database, StorageError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    schema_version: u64,
    root_id: String,
    location_id: String,
    expected_byte_size: String,
    expected_modified_at: String,
    #[serde(default)]
    version_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct VersionListRequest {
    schema_version: u64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OpenActionResult {
    action: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FlStudioVersion {
    id: String,
    name: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FlStudioVersionListResult {
    versions: Vec<FlStudioVersion>,
    last_selected_version_id: Option<String>,
}

/// Fixed-program OS launches. Implementations receive only the validated
/// stored path; they never accept paths, flags, or shell text from callers.
pub(crate) trait OsLauncher: Send + Sync {
    fn open_in_fl_studio(&self, file: &Path, version_id: Option<&str>) -> Result<(), AppError>;
    fn reveal_in_explorer(&self, file: &Path) -> Result<(), AppError>;
}

/// Production launcher: installed FL Studio versions are discovered from
/// Windows uninstall entries and standard Image-Line folders. When detection
/// finds none, opening falls back to the registered `.flp` association. The
/// containing folder is revealed with Explorer's `/select` switch.
pub(crate) struct SystemLauncher;

pub(crate) fn handle_open_in_fl_studio(
    commands: &CommandRuntime,
    database: &Arc<Mutex<Database>>,
    request: Option<Value>,
    launcher: &dyn OsLauncher,
) -> CommandEnvelope<OpenActionResult> {
    commands.execute("open_in_fl_studio", || {
        let request = decode(request)?;
        let path = resolve_validated(database, &request)?;
        launcher.open_in_fl_studio(&path, request.version_id.as_deref())?;
        if let Some(version_id) = request.version_id.as_deref()
            && let Ok(mut database) = database.lock()
        {
            let _ = database.set_last_fl_studio_install_id(version_id);
        }
        Ok(OpenActionResult { action: "flStudio" })
    })
}

pub(crate) fn handle_get_fl_studio_versions(
    commands: &CommandRuntime,
    database: &Arc<Mutex<Database>>,
    request: Option<Value>,
) -> CommandEnvelope<FlStudioVersionListResult> {
    commands.execute("get_fl_studio_versions", || {
        let request: VersionListRequest = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION {
            return Err(invalid_request());
        }
        let last_selected_version_id = database
            .lock()
            .map_err(|_| storage_failed())?
            .last_fl_studio_install_id()
            .map_err(|_| storage_failed())?;
        Ok(FlStudioVersionListResult {
            versions: installed_fl_studio_versions(),
            last_selected_version_id,
        })
    })
}

pub(crate) fn handle_open_containing_folder(
    commands: &CommandRuntime,
    database: &Arc<Mutex<Database>>,
    request: Option<Value>,
    launcher: &dyn OsLauncher,
) -> CommandEnvelope<OpenActionResult> {
    commands.execute("open_containing_folder", || {
        let request = decode(request)?;
        let path = resolve_validated(database, &request)?;
        launcher.reveal_in_explorer(&path)?;
        Ok(OpenActionResult {
            action: "containingFolder",
        })
    })
}

fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_modified_at(value: &str) -> bool {
    !value.is_empty() && value.len() <= 40 && value.bytes().all(|byte| byte.is_ascii_graphic())
}

fn decode(request: Option<Value>) -> Result<Request, AppError> {
    let request: Request = decode_request(request)?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.root_id)
        || !valid_opaque_id(&request.location_id)
        || request
            .expected_byte_size
            .parse::<u64>()
            .ok()
            .is_none_or(|v| v.to_string() != request.expected_byte_size)
        || !valid_modified_at(&request.expected_modified_at)
        || request
            .version_id
            .as_deref()
            .is_some_and(|value| !valid_fl_studio_version_id(value))
    {
        return Err(invalid_request());
    }
    Ok(request)
}

fn valid_fl_studio_version_id(value: &str) -> bool {
    value.len() == 20
        && value.starts_with("fls-")
        && value[4..]
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Resolve opaque IDs to the stored source under the database lock, then
/// revalidate the file itself on held handles before any launch.
fn resolve_validated(
    database: &Arc<Mutex<Database>>,
    request: &Request,
) -> Result<PathBuf, AppError> {
    let (root, path, byte_size, modified_at_ns) = {
        let db = database.lock().map_err(|_| storage_failed())?;
        let input = db
            .capture_metadata_input(&request.root_id, &request.location_id)
            .map_err(map_capture_error)?;
        if input.byte_size().to_string() != request.expected_byte_size
            || super::scan_console::unix_ns_to_rfc3339(input.modified_at_ns())
                != request.expected_modified_at
        {
            return Err(AppError::new(
                ErrorCode::Conflict,
                DiagnosticCode::ProjectSourceChanged,
            ));
        }
        let source = db
            .capture_metadata_source(&input)
            .map_err(map_source_error)?;
        (
            PathBuf::from(source.root()),
            PathBuf::from(source.path()),
            input.byte_size(),
            input.modified_at_ns(),
        )
    };
    validate_project_file(&path, &root, byte_size, modified_at_ns)?;
    Ok(path)
}

fn map_capture_error(error: StorageError) -> AppError {
    match error {
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownProjectLocation)
        }
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::ProjectSourceChanged)
        }
        _ => storage_failed(),
    }
}

fn map_source_error(error: StorageError) -> AppError {
    match error {
        // Includes sources without the qualified volume/file identity the
        // sealed source capture requires; they cannot be opened safely.
        StorageError::NotFound => {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::UnknownProjectLocation)
        }
        // A stored locator that escapes its root or names a non-file is a
        // hard refusal, never a launch.
        StorageError::InvalidSchema => AppError::new(
            ErrorCode::AccessDenied,
            DiagnosticCode::ProjectPathNotAuthorized,
        ),
        StorageError::Busy => AppError::new(ErrorCode::Unavailable, DiagnosticCode::StorageBusy),
        StorageError::Conflict => {
            AppError::new(ErrorCode::Conflict, DiagnosticCode::ProjectSourceChanged)
        }
        _ => storage_failed(),
    }
}

fn missing_file(path: &Path) -> bool {
    matches!(
        std::fs::symlink_metadata(path),
        Err(error) if error.kind() == ErrorKind::NotFound
    )
}

/// Reuse the parser crate's held-handle authorization: the leaf and every
/// ancestor must be resident, non-reparse, inside the authorized root, and
/// unchanged (size and modification time) since the displayed scan row. The
/// guard is dropped before launch so FL Studio can open the file itself.
fn validate_project_file(
    path: &Path,
    root: &Path,
    expected_byte_size: u64,
    expected_modified_at_ns: i64,
) -> Result<(), AppError> {
    if missing_file(path) {
        return Err(AppError::new(
            ErrorCode::NotFound,
            DiagnosticCode::ProjectFileMissing,
        ));
    }
    let guard = fruitboard_flp_parser::authorize_source(path, root).map_err(|_| {
        if missing_file(path) {
            AppError::new(ErrorCode::NotFound, DiagnosticCode::ProjectFileMissing)
        } else {
            AppError::new(
                ErrorCode::AccessDenied,
                DiagnosticCode::ProjectPathNotAuthorized,
            )
        }
    })?;
    let metadata = guard
        .file()
        .metadata()
        .map_err(|_| AppError::new(ErrorCode::Internal, DiagnosticCode::OsOpenFailed))?;
    let modified_at_ns = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|duration| i64::try_from(duration.as_nanos()).ok());
    if metadata.len() != expected_byte_size || modified_at_ns != Some(expected_modified_at_ns) {
        return Err(AppError::new(
            ErrorCode::Conflict,
            DiagnosticCode::ProjectSourceChanged,
        ));
    }
    Ok(())
}

/// Accept only a local drive-absolute path with plain backslash components.
/// UNC, device/verbatim prefixes, relative paths, alternate separators,
/// parent/traversal components, and stream-like colons fail closed before any
/// metadata or launch I/O.
#[cfg(windows)]
fn is_local_drive_path(path: &Path) -> bool {
    use std::path::{Component, Prefix};

    let text = path.to_string_lossy();
    if text.contains('/') || text.contains('\0') {
        return false;
    }
    let mut components = path.components();
    if !matches!(
        components.next(),
        Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))
    ) {
        return false;
    }
    if !matches!(components.next(), Some(Component::RootDir)) {
        return false;
    }
    let mut has_normal = false;
    for component in components {
        let Component::Normal(part) = component else {
            return false;
        };
        let part = part.to_string_lossy();
        if part.is_empty() || part.contains(':') || part.ends_with(['.', ' ']) {
            return false;
        }
        has_normal = true;
    }
    has_normal
}

#[cfg(windows)]
fn windows_root() -> PathBuf {
    std::env::var_os("SystemRoot")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .filter(|path| is_local_drive_path(path))
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"))
}

#[cfg(windows)]
fn spawn_fixed<I, S>(program: &Path, args: I) -> Result<(), AppError>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    std::process::Command::new(program)
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|_| AppError::new(ErrorCode::Unavailable, DiagnosticCode::OsOpenFailed))
}

/// Spawn with one raw command-line tail. Used only for Explorer's
/// `/select,"<path>"` syntax, which must not be re-quoted as a whole.
#[cfg(windows)]
fn spawn_fixed_raw(program: &Path, arg: &std::ffi::OsStr) -> Result<(), AppError> {
    use std::os::windows::process::CommandExt;
    std::process::Command::new(program)
        .raw_arg(arg)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|_| AppError::new(ErrorCode::Unavailable, DiagnosticCode::OsOpenFailed))
}

/// Parse the default (`REG_SZ` or `REG_EXPAND_SZ`) value out of `reg.exe query
/// /ve` output. The type token is not localized; only a non-empty value on that
/// line is read, and `REG_EXPAND_SZ` values are expanded once.
#[cfg(windows)]
fn reg_default_value(output: &str) -> Option<String> {
    for line in output.lines() {
        let type_token = ["REG_EXPAND_SZ", "REG_SZ"]
            .into_iter()
            .filter_map(|token| {
                line.match_indices(token).find_map(|(index, _)| {
                    let before = line[..index].chars().next_back();
                    let after = line[index + token.len()..].chars().next();
                    (before.is_some_and(|character| character.is_whitespace())
                        && after.is_none_or(|character| character.is_whitespace()))
                    .then_some((index, token))
                })
            })
            .min_by_key(|(index, _)| *index);
        let Some((index, token)) = type_token else {
            continue;
        };
        let value = line[index + token.len()..].trim();
        if value.is_empty() {
            continue;
        }
        return Some(if token == "REG_EXPAND_SZ" {
            expand_registry_environment(value)
        } else {
            value.to_owned()
        });
    }
    None
}

#[cfg(windows)]
fn query_reg_default(key: &str) -> Option<String> {
    let output = std::process::Command::new(windows_root().join("System32").join("reg.exe"))
        .args(["query", key, "/ve"])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    reg_default_value(&String::from_utf8_lossy(&output.stdout))
}

#[cfg(windows)]
fn valid_progid(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
}

/// Accept only the two honest open-command shapes: `"exe" "%1"` and
/// `exe %1`. Anything with extra arguments, a missing placeholder, or a
/// relative/non-executable target is refused rather than guessed at.
#[cfg(windows)]
fn parse_open_command(template: &str) -> Option<PathBuf> {
    let template = template.trim();
    if template.is_empty()
        || template.len() > 32767
        || template.chars().any(|character| character.is_control())
    {
        return None;
    }
    let (exe, tail) = if let Some(rest) = template.strip_prefix('"') {
        let end = rest.find('"')?;
        (&rest[..end], rest[end + 1..].trim())
    } else {
        let split = template.find(char::is_whitespace)?;
        (&template[..split], template[split..].trim())
    };
    if tail != "%1" && tail != "\"%1\"" {
        return None;
    }
    if exe.is_empty() || exe.contains('"') || !exe.to_ascii_lowercase().ends_with(".exe") {
        return None;
    }
    let path = Path::new(exe);
    is_local_drive_path(path).then(|| path.to_path_buf())
}

/// Discover the FL Studio executable from the registered `.flp` association:
/// `HKCR\.flp` names the ProgID, whose `shell\open\command` names the exe.
/// The executable must exist as a resident file; no install path is assumed.
#[cfg(windows)]
fn fl_studio_executable() -> Option<PathBuf> {
    use std::os::windows::fs::MetadataExt;
    let progid = query_reg_default(r"HKCR\.flp")?;
    if !valid_progid(&progid) {
        return None;
    }
    let template = query_reg_default(&format!(r"HKCR\{progid}\shell\open\command"))?;
    let exe = parse_open_command(&template)?;
    let metadata = std::fs::symlink_metadata(&exe).ok()?;
    if !metadata.is_file() || metadata.file_attributes() & 0x400 != 0 {
        return None;
    }
    Some(exe)
}

#[cfg(windows)]
#[derive(Debug, Clone)]
struct DetectedFlStudio {
    version: FlStudioVersion,
    executable: PathBuf,
}

#[cfg(windows)]
fn detected_fl_studio_installations() -> Vec<DetectedFlStudio> {
    use std::collections::BTreeMap;

    let mut by_path = BTreeMap::new();
    for (display_name, display_version, install_location, display_icon) in
        registry_fl_studio_entries()
    {
        let label = fl_studio_version_label(&display_name, display_version.as_deref());
        if let Some(executable) =
            executable_from_registry_paths(install_location.as_deref(), display_icon.as_deref())
        {
            add_detected_fl_studio(&mut by_path, executable, label);
        }
    }

    for root in image_line_roots() {
        let Ok(entries) = std::fs::read_dir(root.join("Image-Line")) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if !kind.is_dir() {
                continue;
            }
            let folder_name = entry.file_name().to_string_lossy().into_owned();
            if !is_fl_studio_install_name(&folder_name) {
                continue;
            }
            if let Some(executable) = fl_studio_executable_in_directory(&entry.path()) {
                add_detected_fl_studio(&mut by_path, executable, folder_name);
            }
        }
    }

    let mut versions = by_path.into_values().collect::<Vec<_>>();
    versions.sort_by(|left, right| {
        fl_studio_label_sort_key(&right.version.name)
            .cmp(&fl_studio_label_sort_key(&left.version.name))
            .then_with(|| left.version.name.cmp(&right.version.name))
            .then_with(|| left.version.id.cmp(&right.version.id))
    });
    versions.truncate(64);
    versions
}

#[cfg(windows)]
fn installed_fl_studio_versions() -> Vec<FlStudioVersion> {
    detected_fl_studio_installations()
        .into_iter()
        .map(|installed| installed.version)
        .collect()
}

#[cfg(not(windows))]
fn installed_fl_studio_versions() -> Vec<FlStudioVersion> {
    Vec::new()
}

#[cfg(windows)]
fn add_detected_fl_studio(
    by_path: &mut std::collections::BTreeMap<String, DetectedFlStudio>,
    executable: PathBuf,
    name: String,
) {
    if !is_resident_fl_studio_executable(&executable) {
        return;
    }
    let executable = std::fs::canonicalize(&executable).unwrap_or(executable);
    let path_key = executable
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('/', "\\")
        .to_lowercase();
    let candidate = DetectedFlStudio {
        version: FlStudioVersion {
            id: fl_studio_version_id(&executable),
            name: safe_fl_studio_label(&name),
        },
        executable,
    };
    match by_path.get(&path_key) {
        Some(existing) if existing.version.name.len() >= candidate.version.name.len() => {}
        _ => {
            by_path.insert(path_key, candidate);
        }
    }
}

#[cfg(windows)]
fn is_fl_studio_install_name(value: &str) -> bool {
    let value = value.trim();
    let prefix_length = "fl studio".len();
    let Some(suffix) = value.get(prefix_length..) else {
        return false;
    };
    value
        .get(..prefix_length)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("fl studio"))
        && (suffix.trim().is_empty()
            || suffix
                .trim_start()
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_digit()))
}

#[cfg(windows)]
fn safe_fl_studio_label(value: &str) -> String {
    let label = value
        .chars()
        .filter(|character| !character.is_control())
        .take(120)
        .collect::<String>()
        .trim()
        .to_owned();
    if label.is_empty() {
        "FL Studio".to_owned()
    } else {
        label
    }
}

#[cfg(windows)]
fn fl_studio_version_label(display_name: &str, display_version: Option<&str>) -> String {
    let display_name = safe_fl_studio_label(display_name);
    match display_version
        .map(str::trim)
        .filter(|version| !version.is_empty())
    {
        Some(version) if !display_name.contains(version) => {
            format!("{display_name} ({})", safe_fl_studio_label(version))
        }
        _ => display_name,
    }
}

#[cfg(windows)]
fn fl_studio_label_sort_key(label: &str) -> u64 {
    let digits = label
        .trim_start_matches("FL Studio")
        .trim_start()
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .collect::<String>();
    digits.parse().unwrap_or(0)
}

#[cfg(windows)]
fn fl_studio_version_id(executable: &Path) -> String {
    let normalized = executable
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('/', "\\")
        .to_lowercase();
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for unit in normalized.encode_utf16() {
        for byte in unit.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    format!("fls-{hash:016x}")
}

#[cfg(windows)]
fn is_resident_fl_studio_executable(path: &Path) -> bool {
    use std::os::windows::fs::MetadataExt;

    let is_expected_name = path.file_name().is_some_and(|name| {
        name.to_string_lossy().eq_ignore_ascii_case("FL64.exe")
            || name.to_string_lossy().eq_ignore_ascii_case("FL.exe")
    });
    if !is_local_drive_path(path) || !is_expected_name {
        return false;
    }
    for component in path.ancestors() {
        let Ok(metadata) = std::fs::symlink_metadata(component) else {
            return false;
        };
        if metadata.file_attributes() & 0x400 != 0 {
            return false;
        }
    }
    std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.is_file())
}

#[cfg(windows)]
fn fl_studio_executable_in_directory(directory: &Path) -> Option<PathBuf> {
    ["FL64.exe", "FL.exe"]
        .into_iter()
        .map(|name| directory.join(name))
        .find(|path| is_resident_fl_studio_executable(path))
}

#[cfg(windows)]
fn executable_from_registry_paths(
    install_location: Option<&str>,
    display_icon: Option<&str>,
) -> Option<PathBuf> {
    if let Some(install_location) = install_location.filter(|value| !value.trim().is_empty()) {
        let path = PathBuf::from(expand_registry_environment(
            install_location.trim().trim_matches('"'),
        ));
        if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
            && is_resident_fl_studio_executable(&path)
        {
            return Some(path);
        }
        if let Some(executable) = fl_studio_executable_in_directory(&path) {
            return Some(executable);
        }
    }

    let icon = display_icon?;
    let icon_path = registry_icon_path(icon)?;
    if icon_path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        && is_resident_fl_studio_executable(&icon_path)
    {
        return Some(icon_path);
    }
    let mut directory = if icon_path.is_dir() {
        Some(icon_path.as_path())
    } else {
        icon_path.parent()
    };
    for _ in 0..8 {
        let current = directory?;
        if let Some(executable) = fl_studio_executable_in_directory(current) {
            return Some(executable);
        }
        directory = current.parent();
    }
    None
}

#[cfg(windows)]
fn registry_icon_path(value: &str) -> Option<PathBuf> {
    let value = value.trim();
    let path = if let Some(quoted) = value.strip_prefix('"') {
        &quoted[..quoted.find('"')?]
    } else {
        value.split(',').next()?.trim()
    };
    let path = expand_registry_environment(path);
    let path = PathBuf::from(path);
    is_local_drive_path(&path).then_some(path)
}

#[cfg(windows)]
fn image_line_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for name in ["ProgramFiles", "ProgramFiles(x86)", "ProgramData"] {
        if let Some(path) = std::env::var_os(name).filter(|path| !path.is_empty()) {
            let path = PathBuf::from(path);
            if is_local_drive_path(&path) {
                roots.push(path);
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|path| !path.is_empty()) {
        let local = PathBuf::from(local);
        if is_local_drive_path(&local) {
            let programs = local.join("Programs");
            if is_local_drive_path(&programs) {
                roots.push(programs);
            }
            roots.push(local);
        }
    }
    roots.sort();
    roots.dedup();
    roots
}

#[cfg(windows)]
fn expand_registry_environment(value: &str) -> String {
    let mut result = String::new();
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        result.push_str(&rest[..start]);
        let after_start = &rest[start + 1..];
        let Some(end) = after_start.find('%') else {
            result.push_str(&rest[start..]);
            return result;
        };
        let variable = &after_start[..end];
        if let Some(value) = std::env::var_os(variable) {
            result.push_str(&value.to_string_lossy());
        } else {
            result.push('%');
            result.push_str(variable);
            result.push('%');
        }
        rest = &after_start[end + 1..];
    }
    result.push_str(rest);
    result
}

#[cfg(windows)]
type RegistryFlStudioEntry = (String, Option<String>, Option<String>, Option<String>);

#[cfg(windows)]
fn registry_fl_studio_entries() -> Vec<RegistryFlStudioEntry> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS};
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
        REG_EXPAND_SZ, REG_SZ, RRF_NOEXPAND, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ, RegCloseKey,
        RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, RegQueryInfoKeyW,
    };

    struct RegistryKey(HKEY);
    impl Drop for RegistryKey {
        fn drop(&mut self) {
            // SAFETY: This handle was returned by RegOpenKeyExW and is owned here.
            unsafe { RegCloseKey(self.0) };
        }
    }

    fn wide_null(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn open_key(parent: HKEY, path: &str, view: u32) -> Option<RegistryKey> {
        let path = wide_null(path);
        let mut handle = null_mut();
        // SAFETY: The subkey is NUL-terminated and the output handle is writable.
        let status =
            unsafe { RegOpenKeyExW(parent, path.as_ptr(), 0, KEY_READ | view, &mut handle) };
        (status == ERROR_SUCCESS).then_some(RegistryKey(handle))
    }

    fn read_string(key: HKEY, name: &str) -> Option<String> {
        let name = wide_null(name);
        let flags = RRF_NOEXPAND | RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ;
        let mut byte_count = 0_u32;
        // SAFETY: This first call asks Windows for the required value size only.
        let status = unsafe {
            RegGetValueW(
                key,
                null(),
                name.as_ptr(),
                flags,
                null_mut(),
                null_mut(),
                &mut byte_count,
            )
        };
        if status != ERROR_MORE_DATA && status != ERROR_SUCCESS {
            return None;
        }
        if byte_count == 0 || byte_count > 65_536 {
            return None;
        }
        let mut buffer = vec![0_u16; (byte_count as usize).div_ceil(2)];
        let mut actual_bytes = byte_count;
        let mut value_type = 0;
        // SAFETY: The initialized buffer is at least the size reported above.
        let status = unsafe {
            RegGetValueW(
                key,
                null(),
                name.as_ptr(),
                flags,
                &mut value_type,
                buffer.as_mut_ptr().cast(),
                &mut actual_bytes,
            )
        };
        if status != ERROR_SUCCESS || !matches!(value_type, REG_SZ | REG_EXPAND_SZ) {
            return None;
        }
        let wide_length = (actual_bytes as usize / 2).min(buffer.len());
        let value = String::from_utf16_lossy(&buffer[..wide_length])
            .trim_end_matches('\0')
            .to_owned();
        Some(if value_type == REG_EXPAND_SZ {
            expand_registry_environment(&value)
        } else {
            value
        })
    }

    let mut entries = Vec::new();
    for root in [HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER] {
        for view in [KEY_WOW64_64KEY, KEY_WOW64_32KEY] {
            let Some(uninstall) = open_key(
                root,
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
                view,
            ) else {
                continue;
            };
            let mut subkey_count = 0_u32;
            // SAFETY: All unused outputs are null; subkey_count is writable.
            let status = unsafe {
                RegQueryInfoKeyW(
                    uninstall.0,
                    null_mut(),
                    null_mut(),
                    null(),
                    &mut subkey_count,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };
            if status != ERROR_SUCCESS {
                continue;
            }
            for index in 0..subkey_count.min(4096) {
                let mut name = vec![0_u16; 32_768];
                let mut name_length = name.len() as u32;
                // SAFETY: The key name buffer is writable and its capacity is supplied.
                let status = unsafe {
                    RegEnumKeyExW(
                        uninstall.0,
                        index,
                        name.as_mut_ptr(),
                        &mut name_length,
                        null(),
                        null_mut(),
                        null_mut(),
                        null_mut(),
                    )
                };
                if status != ERROR_SUCCESS {
                    continue;
                }
                let subkey_name = String::from_utf16_lossy(&name[..name_length as usize]);
                let Some(subkey) = open_key(uninstall.0, &subkey_name, view) else {
                    continue;
                };
                let Some(display_name) = read_string(subkey.0, "DisplayName") else {
                    continue;
                };
                if !is_fl_studio_install_name(&display_name) {
                    continue;
                }
                entries.push((
                    display_name,
                    read_string(subkey.0, "DisplayVersion"),
                    read_string(subkey.0, "InstallLocation"),
                    read_string(subkey.0, "DisplayIcon"),
                ));
            }
        }
    }
    entries
}

#[cfg(windows)]
fn fl_studio_launch(exe: &Path, file: &Path) -> (PathBuf, Vec<PathBuf>) {
    (exe.to_path_buf(), vec![file.to_path_buf()])
}

#[cfg(windows)]
fn explorer_reveal_launch(file: &Path) -> (PathBuf, std::ffi::OsString) {
    // Explorer expects `/select,"<path>"`. Passing `/select,<path>` through
    // Rust's normal argument encoder makes it quote the whole token when the
    // path contains spaces (`"/select,C:\My Music\song.flp"`), so Explorer
    // misses the switch and opens its default folder (Documents).
    let mut arg = std::ffi::OsString::from("/select,\"");
    arg.push(file.as_os_str());
    arg.push("\"");
    (windows_root().join("explorer.exe"), arg)
}

#[cfg(windows)]
impl OsLauncher for SystemLauncher {
    fn open_in_fl_studio(&self, file: &Path, version_id: Option<&str>) -> Result<(), AppError> {
        let exe = match version_id {
            Some(version_id) => detected_fl_studio_installations()
                .into_iter()
                .find(|version| version.version.id == version_id)
                .map(|version| version.executable)
                .ok_or_else(|| {
                    AppError::new(ErrorCode::Unavailable, DiagnosticCode::OsOpenFailed)
                })?,
            None => fl_studio_executable().ok_or_else(|| {
                AppError::new(
                    ErrorCode::Unsupported,
                    DiagnosticCode::FlStudioAssociationMissing,
                )
            })?,
        };
        let (program, args) = fl_studio_launch(&exe, file);
        spawn_fixed(&program, args)
    }

    fn reveal_in_explorer(&self, file: &Path) -> Result<(), AppError> {
        let (program, arg) = explorer_reveal_launch(file);
        spawn_fixed_raw(&program, &arg)
    }
}

#[cfg(not(windows))]
impl OsLauncher for SystemLauncher {
    fn open_in_fl_studio(&self, _file: &Path, _version_id: Option<&str>) -> Result<(), AppError> {
        Err(AppError::new(
            ErrorCode::Unsupported,
            DiagnosticCode::OpenActionUnsupportedPlatform,
        ))
    }

    fn reveal_in_explorer(&self, _file: &Path) -> Result<(), AppError> {
        Err(AppError::new(
            ErrorCode::Unsupported,
            DiagnosticCode::OpenActionUnsupportedPlatform,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use fruitboard_storage::{Database, EncodedIdentity, LibraryQuery, ScanKind, ScanObservation};
    use serde_json::json;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_FIXTURE: AtomicU64 = AtomicU64::new(1);

    #[derive(Default)]
    struct RecordingLauncher {
        calls: Mutex<Vec<(&'static str, PathBuf)>>,
        selected_version_ids: Mutex<Vec<Option<String>>>,
        fail_with: Option<AppError>,
    }

    impl RecordingLauncher {
        fn failing(error: AppError) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                selected_version_ids: Mutex::new(Vec::new()),
                fail_with: Some(error),
            }
        }
        fn calls(&self) -> Vec<(&'static str, PathBuf)> {
            self.calls.lock().unwrap().clone()
        }

        fn selected_version_ids(&self) -> Vec<Option<String>> {
            self.selected_version_ids.lock().unwrap().clone()
        }
    }

    impl OsLauncher for RecordingLauncher {
        fn open_in_fl_studio(&self, file: &Path, version_id: Option<&str>) -> Result<(), AppError> {
            self.selected_version_ids
                .lock()
                .unwrap()
                .push(version_id.map(str::to_owned));
            self.calls
                .lock()
                .unwrap()
                .push(("flStudio", file.to_path_buf()));
            match &self.fail_with {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }

        fn reveal_in_explorer(&self, file: &Path) -> Result<(), AppError> {
            self.calls
                .lock()
                .unwrap()
                .push(("containingFolder", file.to_path_buf()));
            match &self.fail_with {
                Some(error) => Err(error.clone()),
                None => Ok(()),
            }
        }
    }

    fn test_runtime() -> (CommandRuntime, Arc<RecordingLogSink>) {
        let logs = Arc::new(RecordingLogSink::default());
        let log_sink: Arc<dyn crate::foundation::LogSink> = logs.clone();
        (
            CommandRuntime::new(
                Arc::new(FakeClock::new(100)),
                Arc::new(FakeIdGenerator::new(1)),
                log_sink,
            ),
            logs,
        )
    }

    struct Fixture {
        base: PathBuf,
        database: Arc<Mutex<Database>>,
        root_id: String,
        location_id: String,
        byte_size: u64,
        modified_at: String,
        file: PathBuf,
        root: PathBuf,
        bytes: Vec<u8>,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[cfg(windows)]
    fn file_identity(path: &Path) -> (u64, u128) {
        use std::os::windows::fs::OpenOptionsExt;
        use std::os::windows::io::AsRawHandle;
        #[repr(C)]
        struct Id {
            volume: u64,
            bytes: [u8; 16],
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetFileInformationByHandleEx(
                handle: *mut std::ffi::c_void,
                class: u32,
                data: *mut std::ffi::c_void,
                size: u32,
            ) -> i32;
        }
        let file = fs::OpenOptions::new()
            .access_mode(0x80 | 0x100000)
            .share_mode(7)
            .custom_flags(0x200000)
            .open(path)
            .unwrap();
        let mut id = Id {
            volume: 0,
            bytes: [0; 16],
        };
        assert_ne!(
            unsafe {
                GetFileInformationByHandleEx(
                    file.as_raw_handle(),
                    18,
                    (&mut id as *mut Id).cast(),
                    std::mem::size_of::<Id>() as u32,
                )
            },
            0
        );
        (id.volume, u128::from_le_bytes(id.bytes))
    }

    fn fixture() -> Fixture {
        let sequence = NEXT_FIXTURE.fetch_add(1, Ordering::SeqCst);
        let base = std::env::temp_dir().join(format!(
            "fruitboard-open-actions-{}-{sequence}",
            std::process::id()
        ));
        fs::create_dir(&base).unwrap();
        let canonical = fs::canonicalize(&base).unwrap();
        let base = PathBuf::from(
            canonical
                .to_string_lossy()
                .strip_prefix(r"\\?\")
                .unwrap_or(&canonical.to_string_lossy())
                .to_owned(),
        );
        let root = base.join("projects");
        fs::create_dir(&root).unwrap();
        let nested = root.join("Albums");
        fs::create_dir(&nested).unwrap();
        let bytes = b"synthetic flp bytes for open-action tests".to_vec();
        let file = nested.join("project.flp");
        fs::write(&file, &bytes).unwrap();
        let metadata = fs::metadata(&file).unwrap();
        let modified_ns = i64::try_from(
            metadata
                .modified()
                .unwrap()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        )
        .unwrap();
        #[cfg(windows)]
        let identity = file_identity(&file);
        #[cfg(not(windows))]
        let identity = (7, 3);
        let app_data = base.join("app-data");
        let mut db = Database::open(&app_data).unwrap();
        let scan_root = db
            .add_scan_root("Projects", root.to_str().unwrap())
            .unwrap();
        let session = db.start_scan_session(1).unwrap();
        db.enqueue_scan(&scan_root.id, ScanKind::Manual, 2).unwrap();
        let scan = db.lease_next_scan(&session.id, 3, 1000).unwrap().unwrap();
        db.stage_scan_observations(
            &scan.run.id,
            &session.id,
            &scan.run.lease_token,
            4,
            &[ScanObservation {
                locator_key: "v1:i:albums/i:project.flp".into(),
                relative_path: r"Albums\project.flp".into(),
                byte_size: bytes.len() as u64,
                modified_at_ns: i128::from(modified_ns),
                identity: Some(EncodedIdentity {
                    volume_serial: identity.0.to_string(),
                    file_id: identity.1.to_string(),
                }),
            }],
        )
        .unwrap();
        db.publish_scan_run(&scan.run.id, &session.id, &scan.run.lease_token, 5)
            .unwrap();
        let location = db
            .query_library(&LibraryQuery {
                scan_root_id: scan_root.id.clone(),
                page_size: 10,
                cursor: None,
                snapshot: None,
            })
            .unwrap()
            .locations
            .remove(0);
        Fixture {
            modified_at: crate::foundation::scan_console::unix_ns_to_rfc3339(
                location.modified_at_ns,
            ),
            byte_size: location.byte_size,
            base,
            database: Arc::new(Mutex::new(db)),
            root_id: scan_root.id,
            location_id: location.id,
            file,
            root,
            bytes,
        }
    }

    impl Fixture {
        fn request(&self) -> Option<Value> {
            Some(json!({
                "schemaVersion": 1,
                "rootId": self.root_id,
                "locationId": self.location_id,
                "expectedByteSize": self.byte_size.to_string(),
                "expectedModifiedAt": self.modified_at,
            }))
        }
    }

    #[test]
    fn unknown_project_identity_is_typed_not_found_and_never_launches() {
        let fx = fixture();
        let (runtime, _) = test_runtime();
        let launcher = RecordingLauncher::default();
        let request = Some(json!({
            "schemaVersion": 1,
            "rootId": "unknown-root",
            "locationId": "unknown-location",
            "expectedByteSize": "1024",
            "expectedModifiedAt": "2026-01-02T00:00:00Z",
        }));
        for result in [
            serde_json::to_value(handle_open_in_fl_studio(
                &runtime,
                &fx.database,
                request.clone(),
                &launcher,
            ))
            .unwrap(),
            serde_json::to_value(handle_open_containing_folder(
                &runtime,
                &fx.database,
                request,
                &launcher,
            ))
            .unwrap(),
        ] {
            assert_eq!(result["status"], "error");
            assert_eq!(result["error"]["code"], "not_found");
            assert!(!result.to_string().contains("projects"));
        }
        assert!(launcher.calls().is_empty());
    }

    #[test]
    fn malformed_requests_are_rejected_before_any_resolution_or_launch() {
        let fx = fixture();
        let launcher = RecordingLauncher::default();
        let valid = fx.request().unwrap();
        let mut malformed = vec![None, Some(Value::Null), Some(json!({ "schemaVersion": 1 }))];
        for (key, value) in [
            ("path", json!("C:\\Private\\project.flp")),
            ("schemaVersion", json!(2)),
            ("rootId", json!("")),
            ("rootId", json!("C:\\Private\\root")),
            ("rootId", json!("root\tid")),
            ("rootId", json!("root\0id")),
            ("rootId", json!("root id")),
            ("locationId", json!("")),
            ("locationId", json!("location\nid")),
            ("locationId", json!("a".repeat(129))),
            ("expectedByteSize", json!("01")),
            ("expectedByteSize", json!(1024)),
            ("expectedModifiedAt", json!("")),
            ("expectedModifiedAt", json!("2026-01-02T00:00:00Z\0")),
            ("expectedModifiedAt", json!("2026-01-02T00:00:00Z ")),
            ("program", json!("evil.exe")),
            ("versionId", json!("C:\\Program Files\\FL64.exe")),
        ] {
            let mut request = valid.clone();
            request[key] = value;
            malformed.push(Some(request));
        }
        for request in malformed {
            let (runtime, _) = test_runtime();
            let result = serde_json::to_value(handle_open_in_fl_studio(
                &runtime,
                &fx.database,
                request,
                &launcher,
            ))
            .unwrap();
            assert_eq!(result["error"]["code"], "invalid_request");
            assert!(!result.to_string().contains("Private"));
        }
        assert!(launcher.calls().is_empty());
    }

    #[test]
    fn selected_fl_studio_version_is_remembered_and_forwarded_to_the_launcher() {
        let fx = fixture();
        let (runtime, _) = test_runtime();
        let launcher = RecordingLauncher::default();
        let version_id = "fls-0123456789abcdef";
        let mut request = fx.request().unwrap();
        request["versionId"] = json!(version_id);
        let result = serde_json::to_value(handle_open_in_fl_studio(
            &runtime,
            &fx.database,
            Some(request),
            &launcher,
        ))
        .unwrap();

        assert_eq!(result["status"], "ok");
        assert_eq!(
            launcher.selected_version_ids(),
            vec![Some(version_id.to_owned())]
        );
        assert_eq!(
            fx.database
                .lock()
                .unwrap()
                .last_fl_studio_install_id()
                .unwrap()
                .as_deref(),
            Some(version_id)
        );
        assert!(
            !result
                .to_string()
                .contains(&fx.file.to_string_lossy().to_string())
        );
    }

    #[test]
    fn fl_studio_version_list_is_a_read_only_display_projection() {
        let fx = fixture();
        let (runtime, _) = test_runtime();
        let result = serde_json::to_value(handle_get_fl_studio_versions(
            &runtime,
            &fx.database,
            Some(json!({ "schemaVersion": 1 })),
        ))
        .unwrap();

        assert_eq!(result["status"], "ok");
        assert!(result["data"]["versions"].is_array());
        assert_eq!(result["data"]["lastSelectedVersionId"], Value::Null);
        assert!(!result.to_string().contains("executable"));
        assert!(!result.to_string().contains("path"));
    }

    #[test]
    fn opens_in_fl_studio_and_reveals_folder_with_only_the_resolved_path() {
        let fx = fixture();
        let launcher = RecordingLauncher::default();

        let (runtime, logs) = test_runtime();
        let result = serde_json::to_value(handle_open_in_fl_studio(
            &runtime,
            &fx.database,
            fx.request(),
            &launcher,
        ))
        .unwrap();
        assert_eq!(result["status"], "ok");
        assert_eq!(result["data"]["action"], "flStudio");
        assert_eq!(logs.events()[0].operation, "open_in_fl_studio");

        let (runtime, logs) = test_runtime();
        let result = serde_json::to_value(handle_open_containing_folder(
            &runtime,
            &fx.database,
            fx.request(),
            &launcher,
        ))
        .unwrap();
        assert_eq!(result["data"]["action"], "containingFolder");
        assert_eq!(logs.events()[0].operation, "open_containing_folder");

        assert_eq!(
            launcher.calls(),
            vec![
                ("flStudio", fx.file.clone()),
                ("containingFolder", fx.file.clone()),
            ]
        );
        // Opening is read-only for Fruitboard: the bytes are untouched.
        assert_eq!(fs::read(&fx.file).unwrap(), fx.bytes);
    }

    #[test]
    fn missing_file_is_typed_not_found_and_the_record_stays_in_the_database() {
        let fx = fixture();
        fs::remove_file(&fx.file).unwrap();
        let (runtime, _) = test_runtime();
        let launcher = RecordingLauncher::default();
        let result = serde_json::to_value(handle_open_in_fl_studio(
            &runtime,
            &fx.database,
            fx.request(),
            &launcher,
        ))
        .unwrap();
        assert_eq!(result["error"]["code"], "not_found");
        assert!(launcher.calls().is_empty());
        // The database row is untouched: still resolvable, never deleted.
        let db = fx.database.lock().unwrap();
        assert!(
            db.capture_metadata_input(&fx.root_id, &fx.location_id)
                .is_ok()
        );
        assert!(!result.to_string().contains("project.flp"));
    }

    #[test]
    fn fingerprint_mismatch_is_a_typed_conflict_and_never_launches() {
        let fx = fixture();
        let mut request = fx.request().unwrap();
        request["expectedByteSize"] = json!((fx.byte_size + 1).to_string());
        let (runtime, _) = test_runtime();
        let launcher = RecordingLauncher::default();
        let result = serde_json::to_value(handle_open_containing_folder(
            &runtime,
            &fx.database,
            Some(request),
            &launcher,
        ))
        .unwrap();
        assert_eq!(result["error"]["code"], "conflict");
        assert!(launcher.calls().is_empty());
    }

    #[test]
    fn launcher_failures_keep_their_typed_envelope() {
        let fx = fixture();
        let remembered_version_id = "fls-0123456789abcdef";
        let failed_version_id = "fls-1123456789abcdef";
        fx.database
            .lock()
            .unwrap()
            .set_last_fl_studio_install_id(remembered_version_id)
            .unwrap();
        let launcher = RecordingLauncher::failing(AppError::new(
            ErrorCode::Unsupported,
            DiagnosticCode::FlStudioAssociationMissing,
        ));
        let (runtime, _) = test_runtime();
        let mut request = fx.request().unwrap();
        request["versionId"] = json!(failed_version_id);
        let result = serde_json::to_value(handle_open_in_fl_studio(
            &runtime,
            &fx.database,
            Some(request),
            &launcher,
        ))
        .unwrap();
        assert_eq!(result["error"]["code"], "unsupported");
        assert_eq!(launcher.calls().len(), 1);
        assert_eq!(
            fx.database
                .lock()
                .unwrap()
                .last_fl_studio_install_id()
                .unwrap()
                .as_deref(),
            Some(remembered_version_id)
        );
    }

    #[test]
    fn validation_refuses_outside_root_changed_and_missing_files() {
        let fx = fixture();
        let metadata = fs::metadata(&fx.file).unwrap();
        let modified_ns = i64::try_from(
            metadata
                .modified()
                .unwrap()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        )
        .unwrap();
        // Happy path inside the root.
        assert!(validate_project_file(&fx.file, &fx.root, fx.byte_size, modified_ns).is_ok());

        // Size and mtime fences fail closed as a typed conflict.
        for (size, modified) in [
            (fx.byte_size + 1, modified_ns),
            (fx.byte_size, modified_ns + 1),
        ] {
            let error = validate_project_file(&fx.file, &fx.root, size, modified)
                .expect_err("changed fingerprint must be refused");
            assert_eq!(error.user().code, ErrorCode::Conflict);
        }

        // A file outside the authorized root is refused outright.
        let outside = fx.base.join("outside.flp");
        fs::write(&outside, &fx.bytes).unwrap();
        let error = validate_project_file(&outside, &fx.root, fx.byte_size, modified_ns)
            .expect_err("outside-root path must be refused");
        assert_eq!(error.user().code, ErrorCode::AccessDenied);

        // A missing file is a typed not-found, distinct from refusal.
        let error = validate_project_file(
            &fx.root.join("absent.flp"),
            &fx.root,
            fx.byte_size,
            modified_ns,
        )
        .expect_err("missing file must be refused");
        assert_eq!(error.user().code, ErrorCode::NotFound);
        assert_eq!(
            error.diagnostic().diagnostic_code,
            DiagnosticCode::ProjectFileMissing
        );
    }

    #[cfg(windows)]
    #[test]
    fn validation_refuses_symlinked_project_files() {
        let fx = fixture();
        let link = fx.root.join("linked.flp");
        // Some Windows runners deny symlink creation; absent that privilege
        // the refusal path cannot be exercised there.
        if std::os::windows::fs::symlink_file(&fx.file, &link).is_err() {
            return;
        }
        let metadata = fs::metadata(&fx.file).unwrap();
        let modified_ns = i64::try_from(
            metadata
                .modified()
                .unwrap()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        )
        .unwrap();
        let error = validate_project_file(&link, &fx.root, fx.byte_size, modified_ns)
            .expect_err("symlinked leaf must be refused");
        assert_eq!(error.user().code, ErrorCode::AccessDenied);
    }

    #[cfg(windows)]
    #[test]
    fn registry_values_and_open_commands_parse_strictly() {
        let output = "HKEY_CLASSES_ROOT\\.flp\r\n    (Default)    REG_SZ    FL64.flp.26\r\n\r\n";
        assert_eq!(reg_default_value(output).as_deref(), Some("FL64.flp.26"));
        assert_eq!(reg_default_value("no value here"), None);
        assert_eq!(reg_default_value("    (Default)    REG_SZ    "), None);

        assert!(valid_progid("FL64.flp.26"));
        for invalid in ["", "FL Studio", "..\\evil", "a/b", "x".repeat(129).as_str()] {
            assert!(!valid_progid(invalid), "{invalid:?}");
        }

        assert!(is_fl_studio_install_name("FL Studio 2026"));
        assert!(is_fl_studio_install_name("FL Studio"));
        assert!(!is_fl_studio_install_name("FL Studio ASIO"));
        assert!(!is_fl_studio_install_name("Image-Line FL Studio 2026"));
        assert_eq!(
            registry_icon_path(
                r#""C:\Program Files\Image-Line\FL Studio 2026\Data\System\icon.ico",0"#
            ),
            Some(PathBuf::from(
                r"C:\Program Files\Image-Line\FL Studio 2026\Data\System\icon.ico"
            ))
        );
        for non_local in [
            r"\\server\share\icon.ico,0",
            r#""\\?\C:\Tools\icon.ico",0"#,
            r#""C:\Tools\..\icon.ico",0"#,
            r#""C:/Tools/icon.ico",0"#,
        ] {
            assert_eq!(registry_icon_path(non_local), None, "{non_local:?}");
        }

        let quoted = parse_open_command(
            r#""C:\Program Files (x86)\Image-Line\FL Studio 2026\FL64.exe" "%1""#,
        )
        .expect("registered quoted command should parse");
        assert_eq!(
            quoted,
            PathBuf::from(r"C:\Program Files (x86)\Image-Line\FL Studio 2026\FL64.exe")
        );
        assert_eq!(
            parse_open_command(r"C:\Tools\FL64.exe %1").unwrap(),
            PathBuf::from(r"C:\Tools\FL64.exe")
        );
        for invalid in [
            "",
            r#""C:\Tools\FL64.exe""#,
            r#""C:\Tools\FL64.exe" "%1" --flag"#,
            r#""C:\Tools\FL64.exe" "%1" "%2""#,
            r#"FL64.exe "%1""#,
            r#""C:\Tools\FL64.txt" "%1""#,
            r#""C:\Tools\FL64.exe" /dde"#,
            r#""\\server\share\FL64.exe" "%1""#,
            r#"\\server\share\FL64.exe %1"#,
            r#""\\?\C:\Tools\FL64.exe" "%1""#,
            r#""\\.\C:\Tools\FL64.exe" "%1""#,
            r#""C:\Tools\..\FL64.exe" "%1""#,
            r#""C:/Tools/FL64.exe" "%1""#,
        ] {
            assert_eq!(parse_open_command(invalid), None, "{invalid:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn registry_default_value_reads_and_expands_expand_sz_and_ignores_embedded_type_text() {
        let system_root = std::env::var("SystemRoot").expect("SystemRoot on Windows");
        let expected = format!(r"{system_root}\System32\FL64.exe");
        let expand_sz_output = "HKEY_CLASSES_ROOT\\.flp\r\n    (Default)    REG_EXPAND_SZ    %SystemRoot%\\System32\\FL64.exe\r\n";
        assert_eq!(
            reg_default_value(expand_sz_output).as_deref(),
            Some(expected.as_str())
        );
        assert_eq!(
            reg_default_value(r"    (Default)    REG_EXPAND_SZ    C:\Tools\REG_SZ\FL64.exe")
                .as_deref(),
            Some(r"C:\Tools\REG_SZ\FL64.exe")
        );
        assert_eq!(
            reg_default_value(r"    (Default)    REG_SZ    C:\Tools\REG_SZ\FL64.exe").as_deref(),
            Some(r"C:\Tools\REG_SZ\FL64.exe")
        );
        assert_eq!(
            reg_default_value(
                r"    (Default)    REG_EXPAND_SZ    %FRUITBOARD_MISSING_ENV_TEST%\FL64.exe"
            )
            .as_deref(),
            Some(r"%FRUITBOARD_MISSING_ENV_TEST%\FL64.exe")
        );
    }

    #[cfg(windows)]
    #[test]
    fn installed_fl_studio_detection_is_read_only_and_returns_safe_identifiers() {
        let versions = installed_fl_studio_versions();
        let mut ids = std::collections::BTreeSet::new();
        for version in versions {
            assert!(valid_fl_studio_version_id(&version.id));
            assert!(ids.insert(version.id));
            assert!(!version.name.is_empty());
            assert!(!version.name.contains('\\'));
            assert!(!version.name.contains('/'));
        }
    }

    #[cfg(windows)]
    #[test]
    fn launch_commands_are_fixed_programs_with_a_single_path_argument() {
        let exe = PathBuf::from(r"C:\Program Files\Image-Line\FL64.exe");
        let file = PathBuf::from(r"C:\Music\proj ect.flp");
        let (program, args) = fl_studio_launch(&exe, &file);
        assert_eq!(program, exe);
        assert_eq!(args, vec![file.clone()]);

        let (program, arg) = explorer_reveal_launch(&file);
        assert_eq!(program, windows_root().join("explorer.exe"));
        assert_eq!(
            arg,
            std::ffi::OsString::from(r#"/select,"C:\Music\proj ect.flp""#)
        );
    }

    #[cfg(windows)]
    #[test]
    fn explorer_reveal_keeps_the_select_switch_outside_the_path_quotes() {
        for (path, expected) in [
            (
                r"C:\Music\Afterglow Demo\Afterglow Demo.flp",
                r#"/select,"C:\Music\Afterglow Demo\Afterglow Demo.flp""#,
            ),
            (r"C:\Music\project.flp", r#"/select,"C:\Music\project.flp""#),
        ] {
            let (program, arg) = explorer_reveal_launch(Path::new(path));
            assert_eq!(program, windows_root().join("explorer.exe"));
            assert_eq!(arg, std::ffi::OsString::from(expected));
            // The switch itself must stay unquoted; only the path is quoted.
            assert!(arg.to_string_lossy().starts_with("/select,\""));
            assert!(arg.to_string_lossy().ends_with('"'));
        }
    }
}
