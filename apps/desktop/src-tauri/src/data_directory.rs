use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

pub(crate) const CAPTURE_DATA_DIR_ENV: &str = "FRUITBOARD_CAPTURE_DATA_DIR";

pub(crate) fn resolve_app_data_directory(
    platform_data_directory: PathBuf,
    capture_data_directory: Option<OsString>,
) -> io::Result<PathBuf> {
    match capture_data_directory {
        None => Ok(platform_data_directory),
        Some(value) => {
            let path = PathBuf::from(value);
            if !path.is_absolute() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "FRUITBOARD_CAPTURE_DATA_DIR must be an absolute path",
                ));
            }
            Ok(path)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_capture_override_keeps_the_platform_data_directory() {
        let path = std::env::temp_dir().join("fruitboard-default-data");
        assert_eq!(
            resolve_app_data_directory(path.clone(), None)
                .expect("platform data directory should remain selected"),
            path
        );
    }

    #[test]
    fn absolute_capture_data_directory_overrides_the_platform_directory() {
        let path = std::env::temp_dir().join("fruitboard-capture-data");
        assert!(path.is_absolute());

        assert_eq!(
            resolve_app_data_directory(
                PathBuf::from("unused-default"),
                Some(path.as_os_str().to_owned()),
            )
            .expect("absolute capture data directory should be accepted"),
            path
        );
    }

    #[test]
    fn capture_data_directory_rejects_a_relative_path() {
        let error = resolve_app_data_directory(
            PathBuf::from("unused-default"),
            Some(OsString::from("relative/capture-data")),
        )
        .expect_err("relative capture data directory should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(
            error.to_string(),
            "FRUITBOARD_CAPTURE_DATA_DIR must be an absolute path"
        );
    }

    #[test]
    fn capture_data_directory_rejects_an_empty_path() {
        let error =
            resolve_app_data_directory(PathBuf::from("unused-default"), Some(OsString::new()))
                .expect_err("empty capture data directory should be rejected");

        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
