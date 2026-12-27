# Open questions needing owner decisions

Date: 2026-12-15. Baseline: `origin/main` at `fdc44fd`. PR line citations
were checked against PR #513 head `465af22a`; PR #518 is merged (merge SHA
`6c9e4186`) and its record lives at
[streaming-album-cover-standards.md](phase8-grouping-release-rules/streaming-album-cover-standards.md).
Scope: review
of the Fruitboard application, docs, schema, and merged review packets through
2026-12-15, including the Phase 8 decisions, the Kanban filter plan in open
PR #513, the streaming album-cover research record in merged PR #518 (merge
SHA `6c9e4186`,
[streaming-album-cover-standards.md](phase8-grouping-release-rules/streaming-album-cover-standards.md)),
the
merged visual unification guide (#511), the accepted Phase 7 media threat
model, and the current design, accessibility, parser, and qualification
documents.

This document does not decide anything. Each question names what exists
today, what the docs say, what remains ambiguous, and an optional
recommendation only where the answer seems obvious. Recommendations are
marked "Recommendation (not a decision)".

## Already settled - not asked again

The following are treated as settled context and are not re-asked here:

- **P8-D1 through P8-D17 (2026-12-15):** album/genre allocation is a
  project tag/flag on the G1 logical project spine; manual merge/unmerge
  only; merge keeps the most current version's Board state; forward split
  is duplicate/branch and split means unmerge only; same-song versions in
  an album merge into one track, branches enter as versions, the album
  version is switchable; project archive is whole-project and reflects on
  album tracks; availability lists all found versions with the user picking
  master/current and final, never the app; zero-track albums are not ready;
  completion is derived on read; only Finalized counts as ready and custom
  stages cannot become terminal; release cover and notes are release-scoped
  and cross-linked from Project Detail; genre comes from the `.flp` Genre
  field (event 206) when present and never guessed, otherwise manual
  dropdown; a project may belong to several albums/releases (M:N, no
  primary); setting an album flag adds the project at the END and clearing
  removes it; Board filters persist in-session and reset on app restart;
  multi-value filter semantics within a category are user-selectable AND/OR
  (default AND) with AND across categories; merge keeps previous Board
  state in reversible history; unmerge restores exact pre-merge state; a
  merged track keeps the album version's rank; archiving an album does not
  cascade to projects; whether a track needs confirmed audio is the USER's
  decision, not a hard rule, readiness is independent of audio by default,
  "Has audio" is shown separately, and the scope of that choice (per release
  versus global) remains an open implementation detail (P8-D7;
  `docs/review/phase8-grouping-release-rules/README.md:579-583,1257-1259` at
  PR #513 head `465af22a`); an all-archived album is not ready; Cancelled
  and Archived are ONE status (Archived), with no separate Cancelled stage;
  the album cover is copied into the app and must match the streaming
  standard exactly; cover removal is a remove button, replacement is by
  picking a new image, and the cover is included in backup; Board edit takes
  ONE click, not two.
- **Kanban filter plan and completion rule (open PR #513 head `465af22a`,
  `docs/review/phase8-grouping-release-rules/README.md:566-594,603,1261-1270`):**
  Track ready iff the workflow stage is terminal, source is available, and
  membership is not archived; the worked example at line 603 gives a
  Finalized track with missing source as Not ready with reason "Source
  missing". A future user-selected current-file readiness refinement is
  implementation follow-up, not a new owner decision. Flag/tag table shape
  (shared versus separate typed tables), normalization, case, deletion, and
  orphan cleanup are assigned as implementation work at lines 1265-1266;
  native filter query/pagination and the Board filter session-state
  mechanism are also implementation work in lines 1261-1270. G-R6
  (`README.md:385-388`) keeps `export_association` keyed to
  `project_file_id`; grouping and splitting never rewrite, copy, or delete
  confirmed/rejected decisions or their provenance, and decisions travel with
  their file when it moves between projects.
- **Streaming release-cover research record (merged PR #518 merge SHA `6c9e4186`,
  [streaming-album-cover-standards.md](phase8-grouping-release-rules/streaming-album-cover-standards.md)):**
  the normative release-cover validation profile in section 6.1 (`:125-141`)
  requires exactly 3000 x 3000 pixels, JPEG with `.jpg` extension, RGB/sRGB
  8-bit (24 bits per pixel, no alpha), no embedded ICC profile or orientation
  metadata, no upscaling, and fewer than 10,000,000 bytes; section 7
  (`:192-240`) rejects non-conforming images non-destructively with specific
  failed-rule guidance instead of silent resizing, cropping, or conversion.
  Section 6.3 (`:169-190`) and section 9 (`:255-296`) cover the 3000-vs-4000
  conflict, unverified values, and the optional Apple-first 4000 export
  decision; the opt-in fix/conversion flow remains a follow-up below.
- **Merged visual unification guide (#511,
  `docs/review/visual-unification-guide/README.md`):** at 48rem and above
  use four full rectangular tabs; below 48rem use bottom navigation (the
  current max-width 48rem CSS mismatch is implementation/test work). Terminal
  and no-successor Board cards use one full-width `open project` action
  (`:225`). Library rows keep inline Details as a sibling of the single
  `open project` link, use no future-section placeholder copy, and leave the
  `ProjectsView` harness unrouted and not treated as Detail evidence
  (`:203-204,216`). Project Detail shows the selected filename and permitted
  root-relative path (`:211,214`); renderer payloads stay free of absolute
  paths per the project-detail design
  (`docs/review/project-detail-design/README.md:499,541`) and
  `DATA_MODEL.md:508`. One shared custom icon set uses a 24x24 grid with
  normally 2px round caps/joins, superseding and retiring the 16x16 1.5px
  square-cap sets and Lucide (`:244-264`). App-authored English copy is
  lowercase with stated proper-name and technical exceptions (`:116-120`;
  design reference `:162`).
- **Phase 7 accepted threat model (2026-12-15, A1-A8):** read-only
  discovery, explicit association, and local playback of WAV PCM, MP3, and
  FLAC exports; playback state is ephemeral; replaced files require renewed
  confirmation; external actions and audio writing are excluded; numeric
  limits and protocol compatibility require documented validation before
  acceptance.
- **Earlier accepted decisions:** Rust read-only parser direction and
  generic-walker/fail-soft direction; local NTFS as the supported scanner
  scope; public open-source intent (exact license still open); no
  telemetry/crash reporting by default; local-first desktop without login.

## Summary

| Area                                    | Questions | Most important question                                                                                                                                                                   |
| --------------------------------------- | --------: | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Roadmap, phase gates and release        |        10 | What is the formal phase status and next accepted milestone now that Phase 5/6/7 slices and Phase 8 decisions exist ahead of an accepted Phase 3 exit and before Phase 4 identity exists? |
| Board and workflow                      |         6 | Where should archived projects appear on the Board and in Library counts, and how should Archived relate to the existing abandoned/deprecated disposition?                                |
| Library, Project Detail and workspace   |        10 | What should Project Detail's route and "Versions" mean once a logical project can contain several FLP versions, and what happens to existing file-based links?                            |
| Releases, albums and genre/tags         |        10 | Where are the already-decided user selections (master/current, final, album version) stored durably, and how does merge read the current pointer without guessing?                        |
| Audio exports, playback and media       |         8 | How does the user grant audio-content read authority per root, and what exact codec and resource limits govern playback?                                                                  |
| Backup, restore and data lifecycle      |         5 | What user-facing backup and restore workflow should exist, and how is a restored database adopted without overwriting the live one?                                                       |
| Parser, FLP versions and dependencies   |         6 | What qualification gate turns unverified-era partial parsing from an experimental environment flag into default stored and displayed behavior?                                            |
| Sync and PWA                            |         5 | Do you choose provider encryption or optional client-side end-to-end encryption for Phase 11, and exactly which categories and new release fields sync?                                   |
| Design, visual system and accessibility |        18 | Which fonts will be licensed and bundled, do you approve the proposed Project and Plugins navigation mapping, and what permanent filename/location should the design reference use?       |
| Privacy and diagnostics                 |         1 | Should telemetry, crash reporting, and a redacted diagnostic export stay absent, or is an opt-in support path wanted later?                                                               |
| **Total**                               |    **79** |                                                                                                                                                                                           |

## 1. Roadmap, phase gates and release

### RM-1. What is the formal phase status and next accepted milestone?

**Owner decision 2026-12-16: DECIDED.** Closed vocabulary approved: not started, in progress, working-ahead, blocked, accepted, complete; maintenance rule approved. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** What do you consider the accepted status of Phases 4 through 8
today, and which milestone do you want accepted next?

**Context:** `ROADMAP.md` still lists Phase 3 as active and Phases 4-8 as
outlines, with each phase stopping for explicit owner acceptance. Yet merged
work already includes most Phase 5 items, Phase 6 Project Detail, the
accepted Phase 7 threat model plus export enumeration, and the Phase 8
product decisions, while the Phase 4 logical project spine and Phase 3 exit
remain incomplete. No recorded acceptance exists for the Phase 5, 6, 7, or
8 gates behind the Phase 8 decision record.

**Gap:** The working agreement and the live repository disagree about where
the project actually stands.

**Recommendation (not a decision):** Record one dated gate-status note that
states what is accepted, what is working-ahead, and which checkpoint comes
next before starting another phase-sized slice.

### RM-2. Do you accept the proposed Phase 3 exit scope and deferrals?

**Owner decision 2026-12-16: DECIDED.** Exit scope is not three exact builds (24.1.0.4225, 25.1.3.4922, 26.1.0.5530 are verified fixtures only); parser stays generic with fail-soft; listed items are backlog slices, one field at a time. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want to accept the bounded local Library scope as the
Phase 3 exit, and explicitly defer broader compatibility, sample resolution,
and richer field work to named follow-ups?

**Context:** The 2026-11-22 checkpoint proposed keeping the opt-in local
Windows Library for exact builds 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530
and deferring additional era support, broader sample resolution, richer
arrangements/duration, MIDI, automation targets/curves, and mixer effects.
It also states the owner must approve or revise each deferral; no exit
acceptance has been recorded (`docs/review/phase3-checkpoint-20261122/README.md`,
`docs/review/flp-intelligence-readiness/README.md`).

**Gap:** Without an exit decision, G3/G5/G6 remain undefined blockers for
later phases.

### RM-3. Do you accept or revise the proposed Phase 3 performance budgets?

**Owner decision 2026-12-16: DECIDED.** Budgets are targets for future validation, not certification; measurements are characterization only; new performance phase after Phase 6 before current Phase 7; old Phases 7-13 renumber to 8-14. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Which of the proposed native and whole-app latency/memory
targets do you accept as future-validation expectations, and do you want
the outstanding quiet-host runs repeated first?

**Context:** `docs/review/phase3-qualification-306/budget-proposal.md`
proposes native Explorer 200 ms p95, worker 1,000 ms through 25 MB and
3,000 ms at 64 MiB, supervised parse 2,000 ms, 128 MiB per worker/parser,
installed startup 1,500 ms, Explorer invoke 300 ms, refresh 500 ms, mixer
refresh 100 ms, and whole-app memory candidates of 512/384 MiB steady and
768/512 MiB during analysis. Current measurements are characterization
because the all-process CPU quiet guard failed; the November 22 startup
runs also failed the guard (`docs/review/phase3-qualification-306/README.md`,
`docs/review/development-status-20261121/README.md`). No budget is accepted.

**Recommendation (not a decision):** Treat any approval as targets for
future validation, not as certification of current timings, and record any
unmet cases explicitly.

### RM-4. What happens to the Phase 2 carried gaps and scanner performance target?

**Owner decision 2026-12-16: DECIDED.** Scanner target/F2 criterion (clarified 2026-12-16 12:44/12:45 BRT): the earlier 9,000-11,000 ms range was replaced by an upper-bound-only criterion - pass = warm-scanner p95 <= 11,000 ms, with no lower bound (no floor); re-measured p95 6,719 ms (median 6,268 ms, n=10) and the historical 10,173 ms measurement are inside; gap closed as met. F1 custom-9995 baseline with known ResourceLimit quirk (not fixed now); F3 100k measured with design PR #535 merged; #107 closed 2026-09-15, never a defect; #47/#48 closed 2026-12-16 as NOT_PLANNED. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want the remaining Phase 2 Partial evidence gaps and
the missed scanner performance target left as accepted known gaps, revised,
or closed by further work?

**Context:** Phase 2 was accepted with known gaps on 2026-09-14. P2-08
stays Partial with missing typed `unsupported`/`worker_failed`/stable
`interrupted` installed presentations; warm scanner p95 measured 10,173 ms
against the then-current 10,000 ms target (superseded by the 2026-12-16 RM-4
decision; see the clarification below); F1/F2/F3 remain unresolved and the
100,000-entry memory target is unmeasured; issue #107 has no defect finding
but stays open (`docs/review/phase-2-integration/acceptance-2026-09-14.md`).
The accepted local-NTFS scope decision leaves #47/#48 open as unverified
markers.

**Gap:** It is unclear whether these are closed historical acceptances or
still waiting for a disposition.

**Annotation (2026-12-16 -- record correction; original RM-4 text above retained):**
Issue #107 "Restart-contract follow-up: same-job vs successor recovery after
hard kill (S5 PARTIAL)" is CLOSED as COMPLETED by owner decision on
2026-09-15 (closed_at `2026-09-15T01:46:45Z`). The closing comment records
"Owner-approved contract decision recorded 2026-09-15": successor-recovery is
accepted as the hard-kill contract, same-job requeue after `taskkill /F` is
explicitly not required, and S5 is closed as satisfied by successor
convergence with no defect found. Evidence: PR #106,
`docs/review/phase-2-integration/installed-journey/run-20260909-fixed-validation.md`
Section 5.5 -- same job stayed `interrupted 1/4` after 120 s; successor completed
`1/4` with rows intact. The RM-4 sentence above citing the 2026-09-14
acceptance ("issue #107 ... stays open") is therefore stale for #107 only;
all other RM-4 gaps are unchanged.

**F2 criterion clarification (owner voice, 2026-12-16 12:44/12:45 BRT):** the
earlier 9,000-11,000 ms range was replaced by an upper-bound-only criterion;
pass = warm-scanner p95 <= 11,000 ms, with no lower bound (no floor). Any
warm-scanner p95 value below 9,000 ms is fine; only the 11,000 ms upper bound
applies. Re-measured warm p95 is 6,719 ms (median 6,268 ms, n=10), inside the
criterion; the earlier 10,173 ms result is also inside. F2 is closed as met.

### RM-5. When should the default desktop activate scanning, analysis, and media features?

**Owner decision 2026-12-16: DECIDED.** First run is guided step-by-step setup (folders, paths, scanner); app does not open ready to use; settings saved for later opens. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Owner addendum 2026-12-19 09:37 BRT: DECIDED.** Gui approved the recommendation to enable `analysis-jobs` in the standard/default desktop composition. Media playback remains disabled by default. See [owner-decisions-20261219](owner-decisions-20261219.md).

**Question:** Should the default build remain feature-disabled until a
specific release or qualification gate, and what should first-run onboarding
and consent look like when scanning and parsing are enabled by default?

**Context at question date (2026-12-15):** `apps/desktop/src-tauri/Cargo.toml` has `default = []`;
`scan-console`, `analysis-jobs`, and `media-enumeration` are opt-in
features. `README.md`, `SECURITY.md`, and several review packets state that
production activation is a separate owner decision. At that time, a normal
build reported the scanner and analysis as disabled.

### RM-6. What is the exact product license and PyFLP/GPL distribution path?

**Owner decision 2026-12-16: DECIDED.** PyFLP/pyflp-community are test-time oracles only, never in installers; license is PolyForm Noncommercial 1.0.0 (source-available, not OSI open source; no monetization); P0-C legal review pending before any public binary/installer; LICENSE file itself is PR #538 (merged). See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Which license do you want for Fruitboard, and do you confirm
that PyFLP and pyflp-community remain test-time oracles only and never ship
in installers?

**Context:** `LICENSE_INTENT.md` records public open-source intent but no
selected license and no repository `LICENSE` file. PyFLP is GPL-3.0 and
blocked as a bundled or distributed component; P0-C requires a recorded
choice between a GPL-compatible distribution model and a non-GPL path with
legal review; ADR-002 confirms the independent Rust parser but distribution
gates remain open.

**Recommendation (not a decision):** Record the license and legal-review
path before distributing any public binary or installer.

### RM-7. What is the first public release posture: platforms, signing, updates, and commitments?

**Owner decision 2026-12-16: DECIDED.** First public release Windows-only; no Mac/Linux promises; supported Windows 10 and 11 only; signed installer and SBOM deferred; security response via in-app bug-report channel with no fix-time promise; auto-updates not promised. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Is the first release Windows-only, should macOS or Linux be
planned for later, and what signing, updater, SBOM, supported-Windows, and
security-response commitments do you want to promise?

**Context:** Current evidence is Windows-authoritative; macOS/Linux
portability is unclaimed. The only package is an unsigned development NSIS
smoke build. `DEVELOPMENT.md` and `SECURITY.md` require protected Windows
signing/timestamping, SBOM generation, signature verification, rollback
qualification, SmartScreen review, and signed update metadata for public
distribution; Phase 1 has no automatic updater and says an approved
replacement is installed manually. `SECURITY.md` leaves supported-release
and response commitments as an owner decision.

### RM-8. Should the experimental Drive virtual root stay visible?

**Owner decision 2026-12-16: DECIDED.** Drive folders are a later-phase exploration item, not a current feature; the experimental Preferences add action is not supported; no phase number assigned. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Given that local NTFS is the supported scanner scope and
DriveFS hosts remain unverified, should Preferences keep offering "Add
Google Drive virtual drive (experimental)", hide it, or remove it?

**Context:** `docs/research/non-ntfs-scope-decision-20260915.md` records
local NTFS as the supported scope and excludes mirrored/streamed DriveFS,
FAT32, and cross-volume identity; #47/#48 remain open markers. The
Preferences UI still exposes the experimental virtual-drive add action
(`apps/client/src/app/ScanRootsManager.tsx`). That mode is manual-scan-only,
never marks files missing, is rejected by analysis/sample checks/export
enumeration, and has only one partial streamed-host run; offline
placeholders, mirrored comparison, and disconnect remain untested
(`docs/research/drive-virtual-experimental.md`).

**Recommendation (not a decision):** Keep local NTFS as the only supported
scope; either hide the experimental option or keep it clearly labeled as
manual-only and non-authoritative for missing detection until the host
matrix passes.

### RM-9. Should `flp-parser-portable` become a required branch-protection check?

**Owner decision 2026-12-16: DECIDED.** Yes; `flp-parser-portable` is a required check on `main` (implemented 2026-12-16); recorded where required checks are documented. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want to promote the additional `flp-parser-portable`
CI job to a required check, and do you want to revisit the cost of running
the full Windows packaging smoke on every pull request?

**Context:** Branch protection requires ten checks; `flp-parser-portable`
runs on every pull request as an additional always-present job but is
deliberately not required. `DEVELOPMENT.md` says promoting it is an owner
decision after the current open pull-request wave merges because a new
required context blocks every older PR head. The docs also record that
`windows-packaging-smoke` triggers on every PR as an accepted current cost
that is revisited only by explicit owner decision.

### RM-10. Do you accept the shipped Phase 5 slices with their documented v1 limits?

**Owner decision 2026-12-16: DECIDED in part.** Phase 5 slices are NOT accepted as-is; notes improvements pulled into scope now (rich formatting, full-text search, revision/version history, journal-entry delete); Phase 5 acceptance held until notes work lands (plan PR #539 merged as 35ce6c05); NQ-1..NQ-13 remain owner decisions, not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you accept the shipped project note, journal, tasks,
activity timeline, quick fields, and drag-and-drop slices as-is with their v1
limits, or do you want any deferred capability pulled into scope now?

**Context:** The Phase 5 review notes still say "awaiting owner review" or
"ready for review". Their documented limits include: note/journal/tasks
keyed by `project_file_id` until the logical project spine; plain-text v1
only; no rich-note sections, FTS, or revision/conflict behavior; no journal
delete; no task category or revision history; activity timeline per file
with no global feed or work sessions; pointer drag only with touch deferred.
Accepting these does not decide the separate open questions in this document
about editing placement, journal deletion, global activity, or touch drag.

## 2. Board and workflow

### BW-1a. Where should archived projects appear on the Board?

**Owner decision 2026-12-16: DECIDED.** Archived projects disappear from default active Board lanes; separate Archive view; reversible flag; explicit Archived filter/view. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** When a project is archived, should it disappear from normal
Board lanes, move to a separate Archive view, or stay visible with an
Archived label and only be excluded from active Board counts?

**Context:** P8-D6 settled that archiving a project archives the whole
project and reflects on album tracks, but no archive column, command, or UI
exists yet. `project_board_state` has no archive state; Board reads all
committed locations; `disposition` currently offers only `normal`,
`abandoned`, and `deprecated`. Archived is also distinct from missing and
deleted in `DATA_MODEL.md`. No doc defines default Board visibility or
reversibility.

**Recommendation (not a decision):** Make Archived a reversible project
flag independent of file presence; hide archived projects from default
active Board lanes and offer an explicit Archived filter or view.

### BW-1b. Where should archived projects appear in Library?

**Owner decision 2026-12-16: DECIDED.** Library follows the Board: archived disappear from default active results; separate Archive view; counts separate from active totals. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** When a project is archived, should it disappear from normal
Library results, move to a separate Archive view, or stay visible with an
Archived label and only be excluded from active Library counts?

**Context:** P8-D6 settled whole-project archive and its reflection on album
tracks, but no archive column, command, or UI exists yet. Library is
root-scoped and paged by cursor, and no archive filter or separate Archive
view is defined. Archived is distinct from missing and deleted in
`DATA_MODEL.md`, and no doc defines default Library visibility.

**Recommendation (not a decision):** Hide archived projects from default
active Library results and offer an explicit Archived filter or view that
keeps their counts separate from active totals.

### BW-2. How does Archived relate to the existing abandoned/deprecated disposition?

**Owner decision 2026-12-16: DECIDED.** Quick-field dispositions stay as-is; normal/abandoned/deprecated are separate creative states, distinct from Archived; Archived remains the single cancelled-like status. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Since Cancelled and Archived are now one status, do you want
to keep the quick-field `abandoned` and `deprecated` dispositions as
separate creative states, or should they be removed, renamed, or folded
into Archived?

**Context:** Migration 017 and the Board quick fields ship
`disposition = normal | abandoned | deprecated`; `"done"` is rejected.
`DATA_MODEL.md` models archive as a separate `archived_at_ms` concept
distinct from disposition, while the owner decision says Cancelled and
Archived are ONE status (Archived) with no separate Cancelled stage. The
overlap between those two controls is undefined.

### BW-3. What happens if the built-in Finalized stage is deleted or replaced?

**Owner decision 2026-12-16: DECIDED.** Built-in Finalized stage protected from deletion; rename allowed; only Finalized counts as ready; custom stages cannot become terminal. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Superseding note (Gui, 2026-12-16):** The question, context, and
recommendation below are retained as historical wording. They are superseded
by the decision above: the built-in Finalized stage is protected from deletion
but may be renamed; only Finalized counts as ready, and custom stages cannot
become terminal. The deletion guard is tracked in #800.

**Question:** Should the built-in Finalized stage be protected from deletion
(rename allowed), or should deleting it deliberately make release readiness
impossible until a terminal stage is restored?

**Context:** Only Finalized counts as ready and custom stages cannot become
terminal. Storage currently allows deleting any stage with a replacement, or
deleting an unreferenced stage, including the seeded terminal `ws_finished`
stage if it has no references (`crates/storage-sqlite/src/board.rs`). If
the terminal stage disappears, no stage carries readiness semantics and the
release-readiness rule has nothing to match. The docs do not define that
state.

**Recommendation (not a decision):** Protect the built-in Finalized stage
from deletion so a terminal/ready stage always exists, while keeping rename
and reorder allowed.

### BW-4. How should a user browse beyond the 100-card lane cap?

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here; do not mark decided. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** When a lane has more than 100 projects, should the Board keep
the 100-card snapshot and rely on filters for everything beyond it, or add
pagination, "show more", or another way to browse the remaining cards?

**Context:** A single Board read returns at most 100 cards per lane plus
exact totals and a `truncated` marker; cards beyond that cap are not in the
client snapshot. The Kanban filter plan requires filtered counts to cover
all matching projects beyond the bounded snapshot once album/genre/tag
filters ship, and says the exact query/pagination contract is implementation
work (`docs/review/phase8-grouping-release-rules/README.md:1267-1268`, open
PR #513 head `465af22a`). Unfiltered browsing of card 101+ is still
undefined.

**Recommendation (not a decision):** Keep bounded reads for performance,
but define an explicit way to reach projects beyond the cap (filtered native
reads plus paging or "show more") rather than leaving them silent.

### BW-5. Is touch drag-and-drop required, or are Advance and the stage selector enough?

**Owner decision 2026-12-16: DECIDED in part; remainder DEFERRED to Astra.** Decided: desktop gets pointer drag plus touch drag; phone/narrow is touch-only; movable unit is a card. Rest of touch interaction deferred. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** On narrow or touch layouts, should cards also be draggable by
touch, or is the existing keyboard-accessible Advance button and
move-anywhere selector sufficient?

**Context:** Board pointer drag uses HTML5 drag-and-drop only; the drag
review note lists touch drag as deferred and the Advance/selector path as
the narrow-layout path (`docs/review/board-drag-drop/README.md`). The Board
visual proposal requires 48 px touch targets but does not require touch
dragging.

**Recommendation (not a decision):** Keep pointer drag on desktop and rely
on the native selector/Advance button on touch unless real phone/tablet
usage shows a need for touch drag.

## 3. Library, Project Detail and workspace

### LP-1. What should Project Detail's route and "Versions" mean after logical grouping?

**Owner decision 2026-12-16: DECIDED.** Route addresses the stable logical project; selected version/location is explicit state; versions and locations/aliases are distinct; old file-based links redirect to matching project/location. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Once a logical project can contain several FLP versions and
locations, should `/project/:projectId` address the logical song, and should
"Versions" list FLP versions separately from file locations/aliases?

**Context:** The route is `/project/:projectId` but receives a
`projectFileId` and an optional `?location=` query; Project Detail's
"Versions" section currently lists all `file_location` rows of one
`project_file` (marked "Alternate location"), not separate song versions
(`apps/client/src/app/router.tsx`,
`apps/client/src/project-detail/ProjectDetailPage.tsx`). The project-detail
design left open whether routes are per logical project or per location
(`docs/review/project-detail-design/README.md`). No old-link redirect or
version/location naming is defined for the G1 spine.

**Recommendation (not a decision):** Make the route address the stable
logical project, keep the selected version/location as explicit state, and
present "versions" and "locations/aliases" as distinct concepts. Keep old
file-based links redirecting to the matching project/location.

### LP-3. Where should note, journal, and task editing live?

**Owner decision 2026-12-16: DECIDED.** Project Detail is the main place to edit note, journal, and tasks; Board is only a quick shortcut. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should Project Detail become the main place to edit the
project note, journal entries, and tasks, while the Board keeps quick
access, or should each surface own a different kind of editing?

**Context:** Board cards currently contain inline editors for project note,
journal entries with revisions, and the ordered task checklist. Project
Detail shows the note read-only, hosts the full task checklist, and merges
journal excerpts and activity in its Timeline section, but does not edit
the note or journal there (`apps/client/src/board/BoardPage.tsx`,
`apps/client/src/project-detail/ProjectDetailPage.tsx`). The detail design
explicitly left open whether journal is a separate section, whether the
note is edited in place or linked out, and how much task editing belongs
in Project Detail.

### LP-4. Should there be a global activity feed or Library timeline entry?

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. Per-project timeline stays. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want a global activity/journal feed in Library or Home,
or should timeline history stay per-project only?

**Context:** The activity timeline is currently available per project on
Board cards and in Project Detail; there is no global feed or Library entry
point. The activity review lists a global feed as a deferred follow-up
(`docs/review/activity-timeline/README.md`), and the project-detail design
mentions a timeline only inside one project.

### LP-5. Should journal entries be deletable or only editable with history?

**Owner decision 2026-12-16: DECIDED.** Journal entries can be deleted; revision history kept for the user, who can also delete from history. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should users be able to delete a journal entry, or should
entries remain editable-only with immutable revision history?

**Context:** Journal entries can be created and edited; every edit preserves
a revision; the storage API has no delete command and deleting the
underlying file row cascades entries (`crates/storage-sqlite/src/journal.rs`,
`docs/review/journal/README.md`). The journal review lists entry deletion,
FTS, and base-revision conflict detection as deferred. A delete/restore
policy has product consequences for audit history.

### LP-6. Should Library ever show all roots together or stay root-scoped?

**Owner decision 2026-12-16: DECIDED.** Library root-scoped by default (one scan root at a time); explicit multi-root view only if cross-root browsing becomes a real need. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want Library to keep showing one scan root at a time,
or should there be an all-roots view and global search/sort across roots?

**Context:** Native Library pages are root-scoped and keyed by root cursor;
the UI has a root selector and search/presence/sort within the selected root.
The Phase 2 contract deliberately keeps one root per query so roots are
never mixed. No all-roots library view exists.

**Recommendation (not a decision):** Keep root-scoped Library reads as the
default for isolation and bounded pagination; add an explicit multi-root
view only if cross-root browsing becomes a real need.

### LP-7a. Should project artwork be copied into the app or reference a local file?

**Owner decision 2026-12-16: DECIDED.** Project artwork is COPIED into the app (owned copy), not a local-file reference. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** For project artwork (separate from album covers), should
Fruitboard copy the chosen image into app data, reference the original local
file, or support both?

**Context:** `docs/review/project-artwork-design/README.md` proposes
user-assigned local images only and explicitly leaves open
reference-versus-copy storage, thumbnail derivation/caching, and the storage
design; album covers are already decided to be copied into the app. Current
parser resources extract no image data.

**Recommendation (not a decision):** Use the same owned-copy model as album
covers for consistency and resilience to moved local files.

### LP-7b. Should embedded FLP artwork become a future project-artwork source?

**Owner decision 2026-12-16: DECIDED.** Embedded FLP artwork stays behind a separate bounded parser spike; no current-scope promise; artwork remains user-assigned local images for now. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want to pursue embedded FLP artwork as a future source,
or keep project artwork limited to user-assigned local images?

**Context:** `docs/review/project-artwork-design/README.md` treats embedded
FLP images as unverified and deferred behind a parser spike. The current
parser resources extract no image data, and no qualified embedded-artwork
fixture or data contract exists.

**Recommendation (not a decision):** Keep embedded FLP artwork behind a
separate bounded parser spike and make no current-scope promise.

### LP-8. What limits and management UX apply to project artwork?

**Owner decision 2026-12-16: DECIDED in part; two follow-ups stay OPEN.** One shared image-asset policy for project artwork and release covers (FC-1..FC-9 per merged #518); Library rows display-only; thumbnail/cache behavior and removal-confirmation wording NOT decided, left open. RL-9a reconciles the FC stance: validation is advisory guidance, not a block. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Which image formats, pixel/size limits, decode rules,
thumbnail/cache behavior, removal confirmation, and Library-row artwork
shortcut do you want for project artwork?

**Context:** The release-cover standards research is DONE via merged PR #518
(merge SHA `6c9e4186`,
[streaming-album-cover-standards.md](phase8-grouping-release-rules/streaming-album-cover-standards.md)).
The FC profile requires exactly 3000x3000 pixels, 1:1 square, JPEG with
`.jpg` extension only, RGB/sRGB 24bpp with no alpha, no embedded ICC or
orientation metadata, fewer than 10,000,000 bytes, 300 DPI SHOULD; if DPI
metadata is present it MUST be at least 72, no upscaling, and a human
content checklist, with
non-conforming images rejected non-destructively. The artwork design
specifies frames, placeholders, loading and error states, accessibility
labels, and no-upscaling. `SECURITY.md` allows JPEG/PNG/WebP only after
content sniffing and requires pixel/decompression limits and no SVG/HTML
display; the shared FC profile is stricter than that baseline for stored
artwork.

**Owner decision (2026-12-16):** Project artwork follows the SAME policy as
the release cover (one shared image-asset policy for project artwork and
release covers, the FC-1..FC-9 profile from merged PR #518). Library rows
show project artwork DISPLAY-ONLY, with no quick-assign shortcut unless a
quick assign action is proven useful later. Thumbnail/cache behavior and
removal confirmation wording were not separately decided and remain
design-doc follow-ups; no values are invented here.

**Recommendation (not a decision):** None beyond the decided policy and
display-only Library rows above; resolve thumbnail/cache behavior and
removal confirmation wording in the design doc. See RL-9a and RL-9b for
optional release-cover follow-ups.

### LP-9. Are the timeline and journal read bounds accepted as v1 limits?

**Owner decision 2026-12-16: DECIDED.** 50 timeline entries per page and 500-row journal read bound stay as accepted v1 limits; revisit only on paging friction. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Are 50 timeline entries per page and a 500-row journal read
bound the right v1 limits, or should Project Detail use the Board's
100-per-section convention or a different page size?

**Context:** The activity timeline page ceiling is 50 with an exact total
and keyset cursor; the journal list is bounded at 500 rows with exact total;
the Board uses 100 cards per lane. The project-detail design left this open
as "same 100-per-section convention as the Board bounded read, or a smaller
initial page for dated history?" (`docs/review/activity-timeline/README.md`,
`docs/review/journal/README.md`,
`docs/review/project-detail-design/README.md`).

**Recommendation (not a decision):** Keep 50 per timeline page and the
500-row journal read as accepted v1 limits; both are bounded and show
exact totals. Revisit only if usage shows paging friction.

### LP-10. Should the design-reference "full path" wording be clarified as the permitted root-relative path?

**Owner decision 2026-12-16: DECIDED.** Yes: wording fix to "full distinguishing root-relative path" so it cannot read as an absolute path. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you confirm that the design-reference instruction to show
"the full path" means the full distinguishing root-relative path, and
should that wording be clarified in the reference document?

**Context:** The visual unification guide (`:211,214`) settles that Project
Detail shows the selected filename and permitted root-relative path. The
no-absolute-path payload rule lives in the project-detail design
(`docs/review/project-detail-design/README.md:499,541`) and
`DATA_MODEL.md:508`. The design system reference section 8.1 still says to
show "the full path in 12.5 px mono" under a project title, which reads as
ambiguous. Current Detail shows the filename and selected current file
without any folder path
(`apps/client/src/project-detail/ProjectDetailPage.tsx`). Absolute paths are
device-local in `DATA_MODEL.md` and excluded from sync/logs.

**Recommendation (not a decision):** Keep the merged guide's root-relative
policy and update the design-reference wording to "full distinguishing
root-relative path" so it cannot be read as requesting an absolute path.

## 4. Releases, albums and genre/tags

### RL-1. Where do albums/releases live in navigation and what are the first release views?

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should releases/albums get their own main destination, live as
a Library subview, or appear only through Board filters and Project Detail
cross-links?

**Context:** The roadmap says Phase 8 includes "releases views" and
"albums/EPs/collections", but no release schema, route, or navigation item
exists. The unified design guide proposes four main tabs (Library, Project,
Board, Plugins) and does not mention Releases. The Kanban filter plan places
album/genre/tag filters on the Board and says releases views ship in
Phase 8. Where albums are created, edited, ordered, and inspected is
undefined.

### RL-2a. Which release metadata fields should ship in the first slice?

**Owner decision 2026-12-16: DECIDED.** First slice is title plus kind only (album/ep/soundtrack/collection); description, target/actual date, and other metadata deferred. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Which release metadata fields do you want in the first slice:
title, kind (`album`, `ep`, `soundtrack`, `collection`), description,
target release date, and actual release date?

**Context:** `DATA_MODEL.md` proposes `release` fields title, kind
`album|ep|soundtrack|collection`, description, notes, target/actual release
dates, and optional `release_track` display track number. The roadmap
mentions artwork/notes and ordered track editing, but no required field list
is defined. Release-scoped notes and cover ownership are already settled by
P8-D12; notes format is RL-2b and track numbering is RL-2c.

**Recommendation (not a decision):** Start with title and kind, and defer
description, target date, actual date, and other optional metadata until a
real need appears.

### RL-2b. What notes format and length bound should release notes use?

**Owner decision 2026-12-16: DECIDED in part; exact bound stays OPEN.** Release notes are plain text with a stated length bound for v1; rich text deferred; the bound value itself is not decided. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should release notes be plain text with a stated length bound,
or use richer text?

**Context:** P8-D12 settled that release notes are release-scoped and
separate from project artwork, but no format or storage limit is defined.
`DATA_MODEL.md` lists a release `notes` field and the roadmap mentions
notes; existing project notes are plain-text v1.

**Recommendation (not a decision):** Use plain text with a stated length
bound for v1, matching the project-note baseline, and defer rich text.

### RL-2c. Should release track numbers be automatic from order or manually editable?

**Owner decision 2026-12-16: DECIDED.** Automatic 1..N numbering from order for v1; optional manual display number only if needed; stable rank controls order. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should track numbers be automatic `1..N` from the ordered
track list, manually editable, or automatic with an optional manual display
number?

**Context:** `DATA_MODEL.md` proposes an optional `release_track` display
track number. The roadmap requires ordered track editing that survives
restart, backup, and restore; P8-D15 settles that setting an album flag adds
the project at the END of the track list (next rank/track number) and the
user reorders afterwards. No display-number rule is defined.

**Recommendation (not a decision):** Display automatic `1..N` from order
for v1; keep an optional manual display number only if real releases need
it. The underlying stable rank still controls order.

### RL-4. How should an archived album behave in lists, filters, and unarchive?

**Owner decision 2026-12-16: DECIDED.** Archived album follows BW-1a/BW-1b: disappears from active release views and Board album filter, goes to Archive, is unarchivable, excluded from active readiness totals; inside Archive it may show readiness normally. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** When an album is archived (without cascading to its projects),
should it disappear from active release views and Board album filters, move
to an archive view, be unarchivable, and how should its readiness display?

**Context:** P8-D6 settled that archive album and archive project are two
separate functions and that archiving an album does not cascade to projects.
No album archive field, UI, filter behavior, or unarchive flow exists. It is
also undefined whether an archived album still shows readiness counts or
the album filter in Board includes archived albums.

### RL-5. Where are the already-decided user selections stored durably, and how does merge read the current pointer?

**Owner decision 2026-12-16: DECIDED.** Durable user-chosen pointers: current/master FLP per logical project, final export per project (not per album track), chosen album version per release track; never infer current from mtime or filename; Make current persists. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** How and where are the user-picked master/current FLP version,
final audio version, and per-album chosen version stored durably, and how
does merge read the current pointer without inferring or guessing?

**Context:** P8-D8 settled that the user picks master/current and final for
the project and audio, and the app never assumes which version is final.
P8-D5 settled that an album shows a song once with a user-switchable album
version. P8-D3 settled that merge keeps the Board state of the most current
version. Today "Make current" in Project Detail only updates a URL search
param/React view selection; no durable `current_file_id` or per-album
version pointer exists (`DATA_MODEL.md` proposes `current_file_id`). Merge
rules depend on reading an explicitly chosen pointer, not filename or
modification time.

**Recommendation (not a decision):** Define durable, explicitly user-chosen
pointers: a current/master FLP per logical project, a final export per
project (or per album track if you want that granularity), and a chosen
album version per release track. Never infer "current" from modification
time or filename; merge reads the persisted current-project-version
pointer and shows the selected version clearly.

### RL-6. Which state is copied versus kept with the source when branching?

**Owner decision 2026-12-16: DECIDED.** Copy user-authored current state including current journal text and its revisions; immutable observed activity history stays scoped to source; album-track branch enters the same album as a version under P8-D5; other album flags belong in the preservation matrix. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** When a user creates a duplicate/branch, which of journal
revisions, activity events, and album membership are copied to the branch
versus kept with the source or shared?

**Context:** P8-D4 settled that the forward operation is duplicate/branch
with a copy of current state (Board state, notes, tasks, tags) that diverges
independently; Fruitboard never writes FLP files. G-R6 in open PR #513 (head
`465af22a`, `docs/review/phase8-grouping-release-rules/README.md:385-388`)
already settles export associations: `export_association` stays keyed to
`project_file_id`, grouping and splitting never rewrite, copy, or delete
confirmed/rejected decisions or their provenance, and decisions travel with
their file when it moves between projects. That leaves the copy/keep matrix
for journal revisions, activity events, and album membership undefined; all
existing manual state is keyed by `project_file_id` today.

**Recommendation (not a decision):** Define an explicit preservation matrix
before implementation: copy user-authored current state including the
current journal text and its revisions, keep immutable observed activity
history scoped to the source unless you want it copied, and follow P8-D5 for
an album track branch (it enters the same album as a version) while
confirming whether other album flags copy.

### RL-8. Should album flags, genre flags, and ordinary tags appear as distinct labeled concepts in the UI?

**Owner decision 2026-12-16: DECIDED.** User-facing concepts, badges, and filter labels stay separate and typed as Album, Genre, Tags, even if storage is shared. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should album flags, genre flags, and ordinary user tags appear
as distinct labeled concepts and filter namespaces in the UI, or share one
visible tag namespace?

**Context:** P8-D1 made album and genre allocation tag/flag-shaped, and
P8-D14 settled that a project can belong to several albums with no primary.
Existing tags are free-form file-level labels with normalized unique names
and a 40-character limit; Board filters already have a tag filter, and the
Kanban filter plan adds separate Album, Genre, and Tags selectors. Open PR #513
(head `465af22a`, `docs/review/phase8-grouping-release-rules/README.md:1261-1270`,
with flag/tag table shape at `:1265-1266`) assigns flag/tag table shape
(shared versus separate typed tables), normalization, case, deletion, and
orphan cleanup to implementation work, not product decisions. The remaining
product question is whether users see these categories as distinct labeled
concepts and filter namespaces.

**Recommendation (not a decision):** Keep the user-facing concepts, badges,
and filter labels separate and typed (Album, Genre, Tags) so an album name
and a genre name cannot be confused, even if storage is shared.

### RL-9a. Should Fruitboard offer an optional Apple-first 4000 x 4000 release-cover export?

**Owner decision 2026-12-16: DECIDED.** No Apple-first 4000x4000 export mention; app recommends 3000x3000, guides the user, must NOT reject other resolutions or block adding album art; cover validation is advisory guidance, not an upload block; reconciled with #518 as annotation. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should Fruitboard later derive and offer an optional
Apple-first 4000 x 4000 export from the same validated cover, in addition
to storing the 3000 x 3000 cover?

**Context:** Merged PR #518 (merge SHA `6c9e4186`,
[streaming-album-cover-standards.md](phase8-grouping-release-rules/streaming-album-cover-standards.md))
defines the normative release-cover validation profile in section 6.1
(`:125-141`): exactly 3000 x 3000 pixels, JPEG `.jpg`, RGB/sRGB 8-bit
(24 bits per pixel, no alpha), no embedded ICC profile or orientation
metadata, no upscaling, and fewer than 10,000,000 bytes. Section 7
(`:192-240`) recommends rejecting non-conforming images non-destructively
with specific failed-rule guidance and no automatic resize, crop, or
conversion. Section 6.3 (`:169-190`) explains the 3000 x 3000 versus
4000 x 4000 Apple conflict, and section 9 (`:255-296`) records the
unverified values and the optional Apple-first 4000 x 4000 export as a
future owner decision, recommending 3000 x 3000 as the stored cover and no
second export until requested. Apple Music for Artists asks for at least
4000 x 4000 while Apple provider delivery recommends 3000 x 3000, and
TuneCore rejects art above 3000 x 3000.

**Recommendation (not a decision):** Keep 3000 x 3000 as the only stored
release cover for v1; defer an optional Apple-first 4000 export, warning
that TuneCore rejects 4000 if it is added.

### RL-9b. Should Fruitboard later add an opt-in cover fix/conversion flow?

**Owner decision 2026-12-16: DECIDED.** Guidance-only for v1; no opt-in fix/conversion flow now; later only on real need under #518 constraints (explicit user-confirmed crop, no upscaling, new derived copy, original kept, never silently convert). See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Beyond rejecting a non-conforming cover non-destructively, do
you want a future opt-in fix flow (explicit crop rectangle, no upscaling, a
new derived copy, original kept separately) or reject-with-guidance only?

**Context:** Merged PR #518 (merge SHA `6c9e4186`,
[streaming-album-cover-standards.md](phase8-grouping-release-rules/streaming-album-cover-standards.md),
section 7 `:192-240`) recommends rejecting non-conforming images
non-destructively by default, with no automatic resize, crop, or upscale. It
says an explicit fix option is acceptable only as a separate user action
that creates a new derived copy, never overwrites the original, never
upscales, requires the user to confirm any crop rectangle, and keeps the
source image separately identified. Whether to build that opt-in flow later
is a product follow-up; no conversion UI or storage is implemented now.

**Recommendation (not a decision):** Keep reject-with-guidance as the
default v1 behavior; if usage shows a real need, add an opt-in fix flow
under the constraints of merged PR #518 (merge SHA `6c9e4186`) and never
silently convert.

## 5. Audio exports, playback and media

### AU-1. May exports live outside the selected scan roots?

**Owner decision 2026-12-16: DECIDED.** v1 keeps selected local NTFS roots with explicit media-read grants; external export folders are a separate reviewed expansion (native-picker grant plus review). See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should linkable exports remain limited to selected qualified
local NTFS scan roots, or do you want a separate explicit export-folder
grant later?

**Context:** The accepted Phase 7 threat model (A1) requires explicit
media-read authority and keeps export locations root-scoped; the mentor
review recommends selected qualified roots only and says an external folder
needs a separate native-picker grant and review. `SECURITY.md` says manual
association may choose only enumerated in-root candidates. The draft still
listed OQ-2 as an open question; no separate export-folder grant exists.

**Recommendation (not a decision):** Keep v1 to selected local NTFS roots
with explicit media-read grants; treat external export folders as a
separate reviewed expansion.

### AU-2. What exact codec/container variants and size/duration limits apply?

**Owner decision 2026-12-16: DECIDED.** Format allowlist only: WAV PCM, MP3, FLAC; no new numeric limits (size, duration, sample rate, channels); existing 4 GiB exclusion stays. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** For the accepted WAV PCM, MP3, and FLAC allowlist, which
exact variants matter (WAV bit depths/formats, MP3/FLAC constraints), and
what maximum file size, duration, sample rate, or channel count should be
supported or rejected?

**Context:** The accepted threat model names WAV PCM, MP3, and FLAC and
says exact variants/numerical limits need a reviewed matrix and measured
evidence before acceptance (OQ-3, A5). Enumeration currently checks only
the `.wav`/`.mp3`/`.flac` extension and format enum, records no content
metadata, and excludes candidates over 4 GiB with a fixed reason
(`crates/media-enumeration`, migration 020). No numeric duration or codec
matrix is accepted.

### AU-3. What streaming concurrency, resource limits, and range policy are accepted?

**Historical owner decision 2026-12-16: DECIDED.** One-global-stream and bounded single-range principles were accepted; final numbers were deferred until after representative synthetic master measurements, with what the browser decoder cannot enforce to be documented. The 2026-12-26 decision below reaffirmed the existing policy and numeric limits without changing values. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Superseding owner decision 2026-12-26 11:36 BRT: DECIDED.** Keep the
existing AU-3 streaming policy and A5 numeric limits recorded in the media
protocol; no numeric limit changes. The current session TTL is 600 seconds
from mint using Unix wall-clock milliseconds via `SystemClock`. Whether a
future expiry policy should be idle-based or absolute was not decided. See
[owner-decisions-20261226](owner-decisions-20261226.md).

#### Historical proposal (superseded by the 2026-12-26 owner decision above)

The question, context, and recommendation below describe the pre-decision
state as of 2026-12-16; they do not represent pending owner approvals. The
owner decision above reaffirms the existing AU-3 streaming policy and A5
numeric limits without changing values. Only the future idle-vs-absolute
session-expiry policy remains open.

**Historical question:** The owner was asked whether to approve one active
stream per window (with one global stream initially), and what enforced limits
should apply to response bytes, aggregate in-flight memory, outstanding
requests, session lifetime, worker deadlines, unsupported range requests, and
seek behavior.

**Historical context (as of 2026-12-16):** Accepted amendment A5 requires
enforceable numeric limits and fixed outcomes before the relevant
implementation is accepted, with measurement evidence recorded separately
from acceptance budgets. The mentor recommended one stream globally for the
single-window app; T-06 proposed bounded single-range responses, no whole-file
preload, no unbounded queue, and HTTP-range-compatible seeking. At that time,
every numeric limit and size/duration ceiling remained unaccepted
(`docs/review/phase7-media-threat-model/README.md`, `astra-mentor-review.md`).

**Historical recommendation (superseded):** The pre-decision recommendation
was to accept the one-global-stream and bounded single-range principles, set
final numbers only after representative synthetic master measurements, and
document what the browser decoder cannot enforce.

### AU-4. How does the user grant, revoke, and upgrade media-read authority per root?

**Owner decision 2026-12-16: DECIDED.** Explicit per-root audio-read toggle, off by default for new and existing roots, with clear explanation and one-time prompt on first audio use; revoking stops playback but preserves export rows and association history. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should enabling a scan root ever grant audio playback/read
permission automatically, or should each root require an explicit opt-in
(with a one-time prompt for existing roots), and how should revocation look?

**Context:** A1 says scanner root configuration must not silently expand
into unrestricted audio-content permission; the host must establish
explicit media-read authority with documented grant, revocation, and
existing-root upgrade behavior before content reads. The enumeration slice
refuses every candidate with `refused_media_read_grant_required` and leaves
that contract to issue #506 (`docs/review/phase7-export-enumeration-503/authority-review.md`,
`SECURITY.md`). No UI or storage field exists for the grant.

**Recommendation (not a decision):** Add an explicit, per-root audio-read
toggle off by default for new and existing roots, with a clear explanation
and one-time prompt on first audio use; revoking should stop playback but
preserve export rows and association history.

### AU-5. What protocol/transport design and CSP contract do you approve?

**Owner decision 2026-12-16: DECIDED.** Dedicated Rust-protocol ADR and opaque-query transport approved; require packaged plus development origin tests plus installed WebView2 evidence; generic asset protocol remains rejected. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you approve a small ADR for a dedicated Rust custom media
protocol with opaque session tokens (rather than Tauri's generic asset
protocol), and which sole token transport and packaged/development
origin/CORS/CSP contract should be used?

**Context:** The accepted threat model (A2, A6) requires one reviewed
compatible origin/media-request/CORS/response-policy contract for packaged
and development builds plus installed WebView2 evidence of authorized
playback and unauthorized-context rejection. OQ-7 recommends a dedicated
Rust protocol with a short ADR; the draft proposed the media request URL's
opaque query component as the sole token transport, never URL path or
command envelope. Current CSP and capability baseline has no media surface.

**Recommendation (not a decision):** Approve the dedicated Rust-protocol
ADR and the opaque-query transport, require packaged and development origin
tests plus installed WebView2 evidence, and keep the generic asset protocol
rejected.

### AU-6. How should stems and sample-like audio candidates be presented?

**Owner decision 2026-12-16: DECIDED.** Show all candidates with explicit "unreviewed" state, recency-ordered suggestions; confirm/reject/ignore; never hide or classify by name alone. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Enumeration currently treats every `.wav`, `.mp3`, and
`.flac` in an authorized root as an unreviewed candidate; how should the UI
present stems/samples versus likely exports without claiming name-based
classification, and can a user ignore or hide candidate folders?

**Context:** A7 requires defining how stems and sample-like candidates are
presented or excluded without claiming reliable classification from names
alone; filename matching and folder proximity are suggestion evidence only.
The export enumeration slice stores every ordinary supported file in an
enabled root as an unreviewed candidate with no stem/sample classification
and no matcher yet; the matcher PR is separate. No client UI exists.

**Recommendation (not a decision):** Show all candidates with an explicit
"unreviewed" state and recency-ordered suggestions (P8-D8), let users
confirm/reject/ignore, and never hide or classify by name alone.

### AU-7. Should Fruitboard extract and show audio duration, sample rate, channels, or format details?

**Owner decision 2026-12-16: DECIDED.** Discovery metadata-only; duration/sample-rate/channel values only via bounded fixed-prefix header at explicit confirm/play or reviewed metadata action, with fixed unsupported outcomes. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want the export list or player to show duration,
sample rate, channel count, or container details, and should that require a
bounded header check only at explicit confirm/play or a separate user
action?

**Context:** Migration 020 has nullable `duration_ms`, `sample_rate_hz`,
`channels`, and `content_hash` fields that enumeration never fills. The
accepted threat model keeps enumeration metadata-only and moves content
sniffing/verification to explicit confirm/play; OQ-4 still asks whether
duration/sample-rate/channel extraction belongs in Phase 7, should be
deferred, or obtained after playback starts. `SECURITY.md` allows bounded
header checks only.

**Recommendation (not a decision):** Keep discovery metadata-only; if these
values are shown, extract only a bounded fixed-prefix header at explicit
confirm/play or a reviewed metadata action, with fixed unsupported outcomes.

### AU-8. Should ambiguous multi-hardlink exports remain permanently unplayable?

**Owner decision 2026-12-16: DECIDED.** Keep fail-closed refusal for hardlinked exports in v1; separate reviewed policy with explicit user confirmation only if a legitimate workflow needs it. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should exports flagged with multiple or unknown hardlinks
stay refused for playback permanently, or should a user be allowed to
explicitly override after seeing the ambiguity?

**Context:** A4 requires refusing ambiguous multi-link candidates for
content reads until a reviewed policy establishes acceptable behavior. The
enumeration slice stores and flags them as `ambiguous_hardlink` and refuses
all content reads with `refused_ambiguous_hardlink`; it also creates
synthetic Windows tests for in-root and outside-root hardlinks
(`docs/review/phase7-export-enumeration-503/authority-review.md`). No
override UI or policy exists.

**Recommendation (not a decision):** Keep the fail-closed refusal for v1;
if a legitimate workflow needs hardlinked exports, add a separate reviewed
policy with explicit user confirmation showing why playback is ambiguous.

## 6. Backup, restore and data lifecycle

### BR-1. What user-facing backup and restore workflow should exist?

**Owner decision 2026-12-16: DECIDED.** Keep never-overwriting-live safety; add native backup-now and guided restore (validate into fresh location, explicit switch/relaunch, preserve originals). See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want an in-app "Back up now" and guided restore
workflow, and should a restored database stay in a fresh location for
manual adoption or be switchable/adoptable from the app after explicit
confirmation?

**Context:** SQLite `create_backup` runs automatically before migrations,
producing verified `*.backup.db` files, and `recover_to` restores only into
a fresh app-data location while refusing the live destination and
preserving originals. There is no renderer recovery command or UI;
`DEVELOPMENT.md` and `DATA_MODEL.md` say a future native recovery workflow
must own selecting and adopting that location. The Phase 5 backup
checkpoint verified the native path only, not an installed workflow.

**Recommendation (not a decision):** Keep never-overwriting-live safety;
add a native backup-now action and guided restore that validates into a
fresh location, then offers an explicit switch/relaunch while preserving
originals.

### BR-2. What backup retention, pruning, and portable export policy do you want?

**Owner decision 2026-12-16: DECIDED.** Keep pre-migration backups; bounded retention (recent N plus one per schema version); manual portable backup/export excludes tokens, logs, private paths. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should old backups be automatically pruned (and by what
rule), and should users be able to export/import a portable backup file,
with OAuth tokens and logs excluded?

**Context:** Backups are preserved until explicitly managed; there is no
automatic pruning, repair, or user-facing export. Pre-migration backups are
created automatically on upgrade; `.pending.db` files are never recovery
candidates. `SECURITY.md` requires backup/export without embedding OAuth
tokens or logs but has no format or workflow. Disk growth and recovery
discoverability are undefined.

**Recommendation (not a decision):** Keep pre-migration backups but add a
bounded retention rule (for example recent N plus one per schema version)
and a manual portable backup/export that excludes tokens, logs, and private
paths.

### BR-3. How do copied assets (album covers and project artwork) join SQLite backups?

**Owner decision 2026-12-16: DECIDED.** One owned app-data asset store with content hashes; asset manifest in backup/restore validation; restore into fresh location; missing assets show placeholder plus clear warning, not blocking database restore. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Since album covers are copied into the app (and future
project artwork may be), should all copied assets live in one asset store
that is included and validated atomically with database backups, and what
should restore show for missing or stale assets?

**Context:** The backup API snapshots only SQLite. The project artwork
design flags that artwork files need backup/recovery together with the
database and that stale-reference restore behavior is unspecified; the
Phase 8 dependency note says cover implementation depends on storage/decode/
backup rules. No asset-directory backup, manifest, or restore consistency
policy exists yet.

**Recommendation (not a decision):** Use one owned app-data asset store
with content hashes, include an asset manifest in backup/restore validation,
restore into a fresh location, and show the existing placeholder plus a
clear warning if an asset is missing rather than blocking database restore.

### BR-4. What should local data export/delete and "What syncs" include before sync is stable?

**Owner decision 2026-12-16: DECIDED.** Explicit export format and local delete flow with clear scope/confirmation; show sync category list and exclusions (paths, audio, FLPs, tokens) before Drive is enabled. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** What local data export/delete workflow do you want before
sync can be called stable, and what categories should the pre-sync "What
syncs" view disclose?

**Context:** `SECURITY.md` says the app should provide a readable "What
syncs" view before Drive is enabled and a local data export/delete workflow
before sync is called stable; `SYNC.md` requires a local metadata export
and remote rebuild procedure before sync is stable. Neither exists. Deletion
semantics for projects, notes, attachments/assets, backups, and tombstones
are undefined.

**Recommendation (not a decision):** Define an explicit export format and a
local delete flow with clear scope and confirmation; show the sync category
list and exclusions (paths, audio, FLPs, tokens) before the user enables
Drive.

### BR-5. How long should immutable analysis snapshots and history be kept?

**Owner decision 2026-12-16: DECIDED.** Keep immutable history until storage measurements justify a policy; pruning is a separate reviewed maintenance operation that never rewrites or deletes the current good snapshot. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should every parser snapshot and its history be kept
indefinitely, or should old immutable snapshots have an age/count retention
rule?

**Context:** `metadata_snapshot` rows are immutable with UPDATE/DELETE
triggers; each analysis appends bounded payload history and there is no
pruning policy. `DATA_MODEL.md` explicitly defers retention limits for
immutable parser snapshots (and rejected suggestions/tombstones/sync ops)
to a schema spike. Terminal scan history already has an explicit retention
policy, but parser history does not.

**Recommendation (not a decision):** Keep immutable history until storage
measurements justify a policy; if pruning is added, define it as a separate
reviewed maintenance operation that never rewrites or deletes the current
good snapshot.

## 7. Parser, FLP versions and dependencies

### PP-1. When do unverified-era partial results become default product behavior?

**Owner decision 2026-12-16: DECIDED.** Experimental flag stays off until genuine era-representative saves and GUI expectations exist; promotion is an explicit versioned capability with a written per-era checklist, not an env var. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** What qualification gate and owner decision should flip
unverified-build partial parsing from the experimental
`FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS=1` flag into default stored and
displayed results, and for which eras and fields?

**Context:** The generic TLV walker and era detection are implemented, and
saved-version strings map to eras; unverified builds fail soft in the parser
core with per-field unsupported/unavailable states and warnings. Native
validation still discards those replies as `UnsupportedSavedVersion` by
default; only the experimental env flag promotes FL2024-2025 and FL2026
partials with partial/unverified badges (`crates/flp-parser/README.md`,
`docs/research/generic-parser-era-report-399.md`,
`crates/flp-parser/src/validation.rs`). No genuine saves exist yet for
25.2.4.5242 or 26.1.1.5547.

**Recommendation (not a decision):** Keep the flag off until genuine era
representative saves and GUI expectations exist, then make promotion an
explicit versioned capability with a written per-era checklist rather than
an environment variable.

### PP-2. What is the desired era coverage and older-FL support scope?

**Owner decision 2026-12-16: DECIDED (voice call 11:44 BRT).** Older FL versions DO matter to the owner's real projects (FL20, FL21, FL22, FL23 in use); era coverage investment for FL20-23 plus pending 25.2.4.5242 and 26.1.1.5547 representatives is approved within existing guardrails: do not guess pre-11.5 encoding; collect era representatives before promoting their eras. Nuance (voice call 11:45 BRT): his existing FL20-23 files can serve as era fixtures; parser tests need only the .flp file (parser plus PyFLP oracle read it directly), so no old FL Studio install is required; FL Studio would only be needed to generate a NEW save in that version, which he will NOT install. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should Fruitboard invest in the two pending era
representatives and older FL Studio eras, including pre-11.5 single-byte
text decoding, or stay with the current verified builds and known-era
partials?

**Context:** Only builds 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530 have
independently verified genuine-save coverage in the 46-file corpus. The
approved generic direction is era-first, but genuine saves for 25.2.4.5242
and 26.1.1.5547 remain uncollected (downloads require sign-in), all older
eras are untested, and pre-11.5 text encoding is undecided; the event-172
extended-ID escape rule is implemented from 25.2.3 but its pilot proof is
pending (`docs/review/cross-build-399/README.md`,
`docs/research/generic-parser-era-report-399.md`).

**Recommendation (not a decision):** Do not guess pre-11.5 encoding;
collect the two era representatives before promoting their eras, and state
explicitly whether older FL versions matter to your real projects.

### PP-3. Which remaining FLP fields do you want next for Phase 3?

**Owner decision 2026-12-16: DECIDED (slice order set by voice call 11:47 BRT).** One field-backed slice at a time with preregistered genuine fixtures, in this order: 1. automation targets/curves/placement, 2. MIDI summaries, 3. mixer effects/routing/nested plugins, 4. richer arrangements/duration, 5. generator names for other eras. The order does not matter to the owner; a separate thread is speccing slice 1 (automation). See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Beyond the delivered saved facts, patterns/notes, ordinary
mixer records, sample observations, and automation counts, which remaining
fields do you want prioritized: automation targets/curves/placement, MIDI
summaries, mixer effects/routing/nested plugins, richer
arrangements/duration, or generator names for other eras?

**Context:** `field-reliability.md` records delivered fields and exact-build
limits; automation currently covers only saved Automation Clip and control
point totals for 26.1.0.5530 at 96 PPQ, with targets/curves/placement
unsupported. MIDI has no qualified evidence; mixer effects/routing,
tempo changes, richer arrangements, and FL20/21 saves remain open; each new
field needs genuine fixtures, independent expectations, and privacy
approval (`docs/review/flp-intelligence-readiness/gap-ledger.md`,
`README.md`).

**Recommendation (not a decision):** Tie this to the Phase 3 exit decision
and pick one field-backed slice at a time with preregistered genuine
fixtures rather than bundling several unqualified layouts.

### PP-4. Should plugin identity stay exact saved references or include installed inventory/alias merging?

**Owner decision 2026-12-16: DECIDED in part; alias merging stays OPEN.** Owner wants installed-plugin discovery (inventory-based, no binary loading, separately reviewed design); SECURITY.md loading ban stands; alias merging not decided. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want installed-plugin discovery or canonical
plugin-name alias merging, or should Plugin Explorer remain grouped by exact
saved reference text and provenance?

**Context:** Plugin grouping is exact name/class/vendor/provenance with no
case folding or alias merging; no installed-plugin inventory exists, and
`SECURITY.md` forbids loading VST/native DLLs. `DATA_MODEL.md` reserves
logical `plugin`/`plugin_alias`/`snapshot_plugin` tables. No approved
external VST wrapper fixture exists (`field-reliability.md`).

**Recommendation (not a decision):** Keep exact saved-reference groups
until a separately reviewed normalization/inventory design; never load
plugin binaries.

### PP-5. What broader sample resolution and persistence do you want?

**Owner decision 2026-12-16: DECIDED.** Sample reports ephemeral and non-authoritative; separate explicit grant plus design review per expansion; never claim FL Studio resolver semantics. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** After literal absolute paths and same-root project-relative
candidates, do you want placeholders/environment variables, external-folder
grants, cloud/Drive resolution, or search fallbacks, and should sample-check
results stay ephemeral or be saved?

**Context:** ADR-007 delivered explicit ephemeral metadata-only observations
for literal absolute paths inside the selected local NTFS root; ADR-008's
accepted same-root project-relative candidate rule was delivered by PR348.
Placeholders, external folders, cloud resolution, search fallback, and
complete dependency availability remain unqualified. Reports are ephemeral
and never persisted as proof of availability; ADR-007 also forbids claiming
FL Studio resolver behavior (`docs/adr/007-sample-presence-boundary.md`,
`docs/adr/008-project-relative-sample-candidates.md`,
`docs/review/project-relative-installed-20261028/README.md`).

**Recommendation (not a decision):** Keep reports ephemeral and
non-authoritative; require a separate explicit grant and design review for
each expansion, and do not claim FL Studio's resolver semantics.

### PP-6. Should provenance and confidence be shown with one consistent vocabulary everywhere?

**Owner decision 2026-12-16: DECIDED.** One shared status/provenance/confidence contract wherever a value is shown; manual data visually distinct from extracted; never put an extracted seal on an inference. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want one consistent provenance/confidence treatment
across Library, Board, Project Detail, and release views, including whether
low-confidence estimates and unverified-build states need a Library-level
indicator?

**Context:** Current UI exposes `extracted`, `inferred`, `unverified`,
`partial`, and fixed status copy plus ad-hoc confidence labels for Sampler
inference, low-confidence playlist estimates, and promoted-partial
warnings. Library rows show only an analysis outcome/partial state, while
Project Detail shows badges and a warning banner. No single typed contract
or display rule spans all screens (`field-reliability.md`,
`apps/client/src/library/projectDetails.ts`,
`apps/client/src/project-detail/ProjectDetailPage.tsx`).

**Recommendation (not a decision):** Define one shared
status/provenance/confidence contract and show it wherever a value is shown;
keep manual data visually distinct from extracted and never put an extracted
seal on an inference.

## 8. Sync and PWA

### SP-1. Do you want provider encryption or client-side end-to-end encryption?

**Owner decision 2026-12-16: DECIDED.** Provider encryption baseline for v1 (Drive app-data, minimized payloads; paths/audio/FLPs/tokens/logs never sync); client-side E2E encryption is a later option, not foreclosed. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** For Google Drive metadata sync, do you choose the provider
encryption baseline (Drive app-data with minimized payloads) or optional
client-side envelope encryption with a user-held recovery secret?

**Context:** `SYNC.md` says Phase 11 must make this product decision and that
client-side encryption needs a versioned AEAD design, per-asset keys,
passphrase recovery/multi-device bootstrap, and its own ADR and security
review; no hidden embedded key is allowed. Drive app-data is already hidden
from ordinary Drive UI and uses the narrow `drive.appdata` scope, but the
provider can read stored data. The choice affects recovery UX and password
loss risk.

### SP-2. What exactly syncs, and which categories need granular opt-out?

**Owner decision 2026-12-16: DECIDED.** Field-by-field syncable classification plus conflict rules before Phase 12 (formerly Phase 11) OAuth; work-session/activity history behind explicit preview with per-category opt-out; never sync paths, raw audio, FLPs, tokens, logs. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want work sessions and meaningful activity events
included automatically once Drive is enabled, or should sync categories
(activity, journal, notes, tasks, parser metadata, releases, genre flags,
archive state, merge/unmerge history, album-version picks and confirmed/
rejected export decisions) each have explicit visibility and opt-out?

**Context:** `SYNC.md` says the owner confirmed work sessions and activity
events sync after Drive is enabled, raw process/window evidence stays local,
and Phase 11 must show the category in a pre-sync preview and revisit
encryption and a granular opt-out before release. `DATA_MODEL.md` marks
projects/stages/ratings/tasks/tags/notes/journal/releases and selected
parser metadata syncable while some table notes say note/journal/activity
sync classification is deferred to Phase 11. Phase 8 prep explicitly
deferred all sync/PWA behavior. Export-association rules allow future sync
only of confirmed/rejected decision projections, never paths/audio/tokens,
but none of the new Phase 8 state has a sync classification or conflict
rule.

**Recommendation (not a decision):** Record the syncable field-by-field
classification and conflict rules before Phase 11 OAuth work; keep
work-session/activity history behind an explicit preview with a per-category
opt-out, and never sync paths, raw audio, FLPs, tokens, or logs.

### SP-3. What conflict retention, tombstone, and retired-device windows do you want?

**Owner decision 2026-12-16: DECIDED.** Measure synthetic 10k/100k operation replay first; preserve unresolved conflict copies; conservative explicit device-retirement window; never auto-delete under uncertainty. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** How long should conflicts, deleted-item tombstones, and
retired-device acknowledgements be kept before cleanup, and do you accept
Drive app-data permanent deletion only under a conservative explicit policy?

**Context:** `SYNC.md` says snapshot and operation cleanup starts without
destructive compaction until scale requires it; Drive app-data files cannot
be trashed, so cleanup is permanent delete and requires conservative tested
policy; conflict/retired-device/tombstone expiration windows must be decided
from measured data volume. `DATA_MODEL.md` also defers retention limits for
tombstones and sync operations. No sync code exists.

**Recommendation (not a decision):** Measure synthetic 10k/100k operation
replay first; preserve unresolved conflict copies, choose a conservative
explicit device-retirement window, and never auto-delete under uncertainty.

### SP-4. What is the PWA product scope on iPhone?

**Owner decision 2026-12-16: DECIDED.** iPhone PWA supports the FULL Board, not browse/preview-only: full Board, notes, tasks, journal, and release editing offline with foreground sync. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should the iPhone PWA be a browse/preview companion with
light edits, or should it support full Board, notes, tasks, journal, and
release editing offline with foreground sync?

**Context:** `ROADMAP.md` Phase 12 names an installable iPhone companion
with offline mutations and foreground sync; `SYNC.md` sets iOS 17+ as the
initial baseline subject to a real-device PoC, foreground-only sync,
IndexedDB outbox, and explicit reconnect after token expiry. It does not
promise background sync and says audio preview is a later opt-in derivative.
PWA route/navigation and feature scope are not defined.

### SP-5. Should artwork/covers and mobile audio previews sync to the PWA?

**Owner decision 2026-12-16: DECIDED.** Artwork/audio previews stay desktop-local for now (v1); PWA content scope is exactly the Drive-synced subset; SP-4 full-Board editing applies to that subset only. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want album covers/project artwork available on the PWA
at all (if so at what resized/optimized derivative), and do you want a
mobile audio preview feature, given that original audio masters are never
metadata-synced?

**Context:** `DATA_MODEL.md` classifies an optimized artwork derivative as
opt-in syncable and says original exports are never metadata-synced;
`SYNC.md` says artwork sync uses an explicitly selected resized derivative
and mobile audio preview is a later opt-in derivative, never masters.
`SECURITY.md` defaults optimized artwork/mobile preview to explicit future
opt-in. The owner settled album covers are copied at the streaming standard
locally, but not whether or how they cross devices. No PWA sync asset code
exists.

**Recommendation (not a decision):** Keep desktop-local by default in v1;
if added, sync only an explicitly selected resized derivative under byte/
dimension limits, and require real-device qualification before any audio
preview upload.

## 9. Design, visual system and accessibility

Design-reference open questions 1-10 are covered by DS-3a (Q1), DS-8a (Q2),
DS-6a and DS-6b (Q3), DS-5 (Q4), DS-12a (Q5), DS-7a (Q6), DS-8b and DS-8c
(Q7), DS-1 (Q8), DS-13 (Q9), and DS-3b (Q10).

### DS-1. How will Archivo and IBM Plex Mono be licensed and bundled?

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you approve bundling the Archivo and IBM Plex Mono font
families with Fruitboard, and under what license notices and distribution
terms?

**Context:** The design system reference and visual unification guide specify
Archivo (300-600 fallback to Helvetica Neue/Helvetica/Arial) and IBM Plex
Mono (400/500 with monospace fallback), while saying to confirm licensing
and bundling with the owner and to use local fallbacks in the meantime with
no remote requests. The current app uses system Segoe/Cascadia stacks. Font
distribution remains explicitly open in
`docs/design/fruitboard-design-system-reference.md` (open question 8).

**Recommendation (not a decision):** Confirm the font licenses, bundle the
font files locally with required notices, and keep the documented
fallback stacks for cases where fonts are unavailable.

### DS-2. Do you approve the proposed Project and Plugins navigation mapping?

**Owner decision 2026-12-16: DECIDED.** Six tabs - Library, Home, Plugin, Board, Preferences, Releases/Albums - each its own tab; Project Detail opens by click in Library and Board; no Project tab. Replaces the four-tab proposal. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you approve the proposed four main tabs (library, project,
board, plugins) with Plugins opening as a Library subview and Project
remembering the selected file, and Preferences moved to a setup key?

**Context:** The current shell has four items: Home, Library, Board,
Preferences. The visual unification guide proposes rectangular index tabs
for library, project, board, and plugins, keeping Home reachable by the
brand link and Preferences by a setup key, mapping Plugins to an expanded
Plugin Explorer subview inside Library and Project to the selected file;
it explicitly says owner review covers this mapping. It also says preserve
startup choices and one set of focusable destinations.

### DS-3a. Which optional physical details ship in the app? (design reference Q1)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want the six chassis keys, corner screws, and grille in
the production app, or should those stay in the design reference only?

**Context:** `docs/design/fruitboard-design-system-reference.md` proposes
physical details as optional specimens and opens with a physical-detail
question. The visual unification guide says to keep optional chassis keys,
screws, and grille in the reference sheet pending a decision. Current app
surfaces do not include them; the bundled controls/rail are proposals in the
guide.

**Recommendation (not a decision):** Keep decorative chassis details out of
the production UI unless they carry a real task; the rest of the unified
visual system does not depend on them.

### DS-3b. Should the exploded control drawing also ship as an in-app inspector? (design reference Q10)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want an in-app exploded control inspector, or should
the exploded drawing stay in the design reference only?

**Context:** The design system reference asks as open question 10 whether
the exploded control drawing should also ship as an in-app inspector. The
visual unification guide says to keep the exploded inspector in the
reference sheet pending a decision. Current app surfaces do not include it.

**Recommendation (not a decision):** Keep the exploded inspector out of the
production UI unless it carries a real task; the rest of the unified visual
system does not depend on it.

### DS-4. Is the pattern preview an intended future feature or only a design concept?

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should the interactive pattern preview with step cells,
preview-copy edits, a visual playhead, and `preview · inferred` labeling be
implemented in a future phase, or should it remain a design-reference
concept only?

**Context:** `docs/design/fruitboard-design-system-reference.md` section
8.8 specifies detailed pattern-preview interaction, including a preview copy
that toggles steps and never writes back, with a silent clock driven by
tempo. Today the parser exposes only saved pattern counts/names and a very
narrow ordinary-note subset for exact build 26.1.0.5530 at 96 PPQ; the
project explicitly does not edit FLPs, edit patterns, or play audio, and
MIDI/richer note data remain unqualified (`field-reliability.md`). This
creates a scope expectation gap.

**Recommendation (not a decision):** Keep pattern preview out of scope until
a qualified note/pattern data contract and a decision to support silent
preview exist; do not implement editing-style preview controls on guessed
data.

### DS-5. What conventions should tooltips, context menus, dialogs, and toasts use?

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want a single overlay system for tooltips, context
menus, dialogs, and toasts, or should Fruitboard keep its current inline
messages, native controls, and two-step inline confirmations?

**Context:** The design system reference lists this as open question 4.
Current UI uses inline status/alert regions, native buttons, two-step
delete confirmations in some editors, and native OS dialogs where needed;
there is no tooltip/context-menu/toast system. The visual unification guide
emphasizes accessible states and no unexpected focus loss.

**Recommendation (not a decision):** Stay with inline status/alerts and
native dialogs/controls; add toasts or context menus only where a concrete
task requires them, with keyboard/focus/announcement rules defined first.

### DS-6a. What is the minimum supported desktop window size? (design reference Q3)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** What minimum desktop window width and height should
Fruitboard support?

**Context:** The design system reference lists window minimums and
multi-window behavior as open question 3. `tauri.conf.json` creates one
window at 900x600 with no minimum size; responsive evidence covers 1280x800,
390x844, 320px width, and 200% text. No minimum window decision is recorded,
and a window below the tested layout can clip the shell.

**Recommendation (not a decision):** Choose a minimum backed by the
responsive evidence and enforce it in the Tauri window configuration, with
the layout usable at that minimum and at 200% text.

### DS-6b. Should Fruitboard remain single-window, or support multiple windows? (design reference Q3)

**Owner decision 2026-12-16: DECIDED.** ONE window only for v1; multi-window is a separate reviewed expansion only on real need. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should Fruitboard remain a single-window application, or
should it later support multiple windows?

**Context:** The design system reference lists multi-window behavior as
open question 3. `tauri.conf.json` creates one window, and the accepted
Phase 7 media model assumes a single-window app (one global stream
proposed). No decision records whether multi-window is ever intended. The
former 48rem boundary question is settled by the merged visual unification
guide (`:69-73`): at 48rem and above use four full rectangular tabs, below
48rem use bottom navigation; the current max-width 48rem CSS mismatch is
implementation/test work, not an owner decision.

**Recommendation (not a decision):** Keep Fruitboard single-window for v1;
treat multi-window as a separate reviewed expansion if a real need appears.

### DS-7a. Which future icons need drawings? (design reference Q6)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Which future surfaces need new icon drawings, for example
Phase 7 audio playback/export or Phase 8 release, album, cover, and filter
surfaces?

**Context:** The merged visual unification guide (`:244-264`) settles the
custom icon implementation: one shared 24x24 grid with normally 2px round
caps/joins, superseding the earlier 16-unit Board grid, retiring the local
16x16 1.5px square-cap sets, removing `AppIcon`'s forced 1.8 stroke and
Lucide typing, and documenting new shapes in the pictogram inventory before
use. The current inventory covers the shell, Library, Board, Project Detail,
Timeline, rating/direction/add/history, and root rows. New Phase 7 and
Phase 8 surfaces have no assigned pictograms yet. Design-reference open
question 6 asks which future icons need drawings.

**Recommendation (not a decision):** List each future icon with the surface
that needs it before implementation; use visible text labels where no
drawing is warranted, and add only approved drawings to the pictogram
inventory.

### DS-7b. Who approves each new icon drawing before it enters the inventory?

**Owner decision 2026-12-16: DECIDED.** The owner approves each new icon personally via screenshots. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want to approve each new icon drawing personally before
use, or delegate approval to a documented review rule?

**Context:** The visual unification guide requires documenting new shapes in
the pictogram inventory before use, and the design reference requires
approval of new drawings, but no approval role or process is recorded. The
merged guide has already settled the grid, stroke, retirement of the old
sets, and Lucide removal; only future-drawing approval and which new icons
are needed remain open.

**Recommendation (not a decision):** Have the owner approve each new drawing
added to the design-reference pictogram inventory before it ships, with the
approved shape documented in the same change.

### DS-8a. Which additional domain colors, if any, are needed beyond assigned roles? (design reference Q2)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** As releases, audio, artwork, and analytics surfaces arrive,
which new semantic colors, if any, are needed beyond the assigned roles?

**Context:** The design system reference asks as open question 2 which
additional domain colors are needed beyond assigned roles. Current tokens
include domain accents such as automation pink and mixer blue not listed in
the design reference's role set. New audio, release, and artwork surfaces
have no assigned colors yet.

**Recommendation (not a decision):** Reuse existing role colors and neutral
markers unless a new domain truly needs meaning-bearing color; add new
colors only to the documented inventory before use.

### DS-8b. Should the installed Split Fruit app icon stay? (design reference Q7)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should the installed desktop app icon remain the colorful
Split Fruit icon, or be redesigned?

**Context:** The design system reference asks as open question 7 what the
app icon and logo lockup should be beyond the fruit and wordmark. The
installed desktop uses the colorful Split Fruit icon
(`apps/desktop/src-tauri/icons/app-icon.svg`), while the visual unification
guide says to leave installed packaging assets alone. The reference sheet
shows `model fb-01` branding.

**Recommendation (not a decision):** Keep the installed Split Fruit
packaging icon unchanged for now; do not fold a packaging redesign into the
visual unification work.

### DS-8c. What in-app wordmark and logo lockup do you want beyond the fruit mark, Fruitboard name, and orange `fb-01` suffix/version? (design reference Q7)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Beyond the fruit/leaf line mark, Fruitboard name, and orange
`fb-01` suffix/version, what in-app wordmark or logo lockup do you want, if
any?

**Context:** The visual unification guide says to use a fruit/leaf line mark
for the wordmark and orange `fb-01` suffix by real connection text and
version. The design system reference's open question 7 asks for the app
icon and logo lockup beyond fruit and wordmark, and the reference sheet
shows `model fb-01` branding. No additional lockup beyond the guide's in-app
treatment is approved yet.

**Recommendation (not a decision):** Keep the guide's fruit/leaf line mark,
Fruitboard wordmark, and `fb-01` suffix/version for the in-app lockup; add
no separate logo unless a concrete need appears.

### DS-9. Is dark mode still wanted, and when?

**Owner decision 2026-12-16: DECIDED.** ONE theme only for the foreseeable future, dark-only; no light mode scheduled. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should dark mode remain a deliberate future theme to schedule,
or should Fruitboard stay light-only for the foreseeable product?

**Context:** `DEVELOPMENT.md` says dark mode remains a deliberate future
theme. The current approved visual direction is a light enclosure with a
black drawing surface inside figures; the current shipped tokens are still
dark graphite, and the visual unification guide sets a light scheme with no
theme toggle or `prefers-color-scheme` handling. No owner decision confirms
removing the dark theme permanently or scheduling dark mode later.

**Recommendation (not a decision):** Ship light-only now as the guide
directs, keep dark mode deferred as a separate future theme preserving
semantic token names and contrast gates, and confirm that replacing the
current dark graphite theme is intended.

### DS-10. What is the release bar for visual unification and the 19 open accessibility findings?

**Owner decision 2026-12-16: DECIDED.** 19 findings plus rendered checks (axe, keyboard, screen-reader/NVDA, forced-colors, reduced-motion, installed Luna evidence) are a required program landing with each touched component, closing before new UI-heavy phases and before public release; installed WebView2/NVDA plus rendered contrast evidence recorded separately. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should all 19 accessibility audit findings and the full
five-step visual unification (including rendered axe, keyboard,
screen-reader/NVDA, forced-colors, reduced-motion, and installed Luna
evidence) be completed before any new Phase 7/8 UI ships or before a public
release, or can those land later?

**Context:** The 2026-12-14 accessibility audit records 19 findings (1 high,
8 medium, 10 low) across shell, Library, Board, Plugins, Preferences, and
async actions; current axe tests exclude contrast checks and rendered
screen-reader/installed observations are outstanding. The visual unification
guide says implement in five steps, complete accessibility as each component
changes, and close the audit across the assembled app in step 5; it also
says component tests alone cannot close the audit. No phase/release gate
currently names this closure explicitly, and the source audit made no real
screen-reader session.

**Recommendation (not a decision):** Treat the 19 findings and rendered
accessibility checks as a required program that lands with each touched
component and closes before new UI-heavy phases and before public release;
record installed Windows WebView2/NVDA and rendered contrast evidence
separately from component tests.

### DS-12a. Are the documented loading, empty, error, and offline state matrices complete? (design reference Q5)

**Owner decision 2026-12-16: DECIDED.** State matrices already specified (Board, Library, Detail, visual guide) complete for current surfaces; Home/Preferences/startup/fatal-error covered by separate implementation steps; artwork loading/error deferred with artwork; revisit only on new surfaces or artwork. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do the documented state matrices cover every loading, empty,
error, disconnected, and offline state you want beyond scan and verify?

**Context:** The design system reference asks as open question 5 which
error and loading states are needed beyond scan and verify. The Board,
Library, Detail, and visual guide define detailed state matrices, including
loading, disconnected, missing ID, failed read, and retained same-file
refresh; Home, Preferences, startup, and fatal error states are covered by
separate implementation steps. Artwork loading/error states remain deferred
with artwork.

**Recommendation (not a decision):** Adopt the state matrices already
specified by the Board, Library, Detail, and visual documents as complete
for current surfaces, and revisit only when new surfaces or artwork ship.

### DS-12b. Should a missing/unknown project ID be distinct from an empty ID in Project Detail?

**Owner decision 2026-12-16: DECIDED.** Invalid/empty project ID distinct from missing/unknown/deleted ID, each with clear return actions; other Detail states preserved. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Should an invalid or empty project ID be a distinct Project
Detail state from a missing/unknown/deleted project ID, each with clear
return actions?

**Context:** Today an empty or unknown/deleted project ID renders the same
"Project not found" component. The visual unification guide asks to keep
loading, disconnected, missing ID, failed read, and retained same-file
refresh distinct, but does not explicitly separate an empty/invalid ID from
a missing/unknown/deleted ID. Home, Preferences, startup, and fatal error
states also have distinct return paths.

**Recommendation (not a decision):** Distinguish invalid/empty IDs from
missing/unknown/deleted IDs with clear return actions, while preserving the
guide's other Detail states.

### DS-13. What permanent filename and location under `docs/design/` should be used? (design reference Q9)

**Owner decision 2026-12-16: DEFERRED to the Astra batch.** Not decided here. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** What permanent filename and location under `docs/design/`
should be used for the design system reference and visual reference?

**Context:** Design-reference open question 9 asks this. Current files are
`docs/design/fruitboard-design-system-reference.md` and
`docs/design/fruitboard-visual-reference.html`; the visual unification
guide lives under `docs/review/visual-unification-guide/README.md`. No
naming convention or planned index under `docs/design/` is documented. This
is docs-maintenance/naming, not product behavior.

**Recommendation (not a decision):** Keep the current filenames and
locations unless a broader design-docs folder convention is planned; if
renamed, update links in the same change.

## 10. Privacy and diagnostics

### PD-1. Should telemetry, crash reporting, or redacted diagnostic export ever exist?

**Owner decision 2026-12-16: DECIDED.** Telemetry and crash reporting stay absent; any later support diagnostics limited to explicit local, previewed export of already-redacted logs with no automatic upload; export must exclude paths, project notes, parser payloads, plugin state. See [owner-decisions-20261216](owner-decisions-20261216.md).

**Question:** Do you want Fruitboard to keep telemetry, crash reporting, and
diagnostic export completely absent, or plan an explicit opt-in support path
(such as a redacted log preview/export) later?

**Context:** `SECURITY.md` privacy defaults say telemetry is disabled and
absent, crash reporting is absent (any future service must be explicit
opt-in), and there is no diagnostic export command; any future export must
default to the already-redacted log with preview and confirmation and must
not include paths, project notes, parser payloads, or plugin state. No
telemetry or crash reporting service exists.

**Recommendation (not a decision):** Keep telemetry and crash reporting
absent; if support diagnostics are requested later, limit them to an explicit
local, previewed export of already-redacted logs with no automatic upload.
