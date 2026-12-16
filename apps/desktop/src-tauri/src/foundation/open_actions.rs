//! Explicit OS open actions for one current Library project.
//!
//! The renderer sends only the Library identity (root/location IDs plus the
//! displayed byte-size/modified-at fingerprint), never a path. Native code
//! resolves the stored source in the database, revalidates it on held
//! read-only handles inside its authorized scan root, and only then starts a
//! fixed OS program with the validated path as its single argument. No shell
//! string is ever built, no FLP byte is read or written by Fruitboard, and a
//! missing file stays a reversible database state: nothing is deleted or
//! hidden here.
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
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OpenActionResult {
    action: &'static str,
}

/// Fixed-program OS launches. Implementations receive only the validated
/// stored path; they never accept paths, flags, or shell text from callers.
pub(crate) trait OsLauncher: Send + Sync {
    fn open_in_fl_studio(&self, file: &Path) -> Result<(), AppError>;
    fn reveal_in_explorer(&self, file: &Path) -> Result<(), AppError>;
}

/// Production launcher: FL Studio is discovered from the Windows `.flp`
/// association at runtime (no invented install path), and the containing
/// folder is revealed with Explorer's `/select` switch.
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
        launcher.open_in_fl_studio(&path)?;
        Ok(OpenActionResult { action: "flStudio" })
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

fn decode(request: Option<Value>) -> Result<Request, AppError> {
    let request: Request = decode_request(request)?;
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || request.root_id.is_empty()
        || request.root_id.len() > 128
        || request.location_id.is_empty()
        || request.location_id.len() > 128
        || request
            .expected_byte_size
            .parse::<u64>()
            .ok()
            .is_none_or(|v| v.to_string() != request.expected_byte_size)
        || request.expected_modified_at.is_empty()
        || request.expected_modified_at.len() > 40
    {
        return Err(invalid_request());
    }
    Ok(request)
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

#[cfg(windows)]
fn windows_root() -> PathBuf {
    std::env::var_os("SystemRoot")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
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

/// Parse the default (`REG_SZ`) value out of `reg.exe query /ve` output. The
/// type token is not localized; only a non-empty value on that line is read.
#[cfg(windows)]
fn reg_default_value(output: &str) -> Option<String> {
    for line in output.lines() {
        if let Some(index) = line.find("REG_SZ") {
            let value = line[index + "REG_SZ".len()..].trim();
            if !value.is_empty() {
                return Some(value.to_owned());
            }
        }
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
    path.is_absolute().then(|| path.to_path_buf())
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
    fn open_in_fl_studio(&self, file: &Path) -> Result<(), AppError> {
        let exe = fl_studio_executable().ok_or_else(|| {
            AppError::new(
                ErrorCode::Unsupported,
                DiagnosticCode::FlStudioAssociationMissing,
            )
        })?;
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
    fn open_in_fl_studio(&self, _file: &Path) -> Result<(), AppError> {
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
        fail_with: Option<AppError>,
    }

    impl RecordingLauncher {
        fn failing(error: AppError) -> Self {
            Self {
                calls: Mutex::new(Vec::new()),
                fail_with: Some(error),
            }
        }
        fn calls(&self) -> Vec<(&'static str, PathBuf)> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl OsLauncher for RecordingLauncher {
        fn open_in_fl_studio(&self, file: &Path) -> Result<(), AppError> {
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
            ("locationId", json!("")),
            ("expectedByteSize", json!("01")),
            ("expectedByteSize", json!(1024)),
            ("expectedModifiedAt", json!("")),
            ("program", json!("evil.exe")),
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
        let launcher = RecordingLauncher::failing(AppError::new(
            ErrorCode::Unsupported,
            DiagnosticCode::FlStudioAssociationMissing,
        ));
        let (runtime, _) = test_runtime();
        let result = serde_json::to_value(handle_open_in_fl_studio(
            &runtime,
            &fx.database,
            fx.request(),
            &launcher,
        ))
        .unwrap();
        assert_eq!(result["error"]["code"], "unsupported");
        assert_eq!(launcher.calls().len(), 1);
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
        ] {
            assert_eq!(parse_open_command(invalid), None, "{invalid:?}");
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
