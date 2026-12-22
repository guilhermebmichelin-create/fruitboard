//! Complete-only transactional inventory commits, user-folder configuration,
//! clear/reset, and non-authoritative outcome history.

use super::{
    MAX_PLUGIN_INVENTORY_ARTIFACTS, MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE,
    MAX_PLUGIN_INVENTORY_ROOTS, MAX_PLUGIN_INVENTORY_SUB_CATEGORIES,
    MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES, PluginInventoryArtifactKind,
    PluginInventoryFormat, PluginInventoryKind, PluginInventoryMetadataStatus,
    PluginInventoryModuleInfoSource, PluginInventoryOutcome, PluginInventoryReasonCode,
    PluginInventoryRootSourceKind, PluginInventoryRootStatus, PluginInventoryVerification,
    bounded_label_from_path, valid_opaque_id, validate_class_key, validate_counts,
    validate_device_local_root_path, validate_display_text, validate_identity_part,
    validate_optional_display_text, validate_relative_path, validate_user_folder_input_path,
    validate_versions,
};
use crate::{Database, Result, StorageError};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// Device-local volume/file identity pair. `Debug` is redacted and this type is
/// intentionally not serializable: identities never reach renderer payloads,
/// logs, or sync projections.
#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PluginInventoryFileIdentity {
    volume: u64,
    file: u64,
}

impl PluginInventoryFileIdentity {
    pub const fn new(volume: u64, file: u64) -> Self {
        Self { volume, file }
    }

    pub const fn volume(self) -> u64 {
        self.volume
    }

    pub const fn file(self) -> u64 {
        self.file
    }

    fn canonical(self) -> (String, String) {
        (self.volume.to_string(), self.file.to_string())
    }
}

impl fmt::Debug for PluginInventoryFileIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("PluginInventoryFileIdentity(<redacted>)")
    }
}

/// Bounded counts for one refresh attempt. Field names and units match the
/// inventory policy crate's report counts.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginInventoryRefreshCounts {
    pub roots_seen: u64,
    pub roots_scanned: u64,
    pub roots_missing: u64,
    pub roots_deduplicated: u64,
    pub visited_entries: u64,
    pub candidate_artifacts: u64,
    pub declared_classes: u64,
    pub total_path_utf16: u64,
    pub elapsed_ms: u64,
}

/// Device-local root observation supplied to a complete refresh. The path and
/// directory identity are intentionally not serializable and have no `Debug`.
#[derive(Clone)]
pub struct PluginInventoryRootObservation {
    pub source_kind: PluginInventoryRootSourceKind,
    pub path: String,
    pub directory_identity: Option<PluginInventoryFileIdentity>,
    pub status: PluginInventoryRootStatus,
}

/// Native-only configured user folder. Paths remain device-local and this type
/// is intentionally not serializable; `Debug` is redacted.
#[derive(Clone)]
pub struct PluginInventoryUserFolder {
    id: String,
    path: String,
}

impl PluginInventoryUserFolder {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

impl fmt::Debug for PluginInventoryUserFolder {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PluginInventoryUserFolder")
            .field("id", &self.id)
            .field("path", &"<redacted>")
            .finish()
    }
}

/// One declared VST3 class observation under an artifact.
#[derive(Clone)]
pub struct PluginInventoryDeclaredClassObservation {
    pub class_key: String,
    pub display_name: Option<String>,
    pub vendor: Option<String>,
    pub version: Option<String>,
    pub category: String,
    pub sub_categories: Vec<String>,
    pub kind: PluginInventoryKind,
    pub metadata_source: PluginInventoryModuleInfoSource,
}

/// One observed candidate artifact supplied to a complete refresh. Device-local
/// paths and identities deliberately have no serialization or `Debug`.
#[derive(Clone)]
pub struct PluginInventoryArtifactObservation {
    pub root_index: usize,
    pub format: PluginInventoryFormat,
    pub artifact_kind: PluginInventoryArtifactKind,
    pub display_label: String,
    pub relative_path: String,
    pub file_identity: PluginInventoryFileIdentity,
    pub byte_size: u64,
    pub modified_at_ns: i64,
    pub verification: PluginInventoryVerification,
    pub metadata_status: PluginInventoryMetadataStatus,
    pub classes: Vec<PluginInventoryDeclaredClassObservation>,
}

/// One inventory refresh commit request. Complete reports are the only ones
/// that can commit inventory; non-authoritative reports return `NotCommitted`
/// without touching the database.
pub struct PluginInventoryRefreshCommit {
    pub expected_generation: i64,
    pub started_at_ms: i64,
    pub completed_at_ms: i64,
    pub outcome: PluginInventoryOutcome,
    pub reason: Option<PluginInventoryReasonCode>,
    pub counts: PluginInventoryRefreshCounts,
    pub inventory_version: u32,
    pub normalization_version: u32,
    pub roots: Vec<PluginInventoryRootObservation>,
    pub artifacts: Vec<PluginInventoryArtifactObservation>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PluginInventoryRefreshCommitResult {
    Committed(super::PluginInventoryRefreshSummary),
    NotCommitted { outcome: PluginInventoryOutcome },
}

/// Non-authoritative outcome history input. Recording this writes only a
/// fenced refresh outcome row and never changes committed inventory, presence,
/// cursors, or the committed generation.
pub struct PluginInventoryOutcomeInput {
    pub expected_generation: i64,
    pub started_at_ms: i64,
    pub completed_at_ms: i64,
    pub outcome: PluginInventoryOutcome,
    pub reason: PluginInventoryReasonCode,
    pub counts: PluginInventoryRefreshCounts,
    pub inventory_version: u32,
    pub normalization_version: u32,
}

fn identity_key(identity: PluginInventoryFileIdentity) -> (String, String) {
    identity.canonical()
}

fn validate_timestamps(started_at_ms: i64, completed_at_ms: i64) -> Result<()> {
    if started_at_ms < 0 || completed_at_ms < 0 || completed_at_ms < started_at_ms {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn normalized_root_path_key(path: &str) -> String {
    path.trim_end_matches('\\').to_lowercase()
}

fn windows_path_covers(parent: &str, child: &str) -> bool {
    let parent = normalized_root_path_key(parent);
    let child = normalized_root_path_key(child);
    if parent.is_empty() {
        return false;
    }
    child == parent
        || child
            .strip_prefix(&parent)
            .is_some_and(|rest| rest.starts_with('\\'))
}

fn validate_root_observations(roots: &[PluginInventoryRootObservation]) -> Result<()> {
    if roots.len() > MAX_PLUGIN_INVENTORY_ROOTS {
        return Err(StorageError::Conflict);
    }
    let mut seen_paths = BTreeSet::new();
    let mut scanned_identities = BTreeSet::new();
    let mut scanned_paths: Vec<&str> = Vec::new();
    for root in roots {
        validate_device_local_root_path(&root.path)?;
        if !seen_paths.insert((
            root.source_kind.as_str(),
            normalized_root_path_key(&root.path),
        )) {
            return Err(StorageError::Conflict);
        }
        if root.source_kind.is_user_folder() && root.status == PluginInventoryRootStatus::Missing {
            return Err(StorageError::Conflict);
        }
        match root.status {
            PluginInventoryRootStatus::Scanned => {
                let identity = root.directory_identity.ok_or(StorageError::Conflict)?;
                if !scanned_identities.insert(identity_key(identity)) {
                    return Err(StorageError::Conflict);
                }
                scanned_paths.push(&root.path);
            }
            PluginInventoryRootStatus::Missing => {
                if root.directory_identity.is_some() {
                    return Err(StorageError::Conflict);
                }
            }
            PluginInventoryRootStatus::Deduplicated => {
                // Slice 5 contract: a deduplicated root is either the same
                // opened directory identity as an earlier scanned root, or a
                // nested root already covered as a descendant of an earlier
                // scanned root. Storage cannot re-open the tree, so it checks
                // both the opened identity and the path-containment relation.
                let identity = root.directory_identity.ok_or(StorageError::Conflict)?;
                let same_opened_identity = scanned_identities.contains(&identity_key(identity));
                let nested_under_scanned = scanned_paths
                    .iter()
                    .any(|parent| windows_path_covers(parent, &root.path));
                if !same_opened_identity && !nested_under_scanned {
                    return Err(StorageError::Conflict);
                }
            }
        }
    }
    Ok(())
}

fn validate_class_observation(class: &PluginInventoryDeclaredClassObservation) -> Result<()> {
    validate_class_key(&class.class_key)?;
    validate_optional_display_text(class.display_name.as_deref())?;
    validate_optional_display_text(class.vendor.as_deref())?;
    validate_optional_display_text(class.version.as_deref())?;
    validate_display_text(&class.category, false)?;
    if class.sub_categories.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES {
        return Err(StorageError::Conflict);
    }
    for value in &class.sub_categories {
        validate_display_text(value, true)?;
    }
    let encoded =
        serde_json::to_string(&class.sub_categories).map_err(|_| StorageError::Conflict)?;
    if encoded.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

fn validate_artifact_observations(
    roots: &[PluginInventoryRootObservation],
    artifacts: &[PluginInventoryArtifactObservation],
) -> Result<()> {
    if artifacts.len() > MAX_PLUGIN_INVENTORY_ARTIFACTS {
        return Err(StorageError::Conflict);
    }
    let mut seen_identities = BTreeSet::new();
    let mut seen_paths = BTreeSet::new();
    for artifact in artifacts {
        let root = roots
            .get(artifact.root_index)
            .ok_or(StorageError::Conflict)?;
        if root.status != PluginInventoryRootStatus::Scanned {
            return Err(StorageError::Conflict);
        }
        validate_display_text(&artifact.display_label, false)?;
        validate_relative_path(&artifact.relative_path)?;
        i64::try_from(artifact.byte_size).map_err(|_| StorageError::Conflict)?;
        let identity = identity_key(artifact.file_identity);
        if !seen_identities.insert((artifact.root_index, identity.clone())) {
            return Err(StorageError::Conflict);
        }
        if !seen_paths.insert((artifact.root_index, artifact.relative_path.as_str())) {
            return Err(StorageError::Conflict);
        }
        match artifact.format {
            PluginInventoryFormat::Vst2 | PluginInventoryFormat::Clap => {
                if artifact.verification != PluginInventoryVerification::FilenameOnly
                    || artifact.metadata_status != PluginInventoryMetadataStatus::NotApplicable
                    || !artifact.classes.is_empty()
                {
                    return Err(StorageError::Conflict);
                }
            }
            PluginInventoryFormat::Vst3 => {
                if artifact.metadata_status == PluginInventoryMetadataStatus::Valid {
                    if artifact.verification != PluginInventoryVerification::MetadataBacked {
                        return Err(StorageError::Conflict);
                    }
                } else if artifact.metadata_status == PluginInventoryMetadataStatus::NotApplicable
                    || artifact.verification != PluginInventoryVerification::FilenameOnly
                    || !artifact.classes.is_empty()
                {
                    return Err(StorageError::Conflict);
                }
            }
        }
        if artifact.classes.len() > MAX_PLUGIN_INVENTORY_CLASSES_PER_MODULE {
            return Err(StorageError::Conflict);
        }
        let mut seen_keys = BTreeSet::new();
        for class in &artifact.classes {
            if !seen_keys.insert(class.class_key.as_str()) {
                return Err(StorageError::Conflict);
            }
            validate_class_observation(class)?;
        }
    }
    Ok(())
}

fn validate_common_refresh(
    started_at_ms: i64,
    completed_at_ms: i64,
    counts: &PluginInventoryRefreshCounts,
    inventory_version: u32,
    normalization_version: u32,
) -> Result<()> {
    validate_timestamps(started_at_ms, completed_at_ms)?;
    validate_counts(counts)?;
    validate_versions(inventory_version, normalization_version)
}

struct StoredRoot {
    id: String,
    source_kind: PluginInventoryRootSourceKind,
    path: String,
    identity: Option<(String, String)>,
}

fn load_stored_roots(connection: &Connection) -> Result<Vec<StoredRoot>> {
    let mut statement = connection.prepare(
        "SELECT id, source_kind, path, directory_volume_serial, directory_file_id
         FROM plugin_inventory_root
         ORDER BY rowid
         LIMIT ?1",
    )?;
    let rows = statement
        .query_map([(MAX_PLUGIN_INVENTORY_ROOTS + 1) as i64], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    if rows.len() > MAX_PLUGIN_INVENTORY_ROOTS {
        return Err(StorageError::InvalidSchema);
    }
    let mut roots = Vec::with_capacity(rows.len());
    for (id, source_kind, path, volume, file_id) in rows {
        let source_kind = PluginInventoryRootSourceKind::parse(&source_kind)?;
        let identity = match (volume, file_id) {
            (None, None) => None,
            (Some(volume), Some(file_id)) => {
                validate_identity_part(&volume).map_err(|_| StorageError::InvalidSchema)?;
                validate_identity_part(&file_id).map_err(|_| StorageError::InvalidSchema)?;
                Some((volume, file_id))
            }
            _ => return Err(StorageError::InvalidSchema),
        };
        roots.push(StoredRoot {
            id,
            source_kind,
            path,
            identity,
        });
    }
    Ok(roots)
}

fn root_active(
    source_kind: PluginInventoryRootSourceKind,
    status: PluginInventoryRootStatus,
) -> bool {
    if source_kind.is_user_folder() {
        true
    } else {
        status != PluginInventoryRootStatus::Missing
    }
}

/// Recompute auto-discovered roots, preserve configured user folders, and map
/// each input root index to its committed root ID.
fn reconcile_roots(
    transaction: &Transaction<'_>,
    roots: &[PluginInventoryRootObservation],
) -> Result<Vec<String>> {
    let stored = load_stored_roots(transaction)?;
    let mut stored_to_input: Vec<Option<usize>> = vec![None; stored.len()];
    let mut input_to_stored: Vec<Option<usize>> = vec![None; roots.len()];

    for (input_index, root) in roots.iter().enumerate() {
        let found = stored.iter().enumerate().find(|(stored_index, candidate)| {
            stored_to_input[*stored_index].is_none()
                && candidate.source_kind == root.source_kind
                && candidate.path == root.path
        });
        if let Some((stored_index, _)) = found {
            stored_to_input[stored_index] = Some(input_index);
            input_to_stored[input_index] = Some(stored_index);
        }
    }

    // Configured user folders are never inferred from auto discovery. Match a
    // path-changed folder only by its previously opened identity, then require
    // every stored user folder to appear in the complete report.
    for (stored_index, stored_root) in stored.iter().enumerate() {
        if stored_to_input[stored_index].is_some() || !stored_root.source_kind.is_user_folder() {
            continue;
        }
        let Some(stored_identity) = stored_root.identity.as_ref() else {
            continue;
        };
        let candidates = roots
            .iter()
            .enumerate()
            .filter(|(input_index, root)| {
                input_to_stored[*input_index].is_none()
                    && root.source_kind.is_user_folder()
                    && root.directory_identity.map(identity_key).as_ref() == Some(stored_identity)
            })
            .map(|(input_index, _)| input_index)
            .collect::<Vec<_>>();
        match candidates.as_slice() {
            [] => {}
            [input_index] => {
                stored_to_input[stored_index] = Some(*input_index);
                input_to_stored[*input_index] = Some(stored_index);
            }
            _ => return Err(StorageError::Conflict),
        }
    }
    for (stored_index, stored_root) in stored.iter().enumerate() {
        if stored_root.source_kind.is_user_folder() && stored_to_input[stored_index].is_none() {
            return Err(StorageError::Conflict);
        }
    }

    // Existing auto roots keep their opaque ID when the same opened identity
    // reappears under the same source kind even if its spelling changed.
    for (stored_index, stored_root) in stored.iter().enumerate() {
        if stored_to_input[stored_index].is_some() || stored_root.source_kind.is_user_folder() {
            continue;
        }
        let Some(stored_identity) = stored_root.identity.as_ref() else {
            continue;
        };
        let candidates = roots
            .iter()
            .enumerate()
            .filter(|(input_index, root)| {
                input_to_stored[*input_index].is_none()
                    && !root.source_kind.is_user_folder()
                    && root.source_kind == stored_root.source_kind
                    && root.directory_identity.map(identity_key).as_ref() == Some(stored_identity)
            })
            .map(|(input_index, _)| input_index)
            .collect::<Vec<_>>();
        if let [input_index] = candidates.as_slice() {
            stored_to_input[stored_index] = Some(*input_index);
            input_to_stored[*input_index] = Some(stored_index);
        }
    }

    let mut root_ids = Vec::with_capacity(roots.len());
    for (input_index, root) in roots.iter().enumerate() {
        if let Some(stored_index) = input_to_stored[input_index] {
            let stored_root = &stored[stored_index];
            if stored_root.source_kind != root.source_kind {
                return Err(StorageError::InvalidSchema);
            }
            root_ids.push(stored_root.id.clone());
        } else {
            if root.source_kind.is_user_folder() {
                return Err(StorageError::Conflict);
            }
            root_ids.push(uuid::Uuid::now_v7().to_string());
        }
    }

    // Remove auto roots that disappeared from the recomputed source set. Their
    // derived observations and declared classes cascade with the root row.
    for (stored_index, stored_root) in stored.iter().enumerate() {
        if stored_to_input[stored_index].is_none() && !stored_root.source_kind.is_user_folder() {
            transaction.execute(
                "DELETE FROM plugin_inventory_root WHERE id = ?1",
                [&stored_root.id],
            )?;
        }
    }

    for (input_index, root) in roots.iter().enumerate() {
        let (volume, file_id) = match root.directory_identity {
            Some(identity) => {
                let (volume, file_id) = identity.canonical();
                (Some(volume), Some(file_id))
            }
            None => (None, None),
        };
        let active = if root_active(root.source_kind, root.status) {
            1_i64
        } else {
            0_i64
        };
        let label = bounded_label_from_path(&root.path, root.source_kind.as_str());
        let root_id = &root_ids[input_index];
        if let Some(stored_index) = input_to_stored[input_index] {
            let stored_root = &stored[stored_index];
            transaction.execute(
                "UPDATE plugin_inventory_root
                 SET path = ?1, display_label = ?2,
                     directory_volume_serial = ?3, directory_file_id = ?4,
                     active = ?5, last_outcome = ?6
                 WHERE id = ?7",
                params![
                    &root.path,
                    &label,
                    volume,
                    file_id,
                    active,
                    root.status.as_str(),
                    &stored_root.id,
                ],
            )?;
        } else {
            transaction.execute(
                "INSERT INTO plugin_inventory_root
                 (id, source_kind, path, display_label,
                  directory_volume_serial, directory_file_id, active, last_outcome)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    root_id,
                    root.source_kind.as_str(),
                    &root.path,
                    &label,
                    volume,
                    file_id,
                    active,
                    root.status.as_str(),
                ],
            )?;
        }
    }
    Ok(root_ids)
}

fn upsert_classes(
    transaction: &Transaction<'_>,
    artifact_id: &str,
    classes: &[PluginInventoryDeclaredClassObservation],
    inventory_version: u32,
    normalization_version: u32,
) -> Result<()> {
    let existing = {
        let mut statement = transaction
            .prepare("SELECT id, class_key FROM plugin_inventory_class WHERE artifact_id = ?1")?;
        statement
            .query_map([artifact_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
    };
    let mut existing_by_key = BTreeMap::new();
    for (id, key) in existing {
        existing_by_key.insert(key, id);
    }
    let mut keep = BTreeSet::new();
    for class in classes {
        let encoded_sub_categories =
            serde_json::to_string(&class.sub_categories).map_err(|_| StorageError::Conflict)?;
        if encoded_sub_categories.len() > MAX_PLUGIN_INVENTORY_SUB_CATEGORIES_JSON_BYTES {
            return Err(StorageError::Conflict);
        }
        keep.insert(class.class_key.clone());
        if let Some(class_id) = existing_by_key.get(&class.class_key) {
            transaction.execute(
                "UPDATE plugin_inventory_class
                 SET format = 'vst3', display_name = ?1, vendor = ?2, version = ?3,
                     category = ?4, sub_categories_json = ?5, kind = ?6,
                     metadata_source = ?7, inventory_version = ?8,
                     normalization_version = ?9
                 WHERE id = ?10 AND artifact_id = ?11",
                params![
                    class.display_name,
                    class.vendor,
                    class.version,
                    &class.category,
                    &encoded_sub_categories,
                    class.kind.as_str(),
                    class.metadata_source.as_str(),
                    i64::from(inventory_version),
                    i64::from(normalization_version),
                    class_id,
                    artifact_id,
                ],
            )?;
        } else {
            transaction.execute(
                "INSERT INTO plugin_inventory_class
                 (id, artifact_id, format, class_key, display_name, vendor,
                  version, category, sub_categories_json, kind, metadata_source,
                  inventory_version, normalization_version)
                 VALUES (?1, ?2, 'vst3', ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    uuid::Uuid::now_v7().to_string(),
                    artifact_id,
                    &class.class_key,
                    class.display_name,
                    class.vendor,
                    class.version,
                    &class.category,
                    &encoded_sub_categories,
                    class.kind.as_str(),
                    class.metadata_source.as_str(),
                    i64::from(inventory_version),
                    i64::from(normalization_version),
                ],
            )?;
        }
    }
    for (key, class_id) in existing_by_key {
        if !keep.contains(&key) {
            transaction.execute(
                "DELETE FROM plugin_inventory_class WHERE id = ?1 AND artifact_id = ?2",
                params![class_id, artifact_id],
            )?;
        }
    }
    Ok(())
}

fn upsert_artifact(
    transaction: &Transaction<'_>,
    root_id: &str,
    artifact: &PluginInventoryArtifactObservation,
    generation: i64,
    inventory_version: u32,
    normalization_version: u32,
) -> Result<bool> {
    let (volume, file_id) = artifact.file_identity.canonical();
    let byte_size = i64::try_from(artifact.byte_size).map_err(|_| StorageError::Conflict)?;
    let existing: Option<(String, i64)> = transaction
        .query_row(
            "SELECT id, first_seen_generation
             FROM plugin_inventory_artifact
             WHERE root_id = ?1 AND identity_volume_serial = ?2
               AND identity_file_id = ?3",
            params![root_id, &volume, &file_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)),
        )
        .optional()?;
    if let Some((artifact_id, first_seen_generation)) = existing {
        transaction.execute(
            "UPDATE plugin_inventory_artifact
             SET format = ?1, artifact_kind = ?2, display_label = ?3,
                 relative_path = ?4, byte_size = ?5, modified_at_ns = ?6,
                 verification = ?7, metadata_status = ?8, presence = 'present',
                 last_seen_generation = ?9
             WHERE id = ?10",
            params![
                artifact.format.as_str(),
                artifact.artifact_kind.as_str(),
                &artifact.display_label,
                &artifact.relative_path,
                byte_size,
                artifact.modified_at_ns,
                artifact.verification.as_str(),
                artifact.metadata_status.as_str(),
                generation,
                &artifact_id,
            ],
        )?;
        if first_seen_generation > generation {
            return Err(StorageError::InvalidSchema);
        }
        upsert_classes(
            transaction,
            &artifact_id,
            &artifact.classes,
            inventory_version,
            normalization_version,
        )?;
        Ok(true)
    } else {
        let artifact_id = uuid::Uuid::now_v7().to_string();
        transaction.execute(
            "INSERT INTO plugin_inventory_artifact
             (id, root_id, format, artifact_kind, display_label, relative_path,
              identity_volume_serial, identity_file_id, byte_size, modified_at_ns,
              verification, metadata_status, presence,
              first_seen_generation, last_seen_generation)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
                     'present', ?13, ?13)",
            params![
                &artifact_id,
                root_id,
                artifact.format.as_str(),
                artifact.artifact_kind.as_str(),
                &artifact.display_label,
                &artifact.relative_path,
                &volume,
                &file_id,
                byte_size,
                artifact.modified_at_ns,
                artifact.verification.as_str(),
                artifact.metadata_status.as_str(),
                generation,
            ],
        )?;
        upsert_classes(
            transaction,
            &artifact_id,
            &artifact.classes,
            inventory_version,
            normalization_version,
        )?;
        Ok(false)
    }
}

struct RefreshRecord {
    id: String,
    generation: i64,
    outcome: PluginInventoryOutcome,
    reason: Option<PluginInventoryReasonCode>,
    started_at_ms: i64,
    completed_at_ms: i64,
    counts: PluginInventoryRefreshCounts,
    inventory_version: u32,
    normalization_version: u32,
}

impl RefreshRecord {
    fn budget_exceeded(&self) -> bool {
        self.reason
            .is_some_and(PluginInventoryReasonCode::is_budget_limit)
    }

    fn summary(&self) -> super::PluginInventoryRefreshSummary {
        super::PluginInventoryRefreshSummary {
            id: self.id.clone(),
            generation: self.generation,
            outcome: self.outcome,
            reason_code: self.reason,
            started_at_ms: self.started_at_ms,
            completed_at_ms: self.completed_at_ms,
            counts: self.counts,
            budget_exceeded: self.budget_exceeded(),
            inventory_version: self.inventory_version,
            normalization_version: self.normalization_version,
        }
    }

    fn insert(&self, connection: &Connection) -> Result<()> {
        if self.outcome.is_authoritative() != self.reason.is_none() {
            return Err(StorageError::Conflict);
        }
        let to_i64 = |value: u64| i64::try_from(value).map_err(|_| StorageError::Conflict);
        connection.execute(
            "INSERT INTO plugin_inventory_refresh
             (id, generation, outcome, reason_code, started_at_ms, completed_at_ms,
              roots_seen, roots_scanned, roots_missing, roots_deduplicated,
              visited_entries, candidate_artifacts, declared_classes,
              total_path_utf16, elapsed_ms, budget_exceeded,
              inventory_version, normalization_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13,
                     ?14, ?15, ?16, ?17, ?18)",
            params![
                &self.id,
                self.generation,
                self.outcome.as_str(),
                self.reason.map(PluginInventoryReasonCode::as_str),
                self.started_at_ms,
                self.completed_at_ms,
                to_i64(self.counts.roots_seen)?,
                to_i64(self.counts.roots_scanned)?,
                to_i64(self.counts.roots_missing)?,
                to_i64(self.counts.roots_deduplicated)?,
                to_i64(self.counts.visited_entries)?,
                to_i64(self.counts.candidate_artifacts)?,
                to_i64(self.counts.declared_classes)?,
                to_i64(self.counts.total_path_utf16)?,
                to_i64(self.counts.elapsed_ms)?,
                if self.budget_exceeded() { 1_i64 } else { 0_i64 },
                i64::from(self.inventory_version),
                i64::from(self.normalization_version),
            ],
        )?;
        Ok(())
    }
}

pub(super) fn read_state_generation(connection: &Connection) -> Result<i64> {
    let generation: Option<i64> = connection
        .query_row(
            "SELECT generation FROM plugin_inventory_state WHERE singleton = 1",
            [],
            |row| row.get(0),
        )
        .optional()?;
    let generation = generation.ok_or(StorageError::InvalidSchema)?;
    if generation < 0 {
        return Err(StorageError::InvalidSchema);
    }
    Ok(generation)
}

fn canonicalize_user_folder_path(path: &str) -> Result<String> {
    validate_user_folder_input_path(path)?;
    #[cfg(windows)]
    {
        let canonical = std::fs::canonicalize(path).map_err(|_| StorageError::Conflict)?;
        if !canonical.is_dir() {
            return Err(StorageError::Conflict);
        }
        let text = canonical.to_string_lossy().into_owned();
        if text.starts_with(r"\\?\UNC\") || text.starts_with(r"\\.\") {
            return Err(StorageError::Conflict);
        }
        let without_prefix = text.strip_prefix(r"\\?\").unwrap_or(&text);
        let mut normalized = without_prefix.trim_end_matches('\\').to_owned();
        if normalized.len() == 2 && normalized.ends_with(':') {
            normalized.push('\\');
        }
        normalize_drive_letter(&mut normalized);
        validate_device_local_root_path(&normalized)?;
        Ok(normalized)
    }
    #[cfg(not(windows))]
    {
        let mut canonical = path.to_owned();
        while canonical.len() > 3 && canonical.ends_with('\\') {
            canonical.pop();
        }
        if canonical.len() == 2 && canonical.ends_with(':') {
            canonical.push('\\');
        }
        normalize_drive_letter(&mut canonical);
        validate_device_local_root_path(&canonical)?;
        Ok(canonical)
    }
}

fn normalize_drive_letter(path: &mut String) {
    if let Some(first) = path.chars().next()
        && first.is_ascii_lowercase()
    {
        let uppercase = first.to_ascii_uppercase().to_string();
        path.replace_range(0..1, &uppercase);
    }
}

impl Database {
    /// Current committed inventory generation. Capturing this before a refresh
    /// gives the complete commit a stale-generation fence; clear/reset and
    /// user-folder removal advance it so late results cannot repopulate state.
    pub fn plugin_inventory_generation(&self) -> Result<i64> {
        read_state_generation(&self.connection)
    }

    /// Device-local configured user folders for the native refresh host. Paths
    /// are native-only and never serialized or returned to the renderer.
    pub fn plugin_inventory_user_folders(&self) -> Result<Vec<PluginInventoryUserFolder>> {
        let mut statement = self.connection.prepare(
            "SELECT id, path FROM plugin_inventory_root
             WHERE source_kind = 'user-folder'
             ORDER BY id
             LIMIT ?1",
        )?;
        let rows = statement
            .query_map([(MAX_PLUGIN_INVENTORY_ROOTS + 1) as i64], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.len() > MAX_PLUGIN_INVENTORY_ROOTS {
            return Err(StorageError::InvalidSchema);
        }
        let mut folders = Vec::with_capacity(rows.len());
        for (id, path) in rows {
            if !valid_opaque_id(&id) {
                return Err(StorageError::InvalidSchema);
            }
            validate_device_local_root_path(&path).map_err(|_| StorageError::InvalidSchema)?;
            folders.push(PluginInventoryUserFolder { id, path });
        }
        Ok(folders)
    }

    /// Add an optional user-managed plugin search folder. Configuration is
    /// device-local and survives clear/reset; the path is canonicalized before
    /// storage and never returned. The generation advances in the same
    /// transaction so cursors and late results started before this
    /// configuration change are fenced, while already-published inventory
    /// remains intact.
    pub fn add_plugin_inventory_user_folder(
        &mut self,
        path: &str,
    ) -> Result<super::PluginInventoryRootSummary> {
        let path = canonicalize_user_folder_path(path)?;
        let label =
            bounded_label_from_path(&path, PluginInventoryRootSourceKind::UserFolder.as_str());
        let id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            let count: i64 =
                transaction.query_row("SELECT COUNT(*) FROM plugin_inventory_root", [], |row| {
                    row.get(0)
                })?;
            if count >= MAX_PLUGIN_INVENTORY_ROOTS as i64 {
                return Err(StorageError::Conflict);
            }
            let duplicate: bool = transaction.query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM plugin_inventory_root
                    WHERE source_kind = 'user-folder' AND path = ?1
                 )",
                [&path],
                |row| row.get(0),
            )?;
            if duplicate {
                return Err(StorageError::Conflict);
            }
            transaction
                .execute(
                    "INSERT INTO plugin_inventory_root
                     (id, source_kind, path, display_label,
                      directory_volume_serial, directory_file_id,
                      active, last_outcome)
                     VALUES (?1, 'user-folder', ?2, ?3, NULL, NULL, 1, NULL)",
                    params![&id, &path, &label],
                )
                .map_err(|error| match error.sqlite_error_code() {
                    Some(rusqlite::ErrorCode::ConstraintViolation) => StorageError::Conflict,
                    _ => error.into(),
                })?;
            let generation = read_state_generation(transaction)?;
            let next = generation.checked_add(1).ok_or(StorageError::Conflict)?;
            let updated = transaction.execute(
                "UPDATE plugin_inventory_state SET generation = ?1 WHERE singleton = 1",
                [next],
            )?;
            if updated != 1 {
                return Err(StorageError::InvalidSchema);
            }
            Ok(super::PluginInventoryRootSummary {
                id,
                source_kind: PluginInventoryRootSourceKind::UserFolder,
                display_label: label,
                active: true,
                last_outcome: None,
            })
        })
    }

    /// Remove one configured user folder. Only its configuration and derived
    /// observations/classes are deleted; plugin files, other roots, refresh
    /// history, and saved data are preserved. The generation advances so
    /// cursors and late refreshes bound to the previous shape expire.
    pub fn remove_plugin_inventory_user_folder(&mut self, root_id: &str) -> Result<()> {
        if !valid_opaque_id(root_id) {
            return Err(StorageError::NotFound);
        }
        self.transaction(|transaction| {
            let source_kind: Option<String> = transaction
                .query_row(
                    "SELECT source_kind FROM plugin_inventory_root WHERE id = ?1",
                    [root_id],
                    |row| row.get(0),
                )
                .optional()?;
            let Some(source_kind) = source_kind else {
                return Err(StorageError::NotFound);
            };
            if source_kind != PluginInventoryRootSourceKind::UserFolder.as_str() {
                return Err(StorageError::Conflict);
            }
            transaction.execute("DELETE FROM plugin_inventory_root WHERE id = ?1", [root_id])?;
            let generation = read_state_generation(transaction)?;
            let next = generation.checked_add(1).ok_or(StorageError::Conflict)?;
            transaction.execute(
                "UPDATE plugin_inventory_state SET generation = ?1 WHERE singleton = 1",
                [next],
            )?;
            Ok(())
        })
    }

    /// Clear/reset app-owned inventory observations. Auto-discovered roots,
    /// artifacts, declared classes, and refresh history/outcomes are deleted;
    /// configured user-folder rows remain with their configuration but without
    /// derived identity/outcome observations. Plugin files, registry entries,
    /// and saved project data are untouched. The generation advances so stale
    /// cursors and late refreshes cannot resurrect cleared data.
    pub fn clear_plugin_inventory(&mut self) -> Result<()> {
        self.transaction(|transaction| {
            transaction.execute(
                "DELETE FROM plugin_inventory_root WHERE source_kind <> 'user-folder'",
                [],
            )?;
            transaction.execute("DELETE FROM plugin_inventory_artifact", [])?;
            transaction.execute("DELETE FROM plugin_inventory_refresh", [])?;
            transaction.execute(
                "UPDATE plugin_inventory_root
                 SET directory_volume_serial = NULL, directory_file_id = NULL,
                     active = 1, last_outcome = NULL
                 WHERE source_kind = 'user-folder'",
                [],
            )?;
            let generation = read_state_generation(transaction)?;
            let next = generation.checked_add(1).ok_or(StorageError::Conflict)?;
            transaction.execute(
                "UPDATE plugin_inventory_state SET generation = ?1 WHERE singleton = 1",
                [next],
            )?;
            Ok(())
        })
    }

    /// Complete-only inventory commit. Only an authoritative `complete` report
    /// writes roots/artifacts/classes, marks previous present artifacts of
    /// authoritatively scanned roots missing, records a refresh row, and
    /// advances the generation. Non-authoritative reports return `NotCommitted`
    /// without opening a write transaction or touching any database state.
    pub fn commit_plugin_inventory_refresh(
        &mut self,
        refresh: &PluginInventoryRefreshCommit,
    ) -> Result<PluginInventoryRefreshCommitResult> {
        validate_common_refresh(
            refresh.started_at_ms,
            refresh.completed_at_ms,
            &refresh.counts,
            refresh.inventory_version,
            refresh.normalization_version,
        )?;
        if refresh.expected_generation < 0 {
            return Err(StorageError::Conflict);
        }
        if !refresh.outcome.is_authoritative() {
            if refresh.reason.is_none()
                || !refresh.roots.is_empty()
                || !refresh.artifacts.is_empty()
            {
                return Err(StorageError::Conflict);
            }
            return Ok(PluginInventoryRefreshCommitResult::NotCommitted {
                outcome: refresh.outcome,
            });
        }
        if refresh.reason.is_some() {
            return Err(StorageError::Conflict);
        }
        validate_root_observations(&refresh.roots)?;
        validate_artifact_observations(&refresh.roots, &refresh.artifacts)?;
        let refresh_id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            let current_generation = read_state_generation(transaction)?;
            if current_generation != refresh.expected_generation {
                return Err(StorageError::Conflict);
            }
            let new_generation = current_generation
                .checked_add(1)
                .ok_or(StorageError::Conflict)?;
            let root_ids = reconcile_roots(transaction, &refresh.roots)?;
            let mut scanned_root_ids = BTreeSet::new();
            for (index, root) in refresh.roots.iter().enumerate() {
                if root.status == PluginInventoryRootStatus::Scanned {
                    scanned_root_ids.insert(root_ids[index].clone());
                } else if root.status == PluginInventoryRootStatus::Deduplicated {
                    // A deduplicated root is not independently authoritative:
                    // its old derived observations are superseded by the
                    // scanned root that now covers the same opened identity.
                    transaction.execute(
                        "DELETE FROM plugin_inventory_artifact WHERE root_id = ?1",
                        [&root_ids[index]],
                    )?;
                }
            }
            for artifact in &refresh.artifacts {
                upsert_artifact(
                    transaction,
                    &root_ids[artifact.root_index],
                    artifact,
                    new_generation,
                    refresh.inventory_version,
                    refresh.normalization_version,
                )?;
            }
            for root_id in scanned_root_ids {
                transaction.execute(
                    "UPDATE plugin_inventory_artifact
                     SET presence = 'missing'
                     WHERE root_id = ?1
                       AND presence = 'present'
                       AND last_seen_generation <> ?2",
                    params![root_id, new_generation],
                )?;
            }
            let record = RefreshRecord {
                id: refresh_id,
                generation: new_generation,
                outcome: PluginInventoryOutcome::Complete,
                reason: None,
                started_at_ms: refresh.started_at_ms,
                completed_at_ms: refresh.completed_at_ms,
                counts: refresh.counts,
                inventory_version: refresh.inventory_version,
                normalization_version: refresh.normalization_version,
            };
            record.insert(transaction)?;
            let updated = transaction.execute(
                "UPDATE plugin_inventory_state SET generation = ?1 WHERE singleton = 1",
                [new_generation],
            )?;
            if updated != 1 {
                return Err(StorageError::InvalidSchema);
            }
            Ok(PluginInventoryRefreshCommitResult::Committed(
                record.summary(),
            ))
        })
    }

    /// Record one fenced non-authoritative refresh outcome history row without
    /// touching committed inventory, presence, roots, classes, or generation.
    /// A stale expected generation is rejected so late replies are discarded.
    pub fn record_plugin_inventory_refresh_outcome(
        &mut self,
        outcome: &PluginInventoryOutcomeInput,
    ) -> Result<super::PluginInventoryRefreshSummary> {
        validate_common_refresh(
            outcome.started_at_ms,
            outcome.completed_at_ms,
            &outcome.counts,
            outcome.inventory_version,
            outcome.normalization_version,
        )?;
        if outcome.outcome.is_authoritative() || outcome.expected_generation < 0 {
            return Err(StorageError::Conflict);
        }
        let refresh_id = uuid::Uuid::now_v7().to_string();
        self.transaction(|transaction| {
            let current_generation = read_state_generation(transaction)?;
            if current_generation != outcome.expected_generation {
                return Err(StorageError::Conflict);
            }
            let record = RefreshRecord {
                id: refresh_id,
                generation: current_generation,
                outcome: outcome.outcome,
                reason: Some(outcome.reason),
                started_at_ms: outcome.started_at_ms,
                completed_at_ms: outcome.completed_at_ms,
                counts: outcome.counts,
                inventory_version: outcome.inventory_version,
                normalization_version: outcome.normalization_version,
            };
            record.insert(transaction)?;
            Ok(record.summary())
        })
    }
}
