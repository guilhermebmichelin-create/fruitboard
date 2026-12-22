//! Safe operational explanation only; no job/lease IDs or raw parser text in IPC.
use fruitboard_storage::{
    AnalysisState, Database, MetadataInput, MetadataOutcome, MetadataSnapshotHeader,
};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Summary {
    state: &'static str,
    attempts: Option<u8>,
    reason: Option<&'static str>,
    #[serde(rename = "savedVersion", skip_serializing_if = "Option::is_none")]
    saved_version: Option<String>,
}
impl Summary {
    pub(super) fn not_current() -> Self {
        Self {
            state: "not_current",
            attempts: None,
            reason: None,
            saved_version: None,
        }
    }
}
pub(super) fn read(db: &Database, input: &MetadataInput) -> Result<Summary, ()> {
    let Some(status) = db.current_analysis_status(input).map_err(|_| ())? else {
        return Ok(Summary {
            state: "not_reported",
            attempts: None,
            reason: None,
            saved_version: None,
        });
    };
    let snapshot = status
        .snapshot_id
        .as_deref()
        .map(|id| db.metadata_snapshot(id).map_err(|_| ())?.ok_or(()))
        .transpose()?;
    summarize(
        status.state,
        status.attempt,
        status.error_code.as_deref(),
        snapshot.as_ref().map(|snapshot| snapshot.header()),
    )
}

/// `current_analysis_status` fences the snapshot to the live source, but it
/// cannot know every state/code relationship the renderer consumes. Reject
/// contradictory stored state here instead of presenting success with an
/// error reason, inventing an unsupported version, or exposing an impossible
/// failure source.
fn summarize(
    state: AnalysisState,
    attempt: i64,
    error_code: Option<&str>,
    snapshot: Option<&MetadataSnapshotHeader>,
) -> Result<Summary, ()> {
    let state_name = match state {
        AnalysisState::Queued => "queued",
        AnalysisState::Running => "running",
        AnalysisState::Complete => "complete",
        AnalysisState::Unsupported => "unsupported",
        AnalysisState::Failed => "failed",
        AnalysisState::Cancelled => "cancelled",
        AnalysisState::Stale => "stale",
    };
    let attempts = Some(u8::try_from(attempt).map_err(|_| ())?);
    let mut saved_version = None;
    let reason = match state {
        AnalysisState::Complete => {
            let header = snapshot.ok_or(())?;
            if !matches!(
                header.outcome,
                MetadataOutcome::Complete | MetadataOutcome::Partial
            ) || error_code.is_some()
                || header.parser_code.is_some()
                || header.unsupported_saved_version.is_some()
            {
                return Err(());
            }
            None
        }
        AnalysisState::Unsupported => {
            let header = snapshot.ok_or(())?;
            if header.outcome != MetadataOutcome::Unsupported
                || error_code.is_some()
                || header.parser_code.is_some()
            {
                return Err(());
            }
            // Expose only the stored unsupported-version scalar, never raw
            // parser payloads, and require it to exist for this terminal state.
            let version = header.unsupported_saved_version.as_deref().ok_or(())?;
            saved_version = Some(validated_saved_version(version)?);
            Some("unsupported_version")
        }
        AnalysisState::Failed => match snapshot {
            Some(header) => {
                if error_code.is_some()
                    || !matches!(
                        header.outcome,
                        MetadataOutcome::Failed | MetadataOutcome::Rejected
                    )
                    || header.unsupported_saved_version.is_some()
                {
                    return Err(());
                }
                let code = header.parser_code.as_deref().ok_or(())?;
                Some(parser_failure_reason(code).ok_or(())?)
            }
            None => {
                let code = error_code.ok_or(())?;
                if !matches!(
                    code,
                    "INTERRUPTED" | "SOURCE_UNAVAILABLE" | "PARSER_TRANSPORT" | "INVALID_REPLY"
                ) {
                    return Err(());
                }
                Some(reason(code))
            }
        },
        AnalysisState::Running => {
            if snapshot.is_some() || error_code.is_some() {
                return Err(());
            }
            None
        }
        AnalysisState::Queued => {
            if snapshot.is_some()
                || error_code
                    .is_some_and(|code| !matches!(code, "INTERRUPTED" | "PARSER_TRANSPORT"))
            {
                return Err(());
            }
            error_code.map(reason)
        }
        AnalysisState::Cancelled => {
            if snapshot.is_some() || error_code != Some("CANCELLED") {
                return Err(());
            }
            Some("cancelled")
        }
        AnalysisState::Stale => {
            if snapshot.is_some() || !matches!(error_code, Some("INTERRUPTED" | "SOURCE_CHANGED")) {
                return Err(());
            }
            error_code.map(reason)
        }
    };
    Ok(Summary {
        state: state_name,
        attempts,
        reason,
        saved_version,
    })
}
fn validated_saved_version(value: &str) -> Result<String, ()> {
    if value.len() > 32
        || value.split('.').count() != 4
        || value
            .split('.')
            .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err(());
    }
    Ok(value.to_owned())
}
/// Parser codes allowed on stored failed/rejected snapshots. The parser
/// validation boundary only persists its allowlisted `ParserCode` values;
/// job-only codes (`CANCELLED`, `SOURCE_CHANGED`, `UNSUPPORTED_SAVED_VERSION`,
/// transport/interruption markers), arbitrary text, and the source-change
/// category (reserved for `stale`) must never project as a failed attempt.
fn parser_failure_reason(code: &str) -> Option<&'static str> {
    match code {
        "INPUT_FINGERPRINT_UNAVAILABLE"
        | "INPUT_METADATA_FAILED"
        | "INPUT_NOT_FILE"
        | "INPUT_OPEN_FAILED"
        | "INPUT_READ_FAILED"
        | "INVALID_PATH" => Some("source_unavailable"),
        "INVALID_REQUEST"
        | "INVALID_REQUEST_ID"
        | "UNSUPPORTED_PROTOCOL_VERSION"
        | "UNSUPPORTED_SCHEMA_VERSION"
        | "UNSUPPORTED_FEATURE"
        | "UNKNOWN_METHOD" => Some("invalid_result"),
        "CHANNEL_COUNT_LIMIT"
        | "EVENT_COUNT_LIMIT"
        | "FILE_SIZE_LIMIT"
        | "PATTERN_COUNT_LIMIT"
        | "PLAYLIST_CLIP_LIMIT"
        | "PLUGIN_REFERENCE_LIMIT"
        | "RESPONSE_LIMIT" => Some("resource_limit"),
        "CHANNEL_COUNT_MISMATCH"
        | "CONFLICTING_PATTERN_NAMES"
        | "EVENT_LENGTH_OUT_OF_BOUNDS"
        | "INVALID_BASE_TEMPO"
        | "INVALID_CHANNEL_NAME"
        | "INVALID_HEADER"
        | "INVALID_PATTERN_ID"
        | "INVALID_PATTERN_NAME"
        | "INVALID_SAMPLE_REFERENCE"
        | "INVALID_SAVED_VERSION"
        | "MALFORMED_EVENT_LENGTH"
        | "MISSING_DATA_CHUNK"
        | "MISSING_SAVED_VERSION"
        | "MULTIPLE_BASE_TEMPOS"
        | "MULTIPLE_CHANNEL_NAMES"
        | "MULTIPLE_SAMPLE_REFERENCES"
        | "PATTERN_NAME_WITHOUT_ID"
        | "PLAYLIST_POSITION_OVERFLOW"
        | "TRUNCATED_DATA_CHUNK" => Some("invalid_file"),
        _ => None,
    }
}
fn reason(code: &str) -> &'static str {
    match code {
        "INTERRUPTED" => "interrupted",
        "SOURCE_UNAVAILABLE"
        | "INPUT_NOT_FILE"
        | "INPUT_OPEN_FAILED"
        | "INPUT_READ_FAILED"
        | "INPUT_METADATA_FAILED"
        | "INPUT_FINGERPRINT_UNAVAILABLE"
        | "INVALID_PATH"
        | "INPUT_REPARSE_POINT"
        | "INPUT_OFFLINE"
        | "INPUT_NOT_LOCAL"
        | "INPUT_AUTHORIZATION_FAILED" => "source_unavailable",
        "SOURCE_CHANGED" | "INPUT_CHANGED" => "source_changed",
        "PARSER_TRANSPORT" => "parser_unavailable",
        "INVALID_REPLY"
        | "INVALID_REQUEST"
        | "INVALID_REQUEST_ID"
        | "UNSUPPORTED_PROTOCOL_VERSION"
        | "UNSUPPORTED_SCHEMA_VERSION"
        | "UNSUPPORTED_FEATURE"
        | "UNKNOWN_METHOD" => "invalid_result",
        "CANCELLED" => "cancelled",
        "UNSUPPORTED_SAVED_VERSION" => "unsupported_version",
        "CHANNEL_COUNT_LIMIT"
        | "EVENT_COUNT_LIMIT"
        | "FILE_SIZE_LIMIT"
        | "PATTERN_COUNT_LIMIT"
        | "PLAYLIST_CLIP_LIMIT"
        | "PLUGIN_REFERENCE_LIMIT"
        | "RESPONSE_LIMIT" => "resource_limit",
        "CHANNEL_COUNT_MISMATCH"
        | "CONFLICTING_PATTERN_NAMES"
        | "EVENT_LENGTH_OUT_OF_BOUNDS"
        | "INVALID_BASE_TEMPO"
        | "INVALID_CHANNEL_NAME"
        | "INVALID_HEADER"
        | "INVALID_PATTERN_ID"
        | "INVALID_PATTERN_NAME"
        | "INVALID_SAMPLE_REFERENCE"
        | "INVALID_SAVED_VERSION"
        | "MALFORMED_EVENT_LENGTH"
        | "MISSING_DATA_CHUNK"
        | "MISSING_SAVED_VERSION"
        | "MULTIPLE_BASE_TEMPOS"
        | "MULTIPLE_CHANNEL_NAMES"
        | "MULTIPLE_SAMPLE_REFERENCES"
        | "PATTERN_NAME_WITHOUT_ID"
        | "PLAYLIST_POSITION_OVERFLOW"
        | "TRUNCATED_DATA_CHUNK" => "invalid_file",
        _ => "unclassified",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn snapshot(
        outcome: MetadataOutcome,
        parser_code: Option<&str>,
        unsupported: Option<&str>,
    ) -> MetadataSnapshotHeader {
        MetadataSnapshotHeader {
            id: "snapshot".into(),
            project_file_id: "file".into(),
            input_root_id: "root".into(),
            input_location_id: "location".into(),
            input_root_revision: 1,
            input_file_revision: 1,
            input_location_revision: 1,
            input_byte_size: 1,
            input_modified_at_ns: 1,
            input_content_sha256: None,
            adapter_id: fruitboard_flp_parser::ADAPTER_ID.into(),
            adapter_version: fruitboard_flp_parser::ADAPTER_VERSION.into(),
            protocol_version: 1,
            parser_schema_version: 1,
            projection_version: 1,
            outcome,
            parser_code: parser_code.map(str::to_owned),
            unsupported_saved_version: unsupported.map(str::to_owned),
            parsed_at_ms: 1,
        }
    }

    fn output(summary: Summary) -> serde_json::Value {
        serde_json::to_value(summary).unwrap()
    }

    fn check(
        state: AnalysisState,
        attempt: i64,
        error_code: Option<&str>,
        snapshot: Option<&MetadataSnapshotHeader>,
    ) -> Result<Summary, ()> {
        summarize(state, attempt, error_code, snapshot)
    }

    #[test]
    fn stored_operational_and_terminal_states_keep_their_summaries() {
        assert_eq!(
            output(check(AnalysisState::Queued, 0, None, None).unwrap()),
            json!({"state":"queued","attempts":0,"reason":null})
        );
        assert_eq!(
            output(check(AnalysisState::Queued, 1, Some("INTERRUPTED"), None).unwrap()),
            json!({"state":"queued","attempts":1,"reason":"interrupted"})
        );
        assert_eq!(
            output(check(AnalysisState::Queued, 1, Some("PARSER_TRANSPORT"), None).unwrap()),
            json!({"state":"queued","attempts":1,"reason":"parser_unavailable"})
        );
        assert_eq!(
            output(check(AnalysisState::Running, 1, None, None).unwrap()),
            json!({"state":"running","attempts":1,"reason":null})
        );
        for outcome in [MetadataOutcome::Complete, MetadataOutcome::Partial] {
            let header = snapshot(outcome, None, None);
            assert_eq!(
                output(check(AnalysisState::Complete, 1, None, Some(&header)).unwrap()),
                json!({"state":"complete","attempts":1,"reason":null})
            );
        }
        let unsupported = snapshot(MetadataOutcome::Unsupported, None, Some("99.1.0.5530"));
        assert_eq!(
            output(check(AnalysisState::Unsupported, 1, None, Some(&unsupported)).unwrap()),
            json!({"state":"unsupported","attempts":1,"reason":"unsupported_version","savedVersion":"99.1.0.5530"})
        );
        for (code, expected) in [
            ("INTERRUPTED", "interrupted"),
            ("SOURCE_UNAVAILABLE", "source_unavailable"),
            ("PARSER_TRANSPORT", "parser_unavailable"),
            ("INVALID_REPLY", "invalid_result"),
        ] {
            assert_eq!(
                output(check(AnalysisState::Failed, 1, Some(code), None).unwrap()),
                json!({"state":"failed","attempts":1,"reason":expected}),
                "{code}"
            );
        }
        for (outcome, code, expected) in [
            (MetadataOutcome::Failed, "INVALID_HEADER", "invalid_file"),
            (
                MetadataOutcome::Rejected,
                "INVALID_PATH",
                "source_unavailable",
            ),
            (MetadataOutcome::Failed, "RESPONSE_LIMIT", "resource_limit"),
            (
                MetadataOutcome::Rejected,
                "INVALID_REQUEST",
                "invalid_result",
            ),
        ] {
            let header = snapshot(outcome, Some(code), None);
            assert_eq!(
                output(check(AnalysisState::Failed, 1, None, Some(&header)).unwrap()),
                json!({"state":"failed","attempts":1,"reason":expected}),
                "{code}"
            );
        }
        assert_eq!(
            output(check(AnalysisState::Cancelled, 1, Some("CANCELLED"), None).unwrap()),
            json!({"state":"cancelled","attempts":1,"reason":"cancelled"})
        );
        for (code, expected) in [
            ("INTERRUPTED", "interrupted"),
            ("SOURCE_CHANGED", "source_changed"),
        ] {
            assert_eq!(
                output(check(AnalysisState::Stale, 1, Some(code), None).unwrap()),
                json!({"state":"stale","attempts":1,"reason":expected}),
                "{code}"
            );
        }
    }

    #[test]
    fn contradictory_success_unsupported_and_active_states_fail_closed() {
        let complete = snapshot(MetadataOutcome::Complete, None, None);
        assert!(check(AnalysisState::Complete, 1, None, None).is_err());
        for (outcome, parser_code, unsupported) in [
            (MetadataOutcome::Unsupported, None, Some("99.1.0.5530")),
            (MetadataOutcome::Failed, Some("INVALID_HEADER"), None),
            (MetadataOutcome::Rejected, Some("INVALID_PATH"), None),
        ] {
            let header = snapshot(outcome, parser_code, unsupported);
            assert!(
                check(AnalysisState::Complete, 1, None, Some(&header)).is_err(),
                "{outcome:?}"
            );
        }
        assert!(
            check(
                AnalysisState::Complete,
                1,
                Some("PARSER_TRANSPORT"),
                Some(&complete)
            )
            .is_err()
        );
        for header in [
            snapshot(MetadataOutcome::Complete, Some("INVALID_HEADER"), None),
            snapshot(MetadataOutcome::Partial, None, Some("99.1.0.5530")),
        ] {
            assert!(check(AnalysisState::Complete, 1, None, Some(&header)).is_err());
        }

        let unsupported = snapshot(MetadataOutcome::Unsupported, None, Some("99.1.0.5530"));
        assert!(check(AnalysisState::Unsupported, 1, None, None).is_err());
        assert!(
            check(
                AnalysisState::Unsupported,
                1,
                Some("UNSUPPORTED_SAVED_VERSION"),
                Some(&unsupported)
            )
            .is_err()
        );
        for header in [
            snapshot(MetadataOutcome::Complete, None, Some("99.1.0.5530")),
            snapshot(
                MetadataOutcome::Unsupported,
                Some("INVALID_HEADER"),
                Some("99.1.0.5530"),
            ),
            snapshot(MetadataOutcome::Unsupported, None, None),
            snapshot(MetadataOutcome::Unsupported, None, Some("26.1.0")),
            snapshot(
                MetadataOutcome::Unsupported,
                None,
                Some("C:\\Private\\project.flp"),
            ),
        ] {
            assert!(
                check(AnalysisState::Unsupported, 1, None, Some(&header)).is_err(),
                "{:?}",
                header.unsupported_saved_version
            );
        }

        for code in [Some("INTERRUPTED"), Some("CANCELLED")] {
            assert!(check(AnalysisState::Running, 1, code, None).is_err());
        }
        for header in [&complete, &unsupported] {
            assert!(check(AnalysisState::Running, 1, None, Some(header)).is_err());
            assert!(check(AnalysisState::Queued, 1, None, Some(header)).is_err());
            assert!(check(AnalysisState::Cancelled, 1, Some("CANCELLED"), Some(header)).is_err());
            assert!(
                check(
                    AnalysisState::Stale,
                    1,
                    Some("SOURCE_CHANGED"),
                    Some(header)
                )
                .is_err()
            );
        }
        for code in [
            Some("SOURCE_UNAVAILABLE"),
            Some("CANCELLED"),
            Some("UNKNOWN"),
        ] {
            assert!(check(AnalysisState::Queued, 1, code, None).is_err());
        }
        for code in [None, Some("PARSER_TRANSPORT"), Some("INTERRUPTED")] {
            assert!(check(AnalysisState::Cancelled, 1, code, None).is_err());
        }
        for code in [None, Some("CANCELLED"), Some("PARSER_TRANSPORT")] {
            assert!(check(AnalysisState::Stale, 1, code, None).is_err());
        }
    }

    #[test]
    fn contradictory_failure_sources_and_codes_fail_closed() {
        let failed = snapshot(MetadataOutcome::Failed, Some("INVALID_HEADER"), None);
        assert!(
            check(
                AnalysisState::Failed,
                1,
                Some("PARSER_TRANSPORT"),
                Some(&failed)
            )
            .is_err()
        );
        for header in [
            snapshot(MetadataOutcome::Failed, None, None),
            snapshot(MetadataOutcome::Complete, None, None),
            snapshot(MetadataOutcome::Unsupported, None, Some("99.1.0.5530")),
            snapshot(
                MetadataOutcome::Failed,
                Some("INVALID_HEADER"),
                Some("99.1.0.5530"),
            ),
        ] {
            assert!(check(AnalysisState::Failed, 1, None, Some(&header)).is_err());
        }
        for outcome in [MetadataOutcome::Failed, MetadataOutcome::Rejected] {
            for (code, forbidden) in [
                ("CANCELLED", "cancelled"),
                ("SOURCE_CHANGED", "source_changed"),
                ("UNSUPPORTED_SAVED_VERSION", "unsupported_version"),
                ("INPUT_CHANGED", "source_changed"),
                ("PARSER_TRANSPORT", "parser_unavailable"),
                ("SOURCE_UNAVAILABLE", "source_unavailable"),
                ("UNKNOWN", "unclassified"),
                ("", "unclassified"),
            ] {
                let header = snapshot(outcome, Some(code), None);
                assert!(
                    check(AnalysisState::Failed, 1, None, Some(&header)).is_err(),
                    "{outcome:?} {code:?} must not project {forbidden}"
                );
            }
        }
        assert!(check(AnalysisState::Failed, 1, None, None).is_err());
        for code in [
            "CANCELLED",
            "SOURCE_CHANGED",
            "UNSUPPORTED_SAVED_VERSION",
            "C:\\Private\\project.flp",
            "",
        ] {
            assert!(
                check(AnalysisState::Failed, 1, Some(code), None).is_err(),
                "{code:?}"
            );
        }
        assert!(check(AnalysisState::Failed, -1, Some("INVALID_REPLY"), None).is_err());
        assert!(check(AnalysisState::Failed, 256, Some("INVALID_REPLY"), None).is_err());
    }

    #[test]
    fn saved_versions_are_bounded_numeric_display_values_only() {
        assert_eq!(
            validated_saved_version("99.1.0.5530").unwrap(),
            "99.1.0.5530"
        );
        for value in [
            "",
            "26.1.0",
            "26..0.5530",
            "26.1.0.5530\n",
            "C:\\Private\\project.flp",
            "26.1.0.5530<script>",
            "123456789012345678901234567890.1.1.1",
        ] {
            assert!(validated_saved_version(value).is_err());
        }
    }
    #[test]
    fn unknown_private_codes_become_fixed_unclassified_reason() {
        assert_eq!(reason("C:\\Private\\project.flp"), "unclassified");
        assert_eq!(reason("UNSUPPORTED_SAVED_VERSION"), "unsupported_version");
        assert_eq!(reason("PARSER_TRANSPORT"), "parser_unavailable");
    }
}
