# ADR-010: Installed-plugin inventory boundary

- Status: **Accepted 2026-12-16; implementation follows the ordered slices in the PP-4 implementation plan.**
- Date: 2026-12-16
- Decision owner: product owner (Gui)
- Delegation: the ten MVP decisions in plan section 6 were decided by Astra,
  delegated by Gui on 2026-12-16.
- Source baseline: `main` at
  `19398b362471231f63d18416a6f183029c8cfb` (merged PP-4 design #544 and
  implementation plan #555).
- Decisions record:
  [plugin-explorer-mvp-decisions-20261216.md](../review/plugin-explorer-mvp-decisions-20261216.md)
- Planning authority:
  [Plugin Explorer MVP implementation plan](../review/plugin-explorer-mvp-implementation-plan-20261216.md)
  and
  [installed-plugin inventory design (PP-4)](../review/installed-plugin-inventory-design-20261216.md).

## Context

The owner decided on 2026-12-16 (PP-4) that Fruitboard should identify installed
VST2, VST3, and CLAP plugins without loading native plugin binaries. `SECURITY.md`
forbids loading VST/native DLLs to determine availability. Plugin folders,
sidecar text, and registry/environment values are untrusted inputs, and a file
present in a plugin folder may be a helper DLL or an invalid/working-unknown
candidate.

The merged PP-4 design packet is a design review, not an approval record. The
implementation plan requires Slice 1 to record the accepted architectural
decisions and the ten delegated MVP decisions before dependent slices rely on
them. This ADR and its companion decisions record satisfy that prerequisite and
are included with the Slice 2 policy crate; they do not reopen or extend the
decisions already recorded in the merged plan and owner-decision record.

## Decision

### No binary opening, loading, or execution

The installed-plugin inventory is a **read-only, metadata-only observation**.
Fruitboard never opens, reads, loads, validates, probes, or executes `.dll`,
`.clap`, or `.vst3` binaries, including PE/resource/header inspection and
plugin entry-point calls. There is no `LoadLibrary`/`GetProcAddress`, COM or
VST2/VST3/CLAP factory call, process launch, shell command, installer run,
network access, registry write, or filesystem mutation in the inventory
boundary.

Allowed observation is limited to:

- bounded directory/file metadata and opened directory/file identity;
- allowlisted plain-text VST3 sidecar metadata at
  `Contents\Resources\moduleinfo.json` (preferred) or legacy
  `Contents\moduleinfo.json` only when preferred is absent, read without
  evaluation; and
- allowlisted read-only VST2/FL Studio registry string hints and the
  `CLAP_PATH` environment value, validated as untrusted path input.

VST2 `.dll`, CLAP `.clap`, and VST3 entries without valid sidecar metadata
remain unverified filename-only candidates. VST3 declared classes are recorded
only from a valid allowlisted sidecar; invalid or missing class IDs are never
invented. Even valid metadata does not prove that a plugin loads, works, or is
compatible with the host.

### Read-only sources and optional folders

The v1 Windows MVP observes standard Windows VST3/VST2/CLAP locations,
allowlisted read-only VST2/FL Studio registry hints, `CLAP_PATH`, and optional
user-added plugin search folders. Hints are enabled by default only during an
explicit refresh and are validated under fixed bounds; missing optional keys or
standard folders are normal absence, and unresolved hints are fixed coverage
gaps without exposing values. Optional folders are added through the native
folder picker and stored device-locally; every root uses the same bounds and
deduplication by opened directory identity, and removing a folder leaves its
files untouched. Slice 3 records the exact verified registry hint allowlist
(keys, values, views, fixed layouts, and linked verification basis) in the
[PP-4 Slice 3 registry hint allowlist decision](../review/plugin-explorer-mvp-slice3-registry-allowlist-20261217.md).

No automatic whole-drive search, arbitrary project-root scanning, watchers,
startup/screen-open refresh, scheduled scans, or non-Windows discovery is
included. Reparse points/symlinks/junctions are skipped without opt-in and
never resolved; a user can add the real target folder explicitly, without
claiming the skipped link's subtree becomes complete.

### Device-local, path-free inventory boundary

Inventory records and refresh outcomes stay in separate device-local storage,
excluded from sync projections, telemetry, crash reporting, and diagnostic
exports. Paths, registry/environment values, volume/file identities, and raw
metadata remain native/device-local. Renderer payloads from later slices may
carry only opaque IDs/cursors, fixed enums, bounded display strings, and
coverage counts. Error envelopes and logs use fixed codes and must not include
paths, filenames, plugin metadata, registry values, or raw OS errors.

The inventory is separate from saved FLP references and from the existing
saved-reference Plugin Explorer identity model. Alias merging and matching or
attaching inventory entries to saved FLP references remain **open** and are not
authorized by this ADR. The saved-reference database queries, grouping, and
UI semantics stay behaviorally unchanged.

### Explicit, complete-only refresh model

Refresh is explicit and on demand: the user starts one bounded refresh, which
runs through one worker with cooperative cancellation and a **60-second
monotonic discovery deadline**. Only a complete authoritative traversal commits
inventory. Non-authoritative outcomes — partial, limited/over-budget, cancelled,
failed/stale, denied, offline/recall, skipped reparse, replaced, or
incomplete-root scan — commit nothing and keep previous committed inventory and
presence intact. Missing presence is inferred only for a still-present root
that was authoritatively scanned completely.

### Windows-only MVP and unchanged repository policy

The first public MVP is Windows-only; no macOS/Linux discovery promise is added.
Native FL Studio built-ins, `$APPFOLDER\VST3`, uninstall-registry product
inventory, and third-party plugin loading/validation are out of scope. No
optional or skipped CI job or required-check policy change is introduced by
this boundary.

## User-facing contract recorded for later slices

The ten delegated decisions are recorded in
[plugin-explorer-mvp-decisions-20261216.md](../review/plugin-explorer-mvp-decisions-20261216.md),
including the exact unverified labels, paged list/filter scope, inline
clear/reset confirmation and preservation rules, placement in the existing
Plugins view, and the per-artifact shared-class indicator. They are implemented
by later slices under the implementation plan, not by this ADR itself.

## Consequences

- VST2 and CLAP inventory entries are filename-only candidates because stable
  IDs require binary loading; helper DLLs can appear as unverified candidates.
- VST3 metadata is rich only when an optional valid `moduleinfo.json` exists;
  malformed, oversized, changed, or unreadable metadata leaves the artifact
  present with no partial class claims.
- Inventory is an observation of configured/known locations, not proof of
  installation completeness, host compatibility, or absence after a failed or
  skipped scan.
- Separate device-local storage and path-free renderer contracts add storage
  and command work in later slices without changing saved-reference identity.

## Deferred decisions

- Alias merging and saved-reference linkage remain open (owner decision PP-4).
- Phase 3 performance qualification and the Phase 3 review checkpoint are not
  accepted or implied by this ADR.
- Later implementation slices (Windows adapter, device-local storage/query
  indexes, native commands, Plugin Explorer UI, and synthetic qualification)
  remain governed by the ordered slices and file boundaries in the
  implementation plan.

## References

- [Installed-plugin inventory design (PP-4)](../review/installed-plugin-inventory-design-20261216.md)
- [Plugin Explorer MVP implementation plan](../review/plugin-explorer-mvp-implementation-plan-20261216.md)
- [Plugin Explorer MVP decisions 2026-12-16](../review/plugin-explorer-mvp-decisions-20261216.md)
- [PP-4 Slice 3 registry hint allowlist decision 2026-12-17](../review/plugin-explorer-mvp-slice3-registry-allowlist-20261217.md)
- [Owner decisions recorded 2026-12-16](../review/owner-decisions-20261216.md)
- [`SECURITY.md`](../../SECURITY.md)
- [`DATA_MODEL.md`](../../DATA_MODEL.md)
- [Plugin Explorer saved-reference boundary](../review/plugin-explorer-254/README.md)
