//! Initial metadata projection for the native application boundary.
//!
//! Consume only envelope-checked supervisor replies. The native caller supplies
//! captured and current identities; these must come from its own authoritative
//! state, never from the parser. Publication still needs a transactional recheck.
//! Unvalidated extension fields and arbitrary diagnostics are never retained.

use crate::era::Era;
use crate::promotion::{self, PromotedProfile};
use crate::supervisor::ProtocolReply;
use crate::{ExpectedFingerprint, MAX_DIAGNOSTICS, MAX_FILE_BYTES};
use serde_json::Value;
use std::collections::BTreeSet;
mod automation_counts;
pub use automation_counts::{SavedAutomationCounts, validate_stored_automation_counts};
mod automation_details;
pub use automation_details::{
    SavedAutomationClipLabel, SavedAutomationDetail, SavedAutomationDetails,
    validate_stored_automation_details, validate_stored_automation_details_for_schema,
};
mod project_facts;
pub use project_facts::*;
mod channel_generators;
pub use channel_generators::*;
mod patterns;
pub use patterns::*;
mod pattern_notes;
pub use pattern_notes::*;
mod note_sequences;
pub use note_sequences::*;
mod mixer_inserts;
pub use mixer_inserts::*;

const INITIAL_FIELDS: [&str; 5] = [
    "savedVersion",
    "baseTempoBpm",
    "channelCount",
    "channelNames",
    "sampleReferences",
];
// The parser accepts 8192 UTF-16 bytes including the terminating NUL. UTF-8
// output can occupy three bytes per remaining code unit.
const MAX_TEXT_BYTES: usize = 4095 * 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationError {
    InvalidCapabilities,
    InvalidReply,
    LimitExceeded,
    FingerprintMismatch,
    StaleInput,
}

/// Limits can only be constructed by validating the selected descriptor.
pub struct ParserCapabilities {
    max_file_bytes: u64,
    max_events: u64,
    max_channels: usize,
    max_playlist_clips: usize,
    max_patterns: usize,
    project_facts: bool,
    channel_generators: bool,
    patterns: bool,
    note_limits: Option<(u64, u64)>,
    sequence_limits: Option<note_sequences::NoteSequenceLimits>,
    mixer_limits: Option<(usize, usize)>,
    automation_counts: bool,
    automation_details: bool,
    promoted_profiles: Vec<PromotedProfile>,
}

impl ParserCapabilities {
    /// The promoted profile advertised for an exact saved version, if any.
    /// Promotion requires both the local registry and the explicit descriptor
    /// capability; a build cannot inherit a profile from its era.
    fn promoted_profile(&self, saved_version: &str) -> Option<PromotedProfile> {
        promotion::profile_for_build(saved_version)
            .filter(|profile| self.promoted_profiles.contains(profile))
    }
}

pub fn validate_descriptor(value: &Value) -> Result<ParserCapabilities, ValidationError> {
    let invalid = ValidationError::InvalidCapabilities;
    if value["adapter"] != crate::ADAPTER_ID || value["adapterVersion"] != crate::ADAPTER_VERSION {
        return Err(invalid);
    }
    let fields = value["fields"].as_array().ok_or(invalid)?;
    if fields.len() > 64 {
        return Err(invalid);
    }
    let mut names = BTreeSet::new();
    for field in fields {
        let name = field.as_str().ok_or(invalid)?;
        if name.is_empty() || name.len() > 64 || !names.insert(name) {
            return Err(invalid);
        }
    }
    if INITIAL_FIELDS.iter().any(|field| !names.contains(field)) {
        return Err(invalid);
    }
    let limit = |name: &str, ceiling: u64| {
        value[name]
            .as_u64()
            .filter(|number| (1..=ceiling).contains(number))
            .ok_or(invalid)
    };
    let max_file_bytes = limit("maxFileBytes", MAX_FILE_BYTES)?;
    let max_events = limit("maxEvents", crate::MAX_EVENTS as u64)?;
    let max_channels = limit("maxChannels", u64::from(crate::MAX_CHANNELS))? as usize;
    limit("maxEventBytes", crate::MAX_EVENT_BYTES as u64)?;
    let max_patterns = limit("maxPatterns", crate::MAX_PATTERNS as u64)? as usize;
    let max_playlist_clips = limit("maxPlaylistClips", crate::MAX_PLAYLIST_CLIPS as u64)? as usize;
    let note_limits = if names.contains("patternNoteCounts") {
        if !names.contains("patternCount") || !names.contains("patternNames") {
            return Err(invalid);
        }
        Some((
            limit(
                "maxNoteRecordsPerPattern",
                crate::MAX_NOTE_RECORDS_PER_PATTERN as u64,
            )?,
            limit("maxNoteRecordsTotal", crate::MAX_NOTE_RECORDS_TOTAL as u64)?,
        ))
    } else {
        None
    };
    let sequence_keys = [
        "maxDetailedNotesPerPattern",
        "maxDetailedNotesTotal",
        "maxNoteSequenceBytes",
    ];
    let sequence_limits = if names.contains("patternNoteSequences") {
        if note_limits.is_none()
            || !project_facts::FIELDS
                .iter()
                .all(|field| names.contains(field))
        {
            return Err(invalid);
        }
        let per_pattern = limit(
            sequence_keys[0],
            crate::MAX_DETAILED_NOTES_PER_PATTERN as u64,
        )? as usize;
        let total = limit(sequence_keys[1], crate::MAX_DETAILED_NOTES_TOTAL as u64)? as usize;
        let bytes = limit(sequence_keys[2], crate::MAX_NOTE_SEQUENCE_BYTES as u64)? as usize;
        if per_pattern != crate::MAX_DETAILED_NOTES_PER_PATTERN || per_pattern > total {
            return Err(invalid);
        }
        Some(note_sequences::NoteSequenceLimits {
            per_pattern,
            total,
            bytes,
        })
    } else {
        if sequence_keys.iter().any(|key| value.get(*key).is_some()) {
            return Err(invalid);
        }
        None
    };
    if names.contains("mixerInsertCount") != names.contains("mixerInsertNames") {
        return Err(invalid);
    }
    let mixer_limits = if names.contains("mixerInsertCount") {
        let returned = limit("maxMixerInserts", crate::MAX_MIXER_INSERTS as u64)?;
        let candidates = limit(
            "maxMixerInsertCandidates",
            crate::MAX_MIXER_INSERT_CANDIDATES as u64,
        )?;
        if returned > candidates {
            return Err(invalid);
        }
        Some((returned as usize, candidates as usize))
    } else {
        None
    };
    let promoted_profiles = promotion::parse_descriptor_capability(value).map_err(|_| invalid)?;
    Ok(ParserCapabilities {
        max_file_bytes,
        max_events,
        max_channels,
        max_playlist_clips,
        max_patterns,
        note_limits,
        sequence_limits,
        mixer_limits,
        automation_counts: names.contains("automationCounts"),
        automation_details: names.contains("automationDetails"),
        project_facts: project_facts::FIELDS
            .iter()
            .all(|field| names.contains(field)),
        channel_generators: names.contains("channelGeneratorNames"),
        patterns: names.contains("patternCount") && names.contains("patternNames"),
        promoted_profiles,
    })
}

/// A native observation associated with one parse. No paths are needed here.
/// A digest, when present, must be independently known by the native caller.
#[derive(Clone)]
pub struct ParseContext {
    pub root_id: String,
    pub file_id: String,
    pub root_revision: u64,
    pub file_revision: u64,
    pub root_enabled: bool,
    pub expected: ExpectedFingerprint,
    pub content_sha256: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingReason {
    BaseTempoAbsent,
    ChannelNameNotStored,
    SampleReferenceNotStored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confidence {
    High,
    Medium,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameInference {
    SamplerLabelForKnownBuild,
    MixedExtractedAndSamplerLabel,
}

pub enum Field<T> {
    Extracted(T),
    Unavailable(MissingReason),
}

pub enum TextField {
    Extracted(String),
    Inferred {
        value: String,
        method: NameInference,
        confidence: Confidence,
    },
    Unavailable(MissingReason),
}

impl TextField {
    pub fn value(&self) -> Option<&str> {
        match self {
            Self::Extracted(value) | Self::Inferred { value, .. } => Some(value),
            Self::Unavailable(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListStatus {
    Extracted,
    Inferred {
        method: NameInference,
        confidence: Confidence,
    },
    Unavailable(MissingReason),
}

pub struct TextList {
    status: ListStatus,
    entries: Vec<TextField>,
}

impl TextList {
    pub fn status(&self) -> ListStatus {
        self.status
    }

    pub fn entries(&self) -> &[TextField] {
        &self.entries
    }
}

/// An allowlisted parser category, never arbitrary subprocess text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParserCode(&'static str);

impl ParserCode {
    pub fn as_str(self) -> &'static str {
        self.0
    }
}

fn parser_code(value: &str) -> Result<ParserCode, ValidationError> {
    const CODES: &[&str] = &[
        "CHANNEL_COUNT_LIMIT",
        "CHANNEL_COUNT_MISMATCH",
        "CONFLICTING_PATTERN_NAMES",
        "EVENT_COUNT_LIMIT",
        "EVENT_LENGTH_OUT_OF_BOUNDS",
        "FILE_SIZE_LIMIT",
        "INPUT_CHANGED",
        "INPUT_FINGERPRINT_UNAVAILABLE",
        "INPUT_METADATA_FAILED",
        "INPUT_NOT_FILE",
        "INPUT_OPEN_FAILED",
        "INPUT_READ_FAILED",
        "INVALID_BASE_TEMPO",
        "INVALID_CHANNEL_NAME",
        "INVALID_HEADER",
        "INVALID_PATH",
        "INVALID_PATTERN_ID",
        "INVALID_PATTERN_NAME",
        "INVALID_SAMPLE_REFERENCE",
        "INVALID_SAVED_VERSION",
        "MALFORMED_EVENT_LENGTH",
        "MISSING_DATA_CHUNK",
        "MISSING_SAVED_VERSION",
        "MULTIPLE_BASE_TEMPOS",
        "MULTIPLE_CHANNEL_NAMES",
        "MULTIPLE_SAMPLE_REFERENCES",
        "PATTERN_COUNT_LIMIT",
        "PATTERN_NAME_WITHOUT_ID",
        "PLAYLIST_CLIP_LIMIT",
        "PLAYLIST_POSITION_OVERFLOW",
        "PLUGIN_REFERENCE_LIMIT",
        "TRUNCATED_DATA_CHUNK",
        "RESPONSE_LIMIT",
        "INVALID_REQUEST",
        "INVALID_REQUEST_ID",
        "UNSUPPORTED_PROTOCOL_VERSION",
        "UNSUPPORTED_SCHEMA_VERSION",
        "UNSUPPORTED_FEATURE",
        "UNKNOWN_METHOD",
    ];
    CODES
        .iter()
        .find(|code| **code == value)
        .copied()
        .map(ParserCode)
        .ok_or(ValidationError::InvalidReply)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetadataOutcome {
    Complete,
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diagnostic {
    UnsupportedEvent255,
}

/// No Debug/Serialize implementation: these fields can contain private names
/// and raw sample locators. Only the validated initial projection is exposed.
pub struct ValidatedMetadata {
    outcome: MetadataOutcome,
    saved_version: String,
    base_tempo_bpm: Field<f64>,
    channel_count: u16,
    channel_names: TextList,
    sample_references: TextList,
    content_sha256: String,
    diagnostics: Vec<Diagnostic>,
    provenance: SnapshotProvenance,
}

impl ValidatedMetadata {
    pub fn outcome(&self) -> MetadataOutcome {
        self.outcome
    }
    pub fn provenance(&self) -> SnapshotProvenance {
        self.provenance
    }
    pub fn saved_version(&self) -> &str {
        &self.saved_version
    }
    pub fn base_tempo_bpm(&self) -> &Field<f64> {
        &self.base_tempo_bpm
    }
    pub fn channel_count(&self) -> u16 {
        self.channel_count
    }
    pub fn channel_names(&self) -> &TextList {
        &self.channel_names
    }
    pub fn sample_references(&self) -> &TextList {
        &self.sample_references
    }
    pub fn content_sha256(&self) -> &str {
        &self.content_sha256
    }
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

pub enum ValidatedReply {
    Metadata(ValidatedMetadata),
    Failed(ParserCode),
    UnsupportedSavedVersion(String),
    Rejected(ParserCode),
}

fn fresh(captured: &ParseContext, current: &ParseContext) -> Result<(), ValidationError> {
    if captured.root_id.is_empty()
        || captured.file_id.is_empty()
        || !captured.root_enabled
        || !current.root_enabled
        || captured.root_id != current.root_id
        || captured.file_id != current.file_id
        || captured.root_revision != current.root_revision
        || captured.file_revision != current.file_revision
        || captured.expected.size != current.expected.size
        || captured.expected.modified_at_ms != current.expected.modified_at_ms
        // Do not downgrade a captured digest to size/mtime-only freshness.
        || (captured.content_sha256.is_some() && current.content_sha256.is_none())
        || matches!((&captured.content_sha256, &current.content_sha256),
            (Some(left), Some(right)) if left != right)
    {
        return Err(ValidationError::StaleInput);
    }
    Ok(())
}

fn hash_shape(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn fingerprint(
    value: &Value,
    capabilities: &ParserCapabilities,
    captured: &ParseContext,
    current: &ParseContext,
) -> Result<String, ValidationError> {
    let size = value["size"]
        .as_u64()
        .ok_or(ValidationError::InvalidReply)?;
    let modified = value["modifiedAtMs"]
        .as_u64()
        .ok_or(ValidationError::InvalidReply)?;
    let hash = value["hash"]["value"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    if value["hash"]["algorithm"] != "sha256" || !hash_shape(hash) {
        return Err(ValidationError::InvalidReply);
    }
    if size > capabilities.max_file_bytes {
        return Err(ValidationError::LimitExceeded);
    }
    if size != captured.expected.size
        || modified != captured.expected.modified_at_ms
        || [&captured.content_sha256, &current.content_sha256]
            .iter()
            .any(|known| {
                known
                    .as_ref()
                    .is_some_and(|known| !hash_shape(known) || known != hash)
            })
    {
        return Err(ValidationError::FingerprintMismatch);
    }
    Ok(hash.to_owned())
}

fn field_shape(value: &Value, status: &str) -> Result<(), ValidationError> {
    let object = value.as_object().ok_or(ValidationError::InvalidReply)?;
    if value["status"] != status {
        return Err(ValidationError::InvalidReply);
    }
    let has_value = status == "extracted" || status == "inferred";
    if object.contains_key("value") != has_value
        || object.contains_key("reason") == has_value
        || (status != "inferred"
            && (object.contains_key("method") || object.contains_key("confidence")))
    {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

fn scalar(value: &Value) -> Result<&Value, ValidationError> {
    field_shape(value, "extracted")?;
    if value.get("items").is_some() {
        return Err(ValidationError::InvalidReply);
    }
    Ok(&value["value"])
}

fn text(value: &Value, sample: bool) -> Result<String, ValidationError> {
    let value = value.as_str().ok_or(ValidationError::InvalidReply)?;
    if value.len() > MAX_TEXT_BYTES || value.encode_utf16().count() > 4095 {
        return Err(ValidationError::LimitExceeded);
    }
    if value.contains('\0') || (sample && value.is_empty()) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(value.to_owned())
}

fn version(value: &Value) -> Result<String, ValidationError> {
    let value = value.as_str().ok_or(ValidationError::InvalidReply)?;
    if !crate::valid_saved_version(value) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(value.to_owned())
}

fn unavailable(value: &Value, reason: &str) -> Result<(), ValidationError> {
    field_shape(value, "unavailable")?;
    if value["reason"] != reason {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

fn text_list(
    value: &Value,
    count: usize,
    build: &str,
    sample: bool,
) -> Result<TextList, ValidationError> {
    let reason = if sample {
        "SAMPLE_REFERENCE_NOT_STORED"
    } else {
        "CHANNEL_NAME_NOT_STORED"
    };
    let missing = if sample {
        MissingReason::SampleReferenceNotStored
    } else {
        MissingReason::ChannelNameNotStored
    };
    let status = value["status"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    field_shape(value, status)?;
    if status == "extracted" {
        if value.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        let values = value["value"]
            .as_array()
            .ok_or(ValidationError::InvalidReply)?;
        if values.len() != count {
            return Err(ValidationError::InvalidReply);
        }
        let entries = values
            .iter()
            .map(|value| text(value, sample).map(TextField::Extracted))
            .collect::<Result<_, _>>()?;
        return Ok(TextList {
            status: ListStatus::Extracted,
            entries,
        });
    }
    if status != "unavailable" && (status != "inferred" || sample) {
        return Err(ValidationError::InvalidReply);
    }
    if status == "unavailable" {
        unavailable(value, reason)?;
    }
    let items = value["items"]
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if items.len() != count {
        return Err(ValidationError::InvalidReply);
    }
    let mut entries = Vec::with_capacity(count);
    let mut inferred = 0;
    let mut missing_count = 0;
    let mut extracted = 0;
    for item in items {
        if item.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        match item["status"].as_str() {
            Some("extracted") => {
                extracted += 1;
                entries.push(TextField::Extracted(text(scalar(item)?, sample)?));
            }
            Some("unavailable") => {
                unavailable(item, reason)?;
                missing_count += 1;
                entries.push(TextField::Unavailable(missing));
            }
            Some("inferred") if !sample && matches!(build, "25.1.3.4922" | "26.1.0.5530") => {
                field_shape(item, "inferred")?;
                inferred += 1;
                let confidence = if inferred == 1 {
                    Confidence::High
                } else {
                    Confidence::Medium
                };
                if item["value"] != "Sampler"
                    || item["method"] != "sampler-label-for-known-build"
                    || item["confidence"] != if inferred == 1 { "high" } else { "medium" }
                {
                    return Err(ValidationError::InvalidReply);
                }
                entries.push(TextField::Inferred {
                    value: "Sampler".to_owned(),
                    method: NameInference::SamplerLabelForKnownBuild,
                    confidence,
                });
            }
            _ => return Err(ValidationError::InvalidReply),
        }
    }
    let list_status = if status == "unavailable" {
        if missing_count == 0 {
            return Err(ValidationError::InvalidReply);
        }
        ListStatus::Unavailable(missing)
    } else {
        if inferred == 0 || missing_count != 0 {
            return Err(ValidationError::InvalidReply);
        }
        let values = value["value"]
            .as_array()
            .ok_or(ValidationError::InvalidReply)?;
        if values.len() != count
            || values
                .iter()
                .zip(&entries)
                .any(|(value, entry)| value.as_str() != entry.value())
        {
            return Err(ValidationError::InvalidReply);
        }
        let (method, method_name) = if extracted > 0 {
            (
                NameInference::MixedExtractedAndSamplerLabel,
                "mixed-extracted-and-sampler-label",
            )
        } else {
            (
                NameInference::SamplerLabelForKnownBuild,
                "sampler-label-for-known-build",
            )
        };
        let confidence = if extracted > 0 || inferred > 1 {
            Confidence::Medium
        } else {
            Confidence::High
        };
        if value["method"] != method_name
            || value["confidence"]
                != if confidence == Confidence::High {
                    "high"
                } else {
                    "medium"
                }
        {
            return Err(ValidationError::InvalidReply);
        }
        ListStatus::Inferred { method, confidence }
    };
    Ok(TextList {
        status: list_status,
        entries,
    })
}

/// How the native boundary treats generic fail-soft replies from builds
/// whose era is known but whose exact build is not verified.
///
/// The default is [`UnverifiedBuildPolicy::Discard`]: every unverified reply
/// is discarded wholesale and reported as a typed unsupported-version
/// result, exactly as before. Experimental promotion is an explicit,
/// off-by-default opt-in and never changes the verified-build path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnverifiedBuildPolicy {
    Discard,
    PromotePartial,
}

impl UnverifiedBuildPolicy {
    /// Name of the explicit experimental opt-in. The value must be exactly
    /// `1` to promote; anything else (including unset) discards.
    pub const ENV_VAR: &'static str = "FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS";

    /// Read the host opt-in. Validation itself stays pure: callers that need
    /// a deterministic policy pass it explicitly instead of touching the
    /// environment.
    pub fn experimental_from_env() -> Self {
        match std::env::var(Self::ENV_VAR) {
            Ok(value) if value == "1" => Self::PromotePartial,
            _ => Self::Discard,
        }
    }
}

/// A format era with a genuine-save representative in the approved corpus.
/// Only these eras can be promoted: era framing is inherited from the
/// qualified representative, but the exact build stays unverified and every
/// retained field carries partial provenance with a visible warning.
/// Unknown eras and eras without a genuine representative are never
/// promoted, even with the flag on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromotedEra {
    Fl2024To2025,
    Fl2026,
}

impl PromotedEra {
    /// Map a saved-version string to its promotable era, if any.
    pub fn from_version(version: &str) -> Option<Self> {
        match Era::from_version(version) {
            Era::Fl2024To2025 => Some(Self::Fl2024To2025),
            Era::Fl2026 => Some(Self::Fl2026),
            _ => None,
        }
    }

    /// Stable wire name, matching the parser's `savedEra` field.
    pub fn name(self) -> &'static str {
        match self {
            Self::Fl2024To2025 => "FL2024_TO_2025",
            Self::Fl2026 => "FL2026",
        }
    }

    /// The verified build whose qualified structural grammar validation
    /// mirrors for this era. The grammar only selects which parser-emitted
    /// structures are accepted; no value is invented.
    pub fn profile_build(self) -> &'static str {
        match self {
            Self::Fl2024To2025 => "25.1.3.4922",
            Self::Fl2026 => "26.1.0.5530",
        }
    }

    /// The warning a promoted reply must carry.
    pub fn warning(self) -> &'static str {
        "UNVERIFIED_SAVED_BUILD"
    }
}

/// Provenance of a validated metadata snapshot.
///
/// Verified snapshots are unchanged in every byte. Experimental partial
/// snapshots carry the era and blanket partial provenance. A promoted
/// profile snapshot records the immutable contract/profile/version/build;
/// qualified fields use their normal extracted/unavailable states without an
/// experimental partial or unverified badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotProvenance {
    Verified,
    UnverifiedPartial { era: PromotedEra },
    PromotedProfile(&'static PromotedProfile),
}

impl SnapshotProvenance {
    /// Map a field's presence to its trust marker. Verified snapshots never
    /// produce partial/unverified markers; experimental promoted snapshots
    /// never produce verified ones; an explicitly promoted profile records
    /// its own scope instead of a blanket unverified marker.
    pub fn field_provenance(self, present: bool) -> FieldProvenance {
        match self {
            Self::Verified => FieldProvenance::Verified,
            Self::UnverifiedPartial { .. } => {
                if present {
                    FieldProvenance::Partial
                } else {
                    FieldProvenance::Unverified
                }
            }
            Self::PromotedProfile(_) => {
                if present {
                    FieldProvenance::Promoted
                } else {
                    FieldProvenance::Unverified
                }
            }
        }
    }
}

/// Per-field trust marker for display: verified, explicit promoted-profile
/// scope, partial (read from an unverified build of a known era), or
/// unverified (withheld, never invented).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldProvenance {
    Verified,
    Promoted,
    Partial,
    Unverified,
}

impl FieldProvenance {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Verified => "verified",
            Self::Promoted => "promoted",
            Self::Partial => "partial",
            Self::Unverified => "unverified",
        }
    }
}

/// Validate a parse reply, retaining only the initial five fields. Extension
/// metadata (patterns, generators and playlist/timing) is deliberately dropped.
pub fn validate_reply(
    reply: ProtocolReply,
    capabilities: &ParserCapabilities,
    captured: &ParseContext,
    current: &ParseContext,
) -> Result<ValidatedReply, ValidationError> {
    validate_reply_with_policy(
        reply,
        capabilities,
        captured,
        current,
        UnverifiedBuildPolicy::Discard,
    )
}

/// Policy-aware initial projection. With [`UnverifiedBuildPolicy::Discard`]
/// the result is identical to [`validate_reply`]; with `PromotePartial`,
/// fail-soft replies from a promotable era are structurally validated and
/// returned with partial provenance instead of being discarded.
pub fn validate_reply_with_policy(
    reply: ProtocolReply,
    capabilities: &ParserCapabilities,
    captured: &ParseContext,
    current: &ParseContext,
    policy: UnverifiedBuildPolicy,
) -> Result<ValidatedReply, ValidationError> {
    fresh(captured, current)?;
    let value = match reply {
        ProtocolReply::Rejected { code } => {
            return Ok(ValidatedReply::Rejected(parser_code(&code)?));
        }
        ProtocolReply::Result(value) => value,
    };
    let outcome = value["outcome"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    if outcome == "failed" {
        let code = parser_code(
            value["code"]
                .as_str()
                .ok_or(ValidationError::InvalidReply)?,
        )?;
        for name in INITIAL_FIELDS {
            field_shape(&value[name], "failed")?;
            if value[name]["reason"] != code.as_str() || value[name].get("items").is_some() {
                return Err(ValidationError::InvalidReply);
            }
        }
        empty_diagnostics(&value)?;
        if let Some(input) = value.get("inputFingerprint") {
            fingerprint(input, capabilities, captured, current)?;
        }
        return Ok(ValidatedReply::Failed(code));
    }
    let saved_version = version(scalar(&value["savedVersion"])?)?;
    let content_sha256 = fingerprint(&value["inputFingerprint"], capabilities, captured, current)?;
    if outcome == "unsupported" {
        if value["code"] != "UNSUPPORTED_SAVED_VERSION"
            || crate::supported_saved_version(&saved_version)
        {
            return Err(ValidationError::InvalidReply);
        }
        for name in INITIAL_FIELDS.into_iter().skip(1) {
            field_shape(&value[name], "unsupported")?;
            if value[name]["reason"] != "UNSUPPORTED_SAVED_VERSION"
                || value[name].get("items").is_some()
            {
                return Err(ValidationError::InvalidReply);
            }
        }
        empty_diagnostics(&value)?;
        return Ok(ValidatedReply::UnsupportedSavedVersion(saved_version));
    }
    if !matches!(outcome, "complete" | "partial") || value.get("code").is_some() {
        return Err(ValidationError::InvalidReply);
    }
    // A reply for an explicitly promoted exact build must carry its exact
    // contract/profile/version/build marker and be advertised by this
    // descriptor. A missing marker for an advertised build, or any marker for
    // an unadvertised/spoofed profile, fails closed instead of falling back
    // to the experimental or discard path.
    let profile = match value.get("eraProfile") {
        Some(marker) => {
            let profile = promotion::parse_reply_marker(marker, &saved_version)
                .map_err(|_| ValidationError::InvalidReply)?;
            if !capabilities.promoted_profiles.contains(&profile) {
                return Err(ValidationError::InvalidReply);
            }
            Some(profile)
        }
        None => {
            if capabilities.promoted_profile(&saved_version).is_some() {
                return Err(ValidationError::InvalidReply);
            }
            None
        }
    };
    // Unverified builds are discarded by default, exactly as before.
    // Experimental promotion structurally validates fail-soft replies from
    // promotable eras instead; every other era keeps the discard behavior
    // even with the flag on. Explicit promoted profiles never depend on the
    // experimental policy.
    let experimental = if profile.is_some() {
        None
    } else {
        match (crate::supported_saved_version(&saved_version), policy) {
            (true, _) => None,
            (false, UnverifiedBuildPolicy::Discard) => {
                generic_unverified(&value, capabilities, &saved_version)?;
                return Ok(ValidatedReply::UnsupportedSavedVersion(saved_version));
            }
            (false, UnverifiedBuildPolicy::PromotePartial) => {
                match PromotedEra::from_version(&saved_version) {
                    Some(era) => Some(era),
                    None => {
                        generic_unverified(&value, capabilities, &saved_version)?;
                        return Ok(ValidatedReply::UnsupportedSavedVersion(saved_version));
                    }
                }
            }
        }
    };
    let promoted = profile.is_some() || experimental.is_some();
    if !promoted
        && (value
            .get("buildVerified")
            .is_some_and(|flag| flag.as_bool() != Some(true))
            || value
                .get("savedEra")
                .is_some_and(|era| era.as_str() != Some(Era::from_version(&saved_version).name())))
    {
        return Err(ValidationError::InvalidReply);
    }
    if let Some(profile) = profile {
        require_profile_envelope(&value, profile)?;
    } else if let Some(era) = experimental {
        require_promotion_envelope(&value, era)?;
    }
    let count = scalar(&value["channelCount"])?
        .as_u64()
        .ok_or(ValidationError::InvalidReply)?;
    if count > capabilities.max_channels as u64 {
        return Err(ValidationError::LimitExceeded);
    }
    let event_count = value["eventCount"]
        .as_u64()
        .ok_or(ValidationError::InvalidReply)?;
    if event_count == 0 || event_count > capabilities.max_events {
        return Err(ValidationError::LimitExceeded);
    }
    if value
        .get("parseElapsedMicros")
        .is_some_and(|elapsed| elapsed.as_u64().is_none_or(|number| number > 60_000_000))
    {
        return Err(ValidationError::InvalidReply);
    }
    let base_tempo_bpm = if value["baseTempoBpm"]["status"] == "extracted" {
        let bpm = scalar(&value["baseTempoBpm"])?
            .as_f64()
            .filter(|number| number.is_finite() && (1.0..=999.0).contains(number))
            .ok_or(ValidationError::InvalidReply)?;
        Field::Extracted(bpm)
    } else if promoted {
        // Fail-soft poison (an invalid or contradictory tempo in a promoted
        // or unverified build) is accepted as absent, never invented.
        // Inferred tempos do not exist; anything else is malformed.
        let reason = value["baseTempoBpm"]["reason"]
            .as_str()
            .ok_or(ValidationError::InvalidReply)?;
        if ![
            "BASE_TEMPO_ABSENT",
            "INVALID_BASE_TEMPO",
            "MULTIPLE_BASE_TEMPOS",
        ]
        .contains(&reason)
        {
            return Err(ValidationError::InvalidReply);
        }
        field_shape(&value["baseTempoBpm"], "unavailable")?;
        if value["baseTempoBpm"].get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        Field::Unavailable(MissingReason::BaseTempoAbsent)
    } else {
        unavailable(&value["baseTempoBpm"], "BASE_TEMPO_ABSENT")?;
        if value["baseTempoBpm"].get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        Field::Unavailable(MissingReason::BaseTempoAbsent)
    };
    let (channel_names, sample_references) = if promoted {
        // The actual version can never satisfy the qualified-build
        // inference gates, so no default label can slip through: stored
        // names are extracted, everything else stays absent.
        (
            text_list_promoted(&value["channelNames"], count as usize, false)?,
            text_list_promoted(&value["sampleReferences"], count as usize, true)?,
        )
    } else {
        (
            text_list(
                &value["channelNames"],
                count as usize,
                &saved_version,
                false,
            )?,
            text_list(
                &value["sampleReferences"],
                count as usize,
                &saved_version,
                true,
            )?,
        )
    };
    let raw_diagnostics = value["diagnostics"]
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if raw_diagnostics.len() > MAX_DIAGNOSTICS || raw_diagnostics.len() as u64 > event_count {
        return Err(ValidationError::LimitExceeded);
    }
    // Promoted experimental replies carry the unverified-build warning plus
    // per-field poison codes. Explicit promoted profiles instead carry no
    // blanket warning (their marker already scopes the profile): poison codes
    // still reflect per-field absence and never become a blanket badge.
    // Only unsupported event-255 markers are retained.
    let raw_diagnostics_empty = raw_diagnostics.is_empty();
    let mut diagnostics = Vec::with_capacity(raw_diagnostics.len());
    let mut build_warned = false;
    for diagnostic in raw_diagnostics {
        let code = diagnostic["code"]
            .as_str()
            .ok_or(ValidationError::InvalidReply)?;
        if promoted {
            if !GENERIC_DIAGNOSTIC_CODES.contains(&code) {
                return Err(ValidationError::InvalidReply);
            }
            match code {
                "UNVERIFIED_SAVED_BUILD" if profile.is_none() => build_warned = true,
                "UNVERIFIED_SAVED_BUILD" | "UNKNOWN_SAVED_ERA" => {
                    return Err(ValidationError::InvalidReply);
                }
                "UNSUPPORTED_EVENT" => {
                    if diagnostic["eventId"].as_u64() != Some(255) {
                        return Err(ValidationError::InvalidReply);
                    }
                    diagnostics.push(Diagnostic::UnsupportedEvent255);
                }
                _ => {}
            }
            continue;
        }
        if diagnostic["code"] != "UNSUPPORTED_EVENT" || diagnostic["eventId"].as_u64() != Some(255)
        {
            return Err(ValidationError::InvalidReply);
        }
        diagnostics.push(Diagnostic::UnsupportedEvent255);
    }
    if profile.is_some() {
        // Parser outcome is complete exactly when the reply has no
        // diagnostics; promoted profiles never emit the blanket warning.
        if build_warned || (outcome == "complete") != raw_diagnostics_empty {
            return Err(ValidationError::InvalidReply);
        }
    } else if experimental.is_some() {
        if !build_warned {
            return Err(ValidationError::InvalidReply);
        }
    } else if (outcome == "complete") != diagnostics.is_empty() {
        return Err(ValidationError::InvalidReply);
    }
    Ok(ValidatedReply::Metadata(ValidatedMetadata {
        outcome: match (profile, experimental) {
            (Some(_), _) => {
                if raw_diagnostics_empty {
                    MetadataOutcome::Complete
                } else {
                    MetadataOutcome::Partial
                }
            }
            // An experimental promoted snapshot always carries the
            // unverified-build warning, so it is always partial.
            (None, Some(_)) => MetadataOutcome::Partial,
            (None, None) => {
                if diagnostics.is_empty() {
                    MetadataOutcome::Complete
                } else {
                    MetadataOutcome::Partial
                }
            }
        },
        saved_version,
        base_tempo_bpm,
        channel_count: count as u16,
        channel_names,
        sample_references,
        content_sha256,
        diagnostics,
        provenance: match (profile, experimental) {
            (Some(profile), _) => SnapshotProvenance::PromotedProfile(profile.canonical()),
            (None, Some(era)) => SnapshotProvenance::UnverifiedPartial { era },
            (None, None) => SnapshotProvenance::Verified,
        },
    }))
}

/// Envelope claims a promoted reply must make: no top-level failure code,
/// an explicit unverified build, and a saved era matching the era detected
/// locally from the version string (never trusted from the reply alone).
fn require_promotion_envelope(value: &Value, era: PromotedEra) -> Result<(), ValidationError> {
    if value.get("code").is_some()
        || value["outcome"] != "partial"
        || value["buildVerified"] != false
        || value["savedEra"] != era.name()
    {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

/// Envelope claims an explicitly promoted profile reply must make: no
/// top-level failure code, never a verified-build claim, and an era matching
/// the registered profile. The exact version/build/profile contract match is
/// already checked by the marker parser.
fn require_profile_envelope(
    value: &Value,
    profile: PromotedProfile,
) -> Result<(), ValidationError> {
    if value.get("code").is_some()
        || value["buildVerified"] != false
        || value["savedEra"] != profile.era()
    {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

/// Text-list validation for promoted replies: stored names are extracted
/// and fail-soft poison stays absent. Inferred values are rejected outright:
/// the soft parser never emits them, so their presence means a spoofed or
/// malformed reply.
fn text_list_promoted(
    value: &Value,
    count: usize,
    sample: bool,
) -> Result<TextList, ValidationError> {
    let (stored_reason, poison_reasons): (&str, &[&str]) = if sample {
        (
            "SAMPLE_REFERENCE_NOT_STORED",
            &["INVALID_SAMPLE_REFERENCE", "MULTIPLE_SAMPLE_REFERENCES"],
        )
    } else {
        (
            "CHANNEL_NAME_NOT_STORED",
            &["INVALID_CHANNEL_NAME", "MULTIPLE_CHANNEL_NAMES"],
        )
    };
    let missing = if sample {
        MissingReason::SampleReferenceNotStored
    } else {
        MissingReason::ChannelNameNotStored
    };
    let status = value["status"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    field_shape(value, status)?;
    if status == "extracted" {
        if value.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        let values = value["value"]
            .as_array()
            .ok_or(ValidationError::InvalidReply)?;
        if values.len() != count {
            return Err(ValidationError::InvalidReply);
        }
        let entries = values
            .iter()
            .map(|value| text(value, sample).map(TextField::Extracted))
            .collect::<Result<_, _>>()?;
        return Ok(TextList {
            status: ListStatus::Extracted,
            entries,
        });
    }
    if status != "unavailable" {
        return Err(ValidationError::InvalidReply);
    }
    let top_reason = value["reason"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    if top_reason != stored_reason && !poison_reasons.contains(&top_reason) {
        return Err(ValidationError::InvalidReply);
    }
    let field_poisoned = top_reason != stored_reason;
    let items = value["items"]
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if items.len() != count {
        return Err(ValidationError::InvalidReply);
    }
    let mut entries = Vec::with_capacity(count);
    let mut missing_count = 0;
    for item in items {
        if item.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        match item["status"].as_str() {
            Some("extracted") => {
                entries.push(TextField::Extracted(text(scalar(item)?, sample)?));
            }
            Some("unavailable") => {
                let reason = item["reason"]
                    .as_str()
                    .ok_or(ValidationError::InvalidReply)?;
                if reason != stored_reason && !poison_reasons.contains(&reason) {
                    return Err(ValidationError::InvalidReply);
                }
                field_shape(item, "unavailable")?;
                missing_count += 1;
                entries.push(TextField::Unavailable(missing));
            }
            _ => return Err(ValidationError::InvalidReply),
        }
    }
    if missing_count == 0 && !field_poisoned {
        return Err(ValidationError::InvalidReply);
    }
    Ok(TextList {
        status: ListStatus::Unavailable(missing),
        entries,
    })
}

/// Diagnostic codes a generic fail-soft reply may carry: the
/// unverified-build/unknown-era warnings, the event-255 marker, and the
/// per-field poison codes that fail soft instead of aborting the walk.
const GENERIC_DIAGNOSTIC_CODES: &[&str] = &[
    "UNVERIFIED_SAVED_BUILD",
    "UNKNOWN_SAVED_ERA",
    "UNSUPPORTED_EVENT",
    "INVALID_BASE_TEMPO",
    "MULTIPLE_BASE_TEMPOS",
    "INVALID_CHANNEL_NAME",
    "MULTIPLE_CHANNEL_NAMES",
    "INVALID_SAMPLE_REFERENCE",
    "MULTIPLE_SAMPLE_REFERENCES",
    "INVALID_PATTERN_ID",
    "PATTERN_COUNT_LIMIT",
    "INVALID_PATTERN_NAME",
    "CONFLICTING_PATTERN_NAMES",
    "PATTERN_NAME_WITHOUT_ID",
    "TEXT_ENCODING_UNVERIFIED",
    "PLUGIN_REFERENCE_LIMIT",
    "PLAYLIST_POSITION_OVERFLOW",
];

/// Structural checks for a generic fail-soft reply on an unverified build.
/// Field values are intentionally not trusted or retained; this only
/// proves the envelope is a bounded, well-formed partial parse carrying
/// the required unverified-build/unknown-era warning.
fn generic_unverified(
    value: &Value,
    capabilities: &ParserCapabilities,
    saved_version: &str,
) -> Result<(), ValidationError> {
    if value.get("code").is_some()
        || value["outcome"] != "partial"
        || value["buildVerified"] != false
        || value["savedEra"].as_str() != Some(Era::from_version(saved_version).name())
    {
        return Err(ValidationError::InvalidReply);
    }
    let event_count = value["eventCount"]
        .as_u64()
        .ok_or(ValidationError::InvalidReply)?;
    if event_count == 0 || event_count > capabilities.max_events {
        return Err(ValidationError::LimitExceeded);
    }
    for name in INITIAL_FIELDS {
        let status = value[name]["status"]
            .as_str()
            .ok_or(ValidationError::InvalidReply)?;
        if !matches!(
            status,
            "extracted" | "inferred" | "unavailable" | "unsupported"
        ) {
            return Err(ValidationError::InvalidReply);
        }
    }
    let raw_diagnostics = value["diagnostics"]
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if raw_diagnostics.len() > MAX_DIAGNOSTICS || raw_diagnostics.len() as u64 > event_count {
        return Err(ValidationError::LimitExceeded);
    }
    let mut warned = false;
    for diagnostic in raw_diagnostics {
        let code = diagnostic["code"]
            .as_str()
            .ok_or(ValidationError::InvalidReply)?;
        if !GENERIC_DIAGNOSTIC_CODES.contains(&code) {
            return Err(ValidationError::InvalidReply);
        }
        if code == "UNSUPPORTED_EVENT" && diagnostic["eventId"].as_u64() != Some(255) {
            return Err(ValidationError::InvalidReply);
        }
        warned |= matches!(code, "UNVERIFIED_SAVED_BUILD" | "UNKNOWN_SAVED_ERA");
    }
    if !warned {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

fn empty_diagnostics(value: &Value) -> Result<(), ValidationError> {
    if value["diagnostics"]
        .as_array()
        .is_none_or(|items| !items.is_empty())
    {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}
