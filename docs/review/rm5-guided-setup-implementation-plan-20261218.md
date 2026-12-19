# RM-5 guided first-run setup implementation plan

Update 2026-12-19: after this plan's 2026-12-18 baseline, Gui approved
`analysis-jobs` as a default feature. Media playback remains disabled by
default, and this decision does not change the guided-setup scope below. See
the [owner decision](owner-decisions-20261219.md).

Status: **Draft implementation plan for owner review. Docs-only; no product
code, migration, dependency, fixture, or existing-doc rewrite is included in
this change.**

Date: 2026-12-18. Baseline: `main` at
`7af6c21552351689c5044d32d49bcc0afefc2006` (PR #604). This plan was drafted
at `7750d33219c99b912e9429e963b25ce1b4619355` (PR #596), rebased onto
PR #597, which enabled `scan-console` in the default desktop build (the
statements that depended on the old default were corrected on that rebase:
D7, Section 2, Slice 7, OQ6, Section 8), rebased again onto PR #599,
which removed the unsupported Drive add action (no plan statement changed;
D5 already recorded that action as not supported), and rebased again onto
PR #604, which shows stage and progress editors directly on board cards
(no plan statement changed; the plan does not depend on board card
rendering). Planning authority:

- Owner decision 2026-12-16 (RM-5) in
  [`owner-decisions-20261216.md`](owner-decisions-20261216.md): "First run is
  an introductory guided setup, step by step (folders, paths, scanner). The
  app does NOT open ready to use. Settings are saved for later opens."
- The same decision restated in [ROADMAP.md](../../ROADMAP.md),
  [`PHASE_2_EXECUTION_PLAN.md`](../PHASE_2_EXECUTION_PLAN.md), and
  [`phase-gate-status-note.md`](phase-gate-status-note.md) (Sections 7-8 and
  the open-items list, which also records "RM-5 first-run guided setup
  implementation details/activation timing" as still open).
- The original RM-5 question and its context (opt-in desktop features,
  feature-disabled default build) in
  [`owner-open-questions-20261215.md`](owner-open-questions-20261215.md)
  Section RM-5.

This plan does not re-decide RM-5. Section 1 lists only points already
decided on record. Section 6 lists product questions that are genuinely open;
each implementation slice that depends on one says so, and no slice may
silently answer an open question by building it.

## 1. Already decided (do not re-decide)

| # | Decided point | Source |
| --- | --- | --- |
| D1 | First run is an introductory guided setup, step by step: folders, paths, scanner. | RM-5, owner-decisions-20261216 |
| D2 | The app does not open ready to use on first run (today a fresh install opens Home; that is the gap this plan closes). | RM-5; current behavior in `StartupRouter` |
| D3 | Settings chosen in setup are saved and persist across later opens. | RM-5 |
| D4 | First public release is Windows-only (Windows 10 and 11); no macOS/Linux promise. Setup work is desktop-only work. | RM-7 |
| D5 | Local-NTFS-only scope. Google Drive folders are a later-phase exploration item, not a current feature, and the experimental Preferences Drive add action is not supported. Setup must not add a Drive/virtual-drive step. | RM-4, RM-8 |
| D6 | Audio/media reading stays behind a separate explicit per-root grant, off by default for new and existing roots, with its own one-time prompt on first audio use. Setup completion must never imply a media-read grant. | AU-4 |
| D7 | Scanning is enabled by default (PR #597). At this plan's 2026-12-18 baseline, `analysis-jobs` and media features were still opt-in; on 2026-12-19 Gui approved default `analysis-jobs`. Media playback remains disabled, and RM-5 setup slices do not change feature composition. | PR #597; [owner decision 2026-12-19](owner-decisions-20261219.md); RM-5 context; phase-gate-status-note |
| D8 | Accessibility is a required program landing with each touched component: keyboard, focus, labels, announcements, contrast, reduced motion, plus separately recorded installed WebView2/NVDA evidence before public release. | DS-10 |
| D9 | One dark theme only (DS-9). Setup visuals reuse the existing token/frame system; no light-mode work. | DS-9 |
| D10 | The existing inline Preferences onboarding (accepted for the Phase 2 P2-01 criterion) stays as the ongoing folder-settings surface. RM-5 adds the pre-first-use guided flow; it does not delete or replace Preferences management. | Phase 2 acceptance record; ROADMAP |
| D11 | Removing a scan root never deletes source files, and paths stay out of diagnostics/logs. Setup reuses the existing root commands and their guarantees. | Issue #35/#34 contracts |
| D12 | One coherent, revertible concept per PR; migration and UI work land as separate slices (Section 5). | DEVELOPMENT.md working agreement |

Explicit non-goals for every slice in Section 5:

- No auto-updater, telemetry, crash reporting, sync, PWA, or installer
  identity change.
- No new scan/parser/media capability; the scanner step uses whatever the
  running build already supports and says so honestly when it does not (the
  existing feature-disabled Library panel is the precedent).
- No phase-status or acceptance change. RM-5 implementation does not accept
  any phase and leaves every unrelated issue exactly as it is, including
  [issue 399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399).

## 2. Current state at the baseline (verified)

- **Startup.** `apps/client/src/app/StartupRouter.tsx` loads only the
  startup-view preference before creating the hash router. With no explicit
  hash route it navigates to the saved startup view; the database default is
  `home`, so a fresh install opens Home (`pages.tsx`, `HomePage`). An explicit
  deep link skips the startup-view read entirely (pinned by
  `StartupRouter.test.tsx`). Loading and load-error states already exist,
  including a focus-managed error panel with retry and "open home".
- **Settings storage.** Migration `001_local_settings.sql` creates the
  singleton `app_settings` table with one constrained column,
  `startup_view`. There is no first-run/completion state anywhere: no column,
  no IPC command, no client route or component.
- **Folder settings.** `ScanRootsManager` (Preferences) already implements
  the full folder journey on `PlatformPort`: native picker
  (`pickScanRootDirectory`), add, rename, enable/disable, remove with
  confirmation, and the AU-4 media-read toggle, each persisted immediately
  through its own native command. Its empty state ("no folders yet. add one,
  then open library to run its first scan.") is the current inline
  onboarding.
- **Scanner.** Library scanning runs behind the `scan-console` Cargo
  feature, which the default build now includes (PR #597);
  `get_scan_console_state` still reports capability truthfully per build
  and runtime, and Library keeps its honest disabled/unavailable panels
  for builds or runtimes without scanning. Setup's scanner step sits on
  this boundary; see open question OQ6.
- **IPC pattern.** Every preference command follows one shape: schema-version-1
  envelope, exact typed arguments, Tauri permission file
  (`apps/desktop/src-tauri/permissions/`), capability entry
  (`capabilities/main.json`), handler in `apps/desktop/src-tauri/src/lib.rs`,
  a `PlatformPort` method with strict response parsing, a fake-platform
  implementation, and boundary assertions in `tests/desktop-boundary.test.mjs`.
  A setup-state command would follow the same shape (Slice 3).

## 3. User flow (proposed shape; open questions marked)

1. **Launch, state unknown.** While the setup state loads, the existing
   startup loading panel shows. No shell renders from a guessed state, and
   (subject to OQ4) no deep-linked page renders either.
2. **Setup required.** The guided flow opens instead of Home:
   - **Welcome/intro:** one short panel saying Fruitboard browses local
     project files, leaves them unchanged, and will ask for folders next.
     No account, network, telemetry, or consent-to-sync step exists.
   - **Folders:** the native picker adds a local NTFS folder through the
     existing add command (picker cancel returns here with nothing saved).
     Adding more folders repeats the same step. Whether rename/enable
     controls also appear here is OQ9; the minimum to leave this step is
     OQ2.
   - **Paths review:** the added folders are listed with path, enabled
     state, and availability, reusing the existing root vocabulary. This
     step changes nothing new; it confirms what the persisted commands
     already saved.
   - **Scanner:** explains that Library scans the enabled folders, and
     reflects the running build truthfully: scan available, or
     feature-disabled in this build with the same honest wording as
     Library. Whether setup itself can start a first scan is OQ6.
   - **Finish:** writes the completion marker (Slice 2/3 contract) and
     enters the app at the saved startup view, or Home when none was
     chosen (see OQ5). A failed completion write keeps the user in setup
     with a retry; added folders stay saved either way.
3. **Setup complete (later opens).** Startup behaves exactly as today:
   saved startup view wins with no hash route; explicit deep links are
   preserved. Setup does not reappear unless a future versioned setup runs
   (OQ7).
4. **Interrupted setup.** Closing the app mid-setup writes no completion
   marker, so the next launch returns to setup (D2). Folders already added
   are already persisted settings (D3), so resume shows them in the review
   step rather than starting over. Whether an explicit skip/defer that
   marks setup done without folders may exist is OQ3; the startup-error
   panel's existing "open home" escape must not silently become that skip
   (see Section 4).

Each step's mutations are the real, immediately persisted settings via the
existing commands; only the completion marker is written at Finish. A
draft-local copy of folder settings that commits at Finish is rejected as
the default approach because it would duplicate the persisted, tested
`ScanRootsManager` semantics (picker cancel, overlap conflict, removal
keeps files) behind a second implementation. Slice 1 records this choice
formally; changing it requires an owner decision, not a silent build-time
choice.

## 4. States and transitions

`StartupRouter` gains a setup gate before the existing startup-view logic.
The setup state itself is owned by the native database (Slice 2/3 contract);
the client never infers completion from "no scan roots" or any other local
heuristic.

| State | Entry condition | User sees | Exit |
| --- | --- | --- | --- |
| `loading` | Launch; setup state not yet read | Existing startup loading panel | Setup-required, ready, or load-error (below) |
| `setup-required` | Marker absent | Guided flow (Section 3), current step held client-side only | Finish writes marker -> `ready`; app close -> next launch re-enters here |
| `setup-load-error` | Setup-state read fails | Focus-managed error panel (existing pattern: heading focus, retry, no diagnostics, saved data unchanged) | Retry -> `loading`; any "open home" escape only if OQ3/OQ4 decide it, and it must not write the marker |
| `ready` | Marker present | Existing startup-view routing, unchanged | Normal app use |
| `completing` | Finish pressed | Busy/disabled Finish control with live status | Success -> `ready` at startup view/Home; failure -> stays in setup with retryable error, saved folders untouched |

Invariants for every slice:

- No shell renders while state is `loading`, `setup-required`, or
  `setup-load-error` (subject only to the OQ4 deep-link decision).
- The marker is written exactly once per completion, by one native command,
  after the user's choices are already persisted by their own commands.
- A failed or malformed setup-state response is an internal/unavailable
  error through the existing envelope vocabulary, never a silent "ready"
  and never a silent "required".
- Step position is session state only. Relaunch always resumes at the first
  step, with persisted folders visible in review; persisting step position
  is out of scope unless Slice 1 records a reason.

### Storage and IPC contract sketch (locked in Slice 1)

Baseline migrations run `001`..`030`, so the next migration is `031` at
implementation time (re-check open PRs for a `031` claim before starting,
following the numbering notes in `crates/storage-sqlite/src/migrations.rs`).

- **Storage:** one new nullable column on the `app_settings` singleton
  (for example `guided_setup_completed_at_ms`), STRICT table, no new table.
  Whether a setup-version value also rides along is OQ10. Fresh-install vs
  upgrade behavior is OQ1 and must be pinned by tests either way; note that
  a brand-new database runs the whole migration chain in one transaction,
  so "backfill on upgrade" cannot be expressed by migration SQL alone
  without also marking fresh installs — Slice 1 must choose a mechanism
  (post-migration open-time rule, marker semantics derived from existing
  rows, or another recorded rule) and Slice 2 must test all three of:
  fresh install, upgrade from the pre-setup schema, rollback on failure.
- **IPC:** `get_guided_setup_state` and `complete_guided_setup` commands in
  the schema-version-1 envelope, mirroring `get_startup_view` /
  `set_startup_view` exactly: request structs in `lib.rs`, handler
  registration, `permissions/preferences.toml` (or a new permissions file
  if the owner prefers), one `capabilities/main.json` entry each,
  `PlatformPort` methods with strict parsers in
  `apps/client/src/platform/contracts.ts`, Tauri transport in `tauri.ts`,
  fake implementations in `fake.ts`. The setup payload carries only the
  completion state/version enum — never paths; folder data keeps flowing
  through the existing scan-root commands.
- **Backup/restore:** the marker lives in `app_settings`, so it travels
  with database backup/restore by construction (BR-1/BR-2 rules unchanged).
  Slice 2 tests prove a restored completed database does not re-run setup;
  OQ10 confirms that is the wanted behavior for a fresh-machine restore.

## 5. Ordered implementation slices

Each slice is one coherent, revertible PR (D12):
issue -> branch -> focused commits -> PR -> updated-head checks -> owner
review. Before every slice, re-read the then-current `main`, check open PRs
for owned files and migration-number claims, and record the owned
files/worktree, the exact source boundary, the build-cache path and its
single owner, and the disk-space preflight in the task handoff (AGENTS.md /
DEVELOPMENT.md rules). Docs-only slices state that no local build is needed;
code slices rely on exact-head CI for unchanged code and never treat CI as
installed-app evidence.

### Slice 1: Owner decisions and contract lock (docs only)

- **Purpose:** answer the Section 6 questions that block later slices
  (minimum OQ1, OQ2, OQ3, OQ4, OQ6, OQ10) and lock the storage/IPC contract
  from Section 4 in an ADR, so no implementation slice invents product
  behavior.
- **Files:** new `docs/adr/011-guided-first-run-setup.md` (next ADR number
  at the time), an ADR-index row in `docs/adr/README.md`, and annotation
  updates in `DATA_MODEL.md` / `ARCHITECTURE.md` only where they describe
  `app_settings` or startup commands.
- **Preconditions:** owner answers recorded; no code change in this slice.
- **Tests/evidence:** `docs-policy` CI on the PR head; link check via the
  normal docs lint (`pnpm lint:docs`). No local Cargo/client build.
- **Non-goals:** no schema, command, or UI code; no status change in
  ROADMAP/phase-gate docs beyond what the owner asks to record.

### Slice 2: Storage marker and migration

- **Purpose:** persist setup completion in `app_settings` with the fresh /
  upgrade / rollback semantics locked in Slice 1.
- **Files:** `crates/storage-sqlite/migrations/031_*.sql`,
  `crates/storage-sqlite/src/migrations.rs`,
  `crates/storage-sqlite/src/lib.rs` (read/write completion state next to
  `startup_view()` / `set_startup_view()`), `DATA_MODEL.md`.
- **Preconditions:** Slice 1 merged; migration number re-verified against
  open PRs; storage preflight run before any heavy build (30 GiB reserve,
  one named owner for the reusable validation cache).
- **Tests/evidence:** storage tests in the existing style
  (`open_with_migrations` fixtures): fresh database starts incomplete;
  pre-setup-schema database upgrades to the Slice 1 rule; failing migration
  rolls back with schema/version unchanged; marker survives close/reopen
  and backup/restore; `migration` and `rust-portable` CI green on the head.
- **Non-goals:** no IPC command, no client change, marker unread by the app
  (inert), following the established "adapter inactive until its slice"
  pattern.

### Slice 3: Native commands and client platform contract

- **Purpose:** expose setup state read/complete end to end behind
  `PlatformPort`, still with no visible behavior change.
- **Files:** `apps/desktop/src-tauri/src/lib.rs` (requests, handlers,
  registration), `apps/desktop/src-tauri/permissions/*.toml`,
  `apps/desktop/src-tauri/capabilities/main.json`,
  `apps/client/src/platform/contracts.ts` (types + strict parsers),
  `apps/client/src/platform/tauri.ts`, `apps/client/src/platform/fake.ts`
  (including the pending/failing stub sets), `tests/desktop-boundary.test.mjs`,
  `ARCHITECTURE.md` / `SECURITY.md` command-boundary notes.
- **Preconditions:** Slice 2 merged. Note the known ripple: adding
  `PlatformPort` methods breaks every test-local platform literal; the
  slice owns updating them (the `pendingScanRootMethods` /
  `failingScanRootMethods` shared-stub pattern is the precedent).
- **Tests/evidence:** Rust handler tests in the `lib.rs` style (exact
  envelope, malformed/future payloads rejected, no path-bearing values);
  client contract tests (`tauri.test.ts` style); boundary test updated for
  the two new permissions; `client`, `rust-portable`, and `security` CI
  green on the head.
- **Non-goals:** `StartupRouter` unchanged; fake-platform default must
  report setup-complete so existing UI tests keep their current meaning
  until Slice 5 deliberately flips the scenarios it owns.

### Slice 4: Guided-setup UI component (not yet wired to startup)

- **Purpose:** build the step-by-step flow as a renderable component on the
  fake platform: welcome, folders (native-picker add through the existing
  commands), paths review, scanner explanation, finish/error states, with
  DS-10 behavior per component (D8) and dark-token styling only (D9).
- **Files:** new component under `apps/client/src/app/` (name locked in
  Slice 1), its test file, minimal additions to `apps/client/src/styles.css`
  consuming semantic tokens, and — only if needed to avoid duplicating the
  add-folder flow — a small extraction shared with `ScanRootsManager`.
  Extraction must not change Preferences behavior (its tests are the
  regression net).
- **Preconditions:** Slices 1-3 merged; OQ2/OQ3/OQ6/OQ9 wording and minimums
  locked. Component is exported for tests but not routed (no user can reach
  an unfinished flow).
- **Tests/evidence:** component/a11y tests with fake adapter: picker
  cancel saves nothing, overlap conflict message, finish writes marker
  once, completion failure keeps saved folders and offers retry, keyboard
  traversal and focus per step, axe clean at desktop and narrow widths,
  screen-reader announcements for step changes and errors. Rendered
  desktop/narrow captures under `docs/review/` following the issue-35
  evidence convention, labeled fake-adapter (not installed-app) evidence.
- **Non-goals:** no router or `StartupRouter` change; no Preferences
  redesign; no media-grant UI (D6/OQ8).

### Slice 5: Startup gating

- **Purpose:** make first run real: `StartupRouter` reads setup state
  before startup view and drives the Section 4 states, then hands off to
  the existing ready routing after completion.
- **Files:** `apps/client/src/app/StartupRouter.tsx` (+ its test file),
  `apps/client/src/app/router.tsx` only if a setup route is the locked
  design, fake-platform defaults revisited, `DEVELOPMENT.md` startup
  description.
- **Preconditions:** Slices 1-4 merged; OQ4 (deep links) and OQ3 (error
  escape) locked. Decide explicitly whether the gate is pre-router (like
  today's loading/error panels) or a route; the pre-router gate matches
  the existing loading/error precedent and preserves hash deep-link
  semantics for completed users.
- **Tests/evidence:** updated/new `StartupRouter` tests: incomplete ->
  setup renders and shell does not; complete -> byte-for-byte today's
  behavior (saved startup view, explicit deep link preserved); load error
  -> focused error panel, retry recovers, no diagnostic leakage;
  completion -> lands on startup view/Home; relaunch mid-setup returns to
  setup. Existing startup-view tests keep passing with completed fake
  defaults. `client` CI green on the head.
- **Non-goals:** no re-run/reset entry point (Slice 6, only if OQ7 says
  yes); no startup-view enum change.

### Slice 6: Re-entry (if decided), harness updates, and installed evidence

- **Purpose:** close the operational loop: re-running setup from
  Preferences if OQ7 decided yes, plus every non-UI consumer of fresh
  databases, plus real installed-app proof.
- **Files:** Preferences surface (`pages.tsx` / `ScanRootsManager` area) if
  re-entry exists; `scripts/windows-foundation-smoke.ps1` fresh-profile
  flow (it currently sets and verifies the startup view on a fresh
  database and will now meet the setup gate — the harness must complete
  setup through the real commands or the slice must record why the smoke
  legitimately bypasses it); foundation-smoke docs
  (`docs/review/issue-18/`); any e2e/test fixture that constructs a fresh
  `PlatformPort` and expects Home.
- **Preconditions:** Slice 5 merged; heavyweight/installed work scheduled
  alone in its exclusive window with the storage preflight recorded.
- **Tests/evidence:** `windows-foundation` / `windows-packaging-smoke` CI on
  the head; installed journey on a fresh profile (first launch -> setup ->
  add synthetic root -> finish -> close/reopen lands on saved view, setup
  does not reappear); upgrade journey (pre-setup database opens normally
  per OQ1); interrupted-setup relaunch journey; DS-10 installed
  WebView2/NVDA + rendered contrast/reduced-motion evidence recorded
  separately from component tests. Evidence (installers, logs, captures)
  stays outside compiler caches with provenance recorded.
- **Non-goals:** no performance qualification claim; no release/signing
  work (RM-7 deferral stands).

### Slice 7 (conditional): Remaining feature activation timing

- **Purpose:** only if the owner separately decides to activate
  analysis/media features in the default build. Scanning activation is no
  longer conditional — it landed in the default build via PR #597 before
  this plan was rebased. This slice is not part of the RM-5 minimum:
  Slices 1-6 deliver guided setup truthfully on the standard build, with
  each capability reported as-is.
- **Preconditions:** explicit owner activation decision with its own
  qualification evidence requirements; never bundled into Slices 2-6.
- **Tests/evidence:** whatever the activation decision specifies, on its
  own PR heads; the setup scanner step's wording/behavior is updated in
  the same slice that flips the capability, never before.

## 6. Open product questions (owner decisions, not made here)

Nothing in this section is decided by the plan. "Recommendation" entries
are conditional suggestions for Slice 1 to accept or reject; the blocking
slice is the first slice that cannot be built correctly without the
answer.

| # | Question | Options / recommendation | Blocks |
| --- | --- | --- | --- |
| OQ1 | Existing installs upgrading to a setup-capable build: are they grandfathered as already set up, or must they complete guided setup once? | (a) Grandfather every pre-existing database (they already passed their first run pre-RM-5; D3 promises saved settings persist). (b) Require setup only when no scan root exists yet. (c) Require setup for everyone once. Recommendation: (a), with (b) as fallback if the owner wants root-less installs guided. Mechanism must be pinned per Section 4. | Slices 1-2 |
| OQ2 | Minimum to finish: must at least one enabled scan root exist, or may setup finish with zero folders? | (a) At least one enabled local NTFS root (matches "folders, paths, scanner" as a usable-app gate). (b) Zero allowed; Library/Preferences empty states already handle it. Recommendation: (a) if setup is mandatory, (b) only together with an explicit skip (OQ3). | Slices 1, 4 |
| OQ3 | Skip/defer/exit: can the user leave setup unfinished and use the app (with setup returning next launch), and does the startup-error panel keep an "open home" escape? | (a) No skip; closing the app is the only exit and relaunch resumes setup (strict D2 reading). (b) Explicit "later" that uses the app but re-asks next launch, without writing the marker. (c) Explicit skip that writes the marker. Recommendation: (a) or (b); (c) contradicts D2 unless the owner re-reads it. | Slices 1, 4-5 |
| OQ4 | Deep links during incomplete setup: explicit links (for example `#/board`) today skip the startup-view read. Does setup gate override them? | (a) Setup wins over every hash route until complete (preserves after completion). (b) Deep links bypass setup (shell reachable pre-setup). Recommendation: (a); (b) makes D2 unenforceable and complicates every page's empty-state assumptions. | Slices 1, 5 |
| OQ5 | Should setup include the startup-view choice (Home/Library/Board/Preferences) or leave the `home` default for Preferences later? | (a) Include it as the final step (one screen, already-validated control in `StartupViewPreference`). (b) Omit; finish lands on Home. Recommendation: (b) for the smallest first-run flow, unless the owner wants the choice made while the user is oriented. | Slices 1, 4 |
| OQ6 | Scanner step content and remaining activation timing: does setup start a first scan, merely explain/enable roots and hand off to Library, or show build-capability status? Scanning activation in the default build is settled (PR #597); when (if ever) do analysis/media features follow? | Step behavior recommendation: explain + truthful capability status + hand off to Library; starting a scan from setup is a separate decision (job lifecycle, cancellation, progress surface). Analysis/media activation timing: separate owner decision (Slice 7). | Slices 1, 4, 7 |
| OQ7 | Re-entry: should Preferences offer "run guided setup again" (and should a future setup version re-trigger it)? | (a) No re-entry in v1; Preferences remains the management surface (D10). (b) Preferences button that clears/re-runs setup. Recommendation: (a) until real need; recorded here so Slice 6 does not guess. | Slices 1, 6 |
| OQ8 | Should setup ask for the per-root audio/media-read grant? | AU-4 already decided the grant is separate, off by default, prompted on first audio use (D6). Recommendation: keep it out of setup and confirm. | Slice 1 (confirm) |
| OQ9 | Folder-step depth: add-one-then-next vs add-multiple loop; rename/enable/remove controls inside setup or deferred to Preferences? | Recommendation: multiple adds loop, no rename/remove in setup (review step shows name/path/enabled; management stays in Preferences per D10). Enable toggles only if the scanner step needs a disabled-root warning. | Slices 1, 4 |
| OQ10 | Marker shape and restore semantics: timestamp only, or timestamp + setup version? Does a backup restored onto a fresh machine skip setup because the marker traveled with the database? | Recommendation: timestamp plus a small integer setup version (cheap now, avoids format guessing later); restored-completed skipping setup is the designed consequence of device-local DB storage and should be confirmed explicitly. | Slices 1-2 |

## 7. Risks and compatibility notes

- **Migration-number collision.** `031` is free at this baseline but open
  PRs claim numbers routinely (see the ledger comments in
  `migrations.rs`). Slice 2 must re-verify and renumber if needed; renumbering after merge is never acceptable because recorded migration SQL is
  compared byte-for-byte on open.
- **Fresh-profile harnesses.** The Windows foundation smoke and any
  fresh-database fixtures that expect an immediate Home/startup-view flow
  will meet the setup gate. Slice 6 owns them; discovering them only in CI
  is the main schedule risk.
- **`PlatformPort` literal ripple.** Slice 3's two new methods break every
  hand-written test platform. Budget for the sweep inside Slice 3, using
  the shared stub sets, rather than widening the port with optional
  methods (optional methods would let production clients silently skip
  setup state).
- **Users mid-setup on downgrade/reinstall.** An incomplete marker with
  saved folders must degrade to today's behavior on older builds (they
  ignore the column) and resume setup on the new build; Slice 2 records
  this in the migration header.
- **Accessibility is the long pole.** Each UI slice carries its own
  keyboard/focus/announcement evidence (D8); the installed NVDA pass in
  Slice 6 is scheduled work, not a same-day afterthought.

## 8. What this plan deliberately leaves untouched

- No source, migration, schema, workflow, or existing-doc changes in the
  PR that carries this plan.
- No phase acceptance, roadmap status, or issue-state change; in
  particular
  [issue 399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399)
  (cross-build parser pilot) is unrelated to RM-5, stays open, and is not
  a target of this change.
- Activation of analysis/media features in the default build (Slice 7 /
  OQ6) remains a separate owner decision with its own evidence bar.
  Scanning activation already landed via PR #597 and is not re-decided
  here.
