//! Bounded, path-free renderer responses for installed-plugin inventory.
//!
//! Only opaque IDs/cursors, fixed enums/flags, bounded display text, and
//! coverage counts are projected. Paths, registry/environment values, file
//! identities, raw metadata, and raw OS errors are structurally absent.
#![cfg_attr(not(feature = "plugin-inventory"), allow(dead_code))]

use super::super::errors::{AppError, DiagnosticCode, ErrorCode};
use super::request::{MAX_CURSOR_BYTES, valid_opaque_id};
use fruitboard_storage::{
    MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE, MAX_PLUGIN_INVENTORY_DISPLAY_BYTES,
    MAX_PLUGIN_INVENTORY_DISPLAY_UTF16, MAX_PLUGIN_INVENTORY_PAGE_SIZE,
    MAX_PLUGIN_INVENTORY_SUB_CATEGORIES, PLUGIN_INVENTORY_NORMALIZATION_VERSION,
    PLUGIN_INVENTORY_VERSION, PluginInventoryClassPage, PluginInventoryClassView,
    PluginInventoryPage, PluginInventoryRefreshSummary, PluginInventoryRootSourceKind,
    PluginInventoryRootSummary,
};
use serde::Serialize;

const MAX_PROJECTED_RESPONSE_BYTES: usize = 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ActiveRefreshResponse {
    pub(crate) request_id: String,
    pub(crate) generation: i64,
    pub(crate) started_at_ms: i64,
    pub(crate) cancellation_requested: bool,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GetPluginInventoryResponse {
    pub(crate) generation: i64,
    pub(crate) active_refresh: Option<ActiveRefreshResponse>,
    pub(crate) latest_refresh: Option<PluginInventoryRefreshSummary>,
    pub(crate) source_kinds: Vec<&'static str>,
    pub(crate) roots: Vec<PluginInventoryRootSummary>,
    pub(crate) artifacts: Option<PluginInventoryPage>,
    pub(crate) classes: Option<PluginInventoryClassPage>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RefreshPluginInventoryResponse {
    pub(crate) request_id: String,
    pub(crate) generation: i64,
    pub(crate) status: &'static str,
    pub(crate) started_at_ms: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CancelPluginInventoryRefreshResponse {
    pub(crate) request_id: String,
    pub(crate) status: &'static str,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ClearPluginInventoryResponse {
    pub(crate) cleared: bool,
    pub(crate) generation: i64,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AddPluginSearchFolderResponse {
    pub(crate) status: &'static str,
    pub(crate) root: Option<PluginInventoryRootSummary>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RemovePluginSearchFolderResponse {
    pub(crate) root_id: String,
    pub(crate) removed: bool,
}

fn projection_failed() -> AppError {
    AppError::new(ErrorCode::Internal, DiagnosticCode::StorageFailed)
}

fn valid_display(value: &str, allow_empty: bool) -> bool {
    !value.contains('\0')
        && value.len() <= MAX_PLUGIN_INVENTORY_DISPLAY_BYTES
        && value.encode_utf16().count() <= MAX_PLUGIN_INVENTORY_DISPLAY_UTF16
        && (allow_empty || !value.is_empty())
}

fn valid_optional_display(value: Option<&str>) -> bool {
    value.is_none_or(|text| valid_display(text, true))
}

fn valid_cursor(cursor: &str) -> bool {
    !cursor.is_empty()
        && cursor.len() <= MAX_CURSOR_BYTES
        && cursor
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':' | b'|'))
}

fn validate_artifact_page(page: &PluginInventoryPage) -> Result<(), AppError> {
    if page.items.len() > MAX_PLUGIN_INVENTORY_PAGE_SIZE
        || page.has_more != page.next_cursor.is_some()
        || page
            .next_cursor
            .as_deref()
            .is_some_and(|cursor| !valid_cursor(cursor))
    {
        return Err(projection_failed());
    }
    for item in &page.items {
        if !valid_opaque_id(&item.id)
            || !valid_display(&item.display_label, false)
            || !valid_optional_display(item.vendor.as_deref())
            || !valid_optional_display(item.version.as_deref())
            || item.class_count > MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE as u64
        {
            return Err(projection_failed());
        }
    }
    Ok(())
}

fn validate_class_view(view: &PluginInventoryClassView) -> Result<(), AppError> {
    if !valid_opaque_id(&view.id)
        || !valid_opaque_id(&view.artifact_id)
        || !valid_optional_display(view.display_name.as_deref())
        || !valid_optional_display(view.vendor.as_deref())
        || !valid_optional_display(view.version.as_deref())
        || !valid_display(&view.category, false)
        || view.sub_categories.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES
        || !view
            .sub_categories
            .iter()
            .all(|value| valid_display(value, true))
        || view.inventory_version != PLUGIN_INVENTORY_VERSION
        || view.normalization_version != PLUGIN_INVENTORY_NORMALIZATION_VERSION
    {
        return Err(projection_failed());
    }
    Ok(())
}

fn validate_class_page(page: &PluginInventoryClassPage) -> Result<(), AppError> {
    if page.items.len() > MAX_PLUGIN_INVENTORY_PAGE_SIZE
        || page.has_more != page.next_cursor.is_some()
        || page
            .next_cursor
            .as_deref()
            .is_some_and(|cursor| !valid_cursor(cursor))
    {
        return Err(projection_failed());
    }
    for item in &page.items {
        validate_class_view(item)?;
    }
    Ok(())
}

fn validate_roots(roots: &[PluginInventoryRootSummary]) -> Result<(), AppError> {
    for root in roots {
        if !valid_opaque_id(&root.id) || !valid_display(&root.display_label, false) {
            return Err(projection_failed());
        }
    }
    Ok(())
}

fn validate_refresh(summary: &PluginInventoryRefreshSummary) -> Result<(), AppError> {
    if !valid_opaque_id(&summary.id)
        || summary.generation < 0
        || summary.started_at_ms < 0
        || summary.completed_at_ms < summary.started_at_ms
        || summary.outcome.is_authoritative() != summary.reason_code.is_none()
        || summary.inventory_version != PLUGIN_INVENTORY_VERSION
        || summary.normalization_version != PLUGIN_INVENTORY_NORMALIZATION_VERSION
    {
        return Err(projection_failed());
    }
    Ok(())
}

fn validate_active_refresh(active: &ActiveRefreshResponse) -> Result<(), AppError> {
    if !valid_opaque_id(&active.request_id) || active.generation < 0 || active.started_at_ms < 0 {
        return Err(projection_failed());
    }
    Ok(())
}

fn validate_response<T: Serialize>(response: &T) -> Result<(), AppError> {
    let encoded = serde_json::to_vec(response).map_err(|_| projection_failed())?;
    if encoded.len() > MAX_PROJECTED_RESPONSE_BYTES {
        return Err(projection_failed());
    }
    Ok(())
}

pub(crate) fn project_get_response(
    generation: i64,
    active_refresh: Option<ActiveRefreshResponse>,
    latest_refresh: Option<PluginInventoryRefreshSummary>,
    roots: Vec<PluginInventoryRootSummary>,
    artifacts: Option<PluginInventoryPage>,
    classes: Option<PluginInventoryClassPage>,
) -> Result<GetPluginInventoryResponse, AppError> {
    if generation < 0 || artifacts.is_some() == classes.is_some() {
        return Err(projection_failed());
    }
    if let Some(active) = &active_refresh {
        validate_active_refresh(active)?;
    }
    if let Some(refresh) = &latest_refresh {
        validate_refresh(refresh)?;
    }
    validate_roots(&roots)?;
    if let Some(page) = &artifacts {
        validate_artifact_page(page)?;
    }
    if let Some(page) = &classes {
        validate_class_page(page)?;
    }
    let response = GetPluginInventoryResponse {
        generation,
        active_refresh,
        latest_refresh,
        source_kinds: PluginInventoryRootSourceKind::ALL
            .iter()
            .map(|kind| kind.as_str())
            .collect(),
        roots,
        artifacts,
        classes,
    };
    validate_response(&response)?;
    Ok(response)
}

pub(crate) fn project_refresh_response(
    request_id: String,
    generation: i64,
    started_at_ms: i64,
) -> Result<RefreshPluginInventoryResponse, AppError> {
    if !valid_opaque_id(&request_id) || generation < 0 || started_at_ms < 0 {
        return Err(projection_failed());
    }
    Ok(RefreshPluginInventoryResponse {
        request_id,
        generation,
        status: "started",
        started_at_ms,
    })
}

pub(crate) fn project_add_response(
    status: &'static str,
    root: Option<PluginInventoryRootSummary>,
) -> Result<AddPluginSearchFolderResponse, AppError> {
    if let Some(root) = &root {
        validate_roots(std::slice::from_ref(root))?;
    }
    Ok(AddPluginSearchFolderResponse { status, root })
}
