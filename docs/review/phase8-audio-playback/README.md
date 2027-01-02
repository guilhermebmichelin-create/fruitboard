# Phase 8 audio playback validation

Phase 8 was formerly Phase 7. The [roadmap](../../../ROADMAP.md) and
[phase checkpoint](../../../DEVELOPMENT.md#phase-review-checkpoint) govern
acceptance. This handoff covers playback and the pending-playback fix. Release
project choices are outside its scope.

## Evidence and remaining work

The [protocol evidence](../phase7-media-protocol-506/README.md#8-evidence-delivered)
records installed WebView2 authorized playback, a seek beyond the response cap,
and no-token and foreign-frame rejection. It does not establish installed
acceptance of the final custom controls. The [player contract](../phase7-player-507/README.md)
defines those controls and their focus behavior. The
[measurement record](../phase7-audio-streaming-measurement-20261216/README.md)
uses synthetic files and headless Edge, which is separate from installed
Tauri/WebView2 evidence. The [ADR](../../adr/009-dedicated-rust-audio-transport.md)
also records installed expiry, revoked-grant and protocol-navigation rejection
as outstanding.

Four new UI regression cases initially failed with local stubs and passed on
the first production fix. They cover delayed session responses and lifecycle
changes. Record the final source revision and fresh check results in the PR.
The installed checks below and owner checkpoint remain open until evidenced.

## Setup

Use Windows with WebView2 and the pinned toolchains. Follow the
[disk preflight](../../../DEVELOPMENT.md#local-build-and-disk-space-rules)
before any build or fixture generation. Coordinate the exclusive installed
test window and the single Cargo cache owner. Use an isolated Windows test
account and synthetic local NTFS roots, projects and exports only.

The [feature definitions](../../../apps/desktop/src-tauri/Cargo.toml) make
`media-enumeration`, `export-matcher` and `media-playback` opt-in. Default
builds cannot mint playback sessions. For development, run from the repo root
after following the [development setup](../../../DEVELOPMENT.md).

```powershell
pnpm --filter @fruitboard/desktop tauri dev --features media-enumeration,export-matcher,media-playback
```

For installed checks, the [Windows smoke scripts](../../../apps/desktop/package.json)
show the NSIS setup but do not enable these three features. The following
local validation build extends that script's feature list. It uses the smoke
identifier, so keep it isolated from existing installations. It is unsigned and
is not a release package.

```powershell
node scripts/prepare-foundation-sidecar.mjs
pnpm --filter @fruitboard/desktop tauri build --ci --no-sign --config src-tauri/tauri.package.conf.json --features saved-project-details,scan-console,packaging-smoke,media-enumeration,export-matcher,media-playback --bundles nsis -- --no-default-features
```

Install the resulting NSIS package in the isolated account. The
[synthetic fixture instructions](../phase7-audio-streaming-measurement-20261216/README.md#21-fixture-synthesis)
describe WAV, MP3 and FLAC generation. Scan the synthetic project root, find or
manually associate an export, and confirm it explicitly. Keep raw logs and
fixtures outside Git. Do not capture media URLs, tokens or local paths.

## Installed checks

Record each result as pass, fail or blocked with a short observed outcome.

1. **Authority.** Verify new roots and existing roots without a prior grant
   start with audio read off.
   In Preferences, enable audio read for the intended root only. AU-4 calls for
   a clear explanation and one-time first-use prompt. The inspected UI exposes
   the explicit per-root toggle, with no dedicated first-use prompt identified.
   Check whether the prompt appears for both new and existing roots, and
   report any gap. Discovery remains
   metadata-only. Revoke the grant during playback and verify playback stops,
   further access is refused, and export rows and association history remain.
2. **Explicit activation.** Focus, selection, matching, confirmation, refresh
   and opening the page must remain silent. Press Play on a confirmed, present
   export with the grant enabled. Verify audible playback, advancing time, and
   Pause, Resume, seek, volume and Stop. Try a larger synthetic file and seek
   beyond the 16 MiB response cap. Stop must clear the player. Restart and
   verify the saved association remains idle until Play is pressed again.
3. **Delayed and changed state.** Start Play, then switch project or root,
   refresh after removal or a fingerprint change, or replace the synthetic
   file before the response arrives. Repeat with Stop or navigation while
   activation is pending. Late responses must be revoked and must never start
   stale audio. A changed replacement requires explicit reconfirmation before
   playback. A later valid Play must remain usable after the old response settles.
4. **Transport rejection.** Complete the installed checks for expired tokens,
   revoked grants and navigation to the protocol described in the
   [ADR](../../adr/009-dedicated-rust-audio-transport.md). Use controlled
   synthetic sessions and record only outcomes. An expired session requires
   another explicit Play. Revocation blocks further requests. The UI must
   pause and clear its source because a decoder can already hold buffered data.
5. **Keyboard and focus.** Tab through the custom controls and operate buttons
   with Enter or Space and sliders with arrows and Home/End. Check accessible
   names and status announcements. On Stop, completion, error or invalidation,
   focus returns to Play when it was inside the player, or falls back to the
   Exports heading. Focus elsewhere must remain untouched. Verify visible
   focus, narrow layout and screen-reader behavior in WebView2.

The accepted [AU-3 limits](../owner-decisions-20261226.md#phase-8-audio-limits)
remain in force, including one global stream, bounded single-range responses
and a 600-second absolute session lifetime. See the
[owner decisions](../owner-decisions-20261216.md#5-audio-exports-playback-and-media)
for the other authority boundaries.

## Record

Record the tested revision, feature list, Windows and WebView2 versions,
synthetic fixture formats and sizes, each result, and any blocker. Keep
evidence redacted and record any missing checks explicitly. Only the owner
can accept the phase checkpoint.
