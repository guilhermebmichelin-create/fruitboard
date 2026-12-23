//! Bounded safe-text validation for matcher metadata and evidence.

/// Maximum UTF-8 bytes retained in an evidence text label.
pub const MAX_EVIDENCE_TEXT_BYTES: usize = 256;

/// Maximum UTF-16 units retained in an evidence text label.
pub const MAX_EVIDENCE_TEXT_UTF16: usize = 128;

const MAX_DISPLAY_TEXT_BYTES: usize = 1024;
const MAX_DISPLAY_TEXT_UTF16: usize = 255;
const MAX_COMPONENT_UTF16: usize = 255;

fn unsafe_control(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

fn forbidden_component_character(character: char) -> bool {
    unsafe_control(character)
        || matches!(
            character,
            '/' | '\\'
                | ':'
                | '<'
                | '>'
                | '"'
                | '|'
                | '?'
                | '*'
                | '\u{ff0f}'
                | '\u{ff3c}'
                | '\u{ff1a}'
                | '\u{ff1c}'
                | '\u{ff1e}'
                | '\u{ff02}'
                | '\u{ff5c}'
                | '\u{ff1f}'
                | '\u{ff0a}'
        )
}

fn reserved_name(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

fn safe_component_shape(value: &str, max_utf16: usize) -> bool {
    !value.is_empty()
        && value.len() <= MAX_DISPLAY_TEXT_BYTES
        && value.encode_utf16().count() <= max_utf16
        && !value.chars().any(forbidden_component_character)
        && !value.contains('%')
        && !value.starts_with('$')
        && !value.contains("${")
        && !value.ends_with('.')
        && !value.ends_with(' ')
        && !value.contains('~')
        && !reserved_name(value)
}

/// Project display filenames are bounded text labels only. Path separators,
/// markup/URL punctuation, controls, line/paragraph separators, bidi format
/// controls, placeholders, and oversized text are rejected rather than
/// interpreted.
pub fn validate_project_display_text(value: &str) -> bool {
    safe_component_shape(value, MAX_DISPLAY_TEXT_UTF16)
}

pub(super) fn valid_candidate_display_text(value: &str) -> bool {
    safe_component_shape(value, MAX_DISPLAY_TEXT_UTF16)
}

pub(super) fn valid_folder_component(value: &str) -> bool {
    value != "." && value != ".." && safe_component_shape(value, MAX_COMPONENT_UTF16)
}

pub(super) fn bound_evidence_text(value: &str) -> String {
    let mut output = String::new();
    let mut utf16 = 0usize;
    for character in value.chars() {
        let units = character.len_utf16();
        if output.len() + character.len_utf8() > MAX_EVIDENCE_TEXT_BYTES
            || utf16 + units > MAX_EVIDENCE_TEXT_UTF16
        {
            break;
        }
        output.push(character);
        utf16 += units;
    }
    output
}

pub(super) fn valid_evidence_text(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_EVIDENCE_TEXT_BYTES
        && value.encode_utf16().count() <= MAX_EVIDENCE_TEXT_UTF16
        && !value.chars().any(forbidden_component_character)
        && !value.contains("%")
        && !value.starts_with('$')
        && !value.contains("://")
}
