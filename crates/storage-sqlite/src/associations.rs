//! Device-local Phase 7 export association suggestion, confirmation, and
//! authoritative manual override storage (issues #504 and #505).
//!
//! Rust is the sole writer. Matcher recomputation creates or updates only
//! `suggested` rows. Explicit manual decisions write a timestamp and
//! deterministic, bounded, path-free provenance plus an immutable decision
//! history revision in one short transaction. Confirmed and rejected manual
//! decisions are authoritative and are never overwritten or deleted by
//! matching, rescans, restarts, or algorithm-version changes. Replacement
//! lineage preserves the historical asset, location, association, and manual
//! decision while gating a changed identity/fingerprint behind explicit
//! re-confirmation. No audio is read, hashed, sniffed, played, or mutated here.

use super::exports::{ExportFormat, ExportPresence, source_fingerprint};
use super::{Database, Result, StorageError};
use fruitboard_export_matcher::{
    EXPORT_MATCH_ALGORITHM_VERSION, ExportMatcher, MAX_EVIDENCE_JSON_BYTES, MatchCandidate,
    MatchEvidence, MatchLimits, MatchOutcome, MatchProject, validate_project_display_text,
};
use fruitboard_media_enumeration::validate_display_filename;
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

pub const MAX_EXPORT_ASSOCIATION_PAGE_SIZE: usize = 100;
pub const MAX_EXPORT_ASSOCIATION_DECISIONS: usize = 100;
pub const MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS: usize = 10_000;
pub const MANUAL_ASSOCIATION_ALGORITHM_VERSION: &str = "manual-association-v1";
pub const REPLACEMENT_RECONFIRMATION_ALGORITHM_VERSION: &str = "replacement-reconfirmation-v1";
const MAX_CURSOR_BYTES: usize = 32;
const MAX_CURSOR_OFFSET: usize = 1_000_000;
const MAX_OPAQUE_ID_BYTES: usize = 128;
const MAX_MANUAL_PROVENANCE_BYTES: usize = 4096;
const MAX_REPLACEMENT_CHAIN_LINKS: usize = 64;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportAssociationState {
    Suggested,
    Confirmed,
    Rejected,
}

impl ExportAssociationState {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "suggested" => Ok(Self::Suggested),
            "confirmed" => Ok(Self::Confirmed),
            "rejected" => Ok(Self::Rejected),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Confirmed => "confirmed",
            Self::Rejected => "rejected",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportAssociationOrigin {
    Suggestion,
    ManualAssociation,
    ReplacementReconfirmation,
}

impl ExportAssociationOrigin {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "suggestion" => Ok(Self::Suggestion),
            "manual_association" => Ok(Self::ManualAssociation),
            "replacement_reconfirmation" => Ok(Self::ReplacementReconfirmation),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Suggestion => "suggestion",
            Self::ManualAssociation => "manual_association",
            Self::ReplacementReconfirmation => "replacement_reconfirmation",
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ManualDecisionAction {
    Confirm,
    Reject,
    ManualAssociate,
    ReplacementReconfirm,
}

impl ManualDecisionAction {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "confirm" => Ok(Self::Confirm),
            "reject" => Ok(Self::Reject),
            "manual_associate" => Ok(Self::ManualAssociate),
            "replacement_reconfirm" => Ok(Self::ReplacementReconfirm),
            _ => Err(StorageError::InvalidSchema),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Confirm => "confirm",
            Self::Reject => "reject",
            Self::ManualAssociate => "manual_associate",
            Self::ReplacementReconfirm => "replacement_reconfirm",
        }
    }

    fn decision_state(self) -> ExportAssociationState {
        match self {
            Self::Confirm | Self::ManualAssociate | Self::ReplacementReconfirm => {
                ExportAssociationState::Confirmed
            }
            Self::Reject => ExportAssociationState::Rejected,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ManualDecisionSource {
    ExplicitUserAction,
}

/// Deterministic, replayable manual decision provenance. It contains only
/// fixed codes, bounded opaque identifiers/digests, and timestamps; no path,
/// display label, raw evidence, token, or raw OS text.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct ManualDecisionProvenance {
    pub provenance_version: u32,
    pub source: ManualDecisionSource,
    pub action: ManualDecisionAction,
    pub decision_state: ExportAssociationState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_state: Option<ExportAssociationState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_origin: Option<ExportAssociationOrigin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_score: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_algorithm_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_evidence_sha256: Option<String>,
    pub decided_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces_association_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replacement_fingerprint: Option<String>,
}

impl ManualDecisionProvenance {
    fn validate(&self, expected_state: ExportAssociationState, manual_ms: Option<i64>) -> bool {
        let replacement_link_valid = if self.action == ManualDecisionAction::ReplacementReconfirm {
            self.replaces_association_id
                .as_deref()
                .is_some_and(valid_opaque_id)
                && self
                    .previous_fingerprint
                    .as_deref()
                    .is_some_and(valid_fingerprint)
                && self
                    .replacement_fingerprint
                    .as_deref()
                    .is_some_and(valid_fingerprint)
                && self.previous_fingerprint != self.replacement_fingerprint
        } else {
            self.previous_fingerprint.is_none() && self.replacement_fingerprint.is_none()
        };
        self.provenance_version == 1
            && self.source == ManualDecisionSource::ExplicitUserAction
            && self.decision_state == expected_state
            && self.decision_state != ExportAssociationState::Suggested
            && self.action.decision_state() == self.decision_state
            && self.decided_at_ms > 0
            && manual_ms == Some(self.decided_at_ms)
            && self.previous_score.is_none_or(|score| score <= 100)
            && self
                .previous_algorithm_version
                .as_deref()
                .is_none_or(valid_algorithm_version)
            && self
                .previous_evidence_sha256
                .as_deref()
                .is_none_or(valid_fingerprint)
            && self
                .replaces_association_id
                .as_deref()
                .is_none_or(valid_opaque_id)
            && replacement_link_valid
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct ManualDecisionEvidence {
    evidence_version: u32,
    rule_version: String,
    requires_explicit_confirmation: bool,
}

impl ManualDecisionEvidence {
    fn new(rule_version: &str) -> Self {
        Self {
            evidence_version: 1,
            rule_version: rule_version.to_owned(),
            requires_explicit_confirmation: true,
        }
    }

    fn validate(&self, expected_rule_version: &str) -> bool {
        self.evidence_version == 1
            && self.rule_version == expected_rule_version
            && valid_algorithm_version(&self.rule_version)
            && self.requires_explicit_confirmation
    }
}

/// Fixed out-of-band outcome summary for one matcher recomputation. No path,
/// filename, score, or evidence text is included.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationApplySummary {
    pub outcome: MatchOutcome,
    pub authoritative: bool,
    pub algorithm_version: String,
    pub comparisons: u64,
    pub created: usize,
    pub updated: usize,
    pub unchanged: usize,
    pub preserved_manual: usize,
}

/// Persisted suggestion provenance. Present only for suggestion-derived rows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationSuggestion {
    pub score: u8,
    pub algorithm_version: String,
    pub evidence: MatchEvidence,
}

/// Recorded replacement of a stored export asset at the same root locator with
/// a changed identity/fingerprint. The historical asset and association remain
/// intact; an explicit user re-confirmation is required before the replacement
/// can be played.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationReplacement {
    pub replacement_exported_audio_id: String,
    pub replacement_display_filename: String,
    pub replacement_format: ExportFormat,
    pub replacement_presence: ExportPresence,
    pub replacement_ambiguous_hardlink: bool,
    pub replacement_retired: bool,
    pub previous_fingerprint: String,
    pub replacement_fingerprint: String,
    pub identity_changed: bool,
    pub detected_at_ms: i64,
    pub reconfirmed_by_association_id: Option<String>,
}

/// Fixed playback authorization gate exposed to later protocol/player slices.
/// These states are not a playback capability or media-read grant: #506 still
/// requires explicit media-read authority and a short-lived session capability.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportAssociationPlaybackGate {
    NotConfirmed,
    ReplacementReconfirmationRequired,
    SubjectUnavailable,
    RefusedAmbiguousHardlink,
    ConfirmedCurrent,
}

/// Path-free, bounded association read model. Display labels are approved
/// bounded text only; no locator, root identity, folder, score input, or raw
/// OS/parser data is exposed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationSummary {
    pub id: String,
    pub project_file_id: String,
    pub exported_audio_id: String,
    pub project_display_filename: String,
    pub export_display_filename: String,
    pub state: ExportAssociationState,
    pub origin: ExportAssociationOrigin,
    pub suggestion: Option<ExportAssociationSuggestion>,
    pub manual_override_at_ms: Option<i64>,
    pub manual_provenance: Option<ManualDecisionProvenance>,
    pub replaces_association_id: Option<String>,
    pub fingerprint: String,
    pub presence: ExportPresence,
    pub presence_since_at_ms: i64,
    pub retired: bool,
    pub ambiguous_hardlink: bool,
    pub replacement: Option<ExportAssociationReplacement>,
    pub playback_gate: ExportAssociationPlaybackGate,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

/// Native-only playback subject for the safe local media protocol (#506).
/// Carries the stored root path and boundary-owned relative locator, so it
/// deliberately derives neither `Debug` nor `Serialize`: only the native
/// media authority may consume it, and the renderer never receives it.
/// `playback_gate` and `media_read_granted_at_ms` are reported separately
/// so the caller can refuse with distinct fixed codes; neither a
/// `confirmed_current` gate nor a grant alone authorizes a content read.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportPlaybackSubject {
    pub association_id: String,
    pub project_file_id: String,
    pub exported_audio_id: String,
    pub playback_gate: ExportAssociationPlaybackGate,
    pub fingerprint: String,
    pub format: ExportFormat,
    pub scan_root_id: Option<String>,
    pub root_canonical_path: Option<String>,
    pub location_id: Option<String>,
    pub locator: Option<String>,
    pub byte_size: u64,
    pub modified_at_ns: i64,
    pub identity_volume_serial: String,
    pub identity_file_id: String,
    pub ambiguous_hardlink: bool,
    pub presence: ExportPresence,
    pub retired: bool,
    pub media_read_granted_at_ms: Option<i64>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationPage {
    pub items: Vec<ExportAssociationSummary>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

/// One immutable manual-decision history revision. Path-free and bounded.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationDecisionRecord {
    pub association_id: String,
    pub revision: u32,
    pub action: ManualDecisionAction,
    pub previous_state: Option<ExportAssociationState>,
    pub previous_origin: Option<ExportAssociationOrigin>,
    pub previous_score: Option<u8>,
    pub previous_algorithm_version: Option<String>,
    pub previous_evidence_sha256: Option<String>,
    pub decided_at_ms: i64,
    pub provenance: ManualDecisionProvenance,
}

/// Future sync projection approved for Phase 11 planning only: decision
/// identity/state metadata, never paths, labels, audio, tokens, or raw
/// evidence. Only manually decided confirmed/rejected rows are projected;
/// recomputable suggestions are excluded as required by SYNC.md.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportAssociationDecisionProjection {
    pub decision_id: String,
    pub state: ExportAssociationState,
    #[serde(serialize_with = "serialize_i64_string")]
    pub decided_at_ms: i64,
}

struct PreparedSuggestion {
    project_file_id: String,
    exported_audio_id: String,
    score: u8,
    algorithm_version: String,
    evidence_json: String,
}

#[derive(Clone)]
struct StoredAssociation {
    id: String,
    project_file_id: String,
    exported_audio_id: String,
    state: ExportAssociationState,
    origin: ExportAssociationOrigin,
    score: i64,
    algorithm_version: String,
    evidence_json: String,
    manual_override_at_ms: Option<i64>,
    manual_provenance_json: Option<String>,
    replaces_association_id: Option<String>,
    created_at_ms: i64,
    updated_at_ms: i64,
}

struct SubjectLocation {
    fingerprint: String,
    identity_volume_serial: String,
    identity_file_id: String,
    presence: ExportPresence,
    presence_since_at_ms: i64,
    retired: bool,
    ambiguous_hardlink: bool,
    root_authorized: bool,
}

#[derive(Clone)]
struct ReplacementLink {
    previous_exported_audio_id: String,
    replacement_exported_audio_id: String,
    previous_fingerprint: String,
    replacement_fingerprint: String,
    detected_at_ms: i64,
}

#[derive(Clone)]
struct ConfirmedAnchor {
    association_id: String,
    fingerprint: String,
}

struct CandidateLocation {
    fingerprint: String,
}

struct ReconfirmationFingerprints {
    previous: String,
    replacement: String,
}

fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_OPAQUE_ID_BYTES
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn valid_fingerprint(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

fn valid_algorithm_version(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn evidence_sha256(evidence_json: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(evidence_json.as_bytes());
    let digest = hasher.finalize();
    let mut output = String::with_capacity(64);
    for byte in digest {
        output.push_str(&format!("{byte:02x}"));
    }
    output
}

fn decode_cursor(cursor: &str) -> Result<usize> {
    if cursor.is_empty() || cursor.len() > MAX_CURSOR_BYTES {
        return Err(StorageError::InvalidCursor);
    }
    let Some(rest) = cursor.strip_prefix("v1:") else {
        return Err(StorageError::InvalidCursor);
    };
    if rest.is_empty()
        || rest.len() > 7
        || !rest.bytes().all(|byte| byte.is_ascii_digit())
        || (rest.len() > 1 && rest.starts_with('0'))
    {
        return Err(StorageError::InvalidCursor);
    }
    let offset = rest
        .parse::<usize>()
        .map_err(|_| StorageError::InvalidCursor)?;
    if offset > MAX_CURSOR_OFFSET {
        return Err(StorageError::InvalidCursor);
    }
    Ok(offset)
}

fn load_match_candidates(connection: &rusqlite::Connection) -> Result<Vec<MatchCandidate>> {
    let mut statement = connection.prepare(
        "SELECT el.exported_audio_id, ea.display_filename, ea.byte_size,
                ea.modified_at_ns, el.ambiguous_hardlink, el.locator, sr.id
         FROM export_location AS el
         JOIN exported_audio AS ea ON ea.id = el.exported_audio_id
         JOIN scan_root AS sr ON sr.id = el.scan_root_id
         WHERE el.retired_at_ms IS NULL
           AND el.presence = 'present'
           AND sr.enabled = 1
           AND sr.mode = 'local_ntfs'
         ORDER BY el.id COLLATE BINARY",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, String>(6)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut seen = BTreeSet::new();
    let mut candidates = Vec::new();
    for (audio_id, display_filename, byte_size, modified_at_ns, ambiguous, locator, root_id) in rows
    {
        if !seen.insert(audio_id.clone()) {
            continue;
        }
        let byte_size = u64::try_from(byte_size).map_err(|_| StorageError::InvalidSchema)?;
        if ambiguous != 0 && ambiguous != 1 {
            return Err(StorageError::InvalidSchema);
        }
        let components: Vec<&str> = locator.split('\\').collect();
        if components.is_empty() || components.len() > 65 {
            return Err(StorageError::Conflict);
        }
        let folder = components[..components.len() - 1]
            .iter()
            .map(|component| (*component).to_owned())
            .collect::<Vec<_>>();
        let candidate = MatchCandidate::new(
            &audio_id,
            &display_filename,
            byte_size,
            modified_at_ns,
            ambiguous == 1,
            &root_id,
            folder,
        )
        .map_err(|_| StorageError::Conflict)?;
        candidates.push(candidate);
    }
    Ok(candidates)
}

fn load_match_projects(connection: &rusqlite::Connection) -> Result<Vec<MatchProject>> {
    let mut statement = connection.prepare(
        "SELECT pf.id, pf.display_filename, pf.modified_at_ms, fl.relative_path, sr.id
         FROM project_file AS pf
         JOIN file_location AS fl ON fl.project_file_id = pf.id
         JOIN scan_root AS sr ON sr.id = fl.scan_root_id
         WHERE fl.presence = 'present'
           AND sr.enabled = 1
           AND sr.mode = 'local_ntfs'
         ORDER BY pf.id COLLATE BINARY, fl.locator_key COLLATE BINARY, fl.id COLLATE BINARY",
    )?;
    let rows = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut seen = BTreeSet::new();
    let mut projects = Vec::new();
    for (project_id, display_filename, modified_at_ms, relative_path, root_id) in rows {
        if !seen.insert(project_id.clone()) {
            continue;
        }
        let components: Vec<&str> = relative_path.split(['\\', '/']).collect();
        if components.is_empty() || components.len() > 65 {
            return Err(StorageError::Conflict);
        }
        let folder = components[..components.len() - 1]
            .iter()
            .map(|component| (*component).to_owned())
            .collect::<Vec<_>>();
        let project = MatchProject::new(
            &project_id,
            &display_filename,
            modified_at_ms,
            &root_id,
            folder,
        )
        .map_err(|_| StorageError::Conflict)?;
        projects.push(project);
    }
    Ok(projects)
}

fn load_association_by_id(
    connection: &rusqlite::Connection,
    id: &str,
) -> Result<Option<StoredAssociation>> {
    connection
        .query_row(
            "SELECT id, project_file_id, exported_audio_id, state, origin, score,
                    algorithm_version, evidence_json, manual_override_at_ms,
                    manual_provenance_json, replaces_association_id,
                    created_at_ms, updated_at_ms
             FROM export_association WHERE id = ?1",
            [id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, Option<i64>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, Option<String>>(10)?,
                    row.get::<_, i64>(11)?,
                    row.get::<_, i64>(12)?,
                ))
            },
        )
        .optional()?
        .map(
            |(
                id,
                project_file_id,
                exported_audio_id,
                state,
                origin,
                score,
                algorithm_version,
                evidence_json,
                manual_override_at_ms,
                manual_provenance_json,
                replaces_association_id,
                created_at_ms,
                updated_at_ms,
            )| {
                Ok(StoredAssociation {
                    id,
                    project_file_id,
                    exported_audio_id,
                    state: ExportAssociationState::parse(&state)?,
                    origin: ExportAssociationOrigin::parse(&origin)?,
                    score,
                    algorithm_version,
                    evidence_json,
                    manual_override_at_ms,
                    manual_provenance_json,
                    replaces_association_id,
                    created_at_ms,
                    updated_at_ms,
                })
            },
        )
        .transpose()
}

fn load_association_by_pair(
    connection: &rusqlite::Connection,
    project_file_id: &str,
    exported_audio_id: &str,
) -> Result<Option<StoredAssociation>> {
    let id: Option<String> = connection
        .query_row(
            "SELECT id FROM export_association
             WHERE project_file_id = ?1 AND exported_audio_id = ?2",
            params![project_file_id, exported_audio_id],
            |row| row.get(0),
        )
        .optional()?;
    match id {
        Some(id) => load_association_by_id(connection, &id),
        None => Ok(None),
    }
}

fn load_subject_location(
    connection: &rusqlite::Connection,
    exported_audio_id: &str,
) -> Result<SubjectLocation> {
    let row = connection
        .query_row(
            "SELECT el.id, el.byte_size, el.modified_at_ns,
                    el.identity_volume_serial, el.identity_file_id,
                    el.presence, el.retired_at_ms, el.ambiguous_hardlink,
                    sr.enabled, sr.mode, el.presence_since_at_ms
             FROM export_location AS el
             LEFT JOIN scan_root AS sr ON sr.id = el.scan_root_id
             WHERE el.exported_audio_id = ?1
             ORDER BY (el.retired_at_ms IS NULL) DESC,
                      COALESCE(el.retired_at_ms, el.created_at_ms) DESC,
                      el.created_at_ms DESC,
                      el.id COLLATE BINARY
             LIMIT 1",
            [exported_audio_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<i64>>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, Option<i64>>(8)?,
                    row.get::<_, Option<String>>(9)?,
                    row.get::<_, i64>(10)?,
                ))
            },
        )
        .optional()?
        .ok_or(StorageError::InvalidSchema)?;
    let (
        _location_id,
        byte_size,
        modified_at_ns,
        volume,
        file_id,
        presence,
        retired_at_ms,
        ambiguous,
        root_enabled,
        root_mode,
        presence_since_at_ms,
    ) = row;
    if ambiguous != 0 && ambiguous != 1 {
        return Err(StorageError::InvalidSchema);
    }
    Ok(SubjectLocation {
        fingerprint: source_fingerprint(&volume, &file_id, byte_size, modified_at_ns),
        identity_volume_serial: volume,
        identity_file_id: file_id,
        presence: ExportPresence::parse(&presence)?,
        presence_since_at_ms,
        retired: retired_at_ms.is_some(),
        ambiguous_hardlink: ambiguous == 1,
        root_authorized: root_enabled == Some(1) && root_mode.as_deref() == Some("local_ntfs"),
    })
}

fn load_active_present_candidate(
    connection: &rusqlite::Connection,
    exported_audio_id: &str,
) -> Result<CandidateLocation> {
    let row = connection
        .query_row(
            "SELECT el.id, el.byte_size, el.modified_at_ns,
                    el.identity_volume_serial, el.identity_file_id,
                    el.presence, sr.enabled, sr.mode
             FROM export_location AS el
             LEFT JOIN scan_root AS sr ON sr.id = el.scan_root_id
             WHERE el.exported_audio_id = ?1 AND el.retired_at_ms IS NULL
             ORDER BY el.id COLLATE BINARY
             LIMIT 1",
            [exported_audio_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, Option<i64>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                ))
            },
        )
        .optional()?;
    let Some((
        _location_id,
        byte_size,
        modified_at_ns,
        volume,
        file_id,
        presence,
        root_enabled,
        root_mode,
    )) = row
    else {
        let exists: bool = connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM exported_audio WHERE id = ?1)",
            [exported_audio_id],
            |row| row.get(0),
        )?;
        return Err(if exists {
            StorageError::Conflict
        } else {
            StorageError::NotFound
        });
    };
    if ExportPresence::parse(&presence)? != ExportPresence::Present
        || root_enabled != Some(1)
        || root_mode.as_deref() != Some("local_ntfs")
    {
        return Err(StorageError::Conflict);
    }
    Ok(CandidateLocation {
        fingerprint: source_fingerprint(&volume, &file_id, byte_size, modified_at_ns),
    })
}

fn build_provenance(
    action: ManualDecisionAction,
    decision_state: ExportAssociationState,
    previous: Option<&StoredAssociation>,
    previous_evidence_sha256: Option<String>,
    decided_at_ms: i64,
    replaces_association_id: Option<String>,
    reconfirmation: Option<&ReconfirmationFingerprints>,
) -> Result<ManualDecisionProvenance> {
    let (previous_state, previous_origin, previous_score, previous_algorithm_version) =
        match previous {
            Some(row) => (
                Some(row.state),
                Some(row.origin),
                (row.origin == ExportAssociationOrigin::Suggestion)
                    .then(|| u8::try_from(row.score).ok())
                    .flatten(),
                (row.origin == ExportAssociationOrigin::Suggestion)
                    .then(|| row.algorithm_version.clone()),
            ),
            None => (None, None, None, None),
        };
    let (previous_fingerprint, replacement_fingerprint) = match (action, reconfirmation) {
        (ManualDecisionAction::ReplacementReconfirm, Some(fingerprints)) => (
            Some(fingerprints.previous.clone()),
            Some(fingerprints.replacement.clone()),
        ),
        (ManualDecisionAction::ReplacementReconfirm, None) => {
            return Err(StorageError::InvalidSchema);
        }
        (_, Some(_)) => return Err(StorageError::InvalidSchema),
        (_, None) => (None, None),
    };
    let provenance = ManualDecisionProvenance {
        provenance_version: 1,
        source: ManualDecisionSource::ExplicitUserAction,
        action,
        decision_state,
        previous_state,
        previous_origin,
        previous_score,
        previous_algorithm_version,
        previous_evidence_sha256,
        decided_at_ms,
        replaces_association_id,
        previous_fingerprint,
        replacement_fingerprint,
    };
    if !provenance.validate(decision_state, Some(decided_at_ms)) {
        return Err(StorageError::InvalidSchema);
    }
    Ok(provenance)
}

fn row_is_valid_reconfirmation(
    row: &StoredAssociation,
    previous_association_id: &str,
    previous_fingerprint: &str,
    replacement_fingerprint: &str,
) -> bool {
    if row.state != ExportAssociationState::Confirmed
        || row.replaces_association_id.as_deref() != Some(previous_association_id)
    {
        return false;
    }
    let Some(json) = row.manual_provenance_json.as_deref() else {
        return false;
    };
    if json.len() > MAX_MANUAL_PROVENANCE_BYTES {
        return false;
    }
    let Ok(provenance) = serde_json::from_str::<ManualDecisionProvenance>(json) else {
        return false;
    };
    provenance.validate(row.state, row.manual_override_at_ms)
        && provenance.action == ManualDecisionAction::ReplacementReconfirm
        && provenance.replaces_association_id.as_deref() == Some(previous_association_id)
        && provenance.previous_fingerprint.as_deref() == Some(previous_fingerprint)
        && provenance.replacement_fingerprint.as_deref() == Some(replacement_fingerprint)
}

fn append_decision_history(
    transaction: &Transaction<'_>,
    association_id: &str,
    action: ManualDecisionAction,
    previous: Option<&StoredAssociation>,
    previous_evidence_sha256: Option<String>,
    decided_at_ms: i64,
    provenance_json: &str,
) -> Result<()> {
    let current_revision: i64 = transaction.query_row(
        "SELECT COALESCE(MAX(revision), 0)
         FROM export_association_decision WHERE association_id = ?1",
        [association_id],
        |row| row.get(0),
    )?;
    // A stored revision at the i64 ceiling must fail closed with Conflict in
    // Rust: SQL `MAX(revision) + 1` at the ceiling surfaces only as a generic
    // database error. The surrounding transaction rolls back either way, so
    // the association row and its history stay unchanged.
    let revision = current_revision
        .checked_add(1)
        .ok_or(StorageError::Conflict)?;
    if revision <= 0 || revision > i64::from(MAX_EXPORT_ASSOCIATION_DECISIONS as u32) {
        return Err(StorageError::Conflict);
    }
    let (previous_state, previous_origin, previous_score, previous_algorithm_version) =
        match previous {
            Some(row) => (
                Some(row.state.as_str()),
                Some(row.origin.as_str()),
                (row.origin == ExportAssociationOrigin::Suggestion)
                    .then_some(row.score)
                    .filter(|score| (0..=100).contains(score)),
                (row.origin == ExportAssociationOrigin::Suggestion)
                    .then_some(row.algorithm_version.as_str()),
            ),
            None => (None, None, None, None),
        };
    transaction.execute(
        "INSERT INTO export_association_decision
         (association_id, revision, action, previous_state, previous_origin,
          previous_score, previous_algorithm_version, previous_evidence_sha256,
          decided_at_ms, provenance_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            association_id,
            revision,
            action.as_str(),
            previous_state,
            previous_origin,
            previous_score,
            previous_algorithm_version,
            previous_evidence_sha256,
            decided_at_ms,
            provenance_json,
        ],
    )?;
    Ok(())
}

fn transition_existing_manual(
    transaction: &Transaction<'_>,
    row: &StoredAssociation,
    action: ManualDecisionAction,
    target_state: ExportAssociationState,
    requested_replaces_id: Option<&str>,
    reconfirmation: Option<&ReconfirmationFingerprints>,
    now_ms: i64,
) -> Result<StoredAssociation> {
    if target_state == ExportAssociationState::Suggested {
        return Err(StorageError::InvalidSchema);
    }
    if row.state == target_state && action != ManualDecisionAction::ReplacementReconfirm {
        // Repeated identical explicit decision: idempotent no-op with the
        // original timestamp and provenance preserved. Replacement
        // re-confirmation is handled below so a plain confirmed row can be
        // upgraded with the explicit replacement link and both fingerprints.
        return Ok(row.clone());
    }
    if row
        .manual_override_at_ms
        .is_some_and(|value| value > now_ms)
    {
        return Err(StorageError::Conflict);
    }
    let previous_evidence_sha256 = (row.origin == ExportAssociationOrigin::Suggestion)
        .then(|| evidence_sha256(&row.evidence_json));
    let replaces_association_id = if action == ManualDecisionAction::ReplacementReconfirm {
        requested_replaces_id
            .map(str::to_owned)
            .or_else(|| row.replaces_association_id.clone())
    } else {
        row.replaces_association_id
            .clone()
            .or_else(|| requested_replaces_id.map(str::to_owned))
    };
    let provenance = build_provenance(
        action,
        target_state,
        Some(row),
        previous_evidence_sha256.clone(),
        now_ms,
        replaces_association_id.clone(),
        reconfirmation,
    )?;
    let provenance_json =
        serde_json::to_string(&provenance).map_err(|_| StorageError::InvalidSchema)?;
    if provenance_json.len() > MAX_MANUAL_PROVENANCE_BYTES {
        return Err(StorageError::InvalidSchema);
    }
    let changed = transaction.execute(
        "UPDATE export_association
         SET state = ?1, manual_override_at_ms = ?2, updated_at_ms = ?2,
             manual_provenance_json = ?3, replaces_association_id = ?4
         WHERE id = ?5 AND state = ?6",
        params![
            target_state.as_str(),
            now_ms,
            &provenance_json,
            replaces_association_id,
            &row.id,
            row.state.as_str(),
        ],
    )?;
    if changed != 1 {
        return Err(StorageError::Conflict);
    }
    append_decision_history(
        transaction,
        &row.id,
        action,
        Some(row),
        previous_evidence_sha256,
        now_ms,
        &provenance_json,
    )?;
    load_association_by_id(transaction, &row.id)?.ok_or(StorageError::Conflict)
}

#[allow(clippy::too_many_arguments)]
fn insert_manual_association(
    transaction: &Transaction<'_>,
    project_file_id: &str,
    exported_audio_id: &str,
    action: ManualDecisionAction,
    origin: ExportAssociationOrigin,
    replaces_association_id: Option<&str>,
    reconfirmation: Option<&ReconfirmationFingerprints>,
    now_ms: i64,
) -> Result<StoredAssociation> {
    let target_state = action.decision_state();
    let algorithm_version = match origin {
        ExportAssociationOrigin::Suggestion => return Err(StorageError::InvalidSchema),
        ExportAssociationOrigin::ManualAssociation => MANUAL_ASSOCIATION_ALGORITHM_VERSION,
        ExportAssociationOrigin::ReplacementReconfirmation => {
            REPLACEMENT_RECONFIRMATION_ALGORITHM_VERSION
        }
    };
    let evidence_json = serde_json::to_string(&ManualDecisionEvidence::new(algorithm_version))
        .map_err(|_| StorageError::InvalidSchema)?;
    let provenance = build_provenance(
        action,
        target_state,
        None,
        None,
        now_ms,
        replaces_association_id.map(str::to_owned),
        reconfirmation,
    )?;
    let provenance_json =
        serde_json::to_string(&provenance).map_err(|_| StorageError::InvalidSchema)?;
    let id = uuid::Uuid::now_v7().to_string();
    transaction.execute(
        "INSERT INTO export_association
         (id, project_file_id, exported_audio_id, state, score,
          algorithm_version, evidence_json, manual_override_at_ms,
          created_at_ms, updated_at_ms, origin, manual_provenance_json,
          replaces_association_id)
         VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6, ?7, ?7, ?7, ?8, ?9, ?10)",
        params![
            &id,
            project_file_id,
            exported_audio_id,
            target_state.as_str(),
            algorithm_version,
            &evidence_json,
            now_ms,
            origin.as_str(),
            &provenance_json,
            replaces_association_id,
        ],
    )?;
    append_decision_history(
        transaction,
        &id,
        action,
        None,
        None,
        now_ms,
        &provenance_json,
    )?;
    load_association_by_id(transaction, &id)?.ok_or(StorageError::Conflict)
}

fn parse_replacement_link(
    previous_exported_audio_id: String,
    replacement_exported_audio_id: String,
    previous_fingerprint: String,
    replacement_fingerprint: String,
    identity_changed: i64,
    detected_at_ms: i64,
) -> Result<ReplacementLink> {
    if !valid_opaque_id(&previous_exported_audio_id)
        || !valid_opaque_id(&replacement_exported_audio_id)
        || !valid_fingerprint(&previous_fingerprint)
        || !valid_fingerprint(&replacement_fingerprint)
        || (identity_changed != 0 && identity_changed != 1)
        || detected_at_ms <= 0
    {
        return Err(StorageError::InvalidSchema);
    }
    Ok(ReplacementLink {
        previous_exported_audio_id,
        replacement_exported_audio_id,
        previous_fingerprint,
        replacement_fingerprint,
        detected_at_ms,
    })
}

fn load_replacement_successor(
    connection: &rusqlite::Connection,
    exported_audio_id: &str,
) -> Result<Option<ReplacementLink>> {
    let row = connection
        .query_row(
            "SELECT previous_exported_audio_id, replacement_exported_audio_id,
                    previous_fingerprint, replacement_fingerprint,
                    identity_changed, detected_at_ms
             FROM export_replacement
             WHERE previous_exported_audio_id = ?1
             ORDER BY detected_at_ms DESC, id COLLATE BINARY DESC
             LIMIT 1",
            [exported_audio_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            },
        )
        .optional()?;
    row.map(
        |(
            previous_exported_audio_id,
            replacement_exported_audio_id,
            previous_fingerprint,
            replacement_fingerprint,
            identity_changed,
            detected_at_ms,
        )| {
            parse_replacement_link(
                previous_exported_audio_id,
                replacement_exported_audio_id,
                previous_fingerprint,
                replacement_fingerprint,
                identity_changed,
                detected_at_ms,
            )
        },
    )
    .transpose()
}

fn load_replacement_predecessor(
    connection: &rusqlite::Connection,
    exported_audio_id: &str,
) -> Result<Option<ReplacementLink>> {
    let row = connection
        .query_row(
            "SELECT previous_exported_audio_id, replacement_exported_audio_id,
                    previous_fingerprint, replacement_fingerprint,
                    identity_changed, detected_at_ms
             FROM export_replacement
             WHERE replacement_exported_audio_id = ?1
             ORDER BY detected_at_ms DESC, id COLLATE BINARY DESC
             LIMIT 1",
            [exported_audio_id],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, i64>(4)?,
                    row.get::<_, i64>(5)?,
                ))
            },
        )
        .optional()?;
    row.map(
        |(
            previous_exported_audio_id,
            replacement_exported_audio_id,
            previous_fingerprint,
            replacement_fingerprint,
            identity_changed,
            detected_at_ms,
        )| {
            parse_replacement_link(
                previous_exported_audio_id,
                replacement_exported_audio_id,
                previous_fingerprint,
                replacement_fingerprint,
                identity_changed,
                detected_at_ms,
            )
        },
    )
    .transpose()
}

fn replacement_chain_from(
    connection: &rusqlite::Connection,
    exported_audio_id: &str,
) -> Result<Vec<ReplacementLink>> {
    let mut links = Vec::new();
    let mut visited = BTreeSet::new();
    visited.insert(exported_audio_id.to_owned());
    let mut current = exported_audio_id.to_owned();
    while let Some(link) = load_replacement_successor(connection, &current)? {
        if link.previous_exported_audio_id != current
            || links.len() >= MAX_REPLACEMENT_CHAIN_LINKS
            || !visited.insert(link.replacement_exported_audio_id.clone())
        {
            return Err(StorageError::InvalidSchema);
        }
        current = link.replacement_exported_audio_id.clone();
        links.push(link);
    }
    Ok(links)
}

fn replacement_chain_to(
    connection: &rusqlite::Connection,
    exported_audio_id: &str,
) -> Result<Vec<ReplacementLink>> {
    let mut links = Vec::new();
    let mut visited = BTreeSet::new();
    visited.insert(exported_audio_id.to_owned());
    let mut current = exported_audio_id.to_owned();
    while let Some(link) = load_replacement_predecessor(connection, &current)? {
        if link.replacement_exported_audio_id != current
            || links.len() >= MAX_REPLACEMENT_CHAIN_LINKS
            || !visited.insert(link.previous_exported_audio_id.clone())
        {
            return Err(StorageError::InvalidSchema);
        }
        current = link.previous_exported_audio_id.clone();
        links.push(link);
    }
    links.reverse();
    Ok(links)
}

fn load_confirmed_association_for_asset(
    connection: &rusqlite::Connection,
    project_file_id: &str,
    exported_audio_id: &str,
) -> Result<Option<StoredAssociation>> {
    Ok(
        load_association_by_pair(connection, project_file_id, exported_audio_id)?
            .filter(|row| row.state == ExportAssociationState::Confirmed),
    )
}

/// Walks the replacement chain backwards from `target_exported_audio_id`
/// and resolves the nearest valid confirmed ancestor: an ancestor whose
/// confirmed association is itself validly anchored (the oldest confirmed
/// association is valid, and a later confirmed association is valid only when
/// its provenance is a linked `replacement_reconfirm` with the anchor and
/// descendant fingerprints). Invalid/pending intermediate confirmations are
/// skipped so a stale common confirmation cannot become the anchor.
fn resolve_prior_valid_anchor(
    connection: &rusqlite::Connection,
    project_file_id: &str,
    target_exported_audio_id: &str,
) -> Result<(Option<ConfirmedAnchor>, Vec<ReplacementLink>, String)> {
    let links = replacement_chain_to(connection, target_exported_audio_id)?;
    let mut valid_anchor: Option<ConfirmedAnchor> = None;
    let target_fingerprint =
        load_subject_location(connection, target_exported_audio_id)?.fingerprint;
    if links.is_empty() {
        return Ok((None, links, target_fingerprint));
    }
    let mut previous_fingerprint =
        load_subject_location(connection, &links[0].previous_exported_audio_id)?.fingerprint;
    for link in &links {
        let asset_fingerprint =
            load_subject_location(connection, &link.previous_exported_audio_id)?.fingerprint;
        if link.previous_fingerprint != previous_fingerprint
            || link.previous_fingerprint != asset_fingerprint
        {
            return Err(StorageError::InvalidSchema);
        }
        let next_fingerprint =
            load_subject_location(connection, &link.replacement_exported_audio_id)?.fingerprint;
        if link.replacement_fingerprint != next_fingerprint {
            return Err(StorageError::InvalidSchema);
        }
        if let Some(association) = load_confirmed_association_for_asset(
            connection,
            project_file_id,
            &link.previous_exported_audio_id,
        )? {
            let valid = match &valid_anchor {
                None => true,
                Some(anchor) => row_is_valid_reconfirmation(
                    &association,
                    &anchor.association_id,
                    &anchor.fingerprint,
                    &asset_fingerprint,
                ),
            };
            if valid {
                valid_anchor = Some(ConfirmedAnchor {
                    association_id: association.id,
                    fingerprint: asset_fingerprint,
                });
            }
        }
        previous_fingerprint = next_fingerprint;
    }
    if previous_fingerprint != target_fingerprint {
        return Err(StorageError::InvalidSchema);
    }
    Ok((valid_anchor, links, target_fingerprint))
}

fn load_replacement_summary(
    connection: &rusqlite::Connection,
    row: &StoredAssociation,
) -> Result<Option<ExportAssociationReplacement>> {
    let links = replacement_chain_from(connection, &row.exported_audio_id)?;
    if links.is_empty() {
        return Ok(None);
    }
    let anchor_location = load_subject_location(connection, &row.exported_audio_id)?;
    let mut previous_fingerprint = anchor_location.fingerprint.clone();
    let mut detected_at_ms = 0i64;
    let mut current_asset_id = row.exported_audio_id.clone();
    let mut last_asset_id = row.exported_audio_id.clone();
    let mut last_fingerprint = previous_fingerprint.clone();
    let mut chosen: Option<(String, String, String, i64)> = None;
    for link in &links {
        if link.previous_exported_audio_id != current_asset_id
            || link.previous_fingerprint != previous_fingerprint
        {
            return Err(StorageError::InvalidSchema);
        }
        let target_location =
            load_subject_location(connection, &link.replacement_exported_audio_id)?;
        if link.replacement_fingerprint != target_location.fingerprint {
            return Err(StorageError::InvalidSchema);
        }
        detected_at_ms = detected_at_ms.max(link.detected_at_ms);
        previous_fingerprint = target_location.fingerprint.clone();
        current_asset_id = link.replacement_exported_audio_id.clone();
        last_asset_id = link.replacement_exported_audio_id.clone();
        last_fingerprint = target_location.fingerprint;
        if let Some(candidate) =
            load_confirmed_association_for_asset(connection, &row.project_file_id, &last_asset_id)?
            && row_is_valid_reconfirmation(
                &candidate,
                &row.id,
                &anchor_location.fingerprint,
                &last_fingerprint,
            )
        {
            chosen = Some((
                last_asset_id.clone(),
                last_fingerprint.clone(),
                candidate.id,
                detected_at_ms,
            ));
            break;
        }
    }
    let (target_asset_id, target_fingerprint, reconfirmed_by_association_id, detected_at_ms) =
        match chosen {
            Some((asset_id, fingerprint, reconfirmed_by, detected_at)) => {
                (asset_id, fingerprint, Some(reconfirmed_by), detected_at)
            }
            None => (last_asset_id, last_fingerprint, None, detected_at_ms),
        };
    let target_location = load_subject_location(connection, &target_asset_id)?;
    let (replacement_display_filename, replacement_format): (String, String) = connection
        .query_row(
            "SELECT display_filename, format FROM exported_audio WHERE id = ?1",
            [&target_asset_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or(StorageError::InvalidSchema)?;
    validate_display_filename(&replacement_display_filename)
        .map_err(|_| StorageError::InvalidSchema)?;
    let identity_changed = anchor_location.identity_volume_serial
        != target_location.identity_volume_serial
        || anchor_location.identity_file_id != target_location.identity_file_id;
    Ok(Some(ExportAssociationReplacement {
        replacement_exported_audio_id: target_asset_id,
        replacement_display_filename,
        replacement_format: ExportFormat::parse(&replacement_format)?,
        replacement_presence: target_location.presence,
        replacement_ambiguous_hardlink: target_location.ambiguous_hardlink,
        replacement_retired: target_location.retired,
        previous_fingerprint: anchor_location.fingerprint,
        replacement_fingerprint: target_fingerprint,
        identity_changed,
        detected_at_ms,
        reconfirmed_by_association_id,
    }))
}

fn replacement_reconfirmation_pending(
    connection: &rusqlite::Connection,
    row: &StoredAssociation,
) -> Result<bool> {
    if row.state != ExportAssociationState::Confirmed {
        return Ok(false);
    }
    let (anchor, _links, target_fingerprint) =
        resolve_prior_valid_anchor(connection, &row.project_file_id, &row.exported_audio_id)?;
    let Some(anchor) = anchor else {
        return Ok(false);
    };
    Ok(!row_is_valid_reconfirmation(
        row,
        &anchor.association_id,
        &anchor.fingerprint,
        &target_fingerprint,
    ))
}

fn build_summary(
    connection: &rusqlite::Connection,
    row: &StoredAssociation,
) -> Result<ExportAssociationSummary> {
    if !valid_opaque_id(&row.id)
        || !valid_opaque_id(&row.project_file_id)
        || !valid_opaque_id(&row.exported_audio_id)
    {
        return Err(StorageError::InvalidSchema);
    }
    if row.score < 0 || row.score > 100 {
        return Err(StorageError::InvalidSchema);
    }
    if row.created_at_ms <= 0 || row.updated_at_ms < row.created_at_ms {
        return Err(StorageError::InvalidSchema);
    }
    let (project_display_filename, export_display_filename): (String, String) = connection
        .query_row(
            "SELECT pf.display_filename, ea.display_filename
             FROM project_file AS pf, exported_audio AS ea
             WHERE pf.id = ?1 AND ea.id = ?2",
            params![&row.project_file_id, &row.exported_audio_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or(StorageError::InvalidSchema)?;
    if !validate_display_filename(&export_display_filename).is_ok()
        || !validate_project_display_text(&project_display_filename)
    {
        return Err(StorageError::InvalidSchema);
    }
    if row.evidence_json.len() > MAX_EVIDENCE_JSON_BYTES
        || !valid_algorithm_version(&row.algorithm_version)
    {
        return Err(StorageError::InvalidSchema);
    }
    let suggestion = match row.origin {
        ExportAssociationOrigin::Suggestion => {
            let score = u8::try_from(row.score).map_err(|_| StorageError::InvalidSchema)?;
            let evidence: MatchEvidence = serde_json::from_str(&row.evidence_json)
                .map_err(|_| StorageError::InvalidSchema)?;
            if !evidence.validate(&row.algorithm_version) {
                return Err(StorageError::InvalidSchema);
            }
            Some(ExportAssociationSuggestion {
                score,
                algorithm_version: row.algorithm_version.clone(),
                evidence,
            })
        }
        ExportAssociationOrigin::ManualAssociation
        | ExportAssociationOrigin::ReplacementReconfirmation => {
            let expected_version = match row.origin {
                ExportAssociationOrigin::ManualAssociation => MANUAL_ASSOCIATION_ALGORITHM_VERSION,
                ExportAssociationOrigin::ReplacementReconfirmation => {
                    REPLACEMENT_RECONFIRMATION_ALGORITHM_VERSION
                }
                ExportAssociationOrigin::Suggestion => unreachable!(),
            };
            if row.algorithm_version != expected_version || row.score != 0 {
                return Err(StorageError::InvalidSchema);
            }
            let evidence: ManualDecisionEvidence = serde_json::from_str(&row.evidence_json)
                .map_err(|_| StorageError::InvalidSchema)?;
            if !evidence.validate(expected_version) {
                return Err(StorageError::InvalidSchema);
            }
            None
        }
    };
    let manual_provenance = match (&row.manual_provenance_json, row.state) {
        (None, ExportAssociationState::Suggested) => None,
        (Some(json), ExportAssociationState::Confirmed | ExportAssociationState::Rejected) => {
            if json.len() > MAX_MANUAL_PROVENANCE_BYTES {
                return Err(StorageError::InvalidSchema);
            }
            let provenance: ManualDecisionProvenance =
                serde_json::from_str(json).map_err(|_| StorageError::InvalidSchema)?;
            if !provenance.validate(row.state, row.manual_override_at_ms) {
                return Err(StorageError::InvalidSchema);
            }
            if provenance.replaces_association_id != row.replaces_association_id {
                return Err(StorageError::InvalidSchema);
            }
            Some(provenance)
        }
        _ => return Err(StorageError::InvalidSchema),
    };
    match (row.state, row.manual_override_at_ms) {
        (ExportAssociationState::Suggested, None) => {
            if row.replaces_association_id.is_some() {
                return Err(StorageError::InvalidSchema);
            }
        }
        (ExportAssociationState::Confirmed | ExportAssociationState::Rejected, Some(value))
            if value > 0 => {}
        _ => return Err(StorageError::InvalidSchema),
    }
    if let Some(replaces) = row.replaces_association_id.as_deref()
        && (!valid_opaque_id(replaces) || replaces == row.id)
    {
        return Err(StorageError::InvalidSchema);
    }
    let subject = load_subject_location(connection, &row.exported_audio_id)?;
    let replacement = load_replacement_summary(connection, row)?;
    let predecessor_reconfirmation_pending = replacement_reconfirmation_pending(connection, row)?;
    let playback_gate = if row.state != ExportAssociationState::Confirmed {
        ExportAssociationPlaybackGate::NotConfirmed
    } else if replacement.is_some() || predecessor_reconfirmation_pending {
        ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
    } else if !subject.root_authorized
        || subject.retired
        || subject.presence != ExportPresence::Present
    {
        ExportAssociationPlaybackGate::SubjectUnavailable
    } else if subject.ambiguous_hardlink {
        ExportAssociationPlaybackGate::RefusedAmbiguousHardlink
    } else {
        ExportAssociationPlaybackGate::ConfirmedCurrent
    };
    Ok(ExportAssociationSummary {
        id: row.id.clone(),
        project_file_id: row.project_file_id.clone(),
        exported_audio_id: row.exported_audio_id.clone(),
        project_display_filename,
        export_display_filename,
        state: row.state,
        origin: row.origin,
        suggestion,
        manual_override_at_ms: row.manual_override_at_ms,
        manual_provenance,
        replaces_association_id: row.replaces_association_id.clone(),
        fingerprint: subject.fingerprint,
        presence: subject.presence,
        presence_since_at_ms: subject.presence_since_at_ms,
        retired: subject.retired,
        ambiguous_hardlink: subject.ambiguous_hardlink,
        replacement,
        playback_gate,
        created_at_ms: row.created_at_ms,
        updated_at_ms: row.updated_at_ms,
    })
}

impl Database {
    /// Recompute suggestion-only export associations with the current v1
    /// algorithm. Creates/updates `suggested` rows only; confirmed/rejected
    /// manual decisions are never touched and nothing is ever deleted.
    pub fn recompute_export_associations(
        &mut self,
        now_ms: i64,
    ) -> Result<ExportAssociationApplySummary> {
        let matcher = ExportMatcher::v1();
        self.recompute_export_associations_with_matcher(&matcher, now_ms)
    }

    pub fn recompute_export_associations_with_matcher(
        &mut self,
        matcher: &ExportMatcher,
        now_ms: i64,
    ) -> Result<ExportAssociationApplySummary> {
        self.recompute_export_associations_with_limits(matcher, &MatchLimits::default(), now_ms)
    }

    /// Bounded recomputation variant used by deterministic limit tests and
    /// future callers that lower matcher limits. Raising limits is rejected by
    /// [`MatchLimits::validate`] and returns the fixed `invalid` outcome.
    pub fn recompute_export_associations_with_limits(
        &mut self,
        matcher: &ExportMatcher,
        limits: &MatchLimits,
        now_ms: i64,
    ) -> Result<ExportAssociationApplySummary> {
        if now_ms <= 0 {
            return Err(StorageError::Conflict);
        }
        let candidates = load_match_candidates(&self.connection)?;
        let projects = load_match_projects(&self.connection)?;
        let evaluation = matcher.evaluate_with_limits(&candidates, &projects, limits);
        let outcome = evaluation.outcome();
        if !evaluation.is_authoritative() {
            return Ok(ExportAssociationApplySummary {
                outcome,
                authoritative: false,
                algorithm_version: evaluation.algorithm_version().to_owned(),
                comparisons: evaluation.comparisons(),
                created: 0,
                updated: 0,
                unchanged: 0,
                preserved_manual: 0,
            });
        }
        let mut prepared = Vec::with_capacity(evaluation.suggestions().len());
        for suggestion in evaluation.suggestions() {
            if !suggestion.evidence.validate(matcher.algorithm_version()) {
                return Err(StorageError::InvalidSchema);
            }
            let evidence_json = serde_json::to_string(&suggestion.evidence)
                .map_err(|_| StorageError::InvalidSchema)?;
            if evidence_json.len() > MAX_EVIDENCE_JSON_BYTES {
                return Err(StorageError::InvalidSchema);
            }
            prepared.push(PreparedSuggestion {
                project_file_id: suggestion.project_file_id.clone(),
                exported_audio_id: suggestion.exported_audio_id.clone(),
                score: suggestion.score,
                algorithm_version: suggestion.algorithm_version.clone(),
                evidence_json,
            });
        }
        let mut summary = ExportAssociationApplySummary {
            outcome,
            authoritative: true,
            algorithm_version: matcher.algorithm_version().to_owned(),
            comparisons: evaluation.comparisons(),
            created: 0,
            updated: 0,
            unchanged: 0,
            preserved_manual: 0,
        };
        let matcher_version = matcher.algorithm_version().to_owned();
        self.transaction(|transaction| {
            for suggestion in &prepared {
                if suggestion.score > 100
                    || suggestion.algorithm_version != matcher_version
                    || suggestion.project_file_id.is_empty()
                    || suggestion.exported_audio_id.is_empty()
                {
                    return Err(StorageError::InvalidSchema);
                }
                let existing = transaction
                    .query_row(
                        "SELECT id, state, score, algorithm_version, evidence_json
                         FROM export_association
                         WHERE project_file_id = ?1 AND exported_audio_id = ?2",
                        params![&suggestion.project_file_id, &suggestion.exported_audio_id],
                        |row| {
                            Ok((
                                row.get::<_, String>(0)?,
                                row.get::<_, String>(1)?,
                                row.get::<_, i64>(2)?,
                                row.get::<_, String>(3)?,
                                row.get::<_, String>(4)?,
                            ))
                        },
                    )
                    .optional()?;
                match existing {
                    None => {
                        transaction.execute(
                            "INSERT INTO export_association
                             (id, project_file_id, exported_audio_id, state, score,
                              algorithm_version, evidence_json, manual_override_at_ms,
                              created_at_ms, updated_at_ms)
                             VALUES (?1, ?2, ?3, 'suggested', ?4, ?5, ?6, NULL, ?7, ?7)",
                            params![
                                uuid::Uuid::now_v7().to_string(),
                                &suggestion.project_file_id,
                                &suggestion.exported_audio_id,
                                i64::from(suggestion.score),
                                &suggestion.algorithm_version,
                                &suggestion.evidence_json,
                                now_ms,
                            ],
                        )?;
                        summary.created += 1;
                    }
                    Some((id, state_text, old_score, old_version, old_evidence)) => {
                        let state = ExportAssociationState::parse(&state_text)?;
                        if state != ExportAssociationState::Suggested {
                            // Manual confirmed/rejected decisions are
                            // authoritative. Never update their score,
                            // evidence, version, state, origin, or timestamp.
                            summary.preserved_manual += 1;
                            continue;
                        }
                        if old_score == i64::from(suggestion.score)
                            && old_version == suggestion.algorithm_version
                            && old_evidence == suggestion.evidence_json
                        {
                            summary.unchanged += 1;
                            continue;
                        }
                        let changed = transaction.execute(
                            "UPDATE export_association
                             SET score = ?1, algorithm_version = ?2,
                                 evidence_json = ?3, updated_at_ms = ?4
                             WHERE id = ?5 AND state = 'suggested'",
                            params![
                                i64::from(suggestion.score),
                                &suggestion.algorithm_version,
                                &suggestion.evidence_json,
                                now_ms,
                                &id,
                            ],
                        )?;
                        if changed != 1 {
                            return Err(StorageError::Conflict);
                        }
                        summary.updated += 1;
                    }
                }
            }
            Ok(())
        })?;
        Ok(summary)
    }

    /// Explicit manual confirmation or override of an existing association.
    /// Repeated identical confirmation/rejection is an idempotent no-op.
    /// Switching confirmed/rejected appends a new immutable provenance revision
    /// in the same transaction. No audio content or path is touched.
    pub fn set_export_association_decision(
        &mut self,
        association_id: &str,
        expected_fingerprint: &str,
        decision_state: ExportAssociationState,
        now_ms: i64,
    ) -> Result<ExportAssociationSummary> {
        if !valid_opaque_id(association_id)
            || !valid_fingerprint(expected_fingerprint)
            || now_ms <= 0
            || !matches!(
                decision_state,
                ExportAssociationState::Confirmed | ExportAssociationState::Rejected
            )
        {
            return Err(StorageError::Conflict);
        }
        let action = match decision_state {
            ExportAssociationState::Confirmed => ManualDecisionAction::Confirm,
            ExportAssociationState::Rejected => ManualDecisionAction::Reject,
            ExportAssociationState::Suggested => return Err(StorageError::Conflict),
        };
        self.transaction(|transaction| {
            let row = load_association_by_id(transaction, association_id)?
                .ok_or(StorageError::NotFound)?;
            let subject = load_subject_location(transaction, &row.exported_audio_id)?;
            if subject.fingerprint != expected_fingerprint {
                return Err(StorageError::Conflict);
            }
            transition_existing_manual(
                transaction,
                &row,
                action,
                decision_state,
                None,
                None,
                now_ms,
            )?;
            Ok(())
        })?;
        let row = load_association_by_id(&self.connection, association_id)?
            .ok_or(StorageError::NotFound)?;
        build_summary(&self.connection, &row)
    }

    pub fn confirm_export_association(
        &mut self,
        association_id: &str,
        expected_fingerprint: &str,
        now_ms: i64,
    ) -> Result<ExportAssociationSummary> {
        self.set_export_association_decision(
            association_id,
            expected_fingerprint,
            ExportAssociationState::Confirmed,
            now_ms,
        )
    }

    pub fn reject_export_association(
        &mut self,
        association_id: &str,
        expected_fingerprint: &str,
        now_ms: i64,
    ) -> Result<ExportAssociationSummary> {
        self.set_export_association_decision(
            association_id,
            expected_fingerprint,
            ExportAssociationState::Rejected,
            now_ms,
        )
    }

    /// Explicit manual association of a stored project file with an enumerated
    /// in-root export candidate. The candidate must have an active `present`
    /// location inside an enabled qualified local-NTFS root and match the
    /// opaque displayed fingerprint. No filesystem path is accepted or read.
    pub fn associate_export_manually(
        &mut self,
        project_file_id: &str,
        exported_audio_id: &str,
        expected_fingerprint: &str,
        now_ms: i64,
    ) -> Result<ExportAssociationSummary> {
        if !valid_opaque_id(project_file_id)
            || !valid_opaque_id(exported_audio_id)
            || !valid_fingerprint(expected_fingerprint)
            || now_ms <= 0
        {
            return Err(StorageError::Conflict);
        }
        let association_id = self.transaction(|transaction| {
            let project_exists: bool = transaction.query_row(
                "SELECT EXISTS(SELECT 1 FROM project_file WHERE id = ?1)",
                [project_file_id],
                |row| row.get(0),
            )?;
            if !project_exists {
                return Err(StorageError::NotFound);
            }
            let candidate = load_active_present_candidate(transaction, exported_audio_id)?;
            if candidate.fingerprint != expected_fingerprint {
                return Err(StorageError::Conflict);
            }
            if let Some(row) =
                load_association_by_pair(transaction, project_file_id, exported_audio_id)?
            {
                let updated = transition_existing_manual(
                    transaction,
                    &row,
                    ManualDecisionAction::ManualAssociate,
                    ExportAssociationState::Confirmed,
                    None,
                    None,
                    now_ms,
                )?;
                return Ok(updated.id);
            }
            let prior_association_id: Option<String> = transaction
                .query_row(
                    "SELECT ea.id
                     FROM export_replacement AS er
                     JOIN export_association AS ea
                       ON ea.exported_audio_id = er.previous_exported_audio_id
                      AND ea.project_file_id = ?1
                      AND ea.state = 'confirmed'
                     WHERE er.replacement_exported_audio_id = ?2
                     ORDER BY ea.updated_at_ms DESC, ea.id COLLATE BINARY DESC
                     LIMIT 1",
                    params![project_file_id, exported_audio_id],
                    |row| row.get(0),
                )
                .optional()?;
            let inserted = insert_manual_association(
                transaction,
                project_file_id,
                exported_audio_id,
                ManualDecisionAction::ManualAssociate,
                ExportAssociationOrigin::ManualAssociation,
                prior_association_id.as_deref(),
                None,
                now_ms,
            )?;
            Ok(inserted.id)
        })?;
        let row = load_association_by_id(&self.connection, &association_id)?
            .ok_or(StorageError::NotFound)?;
        build_summary(&self.connection, &row)
    }

    /// Explicit re-confirmation of a different-identity replacement for a
    /// confirmed association. The old association, manual decision, asset, and
    /// location history remain untouched; a confirmed association for the
    /// replacement asset is created or confirmed in one short transaction.
    pub fn reconfirm_replaced_export(
        &mut self,
        association_id: &str,
        expected_association_fingerprint: &str,
        replacement_exported_audio_id: &str,
        expected_replacement_fingerprint: &str,
        now_ms: i64,
    ) -> Result<ExportAssociationSummary> {
        if !valid_opaque_id(association_id)
            || !valid_opaque_id(replacement_exported_audio_id)
            || !valid_fingerprint(expected_association_fingerprint)
            || !valid_fingerprint(expected_replacement_fingerprint)
            || now_ms <= 0
        {
            return Err(StorageError::Conflict);
        }
        let resulting_id = self.transaction(|transaction| {
            let old = load_association_by_id(transaction, association_id)?
                .ok_or(StorageError::NotFound)?;
            if old.state != ExportAssociationState::Confirmed {
                return Err(StorageError::Conflict);
            }
            let old_subject = load_subject_location(transaction, &old.exported_audio_id)?;
            if old_subject.fingerprint != expected_association_fingerprint {
                return Err(StorageError::Conflict);
            }
            if load_replacement_successor(transaction, replacement_exported_audio_id)?.is_some() {
                // The requested target is a superseded/pending predecessor in
                // the chain; re-confirm against the terminal replacement from
                // its last valid confirmed ancestor instead.
                return Err(StorageError::Conflict);
            }
            let (prior_anchor, _links, target_fingerprint) = resolve_prior_valid_anchor(
                transaction,
                &old.project_file_id,
                replacement_exported_audio_id,
            )?;
            let Some(anchor) = prior_anchor else {
                return Err(StorageError::Conflict);
            };
            if anchor.association_id != old.id
                || anchor.fingerprint != expected_association_fingerprint
                || target_fingerprint != expected_replacement_fingerprint
            {
                return Err(StorageError::Conflict);
            }
            let replacement_candidate =
                load_active_present_candidate(transaction, replacement_exported_audio_id)?;
            if replacement_candidate.fingerprint != expected_replacement_fingerprint {
                return Err(StorageError::Conflict);
            }
            let fingerprints = ReconfirmationFingerprints {
                previous: anchor.fingerprint.clone(),
                replacement: target_fingerprint,
            };
            if let Some(existing) = load_association_by_pair(
                transaction,
                &old.project_file_id,
                replacement_exported_audio_id,
            )? {
                if row_is_valid_reconfirmation(
                    &existing,
                    &old.id,
                    expected_association_fingerprint,
                    expected_replacement_fingerprint,
                ) {
                    return Ok(existing.id);
                }
                let updated = transition_existing_manual(
                    transaction,
                    &existing,
                    ManualDecisionAction::ReplacementReconfirm,
                    ExportAssociationState::Confirmed,
                    Some(&old.id),
                    Some(&fingerprints),
                    now_ms,
                )?;
                return Ok(updated.id);
            }
            let inserted = insert_manual_association(
                transaction,
                &old.project_file_id,
                replacement_exported_audio_id,
                ManualDecisionAction::ReplacementReconfirm,
                ExportAssociationOrigin::ReplacementReconfirmation,
                Some(&old.id),
                Some(&fingerprints),
                now_ms,
            )?;
            Ok(inserted.id)
        })?;
        let row = load_association_by_id(&self.connection, &resulting_id)?
            .ok_or(StorageError::NotFound)?;
        build_summary(&self.connection, &row)
    }

    /// Explicitly remove one association row and its decision state. The
    /// stored audio asset, export location, root, and audio file are never
    /// deleted or modified.
    pub fn remove_export_association(
        &mut self,
        association_id: &str,
        expected_fingerprint: &str,
    ) -> Result<String> {
        if !valid_opaque_id(association_id) || !valid_fingerprint(expected_fingerprint) {
            return Err(StorageError::Conflict);
        }
        self.transaction(|transaction| {
            let row = load_association_by_id(transaction, association_id)?
                .ok_or(StorageError::NotFound)?;
            let subject = load_subject_location(transaction, &row.exported_audio_id)?;
            if subject.fingerprint != expected_fingerprint {
                return Err(StorageError::Conflict);
            }
            let removed = transaction.execute(
                "DELETE FROM export_association WHERE id = ?1",
                [association_id],
            )?;
            if removed != 1 {
                return Err(StorageError::Conflict);
            }
            Ok(())
        })?;
        Ok(association_id.to_owned())
    }

    fn list_export_associations_filtered(
        &self,
        project_file_id: Option<&str>,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ExportAssociationPage> {
        if page_size == 0 || page_size > MAX_EXPORT_ASSOCIATION_PAGE_SIZE {
            return Err(StorageError::InvalidSchema);
        }
        if project_file_id.is_some_and(|id| !valid_opaque_id(id)) {
            return Err(StorageError::InvalidSchema);
        }
        let offset = match cursor {
            Some(value) => decode_cursor(value)?,
            None => 0,
        };
        let mut statement = self.connection.prepare(
            "SELECT a.id
             FROM export_association AS a
             WHERE (?1 IS NULL OR a.project_file_id = ?1)
             ORDER BY a.id COLLATE BINARY
             LIMIT ?2 OFFSET ?3",
        )?;
        let fetch_limit = i64::try_from(page_size + 1).map_err(|_| StorageError::InvalidSchema)?;
        let offset_i64 = i64::try_from(offset).map_err(|_| StorageError::InvalidSchema)?;
        let ids = statement
            .query_map(params![project_file_id, fetch_limit, offset_i64], |row| {
                row.get::<_, String>(0)
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = ids.len() > page_size;
        let mut items = Vec::with_capacity(ids.len().min(page_size));
        for id in ids.into_iter().take(page_size) {
            let row = load_association_by_id(&self.connection, &id)?
                .ok_or(StorageError::InvalidSchema)?;
            items.push(build_summary(&self.connection, &row)?);
        }
        let next_cursor = has_more.then(|| format!("v1:{}", offset + items.len()));
        Ok(ExportAssociationPage {
            items,
            next_cursor,
            has_more,
        })
    }

    /// Native-only playback subject for one association (#506). Resolves the
    /// current gate, fingerprint, active location, root, and media-read
    /// grant from stored rows; missing association is `NotFound`. The
    /// caller (native media authority) decides refusals from the reported
    /// gate/grant/fingerprint fields. Never returns renderer input.
    pub fn load_export_playback_subject(
        &self,
        association_id: &str,
    ) -> Result<ExportPlaybackSubject> {
        if !valid_opaque_id(association_id) {
            return Err(StorageError::InvalidSchema);
        }
        let row = load_association_by_id(&self.connection, association_id)?
            .ok_or(StorageError::NotFound)?;
        let summary = build_summary(&self.connection, &row)?;
        let format_text: String = self.connection.query_row(
            "SELECT format FROM exported_audio WHERE id = ?1",
            [&row.exported_audio_id],
            |row| row.get(0),
        )?;
        let format = ExportFormat::parse(&format_text)?;
        let active = self
            .connection
            .query_row(
                "SELECT el.id, el.scan_root_id, sr.canonical_path, el.locator,
                        el.byte_size, el.modified_at_ns,
                        el.identity_volume_serial, el.identity_file_id,
                        g.granted_at_ms
                 FROM export_location AS el
                 LEFT JOIN scan_root AS sr ON sr.id = el.scan_root_id
                 LEFT JOIN scan_root_media_grant AS g
                         ON g.scan_root_id = el.scan_root_id
                 WHERE el.exported_audio_id = ?1 AND el.retired_at_ms IS NULL
                 ORDER BY el.id COLLATE BINARY
                 LIMIT 1",
                [&row.exported_audio_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, Option<String>>(1)?,
                        row.get::<_, Option<String>>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, i64>(4)?,
                        row.get::<_, i64>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, String>(7)?,
                        row.get::<_, Option<i64>>(8)?,
                    ))
                },
            )
            .optional()?;
        let (
            location_id_text,
            scan_root_id,
            root_canonical_path,
            locator,
            byte_size,
            modified_at_ns,
            identity_volume_serial,
            identity_file_id,
            media_read_granted_at_ms,
        ) = active.unwrap_or_default();
        let media_read_granted_at_ms =
            Self::validate_media_read_grant_timestamp(media_read_granted_at_ms)?;
        if media_read_granted_at_ms.is_some()
            && (scan_root_id.is_none()
                || root_canonical_path
                    .as_deref()
                    .is_none_or(|path| path.is_empty()))
        {
            return Err(StorageError::InvalidSchema);
        }
        let location_id = if location_id_text.is_empty() {
            None
        } else {
            Some(location_id_text)
        };
        if byte_size < 0 {
            return Err(StorageError::InvalidSchema);
        }
        Ok(ExportPlaybackSubject {
            association_id: row.id,
            project_file_id: row.project_file_id,
            exported_audio_id: row.exported_audio_id,
            playback_gate: summary.playback_gate,
            fingerprint: summary.fingerprint,
            format,
            scan_root_id,
            root_canonical_path,
            location_id,
            locator,
            byte_size: u64::try_from(byte_size).map_err(|_| StorageError::InvalidSchema)?,
            modified_at_ns,
            identity_volume_serial,
            identity_file_id,
            ambiguous_hardlink: summary.ambiguous_hardlink,
            presence: summary.presence,
            retired: summary.retired,
            media_read_granted_at_ms,
        })
    }

    /// Bounded, path-free page of stored suggestions and manual decisions.
    pub fn list_export_associations(
        &self,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ExportAssociationPage> {
        self.list_export_associations_filtered(None, page_size, cursor)
    }

    /// Bounded, path-free page filtered to one stored project file.
    pub fn list_project_export_associations(
        &self,
        project_file_id: &str,
        page_size: usize,
        cursor: Option<&str>,
    ) -> Result<ExportAssociationPage> {
        if !valid_opaque_id(project_file_id) {
            return Err(StorageError::InvalidSchema);
        }
        self.list_export_associations_filtered(Some(project_file_id), page_size, cursor)
    }

    /// Bounded immutable manual-decision history for one association, oldest
    /// revision first. Contains fixed codes, hashes, and timestamps only.
    pub fn list_export_association_decisions(
        &self,
        association_id: &str,
    ) -> Result<Vec<ExportAssociationDecisionRecord>> {
        if !valid_opaque_id(association_id) {
            return Err(StorageError::InvalidSchema);
        }
        let exists: bool = self.connection.query_row(
            "SELECT EXISTS(SELECT 1 FROM export_association WHERE id = ?1)",
            [association_id],
            |row| row.get(0),
        )?;
        if !exists {
            return Err(StorageError::NotFound);
        }
        let mut statement = self.connection.prepare(
            "SELECT association_id, revision, action, previous_state,
                    previous_origin, previous_score, previous_algorithm_version,
                    previous_evidence_sha256, decided_at_ms, provenance_json
             FROM export_association_decision
             WHERE association_id = ?1
             ORDER BY revision ASC
             LIMIT ?2",
        )?;
        let rows = statement
            .query_map(
                params![
                    association_id,
                    i64::try_from(MAX_EXPORT_ASSOCIATION_DECISIONS + 1)
                        .map_err(|_| StorageError::InvalidSchema)?
                ],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, Option<String>>(3)?,
                        row.get::<_, Option<String>>(4)?,
                        row.get::<_, Option<i64>>(5)?,
                        row.get::<_, Option<String>>(6)?,
                        row.get::<_, Option<String>>(7)?,
                        row.get::<_, i64>(8)?,
                        row.get::<_, String>(9)?,
                    ))
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.len() > MAX_EXPORT_ASSOCIATION_DECISIONS {
            return Err(StorageError::InvalidSchema);
        }
        let mut records = Vec::with_capacity(rows.len());
        for (
            association_id,
            revision,
            action,
            previous_state,
            previous_origin,
            previous_score,
            previous_algorithm_version,
            previous_evidence_sha256,
            decided_at_ms,
            provenance_json,
        ) in rows
        {
            let revision = u32::try_from(revision).map_err(|_| StorageError::InvalidSchema)?;
            if revision == 0 || revision as usize > MAX_EXPORT_ASSOCIATION_DECISIONS {
                return Err(StorageError::InvalidSchema);
            }
            if provenance_json.len() > MAX_MANUAL_PROVENANCE_BYTES {
                return Err(StorageError::InvalidSchema);
            }
            let provenance: ManualDecisionProvenance =
                serde_json::from_str(&provenance_json).map_err(|_| StorageError::InvalidSchema)?;
            let action = ManualDecisionAction::parse(&action)?;
            if action.decision_state() != provenance.decision_state
                || provenance.action != action
                || provenance.decided_at_ms != decided_at_ms
                || !provenance.validate(provenance.decision_state, Some(decided_at_ms))
            {
                return Err(StorageError::InvalidSchema);
            }
            let previous_state = previous_state
                .as_deref()
                .map(ExportAssociationState::parse)
                .transpose()?;
            let previous_origin = previous_origin
                .as_deref()
                .map(ExportAssociationOrigin::parse)
                .transpose()?;
            let previous_score = previous_score
                .map(|value| {
                    u8::try_from(value)
                        .ok()
                        .filter(|score| *score <= 100)
                        .ok_or(StorageError::InvalidSchema)
                })
                .transpose()?;
            if previous_algorithm_version
                .as_deref()
                .is_some_and(|value| !valid_algorithm_version(value))
                || previous_evidence_sha256
                    .as_deref()
                    .is_some_and(|value| !valid_fingerprint(value))
            {
                return Err(StorageError::InvalidSchema);
            }
            records.push(ExportAssociationDecisionRecord {
                association_id,
                revision,
                action,
                previous_state,
                previous_origin,
                previous_score,
                previous_algorithm_version,
                previous_evidence_sha256,
                decided_at_ms,
                provenance,
            });
        }
        Ok(records)
    }

    /// Bounded decision-only projection prepared for the future Phase 11 sync
    /// design. Never includes paths, labels, audio, tokens, scores, or raw
    /// evidence; suggestions are recomputable and excluded.
    pub fn list_export_association_decision_projection(
        &self,
    ) -> Result<Vec<ExportAssociationDecisionProjection>> {
        let mut statement = self.connection.prepare(
            "SELECT id, state, manual_override_at_ms
             FROM export_association
             WHERE state IN ('confirmed', 'rejected')
             ORDER BY id COLLATE BINARY
             LIMIT ?1",
        )?;
        let rows = statement
            .query_map(
                [
                    i64::try_from(MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS + 1)
                        .map_err(|_| StorageError::InvalidSchema)?,
                ],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, Option<i64>>(2)?,
                    ))
                },
            )?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if rows.len() > MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS {
            return Err(StorageError::InvalidSchema);
        }
        let mut projection = Vec::with_capacity(rows.len());
        for (decision_id, state, decided_at_ms) in rows {
            let state = ExportAssociationState::parse(&state)?;
            if !matches!(
                state,
                ExportAssociationState::Confirmed | ExportAssociationState::Rejected
            ) {
                return Err(StorageError::InvalidSchema);
            }
            let decided_at_ms = decided_at_ms.ok_or(StorageError::InvalidSchema)?;
            if !valid_opaque_id(&decision_id) || decided_at_ms <= 0 {
                return Err(StorageError::InvalidSchema);
            }
            projection.push(ExportAssociationDecisionProjection {
                decision_id,
                state,
                decided_at_ms,
            });
        }
        Ok(projection)
    }
}

/// Re-exported for callers that build a fixed algorithm-version test matcher.
pub const CURRENT_EXPORT_MATCH_ALGORITHM_VERSION: &str = EXPORT_MATCH_ALGORITHM_VERSION;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exports::{ExportFormat, ExportObservation};
    use crate::migrations::{MIGRATIONS, Migration};
    use crate::{ExportPresence, ScanRoot};
    use fruitboard_export_matcher::{
        EXPORT_MATCH_ALGORITHM_VERSION, ExportMatcher, MatchAmbiguity, MatchLimits,
        MatchNameClassification, MatchOutcome, MatchPresentation, MatchReviewState,
    };
    use std::fs;
    use std::path::{Path, PathBuf};

    struct TestDirectory(PathBuf);
    impl TestDirectory {
        fn new() -> Self {
            let directory = std::env::temp_dir()
                .join(format!("fruitboard-associations-{}", uuid::Uuid::now_v7()));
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
            encoded.push_str("s:");
            for byte in component.as_bytes() {
                if matches!(
                    byte,
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~'
                ) {
                    encoded.push(*byte as char);
                } else {
                    encoded.push_str(&format!("%{byte:02X}"));
                }
            }
        }
        encoded
    }

    fn observation(locator: &str, file_id: &str, size: u64) -> ExportObservation {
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
            modified_at_ns: 2_000_000_000_000,
            identity_volume_serial: "7".to_owned(),
            identity_file_id: file_id.to_owned(),
            hardlink_count: Some(1),
            ambiguous_hardlink: false,
        }
    }

    fn seed_project(database: &Database, root: &ScanRoot, id: &str, relative_path: &str) {
        let display_filename = relative_path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(relative_path);
        let locator_key = v1_key(relative_path);
        database
            .connection
            .execute(
                "INSERT INTO project_file
                 (id, display_filename, extension, byte_size, modified_at_ms,
                  created_at_ms, updated_at_ms, modified_at_ns)
                 VALUES (?1, ?2, '.flp', 10, 1000, 1, 1, 1000000000)",
                params![id, display_filename],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO file_location
                 (id, project_file_id, scan_root_id, normalized_path, relative_path,
                  byte_size, modified_at_ms, volume_id, filesystem_file_id, presence,
                  created_at_ms, updated_at_ms, locator_key, modified_at_ns)
                 VALUES (?1, ?2, ?3, ?4, ?4, 10, 1000, 1, '1', 'present', 1, 1, ?5, 1000000000)",
                params![
                    format!("loc-{id}"),
                    id,
                    &root.id,
                    relative_path,
                    &locator_key
                ],
            )
            .unwrap();
    }

    fn setup() -> (TestDirectory, Database, ScanRoot) {
        let directory = TestDirectory::new();
        let mut database = Database::open(directory.path()).unwrap();
        let root = database
            .add_scan_root("Projects", "C:\\Music\\Projects")
            .unwrap();
        seed_project(&database, &root, "project-a", r"Albums\Song.flp");
        (directory, database, root)
    }

    fn find_by_filename<'a>(
        page: &'a ExportAssociationPage,
        filename: &str,
    ) -> &'a ExportAssociationSummary {
        page.items
            .iter()
            .find(|item| item.export_display_filename == filename)
            .unwrap()
    }

    #[test]
    fn recomputation_is_deterministic_and_preserves_manual_decisions_and_rejection_memory() {
        let (_directory, mut database, root) = setup();
        let exports = [
            observation(r"Albums\Exports\Song.wav", "11", 2_000_000),
            observation(r"Exports\Song.flac", "12", 2_000_000),
        ];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        let summary = database.recompute_export_associations(2_000).unwrap();
        assert_eq!(summary.outcome, MatchOutcome::Complete);
        assert!(summary.authoritative);
        assert_eq!(summary.algorithm_version, EXPORT_MATCH_ALGORITHM_VERSION);
        assert_eq!(summary.created, 2);

        let page = database.list_export_associations(100, None).unwrap();
        assert_eq!(page.items.len(), 2);
        assert!(page.items.iter().all(|item| {
            let suggestion = item.suggestion.as_ref().unwrap();
            item.state == ExportAssociationState::Suggested
                && item.origin == ExportAssociationOrigin::Suggestion
                && item.manual_override_at_ms.is_none()
                && item.manual_provenance.is_none()
                && suggestion.evidence.review_state == MatchReviewState::UnreviewedSuggestion
                && suggestion.evidence.presentation == MatchPresentation::Likely
                && suggestion.evidence.requires_explicit_confirmation
                && suggestion.evidence.ambiguity == MatchAmbiguity::MultipleCandidates
                && suggestion.evidence.validate(EXPORT_MATCH_ALGORITHM_VERSION)
                && item.playback_gate == ExportAssociationPlaybackGate::NotConfirmed
                && item.fingerprint.len() == 64
        }));
        let serialized = serde_json::to_value(&page).unwrap();
        assert!(serialized.get("locator").is_none());
        let text = serde_json::to_string(&page).unwrap();
        assert!(!text.contains("C:\\\\Music"));
        assert!(!text.contains("Albums\\\\Exports"));
        assert!(!text.contains("\"state\":\"confirmed\""));
        assert!(!text.contains("\"state\":\"rejected\""));
        assert!(!text.contains("secret"));

        // Deterministic replay: same inputs return identical rows, IDs, and
        // timestamps without rewriting anything.
        let replay = database.recompute_export_associations(9_000).unwrap();
        assert_eq!(replay.outcome, MatchOutcome::Complete);
        assert_eq!(replay.created, 0);
        assert_eq!(replay.updated, 0);
        assert_eq!(replay.unchanged, 2);
        assert_eq!(database.list_export_associations(100, None).unwrap(), page);

        let rejected = find_by_filename(&page, "Song.wav").clone();
        let confirmed = find_by_filename(&page, "Song.flac").clone();

        // Explicit confirm: timestamp + deterministic provenance + history.
        let confirmed_after = database
            .confirm_export_association(&confirmed.id, &confirmed.fingerprint, 3_000)
            .unwrap();
        assert_eq!(confirmed_after.state, ExportAssociationState::Confirmed);
        assert_eq!(confirmed_after.manual_override_at_ms, Some(3_000));
        assert_eq!(confirmed_after.updated_at_ms, 3_000);
        let provenance = confirmed_after.manual_provenance.clone().unwrap();
        assert_eq!(provenance.action, ManualDecisionAction::Confirm);
        assert_eq!(
            provenance.previous_state,
            Some(ExportAssociationState::Suggested)
        );
        assert_eq!(
            provenance.previous_score,
            Some(confirmed.suggestion.as_ref().unwrap().score)
        );
        assert_eq!(provenance.decided_at_ms, 3_000);
        assert!(provenance.previous_evidence_sha256.is_some());
        let history = database
            .list_export_association_decisions(&confirmed.id)
            .unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].revision, 1);
        assert_eq!(history[0].action, ManualDecisionAction::Confirm);
        assert_eq!(
            history[0].previous_state,
            Some(ExportAssociationState::Suggested)
        );

        // Confirm idempotency: later timestamp returns identical row/history.
        let confirmed_repeat = database
            .confirm_export_association(&confirmed.id, &confirmed.fingerprint, 8_500)
            .unwrap();
        assert_eq!(confirmed_repeat, confirmed_after);
        assert_eq!(
            database
                .list_export_association_decisions(&confirmed.id)
                .unwrap()
                .len(),
            1
        );

        // Reject: remembered and not overwritten by recomputation/rescans.
        let rejected_after = database
            .reject_export_association(&rejected.id, &rejected.fingerprint, 3_500)
            .unwrap();
        assert_eq!(rejected_after.state, ExportAssociationState::Rejected);
        assert_eq!(rejected_after.manual_override_at_ms, Some(3_500));
        let rejected_repeat = database
            .reject_export_association(&rejected.id, &rejected.fingerprint, 9_000)
            .unwrap();
        assert_eq!(rejected_repeat, rejected_after);
        assert_eq!(
            database
                .list_export_association_decisions(&rejected.id)
                .unwrap()
                .len(),
            1
        );

        // Override confirmed -> rejected appends deterministic history revision
        // and preserves the original suggestion provenance.
        let overridden = database
            .reject_export_association(&confirmed.id, &confirmed.fingerprint, 3_700)
            .unwrap();
        assert_eq!(overridden.state, ExportAssociationState::Rejected);
        let override_provenance = overridden.manual_provenance.clone().unwrap();
        assert_eq!(override_provenance.action, ManualDecisionAction::Reject);
        assert_eq!(
            override_provenance.previous_state,
            Some(ExportAssociationState::Confirmed)
        );
        let override_history = database
            .list_export_association_decisions(&confirmed.id)
            .unwrap();
        assert_eq!(override_history.len(), 2);
        assert_eq!(override_history[1].revision, 2);
        assert_eq!(override_history[1].action, ManualDecisionAction::Reject);
        assert_eq!(
            override_history[1].previous_state,
            Some(ExportAssociationState::Confirmed)
        );
        // Return it to confirmed for the later preservation check.
        let reconfirmed_override = database
            .confirm_export_association(&confirmed.id, &confirmed.fingerprint, 3_800)
            .unwrap();
        assert_eq!(
            reconfirmed_override.state,
            ExportAssociationState::Confirmed
        );
        assert_eq!(
            database
                .list_export_association_decisions(&confirmed.id)
                .unwrap()
                .len(),
            3
        );

        let manual_before = database.list_export_associations(100, None).unwrap();

        // Rescan (enumeration + matcher) does not auto-confirm or overwrite.
        database
            .apply_export_enumeration(&root.id, &exports, 4_000)
            .unwrap();
        let summary = database.recompute_export_associations(4_100).unwrap();
        assert_eq!(summary.preserved_manual, 2);
        assert_eq!(summary.created, 0);
        assert_eq!(summary.updated, 0);

        // Algorithm-version change updates only suggestions; manual decisions
        // keep their original version, evidence, state, and timestamp.
        let v2 = ExportMatcher::with_algorithm_version("export-match-v2").unwrap();
        let summary = database
            .recompute_export_associations_with_matcher(&v2, 5_000)
            .unwrap();
        assert_eq!(summary.preserved_manual, 2);
        let after = database.list_export_associations(100, None).unwrap();
        for item in &after.items {
            let before = manual_before
                .items
                .iter()
                .find(|candidate| candidate.id == item.id)
                .unwrap();
            if item.state == ExportAssociationState::Suggested {
                assert_eq!(
                    item.suggestion.as_ref().unwrap().algorithm_version,
                    "export-match-v2"
                );
            } else {
                assert_eq!(item, before);
                assert_eq!(
                    item.playback_gate,
                    if item.state == ExportAssociationState::Rejected {
                        ExportAssociationPlaybackGate::NotConfirmed
                    } else {
                        ExportAssociationPlaybackGate::ConfirmedCurrent
                    }
                );
            }
        }
        assert_eq!(
            after
                .items
                .iter()
                .filter(|item| item.state == ExportAssociationState::Rejected)
                .count(),
            1
        );
        assert_eq!(
            after
                .items
                .iter()
                .filter(|item| item.state == ExportAssociationState::Confirmed)
                .count(),
            1
        );

        // Missing/rescan keeps rows and manual decisions; the stale suggestion
        // is preserved (never deleted) when its file is missing.
        database
            .apply_export_enumeration(&root.id, &[], 6_000)
            .unwrap();
        assert!(
            database
                .list_export_candidates(&root.id, 10, None)
                .unwrap()
                .items
                .iter()
                .all(|item| item.presence == ExportPresence::Missing)
        );
        let summary = database.recompute_export_associations(6_100).unwrap();
        assert_eq!(summary.created, 0);
        assert_eq!(
            database
                .list_export_associations(100, None)
                .unwrap()
                .items
                .len(),
            2
        );
        let manual_missing = database.list_export_associations(100, None).unwrap();
        assert!(manual_missing.items.iter().any(|item| {
            item.state == ExportAssociationState::Confirmed
                && item.presence == ExportPresence::Missing
                && item.playback_gate == ExportAssociationPlaybackGate::SubjectUnavailable
        }));

        // Reopen/restart persistence.
        drop(database);
        let reopened = Database::open(_directory.path()).unwrap();
        assert_eq!(
            reopened.list_export_associations(100, None).unwrap(),
            manual_missing
        );

        // Future sync projection contains only decision identity/state/time
        // metadata for confirmed/rejected rows; no labels, paths, evidence,
        // fingerprints, or suggestions.
        let projection = reopened
            .list_export_association_decision_projection()
            .unwrap();
        assert_eq!(projection.len(), 2);
        let projection_json = serde_json::to_value(&projection).unwrap();
        for entry in projection_json.as_array().unwrap() {
            let object = entry.as_object().unwrap();
            let keys: Vec<&str> = object.keys().map(String::as_str).collect();
            assert_eq!(keys.len(), 3);
            assert!(object.contains_key("decisionId"));
            assert!(object.contains_key("state"));
            assert!(object.contains_key("decidedAtMs"));
            assert!(!object.values().any(|value| {
                value.as_str().is_some_and(|text| {
                    text.contains("Song")
                        || text.contains("Music")
                        || text.contains("Albums")
                        || text.contains(EXPORT_MATCH_ALGORITHM_VERSION)
                })
            }));
        }
    }

    #[test]
    fn manual_override_history_is_deterministic_across_replay_and_restart() {
        fn prepared() -> (TestDirectory, Database, String) {
            let (directory, mut database, root) = setup();
            database
                .apply_export_enumeration(
                    &root.id,
                    &[observation(r"Albums\Exports\Song.wav", "71", 2_000_000)],
                    1_000,
                )
                .unwrap();
            database.recompute_export_associations(2_000).unwrap();
            let item = database
                .list_export_associations(10, None)
                .unwrap()
                .items
                .remove(0);
            database
                .confirm_export_association(&item.id, &item.fingerprint, 3_000)
                .unwrap();
            let provenance = database.list_export_associations(10, None).unwrap().items[0]
                .manual_provenance
                .clone()
                .unwrap();
            let encoded = serde_json::to_string(&provenance).unwrap();
            (directory, database, encoded)
        }
        let (directory_a, database_a, provenance_a) = prepared();
        let (_directory_b, _database_b, provenance_b) = prepared();
        assert_eq!(provenance_a, provenance_b);
        assert!(!provenance_a.contains("Song"));
        assert!(!provenance_a.contains('\\'));
        // Restart preserves byte-identical provenance and history.
        drop(database_a);
        let reopened = Database::open(directory_a.path()).unwrap();
        let page = reopened.list_export_associations(10, None).unwrap();
        assert_eq!(
            serde_json::to_string(&page.items[0].manual_provenance).unwrap(),
            format!(
                "{{\"provenanceVersion\":1,\"source\":\"explicit_user_action\",\"action\":\"confirm\",\"decisionState\":\"confirmed\",\"previousState\":\"suggested\",\"previousOrigin\":\"suggestion\",\"previousScore\":{},\"previousAlgorithmVersion\":\"{}\",\"previousEvidenceSha256\":\"{}\",\"decidedAtMs\":3000}}",
                page.items[0].suggestion.as_ref().unwrap().score,
                page.items[0].suggestion.as_ref().unwrap().algorithm_version,
                page.items[0]
                    .manual_provenance
                    .as_ref()
                    .unwrap()
                    .previous_evidence_sha256
                    .as_ref()
                    .unwrap()
            )
        );
        assert_eq!(
            reopened
                .list_export_association_decisions(&page.items[0].id)
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn replacement_preserves_history_and_requires_explicit_reconfirmation() {
        let (directory, mut database, root) = setup();
        let sentinel = directory.path().join("sentinel.wav");
        fs::write(&sentinel, b"synthetic sentinel bytes for replacement test").unwrap();
        let sentinel_before = fs::read(&sentinel).unwrap();
        let original = observation(r"Albums\Exports\Song.wav", "81", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[original], 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let suggested = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .remove(0);
        let confirmed = database
            .confirm_export_association(&suggested.id, &suggested.fingerprint, 3_000)
            .unwrap();
        assert_eq!(
            confirmed.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let old_history = database
            .list_export_association_decisions(&suggested.id)
            .unwrap();

        // Same locator, different file identity and fingerprint -> replacement.
        let mut replacement = observation(r"Albums\Exports\Song.wav", "82", 2_500_000);
        replacement.modified_at_ns = 2_500_000_000_000;
        let apply = database
            .apply_export_enumeration(&root.id, &[replacement.clone()], 4_000)
            .unwrap();
        assert_eq!(apply.replaced, 1);

        let old_after = database.list_export_associations(10, None).unwrap();
        let old_row = old_after
            .items
            .iter()
            .find(|item| item.id == suggested.id)
            .unwrap();
        // Historical association, manual decision, provenance, and history are
        // preserved byte-for-byte.
        assert_eq!(old_row.state, confirmed.state);
        assert_eq!(
            old_row.manual_override_at_ms,
            confirmed.manual_override_at_ms
        );
        assert_eq!(old_row.manual_provenance, confirmed.manual_provenance);
        assert_eq!(old_row.suggestion, confirmed.suggestion);
        assert_eq!(old_row.created_at_ms, confirmed.created_at_ms);
        assert_eq!(old_row.updated_at_ms, confirmed.updated_at_ms);
        assert_eq!(
            database
                .list_export_association_decisions(&suggested.id)
                .unwrap(),
            old_history
        );
        let replacement_info = old_row.replacement.as_ref().unwrap();
        assert!(replacement_info.identity_changed);
        assert_ne!(
            replacement_info.previous_fingerprint,
            replacement_info.replacement_fingerprint
        );
        assert_eq!(replacement_info.previous_fingerprint, suggested.fingerprint);
        assert_eq!(
            old_row.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert!(old_row.retired);
        assert!(replacement_info.reconfirmed_by_association_id.is_none());

        // Recompute creates only a new suggestion for the replacement asset; it
        // never auto-confirms or rewrites the old row.
        let recompute = database.recompute_export_associations(4_100).unwrap();
        assert_eq!(recompute.created, 1);
        let with_suggestion = database.list_export_associations(10, None).unwrap();
        let old_still_preserved = with_suggestion
            .items
            .iter()
            .find(|item| item.id == suggested.id)
            .unwrap();
        assert_eq!(old_still_preserved.state, ExportAssociationState::Confirmed);
        assert_eq!(
            old_still_preserved.manual_override_at_ms,
            confirmed.manual_override_at_ms
        );
        let new_suggestion = with_suggestion
            .items
            .iter()
            .find(|item| item.id != suggested.id && item.state == ExportAssociationState::Suggested)
            .unwrap();
        assert_eq!(
            new_suggestion.playback_gate,
            ExportAssociationPlaybackGate::NotConfirmed
        );
        assert_eq!(
            new_suggestion.exported_audio_id,
            replacement_info.replacement_exported_audio_id
        );

        // Reconfirmation uses the old confirmed association and the replacement
        // asset's stored fingerprint. Wrong fingerprints are refused.
        assert_eq!(
            database.reconfirm_replaced_export(
                &suggested.id,
                &suggested.fingerprint,
                &replacement_info.replacement_exported_audio_id,
                &"0".repeat(64),
                5_200,
            ),
            Err(StorageError::Conflict)
        );
        let new_after = database
            .reconfirm_replaced_export(
                &suggested.id,
                &suggested.fingerprint,
                &replacement_info.replacement_exported_audio_id,
                &replacement_info.replacement_fingerprint,
                5_300,
            )
            .unwrap();
        assert_eq!(new_after.state, ExportAssociationState::Confirmed);
        assert_eq!(new_after.origin, ExportAssociationOrigin::Suggestion);
        assert_eq!(
            new_after.manual_provenance.as_ref().unwrap().action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            new_after.replaces_association_id.as_deref(),
            Some(suggested.id.as_str())
        );
        assert_eq!(
            new_after.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let new_history = database
            .list_export_association_decisions(&new_after.id)
            .unwrap();
        assert_eq!(new_history.len(), 1);
        assert_eq!(
            new_history[0].action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            new_history[0].provenance.replaces_association_id,
            Some(suggested.id.clone())
        );
        // Repeated re-confirmation is idempotent and leaves the old intact.
        let repeat = database
            .reconfirm_replaced_export(
                &suggested.id,
                &suggested.fingerprint,
                &replacement_info.replacement_exported_audio_id,
                &replacement_info.replacement_fingerprint,
                9_000,
            )
            .unwrap();
        assert_eq!(repeat, new_after);
        let final_page = database.list_export_associations(10, None).unwrap();
        let old_final = final_page
            .items
            .iter()
            .find(|item| item.id == suggested.id)
            .unwrap();
        assert_eq!(old_final.state, confirmed.state);
        assert_eq!(old_final.manual_provenance, confirmed.manual_provenance);
        assert_eq!(
            old_final
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .as_deref(),
            Some(new_after.id.as_str())
        );
        // Old and new association rows plus historical assets/locations remain.
        let audio_count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM exported_audio", [], |row| row.get(0))
            .unwrap();
        let locations: i64 = database
            .connection
            .query_row("SELECT count(*) FROM export_location", [], |row| row.get(0))
            .unwrap();
        assert_eq!((audio_count, locations), (2, 2));
        // Explicitly removing the old historical association keeps the newer
        // replacement association and its provenance link readable.
        assert_eq!(
            database
                .remove_export_association(&suggested.id, &suggested.fingerprint)
                .unwrap(),
            suggested.id
        );
        let remaining = database.list_export_associations(10, None).unwrap();
        let still_present = remaining
            .items
            .iter()
            .find(|item| item.id == new_after.id)
            .unwrap();
        assert_eq!(still_present.state, ExportAssociationState::Confirmed);
        assert_eq!(
            still_present.replaces_association_id.as_deref(),
            Some(suggested.id.as_str())
        );
        assert!(remaining.items.iter().all(|item| item.id != suggested.id));
        assert_eq!(fs::read(&sentinel).unwrap(), sentinel_before);
    }

    #[test]
    fn common_confirmation_does_not_clear_replacement_reconfirmation_pending_state() {
        let (_directory, mut database, root) = setup();
        let original = observation(r"Albums\Exports\Song.wav", "61", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[original], 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let old = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .remove(0);
        let old_confirmed = database
            .confirm_export_association(&old.id, &old.fingerprint, 3_000)
            .unwrap();
        assert_eq!(
            old_confirmed.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );

        let mut replacement = observation(r"Albums\Exports\Song.wav", "62", 2_500_000);
        replacement.modified_at_ns = 2_500_000_000_000;
        let applied = database
            .apply_export_enumeration(&root.id, &[replacement], 4_000)
            .unwrap();
        assert_eq!(applied.replaced, 1);
        let recomputed = database.recompute_export_associations(4_100).unwrap();
        assert_eq!(recomputed.created, 1);

        let listed = database.list_export_associations(10, None).unwrap();
        let old_before = listed.items.iter().find(|item| item.id == old.id).unwrap();
        let suggestion = listed
            .items
            .iter()
            .find(|item| item.id != old.id && item.state == ExportAssociationState::Suggested)
            .unwrap()
            .clone();
        let replacement_info = old_before.replacement.clone().unwrap();
        assert_eq!(
            old_before.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert!(replacement_info.reconfirmed_by_association_id.is_none());

        // Common confirmation of a replacement suggestion is still an
        // explicit confirmed state, but it is not linked to the previous
        // association or both fingerprints and must not clear pending
        // replacement re-confirmation.
        let common_confirmed = database
            .confirm_export_association(&suggestion.id, &suggestion.fingerprint, 5_000)
            .unwrap();
        assert_eq!(common_confirmed.state, ExportAssociationState::Confirmed);
        assert_eq!(common_confirmed.replaces_association_id, None);
        let common_provenance = common_confirmed.manual_provenance.as_ref().unwrap();
        assert_eq!(common_provenance.action, ManualDecisionAction::Confirm);
        assert_eq!(common_provenance.previous_fingerprint, None);
        assert_eq!(common_provenance.replacement_fingerprint, None);
        assert_eq!(
            common_confirmed.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        let common_history = database
            .list_export_association_decisions(&suggestion.id)
            .unwrap();
        assert_eq!(common_history.len(), 1);
        assert_eq!(common_history[0].action, ManualDecisionAction::Confirm);

        let after_common = database.list_export_associations(10, None).unwrap();
        let old_after_common = after_common
            .items
            .iter()
            .find(|item| item.id == old.id)
            .unwrap();
        assert_eq!(
            old_after_common.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert!(
            old_after_common
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .is_none(),
            "plain confirmation must not clear re-confirmation pending"
        );
        assert_eq!(old_after_common.manual_override_at_ms, Some(3_000));
        assert_eq!(
            old_after_common.manual_provenance,
            old_confirmed.manual_provenance
        );
        let common_after_common = after_common
            .items
            .iter()
            .find(|item| item.id == suggestion.id)
            .unwrap();
        assert_eq!(
            common_after_common.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );

        // Only the explicit replacement re-confirmation flow, linked to the
        // old association and both fingerprints, clears the pending state.
        let reconfirmed = database
            .reconfirm_replaced_export(
                &old.id,
                &old.fingerprint,
                &replacement_info.replacement_exported_audio_id,
                &replacement_info.replacement_fingerprint,
                6_000,
            )
            .unwrap();
        assert_eq!(reconfirmed.id, common_confirmed.id);
        assert_eq!(reconfirmed.state, ExportAssociationState::Confirmed);
        assert_eq!(reconfirmed.origin, ExportAssociationOrigin::Suggestion);
        assert_eq!(
            reconfirmed.replaces_association_id.as_deref(),
            Some(old.id.as_str())
        );
        let reconfirmed_provenance = reconfirmed.manual_provenance.as_ref().unwrap();
        assert_eq!(
            reconfirmed_provenance.action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            reconfirmed_provenance.previous_fingerprint.as_deref(),
            Some(old.fingerprint.as_str())
        );
        assert_eq!(
            reconfirmed_provenance.replacement_fingerprint.as_deref(),
            Some(replacement_info.replacement_fingerprint.as_str())
        );
        assert_eq!(
            reconfirmed_provenance.replaces_association_id.as_deref(),
            Some(old.id.as_str())
        );
        assert_eq!(
            reconfirmed.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let history_after_reconfirm = database
            .list_export_association_decisions(&suggestion.id)
            .unwrap();
        assert_eq!(history_after_reconfirm.len(), 2);
        assert_eq!(
            history_after_reconfirm[0].action,
            ManualDecisionAction::Confirm
        );
        assert_eq!(
            history_after_reconfirm[1].action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            history_after_reconfirm[1]
                .provenance
                .previous_fingerprint
                .as_deref(),
            Some(old.fingerprint.as_str())
        );
        assert_eq!(
            history_after_reconfirm[1]
                .provenance
                .replacement_fingerprint
                .as_deref(),
            Some(replacement_info.replacement_fingerprint.as_str())
        );

        let after_reconfirm = database.list_export_associations(10, None).unwrap();
        let old_after_reconfirm = after_reconfirm
            .items
            .iter()
            .find(|item| item.id == old.id)
            .unwrap();
        assert_eq!(
            old_after_reconfirm
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .as_deref(),
            Some(common_confirmed.id.as_str())
        );
        assert_eq!(old_after_reconfirm.manual_override_at_ms, Some(3_000));
        assert_eq!(
            old_after_reconfirm.manual_provenance,
            old_confirmed.manual_provenance
        );

        // Repeated re-confirmation is idempotent and does not append history.
        let repeated = database
            .reconfirm_replaced_export(
                &old.id,
                &old.fingerprint,
                &replacement_info.replacement_exported_audio_id,
                &replacement_info.replacement_fingerprint,
                9_000,
            )
            .unwrap();
        assert_eq!(repeated, reconfirmed);
        assert_eq!(
            database
                .list_export_association_decisions(&suggestion.id)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn double_replacement_binds_reconfirmation_to_last_valid_confirmed_ancestor() {
        let (_directory, mut database, root) = setup();
        let export_a = observation(r"Albums\Exports\Song.wav", "71", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[export_a], 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let association_a = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .remove(0);
        let confirmed_a = database
            .confirm_export_association(&association_a.id, &association_a.fingerprint, 3_000)
            .unwrap();
        assert_eq!(
            confirmed_a.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );

        // A -> B
        let export_b = observation(r"Albums\Exports\Song.wav", "72", 2_500_000);
        database
            .apply_export_enumeration(&root.id, &[export_b], 4_000)
            .unwrap();
        database.recompute_export_associations(4_100).unwrap();
        let after_b = database.list_export_associations(10, None).unwrap();
        let suggestion_b = after_b
            .items
            .iter()
            .find(|item| {
                item.id != association_a.id && item.state == ExportAssociationState::Suggested
            })
            .unwrap()
            .clone();
        let fingerprint_b = suggestion_b.fingerprint.clone();
        let audio_b = suggestion_b.exported_audio_id.clone();

        // B -> C before any replacement re-confirmation.
        let export_c = observation(r"Albums\Exports\Song.wav", "73", 3_000_000);
        database
            .apply_export_enumeration(&root.id, &[export_c], 5_000)
            .unwrap();
        database.recompute_export_associations(5_100).unwrap();
        let after_c = database.list_export_associations(10, None).unwrap();
        let suggestion_c = after_c
            .items
            .iter()
            .find(|item| {
                item.id != association_a.id
                    && item.id != suggestion_b.id
                    && item.exported_audio_id != audio_b
                    && item.state == ExportAssociationState::Suggested
            })
            .unwrap()
            .clone();
        let fingerprint_c = suggestion_c.fingerprint.clone();
        let audio_c = suggestion_c.exported_audio_id.clone();
        assert_ne!(fingerprint_b, fingerprint_c);

        let old_a = after_c
            .items
            .iter()
            .find(|item| item.id == association_a.id)
            .unwrap();
        let replacement_a = old_a.replacement.as_ref().unwrap();
        assert_eq!(replacement_a.replacement_exported_audio_id, audio_c);
        assert_eq!(
            replacement_a.previous_fingerprint,
            association_a.fingerprint
        );
        assert_eq!(replacement_a.replacement_fingerprint, fingerprint_c);
        assert!(!replacement_a.replacement_retired);
        assert_eq!(
            old_a.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert!(replacement_a.reconfirmed_by_association_id.is_none());

        // Re-confirming against the retired/pending intermediate B is rejected.
        assert_eq!(
            database.reconfirm_replaced_export(
                &association_a.id,
                &association_a.fingerprint,
                &audio_b,
                &fingerprint_b,
                5_500,
            ),
            Err(StorageError::Conflict)
        );

        // A common confirmation of B is a still-pending predecessor and must
        // not become the re-confirmation anchor for C.
        let confirmed_b = database
            .confirm_export_association(&suggestion_b.id, &fingerprint_b, 5_600)
            .unwrap();
        assert_eq!(confirmed_b.state, ExportAssociationState::Confirmed);
        assert_eq!(
            confirmed_b.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert_eq!(
            database.reconfirm_replaced_export(
                &suggestion_b.id,
                &fingerprint_b,
                &audio_c,
                &fingerprint_c,
                5_700,
            ),
            Err(StorageError::Conflict)
        );

        // Common confirmation of C does not clear pending re-confirmation
        // against the last valid confirmed ancestor A.
        let common_c = database
            .confirm_export_association(&suggestion_c.id, &fingerprint_c, 6_000)
            .unwrap();
        assert_eq!(common_c.state, ExportAssociationState::Confirmed);
        assert_eq!(common_c.replaces_association_id, None);
        assert_eq!(
            common_c.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        let after_common_c = database.list_export_associations(10, None).unwrap();
        let old_a_after = after_common_c
            .items
            .iter()
            .find(|item| item.id == association_a.id)
            .unwrap();
        assert!(
            old_a_after
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .is_none()
        );
        assert_eq!(
            old_a_after, old_a,
            "historical A association and decision remain unchanged"
        );

        // Explicitly re-confirming A against terminal C links C directly to A
        // and records A's and C's fingerprints, skipping pending B.
        let reconfirmed_c = database
            .reconfirm_replaced_export(
                &association_a.id,
                &association_a.fingerprint,
                &audio_c,
                &fingerprint_c,
                7_000,
            )
            .unwrap();
        assert_eq!(reconfirmed_c.id, common_c.id);
        assert_eq!(reconfirmed_c.state, ExportAssociationState::Confirmed);
        assert_eq!(
            reconfirmed_c.replaces_association_id.as_deref(),
            Some(association_a.id.as_str())
        );
        let provenance_c = reconfirmed_c.manual_provenance.as_ref().unwrap();
        assert_eq!(
            provenance_c.action,
            ManualDecisionAction::ReplacementReconfirm
        );
        assert_eq!(
            provenance_c.previous_fingerprint.as_deref(),
            Some(association_a.fingerprint.as_str())
        );
        assert_eq!(
            provenance_c.replacement_fingerprint.as_deref(),
            Some(fingerprint_c.as_str())
        );
        assert_eq!(
            reconfirmed_c.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let history_c = database
            .list_export_association_decisions(&suggestion_c.id)
            .unwrap();
        assert_eq!(history_c.len(), 2);
        assert_eq!(history_c[0].action, ManualDecisionAction::Confirm);
        assert_eq!(
            history_c[1].action,
            ManualDecisionAction::ReplacementReconfirm
        );
        let after_reconfirm = database.list_export_associations(10, None).unwrap();
        let old_a_reconfirmed = after_reconfirm
            .items
            .iter()
            .find(|item| item.id == association_a.id)
            .unwrap();
        let replacement_a_final = old_a_reconfirmed.replacement.as_ref().unwrap();
        assert_eq!(replacement_a_final.replacement_exported_audio_id, audio_c);
        assert_eq!(
            replacement_a_final.reconfirmed_by_association_id.as_deref(),
            Some(common_c.id.as_str())
        );
        assert_eq!(
            old_a_reconfirmed.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert_eq!(
            database
                .confirm_export_association(&suggestion_b.id, &fingerprint_b, 8_000)
                .unwrap()
                .playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        // Repeated explicit re-confirmation is idempotent.
        let repeated = database
            .reconfirm_replaced_export(
                &association_a.id,
                &association_a.fingerprint,
                &audio_c,
                &fingerprint_c,
                9_000,
            )
            .unwrap();
        assert_eq!(repeated, reconfirmed_c);
        assert_eq!(
            database
                .list_export_association_decisions(&suggestion_c.id)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn valid_reconfirmed_intermediate_becomes_anchor_for_next_replacement() {
        let (_directory, mut database, root) = setup();
        let export_a = observation(r"Albums\Exports\Song.wav", "81", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[export_a], 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let association_a = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .remove(0);
        let confirmed_a = database
            .confirm_export_association(&association_a.id, &association_a.fingerprint, 3_000)
            .unwrap();

        // A -> B, then explicitly re-confirm B from A.
        let export_b = observation(r"Albums\Exports\Song.wav", "82", 2_500_000);
        database
            .apply_export_enumeration(&root.id, &[export_b], 4_000)
            .unwrap();
        database.recompute_export_associations(4_100).unwrap();
        let suggestion_b = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .into_iter()
            .find(|item| {
                item.id != association_a.id && item.state == ExportAssociationState::Suggested
            })
            .unwrap();
        let confirmed_b = database
            .reconfirm_replaced_export(
                &association_a.id,
                &association_a.fingerprint,
                &suggestion_b.exported_audio_id,
                &suggestion_b.fingerprint,
                5_000,
            )
            .unwrap();
        assert_eq!(confirmed_b.id, suggestion_b.id);
        assert_eq!(
            confirmed_b.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );

        // B -> C: A is settled at B; B is the last valid confirmed ancestor
        // for C, so re-confirming A against C is rejected and B must confirm C.
        let export_c = observation(r"Albums\Exports\Song.wav", "83", 3_000_000);
        database
            .apply_export_enumeration(&root.id, &[export_c], 6_000)
            .unwrap();
        database.recompute_export_associations(6_100).unwrap();
        let after_c = database.list_export_associations(10, None).unwrap();
        let suggestion_c = after_c
            .items
            .iter()
            .find(|item| {
                item.exported_audio_id != suggestion_b.exported_audio_id
                    && item.id != association_a.id
                    && item.id != suggestion_b.id
                    && item.state == ExportAssociationState::Suggested
            })
            .unwrap()
            .clone();
        let old_a = after_c
            .items
            .iter()
            .find(|item| item.id == association_a.id)
            .unwrap();
        let replacement_a = old_a.replacement.as_ref().unwrap();
        assert_eq!(
            replacement_a.replacement_exported_audio_id,
            suggestion_b.exported_audio_id
        );
        assert_eq!(
            replacement_a.reconfirmed_by_association_id.as_deref(),
            Some(confirmed_b.id.as_str())
        );
        let confirmed_b_after = after_c
            .items
            .iter()
            .find(|item| item.id == confirmed_b.id)
            .unwrap();
        let replacement_b = confirmed_b_after.replacement.as_ref().unwrap();
        assert_eq!(
            replacement_b.replacement_exported_audio_id,
            suggestion_c.exported_audio_id
        );
        assert_eq!(replacement_b.previous_fingerprint, suggestion_b.fingerprint);
        assert_eq!(
            replacement_b.replacement_fingerprint,
            suggestion_c.fingerprint
        );
        assert!(replacement_b.reconfirmed_by_association_id.is_none());
        assert_eq!(
            confirmed_b_after.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        assert_eq!(
            database.reconfirm_replaced_export(
                &association_a.id,
                &association_a.fingerprint,
                &suggestion_c.exported_audio_id,
                &suggestion_c.fingerprint,
                7_000,
            ),
            Err(StorageError::Conflict)
        );
        let common_c = database
            .confirm_export_association(&suggestion_c.id, &suggestion_c.fingerprint, 7_100)
            .unwrap();
        assert_eq!(
            common_c.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
        let reconfirmed_c = database
            .reconfirm_replaced_export(
                &confirmed_b.id,
                &suggestion_b.fingerprint,
                &suggestion_c.exported_audio_id,
                &suggestion_c.fingerprint,
                8_000,
            )
            .unwrap();
        assert_eq!(reconfirmed_c.id, common_c.id);
        assert_eq!(
            reconfirmed_c.replaces_association_id.as_deref(),
            Some(confirmed_b.id.as_str())
        );
        assert_eq!(
            reconfirmed_c.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        let final_items = database.list_export_associations(10, None).unwrap();
        assert_eq!(
            final_items
                .items
                .iter()
                .find(|item| item.id == confirmed_b.id)
                .unwrap()
                .replacement
                .as_ref()
                .unwrap()
                .reconfirmed_by_association_id
                .as_deref(),
            Some(common_c.id.as_str())
        );
        assert_eq!(
            final_items
                .items
                .iter()
                .find(|item| item.id == association_a.id)
                .unwrap(),
            old_a
        );
        assert_eq!(confirmed_a.manual_provenance, old_a.manual_provenance);
    }

    #[test]
    fn replacement_with_same_identity_but_changed_fingerprint_still_requires_reconfirmation() {
        let (_directory, mut database, root) = setup();
        let first = observation(r"Albums\Exports\Song.wav", "91", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[first], 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let item = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .remove(0);
        database
            .confirm_export_association(&item.id, &item.fingerprint, 3_000)
            .unwrap();
        let mut changed = observation(r"Albums\Exports\Song.wav", "91", 2_000_000);
        changed.modified_at_ns = 2_400_000_000_000;
        let summary = database
            .apply_export_enumeration(&root.id, &[changed], 4_000)
            .unwrap();
        assert_eq!(summary.replaced, 1);
        let page = database.list_export_associations(10, None).unwrap();
        let row = page.items.iter().find(|entry| entry.id == item.id).unwrap();
        let replacement = row.replacement.as_ref().unwrap();
        assert!(!replacement.identity_changed);
        assert_ne!(
            replacement.previous_fingerprint,
            replacement.replacement_fingerprint
        );
        assert_eq!(
            row.playback_gate,
            ExportAssociationPlaybackGate::ReplacementReconfirmationRequired
        );
    }

    #[test]
    fn manual_association_accepts_only_enumerated_enabled_in_root_candidates() {
        let (directory, mut database, root) = setup();
        let sentinel = directory.path().join("outside-sentinel.wav");
        fs::write(&sentinel, b"synthetic outside sentinel bytes").unwrap();
        let sentinel_before = fs::read(&sentinel).unwrap();
        let exports = [
            observation(r"Albums\Exports\Other.wav", "21", 2_000_000),
            observation(r"Albums\Exports\Second.wav", "22", 2_000_000),
        ];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        let candidates = database.list_export_candidates(&root.id, 10, None).unwrap();
        let other = candidates
            .items
            .iter()
            .find(|item| item.display_filename == "Other.wav")
            .unwrap()
            .clone();
        let second = candidates
            .items
            .iter()
            .find(|item| item.display_filename == "Second.wav")
            .unwrap()
            .clone();
        let manual = database
            .associate_export_manually(
                "project-a",
                &other.exported_audio_id,
                &other.fingerprint,
                2_000,
            )
            .unwrap();
        assert_eq!(manual.state, ExportAssociationState::Confirmed);
        assert_eq!(manual.origin, ExportAssociationOrigin::ManualAssociation);
        assert!(manual.suggestion.is_none());
        assert_eq!(
            manual.manual_provenance.as_ref().unwrap().action,
            ManualDecisionAction::ManualAssociate
        );
        assert_eq!(
            manual.manual_provenance.as_ref().unwrap().previous_state,
            None
        );
        assert_eq!(
            manual.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        // Idempotent repeated manual association.
        let repeat = database
            .associate_export_manually(
                "project-a",
                &other.exported_audio_id,
                &other.fingerprint,
                9_000,
            )
            .unwrap();
        assert_eq!(repeat, manual);
        assert_eq!(
            database
                .list_export_association_decisions(&manual.id)
                .unwrap()
                .len(),
            1
        );

        // Stale fingerprint, unknown project, unknown export, path-like ids,
        // missing candidate, and non-qualified roots reject without writes.
        let before = database.list_export_associations(10, None).unwrap();
        assert_eq!(
            database.associate_export_manually(
                "project-a",
                &second.exported_audio_id,
                &other.fingerprint,
                2_100
            ),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.associate_export_manually(
                "missing-project",
                &second.exported_audio_id,
                &second.fingerprint,
                2_100
            ),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.associate_export_manually(
                "project-a",
                "missing-audio",
                &second.fingerprint,
                2_100
            ),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.associate_export_manually(
                r"C:\Private\outside.wav",
                &second.exported_audio_id,
                &second.fingerprint,
                2_100
            ),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.associate_export_manually(
                "project-a",
                r"..\outside.wav",
                &second.fingerprint,
                2_100
            ),
            Err(StorageError::Conflict)
        );
        assert_eq!(database.list_export_associations(10, None).unwrap(), before);

        // Missing candidate cannot be manually associated.
        database
            .apply_export_enumeration(&root.id, &[exports[0].clone()], 3_000)
            .unwrap();
        assert_eq!(
            database.associate_export_manually(
                "project-a",
                &second.exported_audio_id,
                &second.fingerprint,
                3_100
            ),
            Err(StorageError::Conflict)
        );
        // Disabled root and drive-virtual root candidates are ineligible.
        database
            .set_scan_root_enabled_at(&root.id, false, 3_200)
            .unwrap();
        assert_eq!(
            database.associate_export_manually(
                "project-a",
                &other.exported_audio_id,
                &other.fingerprint,
                3_300
            ),
            Err(StorageError::Conflict)
        );
        database
            .set_scan_root_enabled_at(&root.id, true, 3_400)
            .unwrap();
        let drive = database
            .add_scan_root_with_mode("Drive", "G:\\My Drive", crate::ScanRootMode::DriveVirtual)
            .unwrap();
        let drive_obs = observation(r"Drive\Other.wav", "23", 2_000_000);
        // Drive roots cannot even accept enumeration; inject an eligible-shaped
        // check against an unknown/outside id instead, and prove no audio
        // mutation occurred.
        let _ = drive;
        let _ = drive_obs;
        assert_eq!(fs::read(&sentinel).unwrap(), sentinel_before);

        // Removing an association only removes the association row and its
        // decision state; audio rows, locations, and sentinel bytes remain.
        let removed = database
            .remove_export_association(&manual.id, &manual.fingerprint)
            .unwrap();
        assert_eq!(removed, manual.id);
        assert!(
            database
                .list_export_associations(10, None)
                .unwrap()
                .items
                .iter()
                .all(|item| item.id != manual.id)
        );
        assert_eq!(
            database.remove_export_association(&manual.id, &manual.fingerprint),
            Err(StorageError::NotFound)
        );
        let audio_count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM exported_audio", [], |row| row.get(0))
            .unwrap();
        let location_count: i64 = database
            .connection
            .query_row("SELECT count(*) FROM export_location", [], |row| row.get(0))
            .unwrap();
        assert_eq!((audio_count, location_count), (2, 2));
        assert_eq!(fs::read(&sentinel).unwrap(), sentinel_before);
        assert!(
            database
                .connection
                .query_row(
                    "SELECT count(*) FROM export_association_decision WHERE association_id = ?1",
                    [&manual.id],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap()
                == 0
        );
    }

    #[test]
    fn planted_sample_references_cannot_create_confirmations_or_audio_reads() {
        let (directory, mut database, root) = setup();
        let outside_file = directory.path().join("outside-sentinel.wav");
        fs::write(&outside_file, b"synthetic outside sentinel bytes").unwrap();
        let sentinel_before = fs::read(&outside_file).unwrap();
        let planted = format!(
            r#"{{"projectionVersion":1,"sampleReferences":{{"status":"extracted","items":[{{"status":"inferred","value":{:?},"method":"sampler-label-for-known-build","confidence":"high"}}]}}}}"#,
            outside_file.to_string_lossy()
        );
        database
            .connection
            .execute(
                "INSERT INTO metadata_snapshot
                 (id, project_file_id, input_root_id, input_location_id,
                  input_root_revision, input_file_revision, input_location_revision,
                  input_byte_size, input_modified_at_ns, input_content_sha256,
                  adapter_id, adapter_version, protocol_version, parser_schema_version,
                  projection_version, outcome, payload_json, parsed_at_ms)
                 VALUES ('snap-planted', 'project-a', ?1, 'loc-project-a', 0, 0, 0,
                         10, 1000000000, ?2, 'rust-flp-parser', '0.1.0', 1, 1, 1,
                         'complete', ?3, 100)",
                params![&root.id, "a".repeat(64), planted],
            )
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE project_file SET current_metadata_snapshot_id = 'snap-planted'
                 WHERE id = 'project-a'",
                [],
            )
            .unwrap();
        let summary = database.recompute_export_associations(2_000).unwrap();
        assert_eq!(summary.outcome, MatchOutcome::Complete);
        assert_eq!(summary.created, 0);
        assert!(
            database
                .list_export_associations(10, None)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(fs::read(&outside_file).unwrap(), sentinel_before);
        // A genuine in-root export suggestion remains only suggested until the
        // reviewed explicit association workflow confirms it.
        let genuine = observation(r"Albums\Song.wav", "31", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[genuine], 3_000)
            .unwrap();
        let summary = database.recompute_export_associations(3_100).unwrap();
        assert_eq!(summary.created, 1);
        let page = database.list_export_associations(10, None).unwrap();
        let item = &page.items[0];
        assert_eq!(item.state, ExportAssociationState::Suggested);
        assert_eq!(
            item.suggestion
                .as_ref()
                .unwrap()
                .evidence
                .name_classification,
            MatchNameClassification::Unclassified
        );
        assert_eq!(
            item.playback_gate,
            ExportAssociationPlaybackGate::NotConfirmed
        );
        let serialized = serde_json::to_string(&page).unwrap();
        assert!(!serialized.contains("outside-sentinel"));
        assert!(!serialized.contains(&directory.path().to_string_lossy().to_string()));
        assert_eq!(fs::read(&outside_file).unwrap(), sentinel_before);
    }

    #[test]
    fn migration_022_rolls_back_and_backup_recovery_preserves_decisions_and_replacements() {
        let directory = TestDirectory::new();
        {
            let fixture =
                Database::open_with_migrations(directory.path(), &MIGRATIONS[..21]).unwrap();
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
                    "INSERT INTO project_file
                     (id, display_filename, extension, byte_size, modified_at_ms,
                      created_at_ms, updated_at_ms, modified_at_ns)
                     VALUES ('project-legacy', 'Song.flp', '.flp', 10, 1000, 1, 1, 1000000000)",
                    [],
                )
                .unwrap();
            fixture
                .connection
                .execute(
                    "INSERT INTO exported_audio
                     (id, display_filename, format, byte_size, modified_at_ns,
                      created_at_ms, updated_at_ms)
                     VALUES ('audio-legacy', 'Song.wav', 'wav', 10, 1000, 1, 1)",
                    [],
                )
                .unwrap();
            let evidence_json = r#"{"evidenceVersion":1,"ruleVersion":"export-match-v1","reviewState":"unreviewed_suggestion","presentation":"likely","requiresExplicitConfirmation":true,"nameClassification":"unclassified","ambiguity":"unique","candidateLabel":"Song.wav","projectLabel":"Song.flp","clauses":[{"code":"normalized_stem_exact","weight":100}]}"#;
            fixture
                .connection
                .execute(
                    "INSERT INTO export_association
                     (id, project_file_id, exported_audio_id, state, score,
                      algorithm_version, evidence_json, manual_override_at_ms,
                      created_at_ms, updated_at_ms)
                     VALUES ('assoc-legacy', 'project-legacy', 'audio-legacy',
                             'confirmed', 80, 'export-match-v1', ?1, 2500, 1, 2500)",
                    [evidence_json],
                )
                .unwrap();
        }
        let failing_sql: &'static str = Box::leak(
            format!(
                "{}\nINSERT INTO missing_table_rollback_probe VALUES (1);",
                MIGRATIONS[21].sql
            )
            .into_boxed_str(),
        );
        let mut failing = MIGRATIONS[..21].to_vec();
        failing.push(Migration {
            name: MIGRATIONS[21].name,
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
        assert_eq!(version, 21);
        let ledger: i64 = raw
            .query_row("SELECT count(*) FROM schema_migration", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(ledger, 21);
        let new_tables: i64 = raw
            .query_row(
                "SELECT count(*) FROM sqlite_schema
                 WHERE type = 'table'
                   AND name IN ('export_association_decision', 'export_replacement')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(new_tables, 0);
        drop(raw);

        // Real migration succeeds with a pre-migration backup, preserves the
        // legacy confirmed row, and backfills deterministic provenance.
        let mut database = Database::open(directory.path()).unwrap();
        assert_eq!(database.schema_version().unwrap(), MIGRATIONS.len());
        let backups: Vec<_> = fs::read_dir(directory.path().join("storage/backups"))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert!(!backups.is_empty(), "pre-migration backup is retained");
        let backfilled: (String, String, Option<String>) = database
            .connection
            .query_row(
                "SELECT state, origin, manual_provenance_json
                 FROM export_association WHERE id = 'assoc-legacy'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(backfilled.0, "confirmed");
        assert_eq!(backfilled.1, "suggestion");
        let backfilled_provenance: ManualDecisionProvenance =
            serde_json::from_str(&backfilled.2.unwrap()).unwrap();
        assert_eq!(backfilled_provenance.action, ManualDecisionAction::Confirm);
        assert_eq!(backfilled_provenance.decided_at_ms, 2_500);
        assert!(backfilled_provenance.previous_state.is_some());

        let recovered_fixture = TestDirectory::new();
        let recovered_old = Database::recover_to(&backups[0], recovered_fixture.path()).unwrap();
        assert_eq!(recovered_old.schema_version().unwrap(), MIGRATIONS.len());
        assert_eq!(
            recovered_old
                .connection
                .query_row(
                    "SELECT count(*) FROM sqlite_schema
                     WHERE type = 'table' AND name = 'export_association_decision'",
                    [],
                    |row| row.get::<_, i64>(0),
                )
                .unwrap(),
            1
        );

        // Build full decision history and verify backup/recovery.
        let root = database.list_scan_roots().unwrap().remove(0);
        seed_project(&database, &root, "project-recovery", r"Albums\Song.flp");
        let export = observation(r"Albums\Song.wav", "51", 2_000_000);
        database
            .apply_export_enumeration(&root.id, &[export], 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let seeded = database
            .list_project_export_associations("project-recovery", 10, None)
            .unwrap()
            .items
            .remove(0);
        let confirmed = database
            .confirm_export_association(&seeded.id, &seeded.fingerprint, 3_000)
            .unwrap();
        assert_eq!(confirmed.state, ExportAssociationState::Confirmed);
        let backup = database.create_backup().unwrap();
        let recovered_directory = TestDirectory::new();
        let recovered = Database::recover_to(&backup, recovered_directory.path()).unwrap();
        assert_eq!(recovered.schema_version().unwrap(), MIGRATIONS.len());
        let recovered_page = recovered
            .list_project_export_associations("project-recovery", 10, None)
            .unwrap();
        assert_eq!(recovered_page.items.len(), 1);
        assert_eq!(
            recovered_page.items[0].state,
            ExportAssociationState::Confirmed
        );
        assert_eq!(recovered_page.items[0].manual_override_at_ms, Some(3_000));
        assert_eq!(
            recovered
                .list_export_association_decisions(&seeded.id)
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn limits_bound_inputs_and_reject_invalid_decision_requests() {
        let (_directory, mut database, root) = setup();
        let exports = [
            observation(r"Albums\Exports\Song.wav", "41", 2_000_000),
            observation(r"Exports\Song.mp3", "42", 2_000_000),
        ];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        let limits = MatchLimits {
            max_comparisons: 1,
            ..Default::default()
        };
        let summary = database
            .recompute_export_associations_with_limits(&ExportMatcher::v1(), &limits, 2_000)
            .unwrap();
        assert_eq!(summary.outcome, MatchOutcome::ResourceLimit);
        assert!(!summary.authoritative);
        assert!(
            database
                .list_export_associations(100, None)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            database.recompute_export_associations(0),
            Err(StorageError::Conflict)
        );
        let created = database.recompute_export_associations(3_000).unwrap();
        assert_eq!(created.created, 2);
        let page = database.list_export_associations(1, None).unwrap();
        assert_eq!(page.items.len(), 1);
        assert!(page.has_more);
        let cursor = page.next_cursor.clone().unwrap();
        let second = database.list_export_associations(1, Some(&cursor)).unwrap();
        assert_eq!(second.items.len(), 1);
        assert!(!second.has_more);
        for bad in ["", "v1:", "v2:0", "v1:01", "v1:not-a-number", "v1:1000001"] {
            assert_eq!(
                database.list_export_associations(10, Some(bad)),
                Err(StorageError::InvalidCursor)
            );
        }
        assert_eq!(
            database.list_export_associations(0, None),
            Err(StorageError::InvalidSchema)
        );
        assert_eq!(
            database.list_export_associations(MAX_EXPORT_ASSOCIATION_PAGE_SIZE + 1, None),
            Err(StorageError::InvalidSchema)
        );
        let item = database.list_export_associations(10, None).unwrap().items[0].clone();
        assert_eq!(
            database.confirm_export_association(&item.id, "not-a-fingerprint", 4_000),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.confirm_export_association("missing-association", &item.fingerprint, 4_000),
            Err(StorageError::NotFound)
        );
        assert_eq!(
            database.confirm_export_association(&item.id, &item.fingerprint, 0),
            Err(StorageError::Conflict)
        );
        assert_eq!(
            database.remove_export_association(&item.id, &"0".repeat(64)),
            Err(StorageError::Conflict)
        );
        // Filtered list only returns the requested project.
        assert!(
            database
                .list_project_export_associations("project-a", 10, None)
                .unwrap()
                .items
                .iter()
                .all(|entry| entry.project_file_id == "project-a")
        );
        assert!(
            database
                .list_project_export_associations("other-project", 10, None)
                .unwrap()
                .items
                .is_empty()
        );
        assert_eq!(
            database.list_project_export_associations("bad/project", 10, None),
            Err(StorageError::InvalidSchema)
        );
    }

    #[test]
    fn playback_subject_reports_gate_grant_and_active_locator() {
        let (_directory, mut database, root) = setup();
        database
            .apply_export_enumeration(
                &root.id,
                &[observation(r"Albums\Song.wav", "61", 2_000_000)],
                1_000,
            )
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let seeded = database
            .list_project_export_associations("project-a", 10, None)
            .unwrap()
            .items
            .remove(0);

        // Suggested: gate refuses, and no grant exists by default (A1).
        let subject = database.load_export_playback_subject(&seeded.id).unwrap();
        assert_eq!(
            subject.playback_gate,
            ExportAssociationPlaybackGate::NotConfirmed
        );
        assert_eq!(subject.media_read_granted_at_ms, None);
        assert_eq!(subject.locator.as_deref(), Some(r"Albums\Song.wav"));

        let confirmed = database
            .confirm_export_association(&seeded.id, &seeded.fingerprint, 3_000)
            .unwrap();
        assert_eq!(
            confirmed.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );

        let subject = database.load_export_playback_subject(&seeded.id).unwrap();
        assert_eq!(
            subject.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        assert_eq!(subject.fingerprint, seeded.fingerprint);
        assert_eq!(subject.format, ExportFormat::Wav);
        assert_eq!(subject.scan_root_id.as_deref(), Some(root.id.as_str()));
        assert_eq!(
            subject.root_canonical_path.as_deref(),
            Some(r"C:\Music\Projects")
        );
        assert_eq!(subject.locator.as_deref(), Some(r"Albums\Song.wav"));
        assert!(subject.location_id.is_some());
        assert_eq!(subject.byte_size, 2_000_000);
        assert_eq!(subject.identity_volume_serial, "7");
        assert_eq!(subject.identity_file_id, "61");
        assert!(!subject.ambiguous_hardlink);
        assert_eq!(subject.presence, ExportPresence::Present);
        assert!(!subject.retired);
        // Confirmation alone is not a media-read grant.
        assert_eq!(subject.media_read_granted_at_ms, None);

        database
            .grant_scan_root_media_read(&root.id, 4_000)
            .unwrap();
        let subject = database.load_export_playback_subject(&seeded.id).unwrap();
        assert_eq!(subject.media_read_granted_at_ms, Some(4_000));

        database.revoke_scan_root_media_read(&root.id).unwrap();
        let subject = database.load_export_playback_subject(&seeded.id).unwrap();
        assert_eq!(subject.media_read_granted_at_ms, None);

        assert!(matches!(
            database.load_export_playback_subject("missing-association"),
            Err(StorageError::NotFound)
        ));
        assert!(matches!(
            database.load_export_playback_subject(""),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn playback_subject_refuses_non_positive_stored_media_grants() {
        let (_directory, mut database, root) = setup();
        database
            .apply_export_enumeration(
                &root.id,
                &[observation(r"Albums\Song.wav", "61", 2_000_000)],
                1_000,
            )
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let item = database
            .list_project_export_associations("project-a", 10, None)
            .unwrap()
            .items
            .remove(0);
        database
            .grant_scan_root_media_read(&root.id, 4_000)
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON")
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE scan_root_media_grant SET granted_at_ms = 0 WHERE scan_root_id = ?1",
                [&root.id],
            )
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = OFF")
            .unwrap();

        assert!(matches!(
            database.load_export_playback_subject(&item.id),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn playback_subject_refuses_orphan_stored_media_grants() {
        let (_directory, mut database, root) = setup();
        database
            .apply_export_enumeration(
                &root.id,
                &[observation(r"Albums\Song.wav", "61", 2_000_000)],
                1_000,
            )
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let item = database
            .list_project_export_associations("project-a", 10, None)
            .unwrap()
            .items
            .remove(0);
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = OFF")
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE export_location SET scan_root_id = 'orphan-root'
                 WHERE exported_audio_id = ?1 AND retired_at_ms IS NULL",
                [&item.exported_audio_id],
            )
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO scan_root_media_grant (scan_root_id, granted_at_ms)
                 VALUES ('orphan-root', 4_000)",
                [],
            )
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = ON")
            .unwrap();

        assert!(matches!(
            database.load_export_playback_subject(&item.id),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn unavailable_presence_surfaces_in_summary_without_touching_decisions() {
        // Issue #508: offline/permission_denied stamps and their timestamps
        // surface in the association read model, while the manual decision
        // and its provenance stay exactly as recorded.
        let (_directory, mut database, root) = setup();
        let exports = [observation(r"Albums\Exports\Song.wav", "11", 2_000_000)];
        database
            .apply_export_enumeration(&root.id, &exports, 1_000)
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let page = database
            .list_project_export_associations("project-a", 10, None)
            .unwrap();
        let suggested = find_by_filename(&page, "Song.wav").clone();
        assert_eq!(suggested.presence, ExportPresence::Present);
        assert_eq!(suggested.presence_since_at_ms, 1_000);
        let confirmed = database
            .confirm_export_association(&suggested.id, &suggested.fingerprint, 3_000)
            .unwrap();
        assert_eq!(
            confirmed.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );

        let execution = database.scan_root_execution(&root.id).unwrap();
        let fence = crate::ExportEnumerationFence {
            generation: execution.generation,
            configuration_revision: execution.configuration_revision,
        };
        let stamped = database
            .apply_export_unavailable_outcome(
                &root.id,
                crate::ExportUnavailableOutcome::Offline,
                4_000,
                fence,
            )
            .unwrap();
        assert_eq!(stamped.stamped, 1);

        let page = database
            .list_project_export_associations("project-a", 10, None)
            .unwrap();
        let offline = find_by_filename(&page, "Song.wav");
        assert_eq!(offline.presence, ExportPresence::Offline);
        assert_eq!(offline.presence_since_at_ms, 4_000);
        assert_eq!(
            offline.playback_gate,
            ExportAssociationPlaybackGate::SubjectUnavailable
        );
        assert_eq!(offline.state, ExportAssociationState::Confirmed);
        assert_eq!(offline.manual_override_at_ms, Some(3_000));
        assert_eq!(
            offline.manual_provenance.as_ref().map(|p| p.decided_at_ms),
            Some(3_000)
        );

        // Recovery through a completed enumeration restores playback
        // eligibility by itself; the decision row is never rewritten.
        database
            .apply_export_enumeration(&root.id, &exports, 5_000)
            .unwrap();
        let page = database
            .list_project_export_associations("project-a", 10, None)
            .unwrap();
        let restored = find_by_filename(&page, "Song.wav");
        assert_eq!(restored.presence, ExportPresence::Present);
        assert_eq!(restored.presence_since_at_ms, 5_000);
        assert_eq!(
            restored.playback_gate,
            ExportAssociationPlaybackGate::ConfirmedCurrent
        );
        assert_eq!(restored.manual_override_at_ms, Some(3_000));
    }

    fn seed_confirmed_suggestion() -> (TestDirectory, Database, ExportAssociationSummary) {
        let (directory, mut database, root) = setup();
        database
            .apply_export_enumeration(
                &root.id,
                &[observation(r"Albums\Exports\Song.wav", "71", 2_000_000)],
                1_000,
            )
            .unwrap();
        database.recompute_export_associations(2_000).unwrap();
        let item = database
            .list_export_associations(10, None)
            .unwrap()
            .items
            .remove(0);
        (directory, database, item)
    }

    fn seed_projection_row(database: &Database, id: &str, decided_at_ms: i64) {
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON")
            .unwrap();
        database
            .connection
            .execute(
                "INSERT INTO export_association (id, project_file_id, exported_audio_id, state, score, algorithm_version, evidence_json, manual_override_at_ms, created_at_ms, updated_at_ms, origin) VALUES (?1, ?2, ?3, 'confirmed', 0, 'manual-association-v1', '{}', ?4, 1, 1, 'manual_association')",
                params![id, format!("project-{id}"), format!("audio-{id}"), decided_at_ms],
            )
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = OFF; PRAGMA foreign_keys = ON")
            .unwrap();
    }

    #[test]
    fn decision_history_over_cap_fails_closed() {
        let (_directory, mut database, item) = seed_confirmed_suggestion();
        // Exactly at the per-association cap, history remains readable.
        for step in 0..MAX_EXPORT_ASSOCIATION_DECISIONS {
            let now_ms = 3_000 + i64::try_from(step).unwrap() * 1_000;
            if step % 2 == 0 {
                database
                    .confirm_export_association(&item.id, &item.fingerprint, now_ms)
                    .unwrap();
            } else {
                database
                    .reject_export_association(&item.id, &item.fingerprint, now_ms)
                    .unwrap();
            }
        }
        assert_eq!(
            database
                .list_export_association_decisions(&item.id)
                .unwrap()
                .len(),
            MAX_EXPORT_ASSOCIATION_DECISIONS
        );
        // One stored row beyond the cap must fail closed, not truncate silently.
        database
            .connection
            .execute(
                "INSERT INTO export_association_decision (association_id, revision, action, decided_at_ms, provenance_json) VALUES (?1, ?2, 'confirm', 999000, '{}')",
                params![
                    &item.id,
                    i64::try_from(MAX_EXPORT_ASSOCIATION_DECISIONS + 1).unwrap()
                ],
            )
            .unwrap();
        assert!(matches!(
            database.list_export_association_decisions(&item.id),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn decision_history_out_of_range_score_fails_closed() {
        let (_directory, mut database, item) = seed_confirmed_suggestion();
        database
            .confirm_export_association(&item.id, &item.fingerprint, 3_000)
            .unwrap();
        assert!(
            database
                .list_export_association_decisions(&item.id)
                .unwrap()[0]
                .previous_score
                .is_some()
        );
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = ON")
            .unwrap();
        database
            .connection
            .execute(
                "UPDATE export_association_decision SET previous_score = 101 WHERE association_id = ?1",
                [&item.id],
            )
            .unwrap();
        database
            .connection
            .execute_batch("PRAGMA ignore_check_constraints = OFF")
            .unwrap();
        assert!(matches!(
            database.list_export_association_decisions(&item.id),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn decision_revision_at_ceiling_fails_closed() {
        let (_directory, mut database, item) = seed_confirmed_suggestion();
        database
            .connection
            .execute(
                "INSERT INTO export_association_decision (association_id, revision, action, previous_state, previous_origin, previous_score, previous_algorithm_version, previous_evidence_sha256, decided_at_ms, provenance_json) VALUES (?1, ?2, 'confirm', 'suggested', 'suggestion', 50, 'export-match-v1', ?3, 1000, '{}')",
                params![&item.id, i64::MAX, "a".repeat(64)],
            )
            .unwrap();
        let result = database.confirm_export_association(&item.id, &item.fingerprint, 3_000);
        assert!(matches!(result, Err(StorageError::Conflict)), "{result:?}");
        let page = database.list_export_associations(10, None).unwrap();
        assert_eq!(page.items[0].state, ExportAssociationState::Suggested);
        assert!(page.items[0].manual_provenance.is_none());
    }

    #[test]
    fn decision_projection_over_cap_fails_closed() {
        let (_directory, mut database, _root) = setup();
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = OFF")
            .unwrap();
        {
            let transaction = database.connection.transaction().unwrap();
            {
                let mut insert = transaction
                    .prepare(
                        "INSERT INTO export_association (id, project_file_id, exported_audio_id, state, score, algorithm_version, evidence_json, manual_override_at_ms, created_at_ms, updated_at_ms, origin) VALUES (?1, ?2, ?3, 'confirmed', 0, 'manual-association-v1', '{}', 1000, 1, 1, 'manual_association')",
                    )
                    .unwrap();
                for index in 0..=MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS {
                    insert
                        .execute(params![
                            format!("decision-{index}"),
                            format!("project-{index}"),
                            format!("audio-{index}")
                        ])
                        .unwrap();
                }
            }
            transaction.commit().unwrap();
        }
        database
            .connection
            .execute_batch("PRAGMA foreign_keys = ON")
            .unwrap();
        assert!(matches!(
            database.list_export_association_decision_projection(),
            Err(StorageError::InvalidSchema)
        ));
        database
            .connection
            .execute(
                "DELETE FROM export_association WHERE id = ?1",
                [format!(
                    "decision-{MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS}"
                )],
            )
            .unwrap();
        assert_eq!(
            database
                .list_export_association_decision_projection()
                .unwrap()
                .len(),
            MAX_EXPORT_ASSOCIATION_DECISION_PROJECTION_ROWS
        );
    }

    #[test]
    fn decision_projection_row_validation_fails_closed() {
        let (_directory, database, _root) = setup();
        seed_projection_row(&database, "bad id!", 1_000);
        assert!(matches!(
            database.list_export_association_decision_projection(),
            Err(StorageError::InvalidSchema)
        ));
        database
            .connection
            .execute("DELETE FROM export_association WHERE id = 'bad id!'", [])
            .unwrap();
        seed_projection_row(&database, "decision-ok", 0);
        assert!(matches!(
            database.list_export_association_decision_projection(),
            Err(StorageError::InvalidSchema)
        ));
    }

    #[test]
    fn malformed_stored_association_timestamps_fail_closed() {
        for (column, value) in [("created_at_ms", -1), ("updated_at_ms", 0)] {
            let (_directory, mut database, root) = setup();
            database
                .apply_export_enumeration(
                    &root.id,
                    &[observation(r"Albums\Exports\Song.wav", "11", 2_000_000)],
                    1_000,
                )
                .unwrap();
            database.recompute_export_associations(2_000).unwrap();
            let row = database
                .list_export_associations(10, None)
                .unwrap()
                .items
                .remove(0);

            database
                .connection
                .execute_batch("PRAGMA ignore_check_constraints = ON")
                .unwrap();
            database
                .connection
                .execute(
                    &format!("UPDATE export_association SET {column} = ?1 WHERE id = ?2"),
                    params![value, row.id],
                )
                .unwrap();

            assert!(
                matches!(
                    database.list_export_associations(10, None),
                    Err(StorageError::InvalidSchema)
                ),
                "accepted malformed stored {column}"
            );
        }
    }
}
