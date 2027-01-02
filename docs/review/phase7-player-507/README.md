# Phase 7 accessible desktop audio player (issue #507) — UI definition

Status: **UI defined before implementation; implementation in this branch.**
Source boundary: `1fba5b528ed2bf17d80bc0fd6057b141762e23a9` (`origin/main`, which
includes PR #527, the safe local media protocol for issue #506).

Related sources: [ROADMAP Phase 7 item 5](../../../ROADMAP.md#later-phase-issue-outlines)
and the Phase gate "7 Audio Exports" in
[ROADMAP](../../../ROADMAP.md#phase-gates); the
[Phase 7 media threat model](../phase7-media-threat-model/README.md)
(accepted 2026-12-15, SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`)
sections 1.1, 2 B3/B4/B6, T-02, T-04, T-05, T-06, T-07, T-09, T-10, T-12, and
section 7; amendments A3, A6, and A8 in the
[mentor review](../phase7-media-threat-model/astra-mentor-review.md); the
[safe local media protocol design](../phase7-media-protocol-506/README.md)
from #506; [SECURITY audio controls](../../../SECURITY.md#audio-and-artwork-decoding)
and [DATA_MODEL exports and playback](../../../DATA_MODEL.md#exports-and-playback).

Plain summary: a producer on the Project Detail page can hear one confirmed
export for the current project. Before anything plays, the player card says
exactly which export file and which project it targets. Nothing plays, loads,
or even asks the native side for a playback ticket until the producer presses
Play. Every control works from the keyboard, the player announces what it is
doing in plain words, and stopping is the default outcome of every change:
leaving the page, replacing the target, an expired ticket, a changed file, or
an error all stop the sound and revoke the ticket. Playback is never saved, so
nothing resumes after a restart.

## 1. User goal

Primary user: the producer reviewing one project in Project Detail > Exports.
Goal: "Let me hear the confirmed export for this project, be sure which file
will play before it starts, control it fully without a mouse, and never hear
surprise audio." Secondary goal: after a file change or failure, land in the
existing reviewed state (re-confirmation, unavailable, or a fixed error) with
the association history intact.

## 2. Information hierarchy

Within one confirmed-association card, in reading/focus order:

1. **Target identity, before any sound.** The export display label, the
   project display label, and the confirmed state, plus the format once the
   native session has verified it. Shown on the idle card above the Play
   button and repeated inside the active player, so at most one target line
   is visible at a time and the target is never only implied by position.
2. **Playback status in words.** One fixed status word at a time
   (`Ready to play`, `Preparing playback`, `Playing`, `Paused`) plus a
   terminal notice slot after the session ends (`Playback finished`,
   changed, unavailable, expired, or error copy from section 5).
3. **Transport controls.** One Play/Pause/Resume toggle button, one Stop
   button, a seek slider with a clock readout, and a volume slider. Visible
   text on every button; custom-drawn SVG icons decorate the labels and are
   `aria-hidden`. No icon-only controls.
4. **Freshness and ephemerality disclosure.** Shown while a session is
   active: bounded freshness checks (not an immutable snapshot), briefly
   buffered audio may finish after a detected change, and playback is not
   saved or resumed after restart (A3 residual-risk disclosure).
5. **Existing association actions.** The pre-existing Remove association
   button follows the player, unchanged.

The player never shows tags, cover art, waveform, loudness, playlist
position, file paths, fingerprints (the #505 re-confirmation card already
shows previous/replacement fingerprints before replay), or raw error text.

## 3. Low-fidelity layout

Desktop (card width permitting; wraps to the narrow layout below):

```text
+------------------------------------------------------------------+
| Song.wav                                          [ Confirmed ]  |
| Manual confirm at <date> | Origin: Manual association            |
| Removing this association deletes only the record...             |
| Player target: Song.wav for project Song.flp | Confirmed        |
| [ > Play export ]                                                |
| [ Remove association ]                                           |
+------------------------------------------------------------------+
```

Active player replacing the target line and Play button:

```text
+------------------------------------------------------------------+
| Player target: Song.wav for project Song.flp | WAV              |
| Status: Playing                                                  |
| [ || Pause playback ] [ Stop playback ]                          |
| Seek in Song.wav        [----------o--------------] 0:42 / 3:10  |
| Volume for Song.wav     [--------o----------------]              |
| Playback checks the file before each read. Audio already         |
| buffered may finish briefly after a change is detected.          |
| Playback is not saved and does not resume after a restart.       |
| [ <audio element: visually hidden, src is the native session> ]  |
+------------------------------------------------------------------+
```

Terminal notice (session already revoked, element already removed):

```text
| This export changed or became unavailable, so playback stopped.  |
| Review the latest state and re-confirm the changed file before   |
| playing again. Nothing was modified.          [ role=alert ]     |
| [ > Play export ]        (only when the gate is current again)   |
```

Narrow and large-text layouts wrap every row; at the existing `48rem`
breakpoint the transport buttons and sliders span the card width and stack
vertically. No fixed pixel heights or widths are introduced; text wraps with
`overflow-wrap: anywhere` and controls keep the shared touch-size token.

## 4. States

| State | Session / `<audio>` | Visible UI | Announcement |
| --- | --- | --- | --- |
| Empty | none | Existing panel empty state; no player | (panel empty copy) |
| Populated, idle | none; no element exists | Target line, `Play export <label>` button | — |
| Loading (activating) | queued or in progress, no element yet | Play disabled, `Preparing playback...` and `Cancel playback` | — |
| Cancelled before playback | no player, late session revoked by ID | Play enabled again | `Playback cancelled.` |
| Ready (minted, not started) | live session; element attached, paused | `Ready to play`, Play toggle, Stop, disabled seek until metadata | `<label> is ready to play.` |
| Playing | live session; element playing | `Playing`, Pause toggle, seek/volume live | `<label> is playing.` |
| Paused | live session; element paused | `Paused`, Resume toggle | `<label> paused.` |
| Stopped | revoked; element removed | Idle target line + Play button; focus restored (section 6) | `Playback stopped.` |
| Finished (media ended) | revoked; element removed | Idle UI + `Playback finished.` status notice | `<label> playback finished.` |
| Changed | revoked; element removed | Fixed changed notice (`role=alert`); re-confirmation card when the gate requires it; no Play for a non-current gate | Changed announcement (section 5) |
| Unavailable | no session (mint refused) or revoked | Fixed unavailable notice (`role=alert`); Play remains for a later explicit retry | Unavailable announcement |
| Error | revoked; element removed | Fixed error notice (`role=alert`); panel stays usable | Error announcement |
| Expired | revoked at `expiresAtMs`; element removed | Fixed expired notice (`role=alert`) | Expired announcement |
| Offline | no session | Fixed unavailable copy when minting reports unavailable; the existing panel offline state covers a missing adapter | Unavailable announcement |

"Ready" is a real state, not autoplay: if the browser refuses the activation
play request (for example lost transient activation during the native mint),
the player stays paused on the live session and waits for an explicit Play
press. Nothing retries on its own (T-06).

## 5. Fixed copy (closed vocabulary)

No error text, path, filename-derived URL, token, or media metadata may
change these strings. Display labels appear only inside the bounded
publication already used by the exports panel (`channelLabel` + `<bdi>`).

| Situation | Visible copy |
| --- | --- |
| Finished | `Playback finished.` |
| Changed / replaced mid-session | `This export changed or became unavailable, so playback stopped. Review the latest state and re-confirm the changed file before playing again. Nothing was modified.` |
| Unavailable / offline mint | `Playback is unavailable right now. Nothing was changed. Try again later.` |
| Media or activation error | `Playback could not start or continue. The export may have changed or become unavailable. Nothing was modified.` |
| Expired | `The playback session expired, so playback stopped. Press Play to start a fresh session.` |
| Freshness note | `Playback uses bounded freshness checks, not an immutable snapshot. Audio already buffered may finish briefly after a change is detected; Fruitboard then stops playback and revokes the session. Playback is not saved and does not resume after a restart.` |

Mint failures map by closed error code only: `conflict` -> changed copy,
`unavailable` -> unavailable copy, `not_found` / `access_denied` ->
unavailable copy, anything else -> error copy. A user retry always mints a
fresh session after native revalidation; there is no automatic retry loop.

## 6. Accessibility contract

- **Names and states:** the toggle is `Play export <label>` (idle/ready),
  `Pause playback of <label>` (playing), or `Resume playback of <label>`
  (paused) with the matching visible text; Stop is
  `Stop playback of <label>`; sliders are `Seek in <label>` and
  `Volume for <label>` with spoken values (`0:42 of 3:10`, percent). The
  player group is labelled `Player for <label>`. The media element carries
  `aria-label="Playback for <label>"` and is visually hidden because the
  custom controls replace the native ones; it is never focusable, so there
  is no duplicate control surface.
- **Focus order:** card heading -> provenance -> target line -> toggle ->
  Stop -> seek -> volume -> freshness note (not focusable) -> Remove
  association. State changes never insert controls before the focused one.
- **Pending activation.** While Play is disabled, the next button is
  `Cancel playback of <label>`. Cancelling returns focus to Play when
  available, with the Exports heading as a fallback. Cancellation takes
  effect in the UI immediately. A queued request is skipped. An in-flight
  native call may still finish, but its session is revoked without attaching
  media. A later Play waits for that call before requesting a new session.
- **Keyboard operation:** standard button activation (Tab/Enter/Space) and
  standard range-slider keys (arrows/Home/End). No global or single-key
  shortcuts are added, so screen-reader and browser keys keep their meaning.
  Every control is reachable and operable without pointer input.
- **Focus restoration:** when activation starts, focus moves to the toggle
  only on success. When a session ends (Stop, finished, error, expired) or
  is fenced (changed, removed, navigated) **while focus is inside the
  player** (or already lost to the document body), focus returns to that
  card's `Play export` button, falling back to the Exports heading. When
  focus is elsewhere, it is never moved. Focus alone never confirms,
  re-confirms, plays, or stops anything; confirmation prompts are never
  auto-triggered by focus.
- **Announcements:** one polite live region (the panel's existing status
  region) speaks playing/paused/ready/finished/stopped; alerts use
  `role=alert` once per terminal notice. The seek/volume value text and the
  clock readout are not live regions, so playback position is never
  announced every second.
- **Reduced motion:** the player introduces no animation or transition at
  all, so nothing needs disabling; the stylesheet policy test forbids
  animation/transition in the exports block.
- **Contrast and tokens:** semantic tokens only (`--color-text`,
  `--color-surface-subtle`, `--color-warning`, `--space-*`,
  `--control-size-touch`); no component-local colors.

## 7. Explicit activation and lifecycle fences (A8)

- No playback capability is minted and no `<audio>` element exists before
  the explicit Play click. `preload="none"` is present only as a hint;
  the guarantee is structural (no element, no source, no session), matching
  the #506 protocol slice. There is no `autoPlay`, and render, navigation,
  selection, match, focus, refresh, and restart never start sound.
- The one `element.play()` activation call runs once per minted session,
  after the click-hit handler that minted that session; it cannot run for a
  render that merely mounts pre-existing state, because a session exists
  only as the result of that handler. A second guarded call site serves the
  explicit Resume press. Both are fenced by a per-session generation flag:
  late events, late play-promise settlements, and double-fired ended/error
  events after termination are ignored.
- Stop/replacement/navigation/window destruction/renderer failure/root or
  project change/expiry/missing state/timeout/shutdown: the panel revokes
  the native session by ID, bumps its playback sequence so late adapter
  responses are fenced and a late-minted session is ended by ID, clears
  player state, and the player pauses and drops its source on unmount. A
  `pagehide` listener revokes best-effort when the window goes away.
  Minting a new session first revokes the previous one explicitly (native
  also enforces one live session). The native session's ten-minute expiry
  is the backstop for a dead renderer; there is no client mint timeout
  because the Tauri invoke has no cancellation primitive, and late returns
  are fenced as above.
- Refresh fence: after every association-list refresh, a live session whose
  association disappeared, changed fingerprint, lost `confirmed_current`,
  became non-present, or gained a replacement is stopped with the changed
  copy. Removing the playing association stops it before the removal call.
  Project/root prop changes stop it as changed. Historical associations and
  manual decisions are never touched by playback (A3).
- Ephemeral only: no token, path, position, volume, or status is stored in
  the database, logs, sync, or durable renderer storage. A restart renders
  the idle card with no element and no session.

## 8. Privacy, safe rendering, and logging (A6, T-07, T-09)

- The session's `mediaSrc` URL query is the sole approved token transport
  (A6, delivered by #506). It appears only as the single `<audio>` element's
  `src` property value. It is never rendered as text, never placed in an
  `aria-label`/`title`/URL path, never logged, and never copied to storage.
- Approved display labels (`exportDisplayFilename`,
  `projectDisplayFilename`) are the only file-derived strings shown; private
  filesystem locators never reach the player. Labels render as React text
  inside `<bdi>` with the existing control/bidi escaping (`channelLabel`).
  No `dangerouslySetInnerHTML`, no HTML/URL construction from metadata, no
  new `<a>`/`<img>`/script elements.
- The client adds no logging: player failures reuse the adapter's closed
  error codes and fixed copy above. No paths, filenames, tokens, raw OS
  errors, URL queries, or media metadata enter diagnostics.
- One `<audio>` element in the shared exports sources, `preload="none"`,
  no `autoPlay`, source only from the native-minted session; the boundary
  and stylesheet policy tests are updated deliberately for the new player
  file and keep rejecting broad permissions and storage use.
- No Rust, Tauri capability, CSP, schema, or migration change: the #506
  commands (`create_export_playback_session`, `stop_export_playback_session`)
  and the `fruitboard-media` origin are consumed as-is. **No migration is
  created in this slice** (playback state is ephemeral by design).

## 9. Platform scope

Windows/WebView2 is the Phase 7 platform. The player uses standard
`HTMLMediaElement` and `input[type=range]` surface, so the macOS/Linux
implication is limited to future WebView media-control differences; no
portability claim is made (out of Phase 7 scope).

## 10. Non-goals and deferrals

- Issue #508 (unavailable-file recovery / presence model) is owned by a
  parallel thread and is not implemented here; this slice only displays the
  presence/gate states that already exist and stops safely on them.
- No tags, cover art, waveform, loudness, playlists/queues, external-player
  or open-folder actions, network/PWA audio, audio writes, or OS media
  session integration (existing display labels would need separate review
  before any OS media feature, per T-07).
- Installed WebView2 end-to-end playback evidence with the final custom
  controls is completed at the Phase 7 exit gate (A8); this slice provides
  the component/keyboard/policy evidence and consumes the installed
  protocol evidence already delivered by #506. The exact counted local
  evidence is recorded in the PR body and the authority review for this
  slice.
