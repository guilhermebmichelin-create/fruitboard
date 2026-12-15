# Phase 8 prep: project grouping and release completion rules

Status: **Decision prep only - owner decisions required; no code, schema, or
migration changes.**

Date: 15 December 2026. Source baseline: `origin/main` at `cf9457d8` (the
mentor review reviewed `8db0a1c`; `1f732a4` bumped `uuid`, and the `regex` bump
`#445` merged as `cf9457d8` before this document was authored). This document
prepares the two product rules required before Phase 8 implementation, following
proposal 6 of the 15 December 2026 mentor review, the
[Phase 8 roadmap outline](../../../ROADMAP.md#later-phase-issue-outlines), and
the existing repository design documents. The owner decides the rules; this
document does not decide them.

Scope of this document:

1. record what project grouping and release completion do on `main` today;
2. present the decision options and trade-offs for each rule;
3. give a recommended rule set with reasoning;
4. list the open product questions for the owner.

Explicit non-goals: application code, SQL migrations, UI copy, Phase 4
suggestion scoring, release artwork implementation, and sync/PWA behavior. All
proposed application copy is English only. No non-English copy appears in this
document.

## 1. What Phase 8 scope requires

[ROADMAP.md](../../../ROADMAP.md#phase-gates) defines the Phase 8 outcome as
"Albums/EPs/collections", with "Project workflow stable" as the entry gate and
"Ordered M:N releases and completion summary" as exit evidence. The later
outline ([ROADMAP.md:326-329](../../../ROADMAP.md#later-phase-issue-outlines))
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
  ([DATA_MODEL.md:658-680](../../../DATA_MODEL.md#releases-and-artwork)).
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
  changes grouping, and reject/split remain possible.
- [ARCHITECTURE.md:390-417](../../../ARCHITECTURE.md#project-and-version-identity)
  says discovery initially creates an ungrouped logical project for each file
  and that automatic evidence never permanently merges.
- [DATA_MODEL.md:658-680](../../../DATA_MODEL.md#releases-and-artwork) reserves
  logical `release`, `release_track`, `artwork`, and `asset_location` tables,
  with unique live `(release_id, project_id)` membership and optional track
  numbers.
- [DATA_MODEL.md:682-702](../../../DATA_MODEL.md#exports-and-playback) and
  [ARCHITECTURE.md:443-460](../../../ARCHITECTURE.md#audio-export-discovery)
  define suggested versus confirmed export associations keyed by
  `project_file_id`.
- [Project Detail design](../project-detail-design/README.md) expects the
  logical project route and versions after Phase 4/8, and [project artwork
  design](../project-artwork-design/README.md) leaves release-level artwork
  ownership open for Phase 8.

## 2. Current behavior on `main`

### 2.1 Storage and identity

The migration registry contains exactly 001 through 019
([migrations.rs:5-99](../../../crates/storage-sqlite/src/migrations.rs)). The
only committed product tables are the settings, scan execution/publication,
parser snapshot, analysis queue, Board workflow, note, journal, task, tag, and
activity tables listed in [DATA_MODEL.md:51-73](../../../DATA_MODEL.md#implemented-local-foundation).
There is no logical `project` table, no `file_relationship` or
`version_suggestion` table, no Phase 4 merge/split/reject history, and no
`release`, `release_track`, `artwork`, `asset_location`, `exported_audio`,
`export_location`, or `export_association` table. Repository searches across
`crates`, `apps`, `packages`, and `tests` find no release, album, collection,
artwork-ownership, export, or media implementation code. Those entities exist
only as logical proposals in `DATA_MODEL.md` and design documents.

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
  ([DATA_MODEL.md:66-73](../../../DATA_MODEL.md#implemented-local-foundation),
  [DATA_MODEL.md:95-145](../../../DATA_MODEL.md#implemented-ordered-project-tasks));
- the schema comments state these move to the logical project when grouping
  lands, and `DATA_MODEL.md` says the logical `project` entity remains deferred
  ([DATA_MODEL.md:214-217](../../../DATA_MODEL.md#implemented-local-foundation)).

No `project.current_file_id`, `project.archived_at_ms`, or `project.release_intent`
field exists in the shipped schema even though `DATA_MODEL.md:456-469` proposes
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
  [BoardPage.tsx:1744-1750](../../../apps/client/src/board/BoardPage.tsx)).
- **Project Detail:** the route parameter is named `projectId`
  ([router.tsx:46-53](../../../apps/client/src/app/router.tsx)) but is passed as
  `projectFileId`
  ([ProjectDetailPage.tsx:122-123,175-184](../../../apps/client/src/project-detail/ProjectDetailPage.tsx)).
  Native `get_project_detail` returns one chosen location plus every committed
  location of that same `project_file_id` as "versions"
  ([board.rs:413-435](../../../apps/desktop/src-tauri/src/foundation/board.rs),
  [board.rs:1059-1128](../../../crates/storage-sqlite/src/board.rs)). The
  "Make current" control changes React state only; no durable current-file
  pointer exists.
- **No grouping across files:** distinct `project_file` rows are never grouped
  by filename similarity, metadata, or manual merge. The text "No pending
  suggestions." is static copy because no suggestion engine exists
  ([ProjectDetailPage.tsx:1105-1107](../../../apps/client/src/project-detail/ProjectDetailPage.tsx)).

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
  ([BoardPage.tsx:1719-1743](../../../apps/client/src/board/BoardPage.tsx),
  [BoardPage.test.tsx:1774-1811](../../../apps/client/src/board/BoardPage.test.tsx)).
  Board settings shows a non-interactive "Terminal" label
  ([BoardSettings.tsx:503-520](../../../apps/client/src/board/BoardSettings.tsx)).
  `is_archived_stage` stays in storage but is deliberately not exposed on the
  Board response because archived-stage behavior does not exist
  ([foundation/board.rs:139-145](../../../apps/desktop/src-tauri/src/foundation/board.rs),
  [DATA_MODEL.md:477-479](../../../DATA_MODEL.md#identity-and-workflow)).
- **Progress:** `progress_percent` is nullable manual input from 0 through 100
  ([012_board_workflow.sql:25-27](../../../crates/storage-sqlite/migrations/012_board_workflow.sql)).
  It is never inferred from parser facts, advancing a stage preserves it
  ([board.rs:484-525](../../../crates/storage-sqlite/src/board.rs)), and its
  "Not set" display is distinct from zero
  ([BoardPage.tsx:1535-1543](../../../apps/client/src/board/BoardPage.tsx)).
  Reaching 100 has no completion side effect.
- **Disposition and archive:** quick fields support only `normal`, `abandoned`,
  and `deprecated`; `"done"` is rejected
  ([017_board_quick_fields.sql:50-52](../../../crates/storage-sqlite/migrations/017_board_quick_fields.sql),
  [board.rs:179-181](../../../crates/storage-sqlite/src/board.rs)). Archived is
  distinct from abandoned and deleted in the logical model
  ([DATA_MODEL.md:381](../../../DATA_MODEL.md#modeling-principles)), but no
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

### 2.4 Release completion and "has audio" today

No release model exists on `main`, so there is no current release completion
behavior to preserve. The logical `release` and `release_track` fields in
[DATA_MODEL.md:658-680](../../../DATA_MODEL.md#releases-and-artwork) are
proposals only.

Phase 7 audio exports are also not implemented on `main`: no export table,
matcher, confirmation command, media protocol, or player exists. The
[accepted Phase 7 media threat model](https://github.com/guilhermebmichelin-create/fruitboard/pull/498)
records the owner's 15 December 2026 acceptance (amended A1-A8) but its
implementation is separate from this baseline. Therefore "has audio" cannot be
computed from stored data on `main`. The only related logical definition is
[DATA_MODEL.md:695-699](../../../DATA_MODEL.md#exports-and-playback):
`export_association` is file-scoped with states `suggested`, `confirmed`, and
`rejected`; only an explicit manual confirmation is authoritative, and the
accepted Phase 7 model separates association decisions from export presence and
requires renewed confirmation when a file identity changes. FLP sample
references are not exports and do not establish audio availability.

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
| **G1 - Minimal logical project spine before release rows (recommended)** | Add the logical `project` entity with a stable UUIDv7; backfill one ungrouped project per existing `project_file`; `project_file` belongs to one project; release tracks reference `project_id`. Support explicit manual merge/split with reversible history. Automatic suggestions, scoring, and evidence UI remain optional/separate Phase 4 work and never auto-merge. | Matches ADR-004, ARCHITECTURE, and DATA_MODEL; release membership survives future grouping; one live membership constraint is enforceable from the first schema. Cost: a prerequisite model/migration slice touching existing file-keyed reads/writes, plus explicit merge/split history and upgrade/regroup tests before release rows can land. |
| **G2 - File-scoped templates first (`release_track.project_file_id`)** | Ship releases against `project_file_id` now and migrate tracks to logical projects later. | Fastest visible release feature and no prerequisite grouping slice. But contradicts `DATA_MODEL.md:665-668` and ADR-004's project/file separation; a track is tied to one FLP version; when grouping lands, multiple memberships may collide or need deduplication; readiness, exports, and notes stay file-scoped and require a second migration and UI rework. Not recommended. |
| **G3 - Wait for full Phase 4 identity and versions** | Complete all Phase 4 items (filename normalization, suggestions, evidence scoring, confirm/reject, merge/split, version history UI) before adding release rows. | Strict roadmap ordering and richest grouping. Defers Phase 8 behind the matching/evidence engine and UI; release membership itself needs only ownership plus explicit merge/split, not automatic matching. Recommend only if the owner wants Phase 4 fully accepted first. |

### 3.3 Recommended grouping rule set (pending owner decision)

If the owner chooses G1:

- **G-R1 - Unit of membership.** Releases contain ordered memberships to
  logical projects (`release_track.project_id`), never to paths or locations.
  A `project_file` belongs to exactly one logical project at a time; hardlink
  aliases and multiple paths remain separate `file_location` rows of the same
  `project_file`.
- **G-R2 - Default grouping.** Discovery starts each file as its own ungrouped
  logical project. No automatic signal moves a file, merges projects, or adds
  release membership; ADR-004 and ARCHITECTURE allow suggestions only as
  explicit review input. Manual merge and split are explicit operations with
  reversible history. If suggestions are not yet built, releases still work on
  the one-project-per-file default.
- **G-R3 - Merge.** A merge chooses a surviving project (its stable ID stays);
  moved files are reassigned to it. No file is left in two projects. Preserve
  all existing user data: Board cells, notes, journal entries and revisions,
  tasks, tags, and activity records are never silently discarded; conflicting
  project-level values (stage, progress, rating, priority, favorite,
  disposition, release settings) require an explicit owner-defined rule or
  confirmation, with the previous values kept in merge history for undo.
  Release memberships move with their project subject to the duplicate rule in
  G-R5.
- **G-R4 - Split.** A split creates a new logical project with a new stable ID
  for the moved file(s); the original project keeps its ID. Release membership
  stays with the original project; the split-off project starts unassigned and
  can be added to any release explicitly. Existing data for the split-off file
  is preserved according to the owner's split rule (copy current project state
  versus start from unset defaults while retaining per-file history), and undo
  restores the exact pre-split grouping and state.
- **G-R5 - Release membership and ordering.** `release_track` rows carry
  `release_id`, `project_id`, a stable `rank_key` (plus optional display track
  number); a live unique constraint enforces one live membership per
  `(release_id, project_id)` while allowing one project in many releases.
  Removal deletes/retires only the membership, never the project, file, or
  export association; undo restores membership and rank. Reorder is a single
  atomic operation whose order survives restart, backup, and restore. If two
  projects being merged are both live on the same release, the merge must not
  silently drop a rank or membership: block with a clear conflict message or
  require an explicit choice of surviving membership/position, and record the
  prior membership for undo.
- **G-R6 - File-specific export decisions.** Once Phase 7 exists,
  `export_association` stays keyed to `project_file_id` as designed; grouping
  and splitting never rewrite, copy, or delete confirmed/rejected decisions or
  their provenance. Export decisions travel with their file when the file moves
  between projects. Project- or release-level audio summaries, if later added,
  aggregate from the files currently assigned to the logical project; export
  presence and association state remain separate facts.

### 3.4 Reasoning for the recommendation

Release membership is a promise about a song/work, not about one `.flp` path.
ADR-004 already fixes the three-level identity, and `DATA_MODEL.md` explicitly
keys `release_track` by `project_id`. Building releases on `project_file_id`
would make every later grouping change a data migration and would make
"one project in two releases" ambiguous. G1 limits the prerequisite to the
minimum needed for correct ownership and explicit reversible grouping; G3 is
safe but ties Phase 8 to Phase 4's matching and evidence scope. The owner may
choose G2 or G3, but the choice changes the schema and migration plan.

## 4. Decision 2 - Release completion rules

### 4.1 Terms and distinct facts

Recommended vocabulary (all English UI copy):

- **Active track:** a live `release_track` membership that is not archived.
- **Archived track:** a live membership explicitly marked archived. It remains
  visible and ordered but is excluded from active readiness counting.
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
  This survives renaming and reordering and works if custom terminal stages are
  later supported. Consequence today: only the seeded Finalized stage is
  terminal; custom stages are created non-terminal, so a project in a custom
  stage is not ready unless the owner later adds a terminal toggle for custom
  stages.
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
rather than cached names.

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
  [DATA_MODEL.md:469](../../../DATA_MODEL.md#identity-and-workflow), not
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
and is distinct from archived ([DATA_MODEL.md:381,465-466](../../../DATA_MODEL.md#identity-and-workflow)).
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

Recommendation: A1. If project-level archive is added later, show it as its
own warning/label on the track; do not automatically mutate release membership
unless the owner explicitly chooses A3.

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

Recommendation: Z1.

#### Readiness versus "has audio" and "100% progress"

- **Progress:** never gate, replace, or average into readiness. A manual 100%
  value on a non-terminal stage is not ready; a terminal project with progress
  unset or 43% can still be ready. Show progress as a separate per-track fact
  if useful; do not present an aggregate percentage as completion.
- **Audio:** show "Has audio" as a separate facet/count once Phase 7 exists.
  Recommended v1 readiness rule: terminal stage plus available source; audio is
  not required for Track ready, so readiness is not conflated with "has audio"
  and remains implementable before or independently of Phase 7. If the owner
  prefers audio as a requirement, the alternative rule is: track ready
  additionally requires at least one confirmed, currently available export
  association on a current project file; a missing/changed export is shown as
  its own blocker/needs-recheck state, and that rule can only activate after
  Phase 7 storage exists.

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

### 4.3 Recommended completion rule set (pending owner decision)

For every active track, evaluate independently:

1. **Terminal:** the project's current workflow stage has `is_terminal = true`.
2. **Source available:** at least one active file location of the project has
   `presence = present` (or owner-selected current-file variant once shipped).
3. **Not archived:** archived memberships are excluded from active readiness
   and counted separately.
4. **Track ready** iff terminal AND source available AND not archived.
5. **Blocking reasons shown per active track** when not ready: "Stage not
   terminal" and/or "Source missing/unavailable"; a track can show both.
   Archived tracks are labeled "Archived" and never blockers.
6. **Release summary:** `empty` when active count is 0; `ready` when active > 0
   and ready count equals active count; `not ready` otherwise, with counts and
   actionable reasons. Show active ready count, active total, archived count,
   and missing/freshness note; never claim completion from progress or from
   audio presence alone. When Phase 7 data exists, show a separate "Has audio"
   count and any missing/changed export warning without folding it into
   readiness unless the owner chooses the audio-required alternative.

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

## 5. Recommended rule set in brief

- **Grouping:** logical `project` owns release membership; one file belongs to
  one project; default is one project per discovered file; explicit manual
  merge/split with reversible history, never automatic merging; preserve Board
  state and file-scoped export decisions; release tracks are ordered many-to-
  many with one live membership per project per release, stable rank, and
  reversible removal/undo; regroup collisions on a release require explicit
  resolution, never silent loss.
- **Completion:** derived on read; Track ready iff workflow stage is terminal
  AND source is available AND membership is not archived. Archived tracks are
  visible, ordered, and excluded from active readiness. Zero active tracks is a
  distinct Empty state, never ready/complete. Readiness is independent of
  manual progress and separate from "Has audio"; has-audio is shown as its own
  confirmed/available fact once Phase 7 exists. Missing files block readiness
  but never delete tracks or alter order.

## 6. Dependencies

- **Phase 7 checkpoint and implementation:** the mentor review says prepare
  Phase 8 on paper, then implement after the Phase 7 checkpoint. The accepted
  media threat model record is in PR #498; Phase 7 storage and player controls
  are not on `main` at this baseline. If the owner chooses audio-required
  readiness, completion depends on Phase 7 `export_association` and export
  presence implementation.
- **Logical project entity / grouping slice:** G1 requires a prerequisite
  project spine (backfill one project per `project_file`, explicit merge/split
  with reversible history, migration of file-scoped state per the chosen
  preservation rule). G3 requires full Phase 4 first. G2 avoids it initially at
  the cost of a later remapping migration.
- **Existing Board and Phase 5 state:** stages, quick fields, tags, notes,
  journal revisions, tasks, and activity currently key by `project_file_id`;
  any project spine must migrate or project them without losing current rows,
  and must keep the English stage display and custom-stage behavior intact.
- **File-scoped export decisions:** Phase 7 `export_association` is
  `project_file_id`-keyed by design and must survive grouping/splitting and
  root removal per the accepted Phase 7 rules. Release readiness must not
  rewrite those decisions.
- **Release cover ownership and artwork:** `DATA_MODEL.md:658-680` reserves
  `release.artwork_id` plus `artwork`/`asset_location`; the project artwork
  design reserves release-level artwork as a separate Phase 8 ownership
  decision. Cover implementation depends on the owner's artwork storage/decode/
  backup/removal decision and `SECURITY.md:199-208`.
- **Migration and backup rules:** data-changing implementation needs forward
  migrations numbered against `main` plus all open migration-claiming PRs,
  backup-before-upgrade, rollback-on-failure, restore validation, and
  `DATA_MODEL.md` / sync classification updates before merge.

## 7. Owner decisions required

The owner decides the following; recommendations are not approvals. Status
updated 2026-12-15: all twelve decisions were owner-decided on a voice call.
The original recommendations remain visible below; where the owner decision
differs, the recommendation is marked superseded beside the decision. Full
decisions, model rules, and open sub-items are recorded in
[section 10](#10-owner-decisions-2026-12-15).

| ID | Product question | Options | Recommended | Status (2026-12-15) | Owner decision (Owner decision, voice call 2026-12-15) | Why it matters |
| --- | --- | --- | --- | --- | --- | --- |
| **P8-D1** | What owns release membership before release rows are added? | G1 minimal logical project spine; G2 file-scoped tracks now; G3 full Phase 4 first | G1 (technical spine confirmed; refined by owner decision 2026-12-15 with tag/flag user-facing logic) | Decided 2026-12-15 | Album allocation is a tag/flag on the project; genre allocation works the same way, one or multiple genres per project. Technical implementation follows recommended G1 (minimal logical project spine); user-facing logic MUST be the tag/flag model (lightweight flags, not a heavyweight grouping ceremony). (Owner decision, voice call 2026-12-15) | Determines schema, prerequisite ordering, and whether regrouping needs a remap migration |
| **P8-D2** | If G1, is the prerequisite limited to explicit merge/split with reversible history, with automatic suggestions deferred? | minimal explicit spine vs include suggestion engine first | Minimal explicit spine (confirmed by owner decision 2026-12-15) | Decided 2026-12-15 | Manual only for now; the suggestion engine is deferred. (Owner decision, voice call 2026-12-15) | Separates release ownership from Phase 4 matching scope; changes schedule |
| **P8-D3** | When merging projects with different Board state (stage, progress, rating, priority, favorite, disposition), how are conflicts resolved? | survive-target state with history/undo (recommended); require explicit field choice; keep separate until chosen | Explicit preservation rule with previous values in reversible history; owner confirms conflict UX. **Superseded in part by owner decision 2026-12-15:** merged project keeps the Board state of the most current version (for example V2); undo/history was not explicitly confirmed (recommended only). | Decided 2026-12-15; Open (undo/history) | On merge of versions of the same song, the merged project keeps the Board state of the MOST CURRENT version (e.g. V2), because it is the most up-to-date file and the one that counts. This differs from the recommended survive-target wording; record the owner rule as newest-version-wins. Undo/history remains recommended, not decided. (Owner decision, voice call 2026-12-15) | Required by proposal 6 "preserve existing Board state"; affects merge UI and history schema |
| **P8-D4** | On split, what Board/user state does the split-off project receive, and how are notes/journal/tasks/tags/activity preserved for both? | copy current project state; start unset/default while preserving history; explicit choice | Copy or explicit state with exact undo; decide after state-ownership mapping. **Superseded by owner decision 2026-12-15:** forward operation is duplicate/branch (copy of current state); split exists only as unmerge/undo of a unification (restore pre-merge state; confirm at implementation). | Decided 2026-12-15; Open (confirm restore semantics at implementation) | "Split" as a general operation does not make sense. Forward operation is DUPLICATE / BRANCH: a song goes in two directions and the user tries two versions; branched copy starts as a duplicate inheriting a copy of current state (Board state, notes, tasks, tags) and diverges independently. "Split" exists ONLY as undo of a previous unification: app auto-grouped two projects as the same song, user disagrees and separates them (rejects the unification suggestion); on unmerge each project keeps its own pre-merge state (restore, not copy; confirm at implementation). (Owner decision, voice call 2026-12-15) | Avoids silent loss of file-scoped history and defines reversible split |
| **P8-D5** | When merge/split collides with release membership (both projects in one release, or splitting a track), what happens? | block with conflict; explicit choice of surviving membership/rank; deterministic keep-original | Block or explicit choice; never silently drop rank/membership; split keeps membership with original project. **Superseded by owner decision 2026-12-15:** two versions of the same song in one album merge into one track; a branch of an album track enters the album as a version of the same song; album shows the song once and lists versions, user switches the album version; merged-track rank is an implementation detail (natural default: surviving/newest version's slot). | Decided 2026-12-15; Open (merged-track rank implementation detail) | (1) Two versions of the same song in the same album merge into one track. (2) A branch of an album track DOES enter the album as a version of the same song (same project cluster). The album shows the song once, listing its versions (V1, V2, V3...); one version is designated as the album's version, and the user can switch which version is the album version. Rank of the merged track is an implementation detail (natural default: surviving/newest version's slot). (Owner decision, voice call 2026-12-15) | Enforces one live membership per project per release and stable order |
| **P8-D6** | Does "archived track" mean an explicit release-membership archive state, project disposition/archive, or both? | membership archive (recommended); project disposition auto-applies; archived blocks | Explicit membership archive excluded from active readiness, shown separately, restorable. **Superseded in part by owner decision 2026-12-15:** archiving a project archives the whole project (not just membership in one album) and reflects as archived on the album track; archive album and archive projects are separate functions; whether album archive cascades to projects is open. | Decided 2026-12-15 (project side); Open (album cascade) | Project side DECIDED: archiving a project archives the WHOLE project (not just its membership in one album), and that archive reflects in the album too (the track shows as archived there). Archive is two distinct functionalities: archive an album, and archive projects separately. Album cascade OPEN: whether archiving an album cascades to its projects is undecided ("maybe, maybe not"); do not assume a cascade. (Owner decision, voice call 2026-12-15) | Changes completion counts, UI order, and whether Board disposition affects releases |
| **P8-D7** | Is confirmed audio required for Track ready? | workflow + source only with separate "Has audio" (recommended); audio-required from Phase 7 | Keep readiness independent of audio for v1; show Has audio separately; revisit after Phase 7 usage. **Refined and partly superseded by owner decision 2026-12-15:** user decides whether confirmed audio is required; readiness independent of audio by default; Has audio separate; scope of the choice is open. | Decided 2026-12-15; Open (scope per release vs global) | Whether a track needs confirmed audio is the USER's decision, not a hard rule; sometimes the user wants no exported audio required. Readiness is independent of audio by default; "Has audio" is shown separately. Scope of that choice (per release vs global) is an implementation detail to settle later. (Owner decision, voice call 2026-12-15) | Avoids coupling readiness to unshipped Phase 7 and keeps concepts distinct per mentor review |
| **P8-D8** | Which presence rule defines an available source for a multi-file project, and how do unavailable roots/offline states affect ready? | any present location (recommended v1); durable current file only; all files present; warning-only | Any present location v1; show unverified/partial explicitly; refine to current file later. **Superseded/reframed by owner decision 2026-12-15:** availability lists all versions found (exported audio versions with dates, newest first as suggestion); app never assumes final for audio or project; user picks master/current and final; Phase 7 matcher may order by recency as suggestion only. | Decided 2026-12-15 | Availability means listing ALL versions found: like the search for the project file (.flp), the app lists every exported audio version of that song/project (MP3, WAV, FLAC) with dates, newest first as a SUGGESTION. The app NEVER assumes which version is final, for audio or for the project itself; the USER picks the master/current version and the final version. Implication for the Phase 7 matcher: it may suggest ordered by recency, but the master/final pick stays with the user. (Owner decision, voice call 2026-12-15) | Determines "missing files" handling and whether readiness can claim certainty |
| **P8-D9** | Should zero-track and all-archived releases be Empty/not ready or allowed to appear ready? | Empty/not ready (recommended); vacuous ready; reject empty release | Empty/not ready with distinct "No tracks yet" / "No active tracks" copy. **Partially superseded by owner decision 2026-12-15:** zero-track album is not ready (decided); all-archived album readiness is open (recommended not ready, not ruled). | Decided 2026-12-15 (zero-track); Open (all-archived) | Zero-track half DECIDED: an album with NO tracks is NOT ready. All-archived half OPEN: an album whose tracks are all archived is presumably not ready under the same logic, but this was not explicitly ruled; record as open and do not assume. (Owner decision, voice call 2026-12-15) | Prevents misleading completion claims |
| **P8-D10** | Is completion derived on read or stored as a manual release flag/override? | derived (recommended); stored manual flag; derived plus override later | Derived on read v1 (confirmed by owner decision 2026-12-15) | Decided 2026-12-15 | Release completion is DERIVED on read from the tracks: when all tracks are marked complete, the album is complete. (Owner decision, voice call 2026-12-15) | Affects schema, drift, sync, and whether blockers can be overridden |
| **P8-D11** | Must custom workflow stages be able to become terminal for release readiness? | keep seeded-only terminal flag for now; add terminal toggle to stage settings | Keep `is_terminal` authoritative; decide separately whether to add custom terminal toggle. **Superseded in part by owner decision 2026-12-15:** only Finalized counts as ready; custom stages cannot become terminal for release readiness (no custom terminal toggle). A "Cancelled" stage (terminal, not ready, distinct from Finalized) is an owner idea with open details. | Decided 2026-12-15; Open (Cancelled stage details) | Only Finalized counts as ready; custom workflow stages cannot become terminal for release readiness (no custom terminal toggle). Additional owner idea: a "Cancelled" stage may exist, terminal (the project ends there) but NOT ready, distinct from Finalized. Whether Cancelled is built-in or a custom-stage option, and how a cancelled track affects derived completion, are OPEN. (Owner decision, voice call 2026-12-15) | Custom stages are currently always non-terminal, so readiness sees them as not ready |
| **P8-D12** | Release notes and cover ownership: is release cover release-scoped artwork (`release.artwork_id`) separate from project artwork, with local-only storage and removal/backup rules? | separate release-scoped artwork (per DATA_MODEL); reuse project artwork model; defer covers | Separate release-scoped ownership; settle storage/decode/limits before cover slice (confirmed and extended by owner decision 2026-12-15) | Decided 2026-12-15 | Album cover and notes are release-scoped, SEPARATE from project artwork. Cross-link: in the PROJECT's info (Project Detail), show the album info the project is associated with. (Owner decision, voice call 2026-12-15) | Downstream per proposal 6 delivery order; not needed for model/reorder but blocks cover implementation |

## 8. Acceptance criteria

### For this prep document

- Current grouping and release-completion behavior on `main` is recorded with
  source and document references; proposed scope is not presented as shipped.
- Both rules have decision options with trade-offs, a clearly labeled
  recommendation, and open questions left for the owner.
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
  rank; one project can appear in two releases; grouping/splitting preserves
  Board state and confirmed/rejected export decisions.
- **Ordering and editing:** keyboard reorder, remove, and undo work with
  visible focus, accessible names/announcements, English-only copy, and order
  persists after restart; remove affects only membership; undo restores prior
  rank/membership.
- **Notes and cover ownership:** release notes and release-scoped cover
  ownership follow the owner's artwork decision and security limits, with
  backup/removal and error states defined before implementation.
- **Summary and views:** empty, zero-active, archived, missing-source,
  non-terminal, stage-terminal, and multi-release cases render accurately;
  readiness remains distinct from progress and has-audio; missing data is never
  shown as ready.
- **Evidence required by proposal 6:** tests for one project in two releases,
  reorder after restart, regrouping, and backup/restore, plus final-head CI and
  review evidence before merge.

## 9. File and document references

- Roadmap and identity decisions:
  [ROADMAP.md:23-27](../../../ROADMAP.md#phase-gates),
  [ROADMAP.md:293-303](../../../ROADMAP.md#phase-4-proposed-issues-and-prs),
  [ROADMAP.md:326-329](../../../ROADMAP.md#later-phase-issue-outlines),
  [ADR-004](../../adr/004-project-identity.md),
  [ARCHITECTURE.md:390-417](../../../ARCHITECTURE.md#project-and-version-identity),
  [ARCHITECTURE.md:443-460](../../../ARCHITECTURE.md#audio-export-discovery).
- Data model:
  [DATA_MODEL.md:51-73](../../../DATA_MODEL.md#implemented-local-foundation),
  [DATA_MODEL.md:214-217](../../../DATA_MODEL.md#implemented-local-foundation),
  [DATA_MODEL.md:372-388](../../../DATA_MODEL.md#modeling-principles),
  [DATA_MODEL.md:448-544](../../../DATA_MODEL.md#core-tables),
  [DATA_MODEL.md:658-702](../../../DATA_MODEL.md#releases-and-artwork),
  [DATA_MODEL.md:829-897](../../../DATA_MODEL.md#sync-classification).
- Shipped schema and storage behavior:
  [migrations.rs:5-99](../../../crates/storage-sqlite/src/migrations.rs),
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
  [SECURITY.md:199-208](../../../SECURITY.md#audio-and-artwork-decoding),
  accepted [Phase 7 media threat model record](https://github.com/guilhermebmichelin-create/fruitboard/pull/498).

## 10. Owner decisions 2026-12-15

On 15 December 2026 the owner decided P8-D1 through P8-D12 on a voice call.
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

### P8-D3 - Merge keeps the most current version's Board state (Decided 2026-12-15; undo/history open)

Source: Owner decision, voice call 2026-12-15.

- On merge of versions of the same song, the merged project keeps the Board
  state of the MOST CURRENT version (for example V2).
- Rationale: it is the most up-to-date file, the one that counts.
- Recommendation status: supersedes the recommended survive-target tie-break
  wording (target versus newest). The owner rule is recorded as stated: the
  most-current/newest version wins. The original recommendation remains visible
  in section 7 marked superseded in part.
- Undo/history per the recommendation was not explicitly confirmed by the owner
  and remains recommended, not decided; see Open sub-items.

### P8-D4 - Duplicate/branch forward; split only as unmerge (Decided 2026-12-15; restore semantics to confirm)

Source: Owner decision, voice call 2026-12-15.

- "Split" as a general operation does not make sense.
- The forward operation is DUPLICATE / BRANCH: a song goes in two directions
  and the user tries two versions. The branched copy starts as a duplicate: it
  inherits a copy of the current state (Board state, notes, tasks, tags) and
  diverges independently.
- "Split" exists ONLY as undo of a previous unification: the app auto-grouped
  two projects as the same song, the user disagrees, and separates them
  (rejects the unification suggestion).
- On unmerge, each project keeps its own pre-merge state (restore, not copy;
  confirm at implementation).
- Recommendation status: supersedes the earlier split framing and G-R4 (copy
  current project state or start from unset defaults for the split-off
  project). The original recommendation remains visible in sections 3.3 and 7
  marked superseded.

### P8-D5 - Versions in an album and album version selection (Decided 2026-12-15; rank default open)

Source: Owner decision, voice call 2026-12-15.

- Two versions of the same song in the same album merge into one track.
- A branch of an album track DOES enter the album as a version of the same song
  (same project cluster).
- The album shows the song once, listing its versions (V1, V2, V3...).
- One version is designated as the album's version, and the user can switch
  which version is the album version.
- Rank of the merged track is an implementation detail; natural default: the
  surviving/newest version's slot.
- Recommendation status: supersedes the recommended block-or-explicit-choice
  rule in section 7/G-R5 for two versions of the same song in one release: the
  versions merge into one track, and a branch of an album track enters the
  album as a version. The original recommendation remains visible in sections
  3.3 and 7 marked superseded. Rank resolution remains an open implementation
  sub-item.

### P8-D6 - Project archive and album archive (Decided 2026-12-15 project side; album cascade open)

Source: Owner decision, voice call 2026-12-15.

- Archiving a project archives the WHOLE project (not just its membership in
  one album), and that archive reflects in the album too (the track shows as
  archived there).
- Archive consists of two distinct functionalities: archive an album, and
  archive projects separately.
- Whether archiving an album cascades to its projects is UNDECIDED (owner:
  "maybe, maybe not"); record as open and do not assume a cascade.
- Recommendation status: supersedes the recommended explicit
  release-membership-only archive framing (A1) for project archive behavior;
  album-to-project cascade is open. The original A1 recommendation remains
  visible in sections 4.2 and 7 marked superseded in part.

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

### P8-D9 - Zero-track and all-archived albums (Decided zero-track 2026-12-15; all-archived open)

Source: Owner decision, voice call 2026-12-15.

- Zero-track half DECIDED: an album with NO tracks is NOT ready.
- All-archived half OPEN: an album whose tracks are all archived is presumably
  "not ready" under the same logic, but this was not explicitly ruled; record
  as open and do not assume.
- Recommendation status: Z1 recommended Empty/not ready for both zero-track and
  all-archived albums. The zero-track half matches the owner decision; the
  all-archived half remains recommended, not decided. The original Z1
  recommendation remains visible in sections 4.2 and 7 marked partially
  superseded.

### P8-D10 - Completion derived on read (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Release completion is DERIVED on read from the tracks: when all tracks are
  marked complete, the album is complete.
- Recommendation status: confirms the S1 derived-on-read recommendation; no
  stored manual completion flag or override was decided. The all-archived edge
  remains open under P8-D9.

### P8-D11 - Finalized only counts as ready; Cancelled idea open (Decided 2026-12-15; Cancelled open)

Source: Owner decision, voice call 2026-12-15.

- Only Finalized counts as ready.
- Custom workflow stages cannot become terminal for release readiness (no
  custom terminal toggle).
- Additional owner idea: a "Cancelled" stage may exist: terminal (the project
  ends there) but NOT ready, distinct from Finalized.
- Open: whether Cancelled is built-in or a custom-stage option, and how a
  cancelled track affects derived completion, are open; see Open sub-items.
- Recommendation status: supersedes the T1 recommendation's allowance for
  custom terminal stages later. The original T1 recommendation remains visible
  in sections 4.2 and 7 marked superseded in part.

### P8-D12 - Release-scoped cover and notes; Project Detail album cross-link (Decided 2026-12-15)

Source: Owner decision, voice call 2026-12-15.

- Album cover and notes are release-scoped, SEPARATE from project artwork.
- Cross-link: in the PROJECT's info (Project Detail), show the album info the
  project is associated with.
- Recommendation status: confirms separate release-scoped ownership and adds
  the Project Detail album-info cross-link requirement. The existing
  recommendation to settle cover storage/decode/limits before the cover slice
  is unchanged and was not re-decided on the call.

### Open sub-items

Open sub-items from the 2026-12-15 voice call (not decided; do not assume a
default where marked undecided):

- **P8-D3 - Merge undo/history:** reversible undo/history and previous-value
  retention were recommended in section 7/G-R3 but were not explicitly
  confirmed by the owner; treat them as recommended, not decided.
- **P8-D4 - Unmerge restore semantics:** confirm at implementation that unmerge
  restores each project's own pre-merge state (restore, not copy).
- **P8-D5 - Merged track rank:** rank of the merged track is an implementation
  detail; natural default is the surviving/newest version's slot.
- **P8-D6 - Album archive cascade:** whether archiving an album cascades to its
  projects is undecided ("maybe, maybe not"); do not assume a cascade.
- **P8-D7 - Scope of audio requirement choice:** whether the user's choice to
  require confirmed audio is per release or global is an implementation detail
  to settle later.
- **P8-D9 - All-archived album readiness:** whether an album whose tracks are
  all archived is not ready is open (same "not ready" logic presumed, not
  explicitly ruled); do not assume it matches the zero-track rule until
  decided.
- **P8-D11 - Cancelled stage:** whether Cancelled is built-in or a custom-stage
  option, and how a cancelled track affects derived completion, are open;
  Cancelled is terminal but NOT ready, distinct from Finalized.
- **P8-D12 - Cover/notes implementation details:** storage, decode, limits,
  removal, and backup rules from the existing recommendation were not
  re-decided on the call; settle them before the cover slice.
