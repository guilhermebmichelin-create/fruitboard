# Phase 5 end-to-end checkpoint refresh (2026-12-15)

Status: **Refreshed verification checkpoint for owner review. Docs-only; no
product code changed.**

## Boundary and scope

- Scope authority: `ROADMAP.md:305-317`, Phase 5 "Project management" items
  1-9.
- Verified boundary: `origin/main` at
  `fdc44fd10b0927078efd0c211bcf935ec868a5f1`
  (`docs(review): add design-lead visual checklist for proposal 4 (#516)`).
- Worktree: `t3/refresh-phase5-checkpoint`, rebased onto `origin/main` above,
  with only this new review document added. No code, migration, test, or config
  file was modified.
- Previous checkpoint:
  `docs/notes/phase-5/backup-recovery-checkpoint.md` (#483). It was gathered
  on `main` at `ff1e552` and its sections "Workflows listed in the task brief
  that are NOT on current main" (`docs/notes/phase-5/backup-recovery-checkpoint.md:49-75`)
  and "Known issue flagged, not fixed" (`:121-131`) are now stale: the
  remaining Phase 5 slices have merged since then, and the seeded stage names
  were renamed by migration 019 (#496). This document refreshes that
  checkpoint; the #483 note is retained as historical evidence.

## Verification environment and commands run

Environment: Windows shell; Node `v24.20.0` from the pinned local toolchain;
pnpm `11.25.0`; Cargo/Rust `1.98.1` (the repository-pinned toolchain);
`pnpm install --frozen-lockfile` completed from the existing store.

Storage preflight:

```text
node scripts/preflight-build-storage.mjs --source <worktree> --build <validation-cache-root>/current-validation --cache <validation-cache-root>/current-validation --evidence <evidence-root> --estimated-output-gib 1.5
```

Outcome: capacity check passed (`C:` available 31.91 GiB, estimated output
1.50 GiB, remaining 30.41 GiB against the 30.00 GiB reserve), but the
pre-existing cache contains Cargo-internal hardlink aliases, so the cache was
not certified isolated. Before the preflight, obsolete compiler intermediates
were reclaimed to restore the 30 GiB reserve: the validation cache's `release`
and `debug/incremental` outputs and the `target/` directories of three clean
worktrees for already-merged Phase 5 branches. Debug dependency artifacts were
retained. The cache was reused sequentially in place under this task's
ownership (`t3/refresh-phase5-checkpoint`), with no concurrent Cargo build.

Test commands and exact results:

| Command | Result |
| --- | --- |
| `cargo test -p fruitboard-storage --locked` | 157 passed, 0 failed; 0 doc-tests |
| `cargo test -p fruitboard-storage --locked board::` | 21 passed, 0 failed (136 filtered) |
| `cargo test -p fruitboard-storage --locked journal::` | 5 passed, 0 failed (152 filtered) |
| `cargo test -p fruitboard-storage --locked tasks::` | 6 passed, 0 failed (151 filtered) |
| `cargo test -p fruitboard-storage --locked activity::` | 7 passed, 0 failed (150 filtered) |
| `cargo test -p fruitboard-storage --locked backup` | 10 passed, 0 failed (147 filtered) |
| `cargo test -p fruitboard-storage --locked recovery` | 14 passed, 0 failed (143 filtered) |
| `cargo test -p fruitboard-desktop --locked` | 69 passed, 0 failed; 0 doc-tests |
| `cargo test -p fruitboard-desktop --locked foundation::board` | 7 passed, 0 failed (62 filtered) |
| `cargo test -p fruitboard-desktop --locked foundation::journal` | 2 passed, 0 failed (67 filtered) |
| `cargo test -p fruitboard-desktop --locked foundation::tasks` | 2 passed, 0 failed (67 filtered) |
| `cargo test -p fruitboard-desktop --locked foundation::activity` | 2 passed, 0 failed (67 filtered) |
| `pnpm --filter @fruitboard/client test` | 48 files, 645 tests passed; exit 0 |
| `pnpm --filter @fruitboard/client typecheck` | exit 0 |
| `pnpm --filter @fruitboard/client lint` | exit 0 |
| `node --test tests/desktop-boundary.test.mjs` | 11 passed, 0 failed |
| `pnpm lint:docs` | passed (exit 0) |
| `pnpm privacy:check` | passed (exit 0) |

Not run in this refresh: full `pnpm check`, installed packaging smoke, and a
live interactive packaged-app/GUI session. The verification below is through
committed storage, desktop-command, client component/adapter, and repository
boundary tests; PR CI on the refreshed docs head remains the authority for the
full CI matrix.

## Feature-by-feature verification

### Item 1: Workflow-stage configuration with safe delete (#471)

Spec: Phase 5 item 1 (`ROADMAP.md:309`) plus migration 013 and migration 019.

Verified implementation:

- `crates/storage-sqlite/src/migrations.rs:52-104` registers migrations
  012-020, including stage configuration (013), project note (014), journal
  (015), tasks (016), quick fields (017), timeline (018), and English seed
  rename (019).
- `crates/storage-sqlite/migrations/013_board_stage_configuration.sql:1-47`
  rebuilds `workflow_stage` with nullable `built_in_key`, preserving rows and
  references. Migration 019 renames only legacy seeded rows by stable
  `built_in_key` and stored legacy name, leaving custom stages and explicit
  renames alone (`crates/storage-sqlite/migrations/019_english_board_stage_names.sql:1-26`).
- Storage API: `list_workflow_stages`, `create_workflow_stage`,
  `rename_workflow_stage`, `reorder_workflow_stages`, and
  `delete_workflow_stage` in `crates/storage-sqlite/src/board.rs:239-478`.
  Delete rejects self-replacement, deleting the last stage, and deleting a
  referenced stage without a replacement; with a replacement it moves every
  referencing project and records one `stage_changed` event per moved project
  in the same transaction (`crates/storage-sqlite/src/board.rs:414-478`).
  Limits are 80-character names and at most 256 stages
  (`crates/storage-sqlite/src/board.rs:36-44`, `:299-327`, `:332-341`).
- Desktop commands and fixed diagnostics:
  `apps/desktop/src-tauri/src/foundation/board.rs:594-610` and `:781-835`;
  permission identifiers `allow-create-board-stage`,
  `allow-rename-board-stage`, `allow-reorder-board-stages`, and
  `allow-delete-board-stage` in
  `apps/desktop/src-tauri/permissions/board.toml` and
  `apps/desktop/src-tauri/capabilities/main.json`.
- Client settings UI: `apps/client/src/board/BoardSettings.tsx:356-420`
  handles confirm/cancel/delete with replacement selection, and
  `:526-570` disables deletion while a referenced stage has no replacement;
  `:588-674` maintains focus across reorder/rename/delete controls.
  `BoardSettings.test.tsx` covers add, rename, keyboard reorder, empty and
  referenced delete, conflict retention, focus restoration, long lanes, and
  axe checks (tests at `BoardSettings.test.tsx:17-339`).

Verification results: `cargo test -p fruitboard-storage --locked board::`
reported 21 passed, including `seeds_five_stable_stages_idempotently`
(`board.rs:1350`), `upgrades_v18_renaming_legacy_portuguese_seed_names`
(`board.rs:1436`), `custom_stage_add_rename_and_reorder_preserve_identity_and_unique_ranks`
(`board.rs:2133`), `delete_stage_without_replacement_is_rejected_and_with_replacement_moves_rows`
(`board.rs:2228`), `delete_rejects_removing_the_last_stage_and_default_falls_back_without_idea`
(`board.rs:2315`), and `create_rejects_beyond_the_max_stage_count`
(`board.rs:2357`). Desktop `foundation::board` reported 7 passed;
`pnpm --filter @fruitboard/client test` reported 48 files, 645 tests passed,
including `BoardSettings.test.tsx`; `node --test
tests/desktop-boundary.test.mjs` passed all 11 boundary checks, including
native command/permission alignment.

Gaps and deferred notes: `is_archived_stage` is stored but deliberately not
exposed or acted on yet (`apps/desktop/src-tauri/src/foundation/board.rs:138-144`).
The old #483 concern about Portuguese seeded names is resolved by migration
019 and its upgrade test; the board client also displays English labels for
untouched legacy seeds while preserving stored custom/renamed names
(`apps/client/src/board/contracts.ts:214-231`,
`BoardPage.test.tsx:41-76`).

### Item 2: Accessible Kanban drag-and-drop plus keyboard alternative (#474, #469)

Spec: Phase 5 item 2 (`ROADMAP.md:310`) and `docs/review/board-drag-drop/README.md`.

Verified implementation:

- Pointer drag state and drop validation are in
  `apps/client/src/board/BoardPage.tsx:747-821`; cards are draggable at
  `:1527-1533`, lanes handle drag/drop at `:1192-1205`, and the drop target
  shows the indicator and "Release to move here" status at `:1188-1200` and
  `:1225-1232`.
- Persistence goes through `moveProject` (`BoardPage.tsx:336-518`), which
  merges the single-card mutation reply and adjusts exact lane counts. The
  storage single-card lookup is covered by
  `board_single_card_lookup_returns_moved_card`
  (`crates/storage-sqlite/src/board.rs:1822`).
- Keyboard alternative: the "Advance to" next-stage button is at
  `BoardPage.tsx:1777-1790` with the `advance` path at `:603-611`; the
  move-anywhere stage select is inside the Edit project disclosure at
  `:1732-1759`; progress editing is at `:1836` onward. Focus restoration and
  rollback paths are exercised by the client tests named below.

Verification results: `pnpm --filter @fruitboard/client test` passed 48 files,
645 tests, including pointer drag-and-drop
(`BoardPage.test.tsx:840`, `:895`), move-anywhere
(`BoardPage.test.tsx:373`, `:405`), progress editing and rollback
(`BoardPage.test.tsx:491`, `:542`, `:570`), and keyboard/focus/error behavior
(`BoardPage.test.tsx:2036`, `:2068`, `:2106`). Storage suite included
`board_single_card_lookup_returns_moved_card` in the 21 `board::` passes;
desktop suite included board move/persistence tests in the 7
`foundation::board` passes.

Gaps and deferred notes: pointer/mouse HTML5 drag-and-drop only; touch drag is
deferred and the Advance button remains the narrow-layout path
(`docs/review/board-drag-drop/README.md:60-63`). The 2026-12-14 accessibility
audit records Board progress-save focus (A11Y-01,
`docs/review/a11y-audit-20261214.md:73-76`) and Board filter/no-match
announcement (A11Y-09, `docs/review/a11y-audit-20261214.md:314-338`) findings
for this slice; Gaps found #3 lists all Board-related audit findings and their
current merged-guide statuses. None is fixed by this docs-only checkpoint.

### Items 3-4: Quick fields (rating, priority, favorite, disposition, progress) and tags/combined filters (#472, #469)

Spec: Phase 5 items 3-4 (`ROADMAP.md:311-312`).

Verified implementation:

- Migration 017 adds `rating` (1-5 or null), `priority` (`none`/`low`/`medium`/`high`),
  `is_favorite` (0/1), and `disposition` (`normal`/`abandoned`/`deprecated`)
  to `project_board_state`, plus `tag` and `project_file_tag` tables and
  indexes (`crates/storage-sqlite/migrations/017_board_quick_fields.sql:1-63`).
- Storage: `set_project_fields` validates and atomically updates the four
  fields (`crates/storage-sqlite/src/board.rs:669-725`); per-field helpers are
  at `:727-769`; tag normalization and replacement with orphan cleanup are at
  `:185-201` and `:787-860`; Board reads return the quick fields and per-file
  tags (`:875-985`, with tags filled at `:944-948`). Bounds are 24 tags per
  file and 40 characters per tag (`board.rs:29-31`, `:784-800`).
- Desktop: `handle_set_board_fields` at
  `apps/desktop/src-tauri/src/foundation/board.rs:871-891` with tri-state
  rating clearing (`SetBoardFieldsRequest` at
  `apps/desktop/src-tauri/src/foundation/board.rs:69-80` and
  `deserialize_present_nullable` at `:86-91`);
  `handle_set_board_tags` at `:893-905`. Permissions
  `allow-set-board-fields` and `allow-set-board-tags` are present in
  `permissions/board.toml` and `capabilities/main.json`.
- Client controls: rating, priority, disposition, favorite, and tags are
  rendered and edited on each card in `BoardPage.tsx:1618-1727` (tag save
  validation at `:1501-1521`); progress editor is at `:1836` onward.
- Combined filtering and sorting: `BoardFilters` currently covers search,
  presence, stage, favorites, and tags (`apps/client/src/board/contracts.ts:162-168`);
  `applyBoardFilters` applies them together (`contracts.ts:867-895`), tag
  option collection is at `:897-910`, and sorting supports name, BPM,
  progress, and stage in both directions (`contracts.ts:912-953`).

Verification results: `cargo test -p fruitboard-storage --locked board::`
(21 passed) includes `board_quick_fields_validate_and_tags_replace_atomically`
(`board.rs:1930`) and
`upgrades_v12_to_latest_with_quick_field_defaults` (`board.rs:1575`);
`cargo test -p fruitboard-desktop --locked foundation::board` (7 passed)
includes `board_fields_and_tags_update_and_validate`; client suite (645 tests)
includes combined filter/sort contract tests (`BoardPage.test.tsx:145`,
`:185`) and the card quick-field/tag edit test (`BoardPage.test.tsx:959`);
`BoardPage.test.tsx:1028` covers stage/favorite/tag filtering plus tempo sort,
and `:1078` covers name/presence filtering.

Gaps and deferred notes: the shipped "combined filter/query model" is an AND
composition of search, presence, stage, favorite, and tag filters with four
sort keys; it does not filter by rating, priority, or disposition and has no
free-form query expression parser (`apps/client/src/board/contracts.ts:162-168`,
`:867-895`). Progress clearing is accepted by storage
(`set_project_progress` takes `Option<i64>`,
`crates/storage-sqlite/src/board.rs:535-604`) but the desktop command still
requires 0-100, so clearing progress from the UI is deferred
(`docs/review/activity-timeline/README.md:124-125`).

### Item 5: Persistent structured project note (#475)

Spec: Phase 5 item 5 (`ROADMAP.md:313`).

Verified implementation:

- Migration 014 creates STRICT `project_note` keyed by `project_file_id`
  with bounded title/body, derived `plain_text`, document version 1, and
  `updated_at_ms` (`crates/storage-sqlite/migrations/014_project_note.sql:1-28`).
- Storage: `get_project_note` returns an empty note for a known file with no
  row and `NotFound` for unknown files (`board.rs:1166-1192`);
  `set_project_note` trims the title, bounds/NUL-checks both fields, clears
  the row when both are blank, upserts `plain_text`, and preserves the row
  across rescans with file cascade (`board.rs:1204-1256`).
- Desktop commands: `handle_get_project_note` and `handle_set_project_note`
  at `apps/desktop/src-tauri/src/foundation/board.rs:837-869`, with fixed
  error mapping at `:637-647`; permissions `allow-get-project-note` and
  `allow-set-project-note` in `permissions/board.toml` and
  `capabilities/main.json`.
- Client UI: Project note toggle with `aria-expanded`/`aria-controls` at
  `BoardPage.tsx:1799-1814`; editor implementation begins at `:1940`.
  `BoardPage.test.tsx:1213` (load/save), `:1256` (create/clear), and
  `:1285` (load error retry and save-error draft retention) cover the states.
  Native adapter tests cover typed commands and local oversize rejection
  (`apps/client/src/board/native.test.ts:408`, `:439`).

Verification results: `cargo test -p fruitboard-storage --locked board::`
(21 passed) includes `project_note_roundtrips_survives_restart_and_rescan_then_clears`
(`board.rs:2392`), `project_note_rejects_unknown_file_oversize_and_nul_without_writing`
(`board.rs:2477`), and `project_note_cascades_when_the_file_row_is_removed`
(`board.rs:2542`); `cargo test -p fruitboard-desktop --locked
foundation::board` (7 passed) includes the note get/set/clear round-trip;
client suite passed 645 tests including the note component tests.

Gaps and deferred notes: plain-text document v1 only; no rich format, revision
history, conflict detection, or FTS search over `plain_text`; closing the
editor discards unsaved edits (`docs/review/project-note/README.md:97-106`);
keyed by `project_file_id` until the Phase 4 logical project exists
(`docs/review/project-note/README.md:99-100`).

### Item 6: Timestamped journal and revision behavior (#480)

Spec: Phase 5 item 6 (`ROADMAP.md:314`).

Verified implementation:

- Migration 015 creates STRICT `journal_entry` and
  `journal_entry_revision` with immutable `created_at_ms`, advancing
  `updated_at_ms`, distinct `occurred_at_ms`, and cascades
  (`crates/storage-sqlite/migrations/015_journal.sql:1-51`).
- Storage (`crates/storage-sqlite/src/journal.rs`): create inserts the entry
  and revision 1 in one transaction (`:143-191`); list orders by journal
  timestamp and entry ID with exact total, truncation flag, and 500-row read
  bound (`:196-221`, constants at `:22-31`); update appends the next revision
  and treats identical timestamp/body saves as a no-op (`:234-284`); history
  returns the entry and revisions oldest-first with a 500-revision read bound
  (`:288-315`). Unknown files/entries and bad input map to typed errors
  covered by tests.
- Desktop commands: `get_journal`, `create_journal_entry`,
  `update_journal_entry`, and `get_journal_history` at
  `apps/desktop/src-tauri/src/foundation/journal.rs:225-282`; fixed
  diagnostics are asserted at `journal.rs:493-534`; permissions are in
  `permissions/board.toml` and `capabilities/main.json`.
- Client UI: Journal toggle at `BoardPage.tsx:1815-1830`; panel at
  `:2096-2273`, add form at `:2188-2273`, entry/history items at
  `:2275-2474`. Component and
  adapter tests cover add/edit/history, date validation, load-error retry,
  typed commands, and not-found mapping (`BoardPage.test.tsx:1321`, `:1372`;
  `native.test.ts:461`, `:563`).

Verification results: `cargo test -p fruitboard-storage --locked journal::`
reported 5 passed, including
`journal_creates_lists_and_separates_occurred_from_created_time`
(`journal.rs:422`), `journal_update_appends_revisions_and_preserves_created_time`
(`journal.rs:486`), `journal_rejects_unknown_files_entries_and_invalid_input`
(`journal.rs:545`), `journal_survives_restart_and_rescan_then_cascades_with_the_file`
(`journal.rs:633`), and `upgrades_v12_to_latest_preserving_rows_and_enabling_journal`
(`journal.rs:697`). Desktop `foundation::journal` reported 2 passed; client
suite passed 645 tests.

Gaps and deferred notes: plain-text v1 only; no deletion, rich sections, FTS,
or base-revision conflict detection; list and history reads are capped at 500
rows with exact totals and no cursor pagination; keyed by `project_file_id`
until Phase 4 (`docs/review/journal/README.md:140-150`).

### Item 7: Ordered tasks/checklists and completion summary (#481)

Spec: Phase 5 item 7 (`ROADMAP.md:315`).

Verified implementation:

- Migration 016 creates STRICT `project_task` with title, notes, optional
  completion and due-date stamps, rank key, timestamps, cascade, and rank and
  completion indexes (`crates/storage-sqlite/migrations/016_project_tasks.sql:1-50`).
- Storage (`crates/storage-sqlite/src/tasks.rs`): constants at `:27-34`
  (title <= 200, notes <= 2000, at most 200 tasks per file); list + summary
  `:171-176`; append `:180-237`; edit with absent-vs-clear due date
  `:242-283`; completion toggle `:288-312`; delete `:316-322`; full-order
  reorder with rejection of mismatched/duplicate/unknown IDs `:328-372`.
  Summary counts total and completed tasks (`summarize` helper at `:122-131`,
  called from list at `:174` and reorder at `:369`).
- Desktop commands: six task handlers at
  `apps/desktop/src-tauri/src/foundation/tasks.rs:267-358`, fixed error
  mapping at `:219-241`, tri-state due-date request handling in the request
  type; permissions `allow-list-project-tasks`, `allow-add-project-task`,
  `allow-update-project-task`, `allow-set-task-completed`,
  `allow-delete-project-task`, and `allow-reorder-project-tasks` are present
  in `permissions/board.toml` and `capabilities/main.json`.
- Client UI: `ProjectTaskChecklist` at
  `apps/client/src/board/ProjectTaskChecklist.tsx:22` provides add/edit/
  complete/delete/reorder and completion summary with loading, error/retry,
  empty, notice, and draft-preserving error states (`:77-558`). The Board
  card toggle with `aria-controls`/`aria-expanded` is at
  `apps/client/src/board/BoardPage.tsx:2476` onward. Due-date UTC calendar
  day round-trip helpers are in `contracts.ts:601-627`.

Verification results: `cargo test -p fruitboard-storage --locked tasks::`
reported 6 passed: empty checklist/append (`tasks.rs:477`), completion
toggle/edit/summary (`tasks.rs:522`), reorder accept/reject (`tasks.rs:574`),
unknown/bounds/NUL rejection (`tasks.rs:641`), 200-task cap/rescan/cascade
(`tasks.rs:748`), and v12-to-latest upgrade (`tasks.rs:832`). Desktop
`foundation::tasks` reported 2 passed (round-trip plus rejection suite);
client suite passed 645 tests including task contract, due-date, add/toggle/
reorder/edit/delete, retry/draft, and open-checklist axe tests
(`BoardPage.test.tsx:1400-1612`).

Gaps and deferred notes: keyed by `project_file_id` until Phase 4; category
is deferred; plain text only with no attachments, revision history, conflict
detection, or FTS; device-local only; summary counts the whole checklist and
is not combined with Board filters or progress
(`docs/review/tasks/README.md:125-139`).

### Item 8: Semantic activity events and per-project timeline (#482)

Spec: Phase 5 item 8 (`ROADMAP.md:316`).

Verified implementation:

- Migration 018 creates STRICT `activity_event` with closed event types
  (`discovered`, `scan_missing`, `scan_restored`, `stage_changed`,
  `progress_changed`), actors, bounded versioned JSON payload, optional source
  entity, unique dedupe key, and per-project time index
  (`crates/storage-sqlite/migrations/018_activity_timeline.sql:1-39`).
- Storage (`crates/storage-sqlite/src/activity.rs`): event/actor types and
  closed vocabularies at `:31-84`; payload builders at `:136-164`; dedupe keys
  at `:181-196`; transactional insert with payload/reference validation and
  dedupe handling at `:217-290`; keyset-paginated newest-first timeline with
  exact total and 50-row page cap at `:332-393` (constant `:27`). Missing
  ledger during pre-018 upgrade tests deliberately skips history (`:227-234`).
- Emitters: `set_project_stage` records `stage_changed` only on change
  (`crates/storage-sqlite/src/board.rs:484-529`); `set_project_progress`
  records `progress_changed` only on change (`:535-604`); deleting a stage
  with a replacement records one `stage_changed` per moved project in the same
  transaction (`:446-474`); completed scan publications record
  `discovered`/`scan_restored`/`scan_missing` with dedupe keys
  (`crates/storage-sqlite/src/publication.rs:1359-1445`).
- Desktop command `get_project_timeline` is handled at
  `apps/desktop/src-tauri/src/foundation/activity.rs:208-218`; cursor parsing
  validates positive timestamps and IDs at `:129-143`; tampered payloads fail
  closed at `:145-195`; permission `allow-get-project-timeline` is present in
  `permissions/board.toml` and `capabilities/main.json`.
- Client: collapsible "Show history" section at
  `apps/client/src/board/TimelineSection.tsx:13-122` with
  `aria-expanded`/`aria-controls` at `:32-55`, loading/empty/error/retry
  states at `:67-77` and `:104`, cursor paging in
  `apps/client/src/board/usePagedTimeline.ts:17-102`, and card integration at
  `apps/client/src/board/BoardPage.tsx:1761-1766`. Contracts and descriptions
  are in `apps/client/src/board/timeline.ts:1-206`.

Verification results: `cargo test -p fruitboard-storage --locked activity::`
reported 7 passed: v12 upgrade with empty timeline (`activity.rs:491`),
board change-only emission (`:511`), scan discovered/missing/restored without
duplicates (`:585`), newest-first keyset pagination (`:648`), unknown/
malformed/cursor rejection (`:708`), pre-upgrade skip then post-upgrade
recording (`:793`), and file cascade (`:833`). Desktop `foundation::activity`
reported 2 passed; client suite passed 645 tests including
`timeline.test.ts` and `TimelineSection.test.tsx` (tests at
`timeline.test.ts:54-167`, `TimelineSection.test.tsx:55-129`).

Gaps and deferred notes: per-project timeline only, no global feed; events
cover only stage/progress changes and completed scan transitions, not note,
journal, task, or quick-field edits; progress clearing is still blocked by
the desktop 0-100 contract; unknown stage names fall back to stable IDs; rows
are keyed by `project_file_id` until Phase 4; sync/outbox classification is
deferred (`docs/review/activity-timeline/README.md:122-129`).

### Item 9: Backup/recovery and end-to-end workflow checkpoint (#483 and this refresh)

Spec: Phase 5 item 9 (`ROADMAP.md:317`). The #483 note is at
`docs/notes/phase-5/backup-recovery-checkpoint.md`; this section records what
is verified now on `fdc44fd`.

Verified implementation:

- `crates/storage-sqlite/src/lib.rs:187-203` writes backups to a private
  `*.pending.db`, validates integrity, and only then renames to
  `*.backup.db`; interrupted backups are never recovery candidates.
- `create_backup` is at `lib.rs:257-260`; `recover_to` is at `:262-302`: it
  requires a `.backup.db` name, validates integrity and non-zero schema,
  verifies the startup view is readable, requires an empty recovery
  destination, copies through a pending file, migrates older backups to the
  current schema, invalidates in-flight execution, and renames into place.
  The source database and backup are preserved.
- Native backup/recovery remains API-and-test level; `DEVELOPMENT.md:364-372`
  explicitly states there is no renderer recovery command yet and selecting/
  adopting the recovered location belongs to future native recovery UI
  (`crates/storage-sqlite/src/lib.rs:262-265`).
- End-to-end workflow across layers is covered by the storage suite,
  desktop command suite, client component/adapter suite, and repository
  desktop-boundary suite cited in the table above. This refresh did not rerun
  the #483 ad hoc temporary live database probe; the committed tests cover
  backup creation, corruption recovery without overwriting the original,
  invalid/incomplete/existing-destination rejection, hot-journal protection,
  migration pre-backup rollback, and recovery fencing.

Verification results: `cargo test -p fruitboard-storage --locked` reported 157
passed, 0 failed; `cargo test -p fruitboard-storage --locked backup` reported
10 passed, 0 failed; `cargo test -p fruitboard-storage --locked recovery`
reported 14 passed, 0 failed. Named backup/recovery tests read at
`crates/storage-sqlite/src/tests.rs` include
`future_upgrade_creates_a_restorable_pre_migration_backup` (`:641`),
`backup_recovers_committed_state_after_original_corruption_without_overwriting_it`
(`:824`), `recovery_fences_inflight_execution_before_publishing_the_destination`
(`:848`), `invalid_or_incomplete_backups_and_existing_destinations_are_preserved`
(`:904`), `recovery_rejects_an_existing_database_without_changing_files`
(`:1066`), orphan real journal/WAL/SHM rejections (`:1070-1083`),
`recovery_rejects_a_hot_journal_that_would_replace_library_with_home`
(`:1086`), `backup_failure_prevents_migration_from_touching_original_data`
(`:1142`), `rejects_a_hardlinked_backup_before_creating_the_recovery_destination`
(`:1258`), and `killed_migration_recovers_the_original_committed_database`
(`:1338`). Desktop suite reported 69 passed, 0 failed; client suite reported
645 passed; boundary tests reported 11 passed.

Gaps and deferred notes: no renderer recovery command/UI yet
(`DEVELOPMENT.md:368-372`); no installed-app backup/restore or interactive
restore-to-location exercise was performed in this refresh. These remain
deliberate deferrals unless the owner decides to require them for the Phase 5
gate.

## Gaps found

1. **Stale #483 checkpoint content.** The #483 note's "not on current main"
   list and untranslated-seed warning (`docs/notes/phase-5/backup-recovery-checkpoint.md:49-75`,
   `:121-131`) predate the merged #472/#475/#480/#481/#482 slices and
   migration 019 (#496). This refresh supersedes those status statements.
2. **No installed-app / interactive GUI evidence in this refresh.** All
   verification is automated storage, desktop-command, client component/
   adapter, and boundary evidence. Pointer drag was tested at the jsdom event
   level, not with a real mouse in the packaged app
   (`docs/review/board-drag-drop/README.md:41-43`, `:60-63`).
3. **Board-related accessibility findings and statuses.** The merged
   visual-unification guide tracks current statuses
   (`docs/review/visual-unification-guide/README.md:280-296`): A11Y-01 high,
   partial (`:280`); A11Y-03 open, includes #502 (`:282`); A11Y-08 partial
   (`:287`); A11Y-09 open (`:288`); A11Y-15 open, also Board (`:294`); A11Y-16
   coverage open (`:295`); and A11Y-17 open (`:296`). Board-specific scope:
   A11Y-01 progress-save focus
   (`docs/review/a11y-audit-20261214.md:73-76`); A11Y-03 BoardSettings
   working/notice/error paragraphs conditionally mounted instead of persistent
   (`apps/client/src/board/BoardSettings.tsx:709-726`), Board note and journal
   save announcements conditionally mounted
   (`apps/client/src/board/BoardPage.tsx:2056`, `:2258`), and the shared task
   checklist status/duplicate-summary concern
   (`apps/client/src/board/ProjectTaskChecklist.tsx:332-336`; audit
   `docs/review/a11y-audit-20261214.md:138-175`); A11Y-08 disabled Delete for
   the only stage not programmatically associated with its reason
   (`apps/client/src/board/BoardSettings.tsx:645-663`, `:674-678`;
   `docs/review/a11y-audit-20261214.md:284-312`); A11Y-09 Board filter/no-match
   announcements (`docs/review/a11y-audit-20261214.md:314-338`); A11Y-15 Board
   note/journal/task toggles and TimelineSection `aria-controls` reference
   absent panels while collapsed
   (`apps/client/src/board/BoardPage.tsx:1799-1830`, `:2490-2521`;
   `apps/client/src/board/TimelineSection.tsx:29-55`;
   `docs/review/a11y-audit-20261214.md:478-503`); A11Y-16 cross-view
   rendered-contrast automation gap, also covering the Board
   (`docs/review/a11y-audit-20261214.md:505-536`); and A11Y-17 stage deletion
   confirmation rendered as an unannounced plain paragraph with focus moved
   directly to the replacement select
   (`apps/client/src/board/BoardSettings.tsx:356-361`, `:527-565`;
   `docs/review/a11y-audit-20261214.md:538-568`). None is fixed by this
   docs-only checkpoint.
4. **Quick-field filter/query model is partial.** Combined filters cover
   search, presence, stage, favorite, and tags only; rating, priority, and
   disposition are editable but not filterable, and there is no free-form
   query parser (`apps/client/src/board/contracts.ts:162-168`, `:867-895`).
5. **Progress clearing is incomplete across layers.** Storage accepts a null
   progress clear (`crates/storage-sqlite/src/board.rs:535-604`) while the
   desktop contract requires 0-100 and UI clearing is deferred
   (`docs/review/activity-timeline/README.md:124-125`).
6. **Deliberate v1 limits remain.** Note/journal/task plain-text document v1
   limits and keying by `project_file_id` until Phase 4, task/revision/list
   bounds, timeline per-project-only scope and lack of quick-field/note/
   journal/task events, and no renderer backup/recovery UI
   (`docs/review/project-note/README.md:97-106`,
   `docs/review/journal/README.md:140-150`,
   `docs/review/tasks/README.md:125-139`,
   `docs/review/activity-timeline/README.md:122-129`,
   `DEVELOPMENT.md:364-372`).

## What remains for the Phase 5 gate

- Merge this docs-only refreshed checkpoint PR after required CI checks pass
  on its head; no product code changes are included.
- Owner review and acceptance of the Phase 5 checkpoint, including an explicit
  decision on whether the gaps above are accepted deferrals or blocking
  follow-up issues (most notably installed-app/interactive verification and
  the Board-related accessibility audit findings with current statuses in
  Gaps #3: A11Y-01, A11Y-03, A11Y-08, A11Y-09, A11Y-15, A11Y-16, and A11Y-17).
- No Phase 6 work should start before that owner acceptance, per the working
  agreement (`DEVELOPMENT.md:13-16`).

## Handoff notes

- Writable validation cache used sequentially: machine-local
  `fruitboard-validation-cache/current-validation` (absolute path recorded in
  the task handoff), sole owner for this window:
  `t3/refresh-phase5-checkpoint`.
- Disk capacity at preflight: `C:` 31.91 GiB free (30.41 GiB projected after
  the 1.5 GiB estimate); obsolete compiler intermediates were reclaimed before
  the run as described above, and the cache remains reusable for later
  validation. Debug dependencies were retained; `release` and incremental
  outputs plus three stale merged-branch worktree `target/` directories need
  rebuilding if used again.
- Test logs are outside the repository under the local temporary directory;
  the only repository change is this document. Install artifacts are the
  git-ignored `node_modules` created by the frozen install; retain or remove
  them according to normal worktree cache handling.
