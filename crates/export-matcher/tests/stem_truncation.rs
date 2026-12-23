//! Regression tests for stem-token truncation boundaries.
//!
//! `tokenize` considers at most 32 tokens of at most 64 UTF-8 bytes each.
//! A stem that differs from another only past those bounds must not be
//! reported as an exact normalized-stem match: the truncated token lists
//! collide, but the names differ. Token-overlap evidence may still be
//! emitted because the real labels remain visible for confirmation.

use fruitboard_export_matcher::{
    ExportMatcher, MatchCandidate, MatchEvidenceCode, MatchOutcome, MatchProject,
};

fn candidate(id: &str, filename: &str) -> MatchCandidate {
    MatchCandidate::new(
        id,
        filename,
        1_000_000,
        2_000_000_000_000,
        false,
        "root-a",
        vec!["Exports".to_owned()],
    )
    .unwrap()
}

fn project(id: &str, filename: &str) -> MatchProject {
    MatchProject::new(id, filename, 1_000, "root-a", Vec::new()).unwrap()
}

fn has_exact_stem_clause(evaluation: &fruitboard_export_matcher::MatchEvaluation) -> bool {
    evaluation.suggestions().iter().any(|suggestion| {
        suggestion.evidence.clauses.iter().any(|clause| {
            matches!(
                clause.code,
                MatchEvidenceCode::NormalizedStemExact
                    | MatchEvidenceCode::NormalizedStemExactWithExportSuffix
            )
        })
    })
}

#[test]
fn identical_short_stems_still_match_exactly() {
    let matcher = ExportMatcher::v1();
    let evaluation = matcher.evaluate(
        &[candidate("audio-a", "My Song.wav")],
        &[project("project-a", "My Song.flp")],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert!(
        has_exact_stem_clause(&evaluation),
        "control: identical short stems must keep the exact-stem clause"
    );
}

#[test]
fn stems_differing_only_after_token_32_do_not_match_exactly() {
    let shared: Vec<String> = (1..=32).map(|index| format!("t{index:02}")).collect();
    let candidate_name = format!("{} extra.wav", shared.join(" "));
    let project_name = format!("{} other.flp", shared.join(" "));

    let matcher = ExportMatcher::v1();
    let evaluation = matcher.evaluate(
        &[candidate("audio-a", &candidate_name)],
        &[project("project-a", &project_name)],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert!(
        !has_exact_stem_clause(&evaluation),
        "stems differing only in token 33 must not produce an exact-stem clause"
    );
}

#[test]
fn stems_differing_only_after_token_byte_64_do_not_match_exactly() {
    let candidate_name = format!("{}b.wav", "a".repeat(64));
    let project_name = format!("{}c.flp", "a".repeat(64));

    let matcher = ExportMatcher::v1();
    let evaluation = matcher.evaluate(
        &[candidate("audio-a", &candidate_name)],
        &[project("project-a", &project_name)],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert!(
        !has_exact_stem_clause(&evaluation),
        "stems differing only past byte 64 of a token must not produce an \
         exact-stem clause"
    );
}
