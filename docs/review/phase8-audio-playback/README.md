# Phase 8 audio playback validation

Phase 8 was formerly Phase 7. The [roadmap](../../../ROADMAP.md) and
[phase checkpoint](../../../DEVELOPMENT.md#phase-review-checkpoint) govern
acceptance. This handoff covers playback, the pending-playback fix and the
AU-4 first-use explanation. Release project choices are outside its scope.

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

The standard [foundation smoke](../../../apps/desktop/package.json) omits
these three features. For an automated run, use the playback command below.
For a manual run, build the following development package. It uses the smoke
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

## AU-4 first-use addendum

The [#507 closed-copy mapping](../phase7-player-507/README.md#5-fixed-copy-closed-vocabulary)
maps `access_denied` to the fixed unavailable message. AU-4 adds a first-use
explanation only after an explicit Play returns `access_denied` and a read-only
check finds one matching, enabled, available local NTFS project root with no
audio-read grant on a desktop build with playback available. Other denials keep
the existing fixed copy. The explanation directs the user to Allow audio
playback in Preferences for the folder containing the exported audio. The
project root can differ from that folder. Preferences opens without selecting a
folder or granting access. The user chooses the folder and changes its toggle
explicitly.

The explanation appears once per project root during the running app session.
Later qualifying denials show a shorter hint. This state is not persisted across
restarts, and opening Preferences never starts playback. Press Play again
explicitly after changing a grant. If a manual association is open, finish or
close it before opening Preferences.

The following UI evidence was generated on 2026-12-31 in Chromium 143 on Linux
using the real UI, a synthetic board, two fake roots and a stubbed native error
envelope. It does not establish installed Windows behavior or owner acceptance.

- [Desktop prompt](desktop-prompt.png)
- [Narrow prompt](narrow-prompt.png)
- [Narrow reminder](narrow-reminder.png)

## Cancel before playback starts

If an export takes time to open, choose **Cancel playback** while
**Preparing playback...** is visible. This cancels that Play request. The
project, file, association and folder permissions stay unchanged. A slow
reply cannot start playback or consume the first-use explanation.

On 2027-01-01 a Chromium test using the React app and a deliberately
delayed native adapter verified Tab, Enter and Space, focus returning to
Play, and no playback or permission change after a late denial. The next
explicit Play still showed the first-use prompt. See the synthetic
[desktop](desktop-cancel.png) and [narrow](narrow-cancel.png) captures.
Installed WebView2 and screen-reader verification of this control remain
separate.

## Installed checks

Record each result as pass, fail or blocked with a short observed outcome.

1. **Authority and first use.** Verify new roots and existing roots without a
   prior grant start with audio read off. With playback available, press Play
   on a confirmed export from an ungranted, enabled, available local NTFS
   project root. Verify the explanation appears and no audio starts or grant is
   made. Dismiss it and press Play again. Verify the shorter hint appears. Try
   another ungranted project root and verify it gets its own first explanation.
   Restart the app and verify the explanation can appear again. Open Preferences
   from the explanation and verify no folder is preselected. Locate the folder
   containing the exported audio and enable audio read for that folder only.
   Return to the project and verify playback stays idle until Play is pressed
   again. Discovery remains metadata-only. Revoke the grant during playback and
   verify playback stops, further access is refused, and export rows and
   association history remain. Record any differences between the project root
   and the audio folder.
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

## Automated installed check

Run `pnpm.cmd smoke:windows:playback` from a clean Windows checkout after the
storage preflight above, with the pinned toolchain, WebView2 and an exclusive
smoke host. The test needs its own Windows profile with no existing Foundation
Smoke installation or data. It refuses to replace an existing installation.
Keep the normal foundation and analysis smoke tests separate. Run local
playback checks in a standard, non-elevated Windows session.

On a disposable GitHub-hosted runner only, the harness provides the loopback
debugging port and a unique WebView data directory directly to the test
window. Elevated WebView2 processes can ignore the environment overrides
used by the local launcher. The temporary configuration and its unsigned
installer are for this check only. Never distribute them. Before the probe
connects, the listener must belong to a WebView2 process descended from the
installed app. No ordinary application or foundation manifest is modified.

This command builds the opt-in package, checks the identity of the installed
executable and sidecars, and launches that executable with an isolated profile.
The test scans an independent copy of the approved FLP fixture and a synthetic
220-second PCM signal. It uses the installed app's commands to associate the
audio and the actual UI for playback, permission changes, pause, resume,
volume, seeking past 16 MiB and Stop. The media clock must advance. Audio
output is muted on the test machine.

The harness moves only its generated WAV to a temporary sibling folder, checks
that the confirmed association survives the missing file, and restores the
same file before clicking Check again. Recovery must leave playback idle and
the folder permission off.

Separate WebView tests load the same source before and after revocation and
real session expiry. Chromium can reuse metadata even with a new decoder.
The initial load uses the ordinary player request mode. After invalidation,
a new decoder requests the unchanged address with anonymous CORS to avoid
reusing those bytes. This must fail, then a fresh session must load in the
same anonymous mode. A timeout fails the test. Expiry takes ten minutes.
An attempt to open the media endpoint as a page uses no session or query
and must leave the original project page intact. No media address is
returned to the controller.

The run reports fixed stage names, the revision, and separate SHA-256 digests
for the compiler output, installer and installed executable. Tauri sets the
[NSIS bundle marker](../installed-library-details-252/README.md) from
`UNK` to `NSS` in the installed copy. The check verifies that exact marker
and byte equality everywhere else. It reads both files without modifying them.
The isolated evidence directory contains `playback-summary.json` on success.
The runner uninstalls its own package and preserves the synthetic evidence
and temporary profile for local review. Keep those directories out of Git.
On an ephemeral host, use the redacted job log as the record.

A passing run establishes only the observed Windows build, WAV decoding,
controls and access checks above. It does not verify physical speaker output,
screen-reader announcements, other formats or every manual case listed above.
A simulated transport test on Linux is not an installed Windows result.
