use super::*;

fn metadata(id: Option<u128>, size: u64) -> Metadata {
    Metadata {
        size,
        modified_ns: size as i128,
        identity: id.map(|file| Identity { volume: 1, file }),
    }
}
fn seen(path: &str, id: Option<u128>, size: u64) -> Observation {
    Observation {
        path: path.into(),
        metadata: metadata(id, size),
    }
}
fn seen_with_time(path: &str, id: Option<u128>, size: u64, modified_ns: i128) -> Observation {
    Observation {
        path: path.into(),
        metadata: Metadata {
            size,
            modified_ns,
            identity: id.map(|file| Identity { volume: 1, file }),
        },
    }
}
fn observation_with_identity(path: &str, volume: u64, file: u128, size: u64) -> Observation {
    Observation {
        path: path.into(),
        metadata: Metadata {
            size,
            modified_ns: size as i128,
            identity: Some(Identity { volume, file }),
        },
    }
}
fn present_location(path: &str) -> Location {
    Location {
        path: path.into(),
        metadata: metadata(Some(1), 1),
        present: true,
    }
}
fn initial(observed: &[Observation]) -> Vec<Location> {
    reconcile(&[], observed, Outcome::Complete)
        .unwrap()
        .locations
}

#[test]
fn unchanged_tree_is_idempotent_and_order_independent() {
    let files = [seen("b.flp", Some(2), 2), seen("a.flp", Some(1), 1)];
    let before = initial(&files);
    let plan = reconcile(&before, &files, Outcome::Complete).unwrap();
    assert!(plan.changes.is_empty());
    assert_eq!(plan.locations, before);
    let reversed = [files[1].clone(), files[0].clone()];
    assert_eq!(
        reconcile(&before, &reversed, Outcome::Complete).unwrap(),
        plan
    );
}

#[test]
fn additions_and_modifications_preserve_other_locations() {
    let before = initial(&[seen("a.flp", Some(1), 1), seen("b.flp", Some(2), 2)]);
    let files = [
        seen("a.flp", Some(1), 3),
        seen("b.flp", Some(2), 2),
        seen("c.flp", Some(3), 1),
    ];
    let plan = reconcile(&before, &files, Outcome::Complete).unwrap();
    assert_eq!(
        plan.changes,
        [
            Change::Modified("a.flp".into()),
            Change::Added("c.flp".into())
        ]
    );
    assert_eq!(plan.locations[1], before[1]);
}

#[test]
fn rename_retains_old_path_history_and_physical_evidence() {
    let before = initial(&[seen("old.flp", Some(1), 1)]);
    let files = [seen("new.flp", Some(1), 1)];
    let plan = reconcile(&before, &files, Outcome::Complete).unwrap();
    assert!(plan.changes.contains(&Change::RenameEvidence {
        from: "old.flp".into(),
        to: "new.flp".into()
    }));
    assert_eq!(plan.locations.len(), 2);
    assert!(plan.locations[0].present);
    assert!(!plan.locations[1].present);
    assert!(
        reconcile(&plan.locations, &files, Outcome::Complete)
            .unwrap()
            .changes
            .is_empty()
    );
}

#[test]
fn stable_path_with_new_identity_is_replacement_even_with_identical_metadata() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let plan = reconcile(&before, &[seen("a.flp", Some(2), 1)], Outcome::Complete).unwrap();
    assert_eq!(plan.changes, [Change::Replaced("a.flp".into())]);
    assert_eq!(
        plan.locations[0].metadata.identity,
        metadata(Some(2), 1).identity
    );
}

#[test]
fn identity_lost_on_a_stable_path_is_continuity_uncertainty() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let plan = reconcile(&before, &[seen("a.flp", None, 1)], Outcome::Complete).unwrap();
    assert_eq!(
        plan.changes,
        [Change::IdentityUncertain {
            path: "a.flp".into(),
            was_available: true,
            is_available: false,
        }]
    );
    assert_eq!(plan.locations[0].metadata.size, 1);
    assert!(plan.locations[0].present);
}

#[test]
fn identity_becoming_available_is_continuity_uncertainty() {
    let before = initial(&[seen("a.flp", None, 1)]);
    let plan = reconcile(&before, &[seen("a.flp", Some(1), 1)], Outcome::Complete).unwrap();
    assert_eq!(
        plan.changes,
        [Change::IdentityUncertain {
            path: "a.flp".into(),
            was_available: false,
            is_available: true,
        }]
    );
    assert_eq!(
        plan.locations[0].metadata.identity,
        metadata(Some(1), 1).identity
    );
}

#[test]
fn identity_transition_with_metadata_change_reports_both_facts() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let plan = reconcile(&before, &[seen("a.flp", None, 2)], Outcome::Complete).unwrap();
    assert_eq!(
        plan.changes,
        [
            Change::IdentityUncertain {
                path: "a.flp".into(),
                was_available: true,
                is_available: false,
            },
            Change::Modified("a.flp".into()),
        ]
    );
}

#[test]
fn every_incomplete_outcome_rejects_positive_and_absence_changes() {
    let before = initial(&[seen("a.flp", Some(1), 1), seen("b.flp", Some(2), 1)]);
    let retained = before.clone();
    for outcome in [
        Outcome::Partial,
        Outcome::Cancelled,
        Outcome::Offline,
        Outcome::Denied,
        Outcome::ResourceLimit,
    ] {
        for files in [
            vec![],
            vec![seen("a.flp", Some(1), 9), seen("new.flp", Some(3), 1)],
        ] {
            assert_eq!(
                reconcile(&before, &files, outcome),
                Err(Rejected::Incomplete(outcome))
            );
            assert_eq!(before, retained);
        }
    }
}

#[test]
fn authoritative_empty_tree_marks_missing_once_and_restore_is_per_path() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let missing = reconcile(&before, &[], Outcome::Complete).unwrap();
    assert_eq!(missing.changes, [Change::Missing("a.flp".into())]);
    assert!(
        reconcile(&missing.locations, &[], Outcome::Complete)
            .unwrap()
            .changes
            .is_empty()
    );
    let restored = reconcile(
        &missing.locations,
        &[seen("a.flp", Some(1), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(restored.changes, [Change::Restored("a.flp".into())]);
    assert!(restored.locations[0].present);
}

#[test]
fn restored_path_can_also_be_replaced() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let missing = reconcile(&before, &[], Outcome::Complete).unwrap();
    let restored = reconcile(
        &missing.locations,
        &[seen("a.flp", Some(2), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        restored.changes,
        [
            Change::Restored("a.flp".into()),
            Change::Replaced("a.flp".into())
        ]
    );
}

#[test]
fn hardlink_removal_preserves_surviving_alias_identity() {
    let files = [seen("a.flp", Some(1), 1), seen("b.flp", Some(1), 1)];
    let before = initial(&files);
    let plan = reconcile(&before, &files[1..], Outcome::Complete).unwrap();
    assert_eq!(plan.changes, [Change::Missing("a.flp".into())]);
    assert_eq!(plan.locations[1], before[1]);
    assert_eq!(
        plan.locations[0].metadata.identity,
        plan.locations[1].metadata.identity
    );
}

#[test]
fn alias_churn_does_not_claim_rename() {
    let before = initial(&[seen("a.flp", Some(1), 1), seen("b.flp", Some(1), 1)]);
    let plan = reconcile(
        &before,
        &[seen("b.flp", Some(1), 1), seen("c.flp", Some(1), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert!(
        !plan
            .changes
            .iter()
            .any(|change| matches!(change, Change::RenameEvidence { .. }))
    );
}

#[test]
fn fallback_never_infers_rename_from_size_time_or_name() {
    let before = initial(&[seen("a.flp", None, 1)]);
    let plan = reconcile(&before, &[seen("b.flp", None, 1)], Outcome::Complete).unwrap();
    assert_eq!(
        plan.changes,
        [
            Change::Missing("a.flp".into()),
            Change::Added("b.flp".into())
        ]
    );
    assert!(
        reconcile(&before, &[seen("a.flp", None, 1)], Outcome::Complete)
            .unwrap()
            .changes
            .is_empty()
    );
}

#[test]
fn stale_historical_identity_does_not_prove_a_rename() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let missing = reconcile(&before, &[], Outcome::Complete).unwrap();
    let plan = reconcile(
        &missing.locations,
        &[seen("b.flp", Some(1), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(plan.changes, [Change::Added("b.flp".into())]);
}

#[test]
fn duplicate_and_invalid_paths_reject_the_whole_run_without_path_diagnostics() {
    let a = seen("a.flp", Some(1), 1);
    assert_eq!(
        reconcile(&[], &[a.clone(), a.clone()], Outcome::Complete),
        Err(Rejected::DuplicatePath)
    );
    let prior = initial(&[a]);
    assert_eq!(
        reconcile(
            &[prior[0].clone(), prior[0].clone()],
            &[],
            Outcome::Complete
        ),
        Err(Rejected::DuplicatePath)
    );
    for path in [
        "",
        "../a.flp",
        "C:\\private\\a.flp",
        "/a.flp",
        "a//b.flp",
        "a/./b.flp",
    ] {
        assert_eq!(
            reconcile(&[], &[seen(path, None, 1)], Outcome::Complete),
            Err(Rejected::InvalidPath)
        );
    }
}

#[test]
fn resource_limits_reject_without_partial_output() {
    let at_record_limit: Vec<_> = (0..MAX_RECORDS)
        .map(|index| seen(&format!("file-{index}.flp"), None, 1))
        .collect();
    assert_eq!(
        reconcile(&[], &at_record_limit, Outcome::Complete)
            .unwrap()
            .locations
            .len(),
        MAX_RECORDS
    );
    let previous_half = initial(&at_record_limit[..MAX_RECORDS / 2]);
    let mut observed_over_combined_limit = at_record_limit[MAX_RECORDS / 2..].to_vec();
    observed_over_combined_limit.push(seen("file-extra.flp", None, 1));
    assert_eq!(
        reconcile(
            &previous_half,
            &observed_over_combined_limit,
            Outcome::Complete
        ),
        Err(Rejected::ResourceLimit)
    );
    let files = vec![seen("a.flp", None, 1); MAX_RECORDS + 1];
    assert_eq!(
        reconcile(&[], &files, Outcome::Complete),
        Err(Rejected::ResourceLimit)
    );
    assert_eq!(
        reconcile(
            &[],
            &[seen(&"x".repeat(MAX_PATH_BYTES + 1), None, 1)],
            Outcome::Complete
        ),
        Err(Rejected::ResourceLimit)
    );
}

#[test]
fn aggregate_path_bytes_are_bounded_independently_of_record_count() {
    let observations: Vec<_> = (0..130)
        .map(|index| {
            let path = format!("{}-{index:05}", "x".repeat(MAX_PATH_BYTES - 6));
            seen(&path, None, 1)
        })
        .collect();
    assert!(
        observations
            .iter()
            .all(|observation| { observation.path.len() <= MAX_PATH_BYTES })
    );
    assert_eq!(
        observations
            .iter()
            .map(|observation| observation.path.len())
            .sum::<usize>(),
        130 * MAX_PATH_BYTES
    );
    assert_eq!(
        reconcile(&[], &observations, Outcome::Complete),
        Err(Rejected::ResourceLimit)
    );
}

#[test]
fn duplicate_paths_reject_regardless_of_metadata_identity_or_presence() {
    let first = seen("a.flp", Some(1), 1);
    let conflicting = Observation {
        path: "a.flp".into(),
        metadata: metadata(Some(9), 99),
    };
    assert_eq!(
        reconcile(&[], &[first.clone(), conflicting], Outcome::Complete),
        Err(Rejected::DuplicatePath)
    );

    let present = present_location("a.flp");
    let mut missing = present.clone();
    missing.present = false;
    missing.metadata = metadata(Some(2), 2);
    assert_eq!(
        reconcile(&[present, missing], &[], Outcome::Complete),
        Err(Rejected::DuplicatePath)
    );

    // The same path across both inputs is normal overlap, not a duplicate.
    let prior = initial(std::slice::from_ref(&first));
    assert_eq!(
        reconcile(&prior, &[first], Outcome::Complete)
            .unwrap()
            .changes,
        []
    );
}

#[test]
fn invalid_paths_reject_from_previous_or_observed_without_partial_plans() {
    for path in [
        "",
        ".",
        "..",
        "/a.flp",
        "\\a.flp",
        "a/./b.flp",
        "a\\..\\b.flp",
        "a//b.flp",
        "a\\\\b.flp",
        "a/b/",
        "a/b\\",
        "C:\\private\\a.flp",
        "a:b.flp",
        "a\0b.flp",
    ] {
        let valid = seen("valid.flp", Some(1), 1);
        let observed = vec![valid.clone(), seen(path, None, 1), seen("z.flp", None, 1)];
        assert_eq!(
            reconcile(&[], &observed, Outcome::Complete),
            Err(Rejected::InvalidPath),
            "observed path {path:?} must be rejected"
        );
        let previous = vec![
            present_location("valid.flp"),
            Location {
                path: path.into(),
                metadata: metadata(None, 1),
                present: true,
            },
        ];
        assert_eq!(
            reconcile(&previous, &[valid], Outcome::Complete),
            Err(Rejected::InvalidPath),
            "previous path {path:?} must be rejected"
        );
    }
}

#[test]
fn exact_path_and_aggregate_byte_boundaries_are_accepted_and_overage_rejected() {
    let exact_path = |tag: &str| {
        assert!(tag.len() < MAX_PATH_BYTES);
        format!("{tag}{}", "x".repeat(MAX_PATH_BYTES - tag.len()))
    };
    let single = exact_path("single-");
    assert_eq!(single.len(), MAX_PATH_BYTES);
    let plan = reconcile(&[], &[seen(&single, None, 1)], Outcome::Complete).unwrap();
    assert_eq!(plan.changes, [Change::Added(single)]);

    let earlier: Vec<_> = (0..64)
        .map(|index| seen(&exact_path(&format!("old-{index:03}-")), None, 1))
        .collect();
    let later: Vec<_> = (0..64)
        .map(|index| seen(&exact_path(&format!("new-{index:03}-")), None, 1))
        .collect();
    assert_eq!(
        (earlier.len() + later.len()) * MAX_PATH_BYTES,
        MAX_TOTAL_PATH_BYTES
    );
    let previous = initial(&earlier);
    let plan = reconcile(&previous, &later, Outcome::Complete).unwrap();
    assert_eq!(plan.locations.len(), 128);
    assert_eq!(
        plan.changes
            .iter()
            .filter(|change| matches!(change, Change::Added(_)))
            .count(),
        64
    );
    assert_eq!(
        plan.changes
            .iter()
            .filter(|change| matches!(change, Change::Missing(_)))
            .count(),
        64
    );

    let mut over = later;
    over.push(seen("extra.flp", None, 1));
    assert_eq!(
        reconcile(&previous, &over, Outcome::Complete),
        Err(Rejected::ResourceLimit)
    );
}

#[test]
fn identity_volume_is_part_of_physical_continuity() {
    let previous = initial(&[seen("a.flp", Some(1), 1)]);
    let replaced = reconcile(
        &previous,
        &[observation_with_identity("a.flp", 2, 1, 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(replaced.changes, [Change::Replaced("a.flp".into())]);

    let renamed = reconcile(
        &previous,
        &[observation_with_identity("b.flp", 2, 1, 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        renamed.changes,
        [
            Change::Missing("a.flp".into()),
            Change::Added("b.flp".into())
        ]
    );
}

#[test]
fn multiple_renames_are_deterministic_and_order_independent() {
    let previous = initial(&[seen("a.flp", Some(1), 1), seen("b.flp", Some(2), 2)]);
    let first = [seen("d.flp", Some(2), 2), seen("c.flp", Some(1), 1)];
    let second = [first[1].clone(), first[0].clone()];
    let expected = [
        Change::Missing("a.flp".into()),
        Change::Missing("b.flp".into()),
        Change::Added("c.flp".into()),
        Change::Added("d.flp".into()),
        Change::RenameEvidence {
            from: "a.flp".into(),
            to: "c.flp".into(),
        },
        Change::RenameEvidence {
            from: "b.flp".into(),
            to: "d.flp".into(),
        },
    ];
    let plan = reconcile(&previous, &first, Outcome::Complete).unwrap();
    assert_eq!(plan.changes, expected);
    assert_eq!(
        reconcile(&previous, &second, Outcome::Complete).unwrap(),
        plan
    );
}

#[test]
fn rename_evidence_requires_absent_source_and_unused_target_path() {
    let previous = initial(&[seen("a.flp", Some(1), 1)]);
    let source_reidentified = reconcile(
        &previous,
        &[seen("a.flp", Some(2), 1), seen("b.flp", Some(1), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        source_reidentified.changes,
        [
            Change::Replaced("a.flp".into()),
            Change::Added("b.flp".into())
        ]
    );
    assert!(
        !source_reidentified
            .changes
            .iter()
            .any(|change| matches!(change, Change::RenameEvidence { .. }))
    );

    let aliases = initial(&[seen("a.flp", Some(9), 1), seen("b.flp", Some(9), 1)]);
    let removed_alias =
        reconcile(&aliases, &[seen("a.flp", Some(9), 1)], Outcome::Complete).unwrap();
    let historical_target = reconcile(
        &removed_alias.locations,
        &[seen("b.flp", Some(9), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        historical_target.changes,
        [
            Change::Missing("a.flp".into()),
            Change::Restored("b.flp".into())
        ]
    );
    assert!(
        !historical_target
            .changes
            .iter()
            .any(|change| matches!(change, Change::RenameEvidence { .. }))
    );
}

#[test]
fn missing_and_restored_cycle_preserves_history_and_reports_combined_facts() {
    let before = initial(&[seen("a.flp", Some(1), 1)]);
    let missing = reconcile(&before, &[], Outcome::Complete).unwrap();
    assert_eq!(missing.changes, [Change::Missing("a.flp".into())]);
    assert!(!missing.locations[0].present);
    assert_eq!(missing.locations[0].metadata, metadata(Some(1), 1));

    let still_missing = reconcile(&missing.locations, &[], Outcome::Complete).unwrap();
    assert!(still_missing.changes.is_empty());
    assert_eq!(still_missing.locations, missing.locations);

    let modified_restore = reconcile(
        &still_missing.locations,
        &[seen_with_time("a.flp", Some(1), 2, 222)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        modified_restore.changes,
        [
            Change::Restored("a.flp".into()),
            Change::Modified("a.flp".into())
        ]
    );

    let missing_again = reconcile(&modified_restore.locations, &[], Outcome::Complete).unwrap();
    assert_eq!(missing_again.changes, [Change::Missing("a.flp".into())]);
    assert_eq!(
        missing_again.locations[0].metadata,
        seen_with_time("a.flp", Some(1), 2, 222).metadata
    );

    let uncertain_restore = reconcile(
        &missing_again.locations,
        &[seen_with_time("a.flp", None, 3, 333)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        uncertain_restore.changes,
        [
            Change::Restored("a.flp".into()),
            Change::IdentityUncertain {
                path: "a.flp".into(),
                was_available: true,
                is_available: false,
            },
            Change::Modified("a.flp".into()),
        ]
    );
    assert!(uncertain_restore.locations[0].present);
}

#[test]
fn metadata_time_and_identity_transitions_report_exact_combined_changes() {
    let previous = initial(&[
        seen_with_time("a.flp", Some(1), 1, 100),
        seen_with_time("b.flp", Some(2), 2, 200),
        seen_with_time("c.flp", None, 3, 300),
    ]);
    let plan = reconcile(
        &previous,
        &[
            seen_with_time("a.flp", Some(1), 1, 101),
            seen_with_time("b.flp", Some(3), 9, 900),
            seen_with_time("c.flp", Some(4), 4, 400),
        ],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        plan.changes,
        [
            Change::Modified("a.flp".into()),
            Change::Replaced("b.flp".into()),
            Change::IdentityUncertain {
                path: "c.flp".into(),
                was_available: false,
                is_available: true,
            },
            Change::Modified("c.flp".into()),
        ]
    );
}

#[test]
fn non_complete_outcomes_reject_before_duplicate_or_invalid_input_checks() {
    let duplicate = [seen("a.flp", Some(1), 1), seen("a.flp", Some(2), 1)];
    let invalid = [Location {
        path: "../a.flp".into(),
        metadata: metadata(None, 1),
        present: true,
    }];
    assert_eq!(
        reconcile(&invalid, &duplicate, Outcome::Partial),
        Err(Rejected::Incomplete(Outcome::Partial))
    );
}
