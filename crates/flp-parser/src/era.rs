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
    /// Major 24-25: playlist records 60->80 bytes; event 172 (0xAC)
    /// escape framing; event-id relocations (notes, levels).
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
        let mut parts = version.split('.').map(|part| part.parse::<u32>().ok());
        let Some(Some(major)) = parts.next() else {
            return Self::Unknown;
        };
        let minor = parts.next().flatten().unwrap_or(0);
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

/// Payload width of event 172 (0xAC), the escape event whose width changed
/// in the FL 25.2.4 / FL 26 line. This is the rule already qualified on the
/// approved corpus; the literature disagrees (flpkit reports a 1-byte
/// override for FL 2026), so it is kept here as the single place to revisit
/// once a genuine FL 25.2/FL 2026 save settles it — see
/// `docs/research/flp-version-literature-399.md`.
pub fn event172_width(version: &str) -> usize {
    let parts: Vec<u32> = version.split('.').filter_map(|s| s.parse().ok()).collect();
    if matches!(parts.as_slice(), [major, ..] if *major >= 26)
        || matches!(parts.as_slice(), [25, minor, patch, ..] if *minor > 2 || (*minor == 2 && *patch >= 4))
    {
        3
    } else {
        4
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
    fn text_encoding_switches_at_the_documented_era() {
        assert!(!Era::Fl9To11Early.text_is_utf16());
        assert!(Era::Fl11_5To19.text_is_utf16());
        assert!(Era::Fl2026.text_is_utf16());
        assert!(!Era::Unknown.text_is_utf16());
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
    fn event172_width_keeps_the_qualified_rule() {
        assert_eq!(event172_width("24.1.0.4225"), 4);
        assert_eq!(event172_width("25.1.3.4922"), 4);
        assert_eq!(event172_width("25.2.3.5000"), 4);
        assert_eq!(event172_width("25.2.4.5242"), 3);
        assert_eq!(event172_width("26.1.0.5530"), 3);
        assert_eq!(event172_width("26.1.1.5547"), 3);
    }
}
