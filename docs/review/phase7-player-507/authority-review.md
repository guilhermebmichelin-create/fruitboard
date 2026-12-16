# Phase 7 player (#507) — native authority review

Status: **Recorded for the #507 implementation branch.** Source boundary:
`1fba5b528ed2bf17d80bc0fd6057b141762e23a9` (`origin/main` including PR #527,
the #506 safe local media protocol). Companion documents: the
[player UI definition](README.md) and the
[#506 protocol design](../phase7-media-protocol-506/README.md).

Plain summary: this slice changes only the web page. It adds no native
command, permission, CSP entry, schema, or migration. The native side
remains the sole authority that decides whether a confirmed export may be
read and streamed, exactly as delivered by #506; the new player can only ask
for that decision after an explicit Play press and must obey every later
revocation.

## 1. Boundary inventory (what did not change)

| Surface | State in this slice |
| --- | --- |
| Tauri commands | Unchanged: `create_export_playback_session` / `stop_export_playback_session` from #506, consumed through the existing typed adapter |
| Tauri capabilities / CSP | Unchanged: no new permission; `media-src` still names only the dedicated protocol origin; the boundary test gained the player file in its injection scan only |
| `fruitboard-media` protocol handler | Unchanged (Rust): token map, origin allowlist, range policy, read-sharing authority, freshness revalidation, and expiry are #506 code, untouched here |
| Storage schema | Unchanged. **No migration file is created**; playback state is ephemeral component memory (migration 024 belongs to the parallel #508 thread) |
| Logging | No new log records and no client diagnostic transport; failures reuse closed adapter error codes mapped to fixed UI copy |

Because no Rust source changes, no Rust check is triggered by this slice;
the exact-head CI Rust lanes remain applicable to unchanged code, and the
client lanes cover everything touched.

## 2. Authority checks

- **Eligibility to ask:** the panel renders Play only for
  `playbackGate === "confirmed_current"` cards. Suggestions, rejected,
  historical, ambiguous-hardlink, unavailable, and
  replacement-pending associations get no Play affordance (existing panel
  tests plus the #507 fence tests).
- **Media-read authority:** never inferred by the player. Minting still
  requires the native gate, grant, fingerprint, and bounded probe checks
  from #506; a refusal surfaces as fixed unavailable/changed/error copy by
  error code only.
- **Token transport (A6):** the session `mediaSrc` is assigned only to the
  single `<audio>` element's `src`. Tests assert the token never appears in
  rendered text and that stop/expiry/error clears the attribute. No other
  destination (storage, logs, announcements, titles, unrelated IPC) is
  written by this slice; the stylesheet/policy tests reject storage APIs and
  media construction outside the one element.
- **No source before activation (A8):** there is no media element in the
  DOM before the Play click; rendering, focus, refresh, and remount mint
  nothing (panel tests). `preload="none"` is retained as a hint only.
- **One session:** playing a second export explicitly revokes the first
  session by ID before minting (panel test), matching the native
  one-session bound from #506.

## 3. Lifecycle and fencing evidence (A8)

Each event below is covered by a named automated test in
`ExportPlaybackPlayer.test.tsx` or `ExportAssociationsPanel.test.tsx`
(jsdom with stubbed `HTMLMediaElement`):

| Event | Behavior verified |
| --- | --- |
| Stop button | Source cleared, session revoked once, focus to Play, no double-report on second click |
| Media ended | Terminal `finished` once, session revoked, focus to Play, `Playback finished.` |
| Media error | Terminal `error` once, fixed copy, panel remains usable |
| Expiry at mount and by timer | Terminal `expired` once; player never presents an expired session as playing |
| Play refused (ready state) | No automatic retry; explicit toggle press starts the same session |
| Replacement play | Previous session revoked by ID before the new mint |
| Association removal while playing | Session stopped before the removal call; removal announcement unchanged |
| Refresh changes fingerprint/gate/presence/replacement, or target disappears | Deferred fence revokes with changed copy; no remint; focus not moved when it was outside the player |
| Project/root prop change | Same changed fence (code path shared with refresh fence) |
| Navigation/unmount | Existing panel cleanup revokes; late mint after unmount is ended by ID (pre-existing #506 test retained) |
| Window destruction | `pagehide` revokes best-effort and clears state (panel test) |
| Renderer failure / shutdown | In-memory only by construction; native expiry and host shutdown revocation from #506 are the backstop (documented, not re-claimed here) |
| Late media events / play settlements | Generation flag ignores events after termination (double ended/error test) |

## 4. Safe rendering and accessibility evidence (T-09)

- Injection and bidi filenames render as text inside `<bdi>` with the
  existing control/bidi escaping; no `<img>`/`<script>` is created and the
  escaped label appears in accessible names (player tests).
- Keyboard: toggle activation by keyboard, tab order toggle -> Stop ->
  seek -> volume, native slider keys; focus restoration only from inside
  the player or lost focus; announcements for playing/paused/ready/
  finished/stopped through the panel live region (player + panel tests,
  axe checks in jsdom).
- The player introduces no CSS animation or transition, so reduced-motion
  users get no motion from this slice; narrow and large-text wrapping use
  the shared tokens and the existing `48rem` breakpoint (stylesheet policy
  test).

## 5. A3 residual-risk disclosure

The active player shows the fixed freshness note: checks are bounded, not
an immutable snapshot; already-buffered audio may finish briefly after a
detected change; playback is not saved. Detected changes still revoke the
session and require the #505 re-confirmation path before replay. This slice
does not change the #506 read-sharing authority or its freshness checks.

## 6. Limitations and deferred evidence

- **Installed evidence:** complete end-to-end installed WebView2 evidence
  with the custom controls is a Phase 7 exit-gate item (A8), delivered
  together with the parallel #508 slice. This slice's scope-appropriate
  evidence is the jsdom component/panel/policy suites above plus the
  installed protocol evidence already recorded for #506. No installed claim
  is made for the new controls beyond what those tests prove.
- **Local toolchain note:** the development host PATH Node is newer than
  the pinned Node 24.20.0, so local runs warn on the engine pin while
  passing; exact-toolchain verification is the PR CI `client` lane.
- **macOS/Linux:** standard media/slider surface only; no portability claim
  (Phase 7 is Windows/WebView2).

## 7. Handoff

- Owned files: `apps/client` player/panel/tests/styles, `tests/desktop-boundary.test.mjs`
  (scan list only), `SECURITY.md`, `DATA_MODEL.md`, and this documentation.
  The parallel #508 thread owns presence/recovery and migration 024; this
  slice does not touch storage schema or recovery behavior.
- Build cache: none. No Rust build was run or needed for this client-only
  change, and no Cargo cache was created or shared. Client dependencies
  were installed into the worktree's ignored `node_modules` from the frozen
  lockfile (pnpm store reuse).
- Evidence retention: this directory plus the PR body counts. Generated
  client build output under `apps/client/dist` is ignored and disposable;
  no evidence binary is retained.
