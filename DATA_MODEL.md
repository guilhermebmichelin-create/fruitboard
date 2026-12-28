# Data model

Status: **Accepted logical baseline; Phase 2 execution foundation is shipped**

## Owner decisions 2026-12-16

Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md). This section
annotates; it does not rewrite the schema below.

- Phase renumber (RM-3): a new performance phase 7 is inserted after Phase
  6. Former Phases 7-13 are now Phases 8-14. In-file old-numbered references
  below are updated to the new numbers: "Phase 7" now reads "Phase 8"
  (audio exports) and "Phase 11" now reads "Phase 12" (sync); non-table body
  references also show the former number in parentheses. The earlier note
  that display numbers would be renamed in a follow-up is applied in this
  same docs-only change; no table or migration changes here.
- Archive (BW-1a/BW-1b/RL-4): archived projects disappear from default
  active Board lanes and Library results, with a separate Archive view and
  counts kept separate from active totals. Archive is a reversible flag,
  distinct from disposition (`normal`/`abandoned`/`deprecated`, BW-2) and
  from the protected built-in Finalized stage (BW-3).
- Journal (LP-5): entries can be deleted/moved to history and restored;
  revision history is kept for the
  user and can also be deleted from history.
- Releases (RL-2a/RL-2b/RL-2c/RL-5/RL-6/RL-8): first slice is title plus
  kind only; notes are plain text with a stated v1 bound (bound value
  open); track numbers are automatic 1..N from order with stable rank.
  Pointers are durable and user-chosen: current/master FLP per logical
  project, final export per project, chosen album version per release
  track; never inferred from mtime or filename. Branching copies
  user-authored current state including journal text and revisions;
  immutable observed activity history stays scoped to the source.
  Album, Genre, and Tags stay separate typed user-facing concepts.
- Sync classification (SP-2): field-by-field syncable classification plus
  conflict rules come before sync-phase OAuth; work-session/activity
  history sits behind an explicit preview with per-category opt-out; paths,
  raw audio, FLPs, tokens, and logs never sync.
- Assets (BR-3/LP-7a/LP-8): one owned app-data asset store with content
  hashes; project artwork uses the owned-copy model; one shared
  image-asset policy covers project artwork and release covers.

## Implemented local foundation

Issue #15 adds `crates/storage-sqlite`, using pinned `rusqlite` 0.40.2 with
bundled SQLite 3.53.2. Native startup opens
`app_local_data_dir()/storage/fruitboard.db`; Windows resolves this below the
current user's local application data, outside roaming/Drive locations.

The executable schema is version 33 (migrations 001-033; migration 027 is
file-numbered 027 because live `main` held 001-024 and open PRs #567/#566
claimed 025/026 when PP-4 Slice 4 was prepared; migration 028 is the Phase 5
notes slice 3 rich-formatting migration, migration 029 adds project archive,
and migration 030 adds project note search).
Migration 005 is the shared Phase 2
integration boundary; its exact locator, timestamp, identity, job/run, and
root-scoped pagination contract is documented in
[`docs/PHASE_2_INTEGRATION_CONTRACT.md`](docs/PHASE_2_INTEGRATION_CONTRACT.md).
Migration 006 adds retry/status indexes, migration 007 adds the root mode, and
migration 008 adds indexes for incremental terminal-history maintenance.
Migration 009 indexes root-local live identity lookup. Migration 010 adds
immutable parser snapshots and source/publication revision fences.
Migration 011 adds the bounded native analysis queue and process-session fence.
Migration 012 adds the board workflow stages and per-file manual board state.
Migration 013 makes board stages customizable: it rebuilds `workflow_stage`
with a nullable `built_in_key` (see `workflow_stage` below) while preserving
every seeded row and board-state reference. Migration 014 adds the
persistent project note (`project_note` below); it is file-numbered 014
because #471 claimed 013 first, and with #471 landed it is ledger
version 14. Migration 015 adds the timestamped journal with revision
behavior (`journal_entry` and `journal_entry_revision` below);
file-numbered 015 because open PR #472 claims 013, and as ledger
version 15 it matches its file number, so no resequencing is needed
for this entry.
Migration 016 adds the ordered per-project task checklist
(`project_task`); it is file-numbered 016 because 013 is taken by #471
(merged), 014 by #475 (merged), and 015 by #480 (merged). All
predecessors have landed: this is the final ledger version 16 with no
SQL changes and no resequencing needed. (The timeline slice originally
claimed 016 and is resequenced to 018 below.)

Migration 017 (`017_board_quick_fields`; 015 has landed as the journal
migration and 016 as the task migration, so it lands positionally after 016) adds Board quick fields (rating, priority, favorite, disposition) to
that file-scoped cell plus file-level tags; the logical `project` grouping
from Phase 4 is still open, so these stay keyed by `project_file_id` until
grouping lands.

Migration 018 adds the semantic activity-event ledger and
per-project timeline (`activity_event` below); it is file-numbered
018 because 016 landed via #481 (merged) and 017 landed via #472
(merged), so it applies last positionally after 017 and is ledger
version 18.

Migration 019 renames only legacy built-in Board stage seeds to their English
defaults. Migration 020 adds the Phase 8 (formerly Phase 7) metadata-only export enumeration
schema (`exported_audio`, `export_location` below); it is file-numbered 020
because live `origin/main` held 001-019 and no open PR claimed a migration when
the slice was prepared. Migration 021 adds `export_association` suggestion and
manual-decision storage below; it is file-numbered 021 because live
`origin/main` held 001-020 after #510 and no open PR claimed a migration when
the slice was prepared on 2026-12-15. Migration 022 extends manual-decision
storage with deterministic provenance, immutable decision history, and
replacement lineage below; it is file-numbered 022 because live
`origin/main` held 001-021 after #515 and open PRs #516-#521 claimed no
migration when the slice was prepared on 2026-12-15. Migration 023 adds the
device-local `scan_root_media_grant` table below (explicit media-read
authority, issue #506); it is file-numbered 023 because live `origin/main`
held 001-022 after #522 and no open PR claimed a migration when the slice
was prepared.

Migration 024 (`024_export_presence_since`) adds audio-export presence
provenance. Migration 025 (`025_journal_history`) adds journal deletion
history. Migration 026 (`026_project_note_revision`) adds the append-only
`project_note_revision` snapshot history below, backfilling each existing
populated note as revision 1. It is file-numbered 026 because live
`origin/main` held 001-025 and no open PR claimed 026 when it was rebased; it
stays at ledger position 26 after 025, with no renumbering of earlier
migrations. Migration 028 (`028_project_note_rich_format`) rebuilds both note
tables for document versions 1 and 2 and converts current notes to literal
v2 text; it is file-numbered 028 because live `origin/main` held 001-026 and
open PR #570 claimed 027 when it was prepared. PR #570 has since landed as
ledger version 27, so 028 follows 027 as ledger version 28 with no SQL change.

| Table                         | Fields and constraints                                                                                                                                                                                                                                                                                                                                                           | Classification                                                                   |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------- |
| `schema_migration`            | Positive version primary key, unique name, exact committed SQL                                                                                                                                                                                                                                                                                                                   | Device-local migration ledger                                                    |
| `app_settings`                | Singleton primary key fixed to 1; `startup_view` constrained to `home`, `library`, `board`, or `preferences`                                                                                                                                                                                                                                                                     | Device-local preference                                                          |
| `scan_root`                   | Stable root ID, display name, canonical path, local NTFS or Drive virtual mode, enabled flag, availability and safe error; execution configuration revision and generation                                                                                                                                                                                                       | Device-local root configuration                                                  |
| `scan_root_media_grant`       | One row per explicitly media-read-granted root: root ID primary key (cascades on root removal), grant timestamp; absence means no audio-content permission (A1, migration 023)                                                                                                                                                                                                   | Device-local media-read authority (never synced)                                 |
| `scan_session`                | Process session ID and start/end timestamps                                                                                                                                                                                                                                                                                                                                      | Device-local execution fence                                                     |
| `scan_job`                    | One active queued/running job per root, retry chain/attempt budget, due time, follow-up and cancellation flags                                                                                                                                                                                                                                                                   | Device-local durable queue                                                       |
| `scan_run`                    | Run ID, root generation/revision, session ID, lease token/deadline, terminal outcome                                                                                                                                                                                                                                                                                             | Device-local leased attempt                                                      |
| `project_file`                | Minimal UUIDv7 file metadata plus the required logical `project_id` foreign key (migration 033); each file starts in its own project                                                                                                                                                                                                                                             | Device-local committed read model                                                |
| `file_location`               | Per-locator-key/display-relative location, bounded decimal identity, nanosecond metadata, present or missing state, last-seen run, and detached-root history                                                                                                                                                                                                                     | Device-local committed read model                                                |
| `scan_stage`                  | Run-owned captured fences, bounded counters, and open/published/discarded state                                                                                                                                                                                                                                                                                                  | Device-local staging ledger                                                      |
| `scan_stage_observation`      | Bounded locator-key/display-relative metadata observations keyed by run and locator                                                                                                                                                                                                                                                                                              | Device-local staging data                                                        |
| `metadata_snapshot`           | Immutable completed parser outcomes, source revisions/fingerprint, adapter/protocol/schema provenance, bounded validated payload                                                                                                                                                                                                                                                 | Device-local private parser history                                              |
| `analysis_job`                | One desired input per location, opaque job ID, captured source/publication revisions, parser versions, bounded attempt/lease, terminal snapshot reference                                                                                                                                                                                                                        | Device-local private analysis queue                                              |
| `project`                     | Stable logical project ID, initial display name, creation/update stamps; migration 033 backfills one row per existing `project_file`                                                                                                                                                                                                                                             | Device-local logical project identity                                            |
| `workflow_stage`              | Stable stage ID, label, unique rank, nullable built-in key (`NULL` for custom stages), terminal and archived flags; referenced stages cannot be deleted without a replacement                                                                                                                                                                                                    | Device-local workflow configuration                                              |
| `project_file.project_id`     | Required logical-project foreign key; migration 033 backfills existing files one-to-one and creates that default mapping for new discoveries                                                                                                                                                                                                                                     | Device-local project/file relationship                                           |
| `project_board_state`         | One manual stage/progress/rating/priority/favorite/disposition cell per `project_file` (stored defaults: `ws_idea` stage, unset, none, not-favorite, normal; the Board stage names are Idea, Sketch, Arrangement, Mix, Finalized), stage foreign key; cascades with the file and never stores extracted facts                                                                    | Device-local manual project state                                                |
| `project_note`                | One current populated note per `project_file_id`: bounded plain-text title (200) and body (40,000; v2 Markdown-subset source, v1 plain readable), derived plain text (40,202), document version 1 or 2, `updated_at_ms`; matches highest revision; clearing deletes this row and its search projection                                                                           | Device-local user-authored note (sync classification deferred to Phase 12)       |
| `project_note_revision`       | Append-only full snapshot per changed save, clear, or restore: stable ID, `project_file_id` (cascades), monotonic `revision_number`, bounded title/body/plain text (40,000/40,202 in v2), stored `document_version` (1 or 2), `created_at_ms`; retained for the file life with no pruning; newest-first pages are capped per read (500), never a cap on accessible history       | Device-local note revision history (sync deferred to Phase 12)                   |
| `journal_entry`               | One timestamped entry per row for a `project_file_id`: journal timestamp, plain-text body, derived plain text, document version 1, immutable created time, advancing updated time, nullable `deleted_at_ms` tombstone (NULL active, timestamp while in history; migration 025)                                                                                                   | Device-local user-authored journal (sync classification deferred to Phase 12)    |
| `journal_entry_revision`      | One preserved version per entry edit (revision 1 is creation), ordered by revision number; older revisions removable individually without renumbering, current revision not; cascades with entry/purge                                                                                                                                                                           | Device-local journal revision history                                            |
| `project_task`                | Ordered per-`project_file_id` checklist rows: stable ID, required plain-text title, optional notes, nullable completion and due-date stamps, dense per-project rank, creation/update stamps; file deletion cascades; rescan-proof                                                                                                                                                | Device-local manual project state                                                |
| `release`                     | Stable ID, title, kind (`album`/`ep`/`soundtrack`/`collection`), release-scoped notes, nullable archive stamp, per-release `requires_audio` opt-in (default off), creation/update stamps                                                                                                                                                                                         | Device-local release organization                                                |
| `release_track`               | Ordered `(release_id, project_id)` membership, stable rank, automatic one-based track number, creation/update stamps; one live membership per release/project and unique rank per release                                                                                                                                                                                        | Device-local ordered release membership                                          |
| `release_track_removal`       | One-slot removal stash per (`release_id`, `project_id`): original track ID, rank, stamps, removal stamp, plus snapshotted album-version rows; consumed by undo-removal                                                                                                                                                                                                           | Device-local undo state (not synced)                                             |
| `project_manual_genre`        | Per-logical-project manual Genre choices: display name and unique normalized name (1..=80 chars, max 8 per project), creation stamp; effective Genre prefers the current file's saved FLP Genre while present (migration 036)                                                                                                                                                    | Device-local manual genre allocation (separate from Tags)                        |
| `tag`                         | File-level tag ID, first-seen display name, unique normalized name                                                                                                                                                                                                                                                                                                               | Device-local manual label                                                        |
| `project_file_tag`            | File-to-tag join with cascade deletes and orphan-tag cleanup by the writer                                                                                                                                                                                                                                                                                                       | Device-local manual join                                                         |
| `activity_event`              | One immutable row per semantic event for a `project_file`, closed event type, wall-clock stamp, actor, concise versioned payload, optional source entity, dedupe key for repeatable scanner emissions; cascades with the file                                                                                                                                                    | Device-local user history (sync classification deferred to Phase 12)             |
| `exported_audio`              | Metadata-only enumerated export asset: bounded display filename, closed WAV/MP3/FLAC format, size/mtime, nullable duration/sample-rate/channels/content-hash metadata; no path field                                                                                                                                                                                             | Device-local export asset (no syncable path)                                     |
| `export_location`             | Device-local root-scoped location: root ID or detached-root history, boundary-owned relative locator/key, canonical decimal source identity, hardlink count/ambiguous flag, reversible presence, last-seen, retirements; no audio content                                                                                                                                        | Device-local private location (never logs, IPC locators, or sync)                |
| `export_association`          | One state per project/export pair (`suggested`/`confirmed`/`rejected`), origin (`suggestion`/`manual_association`/`replacement_reconfirmation`), `0..=100` score, bounded rule version, bounded text evidence JSON, manual timestamp, bounded deterministic provenance JSON, optional replacement link; manual decisions authoritative; no path field                            | Device-local suggestion/decision (sync projection metadata only)                 |
| `export_association_decision` | Immutable manual decision history per association revision: action (`confirm`/`reject`/`manual_associate`/`replacement_reconfirm`), previous state/origin/score/algorithm version/evidence SHA-256, decision timestamp, bounded provenance JSON; cascades only when the association row is explicitly removed                                                                    | Device-local decision provenance history                                         |
| `export_replacement`          | Device-local replacement lineage when enumeration retires an old active location and inserts a new asset at the same root locator with changed identity/fingerprint: previous/replacement asset and location IDs, stored path-free previous/replacement SHA-256 fingerprints, identity-changed flag, detected timestamp; preserves history and requires explicit re-confirmation | Device-local historical replacement lineage                                      |
| `plugin_inventory_state`      | Singleton row holding the monotonic committed inventory generation used by stale-generation fences and generation-aware cursors (migration 027)                                                                                                                                                                                                                                  | Device-local inventory generation fence                                          |
| `plugin_inventory_root`       | Opaque root ID, fixed source kind, device-local path, derived bounded display label, nullable opened directory volume/file identity, active flag, nullable last root outcome; user-folder rows survive clear/reset as configuration while derived identity/outcome clear                                                                                                         | Device-local configured/observed root (never synced or exposed with paths)       |
| `plugin_inventory_refresh`    | Opaque refresh ID, generation, fixed outcome/reason code, started/completed timestamps, bounded count fields, budget-exceeded flag, inventory/normalization version; complete rows uniquely own their generation; explicit latest-order index                                                                                                                                    | Device-local refresh outcome/coverage history (never synced)                     |
| `plugin_inventory_artifact`   | Opaque artifact ID, source root FK, format, file/bundle kind, bounded display label, device-local relative path, volume/file identity, size/mtime, verification/metadata status, present/missing presence, first/last seen generation; unique root+identity lookup and page indexes                                                                                              | Device-local observed artifact (never synced or exposed with paths/identities)   |
| `plugin_inventory_class`      | Opaque class ID, artifact FK, format constrained to `vst3`, canonical `vst3:<32 uppercase hex>` UID, optional bounded display name/vendor/version, category, bounded sub-category JSON, fixed kind, metadata source, inventory/normalization version; unique artifact+UID and UID+artifact indexes                                                                               | Device-local declared class (never synced; not saved-reference identity)         |

Migration 012 adds the five seeded Board lanes and the manual stage/progress
cell. Those seeds originally stored the legacy Portuguese labels (`ideia`,
`esboço`, `arranjo`, `mix`, `finalizada`). Migration 019 renames only the
built-in rows whose stable `built_in_key` maps to an English default and whose
stored name still equals the exact legacy seed, producing Idea, Sketch,
Arrangement, Mix, and Finalized; explicit user renames and custom stages are
left untouched. The English-only Board UI still normalizes the legacy names by
`built_in_key` for any row not renamed, and shows the stored name otherwise.
Display mapping never rewrites storage. The Board read model is bounded: a single read returns at most 100 cards
per effective lane (`BOARD_CARDS_PER_COLUMN_LIMIT`) plus exact per-lane totals,
and mutation replies read only their one affected card. A missing manual cell
defaults to `ws_idea` (or to the first remaining stage if `ws_idea` was
deleted); an unknown stage (only possible through a tampered ledger) falls
back to the first stage by rank instead, matching the client's visible-lane
fallback. The
response also carries a freshness marker: the snapshot instant, the newest
successful scan timestamp/generation across roots, and how many roots have a
completed publication. The marker is database freshness, not proof that the
filesystem still matches the committed projection.

### Implemented project archive

Migration 029 adds nullable `project_board_state.archived_at_ms`. A missing
manual row or a null timestamp means active. The current identity boundary is
`project_file_id`, so every discovered location sharing that ID changes scope
together. A replacement assigned a new ID starts active. Archive and restore
preserve stage, progress, disposition, tags, notes, tasks, and per-location
presence. Creative dispositions remain independent of archive status.

Board and Library query active projects by default. Their Archive views apply
the opposite storage scope before computing Board lane counts, ranking cards,
or selecting Library pages. Counts keep the existing location-based semantics
within each scope. Archive changes advance a database revision in the same
transaction. Library continuation tokens bind to the scope and revision, so
archive and restore invalidate older pages even when the committed scan
snapshot stays the same. Retrying a committed operation preserves its
timestamp and the current revision.

Album track reads reflect the project's archive status. Album archive is a
separate operation and never cascades to projects.
See [BW-1a, BW-1b and BW-2](docs/review/owner-decisions-20261216.md)
and [P8-D6](docs/review/phase8-grouping-release-rules/README.md).

### Implemented project note search

Migration 030 backfills the local `project_note_fts` index from the current
note's `plain_text` (title and visible body). The FTS rowid refers to the
current note row. Current-note inserts, updates, and deletes maintain the
index and advance `project_note_search_revision` in the same transaction.
Revision history and journal entries are outside the search index.

The **Search notes** filter on Board and Library matches all literal word
tokens using SQLite's `unicode61` tokenizer. Matching is case-insensitive and
uses its default Latin diacritic folding. Blank input clears the filter, and
punctuation without any word tokens yields zero matches. The filter combines
with existing filters inside the selected Active or Archive view before Board
lane counts and Library paging. Library cursors for note searches bind to both
the filter and the current-note revision. Search results contain the existing
project locations within scope.

Recovery uses the verified pre-030 backup and the existing recovery procedure.
Restoring that backup discards changes made after it was taken. A released
index correction uses a forward migration and derives its data from current
notes.

### Implemented release foundation

Migrations 031 and 032 preserve FL Studio selection and invalidate stale
current parser metadata when source names change. Migration 033 adds the
minimal G1 logical project identity, the release table, and ordered
`release_track` membership. Existing files are backfilled one-to-one with a
project whose initial ID matches the file ID; new discoveries receive the same
mapping through a trigger. This establishes stable logical membership keys
without implementing merge operations. Migration 034 adds independent
current-FLP and final-export picks per logical project, plus an independently
selected project-file version for each release track. Existing release
memberships keep their IDs and order and receive their existing file as the
initial version. A project version selection does not change the version
selected by any release track.

Native commands create, rename, archive, delete, page through, append, remove,
reorder, and read releases and memberships. Release pages and per-project
release pages default to 50 rows and cap at 100. Both return a continuation
cursor; per-project release pages also return the exact total count for the
selected scope. Storage list calls default to all releases; the native list
commands default to the active scope and accept an explicit active, archived,
or all scope, so archived releases stay hidden from active lists until asked
for (migration 035). Deleting a release cascades only its membership rows;
logical projects and memberships in other releases stay.
Rank keys are unique per release; adding appends, removal deletes only the
membership, and reorder validates the exact current set before writing all ranks
in one transaction. The release title may repeat. Removing a membership stashes
its track ID, rank, stamps, and album-version rows in the same transaction, so
undo-removal restores the exact prior position and version picks instead of
appending a new track; the stash is one slot per membership and is consumed by
a successful undo (migration 035). Each release also carries a per-release
audio requirement, off by default, with confirmed/suggested export candidates
read per track.
The release notes field is distinct from project notes; notes are written
through the create/rename release commands under a 20,000 UTF-16-unit limit
(owner Q7), mirrored by a SQLite character CHECK in migration 037, and an
over-limit save is rejected without changing the stored notes. Cover
storage remains separate. Genre ships in migration 036: the parser saves the FLP Genre text
(event 206) in metadata snapshots, manual Genre choices are stored per logical
project separately from Tags, and the effective Genre prefers a present saved
Genre, falling back to the manual choices while the saved field is blank or
unknown. Board and Library filtering matches that effective Genre: the
current version's saved Genre wins while present, and manual choices match
while the saved field is blank or analysis is unknown. Album, Genre and Tags
selections resolve separately inside the Board lane and Library page queries
before their limits — AND across categories, all/any within each category
(default all), empty selections are no-ops, and archived albums never match —
so filtered totals and pages stay exact beyond the per-lane card limit and
both reads agree for the same scope. Genre display on Board and Library cards
remains a later step.

Branching an unedited discovered file from a release track copies the current
version's Board state, notes and note revisions, tasks, tags, journal entries,
and journal revisions. Observed activity and file-specific export decisions
remain with their source file. The new version is added only to the release
used to branch it; other release memberships and selections are untouched.
Manual same-song merge and unmerge remain deferred.

Readiness is derived from the current project version when one is selected:
only the built-in Finalized stage, an active present source, and a
non-archived project count as ready. An album's older selected version does not
block readiness while the current project version is present. Projects without
an explicit current-version pick keep the prior any-file readiness behavior.
Zero-track and all-archived releases are not ready. Native Board filtering
accepts release IDs through `BoardFilters.albums`; the client selectors remain
disabled and need renderer wiring before users can choose albums there.

### Implemented ordered project tasks

Migration 016 adds `project_task`, the shipped v1 subset of the logical `task`
model below. One checklist per `project_file_id` — the same interim keying as
`project_board_state`, reused until the Phase 4 logical `project` entity
exists — holds ordered rows with a stable string ID, a required plain-text
`title` (stored trimmed, at most 200 characters), optional plain-text `notes`
(at most 2000 characters), a nullable `completed_at_ms` stamp (set means done),
a nullable `due_date_ms` UTC instant, a dense per-project `rank_key`, and
`created_at_ms`/`updated_at_ms`. Document v1 has no category (deferred as
additive later), no markup, and no revision history: edits replace the row.

`Database::list_project_tasks` returns the rank-ordered rows plus the
completion summary (`total_count`, `completed_count`); new tasks append after
the current maximum rank (at most 200 per project); `update_project_task`
edits title/notes/due date with a tri-state due date (absent keeps, null
clears); `set_task_completed` stamps or clears completion; `delete_project_task`
removes one row; `reorder_project_tasks` rewrites the whole project's ranks
from the client's ordered IDs in one transaction. Unknown files and tasks are
`NotFound`; blank/oversize/NUL/negative values, over-cap checklists, and
mismatched reorder lists are rejected without touching the table. Rescans
publish the same `project_file` row and never write this table, so checklists
survive rescans and restarts; deleting the file row cascades its tasks.

The desktop Board surface exposes six commands (`list/add/update_project_task`,
`set_task_completed`, `delete_project_task`, `reorder_project_tasks`;
schema version 1, `deny_unknown_fields`, fixed diagnostics: unknown file or
task is `not_found`/`unknown_board_project`/`unknown_board_task`, oversize or
malformed input is `invalid_request`), permitted through `board.toml` and the
`main` capability. Each Board card has a keyboard-operable “Tasks” toggle
(`aria-expanded`/`aria-controls`) opening an inline checklist with the
summary (“N of M done”), checkboxes, add/edit forms with a UTC-midnight due
date field, two-step delete, and Move up/down reorder buttons. States covered:
loading, load error with retry, saved/added/deleted notices, and save/move
errors with the draft or order preserved.

Migration 018 adds the semantic activity-event ledger and per-project timeline.
Board stage/progress mutations record `stage_changed`/`progress_changed` events
with from/to values in the same transaction; a repeated value emits nothing.
Completed scan publications record `discovered` (first publication of a file),
`scan_missing` (a local-NTFS present-to-missing flip), and `scan_restored`
(a missing row observed present again) with the publication run as the source
entity. Every scanner emission carries a dedupe key, so a retried publication
cannot duplicate history. Watcher bursts, technical retries, and parser
diagnostics never create timeline entries; only a completed authoritative
publication emits. The timeline read is bounded to 50 entries per page
(`MAX_ACTIVITY_PAGE_SIZE`) with exact totals and a stable
`(occurred_at_ms, id)` keyset cursor. Event payloads are concise versioned JSON
and never contain paths, filenames, or extracted facts. Journal entries and
tasks/checklists are separate Phase 5 items with their own tables and are not
stored here; sync/outbox rows for activity events are deferred to Phase 12 (formerly Phase 11).

All shipped tables are STRICT. The preference defaults to Home. The execution
tables use partial and due-time indexes for one active job per root and bounded
lease/queue recovery. Staging and publication tables are bounded by the
filesystem-only checkpoint and remain outside the renderer.
The singleton key is infrastructure identity, not a domain entity UUID.
Foreign keys are declared per shipped table rather than uniformly: the two
infrastructure tables, `schema_migration` and `app_settings`, define none, the
publication tables declare theirs (`file_location` references `project_file`,
`scan_root`, and `scan_run`; `scan_stage` references `scan_run` and `scan_root`;
`scan_stage_observation` references `scan_stage`) with detach or cascade
behavior chosen per relationship, and the execution ledger (`scan_job`,
`scan_run`, `scan_session`) deliberately stores bare root/job/session IDs so
operational history survives root removal. Foreign-key enforcement is enabled
on every connection and tested with temporary relational tables. The broader
logical product tables below remain proposals; migrations 004 and 005 only ship
the small device-local execution/publication subset listed above. Parser
snapshots reference their project file without cascading deletion; historical
root/location IDs remain bare strings so removing a root retains the history.

Rust exposes typed preference methods and keeps the connection and transaction
closure private. Issue #16 connects them to exact `get_startup_view` and
`set_startup_view` commands through the one native database owner. IPC carries
only a schema version and the closed startup-view enum; no database identity,
path, SQL, connection, or recovery capability crosses the boundary. The shared
client restores this value on an unrouted desktop launch and lets the user edit
it in Preferences. No preference is syncable yet.

SQLite uses DELETE rollback journaling, `synchronous=FULL`, foreign keys,
`trusted_schema=OFF`, and a two-second busy timeout. A process-lifetime file
lock gives this application one native owner per data directory; a Mutex in
the Tauri host serializes access. WAL is rejected even though the embedded
version meets the policy floor.

Migrations are embedded from `crates/storage-sqlite/migrations/`. The runner
checks the application ID, `user_version`, and the complete ordered ledger,
then commits all pending SQL, seeds, ledger rows, and the version in one
IMMEDIATE transaction. Changed history, unrelated databases, and newer schemas
are refused. Tests upgrade fixtures from every shipped version, v0 through the
current v22 (`MIGRATIONS.len()`), and cover preserving roots/preferences,
converting legacy publication fields with checked bounds, and rolling back
after a later failure.

Before upgrading an existing schema, the SQLite backup API creates a verified
snapshot in `storage/backups/`. Backup failure prevents the upgrade. Completed
files use UUID names ending in `.backup.db`; unfinished `.pending.db` files
are never recovery candidates. Backups are preserved until explicitly managed;
there is no automatic pruning or repair. Integrity and foreign-key checks run
at migration, backup, and recovery boundaries, not on every normal startup.

`Database::recover_to` validates a completed backup and copies it through SQLite
into a staged database in a fresh native-selected application-data location.
It publishes the recovered database only after validation and any forward
migrations succeed. Recovery refuses a destination containing `fruitboard.db`
or any of its `-journal`, `-wal`, or `-shm` companions, even if empty. The check
runs under the owner lock before staging; all existing files are preserved.
An orphan hot journal could otherwise replay old pages over the restored data
on the first SQLite read. Original
databases, corrupt data, and backups remain available for diagnosis. A future
native recovery workflow must own selecting and adopting that location.

Tests cover rollback after SQL failure, process termination before commit,
foreign keys, transaction commit/rollback, settings across reopen, Unicode
locations, backup failure, and recovery after synthetic corruption. Independent
regressions verify refusal and preservation of each destination artifact; a
real hot-journal fixture proves that stale pages can replace Library with Home
if recovery ignores the companion. Process
termination evidence is not a hardware power-loss qualification.
The logical `project` entity, tombstones, and FTS remain
deferred to their owning slices; the project note below now ships the v2
Markdown-subset body while keeping v1 snapshots readable, and the v1 journal
below is the first shipped journal slice, both device-local until sync lands.
Migrations 003-005 provide durable execution,
a fenced staging/publication boundary, and the locator-key/identity integration
contract. Scanning is enabled in the default desktop build through the
`scan-console` feature; the migrations alone do not activate it. The Rust FLP
parser selected in [ADR-002](docs/adr/002-flp-parser-process.md) lives in
`crates/flp-parser`. A separate development package exercises its installed
process lifecycle. The default desktop enables `analysis-jobs`, connecting
native scanning to background parsing and publication for eligible projects.

### Implemented parser snapshot boundary

The storage crate's optional `parser-metadata` feature provides native capture,
publication, current-result lookup, and indexed history pagination. The desktop
links it for persistence, while the default `analysis-jobs` composition performs
automatic publication. Migration 010 runs independently of the feature.
Each attempt is stored as a completed `complete`, `partial`, `unsupported`,
`failed`, or `rejected` snapshot. Snapshot UPDATE/DELETE operations are refused.
Running work belongs to the separate analysis queue, never to these snapshots.

Capture seals database-owned root, location, and file IDs, root configuration
revision, file/location source revisions, publication revision, size, and
nanosecond modification time. Publication rechecks all of them under an
IMMEDIATE transaction and validates the selected parser reply before inserting
the snapshot and advancing the publication fence together. Only a `complete`
or `partial` snapshot replaces the current pointer; a negative attempt preserves
the last good snapshot, which must still pass source freshness checks. Changed or
restored sources, disabled/removed roots, foreign locations, invalid replies,
and older overlapping attempts cannot publish. Source revision triggers ignore
unchanged observations; integer overflow fails closed. Publication order uses
a monotonic counter, independent of wall-clock timestamps.

Current reads require the same enabled local NTFS root, present associated
location, source revisions, size, and nanosecond timestamp. A stale pointer
returns no current result while immutable history remains readable. History
pages contain at most 100 headers and use a file-scoped timestamp/ID cursor;
payloads are loaded individually with a 256 KiB byte ceiling.

Projection version 1 stores only validated saved version, base tempo, channel
count/names, sample references, embedded local creation date, saved FL Studio
time counter, filesystem creation time, top-level saved plugin references,
and supported playlist pattern endpoint/span/estimate. Per-field availability,
unsupported reasons, inference method, confidence, assumptions, and closed
diagnostic codes survive persistence. The FL time counter is not tracked work;
pattern estimates are not total song duration. No raw extension fields or
tracebacks are retained. The payload is private local JSON, not a renderer DTO
or a new validated parser capability. A future UI requires an explicit adapter.

Direct snapshot publication treats the digest as a parser claim. The optional
analysis worker independently hashes and re-observes the authorized file handle
and requires digest agreement before publication. Database freshness alone
cannot prove filesystem freshness. No storage method
opens an FLP or logs private metadata. Schema-9 upgrades, backup/recovery,
rollback, and real process termination before publication commit are tested.

### Implemented native analysis queue

The optional `analysis-jobs` storage feature and migration 011 add a mutable
scheduling cell per location, with one global running job, at most 128 pending
cells and 128 source rows visited per discovery page. Each desired input seals
the same source/publication revisions and selected parser versions. A new
input supersedes the opaque job ID; a still-current good snapshot serves all
aliases of its physical project file. Unchanged terminal inputs do not requeue.

The native host rotates `app_settings.analysis_session_id` at startup and
recovers interrupted leases without resetting their three-attempt budget.
Leases last 60 seconds; transport/interruption retries wait one second. Explicit
cancellation survives restart. Source/root/session changes fence old callbacks.
One IMMEDIATE transaction publishes a validated snapshot and completes the
owning job together. Transport/invalid replies create no metadata snapshot.
Queue root/location/project identifiers are bare history IDs; the terminal
snapshot reference is a foreign key. Root removal preserves operational state.

The explicit development desktop feature wires this queue to native local
NTFS authority and the fixed installed parser. Drive virtual roots, legacy
unqualified identity and files beyond the existing parser cap fail closed.
Filesystem/parser work releases the shared database mutex; held Windows source
and ancestor handles cover independent observation through commit. See the
[worker documentation](crates/analysis-execution/README.md). Metadata UI,
retry controls, production activation and performance qualification remain open.

### Implemented device-local installed-plugin inventory storage (PP-4 Slice 4)

Migration 027 adds additive device-local `plugin_inventory_*` tables for
installed VST2/VST3/CLAP inventory observations and query indexes. It is a
storage-only slice: no desktop command, UI, scanner wiring, binary open/load,
registry read, sync projection, or saved-reference linkage is activated.
Inventory rows are independent from the logical saved-reference `plugin` /
`plugin_alias` / `snapshot_plugin` model and from
`read_plugin_explorer` grouping.

The tables store only bounded display text and fixed enum/status values:
opaque IDs, root source kind/path/opened identity/active/outcome, refresh
outcome/reason/counts/versions, artifact format/kind/display label/relative
path/identity/size/mtime/verification/metadata status/presence/first-last-seen
generation, and declared VST3 classes with canonical UID, bounded metadata
fields, category/sub-categories JSON, kind, and source/version. No binary
bytes or hashes, raw `moduleinfo.json`, raw registry/OS diagnostics, URLs,
e-mails, preset paths, or saved-reference mappings are stored. The same
`normalization_version` and `inventory_version` (`1`) are enforced by SQL
checks.

Complete-only publication is enforced in one IMMEDIATE transaction keyed by
the expected committed generation. A complete refresh validates that every
configured user folder is present, reconciles auto-discovered roots by source
kind/opened identity (preserving opaque IDs and removing auto roots absent from
the recomputed source set with their derived observations), upserts artifacts
by root and opened file identity, keeps duplicate class UIDs on separate
artifacts, preserves declared classes when an artifact becomes missing, and
marks previously present artifacts `missing` only for roots that were
authoritatively scanned in that complete refresh. Partial, limited, cancelled,
failed, or stale-generation commit inputs leave roots/artifacts/classes/
presence/generations/history untouched; non-authoritative outcome history is
recorded through a separate fenced path that never mutates committed
inventory or advances the generation.

Adding a user folder writes only its configuration and advances the generation
in the same transaction so cursors and pending results from the previous
configuration are fenced while already-published inventory remains intact.
Removing a user folder deletes only that configuration and its derived
observations/classes and advances the generation. Clear/reset deletes
auto-discovered roots, artifacts, declared classes, and refresh history, keeps
configured user-folder rows with derived identity/outcome cleared, advances the
generation so stale cursors and late refreshes fail closed, and leaves plugin
files, registry entries, scan roots, preferences, and saved project data
untouched.

Renderer read models are path-free and bounded: opaque IDs, fixed enums,
bounded labels, counts, and flags only. Query indexes cover the deterministic
keyset order `(presence, format, id)`, artifact lookup by root/file identity,
declared-class lookup by artifact/canonical UID, root/source-kind ordering, and
latest-refresh lookup. Pages return at most 100 items (queries fetch limit + 1
for continuation), apply format/presence filters before paging, enforce a
serialized page ceiling, and issue generation/shape-bound opaque cursors that
reject malformed, different-query, and stale-generation cursors.

The existing saved-reference `read_plugin_explorer` query plan was audited
against the migration-027 schema with `EXPLAIN QUERY PLAN`: both its
root-scoped location query and its entry query already use
`SEARCH file_location USING INDEX file_location_active_locator (scan_root_id=?)`
plus primary-key searches for roots, files, locations, and snapshots, with no
table scan or temporary sort. No new saved-reference index was justified, and
saved-reference semantics remain unchanged.

### Implemented persistent project note

Migration 014 (file-numbered 014; see the ledger note above) adds
`project_note`, the shipped v1 subset of the logical `project_note` model
below. One row per `project_file_id` — the same interim keying as
`project_board_state`, reused until the Phase 4 logical `project` entity
exists — holds a plain-text heading (`title`, at most 200 characters) and
`body` (at most 20,000 characters), a derived `plain_text` column
(heading, blank line, body) rebuilt at write time for future search, a
fixed `document_version` of 1, and `updated_at_ms` (UTC Unix milliseconds).
Document v1 is text only: no HTML or markup is stored or rendered, and the
client renders values as text, so the v1 sanitization rule is "bounded
plain text without NUL", enforced in SQL checks, the storage writer, the
desktop command, and the client adapter.

Migration 026 (file-numbered 026; see the ledger note above) adds
`project_note_revision`, the append-only full-snapshot revision history
(NQ-7 through NQ-9). Each changed save — including a formatting-only body
change, a clear of a populated note, and a restore — appends one immutable
row with a stable revision ID, monotonic per-note `revision_number`, bounded
title/body, derived `plain_text`, stored `document_version`, and
`created_at_ms` (save time). Identical saves append nothing. Every revision
is retained for the life of the owning `project_file` row with no automatic
age, count, or size pruning; deleting the file row cascades both the current
note and all revisions. The migration backfills every existing populated
note as revision 1 with its existing content, version, and `updated_at_ms`.

Migration 028 (`028_project_note_rich_format`; file-numbered 028 because live
`origin/main` held 001-026 and open PR #570 claimed 027 when it was prepared;
it follows 027 as ledger version 28 now that #570 has landed) implements
Phase 5 notes slice 3 (NQ-1 through NQ-3): rich formatting for the **main project
note body only**. Journal entries, task text, and release notes remain
plain-text document v1. Both `project_note` and `project_note_revision` are
rebuilt to allow `document_version IN (1, 2)` and the v2 bounds: the separate
plain `title` stays at most 200 characters; stored `body` is at most 40,000
characters; derived `plain_text` is at most 40,202 characters (title, blank
line, visible body). The v1 20,000-character bound is superseded for new
writes, while v1 rows and snapshots remain readable.

Document v2 stores canonical Markdown-subset source text in `body`, not HTML
or JSON:

- paragraphs separated by one or more blank lines, with line breaks inside a
  paragraph;
- one section heading level: a line starting exactly with `##` followed by a
  space;
- bold (`**...**`) and italic (`*...*`) on the same line only; the opening
  marker cannot be followed by whitespace, the closing marker cannot be
  preceded by whitespace, and emphasis never nests (markers inside emphasis
  stay literal);
- flat bulleted lists (lines starting with `-` followed by a space) and flat
  numbered lists (lines starting with ASCII digits, `.`, and a space) without
  indentation or nesting.

Everything else is literal text, including links, bare URLs, images, raw
HTML, code ticks/blocks, blockquotes, `#`/`###` headings, checklists,
underscores, and nested lists; rendering never creates an anchor, image,
script, or raw HTML element and never opens or fetches note content. A
backslash before `\`, `*`, `#`, `-`, `.`, or an ASCII digit resolves to that
literal character; a backslash before any other character stays literal.
The parser/projection is deterministic, implemented natively in
`crates/storage-sqlite/src/board.rs`, and mirrored by the client renderer
(`apps/client/src/board/projectNoteFormat.ts` and
`ProjectNotePreview.tsx`), which maps parsed blocks to plain React headings,
paragraphs, lists, `<strong>`, and `<em>` elements.

Migration 028 converts each current populated note's v1 body into literal v2
source text with the shared escape algorithm (double every `\`, escape every
`*`, then prefix a `\` before a line that starts with `##` followed by a
space, `-` followed by a space, or an ASCII digit), copies the existing
`plain_text` and `updated_at_ms` unchanged, writes the
row at document version 2, and appends one upgrade revision
(`note-revision-v2-upgrade:<project_file_id>`) at the note's existing
`updated_at_ms`. Every earlier v1 snapshot is copied untouched and remains
readable. Cleared notes (clear revision only) and never-saved notes get no
upgrade revision. The 40,000-character stored bound guarantees every
maximum-length 20,000-character v1 body escapes without truncation.

`plain_text` remains derived natively at write time by one version-aware
routine: for v2 it removes block markers and resolves emphasis and escapes to
the visible text (CRLF normalizes to LF in the projection), while v1 is the
body verbatim. The client never writes `plain_text`. A formatting-only body
change appends a revision while leaving the visible projection unchanged.

`Database::get_project_note` returns a known file's current state plus
`revision_number` and `document_version` (1 or 2), or `NotFound` for an
unknown file. A never-saved note has `revision_number` 0, `updated_at_ms`
null, and no revisions. A cleared note differs by keeping its clear revision:
empty title/body with `revision_number >= 1` and `updated_at_ms` set to the
clear time. `Database::set_project_note` takes a `base_revision` checked
against the latest stored revision in one IMMEDIATE transaction. On mismatch
it rejects atomically with `StaleRevision` and changes nothing; the desktop
maps this to `conflict`/`project_note_revision_conflict` so the editor keeps
the draft and never silently retries. A blank save after a populated note
appends a cleared snapshot and deletes the `project_note` row, removing the
derived search projection while keeping history reachable from the empty
editor. New saves and clears write document version 2.

`Database::restore_project_note_revision` also checks the base revision,
rejects unknown snapshots with `RevisionNotFound`, appends the snapshot as a
new revision, and is a no-op when the content is unchanged (including a
legacy cleared v1 state). Restoring a v1 snapshot converts its body with the
same escape routine into literal v2 text as a new revision without rewriting
the v1 snapshot; a v2 snapshot restores verbatim. Earlier snapshots are never
rewritten, so a mistaken clear or restore stays recoverable.

History is read newest-first with `get_project_note_history(project_file_id,
before_revision)`, an exact `total_revisions`, `has_more`, and a
`next_before_revision` cursor. The 500-row limit is a per-read page ceiling
only, not a cap on accessible history: following the cursor reaches every
retained revision, including versions older than the 500 most recent. Rescans
publish the same `project_file` row and never write these tables, so notes
and history survive rescans and restarts.

The desktop Board surface exposes exactly `get_project_note`,
`set_project_note` (now carrying `baseRevision`),
`get_project_note_history`, and `restore_project_note_revision` (schema
version 1, `deny_unknown_fields`, fixed diagnostics: unknown file is
`not_found` with `unknown_board_project`, unknown snapshot is `not_found`
with `unknown_project_note_revision`, stale base revision is `conflict`
with `project_note_revision_conflict`, oversize or malformed input with
invalid revisions or negative base timestamps is `invalid_request`),
permitted through `board.toml` and the main capability. User note text stays
out of diagnostics and logs. The Board card editor loads the note on open,
saves through the same command, shows loading, load-error/retry,
saved/cleared, save-error, stale-draft (latest saved preview with explicit
reload or reapply-draft actions), and an on-demand dated read-only revision
list with preview, restore-as-new-revision, and older-page loading even from
an empty cleared editor. Its body textarea is accompanied by a keyboard-
accessible formatting toolbar (heading, bold, italic, bullet list, numbered
list; Ctrl/Cmd+B and Ctrl/Cmd+I shortcuts; focus and selection restored to
the textarea; a persistent polite status region), a persistent-formatting
hint, and a formatted-preview toggle. Project Detail's saved view, conflict
previews, and revision previews all render through the same validated React
component; v1 snapshots render as literal text. Additional titled sections
beyond the single `##` level, links/code/quotes/checklists, FTS indexing of
`plain_text`, sync classification, and rekeying to `project_id` remain
deferred.

### Implemented timestamped journal

Migration 015 (file-numbered 015; see the ledger note above) adds
`journal_entry` and `journal_entry_revision`, the shipped v1 subset of the
logical `journal_entry` model below. Each row targets one `project_file_id` —
the same interim keying as `project_board_state`, reused until the Phase 4
logical `project` entity exists — and holds an editable journal timestamp
(`occurred_at_ms`, the date the entry is about), a plain-text `body` (at most
20,000 characters), a derived `plain_text` column (mirroring the body at write
time for future search), a fixed `document_version` of 1, an immutable
`created_at_ms`, and an `updated_at_ms` that advances on every content
revision. Document v1 is plain text only, so the v1 sanitization rule is
"bounded plain text without NUL, never blank"; nothing is rendered as HTML or
markup, and the client renders values as text.

Migration 025 (file-numbered 025, verified free against live `main` and open
PRs; the sibling project-note revisions slice reserves 026) adds the nullable
`deleted_at_ms` tombstone plus the `journal_entry_project_deleted_occurred`
index for the two-stage deletion flow (NQ-10, option J3). Stage 1 stamps
`deleted_at_ms`: the entry and all its revisions leave the active list, active
totals, and merged Project Detail timeline, and wait in a separate journal
history section where it can be restored until purge. Restore clears only the
tombstone, preserving the journal date, body, timestamps, and every retained
revision. From an entry's revision history an individual older revision can be
removed without renumbering the remaining revisions or changing the current
snapshot; the latest/current revision cannot be removed individually. To
remove the last saved text, a deleted entry can be purged together with all
remaining revisions. **Deletion and both history removals affect only the
active database with no UI undo; they do not erase earlier schema backups.**
Earlier `.backup.db` copies stay intact, and restoring a pre-deletion backup
can bring removed text (including purged entries and removed revisions) back.
Deleting the underlying file row still cascades entries and their revisions.
No journal action (create, edit, delete, history removal, or restore) emits an
`activity_event` row, so no deleted text enters immutable activity history.

`Database::create_journal_entry` inserts the entry with revision 1 in one
IMMEDIATE transaction; `list_journal_entries` returns active entries ordered
by journal timestamp (then entry ID, exact active total, 500-row read bound)
together with a separately bounded deleted section ordered newest tombstone
first (exact deleted total, 500-row read bound); `update_journal_entry`
appends the next revision and advances only `updated_at_ms`, leaving
`created_at_ms` untouched, and rejects edits to deleted entries with
`Conflict`; `journal_history` returns either active or deleted entries with
their revisions oldest-first, so the latest revision always matches the entry
row. `delete_journal_entry` moves an active entry to history (`NotFound` when
missing, `Conflict` when already deleted or given a negative stamp);
`restore_journal_entry` returns a deleted entry to the active journal
(`Conflict` when already active); `purge_journal_entry` removes a deleted
entry and every remaining revision (`Conflict` for an active entry);
`remove_journal_revision` deletes one older revision without renumbering
(`NotFound` for unknown entry/revision, `Conflict` for the current revision).
Saving the identical timestamp and body is a no-op that appends nothing.
Unknown files and unknown entries are `NotFound`; oversize, NUL, blank, or
negative-stamp writes are `Conflict`. Rescans publish the same `project_file`
row and never write these tables, so active and deleted entries survive
rescans and restarts.

The desktop journal surface exposes exactly `get_journal`,
`create_journal_entry`, `update_journal_entry`, `get_journal_history`,
`delete_journal_entry`, `restore_journal_entry`, `purge_journal_entry`, and
`remove_journal_revision` (schema version 1, `deny_unknown_fields`, fixed
diagnostics: unknown file is `not_found` with `unknown_board_project`, unknown
entry/revision is `not_found` with `unknown_journal_entry`, journal state
conflicts including editing a deleted entry are retryable `conflict` with
`journal_entry_conflict`, oversize or malformed input is `invalid_request`),
permitted through `board.toml` and the `main` capability. Each Board card has
a keyboard-operable "Journal" toggle button (`aria-expanded`/`aria-controls`)
opening an inline panel with the active entry list, a separate journal history
section for deleted entries, an add form (date plus body), per-entry editing,
on-demand revision history, two-step inline confirmation for deletion and each
history removal (cancel focused first, cancel returns focus to its trigger,
success focuses the next available entry or list heading, and a persistent
live region announces success/failure with failed actions retryable), and
restore available until purge with no timed undo. States covered: loading,
load-error with retry, empty journal, saved entries, add/edit validation
errors, save error (draft retained), delete/history confirmation, restore,
history removal, purge, and bounded-list totals. No new navigation was added.
User text stays out of logs, diagnostics, and path-bearing payloads.

FTS indexing of `plain_text`, sync classification, base-revision conflict
detection, and rekeying to `project_id` remain deferred. Tasks and checklists,
the semantic-activity timeline, and backup/recovery are separate Phase 5 items
and are untouched.

## Modeling principles

- A logical song (`project`) is not a file (`project_file`), and a file is not a
  device path (`file_location`).
- Every domain entity has a stable UUIDv7 string ID. Paths, filenames, Drive
  IDs, and hashes are attributes, not primary keys.
- Extracted facts live in immutable parser snapshots. User-authored values live
  on domain entities or explicit overrides. Inferences live in suggestions with
  evidence. The three are never collapsed into one unexplained value.
- Missing, archived, abandoned, and deleted are distinct states.
- Syncable and device-local data are classified at the table/field level.
- Application mutations and their sync operation are committed atomically.
- General application timestamps are UTC Unix milliseconds. Filesystem change
  detection uses signed Unix nanoseconds in the migration-005 storage boundary
  so adjacent writes remain distinguishable; user-entered calendar dates
  remain ISO local dates when time zone semantics would be misleading.
- Deletions of syncable records use tombstones long enough for offline replicas.

## Entity overview

```mermaid
erDiagram
    PROJECT ||--o{ PROJECT_FILE : groups
    PROJECT_FILE ||--o{ FILE_LOCATION : located_on_device
    PROJECT_FILE ||--o{ METADATA_SNAPSHOT : parsed_as
    METADATA_SNAPSHOT ||--o{ SNAPSHOT_PLUGIN : contains
    PLUGIN ||--o{ SNAPSHOT_PLUGIN : identified_as
    METADATA_SNAPSHOT ||--o{ SAMPLE_REFERENCE : contains
    PROJECT ||--o{ PROJECT_TAG : tagged
    TAG ||--o{ PROJECT_TAG : applies
    PROJECT ||--o{ TASK : has
    PROJECT ||--o| PROJECT_NOTE : has_main_note
    PROJECT ||--o{ PROJECT_NOTE_REVISION : preserves
    PROJECT ||--o{ JOURNAL_ENTRY : journals
    PROJECT ||--o{ ACTIVITY_EVENT : records
    PROJECT ||--o{ WORK_SESSION : tracks
    PROJECT ||--o{ RELEASE_TRACK : included_as
    RELEASE ||--o{ RELEASE_TRACK : orders
    PROJECT_FILE ||--o{ EXPORT_ASSOCIATION : may_export
    EXPORTED_AUDIO ||--o{ EXPORT_ASSOCIATION : linked_by
    EXPORTED_AUDIO ||--o{ EXPORT_LOCATION : located_on_device
    PROJECT_FILE ||--o{ FILE_RELATIONSHIP : source
    PROJECT_FILE ||--o{ FILE_RELATIONSHIP : target
    WORKFLOW_STAGE ||--o{ PROJECT : contains
```

The diagram omits operational, artwork, custom-field, and sync tables for
readability.

## Provenance and effective values

Do not build a generic entity-attribute-value store for core fields. Instead:

- `project` stores authoritative manual/product fields such as display name,
  stage, progress, rating, priority, favorite, genre override, key override, and
  release intent.
- `metadata_snapshot` stores extracted title, BPM, FL version, embedded project
  time, arrangement estimates, and structural counts.
- suggestion tables store inferred genre/key/version/export candidates with
  algorithm version, score, evidence, and review state.
- the query/application layer returns an effective value envelope where useful:

```json
{
  "value": 122.0,
  "provenance": "extracted",
  "confidence": "high",
  "sourceId": "snapshot UUID",
  "observedAt": "2026-09-04T16:00:00Z",
  "status": "available"
}
```

Allowed provenance values are `manual`, `extracted`, and `inferred`. Availability
is separate: `available`, `unavailable`, `unsupported`, or `failed`. A manual
override wins presentation but does not delete the extracted suggestion.

## Core tables

Fields below are a logical starting point, not executable SQL. All syncable
tables also carry `created_at_ms`, `updated_hlc`, `updated_by_device_id`, and
nullable `deleted_at_ms` unless explicitly immutable.

### Identity and workflow

`project`

- `id` primary key
- `display_name` required, user-authoritative
- `workflow_stage_id` foreign key
- `progress_percent` integer, nullable, check 0–100
- `rating` integer, nullable, check 1–5
- `priority` check `none|low|medium|high`
- `is_favorite` boolean
- `disposition` check `normal|abandoned|deprecated`
- `archived_at_ms` nullable; archive is not deletion
- manual musical fields: `genre`, `subgenre`, `musical_key`, `scale`, `mood`,
  `artist_alias`, `label_name`, `target_release_date`, `release_date`
- `current_file_id` nullable foreign key chosen by user/application policy

`workflow_stage`

- `id`, `name`, `rank_key`, `built_in_key` nullable (migration 013: `NULL`
  for custom stages; the five seeded stages `ws_idea`..`ws_finished` keep
  their stable non-null built-in keys, and renaming a stage never changes
  its key)
- `is_terminal`, `is_archived_stage` (retained in storage; the archived flag
  is not exposed on the board response until archived-stage behavior exists,
  and seeded/custom stages are created non-archived)
- The built-in Finalized stage is protected from deletion. Rename is allowed.
  Only Finalized counts as ready. Custom stages cannot become terminal (BW-3).
- deletion is rejected while referenced unless a replacement stage is
  supplied; with a replacement, referencing rows are reassigned and the
  stage is deleted in one transaction. The last remaining stage cannot be
  deleted
- `rank_key` is unique and defines board order ascending (then `id`);
  reorder renumbers densely from 0 inside one transaction using a temporary
  offset, create appends at `max(rank_key) + 1`, and delete may leave gaps

`project_file`

- `id`, `project_id`
- `display_filename`, `extension` (initially always `.flp`)
- `byte_size`, `filesystem_created_at_ms`, `filesystem_modified_at_ms`
- `availability` summarized as `available|missing|offline|permission_denied`
- `full_content_hash` nullable and `quick_fingerprint` nullable
- `current_snapshot_id` nullable
- no absolute path in the sync projection

`file_location` — device-local

- `id`, `project_file_id`, nullable `scan_root_id`, nullable
  `detached_scan_root_id`
- `locator_key` is the boundary-owned `LocatorKeyV1`; `relative_path` is the
  display spelling; `normalized_path` is retained as v4 migration-history data
- `byte_size`, legacy `modified_at_ms`, and checked `modified_at_ns`
- legacy `volume_id`/`filesystem_file_id`, plus nullable bounded-decimal
  `identity_volume_serial`/`identity_file_id`
- `presence` check `present|missing`, `last_seen_scan_run_id`,
  `last_seen_at_ms`, `created_at_ms`, and `updated_at_ms`
- active rows use the unique `file_location_active_locator` index on
  `(scan_root_id, locator_key COLLATE BINARY)`; detached rows are excluded
- `file_location_root_presence_locator` indexes
  `(scan_root_id, presence, locator_key COLLATE BINARY)`
- `file_location_encoded_identity` is a non-unique lookup on
  `(identity_volume_serial, identity_file_id)`; hardlink aliases
  keep one location row each: availability is tracked per path, so
  when one alias disappears, the other remains available
- migration 005 replaces normalized-path staging indexes with the unique
  `scan_stage_observation_locator` `(run_id, locator_key COLLATE BINARY)` and
  ordered `scan_stage_observation_locator_order` `(run_id, locator_key
COLLATE BINARY, id)` indexes

Migrations 004 and 005 implement a deliberately smaller device-local subset for
the filesystem-only checkpoint: no absolute path is exposed, and
`file_location` stores a boundary-owned locator key separately from its
display-relative spelling, nanosecond metadata, bounded decimal identity,
`present|missing` state, and last-seen run markers. Detached root history keeps
the former root ID after configuration removal. The execution boundary rejects
cancelled or invalidated runs; traversal must withhold publication for offline,
denied, partial, or resource-limited enumerations.

`file_relationship`

- `id`, `from_project_file_id`, `to_project_file_id`
- `kind` check `version_of|duplicate_of|derived_from`
- `source` check `manual|confirmed_suggestion`
- `created_at_ms`, `reversed_at_ms` nullable

`version_suggestion` — local/recomputable except review decisions

- candidate file/project IDs, `ruleset_version`, `score`
- `band` check `unlikely|review|strong`
- `state` check `pending|confirmed|rejected|expired`
- JSON `evidence` using a versioned schema
- a rejection fingerprint prevents the same suggestion from recurring

### Parser snapshots and dependencies

`metadata_snapshot` — migration 010 ships the subset described above; additional
logical fields below remain proposals

- `id`, `project_file_id`
- input fingerprint, parser adapter ID/version, protocol version, schema version
- shipped `outcome` check `complete|partial|unsupported|failed|rejected`
- parsed timestamps and duration; failure category and safe diagnostic code
- extracted project title/comments/author/genre where available
- FL Studio version/build, BPM, PPQ, time signature
- duration estimate milliseconds, bar estimate, estimate confidence/method
- FL embedded time value and explicit confidence; never tracked work
- counts for arrangements, patterns, channels, playlist/mixer tracks,
  automation, markers, MIDI notes/controllers
- `diagnostic_summary_json`; raw traceback/log stays device-local

`arrangement_summary`

- `id`, `metadata_snapshot_id`, parser-local stable ordinal, name
- selected flag, raw maximum end ticks, estimated duration/bar count,
  uncertainty reason

`plugin`

- canonical `id`, normalized name, display name, vendor nullable
- kind `instrument|effect|unknown`
- format `native|vst2|vst3|other|unknown`
- normalized plugin identifier nullable
- uniqueness is conservative; aliases remain separate until evidence supports a
  merge

`plugin_alias`

- `id`, `plugin_id`, observed name/identifier, normalization version

`snapshot_plugin`

- `metadata_snapshot_id`, `plugin_id`, role, instance count
- `missing_state` check `present|missing|unknown` (only when detectable)
- source locations/counts; never stores or loads plugin DLL content

`sample_reference`

- `id`, `metadata_snapshot_id`, display basename, normalized extension
- reference form `absolute|relative|data_path|unknown`
- missing state and optional non-sensitive relative hint
- absolute resolved location belongs in device-local `dependency_location` and is
  excluded from sync by default

### Project management

`project_note` — migrations 014, 026, and 028 ship the v1/v2 subset below;
FTS indexing and sync classification remain proposals

- `project_file_id` primary key (interim keying, as in `project_board_state`;
  becomes the logical `project_id` when the Phase 4 entity exists)
- separate plain-text `title` (heading, at most 200 characters) and `body`
  (at most 40,000 characters; document version 2 stores the bounded
  Markdown-subset source text above, while version 1 plain text stays
  readable; body only, never journal entries or tasks)
- derived `plain_text` (at most 40,202 characters) for future search, rebuilt
  natively on every write from title plus visible body and removed from the
  current row when clearing; the client never writes it
- `document_version` 1 or 2 (writes, clears, and restores use 2); every
  `project_note_revision` snapshot stores the document version it was written
  with, and migration 028 preserves all v1 snapshots while recording one v2
  formatting-upgrade revision per populated note
- `updated_at_ms`; `set_project_note` and restore check the caller's
  `base_revision` against the latest stored revision, so stale writes reject
  atomically while local saves, clears, and restores append immutable full
  snapshots and identical saves no-op. Revisions stay retained for the life
  of the owning file, read newest-first in pages whose 500-row ceiling is per
  read (cursor-paged so every version remains accessible)

`journal_entry` — migrations 015 and 025 ship the v1 subset below; sync and
FTS behavior remain proposals

- `project_file_id` (interim keying, as in `project_board_state`; becomes the
  logical `project_id` when the Phase 4 entity exists)
- `occurred_at_ms` (editable journal timestamp) alongside the immutable
  row `created_at_ms`; `updated_at_ms` advances on every content revision
- plain-text `body` (at most 20,000 characters, never blank, no NUL) with a
  derived `plain_text` copy for future search
- `document_version` fixed to 1 (the sanitization schema version: v1 stores
  and renders text only)
- `deleted_at_ms` nullable tombstone (migration 025): NULL while active, set
  while the entry waits in the separate journal history section; restore
  clears it and preserves the journal date and retained revisions; purge
  removes the deleted entry and all remaining revisions together; deletion and
  history removals affect the active database only with no UI undo, while
  earlier schema backups stay intact and can restore removed text
- `journal_entry_revision` preserves every version (revision 1 is the
  creation), ordered by revision number; saving identical content appends
  nothing; older revisions can be removed individually without renumbering or
  changing the current snapshot, while the current revision requires
  deleting and purging the entry

`task` — migration 016 ships the v1 subset below; category and revision
history remain proposals

- `id`, `project_file_id` (interim keying, as in `project_board_state`;
  becomes the logical `project_id` when the Phase 4 entity exists)
- `title` (required plain-text, at most 200 characters, stored trimmed) and
  `notes` (optional plain-text, at most 2000 characters)
- `completed_at_ms` nullable (set means done); `due_date_ms` nullable UTC
  instant (the client date field means UTC midnight so it round-trips as the
  same calendar day)
- `rank_key` dense per-project order; `created_at_ms` immutable,
  `updated_at_ms` on every mutation
- at most 200 tasks per project in v1; the completion summary
  (`total_count`, `completed_count`) is derived per read, never stored

`tag`, `project_tag`

- tag `id`, display name, normalized name, optional color later
- unique normalized live name; join records have their own sync metadata so
  concurrent add/remove behavior is defined

`project_collaborator`

- `id`, `project_id`, display name only; it is creative metadata, not an account
  or permission principal

`custom_field_definition`, `project_custom_field_value`

- definitions specify name, type, validation, and order
- values use typed nullable columns or validated JSON; definitions are not
  allowed to shadow core fields

### Releases and artwork

`release`

- `id`, title, kind `album|ep|soundtrack|collection`, description, notes
- target and actual release dates; optional artwork ID

`release_track`

- `id`, `release_id`, `project_id`, `rank_key`, optional display track number
- unique live `(release_id, project_id)`; one project may belong to many releases

Migration 033 implements the release subset: a release stores title, kind,
release-scoped plain-text notes, archive timestamp, and creation/update stamps;
an ordered track stores the release, logical project, stable rank, and stamps.
Displayed track numbers are the dense 1..N order, so removing a middle track
does not leave a visible number gap. There is no unique-title constraint. One
release allows up to 500 tracks so reorder requests and reads stay bounded.

`artwork`

- `id`, media type, pixel dimensions, byte size, content hash
- user-visible ownership and crop metadata
- original local source path is never required and remains device-local

`asset_location` — device-local plus optional sync reference

- `artwork_id`, device cache path, Drive blob file ID nullable, availability
- synchronized artwork uses an optimized derivative by explicit policy; the
  original is not automatically uploaded

**Delivered in migrations 033, 034, 035 and 037 (backend-only release
foundation, version preservation, archive scopes, undo removal,
per-release audio, and the release-notes bound):** existing
`project_file` rows start as one logical project each, with the same opaque ID;
new discoveries receive the same default through a storage trigger. This
provides the G1 membership key. `project_version_selection` stores the
independent current-FLP and final-export picks per project.
`release_track_version` stores candidate files and the optional selection for
each release membership. `release` stores title, kind, notes, archive state, the
per-release audio requirement (default off), and timestamps. Notes are
release-scoped, written through the create/rename commands, and read back
with the release; the 20,000 UTF-16-unit limit is enforced in Rust and
mirrored by the migration 037 SQLite check.
`release_track` stores stable rank keys, rejects duplicate membership, appends
new membership after the current maximum, removes only membership rows (with a
one-slot undo stash per membership), and reorders an exact track set atomically
while preserving version choices.
Releases are not unique by title; archiving one never archives its projects.
Branching copies editable project state into an unedited discovered file and
adds that file only to the source release track. Manual same-song merge and
unmerge remain deferred.

Release completion is calculated on read. When a current-FLP pick exists, only
that version's built-in Finalized stage, active present source location, and
non-archived project make a track ready; with no explicit pick, readiness
keeps its earlier any-file behavior. An album's older selected track version
does not override the project-current readiness check. Zero-track and
all-archived releases are not ready (P8-D9/D10/D11).
The native Board query accepts release IDs in its existing `albums` filter and
matches active release memberships. The current Board album selector remains
disabled in the client, so enabling choices and composing the result in the
renderer are still a UI seam. Migration 036 adds the parser Genre field (event
206) and per-project manual Genre choices with file-wins precedence; genre
display in Board/Library and genre filter matching remain a later step.

**Delivered in migration 038 (owned release covers, backend/native):** a
picked image is copied into the one owned app-data asset store at
`storage/assets/<sha256>.<ext>`; the original file is never referenced
afterwards, so deleting it cannot affect the cover. The `artwork` table
stores one row per distinct image (`id`, lowercase-hex `content_hash`
unique, `media_type` jpeg/png/webp, `width_px`, `height_px`, `byte_size`,
`has_alpha`, `created_at_ms`) and `release.cover_artwork_id` is the only
ownership link, so identical bytes picked for several releases share one
row and one file. Admission sniffs content (JPEG/PNG/WebP only) and fully
decodes under hard bounds (64 MiB, 16,384 px per side, 48 MP) before any
write; a rejected replacement retains the previous cover, and removal
clears only that release's reference (owner answers Q5/Q6). Reads project
`cover` with availability (missing owned copy reads unavailable, never an
error) and advisory FC-profile warnings (`cover_not_square`,
`cover_below_recommended_size`, `cover_format_not_jpeg`, `cover_has_alpha`,
`cover_above_recommended_byte_size`), which never gate a decodable image.
Thumbnails are a bounded local cache by content hash (256 entries /
64 MiB, oldest evicted, regenerated on demand). `create_backup_with_assets`
writes the usual database backup plus a sibling `<stem>.assets/` directory
holding hash-verified owned images and `manifest.json`; restoring verifies
each file by streaming hash into a fresh location and reports missing or
corrupt hashes without blocking the database restore.

### Exports and playback

`exported_audio`

- `id`, display filename, format, size, duration, sample rate/channels nullable,
  content hash nullable
- represents an audio asset independent of a device path
- **Delivered in migration 020 (issue #503, export enumeration):** `id`,
  bounded `display_filename`, closed `format` (`wav`/`mp3`/`flac`), `byte_size`,
  `modified_at_ns`, and nullable `duration_ms`, `sample_rate_hz`, `channels`,
  and lowercase 64-hex `content_hash`. Enumeration reads metadata only; it
  never fills duration/sample rate/channels or hashes content. A changed
  source identity/fingerprint at the same active locator preserves the old
  asset/location history and creates a new asset row instead of deleting or
  mutating historical rows.

`export_location` — device-local

- `id`, `exported_audio_id`, `device_id`, path and presence fields analogous to
  `file_location`
- **Delivered in migration 020 (issue #503, export enumeration):** `id`,
  `exported_audio_id`, `scan_root_id` (or `detached_scan_root_id` after root
  removal; root removal never deletes export rows), boundary-owned relative
  `locator` and `locator_key` (never renderer/absolute paths; ADR-007
  forbidden forms are rejected), canonical decimal
  `identity_volume_serial`/`identity_file_id`, `hardlink_count`, enforced
  `ambiguous_hardlink` flag (unknown or multiple links are ambiguous),
  `presence` (`present`/`missing`/`offline`/`permission_denied`; this slice writes
  `present` and reversible `missing` only), `last_seen_enumeration_id`,
  `last_seen_at_ms`, `retired_at_ms` for replacement history, and
  created/updated stamps. The active unique index is `(scan_root_id,
locator_key COLLATE BINARY)` for non-retired rows. Export locations and
  decisions are device-local with no syncable media path fields. Only an
  authoritative complete enumeration of an enabled local NTFS root may mark
  unseen rows `missing`; partial/denied/offline/cancelled/changed runs leave
  committed rows untouched. Content reads are still refused: ambiguous
  hardlinks are explicitly refused and every candidate requires the later
  explicit media-read grant.
- Storage API: `Database::apply_export_enumeration` validates and atomically
  applies one complete metadata enumeration; `Database::list_export_candidates`
  returns bounded path-free pages (maximum 100 items) with an opaque root/offset
  cursor and fixed content-read refusal policy. Rust remains the sole writer.
- **Updated in migration 024 (issue #508, unavailable-file recovery):**
  `export_location.presence_since_at_ms` (backfilled from `updated_at_ms`)
  stamps when the current presence value began and changes only on a real
  presence transition. Writers are exactly two, each in one transaction and
  fenced by the root generation/configuration revision captured before
  traversal (`apply_export_enumeration_fenced`,
  `apply_export_unavailable_outcome`): a completed authoritative enumeration
  observes files as `present` (restoring any non-present row in place) and
  moves unseen `present`/`offline`/`permission_denied` rows to reversible
  `missing` — absence is still claimed only by a completed run; a root-level
  `Denied` outcome stamps `permission_denied` and `RootUnavailable` stamps
  `offline` on `present` rows (reason updates between the two are allowed,
  `missing`/retired/detached rows are untouched, and nothing is ever marked
  missing by these outcomes). Partial, cancelled, resource-limit, and other
  non-authoritative or stale-fenced runs write no presence at all. Presence
  changes never delete or rewrite `exported_audio`, `export_association`, or
  manual-decision rows; association summaries additionally surface
  `presence_since_at_ms`. Missing remains a reversible presence state, not a
  deletion tombstone, and all presence details stay device-local.

`export_association`

- `id`, `project_file_id`, `exported_audio_id`
- `state` check `suggested|confirmed|rejected`
- score, algorithm version, evidence JSON, manual override timestamp
- **Delivered in migration 021 (issue #504, export matcher):** `id`,
  `project_file_id`, `exported_audio_id`, `state` (`suggested`/`confirmed`/
  `rejected`), integer `score` in `0..=100`, bounded
  `algorithm_version` (`export-match-v1` for the current deterministic
  matcher), bounded `evidence_json` (valid JSON, at most 4096 bytes), nullable
  `manual_override_at_ms` required for manual `confirmed`/`rejected` rows and
  absent for `suggested` rows, plus `created_at_ms`/`updated_at_ms`. A unique
  index on `(project_file_id, exported_audio_id)` enforces one authoritative
  state per pair: rejection memory survives rescans and algorithm-version
  changes instead of creating a fresh suggestion row. No path, locator, folder,
  audio-content, token, or syncable media field exists in the table.
- **Suggestion-only and manual authority:** matcher recomputation
  (`Database::recompute_export_associations`) creates or updates only
  `suggested` rows. It never writes `confirmed`, never auto-confirms, never
  overwrites or deletes manual confirmed/rejected rows, and never deletes rows
  on missing files, rescans, restarts, disabled/removed roots, or algorithm
  changes. Replaying the same inputs and matcher version leaves rows
  byte-identical (including timestamps). An algorithm-version change updates
  unreviewed suggestion rows with the new version/evidence while leaving manual
  decisions with their original version, evidence, state, and override
  timestamp. The evaluation rules come from the pure
  `fruitboard-export-matcher` boundary using validated stored display metadata
  and bounded stored folder components only; planted/outside saved FLP strings
  are never accepted, and no filesystem, audio, hash, network, clock, or
  playback operation occurs. Name heuristics keep stem/sample-like candidates
  as explicit unreviewed suggestions; classification is never presented as
  fact. Suggestion evidence labels are bounded/truncated safe text and clauses
  carry fixed codes, deterministic weights, ambiguity, rule version, and the
  `likely`/`unreviewed_suggestion` presentation contract.
- **Delivered in migration 022 (issue #505, confirmation and manual override):**
  `export_association` adds `origin` (`suggestion`/`manual_association`/
  `replacement_reconfirmation`), nullable bounded `manual_provenance_json`
  (valid JSON, at most 4096 bytes, deterministic `provenanceVersion: 1`
  payload with fixed action/state/origin codes, prior decision metadata,
  previous evidence SHA-256, timestamp, replacement link, and both previous and
  replacement fingerprints for `replacement_reconfirm` decisions only), and a
  nullable opaque `replaces_association_id` historical link (no foreign-key
  cascade; removing the old row leaves newer association history intact). New immutable
  `export_association_decision` rows record each revision's action, previous
  state/origin/score/algorithm version/evidence digest, decision timestamp, and
  provenance JSON; new `export_replacement` rows record previous/replacement
  asset and location IDs, path-free SHA-256 source fingerprints (identity,
  size, and modification time tuple), identity-changed flag, and detection
  timestamp. Applied forward-only with pre-migration backup and rollback on
  SQL failure.
- **Manual write authority:** `Database::confirm_export_association` and
  `Database::reject_export_association` require an opaque association ID and
  its displayed path-free fingerprint, write the timestamp/provenance/history
  revision in one short transaction, support explicit confirmed/rejected
  overrides with appended history, and are idempotent for repeated identical
  decisions. `Database::associate_export_manually` accepts only an existing
  project file plus an enumerated candidate with an active `present` location
  inside an enabled qualified local-NTFS root and matching fingerprint; it
  accepts no path or directory search and performs no filesystem I/O.
  `Database::reconfirm_replaced_export` requires a confirmed historical
  association, a recorded changed-identity/fingerprint replacement, active
  present replacement candidate, and both expected fingerprints; it records
  `replaces_association_id` plus both previous and replacement fingerprints in
  the decision provenance, leaves the old association/manual decision/history
  intact, and upgrades or creates the replacement association in one short
  transaction. Replacement chains (`A -> B -> C`, bounded to 64 links; cycles or
  mismatched stored fingerprints fail closed) are walked transitively: the read
  model binds pending re-confirmation and its old/new fingerprints to the
  nearest valid confirmed ancestor and terminal pending replacement (so `A`'s
  summary targets active `C`, not retired `B`), and re-confirmation requires
  the last valid confirmed ancestor as anchor and a non-superseded terminal
  target. Re-confirming against a retired/pending intermediate or using a
  still-pending common-confirmed intermediate as anchor is rejected. Common
  confirmation or manual association of a replacement suggestion remains a
  `confirmed` row but does not clear pending replacement re-confirmation and
  does not become `confirmed_current`; pending state clears only when a
  confirmed association for the terminal replacement is linked to the last
  valid confirmed ancestor and records that ancestor's and the replacement's
  fingerprints via `replacement_reconfirm`. If an intermediate was validly
  re-confirmed first, it becomes the anchor for the next replacement while the
  older association remains settled at that intermediate. `Database::remove_export_association`
  deletes only the association row and its decision state, never `exported_audio`,
  `export_location`, roots, or the audio file. Matcher recomputation still
  updates only `suggested` rows, so manual decisions and rejection memory
  survive rescans, restarts, missing files, and algorithm-version changes.
- **Read model and future sync:** `Database::list_export_associations` (and
  project-filtered `list_project_export_associations`) returns bounded
  path-free pages (maximum 100 items) of opaque IDs, approved bounded display
  labels, state, origin, optional validated suggestion evidence/rule version/
  score, manual timestamp/provenance, subject fingerprint/presence/retirement,
  replacement signature details (previous/replacement fingerprints and
  identity change) when present, fixed playback gate, and created/updated
  stamps; an opaque `v1:<offset>` cursor cannot carry paths or filenames.
  `Database::list_export_association_decisions` returns bounded immutable
  provenance history (maximum 100 revisions). Playback gate values are
  `not_confirmed`, `replacement_reconfirmation_required`, `subject_unavailable`,
  `refused_ambiguous_hardlink`, and `confirmed_current`; `confirmed_current`
  still grants no media-read permission or playback capability (owned by #506).
  `list_export_association_decision_projection` returns only decision
  identity/state/decision time for confirmed/rejected rows (excluding suggested
  rows, paths, labels, audio, tokens, fingerprints, provenance, and raw
  evidence) as the bounded input for future Phase 12 (formerly Phase 11) sync design. Manual
  decisions remain authoritative.

- **Delivered in migration 023 (issue #506, safe local media protocol):**
  `scan_root_media_grant (scan_root_id PRIMARY KEY REFERENCES scan_root(id)
  ON DELETE CASCADE, granted_at_ms INTEGER > 0)`. Absence of a row means
  scanner configuration exists but audio content must not be read; roots
  predating the migration are the existing-root upgrade case and behave
  identically until an explicit grant. `Database::grant_scan_root_media_read`
  is idempotent and preserves the first grant timestamp;
  `Database::revoke_scan_root_media_read` deletes only the grant row;
  `Database::scan_root_media_grant` reads the effective timestamp. Scan-root
  read models carry `mediaReadGranted`/`mediaReadGrantedAtMs` derived from
  the join. `Database::load_export_playback_subject` returns the native-only
  subject (association/export/root IDs, gate, fingerprint, format, active
  locator, identity/size/mtime, ambiguity/presence/retirement, and grant
  timestamp) with no `Debug`/`Serialize`; playback sessions and tokens are
  ephemeral native memory, never persisted in any table. Applied
  forward-only with pre-migration backup and rollback on SQL failure
  (covered by the migration 023 rollback/backup-recovery test).
- **Player slice (issue #507, no migration):** playback remains ephemeral by
  design. The accessible desktop player consumes the #506 session commands
  and stores no playback position, token, volume, or status in any table,
  log, sync projection, or durable renderer storage; a restart renders the
  idle confirmed card with no session, so nothing resumes. Changed or
  unavailable targets are read from the existing association gate, presence,
  fingerprint, and replacement fields; no schema field is added or altered
  and migration 024 is not used by this slice.

Mobile preview is a different asset/derivative, not a flag that uploads the
desktop master.

### Activity and time

`activity_event`

- `id`, `project_file_id` (interim keying, as in `project_board_state` and
  the shipped journal tables; becomes the logical `project_id` when the
  Phase 4 entity exists), semantic event type, `occurred_at_ms`
- actor/device ID, concise versioned payload, optional source entity ID
- dedupe key for repeatable scanner events
- only meaningful user/history events; scanner diagnostics are not stored here

`work_session`

- `id`, `project_id`, start/end, active seconds
- source `automatic|manual`, confidence, heuristic version
- user-adjusted flag and optional note
- supporting evidence summary; no keystroke/content capture

`historical_activity_signal`

- `id`, `project_id`/`project_file_id`, timestamp, type such as
  `filesystem_modified` or `version_observed`
- supports a history visualization, never synthesized duration

### Scan operations — device-local

The [Phase 2 execution contracts](docs/PHASE_2_EXECUTION_PLAN.md) define root
configuration revisions, generation/lease validation, run-scoped staging,
atomic publication and recovery semantics for #36/#38/#40. Migration 003 ships
the #38 execution portion, migration 004 adds the fenced staging/publication
storage boundary plus a small committed location read model, and migration 005
adds the locator-key and bounded-identity integration contract. The bounded
enumeration (#36), watcher foundation (#37), durable worker composition (#38),
and staging/publication read model (#40) have since landed, together with the
scan console and Library adapter. Scanning is included in the default
desktop build and remains unqualified; assignment of the remaining platform
and resource evidence stays with the Phase 2 integration index. See the
[durable execution evidence](docs/PHASE_2_DURABLE_EXECUTION.md) and
[publication evidence](docs/PHASE_2_DURABLE_PUBLICATION.md).

`scan_root`

- `id`, `device_id`, display name, absolute/canonical path, enabled
- watch/reconciliation state, cloud hydration policy, last successful scan
- root availability and last safe error code
- #34 implements the stored subset (id, display name, canonical path,
  enabled, availability, last error code) via migration 002; migration 003
  adds execution configuration revision and generation, and migration 004 adds
  last-success markers. Watch state and hydration policy arrive with later
  slices.

`scan_run`

- `id`, `scan_job_id`, `scan_root_id`, generation and configuration revision
- retry-chain ID and attempt, process session ID, opaque lease token/deadline
- state/outcome, cancellation flag, start/finish timestamps and safe error code

`scan_job`

- `id`, root, kind, queued/running/terminal state, priority and not-before time
- retry-chain ID, persisted attempt/max-attempt budget, follow-up and
  cancellation flags, safe error code
- partial unique active-root index prevents event-storm duplication

`scan_session`

- process session ID and start/end timestamps; starting a new session interrupts
  prior running attempts and requeues their existing retry chains with persisted
  budgets/backoff. Enabled roots without eligible work may receive one recovery
  job; cancelled and exhausted chains are not replaced implicitly. Exhaustion
  uses terminal state and attempt budget, not a diagnostic error string.

Run history is retained after root removal as detached operational evidence;
the removed configuration is not recreated by an old job. Staging rows and
committed file/location data are shipped by migrations 004-005; production
activation and platform/resource qualification remain separate.

Detailed logs are rolling structured files, not unbounded database rows.

Terminal scan history maintenance keeps each root's newest 200 terminal runs
and every run newer than 30 days. Runs referenced by a root's last successful
publication, any file location, or any staging row are always protected;
their jobs remain protected too. Staging, library rows, active work, and
sessions are never changed by this maintenance. These exceptions mean the
policy is a retention window, not a hard bound on total stored rows. Staging
and session lifetime policies remain separate work.

Migration 008 adds indexes for old-terminal keyset reads, per-root recency,
and reference guards. Session startup examines at most 64 runs and 64 jobs;
subsequent scan lease polls (including idle polls) continue the sweep with
the same per-pass budget. Process-local cursors advance over protected rows,
reset after reaching the end or changing policy, and restart at the beginning
when the database is reopened. Keep-window overrides are limited to 10,000
runs per root so each indexed threshold lookup also has a fixed upper bound.
Maintenance errors do not fail session creation or discard a committed lease.

### Devices and sync

`device`

- stable installation ID, user-assigned name, platform, first/last seen
- contains no hardware fingerprint

`sync_operation` — append-only/outbox

- `operation_id`, origin device, monotonic origin sequence, HLC timestamp
- entity type/ID, operation kind, base revision/hash, versioned payload
- applied/uploaded timestamps and payload hash

`sync_cursor`

- backend ID, remote file/change token, last successful attempt, safe error state

`sync_conflict`

- `id`, entity/field, local and remote operation IDs, conflict type
- preserved values, state `unresolved|resolved`, chosen/merged operation

`sync_asset`

- local asset ID, Drive file ID/version/etag, content hash, state

OAuth tokens are not database rows. They live in platform secure storage on
desktop and memory/session-managed browser authorization on the PWA.

## Sync classification

| Data                                                                   | Default                               |
| ---------------------------------------------------------------------- | ------------------------------------- |
| Projects, stages, ratings, tasks, tags, notes, journal, releases       | Syncable                              |
| Selected normalized parser metadata and plugin/sample display metadata | Syncable                              |
| Absolute roots and file/export/dependency paths                        | Device-local                          |
| Scanner jobs/runs/logs and parser tracebacks                           | Device-local                          |
| Work sessions and meaningful activity events                           | Syncable                              |
| OAuth tokens                                                           | Secure store only, never sync payload |
| Artwork optimized derivative                                           | Opt-in syncable                       |
| FLPs and original audio exports                                        | Never metadata-synced                 |

Phase 0 confirms that work sessions and meaningful activity events are
syncable after the user explicitly enables Google Drive sync; they do not
require a second, category-specific opt-in by default. This supports consistent
PWA history and analytics. Raw process/window observations and low-level
tracking evidence remain device-local. The Phase 12 (formerly Phase 11) encryption/security ADR
must re-evaluate this sensitivity, disclose the category in the pre-sync
preview, and decide whether a granular opt-out is warranted before shipping.

## Index and query plan

Initial indexes should cover:

- projects by stage/rank, modified/activity date, rating, priority, progress,
  disposition, archived state, and favorite;
- project note revisions by project file and revision number for newest-first
  cursor pages;
- project files by project, hash, modified time, current snapshot;
- locations by root/presence/normalized path and trustworthy filesystem ID;
- jobs by state/not-before/priority and active dedupe key;
- snapshot plugins by plugin/snapshot and samples by normalized basename;
- tasks by project/completion/rank/due date;
- activities and work sessions by project/time;
- release tracks by release/rank;
- sync operations by origin sequence, upload/applied state, and entity ID.

Use SQLite FTS5 for a materialized `project_search` document containing project
name, safe filenames/relative folder labels, tags, notes, journal, tasks,
release names, musical metadata, plugin names, and non-sensitive sample names.
Update the search document in the same application transaction as source
changes. Structured filters remain ordinary indexed SQL; advanced query syntax
is parsed to a typed query AST, never interpolated SQL.

## SQLite ownership and configuration

- Store the database under the platform application-data directory, never in a
  scanned or Drive-synchronized folder.
- Rust owns connections and migrations. The webview cannot execute arbitrary
  SQL.
- Enable foreign keys and a busy timeout. Use WAL only after verifying the
  embedded SQLite is 3.51.3+ or an officially fixed backport; prefer a single
  writer and short transactions.
- Select an explicit durability setting after crash/power-loss tests; user
  metadata protection takes precedence over benchmark scores.
- Back up with SQLite's online backup API before consequential migrations and
  provide tested restore diagnostics.
- Run `integrity_check` only at safe lifecycle points, not every startup.

SQLite documents that WAL permits concurrent readers with a writer but still
has one writer, and that WAL state includes companion files. Never copy a live
database with ordinary file copy or place it on a network filesystem.

## Migration rules

1. Forward-only, monotonically numbered SQL migrations are committed with code.
2. Every migration is transactional where SQLite permits and tested from every
   supported prior schema snapshot.
3. Destructive transformations use create/copy/validate/swap and a pre-migration
   backup; "down" migrations are not the recovery plan for user data.
4. Application startup refuses an unknown newer schema with a clear diagnostic.
5. Parser schema and sync protocol versions are independent of DB schema.
6. Seeded workflow stage IDs are stable and idempotent.
7. Migration tests include Unicode, tombstones, foreign keys, large notes, and
   interrupted/failed migration recovery.

## Questions deferred to schema spike

- Whether normalized snapshot children should be fully relational or keep a
  validated JSON detail blob plus relational search/analytics projections.
- Whether project note formatting expands beyond the slice 3 document v2
  subset (additional heading levels, links, code, quotes, nested lists, or
  checklists); the current allowed set, literal handling, and deterministic
  projection are fixed in "Implemented persistent project note" above.
- Whether UUID strings or 16-byte blobs materially affect realistic query
  performance. Prefer strings unless benchmarks show a real need.
- Retention limits for immutable parser snapshots, rejected suggestions,
  tombstones, and sync operations. Terminal scan job/run history has incremental
  maintenance through `prune_terminal_scan_history`: it preserves each root's
  newest 200 terminal runs and everything newer than 30 days, plus runs still
  referenced by library state or staging. Each pass examines at most 64 run
  candidates and 64 job candidates at session startup and during supervisor
  polling. This preservation window does not impose a hard cap on stored rows.
- Which sample path components are useful enough to sync without exposing
  private directory structure.

## References

- [SQLite foreign key support](https://www.sqlite.org/foreignkeys.html)
- [SQLite write-ahead logging](https://www.sqlite.org/wal.html)
- [SQLite FTS5](https://www.sqlite.org/fts5.html)
- [SQLite online backup API](https://www.sqlite.org/backup.html)
