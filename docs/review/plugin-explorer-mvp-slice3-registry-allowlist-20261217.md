# PP-4 Slice 3 registry hint allowlist decision record

Date: 2026-12-17. Scope: Windows read-only registry hints in
`fruitboard-plugin-inventory` Slice 3. Authority: the
[PP-4 design packet](installed-plugin-inventory-design-20261216.md) section 3
requires `Accept only verified allowlisted keys`; the
[Plugin Explorer MVP implementation plan](plugin-explorer-mvp-implementation-plan-20261216.md)
Slice 3 requires explicit 32/64-bit registry views and bounded `REG_SZ` /
`REG_EXPAND_SZ` handling; the accepted boundary is
[ADR-010](../../docs/adr/010-installed-plugin-inventory-boundary.md) and the
[delegated MVP decisions](plugin-explorer-mvp-decisions-20261216.md).

This record formalizes the exact registry surface introduced by Slice 3. It
contains no personal registry values, paths, or plugin data.

## Decision

The adapter reads only the following fixed registry locations through read-only
Windows APIs. The current-user hive uses the current-user view; local-machine
keys use explicit `KEY_WOW64_64KEY` and `KEY_WOW64_32KEY` views. Redirected
`WOW6432Node` path strings are never hard-coded or opened by spelling.

### VST2 default path

- Keys: `HKCU\Software\VST` (current-user view);
  `HKLM\SOFTWARE\VST` (explicit 64-bit and 32-bit views).
- Value: `VSTPluginsPath`.
- Accepted types: `REG_SZ` and bounded `REG_EXPAND_SZ` only. The value is
  validated as an accepted absolute local drive path after bounded expansion;
  missing key/value is normal absence; invalid, overlong, or unresolved values
  become a fixed `SourceGap`.
- Verification basis: design section 3.2 names these keys, value, and views;
  public install documentation also records the 32-bit/64-bit FL Studio and
  VST2 default-path keys:
  [Image-Line forum: Directories & Shortcuts](https://forum.image-line.com/viewtopic.php?t=228025).

### FL Studio shared plugin search paths

- Keys: `HKCU\Software\Image-Line\Shared\Plugin search paths` (current-user
  view); `HKLM\Software\Image-Line\Shared\Plugin search paths` (explicit
  64-bit and 32-bit views).
- Accepted fixed layouts (bounded, one level only):
  - direct `REG_SZ` / `REG_EXPAND_SZ` string values on the allowlisted key; or
  - direct numeric child subkeys (ASCII digits, up to five digits) whose default
    string value holds the path; and
  - the fixed `List` child key, with the same direct string-value or numeric
    child-subkey layout.
- Decision: enumerate only these fixed parent/child shapes with fixed entry,
  scan, and data-length bounds; skip unsupported value types and continue to
  the bounded end of values; ignore nonnumeric or unrecognized child keys and
  never recurse further. Missing key is normal absence; overlong supported
  string values or registry failures become fixed `SourceGap` records.
- Verification basis: design section 3.4 names the shared key and requires
  version-variant layouts to be verified before enabling. Public FL Studio
  community/registry references document the numbered search-path entries and
  the `List` layout:
  [Image-Line forum: Plugin Manager search paths](https://forum.image-line.com/viewtopic.php?t=188965),
  [AudioSEX: FL Studio plugin search paths](https://audiosex.pro/threads/how-to-remove-unwanted-addresses.78091/),
  and
  [The FLIPside forum: Plugin search paths/List](https://www.theflipsideforum.com/index.php?topic=30633.0).
- Test limitation: registry writes and reading the maintainer's personal
  registry are outside the Slice 3 boundary and policy tests forbid
  `WindowsRegistry::new` in the Windows fixture tests. Deterministic tests use
  injected `RegistryPort` fixtures for the exact hive/view queries, value
  layouts, placeholder resolution, and bounded enumeration skip behavior; no
  real user registry value is read or committed.

### FL Studio install path placeholder

- Keys: `HKCU\Software\Image-Line\Shared\Paths` (current-user view);
  `HKLM\Software\Image-Line\Shared\Paths` (explicit 64-bit and 32-bit views).
- Value: `Install path`.
- Decision: `%FLPath%` substitution is allowed only from this verified FL
  Studio install-path value and only after bounded `REG_SZ` / `REG_EXPAND_SZ`
  handling and local-path validation. Missing, invalid, overlong, or cyclic
  values produce a fixed `SourceGap`; the adapter never guesses a folder or
  resolves `%FLPath%` from an incidental environment variable.
- Verification basis: design section 3.4 requires a separately allowlisted,
  verified FL Studio path value for placeholders; public FL Studio integration
  notes identify `Shared\Paths` / `Install path` as the install directory:
  [LYNX-SHARE FL integration notes](https://github.com/Ka1-S/LYNX-SHARE/blob/main/docs/FL_INTEGRATION.md).

## Consequences

- The registry hint surface is fixed to the keys, values, views, and bounded
  one-level layouts above; adding a new key, value, or layout requires a new
  reviewed record.
- Missing optional keys remain normal absence; unsupported layouts and values
  cannot widen authority or leak registry data into diagnostics.
- All registry values stay native/device-local and are never emitted in
  renderer payloads, logs, or fixed error/gap codes.
