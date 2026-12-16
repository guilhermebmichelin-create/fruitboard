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

This plan does not accept the design packet's consequential decisions by
itself. Slice 1 records accepted owner decisions in an ADR before
implementation relies on them.

## 1. MVP scope and explicit non-goals

The MVP adds a read-only, device-local **installed-plugin inventory** to the
existing Plugins surface. It observes filesystem metadata, allowlisted plain-text
VST3 `moduleinfo.json` sidecars, allowlisted registry values, and `CLAP_PATH`
under fixed bounds. It is separate from saved FLP references and never changes
saved-reference grouping.

In scope:

1. Read-only inventory refresh over standard Windows VST3, VST2, and CLAP
   locations plus validated allowlisted registry/environment hints and optional
   user-added folders.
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

Purpose: settle the decisions implementation cannot invent and record the
accepted consequential architecture choices in `docs/adr/`, rather than
treating the design packet as approval.

File targets:

- new `docs/adr/010-installed-plugin-inventory-boundary.md` (number at slice
  time; update `docs/adr/README.md`);
- new `docs/review/plugin-explorer-mvp-decisions-20261216.md` recording the
  owner's answers and remaining deferrals without rewriting the design packet
  or existing owner-question records.

Decisions to record before dependent slices:

- the no-binary-read/loading boundary and read-only source list;
- separate device-local inventory tables excluded from sync and saved FLP
  reference model;
- explicit-refresh v1 trigger, complete-only commit, and conservative
  reparse-point skip default;
- whether registry/environment hints are default-on or opt-in;
- whether user-added plugin search folders ship in the first implementation;
- presentation copy for unverified filename-only VST2/CLAP candidates;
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
  string byte/UTF-16 limits, and renderer page size.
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
  missing roots, hint/path validation, reparse/junction/cycle and budget
  outcomes, cancellation boundaries, class-count/string bounds, canonical UID
  normalization, and no-partial-result rules.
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
- Auto-discovered roots are recomputed on each complete refresh; user-folder
  removal deletes only its configuration/derived observations; clear/reset
  deletes only application-owned inventory rows and never plugin files,
  registry entries, saved snapshots, or other tables.
- Query indexes for the MVP read paths: deterministic keyset ordering over
  artifacts/presence/format and opaque IDs, artifact lookup by source root and
  file identity, class lookup by artifact and canonical UID, root/source-kind
  ordering, and latest-refresh lookup. Return at most 100 items per page (query
  limit + 1 for continuation), with bounded response bytes and generation-aware
  cursors that reject malformed, expired, or replaced-generation cursors. No
  FTS/alias/search table in the MVP.
- Audit the existing saved-reference `read_plugin_explorer` query plan; add an
  index only if existing query-plan evidence justifies it and without changing
  saved-reference semantics.

Tests/checks:

- Migration freshness, upgrade from the previous schema version, killed
  migration, backup/recovery, and schema constraint/version tests.
- Complete-only commit and rollback tests for every non-authoritative outcome;
  missing-only-on-authoritative-present-root tests; duplicate class UID kept as
  separate artifacts; root identity reconciliation; clear/reset and user-folder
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
  returns path-free bounded pages/status/outcomes/coverage counts;
- `refresh_plugin_inventory`: explicit refresh start/status with opaque
  request/generation identity; no silent scan on open/startup;
- `cancel_plugin_inventory_refresh`: cancels matching active refresh by opaque
  identity;
- `clear_plugin_inventory`: app-owned rows only;
- `add_plugin_search_folder` / `remove_plugin_search_folder` only if the owner
  includes user folders (Q2): the add command opens the native folder picker in
  Rust, validates and stores the path natively, and returns only an opaque root
  ID/derived label, never a path string. Do not reuse `pick_scan_root` because
  it returns a path to the renderer.

Implementation requirements:

- Renderer requests accept only schema version, opaque IDs/cursors, and fixed
  enums; reject paths, registry values, extensions, oversized payloads, and
  noncanonical identities before I/O.
- One worker/job with cooperative cancellation, single admission, late-reply
  discard, shutdown handling, and generation fencing; release the SQLite guard
  during filesystem I/O; run blocking work off the command/main path.
- Default builds return fixed disabled/unavailable envelopes; the enabled
  feature performs the bounded flow. No startup/screen-open auto-refresh,
  watcher, timer, elevation request, or global filesystem/dialog/shell/sql/
  process capability.
- Fixed operation/error/diagnostic codes only; no paths, filenames, plugin/
  vendor names, registry values, file identities, or raw OS errors in logs or
  envelopes. Inventory data stays excluded from sync.

Tests/checks:

- Request decoder tests reject paths/registry values/extensions/oversize/
  malformed IDs/cursors/schema versions; disabled default-build state tests.
- Command-to-host integration with an injected source port and synthetic
  trees: complete commit, non-authoritative outcomes keep previous inventory
  and presence, missing only on complete present-root scan, duplicate class
  artifacts preserved, clear/reset and folder removal touch only inventory
  rows, busy/cancel/shutdown/late-reply/stale-generation races, and no scan on
  open/startup.
- Privacy/logging tests for no path/name/raw-error leakage; capability/
  permission alignment and no broad dialog/fs/shell/sql/process permissions;
  boundary tests for no binary loading/writing; off-command-path check.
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
  clear/reset (with accessible confirmation if implemented).
- Render installed inventory separately from the existing saved-reference
  explorer; headings/copy must say they are independent, that installation is
  not verified, and that inventory does not match or alias saved references.
- Label `filename_only` VST2/CLAP and metadata-gap entries as unverified
  candidates, not confirmed working plugins; show declared vendor/version/kind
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
- Component/fake tests for all states, refresh/cancel/late-reply races, paging,
  unverified labeling, clear confirmation, and saved-reference explorer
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
  offline/recall/reparse/over-budget/cancelled/stale outcomes keeping previous
  state, restart/reinstall inventory persistence, clear/reset, rollback leaving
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

1. **Open owner decisions block scope.** Alias merging is undecided; user
   folders, default-on hints, refresh triggers, reparse opt-in, and unverified
   presentation remain open in PP-4 section 10. Mitigation: Slice 1 records
   decisions; Slices 2-4 keep policy configurable and storage neutral; user
   folder UI stays gated behind Q2; alias/linkage stays out of every slice.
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
   Mitigation: conservative skip default, opened-handle identity checks and
   visited cycles, non-authoritative outcome on skipped links, synthetic and
   Windows fixture tests, and user guidance to add the real target folder
   explicitly (if user folders ship).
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

## 6. Open questions for owner decision or slice review

1. **User-added search folders (PP-4 Q2).** Include native-picker-managed
   plugin folders in the first implementation, or defer after standard/
   registry/environment sources? Recommendation: include them, but keep Slice
   5/6 user-folder UI gated until decided.
2. **Default-on registry/environment hints (PP-4 Q3).** Enable bounded
   read-only VST2/FL Studio registry hints and `CLAP_PATH` by default, or require
   opt-in? If enabled, unresolved FL Studio placeholders should surface as
   fixed coverage gaps rather than guesses.
3. **Refresh triggers (PP-4 Q4).** Confirm explicit-only v1 refresh versus
   startup/screen-open auto-refresh or staleness reminders. This plan assumes
   explicit-only; automatic refresh would need separate I/O/privacy review.
4. **Reparse-point handling (PP-4 Q6).** Confirm conservative skip default
   versus explicit opt-in to follow links within standard roots. This plan
   assumes skip and record a coverage gap/non-authoritative outcome.
5. **Unverified entry presentation (PP-4 Q8).** Approve exact user-facing copy
   for filename-only VST2/CLAP candidates and metadata coverage gaps; avoid
   implying a confirmed working plugin.
6. **MVP inventory search/filter scope.** Should the first UI include free-text
   search or filters over declared names/vendors/categories, or only bounded
   paging/list plus outcome/gap summaries? This plan keeps MVP queries to
   bounded keyset pages/fixed filters; saved-reference matching is excluded.
7. **Clear/reset behavior.** Confirm whether `clear_plugin_inventory` needs an
   explicit confirmation dialog and whether it clears refresh history/outcomes
   as well as artifacts/classes while keeping user-folder configuration.
8. **Placement and copy.** Confirm installed inventory stays inside the current
   Plugins view for MVP rather than a separate tab/route or six-tab navigation
   redesign (DS-2 is a separate design/implementation decision).
9. **Duplicate declared class presentation.** Design records multiple
   artifacts declaring the same VST3 CID without merging; decide whether MVP
   UI groups them visually by canonical CID or simply lists artifacts with
   duplicate-class indicators. No stored alias merge is implied either way.
10. **Inventory time deadline.** Design budgets count entries/bytes but not
    elapsed time; decide whether cooperative cancellation and count budgets are
    sufficient for v1 or a wall-clock deadline/fixed timeout reason is needed.

## 7. Completion boundary

Completing all slices delivers the read-only installed-plugin inventory,
explicit refresh/commit safety, bounded path-free queries with indexes, and the
separated Plugin Explorer MVP UI. It does not decide alias merging or
saved-reference matching, does not change existing saved-reference grouping,
does not add automatic refresh/watchers/sync, and does not accept Phase 3
checkpoint item 9, resource budgets, or later-phase work.
