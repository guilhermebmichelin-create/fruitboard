use super::tests::{capabilities, promotion_capabilities, reply, setup, setup_sized};
use super::*;
use crate::MIGRATIONS;
use crate::tests::TestDirectory;
use fruitboard_flp_parser::{parse_bytes, sha256_hex};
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

    let mut arbitrary_name = original.clone();
    arbitrary_name["channelGeneratorNames"] =
        json!({"items":[{"status":"extracted","value":"Private Plugin"}]});
    invalid.push(("unadvertised extracted name", arbitrary_name));

    let mut verified_unverified_sentinel = original.clone();
    verified_unverified_sentinel["channelGeneratorNames"] =
        json!({"items":[{"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}]});
    invalid.push((
        "verified item unverified-build sentinel",
        verified_unverified_sentinel,
    ));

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

#[test]
fn stored_extracted_generator_names_require_plugin_metadata_or_3x_osc() {
    let directory = TestDirectory::new();
    let (mut db, input) = setup(&directory, MIGRATIONS.len());
    let header = db
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 100)
        .unwrap();
    let mut payload = stored_payload(&db, &header.id);
    payload["pluginReferences"] = json!({
        "coverage":"top-level-saved-references",
        "items":[{
            "className":{"status":"extracted","value":"Fixture Synth"},
            "name":{"status":"extracted","value":"Fixture Synth"},
            "vendor":{"status":"unavailable","reason":"PLUGIN_VENDOR_NOT_STORED"}
        }]
    });
    db.connection
        .execute_batch("DROP TRIGGER metadata_snapshot_no_update;")
        .unwrap();

    for (name, generators, accepted) in [
        (
            "stored plugin name",
            json!({"items":[{"status":"extracted","value":"Fixture Synth"}]}),
            true,
        ),
        (
            "built-in 3x Osc",
            json!({"items":[{"status":"extracted","value":"3x Osc"}]}),
            true,
        ),
        (
            "unadvertised arbitrary name",
            json!({"items":[{"status":"extracted","value":"Private Plugin"}]}),
            false,
        ),
    ] {
        let mut candidate = payload.clone();
        candidate["channelGeneratorNames"] = generators;
        db.connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json=?1 WHERE id=?2",
                params![candidate.to_string(), header.id],
            )
            .unwrap();
        if accepted {
            assert!(
                db.metadata_snapshot(&header.id).unwrap().is_some(),
                "{name}"
            );
            assert!(
                db.current_metadata_snapshot("project").unwrap().is_some(),
                "{name}"
            );
        } else {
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
    }
}

#[test]
fn promoted_fl21_rejects_tampered_generator_projection() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parser-corpus/FIX-FL21-3914.flp"),
    )
    .unwrap();
    let directory = TestDirectory::new();
    let (mut db, input) = setup_sized(&directory, MIGRATIONS.len(), bytes.len());
    let mut reply = parse_bytes(&bytes);
    reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
    reply["filesystemCreatedAtMs"] = json!({"status":"extracted","value":1000});
    let header = db
        .publish_metadata_snapshot(
            &input,
            &promotion_capabilities(),
            ProtocolReply::Result(reply),
            100,
        )
        .unwrap();
    let original = stored_payload(&db, &header.id);
    assert_eq!(
        original["channelGeneratorNames"],
        json!({"status":"unsupported","reason":"GENERATOR_NAMES_NOT_ADVERTISED"})
    );
    assert!(db.current_metadata_snapshot("project").unwrap().is_some());

    db.connection
        .execute_batch(
            "DROP TRIGGER metadata_snapshot_no_update; PRAGMA ignore_check_constraints = ON;",
        )
        .unwrap();
    for (name, generators) in [
        (
            "unverified-build sentinel",
            json!({"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}),
        ),
        (
            "zero-channel sentinel",
            json!({"status":"unsupported","reason":"ZERO_CHANNEL_PROJECT_UNVERIFIED"}),
        ),
        (
            "inferred item",
            json!({"items":[{
                "status":"inferred",
                "value":"Sampler",
                "method":"sampler-generator-default-for-known-build",
                "confidence":"high"
            }]}),
        ),
        (
            "extracted item",
            json!({"items":[{"status":"extracted","value":"3x Osc"}]}),
        ),
    ] {
        let mut tampered = original.clone();
        tampered["channelGeneratorNames"] = generators;
        db.connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json=?1 WHERE id=?2",
                params![tampered.to_string(), header.id],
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
}
