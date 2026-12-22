//! Conservative boundary syntax for export locators (ADR-007 forms).

use crate::AudioExportFormat;

pub const MAX_LOCATOR_BYTES: usize = 32 * 1024;
pub const MAX_LOCATOR_COMPONENTS: usize = 64;
pub const MAX_COMPONENT_UTF16: usize = 255;
pub const MAX_DISPLAY_FILENAME_BYTES: usize = 1024;
pub const MAX_DISPLAY_FILENAME_UTF16: usize = 255;

/// Fixed path-syntax rejection reasons. No rejected text is retained here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocatorError {
    Empty,
    TooLong,
    TooDeep,
    AbsoluteOrSeparator,
    DriveOrAlternateStream,
    ParentOrCurrent,
    ControlOrBidi,
    Placeholder,
    InvalidCharacter,
    TrailingDotOrSpace,
    ShortNameAlias,
    ReservedName,
    UnsupportedExtension,
}

/// A validated boundary-owned root-relative export locator.
///
/// The spelling is case-preserving and uses `\` separators. This type
/// deliberately has no `Debug`, `Serialize`, or `Deserialize`: locators are
/// private device-local filesystem data, not diagnostic or IPC text.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportLocator(String);

impl ExportLocator {
    pub fn parse(value: &str) -> Result<Self, LocatorError> {
        validate_relative_locator(value)?;
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn filename(&self) -> &str {
        self.0
            .rsplit('\\')
            .next()
            .expect("a validated locator always has a final component")
    }

    pub fn format(&self) -> AudioExportFormat {
        AudioExportFormat::from_filename(self.filename())
            .expect("a validated locator has a supported extension")
    }
}

/// Validate a root-relative boundary locator without touching the filesystem.
///
/// Rejects absolute, UNC, extended-device (`\\?\`), drive, URL, alternate
/// stream, dot/parent, empty-component, wildcard, reserved-device-name,
/// trailing-dot/space, short-name (`~`), placeholder (`%` / leading `$`),
/// control/bidi/separator, over-depth, and over-size forms. Only ordinary `.wav`,
/// `.mp3`, and `.flac` final components are accepted.
pub fn validate_relative_locator(value: &str) -> Result<AudioExportFormat, LocatorError> {
    if value.is_empty() {
        return Err(LocatorError::Empty);
    }
    if value.len() > MAX_LOCATOR_BYTES {
        return Err(LocatorError::TooLong);
    }
    if value.starts_with(['\\', '/']) {
        return Err(LocatorError::AbsoluteOrSeparator);
    }
    if value.contains('/') || value.contains("://") {
        return Err(LocatorError::AbsoluteOrSeparator);
    }
    let components: Vec<&str> = value.split('\\').collect();
    if components.is_empty() || components.len() > MAX_LOCATOR_COMPONENTS {
        return Err(LocatorError::TooDeep);
    }
    if components.iter().any(|component| component.is_empty()) {
        return Err(LocatorError::Empty);
    }
    for component in &components {
        validate_component(component)?;
    }
    let filename = components.last().copied().unwrap_or_default();
    let Some((_, extension)) = filename.rsplit_once('.') else {
        return Err(LocatorError::UnsupportedExtension);
    };
    AudioExportFormat::from_extension(extension).ok_or(LocatorError::UnsupportedExtension)
}

fn validate_component(component: &str) -> Result<(), LocatorError> {
    if component.is_empty() {
        return Err(LocatorError::Empty);
    }
    if component.contains(['/', '\\']) {
        return Err(LocatorError::AbsoluteOrSeparator);
    }
    if component == "." || component == ".." {
        return Err(LocatorError::ParentOrCurrent);
    }
    if component.contains(':') {
        return Err(LocatorError::DriveOrAlternateStream);
    }
    if component.chars().any(unsafe_control) {
        return Err(LocatorError::ControlOrBidi);
    }
    if component.contains('%')
        || component.starts_with('$')
        || component.contains("${")
        || component.contains("%FL")
    {
        return Err(LocatorError::Placeholder);
    }
    if component
        .chars()
        .any(|character| matches!(character, '<' | '>' | '"' | '|' | '?' | '*'))
    {
        return Err(LocatorError::InvalidCharacter);
    }
    if component.ends_with('.') || component.ends_with(' ') {
        return Err(LocatorError::TrailingDotOrSpace);
    }
    if component.contains('~') {
        return Err(LocatorError::ShortNameAlias);
    }
    if component.encode_utf16().count() > MAX_COMPONENT_UTF16 {
        return Err(LocatorError::TooLong);
    }
    if reserved(component) {
        return Err(LocatorError::ReservedName);
    }
    Ok(())
}

/// Validate a bounded display filename derived from an accepted locator.
///
/// Display filenames are approved UI labels, bounded as UTF-16 and UTF-8 text;
/// they never become a filesystem path or HTML. Unicode letters and symbols
/// stay literal; control/bidi/separator characters and path separators are
/// rejected so a label cannot reorder surrounding UI, introduce hidden line
/// breaks, or smuggle a multi-component path.
pub fn validate_display_filename(value: &str) -> Result<(), LocatorError> {
    if value.is_empty() {
        return Err(LocatorError::Empty);
    }
    if value.len() > MAX_DISPLAY_FILENAME_BYTES
        || value.encode_utf16().count() > MAX_DISPLAY_FILENAME_UTF16
    {
        return Err(LocatorError::TooLong);
    }
    validate_component(value)?;
    let Some((_, extension)) = value.rsplit_once('.') else {
        return Err(LocatorError::UnsupportedExtension);
    };
    AudioExportFormat::from_extension(extension).ok_or(LocatorError::UnsupportedExtension)?;
    Ok(())
}

pub(crate) fn unsafe_control(character: char) -> bool {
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

fn reserved(component: &str) -> bool {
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
