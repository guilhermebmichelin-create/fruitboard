# Plugin Explorer MVP implementation plan

Status: **Draft implementation plan for owner review. Docs-only; no product
code, migration, dependency, fixture, or existing-doc rewrite is included in
this change.**

Date: 2026-12-16. Baseline: `main` at
`c4830299e09f04ef0d042b80e84d8cc7e4c5af9d`, which includes the merged PP-4
installed-plugin inventory design
[`installed-plugin-inventory-design-20261216.md`](installed-plugin-inventory-design-20261216.md)
from PR #544 (`51f298586527ed8a3aed2be9d9d974a01e3cad77`). Planning authority:

- ROADMAP.md Phase 3 epic item 8: **Plugin Explorer MVP and query indexes**;
- the merged PP-4 design above, including its no-binary-read security boundary,
  device-local storage split, explicit refresh model, and open questions;
- owner decision 2026-12-16 (PP-4) in
  [`owner-decisions-20261216.md`](owner-decisions-20261216.md): inventory-based
  installed-plugin discovery with no binary loading; alias merging stays open;
- the existing saved-reference Plugin Explorer boundary in
  [`plugin-explorer-254/README.md`](plugin-explorer-254/README.md), which stays
  behaviorally unchanged by this plan.

Section 6 settles the ten delegated MVP decisions. Slice 1 still records
accepted architectural decisions in an ADR before implementation relies on
them. Alias merging and saved-reference linkage remain open.

## 1. MVP scope and explicit non-goals

The MVP adds a read-only, device-local **installed-plugin inventory** to the
existing Plugins surface. It observes filesystem metadata, allowlisted plain-text
VST3 `moduleinfo.json` sidecars, allowlisted registry values, and `CLAP_PATH`
under fixed bounds. It is separate from saved FLP references and never changes
saved-reference grouping.

In scope:

1. Read-only inventory refresh over standard Windows VST3, VST2, and CLAP
   locations, validated allowlisted registry/environment hints enabled by
   default on explicit refresh, and optional user-added folders.
2. Explicit, on-demand refresh with one bounded worker, cooperative
   cancellation, and stale-generation fencing.
3. Complete-only transactional publication; non-authoritative outcomes keep the
   previous committed inventory and presence untouched.
4. Bounded, path-free renderer pages backed by SQLite query indexes.
5. Plugin Explorer UI states for never refreshed, refreshed, partial/limited/
   cancelled/failed outcomes, coverage gaps, unverified filename-only
   candidates, and clear/reset of app-owned inventory.

Out of scope for the MVP:

- Opening, reading, loading, validating, or executing `.dll`, `.clap`, or
  `.vst3` binaries; PE/resource/header inspection; `LoadLibrary`,
  `GetProcAddress`, COM/VST2/VST3/CLAP entry calls; installers; processes;
  shell commands; registry writes; elevation.
- Alias merging, case/vendor/format normalization into identity, matching
  installed artifacts to saved FLP references, marking project dependencies
  present/missing, or changing the existing saved-reference Plugin Explorer.
- Filesystem watchers, periodic or startup/screen-open scans, network access,
  sync of inventory, telemetry, uninstall-registry product inventory, native FL
  Studio built-ins, `$APPFOLDER\VST3`, or non-Windows discovery.
- Performance qualification and the Phase 3 checkpoint (item 9). This plan
  provides functional bounds and query-plan evidence only.
- Changing existing required CI job names or required-check policy.

## 2. Ordered implementation slices

Each slice is one coherent, revertible PR following issue -> branch -> focused
commit(s) -> PR -> updated-head checks -> owner review. Inspect the actual tree
and name any additional owned files before editing. Do not edit files owned by
open PRs (#553, #554, #542, #546, or #540 at this baseline) without first
resolving ownership or rebasing after they land.

### Slice 1: Owner decisions, ADR, and contract lock

Purpose: carry the decisions in section 6 into the implementation contract
and record accepted architectural choices in `docs/adr/`. The design packet
alone does not confer approval.

File targets:

- new `docs/adr/010-installed-plugin-inventory-boundary.md` (number at slice
  time; update `docs/adr/README.md`);
- new `docs/review/plugin-explorer-mvp-decisions-20261216.md` recording the
  delegated decisions and remaining deferrals without rewriting the design packet
  or existing owner-question records.

Decisions to record before dependent slices:

- the no-binary-read/loading boundary and read-only source list;
- separate device-local inventory tables excluded from sync and saved FLP
  reference model;
- explicit refresh only, complete-only commit, the cooperative deadline and
  no link following;
- default-on validated hints and optional native-picker folders in v1;
- section 6 copy, filters, clear scope, placement and duplicate indicators;
- explicit statement that alias merging/saved-reference linkage remains open.

Tests/checks: docs-only. Run `pnpm.cmd lint:docs`, `pnpm.cmd privacy:check`,
and `node --test "tests/*.test.mjs"` as applicable. No native build, writable
compiler cache, or fixture generation is needed. If the owner does not accept
the no-binary-read, separate-storage, or explicit-refresh boundary, stop before
Slice 2.

### Slice 2: Pure inventory policy crate and bounded metadata parser

Purpose: create the platform-independent inventory policy and bounded
`moduleinfo.json` handling with no OS, storage, command, or UI activation.

File targets:

- new `crates/plugin-inventory/Cargo.toml`, `README.md`, `src/lib.rs`,
  `src/model.rs`, `src/budgets.rs`, `src/ports.rs`, `src/traversal.rs`,
  `src/moduleinfo.rs`, `src/normalize.rs`, `src/tests.rs`, and
  `tests/policy.rs`;
- root `Cargo.toml` workspace membership and any exact dependency pin, plus
  generated `Cargo.lock`.

Implementation requirements:

- Fixed value sets for format (`vst2`, `vst3`, `clap`), source kind, refresh
  outcome and fixed reason codes, metadata status, verification, presence,
  artifact kind, and normalization/inventory versions.
- Budgets from design section 4.3: active roots, depth, visited entries,
  candidate artifacts, path lengths, sidecar size, declared classes, display
  string byte/UTF-16 limits, and renderer page size. Add the 60-second
  cooperative discovery deadline from section 6, decision 10.
- Injected ports for directory metadata, allowlisted sidecar reads, opened
  directory/file identity, cancellation, and monotonic time; no concrete
  filesystem or registry access in this slice.
- Bounded traversal policy that recognizes VST3 bundles, VST2 `.dll`, and CLAP
  `.clap` entries, never descends into a `.vst3` bundle, refuses reparse/recall/
  offline entries conservatively, deduplicates roots by identity, and returns
  non-authoritative outcomes without partial authoritative results.
- Bounded JSON5 parsing without evaluation: hard depth/token/string/class-count/
  numeric bounds; reject `NaN`/`Infinity`; extract only module name/version,
  factory vendor, and allowlisted class fields (`CID`, `Name`, `Vendor`,
  `Version`, `Category`, `Sub Categories`); prefer
  `Contents\Resources\moduleinfo.json` and accept legacy
  `Contents\moduleinfo.json` only when preferred is absent; map
  malformed/oversized/changed/unreadable metadata to fixed statuses without
  partial class claims.
- VST3 canonical class UID normalization (`vst3:<32 uppercase hex>`),
  allowlisted kind derivation only from explicit sub-categories, display-only
  trimming, no case/vendor/format folding, and inert-text sanitization helper
  for control/bidi characters.

Tests/checks:

- Injected-port unit tests for valid/legacy/malformed/oversized/changed/
  unreadable/ambiguous `moduleinfo.json`, VST2/CLAP filename-only candidates,
  missing roots, hint/path validation, deduplication of standard, hinted and
  user-added roots with the same opened identity, reparse/junction/cycle and
  budget outcomes, fake-clock deadline and cancellation boundaries, class-count/string
  bounds, canonical UID normalization, and no-partial-result rules.
- Boundary tests proving the crate exposes no binary-open, dynamic-loading,
  process, shell, network, or write API and that test fixtures are synthetic
  metadata-only inputs (no committed plugin binaries, no real user plugin
  folders or registry paths).
- `cargo fmt --all --check`, warning-denied Clippy for the new crate, and
  `cargo test -p fruitboard-plugin-inventory --locked` on the pinned
  toolchain. Update `tests/workspace-policy.test.mjs` only if the new workspace
  member requires it. No desktop/storage/UI wiring.

### Slice 3: Windows read-only inventory source adapter

Purpose: implement the Windows source adapter behind the Slice 2 ports while
keeping it inactive in the app and storage.

File targets:

- new `crates/plugin-inventory/src/native.rs`,
  `src/native/known_folders.rs`, `src/native/registry.rs`,
  `src/native/env.rs`, `src/native/fs.rs`, `src/native/tests.rs`, and
  `tests/windows_sources.rs`;
- `crates/plugin-inventory/Cargo.toml` and root `Cargo.toml` for exact
  `windows-sys` features needed by Known Folder, registry, environment, and
  file-identity APIs; update `Cargo.lock`;
- `crates/plugin-inventory/src/lib.rs` only to export the gated adapter.

Implementation requirements:

- Resolve standard VST3/VST2/CLAP folders through Windows Known Folder APIs,
  including explicit 32/64-bit registry views (never hardcoded `WOW6432Node`
  paths) for VST2 and FL Studio keys; support allowlisted `REG_SZ` and bounded
  `REG_EXPAND_SZ` expansion only when it yields an accepted local path.
- Parse `CLAP_PATH` as bounded semicolon-separated local paths; reject
  UNC/device/relative/alternate-stream/control/overlong paths; deduplicate
  opened roots by directory file identity; treat missing optional folders or
  keys as normal absence.
- Traverse with handle-relative metadata and bounded sidecar reads; pre-check
  and recheck sidecar identity/size after open; refuse reparse points on the
  sidecar path and links leaving the root; refuse cloud-placeholder/recall/
  offline entries; never hydrate or write anything.
- Map all failures to fixed inventory reason codes; no paths, filenames,
  plugin metadata, registry values, or raw OS errors leave the adapter.
- Do not add or link dynamic-loading, COM activation, process, shell, network,
  registry-write, or elevation APIs. Non-Windows builds expose a fixed
  unavailable adapter.

Tests/checks:

- Deterministic injected-port tests for registry view selection, placeholder
  resolution, `CLAP_PATH` validation and bounds, denied/offline/recall/replaced
  inputs, byte/identity-change sidecar races, and fixed reason mapping.
- Windows temporary synthetic-directory tests for known-folder fixtures,
  `.vst3` bundle sidecar preference/fallback, filename-only candidates,
  reparse/junction/cycle behavior, and metadata-only traversal (synthetic files
  are never opened for content). Use injected registry/Known Folder ports rather
  than reading personal registry values in tests.
- Boundary checks proving only allowlisted sidecar paths can be opened and no
  binary-loading/process APIs are imported or linked by the crate.
- Warning-denied Clippy and tests for the crate on Windows plus the portable
  pure tests; if a shared helper changes, run its existing suite as well.
  Native validation requires the shared cache/preflight rules in section 4.

### Slice 4: Device-local storage, transactional commit, and query indexes

Purpose: persist inventory observations and serve bounded, path-free pages
with explicit indexes, without adding any renderer command or UI yet.

File targets:

- new `crates/storage-sqlite/migrations/025_plugin_inventory.sql` (re-verify the
  next free migration number against live `main` and open PRs when preparing
  the slice; no open PR held a migration at this plan's baseline);
- `crates/storage-sqlite/src/migrations.rs`;
- new `crates/storage-sqlite/src/plugin_inventory/mod.rs`,
  `src/plugin_inventory/refresh.rs`, `src/plugin_inventory/query.rs`, and
  `src/plugin_inventory/tests.rs`;
- `crates/storage-sqlite/src/lib.rs` exports and any existing
  migration/storage test updates in `crates/storage-sqlite/src/tests.rs`;
- `DATA_MODEL.md` for the additive device-local tables, indexes, and sync
  exclusion.

Implementation requirements:

- Strict device-local tables for root observations/configuration, refresh
  generations, artifacts, and declared classes carrying the bounded fields in
  design section 7. Do not add paths, raw metadata, binary hashes, or sync
  projections to renderer read models.
- Store only bounded display text and fixed enum/status values; enforce
  presence (`present`/`missing`), verification (`metadata_backed`/
  `filename_only`), metadata status, canonical UID, and normalization version
  with SQL checks where practical.
- Complete-refresh transaction only: upsert roots/artifacts/classes, reconcile
  by opened file identity, preserve duplicate artifacts that declare the same
  class UID, and mark a previously present artifact `missing` only when its
  still-present root was authoritatively scanned completely. Partial, denied,
  offline, replaced, over-budget, cancelled, or stale-generation inputs commit
  nothing and leave prior committed inventory/presence intact.
- Recompute auto-discovered roots on each complete refresh. Removing a user
  folder deletes only its configuration and derived observations. Clear/reset
  removes observations, artifacts, classes and refresh history/outcomes. Keep
  user-folder configuration, plugin files, registry entries and saved data.
- Query indexes for the MVP read paths: deterministic keyset ordering over
  artifacts/presence/format and opaque IDs, artifact lookup by source root and
  file identity, class lookup by artifact and canonical UID, root/source-kind
  ordering, and latest-refresh lookup. Return at most 100 items per page (query
  limit + 1 for continuation), with bounded response bytes and generation-aware
  cursors that reject malformed, expired, or replaced-generation cursors. No
  FTS/alias/search table in the MVP. Apply format and presence filters before
  paging. Use indexed UID lookup across the committed inventory before
  filtering or paging. Flag only distinct present artifacts sharing a class.
  Missing rows neither trigger nor receive the flag.
- Audit the existing saved-reference `read_plugin_explorer` query plan; add an
  index only if existing query-plan evidence justifies it and without changing
  saved-reference semantics.

Tests/checks:

- Migration freshness, upgrade from the previous schema version, killed
  migration, backup/recovery, and schema constraint/version tests.
- Complete-only commit and rollback tests for every non-authoritative outcome;
  missing-only-on-authoritative-present-root tests; duplicate class UID kept as
  separate artifacts, with no flag for a present/missing pair;
  root identity reconciliation; clear/reset and user-folder
  removal preserve other tables/files; read-model path/privacy assertions.
- Query-index tests: keyset paging determinism, 100-item cap, limit + 1
  continuation, malformed/stale cursor rejection, no N+1/table-scan query plan
  evidence for primary pages, bounded response size, and request-shape
  validation. No client/native command, storage sync, or UI changes beyond
  storage exports.
- Storage tests and warning-denied Clippy; full workspace checks when the crate
  is integrated.

### Slice 5: Native commands, single-worker refresh, picker, and privacy boundaries

Purpose: expose typed Tauri commands over storage + the Windows adapter with
feature-gated default-disabled behavior, one bounded worker, cancellation and
stale-generation fencing, and native-only path handling.

File targets:

- new `apps/desktop/src-tauri/src/foundation/plugin_inventory.rs` with
  `src/foundation/plugin_inventory/host.rs`, `request.rs`, `projection.rs`, and
  `tests.rs` (name exact submodules before editing);
- `apps/desktop/src-tauri/src/foundation/mod.rs`;
- `apps/desktop/src-tauri/src/lib.rs` for command handlers, registration, and
  state/shutdown wiring;
- `apps/desktop/src-tauri/src/foundation/logging.rs` for `SafeDiagnostic`
  redaction/tests covering plugin folders and `.dll`/`.vst2`/`.vst3`/`.clap`
  extensions;
- `apps/desktop/src-tauri/Cargo.toml` adding an optional
  `fruitboard-plugin-inventory` dependency and an explicit `plugin-inventory`
  feature (default builds stay disabled and do not link the adapter);
- new `apps/desktop/src-tauri/permissions/plugin-inventory.toml`;
- `apps/desktop/src-tauri/capabilities/main.json` adding only the new scoped
  command permissions;
- updates to `tests/desktop-boundary.test.mjs` (capability/command alignment
  and off-command-path async check), plus `tests/workspace-policy.test.mjs` or
  new policy tests if needed; root config only if a validation script requires
  it.

Commands (vocabulary fixed here; names may be finalized in the slice PR without
widening inputs):

- `get_plugin_inventory`: schema-versioned opaque cursor/filter enums only;
  successful reads return bounded pages, status, outcomes and coverage counts
  under the display-field rules below. Expose source types as fixed enums for
  pre-refresh disclosure without scanning or reading hint values;
- `refresh_plugin_inventory`: explicit refresh start/status with opaque
  request/generation identity; no silent scan on open/startup;
- `cancel_plugin_inventory_refresh`: cancels matching active refresh by opaque
  identity;
- `clear_plugin_inventory`: reset inventory per Slice 4 after confirmation,
  invalidating stale cursors and preventing late refreshes from repopulating it;
- `add_plugin_search_folder` / `remove_plugin_search_folder` (Q2 in v1):
  the add command opens the native folder picker in Rust, validates and stores
  the path natively, and returns only an opaque root
  ID/derived label, never a path string. Do not reuse `pick_scan_root` because
  it returns a path to the renderer.

Implementation requirements:

- Renderer requests accept only schema version, opaque IDs/cursors, and fixed
  enums; reject paths, registry values, extensions, oversized payloads, and
  noncanonical identities before I/O.
- One worker/job with cooperative cancellation, single admission, late-reply
  discard, deadline checks before publication, shutdown handling, and
  generation fencing. Release the SQLite guard during filesystem I/O and run
  blocking work off the command/main path.
- Default builds return fixed disabled/unavailable envelopes; the enabled
  feature performs the bounded flow. No startup/screen-open auto-refresh,
  watcher, timer, elevation request, or global filesystem/dialog/shell/sql/
  process capability.
- **Successful reads.** Alongside opaque IDs/cursors, fixed enums, flags and
  counts, allow only bounded display labels (including names) and declared
  vendor, version, category and kind where available. Slice 6 treats display
  text as untrusted and renders it inertly. No response may expose paths,
  registry values, file identities, raw metadata or raw OS errors.
- **Errors and diagnostics.** Use fixed operation, error and diagnostic codes.
  Keep filenames, plugin/vendor names and all other display text out of error
  envelopes and logs. Exclude all inventory data from sync projections. See
  [PP-4 section 7](installed-plugin-inventory-design-20261216.md#7-metadata-recorded)
  and [section 11](installed-plugin-inventory-design-20261216.md#11-validation-expectations-for-a-later-implementation).

Tests/checks:

- Request decoder tests reject paths/registry values/extensions/oversize/
  malformed IDs/cursors/schema versions; disabled default-build state tests.
- Command-to-host integration with an injected source port and synthetic
  trees: complete commit, non-authoritative outcomes keep previous inventory
  and presence, missing only on complete present-root scan, duplicate class
  artifacts preserved, clear/reset and folder removal touch only inventory
  rows, busy/cancel/shutdown/late-reply/stale-generation races, and no scan on
  open/startup.
- Success tests verify allowed display fields and their bounds, and reject
  paths, registry values, file identities, raw metadata and raw OS errors.
- Separate failure tests inject the same names and private values and verify
  only safe codes reach error envelopes and logs. Check logs on success too
  and verify sync projections omit inventory in both cases.
- Check capability/permission alignment and no broad dialog/fs/shell/sql/
  process permissions, no binary loading/writing and off-command-path work.
- `pnpm.cmd check` plus feature-enabled native tests and warning-denied Clippy
  (`--features plugin-inventory`), and the existing feature suites touched.

### Slice 6: Client Plugin Explorer MVP UI for installed inventory

Purpose: add the installed-inventory experience inside the existing Plugins
surface, clearly separated from saved FLP reference groups, using bounded
pages and accessible states. No route or navigation redesign and no new icon
without owner approval.

File targets:

- new `apps/client/src/library/installedPlugins.ts` (types + strict decoder),
  `apps/client/src/library/InstalledPluginsPanel.tsx`,
  `installedPlugins.test.ts`, and `InstalledPluginsPanel.test.tsx`;
- `apps/client/src/library/contracts.ts` for optional inventory adapter
  methods, `native.ts` for command calls/decoders, and `native.test.ts`;
- `apps/client/src/library/fake.ts` and `fake.test.ts` for deterministic fake
  inventory data/states/races;
- `apps/client/src/library/LibraryPage.tsx`,
  `LibraryPage.test.tsx`, `LibraryPage.accessibility.test.tsx` to mount the
  panel in the existing Plugins view without changing saved-reference explorer
  behavior; `apps/client/src/library/pluginExplorer.test.ts` regression only;
- `apps/client/src/styles.css` using shared semantic tokens;
- `apps/client/src/app/navigation.ts` / `shellNavigation.test.tsx` only if the
  Plugins subtitle needs a copy update after open-PR coordination (do not churn
  nav for the MVP).

Implementation requirements:

- Explicit `refresh`/`cancel` actions; never scan on mount/open. Show never
  refreshed, last refresh time, outcome/coverage gaps/reason copy, counts, and
  clear/reset with accessible inline confirmation. Include folder add/remove
  controls and fixed format and presence filters. Before refresh, disclose
  standard locations, VST2/FL Studio registry hints, `CLAP_PATH` and user-added
  folders by source type only.
- Render installed inventory separately from the existing saved-reference
  explorer; headings/copy must say they are independent, that installation is
  not verified, and that inventory does not match or alias saved references.
- Use the exact unverified labels and per-artifact shared-class indicator
  in section 6. Show declared vendor/version/kind
  only when metadata-backed; show present/missing honestly; page at 20 shown
  items from 100-item native pages with accessible show-more controls.
- Never render paths, registry values, or device identities. Render untrusted
  names/vendors/versions/categories as inert text in `<bdi>` with existing
  control/bidi escaping; never interpret as HTML, Markdown, URLs, CSS, or
  commands; no `dangerouslySetInnerHTML`.
- Cover loading, empty, never-refreshed, ready, limited/partial/cancelled/
  failed, busy, unavailable/disabled, stale-cancel and late-reply states with
  keyboard focus, live regions, labels, reduced motion, forced colors, narrow
  390px layout, and 200% text.

Tests/checks:

- Strict decoder tests reject missing/future/malformed envelopes, unknown
  keys/states, broken totals/relationships, invalid cursors, oversized
  responses, path-like fields, and hostile metadata/control/bidi text.
- Verify the source disclosure appears before the first refresh without
  starting discovery or exposing paths, registry or environment values.
- Component/fake tests for all states, refresh/cancel/late-reply races, paging,
  filters, shared classes across pages, unverified labeling, folder changes,
  clear confirmation/cancellation, and saved-reference explorer
  non-regression.
- Accessibility tests require zero axe violations/incomplete results plus
  keyboard/focus/live-region assertions; rendered desktop/narrow/200% states
  are recorded in Slice 7 evidence. Run client lint, typecheck, tests, and build
  via the normal pinned checks.

### Slice 7: Synthetic installed-device qualification and MVP closure

Purpose: prove the feature in a fresh synthetic profile without installing or
loading real third-party plugin binaries, record rollback/limitations, and close
the MVP boundary without claiming Phase 3 exit or alias decisions.

File targets:

- new `docs/review/plugin-explorer-mvp/README.md` for implementation
  boundary, checks, synthetic fixtures/hashes, screenshots, and limitations;
- `docs/adr/010-installed-plugin-inventory-boundary.md` status update if the
  owner accepts it;
- `ARCHITECTURE.md` for the additive crate/command/storage boundary;
- `apps/desktop/package.json` only if a dedicated feature package script is
  required; otherwise no package-script change.

Validation/evidence:

- Fresh, separately identified review profile; synthetic temporary trees with
  empty synthetic `.vst3` bundles plus synthetic `moduleinfo.json`, zero-byte
  `.dll`/`.clap` placeholders, and synthetic registry/hint fixtures through
  test/deterministic ports. Never install, open, load, or execute third-party
  plugin binaries; never use or expose the owner's real plugin folders,
  registry, or profile in committed evidence.
- Exercise complete refresh, no-folder normal absence, missing root, denied/
  offline/recall/reparse/over-budget/timeout/cancelled/stale outcomes keeping
  previous state, restart/reinstall inventory persistence, clear/reset, rollback leaving
  schema intact without deleting files, and default-build disabled behavior.
- Installer/package check on Windows with the feature enabled in a fresh
  profile; existing CI applies only to unchanged code and updated heads require
  their normal checks. Capture desktop/narrow/200% text screenshots of
  synthetic states with zero axe violations; retain source/tree/toolchain/
  command/binary hashes and private evidence outside disposable compiler
  caches.
- Final-head required checks plus feature-enabled tests/Clippy; update the
  MVP review record and explicitly state what remains open. Do not mark ROADMAP
  phase gates or alias merging decided from this slice.

## 3. Shared implementation boundaries

- **No binary opening/loading anywhere.** Keep candidate files metadata-only;
  only allowlisted plain-text sidecar paths are read, bounded and revalidated.
  `SECURITY.md` and the PP-4 boundary remain authoritative.
- **Inventory is not saved-reference identity.** Do not modify
  `crates/storage-sqlite/src/plugin_explorer.rs`,
  `apps/desktop/src-tauri/src/foundation/plugin_explorer.rs`,
  `apps/client/src/library/pluginExplorer.ts`, or
  `apps/client/src/library/PluginExplorerPanel.tsx` semantics to merge, alias,
  or match inventory with saved FLP references. UI copy may co-locate two
  clearly separate sections, but identity rules stay separate.
- **Device-local and path-free renderer boundary.** Paths, registry values,
  file identities, raw metadata, and raw OS diagnostics stay in native code and
  SQLite; renderer payloads contain opaque IDs, bounded labels, fixed enums,
  and counts only. No sync projection, telemetry, crash reporting, or
  diagnostic export includes inventory state.
- **Complete or nothing.** One refresh worker; only a complete authoritative
  traversal commits. Cancelled, stale-generation, denied, offline, recall,
  replaced, skipped-link, or over-budget runs commit nothing and never infer
  missing from an unscanned subtree.
- **Feature-gated activation.** Default desktop builds register commands in
  disabled/unavailable form and do not link the Windows inventory adapter.
  Storage schema migration exists once and is upgrade/backup-tested; rolling
  back the app leaves the additive schema intact (no destructive down
  migration).
- **Existing checks stay intact.** Do not add skipped CI jobs or change
  required-check policy. New workspace crates must still satisfy workspace and
  desktop-boundary policy tests.

## 4. Evidence, cache, and disk-space rules for implementation prompts

Every implementation or validation prompt must name the owned files/worktree,
exact source boundary, local build need, required checks, unchanged-source CI
applicability, one explicit cache path and owner, the exclusive heavyweight
window, and the 30 GiB free-space reserve across every used volume. Before a
heavyweight build or fixture generation, run the read-only preflight:

```powershell
node scripts/preflight-build-storage.mjs --source <checkout> --build <build-output> --cache <cargo-cache> --evidence <retained-evidence> --estimated-output-gib <GiB>
```

Use one named writable Cargo cache (`CARGO_TARGET_DIR` explicitly), never share
it concurrently, never hardlink Cargo output into evidence, and retain logs,
synthetic fixtures, screenshots, and copied binaries outside disposable compiler
caches with provenance/hashes. Installed checks run alone under the existing
host lock after builds. Handoffs must record final source/tree/checks, cache
ownership, reusable outputs, obsolete intermediates, retained evidence, cleanup
responsibility, and measured free space. This plan itself is documentation-only:
no local native build, writable cache, or fixture generation was performed.

## 5. Risks and mitigations

1. **Scope drift from the design packet.** Section 6 resolves the delegated
   MVP questions from PP-4 and this plan. Slice 1 records those decisions.
   Keep alias merging and saved-reference linkage out of every slice.
2. **JSON5 parsing and dependency supply chain.** No JSON5 parser is currently
   in the workspace; a new exact-pinned crate needs license/audit/review, while
   an in-house parser risks subtle JSON5 gaps. Mitigation: choose and record
   one reviewed option in Slice 2, enforce explicit depth/token/string/count/
   numeric bounds, reject ambiguity, fuzz/property-test malformed inputs, and
   regenerate `Cargo.lock` in a focused PR.
3. **Windows API and feature broadening.** Known Folder, registry, and
   environment expansion need additional `windows-sys` features and careful
   explicit 32/64-bit views; workspace features are additive. Mitigation:
   narrow target-gated features, no dynamic-loading/process APIs, static
   boundary tests, and injected registry/folder ports for deterministic tests.
4. **Reparse, cloud-placeholder, and offline filesystem behavior varies.**
   Symlinks/junctions and recall files can be environment-sensitive.
   Mitigation: skip links without opt-in, opened-handle identity checks and
   visited cycles, non-authoritative outcome on skipped links, synthetic and
   Windows fixture tests, and user guidance to add the real target folder
   explicitly. Adding the target does not make a skipped subtree complete.
5. **Query budgets and large inventories.** Up to 100,000 visited entries and
   10,000 artifacts can make naive reads or UI rendering slow. Mitigation:
   bounded traversal budgets, single-worker off-command-path execution,
   deterministic 100-item keyset pages with indexes and response caps,
   limit + 1 continuation, and query-plan/bound tests. Performance
   qualification remains Phase 3 item 9.
6. **Privacy leakage of paths or untrusted metadata.** Plugin names/vendors
   and paths are private/untrusted. Mitigation: path-free read models, fixed
   diagnostic codes, `SafeDiagnostic` extension for plugin folders/extensions,
   inert `<bdi>` rendering with control/bidi escaping, strict decoders, and no
   logging/sync of raw inventory fields.
7. **Migration numbering and upgrade safety.** Open PRs may claim the next
   migration number after this baseline. Mitigation: re-check live `main` and
   open PR heads before adding migration 025; test fresh install, every
   supported upgrade path, killed migration, and backup recovery; never seed
   migration tests from personal data.
8. **UI/doc merge conflicts with open PRs.** Live open PRs #540 (client
   pictograms) and #546 (design docs), plus #553/#554/#542 docs, touch files
   adjacent to future UI/doc slices. Mitigation: this plan adds only one new
   doc; future slices rebase/coordinate before editing, and preserve
   open-PR-owned files untouched.
9. **Feature gating and CI surface drift.** A new crate/feature can fall out of
   workspace tests or capability policy tests. Mitigation: include the crate in
   workspace tests, update desktop-boundary/workspace policy tests with the
   capability additions, keep default builds disabled, and require final-head
   CI for every changed slice.

## 6. Delegated MVP decisions

These decisions apply to v1 under the merged PP-4 design, the
[owner decisions](owner-decisions-20261216.md) and the
[visual unification guide](visual-unification-guide/README.md).
Slice 1 records all ten. The slice notes below identify where to implement
and verify each choice.

1. **User-added search folders (PP-4 Q2).** Include native-picker-managed
   plugin folders in the first implementation, or defer after standard/
   registry/environment sources?

   **Include optional folders in v1.** VST2 has no single install location,
   and registry hints can miss a custom collection. Choosing the real folder
   lets the user fill that gap without authorizing a whole-drive search.

   Slices 2-3 validate and deduplicate roots by opened identity. Slices 4-6
   keep paths on the device and expose native picker add and opaque-ID removal.
   Apply the same bounds to every root. Removing a folder leaves its files
   untouched.

   Decided by Astra, delegated by Gui 2026-12-16

2. **Default-on registry/environment hints (PP-4 Q3).** Enable bounded
   read-only VST2/FL Studio registry hints and `CLAP_PATH` by default, or require
   opt-in? If enabled, unresolved FL Studio placeholders should surface as
   fixed coverage gaps rather than guesses.

   **Enable these hints by default only during an explicit refresh.**
   Existing host settings can locate plugins outside standard folders without
   asking users to enter those locations again. An unresolved placeholder
   gives no reliable location to scan.

   Slices 2-3 accept only verified, allowlisted keys and bounded local paths.
   Slices 5-6 disclose the sources before refresh and report unresolved hints
   as fixed coverage gaps without exposing their values. Missing optional keys
   are normal. Default builds keep the inventory feature disabled.

   Decided by Astra, delegated by Gui 2026-12-16

3. **Refresh triggers (PP-4 Q4).** Confirm explicit-only v1 refresh versus
   startup/screen-open auto-refresh or staleness reminders.

   **Only "Refresh inventory" starts discovery.** Opening Plugins should be
   quick and predictable. A last-refresh time gives the user enough context
   to decide when to look again without guessing when the list is stale.

   Slices 5-7 show "Never refreshed" or the last result, offer Cancel and
   test that startup, opening the view, editing folders and refreshing saved
   references never start discovery. No scheduled scans or staleness reminders.

   Decided by Astra, delegated by Gui 2026-12-16

4. **Reparse-point handling (PP-4 Q6).** Confirm conservative skip default
   versus explicit opt-in to follow links within standard roots.

   **Skip symlinks and junctions with no opt-in. Never resolve shortcuts.**
   Links can cross folder boundaries or loop. Skipping a subtree leaves its
   contents unknown, so the refresh cannot establish that a file disappeared.

   Slices 2-5 and 7 test that a skipped subtree reports a gap and commits
   nothing. A reparse on the sidecar path alone makes that metadata unavailable.
   Slice 6 suggests adding the real folder directly without promising that
   this resolves the skipped link in the original root.

   Decided by Astra, delegated by Gui 2026-12-16

5. **Unverified entry presentation (PP-4 Q8).** Approve exact user-facing copy
   for filename-only VST2/CLAP candidates and metadata coverage gaps; avoid
   implying a confirmed working plugin.

   **Use "Unverified &#x00B7; Filename only" for VST2 and CLAP and
   "Unverified &#x00B7; Metadata unavailable" for VST3 metadata gaps.**
   Both labels use a single middle dot (`U+00B7`) between spaces.
   A helper DLL can look like a plugin. Even valid metadata declares a class
   without proving it loads. PP-6 requires that distinction to be visible.

   Slices 5-7 map fixed statuses to these labels and test them with the
   explanation "Fruitboard lists files and folders. It never loads or tests
   plugins." Keep presence separate. Use text and the open-ended unverified
   mark, with no success seal.

   Decided by Astra, delegated by Gui 2026-12-16

6. **MVP inventory search/filter scope.** Should the first UI include free-text
   search or filters over declared names/vendors/categories, or only bounded
   paging/list plus outcome/gap summaries?

   **Ship paged lists, format and presence filters, and coverage summaries.**
   Defer free text and name, vendor and category filters. Those fields are
   often missing, and searching only the visible page could falsely suggest
   there were no matches elsewhere.

   Slices 4-6 apply fixed filters to the full inventory before paging, restart
   paging on filter changes and test matches beyond the first page. Keep
   saved-reference search independent and unchanged.

   Decided by Astra, delegated by Gui 2026-12-16

7. **Clear/reset behavior.** Confirm whether `clear_plugin_inventory` needs an
   explicit confirmation dialog and whether it clears refresh history/outcomes
   as well as artifacts/classes while keeping user-folder configuration.

   **Require inline confirmation with Cancel, without a modal dialog.**
   The list can be rebuilt, but clearing also loses its history. BR-4 calls
   for a clear explanation of what will be deleted. Folder choices are user
   settings and should survive.

   Slices 4-7 test "Clear inventory and refresh history? Your search folders,
   plugin files and saved references will stay." Focus Cancel first, let
   Escape cancel and restore focus. On "Clear inventory", remove all inventory
   observations, artifacts, classes and refresh outcomes, return to "Never
   refreshed" and reject stale results.

   Decided by Astra, delegated by Gui 2026-12-16

8. **Placement and copy.** Confirm installed inventory stays inside the current
   Plugins view for MVP rather than a separate tab/route or six-tab navigation
   redesign (DS-2 is a separate design/implementation decision).

   **Keep "Saved references" and "On this device" in the existing Plugins
   view.** The first describes the selected Library root. The second covers
   configured plugin locations. Separate counts and actions prevent a file
   from looking like a match for a project. DS-2 already assigns one Plugin tab.

   Slices 6-7 preserve the route and root context and verify keyboard and
   narrow layouts. Show "These lists are independent. Fruitboard does not
   match files to saved references." Each element combines a restrained
   Teenage Engineering face, blueprint ticks and 3D wireframe depth in the
   single dark theme. Use English, approved custom drawings and no emoji.

   Decided by Astra, delegated by Gui 2026-12-16

9. **Duplicate declared class presentation.** Design records multiple
   artifacts declaring the same VST3 CID without merging; decide whether MVP
   UI groups them visually by canonical CID or simply lists artifacts with
   duplicate-class indicators. No stored alias merge is implied either way.

   **List each artifact separately. Show "Shared VST3 class" on present
   artifacts that declare the same canonical CID.**
   One bundle may declare several classes. Grouping by just one
   could hide a copy or suggest the entire bundles are interchangeable.

   Slices 4-6 compute a flag across distinct present artifacts, test it across
   pages and filters and render it beside each qualifying row. Never infer
   duplicates from names or merge aliases.

   Decided by Astra, delegated by Gui 2026-12-16

10. **Inventory time deadline.** Design budgets count entries/bytes but not
    elapsed time; decide whether cooperative cancellation and count budgets are
    sufficient for v1 or a wall-clock deadline/fixed timeout reason is needed.

    **Give discovery 60 seconds per refresh, enforced cooperatively.**
    Count limits miss slow I/O. One minute gives an explicit scan room to
    work while limiting further work on a slow device. This is an initial
    safety limit, with no performance claim under RM-3.

    Slices 2-5 check monotonic elapsed time from worker start between I/O
    operations and before publication. At or beyond 60 seconds return
    `limited` with reason `time_limit` and keep the previous inventory intact.
    An in-flight OS call may finish later. Test the boundary with a fake clock
    and verify timeout feedback and retry in Slices 6-7.

    Decided by Astra, delegated by Gui 2026-12-16

## 7. Completion boundary

Completing all slices delivers the read-only installed-plugin inventory,
explicit refresh/commit safety, bounded path-free queries with indexes, and the
separated Plugin Explorer MVP UI. It does not decide alias merging or
saved-reference matching, does not change existing saved-reference grouping,
does not add automatic refresh/watchers/sync, and does not accept Phase 3
checkpoint item 9, resource budgets, or later-phase work.
