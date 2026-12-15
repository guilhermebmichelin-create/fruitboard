//! Enforceable matcher work bounds (issue #504, threat-model A5/T-06).
//!
//! These are conservative native stops for suggestion evaluation, not measured
//! performance budgets. Measurement evidence is recorded separately in the
//! implementation authority review.

/// Version of the persisted evidence schema.
pub const EXPORT_MATCH_EVIDENCE_VERSION: u32 = 1;

/// Maximum export candidates evaluated in one matcher pass (aligned with the
/// enumeration candidate bound).
pub const MAX_MATCH_CANDIDATES: usize = 10_000;

/// Maximum project display records evaluated in one matcher pass.
pub const EXPORT_MATCH_MAX_PROJECTS: usize = 10_000;

/// Maximum candidate/project pair comparisons in one pass. A larger bounded
/// input set returns fixed `resource_limit` and writes nothing.
pub const EXPORT_MATCH_MAX_COMPARISONS: u64 = 1_000_000;

/// Maximum suggestion rows a single pass may produce before returning fixed
/// `resource_limit` with zero writes.
pub const EXPORT_MATCH_MAX_SUGGESTIONS: usize = 20_000;

/// Minimum score required to emit a suggestion before ambiguity evidence is
/// applied. Ambiguous candidates already above the threshold remain separate
/// explicit suggestions with ambiguity clauses.
pub const MIN_SUGGESTION_SCORE: u8 = 40;

/// Maximum relative folder components used for proximity comparison.
pub const MAX_MATCH_FOLDER_COMPONENTS: usize = 64;

/// Maximum total UTF-8 bytes of folder components.
pub const MAX_MATCH_FOLDER_BYTES: usize = 32 * 1024;

/// Maximum normalized stem tokens considered per filename.
pub const MAX_MATCH_TOKENS: usize = 32;

/// Maximum UTF-8 bytes per normalized token.
pub const MAX_MATCH_TOKEN_BYTES: usize = 64;

/// Metadata-size heuristic only (never a content claim): files smaller than
/// this receive a small evidence penalty.
pub(crate) const TINY_FILE_BYTES: u64 = 64 * 1024;

/// Name tokens that may indicate a stem or sample. Classification remains an
/// explicit unreviewed heuristic, never a factual or reliable claim.
pub(crate) const SAMPLE_LIKE_TOKENS: &[&str] = &[
    "kick", "snare", "hat", "hihat", "clap", "bass", "sub", "lead", "synth", "pad", "fx", "perc",
    "drum", "drums", "loop", "loops", "stem", "stems", "vocal", "vocals", "vox", "acapella",
    "sample", "samples", "oneshot", "808", "909", "track", "insert", "mixer", "channel",
];
