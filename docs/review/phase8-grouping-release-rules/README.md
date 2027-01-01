# Phase 8 prep: project grouping and release completion rules

Status: **Decision record — owner decisions P8-D1 through P8-D17 are recorded;
the backend foundation is implemented in migrations 033–038 and the releases
UI in #833 plus step 8 slice 1 (#840) sits on backend PRs #820, #823–#825, #834, #837,
and #838). Owned-cover UI wiring (step 8 slice 2, PR #841) is not
merged.** See the
[Phase 9 follow-up plan](follow-up-plan.md).

## Owner decisions 2026-12-16 (annotation; original text below unchanged)

Full record:
[owner-decisions-20261216](../owner-decisions-20261216.md).

Backend implementation update, 2026-12-26: migration 033 adds the G1 logical
project identity key, release records, ordered project membership, native
release commands, derived readiness reads, and native album-ID filtering.
Existing projects start one-to-one with project files. The Board album
selector is still disabled in the client; the remaining renderer work belongs
to the planned design session. Cover storage and genre parsing were not part of
this backend slice.

Later update (through #840, `84acf886`): Board album filtering is connected
(#834); FLP genre is carried to project flags (#825) and shown on tracks
(#840); owned-cover backend storage merged (#838, migration 038). Cover UI
wiring remains PR #841, unmerged.

- Phase renumber (RM-3): this "Phase 8" scope is now Phase 9 (directory
  name unchanged). P8-D1 through P8-D17 and the release completion
  sub-items stand; the decisions below add to them.
- Archive (RL-4/BW-1a/BW-1b): an archived album disappears from active
  release views and Board album filters, goes to Archive, is
  unarchivable, and is excluded from active readiness totals; inside
  Archive it may show readiness normally.
- Pointers (RL-5): durable user-chosen pointers (current/master FLP per
  logical project, final export per project, chosen album version per
  release track); never inferred from mtime or filename; "Make current"
  persists.
- Branching (RL-6): copy user-authored current state including current
  journal text and revisions; immutable observed activity history stays
  scoped to the source; an album-track branch enters the same album as a
  version under P8-D5.
- First slice (RL-2a/RL-2b/RL-2c/RL-8): title plus kind only; release
  notes are plain text with a stated v1 bound (bound value open); track
  numbers are automatic 1..N from order with stable rank; Album, Genre,
  and Tags stay separate typed user-facing concepts.
- Covers (RL-9a/RL-9b/LP-8): cover validation is advisory guidance, not
  an upload block; no Apple-first 4000x4000 export mention; no opt-in
  fix/conversion flow for v1. Reconciled with the streaming standards
  record as an annotation; that record is not rewritten here.
- Releases tab (RL-1): deferred to the Astra batch; not decided here.

Date: 15 December 2026. Updated 15 December 2026 with the owner's voice-call
decisions on Kanban Board filters, per-project album/genre flags, and cover and
notes rules. Source baseline: `origin/main` at `e9138e3f` (PR #510 export
enumeration and PR #512 owner decisions are merged; the mentor review reviewed
`8db0a1c`; `1f732a4` bumped `uuid`, and the `regex` bump `#445` merged before
this document was authored). This document prepares the two product rules
required before Phase 8 implementation, following proposal 6 of the 15 December
2026 mentor review, the
[Phase 8 roadmap outline](../../../ROADMAP.md#later-phase-issue-outlines), and
the existing repository design documents. The owner decides the rules; this
document records the decisions and does not invent new ones.

Scope of this document:

1. record what project grouping, release completion, and Board filtering do
   on `main` today;
2. present the decision options and trade-offs for each rule;
3. give a recommended rule set with reasoning;
4. record the owner's 15 December 2026 decisions on album allocation, genre
   allocation, Board filters, Board editing, release completion sub-items, and
   cover/notes rules;
5. record P8-D1 through P8-D17 and their decided sub-items with the remaining
   implementation details called out explicitly.

Explicit non-goals: application code, SQL migrations, UI copy, Phase 4
suggestion scoring, release artwork implementation, and sync/PWA behavior. All
proposed application copy is English only. No non-English copy appears in this
document.

## 1. What Phase 8 scope requires

[ROADMAP.md](../../../ROADMAP.md#phase-gates) defines the Phase 8 outcome as
"Albums/EPs/collections", with "Project workflow stable" as the entry gate and
"Ordered M:N releases and completion summary" as exit evidence. The later
outline ([ROADMAP.md:405-432](../../../ROADMAP.md#later-phase-issue-outlines))
lists: release model; ordered track editing; artwork/notes; completion
semantics; releases views.

Mentor review proposal 6 adds these constraints, which this document must
address:

- **Ownership first:** decide logical project ownership before adding release
  rows.
- **Preservation:** preserve existing Board state and file-specific export
  decisions when grouping or splitting files.
- **Membership shape:** ordered many-to-many membership with a stable rank and
  one live membership per project per release
  ([DATA_MODEL.md:666-688](../../../DATA_MODEL.md#releases-and-artwork)).
- **Completion inputs:** define how terminal stages, missing files, archived
  tracks, and zero tracks affect completion.
- **Distinct concepts:** keep readiness distinct from "has audio" and "100%
  progress".
- **Delivery order after the decisions:** model and upgrades, then keyboard
  reorder and remove/undo, then release notes and cover ownership, then summary
  and views.
- **Required implementation evidence:** one project in two releases, reorder
  after restart, regrouping, backup and restore.

The following existing documents constrain the answers:

- [ADR-004](../../adr/004-project-identity.md) separates `Project`,
  `ProjectFile`, and `FileLocation`; only explicit confirmation or manual merge
  changes grouping, and reject/unmerge remain possible.
- [ARCHITECTURE.md:390-417](../../../ARCHITECTURE.md#project-and-version-identity)
  says discovery initially creates an ungrouped logical project for each file
  and that automatic evidence never permanently merges.
- [DATA_MODEL.md:666-688](../../../DATA_MODEL.md#releases-and-artwork) reserves
  logical `release`, `release_track`, `artwork`, and `asset_location` tables,
  with unique live `(release_id, project_id)` membership and optional track
  numbers.
- [DATA_MODEL.md:690-742](../../../DATA_MODEL.md#exports-and-playback) and
  [ARCHITECTURE.md:443-460](../../../ARCHITECTURE.md#audio-export-discovery)
  define suggested versus confirmed export associations keyed by
  `project_file_id`.
- [Project Detail design](../project-detail-design/README.md) expects the
  logical project route and versions after Phase 4/8, and [project artwork
  design](../project-artwork-design/README.md) left release-level artwork
  ownership for Phase 8 (now owner-decided in P8-D12).

## 2. Current behavior on `main`

### 2.1 Storage and identity

At the decision-prep baseline, the migration registry contained exactly 001
through 020
([migrations.rs:5-106](../../../crates/storage-sqlite/src/migrations.rs)). The
only committed product tables are the settings, scan execution/publication,
parser snapshot, analysis queue, Board workflow, note, journal, task, tag,
activity, and metadata-only export-enumeration tables listed in
[DATA_MODEL.md:59-81](../../../DATA_MODEL.md#implemented-local-foundation);
migration 020 adds `exported_audio` and `export_location` for Phase 7 export
enumeration. There is no logical `project` table, no `file_relationship` or
`version_suggestion` table, no Phase 4 merge/split/reject history, and no
`release`, `release_track`, `artwork`, `asset_location`, or `export_association`
table. Repository searches across `crates`, `apps`, `packages`, and `tests`
find no release, album, collection, artwork-ownership, export-matching or
confirmation, or player implementation code. Those entities and the remaining
logical release/artwork/association tables exist only as logical proposals in
`DATA_MODEL.md` and design documents.

The live 2026-12-26 baseline is newer: `origin/main` at `1f0e4f46` contains
migrations 001-032, and the live open-PR list had no migration claim. Migration
033 adds the backend release foundation described above. (Superseded:
migrations now run to 038 through #838; see the status header.) The detailed
current behavior below records the original decision-prep baseline unless
explicitly updated here.

The shipped identity is `project_file` plus `file_location`
([004_scan_publication.sql:15-46](../../../crates/storage-sqlite/migrations/004_scan_publication.sql)).
`project_file` is one discovered physical file identity; hardlink aliases share
one `project_file_id` while each path keeps a `file_location` row
([publication.rs:1061-1078](../../../crates/storage-sqlite/src/publication.rs)).
Publication explicitly performs no Phase 4 grouping: locations are never
collapsed by identity for display or counting, and filenames are not used as
grouping identity.

All existing manual/product state is keyed by `project_file_id`:

- `project_board_state` holds one cell per file for stage, progress, rating,
  priority, favorite, and disposition
  ([012_board_workflow.sql:16-31](../../../crates/storage-sqlite/migrations/012_board_workflow.sql),
  [017_board_quick_fields.sql:3-8,34-52](../../../crates/storage-sqlite/migrations/017_board_quick_fields.sql));
- `project_note`, `journal_entry`/`journal_entry_revision`, `project_task`,
  `tag`/`project_file_tag`, and `activity_event` are also file-scoped
  ([DATA_MODEL.md:72-79](../../../DATA_MODEL.md#implemented-local-foundation),
  [DATA_MODEL.md:103-153](../../../DATA_MODEL.md#implemented-ordered-project-tasks));
- the schema comments state these move to the logical project when grouping
  lands, and `DATA_MODEL.md` says the logical `project` entity remains deferred
  ([DATA_MODEL.md:222-225](../../../DATA_MODEL.md#implemented-local-foundation)).

No `project.current_file_id`, `project.archived_at_ms`, or `project.release_intent`
field exists in the shipped schema even though `DATA_MODEL.md:464-477` proposes
them.

### 2.2 How the application uses "project"

- **Library:** one root per query, one row per `file_location`; each row links
  to `/project/{projectFileId}`
  ([scan_console.rs:942-960](../../../apps/desktop/src-tauri/src/foundation/scan_console.rs),
  [LibraryPage.tsx:1909-1916](../../../apps/client/src/library/LibraryPage.tsx)).
- **Board:** cards are built from `file_location` rows joined to the
  file-scoped manual cell
  ([board.rs:875-986](../../../crates/storage-sqlite/src/board.rs)). Lane counts
  count locations, not distinct files; two locations of one `project_file`
  appear as two cards but share one stage/progress/quick-field/tags/note/tasks/
  journal cell. Mutations and routes use `projectFileId`
  ([contracts.ts:59-78](../../../apps/client/src/board/contracts.ts),
  [BoardPage.tsx:385-389,1792-1798](../../../apps/client/src/board/BoardPage.tsx)).
- **Project Detail:** the route parameter is named `projectId`
  ([router.tsx:46-53](../../../apps/client/src/app/router.tsx)) but is passed as
  `projectFileId`
  ([ProjectDetailPage.tsx:149-150,174-180,204-221](../../../apps/client/src/project-detail/ProjectDetailPage.tsx)).
  Native `get_project_detail` returns one chosen location plus every committed
  location of that same `project_file_id` as "versions"
  ([foundation/board.rs:413-435](../../../apps/desktop/src-tauri/src/foundation/board.rs),
  [board.rs:1059-1128](../../../crates/storage-sqlite/src/board.rs)). The
  "Make current" control changes React state only; no durable current-file
  pointer exists.
- **No grouping across files:** distinct `project_file` rows are never grouped
  by filename similarity, metadata, or manual merge. The text "No pending
  suggestions." is static copy because no suggestion engine exists
  ([ProjectDetailPage.tsx:1236](../../../apps/client/src/project-detail/ProjectDetailPage.tsx)).

The mentor review's finding 2 records the resulting ambiguity: a route named
`projectId` receives a file identity, and the selected location can differ from
the first location row. This design prep does not fix that bug; it records that
"project" on `main` means a file-scoped `project_file`, not a logical project.

### 2.3 Stage, progress, disposition, presence, and archive state

- **Stages:** migration 012 seeds five stages in order with only the last
  seeded stage terminal (`ws_finished`, built-in key `finished`,
  `is_terminal = 1`) and all seeded stages non-archived
  ([012_board_workflow.sql:37-44](../../../crates/storage-sqlite/migrations/012_board_workflow.sql)).
  Migration 013 makes custom stages possible with nullable built-in keys;
  custom stages are created with `is_terminal = 0` and `is_archived_stage = 0`
  ([board.rs:299-325](../../../crates/storage-sqlite/src/board.rs)). Migration
  019 renames untouched legacy built-in labels to the English defaults Idea,
  Sketch, Arrangement, Mix, and Finalized while preserving user renames and
  custom names ([019_english_board_stage_names.sql:14-26](../../../crates/storage-sqlite/migrations/019_english_board_stage_names.sql)).
  Renaming a stage never changes its flags; deleting a referenced stage
  requires a replacement stage and reassigns referencing rows in one
  transaction ([board.rs:407-478](../../../crates/storage-sqlite/src/board.rs)).
- **Terminal behavior:** storage does not block moves into or out of a terminal
  stage. The terminal flag changes presentation only: Board cards in a terminal
  stage show "Open Library" instead of "Advance to ...", and the client keeps
  `isTerminal` authoritative even when the terminal lane is reordered mid-row
  ([BoardPage.tsx:1767-1791](../../../apps/client/src/board/BoardPage.tsx),
  [BoardPage.test.tsx:1774-1811](../../../apps/client/src/board/BoardPage.test.tsx)).
  Board settings shows a non-interactive "Terminal" label
  ([BoardSettings.tsx:503-520](../../../apps/client/src/board/BoardSettings.tsx)).
  `is_archived_stage` stays in storage but is deliberately not exposed on the
  Board response because archived-stage behavior does not exist
  ([foundation/board.rs:139-145](../../../apps/desktop/src-tauri/src/foundation/board.rs),
  [DATA_MODEL.md:485-487](../../../DATA_MODEL.md#identity-and-workflow)).
- **Progress:** `progress_percent` is nullable manual input from 0 through 100
  ([012_board_workflow.sql:25-27](../../../crates/storage-sqlite/migrations/012_board_workflow.sql)).
  It is never inferred from parser facts, advancing a stage preserves it
  ([board.rs:484-525](../../../crates/storage-sqlite/src/board.rs)), and its
  "Not set" display is distinct from zero
  ([BoardPage.tsx:1482-1485,1584-1592](../../../apps/client/src/board/BoardPage.tsx)).
  Reaching 100 has no completion side effect.
- **Disposition and archive:** quick fields support only `normal`, `abandoned`,
  and `deprecated`; `"done"` is rejected
  ([017_board_quick_fields.sql:50-52](../../../crates/storage-sqlite/migrations/017_board_quick_fields.sql),
  [board.rs:179-181](../../../crates/storage-sqlite/src/board.rs)). Archived is
  distinct from abandoned and deleted in the logical model
  ([DATA_MODEL.md:389](../../../DATA_MODEL.md#modeling-principles)), but no
  archive column or command is shipped.
- **File presence:** `file_location.presence` is only `present` or `missing`
  ([004_scan_publication.sql:36-37](../../../crates/storage-sqlite/migrations/004_scan_publication.sql));
  root availability (`available`, `unavailable`, `unknown`) is separate on
  `scan_root` ([002_scan_roots.sql:1-12](../../../crates/storage-sqlite/migrations/002_scan_roots.sql)).
  Missing is reversible and never deletes a file row or file. Removing a root
  detaches its locations rather than deleting history; detached locations are
  excluded from Board and Detail reads
  ([publication.rs:1666-1679](../../../crates/storage-sqlite/src/publication.rs),
  [board.rs:907,961](../../../crates/storage-sqlite/src/board.rs)).
- **Completion-like summaries:** the only shipped derived summary is the
  per-file task checklist (`total_count`, `completed_count`), never stored
  ([tasks.rs:51-58,122-131](../../../crates/storage-sqlite/src/tasks.rs)).
  There is no project-level completion state, no release completion, and no
  "ready" calculation.

### 2.4 Release completion and "has audio" at the prep baseline

No release model existed on the original prep baseline, so there was no release
completion behavior to preserve then. Migration 033 now adds release and
membership storage plus derived readiness reads. The logical `release` and
`release_track` fields in
[DATA_MODEL.md:666-688](../../../DATA_MODEL.md#releases-and-artwork) are
proposals only.

Phase 7 audio exports are only partially implemented on `main`: migration 020
and PR #510 ship metadata-only export enumeration (`exported_audio` and
`export_location` tables plus enumeration storage/commands), with no
`export_association` table, matcher, confirmation command, media protocol, or
player yet ([DATA_MODEL.md:690-742](../../../DATA_MODEL.md#exports-and-playback)).
The
[accepted Phase 7 media threat model](https://github.com/guilhermebmichelin-create/fruitboard/pull/498)
records the owner's 15 December 2026 acceptance (amended A1-A8); enumeration
does not read audio content or establish an export association. Therefore
"has audio" cannot be computed from stored data on `main`. The only related
logical definition is
[DATA_MODEL.md:733-739](../../../DATA_MODEL.md#exports-and-playback):
`export_association` is file-scoped with states `suggested`, `confirmed`, and
`rejected`; only an explicit manual confirmation is authoritative, and the
accepted Phase 7 model separates association decisions from export presence and
requires renewed confirmation when a file identity changes. FLP sample
references are not exports and do not establish audio availability.

### 2.5 Board filtering, tags, and genre at the prep baseline

**What existed at the decision-prep baseline:** Board filtering was client-side over the bounded Board
snapshot. `BoardFilters` carries `search`, `presence`, `stageId`,
`favoritesOnly`, and `tags`
([contracts.ts:162-168](../../../apps/client/src/board/contracts.ts)); it has
no album/release, genre, or native filter field. `BoardPage` builds those
filters from React-local state
([BoardPage.tsx:192-196](../../../apps/client/src/board/BoardPage.tsx)), runs
`applyBoardFilters` and `sortBoardProjects` over the loaded `data.projects`,
then groups the result
([BoardPage.tsx:272-310](../../../apps/client/src/board/BoardPage.tsx)).
Filter state is not persisted: it lives in component-local state, and
`clearFilters` resets all drafts/selects while `clearFiltersAndFocusSearch`
also returns focus to search
([BoardPage.tsx:192-196,823-834](../../../apps/client/src/board/BoardPage.tsx)).

**Existing controls (English copy):** "Find a project" search ("Name or
folder..."), "File status" (All/Present/Missing), "Stage", "Filter tags" with
a datalist of loaded tags, "Sort by", "Direction", and "Favorites only", plus
"Clear filters" ([BoardPage.tsx:980-1110](../../../apps/client/src/board/BoardPage.tsx)).
Search is case-insensitive over filename and relative path
([contracts.ts:871,889-893](../../../apps/client/src/board/contracts.ts)).
Tags are split on commas, normalized to lowercase, and require every wanted
tag (AND semantics) ([BoardPage.tsx:183-188](../../../apps/client/src/board/BoardPage.tsx),
[contracts.ts:872-888](../../../apps/client/src/board/contracts.ts)); tag
options come from the loaded cards
([contracts.ts:897-910](../../../apps/client/src/board/contracts.ts)).
Combined filters already compose with AND across categories
([BoardPage.test.tsx:145-183](../../../apps/client/src/board/BoardPage.test.tsx)).

**What exists in storage:** tags are per physical file, not per logical
project: `tag` and `project_file_tag` keyed by `project_file_id` in migration
017 ([017_board_quick_fields.sql:18-32](../../../crates/storage-sqlite/migrations/017_board_quick_fields.sql)).
`read_board` returns at most `BOARD_CARDS_PER_COLUMN_LIMIT = 100` locations per
effective lane, loads tags with a second lookup per listed card, and returns
exact unfiltered per-lane totals
([board.rs:36,875-986](../../../crates/storage-sqlite/src/board.rs)); the
desktop response exposes `cardLimit: 100`
([foundation/board.rs:633](../../../apps/desktop/src-tauri/src/foundation/board.rs)).
The Board cards expose `tags` but no genre or release field
([contracts.ts:59-78](../../../apps/client/src/board/contracts.ts)).

**What did not exist at the decision-prep baseline:** there was no `release`,
`release_track`, `album`, or genre table/column/command/UI in the shipped code
or migrations 001-020
([migrations.rs:5-106](../../../crates/storage-sqlite/src/migrations.rs));
migration 020 adds only metadata-only export enumeration
(`exported_audio`/`export_location`). Genre appears only as a logical proposal
in
[DATA_MODEL.md:432-438,475,563](../../../DATA_MODEL.md#provenance-and-effective-values)
(`project.genre`/`subgenre` manual fields and extracted metadata) and as an
unimplemented parser expectation in
[FLP_PARSER.md:452](../../../FLP_PARSER.md). No genre filter, album/release
filter, or genre field can be assumed to exist on `main`.

**Lane counts and filter scope today:** when any filter is active, each lane
header shows `${cards.length} matches in {lane}` and the summary shows
`N matches` and `M projects on the board` separated by a middle dot
(`U+00B7`) with spaces on both sides, not an ASCII hyphen; unfiltered counts
are the native lane totals (`total` or `listed/total` when bounded)
([BoardPage.tsx:1081-1100,1178-1223](../../../apps/client/src/board/BoardPage.tsx)).
Because filters run only on cards returned in the bounded snapshot, a lane
with more than 100 projects hides the rest from every filter; the UI warns
"Filters search listed cards only" or "No matches in listed cards"
([BoardPage.tsx:960-964,1135-1148](../../../apps/client/src/board/BoardPage.tsx)).
That limit is directly relevant to the owner's 600-project scenario.

## 3. Decision 1 - Project grouping rules

### 3.1 The sub-questions

1. **Membership owner:** does a release track reference a logical `project` or
   a `project_file`?
2. **Formation rule:** how are files grouped into logical projects, and what is
   automatic versus explicit?
3. **Preservation:** what happens to Board state, notes/journal/tasks/tags/
   activity, file-scoped export decisions, and release memberships on merge and
   split?
4. **Membership constraints:** ordering, uniqueness, removal, re-add, and
   conflict behavior when regrouping.

### 3.2 Options for membership owner and grouping prerequisite

| Option | Rule | Trade-offs |
| --- | --- | --- |
| **G1 - Minimal logical project spine before release rows (recommended; owner-decided 15 December 2026 with tag/flag user-facing logic)** | Add the logical `project` entity with a stable UUIDv7; backfill one ungrouped project per existing `project_file`; `project_file` belongs to one project; release tracks reference `project_id`. Support explicit manual duplicate/branch and merge/unmerge with reversible history. Automatic suggestions, scoring, and evidence UI remain optional/separate Phase 4 work and never auto-merge. User-facing album/genre allocation is a per-project flag/tag, not a grouping ceremony. | Matches ADR-004, ARCHITECTURE, and DATA_MODEL; release membership survives future grouping; one live membership constraint is enforceable from the first schema. Cost: a prerequisite model/migration slice touching existing file-keyed reads/writes, plus explicit merge/unmerge history and upgrade/regroup tests before release rows can land. |
| **G2 - File-scoped templates first (`release_track.project_file_id`)** | Ship releases against `project_file_id` now and migrate tracks to logical projects later. | Fastest visible release feature and no prerequisite grouping slice. But contradicts `DATA_MODEL.md:673-676` and ADR-004's project/file separation; a track is tied to one FLP version; when grouping lands, multiple memberships may collide or need deduplication; readiness, exports, and notes stay file-scoped and require a second migration and UI rework. Not recommended. |
| **G3 - Wait for full Phase 4 identity and versions** | Complete all Phase 4 items (filename normalization, suggestions, evidence scoring, confirm/reject, merge/split, version history UI) before adding release rows. | Strict roadmap ordering and richest grouping. Defers Phase 8 behind the matching/evidence engine and UI; release membership itself needs only ownership plus explicit merge/split, not automatic matching. Recommend only if the owner wants Phase 4 fully accepted first. |

### 3.3 Grouping rule set (G1 owner-decided 15 December 2026)

G1 is owner-decided; the rule set below remains the implementation baseline with
the owner decisions noted inline:

- **G-R1 - Unit of membership.** Releases contain ordered memberships to
  logical projects (`release_track.project_id`), never to paths or locations.
  A `project_file` belongs to exactly one logical project at a time; hardlink
  aliases and multiple paths remain separate `file_location` rows of the same
  `project_file`.
- **G-R2 - Default grouping.** Discovery starts each file as its own ungrouped
  logical project. No automatic signal moves a file, merges projects, or adds
  release membership; ADR-004 and ARCHITECTURE allow suggestions only as
  explicit review input. Manual merge, duplicate/branch, and unmerge are
  explicit operations with reversible history. If suggestions are not yet
  built, releases still work on the one-project-per-file default.
- **G-R3 - Merge.** A merge chooses a surviving project (its stable ID stays);
  moved files are reassigned to it. No file is left in two projects. Preserve
  all existing user data: Board cells, notes, journal entries and revisions,
  tasks, tags, and activity records are never silently discarded; conflicting
  project-level values (stage, progress, rating, priority, favorite,
  disposition, release settings) require an explicit owner-defined rule or
  confirmation, with the previous values kept in merge history for undo.
  Owner-decided P8-D3: the merged project keeps the Board state of the most
  current version (for example V2), and merging keeps the previous Board state
  values in reversible history so the merge can be undone and the old state
  restored. Release memberships move with their project subject to G-R5.
- **G-R4 - Duplicate/branch and unmerge.** Owner-decided P8-D4: the forward
  operation is duplicate/branch, copying the current state (Board state, notes,
  tasks, tags) so the copy diverges independently; a generalized "split" does
  not exist. Unmerge/undo of a unification restores each project's exact
  pre-merge state (stage, progress, rating, priority, favorite, disposition,
  notes, journal, tasks, tags, activity). The earlier split recommendation is
  superseded.
- **G-R5 - Release membership and ordering.** `release_track` rows carry
  `release_id`, `project_id`, a stable `rank_key` (plus optional display track
  number); a live unique constraint enforces one live membership per
  `(release_id, project_id)` while allowing one project in many releases.
  Removal deletes/retires only the membership, never the project, file, or
  export association; undo restores membership and rank. Reorder is a single
  atomic operation whose order survives restart, backup, and restore. Owner
  decided P8-D14: a project MAY belong to several albums/releases (M:N model,
  no primary album). Owner decided P8-D15: setting the album flag adds the
  project to the album at the END of the track list (next rank/track number),
  and the user reorders afterwards; clearing the flag removes the membership.
  Owner decided P8-D5: when two versions of the same song in one album merge
  into one track, the merged track keeps the rank/position of the album version
  (the user-picked version); the album shows the song once and lists its
  versions.
- **G-R6 - File-specific export decisions.** Once Phase 7 exists,
  `export_association` stays keyed to `project_file_id` as designed; grouping
  and splitting never rewrite, copy, or delete confirmed/rejected decisions or
  their provenance. Export decisions travel with their file when the file moves
  between projects. Owner decision P8-D7: whether a track needs confirmed audio
  is the USER's decision, not a hard rule; sometimes the user wants no exported
  audio required. Readiness is independent of audio by default; "Has audio" is
  shown separately, and the scope of that choice (per release versus global) is
  an implementation detail to settle later. Project- or release-level audio
  summaries, if later added, aggregate from the files
  currently assigned to the logical project; export presence and association
  state remain separate facts.

### 3.4 Reasoning for the recommendation

Release membership is a promise about a song/work, not about one `.flp` path.
ADR-004 already fixes the three-level identity, and `DATA_MODEL.md` explicitly
keys `release_track` by `project_id`. Building releases on `project_file_id`
would make every later grouping change a data migration and would make
"one project in two releases" ambiguous. G1 limits the prerequisite to the
minimum needed for correct ownership and explicit reversible grouping; G3 is
safe but ties Phase 8 to Phase 4's matching and evidence scope. On 15 December
2026 the owner chose G1 technically while directing that user-facing album and
genre allocation stays a per-project flag/tag rather than a heavyweight
grouping ceremony, as recorded in section 5. G2 and G3 are no longer the
implementation baseline.

## 4. Decision 2 - Release completion rules

### 4.1 Terms and distinct facts

Recommended vocabulary (all English UI copy):

- **Active track:** a live `release_track` membership that is not archived.
- **Archived member / archived track:** a project in the single Archived status
  (Cancelled and Archived are one status, Archived) or an album track archived
  with the project. It stays in its albums as an archived member, remains
  visible and ordered, never counts as ready, and is removed from an album
  manually by the user if they want it out.
- **Track ready:** an active track whose project satisfies the readiness rule.
- **Release empty:** zero active tracks, whether the release has no tracks at
  all or all its tracks are archived.
- **Release ready:** at least one active track and every active track ready.
- **Release not ready:** at least one active track and at least one active
  track not ready, with each blocking reason shown.
- **Has audio (separate fact):** once Phase 7 exists, at least one project file
  has a confirmed export association AND the export is currently available/
  verified. Suggested matches, rejected associations, missing exports, changed
  identity requiring re-confirmation, and FLP sample references do not count as
  available audio.
- **Progress (separate fact):** the manual nullable 0-100 value on the project/
  file. Not set is not zero and not complete; 100 does not imply ready.

### 4.2 Signal rules: options, trade-offs, and recommendation

#### Terminal stages

Options:

- **T1 - Use `workflow_stage.is_terminal` (recommended).** A project satisfies
  the stage condition when its current workflow stage has `is_terminal = true`.
  This survives renaming and reordering. Consequence today: only the seeded
  Finalized stage is terminal; custom stages are created non-terminal. Owner
  decision P8-D11: only Finalized counts as ready; custom workflow stages
  cannot become terminal for release readiness (no custom terminal toggle).
- **T2 - Hard-code the seeded Finalized stage or built-in key.** Fragile if the
  built-in stage is renamed, reordered, or deleted/replaced.
- **T3 - Use the last lane by rank.** Wrong when a terminal lane is moved
  mid-row or when a non-terminal custom lane is appended at the end; current
  Board behavior explicitly treats `isTerminal` as authoritative instead
  ([BoardPage.test.tsx:1774-1811](../../../apps/client/src/board/BoardPage.test.tsx)).
- **T4 - Add a separate release-only done flag.** Duplicates workflow state and
  drifts from the Board; not present in `DATA_MODEL.md` release/track fields.

Recommendation: T1. Terminal is a workflow configuration fact, not a stage
name or position. Stage deletion with replacement already moves referencing
rows and emits `stage_changed`; readiness must read the resulting stage flag
rather than cached names. Owner decision P8-D11: only Finalized counts as
ready; custom workflow stages cannot become terminal for release readiness (no
custom terminal toggle).

**Superseding owner decision (Gui, 2026-12-16):** The T2 deletion/replacement
scenario and the stage-deletion recommendation above are preserved as
historical wording. They are superseded by the rule that the built-in Finalized
stage is protected from deletion but may be renamed; only Finalized counts as
ready, and custom stages cannot become terminal. The deletion guard is tracked
in #800.

#### Missing files and source availability

The shipped model has `present`/`missing` per `file_location`; root availability
is separate and detached locations can disappear from Board/Detail when a root
is removed. Options:

- **M1 - At least one present location of any project file (recommended for
  v1).** A track's source is available when at least one active `file_location`
  of at least one `project_file` belonging to the project has
  `presence = present`. If none is present, the track is not ready with reason
  "Source missing". Missing one alias/version is shown as a warning count, not
  a blocker. Root unavailable or detached-only data is shown as unverified/
  unavailable, not silently treated as present.
- **M2 - Every file and every location present.** Any missing old version or
  alias blocks release readiness; noisy and can block on superseded versions.
- **M3 - Only a durable selected/current file counts.** Precise if the project
  has a user-chosen `current_file_id` (proposed at
  [DATA_MODEL.md:477](../../../DATA_MODEL.md#identity-and-workflow), not
  shipped); requires adding durable current-file selection before readiness can
  use it.
- **M4 - Missing is an informational warning only.** A release could claim
  ready while no source file can be found; not recommended.

Recommendation: M1 for v1, with visible missing/partial and freshness detail.
Once a durable current-file pointer exists, M3 can be adopted as a refinement.
Missing files never remove the track, change its rank, or count as ready.

#### Archived tracks

"Archived" is not currently implemented for either project files or release
tracks; `project.archived_at_ms` is proposed and `is_archived_stage` is stored
but not exposed. `disposition` (`abandoned`/`deprecated`) is shipped per file
and is distinct from archived ([DATA_MODEL.md:389,473-474](../../../DATA_MODEL.md#identity-and-workflow)).
Options:

- **A1 - Explicit release-track archived state, excluded from readiness
  (recommended).** A membership can be marked archived; it stays in the release
  list in its order with an Archived label, is counted separately, and is not
  in the active denominator or blocker set. Restoring it returns it to the
  active count at its prior rank. All-archived releases are Empty, not ready.
- **A2 - Archived tracks still block readiness.** Simple (no new state), but
  archived material prevents a release from ever being ready until removed.
- **A3 - Project disposition/archive automatically archives release tracks.**
  Couples Board disposition to release semantics, may silently change a
  release when a project is set to abandoned/deprecated, and loses the
  distinction between a withdrawn track and a removed project. If chosen,
  require explicit confirmation and show the project's disposition separately.

Recommendation: A1. Owner decisions P8-D6 and P8-D11 settle the archive
model: there is one Archived status (Cancelled and Archived are one status,
Archived); an archived project stays in its albums as an archived member and
never counts as ready, and the user removes it from an album manually if they
want it out. Project archive and album archive are separate; archiving an album
does NOT cascade to its projects, and tracks stay active on the Board.

#### Zero tracks

Options:

- **Z1 - Empty state, never ready/complete (recommended).** Zero active tracks
  (including zero total or all archived) renders a distinct "No active tracks"/
  "No tracks yet" state, not "0 of 0 ready" and not "All tracks ready". A
  release requires at least one active track plus all active tracks ready for
  the Ready state.
- **Z2 - Vacuously ready/100% complete.** Mathematically convenient but
  misleading product copy; a draft release with no tracks is not release-ready.
- **Z3 - Reject saving or showing an empty release.** Blocks valid drafting
  workflows; releases should be creatable empty and show guidance to add a
  track.

Recommendation: Z1. Owner decision P8-D9: an album with zero tracks is not
ready and an album whose tracks are all archived is NOT ready; archived
membership never counts as ready.

#### Readiness versus "has audio" and "100% progress"

- **Progress:** never gate, replace, or average into readiness. A manual 100%
  value on a non-terminal stage is not ready; a terminal project with progress
  unset or 43% can still be ready. Show progress as a separate per-track fact
  if useful; do not present an aggregate percentage as completion.
- **Audio:** show "Has audio" as a separate facet/count once Phase 7 exists.
  Owner decision P8-D7: whether a track needs confirmed audio is the USER's
  decision, not a hard rule; sometimes the user wants no exported audio
  required. Readiness is independent of audio by default, so readiness is not
  conflated with "has audio" and remains implementable before or independently
  of Phase 7. "Has audio" is shown separately. The scope of that choice (per
  release versus global) is an implementation detail to settle later.

#### Derived versus stored completion

- **S1 - Derived on read (recommended).** Completion summary counts active,
  ready, not-ready by reason, archived, and (separately when available) audio
  states from current rows; no persisted release completion flag. Avoids stale
  completion when stage/presence changes and matches the existing derived task
  summary pattern.
- **S2 - Stored manual completion/override.** Allows marking a release complete
  despite blockers, but drifts when facts change and adds unmodeled state and
  sync questions. Could be added later as an explicit owner decision; not
  recommended for the first slice.

### 4.3 Completion rule set (owner-decided 15 December 2026)

For every track, evaluate independently:

1. **Terminal:** the project's current workflow stage has `is_terminal = true`.
   Only Finalized counts as ready; custom workflow stages cannot become terminal
   for release readiness (no custom terminal toggle).
2. **Source available:** at least one active file location of the project has
   `presence = present` (or owner-selected current-file variant once shipped).
3. **Archived:** there is one Archived status (Cancelled and Archived are one
   status, Archived); an archived project stays in its albums as an archived
   member and never counts as ready; the user removes it from an album manually
   if they want it out.
4. **Track ready** iff terminal AND source available AND not archived. Whether
   a track needs confirmed audio is the USER's decision, not a hard rule;
   readiness is independent of audio by default and "Has audio" is shown
   separately. The scope of that choice (per release versus global) is an
   implementation detail to settle later.
5. **Blocking reasons shown per active track** when not ready: "Stage not
   terminal" and/or "Source missing/unavailable"; a track can show both.
   Archived members are labeled "Archived" and never count as ready.
6. **Release summary:** completion is derived on read from the tracks. An album
   with zero tracks is not ready; an album whose tracks are all archived is NOT
   ready; archived membership never counts as ready. Show active ready count,
   active total, archived count, and missing/freshness note; never claim
   completion from progress or from audio presence alone. When Phase 7 data
   exists, show a separate "Has audio" count and any missing/changed export
   warning without folding it into readiness unless the user has chosen to
   require confirmed audio (scope per release versus global settled later).

### 4.4 Worked examples (English copy only)

| Release state | Active tracks | Archived | Progress | Audio fact | Result |
| --- | --- | --- | --- | --- | --- |
| New draft | 0 | 0 | n/a | n/a | Empty: "No tracks yet"; not ready |
| Ready set | 3 ready | 0 | 100%, 40%, unset | confirmed on 2 of 3 | Ready 3 of 3; "Has audio 2 of 3" shown separately |
| Work in progress | 2 ready, 1 in Mix | 0 | varied | 3 of 3 | Not ready 2 of 3; reason "Stage not terminal" |
| Missing source | 2 ready, 1 finalized but no present location | 0 | 100% on all | confirmed previously | Not ready 2 of 3; reason "Source missing"; track kept in order |
| Archived B-side | 2 ready | 1 | n/a | 2 of 2 | Ready 2 of 2 active; "1 archived" shown separately |
| All archived | 0 | 2 | n/a | n/a | Empty: "No active tracks"; not ready |
| Progress 100 only | 1 in Mix with progress 100 | 0 | 100% | none | Not ready: "Stage not terminal"; progress shown separately, not completion |

## 5. Board filters, Board interaction, and per-project album/genre flags (owner decisions, 15 December 2026)

The owner's 15 December 2026 voice-call direction addresses a Board with
hundreds of projects (for example 600), where a Kanban without filters becomes
visually polluted. The Board needs filters for album/release, musical genre,
and tags. This belongs primarily in Phase 8 releases views and also applies
wherever the Board exists in the plan: Phase 5 (Kanban and combined
filter/query model), Phase 6 (responsive/accessibility polish), and Phase 8
(release views). [ROADMAP.md](../../../ROADMAP.md) records the requirement in
each of those phases. The same call decided a one-click Board edit interaction
(section 5.4).

### 5.1 Owner-decided allocation model

- **P8-D1 is owner-decided (15 December 2026): G1 technical spine plus
  tag/flag user-facing logic.** Implementation follows the recommended G1
  minimal logical project spine (logical `project`, release tracks reference
  `project_id`, explicit reversible grouping). User-facing allocation must
  use a tag/flag model, not a heavyweight grouping ceremony.
- **Album allocation:** a project is allocated to an album/release by a flag
  saying that the project belongs to that album. P8-D14: a project MAY belong
  to several albums/releases (M:N model, no primary album). P8-D15: setting the
  album flag adds the project to the album at the END of the track list (next
  rank/track number), and the user reorders afterwards; clearing the flag
  removes the membership.
- **Genre allocation:** one or more genres are allocated to a project the same
  way, as flags/tags on the project. P8-D13: genre comes from the `.flp` Genre
  field (event `0xCE` / 206) when present, never guessed from filename or BPM;
  when the file has no genre, the user sets it manually via dropdown.
- **Tags:** existing user tags follow the same per-project flag/tag shape once
  the logical project spine lands; they are file-scoped on `main` today.
- **Archived status:** P8-D11: Cancelled and Archived are one status, Archived;
  there is no separate Cancelled stage. One Archived status applies; an
  archived project stays in its albums as an archived member, never counts as
  ready, and the user removes it from an album manually if they want it out.
- **Consequence for filters:** album, genre, and tag filters are all filters
  over per-project flags/tags. None of them introduces a separate grouping
  workflow.

### 5.2 Required Board filters

All proposed application copy is English only.

| Filter | Required behavior | Current availability / dependency |
| --- | --- | --- |
| Album/release | Show only projects flagged to the selected album/release. | No release model or album flag on `main`; arrives with Phase 8 G1 storage and release views. A project MAY belong to several albums/releases (M:N model, no primary album; P8-D14). Availability update (through #840): release model merged (#820/#824, migrations 033–035); full-store album/genre/tag filtering merged (#834); FLP genre carried (#825) and displayed (#840). |
| Genre | Show only projects carrying the selected genre. | No genre filter on `main`; genre comes from the `.flp` Genre field (event `0xCE` / 206) when present, never guessed from filename or BPM, with a manual dropdown when the file has no genre (P8-D13). Availability update (through #840): release model merged (#820/#824, migrations 033–035); full-store album/genre/tag filtering merged (#834); FLP genre carried (#825) and displayed (#840). |
| Tags | Show only projects carrying the selected tag(s). | Per-file `project_file_tag` exists today; extend the existing Board tag filter to logical projects and the new filter bar. |
| Combined | Album/release, genre, tags, and existing search/file-status/stage/favorites filters compose with AND semantics across categories. Within a category (album, genre, tags), multi-value semantics is user-selectable AND (all of these) vs OR (any of these), default AND (P8-D17). | Extend `BoardFilters` and any native filter query; today only client-side search/presence/stage/favorites/tags exist. |

Proposed application copy (English only): filter labels "Album", "Genre",
"Tags"; default options "All albums", "All genres"; results summary
"3 matches" and "148 projects on the board" separated by a middle dot
(`U+00B7`) with spaces on both sides, not an ASCII hyphen, when filtered;
per-lane filtered count "3 matches"; empty lane "No matches here"; empty board
"No matching projects" with "Clear filters". Existing copy such as "Find a
project", "File status", "Stage", "Filter tags", and "Clear filters" remains.

### 5.3 Lane counts when a filter is active

- Every lane count and the results summary count only projects matching the
  active filters (for example "3 matches"), matching today's filtered
  behavior in [BoardPage.tsx:1081-1100,1178-1223](../../../apps/client/src/board/BoardPage.tsx).
- Unfiltered totals remain visible separately (for example "3 matches" and
  "148 projects on the board" separated by a middle dot, `U+00B7`);
  clearing filters restores the unfiltered lane totals.
- P8-D16: Board filters persist in the in-memory shell session and reset on
  app close/restart (PR #517); the remaining work was the expanded
  field/full-store model, merged in #573 and #834.
- Filtered lane counts must include matching projects beyond the bounded
  snapshot once album/release and genre filters ship. Today's 100-cards-per-
  lane ceiling means client-only filtering would miss cards in a 600-project
  lane; filtered reads/counts need to come from the native store (or a read
  contract that filters before the bound). The exact query/pagination
  contract is implementation work, not decided here.
- A lane with zero matching cards shows "No matches here" while a filter is
  active; this is distinct from "No projects here" when no filter is active.
  A bounded card list without matches shows the existing "No matches in
  listed cards" / "Filters search listed cards only" scope warning until the
  native filter read replaces it.

### 5.4 Board edit interaction: one-click editing (owner-decided 15 December 2026)

Editing a project on the Board must take ONE click, not two. There is no
expand-then-edit flow; the edit action is directly accessible on the card.

### 5.5 Owner decisions P8-D13 to P8-D17 (15 December 2026)

- **P8-D13 - Genre source:** genre comes from the `.flp` Genre field (event
  `0xCE` / 206) when present, never guessed from filename or BPM; when the file
  has no genre, the user sets it manually via dropdown.
- **P8-D14 - Multiple albums:** a project MAY belong to several
  albums/releases (M:N model, no primary album).
- **P8-D15 - Album flag membership and ordering:** setting the album flag adds
  the project to the album at the END of the track list (next rank/track
  number), and the user reorders afterwards; clearing the flag removes the
  membership.
- **P8-D16 - Filter persistence:** Board filters persist across in-app
  navigation within a session and reset on app close/restart.
- **P8-D17 - Multi-value filter semantics:** within a category (album, genre,
  tags), multi-value semantics is USER-SELECTABLE - AND (all of these) vs OR
  (any of these), default AND; AND across categories.

The separate storage-shape details from the earlier open question (whether
album flags, genre flags, and user tags share one table, plus normalization,
case, tag deletion, and orphan cleanup) remain implementation work, not
product decisions recorded on the call.

### 5.6 Recommended rule set in brief

- **Grouping:** logical `project` owns release membership; one file belongs to
  one project; default is one project per discovered file; explicit manual
  merge/duplicate-branch/unmerge with reversible history, never automatic
  merging; preserve Board state, previous Board state values, and file-scoped
  export decisions; release tracks are ordered many-to-many with one live
  membership per project per release, stable rank, and reversible
  removal/undo; album flags add at the end of the track list and clearing the
  flag removes membership; merged tracks keep the rank of the user-picked album
  version; one project may belong to several albums (M:N, no primary album).
- **Completion:** derived on read; Track ready iff workflow stage is terminal
  (only Finalized counts as ready; custom stages cannot become terminal) AND
  source is available AND not archived. There is one Archived status (Cancelled
  and Archived are one status, Archived); archived projects stay as archived
  members of their albums, never count as ready, and are removed manually by
  the user. Zero-track and all-archived albums are not ready. Readiness is
  independent of manual progress and independent of audio by default; whether
  a track needs confirmed audio is the USER's decision, not a hard rule.
  "Has audio" is shown separately; the scope of that choice (per release versus
  global) is an implementation detail to settle later. Missing files block
  readiness but never delete tracks or alter order.
- **Board filters (owner decisions):** album/release, genre, and tag filters
  are filters over per-project flags/tags. Album allocation and one-or-more
  genre allocation use the same flag/tag model on top of the G1 logical
  project spine; genre comes from the `.flp` Genre field (event `0xCE` / 206)
  when present or the manual dropdown otherwise; filters compose with AND
  across categories; within a category the user selects AND or OR with default
  AND; filtered lane counts count only matching projects; filter state persists
  across in-app navigation within a session and resets on app close/restart.
- **Board interaction:** editing a project on the Board takes one click, with
  the edit action directly accessible on the card and no expand-then-edit flow.

## 6. Dependencies

- **Phase 7 checkpoint and implementation:** the mentor review says prepare
  Phase 8 on paper, then implement after the Phase 7 checkpoint. The accepted
  media threat model record is in PR #498; Phase 7 storage and player controls
  are not on `main` at this baseline. Owner decision P8-D7: whether a track
  needs confirmed audio is the USER's decision, not a hard rule; readiness is
  independent of audio by default, so it does not depend on Phase 7. Phase 7
  `export_association` and export presence supply the separate "Has audio"
  fact; the scope of that choice (per release versus global) is an
  implementation detail to settle later.
- **Logical project entity / grouping slice:** G1 is owner-decided and requires
  a prerequisite project spine (backfill one project per `project_file`,
  duplicate/branch, explicit unmerge with reversible history restoring previous
  Board state values and exact pre-merge project state, migration of
  file-scoped state per the preservation rules). G2 and G3 are no longer the
  implementation baseline.
- **Existing Board and Phase 5 state:** stages, quick fields, tags, notes,
  journal revisions, tasks, and activity currently key by `project_file_id`;
  any project spine must migrate or project them without losing current rows,
  and must keep the English stage display and custom-stage behavior intact.
- **File-scoped export decisions:** Phase 7 `export_association` is
  `project_file_id`-keyed by design and must survive grouping/splitting and
  root removal per the accepted Phase 7 rules. Release readiness must not
  rewrite those decisions.
- **Release cover ownership and artwork:** `DATA_MODEL.md:666-688` reserves
  `release.artwork_id` plus `artwork`/`asset_location`. Owner decided P8-D12:
  release cover and notes are release-scoped and separate from project artwork;
  the picked cover image is COPIED into Fruitboard's own storage (not a pointer
  to the original file), must match the streaming services' standard cover
  format exactly (numeric spec from a separate research PR, not recorded here),
  is removed with a remove button, is replaced by picking a new image over the
  old one, and is included in backup/restore. Cover implementation depends on
  that research PR's exact numbers, now recorded in
  [streaming album-cover standards](streaming-album-cover-standards.md), and
  `SECURITY.md:241-254`.
- **Migration and backup rules:** data-changing implementation needs forward
  migrations numbered against `main` plus all open migration-claiming PRs,
  backup-before-upgrade, rollback-on-failure, restore validation, and
  `DATA_MODEL.md` / sync classification updates before merge.
- **Board filter read contract:** filtered album/release, genre, and tag
  counts must cover all matching projects, not only the 100 cards per lane
  returned by the current bounded `read_board`; the filter UI and native read
  contract must be designed together.

## 7. Owner decisions (15 December 2026)

The owner decided P8-D1 through P8-D17 on the 15 December 2026 voice calls;
recommendations are not approvals. The original recommendations remain visible
below and in sections 3-5; where an owner decision differs, the recommendation
is marked superseded beside the decision. Full decisions, model rules, and
resolved sub-items are recorded in
[section 10](#10-owner-decisions-2026-12-15).

| ID | Product question | Options | Recommended | Status (2026-12-15) | Owner decision (Owner decision, voice call 2026-12-15) | Why it matters |
| --- | --- | --- | --- | --- | --- | --- |
| **P8-D1** | What owns release membership before release rows are added? | G1 minimal logical project spine; G2 file-scoped tracks now; G3 full Phase 4 first | G1 (technical spine confirmed; refined by owner decision 2026-12-15 with tag/flag user-facing logic) | Decided 2026-12-15 | Album allocation is a tag/flag on the project; genre allocation works the same way, one or multiple genres per project. Technical implementation follows recommended G1 (minimal logical project spine); user-facing logic MUST be the tag/flag model (lightweight flags, not a heavyweight grouping ceremony). (Owner decision, voice call 2026-12-15) | Determines schema, prerequisite ordering, and whether regrouping needs a remap migration |
| **P8-D2** | If G1, is the prerequisite limited to explicit merge/split with reversible history, with automatic suggestions deferred? | minimal explicit spine vs include suggestion engine first | Minimal explicit spine (confirmed by owner decision 2026-12-15) | Decided 2026-12-15 | Manual only for now; the suggestion engine is deferred. (Owner decision, voice call 2026-12-15) | Separates release ownership from Phase 4 matching scope; changes schedule |
| **P8-D3** | When merging projects with different Board state (stage, progress, rating, priority, favorite, disposition), how are conflicts resolved? | survive-target state with history/undo (recommended); require explicit field choice; keep separate until chosen | Explicit preservation rule with previous values in reversible history; merged project keeps the Board state of the most current version (owner-decided 2026-12-15). | Decided 2026-12-15 | On merge of versions of the same song, the merged project keeps the Board state of the MOST CURRENT version (e.g. V2), because it is the most up-to-date file and the one that counts. Merging keeps the previous Board state values in reversible history (merge can be undone, old state restored). (Owner decision, voice call 2026-12-15) | Required by proposal 6 "preserve existing Board state"; affects merge UI and history schema |
| **P8-D4** | On split, what Board/user state does the split-off project receive, and how are notes/journal/tasks/tags/activity preserved for both? | copy current project state; start unset/default while preserving history; explicit choice | Copy or explicit state with exact undo; forward operation is duplicate/branch, split only as unmerge/undo restoring pre-merge state (owner-decided 2026-12-15). | Decided 2026-12-15 | "Split" as a general operation does not make sense. Forward operation is DUPLICATE / BRANCH: a song goes in two directions and the user tries two versions; branched copy starts as a duplicate inheriting a copy of current state (Board state, notes, tasks, tags) and diverges independently. "Split" exists ONLY as undo of a previous unification: unmerging restores each project's exact pre-merge state (stage, progress, rating, priority, favorite, disposition, notes, journal, tasks, tags, activity). (Owner decision, voice call 2026-12-15) | Avoids silent loss of file-scoped history and defines reversible split |
| **P8-D5** | When merge/split collides with release membership (both projects in one release, or splitting a track), what happens? | block with conflict; explicit choice of surviving membership/rank; deterministic keep-original | Two versions of the same song in one album merge into one track; a branch of an album track enters the album as a version of the same song; album shows the song once and lists versions, user switches the album version; merged track keeps the rank/position of the album version (user-picked version) (owner-decided 2026-12-15). | Decided 2026-12-15 | (1) Two versions of the same song in the same album merge into one track. (2) A branch of an album track DOES enter the album as a version of the same song (same project cluster). The album shows the song once, listing its versions (V1, V2, V3...); one version is designated as the album's version, and the user can switch which version is the album version. (3) When two versions of the same song in one album merge into one track, the merged track keeps the rank/position of the album version (the user-picked version). (Owner decision, voice call 2026-12-15) | Enforces one live membership per project per release and stable order |
| **P8-D6** | Does "archived track" mean an explicit release-membership archive state, project disposition/archive, or both? | membership archive (recommended); project disposition auto-applies; archived blocks | Project archive archives the whole project and reflects as archived on the album track; archive album and archive projects are separate functions; archiving an album does NOT cascade to its projects and tracks stay active on the Board (owner-decided 2026-12-15). | Decided 2026-12-15 | Project side: archiving a project archives the WHOLE project (not just its membership in one album), and that archive reflects in the album too (the track shows as archived there). Archive is two distinct functionalities: archive an album, and archive projects separately. Archiving an album does NOT cascade to its projects; tracks stay active on the Board. (Owner decision, voice call 2026-12-15) | Changes completion counts, UI order, and whether Board disposition affects releases |
| **P8-D7** | Is confirmed audio required for Track ready? | workflow + source only with separate "Has audio" (recommended); audio-required from Phase 7 | Keep readiness independent of audio for v1; show Has audio separately; revisit after Phase 7 usage. **Refined and partly superseded by owner decision 2026-12-15:** user decides whether confirmed audio is required; readiness independent of audio by default; Has audio separate; scope of the choice is open. | Decided 2026-12-15; Open (scope per release vs global) | Whether a track needs confirmed audio is the USER's decision, not a hard rule; sometimes the user wants no exported audio required. Readiness is independent of audio by default; "Has audio" is shown separately. Scope of that choice (per release vs global) is an implementation detail to settle later. (Owner decision, voice call 2026-12-15) | Avoids coupling readiness to unshipped Phase 7 and keeps concepts distinct per mentor review |
| **P8-D8** | Which presence rule defines an available source for a multi-file project, and how do unavailable roots/offline states affect ready? | any present location (recommended v1); durable current file only; all files present; warning-only | Any present location v1; show unverified/partial explicitly; refine to current file later. **Superseded/reframed by owner decision 2026-12-15:** availability lists all versions found (exported audio versions with dates, newest first as suggestion); app never assumes final for audio or project; user picks master/current and final; Phase 7 matcher may order by recency as suggestion only. | Decided 2026-12-15 | Availability means listing ALL versions found: like the search for the project file (.flp), the app lists every exported audio version of that song/project (MP3, WAV, FLAC) with dates, newest first as a SUGGESTION. The app NEVER assumes which version is final, for audio or for the project itself; the USER picks the master/current version and the final version. Implication for the Phase 7 matcher: it may suggest ordered by recency, but the master/final pick stays with the user. (Owner decision, voice call 2026-12-15) | Determines "missing files" handling and whether readiness can claim certainty |
| **P8-D9** | Should zero-track and all-archived releases be Empty/not ready or allowed to appear ready? | Empty/not ready (recommended); vacuous ready; reject empty release | Empty/not ready with distinct "No tracks yet" / "No active tracks" copy; all-archived album is NOT ready and archived membership never counts as ready (owner-decided 2026-12-15). | Decided 2026-12-15 | An album with NO tracks is NOT ready. An album whose tracks are all archived is NOT ready; archived membership never counts as ready. (Owner decision, voice call 2026-12-15) | Prevents misleading completion claims |
| **P8-D10** | Is completion derived on read or stored as a manual release flag/override? | derived (recommended); stored manual flag; derived plus override later | Derived on read v1 (confirmed by owner decision 2026-12-15) | Decided 2026-12-15 | Release completion is DERIVED on read from the tracks: when all tracks are marked complete, the album is complete. (Owner decision, voice call 2026-12-15) | Affects schema, drift, sync, and whether blockers can be overridden |
| **P8-D11** | Must custom workflow stages be able to become terminal for release readiness? | keep seeded-only terminal flag for now; add terminal toggle to stage settings | Only Finalized counts as ready; custom stages cannot become terminal for release readiness (no custom terminal toggle); Cancelled and Archived are one status, Archived; archived project stays in its albums as archived member and never counts as ready (owner-decided 2026-12-15). | Decided 2026-12-15 | Only Finalized counts as ready; custom workflow stages cannot become terminal for release readiness (no custom terminal toggle). There is NO separate Cancelled stage: Cancelled and Archived are one status, Archived. An archived project stays in its albums as an archived member and never counts as ready; the user removes it from an album manually if they want it out. (Owner decision, voice call 2026-12-15) | Custom stages are currently always non-terminal, so readiness sees them as not ready |
| **P8-D12** | Release notes and cover ownership: is release cover release-scoped artwork (`release.artwork_id`) separate from project artwork, with local-only storage and removal/backup rules? | separate release-scoped artwork (per DATA_MODEL); reuse project artwork model; defer covers | Release-scoped cover and notes separate from project artwork; Project Detail album cross-link; cover copied into Fruitboard storage, streaming-service standard cover format, remove/replace, included in backup/restore (owner-decided 2026-12-15). | Decided 2026-12-15 | Album cover and notes are release-scoped, SEPARATE from project artwork. Cross-link: in the PROJECT's info (Project Detail), show the album info the project is associated with. The album cover image is COPIED into Fruitboard's own storage when the user picks it (not a pointer to the original file). The cover must match the streaming services' standard cover format exactly (Spotify/Apple Music/Tidal spec; exact numbers come from a separate research PR; record the rule, not the numbers). The user removes a cover with a remove button; replacing means picking a new image over the old one. The cover IS included in backup/restore. (Owner decision, voice call 2026-12-15) | Downstream per proposal 6 delivery order; not needed for model/reorder but blocks cover implementation |
| **P8-D13** | Where does musical genre come from for projects and genre filters? | FLP Genre field; guess from filename or BPM; manual dropdown only; FLP field with manual fallback | Genre comes from the .flp Genre field (event 0xCE / 206) when present, never guessed from filename or BPM; when the file has no genre, the user sets it manually via dropdown (owner-decided 2026-12-15). | Decided 2026-12-15 | Genre comes from the .flp Genre field (event 0xCE / 206) when present, never guessed from filename or BPM; when the file has no genre, the user sets it manually via dropdown. (Owner decision, voice call 2026-12-15) | Needed before a genre filter can read real data; no genre field/filter exists on `main` today |
| **P8-D14** | Can a project belong to several albums/releases, and if so is one album primary? | single album only; several albums with one primary; M:N with no primary album | M:N multiple album/release membership, no primary album (owner-decided 2026-12-15). | Decided 2026-12-15 | A project MAY belong to several albums/releases (M:N model, no primary album). (Owner decision, voice call 2026-12-15) | Determines membership schema, album views, and filter behavior |
| **P8-D15** | How does setting or clearing the album flag map to release_track membership, rank, and order? | append at end then user reorders; insert at chosen position; block on duplicate | Setting the album flag adds the project to the album at the END of the track list (next rank/track number), user reorders afterwards; clearing the flag removes the membership (owner-decided 2026-12-15). | Decided 2026-12-15 | Setting the album flag adds the project to the album at the END of the track list (next rank/track number), user reorders afterwards; clearing the flag removes the membership. (Owner decision, voice call 2026-12-15) | Keeps user-facing allocation simple without losing ordering correctness |
| **P8-D16** | Should Board filters persist across navigation/restart or reset on reload? | React-local reset (today); session persistence across in-app navigation and reset on app close/restart; persisted across restarts | Board filters persist across in-app navigation within a session and reset on app close/restart (owner-decided 2026-12-15). | Decided 2026-12-15 | Board filters persist across in-app navigation within a session and reset on app close/restart. (Owner decision, voice call 2026-12-15) | Changes UI state storage and user expectations on a large board |
| **P8-D17** | Within album, genre, or tags, does selecting several values use AND or OR? | AND only; OR only; user-selectable AND/OR with default AND | User-selectable AND (all of these) vs OR (any of these), default AND; AND across categories (owner-decided 2026-12-15). | Decided 2026-12-15 | Multi-value filter semantics within a category (album, genre, tags) is USER-SELECTABLE: AND (all of these) vs OR (any of these), default AND; AND across categories. (Owner decision, voice call 2026-12-15) | Determines filter copy and matching semantics |

## 8. Acceptance criteria

### For this prep document

- Current grouping, release-completion, and Board-filtering behavior on `main`
  is recorded with source and document references; proposed scope is not
  presented as shipped.
- Both rules and the Board plan have decision options with trade-offs, a
  clearly labeled recommendation, and every P8-D1 through P8-D17 decision
  recorded with its sub-items resolved.
- The owner's 15 December 2026 decisions are recorded: P8-D1 through P8-D17,
  including genre source, M:N album membership, album flag append/remove
  behavior, filter persistence, user-selectable AND/OR default AND, release
  cover copy/format/remove/backup rules, one Archived status with manual album
  removal and no archive cascade, release completion sub-items, and one-click
  Board editing.
- No application code, schema, migration, fixture, or local build is included;
  this is a documentation-only change.
- App copy examples are English only and no non-English copy appears in the
  document.
- Repository docs checks (markdown lint, privacy/policy checks, relative-link
  verification) pass; no local build or Cargo cache is needed under
  `DEVELOPMENT.md` build rules.

### For the later implementation (after owner decisions and Phase 7 checkpoint)

- **Model and upgrades:** forward schema and backup/restore tests cover every
  supported prior schema; existing rows and file-scoped state survive; release
  tracks enforce one live membership per `(release_id, project_id)` and stable
  rank; one project may belong to several releases (M:N, no primary album);
  setting the album flag appends at the end of the track list and clearing the
  flag removes membership; merging keeps the previous Board state values in
  reversible history and undo restores them; unmerging restores each project's
  exact pre-merge state; a merged track keeps the rank/position of the
  user-picked album version; grouping preserves confirmed/rejected export
  decisions; album archive does not cascade and cover storage is included in
  backup/restore.
- **Ordering and editing:** keyboard reorder, remove, and undo work with
  visible focus, accessible names/announcements, English-only copy, and order
  persists after restart; remove affects only membership; undo restores prior
  rank/membership; new album-flag additions append at the end before the user
  reorders.
- **Board interaction:** editing a project on the Board takes one click, with
  the edit action directly accessible on the card and no expand-then-edit
  flow.
- **Notes and cover ownership:** release notes and release-scoped cover
  ownership follow the owner's P8-D12 decision: the cover image is copied into
  Fruitboard's own storage (not a pointer), must match the streaming services'
  standard cover format exactly (numbers from the separate research PR,
  recorded in [streaming album-cover standards](streaming-album-cover-standards.md)),
  is removed with a remove button, is replaced by picking a new image over the
  old one, and is included in backup/restore; the Project Detail album-info
  cross-link is shown.
- **Summary and views:** zero-track, all-archived, archived-member,
  missing-source, non-terminal, stage-terminal, and multi-release cases render
  accurately; only Finalized counts as ready and custom stages cannot become
  terminal; there is one Archived status (Cancelled and Archived unified as
  Archived), archived projects stay as archived album members and never count
  as ready, and users remove them from albums manually; readiness remains
  distinct from progress and from "Has audio" shown separately; whether a track
  needs confirmed audio is the USER's decision, not a hard rule, with the
  choice scope (per release versus global) still open; missing data is never
  shown as ready.
- **Board filters (owner decisions):** Board provides album/release, genre,
  and tag filters over per-project flags/tags; genre comes from the `.flp`
  Genre field (event `0xCE` / 206) when present or the manual dropdown
  otherwise, never guessed from filename or BPM; combined filters compose with
  AND across categories; multi-value within a category is user-selectable
  AND/OR with default AND; filtered lane counts and summary count only matching
  projects across the full store (not only the bounded card snapshot);
  unfiltered totals stay distinct; clearing filters restores unfiltered
  totals; filter state persists across in-app navigation within a session and
  resets on app close/restart; English-only labels, empty, no-match, and
  bounded-read states are verified with keyboard/accessibility tests.
- **Evidence required by proposal 6:** tests for one project in two releases,
  reorder after restart, regrouping, merge/unmerge reversibility, backup and
  restore, and final-head CI and review evidence before merge.

## 9. File and document references

- Roadmap and identity decisions:
  [ROADMAP.md:23-27](../../../ROADMAP.md#phase-gates),
  [ROADMAP.md:293-303](../../../ROADMAP.md#phase-4-proposed-issues-and-prs),
  [ROADMAP.md:405-432](../../../ROADMAP.md#later-phase-issue-outlines),
  [ADR-004](../../adr/004-project-identity.md),
  [ARCHITECTURE.md:390-417](../../../ARCHITECTURE.md#project-and-version-identity),
  [ARCHITECTURE.md:443-460](../../../ARCHITECTURE.md#audio-export-discovery).
- Data model:
  [DATA_MODEL.md:59-81](../../../DATA_MODEL.md#implemented-local-foundation),
  [DATA_MODEL.md:222-225](../../../DATA_MODEL.md#implemented-local-foundation),
  [DATA_MODEL.md:380-396](../../../DATA_MODEL.md#modeling-principles),
  [DATA_MODEL.md:456-552](../../../DATA_MODEL.md#core-tables),
  [DATA_MODEL.md:666-742](../../../DATA_MODEL.md#releases-and-artwork),
  [DATA_MODEL.md:869-888](../../../DATA_MODEL.md#sync-classification).
- Shipped schema and storage behavior:
  [migrations.rs:5-106](../../../crates/storage-sqlite/src/migrations.rs),
  [004_scan_publication.sql](../../../crates/storage-sqlite/migrations/004_scan_publication.sql),
  [012_board_workflow.sql](../../../crates/storage-sqlite/migrations/012_board_workflow.sql),
  [013_board_stage_configuration.sql](../../../crates/storage-sqlite/migrations/013_board_stage_configuration.sql),
  [017_board_quick_fields.sql](../../../crates/storage-sqlite/migrations/017_board_quick_fields.sql),
  [019_english_board_stage_names.sql](../../../crates/storage-sqlite/migrations/019_english_board_stage_names.sql),
  [board.rs](../../../crates/storage-sqlite/src/board.rs),
  [publication.rs](../../../crates/storage-sqlite/src/publication.rs),
  [tasks.rs](../../../crates/storage-sqlite/src/tasks.rs).
- Application surfaces:
  [foundation/board.rs](../../../apps/desktop/src-tauri/src/foundation/board.rs),
  [router.tsx](../../../apps/client/src/app/router.tsx),
  [BoardPage.tsx](../../../apps/client/src/board/BoardPage.tsx),
  [BoardSettings.tsx](../../../apps/client/src/board/BoardSettings.tsx),
  [board/contracts.ts](../../../apps/client/src/board/contracts.ts),
  [ProjectDetailPage.tsx](../../../apps/client/src/project-detail/ProjectDetailPage.tsx),
  [LibraryPage.tsx](../../../apps/client/src/library/LibraryPage.tsx),
  [scan_console.rs](../../../apps/desktop/src-tauri/src/foundation/scan_console.rs).
- Related design and security docs:
  [project detail design](../project-detail-design/README.md),
  [project artwork design](../project-artwork-design/README.md),
  [SECURITY.md:241-254](../../../SECURITY.md#audio-and-artwork-decoding),
  accepted [Phase 7 media threat model record](https://github.com/guilhermebmichelin-create/fruitboard/pull/498).

## 10. Owner decisions 2026-12-15

On 15 December 2026 the owner decided P8-D1 through P8-D17 on the voice call.
Source for every decision in this section: Owner decision, voice call
2026-12-15. This section records each decision in full and keeps the earlier
recommendations visible; where a decision differs from a recommendation in
sections 3, 4, or 7, the recommendation is marked superseded beside the
decision in section 7 and remains unchanged in place. This remains a
documentation-only record: no code, schema, or migration changes.

### Model rules

- **Project versus album:** a PROJECT is the FL Studio file (`.flp`),
  representing a song; one song can have multiple versions (V1, V2). An ALBUM /
  RELEASE is a set of projects with ordered membership. Branching and merging
  apply to PROJECTS only, never to albums.
- **Project as a version cluster:** a project is a CLUSTER of versions. In an
  album, a song appears ONCE, with an indicator that it has multiple versions;
  the version breakdown only shows in Project Detail.
- **Merge scope:** merging only makes sense for different versions of the SAME
  song (for example V1 and V2 of one track); different songs are generally
  never merged.
- **Kanban filters:** filters by album/release, genre, and tags are filters
  over per-project flags/tags (P8-D1 logic).
- **Album membership (P8-D14):** a project MAY belong to several
  albums/releases (M:N model, no primary album).
- **Archived status (P8-D11):** Cancelled and Archived are one status,
  Archived; there is no separate Cancelled stage. An archived project stays in
  its albums as an archived member and never counts as ready; the user removes
  it from an album manually if they want it out.
- **Board card editing:** editing a project on the Board must take ONE click,
  not two; there is no expand-then-edit flow, and the edit action is directly
  accessible on the card.
- **Future ideal (deferred per P8-D2; future direction, not v1 scope):** the
  app itself identifies different versions of the same project at parse time:
  if two projects are identical or very similar, it recognizes them as the same
  project and groups them automatically. Reject/unmerge must exist alongside
  auto-grouping.

### P8-D1 - Album and genre allocation (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Album allocation is a tag/flag on the project.
- Genre allocation works the same way: one or multiple genres per project.
- Technical implementation follows the document's recommended G1 (minimal
  logical project spine).
- The user-facing logic MUST be the tag/flag model: lightweight flags, not a
  heavyweight grouping ceremony.
- Recommendation status: G1 technical spine confirmed; the user-facing tag/flag
  model is the owner refinement. The original G1/G2/G3 options remain visible
  in section 3.2 and section 7.

### P8-D2 - Manual only; suggestion engine deferred (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Manual only for now.
- The suggestion engine is deferred. The parse-time auto-grouping future ideal
  is recorded under Model rules as future direction, not v1 scope.
- Recommendation status: confirms the minimal explicit spine recommendation;
  automatic suggestions stay deferred.

### P8-D3 - Merge keeps the most current version's Board state with reversible history (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- On merge of versions of the same song, the merged project keeps the Board
  state of the MOST CURRENT version (for example V2).
- Rationale: it is the most up-to-date file, the one that counts.
- Merging keeps the previous Board state values in reversible history (merge
  can be undone, old state restored).
- Recommendation status: supersedes the recommended survive-target tie-break
  wording (target versus newest). The owner rule is recorded as stated: the
  most-current/newest version wins, and merge history/undo is decided. The
  original recommendation remains visible in section 7 marked superseded in
  part.

### P8-D4 - Duplicate/branch forward; split only as unmerge with exact restore (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- "Split" as a general operation does not make sense.
- The forward operation is DUPLICATE / BRANCH: a song goes in two directions
  and the user tries two versions. The branched copy starts as a duplicate: it
  inherits a copy of the current state (Board state, notes, tasks, tags) and
  diverges independently.
- "Split" exists ONLY as undo of a previous unification: the app auto-grouped
  two projects as the same song, the user disagrees, and separates them
  (rejects the unification suggestion).
- Unmerging restores each project's exact pre-merge state: stage, progress,
  rating, priority, favorite, disposition, notes, journal, tasks, tags, and
  activity.
- Recommendation status: supersedes the earlier split framing and G-R4 (copy
  current project state or start from unset defaults for the split-off
  project). The original recommendation remains visible in sections 3.3 and 7
  marked superseded.

### P8-D5 - Versions in an album, album version selection, and merged rank (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Two versions of the same song in the same album merge into one track.
- A branch of an album track DOES enter the album as a version of the same song
  (same project cluster).
- The album shows the song once, listing its versions (V1, V2, V3...).
- One version is designated as the album's version, and the user can switch
  which version is the album version.
- When two versions of the same song in one album merge into one track, the
  merged track keeps the rank/position of the album version (the user-picked
  version).
- Recommendation status: supersedes the recommended block-or-explicit-choice
  rule in section 7/G-R5 for two versions of the same song in one release: the
  versions merge into one track, and a branch of an album track enters the
  album as a version. The original recommendation remains visible in sections
  3.3 and 7 marked superseded.

### P8-D6 - Project archive and album archive (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Archiving a project archives the WHOLE project (not just its membership in
  one album), and that archive reflects in the album too (the track shows as
  archived there).
- Archive consists of two distinct functionalities: archive an album, and
  archive projects separately.
- Archiving an album does NOT cascade to its projects; tracks stay active on
  the Board.
- Recommendation status: supersedes the recommended explicit
  release-membership-only archive framing (A1) for project archive behavior.
  The original A1 recommendation remains visible in sections 4.2 and 7 marked
  superseded in part.

### P8-D7 - User decides whether confirmed audio is required (Decided 2026-12-15; scope open)

Source: Owner decision, voice call 2026-12-15.

- Whether a track needs confirmed audio is the USER's decision, not a hard
  rule; sometimes the user wants no exported audio required.
- Readiness is independent of audio by default; "Has audio" is shown
  separately.
- The scope of that choice (per release versus global) is an implementation
  detail to settle later.
- Recommendation status: refines and partly supersedes the fixed "audio not
  required for v1" recommendation; the separate "Has audio" fact remains
  confirmed. The original recommendation remains visible in sections 4.2 and 7
  marked refined and partly superseded. Choice scope remains open.

### P8-D8 - Availability lists all versions; user picks master/current and final (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Availability means listing ALL versions found.
- Like the search for the project file (`.flp`), the app lists every exported
  audio version of that song/project (MP3, WAV, FLAC) with dates, newest first
  as a SUGGESTION.
- The app NEVER assumes which version is final, for audio or for the project
  itself; the USER picks the master/current version and the final version.
- Implication for the Phase 7 matcher: it may suggest ordered by recency, but
  the master/final pick stays with the user.
- Recommendation status: reframes and supersedes the document's
  availability/presence recommendation (M1) where it could imply the app
  determines the current/final version. The original recommendation remains
  visible in sections 4.2 and 7 marked superseded/reframed.

### P8-D9 - Zero-track and all-archived albums are not ready (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- An album with NO tracks is NOT ready.
- An album whose tracks are all archived is NOT ready; archived membership
  never counts as ready.
- Recommendation status: Z1 recommended Empty/not ready for both zero-track and
  all-archived albums; both halves are now owner-decided. The original Z1
  recommendation remains visible in sections 4.2 and 7 marked superseded in
  part.

### P8-D10 - Completion derived on read (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Release completion is DERIVED on read from the tracks: when all tracks are
  marked complete, the album is complete.
- Recommendation status: confirms the S1 derived-on-read recommendation; no
  stored manual completion flag or override was decided. The all-archived edge
  is decided under P8-D9.

### P8-D11 - Finalized only counts as ready; one Archived status (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Only Finalized counts as ready.
- Custom workflow stages cannot become terminal for release readiness (no
  custom terminal toggle).
- There is no separate Cancelled stage: Cancelled and Archived are one status,
  Archived.
- An archived project stays in its albums as an archived member and never
  counts as ready; the user removes it from an album manually if they want it
  out.
- Recommendation status: supersedes the T1 recommendation's allowance for
  custom terminal stages later and the earlier Cancelled-stage idea. The
  original T1 recommendation remains visible in sections 4.2 and 7 marked
  superseded in part.

### P8-D12 - Release-scoped cover and notes, local cover storage, and Project Detail cross-link (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Album cover and notes are release-scoped, SEPARATE from project artwork.
- Cross-link: in the PROJECT's info (Project Detail), show the album info the
  project is associated with.
- The album cover image is COPIED into Fruitboard's own storage when the user
  picks it (not a pointer to the original file).
- The cover must match the streaming services' standard cover format exactly
  (Spotify/Apple Music/Tidal spec - the exact numbers come from a separate
  research PR; record the rule, not the numbers).
- Cover format research record: [streaming album-cover standards](streaming-album-cover-standards.md)
  records the per-service and distributor requirements and a recommended
  Fruitboard validation profile, extending this decision without changing it.
- The user removes a cover with a remove button; replacing means picking a new
  image over the old one.
- The cover IS included in backup/restore.
- Recommendation status: confirms separate release-scoped ownership and adds
  the Project Detail album-info cross-link and the local copy, format, removal,
  replacement, and backup/restore rules.

### P8-D13 - Genre source (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Genre comes from the `.flp` Genre field (event `0xCE` / 206) when present,
  never guessed from filename or BPM.
- When the file has no genre, the user sets it manually via dropdown.
- Recommendation status: supersedes the open genre-source question and the
  earlier extracted-suggestion option; the exact parser/storage representation
  is implementation work.

### P8-D14 - Multiple album membership (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- A project MAY belong to several albums/releases (M:N model, no primary
  album).
- Recommendation status: supersedes the earlier single-album/primary-album open
  question. Whether album flags, genre flags, and user tags share one table,
  plus normalization, case, deletion, and orphan cleanup, remain
  implementation work rather than product decisions recorded on the call.

### P8-D15 - Album flag membership and ordering (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Setting the album flag adds the project to the album at the END of the track
  list (next rank/track number), and the user reorders afterwards.
- Clearing the flag removes the membership.
- Recommendation status: supersedes the open mapping question for the
  lightweight flag/toggle flow; membership and ordering use the G-R5 rules.

### P8-D16 - Board filter persistence (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Board filters persist across in-app navigation within a session and reset on
  app close/restart.
- Recommendation status: supersedes today's React-local reset on unmount; the
  session-state mechanism is implementation work.

### P8-D17 - Multi-value filter semantics (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Multi-value filter semantics within a category (album, genre, tags) is
  USER-SELECTABLE: AND (all of these) vs OR (any of these), default AND.
- AND applies across categories.
- Recommendation status: supersedes the earlier "keep AND unless usage says
  otherwise" recommendation and the open OR question.

### Board edit interaction (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Editing a project on the Board must take ONE click, not two.
- There is no expand-then-edit flow; the edit action is directly accessible on
  the card.

### Resolved sub-items from the 2026-12-15 voice call

The sub-items left open by the landed P8-D1 through P8-D12 record are resolved
as follows, except the P8-D7 scope choice recorded under Open sub-items:

- **P8-D3 - Merge undo/history:** merging keeps the previous Board state values
  in reversible history (merge can be undone, old state restored).
- **P8-D4 - Unmerge restore semantics:** unmerging restores each project's
  exact pre-merge state (stage, progress, rating, priority, favorite,
  disposition, notes, journal, tasks, tags, activity).
- **P8-D5 - Merged track rank:** when two versions of the same song in one
  album merge into one track, the merged track keeps the rank/position of the
  album version (the user-picked version).
- **P8-D6 - Album archive cascade:** archiving an album does NOT cascade to its
  projects; tracks stay active on the Board.
- **P8-D9 - All-archived album readiness:** an album whose tracks are all
  archived is NOT ready; archived membership never counts as ready.
- **P8-D11 - Cancelled/Archived:** there is no separate Cancelled stage;
  Cancelled and Archived are one status, Archived. An archived project stays in
  its albums as an archived member and never counts as ready; the user removes
  it from an album manually if they want it out.
- **P8-D12 - Cover/notes rules:** cover image is copied into Fruitboard's own
  storage (not a pointer), must match the streaming services' standard cover
  format exactly (numbers from a separate research PR, recorded in
  [streaming album-cover standards](streaming-album-cover-standards.md)), is
  removed with a remove button, is replaced by picking a new image over the old
  one, and is included in backup/restore; release notes and cover remain
  release-scoped and separate from project artwork.
- **Board edit interaction:** editing a project on the Board must take ONE
  click, not two; no expand-then-edit flow; the edit action is directly
  accessible on the card.

### Open sub-items from the 2026-12-15 voice call

Open sub-items from the 2026-12-15 voice call (not decided; do not assume a
default where marked undecided):

- **P8-D7 - Scope of audio requirement choice:** whether the user's choice to
  require confirmed audio is per release or global is an implementation detail
  to settle later.

### Remaining implementation details (not product decisions)

- Exact streaming-service cover format numbers come from the separate
  research record in [streaming album-cover standards](streaming-album-cover-standards.md);
  the rule is recorded here without inventing the numbers.
- Flag/tag table shape (shared versus separate typed tables), normalization,
  case, deletion, and orphan cleanup are implementation work.
- The native query/pagination contract that filters album/release, genre, and
  tag counts before the bounded card snapshot is implementation work.
- The session-state mechanism for Board filter persistence (P8-D16) is
  implementation work.
