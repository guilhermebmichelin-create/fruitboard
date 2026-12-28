//! Experimental promotion of unverified-build partials (issue #399).
//!
//! Every byte below is constructed in memory, never a genuine FL Studio
//! save: these tests prove promotion/warning/provenance behavior only.
//! Case IDs mirror the collection package
//! (`docs/research/cross-build-collection-399.md`) so that genuine saves
//! can take over the same matrix later. Nothing here is compatibility
//! proof for 26.1.1.5547 or 25.2.4.5242; genuine-save evidence is still
//! pending for all eight cases (CB26-B/T/N/S, CB25-B/T/N/S).

use fruitboard_flp_parser::supervisor::ProtocolReply;
use fruitboard_flp_parser::validation::*;
use fruitboard_flp_parser::{ExpectedFingerprint, parse_bytes, sha256_hex};
use serde_json::{Value, json};

const CB26: &str = "26.1.1.5547";
const CB25: &str = "25.2.4.5242";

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

/// Constructed FLP: FLhd header (format 0, PPQ 96) plus the given events.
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

/// One RECIPES-following constructed case per collection ID: 130 BPM (131
/// for T), one Sampler, explicit Compatibility name (Renamed for N), a
/// constructed inert sample path (S only, never the recipe path), no
/// notes, no Playlist clips, no plugins.
fn case(version: &str, id: char) -> Vec<u8> {
    let mut events = tempo_event(if id == 'T' { 131_000 } else { 130_000 });
    let name = if id == 'N' {
        "Compatibility Renamed"
    } else {
        "Compatibility Sampler"
    };
    let sample = (id == 'S').then_some("constructed-sample.wav");
    events.extend_from_slice(&channel_events(0, 0, Some(name), sample));
    stream(version, 1, &events)
}

fn reply(bytes: &[u8]) -> Value {
    let mut value = parse_bytes(bytes);
    value["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(bytes)}});
    value["filesystemCreatedAtMs"] = json!({"status":"extracted","value":1000});
    value
}

fn descriptor() -> Value {
    json!({"adapter":"rust-flp-parser","adapterVersion":env!("CARGO_PKG_VERSION"),
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames",
        "sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs",
        "pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds",
        "playlistPatternSpanBars","patternCount","patternNames","patternNoteCounts","patternNoteSequences",
        "mixerInsertCount","mixerInsertNames","automationCounts","automationDetails"],
        "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,
        "maxPatterns":1024,"maxPlaylistClips":1024,
        "maxNoteRecordsPerPattern":65536,"maxNoteRecordsTotal":262144,
        "maxDetailedNotesPerPattern":512,"maxDetailedNotesTotal":1024,"maxNoteSequenceBytes":131072,
        "maxMixerInserts":512,"maxMixerInsertCandidates":512})
}

fn context(bytes: &[u8]) -> ParseContext {
    ParseContext {
        root_id: "test".into(),
        file_id: "file".into(),
        root_revision: 1,
        file_revision: 1,
        root_enabled: true,
        expected: ExpectedFingerprint {
            size: bytes.len() as u64,
            modified_at_ms: 42,
        },
        content_sha256: Some(sha256_hex(bytes)),
    }
}

fn validate_with(
    value: Value,
    bytes: &[u8],
    policy: UnverifiedBuildPolicy,
) -> Result<ValidatedProjectReply, ValidationError> {
    validate_project_reply_with_policy(
        ProtocolReply::Result(value),
        &validate_descriptor(&descriptor()).unwrap(),
        &context(bytes),
        &context(bytes),
        policy,
    )
}

fn promoted(bytes: &[u8]) -> ValidatedProjectMetadata {
    match validate_with(reply(bytes), bytes, UnverifiedBuildPolicy::PromotePartial) {
        Ok(ValidatedProjectReply::Metadata(metadata)) => *metadata,
        Err(error) => panic!("expected promoted metadata, got {error:?}"),
        _ => panic!("expected promoted metadata"),
    }
}

fn has_warning(bytes: &[u8], code: &str) -> bool {
    parse_bytes(bytes)["diagnostics"]
        .as_array()
        .is_some_and(|entries| entries.iter().any(|entry| entry["code"] == code))
}

#[test]
fn flag_off_discards_every_collection_case_as_before() {
    for (version, id) in [
        (CB26, 'B'),
        (CB26, 'T'),
        (CB26, 'N'),
        (CB26, 'S'),
        (CB25, 'B'),
        (CB25, 'T'),
        (CB25, 'N'),
        (CB25, 'S'),
    ] {
        let bytes = case(version, id);
        let discarded = validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::Discard);
        assert!(
            matches!(discarded, Ok(ValidatedProjectReply::UnsupportedSavedVersion(found)) if found == version),
            "{version}-{id}"
        );
        // The initial-only entry point discards identically.
        assert!(
            matches!(
                validate_reply(
                    ProtocolReply::Result(reply(&bytes)),
                    &validate_descriptor(&descriptor()).unwrap(),
                    &context(&bytes),
                    &context(&bytes),
                ),
                Ok(ValidatedReply::UnsupportedSavedVersion(found)) if found == version
            ),
            "{version}-{id}"
        );
    }
}

#[test]
fn flag_on_promotes_cb26_cases_with_warning_and_partial_provenance() {
    for (id, tempo, name, sample) in [
        ('B', 130.0, "Compatibility Sampler", None),
        ('T', 131.0, "Compatibility Sampler", None),
        ('N', 130.0, "Compatibility Renamed", None),
        (
            'S',
            130.0,
            "Compatibility Sampler",
            Some("constructed-sample.wav"),
        ),
    ] {
        let bytes = case(CB26, id);
        assert!(has_warning(&bytes, "UNVERIFIED_SAVED_BUILD"), "CB26-{id}");
        let result = promoted(&bytes);
        assert_eq!(
            result.provenance(),
            SnapshotProvenance::UnverifiedPartial {
                era: PromotedEra::Fl2026
            },
            "CB26-{id}"
        );
        assert_eq!(result.initial().outcome(), MetadataOutcome::Partial);
        assert_eq!(result.initial().saved_version(), CB26);
        assert!(
            matches!(result.initial().base_tempo_bpm(), Field::Extracted(bpm) if *bpm == tempo),
            "CB26-{id}"
        );
        assert_eq!(result.initial().channel_count(), 1);
        assert_eq!(
            result.provenance().field_provenance(true),
            FieldProvenance::Partial,
            "CB26-{id}"
        );
        assert_eq!(
            result.provenance().field_provenance(false),
            FieldProvenance::Unverified,
            "CB26-{id}"
        );
        let names = result.initial().channel_names();
        assert_eq!(names.entries()[0].value(), Some(name), "CB26-{id}");
        let samples = result.initial().sample_references();
        assert_eq!(samples.entries()[0].value(), sample, "CB26-{id}");
        // The empty Sampler slot stays absent: without a stored generator
        // name the slot is unsupported, never an invented default.
        for entry in match result.channel_generators() {
            ChannelGenerators::Items(items) => items,
            _ => panic!("CB26-{id} expected generator items"),
        } {
            assert!(
                matches!(entry, ChannelGenerator::Unsupported(_)),
                "CB26-{id}"
            );
            assert!(
                !matches!(entry, ChannelGenerator::InferredSampler),
                "CB26-{id} must not invent a Sampler default"
            );
        }
        // FL 2026-era structural fields validate against the representative
        // grammar instead of failing the whole reply.
        assert!(
            matches!(result.patterns(), SavedPatterns::Unavailable),
            "CB26-{id}"
        );
    }
}

#[test]
fn unverified_fl2026_automation_details_are_withheld_and_never_extracted() {
    // The bytes use the genuine corpus fixture's layout but carry a different
    // FL2026 savedVersion. This exercises the complete parser reply validator;
    // the representative build must not qualify automationDetails.
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parser-corpus/FIX-FL2026-AUTOMATION.flp");
    let verified_bytes = std::fs::read(&fixture).unwrap();
    let mut unverified_bytes = verified_bytes.clone();
    let verified_build = b"26.1.0.5530";
    let offset = unverified_bytes
        .windows(verified_build.len())
        .position(|window| window == verified_build)
        .expect("fixture saved build");
    unverified_bytes[offset..offset + verified_build.len()].copy_from_slice(b"26.1.1.5547");

    let mut withheld_reply = reply(&unverified_bytes);
    assert_eq!(withheld_reply["savedVersion"]["value"], "26.1.1.5547");
    assert_eq!(
        withheld_reply["automationDetails"]["reason"],
        "AUTOMATION_DETAILS_UNVERIFIED_BUILD"
    );
    let accepted = validate_with(
        withheld_reply.clone(),
        &unverified_bytes,
        UnverifiedBuildPolicy::PromotePartial,
    )
    .expect("withheld details for the unverified saved build should validate");
    let ValidatedProjectReply::Metadata(metadata) = accepted else {
        panic!("expected partial project metadata");
    };
    assert_eq!(
        metadata.automation_details(),
        &SavedAutomationDetails::UnverifiedBuild
    );

    // An exact-build parser result forged into that same reply must be refused
    // even though FL2026 uses 26.1.0.5530 as its structural representative.
    withheld_reply["automationDetails"] = parse_bytes(&verified_bytes)["automationDetails"].clone();
    assert_eq!(withheld_reply["automationDetails"]["status"], "extracted");
    assert!(matches!(
        validate_with(
            withheld_reply,
            &unverified_bytes,
            UnverifiedBuildPolicy::PromotePartial,
        ),
        Err(ValidationError::InvalidReply)
    ));
}

#[test]
fn flag_on_promotes_cb25_cases_without_layout_support() {
    for (id, tempo, name, sample) in [
        ('B', 130.0, "Compatibility Sampler", None),
        ('T', 131.0, "Compatibility Sampler", None),
        ('N', 130.0, "Compatibility Renamed", None),
        (
            'S',
            130.0,
            "Compatibility Sampler",
            Some("constructed-sample.wav"),
        ),
    ] {
        let bytes = case(CB25, id);
        assert!(has_warning(&bytes, "UNVERIFIED_SAVED_BUILD"), "CB25-{id}");
        let result = promoted(&bytes);
        assert_eq!(
            result.provenance(),
            SnapshotProvenance::UnverifiedPartial {
                era: PromotedEra::Fl2024To2025
            },
            "CB25-{id}"
        );
        assert_eq!(result.initial().saved_version(), CB25);
        assert!(
            matches!(result.initial().base_tempo_bpm(), Field::Extracted(bpm) if *bpm == tempo),
            "CB25-{id}"
        );
        assert_eq!(
            result.initial().channel_names().entries()[0].value(),
            Some(name),
            "CB25-{id}"
        );
        assert_eq!(
            result.initial().sample_references().entries()[0].value(),
            sample,
            "CB25-{id}"
        );
        // Layouts stay unsupported on the FL 2025 era, exactly like the
        // verified representative: nothing is guessed.
        assert!(
            matches!(
                result.patterns(),
                SavedPatterns::Unsupported(PatternSupport::UnverifiedBuild)
            ),
            "CB25-{id}"
        );
        assert!(
            matches!(
                result.channel_generators(),
                ChannelGenerators::Unsupported(GeneratorReason::UnverifiedBuild)
            ),
            "CB25-{id}"
        );
    }
}

#[test]
fn empty_generator_slot_is_demoted_not_invented() {
    // A stored but empty generator name on an unverified FL 2026-era build
    // parses as an inferred Sampler default; promotion must demote it to
    // absent instead of persisting the invention.
    let mut events = tempo_event(130_000);
    events.extend_from_slice(&channel_events(0, 0, Some("Compatibility Sampler"), None));
    events.extend_from_slice(&[201, 2, 0, 0]);
    let bytes = stream(CB26, 1, &events);
    let parsed = parse_bytes(&bytes);
    assert_eq!(
        parsed["channelGeneratorNames"]["items"][0]["name"]["status"], "inferred",
        "parser precondition: empty generator infers a default"
    );
    let result = promoted(&bytes);
    for entry in match result.channel_generators() {
        ChannelGenerators::Items(items) => items,
        _ => panic!("expected generator items"),
    } {
        assert!(
            matches!(
                entry,
                ChannelGenerator::Unsupported(GeneratorReason::UnverifiedBuild)
            ),
            "inferred generator default must be demoted to absent"
        );
    }
}

#[test]
fn promotion_rejects_spoofed_or_warningless_replies() {
    let bytes = case(CB26, 'B');
    let mut mutated = reply(&bytes);
    mutated
        .as_object_mut()
        .unwrap()
        .get_mut("diagnostics")
        .unwrap()
        .as_array_mut()
        .unwrap()
        .retain(|entry| entry["code"] != "UNVERIFIED_SAVED_BUILD");
    assert!(
        validate_with(mutated, &bytes, UnverifiedBuildPolicy::PromotePartial).is_err(),
        "warningless reply must not promote"
    );

    let mut mutated = reply(&bytes);
    mutated["buildVerified"] = json!(true);
    assert!(
        validate_with(mutated, &bytes, UnverifiedBuildPolicy::PromotePartial).is_err(),
        "spoofed buildVerified must not promote"
    );

    let mut mutated = reply(&bytes);
    mutated["savedEra"] = json!("FL2024_TO_2025");
    assert!(
        validate_with(mutated, &bytes, UnverifiedBuildPolicy::PromotePartial).is_err(),
        "mismatched era must not promote"
    );

    // An inferred name on an unverified build is an invention, never proof.
    let mut mutated = reply(&bytes);
    mutated["channelNames"] = json!({"status":"inferred","value":["Sampler"],
        "method":"sampler-label-for-known-build","confidence":"high",
        "items":[{"status":"inferred","value":"Sampler",
        "method":"sampler-label-for-known-build","confidence":"high"}]});
    assert!(
        validate_with(mutated, &bytes, UnverifiedBuildPolicy::PromotePartial).is_err(),
        "inferred names must not promote"
    );
}

#[test]
fn mixed_event_255_flood_and_later_warning_stay_within_the_diagnostic_cap() {
    let mut events = Vec::new();
    for _ in 0..1023 {
        events.extend_from_slice(&[255, 0]);
    }
    events.extend_from_slice(&tempo_event(0));
    let bytes = stream(CB26, 0, &events);

    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "partial", "{parsed}");
    let diagnostics = parsed["diagnostics"].as_array().unwrap();
    assert!(diagnostics.len() <= 1024, "{parsed}");
    assert!(
        diagnostics
            .iter()
            .any(|entry| entry["code"] == "UNVERIFIED_SAVED_BUILD"),
        "{parsed}"
    );
    assert_eq!(parsed["baseTempoBpm"]["status"], "unavailable");
    assert_eq!(parsed["baseTempoBpm"]["reason"], "INVALID_BASE_TEMPO");

    assert!(matches!(
        validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::Discard),
        Ok(ValidatedProjectReply::UnsupportedSavedVersion(found)) if found == CB26
    ));
    assert!(matches!(
        validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::PromotePartial),
        Ok(ValidatedProjectReply::Metadata(_))
    ));
}

#[test]
fn unknown_era_stays_discarded_with_the_flag_on() {
    let mut events = tempo_event(140_000);
    events.extend_from_slice(&channel_events(0, 0, Some("Ghost"), None));
    let bytes = stream("99.0.0.0", 1, &events);
    assert!(matches!(
        validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::PromotePartial),
        Ok(ValidatedProjectReply::UnsupportedSavedVersion(found)) if found == "99.0.0.0"
    ));
}

#[test]
fn verified_builds_keep_identical_results_with_and_without_the_flag() {
    for (name, tempo) in [
        ("FIX-FL2024-A.flp", 140.0),
        ("FIX-FL2025-MIN.flp", 130.0),
        ("FIX-FL2026-MIN.flp", 130.0),
    ] {
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parser-corpus")
            .join(name);
        let bytes = std::fs::read(&path).unwrap();
        let discarded = match validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::Discard) {
            Ok(ValidatedProjectReply::Metadata(metadata)) => *metadata,
            _ => panic!("{name} discard path must validate"),
        };
        let promoted =
            match validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::PromotePartial) {
                Ok(ValidatedProjectReply::Metadata(metadata)) => *metadata,
                _ => panic!("{name} promote path must validate"),
            };
        assert_eq!(
            discarded.provenance(),
            SnapshotProvenance::Verified,
            "{name}"
        );
        assert_eq!(
            promoted.provenance(),
            SnapshotProvenance::Verified,
            "{name}"
        );
        assert_eq!(
            discarded.initial().outcome(),
            promoted.initial().outcome(),
            "{name}"
        );
        assert_eq!(
            discarded.initial().saved_version(),
            promoted.initial().saved_version(),
            "{name}"
        );
        assert!(
            matches!(discarded.initial().base_tempo_bpm(), Field::Extracted(bpm) if (*bpm - tempo).abs() < f64::EPSILON),
            "{name}"
        );
        assert!(
            matches!(promoted.initial().base_tempo_bpm(), Field::Extracted(bpm) if (*bpm - tempo).abs() < f64::EPSILON),
            "{name}"
        );
        assert_eq!(
            discarded.initial().channel_count(),
            promoted.initial().channel_count(),
            "{name}"
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            bytes,
            "{name} fixture bytes untouched"
        );
    }
}

#[test]
fn playlist_position_overflow_partial_is_accepted_by_both_policies() {
    // Damaged unverified FL2026 file: one clip whose end position overflows
    // u32. The parser keeps it fail-soft (partial, playlist field refused),
    // and validation must accept that reply instead of rejecting the whole
    // reply as invalid: Discard still discards typed, PromotePartial
    // validates it as partial metadata.
    let mut events = tempo_event(130_000);
    events.extend_from_slice(&channel_events(0, 0, Some("Compatibility Sampler"), None));
    events.extend_from_slice(&[65, 1, 0]);
    let mut clip = [0u8; 88];
    clip[0..4].copy_from_slice(&u32::MAX.to_le_bytes());
    clip[4..8].copy_from_slice(&((0x5001_u32 << 16) | 0x5000).to_le_bytes());
    clip[8..12].copy_from_slice(&2_u32.to_le_bytes());
    events.push(233);
    events.extend_from_slice(&varlen(clip.len()));
    events.extend_from_slice(&clip);
    let bytes = stream(CB26, 1, &events);
    assert!(has_warning(&bytes, "PLAYLIST_POSITION_OVERFLOW"));

    let discarded = validate_with(reply(&bytes), &bytes, UnverifiedBuildPolicy::Discard);
    assert!(
        matches!(discarded, Ok(ValidatedProjectReply::UnsupportedSavedVersion(found)) if found == CB26),
        "discard must keep the typed unsupported-version outcome"
    );

    let result = promoted(&bytes);
    assert_eq!(result.initial().outcome(), MetadataOutcome::Partial);
    assert!(matches!(
        result.arrangement_end_tick(),
        ProjectField::Unsupported(ProjectReason::PlaylistPositionOverflow)
    ));
    assert!(matches!(
        result.arrangement_span_bars(),
        ProjectField::Unsupported(ProjectReason::PlaylistPositionOverflow)
    ));
    assert!(matches!(
        result.arrangement_estimated_seconds(),
        ProjectField::Unsupported(ProjectReason::PlaylistPositionOverflow)
    ));
}
