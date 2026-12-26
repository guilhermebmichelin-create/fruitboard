use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub(crate) const CAPTURE_DATA_DIR_ENV: &str = "FRUITBOARD_CAPTURE_DATA_DIR";

const ABSOLUTE_PATH_ERROR: &str = "FRUITBOARD_CAPTURE_DATA_DIR must be an absolute path";
const TEMP_CONTAINMENT_ERROR: &str = "FRUITBOARD_CAPTURE_DATA_DIR must resolve to an existing directory strictly inside the OS temporary directory";
const CAPTURE_LOG_DIRECTORY_ERROR: &str = "capture log directory contains an unsafe path or file";

pub(crate) fn resolve_app_data_directory(
    platform_data_directory: PathBuf,
    capture_data_directory: Option<OsString>,
) -> io::Result<PathBuf> {
    match capture_data_directory {
        None => Ok(platform_data_directory),
        Some(value) => resolve_capture_data_directory(value),
    }
}

fn resolve_capture_data_directory(value: OsString) -> io::Result<PathBuf> {
    let path = PathBuf::from(value);
    if !path.is_absolute() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            ABSOLUTE_PATH_ERROR,
        ));
    }
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            TEMP_CONTAINMENT_ERROR,
        ));
    }

    let canonical_temp_directory = fs::canonicalize(std::env::temp_dir())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, TEMP_CONTAINMENT_ERROR))?;
    if !canonical_temp_directory.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            TEMP_CONTAINMENT_ERROR,
        ));
    }
    let canonical_data_directory = fs::canonicalize(&path)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, TEMP_CONTAINMENT_ERROR))?;

    if !canonical_data_directory.is_dir()
        || !is_strictly_inside(&canonical_temp_directory, &canonical_data_directory)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            TEMP_CONTAINMENT_ERROR,
        ));
    }

    Ok(canonical_data_directory)
}

fn is_strictly_inside(root: &Path, candidate: &Path) -> bool {
    candidate
        .strip_prefix(root)
        .is_ok_and(|relative| !relative.as_os_str().is_empty())
}

pub(crate) fn validate_capture_log_directory(data_directory: &Path) -> io::Result<PathBuf> {
    let canonical_temp_directory =
        fs::canonicalize(std::env::temp_dir()).map_err(|_| capture_log_directory_error())?;
    let canonical_data_directory =
        fs::canonicalize(data_directory).map_err(|_| capture_log_directory_error())?;
    if !canonical_temp_directory.is_dir()
        || !canonical_data_directory.is_dir()
        || !is_strictly_inside(&canonical_temp_directory, &canonical_data_directory)
    {
        return Err(capture_log_directory_error());
    }

    let log_directory = canonical_data_directory.join("logs");
    let log_metadata = match fs::symlink_metadata(&log_directory) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(log_directory),
        Err(_) => return Err(capture_log_directory_error()),
    };
    let canonical_log_directory =
        fs::canonicalize(&log_directory).map_err(|_| capture_log_directory_error())?;
    if !log_metadata.is_dir()
        || is_reparse_point(&log_metadata)
        || !is_strictly_inside(&canonical_data_directory, &canonical_log_directory)
        || !is_strictly_inside(&canonical_temp_directory, &canonical_log_directory)
    {
        return Err(capture_log_directory_error());
    }

    for entry in
        fs::read_dir(&canonical_log_directory).map_err(|_| capture_log_directory_error())?
    {
        let entry = entry.map_err(|_| capture_log_directory_error())?;
        let path = entry.path();
        let metadata = fs::symlink_metadata(&path).map_err(|_| capture_log_directory_error())?;
        let canonical_file = fs::canonicalize(&path).map_err(|_| capture_log_directory_error())?;
        let has_single_hard_link =
            has_single_hard_link(&path, &metadata).map_err(|_| capture_log_directory_error())?;
        if !metadata.is_file()
            || is_reparse_point(&metadata)
            || !has_single_hard_link
            || !canonical_file.is_file()
            || !is_strictly_inside(&canonical_log_directory, &canonical_file)
            || !is_strictly_inside(&canonical_data_directory, &canonical_file)
            || !is_strictly_inside(&canonical_temp_directory, &canonical_file)
        {
            return Err(capture_log_directory_error());
        }
    }

    Ok(canonical_log_directory)
}

fn capture_log_directory_error() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, CAPTURE_LOG_DIRECTORY_ERROR)
}

fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        return metadata.file_attributes() & 0x0400 != 0;
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(windows)]
fn has_single_hard_link(path: &Path, _metadata: &fs::Metadata) -> io::Result<bool> {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, GetFileInformationByHandle,
    };

    let file = std::fs::OpenOptions::new()
        .read(true)
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?;
    // SAFETY: This POD result is initialized by the OS while `file` owns the
    // live handle. The call only reads handle metadata.
    let mut information: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut information) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(
        information.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)
            == 0
            && information.nNumberOfLinks == 1,
    )
}

#[cfg(unix)]
fn has_single_hard_link(_path: &Path, metadata: &fs::Metadata) -> io::Result<bool> {
    use std::os::unix::fs::MetadataExt;
    Ok(metadata.nlink() == 1)
}

#[cfg(not(any(windows, unix)))]
fn has_single_hard_link(_path: &Path, _metadata: &fs::Metadata) -> io::Result<bool> {
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn create(parent: &Path, label: &str) -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock should be after the Unix epoch")
                .as_nanos();
            let path = parent.join(format!(
                "fruitboard-data-directory-{label}-{}-{nonce}",
                std::process::id()
            ));
            fs::create_dir(&path).expect("test directory should be created");
            Self(path)
        }

        fn under_temp(label: &str) -> Self {
            Self::create(&std::env::temp_dir(), label)
        }

        fn outside_temp(label: &str) -> Self {
            let canonical_temp = fs::canonicalize(std::env::temp_dir())
                .expect("OS temp directory should canonicalize");
            let canonical_current_dir = fs::canonicalize(
                std::env::current_dir().expect("current directory should be available"),
            )
            .expect("current directory should canonicalize");
            let mut parent = canonical_current_dir.as_path();
            while parent.starts_with(&canonical_temp) {
                parent = parent
                    .parent()
                    .expect("current directory should have a parent outside temp");
            }
            Self::create(parent, label)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).expect("test directory should be removed");
        }
    }

    #[test]
    fn unset_capture_override_keeps_the_platform_data_directory() {
        let path = PathBuf::from("platform-default-data-directory");
        assert_eq!(
            resolve_app_data_directory(path.clone(), None)
                .expect("platform data directory should remain selected"),
            path
        );
    }

    #[test]
    fn absolute_capture_data_directory_inside_temp_is_accepted() {
        let temp_root = TestDirectory::under_temp("accepted-root");
        let data_directory = temp_root.path().join("FruitboardData");
        fs::create_dir(&data_directory).expect("capture data directory should be created");
        let canonical_temp = fs::canonicalize(std::env::temp_dir()).unwrap();
        let canonical_data = fs::canonicalize(&data_directory).unwrap();

        let resolved = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(data_directory.as_os_str().to_owned()),
        )
        .expect("existing data directory inside temp should be accepted");

        assert_eq!(resolved, canonical_data);
        assert!(is_strictly_inside(&canonical_temp, &resolved));
    }

    #[test]
    fn absolute_capture_data_directory_outside_temp_is_rejected_without_writes() {
        let outside = TestDirectory::outside_temp("rejected-outside");
        assert!(
            fs::read_dir(outside.path())
                .expect("outside fixture should be readable")
                .next()
                .is_none()
        );

        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(outside.path().as_os_str().to_owned()),
        )
        .expect_err("outside data directory should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), TEMP_CONTAINMENT_ERROR);
        assert!(
            fs::read_dir(outside.path())
                .expect("outside fixture should still be readable")
                .next()
                .is_none()
        );
        assert!(!outside.path().join("storage").exists());
    }

    #[test]
    fn capture_log_preflight_keeps_a_missing_logs_directory_uncreated() {
        let temp_root = TestDirectory::under_temp("logs-missing-root");
        let data_directory = temp_root.path().join("FruitboardData");
        fs::create_dir(&data_directory).expect("capture data directory should be created");
        let expected_log_directory = fs::canonicalize(&data_directory).unwrap().join("logs");

        let log_directory = validate_capture_log_directory(&data_directory)
            .expect("missing logs directory should validate as a contained child");

        assert_eq!(log_directory, expected_log_directory);
        assert!(!log_directory.exists());
    }

    #[test]
    fn capture_data_directory_rejects_the_temp_root_itself() {
        let temp_root = fs::canonicalize(std::env::temp_dir()).unwrap();

        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(temp_root.as_os_str().to_owned()),
        )
        .expect_err("temp root itself should not be the app data directory");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), TEMP_CONTAINMENT_ERROR);
    }

    #[test]
    fn capture_data_directory_rejects_parent_traversal() {
        let temp_root = TestDirectory::under_temp("rejected-parent-traversal");
        let child = temp_root.path().join("child");
        let data_directory = temp_root.path().join("FruitboardData");
        fs::create_dir(&child).expect("child directory should be created");
        fs::create_dir(&data_directory).expect("data directory should be created");
        let traversing_path = child.join("..").join("FruitboardData");

        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(traversing_path.as_os_str().to_owned()),
        )
        .expect_err("parent traversal should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), TEMP_CONTAINMENT_ERROR);
    }

    #[cfg(windows)]
    #[test]
    fn capture_data_directory_rejects_a_symlink_escape_when_supported() {
        use std::os::windows::fs::symlink_dir;

        let temp_root = TestDirectory::under_temp("symlink-root");
        let outside = TestDirectory::outside_temp("symlink-outside");
        let escaping_link = temp_root.path().join("EscapingData");
        match symlink_dir(outside.path(), &escaping_link) {
            Ok(()) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
                ) || error.raw_os_error() == Some(1314) =>
            {
                eprintln!(
                    "symlink escape assertion skipped: this Windows host does not grant directory-symlink creation permission ({error})"
                );
                return;
            }
            Err(error) => panic!("could not create test directory symlink: {error}"),
        }

        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(escaping_link.as_os_str().to_owned()),
        )
        .expect_err("symlink resolving outside temp should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), TEMP_CONTAINMENT_ERROR);
        assert!(
            fs::read_dir(outside.path())
                .expect("outside symlink target should still be readable")
                .next()
                .is_none()
        );
    }

    #[cfg(windows)]
    #[test]
    fn capture_data_directory_rejects_a_junction_escape() {
        let temp_root = TestDirectory::under_temp("junction-root");
        let outside = TestDirectory::outside_temp("junction-outside");
        let escaping_junction = temp_root.path().join("EscapingData");
        create_directory_junction(outside.path(), &escaping_junction);

        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(escaping_junction.as_os_str().to_owned()),
        )
        .expect_err("junction resolving outside temp should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), TEMP_CONTAINMENT_ERROR);
        assert!(
            fs::read_dir(outside.path())
                .expect("outside junction target should still be readable")
                .next()
                .is_none()
        );
    }

    #[cfg(windows)]
    #[test]
    fn capture_logs_junction_escape_is_rejected_without_touching_outside_files() {
        let temp_root = TestDirectory::under_temp("logs-junction-root");
        let data_directory = temp_root.path().join("FruitboardData");
        fs::create_dir(&data_directory).expect("capture data directory should be created");
        let outside = TestDirectory::outside_temp("logs-junction-outside");
        let sentinel = outside.path().join("sentinel.log");
        let sentinel_contents = b"keep outside log data unchanged\n";
        fs::write(&sentinel, sentinel_contents).expect("outside sentinel should be written");
        let sentinel_modified = fs::metadata(&sentinel)
            .expect("outside sentinel metadata should be available")
            .modified()
            .expect("outside sentinel timestamp should be available");
        let log_junction = data_directory.join("logs");
        create_directory_junction(outside.path(), &log_junction);

        let error = validate_capture_log_directory(&data_directory)
            .expect_err("logs junction escaping temp should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), CAPTURE_LOG_DIRECTORY_ERROR);
        assert_eq!(fs::read(&sentinel).unwrap(), sentinel_contents);
        assert_eq!(
            fs::metadata(&sentinel).unwrap().modified().unwrap(),
            sentinel_modified
        );
        let outside_entries: Vec<_> = fs::read_dir(outside.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(outside_entries, vec![sentinel.file_name().unwrap()]);
    }

    #[cfg(windows)]
    #[test]
    fn capture_logs_reject_a_hardlinked_log_before_any_writes() {
        let temp_root = TestDirectory::under_temp("logs-hardlink-root");
        let data_directory = temp_root.path().join("FruitboardData");
        let log_directory = data_directory.join("logs");
        fs::create_dir_all(&log_directory).expect("capture log directory should be created");
        let outside = TestDirectory::outside_temp("logs-hardlink-outside");
        let outside_log = outside.path().join("outside.log");
        let log_contents = b"outside hardlinked log must not change\n";
        fs::write(&outside_log, log_contents).expect("outside log should be written");
        let outside_modified = fs::metadata(&outside_log)
            .expect("outside log metadata should be available")
            .modified()
            .expect("outside log timestamp should be available");
        fs::hard_link(&outside_log, log_directory.join("fruitboard.log"))
            .expect("hardlinked active log should be created");

        let error = validate_capture_log_directory(&data_directory)
            .expect_err("hardlinked active log should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), CAPTURE_LOG_DIRECTORY_ERROR);
        assert_eq!(fs::read(&outside_log).unwrap(), log_contents);
        assert_eq!(
            fs::metadata(&outside_log).unwrap().modified().unwrap(),
            outside_modified
        );
    }

    #[cfg(windows)]
    fn create_directory_junction(target: &Path, junction: &Path) {
        use std::process::Command;

        let output = Command::new("cmd.exe")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(junction)
            .arg(target)
            .output()
            .expect("Windows command processor should create the directory junction");
        assert!(
            output.status.success(),
            "mklink /J failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn capture_data_directory_rejects_a_relative_path() {
        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(OsString::from("relative/capture-data")),
        )
        .expect_err("relative capture data directory should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), ABSOLUTE_PATH_ERROR);
    }

    #[test]
    fn capture_data_directory_rejects_an_empty_path() {
        let error = resolve_app_data_directory(
            PathBuf::from("unused-platform-default"),
            Some(OsString::new()),
        )
        .expect_err("empty capture data directory should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(error.to_string(), ABSOLUTE_PATH_ERROR);
    }
}
