# Plugin Explorer MVP Closure

This record documents the PP-4 Slice 7 synthetic installed-device qualification
for the Plugin Explorer MVP boundary, with the installed accessibility-tree
path check still unverified because its capture was not retained. The qualified
source baseline was
`8634b1409bc5deea871b158a5e6dd85eac1e89de` (the merged Slice 6 head). Slice 7
adds this closure record and a bounded architecture note; product code is
unchanged.

No ROADMAP phase gate is marked complete by this qualification. Saved plugin
references and installed inventory remain separate models. Alias merging and
saved-reference identity are not decided here. Performance qualification
remains Phase 3 item 9.

## Qualification boundaries

- A fresh review profile used the unique application identifier
  `com.fruitboard.pp4review.slice7`. Its application-data directory was absent
  before first launch. The installed app created schema version 28.
- The Windows NSIS package enabled `plugin-inventory` and used the review
  product identifier and name. The package was installed from a copied
  installer and launched from its installed location.
- The only fixture tree was synthetic and stored with private evidence. It
  contained an empty `Luna Synth.vst3` bundle with the text sidecar below, plus
  zero-byte `Empty VST2.dll` and `Empty CLAP.clap` placeholders. It contained
  no plugin executable content.
- The installed app's `Refresh inventory` action was never invoked. That action
  resolves standard locations and machine registry/environment hints. The
  installed profile was populated through the storage API's complete-refresh
  path with synthetic observations; source discovery and failure behavior were
  exercised through injected test ports and synthetic Windows fixtures.
- No real plugin folders, real registry values, real `CLAP_PATH`, or personal
  Fruitboard profile data were read or included in evidence. No plugin binary
  was installed, opened, loaded, tested, or executed.
- The storage helper reported a path-free renderer-shaped payload. No installed
  accessibility-tree capture was retained, so the installed tree and renderer
  cannot be confirmed path-free from that evidence. The saved-reference section
  stayed separate and stated that Fruitboard does not match installed files to
  saved references.

## Synthetic fixture manifest

The fixture directory was named `Synthetic Plugin Root` under the private
evidence directory. It held:

| Fixture | Size | SHA-256 |
| --- | ---: | --- |
| `Luna Synth.vst3/Contents/Resources/moduleinfo.json` | 348 bytes | `b5498cfb7b15a04272a39054dbf5e42e37f6b1ef715221f23e92d5af049a98b9` |
| `Empty VST2.dll` | 0 bytes | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |
| `Empty CLAP.clap` | 0 bytes | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

The sidecar declared one synthetic VST3 class: `Luna Synth`, vendor
`Synthetic Labs`, version `1.0`, category `Audio Module Class`, and subcategory
`Instrument`. The storage helper committed a complete synthetic generation
with one configured folder, three candidates, and one declared class. Its
renderer-shaped payload was reported path-free in the retained helper log.
The installed accessibility-tree path check remains unverified: the named
`synthetic-ui-accessibility-tree.txt` capture was not found in the private
evidence directory or its descendants.

## Qualification results

| Step | Result | Evidence |
| --- | --- | --- |
| Fresh profile, schema migration, feature-enabled Windows package | PASS | Package build provenance and installer hash in private evidence. |
| Complete synthetic storage refresh and installed UI rendering | PASS | `synthetic-storage-helper-current-timestamp.log` and `synthetic-desktop-inventory.png`. |
| No-folder absence, missing roots, denied/offline/recall/reparse outcomes, budgets, deadline, cancellation, and stale-result fencing | PASS | Injected policy, storage, and desktop-host tests listed below. No machine-wide discovery was run. |
| Complete-or-nothing and preservation of the previous committed inventory | PASS | Policy tests reject partial authoritative results; storage and host tests verify non-authoritative outcomes preserve committed rows. |
| Metadata-only candidates and no binary open/load behavior | PASS | Windows source fixture tests include metadata-only traversal and filename-only VST2/CLAP candidates. Fixtures contain no binary data. |
| Path-free renderer, strict request decoding, and opaque folder operations | PARTIAL | The storage helper reports a path-free renderer-shaped payload, and desktop-host tests cover strict decoding and opaque folder operations. The installed renderer and accessibility tree are not verified path-free without the missing capture. |
| Installed inventory stays separate from saved-reference identity | PASS | Separate page sections and explicit UI copy; no saved-reference matching code changed. |
| Restart/reinstall inventory persistence | PASS | The app was closed and reopened. The NSIS app was then uninstalled and reinstalled; the synthetic database SHA-256 stayed `ACA58AD204B34781389B27237BB1F4B9596E7316FED183F43879F7088772B4BF`, and all three rows reappeared. The synthetic sidecar and zero-byte placeholders were unchanged. |
| Clear confirmation cancellation and clear/reset | PASS | Cancel preserved rows. Confirmed clear removed artifacts and refresh history while retaining the configured synthetic folder and all fixture files; schema version remained 28. The final cleared profile snapshot SHA-256 is `8277DA15B3C8E6303A92DE50A39CA4AC35DD70D70D26949C80721C00C4C50F37`. See `synthetic-clear-confirmation.png`, `synthetic-cleared.png`, and `synthetic-clear-storage-verification-final.log`. |
| Default feature-off behavior | PASS | The default desktop test returned fixed disabled envelopes without storage or picker work. |
| Desktop and narrow screenshots | PASS | `synthetic-desktop.png`, `synthetic-desktop-inventory.png`, `synthetic-narrow.png`, and `synthetic-narrow-inventory.png`. |
| 200% WebView display scale | PARTIAL | `synthetic-200pct-heading.png` and `synthetic-200pct.png` use WebView device scale factor 2.0. At the normal Windows 125% display scale, UI Automation measured the heading at 29 pixels normally and 46 pixels at the forced scale (ratio 1.59, consistent with 2.0 / 1.25). The enlarged layout clips content at the right edge; this is recorded as a visual limitation. |
| Axe checks on the installed inventory view | PARTIAL | Axe 4.14.0 ran in the installed synthetic inventory view and reported zero violations plus one incomplete `color-contrast` rule covering eight nodes (`installed-axe-inventory.json`). The existing UI test reports zero violations and zero incomplete results in the clear-confirmation state with color contrast disabled. The missing UI Automation capture does not establish a path-free installed accessibility tree; axe is not a substitute for that check. |
| Actual downgrade to a pre-feature app binary | NOT RUN | Uninstall/reinstall continuity passed, and migration recovery plus default-disabled behavior passed in tests. No older feature-off installer was built and installed over the populated review profile, so an actual binary downgrade remains unqualified. |
| Performance qualification | NOT RUN | Remains Phase 3 item 9 and was not decided by this slice. |

The 200% capture used the WebView2 `--force-device-scale-factor=2` launch
argument after keyboard zoom did not change the installed page. The evidence
records the scale argument and measured text bounds. No screenshot includes
the full desktop or unrelated windows.

## Local checks

The installed package was built from the unchanged source baseline with:

```text
pnpm --filter @fruitboard/desktop exec tauri build --ci --no-sign --config <private-evidence>/tauri.review.conf.json --features plugin-inventory --bundles nsis
```

The retained NSIS installer SHA-256 is
`FB5EA9F3672AFAAE5237B7FD8BD7012D491E225A5E2F8D4EFC06739CAED83887`. The
retained app executable SHA-256 is
`DF38027DB7E2BECF3A77CC7F8F635E1A1D61C3699070931D16A23566B11BAA06`.
Both evidence copies are independent copies outside the Cargo cache.

Feature and boundary checks passed on the unchanged code baseline:

- `cargo test -p fruitboard-plugin-inventory`: 44 unit tests, 11 policy tests,
  and 9 Windows source tests passed.
- `cargo test -p fruitboard-storage plugin_inventory`: 20 tests passed,
  including complete commit, non-authoritative preservation, migration backup
  recovery, path-free reads, and clear/reset behavior.
- `cargo test -p fruitboard-desktop --features plugin-inventory --lib plugin_inventory`:
  7 tests passed.
- `cargo test -p fruitboard-desktop --lib plugin_inventory`: 2 default
  feature-off tests passed.
- Warning-denied Clippy passed for `fruitboard-plugin-inventory` and
  feature-enabled `fruitboard-desktop`.
- Client tests passed: 2 files and 21 tests, including the axe assertion for
  the clear-confirmation state.

The documentation-only final head is checked separately with `pnpm lint:docs`,
`pnpm privacy:check`, and the repository Node test suite. CI for the updated PR
head remains the normal source of final-head status.

## Evidence and cache handoff

Private logs, screenshots, fixture manifest, profile snapshots, axe results,
and copied binaries are retained outside the checkout in the machine-local
`.t3/evidence/fruitboard-pp4-slice-7-20261218` directory. Screenshot names are
listed in the result table; the evidence also contains build provenance,
profile continuity hashes, `synthetic-clear-storage-verification-final.log`,
test logs, and the synthetic storage helper.

The writable Cargo cache was
`.t3/caches/fruitboard-validation-safe`, owned by `PP-4 slice 7 qualification
(Codex), exclusive build window`. The final storage preflight passed with
31.03 GiB available and a 0.10 GiB estimated-output allowance, preserving the
30 GiB reserve. After retaining the screenshots, logs, and profile snapshot,
the final C: free-space check reported 30.74 GiB; no further build ran.
Cargo-created internal hardlink aliases were split with byte-copy and SHA-256
verification; the final preflight reported an isolated cache. Reusable release
outputs remain in that cache. No compiler
intermediates were deleted. The copied installer, app executable, helper
executable, logs, screenshots, profile snapshots, and synthetic fixtures must
remain in the private evidence directory.

Slice 7 changes only documentation. This README and the architecture note
describe the merged boundary; the data model, ADR status, ROADMAP phase gates,
and saved-reference alias decisions were not changed.
