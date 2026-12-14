# Semantic activity events and per-project timeline

Status: **Phase 5 item 8, ready for review.**

## Scope

- Produce semantic activity events from existing project/scan/board actions
  and show them in a per-project timeline view.
- Board stage/progress mutations record `stage_changed`/`progress_changed`
  events with from/to values in the same storage transaction; repeating the
  current value emits nothing.
- Deleting a stage with a replacement moves every referencing project in
  the same transaction and records one `stage_changed` event per moved
  project, so the bulk move stays as visible as a single-card move.
  Unreferenced-stage deletes and rejected deletes emit nothing.
- Completed scan publications record `discovered` (first publication of a
  file), `scan_missing` (a local-NTFS present-to-missing flip), and
  `scan_restored` (a missing row observed present again). Every scanner
  emission carries a dedupe key, so a retried publication cannot duplicate
  history. Drive virtual roots retain presence, as before: a streamed scan
  cannot prove absence, so it emits no `scan_missing`.
- Watcher bursts, technical retries, and parser diagnostics never create
  timeline entries — only a completed authoritative publication emits.
- The Board card gains a collapsed "Show history" section that pages the
  timeline newest-first (50 per page, exact total, stable keyset cursor)
  with loading/empty/error/retry states.
- No journal UI, no tasks/checklists, no backup: those are separate Phase 5
  items with their own tables and are not stored here.

## Non-goals and dependency note

- The logical model keys `activity_event` by `project_id`, but the shipped
  schema has no Phase 4 project entity yet. Like `project_board_state` and
  the in-flight journal slice, this slice keys by `project_file_id` as the
  smallest honest identity, and becomes `project_id` when that entity
  exists. This slice does **not** depend on journal (item 6) or
  tasks/checklists (item 7) landing first: it consumes only scan
  publications and board mutations, which already exist on `main`.
- No global/activity-feed view, no work-time sessions, no open-action
  events (opening FL Studio stays Phase 10 signal territory), no
  sync/outbox rows (deferred to Phase 11, as with the journal slice).
- Payloads carry only small closed vocabularies (stage IDs, progress
  numbers, a version marker) and never paths, filenames, or extracted
  facts. The publication run ID is stored as the source entity for scan
  events; board events carry no source ID.

## Migration number

- This slice ships `018_activity_timeline.sql`. It originally claimed
  `016`, but `016_project_tasks` landed first via #481, so after
  rebasing onto that merge this file was renumbered to `018`: `015`
  landed via #480 (journal), `016` via #481 (project tasks), and `017`
  landed via #472 (board quick fields). The runner applies pending
  migrations in ledger order, so this entry stays last positionally
  after `017`.
- The insert path tolerates a missing ledger: upgrade tests legitimately
  exercise older code paths against pre-018 schemas before the migration
  applies, so those mutations succeed without recording history instead
  of failing. Production always migrates before serving commands, so a
  missing ledger means history is not enabled yet. History resumes with
  the first post-upgrade mutation.

## Files

- `crates/storage-sqlite/migrations/018_activity_timeline.sql` — the
  `activity_event` STRICT ledger plus the per-project time index.
- `crates/storage-sqlite/src/activity.rs` — closed event/actor types,
  payload builders, transactional insert with dedupe, bounded keyset
  timeline reads, and storage tests (emission, dedupe, ordering,
  pagination, rejection, upgrade, cascade).
- `crates/storage-sqlite/src/board.rs` — `set_project_stage` and
  `set_project_progress` take the caller wall-clock stamp and actor and
  record the change event in the same transaction; stage deletion with a
  replacement records one `stage_changed` event per moved project in the
  same transaction.
- `crates/storage-sqlite/src/publication.rs` — completed publications emit
  `discovered`/`scan_missing`/`scan_restored` inside the atomic commit.
- `crates/storage-sqlite/src/lib.rs`, `src/migrations.rs` — module export
  and ledger entry.
- `apps/desktop/src-tauri/src/foundation/activity.rs` — the
  `get_project_timeline` command: typed request/response, canonical cursor
  parsing, tampered-payload fail-closed mapping.
- `apps/desktop/src-tauri/src/foundation/board.rs`, `src/lib.rs`,
  `permissions/board.toml`, `capabilities/main.json` — board mutations
  pass the service clock; the new command is registered and permitted.
- `apps/client/src/board/timeline.ts` — event/page/cursor types, envelope
  parsers, keyset cursor builder, one-sentence descriptions.
- `apps/client/src/board/TimelineSection.tsx` — collapsible per-card
  history with paging, empty/error/retry states.
- `apps/client/src/board/BoardPage.tsx`, `native.ts`, `fake.ts`,
  `contracts.ts`, `styles.css` — card integration, typed transport, fake
  emission/paging, styles.
- `tests/desktop-boundary.test.mjs` — the new command and permission.
- `DATA_MODEL.md` — schema v17, ledger row, item-8 slice notes.

## Evidence

The command results below were recorded on the superseded `937c3cf` head
(based on `bd5b0a7`) and are retained as prior-head evidence only. The PR
head was subsequently rebased onto `main` @ `e7109a0` (including #493 and
#494); current-head verification is reported by the required CI checks on
the pull request.

- `cargo fmt --all --check` — pass on `937c3cf` (prior-head evidence).
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings` — clean on `937c3cf` (prior-head evidence).
- `cargo test -p fruitboard-storage --locked` — 129 pass, 0 fail on `937c3cf`
  (prior-head evidence; includes the new activity suite, the bulk-move
  emission test, the pre-upgrade skip test, publication regression coverage,
  and v12-to-latest upgrade paths).
- `pnpm --filter @fruitboard/client lint`, `typecheck`, `test` — pass on
  `937c3cf` (prior-head evidence: 43 files, 534 tests); `pnpm --filter @fruitboard/client build` — pass on `937c3cf`.
- `pnpm privacy:check && pnpm lint:docs && pnpm lint:scripts && node --test "tests/*.test.mjs"` — pass on `937c3cf` (prior-head evidence: 225 pass, 1 skipped).
- `pnpm audit --audit-level moderate` — pass (2 low); `cargo audit` — pass.
- `cargo test/clippy -p fruitboard-desktop` were **not run locally**: this PC's C: volume sat at ~29–32 GiB free against the required 30 GiB reserve (sibling agents building concurrently), so the read-only preflight cannot authorize a multi-gigabyte Tauri compile here. The desktop crate parses clean under `cargo fmt`, was reviewed line-by-line for cross-crate visibility (including promoting the timeline `as_str` helpers to `pub`), and compiles in CI (`windows-foundation`, `windows-packaging-smoke`).
- The pinned Node 24.20.0 toolchain is not installed on this PC (only Node 26.4.0), so `pnpm check`'s `verify:toolchains` gate cannot pass here; the individual lint/typecheck/test/build steps above all ran green under the available Node.

## Known limitations

- Timeline is per project file on the Board card; there is no global
  activity feed and no Library entry point yet.
- `set_project_progress` accepts a `None` clear at the storage layer, but
  the desktop command still requires 0–100 (clearing UI is deferred).
- Stage names in history sentences resolve through the Board snapshot;
  unknown lanes fall back to their stable IDs.
- Follow-up issues will cover the Phase 4 `project_id` rekey, the
  Phase 11 sync/outbox classification, and any global feed.
