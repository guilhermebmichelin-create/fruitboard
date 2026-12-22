use super::tests::{capabilities, reply, setup};
use super::*;
use crate::MIGRATIONS;
use crate::tests::TestDirectory;
use rusqlite::params;
use serde_json::{Value, json};

fn stored_payload(db: &Database, id: &str) -> Value {
    serde_json::from_str(
        db.metadata_snapshot(id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap()
}

#[test]
fn stored_channel_generator_projection_rejects_malformed_payloads() {
    let directory = TestDirectory::new();
    let (mut db, input) = setup(&directory, MIGRATIONS.len());
    let header = db
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 100)
        .unwrap();
    let original = stored_payload(&db, &header.id);
    assert_eq!(
        original["channelGeneratorNames"],
        json!({"items":[{
            "status":"inferred",
            "value":"Sampler",
            "method":"sampler-generator-default-for-known-build",
            "confidence":"high"
        }]})
    );
    assert!(db.current_metadata_snapshot("project").unwrap().is_some());

    let mut invalid = Vec::new();
    let mut extra = original.clone();
    extra["channelGeneratorNames"]["unexpected"] = json!("must reject");
    invalid.push(("top-level extra field", extra));

    let mut extra = original.clone();
    extra["channelGeneratorNames"]["items"][0]["unexpected"] = json!("must reject");
    invalid.push(("item extra field", extra));

    let mut wrong_count = original.clone();
    wrong_count["channelGeneratorNames"] = json!({"items": []});
    invalid.push(("item count mismatch", wrong_count));

    let mut forged_inferred = original.clone();
    forged_inferred["channelGeneratorNames"] = json!({"items":[{
        "status":"inferred",
        "value":"3x Osc",
        "method":"sampler-generator-default-for-known-build",
        "confidence":"high"
    }]});
    invalid.push(("forged inferred value", forged_inferred));

    let mut empty_name = original.clone();
    empty_name["channelGeneratorNames"] = json!({"items":[{"status":"extracted","value":""}]});
    invalid.push(("empty extracted name", empty_name));

    let mut nul_name = original.clone();
    nul_name["channelGeneratorNames"] =
        json!({"items":[{"status":"extracted","value":"bad\u{0000}name"}]});
    invalid.push(("nul extracted name", nul_name));

    let mut long_name = original.clone();
    long_name["channelGeneratorNames"] =
        json!({"items":[{"status":"extracted","value":"x".repeat(4096)}]});
    invalid.push(("overlong extracted name", long_name));

    let mut bad_reason = original.clone();
    bad_reason["channelGeneratorNames"] = json!({"status":"unsupported","reason":"PRIVATE_REASON"});
    invalid.push(("unknown unsupported reason", bad_reason));

    let mut wrong_zero_channels = original.clone();
    wrong_zero_channels["channelGeneratorNames"] =
        json!({"status":"unsupported","reason":"ZERO_CHANNEL_PROJECT_UNVERIFIED"});
    invalid.push(("zero-channel reason for one channel", wrong_zero_channels));

    let mut raw_extracted = original.clone();
    raw_extracted["channelGeneratorNames"] = json!({"status":"extracted","value":["Sampler"]});
    invalid.push(("raw extracted container", raw_extracted));

    let mut scalar = original.clone();
    scalar["channelGeneratorNames"] = json!("private unvalidated text");
    invalid.push(("non-object projection", scalar));

    db.connection
        .execute_batch("DROP TRIGGER metadata_snapshot_no_update;")
        .unwrap();
    for (name, payload) in invalid {
        db.connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json=?1 WHERE id=?2",
                params![payload.to_string(), header.id],
            )
            .unwrap();
        assert!(
            matches!(
                db.metadata_snapshot(&header.id),
                Err(StorageError::InvalidSchema)
            ),
            "{name}"
        );
        assert!(
            matches!(
                db.current_metadata_snapshot("project"),
                Err(StorageError::InvalidSchema)
            ),
            "{name}"
        );
    }

    for valid in [
        original.clone(),
        {
            let mut value = original.clone();
            value["channelGeneratorNames"] =
                json!({"items":[{"status":"extracted","value":"3x Osc"}]});
            value
        },
        {
            let mut value = original.clone();
            value["channelGeneratorNames"] =
                json!({"items":[{"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED"}]});
            value
        },
        {
            let mut value = original;
            value["channelGeneratorNames"] =
                json!({"status":"unsupported","reason":"GENERATOR_NAMES_NOT_ADVERTISED"});
            value
        },
    ] {
        db.connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json=?1 WHERE id=?2",
                params![valid.to_string(), header.id],
            )
            .unwrap();
        assert!(db.metadata_snapshot(&header.id).unwrap().is_some());
        assert!(db.current_metadata_snapshot("project").unwrap().is_some());
    }
}
