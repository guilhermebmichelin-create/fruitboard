use super::*;
use crate::{MIGRATIONS, tests::TestDirectory};
use fruitboard_flp_parser::validation::validate_descriptor;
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
                        "clipLabel": {"status": "extracted", "value": "Sampler - Channel volume"},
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
fn stored_payload_accepts_item_level_unsupported_unsafe_clip_label() {
    let mut accepted = snapshot(1, 3);
    let mut payload: Value =
        serde_json::from_str(accepted.payload_json.as_deref().unwrap()).unwrap();
    payload["automationDetails"]["value"][0]["clipLabel"] = json!({
        "status": "unsupported",
        "reason": "AUTOMATION_TARGET_LABEL_UNSAFE"
    });
    accepted.payload_json = Some(payload.to_string());
    assert!(accepted.validate_payload().is_ok());

    let mut rejected = snapshot(1, 3);
    let mut payload: Value =
        serde_json::from_str(rejected.payload_json.as_deref().unwrap()).unwrap();
    payload["automationDetails"]["value"][0]["clipLabel"] = json!({
        "status": "unsupported",
        "reason": "AUTOMATION_TARGET_NOT_STORED"
    });
    rejected.payload_json = Some(payload.to_string());
    assert!(rejected.validate_payload().is_err());
}

#[test]
fn schema3_stored_payload_requires_clip_label_and_schema2_target_stays_read_only() {
    let schema3 = snapshot(1, 3);
    assert!(schema3.validate_payload().is_ok());

    let mut schema3_legacy_key = snapshot(1, 3);
    let mut payload: Value =
        serde_json::from_str(schema3_legacy_key.payload_json.as_deref().unwrap()).unwrap();
    let item = payload["automationDetails"]["value"][0]
        .as_object_mut()
        .unwrap();
    let label = item.remove("clipLabel").unwrap();
    item.insert("target".to_owned(), label);
    schema3_legacy_key.payload_json = Some(payload.to_string());
    assert!(schema3_legacy_key.validate_payload().is_err());

    let mut schema2 = snapshot(1, 3);
    schema2.header.parser_schema_version = 2;
    let mut legacy_payload: Value =
        serde_json::from_str(schema2.payload_json.as_deref().unwrap()).unwrap();
    let item = legacy_payload["automationDetails"]["value"][0]
        .as_object_mut()
        .unwrap();
    let label = item.remove("clipLabel").unwrap();
    item.insert("target".to_owned(), label);
    schema2.payload_json = Some(legacy_payload.to_string());
    let original = schema2.payload_json.clone();
    assert!(schema2.validate_payload().is_ok());
    assert_eq!(schema2.payload_json, original);
    let stored: Value = serde_json::from_str(schema2.payload_json.as_deref().unwrap()).unwrap();
    assert!(
        stored["automationDetails"]["value"][0]
            .get("target")
            .is_some()
    );
    assert!(
        stored["automationDetails"]["value"][0]
            .get("clipLabel")
            .is_none()
    );
}

#[test]
fn normalized_path_change_rejects_in_flight_metadata_publication() {
    let directory = TestDirectory::new();
    let (mut database, in_flight_input) = super::tests::setup(&directory, MIGRATIONS.len());
    let initial_revision: i64 = database
        .connection
        .query_row(
            "SELECT metadata_revision FROM file_location WHERE id = 'location'",
            [],
            |row| row.get(0),
        )
        .unwrap();

    database
        .connection
        .execute(
            "UPDATE file_location SET normalized_path = 'v1:i:renamed.flp' WHERE id = 'location'",
            [],
        )
        .unwrap();
    let renamed_revision: i64 = database
        .connection
        .query_row(
            "SELECT metadata_revision FROM file_location WHERE id = 'location'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(renamed_revision, initial_revision + 1);

    let result = database.publish_metadata_snapshot(
        &in_flight_input,
        &super::tests::capabilities(),
        ProtocolReply::Result(super::tests::raw_reply()),
        101,
    );
    assert!(matches!(result, Err(StorageError::Conflict)));
    assert!(
        database
            .current_metadata_snapshot_id("project")
            .unwrap()
            .is_none()
    );
}

#[test]
fn source_rename_hides_current_clip_label_until_recomputed() {
    let directory = TestDirectory::new();
    let (mut database, input) = super::tests::setup(&directory, MIGRATIONS.len());
    let mut raw = super::tests::raw_reply();
    raw["automationDetails"] = json!({
        "status": "extracted",
        "coverage": "stored-native-automation-clips",
        "value": [{
            "clipIndex": 0,
            "clipLabel": {"status": "extracted", "value": "Sampler - Channel volume"},
            "targetBinding": {
                "status": "unsupported",
                "reason": "AUTOMATION_TARGET_BINDING_UNVERIFIED"
            },
            "curve": {"status": "extracted", "value": {"pointCount": 2}},
            "placements": {
                "status": "unsupported",
                "reason": "AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED"
            }
        }]
    });
    let capabilities = validate_descriptor(&json!({
        "adapter": ADAPTER_ID,
        "adapterVersion": ADAPTER_VERSION,
        "fields": [
            "savedVersion", "baseTempoBpm", "channelCount", "channelNames",
            "channelGeneratorNames", "sampleReferences", "projectCreatedLocal",
            "flStudioTimeSpentMs", "filesystemCreatedAtMs", "pluginReferences", "genre",
            "playlistPatternClips", "playlistPatternEndTick",
            "playlistPatternNominalSeconds", "playlistPatternSpanBars",
            "automationDetails"
        ],
        "maxFileBytes": 4194304,
        "maxEvents": 100000,
        "maxChannels": 256,
        "maxEventBytes": 2097152,
        "maxPatterns": 1024,
        "maxPlaylistClips": 1024
    }))
    .unwrap();
    let first = database
        .publish_metadata_snapshot(
            &input,
            &capabilities,
            ProtocolReply::Result(raw.clone()),
            100,
        )
        .unwrap();
    let old_payload = database
        .metadata_snapshot(&first.id)
        .unwrap()
        .unwrap()
        .payload_json()
        .unwrap()
        .to_owned();
    let old_value: Value = serde_json::from_str(&old_payload).unwrap();
    assert_eq!(
        old_value["automationDetails"]["value"][0]["clipLabel"]["value"],
        "Sampler - Channel volume"
    );

    database
        .connection
        .execute(
            "UPDATE project_file SET display_filename = 'renamed.flp' WHERE id = 'project'",
            [],
        )
        .unwrap();
    database
        .connection
        .execute(
            "UPDATE file_location SET normalized_path = 'v1:i:renamed.flp', locator_key = 'v1:i:renamed.flp', relative_path = 'renamed.flp' WHERE id = 'location'",
            [],
        )
        .unwrap();
    assert!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .is_none()
    );
    assert_eq!(
        database
            .metadata_snapshot(&first.id)
            .unwrap()
            .unwrap()
            .payload_json(),
        Some(old_payload.as_str())
    );

    let renamed_input = database
        .capture_metadata_input(&input.root_id, "location")
        .unwrap();
    raw["automationDetails"]["value"][0]["clipLabel"]["value"] = json!("Renamed clip");
    let second = database
        .publish_metadata_snapshot(
            &renamed_input,
            &capabilities,
            ProtocolReply::Result(raw),
            101,
        )
        .unwrap();
    let current: Value = serde_json::from_str(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        current["automationDetails"]["value"][0]["clipLabel"]["value"],
        "Renamed clip"
    );
    assert_eq!(
        database
            .current_metadata_snapshot_id("project")
            .unwrap()
            .as_deref(),
        Some(second.id.as_str())
    );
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
            "clipLabel": {"status": "extracted", "value": "Sampler - Channel volume"},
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
