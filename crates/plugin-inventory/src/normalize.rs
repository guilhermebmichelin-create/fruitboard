//! Display-only text normalization, inert-text escaping, canonical VST3 class
//! UID normalization, and allowlisted kind derivation.
//!
//! None of these helpers folds case, applies Unicode compatibility
//! normalization, strips version suffixes, merges vendors, or changes a plugin
//! format. Trimming and truncation produce bounded display text only.

use crate::budgets::{InventoryBudgets, MAX_DISPLAY_TEXT_BYTES, MAX_DISPLAY_TEXT_UTF16};
use crate::model::PluginKind;
use std::fmt;

/// Display text guaranteed to fit both the UTF-8 byte and UTF-16 code-unit
/// limits. The inner spelling is preserved apart from surrounding-whitespace
/// trimming and char-boundary truncation.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct BoundedText(String);

impl BoundedText {
    pub(crate) fn from_normalized(value: String) -> Self {
        Self(value)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn len_bytes(&self) -> usize {
        self.0.len()
    }

    pub fn len_utf16(&self) -> usize {
        self.0.encode_utf16().count()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl AsRef<str> for BoundedText {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BoundedText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl fmt::Debug for BoundedText {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("BoundedText").field(&self.0).finish()
    }
}

/// Trim surrounding whitespace and bound display text using the fixed default
/// limits.
pub fn normalize_display_text(value: &str) -> BoundedText {
    normalize_display_text_limited(value, MAX_DISPLAY_TEXT_BYTES, MAX_DISPLAY_TEXT_UTF16)
}

/// Trim surrounding whitespace and truncate at a character boundary so the
/// result fits both limits. No other text transformation is applied.
pub(crate) fn normalize_display_text_limited(
    value: &str,
    max_bytes: usize,
    max_utf16: usize,
) -> BoundedText {
    let max_bytes = max_bytes.min(MAX_DISPLAY_TEXT_BYTES);
    let max_utf16 = max_utf16.min(MAX_DISPLAY_TEXT_UTF16);
    let trimmed = value.trim();
    let mut output = String::new();
    let mut bytes = 0usize;
    let mut utf16 = 0usize;
    for character in trimmed.chars() {
        let next_bytes = bytes + character.len_utf8();
        let next_utf16 = utf16 + character.len_utf16();
        if next_bytes > max_bytes || next_utf16 > max_utf16 {
            break;
        }
        output.push(character);
        bytes = next_bytes;
        utf16 = next_utf16;
    }
    BoundedText::from_normalized(output)
}

/// Normalize display text with an explicit budget.
pub fn normalize_display_text_with_budgets(value: &str, budgets: &InventoryBudgets) -> BoundedText {
    normalize_display_text_limited(
        value,
        budgets.max_display_text_bytes,
        budgets.max_display_text_utf16,
    )
}

/// Make control and bidirectional formatting characters visible as lowercase
/// `\uXXXX` escapes while leaving all other text untouched.
///
/// The escaped ranges match the existing client display-label helper: C0, DEL,
/// C1, U+061C, U+200E..=U+200F, U+2028..=U+202E, and U+2066..=U+2069.
pub fn escape_inert_text(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(value.len());
    for character in value.chars() {
        if inert_escape_required(character) {
            let code = character as u32;
            output.push('\\');
            output.push('u');
            output.push(HEX[((code >> 12) & 0xf) as usize] as char);
            output.push(HEX[((code >> 8) & 0xf) as usize] as char);
            output.push(HEX[((code >> 4) & 0xf) as usize] as char);
            output.push(HEX[(code & 0xf) as usize] as char);
        } else {
            output.push(character);
        }
    }
    output
}

fn inert_escape_required(character: char) -> bool {
    let code = character as u32;
    code < 0x20
        || (0x7f..=0x9f).contains(&code)
        || code == 0x061c
        || (0x200e..=0x200f).contains(&code)
        || (0x2028..=0x202e).contains(&code)
        || (0x2066..=0x2069).contains(&code)
}

/// Canonical VST3 class identity: `vst3:` followed by exactly 32 uppercase
/// hexadecimal characters.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct CanonicalClassUid(String);

impl CanonicalClassUid {
    /// Parse a 32-hex-digit VST3 class UID, accepting optional surrounding
    /// braces and hyphens. No whitespace, case folding beyond canonical hex
    /// digits, or prefix is accepted. At most 32 digits are materialized while
    /// scanning, so oversized malformed input cannot allocate in proportion to
    /// its full length before failing the length check.
    pub fn parse(value: &str) -> Result<Self, ClassUidError> {
        if value.is_empty() {
            return Err(ClassUidError::Empty);
        }
        let inner = if let Some(rest) = value.strip_prefix('{') {
            rest.strip_suffix('}').ok_or(ClassUidError::InvalidBraces)?
        } else {
            if value.contains('{') || value.contains('}') {
                return Err(ClassUidError::InvalidBraces);
            }
            value
        };
        let mut hex = String::with_capacity(32);
        let mut hex_digits = 0usize;
        for character in inner.chars() {
            if character == '-' {
                continue;
            }
            if !character.is_ascii_hexdigit() {
                return Err(ClassUidError::InvalidCharacter);
            }
            hex_digits += 1;
            if hex_digits <= 32 {
                hex.push(character.to_ascii_uppercase());
            }
        }
        if hex_digits != 32 {
            return Err(ClassUidError::WrongLength);
        }
        Ok(Self(format!("vst3:{hex}")))
    }

    /// Full canonical identity including the `vst3:` namespace.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The 32 uppercase hexadecimal digits without the namespace.
    pub fn hex(&self) -> &str {
        &self.0[5..]
    }
}

impl fmt::Debug for CanonicalClassUid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("CanonicalClassUid")
            .field(&self.0)
            .finish()
    }
}

impl fmt::Display for CanonicalClassUid {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ClassUidError {
    Empty,
    InvalidBraces,
    InvalidCharacter,
    WrongLength,
}

/// Derive plugin kind only from explicit allowlisted VST3 `Sub Categories`
/// values. Exact case-sensitive matches are required; conflicting or unknown
/// entries yield `Unknown`.
pub fn derive_plugin_kind<'a>(sub_categories: impl IntoIterator<Item = &'a str>) -> PluginKind {
    let mut instrument = false;
    let mut effect = false;
    for value in sub_categories {
        match value {
            "Instrument" | "Synth" => instrument = true,
            "Fx" => effect = true,
            _ => {}
        }
    }
    match (instrument, effect) {
        (true, false) => PluginKind::Instrument,
        (false, true) => PluginKind::Effect,
        _ => PluginKind::Unknown,
    }
}
