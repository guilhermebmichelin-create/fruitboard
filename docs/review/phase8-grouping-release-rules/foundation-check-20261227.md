# Foundation check: releases and albums after PR #820

**Step 1 review · 27 December 2026 · base `692edb5d` (PR #820).** This checks
the landed backend foundation against the examples and states in
[`follow-up-plan.md`](follow-up-plan.md). It adds backend tests and this
evidence note only: no production behavior, schema, migration, client or
design changes, and `follow-up-plan.md` is untouched. The 27 December owner
answers recorded on `t3/record-release-owner-answers` (`18fd2a7e`) are context
for later steps and are not implemented here.

## Verdict

The landed foundation supplies the default release, ordered membership,
archive, completion and Board album-filter contract. No blocking defect was
found in those default paths. Missing default-example test coverage was added
in the existing storage and native test modules; all touched tests, the
desktop test type-check and formatting pass. Missing behavior is recorded
below as focused follow-ups under the plan step that owns it.

## Landed contract map

### Commands and payloads

All native commands take a JSON request with `schemaVersion: 1`, reject
unknown fields and cap the request at 80 KiB. Response fields are camelCase.

| Command | Request fields | Response and behavior |
| --- | --- | --- |
| `create_release` | `title`, `kind` (`album`, `ep`, `soundtrack`, `collection`) | `Release`; UUIDv7 ID; title trimmed; `notes` defaults to `""`; zero-track completion is not ready. Titles are not unique. |
| `rename_release` | `releaseId`, `title` | `Release`; trimmed title. |
| `archive_release` | `releaseId`, `archived` | `Release`; sets/clears `archivedAtMs` on the release only. Projects and memberships are unchanged. |
| `delete_release` | `releaseId` | `{ releaseId }`; foreign-key cascade removes only that release's memberships. |
| `list_releases` | `pageSize`?, `cursor`? | `{ releases, nextCursor, hasMore }`, ordered by `(created_at_ms, id)`. Includes archived and active releases. |
| `add_project_to_release` | `releaseId`, `projectId` | `ReleaseTrack`; appends at `max(rank_key) + 1`, or rank 0 for the first membership. Duplicate membership is a conflict. |
| `remove_release_membership` | `releaseId`, `projectId` | `{ releaseId, projectId, removed: true }`; physically removes only that membership row. A repeated remove is not found. |
| `reorder_release_tracks` | `releaseId`, `projectIds` | `ReleaseTrackList`; requires the exact current membership set and rewrites ranks atomically. |
| `list_release_tracks` | `releaseId` | `{ release, tracks }`; ranks order the tracks and displayed `trackNumber` is dense `1..N`. |
| `list_project_releases` | `projectId`, `pageSize`?, `cursor`? | `{ releases: [{ release, rankKey, trackNumber }], totalCount, nextCursor, hasMore }`, ordered by the release `(created_at_ms, id)`. Includes archived releases and counts them in `totalCount`. |

The Board (`get_board`) and Library (`get_library_page`) queries accept the
existing `albums` and `albumMode` filters. `board_filter_predicate` in
[`crates/storage-sqlite/src/board.rs`](../../../crates/storage-sqlite/src/board.rs)
serializes the selection; both callers use it.

### Identity, bounds and error mapping

- `project.id` is backfilled one-to-one from `project_file.id`, and the
  migration trigger creates the matching logical project for new files. This
  gives the membership key needed for G1, not grouping or version selection.
  See [`033_release_albums.sql`](../../../crates/storage-sqlite/migrations/033_release_albums.sql).
- `release.id` and `release_track.id` are UUIDv7 strings. `release_track` has
  unique `(release_id, project_id)` and `(release_id, rank_key)`, references
  the logical `project` (not a file/version), and permits up to 500 tracks per
  release. Release deletion cascades only memberships; project deletion is
  restricted while a membership exists.
- Page size is `1..=100`; native rejects 0 or more than 100 as
  `invalid_request`. Cursors are `v1:<offset>` up to offset 1,000,000.
  Storage titles are trimmed and limited to 1–200 characters with no control
  characters. Storage IDs are non-empty, at most 128 bytes and control-free;
  native request validation further restricts IDs to ASCII alphanumerics,
  `_` and `-`. Reorder is capped at 500 project IDs at both layers.
- Storage-to-native error mapping in
  [`apps/desktop/src-tauri/src/foundation/releases.rs`](../../../apps/desktop/src-tauri/src/foundation/releases.rs):

| Storage result | Native error code | Internal diagnostic |
| --- | --- | --- |
| `NotFound` (missing release, project or membership) | `not_found` | `unknown_release` (`UnknownRelease`) |
| `Conflict` (duplicate add, duplicate/partial/foreign/over-cap reorder, storage ID/title/timestamp rejection) | `conflict` | `release_conflict` (`ReleaseConflict`) |
| `InvalidCursor` | `invalid_request` | request-level diagnostic |
| `Busy` | `unavailable` | `storage_busy` |
| Native validation failure (schema, bounds, malformed ID/title/page size/reorder size) | `invalid_request` | request-level diagnostic |
| Other storage errors | `map_storage_error` | unchanged shared mapping |

Diagnostics are internal and are not serialized into command envelopes. The
new tests call private service methods to assert `UnknownRelease` and
`ReleaseConflict` directly.

### Completion and filtering rules

Completion is derived on every read, never stored:

- A track is `archived` if any Board state for its logical project has
  `archived_at_ms IS NOT NULL`.
- It is `finalized` if any Board state is on a workflow stage with
  `built_in_key = 'finished'`, regardless of the stage's display name. A
  custom stage named "Finalized" has no built-in key and does not qualify.
- Its source is available if any file location for the logical project has
  `scan_root_id IS NOT NULL AND presence = 'present'`.
- `ready = !archived && finalized && source_available`.
- Blocking reasons are `Archived` for an archived track; otherwise
  `Stage not terminal` and/or `Source missing or unavailable` are listed
  together when both apply.
- Totals are `totalTracks`, `activeTracks` (non-archived), `readyTracks`,
  `notReadyTracks` (active minus ready), `archivedTracks`, and
  `isReady = activeTracks > 0 && notReadyTracks == 0`.

Album filters validate `albumMode` as `""`, `"and"` or `"or"`, at most 64
album IDs, and each ID non-empty, at most 128 bytes and control-free.
Storage returns `InvalidSchema`; native Board and Library reject malformed
values as `invalid_request` before storage. Empty `albums` is a no-op. A
selected release matches a project only when a `release_track` membership
joins through `project_file.project_id` and the release has
`archived_at_ms IS NULL`; `and` requires every selected active release, `or`
requires any. Restoring an archived release makes its memberships match again.
Any non-empty `genres` selection currently forces the predicate to false
(`0`); no genre data or matching exists yet.

## Coverage map for the step 1 examples

Tests marked **added** or **extended** were added in this check; all others
existed at `692edb5d`.

| Requirement / state | Observed behavior | Tests |
| --- | --- | --- |
| Append, remove and repeated flags | Append uses maximum rank + 1; duplicate add conflicts; remove deletes only that membership; repeated or foreign remove is `NotFound`; re-add appends at the end with a new rank and track number, not the old position. | Existing storage `membership_appends_readds_at_end_and_reorder_rejects_without_partial_write`; native `native_commands_round_trip_releases_memberships_and_summary`; **added** storage `reorder_validates_exact_memberships_preserves_track_ids_and_isolates_other_releases` (missing/foreign remove, readd at rank 3), **added** native `release_commands_handle_empty_indexes_and_stable_error_diagnostics` (duplicate/conflict diagnostics). |
| Two albums | One project can belong to several releases without a primary album; order, removal and re-add on one release leave another release's tracks unchanged. Identical titles on two releases are allowed. | Existing storage membership test (two releases, shared project); **added** storage reorder test compares the second release before and after every rejected/valid first-release write; existing native round-trip covers memberships. |
| Atomic reorder | Exact-set reorder rejects duplicate, missing, foreign, partial or over-cap lists before changing any rank. Valid reorder keeps membership row IDs and `created_at_ms`, rewrites ranks `0..N-1`, updates `updated_at_ms` and returns dense numbers. Native rejects more than 500 IDs as `invalid_request`. | Existing storage `membership_appends_...`, `release_track_overflow_is_rejected_after_fetching_only_the_sentinel_row`, `reorder_over_cap_tracks_is_rejected_after_fetching_only_the_sentinel_row`; **added** storage `reorder_validates_exact_memberships_preserves_track_ids_and_isolates_other_releases` (missing/foreign/partial/duplicate list unchanged, ID/created/updated assertions); existing native malformed/reorder round-trip tests. |
| Restart persistence | Reopening the same database path preserves release order, release archive timestamps, track order, dense numbers, membership IDs, completion and album-filter visibility/restore. | **added** storage `release_order_archive_state_and_derived_completion_survive_reopen` (tests active and archived releases across reopen, then restores archived release and rechecks the Board filter). Native services use the same opened `Database`. |
| Automatic numbering | Stored rank keys stay stable and may have gaps; displayed `trackNumber` is recomputed as dense `1..N` on each read. Append uses the maximum existing rank + 1; removing a middle track compacts displayed numbers; reorder resets contiguous ranks. | Existing storage membership test and completion/round-trip tests; **added** storage reorder test (ranks vs dense numbers after reorder and removal), **added** reopen test; existing native round-trip checks `rankKey` 0 / `trackNumber` 1. |
| Archive and restore | Archiving a release changes only the release, hides its memberships from Board/Library album matching (the shared predicate), and keeps project archive state and memberships intact. Restoring makes them match again. Project archive marks its tracks archived and excludes them from active counts without removing their position. | Existing storage completion test (archiving release leaves project unarchived and memberships present), existing board filter test; **extended** storage `board_album_filters_use_release_ids_and_active_memberships` (archive hidden, restore re-included); existing native round-trip archive/unarchive; **added** native `album_archive_hides_from_board_filter_and_restore_returns_it`; **added** storage completion tests cover project archive/restore. |
| Derived counts and blockers | Counts and readiness follow current stage, source and archive state; both blockers appear together; a renamed built-in finished stage still qualifies and a custom lookalike does not. | Existing storage `completion_is_derived_from_finalized_source_and_project_archive_state` (ready/no-source/archived/not-finalized mix, archived blocker, release archive leaves project untouched); **added** `completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages`; **added** `completion_refreshes_after_stage_source_and_archive_changes_without_rewriting_memberships`. |
| Empty index | Listing releases or a project's releases on an empty index succeeds with an empty page, `hasMore: false`, null cursor (and `totalCount: 0` for a project). Native empty list succeeds. | **added** storage `empty_release_index_and_project_without_memberships_read_empty_pages`; **added** native `release_commands_handle_empty_indexes_and_stable_error_diagnostics`. |
| Zero tracks | A release with no memberships reports zero counts and `isReady: false`. | Existing storage completion test; existing native round-trip (new release `isReady: false`). |
| All archived | Two archived memberships keep positions 1 and 2; active 0, ready 0, not ready 0, archived 2, `isReady: false`. | **added** storage `completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages`; existing completion test covers the single-archived case and `Archived` blocker. |
| Not ready | One ready track plus one Mix track with a missing source reports active 2, ready 1, not ready 1 and both blockers on the second track: `Stage not terminal` and `Source missing or unavailable`. | **added** storage `completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages` (also checks the ready track has no blockers). |
| Ready | Two present Finalized tracks plus one archived track report active 2, ready 2, not ready 0, archived 1, `isReady: true`; archived track still has `Archived` blocker. Audio is absent/optional by default. | **added** storage `completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages`. |
| Stage rename and lookalike | Renaming `ws_finished` keeps `built_in_key = 'finished'` and stays ready; a custom stage named "Finalized" has no built-in key and is not ready. | **added** storage `completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages`. |
| Derived refresh without membership rewrite | Changing stage, source presence, scan-root detachment/recovery and project archive directly changes counts/blockers on the next read while stored membership rows (ID, project, rank, created/updated timestamps) remain byte-identical. | **added** storage `completion_refreshes_after_stage_source_and_archive_changes_without_rewriting_memberships`. |
| Malformed or unbounded album filters | Empty, control, over-128 and over-64 album values and bad modes fail closed; empty list remains valid. Board and Library reject at command validation; storage rejects `InvalidSchema`. | **extended** storage `board_album_filters_use_release_ids_and_active_memberships`; **extended** native board `board_filters_reject_invalid_or_unbounded_values` (empty, control, over-128 albums; over-64 and bad mode already covered); existing native Library `library_page_rejects_invalid_or_unbounded_filters_before_storage`. |

## Coverage added in this check

- Storage in [`crates/storage-sqlite/src/releases.rs`](../../../crates/storage-sqlite/src/releases.rs):
  extended `board_album_filters_use_release_ids_and_active_memberships`, and
  added `empty_release_index_and_project_without_memberships_read_empty_pages`,
  `completion_covers_ready_not_ready_renamed_finalized_and_lookalike_stages`,
  `completion_refreshes_after_stage_source_and_archive_changes_without_rewriting_memberships`,
  `reorder_validates_exact_memberships_preserves_track_ids_and_isolates_other_releases`
  and `release_order_archive_state_and_derived_completion_survive_reopen`.
  The storage release module now has 14 tests.
- Native in [`apps/desktop/src-tauri/src/foundation/releases.rs`](../../../apps/desktop/src-tauri/src/foundation/releases.rs):
  added `release_commands_handle_empty_indexes_and_stable_error_diagnostics`
  and `album_archive_hides_from_board_filter_and_restore_returns_it`.
- Native in [`apps/desktop/src-tauri/src/foundation/board.rs`](../../../apps/desktop/src-tauri/src/foundation/board.rs):
  extended `board_filters_reject_invalid_or_unbounded_values`.

No production code was changed.

## Remaining gaps and focused follow-ups

These are missing behavior or seams, not failures of the default step 1
examples. They stay assigned to the plan step that owns them.

1. **Step 2 — versions, picks, branches and merges (including G1).** The
   foundation's logical project is currently one-to-one with `project_file`.
   Readiness tests every file's Board state/location through the logical
   project (`ANY` semantics), which is equivalent while the mapping is 1:1.
   There is no version model, current/final export pick or per-album version
   choice. When multiple versions can share a project ID, completion must use
   the chosen album version/current version rather than any file, and
   branching, merge/unmerge and source-album isolation need explicit tests.
   The owner answer that a newer version does not automatically qualify a
   track belongs here; there is no newer-version rule yet.
2. **Step 3 — archive scopes, undo and audio reads.**
   - `list_releases` and `list_project_releases` have no active/archive scope
     selector: archived releases are returned and counted in `totalCount`.
     Active lists and totals need an explicit scope that excludes archived
     releases, while retaining an archive view. Board/Library album matching
     already excludes archived releases and re-includes them on restore.
   - Removal is a physical delete and re-add appends at the end with a new
     track ID. An undo-removal operation restoring the prior rank and state is
     not implemented.
   - No audio associations, confirmed/suggested states, per-release audio
     requirement or audio blockers exist. Omitting audio matches the default
     "off", but opt-in blocking, "Has audio" and suggested-vs-confirmed
     behavior must be built in this step once the two audio answers are
     settled. A suggestion must never satisfy a confirmed-audio requirement.
3. **Step 4 — Genre extraction and allocation.** There is no FLP `0xCE`
   parsing result, saved analysis field, manual Genre allocation, effective
   Genre or provenance. The owner D13 precedence (file-supplied Genre wins
   while present; manual choices stay underneath and return when the file
   field is absent; same when switching current versions) needs the parser and
   persistence work in this step.
4. **Step 5 — full-store filtering.** Non-empty `genres` selections force no
   matches, and there is no combined Album/Genre/Tags resolution before lane
   and page limits or exact filtered totals. Album matching exists only for
   active release memberships and needs to agree with the Genre and tag work
   across Board, Library and release project reads.
5. **Step 6 — release notes.** `release.notes` exists with a `""` default and
   is returned on reads, but there is no write command, no 20,000 UTF-16-unit
   bound and no SQLite length check. Add bounded native writes (rejecting
   over-limit saves so the draft is preserved) and tests for empty, exact
   limit, over-limit and multiline text across restart/restore without
   touching project notes. The owner answer supplies the bound.
6. **Step 7 — owned covers and previews.** No artwork/asset/location tables,
   cover commands or preview cache exist. The owner answers define local
   cached previews regenerated on demand, backup of only the owned image, and
   per-album removal of a selected reference without affecting the original or
   other albums. Native picker/decoding, advisory draft acceptance, shared
   image removal and missing-asset restore warnings belong here.
7. **Minor coverage opportunities.** Not separately asserted today:
   idempotent archive/restore no-op calls, `Busy`/`InvalidSchema` native error
   mapping, and missing-release errors for rename/delete in native commands
   (the shared mapping is exercised through other commands). The full
   workspace/CI matrix was not run locally; rely on PR CI for untouched code.

## Owner answers versus the foundation (context only)

The 27 December answers were recorded on a separate branch and do not change
this foundation branch. Differences to keep visible for later steps:

| Owner answer | Foundation today | Follow-up |
| --- | --- | --- |
| Audio requirement is per release and off by default | No audio fields, associations, requirement flag or audio blocker; default reads behave as optional/ignored audio. | Step 3; opt-in rule and "Has audio" reporting need storage/API work. |
| Suggested audio does not pass when confirmed audio is missing | No confirmed/suggested associations exist. | Step 3; model both states separately and block only confirmed requirements. |
| Album track ready when a newer version is present | No versions; readiness uses any available source/Board state through the current 1:1 logical project. | Step 2; explicit album/current version choices must replace any-file semantics. |
| Branch affects only the source album | No branch or merge operations; one `project_file` per logical project. | Step 2; branch only adds a version/membership to the source release and leaves other releases' ranks/flags untouched. |
| Cover previews use bounded local cache only | No cover or preview storage. | Step 7; cache local thumbnails by asset hash, regenerate on demand, back up only the owned image. |
| Cover removal is per album | No cover operations. | Step 7; offer "Remove cover from this album?" and leave the original/other albums untouched. |
| Liner note limit is 20,000 UTF-16 units | `release.notes` stored as text default `""`, read-only, unbounded in SQLite. | Step 6; native write validation and boundary/restart tests. |
| File Genre wins while present; manual choices stay underneath | No Genre storage/parser; a non-empty `genres` filter forces false. | Steps 4 and 5; implement precedence when analysis and manual assignment exist. |

## Verification and cache handoff

Builds ran one at a time with `C:\Users\guilh\.cargo\bin` prepended to `PATH`.
The only writable cache used by this task was
`C:\Users\guilh\fruitboard-validation-cache\foundation-check-9b25b588-20261227`,
owned exclusively by this review task (`t3/phase8-foundation-review`, worktree
`t3-efd10262-9b25b5888fddfbf8`). Existing caches
`C:\Users\guilh\fruitboard\target`,
`C:\Users\guilh\fruitboard-validation-cache\reusable-isolated-validation` and
`C:\Users\guilh\fruitboard-validation-cache\shared-reusable` were not written
to or reused; the latter validation cache already failed hardlink inspection
and belongs to other work.

Read-only preflight used:

`node scripts/preflight-build-storage.mjs --source <worktree> --build <owned cache> --cache <owned cache> --evidence C:\Users\guilh\fruitboard-evidence\foundation-check-20261227 --estimated-output-gib <estimate>`

Preflight passed before each heavyweight build: 2 GiB estimate for the storage
test, 2.5 GiB for the desktop type-check, and 3 GiB for the final desktop test
build, each keeping at least 30 GiB free on `C:`. After the first storage build
with default incremental compilation, the preflight scanner reported
hardlink aliases (550 files, all under `debug/incremental` inside that same
owned cache, created by Cargo/rustc itself). That cache was removed; the
cache was recreated and all later builds used `CARGO_INCREMENTAL=0` with
`CARGO_PROFILE_DEV_DEBUG=0` and `CARGO_PROFILE_TEST_DEBUG=0` for the final
test build. Preflight passed from an empty cache before each later build.

| Check | Command | Result |
| --- | --- | --- |
| Formatting | `cargo fmt --all -- --check` | Exit 0, no output. |
| Storage release tests | `CARGO_TARGET_DIR=<owned cache> cargo test -p fruitboard-storage --locked releases::` | 14 passed, 0 failed, 286 filtered. |
| Desktop test type-check | `CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=<owned cache> cargo check -p fruitboard-desktop --tests --locked` | Passed in 1m 31s. |
| Native release tests | `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR=<owned cache> cargo test -p fruitboard-desktop --locked releases::tests` | 7 passed, 0 failed, 300 filtered. |
| Native Board filter test | Same environment, `cargo test -p fruitboard-desktop --locked board_filters_reject_invalid_or_unbounded_values` | 1 passed, 0 failed, 306 filtered. |

Evidence logs remain outside disposable caches in
`C:\Users\guilh\fruitboard-evidence\foundation-check-20261227\`:
`storage-releases-test.log`, `desktop-tests-check.log`,
`desktop-releases-tests.log`, `desktop-board-filter-test.log`,
`preflight-desktop-check.log`, `preflight-desktop-test.log` and
`fmt-check.log`.

The final owned cache (3,113 files, 1.73 GiB of file data) was removed after
verification; measured free space on `C:` rose by 1.60 GiB to 34.47 GiB (with
`G:` at 32.75 GiB), above the 30 GiB reserve. No build cache remains from this
task. The logs above and this note are the retained evidence. Untouched code
and full workspace checks are left to PR CI on the pushed branch.
