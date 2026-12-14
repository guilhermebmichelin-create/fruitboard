# Phase 5 item 9 — Backup/recovery and end-to-end workflow checkpoint

Scope authority: `ROADMAP.md` Phase 5 issue list (item 9) and this note.
Checked against `main` at `ff1e552`
(`feat(board): add workflow-stage configuration with safe delete (#471)`).
The branch was rebased onto `main` at `1c867c6` before merge; the workflow
evidence below was gathered on `ff1e552`, and the two notes about the
project-note merge record what changed on `main` afterwards.
Branch: `t3/phase-5-backup-recovery`.

## 1. Workflow verification on current main

Each workflow below was exercised through the repository's own checks
(Rust storage tests, desktop command tests where runnable, client Vitest
suite). A full interactive run of the packaged desktop app was not possible
in this environment (no signed installer run; the smoke harness needs an
exclusive Windows host lock and network WebView2 provisioning), so
"verified" below means verified through the committed automated layers plus
one live backup/restore probe. Gaps are stated, not implied.

### Workflows present on main and verified

- Scan/import (roots, durable execution, atomic publication, Library reads).
  Covered by `cargo test -p fruitboard-storage --locked`: 118 passed,
  0 failed. Includes scan session/lease/staging/publication matrices,
  missing/restored alias handling, bounded/cursored Library paging, and
  migration upgrade paths.
- Stage configuration with safe delete (create, rename, reorder, delete with
  replacement, last-stage protection, in-use rejection without replacement).
  Covered by the storage `board::tests` module (13 tests, all passing) and
  the client `BoardSettings` suite.
- Per-card stage move and progress editing (move-anywhere forward/backward,
  progress 0-100 with rollback on typed errors).
  Covered by storage board tests and client `BoardPage` tests.
- Bounded read and freshness (per-lane card cap of 100 with exact totals,
  `truncated` flag, `generatedAt` vs last-successful-scan staleness line,
  refresh-after-scan path). Covered by storage bounded-read tests and client
  freshness tests.
- Drag-and-drop with keyboard alternative (HTML5 column drop targets plus the
  per-card move menu and Advance button; focus restoration and live-region
  announcements). Covered by client `BoardPage` drag tests. Pointer-level
  dragging was exercised at the jsdom/event level, not with a real mouse in
  the packaged app.
- Open in FL Studio / open containing folder (identity-fenced resolution,
  fingerprint mismatch as conflict, missing file as typed not-found, no
  launch on malformed requests). Covered by desktop `open_actions` tests
  (see section 4 for run status on this machine).

### Workflows listed in the task brief that are NOT on current main

These have no storage tables, no IPC commands, and no client UI on `main`
(`ff1e552`); the migration chain ended at
`013_board_stage_configuration` at that point
(`014_project_note` has since merged as #475).
and the only board tables are `workflow_stage` / `project_board_state`.
Each exists only as an unmerged sibling branch forked from older `main`:

- Quick fields (rating, priority, favorite, disposition) plus sort/filter —
  only on `t3/board-quick-fields-sort-filter` (`e3aa437`). On `main` the only
  per-card fields are stage, progress, and read-only display scalars
  (BPM, FL Studio time).
- Persistent structured project note — merged to `main` as #475 (`1c867c6`)
  after this checkpoint's evidence was gathered; it was not exercised here
  and its verification belongs to its own review.
- Timestamped journal with revisions — only on
  `t3/timestamped-journal-revisions` (`7c319da`).
- Ordered tasks/checklists with completion summary — only on
  `t3/ordered-project-checklists` (`9291124`).
- Semantic activity events and per-project timeline — only on
  `t3/semantic-activity-timeline` (`d00a170`).

They could not be verified end to end on `main` because they are not
implemented there. Merging or reviewing those branches is out of scope for
this checkpoint; no new tables, commands, or UI were added here, and no
storage migration was added (migration numbering is contested).

## 2. Backup and restore verification (real project data)

Method: a temporary example probe (run, logged, then deleted — not shipped)
drove the real `Database` API through one full cycle with board state
attached to the project:

1. Opened a fresh application-data directory, added a scan root, ran a full
   scan session (enqueue, lease, stage, publish) for one project file.
2. Set the card to stage `ws_mix` with progress 40.
3. Called `create_backup`: produced a `*.backup.db` file; no `*.pending.db`
   left behind (interrupted backups are never publishable candidates).
4. Mutated the original after the backup (moved the card to `ws_finished`)
   to prove point-in-time behavior.
5. Called `Database::recover_to` into a fresh location.

Outcome (full log in retained evidence):

- `backup_path=.../storage/backups/*.backup.db`, `pending_absent=true`.
- `restore_into_live_location_rejected=true`: restoring into the live
  application-data directory is refused. The API has replace-into-fresh or
  fail semantics; it never merges into, and never duplicates inside, the
  live database.
- Restored database: `restored_total_projects=1`, `restored_entries=1`,
  same `project_file_id`, `restored_stage=ws_mix`,
  `restored_progress=Some(40)` — the backup instant, not the later
  `ws_finished` mutation. Exactly one row: no second copy was created.
- Original database preserved with its later state
  (`original_stage_after_restore=ws_finished`); the backup file stayed valid
  after the restore (`backup_still_readable_after_restore=true`).

So the restore is not a duplicate of the backup: it is a
replace-into-empty-location copy that carries the backup's committed state,
while the source database and backup artifact are left untouched.

## 3. Fixes made

- English-only UI copy: the Board empty state read "New projects start in
  ideia …". Changed to "idea" (`apps/client/src/board/BoardPage.tsx`).
  Related code comments naming the fallback lane were updated the same way
  (`apps/client/src/board/contracts.ts`,
  `apps/desktop/src-tauri/src/foundation/board.rs`,
  `crates/storage-sqlite/src/board.rs`). No behavior, schema, or visual
  change.

## 4. Known issue flagged, not fixed (needs a migration)

The five seeded workflow stages are stored with Portuguese names
(`ideia`, `esboco`, `arranjo`, `mix`, `finalizada`) in migrations
`012_board_workflow.sql` and `013_board_stage_configuration.sql`, and the
committed tests assert those values. Renaming seeded rows requires a new
storage migration, which is explicitly out of scope for this task, so the
seed data was left untouched. A follow-up migration (with a contested-number
assignment) should rename the seeds to the English product labels and update
the asserting tests; until then the English-only rule holds for UI copy and
comments but not for the seeded database rows.

## 5. Local check evidence

- Preflight: `node scripts/preflight-build-storage.mjs` with source, build,
  a dedicated sequential validation cache (owner
  `t3/phase-5-backup-recovery`), a retained-evidence directory, and 2 GiB
  estimated output reports the C: volume at 29.03 GiB free against the
  30 GiB reserve — already below reserve before any build, with no larger
  suitable local volume (G: is 4.8 GiB free). The checks below ran anyway
  under the task's explicit instruction, reusing one sequential validation
  cache; no concurrent build shared it.
- `cargo test -p fruitboard-storage --locked`: 118 passed, 0 failed
  (includes board, migration, backup/recovery, and publication suites).
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings`:
  clean, no warnings.
- `cargo fmt --all --check`: clean.
- Client suite (`pnpm --filter @fruitboard/client test`): 41 files,
  521 tests passed, 0 failed. Note: the pinned toolchain gate
  (`Node 24.20.0`) cannot pass on this machine (installed `v26.4.0`), so
  `pnpm check`'s toolchain verification step was not green locally; the
  Vitest run itself is unaffected.
- Desktop crate tests (`cargo test -p fruitboard-desktop --features
  scan-console --locked`): 133 passed, 0 failed, including the `board`
  command CRUD/reorder/safe-delete tests and the full `open_actions`
  identity-fence matrix.
  The full `pnpm check` gate and the Windows installer smoke were not run
  locally (toolchain mismatch above, plus the smoke needs its exclusive host
  lock and installer provisioning); CI remains the authority for those.
