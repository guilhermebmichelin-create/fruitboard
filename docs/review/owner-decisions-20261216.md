# Owner decisions recorded 2026-12-16

Date: 2026-12-16. Decision maker: the product owner (Gui).
Source baseline: `docs/review/owner-open-questions-20261215.md` (merged via PR #519),
which asked 79 questions (RM-1..RM-10, BW-1a..BW-5, LP-1..LP-10, RL-1..RL-9b,
AU-1..AU-8, BR-1..BR-5, PP-1..PP-6, SP-1..SP-5, DS-1..DS-13, PD-1).

This file records what the owner decided. It does not invent new product
behavior. Where a repository document still shows older text, the decision
below wins; each affected document carries a short annotation that points
here instead of restating the full rule. Items the owner left open or
deferred are listed as open or deferred, with no values filled in.

Companion rule: per-question status annotations live beside each question in
`docs/review/owner-open-questions-20261215.md`. Phase-gate status wording
itself lives in `docs/review/phase-gate-status-note.md`, which is owned by a
separate thread and is not edited here.

## 0. Phase renumber (RM-3)

A new dedicated performance phase is inserted AFTER Phase 6 and BEFORE the
audio-exports phase. Every later phase number shifts by one:

| Old phase | New phase | Scope (unchanged) |
| --- | --- | --- |
| 7 Audio Exports | 8 Audio Exports | Confirmable exports and desktop playback |
| 8 Releases | 9 Releases | Albums/EPs/collections |
| 9 Analytics | 10 Analytics | Local insights |
| 10 Work-Time Tracking | 11 Work-Time Tracking | Prospective sessions |
| 11 Google Drive Sync | 12 Google Drive Sync | Recoverable optional metadata sync |
| 12 PWA | 13 PWA | Installable iPhone companion |
| 13 Advanced | 14 Advanced | Evaluated optional features |

New Phase 7 is the dedicated performance phase. Directory names that contain
an old phase number (for example `phase7-*` and `phase8-*` review folders)
are NOT renamed; display text uses the new numbers and notes the old label
where a path still carries it.

## 1. Roadmap, phase gates and release (RM-1..RM-10)

- RM-1: Per-phase status table plus a closed vocabulary are approved:
  not started, in progress, working-ahead, blocked, accepted, complete.
  The maintenance rule is approved. Record the approved statuses wherever
  ROADMAP or phase docs restate phase state.
- RM-2: Phase 3 exit scope is NOT three exact builds. Builds 24.1.0.4225,
  25.1.3.4922, and 26.1.0.5530 are verified test fixtures only. The parser
  stays generic: event walker plus era detection, fail soft. Era support,
  sample resolution, arrangements/duration, MIDI, automation, and
  mixer-effects are Phase 3 backlog slices, one field at a time with
  preregistered fixtures.
- RM-3: Phase 3 performance budgets are targets for future validation, not
  certification. Current measurements are characterization only. New
  dedicated performance phase AFTER Phase 6, BEFORE current Phase 7; old
  Phases 7-13 renumber to 8-14 (see the table above).
- RM-4: Phase 2 carried gaps are dispositioned as follows. Scanner
  target/F2 criterion (clarified 2026-12-16 12:44/12:45 BRT): the earlier
  9,000-11,000 ms range was replaced by an upper-bound-only criterion; pass =
  warm-scanner p95 <= 11,000 ms, with no lower bound (no floor). Re-measured
  p95 6,719 ms (median 6,268 ms, n=10) and the September 10,173 ms measurement
  are inside it; the gap is closed as met. F1: custom-9995 is
  the documented standard baseline; its 10,005-observation ResourceLimit
  quirk is a known limitation, not fixed now. F3: 100k measured (merged
  #537, failed ResourceLimit, peak 264.6 MiB vs 128 MiB limit); design PR
  #535 is open. Issue #107 was closed 2026-09-15 by the owner under PR #106
  S5 contract; never a defect (annotation merged #536). Issues #47 and #48
  were closed 2026-12-16 as NOT_PLANNED (local-NTFS-only scope); ROADMAP and
  the research-policy test now record them as closed markers, not open work.
- RM-5: First run is an introductory guided setup, step by step (folders,
  paths, scanner). The app does NOT open ready to use. Settings are saved
  for later opens.
- RM-6: PyFLP and pyflp-community are test-time oracles ONLY, never in
  installers. License: PolyForm Noncommercial 1.0.0. Nobody may monetize
  Fruitboard or its code; source-available, not OSI open source. P0-C legal
  review is pending before any public binary or installer. Note: the
  `LICENSE` file itself was delivered by PR #538 (merged), so this
  record does not create it. `FLP_PARSER.md` and
  `docs/adr/002-flp-parser-process.md` "license not selected" wording is
  left untouched in this PR.
- RM-7: First public release is Windows-only. No Mac or Linux promises; do
  not put macOS/Linux on the roadmap as a phase. Supported Windows 10 and
  11 only. Signed installer and SBOM are deferred ("leave for later").
  Security response: in-app bug-report channel (security, interface, any
  problem), with no fix-time promise. Auto-updates: NOT promised,
  feasibility unknown, future-phase exploration.
- RM-8: Google Drive folders are a later-phase exploration item, not a
  current feature. The experimental Preferences add action is not supported.
  No phase number is assigned.
- RM-9: `flp-parser-portable` is a required check on `main` (implemented
  2026-12-16). Required checks are documented in DEVELOPMENT.md
  (branch-protection section and Foundation checks table).
- RM-10: Phase 5 slices are NOT accepted as-is. The notes improvements are
  pulled into scope NOW: rich formatting, full-text search inside notes,
  revision/version history, journal-entry delete. Phase 5 acceptance is held
  until the notes work lands (plan PR #539, open at time of writing).
  NQ-1..NQ-13 remain OWNER decisions and are not decided here.

## 2. Board and workflow

- BW-1a: Archived projects disappear from the default active Board lanes.
  There is a separate Archive view. Archived is a reversible flag, with an
  explicit Archived filter/view.
- BW-1b: Library follows the Board. Archived projects disappear from
  default active Library results, with a separate Archive view. Archive
  counts stay separate from active totals.
- BW-2: Quick-field dispositions stay as-is. normal, abandoned, and
  deprecated are separate creative states, distinct from Archived. Archived
  remains the single cancelled-like status.
- BW-3: The built-in Finalized stage is protected from deletion. Rename is
  allowed. Only Finalized counts as ready. Custom stages cannot become
  terminal.
- BW-4: DEFERRED to the Astra batch (pagination beyond the 100-card cap).
  Not decided here.
- BW-5: Partly decided, partly deferred. Decided: desktop gets pointer drag
  plus touch drag; phone/narrow layouts are touch-only; the movable unit is
  a card. Deferred to Astra: the rest of the touch-interaction question.

## 3. Library, Project Detail and workspace

- LP-1: The route addresses the stable logical project. The selected
  version/location is explicit state. "versions" and "locations/aliases" are
  distinct concepts. Old file-based links redirect to the matching
  project/location.
- LP-3: Project Detail is the main place to edit note, journal, and tasks.
  The Board keeps only a quick shortcut.
- LP-4: DEFERRED to the Astra batch (global activity/journal feed). Not
  decided here. The per-project timeline stays.
- LP-5: Journal entries can be deleted. Revision history is kept for the
  user, and the user can also delete from history.
- LP-6: Library is root-scoped by default: one scan root at a time. An
  explicit multi-root view appears only if cross-root browsing becomes a
  real need.
- LP-7a: Project artwork is COPIED into the app (owned copy), not a
  local-file reference.
- LP-7b: Embedded FLP artwork stays behind a separate bounded parser spike.
  No current-scope promise. Artwork remains user-assigned local images for
  now.
- LP-8: One shared image-asset policy covers project artwork AND release
  covers. Release-cover profile FC-1..FC-9 (see the streaming album-cover
  standards record, merged #518): exactly 3000x3000, 1:1 square, JPEG
  `.jpg` only (not `.jpeg`), RGB/sRGB 24bpp with no alpha, no embedded
  ICC/orientation metadata, under 10,000,000 bytes, 300 DPI SHOULD and at
  least 72 DPI MUST if DPI metadata is present, no upscaling, human content
  checklist. Library rows show display-only artwork; no quick-assign
  shortcut unless proven useful later. Thumbnail/cache behavior and
  removal-confirmation wording are NOT decided; they stay open follow-ups
  and no values are invented here. RL-9a softens the FC rejection stance
  (see below): cover validation is advisory guidance, not an upload block.
  This record annotates beside #518 rather than rewriting it.
- LP-9: Keep 50 timeline entries per page and the 500-row journal read
  bound as accepted v1 limits. Revisit only on paging friction.
- LP-10: Keep the root-relative path policy. Wording fix only: "full
  distinguishing root-relative path", so it cannot read as an absolute
  path.

## 4. Releases, albums and genre/tags

- RL-1: DEFERRED to the Astra batch (Releases tab). Not decided here.
- RL-2a: First slice is title plus kind only
  (album/ep/soundtrack/collection). Description, target/actual date, and
  other metadata are deferred.
- RL-2b: Release notes are plain text with a stated length bound for v1.
  Rich text is deferred. The exact bound is NOT decided; it stays open.
- RL-2c: Automatic 1..N numbering from order for v1. An optional manual
  display number is kept only if needed. Stable rank controls order.
- RL-4: An archived album follows BW-1a/BW-1b: it disappears from active
  release views and the Board album filter, goes to Archive, is
  unarchivable, and is excluded from active readiness totals. Inside
  Archive it may show readiness normally.
- RL-5: Durable user-chosen pointers: current/master FLP per logical
  project, final export PER PROJECT (not per album track), chosen album
  version per release track. Never infer "current" from mtime or filename.
  "Make current" persists; it is not just a URL parameter.
- RL-6: Copy user-authored current state including current journal text AND
  its revisions. Immutable observed activity history stays scoped to the
  source and does not copy. An album-track branch enters the same album as
  a version under P8-D5. Other album-flag copy behavior belongs in the
  preservation matrix.
- RL-8: User-facing concepts, badges, and filter labels stay separate and
  typed as Album, Genre, Tags, even if storage is shared.
- RL-9a: NO optional Apple-first 4000x4000 export mention. The app
  recommends 3000x3000 as the streaming standard, guides/orients the user,
  must NOT reject other resolutions, and must NOT block adding album art
  (artwork may not be finalized). Cover validation is advisory guidance,
  not an upload block. Reconciled with #518 as an annotation, not a
  rewrite (see LP-8).
- RL-9b: Guidance-only for v1. No opt-in cover fix/conversion flow now;
  later only on real need, under #518 constraints (explicit user-confirmed
  crop, no upscaling, new derived copy, original kept, never silently
  convert).

## 5. Audio exports, playback and media

- AU-1: v1 keeps selected local NTFS roots with explicit media-read grants.
  External export folders are a separate reviewed expansion (native-picker
  grant plus review).
- AU-2: Format-based allowlist only: WAV PCM, MP3, FLAC. No new numeric
  limits (size, duration, sample rate, channels). The existing 4 GiB
  exclusion stays.
- AU-3: One-global-stream and bounded single-range principles are accepted
  now. Final numbers come after representative synthetic master
  measurements. Document what the browser decoder cannot enforce.
- AU-4: Explicit per-root audio-read toggle, off by default for new and
  existing roots, with a clear explanation and a one-time prompt on first
  audio use. Revoking stops playback but preserves export rows and
  association history.
- AU-5: A dedicated Rust-protocol ADR and opaque-query transport are
  approved. Require packaged plus development origin tests plus installed
  WebView2 evidence. The generic asset protocol remains rejected.
- AU-6: Show all candidates with an explicit "unreviewed" state,
  recency-ordered suggestions. Confirm, reject, or ignore. Never hide or
  classify by name alone.
- AU-7: Discovery stays metadata-only. Duration, sample-rate, and channel
  values come only via a bounded fixed-prefix header at explicit confirm or
  play, or via a reviewed metadata action, with fixed unsupported outcomes.
- AU-8: Keep the fail-closed refusal for hardlinked exports in v1. A
  separate reviewed policy with explicit user confirmation applies only if
  a legitimate workflow needs hardlinked exports.

## 6. Backup, restore and data lifecycle

- BR-1: Keep never-overwriting-live safety. Add native backup-now and
  guided restore (validate into a fresh location, explicit switch/relaunch,
  preserve originals).
- BR-2: Keep pre-migration backups. Bounded retention (recent N plus one
  per schema version). Manual portable backup/export excludes tokens,
  logs, and private paths.
- BR-3: One owned app-data asset store with content hashes. An asset
  manifest is part of backup/restore validation. Restore goes into a fresh
  location. Missing assets show a placeholder plus a clear warning; the
  database restore is not blocked.
- BR-4: Explicit export format and local delete flow with clear
  scope/confirmation. Show the sync category list and exclusions (paths,
  audio, FLPs, tokens) before Drive is enabled.
- BR-5: Keep immutable history until storage measurements justify a policy.
  Pruning is a separate reviewed maintenance operation that never rewrites
  or deletes the current good snapshot.

## 7. Parser, FLP versions and dependencies

- PP-1: The experimental flag stays off until genuine era-representative
  saves and GUI expectations exist. Promotion is an explicit versioned
  capability with a written per-era checklist, not an env var.
- PP-2: Do not guess pre-11.5 encoding. Collect era representatives
  25.2.4.5242 and 26.1.1.5547 before promoting their eras. DECIDED
  (owner voice call 2026-12-16 11:44 BRT): older FL versions DO matter to
  the owner's real projects (FL20, FL21, FL22, FL23 in use), so era
  coverage investment for FL20-23 plus the pending representatives is
  approved, within the existing guardrails. Nuance (owner voice call
  2026-12-16 11:45 BRT): his existing FL20-23 project files can serve as
  era fixtures; parser tests need only the .flp file (parser plus PyFLP
  oracle read the file directly), so no old FL Studio install is required.
  FL Studio is only needed to generate a NEW save in that version, which
  he will NOT install.
- PP-3: One field-backed slice at a time with preregistered genuine
  fixtures, in this DECIDED order (owner voice call 2026-12-16 11:47
  BRT; the order does not matter to the owner): 1. automation
  targets/curves/placement, 2. MIDI summaries, 3. mixer
  effects/routing/nested plugins, 4. richer arrangements/duration, 5.
  generator names for other eras. A separate thread is speccing slice 1
  (automation).
- PP-4: The owner wants installed-plugin discovery: the app identifies
  which plugins the user has installed on the computer. SECURITY.md forbids
  loading VST/native DLLs, so discovery must be inventory-based with no
  binary loading, under a separately reviewed normalization/inventory
  design. Alias merging is NOT decided; it stays open.
- PP-5: Sample reports stay ephemeral and non-authoritative. Each expansion
  needs a separate explicit grant plus design review. Never claim FL Studio
  resolver semantics.
- PP-6: One shared status/provenance/confidence contract applies wherever a
  value is shown. Manual data is visually distinct from extracted data.
  Never put an extracted seal on an inference.

## 8. Sync and PWA

- SP-1: Provider encryption baseline for v1: Drive app-data with minimized
  payloads. Paths, audio, FLPs, tokens, and logs never sync. Client-side
  E2E encryption is a later option, not foreclosed.
- SP-2: A field-by-field syncable classification plus conflict rules comes
  before Phase 12 (formerly Phase 11) OAuth. Work-session/activity history
  sits behind an explicit preview with per-category opt-out. Never sync
  paths, raw audio, FLPs, tokens, or logs.
- SP-3: Measure synthetic 10k/100k operation replay first. Preserve
  unresolved conflict copies. Use a conservative explicit
  device-retirement window. Never auto-delete under uncertainty.
- SP-4: The iPhone PWA supports the FULL Board, not browse/preview-only:
  full Board, notes, tasks, journal, and release editing offline with
  foreground sync.
- SP-5: Artwork and audio previews stay desktop-local for now (v1). PWA
  content scope is exactly the Drive-synced subset. SP-4 full-Board editing
  applies to that subset only.

## 9. Design, visual system and accessibility

Decided items are recorded in the relevant docs below. Design-reference and
visual-unification-guide files under `docs/design/` and
`docs/review/visual-unification-guide/` are NOT edited here; they belong to
the Astra batch thread.

- DS-2: Six tabs - Library, Home, Plugin, Board, Preferences,
  Releases/Albums - each its own tab. Project Detail opens by click in
  Library and Board. No Project tab. This replaces the four-tab proposal.
- DS-6b: ONE window only for v1. Multi-window is a separate reviewed
  expansion only on real need.
- DS-7b: The owner approves each new icon personally via screenshots.
- DS-9: ONE theme only for the foreseeable future, dark-only. No light
  mode is scheduled.
- DS-10: The 19 accessibility findings plus rendered checks (axe,
  keyboard, screen-reader/NVDA, forced-colors, reduced-motion, installed
  Luna evidence) are a required program landing with each touched
  component, closing before new UI-heavy phases and before public release.
  Installed WebView2/NVDA plus rendered contrast evidence is recorded
  separately from component tests.
- DS-12a: State matrices already specified (Board, Library, Detail, visual
  guide) are complete for current surfaces. Home, Preferences,
  startup, and fatal-error states are covered by separate implementation
  steps. Artwork loading/error states stay deferred with artwork. Revisit
  only when new surfaces or artwork ship.
- DS-12b: Invalid/empty project ID is distinct from missing/unknown/deleted
  ID, each with clear return actions. The guide's other Detail states are
  preserved.
- PD-1: Telemetry and crash reporting stay absent. Any later support
  diagnostics are limited to explicit local, previewed export of
  already-redacted logs, with no automatic upload. Export must exclude
  paths, project notes, parser payloads, and plugin state.
- Deferred to the Astra batch (not decided here): DS-1, DS-3a, DS-3b, DS-4,
  DS-5, DS-6a, DS-7a, DS-8a, DS-8b, DS-8c, DS-13.

## 10. Deliberately left open or deferred (no values invented)

- BW-4 (100-card-lane browsing beyond the cap): deferred to Astra.
- BW-5 remainder (touch interaction beyond the decided pointer/touch split):
  deferred to Astra.
- LP-4 (global activity/journal feed): deferred to Astra.
- RL-1 (Releases tab placement and first views): deferred to Astra.
- DS-1, DS-3a, DS-3b, DS-4, DS-5, DS-6a, DS-7a, DS-8a, DS-8b, DS-8c, DS-13:
  deferred to Astra.
- ~~PP-2 older-FL coverage question~~: DECIDED 2026-12-16 11:44 BRT (voice call) - FL20-23 matter; coverage investment approved.
- ~~PP-3 slice order~~: DECIDED 2026-12-16 11:47 BRT (voice call) - automation, MIDI, mixer effects, arrangements/duration, generator names; separate thread speccing slice 1.
- PP-4 alias merging: open.
- LP-8 thumbnail/cache behavior and removal-confirmation wording: open.
- RL-2b exact length bound: open.
- NQ-1..NQ-13 (notes follow-ups in plan PR #539): owner decisions, not
  decided here.
- FLP_PARSER.md lines 62-64 and ADR-002 lines 73-75 wording: left
  untouched in this PR; PR #538 is merged.
