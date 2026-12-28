//! Explicit FL21 profile promotion (`era-profile-promotion-v1`).
//!
//! The approved fixture is the sanitized minimal derivative of the owner's
//! genuine 21.2.2.3914 save; it carries only synthetic public stored text.

use fruitboard_flp_parser::promotion::{self, FL21_V1};
use fruitboard_flp_parser::supervisor::ProtocolReply;
use fruitboard_flp_parser::validation::*;
use fruitboard_flp_parser::{ExpectedFingerprint, parse_bytes, parse_file, sha256_hex};
use serde_json::{Value, json};

const FIXTURE: &str = "FIX-FL21-3914.flp";
const FIXTURE_SHA256: &str = "900bfdd3642073d657bd29e1f423ce0276f89e0419c0d8099c8f315a1c0b816b";

fn fixture() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parser-corpus")
        .join(FIXTURE)
}

fn reply(bytes: &[u8]) -> Value {
    let mut value = parse_bytes(bytes);
    value["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(bytes)}});
    value["filesystemCreatedAtMs"] = json!({"status":"extracted","value":1000});
    value
}

fn event(id: u8, data: &[u8]) -> Vec<u8> {
    let mut bytes = vec![id];
    if id >= 192 {
        let mut size = data.len();
        loop {
            let byte = (size & 127) as u8;
            size >>= 7;
            bytes.push(byte | if size == 0 { 0 } else { 128 });
            if size == 0 {
                break;
            }
        }
    }
    bytes.extend_from_slice(data);
    bytes
}

fn utf16(value: &str) -> Vec<u8> {
    value
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn append_events(bytes: &[u8], events: impl IntoIterator<Item = Vec<u8>>) -> Vec<u8> {
    let mut result = bytes.to_vec();
    for event in events {
        result.extend_from_slice(&event);
    }
    let data_len = (result.len() - 22) as u32;
    result[18..22].copy_from_slice(&data_len.to_le_bytes());
    result
}

fn descriptor() -> Value {
    let mut value = json!({
        "adapter":"rust-flp-parser","adapterVersion":env!("CARGO_PKG_VERSION"),
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames",
        "sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs",
        "pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds",
        "playlistPatternSpanBars","patternCount","patternNames","patternNoteCounts","patternNoteSequences",
        "mixerInsertCount","mixerInsertNames","automationCounts"],
        "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,
        "maxPatterns":1024,"maxPlaylistClips":1024,
        "maxNoteRecordsPerPattern":65536,"maxNoteRecordsTotal":262144,
        "maxDetailedNotesPerPattern":512,"maxDetailedNotesTotal":1024,"maxNoteSequenceBytes":131072,
        "maxMixerInserts":512,"maxMixerInsertCandidates":512
    });
    value["promotionContract"] = json!(promotion::CONTRACT_VERSION);
    value["promotedProfiles"] = promotion::profiles_json();
    value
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
    capabilities: &ParserCapabilities,
    policy: UnverifiedBuildPolicy,
) -> Result<ValidatedProjectReply, ValidationError> {
    validate_project_reply_with_policy(
        ProtocolReply::Result(value),
        capabilities,
        &context(bytes),
        &context(bytes),
        policy,
    )
}

fn metadata(value: Value, bytes: &[u8], policy: UnverifiedBuildPolicy) -> ValidatedProjectMetadata {
    match validate_with(
        value,
        bytes,
        &validate_descriptor(&descriptor()).unwrap(),
        policy,
    ) {
        Ok(ValidatedProjectReply::Metadata(metadata)) => *metadata,
        Err(error) => panic!("expected promoted metadata, got {error:?}"),
        _ => panic!("expected promoted metadata"),
    }
}

#[test]
fn sanitized_fl21_fixture_parses_as_registered_profile_without_blanket_warning() {
    let path = fixture();
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(sha256_hex(&bytes), FIXTURE_SHA256);
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(parsed["savedVersion"]["value"], "21.2.2.3914");
    assert_eq!(parsed["savedEra"], "FL21_TO_23");
    assert_eq!(parsed["buildVerified"], false);
    assert_eq!(
        parsed["eraProfile"],
        json!({"contract":"era-profile-promotion-v1","id":"FL21","version":1,"build":"21.2.2.3914"})
    );
    assert_eq!(parsed["diagnostics"], json!([]));
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
    assert_eq!(parsed["channelCount"]["value"], 10);
    assert_eq!(parsed["channelNames"]["status"], "unavailable");
    assert_eq!(parsed["channelNames"]["reason"], "CHANNEL_NAME_NOT_STORED");
    let names = parsed["channelNames"]["items"].as_array().unwrap();
    assert_eq!(names.len(), 10);
    assert_eq!(names[0]["value"], "FIXCH01XXXXXXXXX");
    assert_eq!(names[4]["status"], "unavailable");
    assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
    let samples = parsed["sampleReferences"]["items"].as_array().unwrap();
    assert_eq!(samples.len(), 10);
    for index in [0, 1, 2, 5] {
        assert_eq!(samples[index]["status"], "unavailable");
    }
    for index in [3, 4, 6, 7, 8, 9] {
        assert_eq!(samples[index]["status"], "extracted");
        assert!(
            samples[index]["value"]
                .as_str()
                .unwrap()
                .starts_with(r"C:\Users\Public\Documents\FruitboardFixtures\FL21\")
        );
    }
    for field in [
        "patternCount",
        "patternNames",
        "patternNoteCounts",
        "patternNoteSequences",
        "mixerInsertCount",
        "mixerInsertNames",
        "playlistPatternClips",
        "playlistPatternEndTick",
        "playlistPatternNominalSeconds",
        "playlistPatternSpanBars",
        "channelGeneratorNames",
    ] {
        assert_eq!(parsed[field]["status"], "unsupported", "{field}");
    }
    assert_eq!(
        parsed["automationCounts"]["status"], "unavailable",
        "automation counts remain withheld"
    );
    assert_eq!(
        parsed["automationCounts"]["reason"],
        "AUTOMATION_COUNTS_UNVERIFIED_BUILD"
    );
    // The public fixture bytes never change during parsing.
    let metadata = std::fs::metadata(&path).unwrap();
    let parsed_file = parse_file(
        &path,
        ExpectedFingerprint {
            size: metadata.len(),
            modified_at_ms: fruitboard_flp_parser::modified_at_ms(&metadata).unwrap(),
        },
    );
    assert_eq!(parsed_file["savedVersion"]["value"], "21.2.2.3914");
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
}

#[test]
fn promoted_profile_is_default_and_replaces_the_experimental_path() {
    let bytes = std::fs::read(fixture()).unwrap();
    for policy in [
        UnverifiedBuildPolicy::Discard,
        UnverifiedBuildPolicy::PromotePartial,
    ] {
        let value = reply(&bytes);
        assert_eq!(value["outcome"], "complete");
        assert_eq!(value["diagnostics"], json!([]));
        let result = metadata(value, &bytes, policy);
        assert_eq!(
            result.provenance(),
            SnapshotProvenance::PromotedProfile(FL21_V1.canonical())
        );
        assert_eq!(result.initial().outcome(), MetadataOutcome::Complete);
        assert_eq!(result.initial().saved_version(), "21.2.2.3914");
        assert!(matches!(
            result.initial().base_tempo_bpm(),
            Field::Extracted(bpm) if *bpm == 130.0
        ));
        assert_eq!(result.initial().channel_count(), 10);
        assert_eq!(result.initial().channel_names().entries().len(), 10);
        assert_eq!(result.initial().sample_references().entries().len(), 10);
        assert_eq!(
            result.provenance().field_provenance(true),
            FieldProvenance::Promoted
        );
        assert!(matches!(
            result.patterns(),
            SavedPatterns::Unsupported(PatternSupport::NotAdvertised)
        ));
        assert!(matches!(
            result.channel_generators(),
            ChannelGenerators::Unsupported(GeneratorReason::NotAdvertised)
        ));
        assert_eq!(
            result.automation_counts(),
            SavedAutomationCounts::NotAdvertised
        );
        assert!(matches!(
            result.arrangement_end_tick(),
            ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
        ));
        assert!(matches!(
            result.project_created_local(),
            ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
        ));
        assert!(matches!(
            result.fl_studio_time_spent_ms(),
            ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
        ));
        assert!(matches!(
            result.filesystem_created_at_ms(),
            ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
        ));
        assert!(result.plugins().is_empty());
    }
}

#[test]
fn exact_fl21_profile_drops_constructed_project_info_and_plugin_records() {
    let base = std::fs::read(fixture()).unwrap();
    let project_info = [
        46_112.5_f64.to_le_bytes(),
        (90.0_f64 / 1440.0).to_le_bytes(),
    ]
    .concat();
    let bytes = append_events(
        &base,
        [
            event(237, &project_info),
            event(201, &utf16("UNAPPROVED EXTRA PLUGIN")),
        ],
    );

    let parsed = parse_bytes(&bytes);
    for field in [
        "projectCreatedLocal",
        "flStudioTimeSpentMs",
        "pluginReferences",
    ] {
        assert_eq!(parsed[field]["status"], "unsupported", "{field}");
        assert_eq!(parsed[field]["reason"], "FIELD_NOT_IN_PROFILE", "{field}");
        assert!(parsed[field].get("value").is_none(), "{field}");
    }
    assert!(!parsed.to_string().contains("UNAPPROVED EXTRA PLUGIN"));
    assert!(!parsed.to_string().contains("2026-03-31"));

    // Exercise the native trust boundary even if an older or compromised
    // parser reply includes the unqualified values.
    let mut forged = reply(&bytes);
    forged["projectCreatedLocal"] = json!({"status":"extracted",
        "value":"2026-03-31T12:00:00.000","timezone":"unspecified-local"});
    forged["flStudioTimeSpentMs"] = json!({"status":"extracted","value":5_400_000});
    forged["pluginReferences"] = json!({"status":"extracted","coverage":"top-level-saved-references",
        "value":[{"className":{"status":"extracted","value":"UNAPPROVED EXTRA PLUGIN"},
            "name":{"status":"extracted","value":"UNAPPROVED EXTRA PLUGIN"},
            "vendor":{"status":"unavailable","reason":"PLUGIN_VENDOR_NOT_STORED"}}]});
    let result = metadata(forged, &bytes, UnverifiedBuildPolicy::Discard);
    assert!(result.project_created_local().value().is_none());
    assert!(result.fl_studio_time_spent_ms().value().is_none());
    assert!(result.filesystem_created_at_ms().value().is_none());
    assert!(result.plugins().is_empty());
}

#[test]
fn promoted_profile_accepts_field_poison_that_retains_every_stored_item() {
    let mut events = vec![64, 0, 0, 21, 0];
    events.extend(event(203, &utf16("Original")));
    events.extend(event(196, &utf16("first.wav")));
    events.extend(event(203, &utf16("Duplicate")));
    events.extend(event(196, &utf16("second.wav")));
    let mut body = vec![199, (FL21_V1.builds()[0].len() + 1) as u8];
    body.extend_from_slice(FL21_V1.builds()[0].as_bytes());
    body.push(0);
    body.extend_from_slice(&events);
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&96_u16.to_le_bytes());
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&body);

    let raw = reply(&bytes);
    assert_eq!(raw["outcome"], "partial");
    assert_eq!(raw["channelNames"]["status"], "unavailable");
    assert_eq!(raw["channelNames"]["reason"], "MULTIPLE_CHANNEL_NAMES");
    assert_eq!(raw["channelNames"]["items"][0]["status"], "extracted");
    assert_eq!(
        raw["sampleReferences"]["reason"],
        "MULTIPLE_SAMPLE_REFERENCES"
    );
    assert_eq!(raw["sampleReferences"]["items"][0]["status"], "extracted");

    let result = metadata(raw, &bytes, UnverifiedBuildPolicy::Discard);
    assert_eq!(
        result.provenance(),
        SnapshotProvenance::PromotedProfile(FL21_V1.canonical())
    );
    assert_eq!(result.initial().outcome(), MetadataOutcome::Partial);
    assert_eq!(
        result.initial().channel_names().status(),
        ListStatus::Unavailable(MissingReason::ChannelNameNotStored)
    );
    assert_eq!(
        result.initial().channel_names().entries()[0].value(),
        Some("Original")
    );
    assert_eq!(
        result.initial().sample_references().entries()[0].value(),
        Some("first.wav")
    );
}

#[test]
fn promoted_profile_accepts_fail_soft_field_poison_without_inventing_values() {
    let bytes = std::fs::read(fixture()).unwrap();
    let mut value = reply(&bytes);
    value["baseTempoBpm"] = json!({"status":"unavailable","reason":"MULTIPLE_BASE_TEMPOS"});
    value["diagnostics"] = json!([{"code":"MULTIPLE_BASE_TEMPOS"}]);
    value["outcome"] = json!("partial");
    let result = metadata(value, &bytes, UnverifiedBuildPolicy::Discard);
    assert_eq!(
        result.provenance(),
        SnapshotProvenance::PromotedProfile(FL21_V1.canonical())
    );
    assert_eq!(result.initial().outcome(), MetadataOutcome::Partial);
    assert!(matches!(
        result.initial().base_tempo_bpm(),
        Field::Unavailable(MissingReason::BaseTempoAbsent)
    ));
    assert_eq!(result.initial().channel_names().entries().len(), 10);
}

#[test]
fn promoted_profile_rejects_spoofed_markers_versions_and_verified_claims() {
    let bytes = std::fs::read(fixture()).unwrap();
    let capabilities = validate_descriptor(&descriptor()).unwrap();
    let base = reply(&bytes);

    // Missing marker for an advertised promoted exact build fails closed.
    let mut missing = base.clone();
    missing.as_object_mut().unwrap().remove("eraProfile");
    assert!(matches!(
        validate_with(
            missing,
            &bytes,
            &capabilities,
            UnverifiedBuildPolicy::Discard
        ),
        Err(ValidationError::InvalidReply)
    ));

    for (pointer, replacement) in [
        ("/eraProfile/contract", json!("era-profile-promotion-v2")),
        ("/eraProfile/id", json!("FL20")),
        ("/eraProfile/version", json!(2)),
        ("/eraProfile/build", json!("21.2.3.4004")),
        ("/buildVerified", json!(true)),
        ("/savedEra", json!("FL20")),
        ("/outcome", json!("partial")),
    ] {
        let mut invalid = base.clone();
        if pointer == "/savedEra" || pointer == "/buildVerified" {
            *invalid.pointer_mut(pointer).unwrap() = replacement;
        } else if pointer == "/outcome" {
            invalid["outcome"] = replacement;
        } else {
            *invalid.pointer_mut(pointer).unwrap() = replacement;
        }
        assert!(
            validate_with(
                invalid,
                &bytes,
                &capabilities,
                UnverifiedBuildPolicy::Discard
            )
            .is_err(),
            "{pointer}"
        );
    }

    // A blanket warning is not allowed over a promoted profile reply.
    let mut warned = base.clone();
    warned["diagnostics"] = json!([{
        "code":"UNVERIFIED_SAVED_BUILD",
        "savedVersion":"21.2.2.3914",
        "era":"FL21_TO_23"
    }]);
    assert!(
        validate_with(
            warned,
            &bytes,
            &capabilities,
            UnverifiedBuildPolicy::PromotePartial
        )
        .is_err()
    );

    // An inferred Sampler default can never slip into promoted channel names.
    let mut inferred = base.clone();
    inferred["channelNames"] = json!({"status":"inferred","value":["Sampler"],"method":"sampler-label-for-known-build","confidence":"high","items":[{"status":"inferred","value":"Sampler","method":"sampler-label-for-known-build","confidence":"high"}]});
    assert!(
        validate_with(
            inferred,
            &bytes,
            &capabilities,
            UnverifiedBuildPolicy::Discard
        )
        .is_err()
    );

    // A descriptor without the explicit capability cannot admit the build.
    let mut old_descriptor = descriptor();
    old_descriptor
        .as_object_mut()
        .unwrap()
        .remove("promotionContract");
    old_descriptor
        .as_object_mut()
        .unwrap()
        .remove("promotedProfiles");
    let old = validate_descriptor(&old_descriptor).unwrap();
    assert!(matches!(
        validate_with(base.clone(), &bytes, &old, UnverifiedBuildPolicy::Discard),
        Err(ValidationError::InvalidReply)
    ));
}

#[test]
fn neighboring_fl21_build_is_not_admitted_or_promoted_by_the_profile() {
    // Constructed 21.2.3.4004 bytes: same minimal valid shape, neighboring
    // build. It must not match the FL21 v1 profile's exact build.
    let mut bytes = std::fs::read(fixture()).unwrap();
    let marker = b"21.2.2.3914";
    let offset = bytes
        .windows(marker.len())
        .position(|window| window == marker)
        .unwrap();
    bytes[offset..offset + marker.len()].copy_from_slice(b"21.2.3.4004");
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["savedVersion"]["value"], "21.2.3.4004");
    assert!(parsed.get("eraProfile").is_none());
    assert_eq!(parsed["diagnostics"][0]["code"], "UNVERIFIED_SAVED_BUILD");
    let capabilities = validate_descriptor(&descriptor()).unwrap();
    let value = reply(&bytes);
    assert!(matches!(
        validate_with(
            value,
            &bytes,
            &capabilities,
            UnverifiedBuildPolicy::Discard
        ),
        Ok(ValidatedProjectReply::UnsupportedSavedVersion(version)) if version == "21.2.3.4004"
    ));
    assert!(matches!(
        validate_with(
            reply(&bytes),
            &bytes,
            &capabilities,
            UnverifiedBuildPolicy::PromotePartial
        ),
        Ok(ValidatedProjectReply::UnsupportedSavedVersion(version)) if version == "21.2.3.4004"
    ));
}

#[test]
fn promoted_profile_rejects_header_channel_mismatch_and_arbitrary_markers() {
    let mut bytes = std::fs::read(fixture()).unwrap();
    bytes[10..12].copy_from_slice(&11_u16.to_le_bytes());
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "failed");
    assert_eq!(parsed["code"], "CHANNEL_COUNT_MISMATCH");
    let capabilities = validate_descriptor(&descriptor()).unwrap();
    let result = validate_reply_with_policy(
        ProtocolReply::Result(reply(&bytes)),
        &capabilities,
        &context(&bytes),
        &context(&bytes),
        UnverifiedBuildPolicy::Discard,
    );
    assert!(matches!(
        result,
        Ok(ValidatedReply::Failed(code)) if code.as_str() == "CHANNEL_COUNT_MISMATCH"
    ));
}
