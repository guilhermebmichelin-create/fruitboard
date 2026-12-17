//! Injected Windows Known Folder port and the concrete Windows resolver.
//!
//! Standard plug-in folders are derived from Known Folder base paths, never
//! from hard-coded drive strings or arbitrary process environment variables.
#![cfg_attr(windows, allow(unsafe_code))]

/// Fixed Known Folder bases used by the installed-plugin inventory sources.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum KnownFolder {
    UserProgramFilesCommon,
    ProgramFilesCommon,
    ProgramFilesCommonX86,
    ProgramFiles,
    ProgramFilesX86,
}

/// Fixed, path-free Known Folder failure vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum KnownFolderError {
    AccessDenied,
    TooLong,
    Unavailable,
}

/// Injected Known Folder resolver.
///
/// `Ok(None)` is normal absence for an optional source base. A returned base
/// path is untrusted input and is revalidated by the source resolver before it
/// becomes a scan root.
pub trait KnownFolderPort {
    fn resolve_folder_path(
        &mut self,
        folder: KnownFolder,
    ) -> Result<Option<String>, KnownFolderError>;
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use crate::budgets::MAX_ROOT_PATH_UTF16;
    use std::ffi::c_void;
    use std::ptr::null_mut;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_ProgramFiles, FOLDERID_ProgramFilesCommon, FOLDERID_ProgramFilesCommonX86,
        FOLDERID_ProgramFilesX86, FOLDERID_UserProgramFilesCommon, KF_FLAG_DONT_VERIFY,
        SHGetKnownFolderPath,
    };

    const HRESULT_ACCESS_DENIED: i32 = 0x8007_0005_u32 as i32;
    const HRESULT_FILE_NOT_FOUND: i32 = 0x8007_0002_u32 as i32;
    const HRESULT_PATH_NOT_FOUND: i32 = 0x8007_0003_u32 as i32;

    struct CoTaskString(*mut u16);

    impl Drop for CoTaskString {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: SHGetKnownFolderPath allocated this string with
                // CoTaskMemAlloc and returns ownership to the caller.
                unsafe {
                    CoTaskMemFree(self.0.cast::<c_void>());
                }
            }
        }
    }

    /// Concrete Windows Known Folder resolver.
    ///
    /// Uses `KF_FLAG_DONT_VERIFY` so resolution never creates or hydrates a
    /// folder; existence is observed later by `open_root`.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct WindowsKnownFolders;

    impl WindowsKnownFolders {
        pub const fn new() -> Self {
            Self
        }
    }

    impl KnownFolderPort for WindowsKnownFolders {
        fn resolve_folder_path(
            &mut self,
            folder: KnownFolder,
        ) -> Result<Option<String>, KnownFolderError> {
            let folder_id = match folder {
                KnownFolder::UserProgramFilesCommon => &FOLDERID_UserProgramFilesCommon,
                KnownFolder::ProgramFilesCommon => &FOLDERID_ProgramFilesCommon,
                KnownFolder::ProgramFilesCommonX86 => &FOLDERID_ProgramFilesCommonX86,
                KnownFolder::ProgramFiles => &FOLDERID_ProgramFiles,
                KnownFolder::ProgramFilesX86 => &FOLDERID_ProgramFilesX86,
            };
            let mut raw: *mut u16 = null_mut();
            // SAFETY: the GUID is a constant, the token is the current user
            // (null), and `raw` is a valid out pointer. DONT_VERIFY avoids
            // creation or hydration.
            let result = unsafe {
                SHGetKnownFolderPath(folder_id, KF_FLAG_DONT_VERIFY as u32, null_mut(), &mut raw)
            };
            if result < 0 {
                return if result == HRESULT_ACCESS_DENIED {
                    Err(KnownFolderError::AccessDenied)
                } else if result == HRESULT_FILE_NOT_FOUND || result == HRESULT_PATH_NOT_FOUND {
                    Ok(None)
                } else {
                    Err(KnownFolderError::Unavailable)
                };
            }
            if raw.is_null() {
                return Err(KnownFolderError::Unavailable);
            }
            let owner = CoTaskString(raw);
            let mut length = 0usize;
            while length <= MAX_ROOT_PATH_UTF16 {
                // SAFETY: `owner` is a NUL-terminated OS string; the scan is
                // explicitly bounded by the maximum accepted root length.
                let unit = unsafe { *owner.0.add(length) };
                if unit == 0 {
                    break;
                }
                length += 1;
            }
            if length > MAX_ROOT_PATH_UTF16 {
                return Err(KnownFolderError::TooLong);
            }
            // SAFETY: the previous bounded scan proved `length` in-bounds units
            // precede the NUL terminator.
            let units = unsafe { std::slice::from_raw_parts(owner.0, length) };
            String::from_utf16(units)
                .map(Some)
                .map_err(|_| KnownFolderError::Unavailable)
        }
    }
}

#[cfg(windows)]
pub use windows_impl::WindowsKnownFolders;
