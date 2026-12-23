//! Metadata-only Phase 7 export candidate enumeration (issue #503).
//!
//! This crate reuses the handle-bound filesystem traversal and authoritative
//! completion rules from `fruitboard-filesystem-enumeration`. It has no
//! content-read, header-probe, hash, decode, playback, protocol, parser, or
//! write method. Every candidate is metadata only (name, size, modification
//! time, qualified local-NTFS identity, and link count).
//!
//! The v1 format matrix is closed to `.wav`, `.mp3`, and `.flac`. Common
//! unsupported audio extensions are reported with a fixed `unsupported_format`
//! exclusion and are never opened for content. This slice also keeps the A1
//! boundary: discovering candidates grants no audio-content read authority.
//! The explicit media-read grant/revocation/upgrade contract belongs to the
//! safe local media protocol slice; no content read is implemented here.

mod format;
mod path;

#[cfg(test)]
mod tests;
#[cfg(all(test, windows))]
mod windows_tests;

use fruitboard_filesystem_enumeration as fs_enum;
use fs_enum::{
    BatchSink, Cancellation, EnumerationLimits, EnumerationPolicy, FilesystemPort, Observation,
    ObservationBatch, Outcome, ProgressSink, SinkError,
};

pub use format::AudioExportFormat;
pub use fs_enum::{NeverCancelled, NoProgress, WindowsFilesystemPort};
pub use path::{
    ExportLocator, LocatorError, MAX_COMPONENT_UTF16, MAX_DISPLAY_FILENAME_BYTES,
    MAX_DISPLAY_FILENAME_UTF16, MAX_LOCATOR_BYTES, MAX_LOCATOR_COMPONENTS,
    validate_display_filename, validate_relative_locator,
};

/// Enforceable Phase 7 v1 enumeration limits. These are conservative native
/// stops, not measured performance budgets; measurement evidence is recorded
/// separately in the implementation review.
pub const MAX_EXPORT_CANDIDATES: usize = 10_000;
pub const MAX_EXPORT_DEPTH: usize = 64;
pub const MAX_EXPORT_DIRECTORIES: usize = 100_000;
pub const MAX_EXPORT_ENTRIES: usize = 1_000_000;
pub const MAX_EXPORT_PATH_BYTES: usize = 32 * 1024;
pub const MAX_EXPORT_TOTAL_PATH_BYTES: usize = 4 * 1024 * 1024;
/// The largest candidate metadata observation accepted without reading it.
/// Larger candidates are excluded with the fixed `oversized` reason.
pub const MAX_EXPORT_CANDIDATE_BYTES: u64 = 4 * 1024 * 1024 * 1024;

/// Final traversal outcome. Only `Complete` is authoritative.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExportEnumerationOutcome {
    Complete,
    Partial,
    Denied,
    RootUnavailable,
    Cancelled,
    ResourceLimit,
    SinkFailed,
    Invalid,
    UnsupportedFilesystem,
}

impl ExportEnumerationOutcome {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Partial => "partial",
            Self::Denied => "denied",
            Self::RootUnavailable => "root_unavailable",
            Self::Cancelled => "cancelled",
            Self::ResourceLimit => "resource_limit",
            Self::SinkFailed => "sink_failed",
            Self::Invalid => "invalid",
            Self::UnsupportedFilesystem => "unsupported_filesystem",
        }
    }

    pub fn is_authoritative(self) -> bool {
        self == Self::Complete
    }
}

impl From<Outcome> for ExportEnumerationOutcome {
    fn from(value: Outcome) -> Self {
        match value {
            Outcome::Complete => Self::Complete,
            Outcome::Partial => Self::Partial,
            Outcome::Denied => Self::Denied,
            Outcome::RootUnavailable => Self::RootUnavailable,
            Outcome::Cancelled => Self::Cancelled,
            Outcome::ResourceLimit => Self::ResourceLimit,
            Outcome::SinkFailed => Self::SinkFailed,
            Outcome::Invalid => Self::Invalid,
            Outcome::UnsupportedFilesystem => Self::UnsupportedFilesystem,
        }
    }
}

/// Fixed reason an audio-family file was not stored as a candidate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExportExclusionReason {
    UnsupportedFormat,
    Oversized,
    FilenameTooLong,
    InvalidLocator,
}

impl ExportExclusionReason {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::UnsupportedFormat => "unsupported_format",
            Self::Oversized => "oversized",
            Self::FilenameTooLong => "filename_too_long",
            Self::InvalidLocator => "invalid_locator",
        }
    }
}

/// A fixed, bounded exclusion record. No source path or raw OS text is kept.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportExclusion {
    label: String,
    reason: ExportExclusionReason,
}

impl ExportExclusion {
    pub fn label(&self) -> &str {
        &self.label
    }

    pub fn reason(&self) -> ExportExclusionReason {
        self.reason
    }
}

/// Canonical qualified local-NTFS identity. No `Debug`/`Serialize`: it is
/// private source evidence used by native authority checks, not IPC text.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportIdentity {
    volume_serial: String,
    file_id: String,
}

impl ExportIdentity {
    pub fn volume_serial(&self) -> &str {
        &self.volume_serial
    }

    pub fn file_id(&self) -> &str {
        &self.file_id
    }
}

/// Hardlink ownership policy input. A4 forbids treating a path, file identity,
/// or extension as proof of exclusive in-root ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HardlinkState {
    /// The filesystem reported exactly one directory entry for this file.
    Exclusive,
    /// Multiple links, an unreported count, or any uncertain link evidence.
    /// Content reads are refused until a reviewed policy permits otherwise.
    Ambiguous,
}

impl HardlinkState {
    fn from_count(count: Option<u32>) -> Self {
        if count == Some(1) {
            Self::Exclusive
        } else {
            Self::Ambiguous
        }
    }

    pub fn content_reads_allowed_by_hardlink_policy(self) -> bool {
        self == Self::Exclusive
    }
}

/// One metadata-only export candidate. This type has no `Debug`, `Serialize`,
/// or `Deserialize` because it carries a private filesystem locator.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportCandidate {
    locator: ExportLocator,
    locator_key_v1: String,
    display_filename: String,
    format: AudioExportFormat,
    byte_size: u64,
    modified_at_ns: i64,
    identity: ExportIdentity,
    hardlink_count: Option<u32>,
}

impl ExportCandidate {
    pub fn locator(&self) -> &ExportLocator {
        &self.locator
    }

    pub fn locator_key_v1(&self) -> &str {
        &self.locator_key_v1
    }

    pub fn display_filename(&self) -> &str {
        &self.display_filename
    }

    pub fn format(&self) -> AudioExportFormat {
        self.format
    }

    pub fn byte_size(&self) -> u64 {
        self.byte_size
    }

    pub fn modified_at_ns(&self) -> i64 {
        self.modified_at_ns
    }

    pub fn identity(&self) -> &ExportIdentity {
        &self.identity
    }

    pub fn hardlink_count(&self) -> Option<u32> {
        self.hardlink_count
    }

    pub fn hardlink_state(&self) -> HardlinkState {
        HardlinkState::from_count(self.hardlink_count)
    }

    /// This slice never reads audio content; even an exclusive-link candidate
    /// still requires the separate media-read grant implemented later.
    pub fn content_read_eligible(&self) -> bool {
        false
    }
}

/// Bounded metadata-only traversal limits for audio candidates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExportEnumerationLimits {
    pub max_candidates: usize,
    pub max_depth: usize,
    pub max_directories: usize,
    pub max_entries: usize,
    pub max_path_bytes: usize,
    pub max_total_path_bytes: usize,
    pub max_candidate_bytes: u64,
}

impl Default for ExportEnumerationLimits {
    fn default() -> Self {
        Self {
            max_candidates: MAX_EXPORT_CANDIDATES,
            max_depth: MAX_EXPORT_DEPTH,
            max_directories: MAX_EXPORT_DIRECTORIES,
            max_entries: MAX_EXPORT_ENTRIES,
            max_path_bytes: MAX_EXPORT_PATH_BYTES,
            max_total_path_bytes: MAX_EXPORT_TOTAL_PATH_BYTES,
            max_candidate_bytes: MAX_EXPORT_CANDIDATE_BYTES,
        }
    }
}

impl ExportEnumerationLimits {
    /// Limits are hard-capped at the acceptance constants; a caller may lower
    /// them for tests or conservative configurations but can never raise them.
    pub fn validate(&self) -> bool {
        self.max_candidates > 0
            && self.max_candidates <= MAX_EXPORT_CANDIDATES
            && self.max_depth > 0
            && self.max_depth <= MAX_EXPORT_DEPTH
            && self.max_directories > 0
            && self.max_directories <= MAX_EXPORT_DIRECTORIES
            && self.max_entries > 0
            && self.max_entries <= MAX_EXPORT_ENTRIES
            && self.max_path_bytes > 0
            && self.max_path_bytes <= MAX_EXPORT_PATH_BYTES
            && self.max_total_path_bytes > 0
            && self.max_total_path_bytes <= MAX_EXPORT_TOTAL_PATH_BYTES
            && self.max_candidate_bytes > 0
            && self.max_candidate_bytes <= MAX_EXPORT_CANDIDATE_BYTES
    }
}

/// Metadata-only result. This type has no `Debug` because it carries private
/// locators; only fixed outcome/reason codes and approved display labels may
/// cross a later IPC adapter.
#[derive(Clone, Eq, PartialEq)]
pub struct ExportEnumerationResult {
    outcome: ExportEnumerationOutcome,
    candidates: Vec<ExportCandidate>,
    exclusions: Vec<ExportExclusion>,
    directories_visited: usize,
    entries_examined: usize,
}

impl ExportEnumerationResult {
    fn empty(outcome: ExportEnumerationOutcome) -> Self {
        Self {
            outcome,
            candidates: Vec::new(),
            exclusions: Vec::new(),
            directories_visited: 0,
            entries_examined: 0,
        }
    }

    pub fn outcome(&self) -> ExportEnumerationOutcome {
        self.outcome
    }

    pub fn is_authoritative(&self) -> bool {
        self.outcome.is_authoritative()
    }

    pub fn candidates(&self) -> &[ExportCandidate] {
        &self.candidates
    }

    pub fn exclusions(&self) -> &[ExportExclusion] {
        &self.exclusions
    }

    pub fn directories_visited(&self) -> usize {
        self.directories_visited
    }

    pub fn entries_examined(&self) -> usize {
        self.entries_examined
    }
}

#[derive(Default)]
struct CollectingSink {
    observations: Vec<Observation>,
    discarded: bool,
}

impl BatchSink for CollectingSink {
    fn accept(&mut self, batch: ObservationBatch) -> Result<(), SinkError> {
        if self.discarded {
            return Err(SinkError::Rejected);
        }
        self.observations.extend(batch.records);
        Ok(())
    }

    fn discard(&mut self) {
        self.discarded = true;
        self.observations.clear();
    }
}

/// Enumerate metadata-only audio export candidates under one already-selected
/// local-NTFS root. Partial, denied, offline, changed, cancelled, invalid, or
/// resource-limited runs return no candidates and no exclusions so a caller
/// cannot accidentally persist or mark missing anything from them.
pub fn enumerate_audio_exports<P, C, R>(
    port: &mut P,
    root: &std::path::Path,
    limits: &ExportEnumerationLimits,
    cancellation: &C,
    progress: &mut R,
) -> ExportEnumerationResult
where
    P: FilesystemPort,
    C: Cancellation,
    R: ProgressSink,
{
    if !limits.validate() {
        return ExportEnumerationResult::empty(ExportEnumerationOutcome::Invalid);
    }
    let shared_limits = EnumerationLimits {
        max_directories: limits.max_directories,
        max_entries: limits.max_entries,
        max_observations: limits.max_candidates,
        max_path_bytes: limits.max_path_bytes,
        max_total_path_bytes: limits.max_total_path_bytes,
        max_depth: limits.max_depth,
        ..EnumerationLimits::default()
    };
    let mut sink = CollectingSink::default();
    let report = fs_enum::enumerate_with_policy(
        port,
        root,
        &shared_limits,
        cancellation,
        EnumerationPolicy::AUDIO_EXPORT,
        &mut sink,
        progress,
    );
    let outcome = ExportEnumerationOutcome::from(report.outcome);
    if !report.authoritative || !outcome.is_authoritative() || sink.discarded {
        return ExportEnumerationResult::empty(outcome);
    }
    let mut candidates = Vec::new();
    let mut exclusions = Vec::new();
    // Win32-aliasing entry names are excluded by the filesystem enumerator
    // before they become observations. Surface them in traversal order with
    // the same fixed exclusion reasons the media classifier uses.
    let alias_exclusions = report
        .exclusions
        .iter()
        .filter(|exclusion| exclusion.reason == fs_enum::ExclusionReason::WindowsAlias)
        .filter_map(|exclusion| {
            let raw_filename = exclusion
                .display_path
                .as_str()
                .rsplit('\\')
                .next()
                .unwrap_or_default();
            let reason = alias_exclusion_reason(raw_filename)?;
            Some((
                exclusion.preceding_observations,
                bounded_label(raw_filename),
                reason,
            ))
        })
        .collect::<Vec<_>>();
    let mut next_alias = 0usize;
    for (index, observation) in sink.observations.into_iter().enumerate() {
        while let Some((preceding, label, reason)) = alias_exclusions.get(next_alias) {
            if *preceding > index {
                break;
            }
            exclusions.push(ExportExclusion {
                label: label.clone(),
                reason: *reason,
            });
            next_alias += 1;
        }
        classify_observation(observation, limits, &mut candidates, &mut exclusions);
    }
    for (_, label, reason) in alias_exclusions.into_iter().skip(next_alias) {
        exclusions.push(ExportExclusion { label, reason });
    }
    ExportEnumerationResult {
        outcome,
        candidates,
        exclusions,
        directories_visited: report.directories_visited,
        entries_examined: report.entries_examined,
    }
}

const UNSUPPORTED_AUDIO_EXTENSIONS: [&str; 10] = [
    "wave", "aac", "ogg", "oga", "opus", "m4a", "mp4", "wma", "aif", "aiff",
];

fn alias_exclusion_reason(raw_filename: &str) -> Option<ExportExclusionReason> {
    let (_, extension) = raw_filename.rsplit_once('.')?;
    if AudioExportFormat::from_extension(extension).is_some() {
        if raw_filename.len() > MAX_DISPLAY_FILENAME_BYTES
            || raw_filename.encode_utf16().count() > MAX_DISPLAY_FILENAME_UTF16
        {
            Some(ExportExclusionReason::FilenameTooLong)
        } else {
            Some(ExportExclusionReason::InvalidLocator)
        }
    } else if UNSUPPORTED_AUDIO_EXTENSIONS
        .iter()
        .any(|candidate| extension.eq_ignore_ascii_case(candidate))
    {
        Some(ExportExclusionReason::UnsupportedFormat)
    } else {
        None
    }
}

fn classify_observation(
    observation: Observation,
    limits: &ExportEnumerationLimits,
    candidates: &mut Vec<ExportCandidate>,
    exclusions: &mut Vec<ExportExclusion>,
) {
    let raw_filename = observation
        .display_path
        .as_str()
        .rsplit('\\')
        .next()
        .unwrap_or_default();
    let label = bounded_label(raw_filename);
    let Some(format) = raw_filename
        .rsplit_once('.')
        .and_then(|(_, ext)| AudioExportFormat::from_extension(ext))
    else {
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::UnsupportedFormat,
        });
        return;
    };
    if raw_filename.len() > MAX_DISPLAY_FILENAME_BYTES
        || raw_filename.encode_utf16().count() > MAX_DISPLAY_FILENAME_UTF16
    {
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::FilenameTooLong,
        });
        return;
    }
    let Ok(locator) = ExportLocator::parse(observation.locator.as_str()) else {
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::InvalidLocator,
        });
        return;
    };
    if locator.format() != format {
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::InvalidLocator,
        });
        return;
    }
    if observation.byte_size > limits.max_candidate_bytes {
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::Oversized,
        });
        return;
    }
    let Ok(modified_at_ns) = i64::try_from(observation.modified_unix_ns) else {
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::InvalidLocator,
        });
        return;
    };
    let Some(identity) = observation.identity else {
        // The AUDIO_EXPORT policy already fails closed on missing identity;
        // this defensive branch never stores an unqualified candidate.
        exclusions.push(ExportExclusion {
            label,
            reason: ExportExclusionReason::InvalidLocator,
        });
        return;
    };
    // The Windows port already maps zero links to an unreported count; a
    // custom port's zero is normalized the same way so an authoritative
    // candidate never carries a link count storage rejects as invalid.
    candidates.push(ExportCandidate {
        display_filename: locator.filename().to_owned(),
        locator,
        locator_key_v1: observation.locator_key_v1.as_str().to_owned(),
        format,
        byte_size: observation.byte_size,
        modified_at_ns,
        identity: ExportIdentity {
            volume_serial: identity.volume_serial.to_string(),
            file_id: identity.file_id.to_string(),
        },
        hardlink_count: observation.hardlink_count.filter(|count| *count > 0),
    });
}

/// Validate an opaque boundary-owned `LocatorKeyV1` string before storage.
///
/// The bare root envelope and malformed/non-canonical keys are rejected; the
/// 32 KiB locator bound is shared with the export locator syntax.
pub fn validate_locator_key_v1(value: &str) -> bool {
    value.len() <= MAX_LOCATOR_BYTES
        && fs_enum::LocatorKeyV1::decode(value)
            .is_ok_and(|key| key != fs_enum::LocatorKeyV1::root())
}

fn bounded_label(value: &str) -> String {
    let mut out = String::new();
    for character in value.chars() {
        // Exclusion labels are UI text too: replace control/bidi format
        // characters instead of shipping them to a later display surface.
        let character = if path::unsafe_control(character) {
            '\u{fffd}'
        } else {
            character
        };
        if out.len() + character.len_utf8() > MAX_DISPLAY_FILENAME_BYTES {
            break;
        }
        out.push(character);
    }
    while out.encode_utf16().count() > MAX_DISPLAY_FILENAME_UTF16 {
        out.pop();
    }
    out
}
