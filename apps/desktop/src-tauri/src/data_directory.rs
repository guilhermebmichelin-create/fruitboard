use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub(crate) const CAPTURE_DATA_DIR_ENV: &str = "FRUITBOARD_CAPTURE_DATA_DIR";

const ABSOLUTE_PATH_ERROR: &str = "FRUITBOARD_CAPTURE_DATA_DIR must be an absolute path";
const TEMP_CONTAINMENT_ERROR: &str = "FRUITBOARD_CAPTURE_DATA_DIR must resolve to an existing directory strictly inside the OS temporary directory";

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
        use std::process::Command;

        let temp_root = TestDirectory::under_temp("junction-root");
        let outside = TestDirectory::outside_temp("junction-outside");
        let escaping_junction = temp_root.path().join("EscapingData");
        let output = Command::new("cmd.exe")
            .args(["/D", "/C", "mklink", "/J"])
            .arg(&escaping_junction)
            .arg(outside.path())
            .output()
            .expect("Windows command processor should create the directory junction");
        assert!(
            output.status.success(),
            "mklink /J failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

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
