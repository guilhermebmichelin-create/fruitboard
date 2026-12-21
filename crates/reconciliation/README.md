# Filesystem-only reconciliation core (#36)

This isolated Rust library proposes per-path changes from normalized metadata
observations for one root. It has no dependencies, filesystem I/O, parser,
SQLite connection, watcher, or renderer command. It implements the
deterministic decision slice of the
[accepted scanner contracts](https://github.com/guilhermebmichelin-create/fruitboard/blob/main/docs/PHASE_2_EXECUTION_PLAN.md)
and is consumed by `fruitboard-scan-execution` as advisory change summaries
during scans; it is not itself the integrated scanner.

An incomplete outcome rejects the entire proposal. A successful outcome can
mark previously present paths missing, while retaining missing history. Qualified
physical identity supplies conservative replacement and unambiguous same-run
rename evidence. Hardlink aliases always retain separate presence records.
When identity changes from available to unavailable, or becomes available, the
plan emits `IdentityUncertain` and treats size/mtime differences as separate
`Modified` evidence. It never claims physical continuity from the path alone.
Equal size/mtime cannot prove equal content, and this library never opens
content to make that claim.

The caller supplies normalized relative paths and qualified identity. Basic
absolute/traversal/duplicate-path rejection is defensive; Windows normalization,
case-sensitive directory handling, extension filtering, reparse exclusions,
metadata-only enumeration and honest completion belong to the future native
boundary. DriveFS/non-NTFS identity remains unqualified under #47/#48.

## Bounds and integration gate

This is a bounded in-memory reference slice: at most 10,000 combined prior and
observed records, 32,768 bytes per path and 4 MiB total input path bytes. Exceeding
a limit rejects the run without output. These implementation limits are not
performance qualification or acceptance of the proposed MVP budgets.

Production must use bounded traversal/staging and integrate durable execution
and atomic SQLite apply (#38/#40). A Complete input is not sufficient authority:
the apply transaction must check root existence/enabled revision, generation,
lease token/session/deadline and cancellation. No proposal may bypass that gate.
Keep WAL disabled and PyFLP absent. Watcher hints and overflow recovery later
enter the same path; they never directly establish missing files.

## Incremental #41 evidence

Run `cargo test -p fruitboard-reconciliation --locked` and
`cargo clippy -p fruitboard-reconciliation --all-targets --locked -- -D warnings`.
The portable CI job runs both, and workspace Windows tests include the crate.

Twenty-six deterministic tests cover unchanged-tree idempotence and order,
add/modify, multiple renames, cross-volume identity, and rename guards,
identity availability transitions, all incomplete outcomes including
cancellation and offline roots and error precedence, missing/restored cycles
with combined facts, restoration with replacement, hardlink alias survival,
ambiguous alias churn, identity fallback, historical ID reuse, invalid and
conflicting duplicate paths on both input sides, overlapping inputs, and exact
record/path/aggregate-byte boundaries. Fixtures are in-memory metadata; no FLP
files or private folders are used. This is core evidence only, not
installed-app, actual filesystem enumeration, crash recovery or benchmark
evidence. #36 and #41 were closed on Phase 2 acceptance (2026-09-14); remaining
acceptance gaps are tracked in the Phase 2 integration index.
