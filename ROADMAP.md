# Roadmap and issue/PR plan

Status: **Accepted; create only the next accepted milestone's issues**

The product roadmap remains broadly sound. The principal changes are:

1. add explicit parser compatibility, packaging, and GPL licensing gates before
   PyFLP becomes a shipped dependency; (Superseded by owner decision
   2026-12-16 RM-6: PyFLP and pyflp-community are test-time oracles only and
   never ship in installers; the product license is PolyForm Noncommercial
   1.0.0, source-available not OSI open source; P0-C legal review is pending.)
2. treat DriveFS placeholder/watcher behavior and Windows file identity as
   scanner spikes, not assumptions;
3. define the sync operation/conflict protocol before implementing Google OAuth;
4. make the PWA's foreground-sync limitation explicit without adding a backend;
5. verify a patched SQLite build before enabling multi-connection WAL.

## Phase gates

| Phase                         | Outcome                                                 | Entry gate                                           | Exit evidence                                                                          |
| ----------------------------- | ------------------------------------------------------- | ---------------------------------------------------- | -------------------------------------------------------------------------------------- |
| 0 Product & Architecture      | Reviewed architecture and bounded uncertainties         | Requirements                                         | Accepted ADRs/review questions; PoCs scheduled                                         |
| 1 Application Foundation      | Installable/tested shell and durable foundation         | Phase 0 accepted                                     | CI, migrations, logging/errors, accessible shell; no scanner                           |
| 2 Scanner MVP                 | Roots discover and monitor FLPs safely, filesystem-only | Shared scanner contracts; qualified filesystem scope | Reconciliation/recovery tests; safe metadata-error isolation; visible Library workflow |
| 3 FLP Intelligence            | Useful normalized FLP/dependency metadata               | Parser matrix and license gate passed                | Field reliability matrix; diagnostics; Plugin Explorer MVP                             |
| 4 Project Identity & Versions | Reversible logical grouping                             | Stable file/snapshot model                           | Suggestions/merge/split/reject with evidence tests                                     |
| 5 Project Management          | Core creative workflow                                  | Project identity stable                              | Kanban, fields, notes, journal, tasks, timeline                                        |
| 6 Project Workspace & Polish  | Coherent deep workspace and OS actions                  | Management model stable                              | Responsive/a11y states; open FL/folder safety tests                                    |
| 7 Performance                 | Validated latency/memory budgets                        | Pending owner decision                               | Quiet-host measurements against accepted targets; characterization only                |
| 8 Audio Exports               | Confirmable exports and desktop playback                | Media threat model accepted                          | Matching tests; safe streaming/player flows                                            |
| 9 Releases                    | Albums/EPs/collections                                  | Project workflow stable                              | Ordered M:N releases and completion summary                                            |
| 10 Analytics                  | Actionable local insights                               | Reliable source data                                 | Metric definitions, query tests, restrained dashboard                                  |
| 11 Work-Time Tracking         | Honest prospective sessions                             | Signals validated on Windows                         | Heuristic audit, manual correction, limitation UX                                      |
| 12 Google Drive Sync          | Recoverable optional metadata sync                      | Protocol/security/encryption ADR accepted            | OAuth, replay/conflict/recovery/large-log tests                                        |
| 13 PWA                        | Installable iPhone companion                            | Sync stable; real-device PoC passed                  | Offline mutations, foreground sync, iPhone a11y/audio tests                            |
| 14 Advanced                   | Evaluated optional features                             | Usage evidence                                       | Separate accepted issues/ADRs per feature                                              |

Each phase ends with an explicit review issue/discussion and stops. “Exit
evidence” means merged, tested behavior and updated documentation—not a demo
branch.

Owner decision 2026-12-16 (RM-3) inserts the new dedicated performance Phase 7
after Phase 6 and before the audio-exports phase (now Phase 8). It does not
approve an entry gate for Phase 7 or phase acceptance for Phases 5-8; the
earlier "Phase 6 accepted" entry-gate wording was not an owner decision and has
been removed. The Phase 7 entry gate remains pending owner decision. Full
record: [owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

DS-10 accessibility status (per the
[phase-gate-status note](docs/review/phase-gate-status-note.md) C28 recount,
source/test level): 17 CLOSED, 2 PARTIAL (A11Y-13/16), 0 OPEN; rendered
evidence pending and the DS-10 release bar remains open.

### Phase status vocabulary and owner decisions (2026-12-16)

Owner decision 2026-12-16 (RM-1): per-phase status uses the closed
vocabulary `not started`, `in progress`, `working-ahead`, `blocked`,
`accepted`, `complete`, with the approved maintenance rule. The
phase-gate-status note itself (`docs/review/phase-gate-status-note.md`) is
owned by a separate thread and is not edited here; this section records the
approved statuses where the roadmap restates phase state. Full decision
record: [owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

Owner decision 2026-12-16 (RM-3): Phase 7 above is the new dedicated
performance phase, inserted after Phase 6 and before the audio-exports
phase (formerly Phase 7, now Phase 8). Former Phases 7-13 are now Phases
8-14. Phase 3 performance budgets are targets for future validation, not
certification; existing measurements are characterization only. Directory
names that still carry an old phase number are unchanged; display text uses
the new numbers.

## Phase 0 issue and PR structure

The current documentation can be reviewed as four logical, stackable units. If
the owner wants strict one-concept PRs before merge, split the commits/changes as:

### Epic: Phase 0 — Product and architecture

1. **#2 — System architecture and desktop framework decision** (PR #6)
   - architecture diagram, boundaries, repository layout, Tauri/Electron and
     frontend evaluation;
   - ADR-001 and ADR-006;
   - PR: `docs: propose system and shared-client architecture`.
2. **#3 — Local data, scanner, identity, and parser feasibility** (PR #7)
   - SQLite model, scanner/reconciliation, identity rules, research probe,
     parser protocol/PoCs and licensing gate;
   - ADR-002, ADR-003, ADR-004;
   - PR: `docs: define local data and FLP analysis boundaries`.
3. **#4 — Sync, PWA, security, and privacy architecture** (PR #8)
   - Drive operation log, conflict rules, browser auth limitation, threat model;
   - ADR-005 and security review gates;
   - PR: `docs: define optional sync and security model`.
4. **#5 — Delivery plan and repository governance** (PR #9)
   - roadmap, test/CI/tooling plan, privacy `.gitignore`, PR template;
   - PR: `docs: establish incremental delivery workflow`.

Suggested issue acceptance: documents exist, consequential uncertainty is
labeled, primary sources are linked, review questions are answered, and no
application code is added.

## Phase 1 issues and PRs

Created after Phase 0 acceptance under
[epic #10](https://github.com/guilhermebmichelin-create/fruitboard/issues/10).

### Epic: Phase 1 — Application foundation

1. **[#11 — Workspace and reproducible toolchains](https://github.com/guilhermebmichelin-create/fruitboard/issues/11)**
   - Node 24 LTS with pnpm/Corepack, `rust-toolchain.toml`, an isolated pinned
     Python 3.11 research environment, lockfiles, and SQLite 3.51.3-or-later
     WAL-fix verification;
   - create the proposed `docs/research/` location or remove it from the
     repository diagram;
   - PR: `chore: initialize reproducible workspace toolchains`.
2. **[#12 — Tauri 2 desktop shell and shared React client](https://github.com/guilhermebmichelin-create/fruitboard/issues/12)**
   - minimal local bundle, typed platform port, no broad capabilities;
   - PR: `feat: add Tauri shell with shared React client`.
3. **[#13 — Design tokens, routing, and accessible application shell](https://github.com/guilhermebmichelin-create/fruitboard/issues/13)**
   - light tokens, desktop navigation, route/error/loading/empty skeletons,
     keyboard/focus baseline and screenshots;
   - PR: `feat: add accessible light application shell`.
4. **[#14 — Rust command, logging, and error foundations](https://github.com/guilhermebmichelin-create/fruitboard/issues/14)**
   - structured local logging/redaction, stable error envelope, job/event
     skeleton; no scanner implementation;
   - PR: `feat: add native command and error infrastructure`.
5. **[#15 — SQLite schema and migration runner](https://github.com/guilhermebmichelin-create/fruitboard/issues/15)**
   - smallest Phase 1 subset of accepted model, patched SQLite verification,
     backup/migration tests;
   - PR: `feat: add SQLite schema and forward migrations`.
6. **[#16 — Project repository vertical slice](https://github.com/guilhermebmichelin-create/fruitboard/issues/16)**
   - one non-scanner repository/use case through typed IPC, proving boundaries;
   - PR: `test: prove client-to-SQLite application boundary`.
7. **[#17 — Pull-request CI and security baseline](https://github.com/guilhermebmichelin-create/fruitboard/issues/17)**
   - lint/type/test/build, Rust/Windows lanes, dependency/privacy checks;
   - add `.github/ISSUE_TEMPLATE/`, workflows, and `CODEOWNERS` with the actual
     maintainers and required-check names;
   - PR: `ci: enforce foundation quality gates`.
8. **[#18 — Foundation packaging smoke and checkpoint](https://github.com/guilhermebmichelin-create/fruitboard/issues/18)**
   - unsigned development artifact, startup/install notes, sizes/timings, Phase 1
     review evidence; not a public release;
   - PR: `test: add Windows foundation packaging smoke`.

Issues #11–#18 are merged (PR #29 squash-merged as `8251f43`; issue #18
closed). Phase 1 was explicitly accepted by the owner on 2026-09-06, closing
epic #10. Phase 2 proceeds under epic #33 with spikes #42 (P0-D) and #43
(P0-E) landing before Scanner MVP design finalizes.

Avoid putting the real scanner, parser, Drive OAuth, PWA service worker, project
cards, or Kanban in these issues.

PRs #6, #7, #8, and #9 were merged in that order with linear history, after
which the Phase 1 epic and these eight issues were created. Run P0-G and
P0-D/P0-E early and in parallel; P0-G may amend ADR-001, while P0-D and P0-E
must qualify each claimed filesystem before its Scanner MVP support is finalized.
Recorded findings permit local NTFS design/implementation. Owner decision
2026-12-16 (RM-4): issues #47 and #48 are closed as NOT_PLANNED
(local-NTFS-only scope); they remain in this file as closed markers, not
open work. Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

## Phase 2 issues and execution plan

Created on Phase 1 acceptance as
[epic #33](https://github.com/guilhermebmichelin-create/fruitboard/issues/33)
with issues #34–#41 and spikes #42 (P0-D) and #43 (P0-E).

### Epic: Phase 2 — Scanner MVP

The [Phase 2 execution plan](docs/PHASE_2_EXECUTION_PLAN.md) owns the current-status
table, visible completion journey, shared #36/#38/#40 contracts, acceptance IDs,
and proposed resource/performance budgets. Its contracts and budgets are proposed
for review, not claims of implemented or measured behavior.

1. **#34:** Scan-root repository and native folder picker.
2. **#35:** Onboarding/root settings and root status UI.
3. **#36:** Incremental reconciler with filesystem-only metadata.
4. **#37:** Watcher adapter, event coalescing, and overflow recovery.
5. **#38:** Durable scan queue, cancellation, retries, and observability.
6. **#39:** Record and verify the chosen filesystem-only MVP; defer parsing.
7. **#40:** Atomic project-file/snapshot persistence and missing/restored behavior.
8. **#41:** Scanner integration/E2E test corpus and Phase 2 checkpoint.

Historical review baseline for this Phase 2 issue set: main `a865962` (PR #44),
following interactive evidence PR #32. All six checks of the then-current
Foundation workflow on PR #44 and its
[push-to-main CI](https://github.com/guilhermebmichelin-create/fruitboard/actions/runs/33998232108)
passed. Spike partial results landed as PRs #45 (P0-D) and #46 (P0-E) with
reproducible probes in `scripts/research-fs-probe.ps1`; remaining DriveFS,
cross-volume, and FAT32 work was tracked by #47 and #48, closed 2026-12-16
as NOT_PLANNED per owner decision (RM-4); they stay cited here as closed
markers, not open work.
Application code has landed for #34 (root storage plus native picker) and #35
(root settings with inline Preferences onboarding); the onboarding route from
the original #35 scope is intentionally covered by that inline onboarding
rather than a separate first-run route. A closed spike is not qualification
evidence for those environments (closed 2026-12-16 as NOT_PLANNED).
Owner decisions 2026-12-16: first run is an introductory guided setup,
step by step (folders, paths, scanner); the app does not open ready to use
and settings are saved for later opens (RM-5). Google Drive folders are a
later-phase exploration item, not a current feature; the experimental
Preferences add action is not supported and no phase number is assigned
(RM-8). Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).
The RM-5 implementation plan is a draft pending owner review and linking
it approves no slice:
[rm5-guided-setup-implementation-plan-20261218](docs/review/rm5-guided-setup-implementation-plan-20261218.md).

### Execution order and acceptance boundaries

1. **Research first: #42 (P0-D) and #43 (P0-E).** Use disposable, synthetic trees
   and record environment, operations, observations, limitations, and decisions
   under `docs/research/`. Cover local NTFS and Drive mirrored/streamed roots
   separately. Missing Drive access must be labeled unverified; it is not a
   passing result. Land written findings before finalizing scanner behavior.
   Any proposal to exclude unverified Drive modes needs an explicit scope
   decision; do not silently claim their support.
2. **First product slice: #34, then #35.** #34 can be designed independently of
   the spikes: persist roots and expose a native folder picker through typed
   IPC, with no enumeration or watcher. Specify duplicate/overlapping-root,
   unavailable-path, cancellation, and removal semantics. Display a selected
   path where needed for root management, but keep paths out of diagnostics.
   Removing a root must not delete source files. #35 adds accessible onboarding
   and settings; scanning/progress states become active with a real scanner,
   which is now in the default desktop build (`scan-console` default since
   #597).
3. **Agree integration contracts before #36/#38/#40 implementation.** Specify
   scan generations, root availability, cancellation, queue leases, and atomic
   result application. #36 supplies reconciliation decisions against a repository
   interface; #38 supplies durable execution. #40 supplies transactional file/
   location persistence and missing/restored transitions. These are dependent
   slices, not independent end-to-end features: do not expose a production scan
   until all three are integrated and restart behavior is tested; the default
   build now ships `scan-console` scanning (since #597) and `analysis-jobs`
   (since #627), while `analysis-jobs` remains independent of
   `packaging-smoke` (since #600) and `packaging-smoke` remains off by
   default.
4. **Integrate #37 after reconciliation and recovery work.** Watcher events are
   hints that schedule reconciliation. Test event bursts, overflow, stale jobs,
   root disable/removal, and crash recovery against #38/#40. Do not silently
   convert incomplete enumeration, offline roots, or permission errors into
   missing files. Absence requires a successfully completed, authoritative scan.
5. **Resolve #39 through the selected filesystem-only path.** Parser research
   follows the accepted Phase 2 checkpoint regardless of earlier gate progress.
   Record the parser deferral and keep PyFLP absent.
   Do not create an empty production parser merely to check off the issue.
6. **Build #41 evidence throughout the slices, then stop at its checkpoint.**
   Use synthetic/private-data-safe fixtures and deterministic fault injection;
   explicitly distinguish CI coverage from manual DriveFS evidence. Cover
   restart, cancellation, partial traversal, rename/replacement, queue dedup,
   backup/recovery, and root removal without source-file mutation. Epic #33
   closes only after owner acceptance of the completed Phase 2 review.

Each data-changing slice includes forward migrations and rollback-on-failure,
backup/recovery, and privacy tests. Keep WAL disabled unless a separately reviewed
change justifies enabling it. Keep Phase 3 intelligence and Phase 4 logical
grouping outside Scanner MVP.

## Parser selection before Phase 3

The owner selected Rust for the next production parser implementation on
2026-09-28 after the bounded ten-fixture spike. ADR-002 records the conditional
decision and remaining compatibility, package, and provenance gates. The steps
below remain the historical selection criteria and the future validation
checklist; selection alone does not activate FLP parsing in the scanner.

Owner-approved direction: complete the filesystem-only Scanner MVP, then run a
bounded Rust-parser research spike before selecting the production FLP parser.
PyFLP is a candidate, not a required dependency. This research does not block
Phase 2 root management, reconciliation, or its filesystem-only checkpoint.
Schedule the spike as part of the next accepted milestone; do not create a full
parser implementation as incidental scanner work.

Owner decision 2026-12-16 (RM-6) annotation: PyFLP and pyflp-community are
test-time oracles only and never ship in installers; they are not production
candidates. The parser stays generic per RM-2 (event walker plus era detection,
fail soft). The product license is PolyForm Noncommercial 1.0.0:
source-available, not OSI open source; nobody may monetize Fruitboard or its
code. P0-C legal review is pending before any public binary or installer. The
earlier candidate/licensing wording above is kept as historical record. Full
record: [owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

1. Define the initial field and supported-version matrix before coding. Start
   with saved FL Studio version and base tempo, then channel names and sample
   references. Use approved synthetic projects with known values, including
   absent fields and projects differing in one controlled property.
2. Build an independent, read-only Rust prototype behind the replaceable
   `FlpParser` boundary. Document format-evidence and code provenance. Retain
   process isolation, timeouts, bounded input/output, and per-file failure
   handling; changing language does not remove those requirements.
3. Test supported FL versions, truncated files, unknown events, malformed
   lengths, and resource limits. Missing or unsupported values must be labeled,
   not guessed. Preserve input bytes and never load embedded plugins or scripts.
4. Record per-field correctness, unsupported cases, runtime/memory measurements,
   packaging cost, and likely maintenance effort. Exclude arrangements,
   plugin-state decoding, and duration estimation from the first spike.
5. Review the results before expansion. Adopt the Rust candidate only if it
   meets the agreed initial matrix at manageable maintenance cost. Otherwise
   evaluate PyFLP against the same approved corpus and expected values under
   the existing research rules. Neither parser's output is ground truth merely
   because it agrees with the other.
6. Record the production selection in ADR-002 and FLP_PARSER.md. Select on
   reliability, packaging, and maintenance, rather than avoiding GPL alone.
   Fruitboard's selected license is PolyForm Noncommercial 1.0.0, a
   source-available, noncommercial license. The P0-C legal review remains
   pending before any public binary or installer is distributed; see
   [LICENSE_INTENT.md](LICENSE_INTENT.md). PyFLP production adoption still
   requires compatible licensing and the technical gates; an independent Rust
   parser also needs compatibility, packaging, and provenance review.

Owner decision 2026-12-16 (RM-6) annotation: the product license is PolyForm
Noncommercial 1.0.0: nobody may monetize Fruitboard or its code;
source-available, not OSI open source. PyFLP and pyflp-community are test-time
oracles ONLY and never ship in installers; there is no PyFLP production
adoption path. P0-C legal review is pending before any public binary or
installer. The LICENSE file itself is delivered by PR #538 (merged);
`FLP_PARSER.md` and ADR-002 "license not selected" wording is left
untouched here. The earlier open-source-intent, exact-license,
GPL-avoidance, and PyFLP production-adoption wording above is kept as
historical record. Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

## Phase 3 proposed issues and PRs

The [FLP intelligence readiness packet](docs/review/flp-intelligence-readiness/README.md)
maps the delivered bounded development workflow and current integrations to the
proposed scope below. Its maintained field matrix distinguishes parser-only
extensions, app-visible facts and independently verified compatibility.
Resource budgets remain unaccepted; the Phase 3 exit was accepted with backlog
under RM-2 on 2026-12-16. No roadmap item is silently removed and merging that
packet does not authorize later-phase entry. See the
[owner decision record](docs/review/owner-decisions-20261216.md).
[Bounded sample presence](docs/review/sample-presence-ui-284/README.md) was
delivered in PR285: explicit metadata-only observations of literal saved
absolute paths inside the selected local-NTFS source root. Broader relative,
placeholder, external-folder and cloud resolution remains open. Saved pattern
count/names were delivered in PR264, and PR268 qualifies the three-Sampler clone
case with approved F15. Saved pattern note records are delivered through
approved F16/F17 in PR291, bounded parser/full validation in PR293 and immutable
Library display in PR295. For
[saved mixer insert counts and names](docs/review/mixer-inserts-296/README.md),
issue #296, PR299 independently qualifies approved F18-F21 and PR301 delivers
bounded parsing and full native validation. This covers only FL Studio
26.1.0.5530's complete eighteen-record section, with sixteen ordinary saved
records; names may be unavailable and record count does not imply use.
[Application slice #304](docs/review/library-mixer-inserts-304/README.md) adds
immutable selected storage, authorized Library display and installed validation.
Broader layouts remain open; this narrow step does not complete G6.
[PR #429](https://github.com/guilhermebmichelin-create/fruitboard/pull/429)
adds saved Automation Clip and control-point totals for the qualified layout.
Automation targets and curves, MIDI, mixer effects/nested plugins and richer
arrangements remain open.

The [cross-build pilot](docs/research/cross-build-pilot-399.md) has a controlled
research decoder and [registered candidate recipes](docs/research/cross-build-candidates-411.md)
for two additional Windows builds. Resume with matching installers, genuine
saves and independent GUI expectations before proposing support for individual
fields. The [Phase 3 follow-through](docs/review/development-status-20261121/README.md)
records the qualification order and remaining checkpoint decisions.

Owner decisions 2026-12-16 (RM-2, RM-3): the three builds 24.1.0.4225,
25.1.3.4922, and 26.1.0.5530 are verified test fixtures only, not the Phase
3 exit scope. The parser stays generic (event walker plus era detection,
fail soft); era support, sample resolution, arrangements/duration, MIDI,
automation, and mixer-effects are backlog slices, one field at a time with
preregistered fixtures. Performance budgets are targets for future
validation, not certification; measurements are characterization only (new
dedicated performance phase: Phase 7). Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

### Epic: Phase 3 — FLP intelligence

1. Parser compatibility matrix and approved fixture manifest as a maintained
   test suite.
2. Project/arrangement metadata normalization and field provenance.
3. Duration/bar estimation with uncertainty.
4. Channel/pattern/automation/MIDI summaries.
5. Mixer and plugin normalization/classification.
6. Sample/reference resolution without content execution.
7. Parser diagnostics/repair-by-reparse UI (never FLP repair).
8. Plugin Explorer MVP and query indexes.
9. Performance/error qualification and Phase 3 checkpoint.

## Phase 4 proposed issues and PRs

### Epic: Phase 4 — Project identity and versions

1. Conservative filename normalization and candidate blocking.
2. File identity/exact duplicate detection.
3. Metadata similarity rules and versioned evidence scores.
4. Suggestion review UI: confirm/reject.
5. Manual merge/split with reversible history.
6. Version history UI and grouping regression suite.
7. Phase 4 checkpoint.

## Phase 5 proposed issues and PRs

Owner decision 2026-12-16 (RM-10): the shipped Phase 5 slices are NOT
accepted as-is. The notes improvements are pulled into scope NOW (rich
formatting, full-text search inside notes, revision/version history,
journal-entry delete). Phase 5 acceptance is held until the notes work
lands (plan PR #539 merged; journal deletion #567, revision history #566,
rich formatting #574, and project-note search #594). NQ-1..NQ-13 were decided
by delegation on 2026-12-17 (#563). Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

The Phase 5 project note search implementation adds a **Search notes** filter
to Board and Library. It searches the current note's title and visible text
within the selected Active or Archive view. See the [implementation plan][note-search-plan]
and [storage contract](DATA_MODEL.md#implemented-project-note-search).

[note-search-plan]: docs/notes/phase-5/note-search-implementation-plan.md

### Epic: Phase 5 — Project management

1. Workflow-stage configuration with safe migration on delete.
2. Accessible Kanban drag/drop plus keyboard alternative.
3. Rating, priority, favorite, disposition, and progress.
4. Tags and combined filter/query model for the Board, including the Board
   filter requirement below.
5. Persistent structured project note.
6. Timestamped journal and revision behavior.
7. Ordered tasks/checklists and completion summary.
8. Semantic activity-event production and timeline.
9. Backup/recovery and end-to-end workflow checkpoint.

### Board filter requirement (owner direction, 15 December 2026)

A Board with hundreds of projects (for example 600) becomes visually
polluted. The Kanban Board must provide filters for album/release, musical
genre, and tags so it stays organized. Album allocation and genre allocation
follow the same user-facing logic: a tag/flag on the project. A project is
allocated to an album via a flag saying that project belongs to that album;
setting the album flag adds the project to the album at the END of the track
list (next rank/track number), and the user reorders afterwards; clearing the
flag removes the membership. A project MAY belong to several albums/releases
(M:N model, no primary album). Genre comes from the `.flp` Genre field (event
`0xCE` / 206) when present, never guessed from filename or BPM; when the file
has no genre, the user sets it manually via dropdown, and one or more genres
may be allocated to a project as flags/tags. The technical implementation
follows the Phase 9 (formerly Phase 8) prep document's owner-decided G1 minimal logical project
spine, but the user-facing logic is this tag/flag model, not a heavyweight
grouping ceremony. Album, genre, and tag filters are all filters over
per-project flags/tags.

Board and Library share a
[native filter predicate](crates/storage-sqlite/src/board.rs) applied before
read limits. Album and genre selections now match real data through that
predicate: release/album data landed in #820 (migration 033), parser/manual
genre flags in #825 (migration 036), and full-store album/genre/tag filtering
in #834. Existing tags are stored per file (`project_file_tag`). The
[Releases follow-up plan](docs/review/phase8-grouping-release-rules/follow-up-plan.md)
maps the remaining client wiring and acceptance checks to that contract.

The requirement applies in each phase that touches the Board:

- **Phase 5 (Kanban and combined filter model):** extend the Board filter
  model so album/release, genre, tags, and existing Board filters compose with
  AND semantics across categories; define combined-filter behavior and
  filtered lane counts now. Album/release and genre data have since landed in
  the Phase 9 backend work (#820, #825, #834), and backend filtered counts
  cover matching projects beyond the bounded card snapshot. The Board genre
  control and the Library album/genre controls remain unavailable placeholders
  pending client wiring; releases step 8 slice 2 (PR #841) has not merged to
  `origin/main`.
- **Phase 6 (workspace and polish):** review Board filter controls in the
  responsive, keyboard, and accessibility states alongside the existing Board
  toolbar and visual review; keep English-only copy and no-match/empty/bounded
  states distinct.
- **Phase 9 (formerly Phase 8; releases views):** backend album/release,
  genre, and tag filtering over flags/tags — combined and full-store — landed
  in #834 on the #820/#825 data model, with filtered lane counts. The Board
  album filter is wired in the client (#833). Still pending: the Board genre
  filter, the Library album/genre filters, and releases step 8 slice 2
  (PR #841, not merged). Album flags create/maintain release membership; one
  or more genre flags/tags allocate genres to the project; neither requires a
  separate grouping ceremony.

Filter behavior and copy (English only):

- **Album/release filter:** show only projects flagged to the selected
  album/release; default option "All albums".
- **Genre filter:** show only projects carrying the selected genre; genre
  comes from the `.flp` Genre field (event `0xCE` / 206) when present, never
  guessed from filename or BPM, or from the manual dropdown when the file has
  no genre; default option "All genres".
- **Tag filter:** show only projects carrying the selected tag(s), extending
  the current tag filter.
- **Combined filters:** album/release, genre, tags, and existing filters
  (search, file status, stage, favorites) all compose with AND across
  categories; multi-value semantics within a category (album, genre, tags) is
  user-selectable AND (all of these) vs OR (any of these), default AND.
- **Filter persistence:** Board filters persist across in-app navigation
  within a session and reset on app close/restart.
- **Lane counts with a filter active:** each lane count and the results
  summary count only matching projects (for example "3 matches"); the
  unfiltered total stays distinct (for example "3 matches" and "148 projects
  on the board" separated by a middle dot, `U+00B7`, not an ASCII hyphen); a
  lane with no matches says "No matches here"; the overall empty state says
  "No matching projects" with "Clear filters"; clearing filters restores
  unfiltered lane totals. The bounded-read scope warning stays explicit
  wherever a filtered count covers only listed cards.

Owner decisions P8-D1 through P8-D17 and the release completion sub-items,
including cover storage/copy rules, genre source, M:N album membership, album
flag ordering, filter persistence, user-selectable AND/OR semantics, one
Archived status, and one-click Board editing, are recorded in the
[Phase 8 prep document](docs/review/phase8-grouping-release-rules/README.md)
(now Phase 9 after the 2026-12-16 renumber; directory name unchanged). Owner
decisions of 2026-12-16 are recorded in
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

### Board interaction requirement (owner decision, 15 December 2026)

Editing a project on the Board must take ONE click, not two: there is no
expand-then-edit flow, and the edit action is directly accessible on the card.
The Phase 5 and Phase 6 Board, visual, and accessibility work must preserve
this one-click edit action. The full rule is recorded in the
[Phase 8 prep document](docs/review/phase8-grouping-release-rules/README.md)
(now Phase 9; directory name unchanged)
section 5.4.

## Later phase issue outlines

Keep these as outlines until the preceding design is informed by real usage.

- **Phase 6:** project-detail information hierarchy/wireframes; responsive
  states, including responsive/accessibility review of the Board filter
  controls (Phase 5 Board filter requirement); artwork;
  metadata/versions/dependencies/tasks/timeline sections; safe
  open-in-FL/open-folder commands; accessibility/visual review.
- **Phase 7 (new performance phase, owner decision 2026-12-16 RM-3):**
  quiet-host latency/memory validation against accepted targets;
  characterization only, no certification claims.
- **Phase 8 (formerly Phase 7):** landed slices — export enumeration (#510);
  matcher (#515); confirmation/override (#522); safe local media protocol
  (#527); player controls/accessibility (#530); unavailable-file recovery
  (#531).
- **Phase 9 (formerly Phase 8):** landed backend — release model with ordered
  M:N membership and derived completion (#820, migration 033; examples
  verified in #822), track-version persistence (#823, migration 034), release
  scopes/undo-removal/per-release audio reads (#824, migration 035), FLP genre
  to project flags with manual genres (#825, migration 036), bounded liner
  notes (#837, migration 037), owned covers (#838, migration 038), and
  full-store filtering (#834); landed client — Blueprint releases/Board/album
  views (#833) and step 8 slice 1 liner notes + track genres (#840). Pending:
  step 8 slice 2 (PR #841, not merged), the Board genre and Library
  album/genre client controls, and native owned-cover client wiring (see the
  Phase 5 Board filter requirement and the
  [Phase 8 prep document](docs/review/phase8-grouping-release-rules/README.md)).
- **Phase 10 (formerly Phase 9):** metric definitions first; lifecycle/activity/plugin/work-time
  queries; dashboard/analytics views; large-library performance validation.
- **Phase 11 (formerly Phase 10):** Windows FL process/window signal spike; session state machine;
  idle/concurrency handling; manual adjustment; audit/accuracy study.
- **Phase 12 (formerly Phase 11):** sync protocol conformance suite; encryption ADR; desktop OAuth;
  Drive adapter; outbox/replay; conflict UI; compaction/recovery; security review.
- **Phase 13 (formerly Phase 12):** PWA build/deploy shell; IndexedDB repositories/migrations;
  browser OAuth; foreground sync; responsive touch navigation; offline/update
  UX; artwork/preview policy; real-iPhone qualification.
- **Phase 14 (formerly Phase 13):** one evaluated epic per advanced feature. Safe rename requires its
  own filesystem/reference research and threat review.

## Cross-cutting issue rules

- UI issues define user goal, information hierarchy, low-fidelity layout, and
  populated/loading/empty/error/offline states before implementation.
- Data-changing issues state migration, backup, sync, and tombstone impact.
- Scanner/parser issues state non-destructive guarantees and fixture privacy.
- Platform issues state Windows behavior and macOS portability implications.
- Every feature has test tasks inside the issue; avoid a late “add all tests” PR.
- Documentation/ADR updates ship with the decision or behavior they describe.
- Follow-up issues are created for known limitations; they do not authorize
  silently pulling later-phase work into the current PR.

## Phase 0 acceptance checklist

- [x] Product owner answers the five review questions in
      [docs/PHASE_0_REVIEW.md](docs/PHASE_0_REVIEW.md#review-questions).
- [x] ADR statuses are accepted or amended.
- [x] Product/distribution license direction is recorded; PyFLP remains blocked
      until GPL compatibility is resolved.
      (Owner decision 2026-12-16 RM-6 supersedes the GPL-compatibility
      framing: PyFLP and pyflp-community are test-time oracles only and never
      ship in installers; the product license is PolyForm Noncommercial 1.0.0,
      source-available not OSI open source; P0-C legal review is pending
      before any public binary or installer.)
- [x] Phase 1 issue list is approved.
- [x] Phase 1 epic #10 and issues #11–#18 were created after final acceptance.
- [x] The owner accepts the documented GitHub Free manual-governance exception
      because private-repository protection is unavailable and GitHub Pro was
      declined. (Condition superseded on 2026-09-07: the repository became public
      and enforced branch protection was enabled on `main`; see
      [DEVELOPMENT.md](DEVELOPMENT.md#enforced-branch-protection). This historical
      acceptance is not rewritten.)
- [x] No application feature implementation has entered Phase 0.
- [x] Phase 0 PRs were accepted and merged in order #6 → #7 → #8 → #9.

After this checklist is accepted, start only the first Phase 1 issue/branch.
