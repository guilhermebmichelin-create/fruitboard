//! Explicit saved-path command. Renderer inputs are identities, never paths.
use super::{AppError, CommandEnvelope, CommandRuntime};
use crate::{decode_request, invalid_request};
use fruitboard_storage::Database;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Arc, Mutex};

#[cfg(feature = "analysis-jobs")]
mod host;

#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    schema_version: u64,
    root_id: String,
    location_id: String,
    snapshot_id: String,
    request_id: String,
    expected_byte_size: String,
    expected_modified_at: String,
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

fn decode(value: Option<Value>) -> Result<Request, AppError> {
    if value
        .as_ref()
        .and_then(|v| serde_json::to_vec(v).ok())
        .is_none_or(|v| v.len() > 4096)
    {
        return Err(invalid_request());
    }
    let request: Request = decode_request(value)?;
    let valid_id = |id: &str| {
        !id.is_empty()
            && id.len() <= 128
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    };
    if request.schema_version != super::COMMAND_SCHEMA_VERSION
        || [
            &request.root_id,
            &request.location_id,
            &request.snapshot_id,
            &request.request_id,
        ]
        .iter()
        .any(|id| !valid_id(id))
        || request
            .expected_byte_size
            .parse::<u64>()
            .ok()
            .is_none_or(|v| v.to_string() != request.expected_byte_size)
        || !valid_rfc3339_utc(&request.expected_modified_at)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

#[derive(Serialize)]
pub(crate) struct Response {
    request: Request,
    state: &'static str,
    #[cfg(feature = "analysis-jobs")]
    reason: Option<fruitboard_sample_presence::UncheckedReason>,
    #[cfg(not(feature = "analysis-jobs"))]
    reason: Option<&'static str>,
    #[cfg(feature = "analysis-jobs")]
    report: Option<fruitboard_sample_presence::Report>,
    #[cfg(not(feature = "analysis-jobs"))]
    report: Option<()>,
}
impl Response {
    fn state(request: Request, state: &'static str) -> Self {
        Self {
            request,
            state,
            reason: None,
            report: None,
        }
    }
}

pub(crate) enum Prepared {
    Immediate(Response),
    #[cfg(feature = "analysis-jobs")]
    Worker(host::Ticket),
}
pub(crate) struct Service {
    #[cfg(feature = "analysis-jobs")]
    host: Arc<host::Host>,
}
impl Service {
    pub(crate) fn new(database: Arc<Mutex<Database>>) -> Self {
        #[cfg(not(feature = "analysis-jobs"))]
        let _ = database;
        Self {
            #[cfg(feature = "analysis-jobs")]
            host: host::Host::new(database),
        }
    }
    pub(crate) fn begin(&self, value: Option<Value>, now: u64) -> Result<Prepared, AppError> {
        let request = decode(value)?;
        #[cfg(not(feature = "analysis-jobs"))]
        {
            let _ = now;
            Ok(Prepared::Immediate(Response::state(request, "disabled")))
        }
        #[cfg(feature = "analysis-jobs")]
        self.host.begin(request, now)
    }
    pub(crate) fn cancel(
        &self,
        commands: &CommandRuntime,
        value: Option<Value>,
    ) -> CommandEnvelope<Response> {
        commands.execute("cancel_sample_check", || {
            let request = decode(value)?;
            #[cfg(not(feature = "analysis-jobs"))]
            let state = "disabled";
            #[cfg(feature = "analysis-jobs")]
            let state = {
                self.host.cancel(&request);
                "cancelled"
            };
            Ok(Response::state(request, state))
        })
    }
    pub(crate) fn shutdown(&self) {
        #[cfg(feature = "analysis-jobs")]
        self.host.shutdown();
    }
}

#[cfg(test)]
mod request_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn strict_request_rejects_paths_extensions_oversize_and_noncanonical_identity() {
        let valid = json!({"schemaVersion":1,"rootId":"root","locationId":"location","snapshotId":"snapshot",
            "requestId":"request","expectedByteSize":"123","expectedModifiedAt":"2026-01-02T00:00:00Z"});
        assert!(decode(Some(valid.clone())).is_ok());
        for (key, value) in [
            ("path", json!("C:\\Private\\sample.wav")),
            ("references", json!([])),
            ("requestId", json!("request/path")),
            ("expectedByteSize", json!("01")),
            ("schemaVersion", json!(2)),
            ("rootId", json!("x".repeat(4100))),
        ] {
            let mut request = valid.clone();
            request[key] = value;
            assert!(decode(Some(request)).is_err());
        }
        for timestamp in [
            "not-a-timestamp",
            "2026-13-02T00:00:00Z",
            "2025-02-29T00:00:00Z",
            "2026-01-02T00:00:00+00:00",
            "2026-01-02T00:00:00Z\n",
            "2026-01-02T00:00:00Z\0",
            "2026-01-02T24:00:00Z",
            "2026-01-02T00:00:60Z",
            "2026-01-02T00:00:00.Z",
            "2026-01-02T00:00:00.100Z",
            "2026-01-02T00:00:00.1234567890Z",
        ] {
            let mut request = valid.clone();
            request["expectedModifiedAt"] = json!(timestamp);
            assert!(
                decode(Some(request)).is_err(),
                "expectedModifiedAt {timestamp:?} must reject"
            );
        }
        let mut fractional = valid;
        fractional["expectedModifiedAt"] = json!("2024-02-29T23:59:59.123456789Z");
        assert!(decode(Some(fractional)).is_ok());
    }
}
