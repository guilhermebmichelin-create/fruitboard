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
    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_ENVVAR_NOT_FOUND, ERROR_MORE_DATA, GetLastError, SetLastError,
    };
    use windows_sys::Win32::System::Environment::{
        ExpandEnvironmentStringsW, GetEnvironmentVariableW,
    };

    fn wide_null(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn environment_query_result(
        result: u32,
        last_error: u32,
    ) -> Result<Option<usize>, EnvironmentError> {
        if result != 0 {
            return Ok(Some(result as usize));
        }
        match last_error {
            // Zero or ENVVAR_NOT_FOUND is normal absence. Every other query
            // failure must not masquerade as an absent optional root.
            0 | ERROR_ENVVAR_NOT_FOUND => Ok(None),
            ERROR_ACCESS_DENIED => Err(EnvironmentError::AccessDenied),
            ERROR_MORE_DATA => Err(EnvironmentError::TooLong),
            _ => Err(EnvironmentError::Unavailable),
        }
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
            unsafe {
                SetLastError(0);
            }
            let required = unsafe { GetEnvironmentVariableW(name.as_ptr(), null_mut(), 0) };
            let Some(required) = environment_query_result(required, unsafe { GetLastError() })?
            else {
                return Ok(None);
            };
            if required > MAX_CLAP_PATH_HINT_UTF16 + 1 {
                return Err(EnvironmentError::TooLong);
            }
            let mut buffer = vec![0u16; required];
            // SAFETY: buffer length matches the required size reported above.
            unsafe {
                SetLastError(0);
            }
            let written = unsafe {
                GetEnvironmentVariableW(
                    name.as_ptr(),
                    buffer.as_mut_ptr(),
                    u32::try_from(required).map_err(|_| EnvironmentError::TooLong)?,
                )
            };
            if written == 0 {
                return match environment_query_result(0, unsafe { GetLastError() }) {
                    Ok(_) => Ok(None),
                    Err(error) => Err(error),
                };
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
            if input.contains('\0') {
                // Win32 expansion stops at the first NUL. Reject rather than
                // silently returning a shorter synthetic path.
                return Err(EnvironmentError::Unavailable);
            }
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

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn expansion_rejects_embedded_nul_instead_of_truncating_input() {
            let mut environment = WindowsEnvironment::new();
            assert_eq!(
                environment.expand_environment("C:\\Synthetic\\A\0ignored", MAX_ROOT_PATH_UTF16),
                Err(EnvironmentError::Unavailable)
            );
            assert_eq!(
                environment.expand_environment("C:\\Synthetic\\A\0", MAX_ROOT_PATH_UTF16),
                Err(EnvironmentError::Unavailable)
            );
        }

        #[test]
        fn expansion_respects_the_explicit_code_unit_boundary() {
            let mut environment = WindowsEnvironment::new();
            assert_eq!(
                environment.expand_environment("ABCD", 4),
                Ok("ABCD".to_owned()),
                "the exact limit includes room for the terminator"
            );
            assert_eq!(
                environment.expand_environment("ABCD", 3),
                Err(EnvironmentError::TooLong)
            );
            assert_eq!(
                environment.expand_environment("ABCD", 0),
                Err(EnvironmentError::TooLong)
            );
            assert_eq!(
                environment.expand_environment("%NOPE_WAVE46%", 64),
                Ok("%NOPE_WAVE46%".to_owned()),
                "unknown placeholders stay literal for the path validator to reject"
            );
        }

        #[test]
        fn environment_query_failures_are_distinct_from_normal_absence() {
            assert_eq!(
                environment_query_result(7, 0),
                Ok(Some(7)),
                "successful size query is preserved"
            );
            assert_eq!(
                environment_query_result(0, 0),
                Ok(None),
                "no required length is absence"
            );
            assert_eq!(
                environment_query_result(0, ERROR_ENVVAR_NOT_FOUND),
                Ok(None),
                "missing variable is normal optional absence"
            );
            assert_eq!(
                environment_query_result(0, ERROR_ACCESS_DENIED),
                Err(EnvironmentError::AccessDenied)
            );
            assert_eq!(
                environment_query_result(0, ERROR_MORE_DATA),
                Err(EnvironmentError::TooLong)
            );
            assert_eq!(
                environment_query_result(0, 1_234),
                Err(EnvironmentError::Unavailable)
            );
        }
    }
}

#[cfg(windows)]
pub use windows_impl::WindowsEnvironment;
