# Plugin Explorer MVP decisions recorded 2026-12-16

Date: 2026-12-16. Decision authority: the delegated decisions in section 6 of
the [Plugin Explorer MVP implementation plan](plugin-explorer-mvp-implementation-plan-20261216.md),
decided by Astra and delegated by Gui. This record carries those decisions into
the implementation contract; it does not rewrite the merged
[PP-4 design packet](installed-plugin-inventory-design-20261216.md) or the
[owner decision record](owner-decisions-20261216.md), and it does not reopen
any decision below.

The corresponding architecture boundary is
[ADR-010](../../docs/adr/010-installed-plugin-inventory-boundary.md). This
record and ADR-010 are the Slice 1 prerequisite required before dependent
implementation slices; they are included with the Slice 2 policy crate. The
verified Slice 3 Windows registry hint allowlist (keys, layouts, views, and
per-row decision) is recorded in the
[PP-4 Slice 3 registry hint allowlist decision](plugin-explorer-mvp-slice3-registry-allowlist-20261217.md).

## Boundary carried into implementation

- **No binary read or loading:** inventory is metadata-only. Candidate `.dll`,
  `.clap`, and `.vst3` binaries are never opened, loaded, validated, or
  executed. Only directory metadata, opened directory/file identity,
  allowlisted read-only VST2/FL Studio registry hints, `CLAP_PATH`, and the two
  bounded VST3 plain-text `moduleinfo.json` sidecars are observed.
- **Read-only sources:** v1 observes standard Windows VST3/VST2/CLAP locations,
  validated allowlisted registry/environment hints, and optional user-added
  folders. Missing optional standard folders or keys are normal absence;
  unresolved hints are fixed coverage gaps without exposing values. Reparse
  points/shortcuts are skipped without opt-in; a skipped subtree makes the
  refresh non-authoritative. No full-drive search, shortcut resolution, watcher,
  automatic refresh, network, or non-Windows discovery is added.
- **Separate device-local storage and path-free renderer boundary:** inventory
  stays in separate device-local tables excluded from sync, telemetry, crash
  reporting, and diagnostic export. Paths, registry values, file identities,
  raw metadata, and raw OS diagnostics stay native; later renderer pages expose
  opaque IDs/cursors, fixed enums, bounded display text, and counts only.
- **Separate from saved references:** inventory does not rename, regroup,
  match, or attach to saved FLP references and never changes the existing
  saved-reference Plugin Explorer identity/grouping or query semantics.
  Alias merging and saved-reference linkage remain **open** (owner decision
  PP-4).
- **Explicit complete-only refresh:** only the explicit refresh action starts
  discovery, with one bounded worker, cooperative cancellation, stale-generation
  fencing, and the 60-second deadline below. Only complete authoritative
  traversal commits; partial/limited/cancelled/failed/stale/denied/offline/
  recall/reparse/replaced outcomes commit nothing and preserve prior committed
  inventory and presence. Missing presence is inferred only from a complete
  scan of a still-present root.
- **Unverified meaning:** the inventory lists files/folders; it never loads or
  tests plugins. Presence does not prove a plugin is valid, loadable, or
  compatible with FL Studio.

## The ten delegated decisions

### 1. User-added search folders (PP-4 Q2)

**Include optional native-picker-managed plugin search folders in v1.** VST2
has no single install location and registry hints can miss custom collections;
a real selected folder fills that gap without authorizing whole-drive search.

Validate and deduplicate roots by opened directory identity; apply the same
bounds to every root. Later slices keep paths device-local and expose native
picker add plus opaque-ID removal. Removing a user folder deletes only its
configuration and derived observations, leaving plugin files untouched.

### 2. Default-on registry/environment hints (PP-4 Q3)

**Enable bounded read-only VST2/FL Studio registry hints and `CLAP_PATH` by
default only during an explicit refresh.** Accept only verified allowlisted keys
and bounded local paths. Missing optional keys are normal. Unresolved
placeholders/hints surface as fixed coverage gaps without exposing their
values. Default application builds keep the inventory feature disabled and do
not link the Windows adapter.

### 3. Refresh triggers (PP-4 Q4)

**Only “Refresh inventory” starts discovery.** There is no startup,
screen-open, navigation, folder-edit, or saved-reference auto-refresh, no
scheduled scan, and no staleness reminder. Show “Never refreshed” or the last
result/time, coverage gaps, counts, and explicit Refresh/Cancel actions.
Opening the view, editing folders, or refreshing saved references never starts
discovery.

### 4. Reparse-point handling (PP-4 Q6)

**Skip symlinks and junctions with no opt-in; never resolve shortcuts.** Links
can leave folder boundaries or loop. Skipping a subtree leaves its contents
unknown, so the refresh reports a fixed coverage gap and commits nothing; a
reparse on a VST3 sidecar path alone makes that metadata unavailable. A user
can add the real target folder explicitly without promising that this resolves
a skipped link in the original root.

### 5. Unverified entry presentation (PP-4 Q8)

Use the exact labels:

- **“Unverified · Filename only”** for VST2 and CLAP candidates (single middle
  dot `U+00B7` between spaces); and
- **“Unverified · Metadata unavailable”** for VST3 metadata gaps.

Keep the explanation **“Fruitboard lists files and folders. It never loads or
tests plugins.”** A helper DLL can look like a plugin, and even valid metadata
declares a class without proving it loads. Keep presence separate from
verification, use text plus the open-ended unverified mark, and never imply a
confirmed working plugin or success seal. Map fixed metadata statuses to these
labels in later slices.

### 6. MVP inventory search/filter scope

**Ship paged lists, format and presence filters, and coverage summaries.**
Defer free-text search and name/vendor/category filters. Apply filters to the
full committed inventory before paging, restart paging on filter changes, and
test matches beyond the first page. Keep saved-reference search independent and
unchanged.

### 7. Clear/reset behavior

**Require inline confirmation with Cancel, without a modal dialog.** Explain
what is cleared with the exact prompt: **“Clear inventory and refresh history?
Your search folders, plugin files and saved references will stay.”** Focus
Cancel first; Escape cancels and restores focus. Clearing removes inventory
observations, artifacts, classes, refresh history, and outcomes, returns to
“Never refreshed”, invalidates stale cursors/results, and preserves user-folder
configuration, plugin files, registry entries, and saved data.

### 8. Placement and copy

**Keep “Saved references” and “On this device” in the existing Plugins view
for the MVP**, not a separate tab/route or six-tab navigation redesign.
“Saved references” describes the selected Library root; “On this device”
covers configured plugin locations. Keep separate counts/actions and show:
**“These lists are independent. Fruitboard does not match files to saved
references.”** Preserve the route/root context and verify keyboard and narrow
layouts. Use the approved single dark theme and visual direction without
inventing new icons or emoji in this slice.

### 9. Duplicate declared class presentation

**List each artifact separately and show “Shared VST3 class” on present
artifacts that declare the same canonical VST3 class ID.** Do not merge
artifacts or aliases. Compute the flag across distinct present artifacts,
filter before paging, test it across pages and filters, and render it beside
each qualifying row. Never infer duplicates from names, vendors, or formats;
missing rows neither trigger nor receive the flag.

### 10. Inventory time deadline

**Give discovery 60 seconds per refresh, enforced cooperatively.** Start the
monotonic elapsed-time check at worker start and check between I/O operations
and before publication. At or beyond 60 seconds return `limited` with reason
`time_limit`, keep previous committed inventory/presence intact, and never
publish partial results. An in-flight OS call may finish later. This is an
initial safety limit, not a performance claim.

## Remaining open or deferred items

- **Alias merging and saved-reference linkage remain open.** No alias table,
  fuzzy matching, format equivalence, or automatic saved-reference resolution
  is decided or authorized.
- **Phase 3 performance qualification and checkpoint item 9 are not accepted**
  by these decisions; performance measurement remains separate planned work.
- Uninstall-registry product inventory, native FL Studio built-ins,
  `$APPFOLDER\VST3`, automatic refresh/watchers, sync/telemetry/crash reporting,
  diagnostic export of inventory state, and non-Windows discovery remain out of
  scope for the MVP.
- Storage/migration, native command, UI, and synthetic qualification details
  belong to the ordered later slices in the implementation plan; no required
  CI check or check-policy change is authorized here.
