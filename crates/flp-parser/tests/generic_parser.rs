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
fn genuine_era_representatives_keep_verified_outputs() {
    for (name, version, era, tempo) in [
        ("FIX-FL2024-A.flp", "24.1.0.4225", "FL2024_TO_2025", 140.0),
        ("FIX-FL2025-MIN.flp", "25.1.3.4922", "FL2024_TO_2025", 130.0),
        ("FIX-FL2026-MIN.flp", "26.1.0.5530", "FL2026", 130.0),
    ] {
        let before = std::fs::read(fixture(name)).expect("approved fixture");
        let parsed = parse_bytes(&before);
        assert_eq!(parsed["outcome"], "complete", "{name}");
        assert_eq!(parsed["savedVersion"]["value"], version, "{name}");
        assert_eq!(parsed["savedEra"], era, "{name}");
        assert_eq!(parsed["buildVerified"], true, "{name}");
        assert_eq!(parsed["baseTempoBpm"]["value"], tempo, "{name}");
        assert_eq!(parsed["channelCount"]["value"], 1, "{name}");
        assert_eq!(std::fs::read(fixture(name)).unwrap(), before, "{name}");
    }
}
