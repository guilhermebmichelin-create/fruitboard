//! Era detection from the saved-version string (event 199).
//!
//! The FLP envelope (`FLhd` + `FLdt` TLV event stream) has been stable since
//! the late 1990s; breaking framing changes are era-banded, not per build.
//! The era table below is the one recorded in
//! `docs/research/decision-generic-parser.md` and the
//! `FLP_PARSER.md` annotations of 2026-12-12. Intervals between documented
//! breaking changes inherit the previous era's framing properties; where the
//! sources disagree on an exact boundary (FL 11.5 text switch, FL 8.1 note
//! switch) the boundary here is the documented approximation and the
//! affected fields stay unverified unless separately qualified.
//!
//! Era detection only selects framing properties. It never qualifies a
//! field: layout-qualified extraction remains gated per field in the
//! walker, and an unknown era only ever yields the framing-independent
//! fields (saved version, base tempo, channel count) plus warnings.
//!
//! Resolved 2026-12-13 (see `docs/research/generic-parser-era-report-399.md`):
//! the UTF-16LE text switch is keyed at exactly FL 11.5, the boundary both
//! reference oracles implement (pyflp-community and flpkit compare the
//! first two version components against 11.5), and it never switches back
//! in later eras. Event 172 is not a fixed-width event in escape eras: it
//! is the escape byte for a following four-byte extended ID (see
//! [`event172_framing`]).

/// A documented FL format era, derived from the saved-version string.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Era {
    /// Major 1-5: baseline 20-byte notes, 28-byte playlist records,
    /// single-byte text.
    Fl1To5,
    /// Major 6-8: channel/mixer volume and pan scale changed (x100);
    /// framing otherwise inherited from FL1To5.
    Fl6To8,
    /// Major 9 to 11.4: notes 20->24 bytes, playlist 28->32 bytes
    /// (change recorded at FL 8.1.0; boundary approximate, sources differ).
    Fl9To11Early,
    /// Major 11.5 to 19: all text UTF-16LE except the version event
    /// (switch recorded at FL 11.5; some sources say FL 12).
    Fl11_5To19,
    /// Major 20: multiple arrangements; playlist tracks counted down
    /// from 499 instead of 198.
    Fl20,
    /// Major 21-23: playlist records 32->60 bytes.
    Fl21To23,
    /// Major 24-25: playlist records 60->80 bytes; event-id relocations
    /// (notes, levels). The event-172 extended-ID escape begins inside
    /// this era (first known at 25.2.3; see [`event172_framing`]).
    Fl2024To2025,
    /// Major 26: playlist records 80->88 bytes; clip offsets in ticks.
    Fl2026,
    /// Unparseable version, major 0, or a major beyond the documented
    /// table (future era). Only framing-independent fields are read.
    Unknown,
}

impl Era {
    /// Map a saved-version string such as `26.1.1.5547` to its era.
    /// Non-numeric or empty components yield `Era::Unknown`.
    pub fn from_version(version: &str) -> Self {
        let mut parts = version.split('.');
        let Some(major) = parts.next().and_then(|part| part.parse::<u32>().ok()) else {
            return Self::Unknown;
        };
        let minor = match parts.next() {
            Some(part) => match part.parse::<u32>() {
                Ok(minor) => minor,
                Err(_) => return Self::Unknown,
            },
            None => 0,
        };
        if parts.any(|part| part.parse::<u32>().is_err()) {
            return Self::Unknown;
        }
        match major {
            1..=5 => Self::Fl1To5,
            6..=8 => Self::Fl6To8,
            9..=10 => Self::Fl9To11Early,
            11 if minor < 5 => Self::Fl9To11Early,
            11..=19 => Self::Fl11_5To19,
            20 => Self::Fl20,
            21..=23 => Self::Fl21To23,
            24..=25 => Self::Fl2024To2025,
            26 => Self::Fl2026,
            _ => Self::Unknown,
        }
    }

    /// Stable wire name used in parser output and diagnostics.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fl1To5 => "FL1_TO_5",
            Self::Fl6To8 => "FL6_TO_8",
            Self::Fl9To11Early => "FL9_TO_11_EARLY",
            Self::Fl11_5To19 => "FL11_5_TO_19",
            Self::Fl20 => "FL20",
            Self::Fl21To23 => "FL21_TO_23",
            Self::Fl2024To2025 => "FL2024_TO_2025",
            Self::Fl2026 => "FL2026",
            Self::Unknown => "UNKNOWN",
        }
    }

    pub fn is_known(self) -> bool {
        self != Self::Unknown
    }

    /// Documented text encoding: UTF-16LE for every text event except the
    /// version event from FL 11.5 on. Earlier eras used single-byte text
    /// whose exact encoding is not documented here, so text is not decoded
    /// for them (or for unknown eras).
    pub fn text_is_utf16(self) -> bool {
        matches!(
            self,
            Self::Fl11_5To19 | Self::Fl20 | Self::Fl21To23 | Self::Fl2024To2025 | Self::Fl2026
        )
    }

    /// Documented playlist record stride in bytes. Only the FL2026
    /// 88-byte layout is interpreted by the walker today; the other
    /// strides are recorded so era reports can state the layout mismatch
    /// instead of guessing record offsets.
    pub fn playlist_record_bytes(self) -> Option<usize> {
        match self {
            Self::Fl1To5 | Self::Fl6To8 => Some(28),
            Self::Fl9To11Early | Self::Fl11_5To19 | Self::Fl20 => Some(32),
            Self::Fl21To23 => Some(60),
            Self::Fl2024To2025 => Some(80),
            Self::Fl2026 => Some(88),
            Self::Unknown => None,
        }
    }

    /// Documented saved-note record size in bytes (informational; note
    /// extraction today is qualified only for the FL2026 layout).
    pub fn note_record_bytes(self) -> Option<usize> {
        match self {
            Self::Fl1To5 | Self::Fl6To8 => Some(20),
            Self::Fl9To11Early
            | Self::Fl11_5To19
            | Self::Fl20
            | Self::Fl21To23
            | Self::Fl2024To2025
            | Self::Fl2026 => Some(24),
            Self::Unknown => None,
        }
    }
}

/// How event 172 (0xAC) is framed for a saved version.
///
/// In escape eras 172 has no payload of its own: it is followed by a
/// four-byte little-endian extended ID, and the ID's top nibble selects
/// the payload size class (0x0 byte, 0x4 word, 0x8 dword, 0xC
/// variable-length), exactly as the top bits of a one-byte ID do. The
/// 1-byte (flpkit) and 3-byte (flpdiff/ts-flp; the former corpus rule)
/// readings only stayed in step on the banner ID 0xC0000101 and the
/// byte-class ID 0x100 by accident, because the remaining ID bytes are
/// then re-read as events whose size classes happen to consume the same
/// span. The escape is first known in FL 25.2.3.5164 and in no known file
/// from 21.2.99 through 25.2.2, so the gate is the (major, minor, patch)
/// tuple 25.2.3 — the fourth component is platform-specific build
/// numbering and is not compared. Before the gate, 172 keeps the classic
/// dword-range framing (128-191: four payload bytes); the approved
/// 24.1/25.1 corpus files contain no 172 at an event boundary, so their
/// framing is unchanged. Evidence: `docs/research/generic-parser-era-report-399.md`
/// (FL Studio 2026 loader behavior, PyFLP PR #208 on FL 26.1.6 and
/// 25.2.5 saves, pyflp-community 2.3.0 extended-ID reading, and the
/// approved 26.1.0.5530 corpus escapes 0xC0000101/0x100).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event172Framing {
    /// 172 is followed by a four-byte extended ID (see above).
    Escape,
    /// 172 is a classic event with this many payload bytes.
    Fixed(usize),
}

pub fn event172_framing(version: &str) -> Event172Framing {
    if !crate::valid_saved_version(version) {
        return Event172Framing::Fixed(4);
    }
    let mut parts = version.split('.').map(|part| part.parse::<u32>().ok());
    let triple = (
        parts.next().flatten(),
        parts.next().flatten(),
        parts.next().flatten(),
    );
    match triple {
        (Some(major), Some(minor), Some(patch)) if (major, minor, patch) >= (25, 2, 3) => {
            Event172Framing::Escape
        }
        _ => Event172Framing::Fixed(4),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn documented_boundaries_map_to_eras() {
        for (version, era) in [
            ("1.0.0.0", Era::Fl1To5),
            ("5.2.0.1", Era::Fl1To5),
            ("6.0.0.0", Era::Fl6To8),
            ("8.1.0.0", Era::Fl6To8),
            ("9.0.0.0", Era::Fl9To11Early),
            ("11.4.0.0", Era::Fl9To11Early),
            ("11.5.0.0", Era::Fl11_5To19),
            ("12.0.0.0", Era::Fl11_5To19),
            ("19.0.0.0", Era::Fl11_5To19),
            ("20.8.4.2576", Era::Fl20),
            ("21.0.0.0", Era::Fl21To23),
            ("23.0.0.0", Era::Fl21To23),
            ("24.1.0.4225", Era::Fl2024To2025),
            ("25.1.3.4922", Era::Fl2024To2025),
            ("25.2.4.5242", Era::Fl2024To2025),
            ("26.1.0.5530", Era::Fl2026),
            ("26.1.1.5547", Era::Fl2026),
            ("27.0.0.0", Era::Unknown),
            ("99.0.0.0", Era::Unknown),
            ("0.0.0.0", Era::Unknown),
            ("", Era::Unknown),
            ("x.y.z", Era::Unknown),
        ] {
            assert_eq!(Era::from_version(version), era, "{version}");
        }
    }

    #[test]
    fn malformed_or_overflowing_components_do_not_inherit_a_known_era() {
        for version in [
            "26.",
            "26..1",
            "26.1.",
            "26.x",
            "11.x.0.0",
            "11.4294967296.0.0",
            "26.1.0.4294967296",
            ".26.0.0.0",
        ] {
            assert_eq!(Era::from_version(version), Era::Unknown, "{version}");
        }
    }

    #[test]
    fn text_encoding_switches_at_the_documented_era() {
        assert!(!Era::Fl9To11Early.text_is_utf16());
        assert!(Era::Fl11_5To19.text_is_utf16());
        assert!(Era::Fl2026.text_is_utf16());
        assert!(!Era::Unknown.text_is_utf16());
    }

    #[test]
    fn text_boundary_is_the_11_5_tuple_both_oracles_use() {
        // pyflp-community and flpkit both compare (major, minor) >= (11, 5);
        // the switch never reverses in later eras. Constructed-era mapping
        // only — no genuine 11.x save is in the corpus.
        for version in ["11.4.0.0", "11.4.9.9999", "11.0.0.0", "10.0.0.0", "9.0.0.0"] {
            assert!(
                !Era::from_version(version).text_is_utf16(),
                "{version} must stay single-byte"
            );
        }
        for version in [
            "11.5.0.0",
            "11.5.1.0",
            "11.10.0.0",
            "12.0.0.0",
            "12.9.1.0",
            "20.8.4.2576",
            "21.0.0.0",
            "24.1.0.4225",
            "25.2.4.5242",
            "26.1.1.5547",
        ] {
            assert!(
                Era::from_version(version).text_is_utf16(),
                "{version} must be UTF-16LE"
            );
        }
    }

    #[test]
    fn playlist_stride_matches_the_era_table() {
        assert_eq!(Era::Fl1To5.playlist_record_bytes(), Some(28));
        assert_eq!(Era::Fl9To11Early.playlist_record_bytes(), Some(32));
        assert_eq!(Era::Fl21To23.playlist_record_bytes(), Some(60));
        assert_eq!(Era::Fl2024To2025.playlist_record_bytes(), Some(80));
        assert_eq!(Era::Fl2026.playlist_record_bytes(), Some(88));
        assert_eq!(Era::Unknown.playlist_record_bytes(), None);
    }

    #[test]
    fn event172_escape_starts_at_25_2_3_not_the_whole_era() {
        // Classic dword framing before the first known escape file.
        for version in [
            "24.1.0.4225",
            "25.1.3.4922",
            "25.2.2.5000",
            "21.2.3.0000",
            "",
        ] {
            assert_eq!(
                event172_framing(version),
                Event172Framing::Fixed(4),
                "{version}"
            );
        }
        // Escape from 25.2.3 on (tuple comparison; build number ignored),
        // including the FL 2026 betas numbered into 25.2.99 and later majors.
        for version in [
            "25.2.3.5164",
            "25.2.4.5242",
            "25.2.99.5180",
            "26.1.0.5530",
            "26.1.1.5547",
            "27.0.0.0",
        ] {
            assert_eq!(
                event172_framing(version),
                Event172Framing::Escape,
                "{version}"
            );
        }
    }

    #[test]
    fn malformed_saved_versions_fall_back_to_fixed_event172_framing() {
        for version in ["25.2.3", "25.2.3.bad", "25.2.3.5164.extra"] {
            assert_eq!(
                event172_framing(version),
                Event172Framing::Fixed(4),
                "{version} is not a valid four-part saved version"
            );
        }
    }
}
