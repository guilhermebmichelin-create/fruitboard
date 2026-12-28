use fruitboard_flp_parser::supervisor::ProtocolReply;
use fruitboard_flp_parser::validation::*;
use fruitboard_flp_parser::{ExpectedFingerprint, parse_bytes, sha256_hex};
use serde_json::{Value, json};
use std::path::PathBuf;

fn descriptor() -> Value {
    json!({
        "adapter": "rust-flp-parser",
        "adapterVersion": env!("CARGO_PKG_VERSION"),
        "fields": [
            "savedVersion", "baseTempoBpm", "channelCount", "channelNames",
            "channelGeneratorNames", "sampleReferences", "projectCreatedLocal",
            "flStudioTimeSpentMs", "filesystemCreatedAtMs", "pluginReferences", "genre",
            "playlistPatternClips", "playlistPatternEndTick",
            "playlistPatternNominalSeconds", "playlistPatternSpanBars"
        ],
        "maxFileBytes": 4194304,
        "maxEvents": 100000,
        "maxChannels": 256,
        "maxEventBytes": 2097152,
        "maxPatterns": 1024,
        "maxPlaylistClips": 1024,
        "promotionContract": "era-profile-promotion-v1",
        "promotedProfiles": fruitboard_flp_parser::promotion::profiles_json()
    })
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

fn reply(bytes: &[u8]) -> Value {
    let mut value = parse_bytes(bytes);
    value["inputFingerprint"] = json!({
        "size": bytes.len(),
        "modifiedAtMs": 42,
        "hash": {"algorithm": "sha256", "value": sha256_hex(bytes)}
    });
    value["filesystemCreatedAtMs"] = json!({"status": "extracted", "value": 1000});
    value
}

fn validate(value: Value, bytes: &[u8]) -> Result<ValidatedProjectReply, ValidationError> {
    validate_project_reply(
        ProtocolReply::Result(value),
        &validate_descriptor(&descriptor()).unwrap(),
        &context(bytes),
        &context(bytes),
    )
}

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parser-corpus")
        .join(name);
    std::fs::read(path).expect("approved parser fixture")
}

#[test]
fn project_fact_plugin_and_playlist_records_reject_unknown_fields() {
    let plugin_bytes = fixture("FIX-FL2026-3XOSC.flp");
    let plugin_reply = reply(&plugin_bytes);
    assert!(validate(plugin_reply.clone(), &plugin_bytes).is_ok());
    assert!(
        !plugin_reply["pluginReferences"]["value"]
            .as_array()
            .expect("plugin references")
            .is_empty()
    );
    let mut unknown_plugin_field = plugin_reply;
    unknown_plugin_field["pluginReferences"]["value"][0]["privateState"] = json!("ignored");
    assert!(matches!(
        validate(unknown_plugin_field, &plugin_bytes),
        Err(ValidationError::InvalidReply)
    ));

    let playlist_bytes = fixture("FIX-FL2026-PATTERNS.flp");
    let playlist_reply = reply(&playlist_bytes);
    assert!(validate(playlist_reply.clone(), &playlist_bytes).is_ok());
    assert!(
        !playlist_reply["playlistPatternClips"]["value"]
            .as_array()
            .expect("playlist clips")
            .is_empty()
    );
    let mut unknown_clip_field = playlist_reply;
    unknown_clip_field["playlistPatternClips"]["value"][0]["unknownToken"] = json!(7);
    assert!(matches!(
        validate(unknown_clip_field, &playlist_bytes),
        Err(ValidationError::InvalidReply)
    ));
}
