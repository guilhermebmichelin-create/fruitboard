# Persistent structured project note — review note

Status: **Implemented slice (v1 note plus Phase 5 notes slice 2 revision
history); awaiting owner review and merge (ROADMAP Phase 5 item 5)**

## What shipped

One persistent structured note per project file, edited from the Board with
a read-only history/preview/restore view in both the Board card editor and
Project Detail:

- Migration `014_project_note.sql` adds the STRICT `project_note` table:
  `project_file_id` primary key (foreign key to `project_file`, cascade on
  file deletion), `title` (heading, at most 200 characters), `body` (at most
  20,000 characters), derived `plain_text`, `document_version` fixed to 1,
  and `updated_at_ms`. Document v1 is plain text only, so the v1
  sanitization rule is bounded text without NUL; nothing is rendered as
  HTML or markup.
- Migration `026_project_note_revision.sql` adds the STRICT append-only
  `project_note_revision` table: stable ID, `project_file_id` (foreign key
  cascading with the file), monotonic `revision_number` unique per note,
  bounded `title`/`body`/derived `plain_text`, stored `document_version`,
  and `created_at_ms`. Every existing populated note is backfilled as
  revision 1 with its existing content, version, and `updated_at_ms`. Every
  revision is retained for the life of the owning file with no automatic
  age, count, or size pruning.
- Keying reuses the shipped `project_board_state` identity
  (`project_file_id`) because the Phase 4 logical `project` entity does not
  exist yet. All locations of the same file share one note, rescans publish
  the same file row and never write the note tables, and deleting the file
  row cascades the current note and every revision away.
- Storage API (`crates/storage-sqlite/src/board.rs`):
  - `get_project_note` returns the current note plus `revision_number` and
    `document_version`, or `NotFound` for an unknown file. A never-saved
    note has `revision_number` 0 and `updated_at_ms` null; a cleared note
    keeps its clear revision (`revision_number >= 1`, empty title/body,
    `updated_at_ms` set to the clear time).
  - `set_project_note` takes `base_revision`, checked against the latest
    stored revision in one IMMEDIATE transaction. A stale base rejects
    atomically with `StaleRevision`; an identical save appends nothing and
    returns the existing state; a changed save (including formatting-only
    body changes) appends the next full snapshot. A blank save after a
    populated note appends a cleared snapshot and deletes the current
    `project_note` row, removing the derived `plain_text` search projection
    while keeping history reachable from the empty editor.
  - `restore_project_note_revision` also checks `base_revision`, rejects an
    unknown snapshot with `RevisionNotFound`, appends the snapshot as a new
    revision, and is a no-op when the current content matches. Earlier
    snapshots are never rewritten, so a mistaken clear or restore stays
    recoverable. Restoring a v1 body preserves its text literally in v1 and
    stores the current `document_version`; the single conversion boundary
    for a future v2 document is marked in the storage restore path so a v1
    body can be restored as literal v2 text without touching old snapshots.
  - `get_project_note_history` pages newest-first with an exact
    `total_revisions`, `has_more`, and a `next_before_revision` cursor. The
    500-row limit is strictly a per-read page ceiling, never a cap on
    accessible history: following the cursor reaches every retained version,
    including versions older than the 500 most recent (covered by a restore
    test beyond the 500 most recent).
- Desktop commands on the existing Board surface: `get_project_note`,
  `set_project_note` (now carries `baseRevision`),
  `get_project_note_history`, and `restore_project_note_revision` (schema
  version 1, `deny_unknown_fields`, fixed diagnostics — unknown file is
  `not_found`/`unknown_board_project`, unknown snapshot is
  `not_found`/`unknown_project_note_revision`, stale base is
  `conflict`/`project_note_revision_conflict`, oversize or malformed input
  with invalid revisions or negative base is `invalid_request`), permitted
  through `board.toml` and the `main` capability. User note text never
  enters diagnostics, logs, or path-bearing payloads; a desktop test checks
  the recorded log events for leaked draft text.
- Client:
  - Each Board card has a keyboard-operable “Project note” toggle button
    (`aria-expanded`/`aria-controls`) opening an inline editor with heading
    and body fields. States covered: loading, load error with retry, saved,
    cleared (with clear revision and “last saved” UTC date), ordinary save
    error with draft retained, stale-draft conflict with the draft kept
    locally, latest saved version preview, and explicit “reload latest saved
    version” or “reapply my draft to latest” actions; nothing silently
    retries over newer work.
  - The note history toggle stays available from the empty cleared editor
    and never-saved editor. The dated, read-only history list shows revision
    number, UTC saved date, cleared/current markers, and exact shown/total
    counts; it pages older versions through “load older versions” with an
    error/retry state. Selecting a version shows a read-only preview and
    “restore as new revision”; a stale restore shows the latest saved version
    and lets the user explicitly reload or restore the chosen version onto
    the latest revision. Comparison view is intentionally deferred (NQ-8).
  - Project Detail's note read view distinguishes never-saved (“not set”)
    from a cleared note and exposes the same history/preview/restore panel.
  - Component tests use `user-event` keyboard interaction and axe checks
    across saved/cleared/history/stale-draft/conflict and Project Detail
    states.
- `DATA_MODEL.md` documents the migration, the new table, the folder/page and
  clear/restore semantics, and the desktop/client contract.
- Dots review comment 7801675028 on PR #563 was acknowledged in the PR
  thread (`gh pr comment`); the 500-row bound is worded everywhere as a
  per-read cap, not a cap on accessible history, and a test covers restoring
  a version beyond the 500 most recent.

## Migration numbering

The original note slice used file number **014** because PRs #471 and #472
both claimed 013; 014 landed after 013 as ledger version 14 with no SQL
change.

This revision-history slice is migration **026**. Live `gh` verification on
2026-12-17 found `origin/main` migrations `001`-`024` (024 is the maximum)
and no open PR holding a migration file at that moment; the parallel Phase 5
journal-deletion slice claims **025**. This PR therefore never touches 025
and stays additive after 024 (and stays after 025 if the sibling slice lands
first and this branch is rebased onto `main`).

## Evidence

Local runs on this Windows shell (2026-12-17). Rust used the primary
development cache (the primary checkout's `target/` directory), owned by this
task sequentially for the build window (no other Cargo process was running
before each heavyweight run; the cache was used in place, never cloned or
hardlinked). Starting free space on `C:` was 36.88 GiB (34.82 GiB after the
local client dependency install), above the 30 GiB reserve; the read-only
storage preflight reported the primary cache as unsafe/uncertain because it
contains pre-existing Cargo-internal hardlink aliases, so the cache was not
certified isolated and was reused sequentially under this task's ownership
instead. Raw test logs are kept outside Git in the task's retained evidence
directory.

- `cargo test -p fruitboard-storage --locked board::` — 26 passed, including
  note round-trip across reopen and rescan; revision numbering, identical-save
  no-op, formatting-only revision, clear/search-projection removal, recreate,
  restore, restore no-op, stale save/clear/restore atomicity, bounds/NUL/
  unknown-file rejection, cascade, backup/recovery, migration backfill from
  the v24 schema boundary, atomic rollback on injected storage failures,
  maximum-length v1 punctuation/line-break round-trip and restore without
  truncation, and paging plus restoring revision 1 beyond 500 newer
  revisions.
- `cargo test -p fruitboard-storage --locked` — 178 passed, including the
  every-supported-prior-schema upgrade loop.
- `cargo test -p fruitboard-desktop --locked` — 78 passed, including note
  command get/set/clear/history/restore round-trip, base-revision conflict
  envelopes and fixed diagnostics, pagination cursor, unknown-field and
  wrong-schema rejection, and a log-event check that note text never leaks.
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings`
  and `cargo clippy -p fruitboard-desktop --all-targets --locked -- -D
  warnings` — passed.
- `cargo fmt --all --check` and `pnpm format:check` — passed (Cargo on the
  task PATH).
- `pnpm --filter @fruitboard/client typecheck`, `lint`, `test`, `build` —
  passed (743 tests, 54 files; production build green). `pnpm --recursive
  --if-present lint` and `typecheck` — passed.
- `node --test tests/*.test.mjs` — 231 passed, 1 skipped (platform), 0
  failed, including all new note-history/restore permissions and command
  alignment checks in `tests/desktop-boundary.test.mjs`.
- `pnpm lint:docs`, `pnpm lint:scripts`, and `pnpm privacy:check` — passed.

Not run: `pnpm check` end to end. Its toolchain verifier requires the pinned
Node 24.20.0; this shell provides Node 26.4.0, so the client and script lanes
above were run individually with the unsupported-engine warning only (no
committed config change). CI on the PR head remains the authoritative
`pnpm check` evidence. No installed-app screenshot, WebView2/NVDA, or manual
qualification evidence was captured for this slice; the UI states are
covered by component, keyboard, focus/live-region, and axe tests through the
fake and native adapters.

## Known limitations and deferred work

- Keyed by `project_file_id`, not the future logical `project_id`; rekey
  when Phase 4 lands. Deleting the underlying file row deletes the note and
  all retained revisions.
- Plain-text v1 only: rich formatting/v2, the literal v1-to-v2 conversion
  implementation, FTS search over `plain_text`, and any cross-device sync
  remain deferred to their slices. History has no comparison view (deferred
  by NQ-8) and no delete/prune UI (revisions are retained indefinitely for
  the life of the file by NQ-7).
- Closing the Board editor discards unsaved draft edits; reopening reloads
  the saved note. A stale-draft conflict keeps the draft only while that
  editor remains open, with explicit reload/reapply choices. Saved stamps and
  history dates are UTC calendar days.
- Device-local only; sync classification arrives with Phase 12.
- Journal (item 6; parallel deletion slice), tasks/checklists (item 7), and
  timeline (item 8) are untouched, as are parser, scan, Library, and
  open-in-FL actions.
