# Persistent structured project note — review note

Status: **Implemented slice (v1 note, Phase 5 notes slice 2 revision history,
and slice 3 rich formatting); awaiting owner review and merge (ROADMAP Phase 5
item 5)**

## What shipped

One persistent structured note per project file, edited from the Board with
a formatting toolbar and safe preview plus a read-only history/preview/restore
view in both the Board card editor and Project Detail:

- Migration `014_project_note.sql` adds the STRICT `project_note` table:
  `project_file_id` primary key (foreign key to `project_file`, cascade on
  file deletion), `title` (heading, at most 200 characters), `body` (at most
  20,000 characters in v1), derived `plain_text`, `document_version` fixed to
  1, and `updated_at_ms`. Document v1 is plain text only, so the v1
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
- Migration `028_project_note_rich_format.sql` (NQ-1 through NQ-3) rebuilds
  both note tables to accept `document_version IN (1, 2)` and the v2 bounds:
  separate plain `title` at most 200 characters (unchanged), stored `body` at
  most 40,000 characters, derived `plain_text` at most 40,202 characters.
  Document v2 stores canonical Markdown-subset source text: paragraphs and
  line breaks, one heading level (a line prefix of `##` and a space), bold
  (`**...**`) and italic (`*...*`) on the same line without nesting, flat
  bulleted lists (a line prefix of `-` and a space) and flat numbered lists
  (ASCII digits, `.`, and a space at line start). Everything else is literal
  text: links,
  bare URLs, images, raw HTML, code, quotes, `#`/`###`, checklists, nested
  lists, underscores. Rendering maps parsed nodes to plain React headings,
  paragraphs, lists, `<strong>`, and `<em>`; it never creates an anchor,
  image, script, or HTML element. Backslash escapes resolve only before
  `\`, `*`, `#`, `-`, `.`, and ASCII digits. Existing populated v1 rows are
  escaped into literal v2 text (so a literal `##` or `*` stays visible), keep
  their `plain_text` and `updated_at_ms`, and gain one v2 upgrade revision
  (`note-revision-v2-upgrade:<project_file_id>`); every v1 snapshot stays
  untouched. Cleared and never-saved notes get no upgrade revision.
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
    revision, and is a no-op when the current content matches (including a
    legacy cleared v1 state). Earlier snapshots are never rewritten, so a
    mistaken clear or restore stays recoverable. A v1 snapshot restores as
    literal v2 text using the shared escape routine (the v1 snapshot itself
    stays untouched); a v2 snapshot restores verbatim.
  - `plain_text` is derived natively at write time by one version-aware
    routine: v2 removes block markers and resolves emphasis/escapes to
    visible text; v1 remains the body verbatim. Formatting-only changes
    append a revision while leaving the visible projection unchanged.
  - `get_project_note_history` pages newest-first with an exact
    `total_revisions`, `has_more`, and a `next_before_revision` cursor. The
    500-row limit is strictly a per-read page ceiling, never a cap on
    accessible history: following the cursor reaches every retained version,
    including versions older than the 500 most recent (covered by a restore
    test beyond the 500 most recent).
- Desktop commands on the existing Board surface: `get_project_note`,
  `set_project_note` (carries `baseRevision`; body bound 40,000 characters;
  returns `documentVersion` 1 or 2),
  `get_project_note_history`, and `restore_project_note_revision` (schema
  version 1, `deny_unknown_fields`, fixed diagnostics — unknown file is
  `not_found`/`unknown_board_project`, unknown snapshot is
  `not_found`/`unknown_project_note_revision`, stale base is
  `conflict`/`project_note_revision_conflict`, oversize or malformed input
  with invalid revisions or negative base is `invalid_request`), permitted
  through `board.toml` and the `main` capability. No new command or permission
  was added for slice 3. User note text never enters diagnostics, logs, or
  path-bearing payloads; a desktop test checks the recorded log events for
  leaked draft text.
- Client:
  - Each Board card has a keyboard-operable “Project note” toggle button
    (`aria-expanded`/`aria-controls`) opening an inline editor with heading
    and body fields. States covered: loading, load error with retry, saved,
    cleared (with clear revision and “last saved” UTC date), ordinary save
    error with draft retained, stale-draft conflict with the draft kept
    locally, latest saved version preview, and explicit “reload latest saved
    version” or “reapply my draft to latest” actions; nothing silently
    retries over newer work.
  - The slice 3 body editor adds a `role="toolbar"` with named heading, bold,
    italic, bullet list, and numbered list buttons; Ctrl/Cmd+B and Ctrl/Cmd+I
    shortcuts; focus and selection restoration to the textarea (including
    placeholders for empty selections); and a persistent polite status region
    (`aria-atomic`) that is mounted before actions change it. A persistent
    formatting hint is referenced by the textarea. A `preview` toggle
    (`aria-pressed`, `aria-controls` only while open) shows the same validated
    preview component over the current draft, with no raw HTML or active
    links/images.
  - The note history toggle stays available from the empty cleared editor
    and never-saved editor. The dated, read-only history list shows revision
    number, UTC saved date, cleared/current markers, and exact shown/total
    counts; it pages older versions through “load older versions” with an
    error/retry state. Selecting a version shows a read-only preview and
    “restore as new revision”; a stale restore shows the latest saved version
    and lets the user explicitly reload or restore the chosen version onto
    the latest revision. Comparison view is intentionally deferred (NQ-8).
    Revision previews render v2 formatting and keep v1 snapshots literal.
  - Project Detail's note read view distinguishes never-saved (“not set”)
    from a cleared note, renders the saved body through the shared preview
    component, and exposes the same history/preview/restore panel.
  - Component tests use `user-event` keyboard interaction and axe checks
    across saved/cleared/history/stale-draft/conflict, toolbar/preview, v1/v2
    rendering and Project Detail states.
- `DATA_MODEL.md` documents migration 028, the v2 subset/escape rules, the
  bounds, the literal v1 upgrade, and the desktop/client contract.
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

The rich-formatting slice is migration **028**. Live `gh` verification on
2026-12-17 found `origin/main` at `6b2ec12a` with migrations `001`-`026`
(slices 1 and 2 landed) and open PR #570 claiming **027** for plugin-inventory
storage. This PR therefore claims **028** and never touches 027 or any other
open PR's files. PR #570 has since landed as ledger version 27 (`b839827d`);
this branch was rebased so 028 follows 027 as ledger version 28 with no SQL
change. Its migration test fixture stops at 026 (`MIGRATIONS[..26]`) to build
the pre-slice-3 note state deterministically; opening with the full ledger
then applies the independent plugin-inventory migration 027 and note migration
028 together.

## Evidence

Local runs on this Windows shell (2026-12-17). Rust used the primary
development cache (the primary checkout's `target/` directory), owned by this
task sequentially for the build window (no other Cargo process was running
before each heavyweight run; the cache was used in place, never cloned or
hardlinked). The read-only storage preflight reported 37.51 GiB free on the
`C:` volume before dependency installation and the build, with 2 GiB estimated
additional output leaving 35.51 GiB (above the 30 GiB reserve). The cache
inspection reported pre-existing Cargo-internal hardlink aliases, so the cache
was not certified isolated and was reused sequentially under this task's
ownership instead. Raw test logs are kept outside Git in the task's retained
evidence directory; no evidence binaries were copied or hardlinked.

- `cargo test -p fruitboard-storage --locked board::` — 33 passed, including
  the slice 3 migration 026-to-028 conversion (populated note, title-only
  note, cleared note, v1 snapshot preservation, upgrade revision, cascade),
  injected-failure rollback of the actual migration transaction,
  maximum-length 20,000-character v1 punctuation/trigger migration and restore
  without truncation, v1 escape/visible-text shared vectors, v2 `plain_text`
  derivation and formatting-only revision append, v1 restore conversion with
  the snapshot untouched, legacy cleared v1 restore no-op, and the existing
  revision/clear/restore/stale/rollback/backup/cascade/bounds coverage.
- `cargo test -p fruitboard-storage --locked` — 208 passed (including the
  rebased plugin-inventory 027 tests), including the every-supported-prior-
  schema upgrade loop from v0 through the new latest schema (028) and
  migration rollback/backup recovery tests.
- `cargo test -p fruitboard-desktop --locked` — 80 passed, including note
  command get/set/clear/history/restore round-trip with `documentVersion` 2,
  base-revision conflict envelopes and fixed diagnostics, pagination cursor,
  unknown-field and wrong-schema rejection, the 40,001-character oversize
  rejection, and a log-event check that note text never leaks.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — passed
  (including storage and desktop).
- `cargo fmt --all --check` and `pnpm format:check` — passed (Cargo on the
  task PATH).
- `pnpm --filter @fruitboard/client typecheck`, `lint`, `test`, `build` —
  passed (772 tests, 57 files; production build green), including new
  `projectNoteFormat.test.ts`, `ProjectNotePreview.test.tsx`, `fake.test.ts`,
  toolbar/shortcut/focus/persistent-status/preview/axe coverage in
  `BoardPage.test.tsx`, v2/v1 rendering coverage in
  `ProjectDetailPage.test.tsx`, and updated `native.test.ts` contract vectors.
- `node --test tests/*.test.mjs` — 232 passed, 1 skipped (platform), 0
  failed (233 total), including all desktop boundary and policy checks.
- `pnpm lint:docs`, `pnpm lint:scripts`, and `pnpm privacy:check` — passed.

Not run: `pnpm check` end to end. Its toolchain verifier requires the pinned
Node 24.20.0; this shell provides Node 26.4.0, so the client and script lanes
above were run individually with the unsupported-engine warning only (no
committed config change). CI on the PR head remains the authoritative
`pnpm check` evidence. No installed-app screenshot, WebView2/NVDA, or manual
qualification evidence was captured for this slice; the UI states are
covered by component, keyboard, focus/live-region, and axe tests through the
fake and native adapters. No editor or parser dependency was added, so the
exact pins and lockfile are unchanged.

## Known limitations and deferred work

- Keyed by `project_file_id`, not the future logical `project_id`; rekey
  when Phase 4 lands. Deleting the underlying file row deletes the note and
  all retained revisions.
- Rich formatting applies only to the main project note body (NQ-2):
  journal entries and task text remain plain-text document v1. The v2 subset
  is deliberately small (paragraphs/line breaks, one `##` heading level,
  same-line bold/italic, flat bullet/numbered lists); links, URLs, images,
  HTML, code, quotes, nested lists, checklists, and additional heading levels
  stay literal text and are not active. No editor/parser dependency was
  added; the parser is a small local implementation mirrored in Rust and
  TypeScript, pinned by shared vectors. FTS search over `plain_text` shipped
  in [slice 4 / PR #594](https://github.com/guilhermebmichelin-create/fruitboard/pull/594)
  and indexes only the current note's title and visible body; revisions and
  journal entries are excluded. Additional formatting and any cross-device
  sync remain deferred to their owning slices. History has no comparison view
  (deferred by NQ-8) and no delete/prune UI (revisions are retained indefinitely
  for the life of the file by NQ-7).
- Closing the Board editor discards unsaved draft edits; reopening reloads
  the saved note. A stale-draft conflict keeps the draft only while that
  editor remains open, with explicit reload/reapply choices. Saved stamps and
  history dates are UTC calendar days.
- Device-local only; sync classification arrives with Phase 12.
- Journal (item 6; parallel deletion slice), tasks/checklists (item 7), and
  timeline (item 8) are untouched, as are parser, scan, Library, and
  open-in-FL actions.
