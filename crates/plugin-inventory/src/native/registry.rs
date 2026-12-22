//! Injected allowlisted registry hint port and the concrete Windows reader.
//!
//! The adapter reads only three fixed allowlisted locations: the VST2 default
//! path value, the FL Studio shared plugin search-path list, and the FL Studio
//! install path used to resolve `%FLPath%`. Local-machine queries use explicit
//! 32-bit and 64-bit registry views instead of redirected path strings.
#![cfg_attr(windows, allow(unsafe_code))]

#[cfg(any(windows, test))]
use crate::budgets::{MAX_ACTIVE_ROOTS, MAX_ROOT_PATH_UTF16};
use std::fmt;

/// Registry hive for an allowlisted hint query.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum RegistryHive {
    CurrentUser,
    LocalMachine,
}

/// Explicit registry view selected for a query.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum RegistryView {
    Default,
    Registry32,
    Registry64,
}

impl RegistryView {
    /// Win32 `KEY_WOW64_*` view bits (`0`, `KEY_WOW64_32KEY`,
    /// `KEY_WOW64_64KEY`). Kept pure so tests can prove the views are distinct.
    pub const fn view_flags(self) -> u32 {
        match self {
            Self::Default => 0,
            Self::Registry32 => 0x0200,
            Self::Registry64 => 0x0100,
        }
    }
}

/// One bounded registry string value. Debug output redacts the value.
#[derive(Clone, Eq, PartialEq)]
pub struct RegistryValue {
    text: String,
    expand: bool,
}

impl RegistryValue {
    pub fn new(text: impl Into<String>, expand: bool) -> Self {
        Self {
            text: text.into(),
            expand,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// True only for `REG_EXPAND_SZ`; `REG_SZ` values are never expanded.
    pub fn is_expand_sz(&self) -> bool {
        self.expand
    }
}

impl fmt::Debug for RegistryValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RegistryValue")
            .field("expand", &self.expand)
            .finish_non_exhaustive()
    }
}

/// Fixed, path-free registry failure vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryError {
    AccessDenied,
    TooLong,
    InvalidValue,
    Unavailable,
}

/// Injected allowlisted registry port.
///
/// Missing keys or values are normal absence (`Ok(None)` / `Ok(Vec::new())`).
pub trait RegistryPort {
    fn read_vst2_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError>;

    fn read_fl_studio_search_paths(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Vec<RegistryValue>, RegistryError>;

    fn read_fl_studio_install_path(
        &mut self,
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Option<RegistryValue>, RegistryError>;
}

#[cfg(any(windows, test))]
const MAX_ENUM_SCANNED: u32 = (MAX_ACTIVE_ROOTS as u32) * 4;
#[cfg(any(windows, test))]
const MAX_ENUM_VALUES: usize = MAX_ACTIVE_ROOTS;
#[cfg(any(windows, test))]
const MAX_VALUE_UNITS: usize = MAX_ROOT_PATH_UTF16 + 1;
#[cfg(any(windows, test))]
const MAX_VALUE_BYTES: usize = MAX_VALUE_UNITS * 2;
// Win32 REG_SZ and REG_EXPAND_SZ registry value types.
#[cfg(any(windows, test))]
const REG_SZ_VALUE_TYPE: u32 = 1;
#[cfg(any(windows, test))]
const REG_EXPAND_SZ_VALUE_TYPE: u32 = 2;

#[cfg(any(windows, test))]
enum ParsedValue {
    Value(RegistryValue),
    UnsupportedType,
}

/// Parse one bounded string registry value. Unsupported types are skipped by
/// the caller; supported string data must contain one NUL-terminated string
/// with no non-zero data hidden after the terminator.
#[cfg(any(windows, test))]
fn parse_value_data(value_type: u32, data: &[u8]) -> Result<ParsedValue, RegistryError> {
    let expand = match value_type {
        REG_SZ_VALUE_TYPE => false,
        REG_EXPAND_SZ_VALUE_TYPE => true,
        // Unsupported value types are skipped, never expanded or parsed.
        _ => return Ok(ParsedValue::UnsupportedType),
    };
    if data.len() > MAX_VALUE_BYTES {
        return Err(RegistryError::TooLong);
    }
    if !data.len().is_multiple_of(2) {
        return Err(RegistryError::InvalidValue);
    }
    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|chunk| u16::from_le_bytes(*chunk))
        .collect();
    let Some(end) = units.iter().position(|unit| *unit == 0) else {
        return Err(RegistryError::InvalidValue);
    };
    if units[end + 1..].iter().any(|unit| *unit != 0) {
        return Err(RegistryError::InvalidValue);
    }
    let text = String::from_utf16(&units[..end]).map_err(|_| RegistryError::InvalidValue)?;
    Ok(ParsedValue::Value(RegistryValue::new(text, expand)))
}

#[cfg(any(windows, test))]
#[derive(Clone, Eq, PartialEq)]
enum EnumStep {
    Value(RegistryValue),
    Skip,
    End,
}

#[cfg(any(windows, test))]
fn collect_enumerated_strings(
    mut fetch: impl FnMut(u32) -> Result<EnumStep, RegistryError>,
) -> Result<Vec<RegistryValue>, RegistryError> {
    let mut values = Vec::new();
    let mut index = 0u32;
    loop {
        if index >= MAX_ENUM_SCANNED {
            return match fetch(index)? {
                EnumStep::End => Ok(values),
                EnumStep::Value(_) | EnumStep::Skip => Err(RegistryError::TooLong),
            };
        }
        match fetch(index)? {
            EnumStep::End => break,
            EnumStep::Skip => index += 1,
            EnumStep::Value(value) => {
                if values.len() >= MAX_ENUM_VALUES {
                    return Err(RegistryError::TooLong);
                }
                values.push(value);
                index += 1;
            }
        }
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_registry_values_are_skipped_without_stopping_enumeration() {
        let scripted = [
            EnumStep::Skip,
            EnumStep::Value(RegistryValue::new(r"C:\Synthetic\First", false)),
            EnumStep::Skip,
            EnumStep::Value(RegistryValue::new(r"%SyntheticRoot%\Second", true)),
            EnumStep::End,
        ];
        let mut cursor = 0usize;
        let values = collect_enumerated_strings(|index| {
            let step = scripted.get(cursor).cloned().unwrap_or(EnumStep::End);
            cursor += 1;
            assert_eq!(index as usize, cursor - 1);
            Ok(step)
        })
        .expect("in-bounds scripted enumeration");
        assert_eq!(values.len(), 2);
        assert_eq!(values[0].text(), r"C:\Synthetic\First");
        assert_eq!(values[1].text(), r"%SyntheticRoot%\Second");
        assert!(values[1].is_expand_sz());

        let mut emitted = 0usize;
        let too_many = collect_enumerated_strings(|_| {
            emitted += 1;
            Ok(EnumStep::Value(RegistryValue::new(
                r"C:\Synthetic\Value",
                false,
            )))
        });
        assert_eq!(too_many, Err(RegistryError::TooLong));
        assert_eq!(emitted, MAX_ENUM_VALUES + 1);

        let mut scanned = 0u32;
        let endless_skips = collect_enumerated_strings(|index| {
            scanned = index;
            assert!(index <= MAX_ENUM_SCANNED);
            Ok(EnumStep::Skip)
        });
        assert_eq!(endless_skips, Err(RegistryError::TooLong));
        assert_eq!(scanned, MAX_ENUM_SCANNED);
    }

    #[test]
    fn string_values_reject_embedded_or_hidden_data_after_the_terminator() {
        let encode = |text: &str| {
            text.encode_utf16()
                .flat_map(u16::to_le_bytes)
                .collect::<Vec<u8>>()
        };
        let mut good = encode(r"C:\Synthetic\Plugins");
        good.extend_from_slice(&[0, 0]);
        let ParsedValue::Value(value) =
            parse_value_data(REG_SZ_VALUE_TYPE, &good).expect("valid string value")
        else {
            panic!("string value expected");
        };
        assert_eq!(value.text(), r"C:\Synthetic\Plugins");
        assert!(!value.is_expand_sz());

        let mut padded = good.clone();
        padded.extend_from_slice(&[0, 0]);
        let ParsedValue::Value(value) = parse_value_data(REG_EXPAND_SZ_VALUE_TYPE, &padded)
            .expect("trailing NUL padding remains valid")
        else {
            panic!("string value expected");
        };
        assert_eq!(value.text(), r"C:\Synthetic\Plugins");
        assert!(value.is_expand_sz());

        let mut hidden = good.clone();
        hidden.extend(encode(r"C:\Synthetic\Hidden"));
        hidden.extend_from_slice(&[0, 0]);
        assert_eq!(
            parse_value_data(REG_SZ_VALUE_TYPE, &hidden).err(),
            Some(RegistryError::InvalidValue)
        );
        assert_eq!(
            parse_value_data(REG_SZ_VALUE_TYPE, &encode(r"C:\Synthetic")).err(),
            Some(RegistryError::InvalidValue)
        );
        assert_eq!(
            parse_value_data(REG_SZ_VALUE_TYPE, &[0]).err(),
            Some(RegistryError::InvalidValue)
        );
        assert_eq!(
            parse_value_data(REG_SZ_VALUE_TYPE, &[0x00, 0xD8, 0, 0]).err(),
            Some(RegistryError::InvalidValue)
        );
        assert_eq!(
            parse_value_data(REG_SZ_VALUE_TYPE, &vec![0u8; MAX_VALUE_BYTES + 2]).err(),
            Some(RegistryError::TooLong)
        );
        assert!(matches!(
            parse_value_data(4, b"\xff").expect("unsupported type skipped"),
            ParsedValue::UnsupportedType
        ));
    }
}

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use std::ptr::null_mut;
    use windows_sys::Win32::Foundation::{
        ERROR_ACCESS_DENIED, ERROR_FILE_NOT_FOUND, ERROR_INVALID_PARAMETER, ERROR_LOCK_VIOLATION,
        ERROR_MORE_DATA, ERROR_NO_MORE_FILES, ERROR_NO_MORE_ITEMS, ERROR_NOT_SUPPORTED,
        ERROR_PATH_NOT_FOUND, ERROR_PRIVILEGE_NOT_HELD, ERROR_SHARING_VIOLATION,
    };
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY,
        REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegEnumKeyExW, RegEnumValueW,
        RegOpenKeyExW, RegQueryValueExW,
    };

    const VST_KEY: &str = "Software\\VST";
    const VST_VALUE: &str = "VSTPluginsPath";
    const FL_SEARCH_PATHS_KEY: &str = "Software\\Image-Line\\Shared\\Plugin search paths";
    const FL_SEARCH_LIST_SUBKEY: &str = "List";
    const FL_PATHS_KEY: &str = "Software\\Image-Line\\Shared\\Paths";
    const FL_INSTALL_VALUE: &str = "Install path";
    const MAX_VALUE_NAME_UNITS: usize = 16_384;
    const MAX_ENUM_ENTRIES: u32 = MAX_ACTIVE_ROOTS as u32;

    struct RegistryKey(HKEY);

    impl Drop for RegistryKey {
        fn drop(&mut self) {
            // SAFETY: only handles opened by `RegOpenKeyExW` are wrapped.
            unsafe {
                RegCloseKey(self.0);
            }
        }
    }

    fn wide_null(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn hive_handle(hive: RegistryHive) -> HKEY {
        match hive {
            RegistryHive::CurrentUser => HKEY_CURRENT_USER,
            RegistryHive::LocalMachine => HKEY_LOCAL_MACHINE,
        }
    }

    fn access_flags(view: RegistryView) -> u32 {
        match view {
            RegistryView::Default => KEY_READ,
            RegistryView::Registry32 => KEY_READ | KEY_WOW64_32KEY,
            RegistryView::Registry64 => KEY_READ | KEY_WOW64_64KEY,
        }
    }

    fn map_registry_error(error: u32) -> RegistryError {
        match error {
            ERROR_ACCESS_DENIED
            | ERROR_PRIVILEGE_NOT_HELD
            | ERROR_SHARING_VIOLATION
            | ERROR_LOCK_VIOLATION => RegistryError::AccessDenied,
            ERROR_MORE_DATA => RegistryError::TooLong,
            _ => RegistryError::Unavailable,
        }
    }

    fn open_key(
        hive: RegistryHive,
        subkey: &str,
        view: RegistryView,
    ) -> Result<Option<RegistryKey>, RegistryError> {
        let subkey = wide_null(subkey);
        let mut key: HKEY = null_mut();
        // SAFETY: fixed allowlisted subkey, read-only access, valid out pointer.
        let status = unsafe {
            RegOpenKeyExW(
                hive_handle(hive),
                subkey.as_ptr(),
                0,
                access_flags(view),
                &mut key,
            )
        };
        match status {
            0 => {
                if key.is_null() {
                    Err(RegistryError::Unavailable)
                } else {
                    Ok(Some(RegistryKey(key)))
                }
            }
            ERROR_FILE_NOT_FOUND
            | ERROR_PATH_NOT_FOUND
            | ERROR_INVALID_PARAMETER
            | ERROR_NOT_SUPPORTED => Ok(None),
            other => Err(map_registry_error(other)),
        }
    }

    fn read_value(
        key: &RegistryKey,
        value_name: &str,
    ) -> Result<Option<RegistryValue>, RegistryError> {
        let name = wide_null(value_name);
        let mut data = vec![0u8; MAX_VALUE_BYTES];
        let mut data_len = MAX_VALUE_BYTES as u32;
        let mut value_type: REG_VALUE_TYPE = 0;
        // SAFETY: the key is open read-only; the buffers and lengths are valid
        // and `data` is bounded by MAX_VALUE_BYTES.
        let status = unsafe {
            RegQueryValueExW(
                key.0,
                name.as_ptr(),
                null_mut(),
                &mut value_type,
                data.as_mut_ptr(),
                &mut data_len,
            )
        };
        match status {
            0 => {
                let length = usize::try_from(data_len).map_err(|_| RegistryError::TooLong)?;
                if length > data.len() {
                    return Err(RegistryError::TooLong);
                }
                match parse_value_data(value_type, &data[..length])? {
                    ParsedValue::Value(value) => Ok(Some(value)),
                    ParsedValue::UnsupportedType => Ok(None),
                }
            }
            ERROR_FILE_NOT_FOUND => Ok(None),
            ERROR_MORE_DATA => Err(RegistryError::TooLong),
            other => Err(map_registry_error(other)),
        }
    }

    fn read_enum_value(key: &RegistryKey, index: u32) -> Result<EnumStep, RegistryError> {
        let mut name = vec![0u16; MAX_VALUE_NAME_UNITS];
        let mut name_len = name.len() as u32;
        let mut data = vec![0u8; MAX_VALUE_BYTES];
        let mut data_len = MAX_VALUE_BYTES as u32;
        let mut value_type: REG_VALUE_TYPE = 0;
        // SAFETY: the key is open read-only with bounded buffers.
        let status = unsafe {
            RegEnumValueW(
                key.0,
                index,
                name.as_mut_ptr(),
                &mut name_len,
                null_mut(),
                &mut value_type,
                data.as_mut_ptr(),
                &mut data_len,
            )
        };
        match status {
            0 => {
                let length = usize::try_from(data_len).map_err(|_| RegistryError::TooLong)?;
                if length > data.len() {
                    return Err(RegistryError::TooLong);
                }
                match parse_value_data(value_type, &data[..length])? {
                    ParsedValue::Value(value) => Ok(EnumStep::Value(value)),
                    ParsedValue::UnsupportedType => Ok(EnumStep::Skip),
                }
            }
            ERROR_NO_MORE_FILES | ERROR_NO_MORE_ITEMS => Ok(EnumStep::End),
            ERROR_MORE_DATA => {
                // An unsupported value type may carry arbitrary binary data
                // larger than the string buffer. Skip it so later string
                // values are still enumerated; only an oversized supported
                // string type is a bounded-value error.
                if value_type == REG_SZ || value_type == REG_EXPAND_SZ {
                    Err(RegistryError::TooLong)
                } else {
                    Ok(EnumStep::Skip)
                }
            }
            other => Err(map_registry_error(other)),
        }
    }

    fn read_numeric_subkey_values(
        list_key: &RegistryKey,
    ) -> Result<Vec<RegistryValue>, RegistryError> {
        let mut values = Vec::new();
        let mut index = 0u32;
        loop {
            if index >= MAX_ENUM_ENTRIES.saturating_mul(4) {
                return Err(RegistryError::TooLong);
            }
            let mut name = vec![0u16; 256];
            let mut name_len = name.len() as u32;
            // SAFETY: read-only key and bounded name buffer.
            let status = unsafe {
                RegEnumKeyExW(
                    list_key.0,
                    index,
                    name.as_mut_ptr(),
                    &mut name_len,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };
            match status {
                0 => {
                    let length = usize::try_from(name_len).map_err(|_| RegistryError::TooLong)?;
                    if length > name.len() {
                        return Err(RegistryError::TooLong);
                    }
                    let subkey_name = String::from_utf16(&name[..length])
                        .map_err(|_| RegistryError::InvalidValue)?;
                    if !is_numeric_subkey(&subkey_name) {
                        index += 1;
                        continue;
                    }
                    let subkey_wide = wide_null(&subkey_name);
                    let mut subkey: HKEY = null_mut();
                    // SAFETY: list_key is open in the requested view; opening a
                    // direct numeric child inherits that view.
                    let open_status = unsafe {
                        RegOpenKeyExW(list_key.0, subkey_wide.as_ptr(), 0, KEY_READ, &mut subkey)
                    };
                    match open_status {
                        0 if !subkey.is_null() => {
                            let subkey = RegistryKey(subkey);
                            if let Some(value) = read_value(&subkey, "")? {
                                if values.len() >= MAX_ENUM_ENTRIES as usize {
                                    return Err(RegistryError::TooLong);
                                }
                                values.push(value);
                            }
                        }
                        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => {}
                        other => return Err(map_registry_error(other)),
                    }
                    index += 1;
                }
                ERROR_NO_MORE_FILES | ERROR_NO_MORE_ITEMS => break,
                ERROR_MORE_DATA => return Err(RegistryError::TooLong),
                other => return Err(map_registry_error(other)),
            }
        }
        Ok(values)
    }

    fn is_numeric_subkey(name: &str) -> bool {
        !name.is_empty()
            && name.len() <= 5
            && name.bytes().all(|byte| byte.is_ascii_digit())
            && name.parse::<u32>().is_ok()
    }

    fn read_key_string_values(key: &RegistryKey) -> Result<Vec<RegistryValue>, RegistryError> {
        let mut values = collect_enumerated_strings(|index| read_enum_value(key, index))?;
        if values.is_empty() {
            values = read_numeric_subkey_values(key)?;
        }
        Ok(values)
    }

    fn read_fl_search_paths(
        hive: RegistryHive,
        view: RegistryView,
    ) -> Result<Vec<RegistryValue>, RegistryError> {
        let Some(key) = open_key(hive, FL_SEARCH_PATHS_KEY, view)? else {
            return Ok(Vec::new());
        };
        let mut values = read_key_string_values(&key)?;
        if values.len() < MAX_ENUM_ENTRIES as usize {
            let list_name = wide_null(FL_SEARCH_LIST_SUBKEY);
            let mut list_raw: HKEY = null_mut();
            // SAFETY: opening the fixed "List" child of the allowlisted FL
            // Studio search-path key in the same registry view.
            let status =
                unsafe { RegOpenKeyExW(key.0, list_name.as_ptr(), 0, KEY_READ, &mut list_raw) };
            match status {
                0 if !list_raw.is_null() => {
                    let list_key = RegistryKey(list_raw);
                    for value in read_key_string_values(&list_key)? {
                        if values.len() >= MAX_ENUM_ENTRIES as usize {
                            return Err(RegistryError::TooLong);
                        }
                        values.push(value);
                    }
                }
                ERROR_FILE_NOT_FOUND
                | ERROR_PATH_NOT_FOUND
                | ERROR_INVALID_PARAMETER
                | ERROR_NOT_SUPPORTED => {}
                other => return Err(map_registry_error(other)),
            }
        }
        Ok(values)
    }

    /// Concrete read-only Windows registry adapter with explicit views.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct WindowsRegistry;

    impl WindowsRegistry {
        pub const fn new() -> Self {
            Self
        }
    }

    impl RegistryPort for WindowsRegistry {
        fn read_vst2_path(
            &mut self,
            hive: RegistryHive,
            view: RegistryView,
        ) -> Result<Option<RegistryValue>, RegistryError> {
            let Some(key) = open_key(hive, VST_KEY, view)? else {
                return Ok(None);
            };
            read_value(&key, VST_VALUE)
        }

        fn read_fl_studio_search_paths(
            &mut self,
            hive: RegistryHive,
            view: RegistryView,
        ) -> Result<Vec<RegistryValue>, RegistryError> {
            read_fl_search_paths(hive, view)
        }

        fn read_fl_studio_install_path(
            &mut self,
            hive: RegistryHive,
            view: RegistryView,
        ) -> Result<Option<RegistryValue>, RegistryError> {
            let Some(key) = open_key(hive, FL_PATHS_KEY, view)? else {
                return Ok(None);
            };
            read_value(&key, FL_INSTALL_VALUE)
        }
    }
}

#[cfg(windows)]
pub use windows_impl::WindowsRegistry;
