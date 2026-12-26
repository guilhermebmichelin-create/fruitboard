use fruitboard_flp_parser::parse_bytes;
use fruitboard_flp_parser::validation::{
    SavedAutomationClipLabel, SavedAutomationDetails, ValidationError,
    validate_stored_automation_details, validate_stored_automation_details_for_schema,
};
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;

const PLAIN: &str = "Sampler - Channel volume";
const SECOND: &str = "Sampler - Channel volume #2";
const UNSUPPORTED_PLACEMENTS: &str = "AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED";

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parser-corpus")
        .join(name)
}

fn detail(clip_index: u64, clip_label: &str, point_count: u64) -> Value {
    json!({
        "clipIndex": clip_index,
        "clipLabel": {"status": "extracted", "value": clip_label},
        "targetBinding": {
            "status": "unsupported",
            "reason": "AUTOMATION_TARGET_BINDING_UNVERIFIED"
        },
        "curve": {"status": "extracted", "value": {"pointCount": point_count}},
        "placements": {"status": "unsupported", "reason": UNSUPPORTED_PLACEMENTS},
    })
}

fn extracted(items: Vec<Value>) -> Value {
    json!({
        "status": "extracted",
        "coverage": "stored-native-automation-clips",
        "value": items,
    })
}

fn parse(name: &str) -> Value {
    let bytes = fs::read(fixture(name)).unwrap();
    let parsed = parse_bytes(&bytes);
    assert_eq!(fs::read(fixture(name)).unwrap(), bytes, "{name} mutated");
    parsed
}

/// GUI expectations come from the frozen approval JSONs (F11/F23,
/// automation-differential F39-F42, automation-objects F43-F45,
/// automation-enumeration F46-F48). Fixture bytes are never rewritten here.
#[test]
fn approved_corpus_details_match_frozen_gui_expectations() {
    let cases: Vec<(&str, Value)> = vec![
        ("FIX-FL2026-MIN.flp", extracted(vec![])),
        ("FIX-FL2026-AUTO-REMOVED.flp", extracted(vec![])),
        (
            "FIX-FL2026-AUTOMATION.flp",
            extracted(vec![detail(0, PLAIN, 3)]),
        ),
        (
            "FIX-FL2026-AUTO-2POINT.flp",
            extracted(vec![detail(0, PLAIN, 2)]),
        ),
        (
            "FIX-FL2026-AUTO-4POINT.flp",
            extracted(vec![detail(0, PLAIN, 4)]),
        ),
        (
            "FIX-FL2026-AUTO-REPEATED.flp",
            extracted(vec![detail(0, PLAIN, 3)]),
        ),
        (
            "FIX-FL2026-AUTO-UNPLACED.flp",
            extracted(vec![detail(0, PLAIN, 3)]),
        ),
        (
            "FIX-FL2026-AUTO-MOVED.flp",
            extracted(vec![detail(0, PLAIN, 3)]),
        ),
        (
            "FIX-FL2026-AUTO-TWO-OBJECTS.flp",
            extracted(vec![detail(0, PLAIN, 2), detail(1, SECOND, 4)]),
        ),
        (
            "FIX-FL2026-AUTO-1POINT.flp",
            extracted(vec![detail(0, PLAIN, 1)]),
        ),
        (
            "FIX-FL2026-AUTO-REORDERED.flp",
            extracted(vec![detail(0, SECOND, 4), detail(1, PLAIN, 2)]),
        ),
        (
            "FIX-FL2026-AUTO-4POINT-ONLY.flp",
            extracted(vec![detail(0, SECOND, 4)]),
        ),
    ];
    for (name, expected) in cases {
        let parsed = parse(name);
        assert_eq!(parsed["savedVersion"]["value"], "26.1.0.5530", "{name}");
        assert_eq!(parsed["automationDetails"], expected, "{name}");
        // The detail list and the totals field must agree exactly.
        let counts = &parsed["automationCounts"];
        assert_eq!(counts["status"], "extracted", "{name}");
        let items = expected["value"].as_array().unwrap();
        assert_eq!(counts["value"]["objectCount"], items.len(), "{name}");
        let points: u64 = items
            .iter()
            .map(|item| item["curve"]["value"]["pointCount"].as_u64().unwrap())
            .sum();
        assert_eq!(counts["value"]["pointCount"], points, "{name}");
    }
}

#[test]
fn schema3_parser_emits_clip_label_without_target_alias() {
    assert_eq!(fruitboard_flp_parser::SCHEMA_VERSION, 3);
    let details = parse("FIX-FL2026-AUTOMATION.flp")["automationDetails"].clone();
    assert_eq!(details["status"], "extracted");
    assert_eq!(
        details["value"][0]["clipLabel"],
        json!({"status": "extracted", "value": PLAIN})
    );
    assert!(details["value"][0].get("target").is_none());
}

#[test]
fn unsafe_clip_label_only_withholds_its_label_and_keeps_good_siblings() {
    let mut bytes = fs::read(fixture("FIX-FL2026-AUTO-TWO-OBJECTS.flp")).unwrap();
    let needle: Vec<u8> = PLAIN.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let offset = bytes
        .windows(needle.len())
        .position(|window| window == needle.as_slice())
        .expect("saved first clip label");
    // Replace the first UTF-16 code unit with U+202E RIGHT-TO-LEFT OVERRIDE.
    bytes[offset..offset + 2].copy_from_slice(&0x202e_u16.to_le_bytes());

    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["savedVersion"]["value"], "26.1.0.5530");
    assert_eq!(parsed["outcome"], "complete");
    assert_eq!(
        parsed["automationCounts"],
        json!({"status": "extracted", "value": {"objectCount": 2, "pointCount": 6}})
    );
    let details = &parsed["automationDetails"];
    assert_eq!(details["status"], "extracted");
    assert_eq!(details["coverage"], "stored-native-automation-clips");
    let items = details["value"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(
        items[0]["clipLabel"],
        json!({"status": "unsupported", "reason": "AUTOMATION_TARGET_LABEL_UNSAFE"})
    );
    assert!(items[0]["clipLabel"].get("value").is_none());
    assert_eq!(
        items[0]["curve"],
        json!({"status": "extracted", "value": {"pointCount": 2}})
    );
    assert_eq!(
        items[1]["clipLabel"],
        json!({"status": "extracted", "value": SECOND})
    );
    assert_eq!(
        items[1]["curve"],
        json!({"status": "extracted", "value": {"pointCount": 4}})
    );
    assert!(!details.to_string().contains('\u{202e}'));
}

#[test]
fn unqualified_layouts_and_builds_never_emit_partial_details() {
    for name in [
        "FIX-FL2026-SAMPLE.flp",
        "FIX-FL2026-PATTERNS.flp",
        "FIX-FL2026-MULTISAMPLER.flp",
    ] {
        assert_eq!(
            parse(name)["automationDetails"],
            json!({
                "status": "unavailable",
                "reason": "AUTOMATION_DETAILS_UNVERIFIED_LAYOUT",
                "coverage": "stored-native-automation-clips",
            }),
            "{name}"
        );
    }
    assert_eq!(
        parse("FIX-FL2025-MIN.flp")["automationDetails"],
        json!({
            "status": "unavailable",
            "reason": "AUTOMATION_DETAILS_UNVERIFIED_BUILD",
            "coverage": "stored-native-automation-clips",
        })
    );
}

#[test]
fn unverified_fl2026_build_keeps_details_withheld() {
    // Keep the genuine FL2026 event layout, but change only its build string
    // to exercise the era-wide path without claiming compatibility evidence.
    let mut bytes = fs::read(fixture("FIX-FL2026-AUTOMATION.flp")).unwrap();
    let verified_build = b"26.1.0.5530";
    let offset = bytes
        .windows(verified_build.len())
        .position(|window| window == verified_build)
        .expect("fixture saved build");
    bytes[offset..offset + verified_build.len()].copy_from_slice(b"26.1.1.5547");

    let parsed = parse_bytes(&bytes);
    assert_eq!(parsed["savedVersion"]["value"], "26.1.1.5547");
    assert_eq!(parsed["buildVerified"], false);
    assert_eq!(
        parsed["automationDetails"],
        json!({
            "status": "unavailable",
            "reason": "AUTOMATION_DETAILS_UNVERIFIED_BUILD",
            "coverage": "stored-native-automation-clips",
        })
    );
}

#[test]
fn no_corpus_file_claims_a_placement_count() {
    let corpus = fixture("FIX-FL2026-MIN.flp")
        .parent()
        .unwrap()
        .to_path_buf();
    let mut files: Vec<_> = fs::read_dir(&corpus)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "flp"))
        .collect();
    files.sort();
    assert!(!files.is_empty());
    for path in files {
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let parsed = parse_bytes(&fs::read(&path).unwrap());
        let details = parsed["automationDetails"].to_string();
        assert!(!details.contains("occurrenceCount"), "{name}");
        assert!(!details.contains("placementCount"), "{name}");
        if parsed["automationDetails"]["status"] == "extracted" {
            for item in parsed["automationDetails"]["value"].as_array().unwrap() {
                assert_eq!(
                    item["placements"],
                    json!({"status": "unsupported", "reason": UNSUPPORTED_PLACEMENTS}),
                    "{name}"
                );
            }
        }
        if parsed["outcome"] == "failed" {
            assert_eq!(
                parsed["automationDetails"],
                json!({"status": "failed", "reason": parsed["code"]}),
                "{name}"
            );
        }
    }
}

fn stored(value: Value) -> Result<SavedAutomationDetails, ValidationError> {
    stored_with_channel_count(value, 2)
}

fn stored_with_channel_count(
    value: Value,
    channel_count: u16,
) -> Result<SavedAutomationDetails, ValidationError> {
    validate_stored_automation_details(Some(&value), "26.1.0.5530", channel_count)
}

#[test]
fn schema3_native_validation_accepts_only_the_exact_clip_label_shape() {
    let good = extracted(vec![detail(0, PLAIN, 3), detail(1, SECOND, 4)]);
    let validated = stored(good.clone()).unwrap();
    let SavedAutomationDetails::Extracted(items) = &validated else {
        panic!("expected extracted details");
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].clip_index(), 0);
    assert_eq!(
        items[1].clip_label(),
        &SavedAutomationClipLabel::Extracted(SECOND.to_owned())
    );
    assert_eq!(items[1].point_count(), 4);

    // Malformed items can leave gaps in the source indices, but every source
    // index must still refer to a possible channel in the saved project.
    assert!(
        stored_with_channel_count(
            extracted(vec![detail(0, PLAIN, 3), detail(2, SECOND, 4)]),
            3,
        )
        .is_ok()
    );
    assert_eq!(
        stored(extracted(vec![detail(0, PLAIN, 3), detail(7, SECOND, 4)])),
        Err(ValidationError::InvalidReply)
    );

    let reject = |mut value: Value, mutate: &str| {
        match mutate {
            "numeric-placements" => {
                value["value"][0]["placements"] = json!({"status": "extracted", "value": 1});
            }
            "zero-placements" => {
                value["value"][0]["placements"] = json!(0);
            }
            "reordered-index" => value["value"][0]["clipIndex"] = json!(1),
            "zero-points" => value["value"][0]["curve"]["value"]["pointCount"] = json!(0),
            "extra-label-key" => value["value"][0]["clipLabel"]["channel"] = json!("Sampler"),
            "unsupported-label-reason" => {
                value["value"][0]["clipLabel"] =
                    json!({"status": "unsupported", "reason": "AUTOMATION_TARGET_NOT_STORED"});
            }
            "binding-claim" => {
                value["value"][0]["targetBinding"] =
                    json!({"status": "extracted", "value": "Sampler"});
            }
            "missing-coverage" => {
                value.as_object_mut().unwrap().remove("coverage");
            }
            _ => unreachable!(),
        }
        assert_eq!(
            stored(value),
            Err(ValidationError::InvalidReply),
            "{mutate}"
        );
    };
    for case in [
        "numeric-placements",
        "zero-placements",
        "reordered-index",
        "zero-points",
        "extra-label-key",
        "unsupported-label-reason",
        "binding-claim",
        "missing-coverage",
    ] {
        reject(good.clone(), case);
    }

    // Absent stored label stays per-object unavailable, never inferred.
    let mut absent = good.clone();
    absent["value"][0]["clipLabel"] =
        json!({"status": "unavailable", "reason": "AUTOMATION_TARGET_NOT_STORED"});
    let validated = stored(absent).unwrap();
    let SavedAutomationDetails::Extracted(items) = &validated else {
        panic!("expected extracted details");
    };
    assert_eq!(
        items[0].clip_label(),
        &SavedAutomationClipLabel::Unavailable
    );

    // An unsafe stored label is withheld per item, not by rejecting siblings.
    let mut unsupported_label = good.clone();
    unsupported_label["value"][0]["clipLabel"] =
        json!({"status": "unsupported", "reason": "AUTOMATION_TARGET_LABEL_UNSAFE"});
    let validated = stored(unsupported_label).unwrap();
    let SavedAutomationDetails::Extracted(items) = &validated else {
        panic!("expected extracted details");
    };
    assert_eq!(
        items[0].clip_label(),
        &SavedAutomationClipLabel::Unsupported
    );
    assert_eq!(
        items[1].clip_label(),
        &SavedAutomationClipLabel::Extracted(SECOND.to_owned())
    );
    assert_eq!(items[0].point_count(), 3);

    // Empty extracted list requires the one-channel empty-set shape.
    assert!(matches!(
        validate_stored_automation_details(
            Some(&extracted(vec![])),
            "26.1.0.5530",
            1,
        )
        .unwrap(),
        SavedAutomationDetails::Extracted(ref items) if items.is_empty()
    ));
    assert_eq!(
        validate_stored_automation_details(Some(&extracted(vec![])), "26.1.0.5530", 2,),
        Err(ValidationError::InvalidReply)
    );

    // Whole-field refusals keep their fixed reasons and coverage.
    assert_eq!(
        stored(json!({
            "status": "unavailable",
            "reason": "AUTOMATION_DETAILS_UNVERIFIED_LAYOUT",
            "coverage": "stored-native-automation-clips",
        }))
        .unwrap(),
        SavedAutomationDetails::UnverifiedLayout
    );
    // Impossible channel counts are rejected even when the field itself is
    // terminal and carries no clip data.
    assert_eq!(
        validate_stored_automation_details(
            Some(&json!({
                "status": "unavailable",
                "reason": "AUTOMATION_DETAILS_UNVERIFIED_LAYOUT",
                "coverage": "stored-native-automation-clips",
            })),
            "26.1.0.5530",
            257,
        ),
        Err(ValidationError::InvalidReply)
    );
    assert_eq!(
        validate_stored_automation_details(
            Some(&json!({
                "status": "unavailable",
                "reason": "AUTOMATION_DETAILS_UNVERIFIED_BUILD",
                "coverage": "stored-native-automation-clips",
            })),
            "25.1.3.4922",
            257,
        ),
        Err(ValidationError::InvalidReply)
    );
    assert_eq!(
        validate_stored_automation_details(
            Some(&json!({
                "status": "unavailable",
                "reason": "AUTOMATION_DETAILS_UNVERIFIED_LAYOUT",
                "coverage": "stored-native-automation-clips",
            })),
            "26.1.0.5530",
            256,
        )
        .unwrap(),
        SavedAutomationDetails::UnverifiedLayout
    );
    assert_eq!(
        validate_stored_automation_details(Some(&good), "25.1.3.4922", 2),
        Err(ValidationError::InvalidReply)
    );
    assert_eq!(
        validate_stored_automation_details(
            Some(&json!({
                "status": "unavailable",
                "reason": "AUTOMATION_DETAILS_UNVERIFIED_BUILD",
                "coverage": "stored-native-automation-clips",
            })),
            "25.1.3.4922",
            2,
        )
        .unwrap(),
        SavedAutomationDetails::UnverifiedBuild
    );
    assert_eq!(
        validate_stored_automation_details(None, "26.1.0.5530", 2).unwrap(),
        SavedAutomationDetails::NotAdvertised
    );
}

#[test]
fn schema3_accepts_sparse_clip_indices_after_a_malformed_item_is_dropped() {
    let value = extracted(vec![detail(0, PLAIN, 3), detail(2, SECOND, 4)]);
    let validated =
        validate_stored_automation_details_for_schema(Some(&value), "26.1.0.5530", 3, 3).unwrap();
    let SavedAutomationDetails::Extracted(items) = validated else {
        panic!("expected extracted details");
    };
    assert_eq!(
        items
            .iter()
            .map(|item| item.clip_index())
            .collect::<Vec<_>>(),
        [0, 2]
    );
}

#[test]
fn schema2_snapshot_with_target_remains_readable_without_rewriting() {
    let mut legacy_detail = detail(0, PLAIN, 3);
    let legacy_object = legacy_detail.as_object_mut().unwrap();
    let legacy_clip_label = legacy_object.remove("clipLabel").unwrap();
    legacy_object.insert("target".to_owned(), legacy_clip_label);
    let legacy = extracted(vec![legacy_detail]);

    let validated =
        validate_stored_automation_details_for_schema(Some(&legacy), "26.1.0.5530", 2, 2).unwrap();
    let SavedAutomationDetails::Extracted(items) = validated else {
        panic!("expected legacy extracted details");
    };
    assert_eq!(
        items[0].clip_label(),
        &SavedAutomationClipLabel::Extracted(PLAIN.to_owned())
    );
    assert!(legacy["value"][0].get("target").is_some());
    assert!(legacy["value"][0].get("clipLabel").is_none());
    assert_eq!(
        validate_stored_automation_details_for_schema(Some(&legacy), "26.1.0.5530", 2, 3,),
        Err(ValidationError::InvalidReply)
    );
}
