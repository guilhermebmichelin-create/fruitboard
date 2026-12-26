# Library and Projects responsive-states implementation

Status: **implemented on `t3/responsive-library-project-states`; synthetic and built-app runtime evidence recorded.**

Source boundary: the Library view and the proposed Projects workspace. Board
files (`BoardPage.tsx`, board components, `packages/ui/src/tokens.css`, and
board styles) were not changed. No route, adapter method, IPC command, stored
field, or migration was added.

## Implemented design sections

- **One visual language.** Library and Projects controls use the shared
  semantic tokens, rectangular native controls with 3 px corners, 40 px minimum
  height (48 px narrow/coarse), the projected top-right corner joint, custom
  16 × 16 SVG icons, Segoe UI Variable names, and tabular Cascadia Mono values.
  All appended button/field CSS is scoped under `.library-page`,
  `.projects-view`, or `[data-library-state="disabled"]`; Board and Preferences
  keep their existing styles (runtime Board scope check records the unchanged
  pill radius, 48 px height, and 600 weight).
- **Breakpoints and layout behavior.** The `66rem`, `48rem`, and `36rem` steps
  are covered for the Library toolbar, record rows, detail readouts, scan
  facts, Projects header, saved-facts summary, action row, and section stack.
  The existing shell `max-width: 48rem` boundary was restored rather than
  flipped; Library/Projects follow that shared shell boundary.
- **Library states.** Populated, loading, empty (including filtered miss and
  unavailable root with a root-named retry/scan-now action guarded against
  double submit and active scans, with adjacent disabled reasons and focus
  restoration), error (page, refresh, details, open action), and offline
  (feature-disabled, no-adapter, stopped worker, live updates disconnected,
  missing file).
- **Projects states.** Populated, loading, empty, error, and offline (missing
  file, disabled root, older adapter, changed file). Retained saved facts stay
  visible for missing/ineligible records and refresh errors; changed-file
  guidance is shown for stale or changed records. Open-action state is hoisted
  above the conditionally rendered details body so closing/reopening Details
  cannot discard an in-flight open or start a second one. Offline copy and
  open-action enablement are kept consistent, and the header summary uses the
  Library fact labels ("Saved FL Studio version", "Base tempo", "Channels").
- **Copy catalog.** All new UI copy is English-only, with no emoji or emoji
  fonts. The proposed Projects workspace is intentionally unrouted, matching
  the design non-goal; `ProjectsView` and its synthetic review harness are
  available for the owner's route decision.
- **Stage tokens.** Sketch resolves to `#2e62d6` as specified. Stage lookup uses
  `Object.hasOwn` and falls back from an empty display name to the known
  default (or custom name).

## Runtime evidence

The synthetic screenshots in this directory were rendered from the running
client via the review harness (labelled `Review harness · fake adapter` in the
image). They cover:

- `library-populated-{wide,1100,narrow,320,expanded-wide,expanded-narrow,narrow-200}.png`
- `library-loading-{wide,narrow}.png`
- `library-empty-{wide,narrow}.png`
- `library-error-{wide,narrow}.png`
- `library-offline-{missing-wide,missing-narrow,live-wide,stopped-wide,disabled-wide,noadapter-wide}.png`
- `projects-populated-{wide,1100,narrow,320,expanded-wide,expanded-narrow,narrow-200}.png`
- `projects-loading-{wide,narrow}.png`
- `projects-empty-{wide,narrow}.png`
- `projects-error-{wide,narrow}.png`
- `projects-offline-{missing-wide,missing-narrow,disabled-root-wide,older-wide,changed-wide}.png`

Wide expanded, live, stopped, and changed-file captures scroll the inner
`.main-content` scroll area so the named state is actually visible in the PNG.
`evidence.json` records each screenshot SHA-256 (the capture script fails on
byte-identical duplicates), viewport, state marker, review-adapter marker,
focus target, document and inner `.main-content` overflow measurements, 14
breakpoint measurements across `66rem`, `48rem`, and `36rem`, and the Board
scope check. All 37 scenarios have no horizontal page or inner-scroll
overflow, including the `200%` text narrow scenarios. The `36rem` step is
asserted with a real measurement: the pagination label switches to full-width
centered reflow (`order: -1`, `flex-basis: 100%`) at `576px` and below while
remaining inline at `577px`; the control/record grids are already single-track
below the `48rem` shell boundary.

### Regenerate synthetic screenshots

Start the Vite client on the pinned port, then run the capture script:

```powershell
pnpm.cmd --filter @fruitboard/client dev -- --host 127.0.0.1 --port 1420
node docs/review/library-projects-responsive-states/capture.mjs
```

The script uses the locally installed Chromium; set `CHROMIUM_EXECUTABLE` if
needed. It writes screenshots and `evidence.json` beside this README.

### Regenerate built-app runtime evidence

After building the desktop application, run the committed native capture
script. It requires the standard `scan-console` build capability. The script
creates five deterministic `.flp`-named fixtures under its temporary profile,
registers their root through the native command API, runs an authoritative
scan, and checks that the committed Library page contains all five files. It
records the source commit SHA, executable SHA-256, fixture names/sizes/hashes,
committed Library rows, scan counts, and viewport evidence.

```powershell
pnpm.cmd build
node docs/review/library-projects-responsive-states/capture-native.mjs
```

For capture/test use, the app honors `FRUITBOARD_CAPTURE_DATA_DIR` at startup
as an explicit application-data directory. It accepts the override only when
the existing path is absolute, contains no `..` component, and canonicalizes
to a directory strictly below the canonical OS temp directory. This resolves
symlinks and Windows junctions before containment is checked. Empty, relative,
missing, temp-root, and outside-temp paths fail before `NativeFoundation` or
`Database::open` starts; the resolved canonical path is passed to the database.
When unset, the app keeps using Tauri's normal `app_local_data_dir()` path. The
Before creating the log sink, startup validates the planned `logs` child. If it
already exists, it must be a normal directory canonicalized strictly inside
the canonical app data directory; existing entries must be regular, single-link
files contained there. Symlinks, junctions, other reparse points, and hardlinked
log files fail startup before logging or database initialization. If `logs` is
absent, preflight leaves it absent for the logger to create after validation.
The storage layer separately checks its `storage` directory, database, lock,
SQLite sidecars, and backup paths before creating or opening them.

The capture script launches
`target/release/fruitboard-desktop.exe` (override with `FRUITBOARD_EXECUTABLE`)
with a fresh temporary `FRUITBOARD_CAPTURE_DATA_DIR`, `LOCALAPPDATA`,
`APPDATA`, and WebView2 folders plus a loopback debug port. Before writing
fixture files, it checks that the planned database path is under the temporary
profile. It also rejects an executable without the override marker. After the
app creates its database, but before issuing any native root-seed or scan
commands, the script resolves the database path and checks it is a regular file
inside that profile with no extra hard link. It captures the dark populated
native Library at 1280 x 800 and 400 x 844, verifies
`data-library-state="populated"`, the seeded file names, dark color scheme, no
fake-adapter badge or review harness, and no horizontal overflow. The capture
replaces the temporary root path in rendered text with
`[temporary capture root]` before saving evidence, and attempts to remove the
temporary profile after the app exits. WebView2 may briefly retain profile
locks. It writes
`runtime-built-library-populated-{wide,narrow}.png` plus
`runtime-built-evidence.json`.

Run `node docs/review/library-projects-responsive-states/capture-native.mjs
--dry-isolation` for a no-build, no-app-launch isolation proof. It creates a
temporary marker file at the planned database path, resolves both paths, emits
JSON evidence that the database path is inside the temporary profile, then
removes the marker and profile.

The Windows Rust tests exercise both a directory symlink and a directory
junction escape. A host that denies symbolic-link creation prints a skip reason
for that assertion (Windows requires symlink privilege or Developer Mode); the
junction case uses Windows' built-in `mklink /J` and does not require that
privilege. Canonical path resolution follows both reparse points through the
same containment check.

This PR does not run a full desktop build or capture. The currently committed
`runtime-built-library-disabled-*` images and evidence remain the previous
feature-disabled baseline until the native capture is regenerated.

## Checks

- `pnpm --filter @fruitboard/client typecheck`
- `pnpm --filter @fruitboard/client lint`
- `pnpm --filter @fruitboard/client test` — 44 files, 566 tests passed
- `pnpm --filter @fruitboard/client build`
- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo test --workspace --locked`
- `pnpm build` — produced `target/release/fruitboard-desktop.exe`
- `node scripts/verify-repository-privacy.mjs`
- `node --test "tests/*.test.mjs"`
- `pnpm lint:docs`, `pnpm lint:scripts`
- `node docs/review/library-projects-responsive-states/capture.mjs`
- `node docs/review/library-projects-responsive-states/capture-native.mjs`

The machine-wide `pnpm check` toolchain gate was not used because the host Node
is `26.4.0` rather than the pinned `24.20.0` and the local Python/uv environment
is absent. Cargo used the active pinned `1.98.1` toolchain.

## Known limitations

- `ProjectsView` is not wired to a route or navigation item. This follows the
  design's explicit non-goal and leaves its route/deep-link decision open.
- The future Phase 6 sections are visible as "Nothing here yet" placeholders
  with first-entry guidance, pending the owner's open question on placeholder
  timing.
- Stage membership is a read-only display prop; stage changes remain a Board
  action.
- The existing shell media query uses `max-width: 48rem` (narrow at exactly
  `768px`). It was restored to its pre-PR value per review to avoid changing
  every view at that viewport; making `768px` wide for the shell would require
  a separate shell-owned change.
- No migration was needed.
