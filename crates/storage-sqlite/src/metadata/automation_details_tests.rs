use super::*;
use serde_json::{Value, json};

fn snapshot(object_count: u64, point_count: u64) -> MetadataSnapshot {
    let content_sha256 = "a".repeat(64);
    MetadataSnapshot {
        header: MetadataSnapshotHeader {
            id: "snapshot".to_owned(),
            project_file_id: "project".to_owned(),
            input_root_id: "root".to_owned(),
            input_location_id: "location".to_owned(),
            input_root_revision: 1,
            input_file_revision: 1,
            input_location_revision: 1,
            input_byte_size: 1,
            input_modified_at_ns: 1,
            input_content_sha256: Some(content_sha256.clone()),
            adapter_id: ADAPTER_ID.to_owned(),
            adapter_version: ADAPTER_VERSION.to_owned(),
            protocol_version: PROTOCOL_VERSION,
            parser_schema_version: SCHEMA_VERSION,
            projection_version: 1,
            outcome: MetadataOutcome::Complete,
            parser_code: None,
            unsupported_saved_version: None,
            parsed_at_ms: 1,
        },
        payload_json: Some(
            json!({
                "projectionVersion": 1,
                "contentSha256": content_sha256,
                "savedVersion": "26.1.0.5530",
                "channelCount": 2,
                "automationCounts": {
                    "status": "extracted",
                    "value": {"objectCount": object_count, "pointCount": point_count}
                },
                "automationDetails": {
                    "status": "extracted",
                    "coverage": "stored-native-automation-clips",
                    "value": [{
                        "clipIndex": 0,
                        "target": {"status": "extracted", "value": "Sampler - Channel volume"},
                        "targetBinding": {
                            "status": "unsupported",
                            "reason": "AUTOMATION_TARGET_BINDING_UNVERIFIED"
                        },
                        "curve": {"status": "extracted", "value": {"pointCount": 3}},
                        "placements": {
                            "status": "unsupported",
                            "reason": "AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED"
                        }
                    }]
                }
            })
            .to_string(),
        ),
    }
}

fn unverified_partial_snapshot(details: Value) -> MetadataSnapshot {
    let mut snapshot = snapshot(1, 3);
    let mut payload: Value =
        serde_json::from_str(snapshot.payload_json.as_deref().unwrap()).unwrap();
    payload["savedVersion"] = json!("26.1.1.5547");
    payload["provenance"] = json!({
        "state": "unverified-partial",
        "savedEra": "FL2026",
        "warning": "UNVERIFIED_SAVED_BUILD",
        "profileBuild": "26.1.0.5530",
    });
    payload["automationDetails"] = details;
    snapshot.payload_json = Some(payload.to_string());
    snapshot
}

#[test]
fn stored_payload_rejects_automation_aggregate_disagreement() {
    assert!(snapshot(1, 3).validate_payload().is_ok());
    assert!(snapshot(2, 3).validate_payload().is_err());
    assert!(snapshot(1, 7).validate_payload().is_err());
    // Regression example: each field is individually well-formed, but their
    // stored aggregate totals cannot describe the same automation clips.
    assert!(snapshot(2, 7).validate_payload().is_err());
}

#[test]
fn stored_payload_accepts_item_level_unsupported_unsafe_target_label() {
    let mut accepted = snapshot(1, 3);
    let mut payload: Value =
        serde_json::from_str(accepted.payload_json.as_deref().unwrap()).unwrap();
    payload["automationDetails"]["value"][0]["target"] = json!({
        "status": "unsupported",
        "reason": "AUTOMATION_TARGET_LABEL_UNSAFE"
    });
    accepted.payload_json = Some(payload.to_string());
    assert!(accepted.validate_payload().is_ok());

    let mut rejected = snapshot(1, 3);
    let mut payload: Value =
        serde_json::from_str(rejected.payload_json.as_deref().unwrap()).unwrap();
    payload["automationDetails"]["value"][0]["target"] = json!({
        "status": "unsupported",
        "reason": "AUTOMATION_TARGET_NOT_STORED"
    });
    rejected.payload_json = Some(payload.to_string());
    assert!(rejected.validate_payload().is_err());
}

#[test]
fn unverified_partial_payload_checks_automation_details_against_saved_build() {
    let withheld = json!({
        "status": "unavailable",
        "reason": "AUTOMATION_DETAILS_UNVERIFIED_BUILD",
        "coverage": "stored-native-automation-clips",
    });
    assert!(
        unverified_partial_snapshot(withheld)
            .validate_payload()
            .is_ok()
    );

    // The payload is otherwise internally consistent and the provenance's
    // profileBuild is the exact-build representative. Stored details must
    // still be rejected because savedVersion is a different FL2026 build.
    let extracted = json!({
        "status": "extracted",
        "coverage": "stored-native-automation-clips",
        "value": [{
            "clipIndex": 0,
            "target": {"status": "extracted", "value": "Sampler - Channel volume"},
            "targetBinding": {
                "status": "unsupported",
                "reason": "AUTOMATION_TARGET_BINDING_UNVERIFIED"
            },
            "curve": {"status": "extracted", "value": {"pointCount": 3}},
            "placements": {
                "status": "unsupported",
                "reason": "AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED"
            }
        }]
    });
    assert!(
        unverified_partial_snapshot(extracted)
            .validate_payload()
            .is_err()
    );
}
