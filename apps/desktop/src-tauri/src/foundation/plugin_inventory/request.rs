//! Strict renderer request decoders for installed-plugin inventory commands.
//!
//! Requests accept only the command schema version, opaque IDs/cursors, and
//! fixed filter enums. Paths, registry values, extensions, unknown fields, and
//! oversized payloads are rejected before any native I/O or storage access.

use super::super::errors::AppError;
use crate::{decode_request, invalid_request};
use fruitboard_storage::{PluginInventoryFormat, PluginInventoryPresence};
use serde::Deserialize;
use serde_json::Value;

pub(crate) const MAX_REQUEST_BYTES: usize = 4096;
pub(crate) const MAX_OPAQUE_ID_BYTES: usize = 128;
pub(crate) const MAX_CURSOR_BYTES: usize = 256;
#[cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]
pub(crate) const DEFAULT_PAGE_SIZE: usize = 50;
pub(crate) const MAX_PAGE_SIZE: usize = fruitboard_storage::MAX_PLUGIN_INVENTORY_PAGE_SIZE;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct GetPluginInventoryRequest {
    pub(crate) schema_version: u64,
    #[serde(default)]
    pub(crate) format: Option<PluginInventoryFormat>,
    #[serde(default)]
    pub(crate) presence: Option<PluginInventoryPresence>,
    #[serde(default)]
    pub(crate) page_size: Option<usize>,
    #[serde(default)]
    pub(crate) cursor: Option<String>,
    #[serde(default)]
    pub(crate) artifact_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct RefreshPluginInventoryRequest {
    schema_version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct CancelPluginInventoryRefreshRequest {
    pub(crate) schema_version: u64,
    pub(crate) request_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ClearPluginInventoryRequest {
    schema_version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct AddPluginSearchFolderRequest {
    schema_version: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct RemovePluginSearchFolderRequest {
    pub(crate) schema_version: u64,
    pub(crate) root_id: String,
}

fn bounded_json(value: Option<Value>) -> Result<Value, AppError> {
    let Some(value) = value else {
        return Err(invalid_request());
    };
    let bytes = serde_json::to_vec(&value).map_err(|_| invalid_request())?;
    if bytes.len() > MAX_REQUEST_BYTES {
        return Err(invalid_request());
    }
    Ok(value)
}

pub(crate) fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_cursor(value: &str, class_cursor: bool) -> bool {
    if value.is_empty()
        || value.len() > MAX_CURSOR_BYTES
        || !value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':' | b'|'))
    {
        return false;
    }
    let segments: Vec<&str> = value.split('|').collect();
    if class_cursor {
        segments.len() == 4
            && segments[0] == "pic1"
            && valid_generation(segments[1])
            && valid_query_tag(segments[2])
            && valid_class_key(segments[3])
    } else {
        segments.len() == 6
            && segments[0] == "pi1"
            && valid_generation(segments[1])
            && valid_query_tag(segments[2])
            && matches!(segments[3], "present" | "missing")
            && matches!(segments[4], "vst2" | "vst3" | "clap")
            && valid_opaque_id(segments[5])
    }
}

fn valid_generation(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 19
        && (value == "0" || !value.starts_with('0'))
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<i64>().is_ok()
}

fn valid_query_tag(value: &str) -> bool {
    value.len() == 16
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn valid_class_key(value: &str) -> bool {
    let Some(hex) = value.strip_prefix("vst3:") else {
        return false;
    };
    hex.len() == 32
        && hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
}

fn valid_page_size(page_size: Option<usize>) -> bool {
    page_size.is_none_or(|size| (1..=MAX_PAGE_SIZE).contains(&size))
}

pub(crate) fn decode_get_request(
    request: Option<Value>,
) -> Result<GetPluginInventoryRequest, AppError> {
    let request: GetPluginInventoryRequest = decode_request(Some(bounded_json(request)?))?;
    let class_cursor = request.artifact_id.is_some();
    if request.schema_version != super::super::COMMAND_SCHEMA_VERSION
        || !valid_page_size(request.page_size)
        || request
            .cursor
            .as_deref()
            .is_some_and(|cursor| !valid_cursor(cursor, class_cursor))
        || request
            .artifact_id
            .as_deref()
            .is_some_and(|artifact_id| !valid_opaque_id(artifact_id))
        || (request.artifact_id.is_some()
            && (request.format.is_some() || request.presence.is_some()))
    {
        return Err(invalid_request());
    }
    Ok(request)
}

pub(crate) fn decode_refresh_request(request: Option<Value>) -> Result<(), AppError> {
    let request: RefreshPluginInventoryRequest = decode_request(Some(bounded_json(request)?))?;
    if request.schema_version != super::super::COMMAND_SCHEMA_VERSION {
        return Err(invalid_request());
    }
    Ok(())
}

pub(crate) fn decode_cancel_request(
    request: Option<Value>,
) -> Result<CancelPluginInventoryRefreshRequest, AppError> {
    let request: CancelPluginInventoryRefreshRequest =
        decode_request(Some(bounded_json(request)?))?;
    if request.schema_version != super::super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.request_id)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

pub(crate) fn decode_clear_request(request: Option<Value>) -> Result<(), AppError> {
    let request: ClearPluginInventoryRequest = decode_request(Some(bounded_json(request)?))?;
    if request.schema_version != super::super::COMMAND_SCHEMA_VERSION {
        return Err(invalid_request());
    }
    Ok(())
}

pub(crate) fn decode_add_request(request: Option<Value>) -> Result<(), AppError> {
    let request: AddPluginSearchFolderRequest = decode_request(Some(bounded_json(request)?))?;
    if request.schema_version != super::super::COMMAND_SCHEMA_VERSION {
        return Err(invalid_request());
    }
    Ok(())
}

pub(crate) fn decode_remove_request(
    request: Option<Value>,
) -> Result<RemovePluginSearchFolderRequest, AppError> {
    let request: RemovePluginSearchFolderRequest = decode_request(Some(bounded_json(request)?))?;
    if request.schema_version != super::super::COMMAND_SCHEMA_VERSION
        || !valid_opaque_id(&request.root_id)
    {
        return Err(invalid_request());
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decode_get_request_rejects_malformed_or_mismatched_cursors() {
        let valid_artifact = "pi1|0|abcdef0123456789|present|vst3|artifact-1";
        assert!(
            decode_get_request(Some(json!({
                "schemaVersion": 1,
                "cursor": valid_artifact,
            })))
            .is_ok()
        );
        let valid_class = "pic1|0|abcdef0123456789|vst3:0123456789ABCDEF0123456789ABCDEF";
        assert!(
            decode_get_request(Some(json!({
                "schemaVersion": 1,
                "artifactId": "artifact-1",
                "cursor": valid_class,
            })))
            .is_ok()
        );

        for (cursor, artifact_id) in [
            ("not-a-cursor", None),
            ("pi1|0|abcdef0123456789|present|vst3", None),
            ("pi1|00|abcdef0123456789|present|vst3|artifact-1", None),
            ("pi1|0|ABCDEF0123456789|present|vst3|artifact-1", None),
            ("pi1|0|abcdef0123456789|offline|vst3|artifact-1", None),
            ("pi1|0|abcdef0123456789|present|vst4|artifact-1", None),
            ("pi1|0|abcdef0123456789|present|vst3|bad.id", None),
            ("pi1|0|abcdef0123456789|present|vst3|artifact-1|extra", None),
            (valid_artifact, Some("artifact-1")),
            (valid_class, None),
            (
                "pic1|0|abcdef0123456789|vst3:0123456789abcdef0123456789abcdef",
                Some("artifact-1"),
            ),
        ] {
            let mut request = json!({"schemaVersion": 1, "cursor": cursor});
            if let Some(artifact_id) = artifact_id {
                request["artifactId"] = json!(artifact_id);
            }
            let error = decode_get_request(Some(request))
                .err()
                .unwrap_or_else(|| panic!("{cursor:?} artifact_id={artifact_id:?} must reject"));
            assert_eq!(
                error.user().code,
                crate::foundation::ErrorCode::InvalidRequest
            );
            assert_eq!(
                error.diagnostic().diagnostic_code,
                crate::foundation::DiagnosticCode::RequestSchemaValidationFailed
            );
        }
    }
}
