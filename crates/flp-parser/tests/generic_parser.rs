//! Generic-walker, era-detection and fail-soft tests (issue #399).
//!
//! Everything built here is constructed bytes in memory, never a genuine
//! FL Studio save: these tests prove framing/era/warning behavior only.
//! Genuine era representatives are the approved corpus files exercised in
//! `genuine_era_representatives_keep_verified_outputs` (FL 2025 era:
//! FIX-FL2025-MIN, FL 2026 era: FIX-FL2026-MIN). The pilot's exact-build
//! candidates 26.1.1.5547 (FL 2026 era) and 25.2.4.5242 (FL 2025 era) have
//! no genuine saves in the corpus yet, so their strings appear here only
//! as constructed inputs and must not be read as compatibility evidence.

use fruitboard_flp_parser::era::Era;
use fruitboard_flp_parser::parse_bytes;
use serde_json::json;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures/parser-corpus")
        .join(name)
}

fn utf16(text: &str) -> Vec<u8> {
    text.encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn varlen(mut length: usize) -> Vec<u8> {
    let mut out = Vec::new();
    while length >= 128 {
        out.push((length as u8 & 127) | 128);
        length >>= 7;
    }
    out.push(length as u8);
    out
}

/// Build a constructed FLP: FLhd header (format 0, PPQ 96) + given events.
/// The version event (199) is prepended automatically.
fn stream(version: &str, channels: u16, events: &[u8]) -> Vec<u8> {
    let mut body = vec![199, (version.len() + 1) as u8];
    body.extend_from_slice(version.as_bytes());
    body.push(0);
    body.extend_from_slice(events);
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&96_u16.to_le_bytes());
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&body);
    bytes
}

#[test]
fn repeated_unknown_events_report_one_diagnostic_not_one_per_event() {
    // A crafted file can carry 100k empty event-255 records; one identical
    // diagnostic per record would crowd every real field out of the bounded
    // transport response. The code is still reported once, outcome partial.
    let events = [255, 0].repeat(50);
    let parsed = parse_bytes(&stream("26.1.0.5530", 0, &events));
    assert_eq!(parsed["outcome"], "partial");
    let matching: Vec<_> = parsed["diagnostics"]
        .as_array()
        .expect("diagnostics array")
        .iter()
        .filter(|entry| entry["code"] == "UNSUPPORTED_EVENT")
        .collect();
    assert_eq!(matching.len(), 1);
    assert_eq!(matching[0]["eventId"], 255);
}

fn tempo_event(millibpm: u32) -> Vec<u8> {
    let mut event = vec![156];
    event.extend_from_slice(&millibpm.to_le_bytes());
    event
}

fn channel_events(id: u16, kind: u8, name: Option<&str>, sample: Option<&str>) -> Vec<u8> {
    let mut events = vec![64];
    events.extend_from_slice(&id.to_le_bytes());
    events.extend_from_slice(&[21, kind]);
    if let Some(name) = name {
        let data = utf16(name);
        events.push(203);
        events.extend_from_slice(&varlen(data.len()));
        events.extend_from_slice(&data);
    }
    if let Some(sample) = sample {
        let data = utf16(sample);
        events.push(196);
        events.extend_from_slice(&varlen(data.len()));
        events.extend_from_slice(&data);
    }
    events
}

fn clip88(start: u32, pattern_id: u16, length: u32, track_token: u32) -> Vec<u8> {
    let mut record = vec![0_u8; 88];
    record[0..4].copy_from_slice(&start.to_le_bytes());
    record[4..8]
        .copy_from_slice(&(((0x5000_u32 + u32::from(pattern_id)) << 16) | 0x5000).to_le_bytes());
    record[8..12].copy_from_slice(&length.to_le_bytes());
    record[12..16].copy_from_slice(&track_token.to_le_bytes());
    record
}

/// One extended-ID escape event: 172, the ID as four little-endian
/// bytes, a variable-length size for the 0xC class, then the payload.
fn escape_event(extended_id: u32, payload: &[u8]) -> Vec<u8> {
    let mut event = vec![172];
    event.extend_from_slice(&extended_id.to_le_bytes());
    if extended_id >> 28 == 0xC {
        event.extend_from_slice(&varlen(payload.len()));
    }
    event.extend_from_slice(payload);
    event
}

fn has_code(parsed: &serde_json::Value, code: &str) -> bool {
    parsed["diagnostics"]
        .as_array()
        .is_some_and(|entries| entries.iter().any(|entry| entry["code"] == code))
}

#[test]
fn era_detection_maps_the_pilot_builds_and_future_versions() {
    assert_eq!(Era::from_version("25.2.4.5242"), Era::Fl2024To2025);
    assert_eq!(Era::from_version("26.1.1.5547"), Era::Fl2026);
    assert_eq!(Era::from_version("25.1.3.4922"), Era::Fl2024To2025);
    assert_eq!(Era::from_version("24.1.0.4225"), Era::Fl2024To2025);
    assert_eq!(Era::from_version("26.1.0.5530"), Era::Fl2026);
    assert_eq!(Era::from_version("27.0.0.0"), Era::Unknown);
    assert_eq!(Era::from_version("99.0.0.0"), Era::Unknown);
}

#[test]
fn walker_skips_unknown_events_and_carries_plugin_state_opaquely() {
    let mut events = Vec::new();
    // Unknown future events in every framing class, before any field the
    // walker interprets. None of them may abort or corrupt the walk.
    events.extend_from_slice(&[7, 9]); // 1-byte class, unknown id
    events.extend_from_slice(&[90, 1, 2]); // 2-byte class, unknown id
    events.extend_from_slice(&[150, 1, 2, 3, 4]); // 4-byte class, unknown id
    events.push(250); // varlen class, unknown id
    events.extend_from_slice(&varlen(6));
    events.extend_from_slice(b"future");
    // Opaque plugin state (event 213): skipped by checked length only.
    events.push(213);
    let marker = b"OPAQUE-SECRET-MARKER";
    events.extend_from_slice(&varlen(marker.len()));
    events.extend_from_slice(marker);
    events.extend_from_slice(&tempo_event(130_000));
    events.extend_from_slice(&channel_events(0, 0, Some("Kept Name"), Some("kept.wav")));

    let parsed = parse_bytes(&stream("26.1.0.5530", 1, &events));
    assert_eq!(parsed["outcome"], "complete", "{parsed}");
    assert_eq!(parsed["savedEra"], "FL2026");
    assert_eq!(parsed["buildVerified"], true);
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
    assert_eq!(parsed["channelCount"]["value"], 1);
    assert_eq!(parsed["channelNames"]["value"], json!(["Kept Name"]));
    assert_eq!(parsed["sampleReferences"]["value"], json!(["kept.wav"]));
    assert!(
        !parsed.to_string().contains("OPAQUE-SECRET-MARKER"),
        "plugin state must stay opaque and out of the result"
    );
}

#[test]
fn fl2025_era_representative_partially_parses_with_a_warning() {
    // Constructed 25.2.4.5242 input (pilot FL 2025 era candidate): basic
    // fields are framing-stable and read; layouts only qualified on the
    // FL 2026 representative stay unsupported rather than guessed.
    let mut events = tempo_event(130_000);
    events.extend_from_slice(&channel_events(
        0,
        0,
        Some("Compatibility Sampler"),
        Some("kick.wav"),
    ));
    events.extend_from_slice(&[65, 1, 0]); // pattern marker, era-unqualified

    let parsed = parse_bytes(&stream("25.2.4.5242", 1, &events));
    assert_eq!(parsed["outcome"], "partial");
    assert_eq!(parsed["savedEra"], "FL2024_TO_2025");
    assert_eq!(parsed["buildVerified"], false);
    assert!(has_code(&parsed, "UNVERIFIED_SAVED_BUILD"), "{parsed}");
    assert_eq!(parsed["savedVersion"]["value"], "25.2.4.5242");
    assert_eq!(parsed["baseTempoBpm"]["status"], "extracted");
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
    assert_eq!(parsed["channelCount"]["value"], 1);
    assert_eq!(parsed["channelNames"]["status"], "extracted");
    assert_eq!(
        parsed["channelNames"]["value"],
        json!(["Compatibility Sampler"])
    );
    assert_eq!(parsed["sampleReferences"]["status"], "extracted");
    assert_eq!(parsed["sampleReferences"]["value"], json!(["kick.wav"]));
    assert_eq!(parsed["patternCount"]["status"], "unsupported");
    assert_eq!(
        parsed["patternCount"]["reason"],
        "PATTERN_COUNT_UNVERIFIED_BUILD"
    );
    assert_eq!(parsed["playlistPatternClips"]["status"], "unsupported");
    assert_eq!(
        parsed["mixerInsertCount"]["reason"],
        "MIXER_INSERT_UNVERIFIED_BUILD"
    );
    // Absent records stay unavailable; nothing is invented for them.
    assert_eq!(parsed["projectCreatedLocal"]["status"], "unavailable");
    assert_eq!(parsed["flStudioTimeSpentMs"]["status"], "unavailable");
}

#[test]
fn unverified_build_never_invents_a_sampler_default_label() {
    // No stored name and an unverified build: the qualified-build Sampler
    // inference must not fire, so the label stays unavailable.
    let mut events = tempo_event(130_000);
    events.extend_from_slice(&channel_events(0, 0, None, None));
    let parsed = parse_bytes(&stream("25.2.4.5242", 1, &events));
    assert_eq!(parsed["channelNames"]["status"], "unavailable");
    assert_eq!(
        parsed["channelNames"]["items"][0]["reason"],
        "CHANNEL_NAME_NOT_STORED"
    );
}

#[test]
fn fl2026_era_representative_inherits_the_qualified_layouts() {
    // Constructed 26.1.1.5547 input (pilot FL 2026 era candidate): the
    // FL 2026 era framing is the one qualified on the genuine
    // 26.1.0.5530 corpus, so era layouts read — but the build itself is
    // still unverified, hence partial + warning, never silent trust.
    let mut events = tempo_event(130_000);
    events.extend_from_slice(&[17, 4, 18, 4]);
    events.extend_from_slice(&channel_events(0, 0, Some("Era Sampler"), None));
    events.extend_from_slice(&[65, 1, 0]);
    let clip = clip88(0, 1, 384, 499);
    events.push(233);
    events.extend_from_slice(&varlen(clip.len()));
    events.extend_from_slice(&clip);

    let parsed = parse_bytes(&stream("26.1.1.5547", 1, &events));
    assert_eq!(parsed["outcome"], "partial", "{parsed}");
    assert_eq!(parsed["savedEra"], "FL2026");
    assert_eq!(parsed["buildVerified"], false);
    assert!(has_code(&parsed, "UNVERIFIED_SAVED_BUILD"));
    assert_eq!(parsed["patternCount"]["status"], "extracted");
    assert_eq!(parsed["patternCount"]["value"], 1);
    assert_eq!(parsed["playlistPatternClips"]["status"], "extracted");
    assert_eq!(
        parsed["playlistPatternClips"]["value"],
        json!([{"patternId":1,"startTick":0,"lengthTick":384,"trackToken":499}])
    );
    assert_eq!(parsed["playlistPatternEndTick"]["value"], 384);
    assert_eq!(parsed["playlistPatternSpanBars"]["status"], "inferred");
    assert_eq!(parsed["playlistPatternSpanBars"]["value"], 1.0);
    assert_eq!(
        parsed["playlistPatternNominalSeconds"]["status"],
        "inferred"
    );
}

#[test]
fn unknown_future_era_reads_only_framing_independent_fields() {
    let mut events = tempo_event(140_000);
    events.extend_from_slice(&channel_events(0, 0, Some("Ghost"), Some("ghost.wav")));

    let parsed = parse_bytes(&stream("99.0.0.0", 1, &events));
    assert_eq!(parsed["outcome"], "partial");
    assert_eq!(parsed["savedEra"], "UNKNOWN");
    assert!(has_code(&parsed, "UNKNOWN_SAVED_ERA"), "{parsed}");
    assert_eq!(parsed["savedVersion"]["value"], "99.0.0.0");
    assert_eq!(parsed["baseTempoBpm"]["value"], 140.0);
    assert_eq!(parsed["channelCount"]["value"], 1);
    // Text encoding is not documented for an unknown era: names and
    // sample references stay unavailable instead of being decoded by guess.
    assert_eq!(parsed["channelNames"]["status"], "unavailable");
    assert_eq!(
        parsed["channelNames"]["items"][0]["reason"],
        "TEXT_ENCODING_UNVERIFIED"
    );
    assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
    assert_eq!(parsed["patternCount"]["status"], "unsupported");
}

#[test]
fn invalid_field_in_an_unverified_build_poisons_only_that_field() {
    // Bad tempo value: tempo is discarded, everything else survives.
    let mut events = tempo_event(0);
    events.extend_from_slice(&channel_events(0, 0, Some("Still Named"), None));
    let parsed = parse_bytes(&stream("25.2.4.5242", 1, &events));
    assert_eq!(parsed["outcome"], "partial");
    assert_eq!(parsed["baseTempoBpm"]["status"], "unavailable");
    assert_eq!(parsed["baseTempoBpm"]["reason"], "INVALID_BASE_TEMPO");
    assert_eq!(parsed["channelNames"]["value"], json!(["Still Named"]));
    assert_eq!(parsed["channelCount"]["value"], 1);

    // Odd-length (invalid UTF-16) channel name on an FL 2026-era build:
    // the name is discarded, tempo still reads.
    let mut events = tempo_event(130_000);
    events.extend_from_slice(&[64, 0, 0, 21, 0, 203, 3, 65, 0, 66]);
    let parsed = parse_bytes(&stream("26.1.1.5547", 1, &events));
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
    assert_eq!(parsed["channelNames"]["status"], "unavailable");
    assert_eq!(
        parsed["channelNames"]["items"][0]["reason"],
        "INVALID_CHANNEL_NAME"
    );
}

#[test]
fn malformed_first_sample_reference_keeps_later_valid_sample() {
    let mut events = vec![64, 0, 0, 21, 0, 196];
    let malformed_utf16 = [0x00, 0xd8, 0x00, 0x00];
    events.extend_from_slice(&varlen(malformed_utf16.len()));
    events.extend_from_slice(&malformed_utf16);
    events.extend_from_slice(&channel_events(
        1,
        0,
        Some("Later Sampler"),
        Some("kept.wav"),
    ));

    let parsed = parse_bytes(&stream("26.1.1.5547", 2, &events));
    assert_eq!(parsed["savedEra"], "FL2026");
    assert_eq!(parsed["buildVerified"], false);
    assert_eq!(parsed["channelCount"]["value"], 2);
    assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
    assert_eq!(
        parsed["sampleReferences"]["items"][0]["reason"],
        "INVALID_SAMPLE_REFERENCE"
    );
    assert_eq!(
        parsed["sampleReferences"]["items"][1],
        json!({"status":"extracted","value":"kept.wav"})
    );
}

#[test]
fn event172_escape_frames_the_banner_and_byte_extended_ids() {
    // Constructed bytes only. From 25.2.3 on, 172 is the escape for a
    // four-byte extended ID: the banner (0xC0000101, variable-length
    // UTF-16 text) and the byte-class project flag (0x100) are each one
    // event. The former fixed 3-byte reading counted a phantom event
    // per escape; the event count below pins the single-event framing.
    for version in ["25.2.3.5164", "25.2.4.5242", "26.1.1.5547"] {
        let mut events = escape_event(
            0xC000_0101,
            &utf16(&format!("FL Studio {version}.{version}")),
        );
        events.extend_from_slice(&escape_event(0x100, &[0]));
        events.extend_from_slice(&tempo_event(130_000));
        events.extend_from_slice(&channel_events(
            0,
            0,
            Some("Compatibility Sampler"),
            Some("kick.wav"),
        ));

        let parsed = parse_bytes(&stream(version, 1, &events));
        assert_eq!(parsed["outcome"], "partial", "{version}: {parsed}");
        assert_eq!(parsed["buildVerified"], false, "{version}");
        assert!(has_code(&parsed, "UNVERIFIED_SAVED_BUILD"), "{version}");
        assert_eq!(parsed["baseTempoBpm"]["value"], 130.0, "{version}");
        assert_eq!(
            parsed["channelNames"]["value"],
            json!(["Compatibility Sampler"]),
            "{version}"
        );
        assert_eq!(
            parsed["sampleReferences"]["value"],
            json!(["kick.wav"]),
            "{version}"
        );
        // version + banner + 0x100 + tempo + channel(64, 21, 203, 196).
        assert_eq!(parsed["eventCount"], 8, "{version}: {parsed}");
    }
}

#[test]
fn event172_escape_varlen_banner_may_span_a_multibyte_size() {
    // Constructed: a banner payload over 127 bytes needs a two-byte
    // variable-length size inside the escape event.
    let banner = utf16(&"FL Studio 26.1.1.5547.5547 ".repeat(4));
    assert!(banner.len() > 127);
    let mut events = escape_event(0xC000_0101, &banner);
    events.extend_from_slice(&tempo_event(131_000));
    events.extend_from_slice(&channel_events(0, 0, Some("Long Banner"), None));

    let parsed = parse_bytes(&stream("26.1.1.5547", 1, &events));
    assert_eq!(parsed["baseTempoBpm"]["value"], 131.0, "{parsed}");
    assert_eq!(parsed["channelNames"]["value"], json!(["Long Banner"]));
    // version + banner + tempo + channel(64, 21, 203).
    assert_eq!(parsed["eventCount"], 6, "{parsed}");
}

#[test]
fn event172_escape_word_and_dword_classes_use_their_payload_sizes() {
    // Constructed size-class coverage only: no genuine file is known to
    // hold a word- or dword-class extended ID yet (the known IDs are
    // the byte-class 0x100 and the variable-length 0xC000010x family).
    let mut events = escape_event(0x4000_0107, &[1, 2]);
    events.extend_from_slice(&escape_event(0x8000_0109, &[3, 4, 5, 6]));
    events.extend_from_slice(&tempo_event(130_000));
    events.extend_from_slice(&channel_events(0, 0, Some("Classes"), None));

    let parsed = parse_bytes(&stream("26.1.1.5547", 1, &events));
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0, "{parsed}");
    assert_eq!(parsed["channelNames"]["value"], json!(["Classes"]));
    // version + word escape + dword escape + tempo + channel(64, 21, 203).
    assert_eq!(parsed["eventCount"], 7, "{parsed}");
}

#[test]
fn event172_before_the_escape_era_is_a_classic_dword() {
    // Constructed bytes only. Before 25.2.3, 172 keeps the classic
    // dword-range framing: four payload bytes, then the next event.
    for (version, outcome) in [
        ("24.1.0.4225", "complete"),
        ("25.1.3.4922", "complete"),
        ("25.2.2.5000", "partial"),
    ] {
        let mut events = vec![172, 9, 9, 9, 9];
        events.extend_from_slice(&tempo_event(130_000));
        events.extend_from_slice(&channel_events(
            0,
            0,
            Some("Classic Dword"),
            Some("kick.wav"),
        ));

        let parsed = parse_bytes(&stream(version, 1, &events));
        assert_eq!(parsed["outcome"], outcome, "{version}: {parsed}");
        assert_eq!(parsed["baseTempoBpm"]["value"], 130.0, "{version}");
        assert_eq!(
            parsed["channelNames"]["value"],
            json!(["Classic Dword"]),
            "{version}"
        );
        // version + dword 172 + tempo + channel(64, 21, 203, 196).
        assert_eq!(parsed["eventCount"], 7, "{version}: {parsed}");
    }
}

#[test]
fn event172_escape_truncation_fails_typed() {
    // Extended ID cut short.
    let parsed = parse_bytes(&stream("25.2.4.5242", 0, &[172, 1, 1]));
    assert_eq!(parsed["outcome"], "failed", "{parsed}");
    assert_eq!(parsed["code"], "EVENT_LENGTH_OUT_OF_BOUNDS", "{parsed}");

    // Variable-length size cut short inside the escape payload.
    let mut events = vec![172];
    events.extend_from_slice(&0xC000_0101_u32.to_le_bytes());
    events.push(0x80);
    let parsed = parse_bytes(&stream("25.2.4.5242", 0, &events));
    assert_eq!(parsed["outcome"], "failed", "{parsed}");
    assert_eq!(parsed["code"], "MALFORMED_EVENT_LENGTH", "{parsed}");

    // Declared variable-length payload overruns the stream.
    let mut events = vec![172];
    events.extend_from_slice(&0xC000_0101_u32.to_le_bytes());
    events.extend_from_slice(&varlen(10));
    events.extend_from_slice(&[0, 0, 0]);
    let parsed = parse_bytes(&stream("26.1.1.5547", 0, &events));
    assert_eq!(parsed["outcome"], "failed", "{parsed}");
    assert_eq!(parsed["code"], "EVENT_LENGTH_OUT_OF_BOUNDS", "{parsed}");
}

#[test]
fn text_switches_to_utf16_at_11_5_on_constructed_bytes() {
    // Constructed bytes only. The boundary both reference oracles use
    // is (major, minor) >= (11, 5): below it the walker does not decode
    // text at all (single-byte code page undocumented here), from
    // 11.5 on the same UTF-16LE payloads decode. No genuine 11.x save
    // is in the corpus, so this pins walker behavior, not a genuine
    // FL 11.5 proof.
    for (version, era, utf16) in [
        ("10.0.0.0", "FL9_TO_11_EARLY", false),
        ("11.4.0.0", "FL9_TO_11_EARLY", false),
        ("11.4.9.9999", "FL9_TO_11_EARLY", false),
        ("11.5.0.0", "FL11_5_TO_19", true),
        ("12.0.0.0", "FL11_5_TO_19", true),
        ("20.8.4.2576", "FL20", true),
    ] {
        let mut events = tempo_event(130_000);
        events.extend_from_slice(&channel_events(
            0,
            0,
            Some("Boundary Name"),
            Some("boundary.wav"),
        ));
        let parsed = parse_bytes(&stream(version, 1, &events));
        assert_eq!(parsed["savedEra"], era, "{version}: {parsed}");
        assert_eq!(parsed["baseTempoBpm"]["value"], 130.0, "{version}");
        if utf16 {
            assert_eq!(
                parsed["channelNames"]["value"],
                json!(["Boundary Name"]),
                "{version}"
            );
            assert_eq!(
                parsed["sampleReferences"]["value"],
                json!(["boundary.wav"]),
                "{version}"
            );
        } else {
            assert!(has_code(&parsed, "TEXT_ENCODING_UNVERIFIED"), "{version}");
            assert_eq!(parsed["channelNames"]["status"], "unavailable", "{version}");
            assert_eq!(
                parsed["channelNames"]["items"][0]["reason"], "TEXT_ENCODING_UNVERIFIED",
                "{version}"
            );
            assert_eq!(
                parsed["sampleReferences"]["status"], "unavailable",
                "{version}"
            );
            assert_eq!(
                parsed["sampleReferences"]["items"][0]["reason"], "TEXT_ENCODING_UNVERIFIED",
                "{version}"
            );
        }
    }
}

#[test]
fn empty_data_chunk_fails_for_missing_saved_version() {
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&96_u16.to_le_bytes());
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&0_u32.to_le_bytes());
    assert_eq!(bytes.len(), 22);
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "failed", "{parsed}");
    assert_eq!(parsed["code"], "MISSING_SAVED_VERSION", "{parsed}");
}

#[test]
fn malformed_saved_version_shapes_fail_typed() {
    for version in [
        "",
        "11.5",
        "26.1.0",
        "26.1.0.5530.1",
        "26..1",
        "26.1.0.553x",
    ] {
        let parsed = parse_bytes(&stream(version, 0, &[]));
        assert_eq!(parsed["outcome"], "failed", "{version}: {parsed}");
        assert_eq!(
            parsed["code"], "INVALID_SAVED_VERSION",
            "{version}: {parsed}"
        );
    }
    // Four numeric components remain syntactically valid even when a component
    // overflows the era parser; the unknown era is warned, not guessed.
    let future = parse_bytes(&stream("26.1.0.4294967296", 0, &[]));
    assert_eq!(future["outcome"], "partial", "{future}");
    assert_eq!(future["savedEra"], "UNKNOWN", "{future}");
    assert!(has_code(&future, "UNKNOWN_SAVED_ERA"), "{future}");
}

#[test]
fn unsupported_event_255_diagnostics_are_bounded() {
    let mut events = Vec::new();
    for _ in 0..1100 {
        events.extend_from_slice(&[255, 0]);
    }
    let parsed = parse_bytes(&stream("26.1.0.5530", 0, &events));
    assert_eq!(parsed["outcome"], "partial", "{parsed}");
    let diagnostics = parsed["diagnostics"].as_array().unwrap();
    assert!(!diagnostics.is_empty());
    assert!(diagnostics.len() <= 1024);
    assert!(
        diagnostics
            .iter()
            .all(|entry| entry["code"] == "UNSUPPORTED_EVENT" && entry["eventId"] == 255)
    );
    assert_eq!(parsed["eventCount"], 1101);
}

#[test]
fn poisoned_pattern_marker_and_section_boundaries_clear_stale_channel_context() {
    let name = utf16("Original");
    let mut baseline = vec![64, 0, 0, 21, 0, 203];
    baseline.extend_from_slice(&varlen(name.len()));
    baseline.extend_from_slice(&name);

    let stale = utf16("Stale");
    let mut stale_event = vec![203];
    stale_event.extend_from_slice(&varlen(stale.len()));
    stale_event.extend_from_slice(&stale);

    for boundary in [
        vec![65, 0, 0],  // invalid pattern ID on a soft unverified build
        vec![98, 0, 0],  // channel section end
        vec![99, 0, 0],  // arrangement section
        vec![100, 0, 0], // section boundary
        vec![233, 0],    // playlist payload
        vec![236, 0],    // section boundary
    ] {
        let mut events = baseline.clone();
        events.extend_from_slice(&boundary);
        events.extend_from_slice(&stale_event);
        let parsed = parse_bytes(&stream("26.1.1.5547", 1, &events));
        assert_eq!(
            parsed["channelNames"]["status"], "extracted",
            "{boundary:?}: {parsed}"
        );
        assert_eq!(
            parsed["channelNames"]["value"],
            json!(["Original"]),
            "{boundary:?}: {parsed}"
        );
    }
}

#[test]
fn unicode_bidi_text_is_preserved_and_utf16_units_are_bounded() {
    let bidi = "A\u{202E}🦀\nB";
    let events = channel_events(0, 0, Some(bidi), Some("音.wav"));
    let parsed = parse_bytes(&stream("26.1.0.5530", 1, &events));
    assert_eq!(parsed["outcome"], "complete", "{parsed}");
    assert_eq!(parsed["channelNames"]["value"], json!([bidi]));
    assert_eq!(parsed["sampleReferences"]["value"], json!(["音.wav"]));

    // 2047 astral characters are 4094 UTF-16 units; the terminating code unit
    // leaves room for one BMP character under the 4095-unit ceiling.
    let maximal = format!("{}x", "😀".repeat(2047));
    let events = channel_events(0, 0, Some(&maximal), None);
    let parsed = parse_bytes(&stream("26.1.0.5530", 1, &events));
    assert_eq!(parsed["outcome"], "complete", "{parsed}");
    assert_eq!(parsed["channelNames"]["value"], json!([maximal]));

    // 2048 astral characters are 4096 UTF-16 units and exceed the text bound.
    let oversized = "😀".repeat(2048);
    let events = channel_events(0, 0, Some(&oversized), None);
    let parsed = parse_bytes(&stream("26.1.0.5530", 1, &events));
    assert_eq!(parsed["outcome"], "failed", "{parsed}");
    assert_eq!(parsed["code"], "INVALID_CHANNEL_NAME", "{parsed}");
}

#[test]
fn genuine_era_representatives_keep_verified_outputs() {
    // Event counts: the FL2024/FL2025 files contain no 172 and are
    // unchanged. FIX-FL2026-MIN drops from the former 1421 to 1419
    // because its two escapes (banner 0xC0000101, byte-class 0x100) are
    // now one event each instead of an event plus a phantom; every
    // field output is unchanged (see the corpus suite).
    for (name, version, era, tempo, event_count) in [
        (
            "FIX-FL2024-A.flp",
            "24.1.0.4225",
            "FL2024_TO_2025",
            140.0,
            3246,
        ),
        (
            "FIX-FL2025-MIN.flp",
            "25.1.3.4922",
            "FL2024_TO_2025",
            130.0,
            1415,
        ),
        ("FIX-FL2026-MIN.flp", "26.1.0.5530", "FL2026", 130.0, 1419),
    ] {
        let before = std::fs::read(fixture(name)).expect("approved fixture");
        let parsed = parse_bytes(&before);
        assert_eq!(parsed["outcome"], "complete", "{name}");
        assert_eq!(parsed["savedVersion"]["value"], version, "{name}");
        assert_eq!(parsed["savedEra"], era, "{name}");
        assert_eq!(parsed["buildVerified"], true, "{name}");
        assert_eq!(parsed["baseTempoBpm"]["value"], tempo, "{name}");
        assert_eq!(parsed["channelCount"]["value"], 1, "{name}");
        assert_eq!(parsed["eventCount"], event_count, "{name}");
        assert_eq!(std::fs::read(fixture(name)).unwrap(), before, "{name}");
    }
}
