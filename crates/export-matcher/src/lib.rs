//! Deterministic, metadata-only Phase 7 export matcher (issue #504).
//!
//! This crate is a pure evaluation boundary. It never touches the filesystem,
//! audio bytes, parser payloads, hashes, clocks, network, or renderer input.
//! Matching inputs are validated stored display metadata and bounded relative
//! folder components supplied by native storage. Outputs are persistent
//! suggestion-only proposals carrying explicit evidence, score, and the
//! rule/algorithm version. A suggestion never confirms, plays, or grants any
//! audio-read authority.
//!
//! Name heuristics cannot reliably classify stems, samples, or finished
//! exports. A stem/sample-like name keeps an explicit unreviewed heuristic
//! classification in its evidence and is never excluded as fact or
//! auto-confirmed.

#![forbid(unsafe_code)]

use fruitboard_media_enumeration::validate_display_filename;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use unicode_normalization::UnicodeNormalization;

mod limits;
mod text;

pub use limits::{
    EXPORT_MATCH_EVIDENCE_VERSION, EXPORT_MATCH_MAX_COMPARISONS, EXPORT_MATCH_MAX_PROJECTS,
    EXPORT_MATCH_MAX_SUGGESTIONS, MAX_MATCH_CANDIDATES, MAX_MATCH_FOLDER_BYTES,
    MAX_MATCH_FOLDER_COMPONENTS, MAX_MATCH_TOKEN_BYTES, MAX_MATCH_TOKENS, MIN_SUGGESTION_SCORE,
};
pub use text::{MAX_EVIDENCE_TEXT_BYTES, validate_project_display_text};

/// Current matcher algorithm/rule version persisted with every suggestion.
pub const EXPORT_MATCH_ALGORITHM_VERSION: &str = "export-match-v1";

/// Maximum evidence clauses kept in one suggestion. Evidence text labels are
/// bounded separately by [`MAX_EVIDENCE_TEXT_BYTES`] UTF-8 bytes and 128
/// UTF-16 units.
pub const MAX_EVIDENCE_CLAUSES: usize = 16;

/// Maximum serialized evidence bytes accepted by the storage boundary.
pub const MAX_EVIDENCE_JSON_BYTES: usize = 4096;

/// Fixed input validation failure categories. No input text is retained.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MatchInputError {
    InvalidIdentifier,
    InvalidAlgorithmVersion,
    InvalidDisplayText,
    InvalidFilename,
    InvalidFolder,
    InvalidLimits,
}

impl MatchInputError {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::InvalidIdentifier => "invalid_identifier",
            Self::InvalidAlgorithmVersion => "invalid_algorithm_version",
            Self::InvalidDisplayText => "invalid_display_text",
            Self::InvalidFilename => "invalid_filename",
            Self::InvalidFolder => "invalid_folder",
            Self::InvalidLimits => "invalid_limits",
        }
    }
}

impl std::fmt::Display for MatchInputError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_code())
    }
}

impl std::error::Error for MatchInputError {}

/// Fixed matcher outcome. Only `Complete` is authoritative and writable.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchOutcome {
    Complete,
    Invalid,
    ResourceLimit,
}

impl MatchOutcome {
    pub fn as_code(self) -> &'static str {
        match self {
            Self::Complete => "complete",
            Self::Invalid => "invalid",
            Self::ResourceLimit => "resource_limit",
        }
    }

    pub fn is_authoritative(self) -> bool {
        self == Self::Complete
    }
}

/// Enforceable matcher work limits. Callers may lower but never raise the
/// acceptance constants. Breaches return a fixed `resource_limit` outcome with
/// zero suggestions and zero writes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchLimits {
    pub max_candidates: usize,
    pub max_projects: usize,
    pub max_comparisons: u64,
    pub max_suggestions: usize,
    pub max_evidence_clauses: usize,
}

impl Default for MatchLimits {
    fn default() -> Self {
        Self {
            max_candidates: MAX_MATCH_CANDIDATES,
            max_projects: EXPORT_MATCH_MAX_PROJECTS,
            max_comparisons: EXPORT_MATCH_MAX_COMPARISONS,
            max_suggestions: EXPORT_MATCH_MAX_SUGGESTIONS,
            max_evidence_clauses: MAX_EVIDENCE_CLAUSES,
        }
    }
}

impl MatchLimits {
    pub fn validate(&self) -> bool {
        self.max_candidates > 0
            && self.max_candidates <= MAX_MATCH_CANDIDATES
            && self.max_projects > 0
            && self.max_projects <= EXPORT_MATCH_MAX_PROJECTS
            && self.max_comparisons > 0
            && self.max_comparisons <= EXPORT_MATCH_MAX_COMPARISONS
            && self.max_suggestions > 0
            && self.max_suggestions <= EXPORT_MATCH_MAX_SUGGESTIONS
            && self.max_evidence_clauses > 0
            && self.max_evidence_clauses <= MAX_EVIDENCE_CLAUSES
    }
}

/// One metadata-only export candidate supplied by native storage. Folder
/// components are private relative path data and never appear in evidence.
/// This type deliberately has no `Debug` or `Serialize` implementation.
#[derive(Clone, Eq, PartialEq)]
pub struct MatchCandidate {
    exported_audio_id: String,
    display_filename: String,
    byte_size: u64,
    modified_at_ns: i64,
    ambiguous_hardlink: bool,
    root_key: String,
    folder_components: Vec<String>,
}

impl MatchCandidate {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        exported_audio_id: &str,
        display_filename: &str,
        byte_size: u64,
        modified_at_ns: i64,
        ambiguous_hardlink: bool,
        root_key: &str,
        folder_components: Vec<String>,
    ) -> Result<Self, MatchInputError> {
        if !valid_opaque_id(exported_audio_id) || !valid_opaque_id(root_key) {
            return Err(MatchInputError::InvalidIdentifier);
        }
        if modified_at_ns < 0 {
            return Err(MatchInputError::InvalidDisplayText);
        }
        validate_display_filename(display_filename)
            .map_err(|_| MatchInputError::InvalidFilename)?;
        if !text::valid_candidate_display_text(display_filename) {
            return Err(MatchInputError::InvalidFilename);
        }
        validate_folder(&folder_components)?;
        Ok(Self {
            exported_audio_id: exported_audio_id.to_owned(),
            display_filename: display_filename.to_owned(),
            byte_size,
            modified_at_ns,
            ambiguous_hardlink,
            root_key: root_key.to_owned(),
            folder_components,
        })
    }

    pub fn exported_audio_id(&self) -> &str {
        &self.exported_audio_id
    }

    pub fn display_filename(&self) -> &str {
        &self.display_filename
    }

    pub fn byte_size(&self) -> u64 {
        self.byte_size
    }

    pub fn modified_at_ns(&self) -> i64 {
        self.modified_at_ns
    }

    pub fn ambiguous_hardlink(&self) -> bool {
        self.ambiguous_hardlink
    }
}

/// One stored project display candidate supplied by native storage. No saved
/// FLP path or sample reference is accepted here. This type deliberately has
/// no `Debug` or `Serialize` implementation.
#[derive(Clone, Eq, PartialEq)]
pub struct MatchProject {
    project_file_id: String,
    display_filename: String,
    modified_at_ms: i64,
    root_key: String,
    folder_components: Vec<String>,
}

impl MatchProject {
    pub fn new(
        project_file_id: &str,
        display_filename: &str,
        modified_at_ms: i64,
        root_key: &str,
        folder_components: Vec<String>,
    ) -> Result<Self, MatchInputError> {
        if !valid_opaque_id(project_file_id) || !valid_opaque_id(root_key) {
            return Err(MatchInputError::InvalidIdentifier);
        }
        if modified_at_ms < 0 {
            return Err(MatchInputError::InvalidDisplayText);
        }
        if !validate_project_display_text(display_filename) {
            return Err(MatchInputError::InvalidDisplayText);
        }
        validate_folder(&folder_components)?;
        Ok(Self {
            project_file_id: project_file_id.to_owned(),
            display_filename: display_filename.to_owned(),
            modified_at_ms,
            root_key: root_key.to_owned(),
            folder_components,
        })
    }

    pub fn project_file_id(&self) -> &str {
        &self.project_file_id
    }

    pub fn display_filename(&self) -> &str {
        &self.display_filename
    }
}

/// Fixed evidence clause vocabulary. The persisted evidence carries clause
/// codes and deterministic weights, never a bare score alone.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchEvidenceCode {
    NormalizedStemExact,
    NormalizedStemExactWithExportSuffix,
    NormalizedStemTokenOverlap,
    ExportVersionSuffix,
    SameFolder,
    NestedExportFolder,
    NearbyFolder,
    DistantFolder,
    DifferentRoot,
    ModifiedAfterProject,
    ModifiedBeforeProject,
    TinyFile,
    StemOrSampleLikeNameUnreviewed,
    AmbiguousHardlinkUnreviewed,
    AmbiguousCandidateForProject,
    AmbiguousProjectForCandidate,
}

impl MatchEvidenceCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NormalizedStemExact => "normalized_stem_exact",
            Self::NormalizedStemExactWithExportSuffix => "normalized_stem_exact_with_export_suffix",
            Self::NormalizedStemTokenOverlap => "normalized_stem_token_overlap",
            Self::ExportVersionSuffix => "export_version_suffix",
            Self::SameFolder => "same_folder",
            Self::NestedExportFolder => "nested_export_folder",
            Self::NearbyFolder => "nearby_folder",
            Self::DistantFolder => "distant_folder",
            Self::DifferentRoot => "different_root",
            Self::ModifiedAfterProject => "modified_after_project",
            Self::ModifiedBeforeProject => "modified_before_project",
            Self::TinyFile => "tiny_file",
            Self::StemOrSampleLikeNameUnreviewed => "stem_or_sample_like_name_unreviewed",
            Self::AmbiguousHardlinkUnreviewed => "ambiguous_hardlink_unreviewed",
            Self::AmbiguousCandidateForProject => "ambiguous_candidate_for_project",
            Self::AmbiguousProjectForCandidate => "ambiguous_project_for_candidate",
        }
    }

    fn deterministic_weight(self, weight: i32) -> bool {
        match self {
            Self::NormalizedStemExact => weight == 50,
            Self::NormalizedStemExactWithExportSuffix => weight == 42,
            Self::NormalizedStemTokenOverlap => (16..=30).contains(&weight),
            Self::ExportVersionSuffix => weight == 8,
            Self::SameFolder => weight == 20,
            Self::NestedExportFolder => weight == 15,
            Self::NearbyFolder => weight == 5 || weight == 10,
            Self::DistantFolder => weight == -5,
            Self::DifferentRoot => weight == 0,
            Self::ModifiedAfterProject => weight == 5,
            Self::ModifiedBeforeProject => weight == -5,
            Self::TinyFile => weight == -5,
            Self::StemOrSampleLikeNameUnreviewed => weight == -10,
            Self::AmbiguousHardlinkUnreviewed => weight == -5,
            Self::AmbiguousCandidateForProject => weight == -10,
            Self::AmbiguousProjectForCandidate => weight == -10,
        }
    }

    fn is_stem_evidence(self) -> bool {
        matches!(
            self,
            Self::NormalizedStemExact
                | Self::NormalizedStemExactWithExportSuffix
                | Self::NormalizedStemTokenOverlap
        )
    }

    fn is_folder_relation(self) -> bool {
        matches!(
            self,
            Self::SameFolder
                | Self::NestedExportFolder
                | Self::NearbyFolder
                | Self::DistantFolder
                | Self::DifferentRoot
        )
    }

    fn is_modification_order(self) -> bool {
        matches!(
            self,
            Self::ModifiedAfterProject | Self::ModifiedBeforeProject
        )
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MatchEvidenceClause {
    pub code: MatchEvidenceCode,
    pub weight: i32,
}

impl MatchEvidenceClause {
    fn new(code: MatchEvidenceCode, weight: i32) -> Self {
        Self { code, weight }
    }
}

/// Explicit unreviewed review state persisted with every suggestion.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchReviewState {
    UnreviewedSuggestion,
}

/// Presentation hint consumed by the later confirmation/override UI. A
/// suggestion is always "likely", never presented as a confirmed fact.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchPresentation {
    Likely,
}

/// Name-only heuristic classification. This is explicitly heuristic and never
/// a reliable claim that a file is a stem, sample, or finished export.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchNameClassification {
    StemOrSampleLikeNameHeuristicUnreviewed,
    Unclassified,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchAmbiguity {
    Unique,
    MultipleCandidates,
    MultipleProjects,
    Both,
}

/// Persisted, bounded, text-only evidence. No path, folder component, audio
/// body, hash, or raw OS/parser data is stored here. Labels are truncated to
/// the evidence text bound; they are never HTML or URL construction input.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MatchEvidence {
    pub evidence_version: u32,
    pub rule_version: String,
    pub review_state: MatchReviewState,
    pub presentation: MatchPresentation,
    pub requires_explicit_confirmation: bool,
    pub name_classification: MatchNameClassification,
    pub ambiguity: MatchAmbiguity,
    pub candidate_label: String,
    pub project_label: String,
    pub clauses: Vec<MatchEvidenceClause>,
}

impl MatchEvidence {
    /// Validate persisted evidence against the closed contract. Malformed or
    /// tampered evidence is rejected instead of returned to a caller.
    pub fn validate(&self, expected_algorithm_version: &str) -> bool {
        self.evidence_version == EXPORT_MATCH_EVIDENCE_VERSION
            && self.rule_version == expected_algorithm_version
            && valid_algorithm_version(&self.rule_version)
            && self.review_state == MatchReviewState::UnreviewedSuggestion
            && self.presentation == MatchPresentation::Likely
            && self.requires_explicit_confirmation
            && text::valid_evidence_text(&self.candidate_label)
            && text::valid_evidence_text(&self.project_label)
            && !self.clauses.is_empty()
            && self.clauses.len() <= MAX_EVIDENCE_CLAUSES
            && self.valid_clause_semantics()
    }

    fn valid_clause_semantics(&self) -> bool {
        let mut seen = BTreeSet::new();
        let mut stem_evidence = 0usize;
        let mut folder_relation = 0usize;
        let mut modification_order = 0usize;
        for clause in &self.clauses {
            if !clause.code.deterministic_weight(clause.weight) || !seen.insert(clause.code) {
                return false;
            }
            if clause.code.is_stem_evidence() {
                stem_evidence += 1;
            }
            if clause.code.is_folder_relation() {
                folder_relation += 1;
            }
            if clause.code.is_modification_order() {
                modification_order += 1;
            }
        }
        let sample_like = self.name_classification
            == MatchNameClassification::StemOrSampleLikeNameHeuristicUnreviewed;
        let multiple_candidates = matches!(
            self.ambiguity,
            MatchAmbiguity::MultipleCandidates | MatchAmbiguity::Both
        );
        let multiple_projects = matches!(
            self.ambiguity,
            MatchAmbiguity::MultipleProjects | MatchAmbiguity::Both
        );
        stem_evidence == 1
            && folder_relation == 1
            && modification_order == 1
            && seen.contains(&MatchEvidenceCode::StemOrSampleLikeNameUnreviewed) == sample_like
            && seen.contains(&MatchEvidenceCode::AmbiguousCandidateForProject)
                == multiple_candidates
            && seen.contains(&MatchEvidenceCode::AmbiguousProjectForCandidate) == multiple_projects
            && (!seen.contains(&MatchEvidenceCode::NormalizedStemExactWithExportSuffix)
                || seen.contains(&MatchEvidenceCode::ExportVersionSuffix))
    }
}

/// One suggestion-only proposal. State is always `suggested`; this slice has
/// no path to emit confirmed or rejected rows.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct MatchSuggestion {
    pub project_file_id: String,
    pub exported_audio_id: String,
    pub state: MatchSuggestionState,
    pub score: u8,
    pub algorithm_version: String,
    pub evidence: MatchEvidence,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchSuggestionState {
    Suggested,
}

/// Bounded matcher result. Invalid/limit outcomes always carry zero
/// suggestions so a caller cannot persist partial work.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchEvaluation {
    outcome: MatchOutcome,
    algorithm_version: String,
    comparisons: u64,
    suggestions: Vec<MatchSuggestion>,
}

impl MatchEvaluation {
    fn empty(outcome: MatchOutcome, algorithm_version: String) -> Self {
        Self {
            outcome,
            algorithm_version,
            comparisons: 0,
            suggestions: Vec::new(),
        }
    }

    pub fn outcome(&self) -> MatchOutcome {
        self.outcome
    }

    pub fn is_authoritative(&self) -> bool {
        self.outcome.is_authoritative()
    }

    pub fn algorithm_version(&self) -> &str {
        &self.algorithm_version
    }

    pub fn comparisons(&self) -> u64 {
        self.comparisons
    }

    pub fn suggestions(&self) -> &[MatchSuggestion] {
        &self.suggestions
    }

    pub fn into_suggestions(self) -> Vec<MatchSuggestion> {
        self.suggestions
    }
}

/// Native `ExportMatcher` boundary. Construction is failure-free for `v1`;
/// a future algorithm version can be injected for deterministic version-change
/// tests and recomputation without silently rewriting manual decisions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExportMatcher {
    algorithm_version: String,
}

impl Default for ExportMatcher {
    fn default() -> Self {
        Self::v1()
    }
}

impl ExportMatcher {
    pub fn v1() -> Self {
        Self {
            algorithm_version: EXPORT_MATCH_ALGORITHM_VERSION.to_owned(),
        }
    }

    pub fn with_algorithm_version(version: &str) -> Result<Self, MatchInputError> {
        if !valid_algorithm_version(version) {
            return Err(MatchInputError::InvalidAlgorithmVersion);
        }
        Ok(Self {
            algorithm_version: version.to_owned(),
        })
    }

    pub fn algorithm_version(&self) -> &str {
        &self.algorithm_version
    }

    /// Evaluate all bounded candidate/project pairs with the acceptance limits.
    pub fn evaluate(
        &self,
        candidates: &[MatchCandidate],
        projects: &[MatchProject],
    ) -> MatchEvaluation {
        self.evaluate_with_limits(candidates, projects, &MatchLimits::default())
    }

    /// Deterministic evaluation. Inputs are sorted by opaque ID internally, so
    /// caller ordering cannot change suggestions, evidence order, or scores.
    pub fn evaluate_with_limits(
        &self,
        candidates: &[MatchCandidate],
        projects: &[MatchProject],
        limits: &MatchLimits,
    ) -> MatchEvaluation {
        if !limits.validate() {
            return MatchEvaluation::empty(MatchOutcome::Invalid, self.algorithm_version.clone());
        }
        if candidates.len() > limits.max_candidates || projects.len() > limits.max_projects {
            return MatchEvaluation::empty(
                MatchOutcome::ResourceLimit,
                self.algorithm_version.clone(),
            );
        }
        let mut candidate_ids = BTreeSet::new();
        if candidates
            .iter()
            .any(|candidate| !candidate_ids.insert(candidate.exported_audio_id.as_str()))
        {
            return MatchEvaluation::empty(MatchOutcome::Invalid, self.algorithm_version.clone());
        }
        let mut project_ids = BTreeSet::new();
        if projects
            .iter()
            .any(|project| !project_ids.insert(project.project_file_id.as_str()))
        {
            return MatchEvaluation::empty(MatchOutcome::Invalid, self.algorithm_version.clone());
        }
        let pair_count = (candidates.len() as u64).saturating_mul(projects.len() as u64);
        if pair_count > limits.max_comparisons {
            return MatchEvaluation::empty(
                MatchOutcome::ResourceLimit,
                self.algorithm_version.clone(),
            );
        }
        let mut sorted_candidates: Vec<&MatchCandidate> = candidates.iter().collect();
        sorted_candidates.sort_by(|left, right| {
            left.exported_audio_id
                .cmp(&right.exported_audio_id)
                .then_with(|| left.display_filename.cmp(&right.display_filename))
        });
        let mut sorted_projects: Vec<&MatchProject> = projects.iter().collect();
        sorted_projects.sort_by(|left, right| {
            left.project_file_id
                .cmp(&right.project_file_id)
                .then_with(|| left.display_filename.cmp(&right.display_filename))
        });

        struct Draft {
            candidate_index: usize,
            project_index: usize,
            score: u8,
            evidence: MatchEvidence,
        }

        let mut drafts: Vec<Draft> = Vec::new();
        for (candidate_index, candidate) in sorted_candidates.iter().enumerate() {
            for (project_index, project) in sorted_projects.iter().enumerate() {
                let Some((score, clauses, classification)) = score_pair(candidate, project) else {
                    continue;
                };
                if drafts.len() >= limits.max_suggestions {
                    return MatchEvaluation::empty(
                        MatchOutcome::ResourceLimit,
                        self.algorithm_version.clone(),
                    );
                }
                if clauses.len() > limits.max_evidence_clauses {
                    return MatchEvaluation::empty(
                        MatchOutcome::ResourceLimit,
                        self.algorithm_version.clone(),
                    );
                }
                let evidence = build_evidence(
                    candidate,
                    project,
                    &self.algorithm_version,
                    clauses,
                    classification,
                    MatchAmbiguity::Unique,
                );
                drafts.push(Draft {
                    candidate_index,
                    project_index,
                    score,
                    evidence,
                });
            }
        }

        let mut per_project: BTreeMap<usize, usize> = BTreeMap::new();
        let mut per_candidate: BTreeMap<usize, usize> = BTreeMap::new();
        for draft in &drafts {
            *per_project.entry(draft.project_index).or_insert(0) += 1;
            *per_candidate.entry(draft.candidate_index).or_insert(0) += 1;
        }
        let mut suggestions = Vec::with_capacity(drafts.len());
        for mut draft in drafts {
            let project_candidates = *per_project.get(&draft.project_index).unwrap_or(&1);
            let candidate_projects = *per_candidate.get(&draft.candidate_index).unwrap_or(&1);
            let multiple_candidates = project_candidates > 1;
            let multiple_projects = candidate_projects > 1;
            let ambiguity = match (multiple_candidates, multiple_projects) {
                (false, false) => MatchAmbiguity::Unique,
                (true, false) => MatchAmbiguity::MultipleCandidates,
                (false, true) => MatchAmbiguity::MultipleProjects,
                (true, true) => MatchAmbiguity::Both,
            };
            if multiple_candidates {
                draft.evidence.clauses.push(MatchEvidenceClause::new(
                    MatchEvidenceCode::AmbiguousCandidateForProject,
                    -10,
                ));
                draft.score = draft.score.saturating_sub(10);
            }
            if multiple_projects {
                draft.evidence.clauses.push(MatchEvidenceClause::new(
                    MatchEvidenceCode::AmbiguousProjectForCandidate,
                    -10,
                ));
                draft.score = draft.score.saturating_sub(10);
            }
            draft.evidence.ambiguity = ambiguity;
            if draft.evidence.clauses.len() > limits.max_evidence_clauses {
                return MatchEvaluation::empty(
                    MatchOutcome::ResourceLimit,
                    self.algorithm_version.clone(),
                );
            }
            let candidate = sorted_candidates[draft.candidate_index];
            let project = sorted_projects[draft.project_index];
            suggestions.push(MatchSuggestion {
                project_file_id: project.project_file_id.clone(),
                exported_audio_id: candidate.exported_audio_id.clone(),
                state: MatchSuggestionState::Suggested,
                score: draft.score,
                algorithm_version: self.algorithm_version.clone(),
                evidence: draft.evidence,
            });
        }
        suggestions.sort_by(|left, right| {
            left.project_file_id
                .cmp(&right.project_file_id)
                .then_with(|| left.exported_audio_id.cmp(&right.exported_audio_id))
        });
        if suggestions
            .iter()
            .any(|suggestion| !suggestion.evidence.validate(&self.algorithm_version))
        {
            return MatchEvaluation::empty(MatchOutcome::Invalid, self.algorithm_version.clone());
        }
        MatchEvaluation {
            outcome: MatchOutcome::Complete,
            algorithm_version: self.algorithm_version.clone(),
            comparisons: pair_count,
            suggestions,
        }
    }
}

fn score_pair(
    candidate: &MatchCandidate,
    project: &MatchProject,
) -> Option<(u8, Vec<MatchEvidenceClause>, MatchNameClassification)> {
    let candidate_stem = strip_extension(&candidate.display_filename);
    let project_stem = strip_extension(&project.display_filename);
    let (candidate_tokens, candidate_truncated) = tokenize(candidate_stem);
    let (project_tokens, project_truncated) = tokenize(project_stem);
    if candidate_tokens.is_empty() || project_tokens.is_empty() {
        return None;
    }
    let (candidate_base, candidate_suffix) = strip_export_suffix(candidate_tokens.clone());
    let (project_base, project_suffix) = strip_export_suffix(project_tokens.clone());
    let mut clauses = Vec::new();
    let mut has_stem_evidence = false;
    // Truncated token lists can collide for different stems, so exact-stem
    // evidence requires both stems to fit the token bounds untruncated.
    let stems_untruncated = !candidate_truncated && !project_truncated;
    if stems_untruncated && candidate_tokens == project_tokens {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::NormalizedStemExact,
            50,
        ));
        has_stem_evidence = true;
    } else if stems_untruncated
        && !candidate_base.is_empty()
        && !project_base.is_empty()
        && candidate_base == project_base
        && (candidate_suffix || project_suffix)
    {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::NormalizedStemExactWithExportSuffix,
            42,
        ));
        has_stem_evidence = true;
    } else if !candidate_base.is_empty() && !project_base.is_empty() {
        let candidate_set: BTreeSet<&str> = candidate_base.iter().map(String::as_str).collect();
        let project_set: BTreeSet<&str> = project_base.iter().map(String::as_str).collect();
        let intersection = candidate_set.intersection(&project_set).count();
        let union = candidate_set.union(&project_set).count();
        if intersection > 0 && union > 0 && intersection * 100 >= union * 34 {
            let overlap = ((intersection * 100) / union) as i32;
            let weight = 10 + ((overlap * 20) / 100);
            clauses.push(MatchEvidenceClause::new(
                MatchEvidenceCode::NormalizedStemTokenOverlap,
                weight,
            ));
            has_stem_evidence = true;
        }
    }
    if !has_stem_evidence {
        return None;
    }
    if candidate_suffix || project_suffix {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::ExportVersionSuffix,
            8,
        ));
    }
    if candidate.root_key == project.root_key {
        let relation = folder_relation(&candidate.folder_components, &project.folder_components);
        clauses.push(relation);
    } else {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::DifferentRoot,
            0,
        ));
    }
    let project_modified_ns = project.modified_at_ms.saturating_mul(1_000_000);
    if candidate.modified_at_ns >= project_modified_ns {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::ModifiedAfterProject,
            5,
        ));
    } else {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::ModifiedBeforeProject,
            -5,
        ));
    }
    if candidate.byte_size < limits::TINY_FILE_BYTES {
        clauses.push(MatchEvidenceClause::new(MatchEvidenceCode::TinyFile, -5));
    }
    let sample_like = candidate_tokens.iter().any(|token| {
        limits::SAMPLE_LIKE_TOKENS.contains(&token.as_str())
            || (token.chars().all(|character| character.is_ascii_digit())
                && token.len() <= 3
                && candidate_tokens.iter().any(|other| {
                    matches!(
                        other.as_str(),
                        "kick"
                            | "snare"
                            | "hat"
                            | "hihat"
                            | "clap"
                            | "bass"
                            | "lead"
                            | "synth"
                            | "pad"
                            | "fx"
                            | "perc"
                            | "drum"
                            | "loop"
                            | "vocal"
                            | "vox"
                            | "sample"
                            | "stem"
                            | "track"
                            | "insert"
                            | "mixer"
                            | "channel"
                    )
                }))
    });
    let classification = if sample_like {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::StemOrSampleLikeNameUnreviewed,
            -10,
        ));
        MatchNameClassification::StemOrSampleLikeNameHeuristicUnreviewed
    } else {
        MatchNameClassification::Unclassified
    };
    if candidate.ambiguous_hardlink {
        clauses.push(MatchEvidenceClause::new(
            MatchEvidenceCode::AmbiguousHardlinkUnreviewed,
            -5,
        ));
    }
    let total: i32 = clauses.iter().map(|clause| clause.weight).sum();
    let score = total.clamp(0, 100) as u8;
    if score < MIN_SUGGESTION_SCORE {
        return None;
    }
    Some((score, clauses, classification))
}

fn build_evidence(
    candidate: &MatchCandidate,
    project: &MatchProject,
    algorithm_version: &str,
    clauses: Vec<MatchEvidenceClause>,
    name_classification: MatchNameClassification,
    ambiguity: MatchAmbiguity,
) -> MatchEvidence {
    MatchEvidence {
        evidence_version: EXPORT_MATCH_EVIDENCE_VERSION,
        rule_version: algorithm_version.to_owned(),
        review_state: MatchReviewState::UnreviewedSuggestion,
        presentation: MatchPresentation::Likely,
        requires_explicit_confirmation: true,
        name_classification,
        ambiguity,
        candidate_label: text::bound_evidence_text(&candidate.display_filename),
        project_label: text::bound_evidence_text(&project.display_filename),
        clauses,
    }
}

/// Folder components are display spellings of one on-disk folder, so
/// comparison is spelling-insensitive: NFC-normalize, case-fold with Unicode
/// lowercase, and re-normalize. This matches the case-insensitive common
/// prefix rule below and the NFC key rule in filesystem-enumeration.
fn folder_component_eq(left: &str, right: &str) -> bool {
    fn folded(value: &str) -> String {
        value
            .nfc()
            .flat_map(|character| character.to_lowercase())
            .collect::<String>()
            .nfc()
            .collect()
    }
    folded(left) == folded(right)
}

fn folder_components_eq(candidate: &[String], project: &[String]) -> bool {
    candidate.len() == project.len()
        && candidate
            .iter()
            .zip(project.iter())
            .all(|(left, right)| folder_component_eq(left, right))
}

fn folder_starts_with(components: &[String], prefix: &[String]) -> bool {
    components.len() >= prefix.len()
        && components
            .iter()
            .zip(prefix.iter())
            .all(|(component, prefix)| folder_component_eq(component, prefix))
}

fn folder_relation(candidate: &[String], project: &[String]) -> MatchEvidenceClause {
    if folder_components_eq(candidate, project) {
        return MatchEvidenceClause::new(MatchEvidenceCode::SameFolder, 20);
    }
    if candidate.len() > project.len() && folder_starts_with(candidate, project) {
        let extra_depth = candidate.len() - project.len();
        let first_extra = candidate
            .get(project.len())
            .map(|component| component.to_lowercase())
            .unwrap_or_default();
        if extra_depth <= 3 && export_folder_name(&first_extra) {
            return MatchEvidenceClause::new(MatchEvidenceCode::NestedExportFolder, 15);
        }
        if extra_depth <= 2 {
            return MatchEvidenceClause::new(MatchEvidenceCode::NestedExportFolder, 15);
        }
    }
    if project.len() > candidate.len() && folder_starts_with(project, candidate) {
        let extra_depth = project.len() - candidate.len();
        if extra_depth <= 2 {
            return MatchEvidenceClause::new(MatchEvidenceCode::NearbyFolder, 10);
        }
    }
    let common = candidate
        .iter()
        .zip(project.iter())
        .take_while(|(left, right)| folder_component_eq(left, right))
        .count();
    let max_depth = candidate.len().max(project.len());
    if common + 1 >= max_depth {
        return MatchEvidenceClause::new(MatchEvidenceCode::NearbyFolder, 5);
    }
    MatchEvidenceClause::new(MatchEvidenceCode::DistantFolder, -5)
}

fn export_folder_name(value: &str) -> bool {
    matches!(
        value,
        "export"
            | "exports"
            | "bounce"
            | "bounces"
            | "render"
            | "renders"
            | "master"
            | "masters"
            | "mix"
            | "mixes"
            | "audio"
            | "mixdown"
            | "mixdowns"
    )
}

fn strip_extension(filename: &str) -> &str {
    filename
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(filename)
}

/// Returns the bounded token list and whether any alphanumeric content was
/// dropped by the token-count or token-byte bounds. Truncated lists must not
/// be compared for exact stem equality.
fn tokenize(stem: &str) -> (Vec<String>, bool) {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut truncated = false;
    // NFC first so decomposed (NFD) and precomposed spellings of the same
    // display name tokenize identically; lowercasing then applies per char.
    for character in stem.nfc() {
        if character.is_alphanumeric() {
            for lower in character.to_lowercase() {
                if current.len() + lower.len_utf8() <= MAX_MATCH_TOKEN_BYTES {
                    current.push(lower);
                } else {
                    truncated = true;
                }
            }
        } else if !current.is_empty() {
            if tokens.len() < MAX_MATCH_TOKENS {
                tokens.push(std::mem::take(&mut current));
            } else {
                truncated = true;
                current.clear();
                break;
            }
            current.clear();
        }
    }
    if !current.is_empty() {
        if tokens.len() < MAX_MATCH_TOKENS {
            tokens.push(current);
        } else {
            truncated = true;
        }
    }
    (tokens, truncated)
}

fn strip_export_suffix(mut tokens: Vec<String>) -> (Vec<String>, bool) {
    let mut stripped = false;
    while tokens.len() > 1 {
        let Some(last) = tokens.last() else {
            break;
        };
        if is_export_suffix_token(last) {
            tokens.pop();
            stripped = true;
        } else {
            break;
        }
    }
    (tokens, stripped)
}

fn is_export_suffix_token(token: &str) -> bool {
    matches!(
        token,
        "final"
            | "finalized"
            | "master"
            | "mastered"
            | "bounce"
            | "bounced"
            | "mix"
            | "export"
            | "exported"
            | "render"
            | "rendered"
            | "version"
            | "out"
            | "loop"
            | "loops"
            | "stem"
            | "stems"
    ) || is_version_token(token)
}

fn is_version_token(token: &str) -> bool {
    let Some(rest) = token.strip_prefix('v') else {
        return false;
    };
    !rest.is_empty() && rest.len() <= 3 && rest.bytes().all(|byte| byte.is_ascii_digit())
}

pub(crate) fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

pub(crate) fn valid_algorithm_version(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}

fn validate_folder(components: &[String]) -> Result<(), MatchInputError> {
    if components.len() > MAX_MATCH_FOLDER_COMPONENTS {
        return Err(MatchInputError::InvalidFolder);
    }
    let mut total_bytes = 0usize;
    for component in components {
        if !text::valid_folder_component(component) {
            return Err(MatchInputError::InvalidFolder);
        }
        total_bytes = total_bytes
            .checked_add(component.len())
            .ok_or(MatchInputError::InvalidFolder)?;
    }
    if components.len() > 1 {
        total_bytes = total_bytes
            .checked_add(components.len() - 1)
            .ok_or(MatchInputError::InvalidFolder)?;
    }
    if total_bytes > MAX_MATCH_FOLDER_BYTES {
        return Err(MatchInputError::InvalidFolder);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
