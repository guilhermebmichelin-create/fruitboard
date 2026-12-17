//! Injected environment hint port and the concrete Windows reader.
//!
//! Only `CLAP_PATH` is read as an environment root hint. `REG_EXPAND_SZ`
//! values and other placeholders may use the bounded Windows environment
//! expansion API, then are revalidated as local paths by the resolver.
#![cfg_attr(windows, allow(unsafe_code))]

/// Fixed, path-free environment failure vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EnvironmentError {
    AccessDenied,
    TooLong,
    Unavailable,
}

/// Injected environment port.
pub trait EnvironmentPort {
    /// Read `CLAP_PATH`; missing or empty input is normal absence.
    fn read_clap_path(&mut self) -> Result<Option<String>, EnvironmentError>;

    /// Bounded `ExpandEnvironmentStringsW`-style expansion for an allowlisted
    /// `REG_EXPAND_SZ` value. The result must not exceed `max_utf16` UTF-16
    /// code units.
    fn expand_environment(
        &mut self,
        input: &str,
        max_utf16: usize,
    ) -> Result<String, EnvironmentError>;
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use crate::budgets::{MAX_CLAP_PATH_HINT_UTF16, MAX_ROOT_PATH_UTF16};
    use std::ptr::null_mut;
    use windows_sys::Win32::System::Environment::{
        ExpandEnvironmentStringsW, GetEnvironmentVariableW,
    };

    fn wide_null(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Concrete read-only Windows environment adapter.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct WindowsEnvironment;

    impl WindowsEnvironment {
        pub const fn new() -> Self {
            Self
        }
    }

    impl EnvironmentPort for WindowsEnvironment {
        fn read_clap_path(&mut self) -> Result<Option<String>, EnvironmentError> {
            let name = wide_null("CLAP_PATH");
            // SAFETY: querying only the required length for a fixed name.
            let required = unsafe { GetEnvironmentVariableW(name.as_ptr(), null_mut(), 0) };
            if required == 0 {
                return Ok(None);
            }
            if required as usize > MAX_CLAP_PATH_HINT_UTF16 + 1 {
                return Err(EnvironmentError::TooLong);
            }
            let mut buffer = vec![0u16; required as usize];
            // SAFETY: buffer length matches the required size reported above.
            let written =
                unsafe { GetEnvironmentVariableW(name.as_ptr(), buffer.as_mut_ptr(), required) };
            if written == 0 {
                return Ok(None);
            }
            if written as usize > buffer.len() {
                return Err(EnvironmentError::TooLong);
            }
            let end = (written as usize).min(buffer.len());
            let end = buffer[..end]
                .iter()
                .position(|unit| *unit == 0)
                .unwrap_or(end);
            String::from_utf16(&buffer[..end])
                .map(Some)
                .map_err(|_| EnvironmentError::Unavailable)
        }

        fn expand_environment(
            &mut self,
            input: &str,
            max_utf16: usize,
        ) -> Result<String, EnvironmentError> {
            let limit = max_utf16.min(MAX_ROOT_PATH_UTF16);
            if limit == 0 {
                return Err(EnvironmentError::TooLong);
            }
            let source = wide_null(input);
            let mut output = vec![0u16; limit + 1];
            // SAFETY: bounded output buffer passed with matching length; the
            // API returns the required length including the NUL terminator.
            let result = unsafe {
                ExpandEnvironmentStringsW(source.as_ptr(), output.as_mut_ptr(), output.len() as u32)
            };
            if result == 0 {
                return Err(EnvironmentError::Unavailable);
            }
            if result as usize > output.len() {
                return Err(EnvironmentError::TooLong);
            }
            let end = (result as usize).saturating_sub(1).min(output.len());
            let end = output[..end]
                .iter()
                .position(|unit| *unit == 0)
                .unwrap_or(end);
            String::from_utf16(&output[..end]).map_err(|_| EnvironmentError::Unavailable)
        }
    }
}

#[cfg(windows)]
pub use windows_impl::WindowsEnvironment;
