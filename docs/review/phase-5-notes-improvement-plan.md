# Phase 5 notes and journal improvement plan

Status: **Draft plan for owner review and decisions. Docs-only; no product code,
migration, or existing-doc rewrite is included.**

Date: 2026-12-16.

## Scope and authority

On 2026-12-16 the owner decided in a voice call that Phase 5 is **not accepted
as-is** because the project notes feel incomplete. Four capabilities are pulled
into scope now:

1. rich formatting in notes (currently plain-text document v1 only);
2. full-text search inside notes;
3. revision/version history for notes;
4. journal entry deletion (currently no delete path).

Tasks/checklists, the semantic activity timeline, quick fields, and
drag-and-drop were not objected to. This plan keeps those slices unchanged.

This document is a plan only. It does not implement code, add a storage
migration, change dependencies, or rewrite existing review notes and open
question wording. Existing documents remain the record of what shipped:

- `docs/review/phase5-checkpoint-refresh-20261215.md` (Phase 5 verification
  checkpoint and known gaps);
- `docs/review/project-note/README.md` (project note v1 limits, lines 97-106);
- `docs/review/journal/README.md` (journal v1 limits, lines 140-150);
- `docs/review/owner-open-questions-20261215.md` (RM-10 and LP-3 through LP-9);
- `DATA_MODEL.md` (`project_note`, `journal_entry`,
  `journal_entry_revision`, `activity_event`, index/query plan, and the
  deferred rich-note format requirement at lines 1100-1112).

The verified baseline for this plan is `origin/main` at
`d62ef5aa0316c79c2dbe03bc6ddb2a78586a0130` (`fix(client): polish project
detail rail and readings (#534)`, 2026-12-16).

### Settled owner decisions

- **LP-5 journal deletion (2026-12-16, 09:52 BRT voice call):** Gui decided
  that journal entries CAN be deleted. Revision history is kept for the user,
  and the user can also choose to delete from the history. This settles the
  deletable-versus-editable-only part of LP-5; NQ-10 below remains open only
  for the retention/backup part and its confirmation-copy implications.

### What exists on the baseline

| Area | Shipped state |
| --- | --- |
| Project note storage | `crates/storage-sqlite/migrations/014_project_note.sql`: STRICT `project_note` keyed by `project_file_id`, `title` (at most 200 chars), `body` (at most 20,000 chars), derived `plain_text` (at most 20,202 chars), `document_version` constrained to `1`, `updated_at_ms`. |
| Project note behavior | `crates/storage-sqlite/src/board.rs:1199-1289`: `get_project_note` / `set_project_note`; a blank title and body deletes the row; there is no note history, conflict check, or rich document format. |
| Project note UI | `apps/client/src/board/BoardPage.tsx` renders a plain heading input and body textarea in an inline Board card editor; `apps/client/src/project-detail/ProjectDetailPage.tsx:1297-1331` renders the saved title/body as text (read-only). |
| Journal storage | `crates/storage-sqlite/migrations/015_journal.sql`: STRICT `journal_entry` and `journal_entry_revision`; each entry has `occurred_at_ms`, plain-text `body`, derived `plain_text`, `document_version = 1`, `created_at_ms`, `updated_at_ms`; each edit appends a full revision snapshot. |
| Journal behavior | `crates/storage-sqlite/src/journal.rs`: create inserts revision 1 in one transaction; update appends the next revision and no-ops identical content; list/history are bounded at 500 rows with exact totals; there is no delete function or command. |
| Journal UI | Board card inline panel supports add, edit, and on-demand history; Project Detail merges journal excerpts with activity events in its Timeline section (`apps/client/src/project-detail/projectDetail.ts`). |
| Search | `plain_text` exists on both tables but no FTS table, index, query API, or note-search UI exists. Board search remains client-side over bounded card fields. |
| Activity timeline | `crates/storage-sqlite/src/activity.rs` records only `discovered`, `scan_missing`, `scan_restored`, `stage_changed`, and `progress_changed` events. Notes, journal entries, and tasks emit no activity events. |

## 1. Rich formatting in project notes

### Current formatting constraints

The v1 note model stores a separate heading (`title`) and body (`body`) as
plain text. The client never renders markup or HTML, and the derived
`plain_text` column is rebuilt on every save. `DATA_MODEL.md` defers the exact
rich-note document format and requires any adopted format to support
deterministic sanitization and conflict copies.

### Formatting options (owner decision required)

These options are alternatives for the owner to choose; the plan does not pick
one. All three keep content bounded, forbid raw HTML/inline scripts, and derive
`plain_text` natively from the stored document so search never trusts a
client-supplied plain-text projection.

#### Option F1: Markdown subset stored as canonical source text

- Store a documented Markdown subset in the existing text document (for
  example headings, bold, italic, bullet/numbered lists, blockquote, inline
  code, and links with an allowed URL-scheme policy). Raw HTML is rejected or
  escaped and never rendered as HTML.
- Editing can be a plain textarea with optional toolbar/help and a safe preview
  or read view; rendering maps the parsed subset to React elements (no
  `dangerouslySetInnerHTML`). Existing `plain_text` is derived by the same
  native parser/subset stripper.
- Trade-offs: lightweight, human-readable, portable, easy to copy/paste and
  diff; works with the existing keyboard-friendly textarea model. Users may
  see syntax while editing unless a toolbar/preview affordance is added; adding
  a parser/renderer dependency needs the usual lockfile and advisory review;
  Markdown edge cases (escaping, mixed lists, links) must be pinned by tests.
- Migration of existing notes: copy each v1 plain-text body into a v2 document
  as literal text (escape Markdown metacharacters or wrap as a single literal
  text block) so characters that happen to look like `*` or `#` do not change
  meaning. This requires rebuilding `project_note` to relax the
  `document_version = 1` check.

#### Option F2: Structured rich-text document stored as canonical JSON

- Store a versioned JSON document (for example a small block/inline AST with
  paragraph, heading, list, bold, italic, code, and link nodes) validated
  against a closed schema and bounded in nodes/bytes. `plain_text` is extracted
  from text nodes; the client renders the AST directly to React elements.
- Editing uses a WYSIWYG rich-text control (a supported editor library or a
  carefully bounded `contenteditable` implementation) with a toolbar. No HTML
  string is stored or rendered.
- Trade-offs: most approachable "document-like" editing and no visible syntax;
  deterministic validation/sanitization and plain-text extraction are
  straightforward over a closed AST. It adds a rich-text editor dependency,
  larger client bundle, keyboard/screen-reader/IME complexity, and a JSON
  format that is less human-readable in copy/paste and harder to merge in
  future sync conflict copies. Existing text migrates into paragraph/text nodes
  losslessly (preserving line breaks) and needs a schema/version contract.
- Migration of existing notes: create one v2 paragraph/text document per
  existing note with the exact original characters and line breaks; no
  accidental formatting interpretation. Requires the same `project_note`
  rebuild for `document_version`.

#### Option F3: Rich-text WYSIWYG surface that serializes to canonical Markdown

- Store canonical Markdown text (same storage and `plain_text` derivation as
  F1), but edit through a rich toolbar and in-place formatting rather than
  showing raw markup; paste is normalized through the editor schema.
- Trade-offs: combines F1's portable storage with F2's approachable editing.
  It carries both a parser/renderer and an editor dependency and the highest
  round-trip fidelity risk (formatting lost or normalized on save, pasted
  content edge cases, accessibility of the editor). It is the largest
  implementation/test surface of the three options.
- Migration of existing notes: same literal-preserving v2 conversion as F1.

### Shared storage and migration work for any formatting choice

- Bump the note format to `document_version = 2` (or the chosen version) and
  retain read compatibility for version 1 rows. Because migration 014 puts
  `CHECK (document_version = 1)` on `project_note`, a version-2 write requires
  a forward table-rebuild migration (create new table, copy rows, validate,
  swap inside the migration transaction, relying on the existing automatic
  pre-migration backup). The migration must preserve `project_file_id` keys,
  cascade behavior, and existing `updated_at_ms` values.
- Keep the current heading/body shape (`title` plus body) unless the owner
  chooses to fold the title into the formatted document; keeping `title`
  separate minimizes product change and preserves existing bounds. Bounds for
  the v2 body must be re-stated in chars/bytes and enforced in SQL, storage,
  desktop command, and client adapter. `plain_text` remains bounded and
  derived by one native version-aware routine; the client never writes
  `plain_text`.
- Sanitization/serialization must be deterministic so future conflict copies
  and revision hashes are stable. State the exact allowed node/mark set and
  URL policy in `DATA_MODEL.md` and the implementation review note when chosen.
- Rendering surfaces: Board card editor and Project Detail read view must
  render the same document. Rendering is React-element based from validated
  nodes; no stored HTML, script, event handler, or remote image fetch comes
  from note content. Links (if allowed) need an explicit safe-open policy and
  accessible labeling.
- Accessible editing: toolbar buttons need names, keyboard shortcuts, focus
  preservation, and status announcements that do not depend on conditionally
  mounted live regions. Existing a11y findings for note/journal panels
  (A11Y-03, A11Y-15) should not be expanded by the new controls.
- Existing notes remain readable before any migration; after migration they
  must render with the same visible text and line breaks as v1. Revision
  history, if shipped before formatting, should record the formatting upgrade
  as a new revision rather than rewriting old rows.

## 2. Full-text search inside notes

### Current search constraints and existing direction

`project_note.plain_text` and `journal_entry.plain_text` are already populated
at write time, but nothing indexes or queries them. Board search is
client-side over card names/folders only. `DATA_MODEL.md:1061-1066` states the
long-term direction: use SQLite FTS5 for a materialized `project_search`
document updated in the same application transaction as source changes, with
advanced query syntax parsed into a typed query AST rather than interpolated
SQL.

The bundled SQLite build uses `libsqlite3-sys` 0.41.0 with `rusqlite` 0.44.0;
the cached crate's bundled build enables `SQLITE_ENABLE_FTS5`. This must be
confirmed by a storage-level test/probe in the implementation PR (the runtime
probe currently only verifies the SQLite version floor), and the index must
stay rebuildable from source tables.

### Search approach options

#### Option S1: Bounded scan over `plain_text` (`instr`/`LIKE`) with no index

- No new table or migration. Query each note's `plain_text` with bounded
  SQL, return a capped result set, and compute excerpts in Rust.
- Trade-offs: exact substring matching, always consistent, trivial to ship.
  Cost grows linearly with total note text on every query and can block the
  single native database writer/connection during typing; leading-wildcard
  `LIKE` cannot use an index. For rough scale: 1,000 notes at the 20,000-char
  v1 maximum is about 20 million characters before title overhead (roughly
  20-80 MB depending on content encoding), and 10,000 notes is about ten times
  that; scanning that corpus per keystroke is not a good fit for a UI that
  searches as the user types. Acceptable only as a small first step or
  fallback for very short queries if profiling supports it.

#### Option S2: Dedicated FTS5 index over note plain text

- Add an FTS5 virtual table for project notes (for example an external-content
  table over `project_note`'s rowid/`plain_text`, or a contentless index with
  a join back to the note row for snippets), populated in the same transaction
  as note create/update/clear/delete. Backfill existing `plain_text` in the
  migration or a checked rebuild step.
- Query through a typed parser: tokenize the user query into bounded terms,
  quote/escape FTS syntax, apply prefix matching as chosen, rank with
  `bm25` or a simpler stable order, and return bounded results with file ID,
  title, and safe snippet/highlight ranges (constructed as text spans/offsets,
  never raw HTML). Unknown or empty queries return bounded empty results
  rather than matching everything.
- Trade-offs: lookup cost scales with matching terms rather than the whole
  corpus; index adds disk space and a small write cost per note save, and must
  be kept transactionally consistent with the note row. FTS5 tokenization
  affects behavior: `unicode61` handles words/prefixes and diacritics options
  but not arbitrary mid-word substrings; the `trigram` tokenizer supports
  substring matching for three or more characters at the cost of a much larger
  index and different short-query handling. The tokenizer/query semantics are
  an owner-visible behavior choice (see owner questions).

#### Option S3: Unified `project_search` FTS5 document now

- Build the `DATA_MODEL.md` project-level search document covering note title
  and text plus journal entries, tasks, tags, project/file names, and later
  metadata/release fields, with one row per project/file and source-aware
  updates. This is the eventual cross-feature target, but it depends on the
  logical project spine/Phase 8 release fields and on deciding which surfaces
  expose global search; building it before the note scope is settled risks
  schema/ranking churn. A note-only table (S2) can be shaped so it later folds
  into or is superseded by `project_search` without changing stored note data.

### Performance and consistency notes

- Index updates must happen in the same transaction as `set_project_note`
  (including blank/clear and future soft-delete/restore paths); add invariant
  tests that force an index/table mismatch and verify rebuild/repair.
- Keep search reads bounded (result limit and snippet length) and return
  exact totals only when cheap; do not load all matching note bodies into the
  renderer. Query tokens/limits are fixed-size and validated in native code;
  no SQL or raw FTS syntax crosses IPC.
- Backfill/rebuild cost is a one-time migration cost proportional to stored
  note text; measure it and the index size on synthetic corpora (for example
  1,000 and 10,000 notes, including Unicode and maximum-length bodies) before
  choosing S2 parameters. Record query latency and write overhead in the
  implementation review note; these rough numbers are planning estimates, not
  measurements.
- The index is derived, device-local data: it is not synced and can be dropped
  and rebuilt; sync/outbox classification remains Phase 11 work.

## 3. Revision and version history for project notes

### Current note-history constraints

`set_project_note` replaces the single `project_note` row and advances
`updated_at_ms`; there is no revision table, no history read, and no conflict
check. Saving blank title and body deletes the row. Journal entries already
have an append-only revision pattern in migration 015 (`journal_entry_revision`
stores a full snapshot per edit; identical saves append nothing; history reads
are bounded at 500 with exact totals), which provides a local precedent and
UI convention for note history.

### Storage design options

#### Option R1: Append-only `project_note_revision` table with full snapshots (recommended baseline for evaluation, not an owner decision)

- One immutable row per content-changing save: stable revision ID, note key
  (`project_file_id` or the future `project_id`), monotonic per-note
  `revision_number`, `title`, `body`/document payload, `document_version`,
  derived `plain_text` (or derived on read from the snapshot), and
  `created_at_ms` (save time). The current `project_note` row remains the
  latest state and must match the highest revision; deleting the underlying
  file row cascades history.
- Saves compare the new title/body/document with current state; identical
  saves append nothing and return the existing state. Restoring an old version
  appends a new revision (history is never rewritten) unless the owner chooses
  destructive restore. Reads are bounded (for example newest-first pages with
  a 500-row ceiling mirroring the journal) and exact total/truncation flags.
  Backfill the current note as revision 1 in the migration so history starts
  from a known point.
- Trade-offs: simple, auditable, easy to reconstruct any version and to test
  against the existing journal pattern. Storage is `O(number of saves)`: a
  typical 2 KB note saved 1,000 times is about 2 MB; worst-case 20,000-char
  snapshots saved 1,000 times are tens of MB. Clearing semantics interact with
  this option: if a cleared note still has a row/key, history can remain
  recoverable; if clearing deletes `project_note`, either key revisions by
  `project_file_id` independently of the current row or change clearing to a
  soft-deleted/tombstone note state.

#### Option R2: Snapshots embedded in a single note row or JSON history blob

- Keep one row per note and append versions into a JSON array/compressed blob
  column.
- Trade-offs: one-table write and fewer joins, but the row grows without
  bound, every save rewrites the whole history blob, SQLite row/column limits
  and backup size grow, and bounded history pagination or per-version queries
  become awkward. Not recommended unless history is tiny and capped.

#### Option R3: Base snapshot plus difference/change log

- Store occasional full snapshots plus compact deltas/patches to reconstruct
  intermediate versions, optionally pruning or compacting old deltas.
- Trade-offs: lowest storage for very long histories, but reconstruction and
  validation are more complex, rich document format changes make patches
  fragile, and corruption in one delta affects later versions. Likely
  over-engineering for local notes unless measurements show snapshot storage
  is a real burden; could be considered later behind the same read API.

### Revision semantics and conflict behavior to settle

- Revision trigger: any saved change to title, body document, or formatting
  (including a formatting-only edit) creates a revision; identical saves are
  no-ops; clear/delete behavior is an owner question below.
- Conflict detection is currently absent everywhere (`set_project_note`,
  `update_journal_entry` are last-write-wins; `DATA_MODEL.md` defers
  base-revision conflict detection until a second writer exists). Even with
  revision history, two stale editors would overwrite the current row while
  preserving the overwritten version in history. Options are: (a) add an
  optimistic base revision token now and reject stale saves with a typed
  conflict/conflict-copy flow; or (b) keep last-write-wins locally and design
  conflict copies in Phase 11 sync. Option (a) is more work and needs UI
  behavior; option (b) risks silent overwrite if two local surfaces edit the
  same note before sync. This is flagged as an owner decision; the schema
  should at least carry monotonic revision numbers so either path is possible.
- History reading/restoration UI: at minimum list versions with saved date and
  preview; whether to offer side-by-side diff and restore is an owner choice.
  Restoring must be append-only in history storage to avoid destroying the
  audit trail.

## 4. Journal entry deletion

### Current journal constraints

`journal_entry` rows can be created and edited; every edit appends a
`journal_entry_revision` row. `crates/storage-sqlite/src/journal.rs` has no
delete method, the desktop surface has no delete command/permission, and the
Board journal panel has no delete action. Deleting the underlying
`project_file` row currently cascades entries and revisions. Journal entries
do not emit `activity_event` rows; Project Detail's Timeline section merges
current journal entries with immutable activity events client-side
(`mergeTimelineFeed`).

### Delete behavior options

#### Option J1: Soft delete with a restorable tombstone

- Add a nullable deletion stamp (for example `deleted_at_ms`) to
  `journal_entry` via a forward migration, keep the entry and its revisions in
  storage, exclude deleted rows from default list/total reads, and reject or
  hide edits/history unless a restore path exists. A future sync tombstone can
  reuse this state; restore can clear the stamp.
- Trade-offs: reversible immediately, supports undo or a recycle-bin UI and
  later Phase 11 tombstones; deleted content remains on disk (privacy and
  storage-retention question) and every query/write must consistently filter
  deleted rows. Requires deciding whether tombstones are ever pruned or
  purged by an explicit action.

#### Option J2: Hard delete

- `DELETE FROM journal_entry WHERE id = ?` in one transaction; foreign-key
  cascade removes its revisions. The entry disappears from list/history and
  totals. Deletion removes the entry and its history from the active database
  with no UI undo, but it does NOT erase earlier schema backups: restoring a
  pre-deletion `.backup.db` restores the entry and its revisions. No schema
  migration is strictly required, though a future sync design would still
  need separate tombstones once sync exists.
- Trade-offs: simplest behavior, no hidden data or query-filter risk in the
  active database, matches existing task delete (which hard-deletes with a
  two-step UI confirmation). No undo unless a separate undo buffer/temporary
  tombstone is added; the active audit trail is intentionally removed, but
  earlier schema backups remain. Confirmation copy must not promise that the
  entry is unrecoverable everywhere: it should say the entry and its history
  are removed from the active journal with no undo, not that earlier backups
  are erased; NQ-10 covers the backup/retention wording.

#### Option J3: Two-stage delete (tombstone now, optional purge later)

- Soft delete initially and expose an explicit "delete permanently" action or
  retention filter later. Same migration/query work as J1 plus a purge policy;
  most flexible but more UI/retention scope than a first slice. Could be
  deferred if J1/J2 ships with its own contract.
- Purging removes the entry and its revisions from the active database with no
  UI undo, but even a "delete permanently" action does NOT erase earlier
  schema backups: restoring a pre-deletion `.backup.db` restores the entry and
  its revisions. Any purge confirmation copy must state this active-database
  scope and promise no UI undo without claiming that earlier backups are gone.
  No backup-purge implementation is requested by this plan; NQ-10 keeps the
  retention/backup decision open.

### Interaction and timeline questions

- Confirmation/undo: existing patterns in the codebase include a two-step
  inline delete in the task checklist (`ProjectTaskChecklist.tsx`) and
  confirm/cancel stage deletion in Board settings. Options include inline
  two-step confirm, a dialog, or immediate delete with an undo status/toast
  (requires soft delete or a pending-undo buffer). The choice is an owner
  decision and must cover keyboard focus placement, persistent status
  announcements (not conditionally mounted live regions, per A11Y-03), and
  accessible confirmation copy (A11Y-17).
- Activity timeline effect: on the current baseline, deleting a journal entry
  removes it from the merged Project Detail Timeline because the journal
  portion is read live from `get_journal`; no existing `activity_event` rows
  change (there are none for journal entries). If implementation chooses to
  record journal create/edit/delete as new activity events, the activity event
  vocabulary is closed and payloads must stay path-free and text-free; a
  deletion event would need its own event type and an owner decision on whether
  deletions appear in the timeline. Otherwise a deleted entry simply vanishes
  from the merged feed. Soft-deleted entries must not leak through timeline
  merges or list totals.
- Desktop/storage contract when implemented: a delete command (for example
  `delete_journal_entry`, schema version 1, `deny_unknown_fields`, fixed
  diagnostics such as `not_found`/`unknown_journal_entry`; permission in
  `board.toml` and `main` capability; client adapter/fake and boundary tests).
  Decide whether deleting an already-deleted/unknown entry is idempotent or
  `NotFound`, and how restore (if J1) is exposed. Keep list totals exact and
  bounded at the existing 500-row read limit.

## 5. Rough sequencing

The sequence below is a proposal for owner approval, not a merged schedule.
Ordering assumes each implementation slice stays a focused PR with its own
migration number assigned from the next free number at implementation time
(the current ledger ends at 024; do not pre-assign a number in this plan).
Existing CI/backup/migration rules apply to every slice.

1. **Owner decisions and plan acceptance (this PR).** Resolve the owner
   questions below that block the selected slice. No implementation slice
   should silently choose a product behavior listed as open.
2. **Journal entry delete (smallest, independent).** Once delete durability,
   confirmation/undo, and timeline behavior are decided, implement storage +
   desktop command/permission + Board UI + tests. It has no dependency on note
   formatting or note history, so it can land first and be verified
   independently. If soft delete is chosen, include the migration and
   upgrade/cascade tests; if hard delete is chosen, include command/UI/tests
   and still verify no activity/timeline leaks.
3. **Project note revision history foundation.** Add the append-only snapshot
   table/storage reads/write behavior, backfill current notes as revision 1,
   desktop command/permission, and history UI (read/list first, restore/diff
   only if selected). Doing this before rich formatting means every later
   formatting save and the format upgrade itself can be captured as revisions
   with the pre-format v1 note preserved. It can be implemented with v1 body
   storage and extended by formatting without schema redesign if
   `document_version` and document payload are stored per revision.
4. **Rich formatting in notes.** After the owner chooses F1, F2, or F3 and the
   formatting scope (note only vs other surfaces), add document v2 +
   migration/table rebuild, deterministic sanitization and native `plain_text`
   derivation, client editor/renderer for Board and Project Detail, migration
   of existing notes, and revision capture of the upgrade/edit. This is the
   largest UI/accessibility and dependency-risk slice.
5. **Full-text search over notes.** Implement the chosen approach (recommend
   evaluating S2 FTS5 over notes), FTS5 availability/upgrade/rebuild tests,
   transactional index maintenance, typed query/snippet API, chosen UI
   surface, and performance measurements. Landing it after formatting avoids
   two plain-text/index backfills and lets the index be benchmarked against
   the final document/plain-text derivation. If the owner prioritizes search
   sooner, it can land over v1 `plain_text` first with a planned rebuild in
   the formatting migration.

Dependencies: slices 2 and 3 are independent of each other and could be
prepared in parallel worktrees with coordinated migration numbering; slice 4
depends on the formatting decision and benefits from slice 3; slice 5 depends
on the search decisions and is cheapest after slice 4 (or explicitly plans a
rebuild if earlier). No slice depends on the Phase 4 logical `project_id`
rekey, which remains deferred as documented.

## 6. Owner questions (explicit decisions left open)

Each question is a product decision for the owner; recommendations are
non-binding notes only. Existing open questions in
`docs/review/owner-open-questions-20261215.md` remain in that document and are
referenced, not rewritten.

### Formatting

- **NQ-1. Which formatting approach and feature subset should project notes
  use?** Choose F1 (Markdown subset stored as text with preview), F2
  (structured JSON rich-text document with WYSIWYG editor), or F3 (WYSIWYG
  editing that serializes to canonical Markdown). Also state which concrete
  elements are required (for example bold, italic, bullet/numbered lists,
  headings/sections, links, inline code/code blocks, blockquote, checklists)
  and whether links are allowed at all. Trade-offs are in section 1.
- **NQ-2. Does rich formatting apply only to the main project note, or also to
  journal entries, task notes, and future release notes?** This plan scopes
  formatting work to the project note; journal entries and tasks are currently
  plain-text v1 and release notes are separately open under RL-2b. Applying it
  more broadly expands migration, editor, revision, and search scope.
- **NQ-3. Should the note heading remain a separate plain heading field, or
  become part of the formatted document?** Keeping it separate preserves the
  existing title/body model and bounds; folding it in changes the editor and
  revision format.

### Full-text search

- **NQ-4. What content should notes search cover?** Project notes only, or
  also journal entries and task notes/titles (and later release notes and
  other project metadata under the unified `project_search` plan)? The choice
  determines whether the first index is note-only (S2) or a broader search
  document (S3).
- **NQ-5. Where should the user run search and see results?** For example
  inside the open note editor, from a Board-wide note search, from Project
  Detail, or from a Library/global search surface. Related open questions
  LP-3 (editing location) and LP-6 (Library root scope) remain open; a
  global/All-roots scope would be new work.
- **NQ-6. What matching behavior is expected?** Choose word/prefix search with
  diacritic/case options (FTS5 `unicode61`) versus exact substring matching
  (FTS5 trigram or scan fallback for short terms), and decide whether results
  need ranking and highlighted snippets. These affect index size, query
  behavior, and accessibility/output format.

### Revision history

- **NQ-7. How long should note revisions be retained?** Keep every revision
  indefinitely (like journal history today), or cap/prune by count, age, or
  storage size? Retention affects storage growth, migration/backup size, and
  whether old versions are guaranteed restorable.
- **NQ-8. What should users be able to do with old note versions?** View a
  read-only history list, preview an old version, compare/diff versions, and/or
  restore an old version as a new revision. Also decide whether clearing a
  note (currently a blank save deletes the row) must preserve recoverable
  history or permanently clear the note and its history.
- **NQ-9. What should happen when a save is based on a stale version?** Keep
  local last-write-wins until Phase 11 sync, or add base-revision conflict
  detection now (reject the stale save and show reload/conflict-copy options)?
  `DATA_MODEL.md` asks that conflict copies have deterministic sanitization
  before adoption.

### Journal deletion

- **NQ-10. What retention and backup behavior should journal deletion use?**
  Gui's 2026-12-16 LP-5 decision (recorded under Settled owner decisions)
  settles that journal entries can be deleted and that revision history is
  kept for the user, who can also choose to delete from the history. Deletion
  removes the entry and its history from the active database with no UI undo,
  but does NOT erase earlier schema backups; restoring a pre-deletion
  `.backup.db` restores the entry and its revisions. Decide only the
  retention/backup part: how deleted entries or removed history are retained
  or pruned in the active database (for example a restorable tombstone or
  two-stage tombstone with later prune/purge), whether deleted entries are
  restorable in the UI, and confirmation-copy wording that truthfully
  distinguishes active-database deletion from earlier schema backups. No
  backup-purge implementation is requested by this plan.
- **NQ-11. What confirmation and undo behavior should deletion use?** Choose
  inline two-step confirm, dialog confirmation, immediate delete with undo
  toast, or no confirmation; specify whether undo is available and how long it
  lasts. The choice must include accessible focus/status behavior.
- **NQ-12. Should journal deletion affect or appear in the activity timeline?**
  On the current baseline, deleted entries simply disappear from the merged
  journal/timeline read and no activity event exists. Decide whether journal
  actions (especially deletion) should emit activity events or remain absent
  from `activity_event`; do not store entry text in any event payload.
- **NQ-13. Do you approve the proposed implementation sequence in section 5?**
  In particular, do you want journal delete first, note revisions before rich
  formatting, and full-text search after formatting, or a different priority
  order?

## 7. What this plan does not decide

- It does not choose any formatting option/subset, editor dependency, search
  scope/surface/query semantics, revision retention/restore/conflict behavior,
  or journal delete durability/confirmation/timeline behavior; those are
  NQ-1 through NQ-13.
- It does not implement product code, dependencies, migrations, IPC commands,
  permissions, UI, or tests, and does not change `DATA_MODEL.md` or any
  existing review/decision document wording.
- It does not resolve the existing open questions LP-3 (where note/journal/
  task editing lives), LP-4 (global activity feed), LP-6 (all-roots Library),
  LP-9 (timeline/journal read bounds), RL-2b (release note format), or other
  Phase 5/6/8 gaps; it only records where they touch this work.
- It does not pull the Phase 4 logical `project_id` rekey into scope: all
  designs keep the current interim `project_file_id` keying until that slice
  lands.
- It does not decide Phase 11 sync conflict-copy architecture, outbox
  semantics, tombstone retention, or whether note/journal/activity data sync;
  the plan only keeps revision/tombstone/FTS choices compatible with that
  future work and notes that FTS is derived device-local data.
- It does not decide whether rich formatting, revision history, or search
  should also extend to tasks, journal formatting (beyond delete), release
  notes, artwork, or other later-phase entities.
- It does not authorize a schema migration number or merge; implementation
  PRs must be separately reviewed, tested, and approved, with migration
  numbers assigned from the next free ledger slot at implementation time.

## 8. Implementation evidence expectations (when slices are authorized)

No local build or cache is needed for this docs-only plan. For each future
implementation PR:

- storage migration tests from every supported prior schema (including the
  current v24 boundary), backup/restore rollback, cascade, bounds, and
  no-op/revision invariants; FTS rebuild/consistency tests and measured
  synthetic-corpus query/write/index-size numbers for the search slice;
- desktop command schema/deny-unknown-fields/diagnostic tests and
  `tests/desktop-boundary.test.mjs` permission coverage for each new command;
- client component, keyboard, focus/live-region, and axe tests across loading,
  empty, error, saved/cleared, history, and delete states; Board and Project
  Detail rendering parity for formatted notes;
- documentation updates shipped with the code (`DATA_MODEL.md`,
  `docs/review/project-note/README.md`, `docs/review/journal/README.md`, and
  relevant status/decision notes), privacy checks, and no user note/journal
  content in logs, diagnostics, or path-bearing payloads;
- a pre-implementation check for any new editor/parser dependency (exact
  version pin, lockfile, advisory/security review) before implementation.
