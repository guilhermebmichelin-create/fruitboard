# Phase 5 notes and journal improvement plan

Status: **NQ-1 through NQ-13 decided by delegation on 2026-12-17.
Plan only. Phase 5 acceptance remains on hold under RM-10.**
Implementation update: slices 1–4 merged (#567, #566, #574, #594); the RM-10
hold still applies.

Original plan dated 2026-12-16 (PR #539). Gui delegated the follow-up
decisions to Astra. [Section 6](#6-original-owner-questions) preserves each
question and links to its answer in [section 7](#7-delegated-decisions).
The choices there govern the alternatives in sections 1 through 4.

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
  and the user can also choose to delete from the history. NQ-10 covers
  retention, recovery and the scope of removal.
- The [owner walkthrough](owner-open-questions-20261215.md) and
  [decision record](owner-decisions-20261216.md) govern the scope. Project
  Detail is the main editor and Board offers a shortcut (LP-3). Keep one
  Library root at a time (LP-6), 50 timeline items per page and the 500-row
  journal read bound (LP-9). Use the single dark theme, English-only UI
  copy and the existing accessibility requirements (DS-9, DS-10).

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

### Formatting options

NQ-1 selects F1. All three bound content, forbid rendering raw HTML or
inline scripts and derive `plain_text` natively from the stored document.
Search never trusts a client-supplied plain-text projection.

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

- Bump the note format to `document_version = 2` and
  retain read compatibility for version 1 rows. Because migration 014 puts
  `CHECK (document_version = 1)` on `project_note`, a version-2 write requires
  a forward table-rebuild migration (create new table, copy rows, validate,
  swap inside the migration transaction, relying on the existing automatic
  pre-migration backup). The migration must preserve `project_file_id` keys,
  cascade behavior, and existing `updated_at_ms` values.
- Keep the plain `title` separate from the formatted body (NQ-3). Bounds for
  the v2 body must be re-stated in chars/bytes and enforced in SQL, storage,
  desktop command, and client adapter. `plain_text` remains bounded and
  derived by one native version-aware routine; the client never writes
  `plain_text`.
- Sanitization/serialization must be deterministic so future conflict copies
  and revision hashes are stable. State the exact allowed node/mark set and
  link restrictions in `DATA_MODEL.md` and the implementation review note.
- Use the same validated React elements in the Project Detail preview,
  saved view and revision preview. Board links to that editor (LP-3).
  Never render stored HTML, execute scripts or event handlers, open links
  or fetch remote images from note content.
- Accessible editing: toolbar buttons need names, keyboard shortcuts, focus
  preservation, and status announcements that do not depend on conditionally
  mounted live regions. Existing a11y findings for note/journal panels
  (A11Y-03, A11Y-15) should not be expanded by the new controls.
- Existing notes remain readable before any migration; after migration they
  must render with the same visible text and line breaks as v1. Revision
  history records the formatting upgrade as a new revision and preserves
  every v1 snapshot.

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

NQ-4 through NQ-6 select S2 and define the search behavior.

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
  settled in NQ-6.

#### Option S3: Unified `project_search` FTS5 document now

- Build the `DATA_MODEL.md` project-level search document covering note title
  and text plus journal entries, tasks, tags, project/file names, and later
  metadata/release fields, with one row per project/file and source-aware
  updates. This is the eventual cross-feature target, but it depends on the
  logical project spine/Phase 9 release fields and on deciding which surfaces
  expose global search. Building it now risks reworking both the schema
  and ranking. A note-only table (S2) can be shaped so it later folds
  into or is superseded by `project_search` without changing stored note data.

### Performance and consistency notes

- Index updates must happen in the same transaction as `set_project_note`
  (including clear and restore). Test rebuild and repair by forcing an
  index/table mismatch.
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
  and rebuilt; sync/outbox classification remains Phase 12 work.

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

#### Option R1: Append-only `project_note_revision` table with full snapshots (selected in NQ-7)

- One immutable row per content-changing save: stable revision ID, note key
  (`project_file_id` or the future `project_id`), monotonic per-note
  `revision_number`, `title`, `body`/document payload, `document_version`,
  derived `plain_text` (or derived on read from the snapshot), and
  `created_at_ms` (save time). The current `project_note` row remains the
  latest state and must match the highest revision; deleting the underlying
  file row cascades history.
- Saves compare the new title/body/document with current state; identical
  saves append nothing and return the existing state. Restoring an old version
  appends a new revision if the state changes (NQ-8). Reads return
  newest-first pages with an exact total and a per-read page ceiling of 500
  rows; the ceiling bounds one response only, never accessible history, so
  older pages remain reachable by cursor and every retained version can be
  opened and restored (clarified in slice 2 for Dots comment 7801675028 on
  PR #563). Backfill the current note as revision 1 in the migration so
  history starts from a known point.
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

### Revision semantics and conflict behavior

NQ-7 through NQ-9 select full snapshots and a base revision check for
project notes. The shipped last-write-wins behavior in `DATA_MODEL.md`
describes v1. Update that contract with the revision slice. Journal editing
and future cross-device conflict handling are separate concerns.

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

NQ-10 selects J3 with both stages available in Phase 5. J2 alone would
lose the user-visible history required by LP-5.

#### Option J1: Soft delete with a restorable tombstone

- Add a nullable deletion stamp (for example `deleted_at_ms`) to
  `journal_entry` via a forward migration, keep the entry and its revisions in
  storage, exclude deleted rows from default list/total reads, and reject or
  hide edits/history unless a restore path exists. A future sync tombstone can
  reuse this state; restore can clear the stamp.
- Trade-offs: reversible immediately, supports undo or a recycle-bin UI and
  later Phase 12 tombstones; deleted content remains on disk (privacy and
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
  most flexible but more UI/retention scope than J1 alone.
- Purging removes the entry and its revisions from the active database with no
  UI undo, but even a "delete permanently" action does NOT erase earlier
  schema backups: restoring a pre-deletion `.backup.db` restores the entry and
  its revisions. Any purge confirmation copy must state this active-database
  scope and promise no UI undo without claiming that earlier backups are gone.
  NQ-10 limits purge to the active database and leaves backups intact.

### Interaction and timeline constraints

- Follow the task checklist's two-step inline pattern
  (`ProjectTaskChecklist.tsx`) with accessible confirmation and persistent
  announcements (A11Y-03, A11Y-17). NQ-11 specifies focus and recovery.
- Filter deleted entries before counting, limiting and merging the journal
  feed. Refresh the merged Timeline after deletion or restoration (NQ-12).
- Keep desktop commands narrowly scoped with `deny_unknown_fields`, fixed
  diagnostics, explicit permissions and adapter/fake boundary tests.
  Reject edits to deleted entries. A missing target returns `NotFound`.
  Only an explicit restore can return a deleted entry to the journal.

## 5. Implementation sequence

NQ-13 sets the following order after plan review. Each slice needs its own
review, checks and backup coverage. Assign migration numbers from the next
free ledger slot at implementation time. Keep the interim `project_file_id`
key until the Phase 4 rekey lands.

1. **Journal deletion.** Deliver both stages, restore, history controls and
   timeline filtering together in Project Detail (NQ-10 through NQ-12).
2. **Project note revisions.** Backfill v1 snapshots, then support history,
   restore, clear and stale-save checks (NQ-7 through NQ-9). Store the
   document version with each snapshot.
3. **Rich formatting.** Add the v2 editor, preview, literal-preserving
   upgrade and native plain-text derivation (NQ-1 through NQ-3).
4. **Full-text search.** Index the final projection, add the Library search
   and verify transactional updates, rebuilds and cost (NQ-4 through NQ-6).

## 6. Original owner questions

All 13 are decided. The original wording below reflects the draft, including
references to then-open questions and the former Phase 11 sync label (now
Phase 12 under RM-3). In NQ-10 the sentence about removal with no undo applies
only to the final purge from history.

### Formatting

- **NQ-1. Which formatting approach and feature subset should project notes
  use?** Choose F1 (Markdown subset stored as text with preview), F2
  (structured JSON rich-text document with WYSIWYG editor), or F3 (WYSIWYG
  editing that serializes to canonical Markdown). Also state which concrete
  elements are required (for example bold, italic, bullet/numbered lists,
  headings/sections, links, inline code/code blocks, blockquote, checklists)
  and whether links are allowed at all. Trade-offs are in section 1.
  **[DECIDED - NQ-1. Formatting](#nq-1-formatting)**
- **NQ-2. Does rich formatting apply only to the main project note, or also to
  journal entries, task notes, and future release notes?** This plan scopes
  formatting work to the project note; journal entries and tasks are currently
  plain-text v1 and release notes are separately open under RL-2b. Applying it
  more broadly expands migration, editor, revision, and search scope.
  **[DECIDED - NQ-2. Scope](#nq-2-scope)**
- **NQ-3. Should the note heading remain a separate plain heading field, or
  become part of the formatted document?** Keeping it separate preserves the
  existing title/body model and bounds; folding it in changes the editor and
  revision format.
  **[DECIDED - NQ-3. Heading](#nq-3-heading)**

### Full-text search

- **NQ-4. What content should notes search cover?** Project notes only, or
  also journal entries and task notes/titles (and later release notes and
  other project metadata under the unified `project_search` plan)? The choice
  determines whether the first index is note-only (S2) or a broader search
  document (S3).
  **[DECIDED - NQ-4. Search coverage](#nq-4-search-coverage)**
- **NQ-5. Where should the user run search and see results?** For example
  inside the open note editor, from a Board-wide note search, from Project
  Detail, or from a Library/global search surface. Related open questions
  LP-3 (editing location) and LP-6 (Library root scope) remain open; a
  global/All-roots scope would be new work.
  **[DECIDED - NQ-5. Search location](#nq-5-search-location)**
- **NQ-6. What matching behavior is expected?** Choose word/prefix search with
  diacritic/case options (FTS5 `unicode61`) versus exact substring matching
  (FTS5 trigram or scan fallback for short terms), and decide whether results
  need ranking and highlighted snippets. These affect index size, query
  behavior, and accessibility/output format.
  **[DECIDED - NQ-6. Matching and results](#nq-6-matching-and-results)**

### Revision history

- **NQ-7. How long should note revisions be retained?** Keep every revision
  indefinitely (like journal history today), or cap/prune by count, age, or
  storage size? Retention affects storage growth, migration/backup size, and
  whether old versions are guaranteed restorable.
  **[DECIDED - NQ-7. Revision retention](#nq-7-revision-retention)**
- **NQ-8. What should users be able to do with old note versions?** View a
  read-only history list, preview an old version, compare/diff versions, and/or
  restore an old version as a new revision. Also decide whether clearing a
  note (currently a blank save deletes the row) must preserve recoverable
  history or permanently clear the note and its history.
  **[DECIDED - NQ-8. History and clearing](#nq-8-history-and-clearing)**
- **NQ-9. What should happen when a save is based on a stale version?** Keep
  local last-write-wins until Phase 11 sync, or add base-revision conflict
  detection now (reject the stale save and show reload/conflict-copy options)?
  `DATA_MODEL.md` asks that conflict copies have deterministic sanitization
  before adoption.
  **[DECIDED - NQ-9. Stale saves](#nq-9-stale-saves)**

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
  **[DECIDED - NQ-10. Journal retention and backups](#nq-10-journal-retention-and-backups)**
- **NQ-11. What confirmation and undo behavior should deletion use?** Choose
  inline two-step confirm, dialog confirmation, immediate delete with undo
  toast, or no confirmation; specify whether undo is available and how long it
  lasts. The choice must include accessible focus/status behavior.
  **[DECIDED - NQ-11. Confirmation and recovery](#nq-11-confirmation-and-recovery)**
- **NQ-12. Should journal deletion affect or appear in the activity timeline?**
  On the current baseline, deleted entries simply disappear from the merged
  journal/timeline read and no activity event exists. Decide whether journal
  actions (especially deletion) should emit activity events or remain absent
  from `activity_event`; do not store entry text in any event payload.
  **[DECIDED - NQ-12. Activity timeline](#nq-12-activity-timeline)**
- **NQ-13. Do you approve the proposed implementation sequence in section 5?**
  In particular, do you want journal delete first, note revisions before rich
  formatting, and full-text search after formatting, or a different priority
  order?
  **[DECIDED - NQ-13. Delivery order](#nq-13-delivery-order)**

## 7. Delegated decisions

### NQ-1. Formatting

Choose **F1**. Edit Markdown in a textarea with a keyboard-accessible toolbar
and formatted preview. Support paragraphs, line breaks, one section heading
level (`##`), bold, italic and flat bulleted and numbered lists. Treat all
other syntax as literal text, including links, bare URLs, images and HTML.
No active links, code, quotes, nested lists or checklists. This covers
session notes and mix instructions with the familiar text control. The
toolbar helps users who do not know the syntax. F1 avoids maintaining a
rich-text editor and testing conversions between editor and storage formats.
Escape v1 text on upgrade so a literal `##` stays visible.

### NQ-2. Scope

Format **only the main project note body**. Journal entries, task text and
release notes stay plain text. This meets RM-10 without expanding three
other editing and migration paths, and respects RL-2b for releases.

### NQ-3. Heading

Keep the **separate plain title** with its 200-character limit. Save and
restore it with the body. A stable title labels search results and revisions
even when a body has several sections or none.

### NQ-4. Search coverage

Choose **S2**, a rebuildable local FTS5 index of the current saved project
note title and visible body text. Exclude syntax, drafts, cleared notes,
old revisions, journals, tasks, releases and other metadata. This avoids
scanning every body per query and keeps search independent of the future
unified project schema. Update the index atomically on save, clear and restore.

### NQ-5. Search location

Add a **notes search mode in Library** for the selected root and current
active or Archive view (LP-6, BW-1b). Search all eligible notes before
paging, including projects outside the loaded page. Open a result at the
note in Project Detail. This reuses Library scope and LP-3 navigation
without relying on the Board's limited card snapshot or adding a tab.

### NQ-6. Matching and results

Use **word and prefix matches** for every term, in any order, with FTS5
`unicode61` case folding and `remove_diacritics 2` for Latin accents.
For example, `mix voc` finds "Vocal mix" but `ocal` alone does not. Treat
input as words, with no user query operators. Rank by BM25 with stable
file ID ties. Show a short plain-text excerpt and highlight matches in
the title or excerpt using text ranges readable without color. This helps
users recognize a hit while typing and avoids a larger substring index.

### NQ-7. Revision retention

Choose **R1**. Keep full snapshots indefinitely for the life of the owning
project file, with no automatic age, count or size pruning. Record each
changed save, including formatting-only changes, and skip identical saves.
Page reads so every version stays reachable. This follows the journal's
snapshot model and makes recovery independent of a chain of patches. Measure
storage and backup growth before considering a limit.

### NQ-8. History and clearing

Offer a dated, read-only list, preview and **restore as a new revision**.
Defer a comparison view to keep the first history UI small. A blank save
after a populated note appends a cleared state, removes the search hit and
keeps history accessible from the empty editor. Restore a v1 body as literal
text in v2. Restoring unchanged content is a no-op. A mistaken clear or
restore is recoverable without rewriting earlier snapshots.

### NQ-9. Stale saves

**Check the base revision now** for note saves, clears and restores.
Distinguish a never-saved note from a cleared one by keeping the clear
revision. On mismatch, reject the write atomically and keep the draft
available as a local copy in the editor. Show the latest
saved version and let the user reload explicitly or reapply edits to that
version and save again. Never silently retry over newer work. R1 supplies
the revision number cheaply, and history alone would leave a stale
overwrite for the user to discover.

### NQ-10. Journal retention and backups

Choose **J3**. Keep deleted entries and their revisions in a separate
section of journal history until the user restores or removes them.
Restore preserves the journal date and retained revisions. This gives
the user both recovery and control over retained text under LP-5.

From history, allow removal of an individual older revision without
renumbering the others or changing the current snapshot. To remove the
last saved text, purge the deleted entry and all remaining revisions
together. Both history removals apply only to the active database, with
no undo. Earlier backups stay intact and can bring removed text back
on restore (BR-1, BR-2). Use separate prompts for the two stages.

- "move this entry to history? you can restore it later."
- "remove this entry and all its revisions from this database? this cannot
  be undone here. restoring an earlier backup may bring them back."

For one revision, name only that revision in the second prompt and keep
the same backup warning.

### NQ-11. Confirmation and recovery

Use **two-step inline confirmation** for deletion and each removal from
history, following the task checklist. Focus cancel first. On cancel,
return focus to the trigger. On success, focus the next available entry
or the list heading. Announce success or failure in a persistent live
region and keep failed actions retryable. Restore is available until
purge, with no timed undo. This gives keyboard and screen-reader users
time to act without racing a disappearing message.

### NQ-12. Activity timeline

**Remove the entry from the merged timeline and active totals** on delete.
Restore returns it at its journal date. Emit no journal activity events
for create, edit, delete, history removal or restore. The timeline already
reads current journal entries, so this avoids duplicate events and leaves
no deleted text in immutable activity history.

### NQ-13. Delivery order

Adopt [section 5](#5-implementation-sequence) in order. **Journal deletion,
note revisions, formatting, then search.** Deletion can ship independently.
Revisions protect the original text before conversion, and indexing the
final plain text avoids a second search backfill.

## 8. Remaining boundaries

- No code, migration, dependency, command, permission or UI ships with this
  plan. Parser selection, precise v2 storage bounds and performance
  measurements belong to the implementation PRs. No migration number,
  implementation start, merge or phase acceptance is authorized here.
- The global feed (LP-4), exact release note limit (RL-2b), Phase 4 rekey
  and future search across other entities remain outside this plan.
- Phase 12 owns sync classification, cross-device conflicts, outbox and
  tombstone retention (SP-2, SP-3). Local history removal makes no promise
  about other devices. The search index stays device-local.

## 9. Implementation evidence expectations (when slices are authorized)

No local build or cache is needed for this docs-only plan. Future
implementation PRs need the following evidence as applicable.

- Test storage migrations from every supported prior schema (including the
  original v24 boundary), backup, restore, rollback, cascade, bounds and
  no-op/revision invariants. For search, verify FTS rebuild and consistency
  and measure query time, write cost and index size on synthetic notes.
- Verify that maximum-length v1 notes with punctuation and line breaks
  round-trip without truncation, including on restore. Cover competing saves
  across clear/recreate, search after restore, deleted entries absent from
  totals, individual history removal, purge and recovery from older backups.
- Test desktop command schemas, unknown field rejection and diagnostics.
  Cover each new permission in `tests/desktop-boundary.test.mjs`.
- Run client component, keyboard, focus/live-region and axe tests across loading,
  empty, error, saved/cleared, history, stale draft and delete states.
  Verify Board shortcuts, Project Detail preview parity, Library scope,
  rendered contrast and installed WebView2/NVDA behavior under DS-10.
- Update `DATA_MODEL.md`, the project note and journal review records and
  relevant status notes with the code. Check that user text and search
  queries stay out of logs, diagnostics and path-bearing payloads.
- Check exact version pins, lockfile changes and security advisories before
  adopting any editor or parser dependency.
