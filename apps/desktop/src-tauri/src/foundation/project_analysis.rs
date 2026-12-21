//! One explicit local analysis request. No renderer path or parser selection.
#[cfg(feature = "analysis-jobs")]
use super::AppError;
use super::{CommandEnvelope, CommandRuntime};
use crate::{decode_request, invalid_request};
use fruitboard_storage::Database;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Arc, Mutex};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg(feature = "analysis-jobs")]
pub(super) struct RequestInfo {
    state: &'static str,
    request_key: Option<String>,
}
#[cfg(feature = "analysis-jobs")]
impl RequestInfo {
    pub(super) fn blocked(state: &'static str) -> Self {
        Self {
            state,
            request_key: None,
        }
    }
}
#[cfg(feature = "analysis-jobs")]
pub(super) fn info(
    db: &Database,
    input: &fruitboard_storage::MetadataInput,
    runtime_available: bool,
) -> Result<RequestInfo, ()> {
    if !runtime_available {
        return Ok(RequestInfo::blocked("runtime_unavailable"));
    }
    Ok(match db.analysis_request(input).map_err(|_| ())? {
        fruitboard_storage::AnalysisRequest::Ready { key } => RequestInfo {
            state: "ready",
            request_key: Some(key),
        },
        fruitboard_storage::AnalysisRequest::Blocked(blocked) => {
            RequestInfo::blocked(block_name(blocked))
        }
    })
}
#[cfg(feature = "analysis-jobs")]
fn block_name(block: fruitboard_storage::AnalysisRequestBlock) -> &'static str {
    use fruitboard_storage::AnalysisRequestBlock::*;
    match block {
        Pending => "pending",
        AttemptLimit => "attempt_limit",
        Unsupported => "unsupported",
        SourceChanged => "source_changed",
        UnqualifiedSource => "unqualified_source",
        TooLarge => "too_large",
        QueueFull => "queue_full",
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    schema_version: u64,
    root_id: String,
    location_id: String,
    expected_byte_size: String,
    expected_modified_at: String,
    request_key: String,
}
fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn two_digits(bytes: &[u8], start: usize) -> Option<u32> {
    let high = *bytes.get(start)?;
    let low = *bytes.get(start + 1)?;
    if !high.is_ascii_digit() || !low.is_ascii_digit() {
        return None;
    }
    Some(u32::from(high - b'0') * 10 + u32::from(low - b'0'))
}

/// Strict canonical UTC RFC 3339 timestamp shape matching the server's
/// `unix_ns_to_rfc3339` output: `YYYY-MM-DDTHH:MM:SS[.fraction]Z`.
fn valid_rfc3339_utc(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() < 20 || bytes.last() != Some(&b'Z') {
        return false;
    }
    let body = &bytes[..bytes.len() - 1];
    if body.len() < 19
        || body[4] != b'-'
        || body[7] != b'-'
        || body[10] != b'T'
        || body[13] != b':'
        || body[16] != b':'
        || !body[..4].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let year = body[..4]
        .iter()
        .fold(0u32, |year, digit| year * 10 + u32::from(digit - b'0'));
    let (Some(month), Some(day), Some(hour), Some(minute), Some(second)) = (
        two_digits(body, 5),
        two_digits(body, 8),
        two_digits(body, 11),
        two_digits(body, 14),
        two_digits(body, 17),
    ) else {
        return false;
    };
    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return false;
    }
    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        _ => 28,
    };
    if day == 0 || day > max_day {
        return false;
    }
    let fraction = &body[19..];
    if fraction.is_empty() {
        return true;
    }
    fraction.len() >= 2
        && fraction.len() <= 10
        && fraction[0] == b'.'
        && fraction[1..].iter().all(u8::is_ascii_digit)
        && fraction.last() != Some(&b'0')
}

// No Debug: the action key must not be retained in diagnostics.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Response {
    root_id: String,
    location_id: String,
    state: &'static str,
    reason: Option<&'static str>,
}
pub(crate) fn handle_request_project_analysis(
    commands: &CommandRuntime,
    database: &Arc<Mutex<Database>>,
    request: Option<Value>,
    runtime_available: bool,
) -> CommandEnvelope<Response> {
    commands.execute("request_project_analysis", || {
        let request: Request = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION
            || !valid_opaque_id(&request.root_id)
            || !valid_opaque_id(&request.location_id)
            || request
                .expected_byte_size
                .parse::<u64>()
                .ok()
                .is_none_or(|v| v.to_string() != request.expected_byte_size)
            || !valid_rfc3339_utc(&request.expected_modified_at)
            || request.request_key.len() != 64
            || !request
                .request_key
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(invalid_request());
        }
        #[cfg(not(feature = "analysis-jobs"))]
        let (state, reason) = {
            let _ = (database, runtime_available);
            ("disabled", None)
        };
        #[cfg(feature = "analysis-jobs")]
        let (state, reason) = {
            if !runtime_available {
                return Ok(Response {
                    root_id: request.root_id,
                    location_id: request.location_id,
                    state: "blocked",
                    reason: Some("runtime_unavailable"),
                });
            }
            let mut db = database.lock().map_err(|_| crate::storage_failed())?;
            let input = db
                .capture_metadata_input(&request.root_id, &request.location_id)
                .map_err(crate::map_storage_error)?;
            if input.byte_size().to_string() != request.expected_byte_size
                || super::scan_console::unix_ns_to_rfc3339(input.modified_at_ns())
                    != request.expected_modified_at
            {
                return Err(AppError::new(
                    super::ErrorCode::Conflict,
                    super::DiagnosticCode::ScanRootConflict,
                ));
            }
            let now = i64::try_from(commands.now_millis()).map_err(|_| crate::storage_failed())?;
            match db
                .request_analysis_job(&input, &request.request_key, now)
                .map_err(crate::map_storage_error)?
            {
                fruitboard_storage::AnalysisRequestOutcome::Queued => ("queued", None),
                fruitboard_storage::AnalysisRequestOutcome::Blocked(blocked) => {
                    ("blocked", Some(block_name(blocked)))
                }
            }
        };
        Ok(Response {
            root_id: request.root_id,
            location_id: request.location_id,
            state,
            reason,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use serde_json::json;
    #[test]
    fn request_rejects_paths_raw_parameters_and_invalid_keys_without_logging_values() {
        let directory = std::env::temp_dir().join(format!(
            "fruitboard-analysis-request-{}",
            uuid::Uuid::now_v7()
        ));
        let database = Arc::new(Mutex::new(Database::open(&directory).unwrap()));
        let logs = Arc::new(RecordingLogSink::default());
        let runtime = CommandRuntime::new(
            Arc::new(FakeClock::new(100)),
            Arc::new(FakeIdGenerator::new(1)),
            logs.clone(),
        );
        let valid = json!({"schemaVersion":1,"rootId":"unknown","locationId":"unknown","expectedByteSize":"1024","expectedModifiedAt":"2026-01-02T00:00:00Z","requestKey":"a".repeat(64)});
        for (field, value) in [
            ("path", json!("C:\\Private\\project.flp")),
            ("parser", json!("other.exe")),
            ("requestKey", json!("private token")),
            ("expectedByteSize", json!("01")),
            ("schemaVersion", json!(2)),
        ] {
            let mut request = valid.clone();
            request[field] = value;
            let result = serde_json::to_value(handle_request_project_analysis(
                &runtime,
                &database,
                Some(request),
                true,
            ))
            .unwrap();
            assert_eq!(result["error"]["code"], "invalid_request");
            assert!(!result.to_string().contains("Private"));
        }
        let result = serde_json::to_value(handle_request_project_analysis(
            &runtime,
            &database,
            Some(valid),
            false,
        ))
        .unwrap();
        #[cfg(not(feature = "analysis-jobs"))]
        assert_eq!(result["data"]["state"], "disabled");
        #[cfg(feature = "analysis-jobs")]
        assert_eq!(result["data"]["reason"], "runtime_unavailable");
        let events = format!("{:?}", logs.events());
        assert!(!events.contains("Private"));
        assert!(!events.contains("private token"));
        assert!(!events.contains(&"a".repeat(64)));
        drop(database);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn request_rejects_path_aliases_nul_ids_and_malformed_timestamps_before_storage() {
        let directory = std::env::temp_dir().join(format!(
            "fruitboard-analysis-request-boundaries-{}",
            uuid::Uuid::now_v7()
        ));
        let database = Arc::new(Mutex::new(Database::open(&directory).unwrap()));
        let logs = Arc::new(RecordingLogSink::default());
        let runtime = CommandRuntime::new(
            Arc::new(FakeClock::new(100)),
            Arc::new(FakeIdGenerator::new(1)),
            logs.clone(),
        );
        let valid = json!({
            "schemaVersion": 1,
            "rootId": "root-1",
            "locationId": "location-2",
            "expectedByteSize": "1024",
            "expectedModifiedAt": "2026-01-02T00:00:00Z",
            "requestKey": "a".repeat(64)
        });
        for (field, value) in [
            ("rootId", json!("C:\\Private\\project.flp")),
            ("rootId", json!("root/path")),
            ("rootId", json!("root\0path")),
            ("locationId", json!("location\\path")),
            ("locationId", json!("location\0id")),
            ("expectedModifiedAt", json!("not-a-timestamp")),
            ("expectedModifiedAt", json!("2026-13-02T00:00:00Z")),
            ("expectedModifiedAt", json!("2025-02-29T00:00:00Z")),
            ("expectedModifiedAt", json!("2026-01-02T00:00:00+00:00")),
            ("expectedModifiedAt", json!("2026-01-02T00:00:00Z\n")),
        ] {
            let mut request = valid.clone();
            request[field] = value;
            let result = serde_json::to_value(handle_request_project_analysis(
                &runtime,
                &database,
                Some(request),
                false,
            ))
            .unwrap();
            assert_eq!(
                result["error"]["code"], "invalid_request",
                "field {field} must reject before runtime or storage checks"
            );
        }
        let mut fractional = valid.clone();
        fractional["expectedModifiedAt"] = json!("2024-02-29T23:59:59.123456789Z");
        let result = serde_json::to_value(handle_request_project_analysis(
            &runtime,
            &database,
            Some(fractional),
            false,
        ))
        .unwrap();
        #[cfg(not(feature = "analysis-jobs"))]
        assert_eq!(result["data"]["state"], "disabled");
        #[cfg(feature = "analysis-jobs")]
        assert_eq!(result["data"]["reason"], "runtime_unavailable");
        assert!(!format!("{:?}", logs.events()).contains("Private"));
        drop(database);
        std::fs::remove_dir_all(directory).unwrap();
    }
}
