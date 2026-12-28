//! Approved note cases through immutable storage and the authorized details seam.
use super::*;
use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
use fruitboard_flp_parser::supervisor::ProtocolReply;
use fruitboard_flp_parser::validation::validate_descriptor;
use fruitboard_flp_parser::{ADAPTER_ID, ADAPTER_VERSION, parse_bytes, sha256_hex};
use fruitboard_storage::{LibraryQuery, ScanKind, ScanObservation};
use serde_json::json;

#[test]
fn approved_note_sequences_reach_details_after_restart_and_disappear_on_root_loss() {
    let expectations: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/parser-corpus/note-sequence-expectations.json"
    )))
    .unwrap();
    let mut cases = expectations["cases"].as_array().unwrap().clone();
    for case in &mut cases {
        let mut note = case["expectedNote"].clone();
        note["ordinal"] = json!(0);
        case["records"] = json!([note]);
    }
    let pilot: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../fixtures/parser-corpus/ordinary-note-coverage-expectations.json"
    )))
    .unwrap();
    cases.extend(pilot["cases"].as_array().unwrap().iter().cloned());
    for case in &cases {
        let directory = std::env::temp_dir().join(format!(
            "fruitboard-note-sequence-details-{}",
            uuid::Uuid::now_v7()
        ));
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/parser-corpus")
            .join(case["file"].as_str().unwrap());
        let bytes = std::fs::read(&file).unwrap();
        assert_eq!(sha256_hex(&bytes), case["sha256"]);
        let mut db = Database::open(&directory).unwrap();
        let root = db
            .add_scan_root("Approved note sequences", "C:\\Synthetic\\Notes")
            .unwrap();
        let other = db.add_scan_root("Other", "C:\\Synthetic\\Other").unwrap();
        let session = db.start_scan_session(1).unwrap();
        db.enqueue_scan(&root.id, ScanKind::Manual, 2).unwrap();
        let scan = db.lease_next_scan(&session.id, 3, 1000).unwrap().unwrap();
        db.stage_scan_observations(
            &scan.run.id,
            &session.id,
            &scan.run.lease_token,
            4,
            &[ScanObservation {
                locator_key: "v1:i:notes.flp".into(),
                relative_path: "Notes.flp".into(),
                byte_size: bytes.len() as u64,
                modified_at_ns: 42_000_000,
                identity: None,
            }],
        )
        .unwrap();
        db.publish_scan_run(&scan.run.id, &session.id, &scan.run.lease_token, 5)
            .unwrap();
        let location = db
            .query_library(&LibraryQuery {
                scan_root_id: root.id.clone(),
                page_size: 10,
                cursor: None,
                snapshot: None,
            })
            .unwrap()
            .locations
            .remove(0);
        let caps = validate_descriptor(&json!({"adapter":ADAPTER_ID,"adapterVersion":ADAPTER_VERSION,
            "fields":["savedVersion","baseTempoBpm","channelCount","channelNames","channelGeneratorNames","sampleReferences",
            "projectCreatedLocal","flStudioTimeSpentMs","filesystemCreatedAtMs","pluginReferences","genre","playlistPatternClips",
            "playlistPatternEndTick","playlistPatternNominalSeconds","playlistPatternSpanBars","patternCount","patternNames",
            "patternNoteCounts","patternNoteSequences"],
            "maxFileBytes":67108864,"maxEvents":100000,"maxChannels":256,"maxEventBytes":67108864,
            "maxPatterns":1024,"maxPlaylistClips":1024,"maxNoteRecordsPerPattern":65536,"maxNoteRecordsTotal":262144,
            "maxDetailedNotesPerPattern":512,"maxDetailedNotesTotal":1024,"maxNoteSequenceBytes":131072})).unwrap();
        let mut raw = parse_bytes(&bytes);
        raw["inputFingerprint"] = json!({"size":bytes.len(),"modifiedAtMs":42,"hash":{"algorithm":"sha256","value":sha256_hex(&bytes)}});
        raw["filesystemCreatedAtMs"] =
            json!({"status":"unavailable","reason":"FILESYSTEM_CREATION_TIME_UNAVAILABLE"});
        let input = db.capture_metadata_input(&root.id, &location.id).unwrap();
        let header = db
            .publish_metadata_snapshot(&input, &caps, ProtocolReply::Result(raw), 100)
            .unwrap();
        let original = db
            .metadata_snapshot(&header.id)
            .unwrap()
            .unwrap()
            .payload_json()
            .unwrap()
            .to_owned();
        drop(db);
        let database = Arc::new(Mutex::new(Database::open(&directory).unwrap()));
        let logs = Arc::new(RecordingLogSink::default());
        let runtime = CommandRuntime::new(
            Arc::new(FakeClock::new(100)),
            Arc::new(FakeIdGenerator::new(1)),
            logs.clone(),
        );
        let request = json!({"schemaVersion":1,"rootId":root.id,"locationId":location.id,
            "expectedByteSize":bytes.len().to_string(),"expectedModifiedAt":super::super::scan_console::unix_ns_to_rfc3339(42_000_000)});
        let read = |request| {
            serde_json::to_value(handle_get_project_details(
                &runtime,
                &database,
                Some(request),
                false,
            ))
            .unwrap()
        };
        let expected_sequence = if case["case"] == "N15" {
            json!({"status":"extracted","omittedCount":1,"records":[{"ordinal":1,"channelIndex":0,"savedKey":60,"startTick":0,"durationTick":48,"storedVelocityByte":89}]})
        } else if case["qualification"] == "negative control" {
            json!({"status":"unsupported","reason":"unqualified_record"})
        } else {
            let records = case["records"].as_array().unwrap().iter().map(|note| {
                let channel = case["channelDeclarations"].as_array().unwrap().iter()
                    .position(|decl| decl["savedId"] == note["savedChannelId"]).unwrap();
                json!({"ordinal":note["ordinal"],"channelIndex":channel,"savedKey":note["savedKey"],
                    "startTick":note["position"],"durationTick":note["storedLength"],
                    "storedVelocityByte":note["storedVelocityByte"]})
            }).collect::<Vec<_>>();
            json!({"status":"extracted","records":records})
        };
        for _ in 0..2 {
            let reply = read(request.clone());
            assert_eq!(reply["status"], "ok");
            assert_eq!(reply["data"]["snapshotId"], header.id);
            assert_eq!(
                reply["data"]["patternNoteSequences"],
                json!({"state":"available",
                "coverage":"stored-pattern-note-records","coordinateSystem":"pattern-local-ticks","ppq":96,
                "items":[{"patternId":1,"sequence":expected_sequence}]})
            );
            assert!(reply["data"].get("payloadJson").is_none());
        }
        for (key, bad) in [
            ("rootId", json!(other.id)),
            ("expectedByteSize", json!("1")),
        ] {
            let mut foreign = request.clone();
            foreign[key] = bad;
            let reply = read(foreign);
            assert_eq!(reply["data"]["state"], "no_current");
            assert!(reply["data"].get("patternNoteSequences").is_none());
        }
        for pointer in [
            "/patternNoteSequences",
            "/patternNoteSequences/ppq",
            "/patternNoteSequences/patterns/0/records/0/channelIndex",
        ] {
            let mut bad: Value = serde_json::from_str(&original).unwrap();
            let Some(value) = bad.pointer_mut(pointer) else {
                continue;
            };
            *value = Value::Null;
            assert!(project(&bad.to_string()).is_err());
        }
        database
            .lock()
            .unwrap()
            .set_scan_root_enabled(&root.id, false)
            .unwrap();
        let reply = read(request);
        assert_eq!(reply["data"]["state"], "no_current");
        assert!(reply["data"].get("patternNoteSequences").is_none());
        assert_eq!(
            database
                .lock()
                .unwrap()
                .metadata_snapshot(&header.id)
                .unwrap()
                .unwrap()
                .payload_json(),
            Some(original.as_str())
        );
        #[cfg(feature = "analysis-jobs")]
        assert!(
            database
                .lock()
                .unwrap()
                .analysis_status(&location.id)
                .unwrap()
                .is_none()
        );
        assert!(!format!("{:?}", logs.events()).contains("savedKey"));
        drop(database);
        assert_eq!(std::fs::read(file).unwrap(), bytes);
        std::fs::remove_dir_all(directory).unwrap();
    }
}

#[test]
fn projected_sequence_summary_can_exceed_the_old_128_kib_limit() {
    let pattern_count = 800;
    let patterns: Vec<Value> = (1..=pattern_count)
        .map(|id| {
            json!({
                "patternId": id,
                "name": {"status": "unavailable", "reason": "PATTERN_NAME_NOT_STORED"}
            })
        })
        .collect();
    let counts: Vec<Value> = (1..=pattern_count)
        .map(|id| json!({"patternId": id, "noteCount": {"status": "extracted", "value": 1}}))
        .collect();
    let sequences: Vec<Value> = (1..=pattern_count)
        .map(|id| {
            json!({
                "patternId": id,
                "status": "extracted",
                "records": [{
                    "ordinal": 0,
                    "channelIndex": 0,
                    "savedKey": 60,
                    "startTick": 0,
                    "durationTick": 24,
                    "storedVelocityByte": 74
                }]
            })
        })
        .collect();
    let raw = json!({
        "patterns": {"status": "extracted", "count": pattern_count, "items": patterns},
        "patternNoteCounts": {
            "status": "extracted",
            "coverage": "stored-pattern-note-records",
            "value": counts
        },
        "patternNoteSequences": {
            "coverage": "stored-pattern-note-records",
            "coordinateSystem": "pattern-local-ticks",
            "ppq": 96,
            "patterns": sequences
        }
    });
    assert!(
        serde_json::to_vec(&raw["patternNoteSequences"])
            .unwrap()
            .len()
            <= fruitboard_flp_parser::MAX_NOTE_SEQUENCE_BYTES
    );
    let summary =
        serde_json::to_value(super::note_sequences::project(&raw, "26.1.0.5530", 1).unwrap())
            .unwrap();
    assert_eq!(summary["state"], "available");
    assert_eq!(
        summary["items"].as_array().unwrap().len(),
        pattern_count as usize
    );
}

#[test]
fn absent_sequence_details_are_older_results_but_null_is_malformed() {
    let mut raw = super::tests::payload();
    assert_eq!(
        serde_json::to_value(project(&raw.to_string()).unwrap().8).unwrap(),
        json!({"state":"unsupported","reason":"not_saved"})
    );
    raw["patternNoteSequences"] = Value::Null;
    assert!(project(&raw.to_string()).is_err());
}

#[test]
fn automation_details_select_only_valid_saved_counts() {
    let mut raw = super::tests::payload();
    assert!(project(&raw.to_string()).unwrap().9.is_none());

    raw["automationCounts"] =
        json!({"status":"extracted","value":{"objectCount":2,"pointCount":11}});
    assert_eq!(
        serde_json::to_value(project(&raw.to_string()).unwrap().9).unwrap(),
        json!({"state":"available","objectCount":2,"pointCount":11})
    );

    raw["automationCounts"] =
        json!({"status":"unavailable","reason":"AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"});
    assert_eq!(
        serde_json::to_value(project(&raw.to_string()).unwrap().9).unwrap(),
        json!({"state":"unverified_layout"})
    );

    raw["automationCounts"] = Value::Null;
    assert!(project(&raw.to_string()).is_err());
}
