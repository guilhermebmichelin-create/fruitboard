# Phase 7 safe local media protocol (issue #506) — design and evidence

Status: **Design recorded before implementation (A1); implementation in this
branch.** Source boundary: `cf9de718081c3430e69bf6bdd7361622f581f859`
(main after #522 merged the #505 confirmation slice).

Related sources: [ROADMAP Phase 7 item 4](../../../ROADMAP.md#later-phase-issue-outlines),
[Phase 7 media threat model](../phase7-media-threat-model/README.md) (accepted
2026-12-15), [mentor review amendments](../phase7-media-threat-model/astra-mentor-review.md),
[SECURITY audio decoding](../../../SECURITY.md#audio-and-artwork-decoding),
[DATA_MODEL exports and playback](../../../DATA_MODEL.md#exports-and-playback),
[export confirmation authority review](../phase7-export-confirmation-505/authority-review.md).

Plain summary: Fruitboard may now play one already-confirmed local export
inside the desktop app. It never receives a file path from the page. The
native side first checks three separate facts — the export is confirmed, the
scan root is switched on, and the owner has separately granted that root
permission to *read audio content* — then hands the player a short-lived,
unguessable ticket and streams only bounded byte ranges of that one file.

## 1. A1 — explicit native media-read authority (documented before implementation)

Three authorities stay distinct (threat model T-08):

| Authority | Meaning | Created by | Grants |
| --- | --- | --- | --- |
| Scan-root configuration | Root is registered and enabled for metadata scanning | `add_scan_root` (existing) | Metadata enumeration only; **no audio-content read** |
| Export association | User confirmed this export belongs to this project (#505) | Explicit confirm/manual-associate commands | Eligibility to *ask* for playback; **no content read by itself** |
| **Media-read grant (this slice)** | Owner explicitly permits reading audio **content** under one enabled, qualified local-NTFS root | New `grant_scan_root_media_read` command (opaque root ID only) | Content reads (header probe + bounded streaming) for confirmed exports under that root, subject to every other check |

Grant contract:

- **Storage:** migration `023_scan_root_media_grant.sql` adds device-local
  `scan_root_media_grant (scan_root_id PRIMARY KEY REFERENCES scan_root(id)
  ON DELETE CASCADE, granted_at_ms INTEGER > 0)`. Absence of a row means no
  grant. No path, filename, or token is stored.
- **Grant:** `grant_scan_root_media_read { schemaVersion: 1, scanRootId }`
  (opaque ID, strict shape, malformed/extended requests rejected before I/O).
  Idempotent: re-granting an already-granted root is a no-op success that
  preserves the original `granted_at_ms`. Granting a root that does not exist
  fails with the fixed not-found code. Granting does not enable a disabled
  root and does not change scan behavior.
- **Revocation:** `revoke_scan_root_media_read { schemaVersion: 1, scanRootId }`
  deletes only the grant row. Idempotent. Revocation also revokes any live
  playback session for that root (checked at every protocol request, so the
  next range/background request fails closed).
- **Existing-root upgrade:** roots created before this slice have no grant
  row. Enumeration (#503), matching (#504), and confirmation (#505) keep
  working exactly as before; only content reads are refused
  (`media_read_grant_required`) until the owner grants explicitly. Scanner
  configuration alone never silently expands into audio-content permission.
- **Disable/remove:** disabling a root suspends its grant's effect
  (playback requires enabled **and** granted); re-enabling restores the
  effect of a still-recorded grant. Removing a root cascades the grant row
  away; a later root at the same path is a new root ID with no grant.
- **Read model:** existing scan-root reads gain fixed fields
  `mediaReadGranted` (boolean) and `mediaReadGrantedAtMs` (nullable) so the
  client can show grant state without any new path authority. Media commands
  accept opaque IDs/fingerprints only — no additional path-based authority
  (A1/B4).

## 2. A2 — protocol, origin, CORS/CSP contract

- **Dedicated Rust URI-scheme protocol** `fruitboard-media` registered in
  `lib.rs` via `register_uri_scheme_protocol`. Tauri's path-glob
  `assetProtocol` and `convertFileSrc` are **not** used; no path ever appears
  in a URL.
- **URL form (sole approved token transport, A6):**
  `http://fruitboard-media.localhost/play?token=<opaque>` on Windows
  (Tauri's documented Windows custom-protocol origin; the handler also
  accepts the non-Windows `fruitboard-media://localhost/play?token=…` form
  in its pure parser for portability tests). The token is **never** in the
  URL path, never a separate command-envelope capability field beyond this
  one URL string, and never in logs, diagnostics, error bodies, browser
  history (an `<audio src>` assignment is not a navigation), durable
  renderer storage, sync projections, or unrelated IPC. Its presence in
  this URL query is the single explicit A6 exception.
- **Request policy:** only `GET`/`HEAD`; exact scheme/host parsed (never
  string prefix/suffix); path exactly `/play`; exactly one `token` query
  parameter; encoded separators/NUL/traversal/unknown routes/extra query
  parameters rejected with a fixed response. No redirects, ever. The main
  window is never navigated to the protocol.
- **Origin/CORS/CORP (one coherent contract):** the packaged origin is
  `http://tauri.localhost`; the development origin is
  `http://127.0.0.1:1420`. Responses carry
  `Access-Control-Allow-Origin` echoing the request `Origin` **only** when
  it is exactly one of those two origins (never `*`), plus `Vary: Origin`.
  `Cross-Origin-Resource-Policy: same-origin` is deliberately **not** sent:
  the media origin differs from the application origin, so `same-origin`
  would block the intended cross-origin media load (threat T-04). CORP is
  omitted; authorization rests on the unguessable per-session token plus
  the origin allowlist, not on CSP alone. Requests presenting a foreign
  `Origin` are refused before any file access.
- **CSP:** `tauri.conf.json` gains exactly one directive value,
  `media-src http://fruitboard-media.localhost`; every other directive is
  unchanged and the boundary test is updated deliberately (no `*`, `blob:`,
  `data:`, or remote origin).
- **Response headers (every response):** strict allowlisted audio
  `Content-Type` for successes (`audio/wav`, `audio/mpeg`, `audio/flac`),
  `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`,
  `Accept-Ranges: bytes`. Errors are fixed status + fixed plain-text body;
  no HTML/JSON/SVG fallback, no path/filename/token/range text.

## 3. Format matrix and header probe (T-02, OQ-4)

Enumeration stays metadata-only. Content inspection happens only at
explicit playback activation, inside the read-sharing media authority:

| Stored format | Extension (from stored `format`) | Required container signature (bounded prefix) | Served `Content-Type` |
| --- | --- | --- | --- |
| `wav` | `.wav` | `RIFF` … `WAVE`, first `fmt` chunk (FourCC with trailing space) declares PCM (`audioFormat = 1`) with sane channel/sample-rate/block-align bounds | `audio/wav` |
| `mp3` | `.mp3` | ID3v2 header **or** MPEG audio frame sync with valid version/layer/bitrate/sample-rate indices | `audio/mpeg` |
| `flac` | `.flac` | `fLaC` marker | `audio/flac` |

Rules: extension/format and sniffed container must agree before a session
is minted; mismatch, truncation, unsupported variants (WAV non-PCM,
AAC/Ogg/anything else), and oversized-header claims refuse with fixed
codes. The probe reads a fixed prefix (at most 64 KiB), never allocates
from declared counts/lengths, and caps chunk/header walking. Fruitboard
adds no native audio decoder and no codec crate; WebView2's patched
decoder decodes, and decoder-internal limits Fruitboard cannot enforce are
documented as such (T-02). The WebView2 runtime is an update prerequisite,
not a bundled component.

## 4. A5 — enforceable numeric limits and outcomes

| Boundary | Native-enforced limit | Outcome at limit |
| --- | --- | --- |
| Header probe | ≤ 64 KiB prefix read; signatures checked in first 12 bytes (WAV/FLAC) / ID3-or-first-frame-sync within probe | Fixed `media_format_unsupported` refusal; no session |
| Supported file size | `1 byte ..= 4 GiB` (aligned with the #503 enumeration candidate cap); zero-length refused | Fixed refusal; no session |
| Per-response bytes | ≤ 16 MiB per protocol response (Tauri protocol bodies are in-memory vectors; this cap is the hard memory bound) | Single-range responses are clamped to the cap; seeking continues with the next range |
| Concurrent streams | 1 active playback session globally (single-window app); minting a new session revokes the previous | Previous session's next request fails closed |
| Concurrent requests | ≤ 4 in-flight protocol requests for the live session | Excess requests get a fixed busy response; no queue |
| Aggregate in-flight memory | ≤ 4 × 16 MiB responses + 64 KiB probe (native bound) | As above; no whole-file preload, no JS `arrayBuffer`/blob copy |
| Session lifetime | 10 minutes absolute from mint (Unix wall-clock milliseconds via `SystemClock`), independent of activity | Expired token refused (`410`-style fixed body); user must press Play again |
| Duration / audio characteristics | No artificial duration ceiling; WAV `fmt` sanity bounds only (channels/sample-rate overflow-checked). Size bound above is the enforceable ceiling a legitimate hi-res master can approach without whole-file memory because streaming is range-bounded | Decoder behavior beyond this is WebView2's, documented not enforced |
| Ranges | Single range only (`bytes=a-b`, `bytes=a-`, `bytes=-n`); multi-range, overflow, `a > b`, `a >= size` rejected | Fixed `416` with `Content-Range: bytes */<size>` |
| Retries | No automatic retry anywhere (native or client) | Fixed failed state; explicit user retry mints a fresh session after revalidation |

## 5. Range policy (RFC 9110 §14)

- No `Range` header: `200` with the first bytes of the file. If the file is
  larger than the 16 MiB response cap, the response is a bounded prefix
  with `Content-Length` of the prefix actually sent; Chromium's media
  stack then continues with ordinary range requests (verified in installed
  evidence; see §8). Files ≤ cap are served whole with `200`.
- Satisfiable single range: `206` + `Content-Range: bytes a-b/<size>` +
  exact `Content-Length`; end beyond EOF clamps to EOF (RFC-compliant).
- Unsatisfiable/invalid/multi-range: `416` + `Content-Range: bytes */<size>`.
- `HEAD`: identical status/headers, empty body.
- Seeking is ordinary range traffic on the same session; each request
  revalidates freshness (§6) before reading.

## 6. Read-sharing authority, freshness, hardlinks (T-03, T-12, A3, A4)

A dedicated media authority (not `authorize_source` unchanged) opens
ancestor directories and the leaf with `FILE_SHARE_READ | FILE_SHARE_WRITE
| FILE_SHARE_DELETE`, `FILE_OPEN_REPARSE_POINT`, then verifies: no reparse
point at any component, no offline/recall attributes, regular local file,
volume/file identity equals the stored `export_location` identity,
size/mtime fingerprint equals the displayed fingerprint, live hardlink
count is exactly 1, root is enabled, qualified local NTFS, and media-read
granted. Handles are held only for the probe/read of one request and
dropped immediately — FL Studio can overwrite, replace, or delete the file
at any time; Fruitboard never blocks it and never creates temp copies
inside scanned roots.

Freshness is **bounded**, not a snapshot (A3): revalidation happens at
session creation and before every protocol read. Detected change (identity,
namespace binding, size, or mtime) revokes the session and fails closed;
already-buffered decoder audio may play out briefly — documented residual
risk, since Windows mtime updates can lag closing writers and same-identity
in-place edits between checks are not fully detectable. A same-path
replacement with a different identity is a new `exported_audio` row by
the #503/#505 rules and still requires the #505 replacement re-confirmation
gate before any session can be minted.

Hardlinks (A4): stored `ambiguous_hardlink` rows are refused, and the live
link count is rechecked at read time; multi-link or unknown-count files
are refused for content reads regardless of path or identity claims.

## 7. A8 — lifecycle and revocation

No session/token exists before an explicit Play click (`create_export_playback_session`
requires a `confirmed_current` association, matching fingerprint, grant,
and passing probe). `preload="none"` is never relied on as the guarantee —
the client attaches no `src` until activation returns. Sessions are
revoked (map entry removed, generation bumped) on: explicit Stop, new
Play, component unmount/navigation away, window destruction, root
disable/remove/grant-revoke (next request fails closed), session expiry,
detected source change, playback error, and app shutdown (state is
in-memory only; nothing persists). The client clears the `<audio>` source
and fences late events by session ID. Playback state is ephemeral only
(OQ-8 recommendation adopted): no token, path, or position is stored in
the database, logs, or durable renderer storage, and nothing resumes on
restart.

Commands added (all strict schema-version-1, opaque IDs/fingerprints,
fixed codes, permissioned narrowly; protocol requests bypass the command
permission list and carry their own token authorization):

- `grant_scan_root_media_read`, `revoke_scan_root_media_read`
- `create_export_playback_session`, `stop_export_playback_session`

Fixed diagnostic codes are operation-scoped only; tokens, paths,
filenames, raw OS errors, range headers, and tag text never enter logs.
Token/path-bearing types derive no `Debug`/`Serialize`.

## 8. Evidence (delivered)

- Rust unit/integration tests: probe matrix (valid/malformed/truncated/
  oversized-header per variant and non-PCM WAV), range parser matrix,
  token shape/randomness, route parsing (token-in-path, encoded
  separators, foreign origin/window, wrong host), grant required before
  activation, ranges/HEAD/416, stop/expiry/replacement revocation,
  grant-revocation mid-session, ambiguous-hardlink refusal, source-change
  revocation, read-sharing writer admission, and a >16 MiB bounded-prefix
  serve case. Sentinel synthetic bytes are written by the tests themselves
  in temporary directories; no personal audio is committed.
- Client tests: no `src` or minted session before explicit Play, Play/Stop
  accessible names, stop clears the element and revokes, fixed error copy,
  grant toggle in scan-roots management, axe checks.
- Policy tests: CSP snapshot with only the exact media origin added;
  capability snapshot with only the four new scoped permissions; no
  `assetProtocol`, no audio write/transcode commands.
- Installed WebView2 evidence (built app, isolated evidence identifier,
  synthetic root/project/exports only; raw CDP logs kept outside Git):
  grant toggled off→on in Preferences; confirmed `Bounce.wav` played with
  `currentTime` advancing (0.83 s / 1.11 s samples of a 2 s file, no media
  error); no-token and foreign-frame fetches rejected; Stop removed the
  media element; confirmed `Malformed.wav` failed activation with the
  fixed UI copy while the host stayed alive; a 19,404,044-byte export
  played (duration 220 s) and seeked to 205 s then advanced to 207.16 s,
  proving ordinary range continuation past the 16 MiB response cap.
  Screenshots: [01 grant](screenshots/01-media-read-grant.png),
  [02 playing](screenshots/02-playing-confirmed-export.png),
  [03 malformed refused](screenshots/03-malformed-refused.png),
  [04 large export](screenshots/04-large-export-seek-past-cap.png).

## 9. Known tensions carried into implementation

1. Tauri custom-protocol bodies are in-memory `Vec<u8>` values, so
   "streaming" is realized as bounded single-range responses (16 MiB cap),
   not true incremental streaming. **Resolved by installed evidence:**
   Chromium accepts the bounded `206` prefix for no-range requests on
   larger files and continues with ordinary ranges (see §8, 220 s export
   seeked past the cap). The cap remains the native memory bound.
2. Same-origin CORP cannot be used across the distinct application/media
   origins (T-04); the contract in §2 omits CORP and relies on token +
   origin allowlist. If installed evidence shows Chromium requires more,
   this section must be amended rather than leaving a silent mismatch.
3. The sole token transport (URL query of the one `mediaSrc` string
   returned by the create-session command) is an explicit exception to
   the general "no capability in responses" rule (A6); every other
   destination is tested as prohibited.
