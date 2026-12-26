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
fn unicode_line_and_paragraph_separators_are_rejected_at_text_boundaries() {
    let matcher = ExportMatcher::v1();
    let evaluation = matcher.evaluate(
        &[candidate("audio-a", "Song.wav")],
        &[project("project-a", "Song.flp")],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    let evidence = evaluation.suggestions()[0].evidence.clone();
    assert!(evidence.validate(EXPORT_MATCH_ALGORITHM_VERSION));

    for separator in ['\u{2028}', '\u{2029}'] {
        let project_name = format!("Song{separator}.flp");
        assert!(!validate_project_display_text(&project_name));
        assert_eq!(
            MatchProject::new("project-a", &project_name, 1_000, "root-a", Vec::new()).err(),
            Some(MatchInputError::InvalidDisplayText),
            "project display text must reject U+{:04X}",
            separator as u32
        );

        let candidate_name = format!("Song{separator}.wav");
        assert_eq!(
            MatchCandidate::new(
                "audio-a",
                &candidate_name,
                limits::TINY_FILE_BYTES * 2,
                2_000_000_000_000,
                false,
                "root-a",
                Vec::new(),
            )
            .err(),
            Some(MatchInputError::InvalidFilename),
            "candidate display text must reject U+{:04X}",
            separator as u32
        );

        let folder = format!("Folder{separator}Name");
        assert_eq!(
            MatchCandidate::new(
                "audio-a",
                "Song.wav",
                limits::TINY_FILE_BYTES * 2,
                2_000_000_000_000,
                false,
                "root-a",
                vec![folder.clone()],
            )
            .err(),
            Some(MatchInputError::InvalidFolder),
            "folder component must reject U+{:04X}",
            separator as u32
        );
        assert_eq!(
            MatchProject::new("project-a", "Song.flp", 1_000, "root-a", vec![folder]).err(),
            Some(MatchInputError::InvalidFolder),
            "project folder component must reject U+{:04X}",
            separator as u32
        );

        let mut candidate_label = evidence.clone();
        candidate_label.candidate_label = format!("Song{separator}.wav");
        assert!(
            !candidate_label.validate(EXPORT_MATCH_ALGORITHM_VERSION),
            "stored candidate label must reject U+{:04X}",
            separator as u32
        );
        let mut project_label = evidence.clone();
        project_label.project_label = format!("Song{separator}.flp");
        assert!(
            !project_label.validate(EXPORT_MATCH_ALGORITHM_VERSION),
            "stored project label must reject U+{:04X}",
            separator as u32
        );
    }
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
fn folder_case_difference_is_same_or_nested_folder() {
    let matcher = ExportMatcher::v1();
    // Case-only spelling difference is the same on-disk folder, in both
    // directions and for nesting, not merely a nearby folder.
    let same = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            vec!["Exports".to_owned()],
        )
        .unwrap()],
        &[MatchProject::new(
            "project-a",
            "Song.flp",
            1_000,
            "root-a",
            vec!["exports".to_owned()],
        )
        .unwrap()],
    );
    assert_eq!(same.suggestions().len(), 1);
    assert_eq!(same.suggestions()[0].score, 75);
    assert!(
        same.suggestions()[0]
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::SameFolder)
    );

    let nested = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            vec!["Albums".to_owned(), "Exports".to_owned()],
        )
        .unwrap()],
        &[MatchProject::new(
            "project-a",
            "Song.flp",
            1_000,
            "root-a",
            vec!["albums".to_owned()],
        )
        .unwrap()],
    );
    assert_eq!(nested.suggestions()[0].score, 70);
    assert!(
        nested.suggestions()[0]
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::NestedExportFolder)
    );

    let reverse_nested = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            vec!["Albums".to_owned()],
        )
        .unwrap()],
        &[MatchProject::new(
            "project-a",
            "Song.flp",
            1_000,
            "root-a",
            vec!["ALBUMS".to_owned(), "Songs".to_owned()],
        )
        .unwrap()],
    );
    assert_eq!(reverse_nested.suggestions()[0].score, 65);
    assert!(
        reverse_nested.suggestions()[0]
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::NearbyFolder)
    );
}

#[test]
fn nfc_and_nfd_spellings_of_one_stem_match_exactly() {
    let matcher = ExportMatcher::v1();
    // Decomposed uppercase candidate vs precomposed lowercase project: one
    // display name, so the stem evidence is exact. Evidence labels keep the
    // original display spellings; only matching is normalized.
    let decomposed = "CAFE\u{0301}.wav";
    let evaluation = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            decomposed,
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            vec!["Exports".to_owned()],
        )
        .unwrap()],
        &[MatchProject::new("project-a", "café.flp", 1_000, "root-a", Vec::new()).unwrap()],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.suggestions().len(), 1);
    let suggestion = &evaluation.suggestions()[0];
    assert_eq!(suggestion.score, 70);
    assert!(
        suggestion
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::NormalizedStemExact)
    );
    assert_eq!(suggestion.evidence.candidate_label, decomposed);
    assert_eq!(suggestion.evidence.project_label, "café.flp");
}

#[test]
fn suggestion_order_is_opaque_id_order_not_score_order() {
    let matcher = ExportMatcher::v1();
    // audio-a scores lower (different root) than audio-z, but output order is
    // deterministic opaque-ID order; consumers must not read position as rank.
    let distant = MatchCandidate::new(
        "audio-a",
        "Song.wav",
        limits::TINY_FILE_BYTES * 2,
        2_000_000_000_000,
        false,
        "root-b",
        vec!["Elsewhere".to_owned()],
    )
    .unwrap();
    let candidates = vec![distant, candidate("audio-z", "Song.wav")];
    let projects = vec![project("project-a", "Song.flp")];
    let evaluation = matcher.evaluate(&candidates, &projects);
    assert_eq!(evaluation.suggestions().len(), 2);
    assert_eq!(evaluation.suggestions()[0].exported_audio_id, "audio-a");
    assert_eq!(evaluation.suggestions()[0].score, 45);
    assert_eq!(evaluation.suggestions()[1].exported_audio_id, "audio-z");
    assert_eq!(evaluation.suggestions()[1].score, 60);
    for suggestion in evaluation.suggestions() {
        assert_eq!(
            suggestion.evidence.ambiguity,
            MatchAmbiguity::MultipleCandidates
        );
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::DifferentRoot
                    || clause.code == MatchEvidenceCode::NestedExportFolder)
        );
    }
    let mut reversed = candidates.clone();
    reversed.reverse();
    assert_eq!(evaluation, matcher.evaluate(&reversed, &projects));
}

#[test]
fn ambiguity_counts_only_suggestions_above_the_score_threshold() {
    let matcher = ExportMatcher::v1();
    // The second exact-stem twin scores below the minimum before ambiguity
    // (different root, before project, tiny, ambiguous hardlink), so it is
    // not a suggestion and cannot make the survivor ambiguous.
    let weak = MatchCandidate::new(
        "audio-a",
        "Song.wav",
        100,
        1,
        true,
        "root-b",
        vec!["Elsewhere".to_owned()],
    )
    .unwrap();
    let projects = vec![project("project-a", "Song.flp")];
    let alone = matcher.evaluate(std::slice::from_ref(&weak), &projects);
    assert_eq!(alone.outcome(), MatchOutcome::Complete);
    assert_eq!(alone.comparisons(), 1);
    assert!(alone.suggestions().is_empty());

    let evaluation = matcher.evaluate(&[weak, candidate("audio-z", "Song.wav")], &projects);
    assert_eq!(evaluation.suggestions().len(), 1);
    let survivor = &evaluation.suggestions()[0];
    assert_eq!(survivor.exported_audio_id, "audio-z");
    assert_eq!(survivor.evidence.ambiguity, MatchAmbiguity::Unique);
    assert!(
        !survivor
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::AmbiguousCandidateForProject)
    );
}

#[test]
fn empty_missing_and_renamed_exports_have_fixed_complete_outcomes() {
    let matcher = ExportMatcher::v1();
    for evaluation in [
        matcher.evaluate(&[], &[]),
        matcher.evaluate(&[candidate("audio-a", "Song.wav")], &[]),
        matcher.evaluate(&[], &[project("project-a", "Song.flp")]),
    ] {
        assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
        assert!(evaluation.is_authoritative());
        assert_eq!(evaluation.comparisons(), 0);
        assert!(evaluation.suggestions().is_empty());
    }

    // Duplicate project IDs are invalid input, never a partial result.
    let duplicate_projects = matcher.evaluate(
        &[candidate("audio-a", "Song.wav")],
        &[
            project("project-a", "Song.flp"),
            project("project-a", "song.flp"),
        ],
    );
    assert_eq!(duplicate_projects.outcome(), MatchOutcome::Invalid);
    assert!(!duplicate_projects.is_authoritative());
    assert!(duplicate_projects.suggestions().is_empty());

    // A stem with no alphanumeric tokens can never match, but stays a
    // complete zero-suggestion evaluation.
    let punctuation_only = matcher.evaluate(
        &[MatchCandidate::new(
            "audio-a",
            "---.wav",
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-a",
            Vec::new(),
        )
        .unwrap()],
        &[project("project-a", "Song.flp")],
    );
    assert_eq!(punctuation_only.outcome(), MatchOutcome::Complete);
    assert_eq!(punctuation_only.comparisons(), 1);
    assert!(punctuation_only.suggestions().is_empty());

    // Renamed export sharing one of four tokens stays below the overlap
    // threshold; sharing two of three crosses it through token overlap.
    let below_threshold = matcher.evaluate(
        &[candidate("audio-a", "My Song Tonight.wav")],
        &[project("project-a", "Tonight Show.flp")],
    );
    assert_eq!(below_threshold.outcome(), MatchOutcome::Complete);
    assert!(below_threshold.suggestions().is_empty());

    let renamed = matcher.evaluate(
        &[candidate("audio-a", "My Song Tonight.wav")],
        &[project("project-a", "My Song.flp")],
    );
    assert_eq!(renamed.suggestions().len(), 1);
    assert_eq!(renamed.suggestions()[0].score, 43);
    assert!(
        renamed.suggestions()[0]
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::NormalizedStemTokenOverlap)
    );

    // Joining words into one token shares no token with the spaced project.
    let joined = matcher.evaluate(
        &[candidate("audio-a", "MySong.wav")],
        &[project("project-a", "My Song.flp")],
    );
    assert_eq!(joined.outcome(), MatchOutcome::Complete);
    assert!(joined.suggestions().is_empty());
}

#[test]
fn ambiguity_penalties_can_leave_a_suggested_score_below_the_minimum() {
    let matcher = ExportMatcher::v1();
    // Both-sided ambiguity on a different-root exact stem: 55 before
    // penalties, 35 after. The minimum gates pre-penalty scoring, so the
    // suggestion is still emitted, explicitly ambiguous and unconfirmed.
    let candidate_root_b = |id: &str| {
        MatchCandidate::new(
            id,
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            2_000_000_000_000,
            false,
            "root-b",
            vec!["Elsewhere".to_owned()],
        )
        .unwrap()
    };
    let evaluation = matcher.evaluate(
        &[candidate_root_b("audio-a"), candidate_root_b("audio-b")],
        &[
            project("project-a", "Song.flp"),
            project("project-b", "Song.flp"),
        ],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.suggestions().len(), 4);
    for suggestion in evaluation.suggestions() {
        assert_eq!(suggestion.score, 35);
        assert!(suggestion.score < MIN_SUGGESTION_SCORE);
        assert_eq!(suggestion.state, MatchSuggestionState::Suggested);
        assert_eq!(suggestion.evidence.ambiguity, MatchAmbiguity::Both);
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::DifferentRoot)
        );
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::AmbiguousCandidateForProject)
        );
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::AmbiguousProjectForCandidate)
        );
        assert!(suggestion.evidence.validate(EXPORT_MATCH_ALGORITHM_VERSION));
    }
}

#[test]
fn project_side_suffix_and_version_token_bounds_are_pinned() {
    let matcher = ExportMatcher::v1();
    // Export suffix stripping is symmetric: it may sit on the project name.
    let project_side = matcher.evaluate(
        &[candidate("audio-a", "Song.wav")],
        &[project("project-a", "Song Final.flp")],
    );
    assert_eq!(project_side.suggestions().len(), 1);
    let clauses = &project_side.suggestions()[0].evidence.clauses;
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

    // A suffix-only stem is never stripped to an empty base.
    let suffix_only = matcher.evaluate(
        &[candidate("audio-a", "Final.wav")],
        &[project("project-a", "Song.flp")],
    );
    assert_eq!(suffix_only.outcome(), MatchOutcome::Complete);
    assert!(suffix_only.suggestions().is_empty());

    // v1234 exceeds the three-digit version bound and a bare number is not a
    // version token; both fall back to token overlap at exactly the minimum
    // score, which is included.
    for filename in ["Song v1234.wav", "Song 2.wav"] {
        let evaluation = matcher.evaluate(
            &[candidate("audio-a", filename)],
            &[project("project-a", "Song.flp")],
        );
        assert_eq!(evaluation.suggestions().len(), 1, "{filename}");
        let suggestion = &evaluation.suggestions()[0];
        assert_eq!(suggestion.score, MIN_SUGGESTION_SCORE, "{filename}");
        assert!(
            suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::NormalizedStemTokenOverlap)
        );
        assert!(
            !suggestion
                .evidence
                .clauses
                .iter()
                .any(|clause| clause.code == MatchEvidenceCode::ExportVersionSuffix)
        );
    }
}

#[test]
fn clause_limit_also_covers_ambiguity_clauses_added_after_scoring() {
    let matcher = ExportMatcher::v1();
    let projects = vec![project("project-a", "Song.flp")];
    let unique = matcher.evaluate(&[candidate("audio-a", "Song.wav")], &projects);
    let base_clauses = unique.suggestions()[0].evidence.clauses.len();
    let tight = MatchLimits {
        max_evidence_clauses: base_clauses,
        ..Default::default()
    };
    let still_unique =
        matcher.evaluate_with_limits(&[candidate("audio-a", "Song.wav")], &projects, &tight);
    assert_eq!(still_unique.outcome(), MatchOutcome::Complete);
    assert_eq!(still_unique.suggestions().len(), 1);

    // The ambiguity clause is appended after scoring, so the same limit now
    // publishes nothing instead of a shortened evidence record.
    let ambiguous = matcher.evaluate_with_limits(
        &[
            candidate("audio-a", "Song.wav"),
            candidate("audio-b", "Song.wav"),
        ],
        &projects,
        &tight,
    );
    assert_eq!(ambiguous.outcome(), MatchOutcome::ResourceLimit);
    assert!(!ambiguous.is_authoritative());
    assert_eq!(ambiguous.comparisons(), 0);
    assert!(ambiguous.suggestions().is_empty());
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

#[test]
fn equal_timestamps_count_as_modified_after_project() {
    let evaluation = ExportMatcher::v1().evaluate(
        &[MatchCandidate::new(
            "audio-a",
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            1_000_000_000,
            false,
            "root-a",
            Vec::new(),
        )
        .unwrap()],
        &[MatchProject::new(
            "project-a",
            "Song.flp",
            1_000,
            "root-a",
            Vec::new(),
        )
        .unwrap()],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    assert_eq!(evaluation.suggestions().len(), 1);
    assert!(
        evaluation.suggestions()[0]
            .evidence
            .clauses
            .iter()
            .any(|clause| clause.code == MatchEvidenceCode::ModifiedAfterProject)
    );
}

#[test]
fn candidate_and_project_timestamps_may_be_negative() {
    assert!(
        MatchCandidate::new(
            "audio-a",
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            -1,
            false,
            "root-a",
            Vec::new(),
        )
        .is_ok()
    );
    assert!(MatchProject::new("project-a", "Song.flp", -1, "root-a", Vec::new()).is_ok());
    assert!(
        MatchCandidate::new(
            "audio-a",
            "Song.wav",
            limits::TINY_FILE_BYTES * 2,
            0,
            false,
            "root-a",
            Vec::new(),
        )
        .is_ok()
    );
    assert!(MatchProject::new("project-a", "Song.flp", 0, "root-a", Vec::new()).is_ok());
}

#[test]
fn stored_evidence_rejects_tampered_semantics_and_weight_drift() {
    let version = EXPORT_MATCH_ALGORITHM_VERSION;
    let evaluation = ExportMatcher::v1().evaluate(
        &[candidate("audio-a", "Song.wav")],
        &[project("project-a", "Song.flp")],
    );
    assert_eq!(evaluation.outcome(), MatchOutcome::Complete);
    let suggestion = &evaluation.suggestions()[0];
    let base = suggestion.evidence.clone();
    assert!(base.validate(version));
    assert_eq!(
        i32::from(suggestion.score),
        base.clauses.iter().map(|clause| clause.weight).sum::<i32>()
    );
    let stem_index = base
        .clauses
        .iter()
        .position(|clause| clause.code == MatchEvidenceCode::NormalizedStemExact)
        .unwrap();
    let folder_index = base
        .clauses
        .iter()
        .position(|clause| clause.code == MatchEvidenceCode::NestedExportFolder)
        .unwrap();

    let mut duplicate = base.clone();
    duplicate.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::NormalizedStemExact,
        50,
    ));
    assert!(!duplicate.validate(version));

    let mut inflated = base.clone();
    inflated.clauses[stem_index].weight = 100;
    assert!(!inflated.validate(version));

    let mut missing_stem_clause = base.clone();
    missing_stem_clause.clauses[stem_index] =
        MatchEvidenceClause::new(MatchEvidenceCode::NormalizedStemExactWithExportSuffix, 42);
    assert!(!missing_stem_clause.validate(version));
    missing_stem_clause.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::ExportVersionSuffix,
        8,
    ));
    assert!(missing_stem_clause.validate(version));

    let mut no_stem = base.clone();
    no_stem.clauses.remove(stem_index);
    assert!(!no_stem.validate(version));

    let mut no_folder = base.clone();
    no_folder.clauses.remove(folder_index);
    assert!(!no_folder.validate(version));

    let mut two_folders = base.clone();
    two_folders
        .clauses
        .push(MatchEvidenceClause::new(MatchEvidenceCode::SameFolder, 20));
    assert!(!two_folders.validate(version));

    let mut no_order = base.clone();
    no_order
        .clauses
        .retain(|clause| !clause.code.is_modification_order());
    assert!(!no_order.validate(version));

    let mut token_range = base.clone();
    token_range.clauses[stem_index] =
        MatchEvidenceClause::new(MatchEvidenceCode::NormalizedStemTokenOverlap, 16);
    assert!(token_range.validate(version));
    token_range.clauses[stem_index].weight = 15;
    assert!(!token_range.validate(version));
    token_range.clauses[stem_index].weight = 30;
    assert!(token_range.validate(version));
    token_range.clauses[stem_index].weight = 31;
    assert!(!token_range.validate(version));

    let mut nearby_range = base.clone();
    nearby_range.clauses[folder_index] =
        MatchEvidenceClause::new(MatchEvidenceCode::NearbyFolder, 5);
    assert!(nearby_range.validate(version));
    nearby_range.clauses[folder_index].weight = 10;
    assert!(nearby_range.validate(version));
    nearby_range.clauses[folder_index].weight = 7;
    assert!(!nearby_range.validate(version));

    let mut stem_like = base.clone();
    stem_like.name_classification =
        MatchNameClassification::StemOrSampleLikeNameHeuristicUnreviewed;
    assert!(!stem_like.validate(version));
    stem_like.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::StemOrSampleLikeNameUnreviewed,
        -10,
    ));
    assert!(stem_like.validate(version));

    let mut stray_stem_like = base.clone();
    stray_stem_like.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::StemOrSampleLikeNameUnreviewed,
        -10,
    ));
    assert!(!stray_stem_like.validate(version));

    let mut multiple_candidates = base.clone();
    multiple_candidates.ambiguity = MatchAmbiguity::MultipleCandidates;
    assert!(!multiple_candidates.validate(version));
    multiple_candidates.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::AmbiguousCandidateForProject,
        -10,
    ));
    assert!(multiple_candidates.validate(version));

    let mut wrong_side = base.clone();
    wrong_side.ambiguity = MatchAmbiguity::MultipleCandidates;
    wrong_side.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::AmbiguousProjectForCandidate,
        -10,
    ));
    assert!(!wrong_side.validate(version));

    let mut both = base.clone();
    both.ambiguity = MatchAmbiguity::Both;
    both.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::AmbiguousCandidateForProject,
        -10,
    ));
    assert!(!both.validate(version));
    both.clauses.push(MatchEvidenceClause::new(
        MatchEvidenceCode::AmbiguousProjectForCandidate,
        -10,
    ));
    assert!(both.validate(version));
}
