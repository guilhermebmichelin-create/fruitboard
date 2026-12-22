//! Device-local Phase 7 export enumeration storage (issue #503).
//!
//! Rust is the sole writer. Export locators are boundary-owned relative
//! strings (native root ID plus relative locator), never renderer- or
//! absolute-path arguments. Export locations and presence are device-local;
//! no syncable media path projection is defined here.

use super::{Database, Result, StorageError};
use fruitboard_media_enumeration::{
    ExportLocator, validate_display_filename, validate_locator_key_v1, validate_relative_locator,
};
use rusqlite::{OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize, Serializer};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

fn serialize_i64_string<S>(value: &i64, serializer: S) -> std::result::Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(&value.to_string())
}

/// Opaque, path-free source fingerprint used by association confirmation and
/// replacement re-confirmation. It binds the stored Windows source identity,
/// byte size, and nanosecond modification time without exposing any of them.
pub(crate) fn source_fingerprint(
    identity_volume_serial: &str,
    identity_file_id: &str,
    byte_size: i64,
    modified_at_ns: i64,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"fruitboard-export-source-fingerprint-v1\n");
    hasher.update(identity_volume_serial.as_bytes());
    hasher.update(b"\n");
    hasher.update(identity_file_id.as_bytes());
    hasher.update(b"\n");
    hasher.update(byte_size.to_string().as_bytes());
    hasher.update(b"\n");
    hasher.update(modified_at_ns.to_string().as_bytes());
    let digest = hasher.finalize();
    let mut output = String::with_capacity(64);
    for byte in digest {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

pub const MAX_EXPORT_PAGE_SIZE: usize = 100;
pub const MAX_EXPORT_OBSERVATIONS_PER_APPLY: usize = 10_000;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_CURSOR_BYTES: usize = 256;
const MAX_CURSOR_OFFSET: usize = 1_000_000;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Wav,
    Mp3,
    Flac,
}

impl ExportFormat {
    pub(crate) fn parse(value: &str) -> Result<Self> {
        match value {
            "wav" => Ok(Self::Wav),
            "mp3" => Ok(Self::Mp3),
            "flac" => Ok(Self::Flac),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wav => "wav",
            Self::Mp3 => "mp3",
            Self::Flac => "flac",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportPresence {
    Present,
    Missing,
    Offline,
    PermissionDenied,
}

impl ExportPresence {
    pub(crate) fn parse(value: &str) -> Result<Self> {
        match value {
            "present" => Ok(Self::Present),
            "missing" => Ok(Self::Missing),
            "offline" => Ok(Self::Offline),
            "permission_denied" => Ok(Self::PermissionDenied),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Present => "present",
            Self::Missing => "missing",
            Self::Offline => "offline",
            Self::PermissionDenied => "permission_denied",
        }
    }
}

/// Fixed content-read gate for a stored export location. This slice never
/// reads audio content: the A1 media-read grant is not implemented here, and
/// A4 refuses ambiguous hardlink candidates even before that grant exists.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportContentReadPolicy {
    RefusedNotPresent,
    RefusedAmbiguousHardlink,
    RefusedMediaReadGrantRequired,
}

impl ExportContentReadPolicy {
    fn for_location(presence: ExportPresence, ambiguous_hardlink: bool) -> Self {
        if presence != ExportPresence::Present {
            Self::RefusedNotPresent
        } else if ambiguous_hardlink {
            Self::RefusedAmbiguousHardlink
        } else {
            Self::RefusedMediaReadGrantRequired
        }
    }
}

/// One validated metadata observation to persist. This type carries a private
/// locator and source identity and deliberately has no `Debug`, `Serialize`,
/// or `Deserialize`.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportObservation {
    pub locator: String,
    pub locator_key: String,
    pub display_filename: String,
    pub format: ExportFormat,
    pub byte_size: u64,
    pub modified_at_ns: i64,
    pub identity_volume_serial: String,
    pub identity_file_id: String,
    pub hardlink_count: Option<u32>,
    pub ambiguous_hardlink: bool,
}

impl ExportObservation {
    fn byte_size_i64(&self) -> Result<i64> {
        i64::try_from(self.byte_size).map_err(|_| StorageError::Conflict)
    }

    fn hardlink_count_i64(&self) -> Result<Option<i64>> {
        match self.hardlink_count {
            None => Ok(None),
            Some(0) => Err(StorageError::Conflict),
            Some(count) => Ok(Some(i64::from(count))),
        }
    }
}

/// Path-free, bounded display summary for a stored export candidate. Locators,
/// absolute paths, and source identities are intentionally absent.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportCandidateSummary {
    pub location_id: String,
    pub exported_audio_id: String,
    pub display_filename: String,
    pub format: ExportFormat,
    pub byte_size: u64,
    #[serde(serialize_with = "serialize_i64_string")]
    pub modified_at_ns: i64,
    pub presence: ExportPresence,
    pub ambiguous_hardlink: bool,
    pub content_read_policy: ExportContentReadPolicy,
    pub last_seen_at_ms: Option<i64>,
    /// Opaque path-free identity/size/mtime fingerprint for explicit manual
    /// association and replacement re-confirmation requests.
    pub fingerprint: String,
}

/// One bounded page of export candidates for a root. The cursor is opaque and
/// contains no locator or filename.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportCandidatePage {
    pub items: Vec<ExportCandidateSummary>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

/// Counts returned by one authoritative export enumeration application.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportApplySummary {
    pub created: usize,
    pub updated: usize,
    pub replaced: usize,
    pub restored: usize,
    pub missing_marked: usize,
}

/// Root freshness fence captured before an export enumeration traversal
/// (issue #508). The storage transaction revalidates enabled/mode plus
/// this generation/configuration revision, so a run that started before
/// a root disable, removal, re-enable, or configuration change is stale
/// and writes nothing. Carries no path or locator data.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExportEnumerationFence {
    pub generation: i64,
    pub configuration_revision: i64,
}

/// Root-level enumeration outcomes that record *why* exports could not be
/// checked (issue #508). These outcomes never claim absence: they stamp
/// `offline`/`permission_denied` presence only, and partial, cancelled,
/// or otherwise non-authoritative outcomes stamp nothing at all.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExportUnavailableOutcome {
    Offline,
    PermissionDenied,
}

impl ExportUnavailableOutcome {
    fn target_presence(self) -> ExportPresence {
        match self {
            Self::Offline => ExportPresence::Offline,
            Self::PermissionDenied => ExportPresence::PermissionDenied,
        }
    }
}

/// Counts returned by one unavailable-outcome presence stamp.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportUnavailableSummary {
    pub stamped: usize,
}

fn valid_identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn canonical_u64(value: &str) -> bool {
    !value.is_empty()
        && (value == "0" || !value.starts_with('0'))
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u64>().is_ok()
}

fn canonical_u128(value: &str) -> bool {
    !value.is_empty()
        && (value == "0" || !value.starts_with('0'))
        && value.bytes().all(|byte| byte.is_ascii_digit())
        && value.parse::<u128>().is_ok()
}

fn validate_observation(observation: &ExportObservation) -> Result<()> {
    let locator_format =
        validate_relative_locator(&observation.locator).map_err(|_| StorageError::Conflict)?;
    if locator_format.as_str() != observation.format.as_str() {
        return Err(StorageError::Conflict);
    }
    let locator = fruitboard_media_enumeration::ExportLocator::parse(&observation.locator)
        .map_err(|_| StorageError::Conflict)?;
    if locator.filename() != observation.display_filename {
        return Err(StorageError::Conflict);
    }
    validate_display_filename(&observation.display_filename).map_err(|_| StorageError::Conflict)?;
    if observation.display_filename.len() > 1024 {
        return Err(StorageError::Conflict);
    }
    if !validate_locator_key_v1(&observation.locator_key) {
        return Err(StorageError::Conflict);
    }
    if !canonical_u64(&observation.identity_volume_serial)
        || !canonical_u128(&observation.identity_file_id)
    {
        return Err(StorageError::Conflict);
    }
    if observation.byte_size_i64().is_err() {
        return Err(StorageError::Conflict);
    }
    if let Some(count) = observation.hardlink_count
        && count == 0
    {
        return Err(StorageError::Conflict);
    }
    if observation.ambiguous_hardlink != (observation.hardlink_count != Some(1)) {
        return Err(StorageError::Conflict);
    }
    Ok(())
}

struct StoredExportRow<'a> {
    location_id: &'a str,
    exported_audio_id: &'a str,
    locator: &'a str,
    locator_key: &'a str,
    display_filename: &'a str,
    format: &'a str,
    location_byte_size: i64,
    audio_byte_size: i64,
    location_modified_at_ns: i64,
    audio_modified_at_ns: i64,
    identity_volume_serial: &'a str,
    identity_file_id: &'a str,
    hardlink_count: Option<i64>,
    ambiguous_hardlink: i64,
    presence: &'a str,
    last_seen_at_ms: Option<i64>,
}

fn validate_stored_export_row(row: &StoredExportRow<'_>) -> Result<()> {
    if !valid_identifier(row.location_id)
        || !valid_identifier(row.exported_audio_id)
        || row.location_byte_size < 0
        || row.location_byte_size != row.audio_byte_size
        || row.location_modified_at_ns != row.audio_modified_at_ns
        || !validate_locator_key_v1(row.locator_key)
        || !canonical_u64(row.identity_volume_serial)
        || !canonical_u128(row.identity_file_id)
        || row.last_seen_at_ms.is_some_and(|value| value <= 0)
    {
        return Err(StorageError::InvalidSchema);
    }
    let locator = ExportLocator::parse(row.locator).map_err(|_| StorageError::InvalidSchema)?;
    validate_display_filename(row.display_filename).map_err(|_| StorageError::InvalidSchema)?;
    if locator.filename() != row.display_filename || locator.format().as_str() != row.format {
        return Err(StorageError::InvalidSchema);
    }
    ExportFormat::parse(row.format)?;
    ExportPresence::parse(row.presence)?;
    if row.ambiguous_hardlink != 0 && row.ambiguous_hardlink != 1 {
        return Err(StorageError::InvalidSchema);
    }
    let hardlink_count = match row.hardlink_count {
        None => None,
        Some(0) => return Err(StorageError::InvalidSchema),
        Some(count) => Some(count),
    };
    if (row.ambiguous_hardlink == 1) != (hardlink_count != Some(1)) {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

fn insert_exported_audio(
    transaction: &Transaction<'_>,
    audio_id: &str,
    observation: &ExportObservation,
    now_ms: i64,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO exported_audio
         (id, display_filename, format, byte_size, modified_at_ns,
          duration_ms, sample_rate_hz, channels, content_hash,
          created_at_ms, updated_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, NULL, NULL, NULL, NULL, ?6, ?6)",
        params![
            audio_id,
            &observation.display_filename,
            observation.format.as_str(),
            observation.byte_size_i64()?,
            observation.modified_at_ns,
            now_ms,
        ],
    )?;
    Ok(())
}

fn insert_export_location(
    transaction: &Transaction<'_>,
    location_id: &str,
    exported_audio_id: &str,
    root_id: &str,
    observation: &ExportObservation,
    enumeration_id: &str,
    now_ms: i64,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO export_location
         (id, exported_audio_id, scan_root_id, detached_scan_root_id,
          locator, locator_key, byte_size, modified_at_ns,
          identity_volume_serial, identity_file_id,
          hardlink_count, ambiguous_hardlink, presence,
          last_seen_enumeration_id, last_seen_at_ms, retired_at_ms,
          created_at_ms, updated_at_ms, presence_since_at_ms)
         VALUES (?1, ?2, ?3, NULL, ?4, ?5, ?6, ?7, ?8, ?9,
                 ?10, ?11, 'present', ?12, ?13, NULL, ?13, ?13, ?13)",
        params![
            location_id,
            exported_audio_id,
            root_id,
            &observation.locator,
            &observation.locator_key,
            observation.byte_size_i64()?,
            observation.modified_at_ns,
            &observation.identity_volume_serial,
            &observation.identity_file_id,
            observation.hardlink_count_i64()?,
            if observation.ambiguous_hardlink { 1 } else { 0 },
            enumeration_id,
            now_ms,
        ],
    )?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn insert_export_replacement(
    transaction: &Transaction<'_>,
    previous_exported_audio_id: &str,
    replacement_exported_audio_id: &str,
    previous_location_id: &str,
    replacement_location_id: &str,
    previous_fingerprint: &str,
    replacement_fingerprint: &str,
    identity_changed: bool,
    detected_at_ms: i64,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO export_replacement
         (id, previous_exported_audio_id, replacement_exported_audio_id,
          previous_location_id, replacement_location_id,
          previous_fingerprint, replacement_fingerprint,
          identity_changed, detected_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            uuid::Uuid::now_v7().to_string(),
            previous_exported_audio_id,
            replacement_exported_audio_id,
            previous_location_id,
            replacement_location_id,
            previous_fingerprint,
            replacement_fingerprint,
            if identity_changed { 1 } else { 0 },
            detected_at_ms,
        ],
    )?;
    Ok(())
}

fn decode_cursor(root_id: &str, cursor: &str) -> Result<usize> {
    if cursor.is_empty() || cursor.len() > MAX_CURSOR_BYTES {
        return Err(StorageError::InvalidCursor);
    }
    let Some(rest) = cursor.strip_prefix("v1:") else {
        return Err(StorageError::InvalidCursor);
    };
    let Some((cursor_root, offset_text)) = rest.split_once(':') else {
        return Err(StorageError::InvalidCursor);
    };
    if cursor_root != root_id
        || offset_text.is_empty()
        || offset_text.len() > 7
        || !offset_text.bytes().all(|byte| byte.is_ascii_digit())
        || (offset_text.len() > 1 && offset_text.starts_with('0'))
    {
        return Err(StorageError::InvalidCursor);
    }
    let offset = offset_text
        .parse::<usize>()
        .map_err(|_| StorageError::InvalidCursor)?;
    if offset > MAX_CURSOR_OFFSET {
        return Err(StorageError::InvalidCursor);
    }
    Ok(offset)
}

fn encode_next_cursor(
    root_id: &str,
    offset: usize,
    page_len: usize,
    has_more: bool,
) -> Result<Option<String>> {
    if !has_more {
        return Ok(None);
    }
    let next_offset = offset
        .checked_add(page_len)
        .ok_or(StorageError::InvalidCursor)?;
    if next_offset > MAX_CURSOR_OFFSET {
        return Err(StorageError::InvalidCursor);
    }
    Ok(Some(format!("v1:{root_id}:{next_offset}")))
}

pub(crate) fn detach_export_locations_for_root_tx(
    transaction: &Transaction<'_>,
    root_id: &str,
    now_ms: i64,
) -> Result<()> {
    transaction.execute(
        "UPDATE export_location
         SET scan_root_id = NULL, detached_scan_root_id = ?1,
             updated_at_ms = ?2
         WHERE scan_root_id = ?1",
        params![root_id, now_ms],
    )?;
    Ok(())
}

impl Database {
    /// Apply one authoritative, complete metadata-only export enumeration for
    /// an enabled local NTFS root. Partial/denied/offline/cancelled results are
    /// never passed here; callers must check the enumeration outcome first.
    ///
    /// Observed candidates are inserted/updated as `present`; a changed
    /// identity/fingerprint at the same active locator retires the old location
    /// and asset rows (never deleting history) and inserts a new active row.
    /// Unseen active locations for this root become reversible `missing`.
    /// Nothing is deleted and no audio file is touched.
    pub fn apply_export_enumeration(
        &mut self,
        root_id: &str,
        observations: &[ExportObservation],
        now_ms: i64,
    ) -> Result<ExportApplySummary> {
        self.apply_export_enumeration_inner(root_id, observations, now_ms, None)
    }

    /// Fenced variant for the enumeration service (issue #508): the caller
    /// captures the root generation/configuration revision before traversal
    /// and the transaction revalidates them, so a stale run that started
    /// before a root disable/removal/re-enable or configuration change
    /// writes nothing.
    pub fn apply_export_enumeration_fenced(
        &mut self,
        root_id: &str,
        observations: &[ExportObservation],
        now_ms: i64,
        fence: ExportEnumerationFence,
    ) -> Result<ExportApplySummary> {
        self.apply_export_enumeration_inner(root_id, observations, now_ms, Some(fence))
    }

    fn apply_export_enumeration_inner(
        &mut self,
        root_id: &str,
        observations: &[ExportObservation],
        now_ms: i64,
        fence: Option<ExportEnumerationFence>,
    ) -> Result<ExportApplySummary> {
        if !valid_identifier(root_id)
            || observations.len() > MAX_EXPORT_OBSERVATIONS_PER_APPLY
            || now_ms <= 0
        {
            return Err(StorageError::Conflict);
        }
        let mut seen_keys = BTreeSet::new();
        let mut seen_locators = BTreeSet::new();
        for observation in observations {
            validate_observation(observation)?;
            if !seen_keys.insert(observation.locator_key.as_str())
                || !seen_locators.insert(observation.locator.as_str())
            {
                return Err(StorageError::Conflict);
            }
        }
        let enumeration_id = format!("export-enum-{}", uuid::Uuid::now_v7());
        self.transaction(|transaction| {
            let root = transaction
                .query_row(
                    "SELECT enabled, mode, generation, configuration_revision
                     FROM scan_root WHERE id = ?1",
                    [root_id],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    },
                )
                .optional()?
                .ok_or(StorageError::NotFound)?;
            if root.0 != 1 || root.1 != "local_ntfs" {
                return Err(StorageError::Conflict);
            }
            if let Some(fence) = fence
                && (root.2 != fence.generation || root.3 != fence.configuration_revision)
            {
                return Err(StorageError::Conflict);
            }
            let mut summary = ExportApplySummary::default();
            for observation in observations {
                let existing = transaction
                    .query_row(
                        "SELECT id, exported_audio_id, byte_size, modified_at_ns,
                                identity_volume_serial, identity_file_id, presence
                         FROM export_location
                         WHERE scan_root_id = ?1
                           AND locator_key = ?2 COLLATE BINARY
                           AND retired_at_ms IS NULL",
                        params![root_id, &observation.locator_key],
                        |row| {
                            Ok((
                                row.get::<_, String>(0)?,
                                row.get::<_, String>(1)?,
                                row.get::<_, i64>(2)?,
                                row.get::<_, i64>(3)?,
                                row.get::<_, String>(4)?,
                                row.get::<_, String>(5)?,
                                row.get::<_, String>(6)?,
                            ))
                        },
                    )
                    .optional()?;
                match existing {
                    Some((
                        location_id,
                        exported_audio_id,
                        old_size,
                        old_modified,
                        old_volume,
                        old_file_id,
                        old_presence,
                    )) => {
                        if !valid_identifier(&location_id)
                            || !valid_identifier(&exported_audio_id)
                            || old_size < 0
                            || !canonical_u64(&old_volume)
                            || !canonical_u128(&old_file_id)
                        {
                            return Err(StorageError::InvalidSchema);
                        }
                        let old_presence = ExportPresence::parse(&old_presence)?;
                        let same_fingerprint = old_size == observation.byte_size_i64()?
                            && old_modified == observation.modified_at_ns
                            && old_volume == observation.identity_volume_serial
                            && old_file_id == observation.identity_file_id;
                        if same_fingerprint {
                            transaction.execute(
                                "UPDATE export_location
                                 SET locator = ?1, byte_size = ?2, modified_at_ns = ?3,
                                     hardlink_count = ?4, ambiguous_hardlink = ?5,
                                     presence = 'present',
                                     presence_since_at_ms = CASE
                                         WHEN presence = 'present'
                                         THEN presence_since_at_ms
                                         ELSE ?7
                                     END,
                                     last_seen_enumeration_id = ?6,
                                     last_seen_at_ms = ?7, updated_at_ms = ?7
                                 WHERE id = ?8",
                                params![
                                    &observation.locator,
                                    observation.byte_size_i64()?,
                                    observation.modified_at_ns,
                                    observation.hardlink_count_i64()?,
                                    if observation.ambiguous_hardlink { 1 } else { 0 },
                                    &enumeration_id,
                                    now_ms,
                                    &location_id,
                                ],
                            )?;
                            transaction.execute(
                                "UPDATE exported_audio
                                 SET display_filename = ?1, format = ?2,
                                     byte_size = ?3, modified_at_ns = ?4,
                                     updated_at_ms = ?5
                                 WHERE id = ?6",
                                params![
                                    &observation.display_filename,
                                    observation.format.as_str(),
                                    observation.byte_size_i64()?,
                                    observation.modified_at_ns,
                                    now_ms,
                                    &exported_audio_id,
                                ],
                            )?;
                            summary.updated += 1;
                            if old_presence != ExportPresence::Present {
                                summary.restored += 1;
                            }
                        } else {
                            let previous_fingerprint = source_fingerprint(
                                &old_volume,
                                &old_file_id,
                                old_size,
                                old_modified,
                            );
                            let replacement_fingerprint = source_fingerprint(
                                &observation.identity_volume_serial,
                                &observation.identity_file_id,
                                observation.byte_size_i64()?,
                                observation.modified_at_ns,
                            );
                            let identity_changed = old_volume != observation.identity_volume_serial
                                || old_file_id != observation.identity_file_id;
                            transaction.execute(
                                "UPDATE export_location
                                 SET retired_at_ms = ?1, updated_at_ms = ?1
                                 WHERE id = ?2",
                                params![now_ms, &location_id],
                            )?;
                            let audio_id = uuid::Uuid::now_v7().to_string();
                            insert_exported_audio(transaction, &audio_id, observation, now_ms)?;
                            let new_location_id = uuid::Uuid::now_v7().to_string();
                            insert_export_location(
                                transaction,
                                &new_location_id,
                                &audio_id,
                                root_id,
                                observation,
                                &enumeration_id,
                                now_ms,
                            )?;
                            insert_export_replacement(
                                transaction,
                                &exported_audio_id,
                                &audio_id,
                                &location_id,
                                &new_location_id,
                                &previous_fingerprint,
                                &replacement_fingerprint,
                                identity_changed,
                                now_ms,
                            )?;
                            summary.replaced += 1;
                        }
                    }
                    None => {
                        let audio_id = uuid::Uuid::now_v7().to_string();
                        insert_exported_audio(transaction, &audio_id, observation, now_ms)?;
                        let location_id = uuid::Uuid::now_v7().to_string();
                        insert_export_location(
                            transaction,
                            &location_id,
                            &audio_id,
                            root_id,
                            observation,
                            &enumeration_id,
                            now_ms,
                        )?;
                        summary.created += 1;
                    }
                }
            }
            summary.missing_marked = transaction.execute(
                "UPDATE export_location
                 SET presence = 'missing',
                     presence_since_at_ms = ?1, updated_at_ms = ?1
                 WHERE scan_root_id = ?2
                   AND retired_at_ms IS NULL
                   AND presence IN ('present', 'offline', 'permission_denied')
                   AND (
                       last_seen_enumeration_id IS NULL
                       OR last_seen_enumeration_id <> ?3
                   )",
                params![now_ms, root_id, &enumeration_id],
            )?;
            Ok(summary)
        })
    }

    /// Stamp `offline`/`permission_denied` presence from a root-level
    /// enumeration outcome (issue #508). This records *why* exports could
    /// not be checked; it never claims absence, so `missing` rows (stronger
    /// prior knowledge from a completed enumeration), retired rows, and
    /// detached rows are untouched, and no association or decision row is
    /// ever modified here. Only `present` rows and rows carrying the other
    /// unavailable reason change state. The fenced root revalidation is
    /// identical to the enumeration apply: stale runs write nothing.
    pub fn apply_export_unavailable_outcome(
        &mut self,
        root_id: &str,
        outcome: ExportUnavailableOutcome,
        now_ms: i64,
        fence: ExportEnumerationFence,
    ) -> Result<ExportUnavailableSummary> {
        if !valid_identifier(root_id) || now_ms <= 0 {
            return Err(StorageError::Conflict);
        }
        let target = outcome.target_presence();
        self.transaction(|transaction| {
            let root = transaction
                .query_row(
                    "SELECT enabled, mode, generation, configuration_revision
                     FROM scan_root WHERE id = ?1",
                    [root_id],
                    |row| {
                        Ok((
                            row.get::<_, i64>(0)?,
                            row.get::<_, String>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                        ))
                    },
                )
                .optional()?
                .ok_or(StorageError::NotFound)?;
            if root.0 != 1
                || root.1 != "local_ntfs"
                || root.2 != fence.generation
                || root.3 != fence.configuration_revision
            {
                return Err(StorageError::Conflict);
            }
            let stamped = transaction.execute(
                "UPDATE export_location
                 SET presence = ?1,
                     presence_since_at_ms = ?2, updated_at_ms = ?2
                 WHERE scan_root_id = ?3
                   AND retired_at_ms IS NULL
                   AND (
                       presence = 'present'
                       OR (
                           presence IN ('offline', 'permission_denied')
                           AND presence <> ?1
                       )
                   )",
                params![target.as_str(), now_ms, root_id],
            )?;
            Ok(ExportUnavailableSummary { stamped })
        })
    }

    /// Bounded, root-scoped, path-free export candidate page for a future typed
    /// IPC adapter. The cursor carries only the opaque root ID and offset.
    pub fn list_export_candidates(
        &self,
        root_id: &str,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ExportCandidatePage> {
        if !valid_identifier(root_id) || page_size == 0 || page_size > MAX_EXPORT_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        let root = self
            .connection
            .query_row(
                "SELECT enabled, mode FROM scan_root WHERE id = ?1",
                [root_id],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()?
            .ok_or(StorageError::NotFound)?;
        if root.0 != 1 || root.1 != "local_ntfs" {
            return Err(StorageError::Conflict);
        }
        let offset = match cursor {
            Some(value) => decode_cursor(root_id, value)?,
            None => 0,
        };
        let mut statement = self.connection.prepare(
            "SELECT el.id, el.exported_audio_id, ea.display_filename, ea.format,
                    ea.byte_size, ea.modified_at_ns, el.presence, el.ambiguous_hardlink,
                    el.last_seen_at_ms, el.locator, el.locator_key, el.byte_size, el.modified_at_ns,
                    el.identity_volume_serial, el.identity_file_id, el.hardlink_count
             FROM export_location AS el
             JOIN exported_audio AS ea ON ea.id = el.exported_audio_id
             WHERE el.scan_root_id = ?1 AND el.retired_at_ms IS NULL
             ORDER BY el.locator_key COLLATE BINARY, el.id
             LIMIT ?2 OFFSET ?3",
        )?;
        let fetch_limit = (page_size + 1) as i64;
        let rows = statement
            .query_map(params![root_id, fetch_limit, offset as i64], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, Option<i64>>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, i64>(11)?,
                    row.get::<_, i64>(12)?,
                    row.get::<_, String>(13)?,
                    row.get::<_, String>(14)?,
                    row.get::<_, Option<i64>>(15)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = rows.len() > page_size;
        let mut items = Vec::with_capacity(rows.len().min(page_size));
        for row in rows.into_iter().take(page_size) {
            let (
                location_id,
                exported_audio_id,
                display_filename,
                format_text,
                audio_byte_size,
                audio_modified_at_ns,
                presence_text,
                ambiguous,
                last_seen_at_ms,
                locator,
                locator_key,
                location_byte_size,
                location_modified_at_ns,
                identity_volume_serial,
                identity_file_id,
                hardlink_count,
            ) = row;
            validate_stored_export_row(&StoredExportRow {
                location_id: &location_id,
                exported_audio_id: &exported_audio_id,
                locator: &locator,
                locator_key: &locator_key,
                display_filename: &display_filename,
                format: &format_text,
                location_byte_size,
                audio_byte_size,
                location_modified_at_ns,
                audio_modified_at_ns,
                identity_volume_serial: &identity_volume_serial,
                identity_file_id: &identity_file_id,
                hardlink_count,
                ambiguous_hardlink: ambiguous,
                presence: &presence_text,
                last_seen_at_ms,
            })?;
            let format = ExportFormat::parse(&format_text)?;
            let presence = ExportPresence::parse(&presence_text)?;
            let ambiguous_hardlink = ambiguous == 1;
            let byte_size =
                u64::try_from(audio_byte_size).map_err(|_| StorageError::InvalidSchema)?;
            let fingerprint = source_fingerprint(
                &identity_volume_serial,
                &identity_file_id,
                audio_byte_size,
                audio_modified_at_ns,
            );
            items.push(ExportCandidateSummary {
                location_id,
                exported_audio_id,
                display_filename,
                format,
                byte_size,
                modified_at_ns: audio_modified_at_ns,
                presence,
                ambiguous_hardlink,
                content_read_policy: ExportContentReadPolicy::for_location(
                    presence,
                    ambiguous_hardlink,
                ),
                last_seen_at_ms,
                fingerprint,
            });
        }
        let next_cursor = encode_next_cursor(root_id, offset, items.len(), has_more)?;
        Ok(ExportCandidatePage {
            items,
            next_cursor,
            has_more,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrations::{MIGRATIONS, Migration};
    use std::fs;
    use std::path::{Path, PathBuf};

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            let directory =
                std::env::temp_dir().join(format!("fruitboard-exports-{}", uuid::Uuid::now_v7()));
            fs::create_dir(&directory).unwrap();
            Self(directory)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn database(&self) -> PathBuf {
            self.0.join("storage/fruitboard.db")
        }
    }
    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn v1_key(locator: &str) -> String {
        let mut encoded = String::from("v1:");
        for (index, component) in locator.split('\\').enumerate() {
            if index > 0 {
                encoded.push('/');
            }
            encoded.push_str("i:");
            for byte in component.as_bytes() {
                if matches!(byte, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~')
                {
                    encoded.push(*byte as char);
                } else {
                    encoded.push_str(&format!("%{byte:02X}"));
                }
            }
        }
        encoded
    }

    fn observation(
        locator: &str,
        size: u64,
        modified_at_ns: i64,
        file_id: &str,
    ) -> ExportObservation {
        let display_filename = locator.rsplit('\\').next().unwrap().to_owned();
        let extension = display_filename
            .rsplit_once('.')
            .map(|(_, extension)| extension)
            .unwrap_or_default();
        let format = match extension.to_ascii_lowercase().as_str() {
            "wav" => ExportFormat::Wav,
            "mp3" => ExportFormat::Mp3,
            "flac" => ExportFormat::Flac,
            _ => ExportFormat::Wav,
        };
        ExportObservation {
            locator: locator.to_owned(),
            locator_key: v1_key(locator),
            display_filename,
            format,
            byte_size: size,
            modified_at_ns,
            identity_volume_serial: "7".to_owned(),
            identity_file_id: file_id.to_owned(),
            hardlink_count: Some(1),
            ambiguous_hardlink: false,
        }
    }

    fn test_database() -> (TestDirectory, Database, crate::ScanRoot) {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        (directory, database, root)
    }

    #[test]
    fn content_read_gate_refuses_ambiguous_and_absent_media_grant() {
        assert_eq!(
            ExportContentReadPolicy::for_location(ExportPresence::Present, true),
            ExportContentReadPolicy::RefusedAmbiguousHardlink
        );
        assert_eq!(
            ExportContentReadPolicy::for_location(ExportPresence::Present, false),
            ExportContentReadPolicy::RefusedMediaReadGrantRequired
        );
        assert_eq!(
            ExportContentReadPolicy::for_location(ExportPresence::Missing, false),
            ExportContentReadPolicy::RefusedNotPresent
        );
    }

    #[test]
    fn apply_persists_candidates_pages_bounded_and_marks_missing_reversibly() {
        let (_directory, mut database, root) = test_database();
        let mut silent = observation("a.wav", 10, 100, "1");
        silent.hardlink_count = Some(1);
        silent.ambiguous_hardlink = false;
        let mut alias = observation("sub\\b.mp3", 20, 200, "2");
        alias.hardlink_count = Some(2);
        alias.ambiguous_hardlink = true;
        let mut unknown = observation("c.flac", 30, 300, "3");
        unknown.hardlink_count = None;
        unknown.ambiguous_hardlink = true;
        let summary = database
            .apply_export_enumeration(
                &root.id,
                &[silent.clone(), alias.clone(), unknown.clone()],
                1_000,
            )
            .unwrap();
        assert_eq!(
            summary,
            ExportApplySummary {
                created: 3,
                updated: 0,
                replaced: 0,
                restored: 0,
                missing_marked: 0,
            }
        );

        let first = database.list_export_candidates(&root.id, 2, None).unwrap();
        assert_eq!(first.items.len(), 2);
        assert!(first.has_more);
        let cursor = first.next_cursor.clone().expect("next cursor");
        assert!(cursor.starts_with(&format!("v1:{}:", root.id)));
        let serialized = serde_json::to_string(&first).unwrap();
        assert!(!serialized.contains("a.wav") || serialized.contains("\"displayFilename\""));
        assert!(!serialized.contains("locator"));
        assert!(!serialized.contains("C:\\\\Music"));
        assert!(!serialized.contains("volumeSerial"));
        let second = database
            .list_export_candidates(&root.id, 2, Some(&cursor))
            .unwrap();
        assert_eq!(second.items.len(), 1);
        assert!(!second.has_more);
        assert!(second.next_cursor.is_none());

        let all = [first.items.clone(), second.items.clone()].concat();
        let a = all
            .iter()
            .find(|item| item.display_filename == "a.wav")
            .unwrap();
        assert_eq!(a.presence, ExportPresence::Present);
        assert!(!a.ambiguous_hardlink);
        assert_eq!(
            a.content_read_policy,
            ExportContentReadPolicy::RefusedMediaReadGrantRequired
        );
        let b = all
            .iter()
            .find(|item| item.display_filename == "b.mp3")
            .unwrap();
        assert!(b.ambiguous_hardlink);
        assert_eq!(
            b.content_read_policy,
            ExportContentReadPolicy::RefusedAmbiguousHardlink
        );
        let c = all
            .iter()
            .find(|item| item.display_filename == "c.flac")
            .unwrap();
        assert!(c.ambiguous_hardlink);
        assert_eq!(
            c.content_read_policy,
            ExportContentReadPolicy::RefusedAmbiguousHardlink
        );

        // An authoritative empty/different enumeration marks unseen rows
        // missing but never deletes them.
        let summary = database
            .apply_export_enumeration(&root.id, &[silent.clone()], 2_000)
            .unwrap();
        assert_eq!(summary.updated, 1);
        assert_eq!(summary.missing_marked, 2);
        let page = database
            .list_export_candidates(&root.id, 100, None)
            .unwrap();
        assert_eq!(page.items.len(), 3);
        assert_eq!(
            page.items
                .iter()
                .filter(|item| item.presence == ExportPresence::Missing)
                .count(),
            2
        );
        assert!(
            page.items
                .iter()
                .filter(|item| item.presence == ExportPresence::Missing)
                .all(|item| item.content_read_policy == ExportContentReadPolicy::RefusedNotPresent)
        );
        let audio_count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM exported_audio", [], |row| row.get(0))
            .unwrap();
        let location_count: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM export_location WHERE retired_at_ms IS NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!((audio_count, location_count), (3, 3));

        // Restoring a previously missing row flips presence back to present.
        let summary = database
            .apply_export_enumeration(&root.id, &[silent, alias], 3_000)
            .unwrap();
        assert_eq!(summary.restored, 1);
        // The already-missing row stays missing; there is no present row left
        // to flip in this enumeration.
        assert_eq!(summary.missing_marked, 0);
        let page = database
            .list_export_candidates(&root.id, 100, None)
            .unwrap();
        assert_eq!(
            page.items
                .iter()
                .find(|item| item.display_filename == "b.mp3")
                .unwrap()
                .presence,
            ExportPresence::Present
        );
        assert_eq!(
            page.items
                .iter()
                .find(|item| item.display_filename == "c.flac")
                .unwrap()
                .presence,
            ExportPresence::Missing
        );

        // Invalid paging/root/cursor requests fail with fixed storage errors.
        assert_eq!(
            database.list_export_candidates(&root.id, 0, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_export_candidates(&root.id, MAX_EXPORT_PAGE_SIZE + 1, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_export_candidates("unknown-root", 10, None),
            Err(StorageError::NotFound)
        );
        let bad_cursors = [
            String::new(),
            "v1:".to_owned(),
            "v1:other-root:0".to_owned(),
            format!("v1:{}:01", root.id),
        ];
        for cursor in bad_cursors {
            assert_eq!(
                database.list_export_candidates(&root.id, 10, Some(&cursor)),
                Err(StorageError::InvalidCursor),
                "cursor {cursor:?}"
            );
        }
    }

    #[test]
    fn authoritative_apply_updates_replaces_preserves_history_and_rejects_inactive_roots() {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        let sentinel = directory.path().join("sentinel.wav");
        fs::write(&sentinel, b"synthetic sentinel bytes").unwrap();
        let sentinel_before = fs::read(&sentinel).unwrap();
        let first = observation("a.wav", 10, 100, "1");
        database
            .apply_export_enumeration(&root.id, std::slice::from_ref(&first), 1_000)
            .unwrap();
        let summary = database
            .apply_export_enumeration(&root.id, &[first], 2_000)
            .unwrap();
        assert_eq!(summary.updated, 1);
        assert_eq!(summary.created, 0);
        let count: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM export_location WHERE retired_at_ms IS NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);

        let replacement = observation("a.wav", 11, 300, "2");
        let summary = database
            .apply_export_enumeration(&root.id, &[replacement], 3_000)
            .unwrap();
        assert_eq!(summary.replaced, 1);
        let retired: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM export_location WHERE retired_at_ms IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let audio_count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM exported_audio", [], |row| row.get(0))
            .unwrap();
        assert_eq!((retired, audio_count), (1, 2));
        let page = database.list_export_candidates(&root.id, 10, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].byte_size, 11);
        assert_eq!(page.items[0].modified_at_ns, 300);

        // Disabled roots and drive-virtual roots cannot apply, list, or mark missing.
        database
            .set_scan_root_enabled_at(&root.id, false, 4_000)
            .unwrap();
        let before = {
            database
                .set_scan_root_enabled_at(&root.id, true, 4_500)
                .unwrap();
            let page = database.list_export_candidates(&root.id, 10, None).unwrap();
            database
                .set_scan_root_enabled_at(&root.id, false, 4_750)
                .unwrap();
            page
        };
        assert_eq!(
            database.apply_export_enumeration(&root.id, &[], 5_000),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.list_export_candidates(&root.id, 10, None),
            Err(StorageError::Conflict)
        );
        database
            .set_scan_root_enabled_at(&root.id, true, 6_000)
            .unwrap();
        assert_eq!(
            database.list_export_candidates(&root.id, 10, None).unwrap(),
            before
        );
        let drive = database
            .add_scan_root_with_mode("Drive", "G:\\My Drive", crate::ScanRootMode::DriveVirtual)
            .unwrap();
        assert_eq!(
            database.apply_export_enumeration(&drive.id, &[], 7_000),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.list_export_candidates(&drive.id, 10, None),
            Err(StorageError::Conflict)
        );

        // Root removal detaches configuration only and preserves export rows.
        database.remove_scan_root_at(&root.id, 8_000).unwrap();
        let detached: i64 = database
            .connection
            .query_row(
                "SELECT count(*) FROM export_location
                 WHERE scan_root_id IS NULL AND detached_scan_root_id = ?1",
                [&root.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(detached, 2, "active and retired history both detach");
        let audio_after: i64 = database
            .connection
            .query_row("SELECT count(*) FROM exported_audio", [], |row| row.get(0))
            .unwrap();
        assert_eq!(audio_after, 2);
        assert_eq!(fs::read(&sentinel).unwrap(), sentinel_before);
    }

    #[test]
    fn forbidden_locator_forms_and_invalid_inputs_reject_without_partial_writes() {
        let (_directory, mut database, root) = test_database();
        let baseline = observation("good.wav", 10, 100, "1");
        database
            .apply_export_enumeration(&root.id, &[baseline], 1_000)
            .unwrap();
        let before = database.list_export_candidates(&root.id, 10, None).unwrap();
        let forbidden = [
            "",
            "C:\\x.wav",
            "\\x.wav",
            "/x.wav",
            "\\\\server\\share\\x.wav",
            "\\\\?\\C:\\x.wav",
            "\\\\.\\pipe\\x.wav",
            "x.wav:stream",
            "exports/x.wav",
            ".\\x.wav",
            "..\\x.wav",
            "a\\..\\x.wav",
            "a\n.wav",
            "a\u{202e}b.wav",
            "%FLStudioData%\\x.wav",
            "$HOME\\x.wav",
            "*.wav",
            "CON.wav",
            "con.wav",
            "x.wav.",
            "x.wav ",
            "X~1.wav",
            "x.ogg",
            "aac.aac",
            "\\\\.\\C:\\x.wav::stream",
        ];
        for locator in forbidden {
            let mut bad = observation("x.wav", 10, 100, "9");
            bad.locator = locator.to_owned();
            bad.locator_key = v1_key(if locator.is_empty() { "x.wav" } else { locator });
            bad.display_filename = locator
                .rsplit(['\\', '/'])
                .next()
                .unwrap_or("x.wav")
                .to_owned();
            if !bad.display_filename.ends_with(".wav") {
                bad.display_filename = "x.wav".to_owned();
            }
            assert!(
                database
                    .apply_export_enumeration(&root.id, &[bad], 2_000)
                    .is_err(),
                "forbidden locator accepted: {locator:?}"
            );
        }
        // Field and identity validation failures.
        let mut mismatched_format = observation("x.mp3", 10, 100, "2");
        mismatched_format.format = ExportFormat::Wav;
        let mut mismatched_filename = observation("x.wav", 10, 100, "2");
        mismatched_filename.display_filename = "other.wav".to_owned();
        let mut bad_key = observation("x.wav", 10, 100, "2");
        bad_key.locator_key = "v0:legacy:x".to_owned();
        let mut bad_volume = observation("x.wav", 10, 100, "2");
        bad_volume.identity_volume_serial = "07".to_owned();
        let mut bad_file_id = observation("x.wav", 10, 100, "2");
        bad_file_id.identity_file_id = "340282366920938463463374607431768211456".to_owned();
        let mut zero_links = observation("x.wav", 10, 100, "2");
        zero_links.hardlink_count = Some(0);
        zero_links.ambiguous_hardlink = true;
        let mut inconsistent_links = observation("x.wav", 10, 100, "2");
        inconsistent_links.hardlink_count = Some(2);
        inconsistent_links.ambiguous_hardlink = false;
        let mut too_large = observation("x.wav", u64::MAX, 100, "2");
        too_large.byte_size = u64::MAX;
        let mut too_many_links = observation("x.wav", 10, 100, "2");
        too_many_links.ambiguous_hardlink = true;
        let duplicate_a = observation("dup.wav", 10, 100, "3");
        let duplicate_b = observation("dup.wav", 11, 100, "4");
        let mut overlong_name = observation("x.wav", 10, 100, "5");
        overlong_name.display_filename = format!("{}.wav", "a".repeat(1100));
        assert!(
            database
                .apply_export_enumeration(&root.id, &[mismatched_format], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[mismatched_filename], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[bad_key], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[bad_volume], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[bad_file_id], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[zero_links], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[inconsistent_links], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[too_large], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[too_many_links], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[duplicate_a, duplicate_b], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration(&root.id, &[overlong_name], 2_000)
                .is_err()
        );
        assert!(
            database
                .apply_export_enumeration("bad/root", &[], 2_000)
                .is_err()
        );
        assert!(database.apply_export_enumeration(&root.id, &[], 0).is_err());
        assert_eq!(
            database.list_export_candidates(&root.id, 10, None).unwrap(),
            before,
            "rejected applies must roll back every partial write"
        );
        // Direct schema constraints reject malformed rows as defense in depth.
        assert!(
            database
                .connection
                .execute(
                    "INSERT INTO exported_audio
                 (id, display_filename, format, byte_size, modified_at_ns,
                  created_at_ms, updated_at_ms)
                 VALUES ('bad', 'x.wav', 'ogg', 1, 1, 1, 1)",
                    [],
                )
                .is_err()
        );
        assert!(
            database
                .connection
                .execute(
                    "INSERT INTO exported_audio
                 (id, display_filename, format, byte_size, modified_at_ns,
                  created_at_ms, updated_at_ms)
                 VALUES ('bad-hash', 'x.wav', 'wav', 1, 1, 1, 1)",
                    [],
                )
                .unwrap()
                > 0
        );
        assert!(
            database
                .connection
                .execute(
                    "UPDATE exported_audio SET content_hash = 'not-a-sha256' WHERE id = 'bad-hash'",
                    [],
                )
                .is_err()
        );
    }

    #[test]
    fn unicode_display_labels_are_bounded_text_and_never_html() {
        let (_directory, mut database, root) = test_database();
        let unicode = "café 日本語 😀.wav";
        let ok = observation(unicode, 10, 100, "1");
        database
            .apply_export_enumeration(&root.id, &[ok], 1_000)
            .unwrap();
        let page = database.list_export_candidates(&root.id, 10, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].display_filename, unicode);
        let json = serde_json::to_value(&page).unwrap();
        assert_eq!(json["items"][0]["displayFilename"], unicode);
        assert!(json.get("locator").is_none());

        let mut hostile = observation("x.wav", 10, 100, "2");
        hostile.display_filename = "<img src=x onerror=alert(1)>.wav".to_owned();
        assert!(
            database
                .apply_export_enumeration(&root.id, &[hostile], 2_000)
                .is_err()
        );
        let mut bidi = observation("x.wav", 10, 100, "2");
        bidi.display_filename = "x\u{202e}.wav".to_owned();
        assert!(
            database
                .apply_export_enumeration(&root.id, &[bidi], 2_000)
                .is_err()
        );
    }

    #[test]
    fn export_migration_rolls_back_on_failure_and_backup_recovery_preserves_export_rows() {
        let directory = TestDirectory::new();
        {
            let fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..19]).unwrap();
            fixture
                .connection
                .execute(
                    "UPDATE app_settings SET startup_view = 'preferences' WHERE singleton = 1",
                    [],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO scan_root
                     (id, display_name, canonical_path, enabled, availability, last_error_code)
                     VALUES ('legacy-root', 'Projects', 'C:\\Music\\Projects', 1, 'available', NULL)",
                    [],
                )
                .unwrap();
        }
        // A failure in the actual migration 020 transaction rolls back the
        // schema change, ledger, and version; the fixture remains at v19.
        let failing_sql: &'static str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_table_rollback_probe VALUES (1);",
                MIGRATIONS[19].sql
            )
            .into_boxed_str(),
        );
        let mut failing = MIGRATIONS[..19].to_vec();
        failing.push(Migration {
            name: MIGRATIONS[19].name,
            sql: failing_sql,
        });
        assert!(matches!(
            Database::open_with_migrations(directory.path(), &failing),
            Err(StorageError::MigrationFailed)
        ));
        let raw = rusqlite::Connection::open(directory.database()).unwrap();
        let version: i64 = raw
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 19);
        let ledger: i64 = raw
            .query_row("SELECT count(*) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(ledger, 19);
        let export_tables: i64 = raw
            .query_row(
                "SELECT count(*) FROM sqlite_schema
                 WHERE type = 'table' AND name IN ('exported_audio', 'export_location')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(export_tables, 0);
        drop(raw);

        // The real migration succeeds, creates a pre-migration backup, and
        // preserves prior settings/root rows.
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let backups: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert!(!backups.is_empty(), "pre-migration backup is retained");
        let recovered_fixture = TestDirectory::new();
        let recovered_old = Database::recover_to(&backups[0], recovered_fixture.path()).unwrap();
        assert_eq!(recovered_old.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            recovered_old.startup_view().unwrap(),
            crate::StartupView::Preferences
        );
        let root = database.list_scan_roots().unwrap().remove(0);
        let observation = observation("exports\\bounce.wav", 10, 100, "1");
        database
            .apply_export_enumeration(&root.id, &[observation], 1_000)
            .unwrap();
        let backup = database.create_backup().unwrap();
        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
        let page = recovered
            .list_export_candidates(&root.id, 10, None)
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].display_filename, "bounce.wav");
        assert_eq!(
            recovered
                .connection
                .query_row(
                    "SELECT count(*) FROM sqlite_schema
                     WHERE type = 'index' AND name = 'export_location_active_locator'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );
    }

    #[test]
    fn apply_limits_observations_and_preserves_scratch_database_state() {
        let (_directory, mut database, root) = test_database();
        let mut observations = Vec::new();
        for index in 0..=MAX_EXPORT_OBSERVATIONS_PER_APPLY {
            observations.push(observation(
                &format!("f{index}.wav"),
                10,
                100,
                &format!("{}", index + 1),
            ));
        }
        assert_eq!(
            database.apply_export_enumeration(&root.id, &observations, 1_000),
            Err(StorageError::Conflict)
        );
        assert!(
            database
                .list_export_candidates(&root.id, 10, None)
                .unwrap()
                .items
                .is_empty()
        );
    }

    fn fence_for(database: &Database, root_id: &str) -> ExportEnumerationFence {
        let execution = database.scan_root_execution(root_id).unwrap();
        ExportEnumerationFence {
            generation: execution.generation,
            configuration_revision: execution.configuration_revision,
        }
    }

    fn presence_rows(database: &Database, root_id: &str) -> Vec<(String, i64)> {
        let mut statement = database
            .connection
            .prepare(
                "SELECT presence, presence_since_at_ms FROM export_location
                 WHERE scan_root_id = ?1 AND retired_at_ms IS NULL
                 ORDER BY locator_key COLLATE BINARY",
            )
            .unwrap();
        let rows = statement
            .query_map([root_id], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })
            .unwrap();
        rows.collect::<rusqlite::Result<Vec<_>>>().unwrap()
    }

    #[test]
    fn unavailable_outcomes_stamp_reason_without_marking_missing_and_restore() {
        let (_directory, mut database, root) = test_database();
        let a = observation("a.wav", 10, 100, "1");
        let b = observation("sub\\b.mp3", 20, 200, "2");
        database
            .apply_export_enumeration(&root.id, &[a.clone(), b.clone()], 1_000)
            .unwrap();
        assert_eq!(
            presence_rows(&database, &root.id),
            [("present".to_owned(), 1_000), ("present".to_owned(), 1_000)]
        );

        // A completed enumeration that observes only `a` marks `b` missing.
        let summary = database
            .apply_export_enumeration(&root.id, std::slice::from_ref(&a), 2_000)
            .unwrap();
        assert_eq!(summary.missing_marked, 1);
        assert_eq!(
            presence_rows(&database, &root.id),
            [("present".to_owned(), 1_000), ("missing".to_owned(), 2_000)]
        );

        // Root-level unavailable outcomes stamp only the `present` row; the
        // missing row keeps its stronger prior knowledge and timestamp.
        let fence = fence_for(&database, &root.id);
        let stamped = database
            .apply_export_unavailable_outcome(
                &root.id,
                ExportUnavailableOutcome::Offline,
                3_000,
                fence,
            )
            .unwrap();
        assert_eq!(stamped.stamped, 1);
        assert_eq!(
            presence_rows(&database, &root.id),
            [("offline".to_owned(), 3_000), ("missing".to_owned(), 2_000)]
        );

        // The unavailable reason may update, but repeating the same reason
        // stamps nothing and does not restamp the timestamp.
        let stamped = database
            .apply_export_unavailable_outcome(
                &root.id,
                ExportUnavailableOutcome::PermissionDenied,
                4_000,
                fence,
            )
            .unwrap();
        assert_eq!(stamped.stamped, 1);
        let stamped = database
            .apply_export_unavailable_outcome(
                &root.id,
                ExportUnavailableOutcome::PermissionDenied,
                5_000,
                fence,
            )
            .unwrap();
        assert_eq!(stamped.stamped, 0);
        assert_eq!(
            presence_rows(&database, &root.id),
            [
                ("permission_denied".to_owned(), 4_000),
                ("missing".to_owned(), 2_000)
            ]
        );

        // A later completed enumeration that does not observe the file
        // moves permission_denied -> missing (never stuck unavailable).
        let summary = database
            .apply_export_enumeration(&root.id, &[], 6_000)
            .unwrap();
        assert_eq!(summary.missing_marked, 1);
        assert_eq!(
            presence_rows(&database, &root.id),
            [("missing".to_owned(), 6_000), ("missing".to_owned(), 2_000)]
        );

        // Re-observation restores both rows in place with fresh timestamps.
        let summary = database
            .apply_export_enumeration(&root.id, &[a.clone(), b.clone()], 7_000)
            .unwrap();
        assert_eq!(summary.restored, 2);
        assert_eq!(
            presence_rows(&database, &root.id),
            [("present".to_owned(), 7_000), ("present".to_owned(), 7_000)]
        );

        // Re-observing an already-present file never restamps presence.
        database
            .apply_export_enumeration(&root.id, &[a, b], 8_000)
            .unwrap();
        assert_eq!(
            presence_rows(&database, &root.id),
            [("present".to_owned(), 7_000), ("present".to_owned(), 7_000)]
        );
    }

    #[test]
    fn stale_fence_and_disabled_root_write_nothing() {
        let (_directory, mut database, root) = test_database();
        let a = observation("a.wav", 10, 100, "1");
        database
            .apply_export_enumeration(&root.id, std::slice::from_ref(&a), 1_000)
            .unwrap();
        let fence = fence_for(&database, &root.id);
        let stale = ExportEnumerationFence {
            generation: fence.generation + 1,
            configuration_revision: fence.configuration_revision,
        };
        assert_eq!(
            database.apply_export_unavailable_outcome(
                &root.id,
                ExportUnavailableOutcome::Offline,
                2_000,
                stale,
            ),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.apply_export_enumeration_fenced(
                &root.id,
                std::slice::from_ref(&a),
                2_000,
                stale
            ),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            presence_rows(&database, &root.id),
            [("present".to_owned(), 1_000)]
        );

        // The current fence still applies after the stale attempts.
        let stamped = database
            .apply_export_unavailable_outcome(
                &root.id,
                ExportUnavailableOutcome::Offline,
                3_000,
                fence,
            )
            .unwrap();
        assert_eq!(stamped.stamped, 1);

        // A disabled root rejects both writers and leaves rows untouched.
        database.set_scan_root_enabled(&root.id, false).unwrap();
        let disabled_fence = fence_for(&database, &root.id);
        assert_eq!(
            database.apply_export_unavailable_outcome(
                &root.id,
                ExportUnavailableOutcome::PermissionDenied,
                4_000,
                disabled_fence,
            ),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.apply_export_enumeration_fenced(&root.id, &[a], 4_000, disabled_fence),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            presence_rows(&database, &root.id),
            [("offline".to_owned(), 3_000)]
        );
    }

    #[test]
    fn migration_024_rolls_back_on_failure_and_backup_recovery_preserves_presence() {
        let directory = TestDirectory::new();
        {
            // Seed at the v23 schema with raw rows: the v23 export_location
            // has no presence_since_at_ms column for the typed writers.
            let fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..23]).unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO scan_root
                     (id, display_name, canonical_path, enabled, availability, last_error_code)
                     VALUES ('legacy-root', 'Projects', 'C:\\Music\\Projects', 1, 'available', NULL)",
                    [],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO exported_audio
                     (id, display_filename, format, byte_size, modified_at_ns,
                      duration_ms, sample_rate_hz, channels, content_hash,
                      created_at_ms, updated_at_ms)
                     VALUES ('audio-1', 'bounce.wav', 'wav', 10, 100,
                             NULL, NULL, NULL, NULL, 1000, 2000)",
                    [],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO export_location
                     (id, exported_audio_id, scan_root_id, detached_scan_root_id,
                      locator, locator_key, byte_size, modified_at_ns,
                      identity_volume_serial, identity_file_id,
                      hardlink_count, ambiguous_hardlink, presence,
                      last_seen_enumeration_id, last_seen_at_ms, retired_at_ms,
                      created_at_ms, updated_at_ms)
                     VALUES ('loc-1', 'audio-1', 'legacy-root', NULL,
                             'exports\\bounce.wav', 'v1:i:exports/i:bounce.wav', 10, 100,
                             '7', '1', 1, 0, 'missing',
                             'export-enum-legacy', 1000, NULL, 1000, 2000)",
                    [],
                )
                .unwrap();
        }
        // A failure in the actual migration 024 transaction rolls back the
        // schema change, ledger, and version; the fixture remains at v23.
        let failing_sql: &'static str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_table_rollback_probe VALUES (1);",
                MIGRATIONS[23].sql
            )
            .into_boxed_str(),
        );
        let mut failing = MIGRATIONS[..23].to_vec();
        failing.push(Migration {
            name: MIGRATIONS[23].name,
            sql: failing_sql,
        });
        assert!(matches!(
            Database::open_with_migrations(directory.path(), &failing),
            Err(StorageError::MigrationFailed)
        ));
        let raw = rusqlite::Connection::open(directory.database()).unwrap();
        let version: i64 = raw
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(version, 23);
        let ledger: i64 = raw
            .query_row("SELECT count(*) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(ledger, 23);
        let presence_columns: i64 = raw
            .query_row(
                "SELECT count(*) FROM pragma_table_info('export_location')
                 WHERE name = 'presence_since_at_ms'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(presence_columns, 0);
        let rows: i64 = raw
            .query_row("SELECT count(*) FROM export_location", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        drop(raw);

        // The real migration backfills presence_since from updated_at_ms,
        // creates a pre-migration backup, and preserves the missing row.
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let backups: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert!(!backups.is_empty(), "pre-migration backup is retained");
        let root = database.list_scan_roots().unwrap().remove(0);
        assert_eq!(
            presence_rows(&database, &root.id),
            [("missing".to_owned(), 2_000)]
        );
        let backup = database.create_backup().unwrap();
        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
        let page = recovered
            .list_export_candidates(&root.id, 10, None)
            .unwrap();
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].presence, ExportPresence::Missing);
        assert_eq!(
            presence_rows(&recovered, &root.id),
            [("missing".to_owned(), 2_000)]
        );
    }

    #[test]
    fn cursor_encoding_rejects_offsets_above_the_supported_ceiling() {
        assert_eq!(
            encode_next_cursor("root", MAX_CURSOR_OFFSET - 1, 1, true),
            Ok(Some(format!("v1:root:{MAX_CURSOR_OFFSET}")))
        );
        assert_eq!(
            encode_next_cursor("root", MAX_CURSOR_OFFSET, 1, true),
            Err(StorageError::InvalidCursor)
        );
        assert_eq!(
            encode_next_cursor("root", usize::MAX, 1, true),
            Err(StorageError::InvalidCursor)
        );
        assert_eq!(
            encode_next_cursor("root", MAX_CURSOR_OFFSET, 100, false),
            Ok(None)
        );
    }

    #[test]
    fn list_export_candidates_rejects_malformed_stored_rows() {
        let (_directory, mut database, root) = test_database();
        let good = observation("a.wav", 10, 100, "1");
        database
            .apply_export_enumeration(&root.id, &[good], 1_000)
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON")
            .unwrap();
        let cases = [
            (
                "non-canonical volume serial",
                "UPDATE export_location SET identity_volume_serial = '07'",
            ),
            (
                "non-numeric file identity",
                "UPDATE export_location SET identity_file_id = 'abc'",
            ),
            (
                "non-positive last seen timestamp",
                "UPDATE export_location SET last_seen_at_ms = 0",
            ),
            (
                "malformed location id",
                "UPDATE export_location SET id = 'bad/id'",
            ),
            (
                "format does not match filename",
                "UPDATE exported_audio SET format = 'mp3'",
            ),
            (
                "locator does not match display filename",
                "UPDATE export_location SET locator = 'other.wav'",
            ),
            (
                "malformed stored locator key",
                "UPDATE export_location SET locator_key = 'v0:legacy:x'",
            ),
            (
                "location/audio byte size mismatch",
                "UPDATE export_location SET byte_size = 999",
            ),
            (
                "location/audio modified time mismatch",
                "UPDATE export_location SET modified_at_ns = 999",
            ),
            (
                "inconsistent ambiguous hardlink state",
                "UPDATE export_location SET ambiguous_hardlink = 1, hardlink_count = 1",
            ),
        ];
        for (label, sql) in cases {
            database.connection.execute_batch("BEGIN").unwrap();
            database.connection.execute_batch(sql).unwrap();
            let result = database.list_export_candidates(&root.id, 10, None);
            database.connection.execute_batch("ROLLBACK").unwrap();
            assert_eq!(result, Err(StorageError::InvalidSchema), "{label}");
        }

        database.connection.execute_batch("BEGIN").unwrap();
        database
            .connection
            .execute_batch(
                "INSERT INTO exported_audio
                 (id, display_filename, format, byte_size, modified_at_ns,
                  created_at_ms, updated_at_ms)
                 VALUES ('bad/id', 'a.wav', 'wav', 10, 100, 1000, 1000);
                 UPDATE export_location SET exported_audio_id = 'bad/id';",
            )
            .unwrap();
        let result = database.list_export_candidates(&root.id, 10, None);
        database.connection.execute_batch("ROLLBACK").unwrap();
        assert_eq!(
            result,
            Err(StorageError::InvalidSchema),
            "malformed audio id"
        );
        assert_eq!(
            database
                .list_export_candidates(&root.id, 10, None)
                .unwrap()
                .items
                .len(),
            1
        );
    }

    #[test]
    fn apply_export_enumeration_rejects_corrupt_existing_location_rows() {
        let cases = [
            (
                "non-canonical volume serial",
                "UPDATE export_location SET identity_volume_serial = '07'",
                "a.wav",
                11,
                200,
                "2",
            ),
            (
                "corrupt stored presence on replacement",
                "UPDATE export_location SET presence = 'bogus'",
                "a.wav",
                11,
                200,
                "2",
            ),
            (
                "negative stored byte size",
                "UPDATE export_location SET byte_size = -1",
                "a.wav",
                11,
                200,
                "2",
            ),
            (
                "malformed stored location id",
                "UPDATE export_location SET id = 'bad/id'",
                "a.wav",
                10,
                100,
                "1",
            ),
        ];
        for (label, tamper, locator, size, modified, file_id) in cases {
            let (_directory, mut database, root) = test_database();
            let original = observation("a.wav", 10, 100, "1");
            database
                .apply_export_enumeration(&root.id, &[original], 1_000)
                .unwrap();
            database
                .connection
                .execute_batch("PRAGMA ignore_check_constraints = ON")
                .unwrap();
            database.connection.execute_batch(tamper).unwrap();
            let snapshot = |database: &Database| {
                let mut statement = database
                    .connection
                    .prepare(
                        "SELECT id, retired_at_ms, byte_size, modified_at_ns,
                                presence, identity_volume_serial
                         FROM export_location
                         ORDER BY created_at_ms, id",
                    )
                    .unwrap();
                statement
                    .query_map([], |row| {
                        Ok((
                            row.get::<_, String>(0)?,
                            row.get::<_, Option<i64>>(1)?,
                            row.get::<_, i64>(2)?,
                            row.get::<_, i64>(3)?,
                            row.get::<_, String>(4)?,
                            row.get::<_, String>(5)?,
                        ))
                    })
                    .unwrap()
                    .collect::<rusqlite::Result<Vec<_>>>()
                    .unwrap()
            };
            let before = snapshot(&database);
            let result = database.apply_export_enumeration(
                &root.id,
                &[observation(locator, size, modified, file_id)],
                2_000,
            );
            assert_eq!(result, Err(StorageError::InvalidSchema), "{label}");
            assert_eq!(snapshot(&database), before, "{label}");
        }
    }

    #[test]
    fn apply_export_enumeration_rejects_duplicate_locators_with_distinct_keys() {
        let (_directory, mut database, root) = test_database();
        let first = observation("dup.wav", 10, 100, "1");
        let mut second = observation("dup.wav", 11, 200, "2");
        second.locator_key = v1_key("other.wav");
        assert_eq!(
            database.apply_export_enumeration(&root.id, &[first, second], 1_000),
            Err(StorageError::Conflict)
        );
        let count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM export_location", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }
}
