use fruitboard_flp_parser::{ExpectedFingerprint, modified_at_ms, parse_bytes, parse_file};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures/parser-corpus")
        .join(name)
}

#[test]
fn installed_build_controls_match_frozen_gui_observations() {
    let packet =
        include_bytes!("../../../fixtures/parser-corpus/cross-build-399-expectations.json");
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(packet),
        "34f062c9dab1f45238a4f81543e633c78ba8022d9aaf300197ddda93512386c0"
    );
    let observations: Value = serde_json::from_slice(packet).unwrap();
    for case in observations["cases"].as_array().unwrap() {
        let name = case["file"].as_str().unwrap();
        let gui = &case["expected"];
        let parsed = parse_bytes(&fs::read(fixture(name)).unwrap());
        assert_eq!(parsed["outcome"], "complete", "{name}");
        for field in ["savedVersion", "channelCount", "channelNames"] {
            assert_eq!(parsed[field]["status"], "extracted", "{name} {field}");
            assert_eq!(parsed[field]["value"], gui[field], "{name} {field}");
        }
        assert_eq!(parsed["baseTempoBpm"]["status"], "extracted", "{name}");
        assert_eq!(
            parsed["baseTempoBpm"]["value"].as_f64().unwrap(),
            gui["baseTempoBpm"].as_f64().unwrap(),
            "{name}"
        );
        let samples = &parsed["sampleReferences"];
        if gui["sampleReferences"].as_array().unwrap().is_empty() {
            assert_eq!(samples["status"], "unavailable", "{name}");
            assert_eq!(samples["reason"], "SAMPLE_REFERENCE_NOT_STORED", "{name}");
            assert!(samples.get("value").is_none(), "{name}");
        } else {
            assert_eq!(samples["status"], "extracted", "{name}");
            assert_eq!(samples["value"], gui["sampleReferences"], "{name}");
        }
        match name {
            "FB5530-Notes.flp" => {
                let pattern = &parsed["patternNoteCounts"]["value"][0];
                assert_eq!(pattern["patternId"], 1);
                assert_eq!(pattern["noteCount"]["value"], 3);
            }
            "FB5530-Plugin.flp" => {
                assert_eq!(parsed["channelGeneratorNames"]["value"][1], "3x Osc");
            }
            "FB5530-Mixer.flp" => assert_eq!(parsed["mixerInsertCount"]["value"], 16),
            _ => {}
        }
    }
}

#[test]
fn approved_corpus_keeps_registered_values_and_typed_outcomes() {
    for (name, version, tempo, channel, pattern_status, pattern_value) in [
        (
            "FIX-BASE-MIN.flp",
            "24.1.0.4225",
            120.0,
            "Sampler",
            "unsupported",
            0,
        ),
        (
            "FIX-FL2024-A.flp",
            "24.1.0.4225",
            140.0,
            "Sampler",
            "unsupported",
            0,
        ),
        (
            "FIX-FL2024-B.flp",
            "24.1.0.4225",
            141.0,
            "Sampler",
            "unsupported",
            0,
        ),
        (
            "FIX-FL2025-MIN.flp",
            "25.1.3.4922",
            130.0,
            "Sampler",
            "unsupported",
            0,
        ),
        (
            "FIX-FL2026-MIN.flp",
            "26.1.0.5530",
            130.0,
            "Sampler",
            "unavailable",
            0,
        ),
        (
            "FIX-FL2026-SAMPLE.flp",
            "26.1.0.5530",
            137.0,
            "Fixture Sample A",
            "unavailable",
            0,
        ),
        (
            "FIX-FL2026-PATTERNS.flp",
            "26.1.0.5530",
            130.0,
            "Sampler",
            "extracted",
            3,
        ),
    ] {
        let bytes = fs::read(fixture(name)).expect("approved fixture");
        let parsed = parse_bytes(&bytes);
        assert_eq!(parsed["outcome"], "complete", "{name}");
        assert_eq!(parsed["savedVersion"]["value"], version, "{name}");
        assert_eq!(parsed["baseTempoBpm"]["value"], tempo, "{name}");
        assert_eq!(parsed["channelCount"]["status"], "extracted", "{name}");
        assert_eq!(parsed["channelCount"]["value"], 1, "{name}");
        assert_eq!(parsed["patternCount"]["status"], pattern_status, "{name}");
        if pattern_status == "extracted" {
            assert_eq!(parsed["patternCount"]["value"], pattern_value, "{name}");
        }
        assert_eq!(parsed["channelNames"]["value"][0], channel, "{name}");
        if matches!(
            name,
            "FIX-FL2025-MIN.flp" | "FIX-FL2026-MIN.flp" | "FIX-FL2026-PATTERNS.flp"
        ) {
            assert_eq!(parsed["channelNames"]["status"], "inferred", "{name}");
            assert_eq!(
                parsed["channelNames"]["method"], "sampler-label-for-known-build",
                "{name}"
            );
            assert_eq!(parsed["channelNames"]["confidence"], "high", "{name}");
        } else {
            assert_eq!(parsed["channelNames"]["status"], "extracted", "{name}");
        }
        if name == "FIX-FL2026-SAMPLE.flp" {
            assert_eq!(parsed["sampleReferences"]["status"], "extracted");
            assert_eq!(
                parsed["sampleReferences"]["value"][0],
                r"C:\Users\Public\Documents\FruitboardFixtures\F12\fixture-silence.wav"
            );
        } else {
            assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
        }
        if version == "26.1.0.5530" {
            assert_eq!(
                parsed["channelGeneratorNames"]["status"], "inferred",
                "{name}"
            );
            assert_eq!(
                parsed["channelGeneratorNames"]["value"],
                serde_json::json!(["Sampler"]),
                "{name}"
            );
            assert_eq!(
                parsed["channelGeneratorNames"]["confidence"], "high",
                "{name}"
            );
        } else {
            assert_eq!(
                parsed["channelGeneratorNames"]["status"], "unsupported",
                "{name}"
            );
        }
    }

    for (name, outcome, code) in [
        ("FIX-RB-TRUNC.flp", "failed", "TRUNCATED_DATA_CHUNK"),
        ("FIX-RB-MALFORM.flp", "failed", "EVENT_LENGTH_OUT_OF_BOUNDS"),
        ("FIX-RB-LIMIT.flp", "failed", "CHANNEL_COUNT_LIMIT"),
    ] {
        let parsed = parse_bytes(&fs::read(fixture(name)).expect("approved fixture"));
        assert_eq!(parsed["outcome"], outcome, "{name}");
        assert_eq!(parsed["code"], code, "{name}");
        assert_eq!(parsed["channelCount"]["status"], "failed", "{name}");
        assert_eq!(
            parsed["channelGeneratorNames"]["status"], "failed",
            "{name}"
        );
    }
    let unknown = parse_bytes(&fs::read(fixture("FIX-RB-UNKNOWN.flp")).unwrap());
    assert_eq!(unknown["outcome"], "partial");
    assert_eq!(unknown["diagnostics"][0]["code"], "UNSUPPORTED_EVENT");
    assert_eq!(unknown["diagnostics"][0]["eventId"], 255);
    assert_eq!(unknown["channelCount"]["value"], 1);
}

#[test]
fn approved_three_sampler_gui_save_preserves_duplicate_labels_read_only() {
    // Registered GUI values precede parser inspection; this exact file/hash
    // received owner publication approval on 2026-10-05 (manifest F15).
    let path = fixture("FIX-FL2026-MULTISAMPLER.flp");
    let before = fs::read(&path).unwrap();
    let hash = "d9f09c8f61293ce1ea95ee925af0bdb67b4978668cc273966e553cc6f2e5a71e";
    assert_eq!(fruitboard_flp_parser::sha256_hex(&before), hash);
    let metadata = fs::metadata(&path).unwrap();
    let parsed = parse_file(
        &path,
        ExpectedFingerprint {
            size: metadata.len(),
            modified_at_ms: modified_at_ms(&metadata).unwrap(),
        },
    );
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(parsed["savedVersion"]["value"], "26.1.0.5530");
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
    assert_eq!(parsed["channelCount"]["value"], 3);
    let labels = serde_json::json!(["Sampler", "Sampler", "Sampler"]);
    assert_eq!(parsed["channelNames"]["value"], labels);
    assert_eq!(parsed["channelNames"]["status"], "inferred");
    assert_eq!(
        parsed["channelNames"]["method"],
        "sampler-label-for-known-build"
    );
    assert_eq!(parsed["channelNames"]["confidence"], "medium");
    for (index, confidence) in ["high", "medium", "medium"].iter().enumerate() {
        assert_eq!(parsed["channelNames"]["items"][index]["value"], "Sampler");
        assert_eq!(
            parsed["channelNames"]["items"][index]["confidence"],
            *confidence
        );
    }
    assert_eq!(parsed["channelGeneratorNames"]["value"], labels);
    assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
    assert_eq!(
        parsed["sampleReferences"]["items"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    for sample in parsed["sampleReferences"]["items"].as_array().unwrap() {
        assert_eq!(sample["status"], "unavailable");
        assert_eq!(sample["reason"], "SAMPLE_REFERENCE_NOT_STORED");
    }
    assert_eq!(
        parsed["playlistPatternClips"]["value"],
        serde_json::json!([])
    );
    assert_eq!(parsed["inputFingerprint"]["hash"]["value"], hash);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn approved_fl2025_three_sampler_save_keeps_qualified_labels_read_only() {
    // GUI observations were registered before saving or parsing. The owner
    // approved these exact F22 fixture and expectation bytes on 2026-10-15.
    let registered =
        include_bytes!("../../../fixtures/parser-corpus/fl2025-multisampler-expectations.json");
    assert_eq!(registered.len(), 3546);
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "b7715ef0c57a27adc3fcb0c22700fa321d668bd3a2b8eb172cc4486b1621637d"
    );
    let expected: Value = serde_json::from_slice(registered).unwrap();
    let path = fixture(expected["fixture"].as_str().unwrap());
    let before = fs::read(&path).unwrap();
    let hash = expected["sha256"].as_str().unwrap();
    assert_eq!(before.len() as u64, expected["bytes"].as_u64().unwrap());
    assert_eq!(fruitboard_flp_parser::sha256_hex(&before), hash);
    let attributes = fs::metadata(&path).unwrap();
    let parsed = parse_file(
        &path,
        ExpectedFingerprint {
            size: attributes.len(),
            modified_at_ms: modified_at_ms(&attributes).unwrap(),
        },
    );
    let gui = &expected["registeredGuiFacts"];
    let contract = &expected["expectedParserContract"];
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(parsed["savedVersion"]["value"], gui["build"]);
    assert_eq!(
        parsed["baseTempoBpm"]["value"].as_f64().unwrap(),
        gui["baseTempoBpm"].as_f64().unwrap()
    );
    assert_eq!(parsed["channelCount"]["value"], gui["channelCount"]);
    assert_eq!(parsed["channelNames"]["value"], gui["channelNames"]);
    for key in ["status", "method", "confidence"] {
        assert_eq!(parsed["channelNames"][key], contract["channelNames"][key]);
    }
    assert_eq!(parsed["channelNames"]["items"].as_array().unwrap().len(), 3);
    for (index, confidence) in contract["channelNames"]["itemConfidence"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(parsed["channelNames"]["items"][index]["status"], "inferred");
        assert_eq!(
            parsed["channelNames"]["items"][index]["value"],
            gui["channelNames"][index]
        );
        assert_eq!(
            parsed["channelNames"]["items"][index]["confidence"],
            *confidence
        );
    }
    assert_eq!(
        parsed["channelGeneratorNames"],
        contract["channelGeneratorNames"]
    );
    assert!(parsed["channelGeneratorNames"].get("value").is_none());
    assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
    let samples = parsed["sampleReferences"]["items"].as_array().unwrap();
    assert_eq!(samples.len(), 3);
    for sample in samples {
        assert_eq!(sample["status"], "unavailable");
        assert_eq!(sample["reason"], "SAMPLE_REFERENCE_NOT_STORED");
        assert!(sample.get("value").is_none());
    }
    assert_eq!(parsed["inputFingerprint"]["hash"]["value"], hash);
    assert_eq!(fs::read(&path).unwrap(), before);
}

fn assert_no_pattern_placements(parsed: &Value) {
    assert_eq!(
        parsed["playlistPatternClips"],
        serde_json::json!({"status":"extracted","value":[]})
    );
    for field in [
        "playlistPatternEndTick",
        "playlistPatternSpanBars",
        "playlistPatternNominalSeconds",
    ] {
        assert_eq!(parsed[field]["status"], "unavailable", "{field}");
        assert_eq!(
            parsed[field]["reason"], "NO_PLAYLIST_PATTERN_CLIPS",
            "{field}"
        );
        assert!(parsed[field].get("value").is_none(), "{field}");
    }
}

#[test]
fn approved_automation_gui_case_has_no_pattern_placements_read_only() {
    // GUI oracle registered before byte inspection; exact F23 files approved
    // on 2026-10-16. Counts below describe the GUI, not parser extraction.
    let registered =
        include_bytes!("../../../fixtures/parser-corpus/fl2026-automation-expectations.json");
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "f59bee2a0f2860cb5fc1739b7381113c2eb0db6d6aec5dc4b3356c1f972b64a9"
    );
    let oracle: Value = serde_json::from_slice(registered).unwrap();
    assert_eq!(oracle["registeredGuiFacts"]["automationClipCount"], 1);
    assert_eq!(
        oracle["registeredGuiFacts"]["automationControlPointCount"],
        3
    );
    assert_eq!(
        oracle["independentlyObservedFraming"]["pointRecordLayoutQualified"],
        false
    );
    let path = fixture(oracle["fixture"].as_str().unwrap());
    let before = fs::read(&path).unwrap();
    let hash = oracle["sha256"].as_str().unwrap();
    assert_eq!(before.len() as u64, oracle["bytes"].as_u64().unwrap());
    assert_eq!(fruitboard_flp_parser::sha256_hex(&before), hash);
    let metadata = fs::metadata(&path).unwrap();
    let parsed = parse_file(
        &path,
        ExpectedFingerprint {
            size: metadata.len(),
            modified_at_ms: modified_at_ms(&metadata).unwrap(),
        },
    );
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(parsed["savedVersion"]["value"], "26.1.0.5530");
    assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
    assert_eq!(parsed["channelCount"]["value"], 2);
    assert_eq!(
        parsed["channelNames"]["value"],
        oracle["registeredGuiFacts"]["channelLabels"]
    );
    assert_eq!(parsed["channelNames"]["status"], "inferred");
    assert_eq!(
        parsed["channelNames"]["method"],
        "mixed-extracted-and-sampler-label"
    );
    assert_eq!(parsed["channelNames"]["confidence"], "medium");
    assert_eq!(parsed["channelNames"]["items"][0]["status"], "inferred");
    assert_eq!(parsed["channelNames"]["items"][0]["confidence"], "high");
    assert_eq!(parsed["channelNames"]["items"][1]["status"], "extracted");
    assert_eq!(parsed["channelGeneratorNames"]["status"], "unsupported");
    assert_eq!(
        parsed["channelGeneratorNames"]["items"][1]["name"]["reason"],
        "GENERATOR_CLASS_UNVERIFIED"
    );
    assert_no_pattern_placements(&parsed);
    assert_automation_counts(&parsed, serde_json::json!(1), serde_json::json!(3));
    assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
    assert_eq!(parsed["inputFingerprint"]["hash"]["value"], hash);
    assert_eq!(fs::read(&path).unwrap(), before);
    let control_path = fixture("FIX-FL2026-MIN.flp");
    let control = fs::read(&control_path).unwrap();
    let parsed_control = parse_bytes(&control);
    assert_eq!(
        parsed_control["playlistPatternClips"]["value"],
        serde_json::json!([])
    );
    assert_automation_counts(&parsed_control, serde_json::json!(0), serde_json::json!(0));
    assert_eq!(fs::read(control_path).unwrap(), control);
}

#[test]
fn approved_automation_differentials_preserve_metadata_and_refusal_read_only() {
    // The owner approved these exact four candidates/expectations on 2026-11-14.
    // GUI counts and byte hypotheses are evidence, not new production fields.
    let registered =
        include_bytes!("../../../fixtures/parser-corpus/automation-differential-expectations.json");
    assert_eq!(registered.len(), 5977);
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "a09f62bbe3a432dcec27649c4f469ce073f253734a7995b5e33ce1f68ed81162"
    );
    let oracle: Value = serde_json::from_slice(registered).unwrap();
    let cases = oracle["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 4);
    for case in cases {
        let path = fixture(case["proposedFile"].as_str().unwrap());
        let before = fs::read(&path).unwrap();
        let hash = case["sha256"].as_str().unwrap();
        assert_eq!(before.len() as u64, case["bytes"].as_u64().unwrap());
        assert_eq!(fruitboard_flp_parser::sha256_hex(&before), hash);
        let attributes = fs::metadata(&path).unwrap();
        let parsed = parse_file(
            &path,
            ExpectedFingerprint {
                size: attributes.len(),
                modified_at_ms: modified_at_ms(&attributes).unwrap(),
            },
        );
        assert_eq!(parsed["outcome"], "complete");
        assert_eq!(parsed["savedVersion"]["value"], oracle["exactSavedBuild"]);
        assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
        assert_eq!(parsed["channelCount"]["value"], 2);
        assert_eq!(parsed["channelNames"]["value"], case["gui"]["channelRows"]);
        assert_eq!(parsed["channelNames"]["status"], "inferred");
        assert_eq!(parsed["channelGeneratorNames"]["status"], "unsupported");
        assert_eq!(
            parsed["channelGeneratorNames"]["items"][1]["name"]["reason"],
            "GENERATOR_CLASS_UNVERIFIED"
        );
        assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
        assert_no_pattern_placements(&parsed);
        assert_automation_counts(
            &parsed,
            serde_json::json!(1),
            case["gui"]["editableControlPoints"].clone(),
        );
        assert_eq!(parsed["inputFingerprint"]["hash"]["value"], hash);
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[test]
fn approved_automation_object_examples_keep_pattern_timeline_empty_read_only() {
    let registered =
        include_bytes!("../../../fixtures/parser-corpus/automation-object-expectations.json");
    assert_eq!(registered.len(), 6777);
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "c206b82e18abdaf11aa8fbc32c3a695e603824bd0c69f4b84421f43f4bc6dfd7"
    );
    let oracle: Value = serde_json::from_slice(registered).unwrap();
    let cases = oracle["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let path = fixture(case["file"].as_str().unwrap());
        let before = fs::read(&path).unwrap();
        assert_eq!(before.len() as u64, case["bytes"].as_u64().unwrap());
        assert_eq!(fruitboard_flp_parser::sha256_hex(&before), case["sha256"]);
        let attributes = fs::metadata(&path).unwrap();
        let parsed = parse_file(
            &path,
            ExpectedFingerprint {
                size: attributes.len(),
                modified_at_ms: modified_at_ms(&attributes).unwrap(),
            },
        );
        assert_eq!(parsed["outcome"], "complete");
        assert_eq!(parsed["savedVersion"]["value"], oracle["savedBuild"]);
        assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
        let mut names = vec![serde_json::json!("Sampler")];
        names.extend(
            case["gui"]["objects"]
                .as_array()
                .unwrap()
                .iter()
                .map(|object| object["name"].clone()),
        );
        assert_eq!(parsed["channelCount"]["value"], names.len());
        assert_eq!(parsed["channelNames"]["value"], serde_json::json!(names));
        assert_eq!(parsed["channelNames"]["status"], "inferred");
        assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
        assert_eq!(parsed["channelGeneratorNames"]["status"], "unsupported");
        for item in parsed["channelGeneratorNames"]["items"]
            .as_array()
            .unwrap()
            .iter()
            .skip(1)
        {
            assert_eq!(item["name"]["reason"], "GENERATOR_CLASS_UNVERIFIED");
        }
        // F45 retains a one-tick automation record even with no visible
        // rectangle. The result here describes pattern placements only.
        assert_no_pattern_placements(&parsed);
        assert_automation_counts(
            &parsed,
            case["gui"]["uniqueNativeAutomationObjects"].clone(),
            case["gui"]["editableControlPoints"].clone(),
        );
        assert_eq!(parsed["inputFingerprint"]["hash"]["value"], case["sha256"]);
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[test]
fn approved_automation_enumeration_controls_preserve_metadata_and_match_counts() {
    let registered =
        include_bytes!("../../../fixtures/parser-corpus/automation-enumeration-expectations.json");
    assert_eq!(registered.len(), 5942);
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "1e9978b757073e885e55659a371a0ea15a1e9ff30525d3733ccb33ad0988831c"
    );
    let oracle: Value = serde_json::from_slice(registered).unwrap();
    let cases = oracle["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 3);
    for case in cases {
        let path = fixture(case["file"].as_str().unwrap());
        let before = fs::read(&path).unwrap();
        assert_eq!(before.len() as u64, case["bytes"].as_u64().unwrap());
        assert_eq!(fruitboard_flp_parser::sha256_hex(&before), case["sha256"]);
        let attributes = fs::metadata(&path).unwrap();
        let parsed = parse_file(
            &path,
            ExpectedFingerprint {
                size: attributes.len(),
                modified_at_ms: modified_at_ms(&attributes).unwrap(),
            },
        );
        let gui = &case["independentGui"];
        assert_eq!(parsed["outcome"], "complete");
        assert_eq!(parsed["savedVersion"]["value"], oracle["savedBuild"]);
        assert_eq!(parsed["baseTempoBpm"]["value"], 130.0);
        assert_eq!(
            parsed["channelCount"]["value"],
            gui["channelRows"].as_array().unwrap().len()
        );
        assert_eq!(parsed["channelNames"]["value"], gui["channelRows"]);
        assert_eq!(parsed["channelNames"]["status"], "inferred");
        assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
        let removed = case["case"] == "C03";
        if removed {
            assert_eq!(parsed["channelGeneratorNames"]["status"], "inferred");
            assert_eq!(
                parsed["channelGeneratorNames"]["value"],
                serde_json::json!(["Sampler"])
            );
        } else {
            assert_eq!(parsed["channelGeneratorNames"]["status"], "unsupported");
            for item in parsed["channelGeneratorNames"]["items"]
                .as_array()
                .unwrap()
                .iter()
                .skip(1)
            {
                assert_eq!(item["name"]["reason"], "GENERATOR_CLASS_UNVERIFIED");
            }
        }
        assert_no_pattern_placements(&parsed);
        assert_automation_counts(
            &parsed,
            case["independentGui"]["nativeAutomationClipObjects"].clone(),
            case["independentGui"]["editableMainCurvePoints"].clone(),
        );
        assert_eq!(parsed["inputFingerprint"]["hash"]["value"], case["sha256"]);
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[test]
fn sanitized_fl21_profile_fixture_matches_frozen_expectations_read_only() {
    let registered = include_bytes!("../../../fixtures/parser-corpus/fl21-3914-expectations.json");
    assert_eq!(registered.len(), 7188);
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "5aaa368b47106a4145765d16cdc4b313335a7a8a3ca6fe05db6428e1c4f0c010"
    );
    let expected: Value = serde_json::from_slice(registered).unwrap();
    let path = fixture(expected["fixture"].as_str().unwrap());
    let before = fs::read(&path).unwrap();
    assert_eq!(before.len() as u64, expected["bytes"].as_u64().unwrap());
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(&before),
        expected["sha256"].as_str().unwrap()
    );
    let parsed = parse_bytes(&before);
    let contract = &expected["expected"];
    assert_eq!(parsed["outcome"], contract["outcome"]);
    assert_eq!(parsed["diagnostics"], contract["diagnostics"]);
    assert_eq!(parsed["savedVersion"], contract["savedVersion"]);
    assert_eq!(parsed["savedEra"], contract["savedEra"]);
    assert_eq!(parsed["buildVerified"], contract["buildVerified"]);
    assert_eq!(parsed["baseTempoBpm"], contract["baseTempoBpm"]);
    assert_eq!(parsed["channelCount"], contract["channelCount"]);
    assert_eq!(parsed["channelNames"], contract["channelNames"]);
    assert_eq!(parsed["sampleReferences"], contract["sampleReferences"]);
    assert_eq!(
        parsed["eraProfile"],
        serde_json::json!({
            "contract":"era-profile-promotion-v1","id":"FL21","version":1,"build":"21.2.2.3914"
        })
    );
    for (field, value) in contract["layoutAndGeneratorStatuses"].as_object().unwrap() {
        assert_eq!(parsed[field], *value, "{field}");
    }
    assert_eq!(
        parsed["projectCreatedLocal"],
        contract["projectCreatedLocal"]
    );
    assert_eq!(
        parsed["flStudioTimeSpentMs"],
        contract["flStudioTimeSpentMs"]
    );
    assert_eq!(parsed["pluginReferences"], contract["pluginReferences"]);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn read_only_file_parse_checks_expected_fingerprint_and_hides_path() {
    let path = fixture("FIX-FL2026-SAMPLE.flp");
    let bytes_before = fs::read(&path).unwrap();
    let metadata = fs::metadata(&path).unwrap();
    let expected = ExpectedFingerprint {
        size: metadata.len(),
        modified_at_ms: modified_at_ms(&metadata).unwrap(),
    };
    let parsed = parse_file(&path, expected);
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(parsed["inputFingerprint"]["size"], expected.size);
    // The digest identifies the parsed bytes and an independent bounded
    // read from the same file verifies them after parsing.
    assert_eq!(parsed["inputFingerprint"]["hash"]["algorithm"], "sha256");
    assert_eq!(
        parsed["inputFingerprint"]["hash"]["value"],
        fruitboard_flp_parser::sha256_hex(&bytes_before)
    );
    assert!(
        !parsed
            .to_string()
            .contains(&path.to_string_lossy().to_string())
    );
    assert_eq!(fs::read(&path).unwrap(), bytes_before);

    let changed = parse_file(
        &path,
        ExpectedFingerprint {
            size: expected.size + 1,
            ..expected
        },
    );
    assert_eq!(changed["code"], "INPUT_CHANGED");
    assert_eq!(fs::read(&path).unwrap(), bytes_before);
}

#[test]
fn approved_note_cases_preserve_registered_metadata_and_source_bytes() {
    let expected: Value = serde_json::from_str(include_str!(
        "../../../fixtures/parser-corpus/pattern-note-expectations.json"
    ))
    .unwrap();
    for slot in ["F16", "F17"] {
        let case = &expected[slot];
        let path = fixture(case["filename"].as_str().unwrap());
        let before = fs::read(&path).unwrap();
        assert_eq!(before.len() as u64, case["bytes"].as_u64().unwrap());
        assert_eq!(fruitboard_flp_parser::sha256_hex(&before), case["sha256"]);
        let metadata = fs::metadata(&path).unwrap();
        let parsed = parse_file(
            &path,
            ExpectedFingerprint {
                size: metadata.len(),
                modified_at_ms: modified_at_ms(&metadata).unwrap(),
            },
        );
        assert_eq!(parsed["outcome"], "complete", "{slot}");
        assert_eq!(parsed["savedVersion"]["value"], expected["savedBuild"]);
        assert_eq!(
            parsed["baseTempoBpm"]["value"].as_f64(),
            expected["baseTempoBpm"].as_f64()
        );
        assert_eq!(
            parsed["channelCount"]["value"],
            case["channels"].as_array().unwrap().len()
        );
        assert_eq!(parsed["channelNames"]["value"], case["channels"]);
        assert_eq!(parsed["channelGeneratorNames"]["value"], case["generators"]);
        assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
        assert_eq!(
            parsed["patternCount"]["value"],
            case["distinctPatternCount"]
        );
        let patterns = case["patterns"].as_array().unwrap().iter().map(|p| {
            serde_json::json!({"patternId":p["patternId"],"name":{"status":"extracted","value":p["name"]}})
        }).collect::<Vec<_>>();
        assert_eq!(parsed["patternNames"]["value"], serde_json::json!(patterns));
        let clips = parsed["playlistPatternClips"]["value"].as_array().unwrap();
        assert_eq!(
            clips.len() as u64,
            case["playlistPlacementCount"].as_u64().unwrap()
        );
        let ids = clips
            .iter()
            .map(|c| c["patternId"].as_u64().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            serde_json::json!(ids),
            if slot == "F16" {
                case["playlistPatternIds"].clone()
            } else {
                serde_json::json!([])
            }
        );
        assert_eq!(parsed["inputFingerprint"]["hash"]["value"], case["sha256"]);
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[test]
fn oversized_buffer_fails_before_event_walk() {
    let bytes = vec![0; fruitboard_flp_parser::MAX_FILE_BYTES as usize + 1];
    let parsed: Value = parse_bytes(&bytes);
    assert_eq!(parsed["code"], "FILE_SIZE_LIMIT");
}

#[test]
fn qualified_note_sequence_fixtures_preserve_existing_metadata_read_only() {
    // This adds genuine-save coverage for existing fields. Actual note sequence
    // extraction and full validation remain a separate product change (#366).
    let registered =
        include_bytes!("../../../fixtures/parser-corpus/note-sequence-expectations.json");
    assert_eq!(
        fruitboard_flp_parser::sha256_hex(registered),
        "372c9f99a23844850b512d47f871ab8a3754eca84187c6d8a5fdd844f82caed8"
    );
    let expected: Value = serde_json::from_slice(registered).unwrap();
    let cases = expected["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 7);
    for case in cases {
        let path = fixture(case["file"].as_str().unwrap());
        let before = fs::read(&path).unwrap();
        assert_eq!(before.len() as u64, case["bytes"].as_u64().unwrap());
        assert_eq!(fruitboard_flp_parser::sha256_hex(&before), case["sha256"]);
        let attributes = fs::metadata(&path).unwrap();
        let parsed = parse_file(
            &path,
            ExpectedFingerprint {
                size: attributes.len(),
                modified_at_ms: modified_at_ms(&attributes).unwrap(),
            },
        );
        assert_eq!(parsed["outcome"], "complete", "{}", case["file"]);
        assert_eq!(parsed["savedVersion"]["value"], expected["savedBuild"]);
        assert_eq!(parsed["baseTempoBpm"]["value"].as_f64(), Some(130.0));
        let gui = &case["independentGui"];
        assert_eq!(
            parsed["channelCount"]["value"],
            gui["channelOrder"].as_array().unwrap().len()
        );
        assert_eq!(parsed["channelNames"]["value"], gui["channelOrder"]);
        assert_eq!(parsed["sampleReferences"]["status"], "unavailable");
        assert_eq!(parsed["patternCount"]["value"], 1);
        assert_eq!(
            parsed["patternNoteCounts"],
            serde_json::json!({
                "status":"extracted", "coverage":"stored-pattern-note-records",
                "value":[{"patternId":1,"noteCount":{"status":"extracted","value":1}}]
            })
        );
        assert_eq!(parsed["inputFingerprint"]["hash"]["value"], case["sha256"]);
        assert_eq!(fs::read(&path).unwrap(), before);
    }
}

#[test]
fn header_count_must_match_channel_events_before_reporting_a_count() {
    let path = fixture("FIX-BASE-MIN.flp");
    let original = fs::read(&path).unwrap();
    let mut changed = original.clone();
    changed[10..12].copy_from_slice(&2_u16.to_le_bytes());
    let parsed = parse_bytes(&changed);
    assert_eq!(parsed["code"], "CHANNEL_COUNT_MISMATCH");
    assert_eq!(parsed["channelCount"]["status"], "failed");
    assert_eq!(fs::read(path).unwrap(), original);
}

#[test]
fn unverified_saved_build_partially_parses_with_a_warning() {
    // Constructed bytes only: a future-era version string over an empty
    // event stream. The generic walker must not hard-refuse the file; it
    // reports the version, warns about the unknown era, and leaves every
    // layout-dependent field unsupported instead of inventing values.
    let version = b"27.0.0.1\0";
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&[0; 6]);
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&((version.len() + 2) as u32).to_le_bytes());
    bytes.push(199);
    bytes.push(version.len() as u8);
    bytes.extend_from_slice(version);
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "partial");
    assert_eq!(parsed["savedVersion"]["value"], "27.0.0.1");
    assert_eq!(parsed["savedEra"], "UNKNOWN");
    assert_eq!(parsed["buildVerified"], false);
    assert!(
        parsed["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["code"] == "UNKNOWN_SAVED_ERA"),
        "{parsed}"
    );
    assert_eq!(parsed["channelCount"]["status"], "extracted");
    assert_eq!(parsed["channelCount"]["value"], 0);
    assert_eq!(parsed["patternCount"]["status"], "unsupported");
    assert_eq!(parsed["channelGeneratorNames"]["status"], "unsupported");
}

fn assert_automation_counts(
    parsed: &serde_json::Value,
    objects: serde_json::Value,
    points: serde_json::Value,
) {
    assert_eq!(
        parsed["automationCounts"],
        serde_json::json!({
            "status": "extracted", "value": {"objectCount": objects, "pointCount": points},
        })
    );
}

#[test]
fn automation_counts_refuse_unqualified_layouts_without_losing_basic_metadata() {
    for name in [
        "FIX-FL2026-SAMPLE.flp",
        "FIX-FL2026-PATTERNS.flp",
        "FIX-FL2026-3XOSC.flp",
        "FIX-FL2026-MULTISAMPLER.flp",
    ] {
        let bytes = fs::read(fixture(name)).unwrap();
        let parsed = parse_bytes(&bytes);
        assert_eq!(parsed["outcome"], "complete", "{name}");
        assert_eq!(parsed["savedVersion"]["value"], "26.1.0.5530", "{name}");
        assert_eq!(
            parsed["automationCounts"],
            serde_json::json!({
                "status": "unavailable", "reason": "AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"
            }),
            "{name}"
        );
    }

    let mut bytes = fs::read(fixture("FIX-FL2026-AUTOMATION.flp")).unwrap();
    bytes[12..14].copy_from_slice(&192u16.to_le_bytes());
    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(
        parsed["automationCounts"]["reason"],
        "AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"
    );
}

#[test]
fn automation_counts_refuse_contradictions_in_the_empty_set() {
    let empty = fs::read(fixture("FIX-FL2026-AUTO-REMOVED.flp")).unwrap();
    let expected = parse_bytes(&empty);
    assert_automation_counts(&expected, serde_json::json!(0), serde_json::json!(0));

    // These byte ranges identify the reviewed events in the fixed corpus files.
    let generator = 451..455;
    assert_eq!(empty[generator.clone()], [201, 2, 0, 0]);
    let playlist = 1323..1325;
    assert_eq!(empty[playlist.clone()], [233, 0]);
    let with_clip = fs::read(fixture("FIX-FL2026-AUTOMATION.flp")).unwrap();
    let curve = &with_clip[1789..1997];
    assert_eq!(curve[..3], [234, 205, 1]);

    let mut named_sampler = empty.clone();
    named_sampler.splice(
        generator,
        [
            201, 14, b'3', 0, b'x', 0, b' ', 0, b'O', 0, b's', 0, b'c', 0, 0, 0,
        ],
    );
    let mut orphan_curve = empty;
    orphan_curve.splice(playlist.end..playlist.end, curve.iter().copied());

    for (case, mut bytes) in [
        ("contradictory Sampler generator", named_sampler),
        ("curve outside a channel", orphan_curve),
    ] {
        let data_len = u32::try_from(bytes.len() - 22).unwrap();
        bytes[18..22].copy_from_slice(&data_len.to_le_bytes());
        let parsed = parse_bytes(&bytes);
        for field in ["outcome", "savedVersion", "baseTempoBpm", "channelCount"] {
            assert_eq!(parsed[field], expected[field], "{case}: {field}");
        }
        assert_eq!(
            parsed["automationCounts"],
            serde_json::json!({
                "status": "unavailable", "reason": "AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"
            }),
            "{case}"
        );
    }
}

#[test]
fn automation_count_refusal_preserves_the_other_fields_on_a_bad_curve() {
    let original = fs::read(fixture("FIX-FL2026-AUTOMATION.flp")).unwrap();
    let prefix = [1, 0, 0, 0, 64, 0, 0, 0, 0, 4, 0, 0, 0, 3, 0, 0, 0];
    let candidates: Vec<_> = original
        .windows(prefix.len())
        .enumerate()
        .filter_map(|(offset, window)| (window == prefix).then_some(offset))
        .collect();
    let [offset] = candidates.as_slice() else {
        panic!("expected the one qualified curve prefix");
    };
    let expected = parse_bytes(&original);
    for wrong_count in [0u32, 2, u32::MAX] {
        let mut bytes = original.clone();
        bytes[offset + 17..offset + 21].copy_from_slice(&wrong_count.to_le_bytes());
        let parsed = parse_bytes(&bytes);
        assert_eq!(parsed["outcome"], expected["outcome"]);
        assert_eq!(parsed["baseTempoBpm"], expected["baseTempoBpm"]);
        assert_eq!(parsed["channelNames"], expected["channelNames"]);
        assert_eq!(
            parsed["automationCounts"],
            serde_json::json!({
                "status": "unavailable", "reason": "AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"
            })
        );
    }
}
