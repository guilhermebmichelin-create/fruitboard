# ADR-009: Dedicated Rust-protocol audio transport

- Status: **Accepted 2026-12-16.**
- Date: 2026-12-16
- Decision owner: product owner
- Decides: [AU-5](../review/owner-open-questions-20261215.md#au-5-what-protocoltransport-design-and-csp-contract-do-you-approve)
  (dedicated Rust-protocol ADR, opaque-query transport, packaged plus
  development origin evidence, generic asset protocol rejected)
- Context: [Phase 7 media threat model](../review/phase7-media-threat-model/README.md)
  (accepted 2026-12-15; T-04, T-07/A6, OQ-7), [media protocol design and
  evidence](../review/phase7-media-protocol-506/README.md) (issue #506),
  `SECURITY.md` safe local media protocol section
- Implementation issues: [#506](https://github.com/guilhermebmichelin-create/fruitboard/issues/506)
  (protocol), [#507](https://github.com/guilhermebmichelin-create/fruitboard/issues/507)
  (accessible desktop player, consumes this transport unchanged)

## Context

Phase 7 lets the desktop app play one already-confirmed local audio export.
The renderer must never receive a filesystem path, and protocol requests
bypass the Tauri command permission list, so the media handler needs its own
authorization and its own reviewed contract. The accepted threat model leaves
two transport questions to the owner: whether to build a dedicated Rust
URI-scheme protocol with opaque per-session tokens or to enable Tauri's
generic asset protocol, and what single origin/media-request/CORS/CSP
contract covers both the packaged Windows build and the development build.

The threat-model baseline at source boundary `3f4c502` (2026-12-14, pre-#506)
had no media surface: no `assetProtocol`, no `media-src` (an absent
`media-src` inherits `default-src`), and the boundary test rejected remote CSP
destinations and broad permissions. Issue #18 observed the packaged app origin
as `http://tauri.localhost` while development content uses
`http://127.0.0.1:1420`. Any media origin therefore differs from at least one
application origin, so a naive `Cross-Origin-Resource-Policy: same-origin`
policy would block the intended media load and the contract had to be designed
coherently for both builds.

Implementation status: the transport and player below were already merged when
this ADR was accepted. #506
([PR #527](https://github.com/guilhermebmichelin-create/fruitboard/pull/527))
landed the `fruitboard-media` registration in `lib.rs`, the single `media-src`
value in `tauri.conf.json`, `media_playback.rs`, the
`tests/desktop-boundary.test.mjs` pins, and the `SECURITY.md` documentation.
The accessible desktop player (#507,
[PR #530](https://github.com/guilhermebmichelin-create/fruitboard/pull/530))
landed consuming the transport unchanged.
Acceptance evidence is tracked separately: the #506 evidence section records
installed WebView2 proof of authorized playback, bounded-range seek past the
response cap, and no-token/foreign-frame rejection, but it does not explicitly
record installed WebView2 rejection of an expired token, a revoked grant, or
navigation to the protocol. Those three installed proofs remain outstanding for
acceptance; repository tests cover the expiry/revocation paths and route
rejection.

## Decision

Serve Phase 7 audio over a dedicated Rust URI-scheme protocol named
`fruitboard-media`, registered natively with
`register_uri_scheme_protocol`, and address each playback only by an opaque
short-lived per-session token carried in the media request URL's **query
component**. Never put a path, filename, or token in the URL path, and never
carry the playback capability in a command envelope beyond the single
`mediaSrc` URL string returned for the player.

## Transport design

- **URL form (sole approved token transport, A6):**
  `http://fruitboard-media.localhost/play?token=<opaque>` on Windows
  (Tauri's documented Windows custom-protocol origin). The pure request
  parser also accepts the non-Windows
  `fruitboard-media://localhost/play?token=...` form for portability tests.
  The token is an opaque 64-hex value minted by
  `create_export_playback_session`, bound natively to one association, root,
  fingerprint, window, and revocation generation. Its presence in this URL
  query is the single explicit exception to the general response exclusion:
  it must never appear in persisted logs, diagnostic context, error
  responses, browser history (an `<audio src>` assignment is not a
  navigation), durable renderer storage, sync projections, or unrelated IPC.
- **Request policy:** only `GET`/`HEAD`; exact scheme/host parsed (never
  string prefix/suffix); path exactly `/play`; exactly one `token` query
  parameter. Encoded separators, NUL, traversal, unknown routes, extra query
  parameters, invalid or multi-range requests, and redirects are rejected
  with fixed responses. The main window is never navigated to the protocol.
- **Session lifecycle:** no capability is minted and no media source is
  attached before explicit playback activation (except a separately
  authorized bounded metadata probe). Sessions are revoked on stop,
  replacement, navigation/unmount, window destruction, grant/root changes,
  expiry, source change, errors, and shutdown. The client attaches no source
  before explicit Play and stores no token persistently.

## Origin rules

- **Application origins:** packaged `http://tauri.localhost`, development
  `http://127.0.0.1:1420`. Success responses carry
  `Access-Control-Allow-Origin` echoing the request `Origin` **only** when it
  is exactly one of those two origins (never `*`), plus `Vary: Origin`; fixed
  error responses do not carry CORS headers. Requests presenting a foreign
  `Origin` are refused before any file access.
- **CORP:** `Cross-Origin-Resource-Policy: same-origin` is deliberately
  **not** sent. The media origin differs from the application origin, so
  `same-origin` would block the intended cross-origin media load. CORP is
  omitted; authorization rests on the unguessable per-session token plus the
  origin allowlist, not on CSP alone.
- **CSP:** the merged #506 change added exactly one directive value,
  `media-src http://fruitboard-media.localhost`, to `tauri.conf.json`. Every
  other directive remained unchanged and the boundary test was updated
  deliberately (no `*`, `blob:`, `data:`, or remote origin).
- **Response headers:** success responses carry a strict allowlisted audio
  `Content-Type` (`audio/wav`, `audio/mpeg`, `audio/flac`), `Content-Length`,
  `Accept-Ranges: bytes`, `Cache-Control: no-store`,
  `X-Content-Type-Options: nosniff`, `Content-Range` when applicable, and the
  allowlisted CORS headers above. Errors are fixed status plus a fixed
  plain-text body (`Content-Type: text/plain`, `Cache-Control: no-store`,
  `X-Content-Type-Options: nosniff`; `405` adds `Allow: GET, HEAD`; `416`
  adds `Content-Range: bytes */<size>`) with no CORS headers: no HTML/JSON/SVG
  fallback and no path, filename, token, or range text.

## Required evidence

Implementation acceptance requires all three, recorded in the
[media protocol design and evidence](../review/phase7-media-protocol-506/README.md)
slice:

1. **Packaged and development origin tests:** host/method/path/header
   rejection, token randomness and expiry, permitted/prohibited token
   destinations tested separately, no wildcard CORS, reviewed CORS/CORP
   policy compatibility for both origins, strict MIME/headers, ordinary
   range/partial-response/seek/no-range behavior with invalid-range
   rejection, CSP snapshot with only the exact media origin added, and
   navigation to the protocol blocked.
2. **Installed WebView2 evidence** proving successful authorized playback
   **and** rejection of unauthorized contexts (foreign origin,
   missing/invalid/expired token, revoked grant, navigation to the
   protocol).
3. **Bounded-range behavior** compatible with ordinary browser range policy
   (RFC 9110 section 14): satisfiable single ranges return `206`, unsatisfiable
   or multi-range requests return a fixed `416`.

Acceptance status at this ADR: the repository tests and implementation are
merged, and the #506 installed WebView2 evidence records authorized playback,
bounded-range seek past the response cap, and no-token/foreign-frame rejection.
Installed WebView2 proof of expired-token rejection, revoked-grant rejection,
and navigation-to-protocol blocking is still outstanding for acceptance.

## Rejected alternative

**Tauri's generic asset protocol** (`assetProtocol` / `convertFileSrc`
path-glob scope, or any `file://` authority) remains rejected:

- It is path-glob scoped rather than database-ID-aware: it addresses bytes
  by path pattern instead of by the confirmed association, media-read grant,
  and fingerprint checks the dedicated handler revalidates before minting a
  session.
- A path-addressable handler turns any content reachable in the webview (or
  a future untrusted navigation/data URL) into a local-file reader, while
  the token design exposes exactly one already-authorized export per
  short-lived session.
- Enabling it would widen the CSP/capability surface beyond the single
  exact-origin `media-src` addition this decision approves, and would need
  its own review before it could be chosen.

## Consequences

- Issues #506 and #507 implement and consume exactly this contract; any
  broader authority (new origins, additional token transports, path-based
  addressing, enabling `assetProtocol`) returns to design review and amends
  this record rather than shipping silently.
- `tests/desktop-boundary.test.mjs` pins the rejection: no `assetProtocol`,
  no `file://` authority, exactly one `media-src` origin, and the dedicated
  registration/session entry points.
- `ARCHITECTURE.md` ("scoped asset protocol or safe local stream") is now
  read as this dedicated protocol; a follow-up edit may name it explicitly.
- Playback stays bounded freshness, not an immutable snapshot: same-identity
  in-place edits between checks and already-buffered decoder audio are
  documented residual risks, and a different-identity replacement still
  needs the #505 re-confirmation gate.
- Design acceptance proves no decoder safety, performance budget, or Phase 7
  exit. Codec behavior beyond the bounded header probe is WebView2's,
  documented not enforced.
