use super::*;

fn candidate(id: &str, filename: &str) -> MatchCandidate {
    MatchCandidate::new(
        id,
        filename,
        limits::TINY_FILE_BYTES * 2,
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

#[test]
fn duplicate_stems_and_ambiguous_candidates_produce_separate_suggestions() {
    let matcher = ExportMatcher::v1();
    let candidates = vec![
        candidate("audio-a", "Song.wav"),
        candidate("audio-b", "song.mp3"),
    ];
    let projects = vec![project("project-a", "Song.flp")];
    let evaluation = matcher.evaluate(&candidates, &projects);
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.comparisons(), 2);
    let suggestions = evaluation.suggestions();
    assert_eq!(suggestions.len(), 2);
    assert_eq!(suggestions[0].project_file_id, "project-a");
    assert_eq!(suggestions[0].exported_audio_id, "audio-a");
    assert_eq!(suggestions[1].exported_audio_id, "audio-b");
    for suggestion in suggestions {
        assert_eq!(suggestion.state, MatchSuggestionState::Suggested);
        assert_eq!(suggestion.algorithm_version, EXPORT_MATCH_ALGORITHM_VERSION);
        assert_eq!(
            suggestion.evidence.review_state,
            MatchReviewState::UnreviewedSuggestion
        );
        assert_eq!(suggestion.evidence.presentation, MatchPresentation::Likely);
        assert!(suggestion.evidence.requires_explicit_confirmation);
        assert_eq!(
            suggestion.evidence.ambiguity,
            MatchAmbiguity::MultipleCandidates
        );
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::AmbiguousCandidateForProject)
        );
        let serialized = serde_json::to_string(suggestion).unwrap();
        assert!(serialized.contains("\"state\":\"suggested\""));
        assert!(!serialized.contains("\"confirmed\""));
        assert!(!serialized.contains("\"rejected\""));
        assert!(!serialized.contains("playback"));
        assert!(!serialized.contains("token"));
        assert!(!serialized.contains("root-a"));
        assert!(!serialized.contains("Exports"));
    }

    let two_projects = vec![
        project("project-a", "Song.flp"),
        project("project-b", "song.flp"),
    ];
    let evaluation = matcher.evaluate(&[candidate("audio-a", "Song.wav")], &two_projects);
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.suggestions().len(), 2);
    for suggestion in evaluation.suggestions() {
        assert_eq!(
            suggestion.evidence.ambiguity,
            MatchAmbiguity::MultipleProjects
        );
        assert_eq!(suggestion.state, MatchSuggestionState::Suggested);
    }
}

#[test]
fn sample_like_and_stem_names_stay_explicit_unreviewed_suggestions() {
    let matcher = ExportMatcher::v1();
    let evaluation = matcher.evaluate(
        &[
            candidate("audio-kick", "kick.wav"),
            candidate("audio-mixer", "mixer_2.wav"),
            candidate("audio-loop", "My Song Loop.wav"),
        ],
        &[
            project("project-kick", "kick.flp"),
            project("project-mixer", "mixer 2.flp"),
            project("project-song", "My Song.flp"),
            project("project-unrelated", "Unrelated.flp"),
        ],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    let suggestions = evaluation.suggestions();
    assert_eq!(suggestions.len(), 3);
    for suggestion in suggestions {
        assert_eq!(suggestion.state, MatchSuggestionState::Suggested);
        assert_eq!(
            suggestion.evidence.name_classification,
            MatchNameClassification::StemOrSampleLikeNameHeuristicUnreviewed
        );
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::StemOrSampleLikeNameUnreviewed)
        );
    }
    assert!(
        suggestions
            .iter()
            .all(|suggestion| suggestion.project_file_id != "project-unrelated")
    );
}

#[test]
fn planted_outside_paths_are_rejected_and_matcher_has_no_io_or_hash_dependency() {
    for filename in [
        r"..\outside\Song.wav",
        r"C:\Private\Song.wav",
        r"\\server\share\Song.wav",
        "https://evil.example/Song.wav",
        "<img src=x onerror=alert(1)>.wav",
        "Song\u{202e}.wav",
        "Song\n.wav",
        "Song:ads.wav",
    ] {
        assert!(
            MatchCandidate::new(
                "audio-a",
                filename,
                1_000_000,
                1,
                false,
                "root-a",
                Vec::new()
            )
            .is_err(),
            "candidate filename must reject: {filename:?}"
        );
    }
    for filename in [
        r"..\outside\Song.flp",
        r"C:\Private\Song.flp",
        r"\\server\share\Song.flp",
        "https://evil.example/Song.flp",
        "<script>alert(1)</script>.flp",
        "Song\u{202e}.flp",
        "Song\u{202a}.flp",
        "Song\n.flp",
    ] {
        assert!(
            MatchProject::new("project-a", filename, 1, "root-a", Vec::new()).is_err(),
            "project filename must reject: {filename:?}"
        );
    }
    for folder in [
        vec!["..".to_owned()],
        vec!["a/b".to_owned()],
        vec!["C:".to_owned()],
        vec!["x\u{202e}".to_owned()],
        vec!["%FLStudioData%".to_owned()],
    ] {
        assert!(
            MatchCandidate::new("audio-a", "song.wav", 1_000_000, 1, false, "root-a", folder)
                .is_err()
        );
    }

    // The crate is a pure metadata boundary: no filesystem, network, process,
    // audio, or hashing dependency exists to probe saved/outside strings.
    let source = include_str!("lib.rs");
    for forbidden in [
        "std::fs",
        "std::net",
        "std::process",
        "File::",
        "OpenOptions",
        "sha2",
        "Command::",
    ] {
        assert!(
            !source.contains(forbidden),
            "forbidden operation: {forbidden}"
        );
    }
    let manifest = include_str!("../Cargo.toml");
    assert!(!manifest.contains("fruitboard-flp-parser"));
    assert!(!manifest.contains("sha2"));
    assert!(!manifest.contains("rusqlite"));
    assert!(!manifest.contains("windows-sys"));
}

#[test]
fn unicode_bidi_control_and_oversized_text_is_bounded_text_only() {
    let matcher = ExportMatcher::v1();
    let unicode = "Café 日本語 😀.wav";
    let evaluation = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            unicode,
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            Vec::new(),
        )
        .unwrap()],
        &[MatchProject::new(
            "project-a",
            "Café 日本語 😀.flp",
            1_000,
            "root-a",
            Vec::new(),
        )
        .unwrap()],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.suggestions().len(), 1);
    assert_eq!(
        evaluation.suggestions()[0].evidence.candidate_label,
        unicode
    );
    let json = serde_json::to_string(&evaluation.suggestions()[0]).unwrap();
    assert!(json.contains(unicode));
    assert!(!json.contains("<img"));
    assert!(!json.contains("://"));

    for filename in [
        "Café\u{202e}.wav",
        "Café\u{2066}.wav",
        "Café\u{0007}.wav",
        "Café\u{ff1c}img\u{ff1e}.wav",
        &format!("{}.wav", "a".repeat(300)),
        &format!("{}.wav", "é".repeat(300)),
    ] {
        assert!(
            MatchCandidate::new(
                "audio-a",
                filename,
                limits::TINY_FILE_BYTES * 2,
                1,
                false,
                "root-a",
                Vec::new()
            )
            .is_err(),
            "hostile candidate rejected: {filename:?}"
        );
    }
    for filename in [
        "Café\u{202e}.flp",
        "Café\u{0000}.flp",
        "javascript:alert(1).flp",
        &format!("{}.flp", "a".repeat(300)),
    ] {
        assert!(
            MatchProject::new("project-a", filename, 1, "root-a", Vec::new()).is_err(),
            "hostile project rejected: {filename:?}"
        );
    }

    let long_stem = "é".repeat(130);
    let long_candidate = format!("{long_stem}.wav");
    let long_project = format!("{long_stem}.flp");
    let evaluation = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            &long_candidate,
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            Vec::new(),
        )
        .unwrap()],
        &[MatchProject::new("project-a", &long_project, 1_000, "root-a", Vec::new()).unwrap()],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    let evidence = &evaluation.suggestions()[0].evidence;
    assert!(evidence.candidate_label.len() <= MAX_EVIDENCE_TEXT_BYTES);
    assert!(evidence.candidate_label.encode_utf16().count() <= 128);
    assert!(evidence.project_label.len() <= MAX_EVIDENCE_TEXT_BYTES);
    assert!(evidence.validate(EXPORT_MATCH_ALGORITHM_VERSION));
    let mut tampered = evidence.clone();
    tampered.candidate_label = "x".repeat(MAX_EVIDENCE_TEXT_BYTES + 1);
    assert!(!tampered.validate(EXPORT_MATCH_ALGORITHM_VERSION));
    let mut markup = evidence.clone();
    markup.candidate_label = "<img src=x>".to_owned();
    assert!(!markup.validate(EXPORT_MATCH_ALGORITHM_VERSION));
}

#[test]
fn deterministic_replay_rule_version_and_limit_breaches_have_fixed_outcomes() {
    let matcher = ExportMatcher::v1();
    let candidates = vec![
        candidate("audio-b", "Song.wav"),
        candidate("audio-a", "Song.flac"),
    ];
    let projects = vec![
        project("project-b", "Song.flp"),
        project("project-a", "Song.flp"),
    ];
    let first = matcher.evaluate(&candidates, &projects);
    let mut reversed_candidates = candidates.clone();
    reversed_candidates.reverse();
    let mut reversed_projects = projects.clone();
    reversed_projects.reverse();
    let second = matcher.evaluate(&reversed_candidates, &reversed_projects);
    assert_eq!(first, second);
    assert_eq!(first.suggestions().len(), 4);
    for suggestion in first.suggestions() {
        assert_eq!(suggestion.evidence.ambiguity, MatchAmbiguity::Both);
    }

    let v2 = ExportMatcher::with_algorithm_version("export-match-v2").unwrap();
    let changed = v2.evaluate(&candidates, &projects);
    assert_eq!(changed.outcome(), MatchOutcome::Complete);
    assert_eq!(changed.suggestions().len(), first.suggestions().len());
    for suggestion in changed.suggestions() {
        assert_eq!(suggestion.algorithm_version, "export-match-v2");
        assert_eq!(suggestion.evidence.rule_version, "export-match-v2");
        assert_eq!(suggestion.state, MatchSuggestionState::Suggested);
    }
    for invalid in ["", "has space", "a/b", &"x".repeat(65)] {
        assert_eq!(
            ExportMatcher::with_algorithm_version(invalid),
            Err(MatchInputError::InvalidAlgorithmVersion)
        );
    }

    let low_comparisons = MatchLimits {
        max_comparisons: 3,
        ..Default::default()
    };
    let limited = matcher.evaluate_with_limits(&candidates, &projects, &low_comparisons);
    assert_eq!(limited.outcome(), MatchOutcome::ResourceLimit);
    assert!(!limited.is_authoritative());
    assert!(limited.suggestions().is_empty());
    assert_eq!(limited.comparisons(), 0);

    let low_suggestions = MatchLimits {
        max_suggestions: 3,
        ..Default::default()
    };
    let limited = matcher.evaluate_with_limits(&candidates, &projects, &low_suggestions);
    assert_eq!(limited.outcome(), MatchOutcome::ResourceLimit);
    assert!(limited.suggestions().is_empty());

    let low_candidates = MatchLimits {
        max_candidates: 1,
        ..Default::default()
    };
    let limited = matcher.evaluate_with_limits(&candidates, &projects, &low_candidates);
    assert_eq!(limited.outcome(), MatchOutcome::ResourceLimit);
    assert!(limited.suggestions().is_empty());

    let low_pairs = MatchLimits {
        max_projects: 1,
        ..Default::default()
    };
    let limited = matcher.evaluate_with_limits(&candidates, &projects, &low_pairs);
    assert_eq!(limited.outcome(), MatchOutcome::ResourceLimit);

    let raised = MatchLimits {
        max_comparisons: EXPORT_MATCH_MAX_COMPARISONS + 1,
        ..Default::default()
    };
    let limited = matcher.evaluate_with_limits(&candidates, &projects, &raised);
    assert_eq!(limited.outcome(), MatchOutcome::Invalid);
    assert!(limited.suggestions().is_empty());

    let low_clauses = MatchLimits {
        max_evidence_clauses: 1,
        ..Default::default()
    };
    let limited = matcher.evaluate_with_limits(&candidates, &projects, &low_clauses);
    assert_eq!(limited.outcome(), MatchOutcome::ResourceLimit);
    assert!(limited.suggestions().is_empty());

    let duplicate_candidates = vec![
        candidate("audio-a", "Song.wav"),
        candidate("audio-a", "Song.flac"),
    ];
    let invalid = matcher.evaluate(&duplicate_candidates, &[project("project-a", "Song.flp")]);
    assert_eq!(invalid.outcome(), MatchOutcome::Invalid);
    assert!(invalid.suggestions().is_empty());
}

#[test]
fn many_candidates_and_folder_proximity_evidence_stay_bounded() {
    let matcher = ExportMatcher::v1();
    let mut candidates = Vec::new();
    for index in 0..300 {
        candidates.push(
            MatchCandidate::new(
                &format!("audio-{index:04}"),
                &format!("Song {}.wav", index % 4),
                limits::TINY_FILE_BYTES * 2,
                2_000_000_000_000,
                false,
                "root-a",
                vec!["Exports".to_owned(), format!("set-{index}")],
            )
            .unwrap(),
        );
    }
    let projects = vec![project("project-a", "Song 0.flp")];
    let evaluation = matcher.evaluate(&candidates, &projects);
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.comparisons(), 300);
    assert!(!evaluation.suggestions().is_empty());
    assert!(evaluation.suggestions().len() <= 75);
    for suggestion in evaluation.suggestions() {
        assert_eq!(
            suggestion.evidence.ambiguity,
            MatchAmbiguity::MultipleCandidates
        );
        assert!(suggestion.evidence.validate(EXPORT_MATCH_ALGORITHM_VERSION));
        assert!(suggestion.evidence.clauses.len() <= MAX_EVIDENCE_CLAUSES);
    }

    let proximity = MatchCandidate::new(
        "audio-near",
        "Project.wav",
        limits::TINY_FILE_BYTES * 2,
        2_000_000_000_000,
        false,
        "root-a",
        vec!["Albums".to_owned(), "Exports".to_owned()],
    )
    .unwrap();
    let near_project = MatchProject::new(
        "project-near",
        "Project.flp",
        1_000,
        "root-a",
        vec!["Albums".to_owned()],
    )
    .unwrap();
    let near = matcher.evaluate(
        std::slice::from_ref(&proximity),
        std::slice::from_ref(&near_project),
    );
    assert_eq!(near.outcome(), MatchOutcome::Complete);
    assert!(
        near.suggestions()[0]
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::NestedExportFolder)
    );

    let distant = MatchProject::new(
        "project-far",
        "Project.flp",
        1_000,
        "root-a",
        vec!["Archive".to_owned(), "Old".to_owned(), "Nested".to_owned()],
    )
    .unwrap();
    let far = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-far",
            "Project.wav",
            limits::TINY_FILE_BYTES * 2,
            1,
            false,
            "root-a",
            vec!["Exports".to_owned()],
        )
        .unwrap()],
        &[distant],
    );
    assert_eq!(far.outcome(), MatchOutcome::Complete);
    let clauses = &far.suggestions()[0].evidence.clauses;
    assert!(
        clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::DistantFolder)
    );
    assert!(
        clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::ModifiedBeforeProject)
    );
}

#[test]
fn suffix_and_unicode_case_normalization_preserve_evidence_clauses() {
    let matcher = ExportMatcher::v1();
    let evaluation = matcher.evaluate(
        &[candidate("audio-a", "My_Song_Final_v2.wav")],
        &[project("project-a", "my song.flp")],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.suggestions().len(), 1);
    let clauses = &evaluation.suggestions()[0].evidence.clauses;
    assert!(
        clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::NormalizedStemExactWithExportSuffix)
    );
    assert!(
        clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::ExportVersionSuffix)
    );
}
