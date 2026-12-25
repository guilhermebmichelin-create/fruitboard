use crate::{Result, StorageError};
use std::fs::{self, File, OpenOptions};
use std::path::{Component, Path, PathBuf};

pub(crate) const DATABASE_NAME: &str = "fruitboard.db";
const DATABASE_FILES: [&str; 4] = [
    DATABASE_NAME,
    "fruitboard.db-journal",
    "fruitboard.db-wal",
    "fruitboard.db-shm",
];

// These checks reject pre-existing links/reparse points. private_directory and
// private_file revalidate path kinds and ancestors around creation/open so a
// late swap is rejected before permissions change or a handle is returned for
// writes. The per-user directory remains the access boundary: pathname checks
// still do not pin parent directories, and another process running as the same
// user can race later filesystem operations or SQLite's separate open.
pub(crate) fn check_path(path: &Path) -> Result<()> {
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(StorageError::UnsafeLocation);
    }
    #[cfg(windows)]
    {
        use std::path::Prefix;
        if !matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        {
            return Err(StorageError::UnsafeLocation);
        }
        for component in path.components() {
            if let Component::Normal(name) = component
                && !valid_windows_component(name)
            {
                return Err(StorageError::UnsafeLocation);
            }
        }
    }
    for ancestor in path.ancestors() {
        match fs::symlink_metadata(ancestor) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Err(StorageError::UnsafeLocation);
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    use windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT;
                    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                        return Err(StorageError::UnsafeLocation);
                    }
                    if metadata.is_file() {
                        // A metadata-only handle checks the existing object,
                        // including database/lock/backup hardlinks, before any
                        // caller opens it in SQLite or requests write access.
                        check_opened_file(&metadata_file(ancestor)?)?;
                    }
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if metadata.is_file() && metadata.nlink() != 1 {
                        return Err(StorageError::UnsafeLocation);
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

#[cfg(windows)]
fn valid_windows_component(component: &std::ffi::OsStr) -> bool {
    let Some(text) = component.to_str() else {
        return false;
    };
    if text.is_empty()
        || text.ends_with(['.', ' '])
        || text.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*'])
        || text.chars().any(char::is_control)
    {
        return false;
    }
    let stem = text
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    if matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) {
        return false;
    }
    !["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

#[cfg(windows)]
fn metadata_file(path: &Path) -> Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES,
    };
    Ok(OpenOptions::new()
        .read(true)
        .access_mode(FILE_READ_ATTRIBUTES)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)?)
}

fn check_opened_file(file: &File) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        use windows_sys::Win32::Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
            GetFileInformationByHandle,
        };
        // SAFETY: this POD output is initialized by the OS; the borrowed
        // File owns a live handle throughout the query. No mutation occurs.
        let mut information: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut information) } == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        if information.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)
            != 0
            || information.nNumberOfLinks != 1
        {
            return Err(StorageError::UnsafeLocation);
        }
    }
    #[cfg(not(windows))]
    {
        let metadata = file.metadata()?;
        if !metadata.is_file() {
            return Err(StorageError::UnsafeLocation);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if metadata.nlink() != 1 {
                return Err(StorageError::UnsafeLocation);
            }
        }
    }
    Ok(())
}

fn existing_metadata(path: &Path) -> Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn check_file_or_missing(path: &Path) -> Result<()> {
    if existing_metadata(path)?.is_some_and(|metadata| !metadata.is_file()) {
        return Err(StorageError::UnsafeLocation);
    }
    Ok(())
}

fn require_file(path: &Path) -> Result<()> {
    match existing_metadata(path)? {
        Some(metadata) if metadata.is_file() => Ok(()),
        _ => Err(StorageError::UnsafeLocation),
    }
}

fn check_directory_or_missing(path: &Path) -> Result<()> {
    if existing_metadata(path)?.is_some_and(|metadata| !metadata.is_dir()) {
        return Err(StorageError::UnsafeLocation);
    }
    Ok(())
}

fn require_directory(path: &Path) -> Result<()> {
    match existing_metadata(path)? {
        Some(metadata) if metadata.is_dir() => Ok(()),
        _ => Err(StorageError::UnsafeLocation),
    }
}

fn check_database_entry(path: &Path) -> Result<()> {
    check_path(path)?;
    check_file_or_missing(path)
}

pub(crate) fn private_directory(path: &Path) -> Result<()> {
    private_directory_inner(path, || {})
}

#[cfg(test)]
pub(crate) fn private_directory_before_create(
    path: &Path,
    before_create: impl FnOnce(),
) -> Result<()> {
    private_directory_inner(path, before_create)
}

fn private_directory_inner(path: &Path, before_create: impl FnOnce()) -> Result<()> {
    check_path(path)?;
    check_directory_or_missing(path)?;
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    before_create();
    check_path(path)?;
    check_directory_or_missing(path)?;
    builder.create(path)?;
    check_path(path)?;
    require_directory(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub(crate) fn private_file(path: &Path, new: bool) -> Result<File> {
    private_file_inner(path, new, || {})
}

#[cfg(test)]
pub(crate) fn private_file_before_open(
    path: &Path,
    new: bool,
    before_open: impl FnOnce(),
) -> Result<File> {
    private_file_inner(path, new, before_open)
}

fn private_file_inner(path: &Path, new: bool, before_open: impl FnOnce()) -> Result<File> {
    check_path(path)?;
    check_file_or_missing(path)?;
    let mut options = OpenOptions::new();
    options.read(true).write(true);
    if new {
        options.create_new(true);
    } else {
        options.create(true).truncate(false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        use windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT;
        options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT);
    }
    before_open();
    check_path(path)?;
    check_file_or_missing(path)?;
    let file = options.open(path)?;
    check_opened_file(&file)?;
    check_path(path)?;
    require_file(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o600))?;
    }
    Ok(file)
}

pub(crate) struct Location {
    pub(crate) directory: PathBuf,
    // OS lock is released even if a process terminates without unwinding.
    pub(crate) _lock: File,
}

impl Drop for Location {
    fn drop(&mut self) {
        // On Unix a concurrent fork can temporarily retain this open file
        // description until exec. Closing our descriptor alone then leaves
        // the ownership lock held and an immediate reopen can report Busy.
        // Release our lock explicitly; closing the file remains the fallback.
        let _ = self._lock.unlock();
    }
}

/// Only lock contention is retryable. Any other OS failure keeps its error
/// kind so a real filesystem problem is not mislabeled as a busy database.
pub(crate) fn lock_failure(error: std::fs::TryLockError) -> StorageError {
    match error {
        std::fs::TryLockError::WouldBlock => StorageError::Busy,
        std::fs::TryLockError::Error(error) => StorageError::from(error),
    }
}

impl Location {
    pub(crate) fn acquire(app_data: &Path) -> Result<Self> {
        let directory = app_data.join("storage");
        private_directory(&directory)?;
        let lock_path = directory.join("owner.lock");
        let lock_exists = match fs::symlink_metadata(&lock_path) {
            Ok(_) => true,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(error) => return Err(error.into()),
        };
        if !lock_exists {
            // Do not create the ownership lock for a location that already
            // contains an unsafe database artifact; validate before any write.
            for name in DATABASE_FILES {
                check_database_entry(&directory.join(name))?;
            }
        }
        let lock = private_file(&lock_path, false)?;
        lock.try_lock().map_err(lock_failure)?;
        // Revalidate under the ownership lock against changes between preflight
        // and lock acquisition. Existing locks keep contention mapped to Busy.
        for name in DATABASE_FILES {
            check_database_entry(&directory.join(name))?;
        }
        Ok(Self {
            directory,
            _lock: lock,
        })
    }
    pub(crate) fn database(&self) -> PathBuf {
        self.directory.join(DATABASE_NAME)
    }

    pub(crate) fn ensure_recovery_destination_empty(&self) -> Result<()> {
        // A database and its companions are one recovery unit. An orphan hot
        // journal can overwrite restored pages on the first SQLite read.
        // Refuse every existing entry, including empty files, without opening
        // it in SQLite or deleting evidence needed for recovery.
        for name in DATABASE_FILES {
            match fs::symlink_metadata(self.directory.join(name)) {
                Ok(_) => return Err(StorageError::UnsafeLocation),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error.into()),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);

    struct Fixture {
        base: PathBuf,
        junctions: Vec<PathBuf>,
    }

    impl Fixture {
        fn new() -> Self {
            let raw = std::env::temp_dir().join(format!(
                "fruitboard-storage-files-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::SeqCst)
            ));
            fs::create_dir(&raw).expect("create owned fixture base");
            let canonical = fs::canonicalize(&raw).expect("resolve owned fixture base");
            let text = canonical.to_string_lossy();
            let base = PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text));
            Self {
                base,
                junctions: Vec::new(),
            }
        }

        fn path(&self) -> &Path {
            &self.base
        }

        fn link_dir(&mut self, link: &Path, target: &Path) {
            if let Some(parent) = link.parent() {
                fs::create_dir_all(parent).unwrap();
            }
            #[cfg(windows)]
            {
                let output = std::process::Command::new("cmd.exe")
                    .args([
                        "/C",
                        "mklink",
                        "/J",
                        &link.to_string_lossy(),
                        &target.to_string_lossy(),
                    ])
                    .output()
                    .expect("launch mklink for disposable junction");
                assert!(
                    output.status.success(),
                    "junction fixture unavailable: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
            }
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(target, link).unwrap();
            }
            self.junctions.push(link.to_path_buf());
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            for link in self.junctions.drain(..) {
                #[cfg(windows)]
                {
                    let _ = fs::remove_dir(&link);
                }
                #[cfg(unix)]
                {
                    let _ = fs::remove_file(&link);
                }
            }
            let _ = fs::remove_dir_all(&self.base);
        }
    }

    #[cfg(unix)]
    fn set_mode(path: &Path, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
    }

    #[cfg(unix)]
    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn private_file_rejects_ancestor_swapped_before_open() {
        let mut fixture = Fixture::new();
        let owned = fixture.path().join("owned");
        fs::create_dir(&owned).unwrap();
        let outside = fixture.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let outside_file = outside.join("leaf.db");
        let leaf = owned.join("leaf.db");
        assert!(!outside_file.exists());
        assert!(!leaf.exists());

        let result = private_file_before_open(&leaf, false, || {
            fs::remove_dir(&owned).unwrap();
            fixture.link_dir(&owned, &outside);
        });

        assert!(matches!(result, Err(StorageError::UnsafeLocation)));
        drop(result);
        assert!(!outside_file.exists());
        assert!(!leaf.exists());
    }

    #[test]
    fn private_file_rejects_ancestor_swapped_before_open_when_creating_new_file() {
        let mut fixture = Fixture::new();
        let owned = fixture.path().join("owned");
        fs::create_dir(&owned).unwrap();
        let outside = fixture.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let outside_file = outside.join("leaf.db");
        let leaf = owned.join("leaf.db");
        assert!(!outside_file.exists());
        assert!(!leaf.exists());

        let result = private_file_before_open(&leaf, true, || {
            fs::remove_dir(&owned).unwrap();
            fixture.link_dir(&owned, &outside);
        });

        assert!(matches!(result, Err(StorageError::UnsafeLocation)));
        drop(result);
        assert!(!outside_file.exists());
        assert!(!leaf.exists());
    }

    #[cfg(unix)]
    #[test]
    fn private_file_rejects_leaf_swapped_to_symlink_before_open() {
        let fixture = Fixture::new();
        let owned = fixture.path().join("owned");
        fs::create_dir(&owned).unwrap();
        let outside = fixture.path().join("outside.db");
        fs::write(&outside, b"outside sentinel").unwrap();
        set_mode(&outside, 0o644);
        let leaf = owned.join("leaf.db");
        let result = private_file_before_open(&leaf, false, || {
            std::os::unix::fs::symlink(&outside, &leaf).unwrap();
        });

        assert!(matches!(result, Err(StorageError::UnsafeLocation)));
        drop(result);
        assert_eq!(fs::read(&outside).unwrap(), b"outside sentinel");
        assert_eq!(mode(&outside), 0o644);
    }

    #[test]
    fn private_directory_rejects_ancestor_swapped_before_create() {
        let mut fixture = Fixture::new();
        let owned = fixture.path().join("owned");
        fs::create_dir(&owned).unwrap();
        let outside = fixture.path().join("outside");
        fs::create_dir(&outside).unwrap();
        let target = owned.join("storage");

        let result = private_directory_before_create(&target, || {
            fs::remove_dir(&owned).unwrap();
            fixture.link_dir(&owned, &outside);
        });

        assert!(matches!(result, Err(StorageError::UnsafeLocation)));
        assert!(!outside.join("storage").exists());
    }

    #[test]
    fn acquire_rejects_hardlinked_database_without_creating_owner_lock() {
        let fixture = Fixture::new();
        let app = fixture.path().join("app");
        let storage = app.join("storage");
        fs::create_dir_all(&storage).unwrap();
        let outside = fixture.path().join("outside.db");
        fs::write(&outside, b"outside sentinel").unwrap();
        fs::hard_link(&outside, storage.join("fruitboard.db")).unwrap();

        assert!(matches!(
            Location::acquire(&app),
            Err(StorageError::UnsafeLocation)
        ));
        assert_eq!(fs::read(&outside).unwrap(), b"outside sentinel");
        assert!(!storage.join("owner.lock").exists());
    }

    #[test]
    fn acquire_rejects_non_file_database_entry() {
        let fixture = Fixture::new();
        let app = fixture.path().join("app");
        let storage = app.join("storage");
        fs::create_dir_all(&storage).unwrap();
        fs::create_dir(storage.join("fruitboard.db")).unwrap();

        assert!(matches!(
            Location::acquire(&app),
            Err(StorageError::UnsafeLocation)
        ));
        assert!(!storage.join("owner.lock").exists());
    }

    #[test]
    fn acquire_rejects_non_directory_storage_location() {
        let fixture = Fixture::new();
        let app = fixture.path().join("app");
        fs::create_dir(&app).unwrap();
        let storage = app.join("storage");
        fs::write(&storage, b"not a directory").unwrap();

        assert!(matches!(
            Location::acquire(&app),
            Err(StorageError::UnsafeLocation)
        ));
        assert_eq!(fs::read(&storage).unwrap(), b"not a directory");
    }

    #[test]
    fn acquire_rejects_non_file_owner_lock() {
        let fixture = Fixture::new();
        let app = fixture.path().join("app");
        let storage = app.join("storage");
        fs::create_dir_all(&storage).unwrap();
        fs::create_dir(storage.join("owner.lock")).unwrap();

        assert!(matches!(
            Location::acquire(&app),
            Err(StorageError::UnsafeLocation)
        ));
        assert!(storage.join("owner.lock").is_dir());
        assert!(!storage.join("fruitboard.db").exists());
    }

    #[cfg(windows)]
    #[test]
    fn check_path_rejects_windows_aliased_components() {
        let fixture = Fixture::new();
        let base = fixture.path();
        for name in [
            "fruitboard.db:stream",
            "fruitboard.db.",
            "fruitboard.db ",
            "NUL",
            "con.txt",
            "COM1.log",
            "LPT9",
        ] {
            assert!(
                matches!(
                    check_path(&base.join(name)),
                    Err(StorageError::UnsafeLocation)
                ),
                "accepted aliased path {name:?}"
            );
        }
        for name in [
            "COM0.log",
            "LPT0.log",
            "COM10.log",
            "LPT10.log",
            "CONSOLE.txt",
            "Project café.flp",
        ] {
            assert!(
                check_path(&base.join(name)).is_ok(),
                "rejected legitimate path {name:?}"
            );
        }
        assert!(check_path(&base.join("storage").join("fruitboard.db")).is_ok());
    }

    #[cfg(windows)]
    #[test]
    fn private_file_rejects_windows_ads_alias_without_creating_target() {
        let fixture = Fixture::new();
        let alias = fixture.path().join("leaf.db:stream");
        let target = fixture.path().join("leaf.db");
        assert!(!target.exists());

        assert!(matches!(
            private_file_before_open(&alias, true, || {}),
            Err(StorageError::UnsafeLocation)
        ));
        assert!(!target.exists());
    }
}
