//! Device-local installed-plugin inventory storage (PP-4 Slice 4).
//!
//! This module owns the additive `plugin_inventory_*` tables, complete-only
//! transactional commits, user-folder configuration, clear/reset, and bounded
//! path-free read models backed by explicit query indexes. It is storage only:
//! no desktop command, UI, filesystem traversal, binary open/load, registry
//! read, parser, sync projection, or saved-reference linkage is added here.
//!
//! Security and data boundaries:
//! - Paths, registry/hint spellings, file identities, and raw metadata remain
//!   device-local in native storage and never appear in renderer read models.
//! - Only bounded display text and fixed enum/status values are stored. No
//!   binary bytes, binary hashes, raw `moduleinfo.json`, raw OS diagnostics,
//!   or saved-reference mapping is persisted.
//! - Inventory is separate from saved FLP reference identity and is excluded
//!   from sync projections.
//! - Only a complete authoritative refresh commits inventory. Every
//!   non-authoritative outcome leaves all committed inventory, presence,
//!   generations, and history rows unchanged when passed to the commit path.
//!   A separate fenced path records non-authoritative outcome history without
//!   touching committed inventory or presence.

mod query;
mod refresh;

pub use query::{
    MAX_PLUGIN_INVENTORY_PAGE_SIZE, MAX_PLUGIN_INVENTORY_RESPONSE_BYTES,
    PluginInventoryArtifactSummary, PluginInventoryClassPage, PluginInventoryClassQuery,
    PluginInventoryClassView, PluginInventoryPage, PluginInventoryQuery,
    PluginInventoryRefreshSummary, PluginInventoryRootSummary,
};
pub use refresh::{
    PluginInventoryArtifactObservation, PluginInventoryDeclaredClassObservation,
    PluginInventoryFileIdentity, PluginInventoryOutcomeInput, PluginInventoryRefreshCommit,
    PluginInventoryRefreshCommitResult, PluginInventoryRefreshCounts,
    PluginInventoryRootObservation, PluginInventoryUserFolder,
};

use crate::{Result, StorageError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;

/// Fixed inventory model/schema version accepted by this storage slice.
pub const PLUGIN_INVENTORY_VERSION: u32 = 1;
/// Fixed display-normalization rule version accepted by this storage slice.
pub const PLUGIN_INVENTORY_NORMALIZATION_VERSION: u32 = 1;

/// Accept or reject at most 64 roots (standard, hinted, environment, and
/// user-added) in one committed inventory.
pub const MAX_PLUGIN_INVENTORY_ROOTS: usize = 64;
/// Accept or reject at most 10,000 candidate artifacts in one committed refresh.
pub const MAX_PLUGIN_INVENTORY_ARTIFACTS: usize = 10_000;
/// Root path bound in UTF-16 code units.
pub const MAX_PLUGIN_INVENTORY_ROOT_PATH_UTF16: usize = 4_096;
/// Relative artifact path bound in UTF-16 code units.
pub const MAX_PLUGIN_INVENTORY_RELATIVE_PATH_UTF16: usize = 4_096;
/// Stored/displayed metadata text bound in UTF-8 bytes.
pub const MAX_PLUGIN_INVENTORY_DISPLAY_BYTES: usize = 256;
/// Stored/displayed metadata text bound in UTF-16 code units.
pub const MAX_PLUGIN_INVENTORY_DISPLAY_UTF16: usize = 128;
/// Declared classes per artifact bound.
pub const MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE: usize = 256;
/// Bounded sub-category entries per declared class.
pub const MAX_PLUGIN_INVENTORY_SUB_CATEGORIES: usize = 64;
/// Serialized sub-category JSON byte bound.
pub const MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES: usize = 128 * 1024;
/// Hard ceiling for one serialized path-free inventory page. Individual fields
/// are already bounded; this fails closed if a tampered schema evades them.
pub const MAX_PLUGIN_INVENTORY_SERIALIZED_PAGE_BYTES: usize = 1024 * 1024;

const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_CURSOR_BYTES: usize = 256;

macro_rules! fixed_value_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident => $value:literal
            ),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        pub enum $name {
            $($(#[$variant_meta])* $variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }

            fn parse(value: &str) -> Result<Self> {
                match value {
                    $($value => Ok(Self::$variant),)+
                    _ => Err(StorageError::InvalidSchema),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryFormat {
        #[serde(rename = "vst2")]
        Vst2 => "vst2",
        #[serde(rename = "vst3")]
        Vst3 => "vst3",
        #[serde(rename = "clap")]
        Clap => "clap",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryRootSourceKind {
        #[serde(rename = "vst3-standard")]
        Vst3Standard => "vst3-standard",
        #[serde(rename = "vst2-standard")]
        Vst2Standard => "vst2-standard",
        #[serde(rename = "vst2-registry")]
        Vst2Registry => "vst2-registry",
        #[serde(rename = "clap-standard")]
        ClapStandard => "clap-standard",
        #[serde(rename = "clap-path-env")]
        ClapPathEnv => "clap-path-env",
        #[serde(rename = "fl-studio-registry")]
        FlStudioRegistry => "fl-studio-registry",
        #[serde(rename = "user-folder")]
        UserFolder => "user-folder",
    }
}

impl PluginInventoryRootSourceKind {
    pub const fn is_user_folder(self) -> bool {
        matches!(self, Self::UserFolder)
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryOutcome {
        #[serde(rename = "complete")]
        Complete => "complete",
        #[serde(rename = "partial")]
        Partial => "partial",
        #[serde(rename = "limited")]
        Limited => "limited",
        #[serde(rename = "cancelled")]
        Cancelled => "cancelled",
        #[serde(rename = "failed")]
        Failed => "failed",
    }
}

impl PluginInventoryOutcome {
    pub const fn is_authoritative(self) -> bool {
        matches!(self, Self::Complete)
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryReasonCode {
        #[serde(rename = "access_denied")]
        AccessDenied => "access_denied",
        #[serde(rename = "offline_or_recall")]
        OfflineOrRecall => "offline_or_recall",
        #[serde(rename = "reparse_point")]
        ReparsePoint => "reparse_point",
        #[serde(rename = "cycle_detected")]
        CycleDetected => "cycle_detected",
        #[serde(rename = "unreadable")]
        Unreadable => "unreadable",
        #[serde(rename = "replaced")]
        Replaced => "replaced",
        #[serde(rename = "missing_root")]
        MissingRoot => "missing_root",
        #[serde(rename = "invalid_root_path")]
        InvalidRootPath => "invalid_root_path",
        #[serde(rename = "invalid_entry_name")]
        InvalidEntryName => "invalid_entry_name",
        #[serde(rename = "root_limit")]
        RootLimit => "root_limit",
        #[serde(rename = "depth_limit")]
        DepthLimit => "depth_limit",
        #[serde(rename = "entry_limit")]
        EntryLimit => "entry_limit",
        #[serde(rename = "artifact_limit")]
        ArtifactLimit => "artifact_limit",
        #[serde(rename = "path_limit")]
        PathLimit => "path_limit",
        #[serde(rename = "time_limit")]
        TimeLimit => "time_limit",
        #[serde(rename = "cancelled")]
        Cancelled => "cancelled",
        #[serde(rename = "invalid_budget")]
        InvalidBudget => "invalid_budget",
    }
}

impl PluginInventoryReasonCode {
    const fn is_budget_limit(self) -> bool {
        matches!(
            self,
            Self::RootLimit
                | Self::DepthLimit
                | Self::EntryLimit
                | Self::ArtifactLimit
                | Self::PathLimit
                | Self::TimeLimit
        )
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryMetadataStatus {
        #[serde(rename = "not_applicable")]
        NotApplicable => "not_applicable",
        #[serde(rename = "valid")]
        Valid => "valid",
        #[serde(rename = "absent")]
        Absent => "absent",
        #[serde(rename = "malformed")]
        Malformed => "malformed",
        #[serde(rename = "oversized")]
        Oversized => "oversized",
        #[serde(rename = "changed")]
        Changed => "changed",
        #[serde(rename = "unreadable")]
        Unreadable => "unreadable",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryVerification {
        #[serde(rename = "metadata_backed")]
        MetadataBacked => "metadata_backed",
        #[serde(rename = "filename_only")]
        FilenameOnly => "filename_only",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryPresence {
        #[serde(rename = "present")]
        Present => "present",
        #[serde(rename = "missing")]
        Missing => "missing",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryArtifactKind {
        #[serde(rename = "file")]
        File => "file",
        #[serde(rename = "bundle")]
        Bundle => "bundle",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryKind {
        #[serde(rename = "instrument")]
        Instrument => "instrument",
        #[serde(rename = "effect")]
        Effect => "effect",
        #[serde(rename = "unknown")]
        Unknown => "unknown",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryRootStatus {
        #[serde(rename = "scanned")]
        Scanned => "scanned",
        #[serde(rename = "missing")]
        Missing => "missing",
        #[serde(rename = "deduplicated")]
        Deduplicated => "deduplicated",
    }
}

fixed_value_enum! {
    #[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
    pub enum PluginInventoryModuleInfoSource {
        #[serde(rename = "resources")]
        Resources => "resources",
        #[serde(rename = "legacy")]
        Legacy => "legacy",
    }
}

/// Bounded device-local opaque ID validation. IDs never contain path syntax.
pub(super) fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

pub(super) fn validate_display_text(value: &str, allow_empty: bool) -> Result<()> {
    if value.contains('\0')
        || value.len() > MAX_PLUGIN_INVENTORY_DISPLAY_BYTES
        || value.encode_utf16().count() > MAX_PLUGIN_INVENTORY_DISPLAY_UTF16
        || (!allow_empty && value.is_empty())
    {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

pub(super) fn validate_optional_display_text(value: Option<&str>) -> Result<()> {
    if let Some(value) = value {
        validate_display_text(value, true)?;
    }
    Ok(())
}

pub(super) fn validate_class_key(value: &str) -> Result<()> {
    let Some(hex) = value.strip_prefix("vst3:") else {
        return Err(StorageError::Conflict);
    };
    if hex.len() != 32
        || !hex
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'A'..=b'F').contains(&byte))
    {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn valid_canonical_u64_digits(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 20
        && (value == "0" || !value.starts_with('0'))
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u64>().is_ok()
}

fn unsafe_path_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{061c}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{feff}'
        )
}

fn is_reserved_name(component: &str) -> bool {
    let stem = component
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let upper = stem.to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || ["COM", "LPT"].iter().any(|prefix| {
        upper.strip_prefix(prefix).is_some_and(|suffix| {
            matches!(
                suffix,
                "1" | "2"
                    | "3"
                    | "4"
                    | "5"
                    | "6"
                    | "7"
                    | "8"
                    | "9"
                    | "\u{00b9}"
                    | "\u{00b2}"
                    | "\u{00b3}"
            )
        })
    })
}

fn valid_path_component(component: &str, allow_short_name_alias: bool) -> bool {
    !component.is_empty()
        && component != "."
        && component != ".."
        && component.encode_utf16().count() <= 255
        && !component.ends_with(['.', ' '])
        && !component.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*'])
        && (allow_short_name_alias || !component.contains('~'))
        && !component.chars().any(unsafe_path_character)
        && !is_reserved_name(component)
}

fn has_percent_placeholder(component: &str) -> bool {
    let characters: Vec<char> = component.chars().collect();
    let mut index = 0usize;
    while index < characters.len() {
        if characters[index] == '%' {
            let start = index + 1;
            if let Some(&first) = characters.get(start)
                && first.is_ascii_alphabetic()
            {
                let mut cursor = start + 1;
                while let Some(&character) = characters.get(cursor) {
                    if character == '%' {
                        return true;
                    }
                    if character.is_ascii_alphanumeric() || matches!(character, '_' | '(' | ')') {
                        cursor += 1;
                    } else {
                        break;
                    }
                }
            }
        }
        index += 1;
    }
    false
}

fn validate_root_path_shape(path: &str, allow_short_name_alias: bool) -> Result<()> {
    if path.is_empty()
        || path.chars().any(unsafe_path_character)
        || path.encode_utf16().count() > MAX_PLUGIN_INVENTORY_ROOT_PATH_UTF16
        || path.contains('/')
    {
        return Err(StorageError::Conflict);
    }
    let bytes = path.as_bytes();
    if bytes.len() < 3 || !bytes[0].is_ascii_alphabetic() || bytes[1] != b':' || bytes[2] != b'\\' {
        return Err(StorageError::Conflict);
    }
    let mut remainder = &path[3..];
    if remainder.len() > 1 && remainder.ends_with('\\') {
        remainder = &remainder[..remainder.len() - 1];
    }
    if remainder.ends_with('\\') {
        return Err(StorageError::Conflict);
    }
    if remainder.is_empty() {
        return Ok(());
    }
    for component in remainder.split('\\') {
        if !valid_path_component(component, allow_short_name_alias)
            || has_percent_placeholder(component)
        {
            return Err(StorageError::Conflict);
        }
    }
    Ok(())
}

pub(super) fn validate_device_local_root_path(path: &str) -> Result<()> {
    validate_root_path_shape(path, false)
}

/// Pre-canonicalization guard for a selected local folder. It keeps the
/// structural local-drive/control checks but allows 8.3 short-name `~`
/// components that Windows canonicalization expands before stored-path
/// validation.
pub(super) fn validate_user_folder_input_path(path: &str) -> Result<()> {
    validate_root_path_shape(path, true)
}

pub(super) fn validate_relative_path(path: &str) -> Result<()> {
    if path.is_empty()
        || path.chars().any(unsafe_path_character)
        || path.encode_utf16().count() > MAX_PLUGIN_INVENTORY_RELATIVE_PATH_UTF16
        || path.starts_with('\\')
        || path.ends_with('\\')
        || path.contains('/')
    {
        return Err(StorageError::Conflict);
    }
    for component in path.split('\\') {
        if !valid_path_component(component, false) {
            return Err(StorageError::Conflict);
        }
    }
    Ok(())
}

pub(super) fn validate_identity_part(value: &str) -> Result<()> {
    if valid_canonical_u64_digits(value) {
        Ok(())
    } else {
        Err(StorageError::Conflict)
    }
}

pub(super) fn bounded_label_from_path(path: &str, fallback: &str) -> String {
    let trimmed = path.trim_end_matches('\\');
    let leaf = trimmed
        .rsplit('\\')
        .next()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or(fallback);
    let mut label = String::new();
    let mut bytes = 0usize;
    let mut utf16 = 0usize;
    for character in leaf.chars() {
        if character == '\0' {
            continue;
        }
        let next_bytes = bytes + character.len_utf8();
        let next_utf16 = utf16 + character.len_utf16();
        if next_bytes > MAX_PLUGIN_INVENTORY_DISPLAY_BYTES
            || next_utf16 > MAX_PLUGIN_INVENTORY_DISPLAY_UTF16
        {
            break;
        }
        label.push(character);
        bytes = next_bytes;
        utf16 = next_utf16;
    }
    if label.is_empty() {
        label = fallback
            .chars()
            .filter(|character| *character != '\0')
            .take(MAX_PLUGIN_INVENTORY_DISPLAY_UTF16)
            .collect::<String>();
    }
    label
}

pub(super) fn validate_counts(counts: &PluginInventoryRefreshCounts) -> Result<()> {
    let values = [
        counts.roots_seen,
        counts.roots_scanned,
        counts.roots_missing,
        counts.roots_deduplicated,
        counts.visited_entries,
        counts.candidate_artifacts,
        counts.declared_classes,
        counts.total_path_utf16,
        counts.elapsed_ms,
    ];
    for value in values {
        i64::try_from(value).map_err(|_| StorageError::Conflict)?;
    }
    Ok(())
}

pub(super) fn validate_versions(inventory_version: u32, normalization_version: u32) -> Result<()> {
    if inventory_version != PLUGIN_INVENTORY_VERSION
        || normalization_version != PLUGIN_INVENTORY_NORMALIZATION_VERSION
    {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

pub(super) fn valid_cursor_size(cursor: &str) -> bool {
    cursor.len() <= MAX_CURSOR_BYTES
}

/// Hash query-shape features into a short opaque cursor tag. The tag binds a
/// cursor to its exact filter/class-key request without exposing raw values.
pub(super) fn query_shape_tag(parts: &[&str]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"fruitboard-plugin-inventory-cursor-v1");
    for part in parts {
        hasher.update(b"\n");
        hasher.update(part.as_bytes());
    }
    let digest = hasher.finalize();
    let mut tag = String::with_capacity(16);
    for byte in digest.iter().take(8) {
        use std::fmt::Write;
        let _ = write!(&mut tag, "{byte:02x}");
    }
    tag
}

#[cfg(test)]
mod path_validation_tests;
#[cfg(test)]
mod tests;
