# Phase 7 safe local media protocol — native authority review (issue #506)

Status: **Implementation complete in this branch for owner review; not merged.
No Phase 7 exit acceptance is claimed by this review.**
Date: 2026-12-16
Issue: #506 (`feat: add the safe local media protocol for authorized exports`)
Entry gate: [Phase 7 media threat model](../phase7-media-threat-model/README.md)
accepted 2026-12-15 with amendments A1–A8; source boundary
`cf9de718081c3430e69bf6bdd7361622f581f859` (after #522).
Scope: safe local media protocol slice only — explicit media-read authority,
opaque playback sessions, dedicated Rust URI-scheme protocol, format/range/
header policy, bounded resources, read-sharing streaming, token transport.
Player-controls polish (#507), unavailable-file recovery UI (#508), audio
writing, external players, and network/cloud audio remain out of scope.

## Owner summary

Fruitboard can now play a confirmed local export inside the desktop app,
and this review explains why that cannot silently become "read any file".
Three separate facts must all hold before a single byte is streamed: the
export is confirmed, its scan root is on, and a separate media-read grant
for that root was recorded by an explicit owner action. The page never
sends a path; it receives a short-lived unguessable ticket and Chromium
streams bounded byte ranges of that one file through a dedicated native
protocol. The file is opened read-sharing, so FL Studio is never blocked,
and every read re-checks identity before serving.

## Delivered boundary and files

- `crates/storage-sqlite/migrations/023_scan_root_media_grant.sql` — the A1
  grant table (root FK cascade, grant timestamp). Numbered 023 against
  live `origin/main` 001–022.
- `crates/storage-sqlite/src/media.rs` — `grant_scan_root_media_read`
  (idempotent, preserves first timestamp), `revoke_scan_root_media_read`
  (idempotent, deletes only the grant), `scan_root_media_grant`, plus the
  migration 023 rollback/backup-recovery tests.
- `crates/storage-sqlite/src/lib.rs` — `ScanRoot` read model gains
  `mediaReadGranted`/`mediaReadGrantedAtMs` via LEFT JOIN (existing scan
  configuration unchanged; absence = no grant).
- `crates/storage-sqlite/src/associations.rs` —
  `Database::load_export_playback_subject`: native-only subject (gate,
  fingerprint, format, active location, root canonical path/ID, identity,
  size/mtime, ambiguity/presence/retirement, grant timestamp). No
  `Debug`/`Serialize` (carries locator + canonical path).
- `apps/desktop/src-tauri/src/foundation/media_playback.rs` — the service:
  strict decoders, grant/revoke, session mint/stop, the pure protocol
  serve core (route/origin/token/range policy), bounded WAV/MP3/FLAC
  sniffing, and the Windows read-sharing authority (held ancestors pinned
  against delete-sharing, leaf `FILE_SHARE_READ|WRITE|DELETE`,
  `FILE_OPEN_REPARSE_POINT`, reparse/offline/recall exclusion, NTFS volume
  check, `FileIdInfo` identity, `FileStandardInfo` link count == 1,
  size/mtime fingerprint — all rechecked per read).
- `apps/desktop/src-tauri/src/lib.rs` — `NativeFoundation.media_playback`,
  four commands (create runs `spawn_blocking`), dedicated
  `register_uri_scheme_protocol("fruitboard-media", …)` binding the
  requesting webview label, shutdown revokes all sessions.
- `apps/desktop/src-tauri/src/foundation/errors.rs` — new fixed diagnostic
  codes only (`media_playback_disabled`, `media_read_grant_required`,
  `media_not_confirmed`, `media_source_changed`,
  `media_format_unsupported`, `media_file_too_large`,
  `media_authority_refused`); no new user-facing error codes.
- `apps/desktop/src-tauri/tauri.conf.json` — exactly one CSP addition:
  `media-src http://fruitboard-media.localhost`.
- `apps/desktop/src-tauri/permissions/media-playback.toml` +
  `capabilities/main.json` — four narrowly scoped permissions
  (record/remove-media-read-grant, mint/stop-media-session).
- Client: `platform/contracts.ts`/`tauri.ts`/`fake.ts` (grant parsing +
  port methods, `ScanRoot` grant fields), `exports/contracts.ts` +
  `native.ts` + `fake.ts` (playback session types/parsers/fake),
  `ExportAssociationsPanel.tsx` (explicit Play/Stop + single
  `<audio preload="none">` attached only after activation, revoke on
  unmount/error/end), `ScanRootsManager.tsx` ("allow audio playback"
  toggle beside scan enable).
- `docs/review/phase7-media-protocol-506/README.md` (design recorded
  before implementation) and committed screenshots under `screenshots/`
  (synthetic data only).

## Threat-model and amendment mapping

| Requirement | Delivered control and evidence |
| --- | --- |
| A1 explicit media-read authority; no silent expansion; documented before implementation | Migration 023 grant distinct from scan config and association eligibility; design recorded in the companion README before code; existing roots have no grant (upgrade = metadata flows unchanged, content refused); grant/revoke idempotent; disable suspends, removal cascades. Tests: storage grant suite + service grant-required refusal + installed UI toggle transitions. |
| T-03/B5 traversal, reparse, identity | Stored locator revalidated (`validate_relative_locator`/`ExportLocator`), held ancestors, reparse/offline/recall exclusion on every component, NTFS volume check, identity/size/mtime/link-count equality per read, fail-closed. No search, no hydrate, no renderer path. |
| A4 hardlinks | Stored `ambiguous_hardlink` refuses via the #505 gate; live link count rechecked == 1 in the authority. Tests: ambiguous seeded refusal + synthetic hardlink creation in the authority fixture. |
| A2 origin/CORS/CSP contract + installed evidence | Exact app-origin allowlist (packaged + dev), ACAO echo only, no wildcard, CORP omitted deliberately (documented), `media-src` exact origin, webview-label binding. Installed: authorized playback from `http://tauri.localhost`; no-token fetch rejected; opaque-origin iframe fetch rejected. |
| T-04 token/route confusion | Exact scheme/host/path/query parsing; token only in query (parser tests reject token-in-path, encoded separators, duplicates, extra params); fixed error bodies; no redirects; `GET`/`HEAD` only. |
| A6 sole token transport | `mediaSrc` URL query only; never path/log/diagnostic/storage/sync. Token-bearing types derive no `Debug`/`Serialize` (sessions, protocol request, playback subject; create-response extraction in tests avoids `Debug`); transport destinations tested separately (positive parse test; log assertions via fixed-code-only logging; no `localStorage` in client). |
| A3 bounded freshness + re-confirmation | Revalidation at mint and every request; detected change revokes (404 fixed). Replacement with different identity remains behind the #505 gate (`replacement_reconfirmation_required`), which mint refuses. Residual in-place-edit and buffered-audio risks documented in README §6. Tests: source-change revocation; gate refusal shapes. |
| T-12 read-sharing non-destructive | Leaf share READ\|WRITE\|DELETE, handles only for the synchronous read, no temp files in roots, no write/move/delete commands. Test: concurrent writer admitted while authority holds the file; sentinel-equivalent synthetic bytes asserted unchanged through flows in serve tests (full GET equality). |
| T-02 format matrix | WAV PCM (fmt bounds, ≤4096 declared fmt chunk), MP3 (ID3v2 or valid frame header), FLAC (fLaC + STREAMINFO 34); stored format must match sniffed container; AAC/Ogg/anything else refuses. No native decoder/codec crate added. Tests: per-variant valid/malformed/truncated/oversized/non-PCM matrix. |
| A5 enforceable limits | 64 KiB probe; 1 B–4 GiB files; 16 MiB/response; 1 global session; 4 concurrent requests; 10 min TTL; single-range only; no auto-retry. Each limit has a fixed outcome and a test (see README §4 table). Decoder-internal behavior explicitly not claimed as native-enforced. |
| A8 lifecycle | No mint before explicit Play (client + service tests assert no element/session beforehand); revoke on stop/replace/unmount (panel cleanup)/expiry/source-change/grant-revoke/shutdown (state + `NativeFoundation::shutdown`); generation fence for late responses. Installed: stop removed the element; malformed activation left the host alive. |
| T-07 privacy | Fixed diagnostic codes only; protocol errors fixed bodies; `PATH_SIGNAL` already covers relative audio paths/extensions (existing tests); subject/session types carry no `Debug`/`Serialize`. |
| T-08 read-only/destinations | No audio write commands in capabilities or permissions (policy tests); manual association still only via #505; external folders out of scope. |
| T-09/T-10 player states | Play only on `confirmed_current` cards; fixed changed/unavailable/failed copy; no `dangerouslySetInnerHTML`, no HTML/URL construction from metadata; accessible names (axe-verified), keyboard operation, focus-safe (no focus/effect triggers). |

## Hardlink policy (A4)

Two independent refusals: (1) the stored flag — enumeration records
`ambiguous_hardlink` for unknown or >1 link counts and the #505 gate maps
it to `refused_ambiguous_hardlink`, so such exports cannot mint; (2) the
live check — the authority reads `FileStandardInfo.number_of_links` from
the opened handle and refuses anything but exactly 1, so a file hardlinked
after enumeration is also refused even if its stored row says 1. Path,
identity, and extension are never treated as exclusive-ownership proof.

## Freshness, sharing, and buffered audio (A3/T-12)

Playback is explicitly **not** an immutable snapshot. Handles are dropped
after each synchronous range read; FL Studio or the user may overwrite,
replace, or delete the file at any time (a test proves a concurrent writer
is admitted while the authority holds the export). Before every served
range the authority revalidates identity, size, and mtime against the
stored fingerprint: mismatch revokes the session and fails closed with the
fixed unavailable body. Residual risks, documented rather than hidden:
a same-identity in-place edit between checks (or one whose mtime update is
delayed until the writer closes) may not be detected, and audio already
buffered by the decoder may finish playing briefly after a change. A
different-identity replacement at the same path is a new asset under
the #503/#505 rules and cannot play until the explicit replacement re-confirmation
gate clears.

## Limits and measurement evidence (separate)

Enforceable native stops are the acceptance-relevant numbers in README §4
(64 KiB probe, 4 GiB, 16 MiB/response, 1 session, 4 concurrent, 10 min
TTL). Measurement evidence is separate and is **not** a performance
budget: the installed run buffered 35.7 s of a 220 s export shortly after
activation and seeked past the cap with playback continuing, showing the
bounded-range model does not preload whole files into native memory
(native peak is bounded by 4 × 16 MiB responses + probe by construction).

## Migration, backup, recovery, and fixture privacy

Migration 023 is forward-only through the existing ledger with
pre-migration backup and rollback-on-failure; the storage test builds the
failing 023 variant (version and ledger stay 22, table absent), then
upgrades, grants, backs up, and recovers with the grant preserved. No
personal audio/FLP fixtures are committed: tests generate synthetic bytes
in temporary directories, and the installed evidence used a generated
2 s tone WAV, a 220 s silence WAV, and a 56-byte text file. Screenshots
show only that synthetic data.

## Explicit limitations and deferred work

- Player controls beyond Play/Stop/native controls (skip, playlist,
  position persistence) belong to the player slice (#507); playback state
  is ephemeral by adopted OQ-8 recommendation.
- Unavailable-file recovery presentation beyond the fixed protocol states
  belongs to #508; this slice preserves rows and associations exactly as
  before.
- No duration/sample-rate extraction is persisted; the probe validates
  container shape only and Chromium reports duration from the stream.
- Protocol bodies are in-memory vectors behind the 16 MiB cap (see design
  README §9 tension 1, resolved positively by installed evidence).
- Dev-origin CORS allowlist covers `127.0.0.1:1420` (the configured
  `devUrl`); other dev hosts would need a contract amendment.
- Same-user hostile processes, administrators, compromised OS/WebView2,
  and direct database editing remain outside the model (inherited).

Pre-implementation tension found and reported, not silently resolved: the
sole-transport wording in the threat model says the token must never
appear in "a command envelope", while the renderer necessarily learns the
`mediaSrc` URL from the create-session command response. The delivered
contract (README §2) defines that one URL string — token in its query
only — as the single approved transport and A6 exception; no separate
token field exists. The owner may prefer to amend that sentence; behavior
and tests already match the documented contract.

## Checks and handoff

Local (this worktree `t3/safe-local-media-protocol`, base
`cf9de718081c3430e69bf6bdd7361622f581f859`):

- `cargo fmt --all --check` — clean.
- `cargo test -p fruitboard-storage --locked` — 168 passed (incl. four new
  grant/migration tests and the playback-subject test).
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings`
  — clean.
- `cargo test -p fruitboard-desktop --features media-playback,export-matcher,media-enumeration --locked`
  — 86 passed (14 new media-playback tests: probe, ranges, routes,
  tokens, decoders, and Windows integration incl. hardlink/read-sharing/
  source-change/large-file cases).
- `cargo test -p fruitboard-desktop --locked` — 76 passed (default builds
  keep the disabled-envelope behavior).
- `cargo clippy -p fruitboard-desktop` (default and featured) with
  `-D warnings` — clean.
- `pnpm --filter @fruitboard/client test` — 686 passed; `typecheck`,
  `lint`, and production `build` clean (run under Node 26.4.0 with an
  unsupported-engine warning; the pinned Node 24.20.0 verification belongs
  to `pnpm check`/CI — see below).
- `node --test tests/desktop-boundary.test.mjs` — 11 passed.
- Installed evidence: built app (`tauri build --no-bundle --debug`,
  features media-playback+export-matcher+media-enumeration+scan-console,
  isolated identifier `com.fruitboard.desktop506evidence`) driven over
  the WebView2 debug port; see README §8 and `screenshots/`. The owner's
  real profile database was not touched; the isolated evidence profile
  and synthetic root remain only in the temp evidence directory.

Build/cache handoff: storage preflight passed for this worktree with
`CARGO_TARGET_DIR=<worktree>/target` as the single sequentially-owned
validation cache for this task (estimated 8 GiB against 53.83 GiB free,
reserve maintained). Before the build, verified obsolete compiler
intermediates (three stale Dec 14 scratch-worktree `target/` dirs,
~18.7 GiB logical) were reclaimed with path/reparse/no-active-build
verification and clean source trees afterwards, restoring free space
from 31.66 GiB to 53.82 GiB. The old primary checkout cache was rejected
by preflight (hardlink aliases) and left untouched. No new permanent
cache beyond this worktree's `target/` was created; rebuild cost after
cleanup is the usual cold compile of the touched crates.

Not run locally / belongs to final-head CI: `pnpm check` toolchain pin
verification (local Node is 26.4.0, pin is 24.20.0), full policy/docs/
privacy suites beyond the boundary test, `cargo audit`, and the
packaging smoke. Required contexts at merge remain the enforced ten;
this PR must not be described as installed-app qualification beyond the
synthetic evidence above.
