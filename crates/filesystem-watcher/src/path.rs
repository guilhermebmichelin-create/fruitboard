//! Relative-path and notification-action types for the watcher boundary.
//!
//! OS notification payloads are reduced to validated root-relative path bytes
//! plus an action code before they can enter any public type. Absolute-shaped,
//! traversal-shaped, or otherwise invalid path bytes are never surfaced: the
//! record is counted as obscured activity and dropped. No public type can
//! carry an absolute path.

use std::fmt;

/// Windows `FILE_ACTION_*` notification action codes (`winnt.h`). Kept local
/// so the pure parser below stays cross-platform and dependency-free.
pub(crate) const FILE_ACTION_ADDED: u32 = 0x0000_0001;
pub(crate) const FILE_ACTION_REMOVED: u32 = 0x0000_0002;
pub(crate) const FILE_ACTION_MODIFIED: u32 = 0x0000_0003;
pub(crate) const FILE_ACTION_RENAMED_OLD_NAME: u32 = 0x0000_0004;
pub(crate) const FILE_ACTION_RENAMED_NEW_NAME: u32 = 0x0000_0005;

/// Maximum validated relative-path byte length. Matches the reconciliation
/// core's per-path bound so hints can never exceed downstream limits.
pub const MAX_RELATIVE_PATH_BYTES: usize = 32_768;

/// Why a root-relative path was rejected. Never echoes the rejected bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativePathRejected {
    Empty,
    TooLong,
    NotUtf8,
    RootedOrAbsolute,
    ColonOrNul,
    DotComponent,
    IllegalCharacter,
    ReservedName,
}

/// A validated, root-relative notification path.
///
/// The bytes are the root-relative name as reported by the OS boundary,
/// converted to UTF-8 (invalid surrogates become U+FFFD, never a panic).
/// Validation rejects anything that could read as absolute or escape the
/// root, so no public type in this crate can carry an absolute path. The
/// [`fmt::Debug`] implementation redacts the bytes: hints must never leak
/// user-visible names into logs.
#[derive(Clone, PartialEq, Eq)]
pub struct RelativePath {
    bytes: Vec<u8>,
}

impl RelativePath {
    /// Validates and wraps root-relative path bytes. Mirrors the
    /// reconciliation core's defensive rejection rules, plus the workspace
    /// Win32 spelling policy shared with plugin-inventory and
    /// sample-presence: components ending in a dot or space (which Win32
    /// strips, collapsing `.. ` onto the parent component), Win32-illegal
    /// characters, ASCII/Unicode controls, bidi format characters, line and
    /// paragraph separators, and reserved device names (including `COM0` and
    /// `LPT0`) are rejected.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, RelativePathRejected> {
        if bytes.is_empty() {
            return Err(RelativePathRejected::Empty);
        }
        if bytes.len() > MAX_RELATIVE_PATH_BYTES {
            return Err(RelativePathRejected::TooLong);
        }
        if matches!(bytes.first(), Some(b'/' | b'\\')) {
            return Err(RelativePathRejected::RootedOrAbsolute);
        }
        if bytes.contains(&b':') || bytes.contains(&0) {
            return Err(RelativePathRejected::ColonOrNul);
        }
        let text = std::str::from_utf8(&bytes).map_err(|_| RelativePathRejected::NotUtf8)?;
        if text.chars().any(unsafe_path_character) {
            return Err(RelativePathRejected::IllegalCharacter);
        }
        for component in text.split(['/', '\\']) {
            if component.is_empty()
                || component == "."
                || component == ".."
                || component.ends_with(['.', ' '])
            {
                return Err(RelativePathRejected::DotComponent);
            }
            if is_reserved_name(component) {
                return Err(RelativePathRejected::ReservedName);
            }
        }
        Ok(Self { bytes })
    }

    /// The validated root-relative path bytes. Opaque by contract: consumers
    /// must not interpret them; they are hints, not state.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl fmt::Debug for RelativePath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "RelativePath({} bytes)", self.bytes.len())
    }
}

/// A Windows notification action code, mapped from `FILE_ACTION_*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotifyAction {
    Added,
    Removed,
    Modified,
    RenamedOldName,
    RenamedNewName,
}

impl NotifyAction {
    pub(crate) fn from_code(code: u32) -> Option<Self> {
        match code {
            FILE_ACTION_ADDED => Some(Self::Added),
            FILE_ACTION_REMOVED => Some(Self::Removed),
            FILE_ACTION_MODIFIED => Some(Self::Modified),
            FILE_ACTION_RENAMED_OLD_NAME => Some(Self::RenamedOldName),
            FILE_ACTION_RENAMED_NEW_NAME => Some(Self::RenamedNewName),
            _ => None,
        }
    }
}

/// One raw watcher observation: only relative-path bytes plus an action code.
/// `Obscured` records activity that could not be surfaced (unknown action
/// code or invalid path bytes); it never carries path bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RawEvent {
    Change {
        action: NotifyAction,
        relative_path: RelativePath,
    },
    Obscured,
}

/// Result of parsing one ReadDirectoryChangesW result buffer.
pub(crate) struct ParsedBatch {
    /// One queued item per visited record; every record becomes activity.
    pub events: Vec<RawEvent>,
    /// Records surfaced as [`RawEvent::Obscured`].
    pub obscured: u64,
    /// The chain was malformed or overran the buffer; some records may not
    /// have been visited, so coverage is uncertain.
    pub truncated: bool,
}

/// Parses a ReadDirectoryChangesW `FILE_NOTIFY_INFORMATION` chain (DWORD-
/// chained records) defensively. Malformed offsets stop the walk and mark the
/// batch truncated rather than trusting unverified lengths.
pub(crate) fn parse_notify_buffer(buffer: &[u8]) -> ParsedBatch {
    if buffer.is_empty() {
        return ParsedBatch {
            events: Vec::new(),
            obscured: 0,
            truncated: false,
        };
    }
    let mut events = Vec::new();
    let mut obscured = 0;
    let mut truncated = false;
    let mut offset = 0usize;
    loop {
        if buffer.len() - offset < 12 {
            truncated = true;
            break;
        }
        let next_entry_offset =
            u32::from_le_bytes(buffer[offset..offset + 4].try_into().expect("4-byte slice"));
        let action = u32::from_le_bytes(
            buffer[offset + 4..offset + 8]
                .try_into()
                .expect("4-byte slice"),
        );
        let name_length = u32::from_le_bytes(
            buffer[offset + 8..offset + 12]
                .try_into()
                .expect("4-byte slice"),
        ) as usize;
        let name_start = offset + 12;
        let Some(name_end) = name_start.checked_add(name_length) else {
            truncated = true;
            break;
        };
        if name_end > buffer.len() {
            truncated = true;
            break;
        }
        // Validate the chain link before trusting this record: a name span
        // reaching past the next record's header means the bytes would be
        // read twice under two interpretations.
        let step = next_entry_offset as usize;
        if next_entry_offset != 0
            && (step < 12
                || !step.is_multiple_of(4)
                || offset
                    .checked_add(step)
                    .is_none_or(|end| end > buffer.len() || name_end > end))
        {
            truncated = true;
            break;
        }
        match parse_record(action, &buffer[name_start..name_end]) {
            Some(event) => events.push(event),
            None => {
                obscured += 1;
                events.push(RawEvent::Obscured);
            }
        }

        if next_entry_offset == 0 {
            if name_end < buffer.len() {
                truncated = true;
            }
            break;
        }
        offset += step;
    }
    ParsedBatch {
        events,
        obscured,
        truncated,
    }
}

fn parse_record(action: u32, name_bytes: &[u8]) -> Option<RawEvent> {
    let (pairs, remainder) = name_bytes.as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    let action = NotifyAction::from_code(action)?;
    // Strict decoding: unpaired surrogates obscure the record instead of
    // collapsing onto a genuine U+FFFD name. These bytes are hints, never
    // state; obscured activity still raises a reconciliation hint.
    let units: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
    let text = String::from_utf16(&units).ok()?;
    match RelativePath::from_bytes(text.into_bytes()) {
        Ok(relative_path) => Some(RawEvent::Change {
            action,
            relative_path,
        }),
        Err(_) => None,
    }
}

/// Win32-illegal ASCII characters plus C0/C1 controls, bidi/format controls,
/// and Unicode line/paragraph separators. Mirrors the workspace path policy.
fn unsafe_path_character(character: char) -> bool {
    character.is_control()
        || matches!(character, '<' | '>' | '"' | '|' | '?' | '*' | '~')
        || matches!(
            character,
            '\u{061c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

/// Win32 reserved device names, compared on the pre-extension stem
/// (case-insensitive, trailing spaces ignored). Mirrors the reserved-device
/// policy in sample-presence and plugin-inventory: COM0/LPT0 and the
/// superscript digit aliases are included.
fn is_reserved_name(component: &str) -> bool {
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
                "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // --- Regression tests: Win32 trailing dot/space aliasing ---
    // Win32 path formation strips trailing dots/spaces from components, so
    // ".. " collapses to the parent component. Mirrors the rejection policy
    // in plugin-inventory traversal and sample-presence path parsing.

    #[test]
    fn trailing_dot_or_space_components_are_rejected() {
        for bad in [
            ".. /evil.flp",
            "a/.. /b",
            "a/.../b",
            "a/. /b",
            "a/ /b",
            "dir./file.flp",
        ] {
            assert_eq!(
                RelativePath::from_bytes(bad.as_bytes().to_vec()),
                Err(RelativePathRejected::DotComponent),
                "{bad}"
            );
        }
    }

    #[test]
    fn win32_illegal_characters_are_rejected() {
        for bad in [
            "a<b>.flp", "a|b.flp", "a?b.flp", "a\"b.flp", "a*b.flp", "a~b.flp",
        ] {
            assert_eq!(
                RelativePath::from_bytes(bad.as_bytes().to_vec()),
                Err(RelativePathRejected::IllegalCharacter),
                "{bad}"
            );
        }
        for control in [0x07u8, 0x1F, 0x7F] {
            assert_eq!(
                RelativePath::from_bytes(vec![b'a', control, b'b']),
                Err(RelativePathRejected::IllegalCharacter),
                "{control:#04x}"
            );
        }
    }

    #[test]
    fn reserved_device_names_are_rejected() {
        for bad in ["con.txt", "dir\\AUX", "com1", "LPT9.dat"] {
            assert_eq!(
                RelativePath::from_bytes(bad.as_bytes().to_vec()),
                Err(RelativePathRejected::ReservedName),
                "{bad}"
            );
        }
        // Bare stems and trailing-space stems are reserved spellings too;
        // the trailing-space form is caught by the dot/space rule first.
        assert_eq!(
            RelativePath::from_bytes(b"CON".to_vec()),
            Err(RelativePathRejected::ReservedName)
        );
        assert_eq!(
            RelativePath::from_bytes(b"NUL ".to_vec()),
            Err(RelativePathRejected::DotComponent)
        );
    }

    #[test]
    fn reserved_device_zero_and_trailing_space_alias_names_are_rejected() {
        for bad in [
            "COM0",
            "LPT0",
            "dir\\com0.flp",
            "LPT0 .flp",
            "COM0.vst3",
            "lpt0.dat",
        ] {
            assert_eq!(
                RelativePath::from_bytes(bad.as_bytes().to_vec()),
                Err(RelativePathRejected::ReservedName),
                "{bad}"
            );
        }
        for good in ["COM10.flp", "LPT00.flp", "com0a.flp", "lpt0x.flp"] {
            assert!(
                RelativePath::from_bytes(good.as_bytes().to_vec()).is_ok(),
                "{good}"
            );
        }
    }

    #[test]
    fn unicode_controls_bidi_and_separators_are_rejected() {
        for bad in [
            '\u{0085}', '\u{061c}', '\u{200b}', '\u{200e}', '\u{200f}', '\u{2028}', '\u{2029}',
            '\u{202a}', '\u{202e}', '\u{2060}', '\u{2066}', '\u{206f}', '\u{feff}',
        ] {
            let path = format!("dir\\a{bad}b.flp");
            assert_eq!(
                RelativePath::from_bytes(path.into_bytes()),
                Err(RelativePathRejected::IllegalCharacter),
                "U+{:04X}",
                bad as u32
            );
        }
        for good in ["Mélodie.flp", "曲\\song.flp", "emoji 🎵.flp"] {
            assert!(
                RelativePath::from_bytes(good.as_bytes().to_vec()).is_ok(),
                "{good}"
            );
        }
    }

    #[test]
    fn reserved_zero_and_format_control_names_are_obscured_not_surfaced() {
        for name in ["COM0.flp", "LPT0.flp", "dir\\song\u{202e}.flp"] {
            let buffer = record(FILE_ACTION_ADDED, &units(name), 0);
            let batch = parse_notify_buffer(&buffer);
            assert_eq!(batch.events, [RawEvent::Obscured], "{name}");
            assert_eq!(batch.obscured, 1);
            assert!(!batch.truncated);
        }
    }

    #[test]
    fn ordinary_names_with_interior_spaces_stay_accepted() {
        for good in ["my song.flp", "dir with spaces\\a b.flp", "song (live).flp"] {
            assert!(
                RelativePath::from_bytes(good.as_bytes().to_vec()).is_ok(),
                "{good}"
            );
        }
    }

    fn record(action: u32, name_units: &[u16], next_entry_offset: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&next_entry_offset.to_le_bytes());
        bytes.extend_from_slice(&action.to_le_bytes());
        bytes.extend_from_slice(&((name_units.len() * 2) as u32).to_le_bytes());
        for unit in name_units {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
        // Non-final records are DWORD-aligned in a real chain; the final
        // record ends exactly at its transferred name end.
        if next_entry_offset != 0 {
            while !bytes.len().is_multiple_of(4) {
                bytes.push(0);
            }
        }
        bytes
    }

    fn units(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn unpaired_surrogate_name_is_obscured_not_lossy_accepted() {
        let batch = parse_notify_buffer(&record(FILE_ACTION_ADDED, &[0xD800], 0));
        assert_eq!(batch.events, [RawEvent::Obscured]);
        assert_eq!(batch.obscured, 1);
    }

    #[test]
    fn overlapping_name_span_truncates_batch_without_double_reading() {
        // Record 0 declares next=12 but a 24-byte name, spanning record 1's
        // header. The malformed chain must truncate fail-closed.
        let mut buffer = record(FILE_ACTION_ADDED, &[0x61; 12], 12);
        buffer.extend_from_slice(&record(FILE_ACTION_ADDED, &units("b.flp"), 0));
        let batch = parse_notify_buffer(&buffer);
        assert!(batch.truncated);
        assert!(batch.events.is_empty());
    }

    #[test]
    fn unconsumed_tail_after_final_record_truncates_batch() {
        let mut buffer = record(FILE_ACTION_ADDED, &units("a.flp"), 0);
        buffer.extend_from_slice(&[0xEE; 4]);
        let batch = parse_notify_buffer(&buffer);
        assert!(batch.truncated);
        assert_eq!(batch.events.len(), 1);
    }

    #[test]
    fn well_formed_chain_still_parses_all_records() {
        // Placeholder nonzero offset pads the record; patch in the real one.
        let mut buffer = record(FILE_ACTION_ADDED, &units("a.flp"), 16);
        let first_len = buffer.len() as u32;
        buffer[0..4].copy_from_slice(&first_len.to_le_bytes());
        buffer.extend_from_slice(&record(FILE_ACTION_REMOVED, &units("dir/b.flp"), 0));
        let batch = parse_notify_buffer(&buffer);
        assert!(!batch.truncated);
        assert_eq!(batch.events.len(), 2);
        assert_eq!(batch.obscured, 0);
    }
}
