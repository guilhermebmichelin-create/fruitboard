//! Fixed resource budgets for one installed-plugin inventory refresh.
//!
//! These are operational safety limits, not measured performance claims. A
//! caller may lower a budget for a deterministic test or a conservative host,
//! but cannot raise a field above the acceptance constant in this module.

/// Maximum active roots (standard, hinted, environment, and user-added) in one
/// refresh.
pub const MAX_ACTIVE_ROOTS: usize = 64;

/// Maximum directory depth beneath one root (root entries are depth one).
pub const MAX_DIRECTORY_DEPTH: usize = 16;

/// Maximum directory entries visited across one refresh.
pub const MAX_VISITED_ENTRIES: usize = 100_000;

/// Maximum candidate artifacts discovered in one refresh.
pub const MAX_CANDIDATE_ARTIFACTS: usize = 10_000;

/// Maximum UTF-16 code units in one root path.
pub const MAX_ROOT_PATH_UTF16: usize = 4_096;

/// Maximum aggregate UTF-16 code units across all visited path spellings in one
/// refresh (about 8 MiB of UTF-16 path text).
pub const MAX_TOTAL_PATH_UTF16: usize = 4 * 1024 * 1024;

/// Maximum size of one `moduleinfo.json` sidecar accepted before reading.
pub const MAX_MODULEINFO_BYTES: usize = 256 * 1024;

/// Maximum declared classes accepted from one module metadata document.
pub const MAX_DECLARED_CLASSES_PER_MODULE: usize = 256;

/// Maximum UTF-8 bytes in one stored or displayed metadata string.
pub const MAX_DISPLAY_TEXT_BYTES: usize = 256;

/// Maximum UTF-16 code units in one stored or displayed metadata string.
pub const MAX_DISPLAY_TEXT_UTF16: usize = 128;

/// Maximum items in one renderer page returned by a later storage/command
/// slice.
pub const RENDERER_PAGE_SIZE: usize = 100;

/// Cooperative monotonic discovery deadline for one refresh, in milliseconds.
pub const DISCOVERY_DEADLINE_MS: u64 = 60_000;

/// Maximum semicolon-separated `CLAP_PATH` hint text in UTF-16 code units:
/// 64 maximum-length paths plus the 63 separators between them.
pub const MAX_CLAP_PATH_HINT_UTF16: usize =
    MAX_ACTIVE_ROOTS * MAX_ROOT_PATH_UTF16 + (MAX_ACTIVE_ROOTS - 1);

/// Hard JSON5 parser nesting bound (containers).
pub const JSON5_MAX_DEPTH: usize = 32;

/// Hard JSON5 parser token bound across one document.
pub const JSON5_MAX_TOKENS: usize = 65_536;

/// Hard JSON5 decoded string length bound in UTF-8 bytes.
pub const JSON5_MAX_STRING_BYTES: usize = 8 * 1024;

/// Hard JSON5 numeric literal length bound in source characters.
pub const JSON5_MAX_NUMBER_CHARS: usize = 64;

/// Hard JSON5 decimal exponent magnitude bound.
pub const JSON5_MAX_EXPONENT: u32 = 308;

/// Hard sub-category entries accepted per declared class.
pub const MAX_SUB_CATEGORIES_PER_CLASS: usize = 64;

/// Enforceable refresh and metadata limits.
///
/// `Default` supplies the accepted limits. Validation rejects zero fields and
/// any value above the corresponding acceptance constant.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InventoryBudgets {
    pub max_active_roots: usize,
    pub max_directory_depth: usize,
    pub max_visited_entries: usize,
    pub max_candidate_artifacts: usize,
    pub max_root_path_utf16: usize,
    pub max_total_path_utf16: usize,
    pub max_moduleinfo_bytes: usize,
    pub max_declared_classes_per_module: usize,
    pub max_display_text_bytes: usize,
    pub max_display_text_utf16: usize,
    pub renderer_page_size: usize,
    pub discovery_deadline_ms: u64,
    pub json5_max_depth: usize,
    pub json5_max_tokens: usize,
    pub json5_max_string_bytes: usize,
    pub json5_max_number_chars: usize,
    pub json5_max_exponent: u32,
    pub max_sub_categories_per_class: usize,
}

impl Default for InventoryBudgets {
    fn default() -> Self {
        Self {
            max_active_roots: MAX_ACTIVE_ROOTS,
            max_directory_depth: MAX_DIRECTORY_DEPTH,
            max_visited_entries: MAX_VISITED_ENTRIES,
            max_candidate_artifacts: MAX_CANDIDATE_ARTIFACTS,
            max_root_path_utf16: MAX_ROOT_PATH_UTF16,
            max_total_path_utf16: MAX_TOTAL_PATH_UTF16,
            max_moduleinfo_bytes: MAX_MODULEINFO_BYTES,
            max_declared_classes_per_module: MAX_DECLARED_CLASSES_PER_MODULE,
            max_display_text_bytes: MAX_DISPLAY_TEXT_BYTES,
            max_display_text_utf16: MAX_DISPLAY_TEXT_UTF16,
            renderer_page_size: RENDERER_PAGE_SIZE,
            discovery_deadline_ms: DISCOVERY_DEADLINE_MS,
            json5_max_depth: JSON5_MAX_DEPTH,
            json5_max_tokens: JSON5_MAX_TOKENS,
            json5_max_string_bytes: JSON5_MAX_STRING_BYTES,
            json5_max_number_chars: JSON5_MAX_NUMBER_CHARS,
            json5_max_exponent: JSON5_MAX_EXPONENT,
            max_sub_categories_per_class: MAX_SUB_CATEGORIES_PER_CLASS,
        }
    }
}

impl InventoryBudgets {
    /// True when every field is nonzero and no field exceeds its fixed maximum.
    pub fn validate(&self) -> bool {
        self.max_active_roots > 0
            && self.max_active_roots <= MAX_ACTIVE_ROOTS
            && self.max_directory_depth > 0
            && self.max_directory_depth <= MAX_DIRECTORY_DEPTH
            && self.max_visited_entries > 0
            && self.max_visited_entries <= MAX_VISITED_ENTRIES
            && self.max_candidate_artifacts > 0
            && self.max_candidate_artifacts <= MAX_CANDIDATE_ARTIFACTS
            && self.max_root_path_utf16 > 0
            && self.max_root_path_utf16 <= MAX_ROOT_PATH_UTF16
            && self.max_total_path_utf16 > 0
            && self.max_total_path_utf16 <= MAX_TOTAL_PATH_UTF16
            && self.max_moduleinfo_bytes > 0
            && self.max_moduleinfo_bytes <= MAX_MODULEINFO_BYTES
            && self.max_declared_classes_per_module > 0
            && self.max_declared_classes_per_module <= MAX_DECLARED_CLASSES_PER_MODULE
            && self.max_display_text_bytes > 0
            && self.max_display_text_bytes <= MAX_DISPLAY_TEXT_BYTES
            && self.max_display_text_utf16 > 0
            && self.max_display_text_utf16 <= MAX_DISPLAY_TEXT_UTF16
            && self.renderer_page_size > 0
            && self.renderer_page_size <= RENDERER_PAGE_SIZE
            && self.discovery_deadline_ms > 0
            && self.discovery_deadline_ms <= DISCOVERY_DEADLINE_MS
            && self.json5_max_depth > 0
            && self.json5_max_depth <= JSON5_MAX_DEPTH
            && self.json5_max_tokens > 0
            && self.json5_max_tokens <= JSON5_MAX_TOKENS
            && self.json5_max_string_bytes > 0
            && self.json5_max_string_bytes <= JSON5_MAX_STRING_BYTES
            && self.json5_max_number_chars > 0
            && self.json5_max_number_chars <= JSON5_MAX_NUMBER_CHARS
            && self.json5_max_exponent > 0
            && self.json5_max_exponent <= JSON5_MAX_EXPONENT
            && self.max_sub_categories_per_class > 0
            && self.max_sub_categories_per_class <= MAX_SUB_CATEGORIES_PER_CLASS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::traversal::{PathListError, parse_clap_path_hint};

    #[test]
    fn clap_path_hint_bound_is_exactly_the_maximum_valid_list() {
        let mut path = String::from("C:\\");
        for index in 0..16 {
            if index > 0 {
                path.push('\\');
            }
            let length = if index == 15 { 253 } else { 255 };
            path.push_str(&"a".repeat(length));
        }
        assert_eq!(path.encode_utf16().count(), MAX_ROOT_PATH_UTF16);
        assert!(crate::traversal::RootPath::parse(&path).is_ok());
        let max_list = vec![path.as_str(); MAX_ACTIVE_ROOTS].join(";");
        assert_eq!(max_list.encode_utf16().count(), MAX_CLAP_PATH_HINT_UTF16);
        assert_eq!(
            parse_clap_path_hint(&max_list).unwrap().len(),
            MAX_ACTIVE_ROOTS
        );

        let over_list = format!("a{max_list}");
        assert_eq!(
            over_list.encode_utf16().count(),
            MAX_CLAP_PATH_HINT_UTF16 + 1
        );
        assert_eq!(
            parse_clap_path_hint(&over_list),
            Err(PathListError::TooLong)
        );
    }
}
