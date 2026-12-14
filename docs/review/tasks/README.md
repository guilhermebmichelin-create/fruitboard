# Ordered tasks/checklists and completion summary — review note

Status: **Implemented slice; awaiting owner review (ROADMAP Phase 5 item 7)**

## What shipped

One ordered checklist per project file, edited from the Board, plus a
completion summary:

- Migration `016_project_tasks.sql` adds the STRICT `project_task` table:
  stable string `id`, `project_file_id` (foreign key to `project_file`,
  cascade on file deletion), required plain-text `title` (stored trimmed,
  1–200 characters), optional plain-text `notes` (at most 2000 characters),
  nullable `completed_at_ms` and `due_date_ms` stamps, dense per-project
  `rank_key`, and immutable `created_at_ms` plus `updated_at_ms`. Both text
  fields forbid NUL; stamps must be non-negative. Two indexes serve the
  rank-ordered read and the completion filter.
- Keying reuses the shipped `project_board_state` identity
  (`project_file_id`) because the Phase 4 logical `project` entity does not
  exist yet. All locations of the same file share one checklist, rescans
  publish the same file row and never write the task table, and deleting the
  file row cascades its tasks away.
- Storage API (`crates/storage-sqlite/src/tasks.rs`): `list_project_tasks`
  returns rank-ordered rows plus the summary (`total_count`,
  `completed_count`); `add_project_task` appends after the current maximum
  rank (at most 200 tasks per project); `update_project_task` edits
  title/notes/due date with a tri-state due date (absent keeps, null
  clears); `set_task_completed` stamps or clears completion;
  `delete_project_task` removes one row; `reorder_project_tasks` rewrites
  the whole project's dense ranks from the client's ordered IDs in one
  transaction. Unknown files/tasks are `NotFound`; bad values and
  mismatched reorder lists are `Conflict` without touching the table.
- Desktop commands on the existing Board surface: `list/add/update_project_task`,
  `set_task_completed`, `delete_project_task`, `reorder_project_tasks`
  (schema version 1, `deny_unknown_fields`, fixed diagnostics — unknown file
  is `not_found`/`unknown_board_project`, unknown task is
  `not_found`/`unknown_board_task`, oversize or malformed input including a
  bad reorder is `invalid_request`), permitted through `board.toml` and the
  `main` capability. The update command keeps absent-vs-null due dates
  distinct with an explicit tri-state deserializer.
- Client: each Board card has a keyboard-operable “Tasks” toggle button
  (`aria-expanded`/`aria-controls`) opening an inline checklist with the
  summary (“N of M done”), checkboxes, an add form (title, optional notes,
  optional due date), per-task edit forms, two-step delete, and Move up/down
  reorder buttons. The due-date field is interpreted as UTC midnight so it
  round-trips as the same calendar day. States covered: loading, load error
  with retry, added/saved/deleted/reordered notices, and add/save/move
  errors with the draft or order preserved. No new navigation was added.

`DATA_MODEL.md` documents the shipped subset in “Implemented ordered
project tasks” and in the `task` core-table entry.

## Migration numbering

Open PR #482 carries a conflicting file number 016 for the timeline
slice; this PR keeps `016_project_tasks.sql` and #482 resequences after
this lands, so this branch does not touch 013, 014, 015, or #482's files.
Migration 013 (`board_stage_configuration`) merged to `main` via #471,
014 (`project_note`) via #475, and 015 (`journal_entry`) via #480; this
branch was rebased onto current `main`, so the task migration lands as
the final ledger version **16** (16 entries total) with no SQL change
and no resequencing needed.

## Evidence

Local runs on this Windows shell (2026-12-14), re-verified after rebasing
onto current `main` (which merged the stage-configuration slice from
PR #471, the freshness fix from PR #479, the persistent project note from
PR #475, parser fuzz seeds from PR #487, detail wireframes from PR #485,
CodeQL bumps from PR #442, the a11y audit from PR #486, the backup/recovery
checkpoint from PR #483, the timestamped journal from PR #480, the
visual-design mapping from PR #484, the project-detail view from
PR #492, the responsive-states proposal from PR #489, round-3 parser
fuzz seeds from PR #491, and project artwork handling from PR #490; the rebase conflicts were adjacent additions — project-detail,
stage/note/journal/task permissions and diagnostics, the migration ledger,
`DATA_MODEL.md`, the boundary test, and the board client
adapter/fake/tests/UI — all kept side by side). The repo pins
Node 24.20.0 but this shell provides Node 26.4.0, so the toolchain-gated
`pnpm check` entry point cannot run here; every lane below it was run
individually and CI on the PR head remains the authoritative end-to-end
evidence. No installed-app or screenshot evidence was captured; the editor
is covered by component, keyboard (`user-event`), and axe tests through the
fake and native adapters.

- `cargo test -p fruitboard-storage --locked` — 134 passed, including task
  round-trip/order/summary, completion toggle, reorder accept/reject,
  bounds/NUL/unknown-file rejection, the 200-task cap, rescan survival
  across reopen, cascade on file delete, and the v12-to-latest upgrade
  (which now also traverses merged migrations 013, 014, and 015).
- `cargo test -p fruitboard-desktop --locked` — 61 passed, including the
  six task commands round-trip with fixed diagnostics and the
  unknown/malformed rejection suite.
- `cargo test -p fruitboard-desktop --features scan-console --locked --
tasks:: board:: project_note::` — 7 passed.
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings`,
  `cargo clippy -p fruitboard-desktop --all-targets --locked -- -D warnings`,
  and the `--features scan-console` desktop lane — all clean.
- `cargo fmt --all --check` — clean (run via the pinned toolchain path;
  `pnpm format:check` additionally passes its prettier half, while its
  `cargo fmt` half cannot resolve `cargo` on this shell's PATH).
- `pnpm --filter @fruitboard/client typecheck`, `lint`, `test`, `build` —
  passed (552 client tests, 43 files; production build green).
- `pnpm --recursive --if-present lint` and `typecheck` — passed.
- `pnpm privacy:check`, `pnpm lint:docs`, `pnpm lint:scripts` — passed.
- `node --test tests/*.test.mjs` — 225 passed, 1 skipped (platform),
  0 failed, including the desktop-boundary task command/permission checks.
- One full client run showed nine 5 s worker timeouts across untouched
  files (resource starvation under 40 parallel workers); a rerun with
  `--maxWorkers=4` passed all 538 tests, and the final prettier-formatted
  tree passed again the same way. An earlier `LibraryPage` pagination test
  flaked once the same way on the pre-rebase head; recorded here as
  environment flakes, not regressions.

Storage preflight note: capacity is tight on this machine (31.15 GiB free
on C: at handoff, no roomier volume available), so the read-only preflight
with a 3 GiB estimate reports below the 30 GiB reserve, and the warm
worktree `target/` cache reports pre-existing Cargo hardlink aliases
(uncertain, not certified isolated). No new cache was created and no
cleanup was performed (not authorized here). All remaining verification was
incremental in the already-warm cache, sequentially under this task, and
the multi-gigabyte installed packaging smoke was deliberately left to CI.
Handoff: warm cache is this worktree's `target/` (owned by this task for
its window); no separate validation cache was created.

## Known limitations and deferred work

- Keyed by `project_file_id`, not the future logical `project_id`; rekey
  when Phase 4 lands. Deleting the underlying file row deletes the
  checklist.
- Chosen v1 bounds, all documented above and in `DATA_MODEL.md`: title at
  most 200 characters (mirrors the note heading), notes at most 2000
  characters (the logical model is silent), at most 200 tasks per project
  (read/IPC bound). Category is deferred per the logical model; stable IDs
  keep it additive.
- Plain-text only: no markup, no file attachments, no revision history or
  conflict detection, and no FTS search over titles/notes yet.
- Device-local only; sync classification arrives with Phase 11.
- The summary counts the whole checklist; it is not filtered by the Board's
  search/presence filters and does not combine with progress percent.
- Journal (item 6), timeline/activity (item 8), backup/checkpoint (item 9),
  and parser/scan/Library/open-in-FL behavior are untouched.
