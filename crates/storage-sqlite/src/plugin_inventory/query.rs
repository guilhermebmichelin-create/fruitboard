//! Bounded path-free inventory read models, generation-aware keyset cursors,
//! and explicit index-backed page queries.

use super::refresh::{PluginInventoryRefreshCounts, read_state_generation};
use super::{
    MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE, MAX_PLUGIN_INVENTORY_ROOTS,
    MAX_PLUGIN_INVENTORY_SERIALIZED_PAGE_BYTES, MAX_PLUGIN_INVENTORY_SUB_CATEGORIES,
    MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES, PLUGIN_INVENTORY_NORMALIZATION_VERSION,
    PLUGIN_INVENTORY_VERSION, PluginInventoryArtifactKind, PluginInventoryFormat,
    PluginInventoryKind, PluginInventoryMetadataStatus, PluginInventoryModuleInfoSource,
    PluginInventoryOutcome, PluginInventoryPresence, PluginInventoryReasonCode,
    PluginInventoryRootSourceKind, PluginInventoryRootStatus, PluginInventoryVerification,
    query_shape_tag, valid_cursor_size, valid_opaque_id, validate_class_key, validate_display_text,
    validate_optional_display_text,
};
use crate::{Database, Result, StorageError};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Hard ceiling for one renderer inventory page. The query fetches
/// `page_size + 1` rows for continuation and returns at most this many.
pub const MAX_PLUGIN_INVENTORY_PAGE_SIZE: usize = 100;
/// Hard ceiling for serialized bytes of one path-free page response.
pub const MAX_PLUGIN_INVENTORY_RESPONSE_BYTES: usize = MAX_PLUGIN_INVENTORY_SERIALIZED_PAGE_BYTES;
/// Class rows may each carry up to 64 bounded sub-categories. Limit the
/// serialized item array so a valid 100-row class request always fits below
/// the hard response ceiling and can resume through its keyset cursor.
pub(super) const MAX_PLUGIN_INVENTORY_CLASS_PAGE_BYTES: usize = 512 * 1024;
const CLASS_PAGE_ENVELOPE_RESERVE_BYTES: usize = 512;
const MAX_ARTIFACT_ID_BYTES: usize = 128;

/// Typed request shape for a bounded inventory artifact page. Unknown fields
/// and oversized/zero page sizes are rejected; only fixed format/presence
/// enums and no paths are accepted.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PluginInventoryQuery {
    pub format: Option<PluginInventoryFormat>,
    pub presence: Option<PluginInventoryPresence>,
    pub page_size: usize,
}

impl PluginInventoryQuery {
    fn validate(&self) -> Result<()> {
        if self.page_size == 0 || self.page_size > MAX_PLUGIN_INVENTORY_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        Ok(())
    }
}

/// Typed request shape for one bounded declared-class page.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct PluginInventoryClassQuery {
    pub page_size: usize,
}

impl PluginInventoryClassQuery {
    fn validate(&self) -> Result<()> {
        if self.page_size == 0 || self.page_size > MAX_PLUGIN_INVENTORY_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        Ok(())
    }
}

/// Path-free bounded summary for one installed inventory artifact. It carries
/// no path, relative path, file identity, root ID, raw metadata, or saved
/// reference identity. Vendor/version/kind are derived only from declared
/// metadata classes and stay absent/unknown for filename-only artifacts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryArtifactSummary {
    pub id: String,
    pub format: PluginInventoryFormat,
    pub artifact_kind: PluginInventoryArtifactKind,
    pub display_label: String,
    pub verification: PluginInventoryVerification,
    pub metadata_status: PluginInventoryMetadataStatus,
    pub presence: PluginInventoryPresence,
    pub vendor: Option<String>,
    pub version: Option<String>,
    pub kind: PluginInventoryKind,
    pub class_count: u64,
    pub shared_vst3_class: bool,
}

/// One deterministic keyset page of artifact summaries.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryPage {
    pub items: Vec<PluginInventoryArtifactSummary>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

/// Path-free declared VST3 class view. The canonical UID is retained as an
/// internal query/identity key in storage; renderer views receive opaque IDs,
/// bounded labels, fixed enums, counts, and the shared-class indicator only.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryClassView {
    pub id: String,
    pub artifact_id: String,
    pub format: PluginInventoryFormat,
    pub display_name: Option<String>,
    pub vendor: Option<String>,
    pub version: Option<String>,
    pub category: String,
    pub sub_categories: Vec<String>,
    pub kind: PluginInventoryKind,
    pub metadata_source: PluginInventoryModuleInfoSource,
    pub inventory_version: u32,
    pub normalization_version: u32,
    pub shared_vst3_class: bool,
}

/// One deterministic keyset page of declared classes for an artifact.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryClassPage {
    pub items: Vec<PluginInventoryClassView>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

/// Path-free configured/discovered root summary ordered by source kind then ID.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryRootSummary {
    pub id: String,
    pub source_kind: PluginInventoryRootSourceKind,
    pub display_label: String,
    pub active: bool,
    pub last_outcome: Option<PluginInventoryRootStatus>,
}

/// Path-free refresh outcome and coverage counts.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryRefreshSummary {
    pub id: String,
    pub generation: i64,
    pub outcome: PluginInventoryOutcome,
    pub reason_code: Option<PluginInventoryReasonCode>,
    pub started_at_ms: i64,
    pub completed_at_ms: i64,
    pub counts: PluginInventoryRefreshCounts,
    pub budget_exceeded: bool,
    pub inventory_version: u32,
    pub normalization_version: u32,
}

#[derive(Clone, Debug)]
pub(super) struct DecodedArtifactCursor {
    pub(super) presence: PluginInventoryPresence,
    pub(super) format: PluginInventoryFormat,
    pub(super) id: String,
}

fn canonical_nonnegative_decimal(value: &str) -> Option<i64> {
    if value.is_empty()
        || value.len() > 19
        || (value != "0" && value.starts_with('0'))
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return None;
    }
    value.parse::<i64>().ok()
}

fn encode_artifact_cursor(
    generation: i64,
    tag: &str,
    presence: PluginInventoryPresence,
    format: PluginInventoryFormat,
    id: &str,
) -> String {
    format!(
        "pi1|{generation}|{tag}|{}|{}|{id}",
        presence.as_str(),
        format.as_str()
    )
}

fn decode_artifact_cursor(
    cursor: &str,
    query: &PluginInventoryQuery,
    tag: &str,
    current_generation: i64,
) -> Result<DecodedArtifactCursor> {
    if !valid_cursor_size(cursor) {
        return Err(StorageError::InvalidCursor);
    }
    let parts = cursor.split('|').collect::<Vec<_>>();
    if parts.len() != 6 || parts[0] != "pi1" {
        return Err(StorageError::InvalidCursor);
    }
    let generation = canonical_nonnegative_decimal(parts[1]).ok_or(StorageError::InvalidCursor)?;
    if parts[2] != tag {
        return Err(StorageError::InvalidCursor);
    }
    let presence =
        PluginInventoryPresence::parse(parts[3]).map_err(|_| StorageError::InvalidCursor)?;
    let format = PluginInventoryFormat::parse(parts[4]).map_err(|_| StorageError::InvalidCursor)?;
    if !valid_opaque_id(parts[5]) || parts[5].len() > MAX_ARTIFACT_ID_BYTES {
        return Err(StorageError::InvalidCursor);
    }
    if query.presence.is_some_and(|expected| expected != presence)
        || query.format.is_some_and(|expected| expected != format)
    {
        return Err(StorageError::InvalidCursor);
    }
    if generation != current_generation {
        return Err(StorageError::StaleCursor);
    }
    Ok(DecodedArtifactCursor {
        presence,
        format,
        id: parts[5].to_owned(),
    })
}

fn encode_class_cursor(generation: i64, tag: &str, class_key: &str) -> String {
    format!("pic1|{generation}|{tag}|{class_key}")
}

fn decode_class_cursor(cursor: &str, tag: &str, current_generation: i64) -> Result<String> {
    if !valid_cursor_size(cursor) {
        return Err(StorageError::InvalidCursor);
    }
    let parts = cursor.split('|').collect::<Vec<_>>();
    if parts.len() != 4 || parts[0] != "pic1" {
        return Err(StorageError::InvalidCursor);
    }
    let generation = canonical_nonnegative_decimal(parts[1]).ok_or(StorageError::InvalidCursor)?;
    if parts[2] != tag {
        return Err(StorageError::InvalidCursor);
    }
    validate_class_key(parts[3]).map_err(|_| StorageError::InvalidCursor)?;
    if generation != current_generation {
        return Err(StorageError::StaleCursor);
    }
    Ok(parts[3].to_owned())
}

fn artifact_query_tag(query: &PluginInventoryQuery, class_key: Option<&str>) -> String {
    query_shape_tag(&[
        "artifacts",
        class_key.unwrap_or("-"),
        query.format.map_or("-", PluginInventoryFormat::as_str),
        query.presence.map_or("-", PluginInventoryPresence::as_str),
    ])
}

fn class_query_tag(artifact_id: &str) -> String {
    query_shape_tag(&["classes", artifact_id])
}

const ARTIFACT_SELECT_COLUMNS: &str = "SELECT a.id, a.format, a.artifact_kind, a.display_label,
        a.verification, a.metadata_status, a.presence,
        EXISTS (
            SELECT 1
            FROM plugin_inventory_class AS own_class
            JOIN plugin_inventory_class AS peer_class
              ON peer_class.class_key = own_class.class_key
            JOIN plugin_inventory_artifact AS peer
              ON peer.id = peer_class.artifact_id
            WHERE own_class.artifact_id = a.id
              AND a.presence = 'present'
              AND peer.presence = 'present'
              AND peer.id <> a.id
        ) AS shared_vst3_class";

/// Primary artifact page query with the appropriate index-backed order and
/// keyset predicate for the applied shape. Returns SQL and positional values.
pub(super) fn artifact_page_query(
    format: Option<PluginInventoryFormat>,
    presence: Option<PluginInventoryPresence>,
    cursor: Option<&DecodedArtifactCursor>,
    limit: i64,
) -> (String, Vec<Value>) {
    let mut args = Vec::new();
    let mut sql = String::from(ARTIFACT_SELECT_COLUMNS);
    sql.push_str(" FROM plugin_inventory_artifact AS a");
    match (presence, format) {
        (None, None) => {
            if let Some(cursor) = cursor {
                sql.push_str(
                    " WHERE (a.presence, a.format, a.id) > (?, ?, ?)
                      ORDER BY a.presence, a.format, a.id",
                );
                args.push(Value::Text(cursor.presence.as_str().to_owned()));
                args.push(Value::Text(cursor.format.as_str().to_owned()));
                args.push(Value::Text(cursor.id.clone()));
            } else {
                sql.push_str(" ORDER BY a.presence, a.format, a.id");
            }
        }
        (Some(presence_filter), None) => {
            sql.push_str(" WHERE a.presence = ?");
            args.push(Value::Text(presence_filter.as_str().to_owned()));
            if let Some(cursor) = cursor {
                sql.push_str(" AND (a.format, a.id) > (?, ?)");
                args.push(Value::Text(cursor.format.as_str().to_owned()));
                args.push(Value::Text(cursor.id.clone()));
            }
            sql.push_str(" ORDER BY a.format, a.id");
        }
        (None, Some(format_filter)) => {
            sql.push_str(" WHERE a.format = ?");
            args.push(Value::Text(format_filter.as_str().to_owned()));
            if let Some(cursor) = cursor {
                sql.push_str(" AND (a.presence, a.id) > (?, ?)");
                args.push(Value::Text(cursor.presence.as_str().to_owned()));
                args.push(Value::Text(cursor.id.clone()));
            }
            sql.push_str(" ORDER BY a.presence, a.id");
        }
        (Some(presence_filter), Some(format_filter)) => {
            sql.push_str(" WHERE a.format = ? AND a.presence = ?");
            args.push(Value::Text(format_filter.as_str().to_owned()));
            args.push(Value::Text(presence_filter.as_str().to_owned()));
            if let Some(cursor) = cursor {
                sql.push_str(" AND a.id > ?");
                args.push(Value::Text(cursor.id.clone()));
            }
            sql.push_str(" ORDER BY a.id");
        }
    }
    sql.push_str(" LIMIT ?");
    args.push(Value::Integer(limit));
    (sql, args)
}

/// Class-key artifact page: drives from the indexed class key lookup across
/// the committed inventory, then joins artifacts and applies filters/keyset
/// and paging. The planner may sort the matching UID set, but never scans
/// unrelated artifacts to discover the UID.
pub(super) fn class_key_page_query(
    class_key: &str,
    format: Option<PluginInventoryFormat>,
    presence: Option<PluginInventoryPresence>,
    cursor: Option<&DecodedArtifactCursor>,
    limit: i64,
) -> (String, Vec<Value>) {
    let mut args = vec![Value::Text(class_key.to_owned())];
    let mut sql = String::from(ARTIFACT_SELECT_COLUMNS);
    sql.push_str(
        " FROM plugin_inventory_class AS declared
          JOIN plugin_inventory_artifact AS a ON a.id = declared.artifact_id
          WHERE declared.class_key = ?",
    );
    if let Some(presence_filter) = presence {
        sql.push_str(" AND a.presence = ?");
        args.push(Value::Text(presence_filter.as_str().to_owned()));
    }
    if let Some(format_filter) = format {
        sql.push_str(" AND a.format = ?");
        args.push(Value::Text(format_filter.as_str().to_owned()));
    }
    if let Some(cursor) = cursor {
        sql.push_str(" AND (a.presence, a.format, a.id) > (?, ?, ?)");
        args.push(Value::Text(cursor.presence.as_str().to_owned()));
        args.push(Value::Text(cursor.format.as_str().to_owned()));
        args.push(Value::Text(cursor.id.clone()));
    }
    sql.push_str(" ORDER BY a.presence, a.format, a.id LIMIT ?");
    args.push(Value::Integer(limit));
    (sql, args)
}

pub(super) const CLASS_AGGREGATE_SQL_PREFIX: &str = "SELECT c.artifact_id,
        CASE WHEN COUNT(c.vendor) = 0 THEN NULL
             WHEN MIN(c.vendor) = MAX(c.vendor) THEN MIN(c.vendor)
             ELSE NULL END AS vendor,
        CASE WHEN COUNT(c.version) = 0 THEN NULL
             WHEN MIN(c.version) = MAX(c.version) THEN MIN(c.version)
             ELSE NULL END AS version,
        CASE WHEN SUM(CASE WHEN c.kind = 'instrument' THEN 1 ELSE 0 END) > 0
                  AND SUM(CASE WHEN c.kind = 'effect' THEN 1 ELSE 0 END) = 0
             THEN 'instrument'
             WHEN SUM(CASE WHEN c.kind = 'effect' THEN 1 ELSE 0 END) > 0
                  AND SUM(CASE WHEN c.kind = 'instrument' THEN 1 ELSE 0 END) = 0
             THEN 'effect'
             ELSE 'unknown' END AS kind,
        COUNT(*) AS class_count
     FROM plugin_inventory_class AS c
     WHERE c.artifact_id IN (";

pub(super) fn class_aggregate_query(artifact_ids: &[String]) -> (String, Vec<Value>) {
    let mut sql = String::from(CLASS_AGGREGATE_SQL_PREFIX);
    for (index, _) in artifact_ids.iter().enumerate() {
        if index > 0 {
            sql.push(',');
        }
        sql.push('?');
    }
    sql.push_str(") GROUP BY c.artifact_id");
    let args = artifact_ids
        .iter()
        .cloned()
        .map(Value::Text)
        .collect::<Vec<_>>();
    (sql, args)
}

struct RawArtifactRow {
    id: String,
    format: String,
    artifact_kind: String,
    display_label: String,
    verification: String,
    metadata_status: String,
    presence: String,
    shared_vst3_class: i64,
}

fn read_artifact_rows(
    connection: &Connection,
    sql: &str,
    args: &[Value],
) -> Result<Vec<RawArtifactRow>> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(params_from_iter(args.iter()))?;
    let mut output = Vec::new();
    while let Some(row) = rows.next()? {
        output.push(RawArtifactRow {
            id: row.get(0)?,
            format: row.get(1)?,
            artifact_kind: row.get(2)?,
            display_label: row.get(3)?,
            verification: row.get(4)?,
            metadata_status: row.get(5)?,
            presence: row.get(6)?,
            shared_vst3_class: row.get(7)?,
        });
    }
    Ok(output)
}

struct ArtifactMetadata {
    vendor: Option<String>,
    version: Option<String>,
    kind: PluginInventoryKind,
    class_count: u64,
}

fn load_artifact_metadata(
    connection: &Connection,
    artifact_ids: &[String],
) -> Result<BTreeMap<String, ArtifactMetadata>> {
    let mut output = BTreeMap::new();
    if artifact_ids.is_empty() {
        return Ok(output);
    }
    let (sql, args) = class_aggregate_query(artifact_ids);
    let mut statement = connection.prepare(&sql)?;
    let mut rows = statement.query(params_from_iter(args.iter()))?;
    while let Some(row) = rows.next()? {
        let artifact_id: String = row.get(0)?;
        let vendor: Option<String> = row.get(1)?;
        let version: Option<String> = row.get(2)?;
        let kind_text: String = row.get(3)?;
        let class_count: i64 = row.get(4)?;
        if !valid_opaque_id(&artifact_id) || class_count < 0 {
            return Err(StorageError::InvalidSchema);
        }
        validate_optional_display_text(vendor.as_deref())
            .map_err(|_| StorageError::InvalidSchema)?;
        validate_optional_display_text(version.as_deref())
            .map_err(|_| StorageError::InvalidSchema)?;
        let kind = PluginInventoryKind::parse(&kind_text)?;
        let class_count = u64::try_from(class_count).map_err(|_| StorageError::InvalidSchema)?;
        output.insert(
            artifact_id,
            ArtifactMetadata {
                vendor,
                version,
                kind,
                class_count,
            },
        );
    }
    Ok(output)
}

fn validate_artifact_summary(
    raw: RawArtifactRow,
    metadata: Option<ArtifactMetadata>,
) -> Result<PluginInventoryArtifactSummary> {
    if !valid_opaque_id(&raw.id) {
        return Err(StorageError::InvalidSchema);
    }
    validate_display_text(&raw.display_label, false).map_err(|_| StorageError::InvalidSchema)?;
    let shared_vst3_class = match raw.shared_vst3_class {
        0 => false,
        1 => true,
        _ => return Err(StorageError::InvalidSchema),
    };
    let format = PluginInventoryFormat::parse(&raw.format)?;
    let artifact_kind = PluginInventoryArtifactKind::parse(&raw.artifact_kind)?;
    let verification = PluginInventoryVerification::parse(&raw.verification)?;
    let metadata_status = PluginInventoryMetadataStatus::parse(&raw.metadata_status)?;
    let presence = PluginInventoryPresence::parse(&raw.presence)?;
    match (format, verification, metadata_status) {
        (
            PluginInventoryFormat::Vst2 | PluginInventoryFormat::Clap,
            PluginInventoryVerification::FilenameOnly,
            PluginInventoryMetadataStatus::NotApplicable,
        ) => {}
        (
            PluginInventoryFormat::Vst3,
            PluginInventoryVerification::MetadataBacked,
            PluginInventoryMetadataStatus::Valid,
        ) => {}
        (
            PluginInventoryFormat::Vst3,
            PluginInventoryVerification::FilenameOnly,
            PluginInventoryMetadataStatus::Absent
            | PluginInventoryMetadataStatus::Malformed
            | PluginInventoryMetadataStatus::Oversized
            | PluginInventoryMetadataStatus::Changed
            | PluginInventoryMetadataStatus::Unreadable,
        ) => {}
        _ => return Err(StorageError::InvalidSchema),
    }
    let metadata = metadata.unwrap_or(ArtifactMetadata {
        vendor: None,
        version: None,
        kind: PluginInventoryKind::Unknown,
        class_count: 0,
    });
    if metadata.class_count > MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE as u64 {
        return Err(StorageError::InvalidSchema);
    }
    if verification != PluginInventoryVerification::MetadataBacked && metadata.class_count > 0 {
        return Err(StorageError::InvalidSchema);
    }
    Ok(PluginInventoryArtifactSummary {
        id: raw.id,
        format,
        artifact_kind,
        display_label: raw.display_label,
        verification,
        metadata_status,
        presence,
        vendor: metadata.vendor,
        version: metadata.version,
        kind: metadata.kind,
        class_count: metadata.class_count,
        shared_vst3_class,
    })
}

struct RawClassRow {
    class_key: String,
    id: String,
    format: String,
    display_name: Option<String>,
    vendor: Option<String>,
    version: Option<String>,
    category: String,
    sub_categories_json: String,
    kind: String,
    metadata_source: String,
    inventory_version: i64,
    normalization_version: i64,
    shared_vst3_class: i64,
}

fn read_class_rows(connection: &Connection, sql: &str, args: &[Value]) -> Result<Vec<RawClassRow>> {
    let mut statement = connection.prepare(sql)?;
    let mut rows = statement.query(params_from_iter(args.iter()))?;
    let mut output = Vec::new();
    while let Some(row) = rows.next()? {
        output.push(RawClassRow {
            class_key: row.get(0)?,
            id: row.get(1)?,
            format: row.get(2)?,
            display_name: row.get(3)?,
            vendor: row.get(4)?,
            version: row.get(5)?,
            category: row.get(6)?,
            sub_categories_json: row.get(7)?,
            kind: row.get(8)?,
            metadata_source: row.get(9)?,
            inventory_version: row.get(10)?,
            normalization_version: row.get(11)?,
            shared_vst3_class: row.get(12)?,
        });
    }
    Ok(output)
}

fn validate_class_view(artifact_id: &str, raw: RawClassRow) -> Result<PluginInventoryClassView> {
    if !valid_opaque_id(&raw.id) || !valid_opaque_id(artifact_id) {
        return Err(StorageError::InvalidSchema);
    }
    validate_class_key(&raw.class_key).map_err(|_| StorageError::InvalidSchema)?;
    validate_optional_display_text(raw.display_name.as_deref())
        .map_err(|_| StorageError::InvalidSchema)?;
    validate_optional_display_text(raw.vendor.as_deref())
        .map_err(|_| StorageError::InvalidSchema)?;
    validate_optional_display_text(raw.version.as_deref())
        .map_err(|_| StorageError::InvalidSchema)?;
    validate_display_text(&raw.category, false).map_err(|_| StorageError::InvalidSchema)?;
    if raw.sub_categories_json.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES {
        return Err(StorageError::InvalidSchema);
    }
    let sub_categories: Vec<String> =
        serde_json::from_str(&raw.sub_categories_json).map_err(|_| StorageError::InvalidSchema)?;
    if sub_categories.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES {
        return Err(StorageError::InvalidSchema);
    }
    for value in &sub_categories {
        validate_display_text(value, true).map_err(|_| StorageError::InvalidSchema)?;
    }
    let shared_vst3_class = match raw.shared_vst3_class {
        0 => false,
        1 => true,
        _ => return Err(StorageError::InvalidSchema),
    };
    let format = PluginInventoryFormat::parse(&raw.format)?;
    if format != PluginInventoryFormat::Vst3 {
        return Err(StorageError::InvalidSchema);
    }
    let kind = PluginInventoryKind::parse(&raw.kind)?;
    let metadata_source = PluginInventoryModuleInfoSource::parse(&raw.metadata_source)?;
    let inventory_version =
        u32::try_from(raw.inventory_version).map_err(|_| StorageError::InvalidSchema)?;
    let normalization_version =
        u32::try_from(raw.normalization_version).map_err(|_| StorageError::InvalidSchema)?;
    if inventory_version != PLUGIN_INVENTORY_VERSION
        || normalization_version != PLUGIN_INVENTORY_NORMALIZATION_VERSION
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(PluginInventoryClassView {
        id: raw.id,
        artifact_id: artifact_id.to_owned(),
        format,
        display_name: raw.display_name,
        vendor: raw.vendor,
        version: raw.version,
        category: raw.category,
        sub_categories,
        kind,
        metadata_source,
        inventory_version,
        normalization_version,
        shared_vst3_class,
    })
}

fn validate_serialized_page<T: Serialize>(page: &T) -> Result<()> {
    let bytes = serde_json::to_vec(page).map_err(|_| StorageError::InvalidSchema)?;
    if bytes.len() > MAX_PLUGIN_INVENTORY_RESPONSE_BYTES {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

struct RawRefreshRow {
    id: String,
    generation: i64,
    outcome: String,
    reason_code: Option<String>,
    started_at_ms: i64,
    completed_at_ms: i64,
    roots_seen: i64,
    roots_scanned: i64,
    roots_missing: i64,
    roots_deduplicated: i64,
    visited_entries: i64,
    candidate_artifacts: i64,
    declared_classes: i64,
    total_path_utf16: i64,
    elapsed_ms: i64,
    budget_exceeded: i64,
    inventory_version: i64,
    normalization_version: i64,
}

fn validate_refresh_summary_row(row: RawRefreshRow) -> Result<PluginInventoryRefreshSummary> {
    if !valid_opaque_id(&row.id) || row.generation < 0 {
        return Err(StorageError::InvalidSchema);
    }
    let outcome = PluginInventoryOutcome::parse(&row.outcome)?;
    let reason_code = match row.reason_code {
        Some(value) => Some(PluginInventoryReasonCode::parse(&value)?),
        None => None,
    };
    if row.started_at_ms < 0 || row.completed_at_ms < row.started_at_ms {
        return Err(StorageError::InvalidSchema);
    }
    if outcome.is_authoritative() != reason_code.is_none() {
        return Err(StorageError::InvalidSchema);
    }
    let budget_exceeded = match row.budget_exceeded {
        0 => false,
        1 => true,
        _ => return Err(StorageError::InvalidSchema),
    };
    let to_u64 = |value: i64| u64::try_from(value).map_err(|_| StorageError::InvalidSchema);
    let counts = PluginInventoryRefreshCounts {
        roots_seen: to_u64(row.roots_seen)?,
        roots_scanned: to_u64(row.roots_scanned)?,
        roots_missing: to_u64(row.roots_missing)?,
        roots_deduplicated: to_u64(row.roots_deduplicated)?,
        visited_entries: to_u64(row.visited_entries)?,
        candidate_artifacts: to_u64(row.candidate_artifacts)?,
        declared_classes: to_u64(row.declared_classes)?,
        total_path_utf16: to_u64(row.total_path_utf16)?,
        elapsed_ms: to_u64(row.elapsed_ms)?,
    };
    let inventory_version =
        u32::try_from(row.inventory_version).map_err(|_| StorageError::InvalidSchema)?;
    let normalization_version =
        u32::try_from(row.normalization_version).map_err(|_| StorageError::InvalidSchema)?;
    if inventory_version != PLUGIN_INVENTORY_VERSION
        || normalization_version != PLUGIN_INVENTORY_NORMALIZATION_VERSION
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(PluginInventoryRefreshSummary {
        id: row.id,
        generation: row.generation,
        outcome,
        reason_code,
        started_at_ms: row.started_at_ms,
        completed_at_ms: row.completed_at_ms,
        counts,
        budget_exceeded,
        inventory_version,
        normalization_version,
    })
}

impl Database {
    fn artifact_page_in_transaction(
        &self,
        transaction: &rusqlite::Transaction<'_>,
        query: &PluginInventoryQuery,
        cursor: Option<&str>,
        class_key: Option<&str>,
    ) -> Result<PluginInventoryPage> {
        query.validate()?;
        let generation = read_state_generation(transaction)?;
        let tag = artifact_query_tag(query, class_key);
        let decoded = match cursor {
            Some(value) => Some(decode_artifact_cursor(value, query, &tag, generation)?),
            None => None,
        };
        let limit = i64::try_from(query.page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
        let (sql, args) = match class_key {
            Some(class_key) => class_key_page_query(
                class_key,
                query.format,
                query.presence,
                decoded.as_ref(),
                limit,
            ),
            None => artifact_page_query(query.format, query.presence, decoded.as_ref(), limit),
        };
        let mut raw_rows = read_artifact_rows(transaction, &sql, &args)?;
        let has_more = raw_rows.len() > query.page_size;
        if has_more {
            raw_rows.truncate(query.page_size);
        }
        let ids = raw_rows
            .iter()
            .map(|row| row.id.clone())
            .collect::<Vec<_>>();
        let mut metadata = load_artifact_metadata(transaction, &ids)?;
        let mut items = Vec::with_capacity(raw_rows.len());
        for raw in raw_rows {
            let id = raw.id.clone();
            let summary = validate_artifact_summary(raw, metadata.remove(&id))?;
            items.push(summary);
        }
        let next_cursor = if has_more {
            let last = items.last().ok_or(StorageError::InvalidSchema)?;
            Some(encode_artifact_cursor(
                generation,
                &tag,
                last.presence,
                last.format,
                &last.id,
            ))
        } else {
            None
        };
        let page = PluginInventoryPage {
            items,
            next_cursor,
            has_more,
        };
        validate_serialized_page(&page)?;
        Ok(page)
    }

    /// One bounded, path-free artifact page. Format/presence filters apply to
    /// the full committed inventory before keyset paging. Ordering is stable
    /// `(presence, format, opaque ID)`; cursors bind to the query shape and
    /// committed generation, rejecting malformed, other-query, or stale
    /// cursors.
    pub fn list_plugin_inventory(
        &self,
        query: &PluginInventoryQuery,
        cursor: Option<&str>,
    ) -> Result<PluginInventoryPage> {
        query.validate()?;
        let transaction = self.connection.unchecked_transaction()?;
        let result = self.artifact_page_in_transaction(&transaction, query, cursor, None);
        transaction.rollback()?;
        result
    }

    /// Bounded artifact page restricted to artifacts declaring a canonical
    /// VST3 class key. The indexed UID lookup runs across the committed
    /// inventory before presence/format filters and paging are applied.
    pub fn list_plugin_inventory_by_class_key(
        &self,
        class_key: &str,
        query: &PluginInventoryQuery,
        cursor: Option<&str>,
    ) -> Result<PluginInventoryPage> {
        validate_class_key(class_key).map_err(|_| StorageError::InvalidSchema)?;
        query.validate()?;
        let transaction = self.connection.unchecked_transaction()?;
        let result =
            self.artifact_page_in_transaction(&transaction, query, cursor, Some(class_key));
        transaction.rollback()?;
        result
    }

    /// Path-free root summaries ordered deterministically by source kind then
    /// opaque ID. Missing observations carry `active = false`; configured user
    /// folders remain active.
    pub fn list_plugin_inventory_roots(&self) -> Result<Vec<PluginInventoryRootSummary>> {
        let mut statement = self.connection.prepare(
            "SELECT id, source_kind, display_label, active, last_outcome
             FROM plugin_inventory_root
             ORDER BY source_kind, id
             LIMIT ?1",
        )?;
        let rows = statement
            .query_map([(MAX_PLUGIN_INVENTORY_ROOTS + 1) as i64], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, i64>(3)?,
                    row.get::<_, Option<String>>(4)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.len() > MAX_PLUGIN_INVENTORY_ROOTS {
            return Err(StorageError::InvalidSchema);
        }
        let mut roots = Vec::with_capacity(rows.len());
        for (id, source_kind, display_label, active, last_outcome) in rows {
            if !valid_opaque_id(&id) {
                return Err(StorageError::InvalidSchema);
            }
            validate_display_text(&display_label, false)
                .map_err(|_| StorageError::InvalidSchema)?;
            let active = match active {
                0 => false,
                1 => true,
                _ => return Err(StorageError::InvalidSchema),
            };
            let source_kind = PluginInventoryRootSourceKind::parse(&source_kind)?;
            let last_outcome = match last_outcome {
                Some(value) => Some(PluginInventoryRootStatus::parse(&value)?),
                None => None,
            };
            // Derive the only valid activity state from the stored source kind
            // and outcome. Auto-discovered roots only exist after a refresh;
            // configured user folders are always active, and a missing
            // observation is never active.
            let expected_active = match (source_kind, last_outcome) {
                (PluginInventoryRootSourceKind::UserFolder, None)
                | (
                    PluginInventoryRootSourceKind::UserFolder,
                    Some(
                        PluginInventoryRootStatus::Scanned
                        | PluginInventoryRootStatus::Deduplicated,
                    ),
                ) => true,
                (
                    PluginInventoryRootSourceKind::UserFolder,
                    Some(PluginInventoryRootStatus::Missing),
                ) => {
                    return Err(StorageError::InvalidSchema);
                }
                (
                    _,
                    Some(
                        PluginInventoryRootStatus::Scanned
                        | PluginInventoryRootStatus::Deduplicated,
                    ),
                ) => true,
                (_, Some(PluginInventoryRootStatus::Missing)) => false,
                (_, None) => return Err(StorageError::InvalidSchema),
            };
            if active != expected_active {
                return Err(StorageError::InvalidSchema);
            }
            roots.push(PluginInventoryRootSummary {
                id,
                source_kind,
                display_label,
                active,
                last_outcome,
            });
        }
        validate_serialized_page(&roots)?;
        Ok(roots)
    }

    /// Latest recorded refresh outcome (authoritative or fenced
    /// non-authoritative). Uses the explicit latest-refresh index.
    pub fn latest_plugin_inventory_refresh(&self) -> Result<Option<PluginInventoryRefreshSummary>> {
        let row = self
            .connection
            .query_row(
                "SELECT id, generation, outcome, reason_code,
                        started_at_ms, completed_at_ms,
                        roots_seen, roots_scanned, roots_missing, roots_deduplicated,
                        visited_entries, candidate_artifacts, declared_classes,
                        total_path_utf16, elapsed_ms, budget_exceeded,
                        inventory_version, normalization_version
                 FROM plugin_inventory_refresh
                 ORDER BY generation DESC, completed_at_ms DESC, id DESC
                 LIMIT 1",
                [],
                |row| {
                    Ok(RawRefreshRow {
                        id: row.get(0)?,
                        generation: row.get(1)?,
                        outcome: row.get(2)?,
                        reason_code: row.get(3)?,
                        started_at_ms: row.get(4)?,
                        completed_at_ms: row.get(5)?,
                        roots_seen: row.get(6)?,
                        roots_scanned: row.get(7)?,
                        roots_missing: row.get(8)?,
                        roots_deduplicated: row.get(9)?,
                        visited_entries: row.get(10)?,
                        candidate_artifacts: row.get(11)?,
                        declared_classes: row.get(12)?,
                        total_path_utf16: row.get(13)?,
                        elapsed_ms: row.get(14)?,
                        budget_exceeded: row.get(15)?,
                        inventory_version: row.get(16)?,
                        normalization_version: row.get(17)?,
                    })
                },
            )
            .optional()?;
        match row {
            Some(values) => Ok(Some(validate_refresh_summary_row(values)?)),
            None => Ok(None),
        }
    }

    /// One bounded declared-class page for an artifact, ordered by canonical
    /// UID. The canonical UID remains internal to storage for cursor identity
    /// and lookup; returned views are path-free and bounded.
    pub fn list_plugin_inventory_classes(
        &self,
        artifact_id: &str,
        query: &PluginInventoryClassQuery,
        cursor: Option<&str>,
    ) -> Result<PluginInventoryClassPage> {
        if !valid_opaque_id(artifact_id) {
            return Err(StorageError::InvalidSchema);
        }
        query.validate()?;
        let transaction = self.connection.unchecked_transaction()?;
        let result = (|| -> Result<PluginInventoryClassPage> {
            let exists: Option<i64> = transaction
                .query_row(
                    "SELECT 1 FROM plugin_inventory_artifact WHERE id = ?1",
                    [artifact_id],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_none() {
                return Err(StorageError::NotFound);
            }
            let generation = read_state_generation(&transaction)?;
            let tag = class_query_tag(artifact_id);
            let decoded = match cursor {
                Some(value) => Some(decode_class_cursor(value, &tag, generation)?),
                None => None,
            };
            let limit =
                i64::try_from(query.page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
            let mut args = vec![Value::Text(artifact_id.to_owned())];
            let mut sql = String::from(
                "SELECT c.class_key, c.id, c.format, c.display_name, c.vendor,
                        c.version, c.category, c.sub_categories_json, c.kind,
                        c.metadata_source, c.inventory_version,
                        c.normalization_version,
                        CASE WHEN a.presence = 'present' AND EXISTS (
                            SELECT 1
                            FROM plugin_inventory_class AS peer_class
                            JOIN plugin_inventory_artifact AS peer
                              ON peer.id = peer_class.artifact_id
                            WHERE peer_class.class_key = c.class_key
                              AND peer.presence = 'present'
                              AND peer.id <> c.artifact_id
                        ) THEN 1 ELSE 0 END AS shared_vst3_class
                 FROM plugin_inventory_class AS c
                 JOIN plugin_inventory_artifact AS a ON a.id = c.artifact_id
                 WHERE c.artifact_id = ?",
            );
            if let Some(last_key) = decoded.as_ref() {
                sql.push_str(" AND c.class_key > ?");
                args.push(Value::Text(last_key.clone()));
            }
            sql.push_str(" ORDER BY c.class_key LIMIT ?");
            args.push(Value::Integer(limit));
            let mut raw_rows = read_class_rows(&transaction, &sql, &args)?;
            let has_more_from_query = raw_rows.len() > query.page_size;
            if has_more_from_query {
                raw_rows.truncate(query.page_size);
            }
            let item_budget = MAX_PLUGIN_INVENTORY_CLASS_PAGE_BYTES
                .saturating_sub(CLASS_PAGE_ENVELOPE_RESERVE_BYTES);
            let mut items = Vec::with_capacity(raw_rows.len());
            let mut last_key: Option<String> = None;
            let mut truncated_for_bytes = false;
            for row in raw_rows {
                let row_key = row.class_key.clone();
                items.push(validate_class_view(artifact_id, row)?);
                let encoded =
                    serde_json::to_vec(&items).map_err(|_| StorageError::InvalidSchema)?;
                if encoded.len() > item_budget {
                    if items.len() == 1 {
                        return Err(StorageError::InvalidSchema);
                    }
                    items.pop();
                    truncated_for_bytes = true;
                    break;
                }
                last_key = Some(row_key);
            }
            let has_more = has_more_from_query || truncated_for_bytes;
            let next_cursor = if has_more {
                let key = last_key.ok_or(StorageError::InvalidSchema)?;
                Some(encode_class_cursor(generation, &tag, &key))
            } else {
                None
            };
            let page = PluginInventoryClassPage {
                items,
                next_cursor,
                has_more,
            };
            validate_serialized_page(&page)?;
            Ok(page)
        })();
        transaction.rollback()?;
        result
    }

    /// Exact class lookup by artifact and canonical UID. Unknown artifact or
    /// class returns `NotFound`; the returned view is path-free.
    pub fn plugin_inventory_class(
        &self,
        artifact_id: &str,
        class_key: &str,
    ) -> Result<PluginInventoryClassView> {
        if !valid_opaque_id(artifact_id) {
            return Err(StorageError::InvalidSchema);
        }
        validate_class_key(class_key).map_err(|_| StorageError::InvalidSchema)?;
        let row = self
            .connection
            .query_row(
                "SELECT c.class_key, c.id, c.format, c.display_name, c.vendor,
                        c.version, c.category, c.sub_categories_json, c.kind,
                        c.metadata_source, c.inventory_version,
                        c.normalization_version,
                        CASE WHEN a.presence = 'present' AND EXISTS (
                            SELECT 1
                            FROM plugin_inventory_class AS peer_class
                            JOIN plugin_inventory_artifact AS peer
                              ON peer.id = peer_class.artifact_id
                            WHERE peer_class.class_key = c.class_key
                              AND peer.presence = 'present'
                              AND peer.id <> c.artifact_id
                        ) THEN 1 ELSE 0 END AS shared_vst3_class
                 FROM plugin_inventory_class AS c
                 JOIN plugin_inventory_artifact AS a ON a.id = c.artifact_id
                 WHERE c.artifact_id = ?1 AND c.class_key = ?2",
                params![artifact_id, class_key],
                |row| {
                    Ok(RawClassRow {
                        class_key: row.get(0)?,
                        id: row.get(1)?,
                        format: row.get(2)?,
                        display_name: row.get(3)?,
                        vendor: row.get(4)?,
                        version: row.get(5)?,
                        category: row.get(6)?,
                        sub_categories_json: row.get(7)?,
                        kind: row.get(8)?,
                        metadata_source: row.get(9)?,
                        inventory_version: row.get(10)?,
                        normalization_version: row.get(11)?,
                        shared_vst3_class: row.get(12)?,
                    })
                },
            )
            .optional()?
            .ok_or(StorageError::NotFound)?;
        validate_class_view(artifact_id, row)
    }
}
