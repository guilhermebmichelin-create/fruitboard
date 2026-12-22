# Installed-plugin inventory policy and Windows adapter

PP-4 Slice 2 and Slice 3 implementation (plan
[`docs/review/plugin-explorer-mvp-implementation-plan-20261216.md`](../../docs/review/plugin-explorer-mvp-implementation-plan-20261216.md),
design
[`docs/review/installed-plugin-inventory-design-20261216.md`](../../docs/review/installed-plugin-inventory-design-20261216.md)).
This crate contains the platform-independent policy for a read-only,
metadata-only inventory of installed VST2, VST3, and CLAP plugins and the
Windows read-only source adapter behind its injected ports. The prerequisite
Slice 1 records are
[ADR-010](../../docs/adr/010-installed-plugin-inventory-boundary.md) and the
[ten delegated decisions](../../docs/review/plugin-explorer-mvp-decisions-20261216.md).

**Inactive boundary.** The Windows adapter is compiled behind
`cfg(windows)`, but this slice adds no storage schema, native command, sync
projection, telemetry, or UI, and default desktop builds do not link or
activate it. Storage/query indexes are Slice 4; commands are Slice 5; UI is
Slice 6. Non-Windows builds expose the fixed unavailable adapter and keep the
portable dependency set empty.

## Security boundary

- Candidate `.vst3`, `.dll`, and `.clap` files/bundles are never opened for
  content, loaded, validated, or executed. The package has no dynamic-loading,
  process, shell, network, registry-write, elevation, or write API. Portable
  builds have no third-party dependencies; Windows builds add only the
  target-gated, exact-pinned `windows-sys` crate with narrow features.
- The only content reads in the contract are the two allowlisted VST3 sidecar
  paths beneath an already-opened VST3 bundle handle:
  `Contents\Resources\moduleinfo.json` (preferred) and
  `Contents\moduleinfo.json` (legacy, accepted only when preferred is absent).
- Traversal never descends into a `.vst3` bundle. VST2 `.dll` and CLAP `.clap`
  candidates are filename-only. A single-file `.vst3` is metadata-absent and is
  never opened.
- Reparse-point, offline, and cloud-recall entries are refused. Root identity
  is deduplicated by the opened directory identity returned by the port, not by
  path spelling. Overlapping parent/child roots are duplicate coverage, not
  cycles: a root already covered as a descendant is marked deduplicated, and a
  later parent root skips an already-covered subtree while keeping its own
  sibling coverage; artifacts stay attributed to the first root that covered
  them. Only a directory identity on the current descent's ancestor path is
  `cycle_detected`.
- Only a complete traversal is authoritative. Reparse/offline/recall refusal,
  denied/unreadable/changed entries, missing required user roots, cancellation,
  the 60-second cooperative deadline, or any budget breach returns a fixed
  non-authoritative outcome (`partial`, `limited`, `cancelled`, or `failed`)
  with no partial artifacts or root observations.
- Paths, file identities, and raw metadata stay in native policy/storage.
  `RootPath`, `RootSpec`, `FileIdentity`, and `ArtifactObservation` redact
  sensitive fields in `Debug`. No production source logs.

## Windows source adapter (Slice 3)

`native::resolve_sources` resolves standard, registry-hinted, and
`CLAP_PATH` roots through injected Known Folder, registry, and environment
ports, so deterministic unit tests run on every platform without reading
personal folders or registry values. The concrete Windows ports are:

- Known Folder resolution with `SHGetKnownFolderPath` and
  `KF_FLAG_DONT_VERIFY` for the user common-program-files base, global common
  files (64-bit and 32-bit bases), Program Files, and Program Files (x86) bases.
  VST3, VST2, and CLAP standard roots are built from those bases in the design
  table order; missing optional bases are normal absence.
- Read-only allowlisted registry hints: the current-user view plus explicit
  32-bit and 64-bit local-machine views for the VST2 `VSTPluginsPath` value and
  the FL Studio shared plugin-search-path list. Redirected registry paths are
  never hard-coded. Only `REG_SZ` and bounded `REG_EXPAND_SZ` values are
  accepted; unsupported value types are skipped without stopping enumeration.
  `%FLPath%` resolves only from the verified FL Studio `Install path` value.
  Invalid or unresolved values become fixed `SourceGap` codes, not roots or
  diagnostic text. The exact allowlist and verification record follow below.
- `CLAP_PATH` is parsed with the same bounded semicolon-separated local-path
  validator; malformed entries reject the list without partial roots. Source
  resolution coalesces exact duplicate `(source kind, path)` pairs so repeated
  hint values do not consume the active-root budget; distinct duplicate
  spellings remain subject to opened-directory identity deduplication.
- `WindowsInventoryPort` opens validated roots read-only, traverses with
  handle-relative `NtCreateFile`/directory-handle metadata, and reports opened
  file identity from `GetFileInformationByHandleEx`. Traversal refuses reparse,
  offline, and recall entries, deduplicates roots by opened directory identity,
  and never hydrates or writes anything. Sidecar reads use only
  `Contents\Resources\moduleinfo.json` or `Contents\moduleinfo.json` beneath an
  opened `.vst3` bundle handle; each sidecar path component is checked for
  reparse/recall/offline flags, the sidecar is pre-checked and rechecked for
  identity/size after open, and its bytes are read only under the 256 KiB bound.
- `src/native.rs` contains only injected-port resolution and fixed outcome
  mapping. Source resolution and traversal share one worker-start monotonic
  60-second deadline; cooperative cancellation and the deadline are checked
  before and between source queries and inherited by traversal instead of
  restarting its clock. No paths, filenames, registry values, plugin metadata,
  file identities, or raw OS errors leave the adapter; only fixed reason codes
  and bounded observations do. `NativeAdapterError` is a fixed
  unavailable/invalid-budget/cancelled/time-limit vocabulary on non-Windows
  builds.

### Registry hint allowlist verification record

Per the design's "accept only verified allowlisted keys" rule, Slice 3 records
the exact registry surface and its verification basis in the formal
[PP-4 Slice 3 registry hint allowlist decision record](../../docs/review/plugin-explorer-mvp-slice3-registry-allowlist-20261217.md).
The summary table is:

| Hint | Hive/key | Value or layout | View(s) | Basis and decision |
| --- | --- | --- | --- | --- |
| VST2 default path | `Software\VST` | `VSTPluginsPath` string | HKCU current-user; HKLM explicit 32-bit and 64-bit | Named with both local-machine views in design section 3.2 and the [Image-Line forum reference](https://forum.image-line.com/viewtopic.php?t=228025); accept `REG_SZ`/bounded `REG_EXPAND_SZ` only, validate as a local path. |
| FL Studio shared search paths | `Software\Image-Line\Shared\Plugin search paths` | Direct string values, or direct numeric child subkeys with default string values; the fixed `List` child is also checked for its string values or numeric child subkeys | HKCU current-user; HKLM explicit 32-bit and 64-bit | Design section 3.4 lists the shared key and warns that layouts vary across versions. Public references document numbered search-path entries and the `List` layout: [Image-Line forum 188965](https://forum.image-line.com/viewtopic.php?t=188965), [AudioSEX thread](https://audiosex.pro/threads/how-to-remove-unwanted-addresses.78091/), [The FLIPside forum](https://www.theflipsideforum.com/index.php?topic=30633.0), and [Image-Line forum 228025](https://forum.image-line.com/viewtopic.php?t=228025). Decision: enumerate only the fixed parent key and fixed `List` child, at most one numeric subkey level, with fixed entry/count bounds; never recurse through other subkeys or guess unrecognized layouts. |
| FL Studio install path | `Software\Image-Line\Shared\Paths` | `Install path` string | HKCU current-user; HKLM explicit 32-bit and 64-bit | Design section 3.4 requires `%FLPath%` to resolve only from a separately allowlisted verified FL Studio path value. Public FL Studio integration notes identify `Shared\Paths` -> `Install path` as the install directory ([LYNX-SHARE `FL_INTEGRATION.md`](https://github.com/Ka1-S/LYNX-SHARE/blob/main/docs/FL_INTEGRATION.md)). Decision: substitute `%FLPath%` only from this value, bound expansion and revalidate as a local path; unresolved, invalid, or cyclic values become a fixed `SourceGap`, never a guessed folder. |

All registry tests use injected fixture ports only; no personal registry
values, real user plugin folders, or binary plugin fixtures are read or
committed. Synthesizing real HKCU/HKLM keys would require registry writes and
reading personal registry values is out of bounds, so the formal record
documents that limitation and the public verification basis. Unsupported value
types are skipped and enumeration continues to the bounded end-of-values marker
rather than treating the first non-string as the end of the list.

## Fixed value sets

| Value set | Exact values |
| --- | --- |
| `PluginFormat` | `vst2`, `vst3`, `clap` |
| `RootSourceKind` | `vst3-standard`, `vst2-standard`, `vst2-registry`, `clap-standard`, `clap-path-env`, `fl-studio-registry`, `user-folder` |
| `RefreshOutcome` | `complete`, `partial`, `limited`, `cancelled`, `failed` |
| `ReasonCode` | `access_denied`, `offline_or_recall`, `reparse_point`, `cycle_detected`, `unreadable`, `replaced`, `missing_root`, `invalid_root_path`, `invalid_entry_name`, `root_limit`, `depth_limit`, `entry_limit`, `artifact_limit`, `path_limit`, `time_limit`, `cancelled`, `invalid_budget` |
| `MetadataStatus` | `not_applicable`, `valid`, `absent`, `malformed`, `oversized`, `changed`, `unreadable` |
| `Verification` | `metadata_backed`, `filename_only` |
| `Presence` | `present`, `missing` |
| `ArtifactKind` | `file`, `bundle` |
| `PluginKind` | `instrument`, `effect`, `unknown` |
| `INVENTORY_VERSION` / `NORMALIZATION_VERSION` | `1` / `1` |

VST3 class identity is normalized to `vst3:<32 uppercase hex>`; optional
surrounding braces and hyphens are accepted and stripped, then exactly 32 hex
characters are required. Names/vendors/versions are trimmed and bounded for
display only: no case folding, Unicode compatibility folding, vendor folding,
format equivalence, or version-suffix stripping. Kind is derived only from
explicit exact-case VST3 `Sub Categories` entries (`Instrument`/`Synth` ->
`instrument`, `Fx` -> `effect`; conflicting or absent entries -> `unknown`).

`escape_inert_text` makes control/bidi characters visible as lowercase
`\uXXXX` escapes (C0, DEL, C1, U+061C, U+200E..=U+200F, U+2028..=U+202E,
U+2066..=U+2069), matching the existing client display helper.

## Root and hint path validation

`RootPath` accepts absolute local drive-letter paths with backslash separators
and rejects UNC/device namespaces, relative or drive-relative paths, alternate
separators, alternate data streams, control/bidi characters, reserved device
names, short-name `~` spelling, trailing dot/space components, and overlong
paths. A component containing percent-delimited placeholder-shaped syntax
(for example `%FLPath%` or `%ProgramFiles(x86)%`: ASCII alphabetic after `%`,
then alphanumeric/`_`/`()` until a closing `%`) is rejected as
`unresolved_placeholder`. Literal `%` outside such a pair (for example
`100%`) and literal `$` components (for example `$PLUGINS`) are ordinary
folder-name text and are accepted. No variable expansion occurs in this crate;
the Slice 3 adapter resolves allowlisted hints and revalidates the resulting
absolute local path.

## Budgets

| Boundary | Maximum |
| --- | --- |
| Active scan roots | 64 |
| Directory depth per root (root entries are depth 1) | 16 |
| Directory entries visited per refresh | 100,000 |
| Candidate artifacts per refresh | 10,000 |
| Root path | 4,096 UTF-16 units |
| Aggregate visited path spellings | 4,194,304 UTF-16 units |
| `moduleinfo.json` sidecar | 256 KiB |
| Declared classes per module | 256 |
| Sub-categories per declared class | 64 |
| Displayed/stored metadata string | 256 UTF-8 bytes and 128 UTF-16 units |
| Renderer page (later slice) | 100 items |
| Cooperative discovery deadline | 60,000 ms (monotonic, checked between I/O and before publication) |
| `CLAP_PATH` hint list | 64 paths, 262,207 UTF-16 units |

`InventoryBudgets` allows a caller to lower any limit, never raise it above
the fixed acceptance constants. An invalid budget returns `failed` /
`invalid_budget` before any port call.

## JSON5 parser choice and review record

**Decision: in-house bounded JSON5 parser (`src/moduleinfo.rs`), with zero new
dependencies.** No JSON5 parser was present in the workspace. Adding an exact
pinned third-party crate would require license, advisory, audit, and supply
chain review. The in-house parser keeps `Cargo.lock` dependency-free for this
crate, adds no third-party license or audit obligation, and gives direct
control over every bound in the design. The tradeoff is a deliberately bounded
JSON5 subset; it is covered by deterministic mutation/property tests and an
explicit malformed corpus in `src/tests.rs`.

Supported JSON5 features: block/line comments, single/double-quoted strings,
trailing commas, unquoted identifier keys (including `\u` escapes), Unicode
whitespace, line continuations, `\xHH`, `\uHHHH` (with surrogate pairs), and
`\u{H...}` escapes, signed numbers, hex numbers, leading/trailing decimal
points, and exponents. Unknown fields are parsed within bounds and discarded.
Rejected: all `NaN`/`Infinity` spellings, non-finite numeric exponents or
overlong numbers, duplicate object keys, duplicate declared class UIDs,
escaped NUL in extracted display text, unterminated constructs, invalid
escapes/surrogates, non-object roots, wrong allowlisted field shapes, and
every bound breach.

Hard parser bounds: depth 32, tokens 65,536, decoded string 8,192 UTF-8 bytes,
numeric literal 64 source characters, decimal exponent magnitude 308, declared
classes 256, sub-categories 64. Syntax/shape/UID/duplicate/non-finite errors map
to `malformed`; byte/size/depth/token/string/numeric/class/sub-category bound
breaches map to `oversized`. A malformed/oversized/changed/unreadable sidecar
leaves the artifact present at the path with no declared class claims.

## Validation

Run on the pinned toolchain:

```powershell
cargo fmt --all --check
cargo clippy -p fruitboard-plugin-inventory --all-targets --locked -- -D warnings
cargo test -p fruitboard-plugin-inventory --locked
```

Unit tests in `src/tests.rs` use an in-memory fake `InventoryPort` and fake
cancellation/monotonic clocks only. `src/native/tests.rs` uses injected
Known Folder, registry, environment, and inventory ports for deterministic
resolution, bounds, fixed-reason, and sidecar-race tests.
`tests/windows_sources.rs` creates temporary synthetic directory trees under
the test temp directory and uses injected Known Folder ports (never personal
registry values); synthetic `.dll`/`.clap`/`.vst3` files are zero-byte or text
metadata-only fixtures and are never opened for content, including while held
exclusively by the test. Boundary tests in `tests/policy.rs` scan the crate
sources and manifest to prove no binary-open, dynamic-loading, process, shell,
network, registry-write, elevation, or write API is exposed, that only the two
allowlisted sidecar paths are opened beneath a bundle handle, and that
fixtures are synthetic metadata-only text. No real user plugin folders,
registry values, or plugin binaries are used or committed.
