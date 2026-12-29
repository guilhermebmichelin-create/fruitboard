# Development and delivery

Status: **Active workflow; Phase 0-2 accepted (Phase 2 with known gaps); Phase 3 FLP Intelligence accepted with backlog**

## Working agreement

All product work follows:

```text
issue -> feature branch -> focused commits -> pull request -> CI -> review -> merge
```

Do not develop major features directly on `main`. Do not start a later phase
until the current phase review checkpoint is accepted. A phase may use multiple
small/medium PRs; each PR should represent one coherent concept and remain
revertible.

### Branches and commits

- Branch prefixes: `docs/`, `chore/`, `feat/`, `fix/`, `test/`, `spike/`.
- Include the issue number once issues exist, for example
  `feat/42-scan-root-persistence`.
- Keep formatting/refactors separate from behavior when practical.
- Commit generated lockfiles and migrations; do not commit generated build
  products, local databases, logs, credentials, personal paths, FLPs, or audio.
- Prefer squash merge for one-concept PRs; preserve separate commits only when
  they have lasting review value.

### Pull request requirements

Every PR uses [.github/pull_request_template.md](.github/pull_request_template.md)
and contains:

- summary and motivation;
- related issue;
- focused change list;
- test commands and evidence;
- screenshots/video for visual work, including relevant states and breakpoints;
- known limitations and intentionally deferred work;
- data/migration, security/privacy, accessibility, and documentation impact.

At least one review and all required checks are expected before merge. A PR may
be intentionally experimental only when labeled as a spike, produces a written
decision/result, and does not silently become production architecture.

## Local build and disk-space rules

The agent workflow must budget disk space as a shared resource. The September
2026 audit found about 102 GiB of unique generated files across 24 Rust build
directories. Separate worktrees had accumulated separate compiler caches;
preserving important evidence did not require preserving every intermediate.

The root [AGENTS.md](AGENTS.md) makes these rules part of future agent planning
and prompt generation.

### Cache allocation and scheduling

- Default to one primary development cache (`target/` in the primary checkout)
  and one reusable temporary validation cache per machine. Record the actual
  absolute validation-cache path and owner in the task handoff; do not create a
  fresh long-lived cache for each agent, worktree, or PR.
- Set `CARGO_TARGET_DIR` explicitly for validation tasks. Reuse it sequentially
  with the pinned toolchain and required configuration. A cached executable is
  not proof of its source: record the actual source SHA, build command, and
  binary hash for provenance-sensitive checks.
- Run one heavyweight local build at a time. Never let concurrent tasks write
  to the same target directory. Independent source editing and lightweight
  review can proceed in parallel outside qualification windows.
- Never hardlink-clone a writable Cargo output between worktrees or into
  retained evidence (`fs.link`, `mklink /H`, or an equivalent). Cargo can write
  that shared file identity in place and thereby change historical evidence.
  Reuse the selected cache sequentially with one named owner; make independent
  byte copies for retained binaries and record their provenance and hashes.
- Installed tests retain their existing exclusive host-lock requirements.
  Performance qualification runs alone after build/fixture preparation, with
  other agent, build, and test workloads quiescent.

### Disk preflight

Before a heavyweight build or fixture generation, inspect free space on every
volume used by the checkout, Cargo target, temporary directory, and evidence.
For example, on Windows:

```powershell
Get-PSDrive -PSProvider FileSystem |
  Select-Object Name, Root, @{Name='FreeGiB'; Expression={[math]::Round($_.Free / 1GB, 2)}}
```

Maintain a **30 GiB free-space reserve**, allowing for expected additional build
and evidence output. This is a local workflow reserve, not a scanner performance
budget or acceptance criterion. If capacity is insufficient, first reuse an
appropriate cache, select another suitable local volume, or reclaim verified
obsolete compiler intermediates within the task's authorization. Do not disable
required checks or delete evidence to make a build fit. Report the measured
capacity and concrete remaining blocker if none of those options is available.

Use exact-head CI and source-equivalence evidence to avoid redundant local
builds of unchanged code. Changed PR heads still require their normal checks;
successful CI is not installed-app or performance qualification evidence.

#### Read-only storage preflight

Before a heavyweight build or fixture generation, run the bounded,
read-only preflight with existing, explicit locations:

```powershell
node scripts/preflight-build-storage.mjs --source <checkout> --build <build-output> --cache <cargo-cache> --evidence <retained-evidence> --estimated-output-gib <GiB>
```

`--source` identifies the protected checkout; `--build` identifies the
writable build-output location; `--cache` identifies the one writable Cargo
cache; and `--evidence` identifies retained reports/binaries that must remain
independent. The command creates nothing and writes nothing. It resolves
junctions/reparse points along those four paths before checking relationships:
source/evidence, build/evidence, and cache/evidence overlap fails; a cache
nested below the source checkout is allowed for the normal `target/` layout,
but a cache that contains the source is rejected. Reparses encountered inside
the selected cache are followed only when their targets remain inside that
cache; external or unresolved targets remain uncertain and fail closed.
Unrelated read-only toolchain junctions elsewhere are not blanket-rejected or
recursively scanned.

The report lists available capacity for every relevant volume. Every relevant
volume must retain at least 30 GiB, and the estimated additional output is
charged conservatively to each volume containing a build, cache, or evidence location.
The selected cache is inspected, within the default 100,000-entry bound, for
hardlinked files. A hardlink, unreadable entry, or incomplete scan prevents an
isolated-cache result; an unchecked cache is never certified. Use
`--max-cache-entries` only when the larger bounded scope is understood.

Record the absolute cache path and its single owner in the task handoff before
writing. The preflight does not prove that ownership remains exclusive during
the build, and it does not replace coordination or the existing quiet window
for installed tests and performance qualification.

### Evidence retention and cleanup

Keep fixtures, reports, databases, logs, and binaries retained for evidence in
an explicitly recorded location outside disposable compiler caches. Retain
source/build provenance and hashes; private raw evidence stays outside Git.

At task completion or merge, classify the generated output as active cache,
reusable cache, retained evidence, or obsolete compiler intermediates. Clean up
only verified obsolete intermediates when cleanup is authorized. Preserve the
primary development cache by default. Rebuilding an old cleaned worktree may
take longer; source and evidence must remain intact.

Before deletion, inventory files, verify resolved absolute paths and ownership,
check for active users and reparse points, and record worktree state. Do not
broad-delete temporary folders, entire worktrees, or everything under `target`.
Afterward, verify protected files/worktrees and measure actual free-space gain;
logical directory sizes can double-count hardlinks.

Every agent handoff must state the cache path/owner, current disk capacity,
retained evidence location, and any cleanup or rebuild implications. These rules
are procedural; no automatic deletion or monitoring service is installed.

## GitHub governance

Protect `main` with these long-term goals. Live GitHub API verification on
2026-10-09 found `main` unprotected, the classic protection endpoint returning
HTTP 404 ("Branch not protected"), and an empty ruleset list. On 2026-10-10,
the owner explicitly approved restoring the documented policy. The protection
update and an independent API read verified the active settings recorded in
[Enforced branch protection](#enforced-branch-protection) below. The
issue/PR/check/review/owner-merge working agreement still applies.
Approving-review counts, stale-approval dismissal, conversation resolution and
the merge queue were omitted from the recorded single-maintainer policy.

- pull requests required, one approving review, stale approvals dismissed after
  material changes;
- required status checks with branches up to date;
- resolved review conversations;
- no force pushes or deletion;
- linear history and signed commits/tags if practical;
- merge queue when parallel contribution warrants it;
- CODEOWNERS for repository policy, Rust/native, security, and migrations. The
  current entries name the actual maintainer and must expand when eligible
  reviewers join.

Verification on 2026-09-04 found this configuration unavailable for the then
private repository: both GitHub's branch-protection and repository-rulesets APIs
returned HTTP 403. The product owner declined GitHub Pro and accepted a manual
governance exception for the private GitHub Free repository. That exception was
based on private-repository plan limits and is **superseded on 2026-09-07**: the
repository is now public, where branch protection and rulesets are available on
the current plan, and the owner approved and enabled enforced branch protection
on 2026-09-07 (historical record below). The 2026-10-09 verification found
enforcement absent without establishing when or why it changed; the owner
approved its restoration on 2026-10-10. Manual practices remain
the working discipline: issues, feature branches, PR checklists, test
evidence, and external review when an eligible reviewer is available.

### Enforced branch protection

Status: **Restored with owner approval and independently verified on 2026-10-10.**
Recorded enabled on 2026-09-07; absent at 2026-10-09 verification. The active
owner-approved policy is:

- Require pull requests before merging; no direct pushes to `main`, including
  by the administrator (enforcement applies to admins).
- Require the status checks `docs-policy`, `client`, `rust-portable`,
  `migration`, `flp-parser-portable`, `windows-foundation`, `security`,
  `windows-packaging-smoke`, `enumeration-windows`,
  `filesystem-watcher-windows`, and `scan-execution-windows` to pass with
  branches up to date before merge. Owner decision 2026-12-16 (RM-9) promotes
  `flp-parser-portable` to a required check on `main`; see the Foundation
  checks table below and
  [owner-decisions-20261216](docs/review/owner-decisions-20261216.md).
- Require squash merges for one-concept PRs, matching the existing
  branch/commit convention, and keep linear history.
- Disallow force pushes and branch deletion on `main`.
- Merge authority remains with the repository owner only (the existing
  CODEOWNERS maintainer); the owner performs every merge manually and no
  automation merges on their behalf. No approving reviews are required: this
  is a single-maintainer repository whose owner authors and merges their own
  PRs, so a self-approval requirement would be unsatisfiable. Resolved
  conversation and stale-approval enforcement stays off for the same reason.

These enforced requirements do not change CI workflows, job names or commands.
Workflow files alone do not install server-side protection; the approved
restoration updated GitHub's branch-protection settings separately.

Use labels by type (`epic`, `feature`, `bug`, `spike`, `docs`, `security`), area
(`desktop`, `scanner`, `parser`, `database`, `client`, `pwa`, `sync`), and phase.
Milestones represent phase review gates, not arbitrary dates.

The Phase 0 epic is GitHub issue #1, with review units #2–#5 and merged pull
requests #6–#9. After architecture acceptance, Phase 1 was created as epic #10
with issues #11–#18; the authoritative scope remains in
[ROADMAP.md](ROADMAP.md). Phase 1 was accepted on 2026-09-06, epic #10 is
closed. Phase 2 was accepted with known gaps on 2026-09-14 under epic #33
(issues #34-#41 and spikes #42 (P0-D) and #43 (P0-E)); the Phase 3 FLP
Intelligence exit was accepted with backlog on 2026-12-16 under RM-2. The
remaining Phase 3 slices stay in [ROADMAP.md](ROADMAP.md).

## Toolchain

### Workspace

- pnpm workspaces use one committed lockfile and Corepack verifies the exact
  package manager from `package.json`.
- The Cargo workspace uses a committed lockfile and the exact toolchain in
  `rust-toolchain.toml`.
- The Python 3.11 research environment is isolated in `.venv` and locked by uv.
  It has no PyFLP dependency.
- `tools/toolchain-policy.json` is the machine-readable source for cross-file
  pin checks and the SQLite WAL safety floor.

Pins initially selected and verified on 2026-09-04, since kept in sync with
`package.json`, `Cargo.toml`, and the lockfiles by focused pin-bump PRs:

| Tool     | Pin                                  | Purpose                                        |
| -------- | ------------------------------------ | ---------------------------------------------- |
| Node.js  | 24.20.0 LTS                          | JavaScript runtime and client tooling          |
| pnpm     | 11.25.0                              | Workspace package manager                      |
| Corepack | 0.37.0                               | Verifies and launches the pinned pnpm release  |
| Rust     | 1.98.1 MSVC                          | Native workspace, with `clippy` and `rustfmt`  |
| Python   | 3.11.16                              | Isolated parser research baseline only         |
| uv       | 0.12.9                               | Python runtime/environment and lock management |
| SQLite   | 3.55.0 embedded; 3.51.3 policy floor | Runtime checked; WAL remains disabled          |

The first application packages use these exact Phase 1 foundation versions:

| Dependency                | Pin             | Purpose                                        |
| ------------------------- | --------------- | ---------------------------------------------- |
| Tauri Rust / build        | 2.12.5 / 2.7.4  | Native desktop host and build integration      |
| Tauri JavaScript / CLI    | 2.13.0 / 2.13.1 | Typed invoke adapter and desktop commands      |
| Tauri shell plugin        | 2.6.0           | Rust-only inert sidecar packaging smoke        |
| Tauri dialog plugin       | 2.8.4           | Native folder picker for scan roots            |
| UUID / regex              | 1.30.0 / 1.13.2 | Opaque native IDs and diagnostic redaction     |
| rusqlite / libsqlite3-sys | 0.44.0 / 0.41.0 | Bundled native SQLite and backup API           |
| React / React DOM         | 19.3.1          | Shared client rendering                        |
| Vite / React plugin       | 8.4.2 / 6.3.1   | Local development and production client bundle |
| TypeScript                | 6.0.3           | Strict shared-client compilation               |
| ESLint                    | 10.13.0         | Client lint rules                              |
| Vitest                    | 5.1.2           | Client and adapter contract tests              |
| typescript-eslint         | 8.77.0          | Typed client lint integration                  |
| @napi-rs/canvas           | 1.1.1           | Test-only glyph rendering for axe in jsdom     |
| jsdom                     | 31.3.0          | Browser DOM for client tests                   |

Dependency versions remain exact in their generated lockfiles. Updating a pin
requires a focused PR that regenerates locks, runs the full check, and updates
this table and the machine-readable policy together.

### Fresh Windows setup

Install Node 24.20.0, rustup, and uv 0.12.9 from their official distributions,
then run these commands from the repository root:

```powershell
node --version
npm.cmd install --global corepack@0.37.0
corepack.cmd enable
corepack.cmd install
rustup toolchain install 1.98.1 --profile minimal --component clippy --component rustfmt --target x86_64-pc-windows-msvc
uv python install 3.11.16
uv sync --frozen --python 3.11.16
pnpm.cmd install --frozen-lockfile
pnpm.cmd check
pnpm.cmd dev
```

Use the `.cmd` launchers on Windows so restrictive PowerShell execution policy
does not select blocked `npm.ps1`/`pnpm.ps1` shims. On macOS/Linux, use the same
commands without `.cmd`; the Windows Rust target check is platform-conditional.
Every subprocess receives encoded argument arrays, so repository paths with
spaces are supported.

`pnpm check` verifies exact toolchain and embedded SQLite versions, repository
privacy, formatting, lint, strict TypeScript, Node/client/Rust tests, and the
integrated production build. Run toolchain verification only through
`pnpm check` or `pnpm verify:toolchains`; direct
`node scripts/verify-toolchains.mjs` invocation is unsupported because pnpm's
executable context is part of the version check.

`pnpm dev` starts Vite and the Tauri development shell. `pnpm build` produces
the local client bundle and optimized native executable. Installer bundling is
disabled in Issue #12; unsigned installer evidence remains owned by Issue #18.
The standard dev and build lanes also stage the real `fruitboard-flp-parser`
beside the desktop executable: the Tauri `beforeDevCommand` and
`beforeBuildCommand` hooks run `scripts/prepare-parser-sidecar.mjs`, which
builds the parser from the locked inputs and copies it into the same profile
directory as the app. This staging is required because the native host
resolves the parser only as a fixed sibling of its own executable and fails
closed when it is absent (see Issue #234); the NSIS `externalBin` staging
alone never reaches dev or `--no-bundle` builds.
The client can also be checked independently with `pnpm typecheck`, while the
root lint and test commands include both TypeScript and Rust packages.

The Issue #13 client uses hash-based data routes because the desktop loads a
bundled static document. Shared theme values (dark-only per DS-9 below) live in
`packages/ui/src/tokens.css`; application CSS consumes semantic variables rather
than declaring component colors or spacing. Keyboard tests cover skip-link and
route focus, and axe checks cover initial, loading, empty, and error states.
The visual review and agreed desktop/narrow viewport evidence live in
`docs/review/issue-13/`. The off-Windows/PWA browser target is not selected
until the later PWA entry exists.

Owner decision 2026-12-16 (DS-9): ONE theme only for the foreseeable future,
dark-only; no light mode is scheduled. The earlier "deliberate future theme"
wording is kept as historical record. The off-Windows/PWA browser target is
not selected until the later PWA entry (Phase 13, formerly Phase 12) exists.
Full record: [owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

Issue #14 wraps native command results in schema version 1 with a native
correlation ID and either data or one of six stable user-safe platform errors
(`invalid_request`, `cancelled`, `not_found`, `conflict`, `unavailable`,
`internal`); the scan-console/library adapters add `access_denied`,
`unsupported`, `resource_limit`, `stale_cursor`, and `invalid_cursor`. The client
must reject missing, future, or malformed envelopes instead of guessing. Local
command diagnostics use allowlisted JSONL records in Tauri's app log directory;
the default rotation is 1 MiB per file, five files total, and 14 days. There is
no diagnostic export, telemetry, crash reporting, scanner job, or parser process
in this slice. Command errors log fixed diagnostic codes, and arbitrary context
must pass through the redacted `SafeDiagnostic` type before it can enter an
event. A diagnostic containing a filesystem, request, or FLP path is replaced
as a complete value so spaces and punctuation cannot leave private suffixes in
the persisted log. The active log recovers its start timestamp from the first
record after a restart. Rust tests use fake clocks/IDs/errors/log sinks, while
client and repository policy tests keep serialization and error vocabulary
aligned.

Issue #15 initializes the native database on startup. The linked runtime probe
is part of `pnpm check`, and can also run independently:

```powershell
pnpm.cmd verify:sqlite:embedded
cargo test -p fruitboard-storage --locked -- --nocapture
```

The command blocks versions below 3.51.3 unless an exact official fixed
backport has first been reviewed and added to the policy. The operating-system
`sqlite3` executable is not evidence for the version embedded by the app.

The standalone storage test command requires Rust and the native C compiler
only; it does not build Tauri/WebView2 and is the portable lane for Issue #17.
It prints the embedded runtime version and generates synthetic database
fixtures in temporary directories. Tests exercise v0/v1, a synthetic future
migration, process termination during a transaction, and backup recovery.

The database lives in Tauri's local application-data directory under `storage/`.
Keep the application closed for any operator maintenance. Do not delete the
`owner.lock` file to bypass another running process. SQLite owns rollback-journal
recovery; copying a live database is unsupported. Completed backups end in
`.backup.db`; `.pending.db` files are unfinished and cannot be restored.

Native `Database::recover_to` restores a checked backup into a fresh location,
preserving the original files and refusing a destination containing the
database or any `-journal`, `-wal`, or `-shm` companion, including empty files.
Choose a fresh location; do not delete companions to make recovery proceed.
There is no renderer recovery command yet. Storage startup failures stop native
initialization and emit only a fixed `storage_*` code; for `storage_busy`, close
the other instance; for `storage_newer_schema`, use a compatible application;
for schema/database failures, preserve all files before recovery. Installer
adoption/preservation checks remain in #18.

Issue #16 proves the first React-to-SQLite workflow with the startup-view
preference. On launch without an explicit hash route, the client loads the
saved value before creating the router; explicit deep links are preserved. Use
Preferences to choose Home, Library, Board, or Preferences. The control keeps
the previous value until Save preference succeeds and provides accessible
loading, success, retryable load-error, and save-error states. Native close and
reopen tests prove persistence in the same local database. The IPC payload
contains only schema version 1 and the route enum; paths and SQL remain native.
Scanner, parser, project storage, sync, and installer behavior are still
deferred. Desktop and narrow keyboard interaction recordings are documented in
[`docs/review/issue-16/`](docs/review/issue-16/README.md).

Issue #18 adds an explicitly unsigned, separately identified current-user NSIS
smoke package. It is not the production release configuration. On Windows, run:

```powershell
pnpm.cmd smoke:windows:foundation
```

The command builds the inert Rust probe and real `fruitboard-flp-parser` from
`Cargo.lock`, packages them as Tauri external binaries, and installs into a generated path containing spaces and
Unicode, measures cold/warm shell startup through a loopback-only WebView2 debug
port, closes the app, exercises fixed respond/fail/timeout/terminate modes,
uninstalls and verifies the database is byte-identical across the uninstall,
reinstalls, verifies the saved startup view and custom workflow stage survive
relaunch (scanner sessions may change operational rows on restart, so relaunch
no longer requires a byte-identical database), and uninstalls again. Generated
installers and raw evidence stay ignored. The committed summary and limitations are in
[`docs/review/issue-18/`](docs/review/issue-18/README.md).

Issue #234 extends this development package with native-only parser lifecycle
validation. The native host selects the fixed parser beside its own installed
executable, validates health and capabilities, checks process reuse and rejected
requests, recovers after the harness abruptly terminates its verified owned
child, and explicitly shuts down before exit. A separate launch verifies a
missing parser without a fallback executable; the harness restores the same
bytes before reinstall. No FLP is opened by these lifecycle checks. The default
app and filesystem scan path remain inactive for parser analysis.

For local validation, set `CARGO_TARGET_DIR` to the explicitly owned reusable
validation cache and pass `-RetainedEvidenceRoot <absolute-existing-directory>`
and `-EvidencePath <absolute-report-path>` to the smoke command. Run the storage
preflight above first, budget build and evidence output, and hold the exclusive
Foundation Smoke host lock throughout installation and testing. The harness
honors the selected cache when locating the installer and preserves previous
synthetic app data. Raw evidence and copied installers belong outside disposable
compiler caches. The packaging CI job also checks the `packaging-smoke` native
feature with locked tests and warning-denied Clippy before the installed run.

The package uses WebView2's `downloadBootstrapper`, so installation needs
network access when the runtime is absent. Downgrades are refused and updater
artifacts are disabled. Phase 1 has no automatic updater: an approved replacement
build is installed manually under the same production identity only after
backup/recovery checks. Public distribution additionally requires protected
Windows signing and timestamp credentials, signatures over the application,
sidecars, installer and update metadata, SBOM generation, signature verification,
rollback qualification and SmartScreen/reputation review. Never add signing
material to repository files or pull-request jobs.

### Quality tools

| Area                 | Proposed tools                                                                                        |
| -------------------- | ----------------------------------------------------------------------------------------------------- |
| TypeScript/React     | TypeScript strict, ESLint (`typescript-eslint`, React Hooks, JSX accessibility), Prettier             |
| Unit/component tests | Vitest, React Testing Library, `user-event`, axe integration                                          |
| Browser E2E/visual   | Playwright with desktop and iPhone viewport projects; real iPhone manual matrix for platform behavior |
| Rust                 | `rustfmt`, Clippy with warnings denied in CI, built-in tests, `cargo-audit`/advisory scanning         |
| Python sidecar       | Ruff format/lint, mypy or Pyright, pytest, coverage, dependency audit                                 |
| SQL                  | Numbered SQL migrations, SQL formatter/lint conventions, repository integration tests                 |
| Documentation        | markdownlint, Mermaid render check, link checker with retries/allowlist                               |
| Supply chain         | Dependabot/Renovate decision, dependency review, CodeQL, secret scanning, SBOM on release             |

Do not add a monorepo task orchestrator until pnpm/Cargo commands become slow or
duplicated enough to justify it.

## Local prerequisites

Tauri's Windows prerequisites include Microsoft C++ Build Tools, WebView2, Rust,
and Node. The global development-machine check on 2026-09-04 found Node 26.4.0,
Python 3.8.5, and SQLite 3.33.0, but no `rustc`, `cargo`, `py` launcher, or
`corepack` on `PATH`. Development verification therefore uses the pinned,
isolated toolchains rather than silently falling back to those global versions.
Install or verify:

1. Microsoft C++ “Desktop development with C++” build tools;
2. current patched WebView2 runtime;
3. Rust stable MSVC through rustup;
4. Node 24.20.0 LTS plus pinned pnpm/Corepack setup;
5. the isolated Python 3.11.16 research environment; no PyFLP dependency in
   Phase 1;
6. the SQLite binding's embedded version is 3.51.3 or a documented official
   fixed backport before multi-connection WAL is enabled.

The Issue #12 production command compiles the native Windows executable and the
development command opens its locally bundled client in the installed WebView2
runtime. It does not produce an installer; the explicit install/uninstall smoke,
artifact measurements, and packaging decision remain Issue #18.

## Test strategy

### Pyramid

1. **Fast unit/domain tests (largest layer)**
   - command envelopes, fixed error serialization, job transitions, panic
     containment, retention, and diagnostic redaction;
   - filename normalization/version suffix parsing and candidate blocking;
   - grouping/export scoring, confidence bands, rejection memory;
   - duration/bar calculations and uncertainty rules;
   - rating/priority/progress/workflow invariants;
   - search query parsing/filter composition;
   - activity-session heuristic with fake clock/process/file signals;
   - sync operation canonicalization, idempotency, merge/conflict semantics;
   - path normalization/containment and log redaction.
2. **Component/accessibility tests**
   - keyboard and touch interactions, focus restoration, labels, live regions;
   - loading/empty/error/offline states and reduced motion;
   - domain views against fake platform ports.
3. **Integration/contract tests**
   - Rust/TypeScript command schema, error vocabulary, and capability alignment;
   - SQLite repositories, indexes, transactions, FTS, migrations/backups;
   - scanner against temporary directory fixtures and synthetic event streams;
   - parser protocol, process crash/timeout/restart, normalized golden results;
   - desktop/PWA sync adapters against a deterministic fake Drive service;
   - cross-runtime sync golden vectors.
4. **End-to-end tests (smallest layer)**
   - onboarding -> add root -> scan -> discovered project -> project detail;
   - metadata edit persists across restart;
   - corrupt FLP does not block another file;
   - later: open project, Kanban move, offline PWA edit, reconnect/conflict.
5. **Manual/platform qualification**
   - signed Windows installer/update/uninstall and WebView2 variants;
   - Google Drive mirrored/streamed/disconnected roots;
   - real FL Studio open/process/save behavior;
   - real installed iPhone PWA OAuth, offline storage, audio, and update flows;
   - future signed/notarized macOS build.

### Scanner test rules

- Abstract watcher input so deterministic tests feed create/modify/rename/remove,
  duplicate, overflow, error, and out-of-order sequences.
- Integration tests use unique temporary directories and await observable job
  states; never use arbitrary sleeps as correctness.
- Test burst writes, locked files, root removal/recovery, symlink/reparse loops,
  permission failures, Unicode/long paths, and reconciliation after dropped
  events.
- Hash every FLP fixture before and after scanning/parsing to prove the app did
  not mutate it.

### Parser fixture rules

- Prefer purpose-built minimal FLPs, upstream-public fixtures with compatible
  attribution/license, and malformed byte fixtures designed for the test.
- Maintain a manifest containing source/provenance, license, FL version,
  expected features, SHA-256, and privacy approval.
- `.gitignore` blocks FLP/audio by default. A fixture PR must explicitly
  force-add an approved file, update the manifest, and receive privacy review.
  The repository privacy check permits only the named parser fixtures at their
  approved SHA-256 values; any other FLP or changed fixture byte remains blocked.
- Tests never enumerate the user's real project roots.
- Personal production projects are not CI fixtures unless the owner explicitly
  approves a minimized/sanitized derivative in writing.

### Coverage philosophy

Coverage thresholds apply to deterministic domain/core packages, not generated
bindings or trivial glue. Mutation/property testing is more valuable than line
coverage for matchers, query parsers, and merge rules. Every bug fix adds the
smallest regression test that would have caught it.

## Pull-request CI

`.github/workflows/foundation.yml` runs ten stable, always-present jobs for
pull requests to `main`, pushes to `main`, and manual dispatch. The separate
`windows-packaging-smoke` workflow supplies the eleventh context designated by
the working agreement and enforced by the restored branch protection. Owner
decision 2026-12-16 (RM-9): `flp-parser-portable` is a required check on
`main`, so eleven required contexts apply (the earlier wording called
`windows-packaging-smoke` the tenth context).
Jobs do not use path filters or job-level conditions, so a skipped check cannot
look like a successful quality signal.

### Foundation pull-request checks

| Job                          | Runner  | Scope                                                                                                                                                                                                                                                                                                                                                                                                                            | Local equivalent                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| ---------------------------- | ------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `docs-policy`                | Ubuntu  | Markdown, script/policy tests, tracked and unignored-file privacy scan                                                                                                                                                                                                                                                                                                                                                           | `pnpm privacy:check && pnpm lint:docs && pnpm lint:scripts && node --test "tests/*.test.mjs"`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| `client`                     | Ubuntu  | Frozen install, lint, typecheck, component tests, production web build                                                                                                                                                                                                                                                                                                                                                           | `pnpm --recursive --if-present lint && pnpm --recursive --if-present typecheck && pnpm --recursive --if-present test && pnpm --filter @fruitboard/client build`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                              |
| `rust-portable`              | Ubuntu  | Rustfmt, warning-denied Clippy, portable storage (default and parser-metadata), analysis-execution, reconciliation, sample-presence, media-enumeration and export-matcher tests, plugin-inventory policy/non-Windows adapter tests, plus Linux parser authorization and compatibility probe                                                                                                                                      | `cargo fmt --all --check; cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings; cargo test -p fruitboard-storage --locked; cargo clippy -p fruitboard-storage --features parser-metadata --all-targets --locked -- -D warnings; cargo test -p fruitboard-storage --features parser-metadata --locked; cargo clippy -p fruitboard-analysis-execution --all-targets --locked -- -D warnings; cargo test -p fruitboard-analysis-execution --locked; cargo clippy -p fruitboard-reconciliation --all-targets --locked -- -D warnings; cargo test -p fruitboard-reconciliation --locked; cargo clippy -p fruitboard-plugin-inventory --all-targets --locked -- -D warnings; cargo test -p fruitboard-plugin-inventory --locked; cargo clippy -p fruitboard-sample-presence --all-targets --locked -- -D warnings; cargo test -p fruitboard-sample-presence --locked; cargo clippy -p fruitboard-media-enumeration --all-targets --locked -- -D warnings; cargo test -p fruitboard-media-enumeration --locked; cargo clippy -p fruitboard-export-matcher --all-targets --locked -- -D warnings; cargo test -p fruitboard-export-matcher --locked; cargo clippy -p fruitboard-flp-parser --all-targets --locked -- -D warnings; cargo test -p fruitboard-flp-parser --locked; cargo clippy -p fruitboard-flp-parser --features compatibility-research --all-targets --locked -- -D warnings; cargo test -p fruitboard-flp-parser --features compatibility-research --locked; cargo run -p fruitboard-flp-parser --features compatibility-research --example compatibility_probe --locked`                                                                                                                                                                                                                                                                                                                                                                                                       |
| `migration`                  | Ubuntu  | Latest creation, every supported upgrade, killed migration, backup recovery, named durable execution/publication tests, and parser-metadata/analysis-jobs feature-filtered tests                                                                                                                                                                                                                                                 | `cargo test -p fruitboard-storage --locked` (all storage tests; the job selects 30 named migration/recovery/execution/publication filters and also runs `cargo test -p fruitboard-storage --features parser-metadata --locked metadata` and `cargo test -p fruitboard-storage --features analysis-jobs --locked analysis`)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `flp-parser-portable`        | Ubuntu  | Rustfmt, warning-denied Clippy, and the bounded FLP parser crate tests                                                                                                                                                                                                                                                                                                                                                           | `cargo fmt --all --check; cargo clippy -p fruitboard-flp-parser --all-targets --locked -- -D warnings; cargo test -p fruitboard-flp-parser --locked`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| `windows-foundation`         | Windows | Exact Node/Rust/Python/uv/pnpm/SQLite pins, complete production build, default and media-playback-enabled playback capability responses, plugin-inventory desktop commands, parser-metadata storage and sample-presence checks, feature-enabled scan-console/media-enumeration/export-matcher/plugin-inventory/analysis-jobs and combined analysis-jobs+packaging-smoke tests/Clippy, and the parser-backed native analysis test | `pnpm.cmd check; cargo clippy -p fruitboard-storage --features parser-metadata --all-targets --locked -- -D warnings; cargo test -p fruitboard-storage --features parser-metadata --locked; cargo clippy -p fruitboard-sample-presence --all-targets --locked -- -D warnings; cargo test -p fruitboard-sample-presence --locked; cargo test -p fruitboard-desktop --features scan-console --locked; cargo clippy -p fruitboard-desktop --features scan-console --all-targets --locked -- -D warnings; cargo clippy -p fruitboard-media-enumeration --all-targets --locked -- -D warnings; cargo test -p fruitboard-media-enumeration --locked; cargo test -p fruitboard-desktop --features media-enumeration --locked; cargo clippy -p fruitboard-desktop --features media-enumeration --all-targets --locked -- -D warnings; cargo test -p fruitboard-desktop --features export-matcher --locked; cargo clippy -p fruitboard-desktop --features export-matcher --all-targets --locked -- -D warnings; cargo test -p fruitboard-desktop --features analysis-jobs --locked; cargo clippy -p fruitboard-desktop --features analysis-jobs --all-targets --locked -- -D warnings; cargo test -p fruitboard-desktop --features analysis-jobs,packaging-smoke --locked; cargo clippy -p fruitboard-desktop --features analysis-jobs,packaging-smoke --all-targets --locked -- -D warnings; cargo build -p fruitboard-flp-parser --locked; $env:FRUITBOARD_ANALYSIS_TEST_PARSER = (Resolve-Path target/debug/fruitboard-flp-parser.exe).Path; cargo test -p fruitboard-analysis-execution --locked native_analysis -- --ignored; cargo test -p fruitboard-desktop --locked health_command_matches_the_client_envelope; cargo test -p fruitboard-desktop --features media-playback --locked health_command_matches_the_client_envelope; cargo test -p fruitboard-desktop --features plugin-inventory --locked; cargo clippy -p fruitboard-desktop --features plugin-inventory --all-targets --locked -- -D warnings` |
| `security`                   | Ubuntu  | Privacy regressions, moderate-or-higher npm audit, RustSec advisory audit, and all-features Windows chrono guard                                                                                                                                                                                                                                                                                                                 | `node scripts/verify-repository-privacy.mjs; pnpm audit --audit-level moderate; cargo tree --locked --workspace --all-features --target x86_64-pc-windows-msvc --prefix none --format '{p}'` (reject any `chrono v` line); `cargo audit --file Cargo.lock`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| `filesystem-watcher-windows` | Windows | Filesystem-watcher crate fmt, warning-denied Clippy, and Windows tests                                                                                                                                                                                                                                                                                                                                                           | `cargo fmt --all -- --check; cargo clippy -p fruitboard-filesystem-watcher --all-targets --locked -- -D warnings; cargo test -p fruitboard-filesystem-watcher --locked`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `enumeration-windows`        | Windows | Filesystem-enumeration crate fmt, warning-denied Clippy, and Windows tests                                                                                                                                                                                                                                                                                                                                                       | `cargo fmt --all --check; cargo clippy -p fruitboard-filesystem-enumeration --all-targets --locked -- -D warnings; cargo test -p fruitboard-filesystem-enumeration --locked`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| `scan-execution-windows`     | Windows | Scan-execution crate fmt, warning-denied Clippy, tests, and the opt-in diagnostics feature                                                                                                                                                                                                                                                                                                                                       | `cargo fmt --all --check; cargo clippy -p fruitboard-scan-execution --all-targets --locked -- -D warnings; cargo test -p fruitboard-scan-execution --locked; cargo clippy -p fruitboard-scan-execution --all-targets --features diagnostics --locked -- -D warnings; cargo test -p fruitboard-scan-execution --features diagnostics --locked`                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |

The complete local pre-merge gate remains `pnpm.cmd check` on Windows with the
pinned toolchains, plus the feature-enabled and parser-backed commands from
the table whenever those surfaces change. `cargo audit` requires
the separately installed RustSec CLI;
CI installs the exact `cargo-audit` 0.22.2 release and runs it against
`Cargo.lock`. `.cargo/audit.toml` denies every new RustSec warning. Its explicit
18-advisory baseline covers 12 Tauri GTK3/WebKit transitive crates that are
inactive on the supported Windows target and five unmaintained Unicode helpers
through Tauri's `urlpattern`. It also covers the unmaintained `chrono` crate,
an optional `serde_with` dependency in `Cargo.lock`. The security job rejects
the `chrono` exception if it appears in the all-features Windows dependency
graph. None of the exceptions covers a direct Fruitboard dependency. Revisit
the list on every Tauri update and before adding Linux support.

Workflow permissions default to read-only repository contents. Checkout does
not persist credentials, pull-request code receives no release/signing secrets,
and there is no `pull_request_target` path. All actions use reviewed immutable
commit SHAs. Dependency and build caches are keyed from committed locks and
contain only generated package/compiler data. CI uploads no artifacts, so it
cannot persist project data, local databases, logs, or personal paths.

GitHub dependency review, CodeQL, and GitHub secret protection were unavailable
on the private GitHub Free plan when this baseline was adopted, and they stayed
off after the repository became public on 2026-09-07. They were activated on
2026-09-29: secret scanning and push protection are enabled in the repository
settings (validity checks and non-provider patterns remain off), Dependabot
alerts and security updates are enabled, and the informational CodeQL and
dependency-review workflows from the [#148 proposal](docs/review/security/issue-148-proposal-20260920.md)
run alongside the existing baseline. The 2026-12-21
[activation audit](docs/review/security/issue-148-activation-audit-20261221.md)
records the live configuration, action pin provenance, open findings, and
remaining owner-only steps: CodeQL uses the advanced workflow (default setup
stays `not-configured`), and neither CodeQL nor dependency review is a required
context until the owner promotes it after successful observation. The baseline
keeps executable privacy regressions, `pnpm audit`, RustSec, and weekly
Dependabot updates for pnpm, Cargo, and GitHub Actions, and never represents an
unavailable or skipped integration as a passing security check.

Bug and feature issue forms require bounded outcomes, acceptance/non-goals,
accessibility states, and a privacy confirmation. Security reports route to a
private advisory. CODEOWNERS names the actual current maintainer for repository
policy, native code, security policy, and migrations; it is an ownership signal,
not a substitute for independent review.

Historical trigger decision: the protection rollout designated
`windows-packaging-smoke` as a required status check reporting on every
pull request, so its initial `paths:` filter was dropped (with the
enforced-protection rollout) and an expensive full installer build on every tiny
PR is the accepted current cost. That cost is revisited only by an explicit
owner decision to change the enforced check policy. Server-side enforcement
was restored with owner approval on 2026-10-10. Add a macOS
compile/package lane before declaring macOS portability, not after
platform-specific assumptions accumulate.

`.github/workflows/windows-packaging-smoke.yml` implements that separate smoke.
It runs on every pull request to `main`, on a monthly schedule, and by manual
dispatch. The single Windows job has read-only repository permission, immutable
action SHAs, no secrets, and no artifact upload. It first runs the locked
`packaging-smoke` desktop tests and warning-denied Clippy, then runs both hosted
modes: `pnpm.cmd smoke:windows:foundation:hosted` to exercise package, signature,
install, native launch/exit, sidecar, data-preservation, reinstall, and uninstall
behavior, and `pnpm.cmd smoke:windows:foundation:hosted -AnalysisJobs` for
installed native analysis and snapshot preservation, without claiming an
interactive desktop. The base smoke package enables the read-only
`saved-project-details` projection so existing saved snapshots remain visible;
it does not enable new analysis attempts. The installed analysis package enables
`analysis-jobs` and `packaging-smoke` explicitly; neither feature implies the
other, and `analysis-jobs` is also enabled by the standard desktop defaults. The default
local equivalent is
`pnpm.cmd smoke:windows:foundation`, which covers the package cycle and
additionally proves WebView2 inspection, audio capability signals, timings, and
graceful window close; it does not create the analysis fixture or check
`analysisSnapshotPreservedAcrossReinstall`. Run
`pnpm.cmd smoke:windows:foundation -AnalysisJobs` as well (or that mode alone)
to reproduce the hosted native-analysis and snapshot-preservation checks. Of
the ten always-present Foundation CI jobs, all ten plus this smoke are the
eleven checks required by the working agreement and restored branch
protection. Owner decision 2026-12-16 (RM-9): `flp-parser-portable` is a
required check on `main` (implemented 2026-12-16). A newly required context
blocks every pull request head that predates the job; that cost is accepted
by the same owner decision.

### Release workflow

Owner decision 2026-12-16 (RM-7): the first public release is
Windows-only (supported Windows 10 and 11); no Mac/Linux promises and no
macOS/Linux phase on the roadmap. Signed installer and SBOM are deferred.
Security response is an in-app bug-report channel (security, interface,
any problem) with no fix-time promise. Auto-updates are not promised;
feasibility is unknown and stays a future-phase exploration. Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

- Trigger only from an approved version tag/manual protected environment.
- Re-run locked tests, build the parser, generate SBOM, build Tauri installers,
  sign, verify signatures/install, and publish a draft release.
- Signing/OAuth deployment credentials are environment secrets unavailable to
  forked/untrusted PR code.
- Record toolchain, dependency lock hashes, and artifact checksums.
- Never publish from `main` merely because a commit landed.

GitHub Actions matrices are useful for platform/runtime variation, and Tauri's
official action supports platform artifacts. Pin third-party actions to reviewed
SHAs even when documentation examples use floating major tags.

## Issue design

An issue is a reviewable outcome, not a single function or a whole phase. Each
feature issue should include:

- user problem/outcome and non-goals;
- acceptance criteria including states and accessibility;
- data/security/privacy impact;
- test expectations;
- dependencies/related ADRs;
- screenshots or diagrams when relevant.

Spikes have a time/size bound, explicit questions, artifacts, and a decision
deadline. A spike does not ship product behavior.

## Definition of done for a PR

- Acceptance criteria are met and later-phase scope is not pulled in.
- Automated tests pass and risk-appropriate manual evidence is attached.
- Error, empty, loading, and offline states are covered where applicable.
- Keyboard, focus, labels, contrast, scalable text, and reduced motion are
  considered for UI changes.
- Migrations have upgrade/backup tests and no unreviewed data loss.
- Logs and sync payloads contain no secret/personal data regression.
- Documentation/ADRs are updated with the code, not promised later.
- Known limitations and follow-up issues are explicit.

## Phase review checkpoint

At the end of a phase, prepare a short review issue or discussion containing:

- merged PRs and acceptance-criteria mapping;
- demo/screenshots and test/release evidence;
- unresolved bugs/risks and deliberate deferrals;
- documentation/ADR changes;
- proposed next-phase issue set.

Stop until the owner accepts the checkpoint.

## References

- [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
- [Tauri GitHub Actions distribution](https://v2.tauri.app/distribute/pipelines/github/)
- [GitHub Actions Node build/test guidance](https://docs.github.com/en/actions/tutorials/build-and-test-code/nodejs)
- [GitHub Actions matrix syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax)
- [GitHub CodeQL language support](https://docs.github.com/en/code-security/concepts/code-scanning/codeql/codeql-code-scanning)
- [GitHub protected branch availability](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches)
- [GitHub repository rulesets](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/about-rulesets)
- [Node release status](https://nodejs.org/en/about/previous-releases)
- [Node.js 24.20.0 distribution](https://nodejs.org/dist/v24.20.0/)
- [Corepack documentation](https://github.com/nodejs/corepack#readme)
- [pnpm installation](https://pnpm.io/installation)
- [Rust 1.98.1 channel manifest](https://static.rust-lang.org/dist/channel-rust-1.98.1.toml)
- [Python 3.11.16 release](https://www.python.org/downloads/release/python-31116/)
- [uv 0.12.9 release](https://github.com/astral-sh/uv/releases/tag/0.12.9)
- [Tauri Windows installers](https://v2.tauri.app/distribute/windows-installer/)
- [Tauri external binaries](https://v2.tauri.app/develop/sidecar/)
- [Tauri Windows signing](https://v2.tauri.app/distribute/sign/windows/)
