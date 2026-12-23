//! Boundary-hardening tests for `fruitboard-reconciliation` using only the
//! public API. Mirrors the private limits in `src/lib.rs` (MAX_RECORDS,
//! MAX_PATH_BYTES, MAX_TOTAL_PATH_BYTES); update both together.

use fruitboard_reconciliation::{
    Change, Identity, Location, Metadata, Observation, Outcome, Rejected, reconcile,
};

const MAX_RECORDS: usize = 10_000;
const MAX_PATH_BYTES: usize = 32_768;
const MAX_TOTAL_PATH_BYTES: usize = 4 * 1024 * 1024;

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

fn prior(path: &str, id: Option<u128>, size: u64, present: bool) -> Location {
    Location {
        path: path.into(),
        metadata: metadata(id, size),
        present,
    }
}

fn is_invalid_path(result: &Result<impl std::fmt::Debug, Rejected>) -> bool {
    matches!(result, Err(Rejected::InvalidPath))
}

#[test]
fn trailing_dot_or_space_components_are_invalid() {
    // Windows trims trailing periods/spaces from each component, so these
    // would alias a different path (or a parent traversal) at the boundary.
    for path in [
        "a.flp.",
        "a.flp ",
        "dir /a.flp",
        "dir./a.flp",
        "a/.. /b.flp",
        "a/.../b.flp",
    ] {
        assert!(
            is_invalid_path(&reconcile(&[], &[seen(path, None, 1)], Outcome::Complete)),
            "observed path should be rejected: {path:?}"
        );
        assert!(
            is_invalid_path(&reconcile(
                &[prior(path, None, 1, true)],
                &[],
                Outcome::Complete
            )),
            "previous path should be rejected: {path:?}"
        );
    }
}

#[test]
fn reserved_device_name_components_are_invalid() {
    for path in [
        "CON",
        "con.flp",
        "dir/NUL",
        "LPT1.txt",
        "com9",
        "aux.flp",
        "PrN",
        "deep\\COM1\\file.flp",
    ] {
        assert!(
            is_invalid_path(&reconcile(&[], &[seen(path, None, 1)], Outcome::Complete)),
            "observed path should be rejected: {path:?}"
        );
    }
}

#[test]
fn reserved_device_alias_forms_are_invalid() {
    // Windows device-name recognition also covers the CONIN$/CONOUT$ console
    // devices, COM0/LPT0, the superscript digit forms (COM¹/COM²/COM³), and
    // stems carrying trailing spaces before the extension dot. The sibling
    // check in fruitboard-sample-presence rejects the same shapes; a shape
    // accepted here would alias a device at the Win32 boundary instead of
    // naming an ordinary file.
    for path in [
        "CONIN$.flp",
        "CONOUT$",
        "dir/conin$.txt",
        "COM0.flp",
        "lpt0",
        "COM\u{b9}.flp",
        "com\u{b2}",
        "LPT\u{b3}.txt",
        "deep\\COM\u{b9}\\file.flp",
        "NUL .flp",
        "COM1 .flp",
        "con  .flp",
        "aux .txt",
    ] {
        assert!(
            is_invalid_path(&reconcile(&[], &[seen(path, None, 1)], Outcome::Complete)),
            "observed path should be rejected: {path:?}"
        );
        assert!(
            is_invalid_path(&reconcile(
                &[prior(path, None, 1, true)],
                &[],
                Outcome::Complete
            )),
            "previous path should be rejected: {path:?}"
        );
    }
    // Near-miss stems stay ordinary names: no `$` console device, a digit
    // suffix on a non-COM/LPT stem, or extra characters after the digit.
    for path in ["conin.flp", "aux1.flp", "nul1.flp", "com1a.flp", "lpt.flp"] {
        let plan = reconcile(&[], &[seen(path, None, 1)], Outcome::Complete)
            .unwrap_or_else(|err| panic!("path should be accepted: {path:?}: {err:?}"));
        assert_eq!(plan.changes, [Change::Added(path.into())]);
    }
}

#[test]
fn control_characters_are_invalid() {
    for path in [
        "a\nb.flp",
        "a\rb.flp",
        "a\tb.flp",
        "a\u{1}b.flp",
        "a\u{7f}b.flp",
        "dir/\u{b}file.flp",
    ] {
        assert!(
            is_invalid_path(&reconcile(&[], &[seen(path, None, 1)], Outcome::Complete)),
            "observed path should be rejected: {path:?}"
        );
    }
}

#[test]
fn lookalike_but_valid_paths_are_accepted() {
    // Interior dots/spaces, leading-dot names, non-reserved stems, and
    // ordinary non-ASCII names must not be caught by the new rules.
    for path in [
        "a..flp",
        ".hidden.flp",
        "dir/sub dir/a.flp",
        "console.flp",
        "null.flp",
        "com10.flp",
        "lpt.flp",
        "caf\u{e9}.flp",
    ] {
        let plan = reconcile(&[], &[seen(path, None, 1)], Outcome::Complete)
            .unwrap_or_else(|err| panic!("path should be accepted: {path:?}: {err:?}"));
        assert_eq!(plan.changes, [Change::Added(path.into())]);
    }
}

#[test]
fn path_and_record_limits_accept_values_exactly_at_the_limit() {
    let at_path_limit = "x".repeat(MAX_PATH_BYTES);
    assert!(reconcile(&[], &[seen(&at_path_limit, None, 1)], Outcome::Complete).is_ok());
    assert_eq!(
        reconcile(
            &[],
            &[seen(&"x".repeat(MAX_PATH_BYTES + 1), None, 1)],
            Outcome::Complete
        ),
        Err(Rejected::ResourceLimit)
    );

    let half = MAX_RECORDS / 2;
    let previous: Vec<Location> = (0..half)
        .map(|i| prior(&format!("p{i}.flp"), None, 1, true))
        .collect();
    let observed: Vec<Observation> = (0..half)
        .map(|i| seen(&format!("o{i}.flp"), None, 1))
        .collect();
    assert!(reconcile(&previous, &observed, Outcome::Complete).is_ok());

    assert_eq!(MAX_TOTAL_PATH_BYTES, 128 * MAX_PATH_BYTES);
    let at_total_limit: Vec<Observation> = (0..128)
        .map(|i| {
            seen(
                &format!("{}-{i:05}", "x".repeat(MAX_PATH_BYTES - 6)),
                None,
                1,
            )
        })
        .collect();
    assert!(
        at_total_limit
            .iter()
            .all(|observation| observation.path.len() == MAX_PATH_BYTES)
    );
    assert!(reconcile(&[], &at_total_limit, Outcome::Complete).is_ok());
}

#[test]
fn incomplete_outcome_takes_precedence_over_path_validation() {
    assert_eq!(
        reconcile(&[], &[seen("CON", None, 1)], Outcome::Partial),
        Err(Rejected::Incomplete(Outcome::Partial))
    );
}

#[test]
fn case_distinct_paths_coexist_because_boundary_owns_casing() {
    // The core compares paths exactly; case normalization is the caller's
    // boundary contract (see the `validate_path` comment in `src/lib.rs`).
    let plan = reconcile(
        &[],
        &[seen("A.flp", Some(1), 1), seen("a.flp", Some(2), 1)],
        Outcome::Complete,
    )
    .unwrap();
    assert_eq!(
        plan.changes,
        [Change::Added("A.flp".into()), Change::Added("a.flp".into())]
    );
}

#[test]
fn rename_evidence_is_appended_after_per_path_changes_in_path_order() {
    let previous = [prior("a.flp", Some(1), 1, true)];
    let observed = [seen("b.flp", Some(1), 1), seen("c.flp", Some(3), 1)];
    let plan = reconcile(&previous, &observed, Outcome::Complete).unwrap();
    assert_eq!(
        plan.changes,
        [
            Change::Missing("a.flp".into()),
            Change::Added("b.flp".into()),
            Change::Added("c.flp".into()),
            Change::RenameEvidence {
                from: "a.flp".into(),
                to: "b.flp".into(),
            },
        ]
    );
}
