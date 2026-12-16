# F3 large-scale scanner design: 100,000+ entries within bounded memory

Status: **Design only; CRITICAL -- needs the owner's go before any
implementation.** This document designs how the Phase 2 scanner handles
100,000+ entries within bounded memory. It changes no production code, no
fixture, no quota, no budget, no plan, and no acceptance wording. The #96
bounded chunked-snapshot work (`bounded-scan-design-proposal.md`, merged as
proposal history only, plus its Section 2.9 independent-review corrections) is the
starting point, not an approved design. The acceptance record
(`acceptance-2026-09-14.md`, F3 row) and the execution plan
(`docs/PHASE_2_EXECUTION_PLAN.md`) are unchanged by this document.

Design baseline: `main` at `d62ef5aa` (PR #534 merge; the scanner and storage
sources cited below are unchanged by #534, which touched client styles
only). All file and constant references below are against that baseline
unless stated otherwise.

The current-path 100,000-entry measurement has landed as PR #537 (head
`e819c453`): a 100,050-observation fixture (100,000 primary `.flp` files plus
50 hardlink aliases, seed `0`) on which every attempt -- warm-up and all 10
measured scans -- ended `Failed` / `ResourceLimit` with `authoritative:
false`. Each durable `scan_stage` recorded 9,728 staged observations (19 full
512-record batches; 1,275,034 path bytes, about 131 bytes per observation)
before being discarded; `scan_stage_observation` and `file_location` held 0
rows. Incremental working-set peak was 264.6 MiB against the provisional
`<= 128 MiB` target (2.07x over; median 255.65 MiB, min 245.2 MiB, idle
6.0 MiB). Section 3 uses these landed numbers for chunk sizing and the
failure-path bound, and Section 7 states how the post-implementation
qualification run -- not the PR #537 characterization -- qualifies or rejects
this design.

## 0. What the scanner is today (grounding)

Every design choice below is grounded in the current implementation:

- **Worker** (`crates/scan-execution/src/lib.rs`): one global `ScanWorker`
  per process; `claim` leases the oldest due job and opens a staging session;
  `execute` / `execute_shared` enumerate, stage, fence, and publish exactly
  one claimed scan. `WorkerConfig::default` sets a 30 s lease renewed every
  5 s and mirrors the staging quota into the enumerator
  (`max_observations = MAX_STAGED_RECORDS = 10_000`, `lib.rs:287-302`). The
  shared-mutex path (`execute_shared`, `lib.rs:608-825`) holds no database
  lock across filesystem I/O: traversal runs lock-free while each staging
  batch (bounded to `<= 512` records by the enumerator) and the final
  publication take their own short transactions. Every staging, renewal, and
  publication call revalidates generation, configuration revision, lease
  token and deadline, session ID, and the durable cancellation flags.
- **Enumeration** (`crates/filesystem-enumeration/src/lib.rs`): bounded,
  metadata-only traversal. Defaults (`lib.rs:1108-1127`) allow 100,000
  directories, 1,000,000 entries, 32 KiB per path, 64 MiB total path bytes,
  512-record / 256 MiB batches, and depth 64 -- but the worker overrides
  `max_observations` to 10,000, so a 100,000-entry set ends today as
  `ResourceLimit`, non-authoritative, with staging discarded and committed
  rows untouched. Only `Outcome::Complete` is authoritative; every other
  outcome (`Partial`, `Denied`, `ResourceLimit`, `Cancelled`, `SinkFailed`,
  `Invalid`, `UnsupportedFilesystem`, `RootUnavailable`) discards staging
  through `RunScopedSinkAdapter` (including on panic via its `Drop` guard)
  and publishes nothing.
- **Staging quotas** (`crates/storage-sqlite/src/publication.rs:96-102`):
  `MAX_STAGED_BATCH_RECORDS = 512`, `MAX_STAGED_RECORDS = 10_000`,
  `MAX_STAGED_PATH_BYTES = 4 MiB`, `MAX_LIBRARY_PAGE_SIZE = 200`. A
  100,000-record set needs 196 staging batches and about 500 Library pages
  by arithmetic (planning values, not measurements).
- **Publication** (`publication.rs:1311+`, `publish_scan_run_tx`): one
  `Immediate` transaction validates ownership, loads the full staged set
  (`select_staged_observations`, one `Vec<StagedObservation>`), plans
  associations through connection-local temp tables bounded by the staged
  input (`select_previous_locations`, `publication.rs:1045-1069` -- prior-row
  selection is already set-based and returns at most one path row per
  observation plus one project-file-ID pair per observed identity, so the
  pre-#96 "full previous set in memory" concern is already fixed for
  prior-row selection), applies every row, runs the root-wide mark-unseen
  `UPDATE` plus the missing-flip `SELECT` (which materializes a `Vec` of
  flipped rows), advances the success marker, and completes run/job/staging
  together. Any failure rolls back the entire publication.
- **Advisory change plan** (`scan-execution/src/lib.rs:1411-1507`):
  `change_plan` / `change_plan_shared` page Library reads at 200 rows but
  materialize a `previous` Vec capped at `PlanBuffer::CAPACITY` (10,000) and
  return `None` above it. This is diagnostic evidence only and never gates
  publication; it must not be mistaken for the bounded planning mechanism.
- **Measured evidence**: ~53 MiB incremental working set on the 10,000-set
  (`benchmark-2026-09-07.md`); 10/10 authoritative but warm p95 10,173 ms
  vs the then-current 10,000 ms target on measured source `69f27f6`
  (`qualification-evidence-20260913.md`). Owner decision 2026-12-16 (RM-4,
  clarified 12:44/12:45 BRT) replaced the old range and target with an
  upper-bound-only criterion: pass = warm-scanner p95 <= 11,000 ms, with no
  lower bound; re-measured p95 6,719 ms (median 6,268 ms, n=10) and the
  10,173 ms result are inside, and F2 is closed as met. F1/F3 remain as
  recorded in the acceptance record; no budget, quota, fixture, or target
  changes here.

What changed since #96 (September) that this design accounts for:

1. Publication prior-row selection is now temp-table, set-based, and bounded
   by staged input (P2-06 close-out). #96 Section 2.9 items 1/3 (global identity
   planning) are therefore **partially mitigated**: the unbounded
   full-history load they criticized no longer exists in that form. What
   remains unbounded in the final transaction is the staged/planned `Vec`
   pair (100,000 cloned observations held at once), the missing-flip row
   `Vec`, and the single-transaction lock hold itself.
2. The advisory `change_plan` already pages Library reads; its 10,000 cap
   returns `None` instead of truncating silently. No design may cite it as
   publication planning.
3. Nothing else moved: quotas, batches, pages, lease timings, fencing, and
   the single-transaction atomicity contract are exactly as #96 described.

## 1. Goals and non-goals

Goals:

- Scan 100,000+ entries end to end with peak incremental working memory
  within the Section 3 budget, without weakening any accepted contract
  (authoritative completion, durable queue/cancellation/restart, atomic
  application, per-location missing/restored, hardlink-alias identity
  rules, duplicate-locator invalidation).
- Keep exactly one authoritative publication per snapshot: prior committed
  results stay visible and byte-identical until the single final commit.
- Make every failure mode retain prior results, discard provisional work,
  and stay retryable under the existing persisted attempt budget.

Non-goals (explicitly out of this design):

- No parser, grouping, Kanban, playback, sync, PWA, signing, updater, or
  macOS work.
- No DriveFS (#47), FAT32/cross-volume identity (#48), or watcher-overflow
  timing work; local-NTFS scope is carried forward unchanged.
- No latency-target change: F2 is closed as met under the owner-decided
  upper-bound-only criterion (pass = warm-scanner p95 <= 11,000 ms, no lower
  bound); this design does not re-budget it.
- No WAL / multi-connection redesign: Section 2.9 items 4-5 already scope that as
  a separate proposal. This design measures the single-transaction lock
  first and documents the decision rule (Section 6).

## 2. Chunking and bounding strategy (recommended: chunked staging, single paged publication)

### 2.1 Core decision

**One traversal, chunked durable staging, one atomic paged publication.**
The enumerator already streams bounded 512-record batches; the design adds
a chunk discipline on top of that stream and pages the final apply. It does
not add parallel chunk workers, per-chunk publications, or resumed cursors.

Rationale, stated against the #96 options:

- "Raise the constants" (option B) is rejected as the primary path: it
  would hold 100,000 cloned observations plus plans plus flipped-row vecs
  in one transaction's memory and lengthen the single write lock by roughly
  10x unmeasured. Section 6 keeps it as a documented fallback with its full cost.
- Per-chunk publication (calling current `publish_scan_run` once per chunk)
  is forbidden: it would create multiple root generations and could mark
  records from other chunks missing. This prohibition from #96 Section 2.4 stands.
- Dated deferral (option C) remains the honest alternative if the owner
  decides 100,000 entries are not required; Section 8 asks the question.

### 2.2 Chunk definition and bounds

- A **chunk** is a consecutive slice of one authoritative traversal's
  staged observations, cut by observation count during enumeration.
  Proposed starting value: `MAX_CHUNK_OBSERVATIONS = 2,000` (50 chunks per
  100,000 entries). This is a starting value for measurement, set in the
  schema PR and adjustable downward without redesign; Section 3 derives it.
- Chunk staging reuses the existing per-run staging shape keyed by
  `(run_id, chunk_index)`, subject to three enforced caps:
  - per-chunk records `<= MAX_CHUNK_OBSERVATIONS`;
  - per-run staged records `<= MAX_SNAPSHOT_STAGED_RECORDS`, a new cap that
    must be `>= 100,050` (the landed PR #537 fixture size: 100,000 files
    plus 50 hardlink-alias observations; hardlink aliases are distinct
    locations and count as observations, per the F1 finding); exact value
    is an owner decision (Section 8, Q3);
  - per-run staged path bytes `<= MAX_SNAPSHOT_STAGED_PATH_BYTES`,
    re-derived from the landed measurement: 1,275,034 path bytes over 9,728
    staged observations is about 131 bytes per observation, so 100,050
    observations need about 13.1 MiB before key overhead. The new cap must
    therefore be at least about 16 MiB (13.1 MiB plus margin); the current
    4 MiB cap is insufficient by measurement, not just by construction,
    and is not silently scaled here.
- Staging batches stay `<= 512` records (`MAX_STAGED_BATCH_RECORDS`
  unchanged); a 2,000-observation chunk needs 4 batches. Batch fencing is
  unchanged: every batch revalidates generation, revision, lease token and
  deadline, session ID, and durable cancellation flags, and any violation
  aborts traversal with no further staging.
- Peak in-memory traversal state stays what it is today: one 512-record
  pending batch plus bounded engine stacks/cursors. Chunking adds one
  chunk-index counter and the coverage ledger row per chunk -- O(1) memory.

### 2.3 Coverage without a tautology (#96 Section 2.9 item 2, resolved by construction)

The review's hardest objection was that chunks cut by observation count
cannot define their own denominator ("all chunks complete" is tautological
unless the total is independently known). This design resolves it by not
asking chunks to prove coverage at all:

- Coverage authority stays where it already is: the enumerator's
  `Outcome::Complete`, which today proves every in-policy directory was
  traversed under the live generation/revision/lease fences.
- The chunk coverage ledger (one row per `(run_id, chunk_index)`, states
  `pending | complete | failed | discarded`, Section 4) proves **staging
  completeness**: publication requires the enumerator's `Complete` **and**
  a `complete` ledger row for every chunk index `0..chunk_count`, where
  `chunk_count` is fixed when the traversal finishes (it is the count of
  chunks the Complete traversal produced). A missing, failed, or discarded
  chunk row blocks publication exactly like any other non-authoritative
  outcome.
- Mid-scan tree mutation (directory create/delete), nested reparse fences,
  policy exclusions, and unhydrated placeholders are handled exactly as
  today: they surface through the enumerator's outcome (Complete only if
  every in-policy directory was covered; otherwise Partial/ResourceLimit
  with no publication). Chunks add no second coverage theory and no
  pre-scan census pass (the census alternative from #96 is recorded but not
  recommended: it doubles traversal I/O to fix a denominator the
  enumerator's Complete already provides).
- `missing` decisions still require a successfully completed authoritative
  snapshot covering every in-policy directory; uncovered subtrees never
  become missing, including subtrees whose chunks staged cleanly.

### 2.4 Single atomic paged publication

- Exactly one final transaction per run, owned by #40, after the
  enumerator reports Complete and every chunk ledger row is `complete`:
  1. Revalidate generation/revision/lease/cancellation and that no
     invalidating watcher event arrived (the existing
     `follow_up_requested` fence, read at the same point as today).
  2. Build the global identity index **once, in SQL, in temp tables only**:
     extend the existing temp-table planning (`select_previous_locations`
     pattern) so the distinct-identity candidate set is computed set-based
     over all staged chunks. There is deliberately **no resident Rust
     identity map**: per-page apply resolves assignments with a set-based
     SQL join against the temp identity table (one bounded query per page,
     output bounded by the page size plus conflict pairs). The index grows
     with distinct identities -- worst case one temp row per staged
     observation -- and this design bounds each resident component
     separately (see Section 3): temp identity rows cost `<= ~100 bytes`
     each (canonical decimal `volume_serial` up to 20 chars plus `file_id`
     up to 39 chars plus key overhead), hence `<= ~10 MiB` at 100,050
     all-distinct; temp path rows ride the same join at about 131 bytes of
     path plus key/identity columns each (the landed ~131 B/obs ratio, see
     Section 3). Rust peak per page stays at one 512-row page plus its
     resolved assignments (see the Section 3 table).
  3. Page through staged chunks in bounded pages (`<= 512` rows per page,
     chunk order, never arrival order), plan and apply each page against
     the global index, reusing the current `plan_observations` /
     `apply_planned_observation` structure with the staged `Vec` replaced
     by a page cursor.
  4. Run the existing root-wide mark-unseen `UPDATE` once, then advance the
     success marker and complete run/job/staging in the same transaction.
- The missing-flip `SELECT` materialization is replaced by a cursor or
  batched activity-event insert; no full flipped-row `Vec` is held.
- The advisory `PlanBuffer`/`change_plan` path is capped as today and keeps
  returning `None` above 10,000 combined rows: at 100,000 entries the
  advisory summary is absent by design and publication is unaffected. A
  bounded advisory summary (sampled counts, not per-path plans) may be
  specified later; it is not required for qualification.
- Honesty clause (carried from #96 Section 2.9 items 4-5): paging the reads inside
  the final transaction does **not** release the host `Mutex` or the
  SQLite `RESERVED`/`EXCLUSIVE` lock. Library pages, status queries,
  cancellation writes, and lease renewals queue behind the full 100,000-row
  apply while the `-journal` file commits under `synchronous = FULL`.
  Paging bounds Rust memory; it does not shorten the write lock. The lock
  duration must be measured (Section 7); Section 6 gives the decision rule if it is too
  long. Splitting the final apply into multiple committing transactions
  would break the atomicity contract and is not an equivalent option.

### 2.5 What stays exactly as it is

- Lease shape (30 s / 5 s), retry chain (1/2/4 s + <= 20% jitter, persisted
  per job, never reset across restarts), one running scan plus at most one
  queued follow-up per root, cancellation-before-apply serialization,
  disable/remove invalidation with fresh root IDs on re-add, restart reap
  to `interrupted` with deduplicated recovery, `DELETE` journal with
  `synchronous = FULL` and WAL disabled, Library reads of committed
  generations only with `<= 200`-row stable pages, progress `<= 4/s` with
  no fabricated percentage, duplicate-locator invalidation, and the full
  per-path transition table from the execution plan.

## 3. Memory budget: keep `<= 128 MiB` (with a derivation, not just history)

**Decision: keep the provisional `<= 128 MiB` incremental peak working-set
target, now with an explicit per-component derivation.** "Incremental peak
working set" keeps its benchmark-driver meaning: peak sampled working set
inside the measured scan window minus the idle baseline, sampled the same
way as `benchmark-2026-09-07.md`. It is not a whole-app ceiling and not a
private-commit ceiling.

Justification:

- The 10,000-set measurement (~53 MiB incremental) is dominated by
  per-observation materialization that this design removes from the peak:
  the staged/planned `Vec` pair and the flipped-row `Vec` in the final
  transaction. Under this design, peak Rust memory is O(one 512-row page +
  one page of resolved assignments + fixed costs); the global identity
  index is O(distinct identities) and lives in SQLite temp tables, bounded
  separately below. Fixed costs (SQLite page cache, journal buffers,
  connection state, traversal stacks) do not scale with N; the index does,
  at about 100 bytes per distinct identity, and shrinking chunks/pages does
  not shrink it.
- Per-component peak budget for the 100,050-entry run (to be confirmed or
  tightened by the qualification measurement, Section 7):

  | Component                                               | Bound                                                | Planning value                                                           |
  | ------------------------------------------------------- | ---------------------------------------------------- | ------------------------------------------------------------------------ |
  | Traversal pending batch (Rust)                          | `<= 512` records                                     | < 1 MiB                                                                  |
  | Chunk buffer + ledger row (Rust)                        | `<= 2,000` staged keys in flight                     | < 2 MiB                                                                  |
  | Publication page + resolved assignments (Rust)          | `<= 512` rows at once                                | < 2 MiB                                                                  |
  | Global identity index (SQLite temp ONLY, no Rust map)   | one temp row per distinct identity, `<= ~100 B` each | `<= ~10 MiB` at 100,050 all-distinct; schema-PR test asserts `<= 16 MiB` |
  | Temp path rows for the per-page join (SQLite temp)      | staged rows at ~131 B path + key/identity columns    | `<= ~25 MiB` at 100,050                                                  |
  | SQLite page cache / journal / connection fixed costs    | unchanged architecture                               | carried from 10k measurement baseline                                    |
  | Headroom for OS variance (Defender, DriveFS, allocator) | --                                                   | remainder to 128 MiB                                                     |

- Correction this revision fixes (Dots audit 7770083334): the index is not
  free and not constant. In the all-distinct worst case it holds 100,050
  temp rows; chunk/page shrinking (2,000 -> 1,000 -> 512, page 512 -> 200)
  does not reduce it. The index is governed instead by the per-run staged
  cap (`MAX_SNAPSHOT_STAGED_RECORDS` caps the row count) and by temp row
  width. Enforcement: the schema-PR test stages a synthetic 100,050
  all-distinct set and asserts temp identity bytes `<= 16 MiB`. Over
  budget, the implementation narrows temp row width first
  (integer-encoded identities instead of decimal text roughly halve the
  bytes) or partitions the identity build into bounded key-range passes
  inside the same transaction -- it never raises the budget silently and
  never splits the atomic publication.
- Sizing rule the owner approves with this design: **if the qualification
  run exceeds 128 MiB, the chunk/page sizes shrink first** (2,000 -> 1,000 ->
  512, publication page 512 -> 200), **except when the index dominates, in
  which case the index rule above applies instead**; the budget moves only
  by a separate explicit owner decision with remeasurement. The budget is
  therefore a binding gate on the implementation, not a forecast.
- Failure-path bound (new in this revision): the landed PR #537 record
  shows the CURRENT failure path already exceeds budget (264.6 MiB
  incremental peak on the aborted run, 2.07x over `<= 128 MiB`, with only
  9,728 observations staged and no publication). The schema bounds the
  failure path with the same caps: pending batch `<= 512`, one short
  transaction per staged batch, coverage ledger O(chunk count), and discard
  through the bounded batched sweep (never one unbounded `DELETE`). The
  qualification protocol (Section 7) adds a forced-`ResourceLimit` gate at
  100,050 entries so the failure path is measured against the same
  `<= 128 MiB` target; a failure-path miss is an implementation defect, not
  a budget change.
- Disk is budgeted separately from RAM and is not inside the 128 MiB:
  staged-DB bytes, `-journal` peak bytes during the final transaction, and
  cleanup-reclaimed bytes are measured and reported (Section 7), with caps
  (`MAX_SNAPSHOT_STAGED_RECORDS`, the ~16 MiB path-bytes cap derived from
  the landed ~131 B/obs, bounded cleanup sweep from Section 5) enforced,
  not advisory.
- Landed input now in use (PR #537, head `e819c453`): 100,050-observation
  fixture (100,000 files + 50 aliases, seed `0`, manifest `5808c826...`);
  all attempts `Failed` / `ResourceLimit`, 9,728 staged in 19x512 batches,
  1,275,034 path bytes (~131 B/obs), working-set peak 264.6 MiB vs
  `<= 128 MiB`. These numbers are the pre-design baseline row in the
  qualification report; the 128 MiB target stands until measurement of the
  implementation says otherwise.

## 4. Snapshot and progress model

- Identity: one root generation, one run ID, one lease token, one process
  session per snapshot attempt -- unchanged. Chunk workers do not exist as
  separate actors: there is one worker, one traversal, one lease. Chunk
  rows never outlive their run's fencing.
- Durable state added (names illustrative; exact DDL belongs to the schema
  PR, same crate `fruitboard-storage` that owns run/job/staging today):
  - `scan_chunk_coverage(run_id, chunk_index, state, observations,
path_bytes, started_at_ms, completed_at_ms)`: one row per chunk.
    `state` is `pending | complete | failed | discarded`. No raw paths in
    rows or logs -- chunk_index plus opaque counters only.
  - Chunk staging reuses the existing `scan_stage_observation` shape keyed
    by `(run_id, chunk_index)`; staging rows stay outside the visible
    Library dataset until the single final publication.
  - `scan_run` gains `chunk_count` and `coverage_complete` markers so
    readers distinguish "chunk 37 of 50 staged" from "authoritative".
- Ledger rules: ledger writes happen in the same transactions as chunk
  staging; a chunk with failed staging cannot be `complete`. Only
  `complete` chunks count. Any `failed`/`discarded` chunk at traversal end,
  or any generation/revision/lease invalidation, discards all of that run's
  chunks and coverage together -- the existing `discard_staging_for_run`
  path extended to chunks. Out-of-order chunk completion is impossible in
  the single-traversal design (chunks complete in traversal order), which
  removes the duplicate-delivery fencing problem #96 Section 2.2 solved for a
  multi-worker variant; the `(run_id, chunk_index, lease_token)` fence is
  still specified so a stale worker's late batch cannot commit.
- Migration: one forward migration with rollback-on-failure tests, backup /
  recovery inclusion, and startup-preference / root-configuration retention
  per the existing Phase 2 migration rules. WAL stays disabled. Defaults
  keep existing single-chunk runs valid (`chunk_count` 1, coverage trivially
  complete under the old path) so the migration is behavior-preserving
  until the chunked path is implemented behind it.
- Progress: existing counters plus `chunks_complete / chunk_count`,
  `observations_staged`, and phase (traverse / stage / publish). Rate
  `<= 4/s`, counts only, never a fabricated percentage while total work is
  unknown; the Library keeps reading only committed generations with
  `<= 200`-row pages (~ 500 pages at 100,000 rows).

## 5. Failure and interruption behavior

Every row extends existing semantics; nothing invents a new outcome class:

| Case                                                                                 | Behavior                                                                                                                                                                                                                                                                                                                          |
| ------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Cancel mid-chunk or mid-publication (both commit orderings via SQLite serialization) | Persist cancellation first; workers check between chunks, between batches, and before final apply. Cancel-before-apply wins (no commit); commit-before-cancel stays `Completed` with late cancel reported without rollback. Prior committed rows untouched; provisional chunks discarded; no implicit retry of user cancellation. |
| Crash before any staging                                                             | No partial Library rows; restart reaps lease to `interrupted`, schedules at most one deduplicated recovery scan.                                                                                                                                                                                                                  |
| Crash after some chunks staged                                                       | Chunks + coverage durable but ineligible for apply; restart reaps to `interrupted`, discards ineligible staging via the extended discard path, requeues the same job/retry chain with its persisted attempt budget and backoff.                                                                                                   |
| Crash during final apply                                                             | Whole publication rolls back; restart path as above.                                                                                                                                                                                                                                                                              |
| Lease expiry mid-snapshot / stale worker return                                      | Expired worker cannot commit any chunk or the publication (token + deadline checked in every transaction); replacement work gets a fresh generation.                                                                                                                                                                              |
| Quota exhaustion in any chunk (records or path bytes)                                | Run ends non-authoritative (`resource_limit`), prior results retained, all provisional chunks discarded.                                                                                                                                                                                                                          |
| Disk-full at chunk staging or final apply                                            | Transaction fails closed; run non-authoritative; prior committed data byte-identical; covered by adversarial tests.                                                                                                                                                                                                               |
| Uncovered-subtree missing-file attempt                                               | Must not publish: publication requires enumerator Complete plus full ledger; the attempt is asserted in tests with rows and success marker byte-identical.                                                                                                                                                                        |
| Disable/remove mid-snapshot                                                          | Same-transaction invalidation cancels queued work, invalidates the running generation, discards chunks + coverage; re-added paths get fresh root IDs.                                                                                                                                                                             |
| Backup taken mid-snapshot, then recovered                                            | Backup contains a consistent DB including chunk/coverage rows; recovery invalidates in-flight leases and chunk staging before requeue; tests assert byte-identical committed data/markers with in-flight work `Interrupted` and staging `Discarded`.                                                                              |
| Stale partial snapshot (abandoned past TTL/lease deadline)                           | Bounded cleanup sweep discards it; sweep itself is bounded (batched deletes with its own fencing, never one unbounded 100,000-row `DELETE` holding the lock unmeasured -- lock duration reported per Section 7). Cleanup deletes only local staging/coverage/history, never source files or historical missing locations.         |
| Duplicate/out-of-order delivery                                                      | Impossible by construction in single traversal; still fenced by `(run_id, chunk_index, lease_token)` so a stale worker cannot commit.                                                                                                                                                                                             |

UI acknowledgement (`<= 250 ms`) and cooperative worker stop (`p95 <= 1 s`
between responsive I/O calls) budgets are unchanged; a blocking OS call may
exceed the latter and must be reported honestly with publication invalidated
immediately. Cancelled outcomes keep precedence over follow-up invalidation
and are never implicitly revived; a new `Scan now` starts a fresh
generation and chain.

## 6. What changes in code versus docs

Code (future implementation PRs only -- none authorized by this document),
in slice order; each slice is separately reviewable and revertible:

1. **Schema + migration + retention DDL** (`crates/storage-sqlite`:
   `migrations.rs`, `publication.rs`, `execution.rs`): coverage table, chunk
   key on staging, run columns, TTL/history retention values, forward
   migration with rollback/kill-during-migration/backup-recovery tests. No
   execution change yet.
2. **Chunk partitioner + coverage ledger writer** (storage + enumeration
   seam): chunk cutting during the existing batch stream behind the
   `FilesystemPort` / `RunScopedStorage` contracts (no port change, no
   renderer command), deterministic fake-port tests.
3. **Chunk staging path with per-chunk/per-run quota enforcement and
   fencing** (`scan-execution` staging adapters + storage staging):
   `MAX_CHUNK_OBSERVATIONS`, `MAX_SNAPSHOT_STAGED_RECORDS`,
   `MAX_SNAPSHOT_STAGED_PATH_BYTES`, fence-violation abort tests.
4. **Single final atomic paged publication** (storage `publication.rs`):
   page-cursor apply, SQL global identity index, batched missing-flip
   events, lock-duration instrumentation. May not claim bounded planning
   until the Section 7 cross-chunk adversarial tests pass with memory evidence.
5. **Cancellation / lease-expiry / restart / backup integration**
   (`scan-execution` + storage): fake-clock and crash-fixture tests for
   every row in Section 5.
6. **Observability + read-model paging validation**: opaque chunk counters,
   existing `PartialClass` reporting extended to chunk-blocked runs (still
   diagnostic only, never changing the publication decision), no raw paths
   in diagnostics; 500-page Library read validation.

Adversarial test minimum (before any qualification claim): cancel
mid-chunk and mid-publication in both commit orderings; crash before
staging, after some chunks, and during final apply; lease expiry
mid-snapshot with stale-worker return; quota exhaustion in a middle chunk;
path-byte exhaustion; uncovered-subtree missing-file attempt (must not
publish); policy-exclusion vs I/O-failure distinction; disable/remove
mid-snapshot with fresh re-add identity; disk-full at chunk staging and at
final apply; backup taken mid-snapshot then recovered; cleanup-sweep bound
(row counts plus lock duration); multi-chunk rename / replacement / alias /
conflict cases with Unicode, long-path, and split hardlink groups
asserting per-location presence, shared-vs-fresh `project_file_id`
assignment, and unchanged source bytes (hash every fixture before and after,
per the scanner test rules).

Docs:

- This document is the only docs change in its PR. It amends no plan, no
  acceptance record, no budget, quota, fixture, or scope text.
- Future implementation slices must update, in their own PRs:
  `docs/review/phase-2-integration/scan-contract.md` (bounds table),
  `docs/PHASE_2_EXECUTION_PLAN.md` and the acceptance record **only by
  explicit owner decision and wording** (this design proposes no wording),
  `DATA_MODEL.md` (chunk/coverage tables), and the benchmark/qualification
  runbooks when the 100,000-entry protocol is added.

## 7. Validation plan (how the 100,000-entry measurement qualifies the design)

The landed PR #537 measurement does **not** qualify this design: it
characterizes the current path at 100,050 scale (all attempts `Failed` /
`ResourceLimit`, 264.6 MiB incremental peak vs `<= 128 MiB`). Design
qualification requires a post-implementation protocol run against code
implementing Sections 2-5:

- **Fixture**: synthetic 100,000-entry set with recorded seed and manifest
  hash, generated outside filesystem roots/home and removed after the run;
  exact observation count stated **including** hardlink aliases (the F1
  lesson: aliases are distinct locations). Unicode, long-path, empty-directory,
  and split hardlink-group members included; every fixture file hashed
  before and after to prove the app did not mutate it.
- **Protocol** (extends `scripts/benchmark-scan.md` / the 2026-09-13
  runbook): pinned release build timed separately; temp-generated fixtures;
  1 warm-up + 10 measured fresh-process iterations; working-set sampling;
  phase-split wall times (enumerate + stage + final apply separately, plus
  publication lock-hold duration, concurrent page/status/cancel latency
  during apply, cancellation stop latency); staged-DB bytes, `-journal`
  peak bytes, cleanup-reclaimed bytes; first-discovery reported separately
  (not labelled cold-cache unless OS cache state was controlled).
- **Pass table** (all required; one miss fails qualification, honestly
  reported, no check relaxed):

  | Gate                                                  | Target                                                                                       |
  | ----------------------------------------------------- | -------------------------------------------------------------------------------------------- |
  | Authoritative completion                              | 10/10 measured iterations `Complete` + published                                             |
  | Incremental peak working set                          | `<= 128 MiB` on the 100,050-entry set                                                        |
  | Failure-path peak (forced `ResourceLimit` at 100,050) | `<= 128 MiB` incremental; the same target binds the abort path                               |
  | Publication lock-hold (final transaction)             | measured and reported; responsiveness decision per Section 6 rule below                      |
  | Cooperative stop                                      | `p95 <= 1 s` between responsive I/O calls                                                    |
  | Staged-DB + journal peak                              | measured, within the schema-PR caps                                                          |
  | Cleanup                                               | bounded sweep completes; reclaimed bytes reported                                            |
  | Correctness                                           | rename/replacement/alias/conflict + Unicode/long-path cases converge; source bytes unchanged |
  | Failure injection                                     | Section 5 adversarial set passes on the implementation                                       |

- **Decision rules on a miss**: memory miss -> shrink chunk/page sizes first,
  or apply the index rule when the index dominates (Section 3 correction);
  lock-hold miss -> owner chooses accept-as-cost (explicit
  sign-off, never silent), dated deferral, or a separate WAL /
  multi-connection proposal -- never a split transaction; quota/correctness
  miss -> implementation defect, not a budget change. F2 is closed as met
  under the owner-decided upper-bound-only criterion; the F1 disposition stays
  with the owner; neither is folded into F3 qualification.
- **What the landed PR #537 baseline provides**: its peak/failure-path
  numbers (264.6 MiB incremental peak, 9,728 staged in 19x512 batches,
  1,275,034 path bytes) are the pre-design baseline row in the
  qualification report, and its ~131 B/obs path-length ratio derives
  `MAX_SNAPSHOT_STAGED_PATH_BYTES` at about 16 MiB for 100,050 entries
  (13.1 MiB plus margin), re-derived at qualification if the fixture mix
  changes per Q7.

## 8. Open questions for the owner (decisions required; nothing below is assumed)

1. **Approve this design direction** (chunked staging + single paged
   publication, Sections 2-5) as the implementation basis, or prefer coordinated
   end-to-end quota increase (with its full memory/lock cost accepted and
   remeasured), or record an explicit dated deferral keeping the current
   10,000-entry contract?
2. **Keep the `<= 128 MiB` incremental working-memory target** with the Section 3
   shrink-first sizing rule, or revise it (and to what, with what rationale)?
3. **Per-run staged caps** for 100,000 entries: `MAX_SNAPSHOT_STAGED_RECORDS`
   value (floor: 100,000 + alias margin) and the re-derived
   `MAX_SNAPSHOT_STAGED_PATH_BYTES` -- set from the parallel measurement when
   it lands, or from ratio-plus-margin now?
4. **Chunk/page sizes**: `MAX_CHUNK_OBSERVATIONS = 2,000` start and
   `<= 512` publication pages acceptable as measurement starting values?
5. **Coverage TTL and history-retention values** for chunk/coverage/terminal
   runs (hours/days), independent of the diagnostic-log retention policy?
6. **Final-publication responsiveness**: if the measured lock-hold harms
   Library/status/cancel latency, accept it as an explicit documented cost,
   defer, or authorize a separate WAL/multi-connection proposal?
7. **100,000-entry fixture definition**: exact file/alias/directory mix,
   seed, and manifest-hash pinning for the qualification protocol?
8. **Slice authorization**: if the direction is approved, authorize slice 1
   (schema/migration DDL + tests) only as the next bounded step -- not full
   execution, publication, or qualification?
9. **Index residence and bound**: SQL-temp-table-only index with per-page
   SQL resolution (no resident Rust map), temp identity bytes `<= 16 MiB`
   at 100,050 all-distinct, width-narrowing or key-range-partitioned build
   as the over-budget adjustment -- acceptable, or specify another bound?
10. **Failure-path budget**: the same `<= 128 MiB` target binds the
    forced-`ResourceLimit` abort path at 100,050 entries (landed current
    path: 264.6 MiB) -- acceptable as a qualification gate, or should the
    abort path carry a separate target?

## 9. Provenance

- Written from `main` at `e77b7040`, rebased onto `d62ef5aa`, plus the cited
  sources: the acceptance record (`acceptance-2026-09-14.md`, F3 section),
  `docs/PHASE_2_EXECUTION_PLAN.md` shared contracts and P2-11 ledger, the
  #96 proposal (`bounded-scan-design-proposal.md` incl. Section 2.9
  corrections), the performance follow-up F3 section
  (`performance-followup/README.md`), `benchmark-2026-09-07.md`,
  `qualification-evidence-20260913.md`, the landed PR #537 measurement
  record (`f3-100k-measurement-20261216.md`, head `e819c453`), the Dots
  audit comment 7770083334 on PR #535, and the scanner source
  (`crates/scan-execution/src/lib.rs`,
  `crates/filesystem-enumeration/src/lib.rs`,
  `crates/reconciliation/src/lib.rs`,
  `crates/storage-sqlite/src/publication.rs` and `execution.rs`).
- Revision (2026-12-16): fixes the Dots audit Medium 7770083334
  (global-index budget: temp-table-only residence, per-component 100,050
  all-distinct bounds, enforcement and over-budget rule), points the
  framing at the landed PR #537 numbers, adds the failure-path bound with
  the recalibrated ~131 B/obs path-bytes cap plus owner questions Q9-Q10,
  and strips all non-ASCII characters from added lines. No code, quota,
  budget, plan, or acceptance change.
- No local build, fixture generation, installed run, benchmark, or Cargo
  cache was used. Validation for this docs change is markdownlint, Prettier,
  the repository privacy check, and `git diff --check`; merged-`main` CI
  covers the unchanged code, and this PR's own required contexts are the
  publication gate.
- This document does not merge, close, or decide any issue, PR, budget,
  quota, fixture, scope, or acceptance item, and it does not activate
  production scanning.
