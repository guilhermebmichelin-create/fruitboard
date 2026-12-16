# Installed-plugin inventory design (PP-4)

Status: **Design only. No implementation, schema migration, UI, or owner
acceptance of the open questions below is implied.**
Date: 2026-12-16.
Owner decision: on 2026-12-16 the owner requested an inventory-based design for
identifying installed plugins (PP-4). Alias merging remains **not decided** and
is recorded in [Open questions](#10-open-questions).
Related context:
[owner open questions PP-4](owner-open-questions-20261215.md#pp-4-should-plugin-identity-stay-exact-saved-references-or-include-installed-inventoryalias-merging),
[SECURITY.md](../../SECURITY.md),
[DATA_MODEL.md](../../DATA_MODEL.md),
[plugin-explorer-254 review](plugin-explorer-254/README.md), and
[FLP_PARSER.md](../../FLP_PARSER.md).

This is a review design packet, not an ADR. If the owner later accepts a
consequential architecture decision from this document (for example the
no-binary-read boundary or a storage shape), record that accepted decision in
`docs/adr/` rather than treating this packet as approval.

## 1. Purpose and meaning

A user wants Fruitboard to show which audio plugins are installed on the
computer. Fruitboard must do that without loading, executing, or validating
plugin binaries. `SECURITY.md` forbids loading VST/native DLLs to determine
availability; plugin folders and registry values are untrusted inputs.

The inventory is a **read-only observation of what is present in known install
locations and configured hints**. It is not proof that:

- a file is a valid or working plugin;
- FL Studio or another host will load it;
- a saved FLP reference resolves to it;
- a plugin is licensed, activated, or compatible with the installed host; or
- a missing file was uninstalled.

The inventory is separate from updated FLP saved-reference grouping. It does
not rename, regroup, or enrich Plugin Explorer groups, and it does not match
saved FLP references to installed artifacts. That matching and alias question
is open (section 10).

Scope for this design is the Windows desktop application. Other operating
systems need their own location, registry-equivalent, and threat review.

## 2. Security boundary: inventory only, no binary loading

The decisive boundary is stricter than "do not execute the plugin": Fruitboard
**never opens a plugin binary for reading or loading**. It reads filesystem
metadata, allowlisted plain-text sidecar metadata, and allowlisted registry
values only.

| Allowed observation | Examples and bounds |
| --- | --- |
| Directory and file metadata | Names, extension, file/bundle kind, attributes, size, modification time, volume/file identity through bounded metadata traversal |
| Allowlisted VST3 sidecar metadata | `Contents\Resources\moduleinfo.json` (preferred) or legacy `Contents\moduleinfo.json`, read as bounded plain text and parsed as JSON5 without evaluation |
| Allowlisted registry string values | VST2 default path values and verified FL Studio plugin-search-path values, read-only with explicit 32/64-bit registry views |
| Allowlisted environment value | `CLAP_PATH` directory list, treated as untrusted path strings with validation and bounds |
| Application-owned state | Inventory observations and refresh status in the local SQLite database, which only Rust writes |

Explicitly prohibited:

- Opening `.dll`, `.clap`, or single-file `.vst3` binaries for content, even
  to inspect headers, PE version resources, icons, signatures, strings, or
  exports.
- `LoadLibrary`/`LoadLibraryEx`, `GetProcAddress`, COM/ActiveX activation,
  VST2 `VSTPluginMain`, VST3 factory calls, CLAP `clap_entry` lookup, or any
  plugin entry-point call.
- Launching installers, uninstallers, hosts, scripts, or helper processes;
  invoking shell commands; or registering/unregistering DLLs.
- Reading FLP files, project databases, presets, license stores, or account
  services during inventory refresh.
- Writing, renaming, deleting, or moving anything in plugin folders or the
  Windows registry.
- Network access, telemetry, or syncing inventory data.

Consequences of this boundary are accepted honestly:

- **VST3** can have rich metadata when its optional `moduleinfo.json` exists
  and parses; otherwise only the bundle/file name and location are observed.
- **VST2** has no standard plain-text sidecar metadata. Its stable plugin ID,
  vendor, version, and class type normally require loading the DLL, so v1
  records filename/path candidates only. Helpers or unrelated DLLs in a plugin
  folder can therefore appear as unverified candidates.
- **CLAP** plugin IDs and descriptors live behind loading `clap_entry` and
  calling its factory. v1 never does that, so CLAP entries are also
  filename/path candidates unless a future reviewed plain-text sidecar
  standard exists.
- **Architecture** (32/64-bit, Arm64EC) is not parsed from PE headers. It can
  be shown only where metadata explicitly declares it; otherwise it is unknown.
  Path conventions hint at 32/64-bit placement but are not treated as proof.

## 3. Inventory sources on Windows

Resolve standard folders through Windows Known Folder APIs rather than
hard-coded `C:\` strings or arbitrary process environment variables. Treat
missing standard folders or missing registry keys as normal absence, not as
errors. Registry and environment-derived roots are hints: validate them as
absolute drive-letter local paths, reject UNC/device/relative/alternate-stream
forms and control characters, bound their length, and deduplicate opened roots
by directory file identity rather than by string spelling.

### 3.1 VST3 locations

VST3 defines fixed install levels and does not require plugin registry
registration. Sources:

| Source | Path | Notes |
| --- | --- | --- |
| User | `%LOCALAPPDATA%\Programs\Common\VST3` (`FOLDERID_UserProgramFilesCommon\VST3`) | Primarily development/per-user installs; scan first by spec priority |
| Global 64-bit | `%ProgramFiles%\Common Files\VST3` (`FOLDERID_ProgramFilesCommon\VST3`) | Standard system folder |
| Global 32-bit | `%ProgramFiles(x86)%\Common Files\VST3` | Only present/useful for 32-bit plugins on 64-bit Windows |
| Application (spec priority 3) | `$APPFOLDER\VST3` | Host-application-local plug-ins; intentionally out of scope for Fruitboard v1 (section 9) because Fruitboard is not an audio host with its own `$APPFOLDER` plug-in tree |
| FL Studio-documented | `%ProgramFiles%\VST3`, `%ProgramFiles(x86)%\VST3` | FL Studio documents these alongside Common Files; include only when present |

The implementation must confirm exact folder ordering and scan behavior for
the targeted Windows versions with synthetic fixtures. The VST3 spec notes
that symbolic links or shortcuts may be used from predefined folders; v1
handles reparse points conservatively (section 5.2).

### 3.2 VST2 locations

VST2 has no mandatory single install folder. Scan the common documented
defaults and merge paths from the VST2 registry convention:

| Source | Path or value | Notes |
| --- | --- | --- |
| Common 64-bit | `%ProgramFiles%\Common Files\VST2` | Recommended modern location; may not exist on older systems |
| Common 32-bit | `%ProgramFiles(x86)%\Common Files\VST2` | 32-bit on 64-bit Windows |
| Program Files | `%ProgramFiles%\VSTPlugins`, `%ProgramFiles(x86)%\VSTPlugins` | Common vendor/legacy defaults |
| Steinberg | `%ProgramFiles%\Steinberg\VSTPlugins`, `%ProgramFiles(x86)%\Steinberg\VSTPlugins` | Original Steinberg default |
| Steinberg Common Files | `%ProgramFiles%\Common Files\Steinberg\VST2`, `%ProgramFiles(x86)%\Common Files\Steinberg\VST2` | Documented Cubase-era variant |

VST2 registry hints (read-only; support `REG_SZ` and `REG_EXPAND_SZ` with
bounded environment expansion only when it produces an accepted absolute local
path):

| Hive/key | Value | View |
| --- | --- | --- |
| `HKCU\Software\VST` | `VSTPluginsPath` | Current-user view |
| `HKLM\SOFTWARE\VST` | `VSTPluginsPath` | Explicit 64-bit registry view on 64-bit Windows |
| `HKLM\SOFTWARE\VST` (32-bit view, visible as `WOW6432Node\VST`) | `VSTPluginsPath` | Explicit 32-bit registry view, not by hardcoding the redirected path |

Installers do not always respect these values, and users often install VST2
plugins in custom folders. The registry hints alone cannot be treated as a
complete VST2 inventory.

### 3.3 CLAP locations

CLAP's `entry.h` lists two standard Windows search paths
(`%COMMONPROGRAMFILES%\CLAP` and `%LOCALAPPDATA%\Programs\Common\CLAP`) and
requires a host to consult `CLAP_PATH`. The 32-bit Common Files folder below is
a Fruitboard extension, not a CLAP specification path:

| Source | Path or value | Notes |
| --- | --- | --- |
| Common Files | `%COMMONPROGRAMFILES%\CLAP` | Standard Windows location from `entry.h` |
| Common Files 32-bit | `%ProgramFiles(x86)%\Common Files\CLAP` | Fruitboard extension, not a CLAP spec path; include when present for 32-bit plugins |
| User | `%LOCALAPPDATA%\Programs\Common\CLAP` | Standard Windows location from `entry.h` |
| Environment | `CLAP_PATH` | Semicolon-separated directory list; validate each entry as an absolute local path and bound entry count/length |

There is no standard CLAP registry key. Do not invent one, and do not scan
`PATH` for `.clap` files.

### 3.4 FL Studio custom plugin search paths

FL Studio stores custom VST2 search folders in the registry; this is valuable
because VST2 has no fixed folder. The key layout has changed across FL Studio
versions. Candidate allowlisted keys, to be verified with synthetic registry
fixtures before enabling an adapter:

- `HKCU\Software\Image-Line\Shared\Plugin search paths`
- `HKLM\Software\Image-Line\Shared\Plugin search paths`
- Older/version-specific `HKCU\Software\Image-Line\<FL Studio version>\Search paths` layouts, only if a verified adapter exists

Read only bounded string values that look like absolute local paths. If a
value contains FL Studio placeholders such as `%FLPath%`, resolve them only
from a separately allowlisted, verified FL Studio path value; if it cannot be
resolved safely, record a fixed coverage gap and do not guess. Unrecognized
key layouts are ignored with a fixed coverage reason rather than recursively
dumping the registry.

### 3.5 User-added search folders

Because VST2 (and third-party CLAP/VST3 layouts) may live in arbitrary custom
folders not present in any registry hint, the design proposes optional
user-managed **plugin search folders**:

- Added only through the existing native folder picker (no renderer path
  string), stored device-local, removable without touching files.
- Each folder is treated as an explicit root with the same read-only,
  bounded, no-binary-read traversal as standard roots.
- No automatic whole-drive search, no following `.lnk` shortcuts, no scanning
  of user documents or project roots by default.

Whether this folder management ships in the first implementation slice is an
open question (section 10), not a requirement of this design.

### 3.6 Uninstall registry entries (not a v1 source)

The Windows uninstall keys (`HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall`,
its `WOW6432Node` 32-bit view, and the `HKCU` equivalent) describe installed
products/installers, not plugin binaries or declared plugin classes. Mapping
product entries such as `DisplayName`/`Publisher` to plugin artifacts would
invite name-based alias merging, which is not decided. They are deliberately
**not** used to derive identity or expand scan roots in v1. Keeping a separate
installed-product list for later is an open question.

## 4. Discovery and metadata extraction

### 4.1 Candidate artifacts

Within each validated root, traverse with explicit bounds and recognize:

- **VST3:** file or directory bundle whose name ends in `.vst3`
  (case-insensitive). Do not descend into a `.vst3` bundle for plugin
  discovery; only inspect the allowlisted metadata paths below.
- **VST2:** `.dll` files. Because validity cannot be verified without loading,
  record each as a filename-only candidate, not a confirmed plugin.
- **CLAP:** file or directory ending in `.clap` (case-insensitive). Record as a
  filename-only candidate; never call `clap_entry`.

Do not infer identity, vendor, instrument/effect kind, or validity from a file
name beyond using the filename stem as a display label. Wildcard/duplicate
extensions and reserved device names follow the existing path-component
validation rules; reject invalid/odd names as coverage gaps rather than
trying to normalize them into a different path.

### 4.2 VST3 `moduleinfo.json`

Per the VST3 specification, `moduleinfo.json` is optional and encoded in
JSON5. Prefer `Contents\Resources\moduleinfo.json`; accept legacy
`Contents\moduleinfo.json` only when the preferred file is absent. Do not
follow reparse points inside the bundle for these reads.

Parsing is bounded and never evaluates code:

- Open read-only; reject if size exceeds 256 KiB before reading; read at most
  that many bytes; recheck identity/size after open to reject a changed file.
- Parse JSON5 with a reviewed Rust parser using explicit depth, token, string,
  class-count, and numeric bounds; no JavaScript execution, no unbounded
  recursion, no `NaN`/`Infinity` acceptance.
- Extract only allowlisted fields: module `Name`, `Version`, factory
  `Vendor`; and for each class `CID`, `Name`, `Vendor`, `Version`,
  `Category`, and `Sub Categories`. Do not persist `URL`, `E-Mail`, snapshot
  paths, icons, or the raw JSON.
- Treat only classes with `Category == "Audio Module Class"` as declared plugin
  classes. Controller/compatibility entries may be counted or ignored, but
  must not be presented as additional plugins. Malformed/oversized/duplicate-
  ambiguous metadata leaves the artifact present with a fixed
  `metadata_status` (`malformed`, `oversized`, `changed`, `unreadable`) and no
  partial class claims.
- Bound each stored/displayed string (for example 256 UTF-8 bytes and 128
  UTF-16 units where applicable); preserve whether a value was declared or
  missing instead of inventing vendor/version values.

### 4.3 Traversal budgets and outcomes

The implementation must define fixed limits and test them before enabling a
release. Proposed budgets, subject to implementation review and performance
evidence:

| Boundary | Proposed maximum |
| --- | --- |
| Active scan roots (standard + registry/env hints + manual) | 64 |
| Directory depth per root | 16 |
| Directory entries visited across one refresh | 100,000 |
| Candidate artifacts discovered | 10,000 |
| Root path length / total paths | 4,096 UTF-16 units / bounded aggregate |
| Metadata sidecar per bundle | 256 KiB |
| Declared classes per module | 256 |
| Displayed metadata string | 256 UTF-8 bytes / 128 UTF-16 units fallback |
| Inventory page returned to renderer | 100 items |

Outcomes follow the repository's existing fail-closed pattern:

- A missing optional standard folder or absent registry key is normal.
- A root that exists but is denied, offline/recall, unreadable, replaced during
  traversal, or over budget yields a fixed non-authoritative refresh outcome
  with a safe reason code; no partial authoritative inventory is committed.
- A single artifact with bad metadata is an artifact-level coverage gap in an
  otherwise complete traversal; its presence is still observable from
  directory metadata, but no class metadata is claimed.

## 5. Security controls for traversal and paths

### 5.1 Inputs and paths

- Registry and environment roots are untrusted data. Normalize through opened
  directory handles; verify absolute local drive path, reject UNC/device
  namespaces (`\\?\`, `\\.\`), relative paths, alternate data streams,
  control/NUL characters, and overlong paths.
- Deduplicate roots by volume/file identity captured from the opened directory,
  not by case-folded string equality, so junctions/case variants cannot cause
  duplicate work or double claims.
- Expand environment strings only with a bounded Windows API and then
  revalidate; never pass a registry value to a shell or command line.
- Never follow `.lnk` shortcut files.

### 5.2 Reparse points and cycles

- Prefer not following directory symlinks/junctions/reparse points that leave
  the opened root; track visited file identities to prevent loops. Record
  skipped links as a coverage note instead of silently claiming completeness.
- A user who keeps plugins behind a symlink can add the real target folder
  explicitly as a plugin search folder, where it becomes an authorized root.
- Refuse cloud-placeholder/recall/offline entries rather than hydrating them.
- Do not follow reparse points along the VST3 metadata sidecar path; if a
  bundle contains one, mark metadata unavailable rather than resolving it.

### 5.3 Untrusted metadata

- Plugin names, vendor, version, and categories are untrusted text. Render as
  text inside `<bdi>` with control/bidi escaping as existing UI does; never
  interpret as HTML, URLs, CSS, or commands, and never construct a URL from
  metadata.
- Reject or sanitize control/bidi characters and bound lengths at the native
  projection; keep raw malformed values out of logs and errors.
- Metadata does not grant authority to open any path, launch any process, or
  read any binary.

### 5.4 Privacy and boundaries

- Inventory, absolute paths, volume/file identities, registry values, and
  observed metadata are **device-local**. They are excluded from sync
  projections, telemetry, crash reporting, and logs.
- Renderer commands accept only schema-versioned opaque IDs/cursors/request
  enums, never filesystem paths or registry values. New commands need scoped
  Tauri permissions and boundary tests like existing scan/export commands.
- Logs and diagnostics emit fixed operation/diagnostic codes only: no paths,
  filenames, plugin names, vendors, registry values, raw OS errors, or file
  identities. Extend `SafeDiagnostic` redaction/tests for plugin folders and
  extensions (`.dll`, `.vst2`, `.vst3`, `.clap`).
- Native scan runs without elevation and requests no administrator rights; if
  a key/root is denied, return a fixed unavailable/denied outcome.
- A clear/reset inventory command deletes only application-owned inventory
  rows, never plugin files or registry entries.

## 6. Identity and normalization rules

The design keeps three distinct records so identity claims stay honest:

1. **Root record** - source kind, device-local path, opened directory file
   identity, enabled state.
2. **Artifact record** - one observed file or bundle at one location, with
   format, display label, local file identity/fingerprint
   (volume/file ID, size, mtime), metadata status, and presence.
3. **Declared class record** - only for VST3 classes explicitly declared in a
   valid `moduleinfo.json`, identified by its canonical class ID.

### 6.1 Normalization

- **Format** uses fixed values `vst2`, `vst3`, `clap`. `native` FL Studio
  built-in plugins are not discovered here. If storage already reserves
  `other`/`unknown`, do not map Ambiguous cases into them by name heuristic.
- **Windows path** comparison for root/artifact reconciliation uses opened
  file identity where available; stored display paths preserve original
  spelling. Normalize separators/trailing separators only for canonical
  construction, never by resolving through a shell. Do not expand arbitrary
  variables beyond the allowlisted registry handling.
- **VST3 class ID** is normalized to the canonical form used in
  `moduleinfo.json`: uppercase 32-character hexadecimal UID (accept and strip
  surrounding braces/hyphens if present, then require exactly 32 hex
  characters). Its exact identity key is namespaced as `vst3:<UID>`. Invalid
  or missing CIDs are not invented.
- **Names and vendors** are stored as bounded observed display text. Trimming
  surrounding whitespace is display normalization only. Do **not** case-fold,
  transliterate, strip version suffixes, apply Unicode compatibility folding,
  or otherwise merge names to create identity. Record a
  `normalization_version` for any display-normalization rule that changes.
- **Kind** (`instrument`/`effect`/`unknown`) is derived only from explicit
  VST3 `Sub Categories` allowlist entries (`Instrument`/`Synth` to instrument,
  `Fx` to effect). Never guess kind from a filename or vendor.

### 6.2 Identity rules and non-claims

- A VST2 or CLAP artifact has **no cross-machine stable plugin identity** in
  v1 because obtaining its declared ID requires binary loading. Its identity
  is local artifact identity (path/file identity); the filename stem is only a
  display label.
- A VST3 artifact without valid `moduleinfo.json` likewise has only local
  artifact identity, not a class ID.
- A VST3 class with declared CID has exact class identity `vst3:<UID>`. If the
  same CID appears in multiple artifacts/locations, record that they declare
  the same class while keeping both installation artifacts visible; do not
  silently delete a duplicate install or merge copies into one path.
- Two artifacts with different names, formats (VST2 vs VST3 vs CLAP), vendors,
  or case are **not merged**. No alias table is populated by this design.
- File content hashing is not used; two distinct files at different paths are
  different artifacts even if they may contain the same plugin.

## 7. Metadata recorded

Logical device-local records (final SQLite schema and migration belong to an
implementation slice; names here are descriptive):

| Record | Fields (bounded; device-local unless noted) |
| --- | --- |
| Root | opaque ID, source kind (`vst3-standard`, `vst2-standard`, `vst2-registry`, `clap-standard`, `clap-path-env`, `fl-studio-registry`, `user-folder`), path, opened directory file identity, active flag, last observed outcome |
| Refresh | opaque ID/generation, started/completed timestamps, outcome (`complete`/`partial`/`limited`/`cancelled`/`failed`), fixed reason code, counts, budget-limit flags, schema/inventory version |
| Artifact | opaque ID, format, file-vs-bundle kind, display label, device-local path, volume/file ID, size, modification time, source root ID/kind, verification (`metadata_backed`/`filename_only`), metadata status, presence (`present`/`missing`), first/last seen refresh |
| Declared class | opaque ID, artifact ID, format `vst3`, canonical class UID, display name, vendor, version, category, bounded sub-categories, kind, metadata source/version, normalization version |

Renderer read models expose only path-free bounded pages: opaque IDs, format,
display label, vendor/version/kind where declared, metadata status, presence,
and refresh/coverage counts/status. Absolute paths, registry values, volume/file
IDs, and raw errors stay native and device-local, consistent with export
enumeration boundaries. If a root needs a user-facing label, derive/bound it
without exposing the full device path.

Explicitly **not** stored: binary bytes or hashes, plugin icons/screenshots,
preset/sample/library paths, license or account state, URLs/emails from
metadata, raw `moduleinfo.json`, raw registry/OS diagnostics, or any mapping to
saved FLP plugin references.

## 8. Refresh and update strategy

- **Explicit, on-demand refresh** is the v1 trigger: a native command starts
  one bounded inventory refresh, owned by a single worker/job with cooperative
  cancellation and stale-generation fencing. No filesystem watcher on plugin
  folders and no periodic background scan are required by this design.
- The UI shows whether inventory was never refreshed, last refresh time,
  outcome/coverage gaps, and lets the user refresh or cancel. Opening a screen
  does not silently scan; refreshing is a user action. Whether startup or
  screen-open auto-refresh is desirable remains an open question.
- A refresh traverses all active roots under the section 4.3 budgets. Only a
  **complete** traversal commits: upsert observed roots/artifacts/classes,
  reconcile by file identity, and mark a previously present artifact `missing`
  only when its still-present root was authoritatively scanned and the
  artifact was absent. Missing is reversible presence, not deletion; history
  metadata is not rewritten to pretend it never existed.
- A root that is denied, unavailable, offline/recall, changed mid-traversal, or
  over budget makes the refresh non-authoritative: commit nothing, keep the
  previous committed inventory/presence intact, and return a fixed outcome and
  reason code. Cancelled or stale-generation results also commit nothing and
  late replies are discarded.
- Removing a user-added search folder deletes only its configuration and
  derived observations for that root in the app database; plugin files and
  registry entries are untouched. Auto-discovered roots are recomputed from
  standard locations/config on each complete refresh.
- Refresh never reads FLP bytes, never alters FLP snapshots or Plugin Explorer
  saved-reference groups, and never loads or executes a plugin. No refresh
  interval/timer is assumed; if an implementation later adds automatic refresh,
  it must remain bounded, cancellable, and reviewed for I/O/privacy impact.

Skipped links/reparse-point subtrees (section 5.2) are a within-root coverage
gap, not silent completeness: the affected root is non-authoritative for that
refresh, so the refresh commits nothing and keeps the previous committed
inventory and presence intact. Artifacts previously observed under a now-skipped
subtree therefore remain present rather than being marked `missing`; absence is
never inferred from a skipped subtree.

## 9. Explicitly out of scope

- Loading, instantiating, probing, validating, or "verifying" VST2/VST3/CLAP
  plugins; calling any plugin entry point; reading PE/ELF/Mach-O headers,
  resources, signatures, or strings.
- Executing installers/uninstallers, writing or deleting plugin files, editing
  the registry, registering DLLs, requesting elevation, or monitoring folders
  with a filesystem watcher.
- Alias merging, canonical product naming, vendor/name matching, case folding
  as identity, format equivalence (VST2 vs VST3 vs CLAP), shell/multi-plugin
  expansion, or matching/attaching installed inventory to saved FLP references
  or marking project dependencies present/missing.
- Syncing plugin inventory across machines or treating it as user-authored
  data; inventory is device-local.
- Native FL Studio built-in/Fruity plugins, FL Studio installation integrity,
  hosts/DAWs themselves, standalone applications, presets, sample libraries,
  licenses/activation, accounts, updates, or plugin-store metadata.
- Application-level VST3 folders (`$APPFOLDER\VST3`, VST3 spec priority 3):
  Fruitboard is not an audio host, so it has no application-local VST3 folder;
  other host applications' private plug-in trees are intentionally out of scope
  in v1.
- Full-disk search, scanning arbitrary project/sample roots, following `.lnk`
  shortcuts, scanning `PATH`, or reading content outside allowlisted metadata.
- macOS/Linux discovery paths and formats (AU, LV2, etc.); separate design
  required.
- Final UI layout, navigation placement, filtering/search interactions, and
  implementation schema/migration details (follow-up slices).

## 10. Open questions

1. **Alias merging and saved-reference linkage (undecided, explicitly not
   decided here).** Should installed inventory entries ever merge aliases
   across names/case/vendors/formats, or match saved FLP plugin references?
   Current PP-4 grouping remains exact saved name/class/vendor/provenance.
   This design deliberately does not add alias tables, fuzzy matching, or
   automatic saved-reference resolution.
2. **User-added search folders.** Should the first implementation include
   optional native-picker plugin folders for custom VST2/CLAP locations, or
   start with standard/registry sources only? The design recommends including
   explicit user folders because VST2 has no fixed location.
3. **Default-on registry/environment hints.** Should reading `CLAP_PATH` and
   FL Studio/VST2 registry hints be enabled by default (bounded read-only), or
   require an explicit opt-in? If enabled, should unresolved placeholders be
   surfaced as coverage gaps?
4. **Refresh triggers.** Confirm explicit-only refresh in v1 versus
   startup/screen-open auto-refresh (or staleness reminder). Automatic refresh
   would add startup I/O and budget concerns.
5. **Uninstall registry / installed products.** Should a separate installed-
   software inventory read Windows uninstall entries, or is that out of scope
   because it describes installers/products rather than plugins?
6. **Reparse-point handling.** Confirm the conservative default of skipping
   symlinks/junctions that leave a root (user can add the target folder),
   versus an explicit opt-in to follow them within standard VST3/CLAP roots.
7. **Inventory vs saved-fact persistence.** Confirm inventory stays in separate
   device-local tables excluded from sync, and whether it should ever influence
   the reserved `plugin`/`plugin_alias`/`snapshot_plugin` model after an alias
   decision.
8. **Unverified entries presentation.** How filename-only VST2/CLAP candidates
   and metadata coverage gaps should be labeled in a future UI; do not imply
   they are confirmed working plugins.

## 11. Validation expectations for a later implementation

This design changes no source, binary, schema, or fixture and requires no local
app build or writable compiler cache. When implementation slices are proposed,
their evidence should include:

- Unit tests using temporary synthetic fixture trees and injected
  registry/Known Folder ports (no real user plugin folders or personal
  registry paths in tests): VST3 `moduleinfo.json` success/malformed/oversized/
  changed/legacy-location cases, VST2/CLAP filename-only candidates, missing
  roots, FL Studio registry hint variants, `CLAP_PATH` parsing, and reparse/
  junction/cycle escapes.
- Boundary tests proving no plugin binary is opened or executed: only
  allowlisted metadata paths are read, no dynamic-loading/process APIs are
  linked in the inventory crate, and renderer requests accept only opaque IDs
  and bounded enums.
- Bounds/cancellation/stale-generation tests proving partial, denied,
  limited, cancelled, or replaced inputs commit nothing and never mark an
  existing artifact missing erroneously.
- Privacy tests proving no paths, filenames, plugin/vendor names, registry
  values, or raw diagnostics enter logs, error envelopes, or sync projections,
  and that metadata strings render as inert text with control/bidi escaping.
- Storage migration/upgrade/backup tests and typed Tauri capability contract
  tests when the schema/commands are added.
- Installed/package checks in a fresh synthetic profile, without installing or
  loading real third-party plugin binaries; existing CI applies only to
  unchanged code, and updated heads require their normal checks.

## References

- [Steinberg VST3 plug-in locations](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/Locations+Format/Plugin+Locations.html)
- [Steinberg VST3 plug-in format and Windows bundle layout](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/Locations+Format/Plugin+Format.html)
- [Steinberg VST3 moduleinfo.json](https://steinbergmedia.github.io/vst3_dev_portal/pages/Technical+Documentation/VST+Module+Architecture/ModuleInfo-JSON.html)
- [Steinberg VST plug-in locations on Windows](https://helpcenter.steinberg.de/hc/en-us/articles/115000177084-VST-plug-in-locations-on-Windows)
- [CLAP entry.h standard search paths](https://github.com/free-audio/clap/blob/main/include/clap/entry.h)
- [FL Studio installing plugins and default locations](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/basics_externalplugins.htm)
