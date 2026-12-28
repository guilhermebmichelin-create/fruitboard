use super::*;
use crate::tests::TestDirectory;
use crate::{MIGRATIONS, StartupView};
use fruitboard_flp_parser::validation::validate_descriptor;
use fruitboard_flp_parser::{parse_bytes, sha256_hex};
use serde_json::{Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

pub(crate) fn capabilities() -> ParserCapabilities {
    validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars"],
        "maxFileBytes":4194304,"maxEvents":100000,"maxChannels":256,"maxEventBytes":2097152,"maxPatterns":1024,"maxPlaylistClips":1024})).unwrap()
}
pub(crate) fn bytes() -> Vec<u8> {
    fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parser-corpus/FIX-FL2026-SAMPLE.flp"),
    )
    .unwrap()
}
pub(crate) fn raw_reply() -> Value {
    let bytes = bytes();
    let mut value = parse_bytes(&bytes);
    value["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,"hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
    value["filesystemCreatedAtMs"] = json!({"status":"extracted","value":u64::MAX});
    value
}

#[test]
fn mixer_projection_rejects_invalid_replacements_and_preserves_immutable_history() {
    let directory = TestDirectory::new();
    let (mut db, input) = setup(&directory, MIGRATIONS.len());
    let caps = validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars","mixerInsertCount","mixerInsertNames"],
        "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,"maxPatterns":1024,"maxPlaylistClips":1024,"maxMixerInserts":512,"maxMixerInsertCandidates":512})).unwrap();
    // Constructed defense payload using unchanged F12 source fingerprints.
    let mut raw = raw_reply();
    raw["mixerInsertCount"] =
        json!({"status":"extracted","coverage":"explicit-saved-mixer-insert-records","value":16});
    raw["mixerInsertNames"] = json!({"status":"extracted","coverage":"explicit-saved-mixer-insert-records","value":(1..=16).map(|id| json!({"savedInsertId":id,"name":{"status":"extracted","value":"Repeated label"}})).collect::<Vec<_>>()});
    raw["rawMixer"] = json!({"effects":"private state must not persist"});
    let first = db
        .publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(raw.clone()), 100)
        .unwrap();
    let stored = db
        .metadata_snapshot(&first.id)
        .unwrap()
        .unwrap()
        .payload_json()
        .unwrap()
        .to_owned();
    let payload: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(payload["projectionVersion"], 1);
    assert_eq!(
        payload["mixerInserts"],
        json!({"count":raw["mixerInsertCount"],"names":raw["mixerInsertNames"]})
    );
    assert!(!stored.contains("private state") && !stored.contains("rawMixer"));
    let input = db
        .capture_metadata_input(&input.root_id, "location")
        .unwrap();
    for (pointer, bad) in [
        ("/mixerInsertCount/value", json!(0)),
        ("/mixerInsertCount/value", json!(17)),
        ("/mixerInsertNames/value/0/savedInsertId", json!(0)),
        ("/mixerInsertNames/value/0/savedInsertId", json!(2)),
        ("/mixerInsertNames/value/0/name/value", json!("")),
        ("/mixerInsertNames/coverage", json!("all-tracks")),
    ] {
        let mut invalid = raw.clone();
        *invalid.pointer_mut(pointer).unwrap() = bad;
        assert!(
            db.publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(invalid), 101)
                .is_err()
        );
        assert_eq!(
            db.current_metadata_snapshot("project")
                .unwrap()
                .unwrap()
                .header()
                .id,
            first.id
        );
    }
    let field = json!({"status":"unsupported","reason":"MIXER_INSERT_LAYOUT_UNVERIFIED","coverage":"explicit-saved-mixer-insert-records"});
    raw["mixerInsertCount"] = field.clone();
    raw["mixerInsertNames"] = field;
    let next = db
        .publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(raw.clone()), 102)
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(
            db.metadata_snapshot(&next.id)
                .unwrap()
                .unwrap()
                .payload_json()
                .unwrap()
        )
        .unwrap()["mixerInserts"]["count"],
        raw["mixerInsertCount"]
    );
    assert_eq!(
        db.metadata_snapshot(&first.id)
            .unwrap()
            .unwrap()
            .payload_json(),
        Some(stored.as_str())
    );
}

#[test]
fn note_projection_rejects_invalid_replacements_and_preserves_immutable_history() {
    let directory = TestDirectory::new();
    let (mut db, input) = setup(&directory, MIGRATIONS.len());
    let caps = validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars","patternCount","patternNames","patternNoteCounts"],
        "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,"maxPatterns":1024,"maxPlaylistClips":1024,"maxNoteRecordsPerPattern":65536,"maxNoteRecordsTotal":262144})).unwrap();
    // Constructed protocol payload; F12 supplies unchanged source fingerprints.
    let mut raw = raw_reply();
    raw["patternCount"] = json!({"status":"extracted","value":1});
    raw["patternNames"] = json!({"status":"extracted","value":[{"patternId":1,"name":{"status":"extracted","value":"Synthetic"}}]});
    raw["patternNoteCounts"] = json!({"status":"extracted","coverage":"stored-pattern-note-records","value":[{"patternId":1,"noteCount":{"status":"extracted","value":3}}]});
    raw["rawNotes"] = json!({"pitches":[60],"private":"must not persist"});
    let header = db
        .publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(raw.clone()), 100)
        .unwrap();
    let stored = db
        .metadata_snapshot(&header.id)
        .unwrap()
        .unwrap()
        .payload_json()
        .unwrap()
        .to_owned();
    let payload: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(payload["projectionVersion"], 1);
    assert_eq!(payload["patternNoteCounts"], raw["patternNoteCounts"]);
    assert!(!stored.contains("pitches") && !stored.contains("must not persist"));
    let input = db
        .capture_metadata_input(&input.root_id, "location")
        .unwrap();
    for (pointer, value) in [
        ("/value/0/patternId", json!(2)),
        ("/value/0/noteCount/value", json!(0)),
        ("/value/0/noteCount/value", json!(65537)),
        ("/coverage", json!("unverified")),
    ] {
        let mut invalid = raw.clone();
        *invalid["patternNoteCounts"].pointer_mut(pointer).unwrap() = value;
        assert!(
            db.publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(invalid), 101)
                .is_err()
        );
        assert_eq!(
            db.current_metadata_snapshot("project")
                .unwrap()
                .unwrap()
                .header()
                .id,
            header.id
        );
    }
    let mut missing = raw;
    missing["patternNoteCounts"] = json!({"status":"unavailable","reason":"PATTERN_NOTE_COUNTS_INCOMPLETE","coverage":"stored-pattern-note-records","items":[{"patternId":1,"noteCount":{"status":"unavailable","reason":"PATTERN_NOTES_NOT_STORED"}}]});
    let next = db
        .publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(missing.clone()), 102)
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(
            db.metadata_snapshot(&next.id)
                .unwrap()
                .unwrap()
                .payload_json()
                .unwrap()
        )
        .unwrap()["patternNoteCounts"],
        missing["patternNoteCounts"]
    );
    assert_eq!(
        db.metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json(),
        Some(stored.as_str())
    );
}

#[test]
fn patterns_are_selected_immutable_and_invalid_results_keep_the_last_good_snapshot() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let mut descriptor = json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars","patternCount","patternNames"],
        "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,"maxPatterns":1024,"maxPlaylistClips":1024});
    let caps = validate_descriptor(&descriptor).unwrap();
    // Constructed missing-name/sparse-ID protocol case, using the existing F12 source fences.
    let mut raw = raw_reply();
    raw["patternCount"] = json!({"status":"extracted","value":2});
    raw["patternNames"] = json!({"status":"unavailable","reason":"PATTERN_NAME_NOT_STORED","items":[
        {"patternId":1,"name":{"status":"extracted","value":"","rawPrivate":"discard"},"rawPrivate":"discard"},
        {"patternId":65535,"name":{"status":"unavailable","reason":"PATTERN_NAME_NOT_STORED","rawPrivate":"discard"}}]});
    let header = database
        .publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(raw.clone()), 100)
        .unwrap();
    let snapshot = database.metadata_snapshot(&header.id).unwrap().unwrap();
    let stored = snapshot.payload_json().unwrap().to_owned();
    let payload: Value = serde_json::from_str(&stored).unwrap();
    assert_eq!(
        payload["patterns"],
        json!({"status":"extracted","count":2,"items":[
        {"patternId":1,"name":{"status":"extracted","value":""}},
        {"patternId":65535,"name":{"status":"unavailable","reason":"PATTERN_NAME_NOT_STORED"}}]})
    );
    assert!(payload.get("patternCount").is_none());
    assert!(payload.get("patternNames").is_none());
    assert!(!stored.contains("rawPrivate"));
    let input = database
        .capture_metadata_input(&input.root_id, "location")
        .unwrap();
    raw["patternCount"]["value"] = json!(3);
    assert!(matches!(
        database.publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(raw), 101),
        Err(StorageError::InvalidSchema)
    ));
    assert_eq!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .header()
            .id,
        header.id
    );
    descriptor["fields"]
        .as_array_mut()
        .unwrap()
        .retain(|field| field != "patternCount");
    let mut raw = raw_reply();
    raw["patternNames"] = json!({"private":"unadvertised text"});
    database
        .publish_metadata_snapshot(
            &input,
            &validate_descriptor(&descriptor).unwrap(),
            ProtocolReply::Result(raw),
            102,
        )
        .unwrap();
    assert_eq!(
        database
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json(),
        Some(stored.as_str())
    );
    let current = database
        .current_metadata_snapshot("project")
        .unwrap()
        .unwrap();
    let payload: Value = serde_json::from_str(current.payload_json().unwrap()).unwrap();
    assert_eq!(
        payload["patterns"],
        json!({"status":"unsupported","reason":"PATTERN_DETAILS_NOT_ADVERTISED"})
    );
    assert!(
        !current
            .payload_json()
            .unwrap()
            .contains("unadvertised text")
    );
}
pub(crate) fn reply() -> ProtocolReply {
    ProtocolReply::Result(raw_reply())
}
fn unsupported_reply() -> ProtocolReply {
    let mut value = raw_reply();
    value["outcome"] = json!("unsupported");
    value["code"] = json!("UNSUPPORTED_SAVED_VERSION");
    value["savedVersion"] = json!({"status":"extracted","value":"99.1.0.123"});
    for field in [
        "baseTempoBpm",
        "channelCount",
        "channelNames",
        "sampleReferences",
    ] {
        value[field] = json!({"status":"unsupported","reason":"UNSUPPORTED_SAVED_VERSION"});
    }
    value["diagnostics"] = json!([]);
    ProtocolReply::Result(value)
}
pub(crate) fn setup(directory: &TestDirectory, version: usize) -> (Database, MetadataInput) {
    let mut database =
        Database::open_with_migrations(directory.path(), &MIGRATIONS[..version]).unwrap();
    let root = database
        .add_scan_root("Synthetic", "C:\\Synthetic\\Projects")
        .unwrap();
    database.connection.execute("INSERT INTO project_file(id, display_filename, extension, byte_size, modified_at_ms, modified_at_ns, created_at_ms, updated_at_ms)
        VALUES ('project', 'fixture.flp', '.flp', ?1, 42, 42000123, 1, 1)", [bytes().len() as i64]).unwrap();
    database.connection.execute("INSERT INTO file_location(id, project_file_id, scan_root_id, normalized_path, locator_key, relative_path, byte_size, modified_at_ms, modified_at_ns, created_at_ms, updated_at_ms)
        VALUES ('location', 'project', ?1, 'v1:i:fixture.flp', 'v1:i:fixture.flp', 'fixture.flp', ?2, 42, 42000123, 1, 1)", params![root.id, bytes().len() as i64]).unwrap();
    if version < MIGRATIONS.len() {
        drop(database);
        database = Database::open(directory.path()).unwrap();
    }
    let input = database
        .capture_metadata_input(&root.id, "location")
        .unwrap();
    (database, input)
}
fn count(database: &Database) -> i64 {
    database
        .connection
        .query_row("SELECT count(*) FROM metadata_snapshot", [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[test]
fn metadata_round_trip_keeps_only_validated_fields_provenance_and_immutable_history() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let mut raw = raw_reply();
    // Construct validated inference fields to exercise storage; this does not
    // establish compatibility for another GUI-produced project.
    raw["playlistPatternClips"] = json!({"status":"extracted","value":[{"patternId":1,"startTick":0,"lengthTick":384,"trackToken":500}]});
    raw["playlistPatternEndTick"] = json!({"status":"extracted","value":384});
    raw["playlistPatternSpanBars"] = json!({"status":"inferred","value":1.0,"method":"pattern-clip-span-at-verified-meter","confidence":"low"});
    let bpm = raw["baseTempoBpm"]["value"].as_f64().unwrap();
    raw["playlistPatternNominalSeconds"] = json!({"status":"inferred","value":4.0*60.0/bpm,"method":"constant-base-tempo-over-pattern-clips","confidence":"low","assumptions":["tempo remains at base BPM","only verified pattern clips define span"]});
    raw["unvalidatedPrivateExtension"] = json!("must never be retained");
    let header = database
        .publish_metadata_snapshot(&input, &capabilities(), ProtocolReply::Result(raw), 100)
        .unwrap();
    assert_eq!(header.outcome, MetadataOutcome::Complete);
    assert_eq!(header.adapter_id, ADAPTER_ID);
    assert_eq!(header.adapter_version, ADAPTER_VERSION);
    assert_eq!(header.protocol_version, PROTOCOL_VERSION);
    assert_eq!(header.parser_schema_version, SCHEMA_VERSION);
    assert_eq!(header.input_modified_at_ns, 42000123);
    let snapshot = database.metadata_snapshot(&header.id).unwrap().unwrap();
    let payload: Value = serde_json::from_str(snapshot.payload_json().unwrap()).unwrap();
    assert!(payload.get("unvalidatedPrivateExtension").is_none());
    assert!(payload.get("patternNames").is_none());
    assert_eq!(
        payload["filesystemCreatedAtMs"]["value"].as_u64(),
        Some(u64::MAX)
    );
    assert_eq!(payload["channelNames"]["items"][0]["status"], "extracted");
    assert_eq!(
        payload["channelGeneratorNames"]["items"][0]["value"],
        "Sampler"
    );
    assert_eq!(
        payload["channelGeneratorNames"]["items"][0]["status"],
        "inferred"
    );
    assert_eq!(
        payload["pluginReferences"]["coverage"],
        "top-level-saved-references"
    );
    assert_eq!(
        payload["playlistPatternNominalSeconds"]["confidence"],
        "low"
    );
    assert_eq!(
        payload["playlistPatternNominalSeconds"]["assumptions"][0],
        "tempo remains at base BPM"
    );
    assert!(
        database
            .connection
            .execute(
                "UPDATE metadata_snapshot SET parsed_at_ms = 101 WHERE id = ?1",
                [&header.id]
            )
            .is_err()
    );
    assert!(
        database
            .connection
            .execute("DELETE FROM metadata_snapshot WHERE id = ?1", [&header.id])
            .is_err()
    );
    let stored = snapshot.payload_json().unwrap().to_owned();
    let root_id = input.root_id.clone();
    drop(database);
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .payload_json(),
        Some(stored.as_str())
    );
    assert_eq!(
        database
            .capture_metadata_input(&root_id, "location")
            .unwrap()
            .byte_size,
        bytes().len() as u64
    );
}

#[test]
fn invalid_generator_claim_cannot_replace_a_valid_snapshot_or_store_extension_text() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let mut valid = raw_reply();
    valid["channelGeneratorNames"] = json!({"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED","items":[{"channelIndex":0,"name":{"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED","private":"unvalidated plugin text"}}]});
    let saved = database
        .publish_metadata_snapshot(
            &input,
            &capabilities(),
            ProtocolReply::Result(valid.clone()),
            1,
        )
        .unwrap();
    let payload = database
        .current_metadata_snapshot("project")
        .unwrap()
        .unwrap();
    let raw = payload.payload_json().unwrap();
    assert!(!raw.contains("unvalidated plugin text"));
    assert!(raw.contains("GENERATOR_CLASS_UNVERIFIED"));
    valid["channelGeneratorNames"]["items"][0]["name"] =
        json!({"status":"extracted","value":"Private Unverified Plugin"});
    assert!(
        database
            .publish_metadata_snapshot(&input, &capabilities(), ProtocolReply::Result(valid), 2)
            .is_err()
    );
    assert_eq!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .header()
            .id,
        saved.id
    );
}

#[test]
fn metadata_partial_failed_unsupported_and_rejected_outcomes_stay_distinct() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let mut partial = raw_reply();
    partial["outcome"] = json!("partial");
    partial["diagnostics"] = json!([{"code":"UNSUPPORTED_EVENT","eventId":255}]);
    let partial = database
        .publish_metadata_snapshot(&input, &capabilities(), ProtocolReply::Result(partial), 1)
        .unwrap();
    assert_eq!(partial.outcome, MetadataOutcome::Partial);
    let payload: Value = serde_json::from_str(
        database
            .metadata_snapshot(&partial.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(payload["diagnostics"][0], "UNSUPPORTED_EVENT_255");
    for (result, expected, code) in [
        (
            ProtocolReply::Result(parse_bytes(b"invalid")),
            MetadataOutcome::Failed,
            Some("INVALID_HEADER"),
        ),
        (
            ProtocolReply::Rejected {
                code: "INVALID_PATH".into(),
            },
            MetadataOutcome::Rejected,
            Some("INVALID_PATH"),
        ),
        (unsupported_reply(), MetadataOutcome::Unsupported, None),
    ] {
        let input = database
            .capture_metadata_input(&input.root_id, "location")
            .unwrap();
        let header = database
            .publish_metadata_snapshot(&input, &capabilities(), result, 2)
            .unwrap();
        assert_eq!(header.outcome, expected);
        assert_eq!(header.parser_code.as_deref(), code);
        assert!(
            database
                .metadata_snapshot(&header.id)
                .unwrap()
                .unwrap()
                .payload_json()
                .is_none()
        );
        if expected == MetadataOutcome::Unsupported {
            assert_eq!(
                header.unsupported_saved_version.as_deref(),
                Some("99.1.0.123")
            );
        }
    }
    assert_eq!(count(&database), 4);
}

#[test]
fn metadata_invalid_mismatched_and_oversized_replies_have_no_side_effects() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let mut mismatch = raw_reply();
    mismatch["inputFingerprint"]["size"] = json!(1);
    let mut oversize = raw_reply();
    oversize["extra"] = json!("x".repeat(MAX_METADATA_JSON_BYTES));
    let mut malformed = raw_reply();
    malformed["baseTempoBpm"]["value"] = json!(0);
    for value in [mismatch, oversize, malformed] {
        assert!(matches!(
            database.publish_metadata_snapshot(
                &input,
                &capabilities(),
                ProtocolReply::Result(value),
                1
            ),
            Err(StorageError::InvalidSchema)
        ));
        assert_eq!(count(&database), 0);
        assert!(
            database
                .current_metadata_snapshot("project")
                .unwrap()
                .is_none()
        );
        assert_eq!(
            database
                .capture_metadata_input(&input.root_id, "location")
                .unwrap()
                .publication_revision,
            0
        );
    }
}

#[test]
fn metadata_every_source_change_and_restore_fences_late_replies_and_current_reads() {
    for sql in [
        "UPDATE project_file SET byte_size = byte_size + 1 WHERE id='project'; UPDATE project_file SET byte_size = byte_size - 1 WHERE id='project';",
        "UPDATE file_location SET modified_at_ns = modified_at_ns + 1 WHERE id='location'; UPDATE file_location SET modified_at_ns = modified_at_ns - 1 WHERE id='location';",
        "UPDATE file_location SET relative_path='renamed.flp' WHERE id='location'; UPDATE file_location SET relative_path='fixture.flp' WHERE id='location';",
        "UPDATE file_location SET identity_volume_serial='1', identity_file_id='2' WHERE id='location'; UPDATE file_location SET identity_volume_serial=NULL, identity_file_id=NULL WHERE id='location';",
        "UPDATE file_location SET presence='missing' WHERE id='location'; UPDATE file_location SET presence='present' WHERE id='location';",
    ] {
        let directory = TestDirectory::new();
        let (mut database, first_input) = setup(&directory, MIGRATIONS.len());
        let first = database
            .publish_metadata_snapshot(&first_input, &capabilities(), reply(), 1)
            .unwrap();
        let pending = database
            .capture_metadata_input(&first_input.root_id, "location")
            .unwrap();
        database.connection.execute_batch(sql).unwrap();
        assert!(matches!(
            database.publish_metadata_snapshot(&pending, &capabilities(), reply(), 2),
            Err(StorageError::Conflict)
        ));
        assert!(
            database
                .current_metadata_snapshot("project")
                .unwrap()
                .is_none()
        );
        assert!(database.metadata_snapshot(&first.id).unwrap().is_some());
        let restored = database
            .capture_metadata_input(&first_input.root_id, "location")
            .unwrap();
        database
            .publish_metadata_snapshot(&restored, &capabilities(), reply(), 3)
            .unwrap();
        assert!(
            database
                .current_metadata_snapshot("project")
                .unwrap()
                .is_some()
        );
        assert_eq!(count(&database), 2);
    }
}

#[test]
fn metadata_roots_disable_reenable_remove_and_foreign_location_preserve_history() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let first = database
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 1)
        .unwrap();
    let pending = database
        .capture_metadata_input(&input.root_id, "location")
        .unwrap();
    assert!(matches!(
        database.capture_metadata_input("foreign-root", "location"),
        Err(StorageError::NotFound)
    ));
    database
        .set_scan_root_enabled_at(&input.root_id, false, 2)
        .unwrap();
    assert!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .is_none()
    );
    assert!(matches!(
        database.publish_metadata_snapshot(&pending, &capabilities(), reply(), 3),
        Err(StorageError::Conflict)
    ));
    database
        .set_scan_root_enabled_at(&input.root_id, true, 4)
        .unwrap();
    assert!(matches!(
        database.publish_metadata_snapshot(&pending, &capabilities(), reply(), 5),
        Err(StorageError::Conflict)
    ));
    assert!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .is_none()
    );
    database.remove_scan_root_at(&input.root_id, 6).unwrap();
    assert!(database.metadata_snapshot(&first.id).unwrap().is_some());
    assert_eq!(count(&database), 1);
}

#[test]
fn metadata_newer_publication_wins_over_old_arrival_even_with_earlier_wall_clock() {
    let directory = TestDirectory::new();
    let (mut database, pending) = setup(&directory, MIGRATIONS.len());
    database
        .publish_metadata_snapshot(&pending, &capabilities(), reply(), 100)
        .unwrap();
    assert!(matches!(
        database.publish_metadata_snapshot(&pending, &capabilities(), reply(), 101),
        Err(StorageError::Conflict)
    ));
    let next = database
        .capture_metadata_input(&pending.root_id, "location")
        .unwrap();
    let current = database
        .publish_metadata_snapshot(&next, &capabilities(), reply(), 1)
        .unwrap();
    assert_eq!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .header()
            .id,
        current.id
    );
    assert_eq!(count(&database), 2);
}

#[test]
fn metadata_unchanged_observation_does_not_invalidate_and_revision_overflow_fails_closed() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    database.connection.execute_batch("UPDATE project_file SET byte_size=byte_size, modified_at_ns=modified_at_ns; UPDATE file_location SET byte_size=byte_size, presence=presence;").unwrap();
    database
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 1)
        .unwrap();
    database
        .connection
        .execute("UPDATE file_location SET metadata_revision=?1", [i64::MAX])
        .unwrap();
    assert!(
        database
            .connection
            .execute("UPDATE file_location SET byte_size=byte_size+1", [])
            .is_err()
    );
    let size: i64 = database
        .connection
        .query_row("SELECT byte_size FROM file_location", [], |row| row.get(0))
        .unwrap();
    assert_eq!(size, bytes().len() as i64);
}

#[test]
fn metadata_snapshot_insert_and_latest_pointer_roll_back_together() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    database.connection.execute_batch("CREATE TRIGGER metadata_fail_pointer BEFORE UPDATE OF current_metadata_snapshot_id ON project_file BEGIN SELECT RAISE(ABORT, 'synthetic failure'); END;").unwrap();
    assert!(
        database
            .publish_metadata_snapshot(&input, &capabilities(), reply(), 1)
            .is_err()
    );
    assert_eq!(count(&database), 0);
    assert!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .is_none()
    );
    database
        .connection
        .execute_batch("DROP TRIGGER metadata_fail_pointer;")
        .unwrap();
    database
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 2)
        .unwrap();
    assert_eq!(count(&database), 1);
}

#[test]
fn metadata_upgrade_v9_backup_and_recovery_preserve_source_and_snapshots() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, 9);
    assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
    let backups: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(backups.len(), 1);
    let backup = Connection::open(&backups[0]).unwrap();
    assert_eq!(
        backup
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap(),
        9
    );
    assert_eq!(
        backup
            .query_row("SELECT count(*) FROM file_location", [], |row| row
                .get::<_, i64>(0))
            .unwrap(),
        1
    );
    drop(backup);
    let first = database
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 1)
        .unwrap();
    database.set_startup_view(StartupView::Library).unwrap();
    let backup = database.create_backup().unwrap();
    let restored_directory = TestDirectory::new();
    Database::recover_to(&backup, restored_directory.path()).unwrap();
    let restored = Database::open(restored_directory.path()).unwrap();
    assert_eq!(
        restored
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .header()
            .id,
        first.id
    );
    assert_eq!(restored.startup_view().unwrap(), StartupView::Library);
    assert_eq!(count(&restored), 1);
}

#[test]
fn metadata_pagination_is_bounded_stable_and_scoped_to_one_file() {
    let directory = TestDirectory::new();
    let (mut database, original) = setup(&directory, MIGRATIONS.len());
    let mut ids = Vec::new();
    for _ in 0..5 {
        let input = database
            .capture_metadata_input(&original.root_id, "location")
            .unwrap();
        ids.push(
            database
                .publish_metadata_snapshot(&input, &capabilities(), reply(), 1)
                .unwrap()
                .id,
        );
    }
    ids.sort();
    ids.reverse();
    let first = database.metadata_snapshot_page("project", None, 2).unwrap();
    let second = database
        .metadata_snapshot_page("project", first.next.as_ref(), 2)
        .unwrap();
    let last = database
        .metadata_snapshot_page("project", second.next.as_ref(), 2)
        .unwrap();
    let actual: Vec<_> = first
        .items
        .iter()
        .chain(&second.items)
        .chain(&last.items)
        .map(|header| header.id.clone())
        .collect();
    assert_eq!(actual, ids);
    assert!(last.next.is_none());
    assert!(matches!(
        database.metadata_snapshot_page("foreign", first.next.as_ref(), 2),
        Err(StorageError::InvalidCursor)
    ));
    for limit in [0, MAX_METADATA_PAGE_SIZE + 1] {
        assert!(matches!(
            database.metadata_snapshot_page("project", None, limit),
            Err(StorageError::InvalidCursor)
        ));
    }
    let mut query = database.connection.prepare(&format!("EXPLAIN QUERY PLAN SELECT {HEADER_COLUMNS} FROM metadata_snapshot AS snapshot WHERE snapshot.project_file_id=?1 AND (snapshot.parsed_at_ms, snapshot.id COLLATE BINARY)<(?2,?3) ORDER BY snapshot.parsed_at_ms DESC, snapshot.id COLLATE BINARY DESC LIMIT ?4")).unwrap();
    let plan: Vec<String> = query
        .query_map(params!["project", i64::MAX, "z", 2], |row| row.get(3))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(
        plan.iter()
            .any(|line| line.contains("metadata_snapshot_file_order"))
    );
    assert!(plan.iter().all(|line| !line.contains("TEMP B-TREE")));
}

#[test]
#[ignore = "subprocess helper, invoked by metadata_interrupted_publication_is_atomic"]
fn metadata_crash_child() {
    let directory =
        std::env::var_os("FRUITBOARD_METADATA_CRASH_TEST").expect("controlled fixture required");
    let mut database = Database::open(std::path::Path::new(&directory)).unwrap();
    let root_id: String = database
        .connection
        .query_row(
            "SELECT scan_root_id FROM file_location WHERE id='location'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let input = database
        .capture_metadata_input(&root_id, "location")
        .unwrap();
    database
        .publish_metadata_observed(&input, &capabilities(), reply(), 2, || {
            println!("metadata-transaction-ready");
            std::io::stdout().flush().unwrap();
            let mut control = String::new();
            std::io::stdin().read_line(&mut control).unwrap();
            assert_eq!(control, "commit\n");
        })
        .unwrap();
}

#[test]
fn metadata_interrupted_publication_is_atomic() {
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let first = database
        .publish_metadata_snapshot(&input, &capabilities(), reply(), 1)
        .unwrap();
    drop(database);
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "metadata::tests::metadata_crash_child",
            "--ignored",
            "--nocapture",
        ])
        .env("FRUITBOARD_METADATA_CRASH_TEST", directory.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    let reader = std::thread::spawn(move || {
        let mut found = false;
        for line in BufReader::new(stdout)
            .lines()
            .map_while(std::result::Result::ok)
        {
            if line == "metadata-transaction-ready" {
                found = true;
                break;
            }
        }
        let _ = sender.send(found);
    });
    let ready = receiver
        .recv_timeout(std::time::Duration::from_secs(15))
        .unwrap_or(false);
    child.kill().unwrap();
    child.wait().unwrap();
    reader.join().unwrap();
    assert!(ready, "bounded child handshake must precede termination");
    let database = Database::open(directory.path()).unwrap();
    assert_eq!(count(&database), 1);
    assert_eq!(
        database
            .current_metadata_snapshot("project")
            .unwrap()
            .unwrap()
            .header()
            .id,
        first.id
    );
    assert_eq!(
        database
            .capture_metadata_input(&input.root_id, "location")
            .unwrap()
            .publication_revision,
        1
    );
}

/// Constructed CB26-B bytes (no genuine save): 130 BPM, one Sampler named
/// `Compatibility Sampler`, no sample, notes, Playlist or plugins.
fn promotion_bytes() -> Vec<u8> {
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
    let mut body = vec![199, b"26.1.1.5547".len() as u8 + 1];
    body.extend_from_slice(b"26.1.1.5547\0");
    body.extend_from_slice(&[156, 0xD0, 0xFB, 0x01, 0x00]);
    body.extend_from_slice(&[64, 0, 0, 21, 0]);
    let name = utf16("Compatibility Sampler");
    body.push(203);
    body.extend_from_slice(&varlen(name.len()));
    body.extend_from_slice(&name);
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&96_u16.to_le_bytes());
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&body);
    bytes
}

fn fl21_with_unqualified_records() -> Vec<u8> {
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

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/parser-corpus/FIX-FL21-3914.flp");
    let mut bytes = fs::read(path).unwrap();
    let project_info = [
        46_112.5_f64.to_le_bytes(),
        (90.0_f64 / 1440.0).to_le_bytes(),
    ]
    .concat();
    bytes.extend_from_slice(&event(237, &project_info));
    bytes.extend_from_slice(&event(201, &utf16("UNAPPROVED EXTRA PLUGIN")));
    let data_len = (bytes.len() - 22) as u32;
    bytes[18..22].copy_from_slice(&data_len.to_le_bytes());
    bytes
}

pub(crate) fn promotion_capabilities() -> ParserCapabilities {
    validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
        "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames",
        "sampleReferences","projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs",
        "pluginReferences","genre","playlistPatternClips","playlistPatternEndTick","playlistPatternNominalSeconds",
        "playlistPatternSpanBars","patternCount","patternNames","patternNoteCounts","patternNoteSequences",
        "mixerInsertCount","mixerInsertNames","automationCounts"],
        "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,
        "maxPatterns":1024,"maxPlaylistClips":1024,
        "maxNoteRecordsPerPattern":65536,"maxNoteRecordsTotal":262144,
        "maxDetailedNotesPerPattern":512,"maxDetailedNotesTotal":1024,"maxNoteSequenceBytes":131072,
        "maxMixerInserts":512,"maxMixerInsertCandidates":512,
        "promotionContract":"era-profile-promotion-v1",
        "promotedProfiles":fruitboard_flp_parser::promotion::profiles_json()})).unwrap()
}

pub(crate) fn setup_sized(
    directory: &TestDirectory,
    version: usize,
    byte_len: usize,
) -> (Database, MetadataInput) {
    let mut database =
        Database::open_with_migrations(directory.path(), &MIGRATIONS[..version]).unwrap();
    let root = database
        .add_scan_root("Synthetic", "C:\\Synthetic\\Projects")
        .unwrap();
    database.connection.execute("INSERT INTO project_file(id, display_filename, extension, byte_size, modified_at_ms, modified_at_ns, created_at_ms, updated_at_ms)
        VALUES ('project', 'fixture.flp', '.flp', ?1, 42, 42000123, 1, 1)", [byte_len as i64]).unwrap();
    database.connection.execute("INSERT INTO file_location(id, project_file_id, scan_root_id, normalized_path, locator_key, relative_path, byte_size, modified_at_ms, modified_at_ns, created_at_ms, updated_at_ms)
        VALUES ('location', 'project', ?1, 'v1:i:fixture.flp', 'v1:i:fixture.flp', 'fixture.flp', ?2, 42, 42000123, 1, 1)", params![root.id, byte_len as i64]).unwrap();
    if version < MIGRATIONS.len() {
        drop(database);
        database = Database::open(directory.path()).unwrap();
    }
    let input = database
        .capture_metadata_input(&root.id, "location")
        .unwrap();
    (database, input)
}

#[test]
fn promoted_fl21_profile_persists_default_complete_provenance_and_validates_on_read() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parser-corpus/FIX-FL21-3914.flp"),
    )
    .unwrap();
    let directory = TestDirectory::new();
    let (mut database, input) = setup_sized(&directory, MIGRATIONS.len(), bytes.len());
    let mut reply = parse_bytes(&bytes);
    reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
    reply["filesystemCreatedAtMs"] = json!({"status":"extracted","value":1000});
    let header = database
        .publish_metadata_snapshot(
            &input,
            &promotion_capabilities(),
            ProtocolReply::Result(reply),
            100,
        )
        .unwrap();
    assert_eq!(header.outcome, MetadataOutcome::Complete);
    assert!(header.unsupported_saved_version.is_none());
    let current = database
        .current_metadata_snapshot("project")
        .unwrap()
        .unwrap();
    assert_eq!(current.header().id, header.id);
    let payload: Value = serde_json::from_str(
        database
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        payload["provenance"],
        json!({
            "state":"promoted-profile",
            "contract":"era-profile-promotion-v1",
            "profileId":"FL21",
            "profileVersion":1,
            "savedEra":"FL21_TO_23",
            "profileBuild":"21.2.2.3914"
        })
    );
    assert_eq!(payload["savedVersion"], "21.2.2.3914");
    assert_eq!(
        payload["baseTempoBpm"],
        json!({"status":"extracted","value":130.0})
    );
    assert_eq!(payload["channelCount"], 10);
    assert_eq!(
        payload["patterns"],
        json!({"status":"unsupported","reason":"PATTERN_DETAILS_NOT_ADVERTISED"})
    );
    assert_eq!(
        payload["channelGeneratorNames"],
        json!({"status":"unsupported","reason":"GENERATOR_NAMES_NOT_ADVERTISED"})
    );
    assert_eq!(
        payload["projectCreatedLocal"],
        json!({"status":"unsupported","reason":"FIELD_NOT_IN_PROFILE"})
    );
    assert_eq!(
        payload["flStudioTimeSpentMs"],
        json!({"status":"unsupported","reason":"FIELD_NOT_IN_PROFILE"})
    );
    assert_eq!(
        payload["filesystemCreatedAtMs"],
        json!({"status":"unsupported","reason":"FIELD_NOT_IN_PROFILE"})
    );
    assert_eq!(payload["pluginReferences"]["items"], json!([]));
    assert!(payload.get("automationCounts").is_none());
    assert_eq!(payload["diagnostics"], json!([]));
    assert!(!payload.to_string().contains("unverified-partial"));
}

#[test]
fn promoted_fl21_does_not_persist_unqualified_project_info_or_plugin_records() {
    let bytes = fl21_with_unqualified_records();
    let directory = TestDirectory::new();
    let (mut database, input) = setup_sized(&directory, MIGRATIONS.len(), bytes.len());
    let mut reply = parse_bytes(&bytes);
    reply["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
    reply["filesystemCreatedAtMs"] = json!({"status":"extracted","value":1000});
    let header = database
        .publish_metadata_snapshot(
            &input,
            &promotion_capabilities(),
            ProtocolReply::Result(reply),
            100,
        )
        .unwrap();
    assert_eq!(header.outcome, MetadataOutcome::Complete);
    let payload: Value = serde_json::from_str(
        database
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap();

    for field in [
        "projectCreatedLocal",
        "flStudioTimeSpentMs",
        "filesystemCreatedAtMs",
    ] {
        assert_eq!(payload[field]["status"], "unsupported", "{field}");
        assert_eq!(payload[field]["reason"], "FIELD_NOT_IN_PROFILE", "{field}");
        assert!(payload[field].get("value").is_none(), "{field}");
    }
    assert_eq!(payload["pluginReferences"]["items"], json!([]));
    assert!(!payload.to_string().contains("UNAPPROVED EXTRA PLUGIN"));
    assert!(!payload.to_string().contains("2026-03-31"));

    database
        .connection
        .execute_batch(
            "DROP TRIGGER metadata_snapshot_no_update; PRAGMA ignore_check_constraints = ON;",
        )
        .unwrap();
    for (key, value) in [
        (
            "projectCreatedLocal",
            json!({"status":"extracted","value":"2026-03-31T12:00:00.000"}),
        ),
        ("filesystemCreatedAtMs", json!(1000)),
        (
            "flStudioTimeSpentMs",
            json!({"status":"unsupported","reason":"FIELD_NOT_IN_PROFILE","value":3600000}),
        ),
        (
            "pluginReferences",
            json!({"coverage":"top-level-saved-references","items":[{
                "className":{"status":"extracted","value":"3x Osc"},
                "name":{"status":"extracted","value":"3x Osc"},
                "vendor":{"status":"unavailable","reason":"PLUGIN_VENDOR_NOT_STORED"}
            }]}),
        ),
    ] {
        let mut malformed = payload.clone();
        malformed[key] = value;
        database
            .connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json = ?1 WHERE id = ?2",
                params![malformed.to_string(), header.id],
            )
            .unwrap();
        assert!(
            matches!(
                database.metadata_snapshot(&header.id),
                Err(StorageError::InvalidSchema)
            ),
            "{key}"
        );
        assert!(
            matches!(
                database.current_metadata_snapshot(input.project_file_id()),
                Err(StorageError::InvalidSchema)
            ),
            "{key}"
        );
    }
}

#[test]
fn experimental_flag_persists_promoted_partials_with_provenance() {
    // The flag is process-global and stays set: only fail-soft replies from
    // promotable eras change behavior, so suites sharing this process that
    // publish verified, legacy-unsupported, failed or rejected replies are
    // unaffected. No other thread in this binary reads this variable.
    unsafe {
        std::env::set_var("FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS", "1");
    }
    let cb26 = promotion_bytes();
    let directory = TestDirectory::new();
    let (mut database, input) = setup_sized(&directory, MIGRATIONS.len(), cb26.len());
    let mut reply = parse_bytes(&cb26);
    reply["inputFingerprint"] = json!({"size":cb26.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(&cb26)}});
    reply["filesystemCreatedAtMs"] = json!({"status":"extracted","value":1000});
    let header = database
        .publish_metadata_snapshot(
            &input,
            &promotion_capabilities(),
            ProtocolReply::Result(reply),
            100,
        )
        .unwrap();
    assert_eq!(header.outcome, MetadataOutcome::Partial);
    assert!(header.unsupported_saved_version.is_none());
    let current = database
        .current_metadata_snapshot("project")
        .unwrap()
        .unwrap();
    assert_eq!(current.header().id, header.id);
    let payload: Value = serde_json::from_str(
        database
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(
        payload["provenance"],
        json!({"state":"unverified-partial","savedEra":"FL2026",
            "warning":"UNVERIFIED_SAVED_BUILD","profileBuild":"26.1.0.5530"})
    );
    assert_eq!(payload["savedVersion"], "26.1.1.5547");
    assert_eq!(
        payload["baseTempoBpm"],
        json!({"status":"extracted","value":130.0})
    );
    assert_eq!(
        payload["channelGeneratorNames"],
        json!({"items":[{"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED"}]})
    );
    database
        .connection
        .execute_batch("DROP TRIGGER metadata_snapshot_no_update;")
        .unwrap();
    for (name, generators) in [
        (
            "forged inferred Sampler",
            json!({"items":[{
                "status":"inferred",
                "value":"Sampler",
                "method":"sampler-generator-default-for-known-build",
                "confidence":"high"
            }]}),
        ),
        (
            "unbacked extracted name",
            json!({"items":[{"status":"extracted","value":"Private Plugin"}]}),
        ),
        (
            "top-level unverified-build sentinel",
            json!({"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}),
        ),
    ] {
        let mut tampered = payload.clone();
        tampered["channelGeneratorNames"] = generators;
        database
            .connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json=?1 WHERE id=?2",
                params![tampered.to_string(), header.id],
            )
            .unwrap();
        assert!(
            matches!(
                database.metadata_snapshot(&header.id),
                Err(StorageError::InvalidSchema)
            ),
            "{name}"
        );
        assert!(
            matches!(
                database.current_metadata_snapshot("project"),
                Err(StorageError::InvalidSchema)
            ),
            "{name}"
        );
    }
    for (name, generators) in [
        (
            "demoted unverified-build sentinel",
            json!({"items":[{"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}]}),
        ),
        (
            "valid extracted 3x Osc",
            json!({"items":[{"status":"extracted","value":"3x Osc"}]}),
        ),
    ] {
        let mut valid = payload.clone();
        valid["channelGeneratorNames"] = generators;
        database
            .connection
            .execute(
                "UPDATE metadata_snapshot SET payload_json=?1 WHERE id=?2",
                params![valid.to_string(), header.id],
            )
            .unwrap();
        assert!(
            database.metadata_snapshot(&header.id).unwrap().is_some(),
            "{name}"
        );
        assert!(
            database
                .current_metadata_snapshot("project")
                .unwrap()
                .is_some(),
            "{name}"
        );
    }
    // A verified snapshot published with the flag on keeps its exact shape:
    // no provenance key, complete outcome, current pointer.
    let verified = bytes();
    let directory = TestDirectory::new();
    let (mut database, input) = setup(&directory, MIGRATIONS.len());
    let header = database
        .publish_metadata_snapshot(
            &input,
            &promotion_capabilities(),
            ProtocolReply::Result({
                let mut value = parse_bytes(&verified);
                value["inputFingerprint"] = json!({"size":verified.len(),"modifiedAtMs":42,
                "hash":{"algorithm":"sha256","value":sha256_hex(&verified)}});
                value["filesystemCreatedAtMs"] = json!({"status":"extracted","value":u64::MAX});
                value
            }),
            101,
        )
        .unwrap();
    assert_eq!(header.outcome, MetadataOutcome::Complete);
    let payload: Value = serde_json::from_str(
        database
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap(),
    )
    .unwrap();
    assert!(payload.get("provenance").is_none());
    // A legacy hard refusal stays a refusal with the flag on. The reply is
    // a genuine parser-produced unsupported shape, not a patched complete
    // one, so its terminal extension fields validate under full caps.
    let mut legacy_body = vec![199, b"99.0.0.0".len() as u8 + 1];
    legacy_body.extend_from_slice(b"99.0.0.0\0");
    let mut legacy = b"FLhd".to_vec();
    legacy.extend_from_slice(&6_u32.to_le_bytes());
    legacy.extend_from_slice(&0_u16.to_le_bytes());
    legacy.extend_from_slice(&0_u16.to_le_bytes());
    legacy.extend_from_slice(&96_u16.to_le_bytes());
    legacy.extend_from_slice(b"FLdt");
    legacy.extend_from_slice(&(legacy_body.len() as u32).to_le_bytes());
    legacy.extend_from_slice(&legacy_body);
    let directory = TestDirectory::new();
    let (mut database, input) = setup_sized(&directory, MIGRATIONS.len(), legacy.len());
    let mut reply = parse_bytes(&legacy);
    reply["inputFingerprint"] = json!({"size":legacy.len(),"modifiedAtMs":42,
        "hash":{"algorithm":"sha256","value":sha256_hex(&legacy)}});
    let header = database
        .publish_metadata_snapshot(
            &input,
            &promotion_capabilities(),
            ProtocolReply::Result(reply),
            102,
        )
        .unwrap();
    assert_eq!(header.outcome, MetadataOutcome::Unsupported);
    assert!(
        database
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .is_none()
    );
}
