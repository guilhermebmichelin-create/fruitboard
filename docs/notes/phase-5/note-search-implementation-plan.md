# Project note search implementation plan

Status: **Implemented in [PR #594](https://github.com/guilhermebmichelin-create/fruitboard/pull/594), merged to `main`.** This closeout records the shipped note-search
slice; it does not record owner acceptance of the Phase 5 checkpoint. A
merge is not owner acceptance.

## Implementation closeout

Migration 030 creates the content-storing `project_note_fts` FTS5 index over
the current note's native-derived `plain_text` (title and visible body),
backfills current notes, and maintains the index plus
`project_note_search_revision` through insert, update, and delete triggers.
Revision history and journal entries are not indexed.

The shared Board and Library filter matches literal `unicode61` word tokens
against current notes, composes with existing filters, and runs within the
selected Active or Archive scope before counts and paging. Blank input clears
the filter; punctuation-only input produces no matches. Library search
cursors bind to the filter and current-note revision, so note changes make
older pages stale. Both views expose a labeled **Search notes** field.

Implementation evidence:

- `crates/storage-sqlite/migrations/030_project_note_fts.sql` defines the
  index, backfill, integrity check, and maintenance/revision triggers.
- `crates/storage-sqlite/src/board.rs::board_filter_predicate` builds the
  tokenized, bound search predicate; `crates/storage-sqlite/src/publication.rs`
  binds Library cursors to the filter and note-search revision.
- `DATA_MODEL.md` documents the shipped search scope and matching behavior.
- `crates/storage-sqlite/src/tests.rs::note_search_upgrade_backfills_only_current_notes_and_retries_atomically`
  covers migration/backfill, current-note-only matches, Active/Archive
  filtering, paging, stale cursors, index maintenance, and rollback/retry.
  Board and Library component tests cover their search fields, filter changes,
  scope changes, and refresh behavior.

The sections below preserve the original 2026-12-18 implementation plan and
decisions as historical design context. The closeout above describes what
landed.

## Starting boundary and decisions

Start implementation from fresh `origin/main` **after** the owner merges
[#591](https://github.com/guilhermebmichelin-create/fruitboard/pull/591).
Re-read the merged archive code and migration ledger first: this plan examined
main at `d18c6b04c2dd11f6f9476eed9c83d74bfab61225` and #591's diff at head
`7915c18bb70b61b7e6fc04f7ca7ade46f9b8418d`; #591 was still open. If its
merged behavior or ledger differs, reconcile this plan before coding. Reserve
030 only after checking the live ledger and other competing migrations.

Gui decided on 2026-12-18: use FTS5 over note title and visible text and
respect the active or archive view. This is the current main project note,
not revision history, journal entries, tasks, filenames, or a general project
search index. Keep the app UI in English, without emojis. The roadmap holds
Phase 5 acceptance for note improvements.

Main already has journal deletion (#567, migration 025), note revisions
(#566, 026), and rich formatting (#574, 028). The authoritative current row
is `project_note`, keyed by text `project_file_id`; its `plain_text` is the
native-derived title plus visible body, not raw Markdown. Clear deletes that
row, while `project_note_revision` keeps history. A formatting-only save can
change the source without changing `plain_text`; restores rewrite the current
row. The archive diff adds nullable `project_board_state.archived_at_ms`,
`ArchiveScope`, and an archive revision for Library cursors. Missing board
state and null archive time mean active; all locations sharing a project ID
share its archive state.

## Migration 030 and recovery

Add `crates/storage-sqlite/migrations/030_project_note_fts.sql` and append it
to the positional ledger in `crates/storage-sqlite/src/migrations.rs`. Use a
normal, content-storing FTS5 table, for example
`project_note_fts(plain_text, tokenize = 'unicode61')`, with `rowid` equal to
`project_note.rowid`. Index `plain_text` once: it already includes the title;
separate title indexing would duplicate terms. `project_note` is a rowid
table despite its text primary key. Join FTS rowid back to the current note
and then join its `project_file_id` to locations; never cast the text ID to an
integer or expose an FTS rowid as an identity. Verify bundled SQLite actually
has FTS5 in the supported builds and fail migration clearly if unavailable.

In the same migration transaction, create AFTER INSERT, AFTER UPDATE and
AFTER DELETE triggers on `project_note`. Insert `new.rowid, new.plain_text`;
on update delete `old.rowid` and insert the new row; on delete remove the old
row. This also handles a changed rowid and cascaded project deletion with
foreign keys enabled. Backfill with `INSERT INTO project_note_fts(rowid,
plain_text) SELECT rowid, plain_text FROM project_note`. Do not index revision
rows. Keep trigger and backfill work in the existing immediate migration
transaction, which records the SQL and schema version and checks integrity
before commit; its migration-time foreign keys are disabled, so do not rely
on migration-time cascades. Test FTS index consistency explicitly in addition
to the existing database and foreign-key checks.

For filtered Library paging, add a singleton note-search revision incremented
transactionally by the same current-note triggers. Bind the revision to a
cursor when a note filter is in use and reject an old cursor as stale after
a current-note insert, update or delete. Conservative invalidation for a
format-only change is acceptable. This prevents note edits between pages from
silently skipping or duplicating results; archive changes already invalidate
via #591's archive revision. Read the revision and page in the same read
transaction. The existing cursor/view binding must also reject a changed note
filter. Do not persist query text in diagnostics.

On a failed migration, the existing transaction rolls back schema, backfill,
ledger and version together; verify this with an injected failure and retry.
The migration framework makes a pre-upgrade backup and rejects newer schemas;
it has no supported in-place down migration. Recovery is to restore the
verified pre-030 backup using the existing recovery procedure, understanding
that changes made after that backup would be lost. Do not simply drop FTS or
edit `user_version`/the migration ledger to run an older application. For a
post-release correction, ship a forward migration; the derived index may be
recreated from current notes without modifying their content or history.

## Query, scope and desktop contract

Add a distinct optional `noteSearch` string to `BoardFilters`; `LibraryView`
already carries the shared Board filters. Retain the existing path/name
search and query grammar unchanged. Empty trimmed input means no note filter.
Treat input as literal words, not raw FTS syntax: bound length to 160 Unicode
characters, reject control characters, tokenize consistently with the chosen
FTS tokenizer, and quote/escape terms into a bound MATCH parameter. Match all
nonempty tokens, case-insensitively under `unicode61`; document its default
diacritic behavior and word-token matching. Punctuation-only input produces
no matches rather than a SQL syntax error or an unfiltered result. Add tests
for quotes, operators, punctuation, accents and non-ASCII; no string
interpolation of user text into SQL. An implementation may use an FTS5
tokenizer-backed helper to ensure token boundaries agree; do not approximate
Unicode tokenization with whitespace splitting. Return a safe invalid-request
error for invalid or excessive input.

Extend the shared `board_filter_predicate` with a correlated `EXISTS` from
`project_note` to `project_note_fts` by rowid and `fl.project_file_id` using
the bound MATCH expression. Apply it with the existing filters and #591's
archive predicate in the SQL read, before Board ranking and lane counts and
before Library sorting, LIMIT and pagination. AND combines note search with
the existing path search, tags, stage and other filters. Scope is always based
on the current `project_board_state`, not a stored FTS attribute: active
excludes archived matches; Archive excludes active matches; archive/restore
is reflected immediately without reindexing. Preserve existing location-based
results/counts, root restriction, presence, sorting and the Board per-lane
limit, including multiple locations for a single project ID. Never return
note contents, snippets or IDs outside the scoped result rows.

Use the existing version-1 `get_board` and `get_library_page` command envelopes
and their explicitly permitted main-window capabilities; extend their
validated filter request, native adapters and fake adapters. Do not add a
standalone global search command or grant a new broad capability. Maintain
`deny_unknown_fields`, default missing `noteSearch` to empty for existing
clients, and validate independently in native storage/desktop paths. Check
both command permission boundary tests and malformed envelope handling. Query
text and note content must never appear in logs, errors, or telemetry.

## UI behavior

Add a labeled `Search notes` input alongside existing filters on both Library
and Board. It composes with, and is visually distinct from, the existing
filename/path search; retain the Active/Archive toggle from #591. An empty
input clears this filter. Reuse existing debounce, request ordering, loading,
clear-filters, match count, empty and retry patterns; changes to the note
filter or scope restart Library from page one. Ignore stale asynchronous
responses, including responses arriving after a scope switch or archive/
restore. On save, clear or restore of a note, refresh affected filtered
results; handle stale cursors by restarting rather than mixing pages.

Keyboard labels, focus, a polite results announcement, narrow layouts, 200%
text and loading/error/empty states must be covered. The UI need not show
snippets or highlights. Keep search local and do not log entered text.

## Slices and concrete touch list

1. **Storage and migration:** `crates/storage-sqlite/migrations/030_project_note_fts.sql`,
   `src/migrations.rs`, `src/board.rs`, `src/publication.rs`, `src/lib.rs`
   if exports are needed, and migration/storage tests in `src/tests.rs` and
   `src/board.rs`. Deliver index, triggers, query, cursor invalidation and
   focused storage tests together; no user-facing claim before integration.
2. **Desktop contract:** `apps/desktop/src-tauri/src/foundation/board.rs`,
   `foundation/scan_console.rs` and `foundation/scan_console/tests.rs`;
   `src/lib.rs`, `permissions/board.toml`, `capabilities/main.json` and
   `tests/desktop-boundary.test.mjs` only as actually needed. Preserve existing
   command grants, update contract/security tests and validation.
3. **Client and documentation:** `apps/client/src/board/contracts.ts`,
   `native.ts`, `fake.ts`, `BoardPage.tsx` and corresponding tests;
   `apps/client/src/library/contracts.ts`, `native.ts`, `fake.ts`,
   `LibraryPage.tsx` and corresponding tests/accessibility tests; shared
   filter controls/styles or state modules identified after #591 merges.
   Update `DATA_MODEL.md` and relevant roadmap/checkpoint status to describe
   shipped behavior only after implementation. Include visual evidence for
   desktop and narrow layouts. Keep each PR coherent and independently
   reviewable, with storage first and UI last.

## Required verification for implementation

- Unit: title-only, visible formatted body, absent/raw markup, v1 and v2,
  Unicode and accents, token semantics, injection-like text, invalid input,
  no result, and combination with every existing filter. Verify no historical
  or journal text matches unless it is also in the current note.
- Lifecycle: insert, edit, formatting-only edit, clear, restore v1 and v2,
  failed/stale save, identical save, rollback, project deletion cascade,
  reopen and rescan. Check old terms disappear and no duplicate FTS rows
  remain; compare indexed rows to the current note table.
- Upgrade a populated **029** database, including active and archived
  projects, shared-ID locations, never-saved and cleared notes, revisions,
  Unicode and maximum-size notes. Verify the backup, backfill, unchanged
  contents/history/archive state, integrity, schema ledger, reopen and
  failed-upgrade atomicity/retry. Test an empty fresh database too.
- Archive leak regression: same search term in active and archived notes,
  plus no board-state row and multiple locations. Assert both scopes in Board
  counts/cards and every Library page, with matching rows beyond the first
  page and Board lane cap. Archive and restore during search; reject stale
  cursors after scope, archive revision, query or current-note changes. No
  opposite-scope IDs or counts may leak.
- Desktop and client: permission allowlists, malformed requests and safe
  errors; adapter round trips and fake parity; combined filters, pagination,
  rapid input/scope switches and stale responses; keyboard, announcements,
  loading, empty, error and responsive accessibility. Review screenshots.
- Run the normal required CI on each changed PR head and the applicable
  Windows pre-merge gate from `DEVELOPMENT.md`; unchanged main CI does not
  validate changed code. Before any local heavyweight build or fixture
  generation, coordinate one exclusive build window, name the owner and
  absolute reusable `CARGO_TARGET_DIR`, run the storage preflight with all
  four explicit paths and estimated output, and preserve 30 GiB on every
  relevant volume. Installed tests and qualification keep their own exclusive
  windows. Store evidence outside compiler caches, record provenance, and
  inventory obsolete intermediates before any authorized cleanup. Do not
  create a permanent cache per slice. If capacity fails, use suitable existing
  artifacts or another volume; report the concrete blocker without weakening
  required checks.

## Owner decisions

No further owner decision is required for the bounded behavior specified
above. Gui's merge authorization for #591 remains outstanding; do not start
the migration until it has actually merged. Any desired expansion to revision
history, journal, snippets, ranking, or cross-view search is a separate
product decision, not part of this slice.
