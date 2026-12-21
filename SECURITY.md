# Security and privacy

Status: **Active threat model; bounded development scanner/parser controls implemented**

Fruitboard processes untrusted binary files while holding access to valuable
creative work. Its primary safety property is that analysis cannot modify,
execute, or upload those files.

The implemented desktop boundary below includes the opt-in native analysis and
sample-presence workflow and the opt-in Phase 8 (formerly Phase 7) metadata-only export
enumeration, suggestion-only export matcher, explicit export-association
confirmation/manual-override commands, and the safe local media protocol for
playing one confirmed export. OAuth, sync, PWA and signed-release controls
remain requirements for their future phases; this document does not claim
those surfaces or a complete parser/decoder sandbox are delivered.

## Owner decisions 2026-12-16

Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md). This
section annotates; it does not change the controls below.

- Phase renumber (RM-3): the audio-exports phase below (written "Phase 7")
  is now Phase 8, and the sync/PWA phases below (written "Phase 11"/"Phase
  12") are now Phase 12/Phase 13. Directory and issue numbers are
  unchanged. Body references below now use the new number with the former
  number in parentheses.
- Audio (AU-1/AU-2/AU-3/AU-4/AU-7/AU-8): v1 keeps selected local NTFS
  roots with explicit media-read grants; format allowlist only (WAV PCM,
  MP3, FLAC) with no new numeric limits and the existing 4 GiB exclusion;
  one-global-stream and bounded single-range principles accepted with
  final numbers pending synthetic master measurements; per-root
  audio-read toggle off by default with a one-time first-use prompt, and
  revocation preserves export rows and association history; discovery
  stays metadata-only with bounded fixed-prefix header checks only at
  explicit confirm/play; fail-closed refusal for hardlinked exports stays.
- Media protocol (AU-5): a dedicated Rust-protocol ADR with opaque-query
  transport is approved; packaged plus development origin tests plus
  installed WebView2 evidence are required; the generic asset protocol
  remains rejected.
- Candidates (AU-6): show all candidates with an explicit "unreviewed"
  state and recency-ordered suggestions; confirm/reject/ignore; never hide
  or classify by name alone.
- Sync baseline (SP-1): provider encryption baseline for v1 (Drive
  app-data, minimized payloads); paths, audio, FLPs, tokens, and logs
  never sync. Client-side E2E encryption is a later option, not foreclosed.
- Telemetry (PD-1): telemetry and crash reporting stay absent. Any later
  support diagnostics are limited to explicit local, previewed export of
  already-redacted logs with no automatic upload, excluding paths,
  project notes, parser payloads, and plugin state.
- License and installer (RM-6/RM-7): PyFLP/pyflp-community are
  test-time oracles only, never in installers. License is PolyForm
  Noncommercial 1.0.0 with P0-C legal review pending before any public
  binary/installer. First public release is Windows-only (Windows 10 and
  11); signed installer and SBOM are deferred; security response is an
  in-app bug-report channel with no fix-time promise; auto-updates are not
  promised.
- Parser (PP-4): installed-plugin discovery must be inventory-based with
  no binary loading; the VST/native DLL loading ban in this document
  stands.

## Assets to protect

- original FLP files, samples, and audio exports;
- user-authored notes, journal, tasks, ratings, releases, and work history;
- local database and backups;
- filesystem paths and project/dependency names;
- Google OAuth tokens and synchronized metadata;
- code-signing/update keys and release artifacts;
- availability of the UI, scanner, and project library.

## Trust boundaries

```mermaid
flowchart LR
    Files[Untrusted FLP/audio/artwork files] --> Rust[Privileged Rust core]
    Files --> Parser[Restricted parser process]
    Parser -->|untrusted versioned JSON| Rust
    UI[Local webview code] -->|validated Tauri commands| Rust
    Net[Google APIs / network] -->|untrusted responses| Rust
    Net -->|untrusted responses| PWA[PWA origin]
    Rust --> Secure[OS secure credential store]
    Rust --> DB[(Local SQLite)]
    PWA --> IDB[(Browser IndexedDB)]
```

The webview is less trusted than Rust because a rendering or content-injection
bug must not become general filesystem/process access. The parser is less
trusted than Rust because it handles reverse-engineered binary formats. Drive
and all embedded metadata are untrusted inputs even after OAuth succeeds.

## Threats and controls

### Accidental FLP mutation or loss

- Parser API exposes only read operations and opens FLPs read-only.
- No PyFLP save/mutate API is reachable from application commands.
- Metadata edits write only the application database.
- “Open in FL Studio” and “open folder” are explicit OS actions; no rename/move
  API is included before its dedicated reviewed phase.
- A missing file is a reversible database state, never a delete request.
- Future file rename requires preview, explicit confirmation, same-directory
  atomic rename where supported, collision checks, and failure recovery. It
  never edits references inside an FLP.

### Malformed FLP or parser compromise

- Run parsing outside the UI and Rust process through a supervised sidecar.
- Enforce time, response-size, string-length, nesting/count, and memory-growth
  limits; terminate/restart on breach.
- Validate protocol/schema and numeric finiteness before persistence.
- Never execute scripts, plugin state, sample content, or paths from parser data.
- Do not load VST/native plugin DLLs to determine availability.
- Preserve the last good snapshot when a reparse fails.
- Fuzz the protocol/parser wrapper and retain non-sensitive crash fixtures.
  (Target exists: deterministic stable-toolchain structured-mutation test
  `crates/flp-parser/tests/fuzz_parse_bytes.rs`, documented in
  `crates/flp-parser/README.md`. Constructed bytes only — no
  coverage-guided fuzzing and no genuine-save corpus yet.)
- Explore Windows Job Object restrictions in the packaging PoC. Do not claim a
  complete sandbox merely because the parser is a process.

### Path traversal, symlinks, and unintended access

- Users grant roots through a native picker; Rust stores canonical device-local
  roots and validates every requested path against the active root at use time.
- Treat symlinks/reparse points explicitly. Default to not following directory
  links outside a selected root; track visited filesystem IDs to prevent cycles.
- Reject parent traversal, alternate data streams, device namespace paths, and
  NUL/control characters at boundaries where applicable.
- Pass paths directly to OS/process APIs, never concatenate a shell command.
- Revalidate file identity/fingerprint after open to reduce rename races.
- Do not expose a general “read file” Tauri command to JavaScript.

### Renderer injection or privilege escalation

- Ship only bundled local application content in the Tauri webview.
- Use a restrictive Content Security Policy with no `unsafe-eval`, no remote
  scripts, and explicit network destinations only when sync is enabled.
- Give the main window the minimum Tauri capabilities. No raw filesystem, raw
  SQL, generic shell, or arbitrary sidecar spawn permission reaches JavaScript.
- Rust commands validate authorization scope, IDs, paths, lengths, enums, and
  state transitions; TypeScript validation is convenience, not the trust gate.
- Render FLP comments, notes, filenames, Drive error text, and plugin names as
  text. If structured notes allow markup, sanitize against an allowlist and keep
  the source format versioned.
- Disallow untrusted navigation/new windows. Send reviewed HTTPS links to the
  system browser through a fixed allowlist policy.

Tauri capabilities reduce the impact of frontend compromise but do not protect
against unsafe Rust or overly broad scopes, so command review remains required.

The Issue #12 shell applies this baseline concretely. `apps/client` loads no
remote assets, the global Tauri object is disabled, prototype freezing and a
restrictive production CSP are enabled, and the capability is limited to the
local window. Issue #14 makes `get_app_health` require exactly
`{ schemaVersion: 1 }` and return a versioned success-or-error envelope with a
native correlation ID. Issue #16 adds separate permissions for reading and
writing one closed startup-view enum. Boundary tests fail if remote authority
or filesystem, shell, process, SQL, or opener permissions enter that capability.
New commands must add a specific permission and matching contract tests; broad
default permission sets are not accepted implicitly.

Issue #18's `packaging-smoke` feature registers the pinned Tauri shell plugin
only in the dedicated smoke artifact. Rust selects one configured inert binary
and three fixed modes; JavaScript receives no shell/process capability. The
probe echoes no supplied path, its failure text is fixed, timeouts are bounded,
and terminated children are reaped. This demonstrates lifecycle containment,
not a parser sandbox or permission to package Python/PyFLP.

Issue #34 adds four scan-root permissions (list, add, remove, pick) plus the
pinned dialog plugin registered in Rust only. Issue #35 adds two settings
permissions (rename, enable/disable) under the same typed-command boundary.
The renderer never invokes plugin dialogs directly: folder selection passes through the typed
`pick_scan_root` command, cancellation yields a null selection without
mutation, and picked paths are canonicalized, validated, and redacted from
diagnostics natively. Scan-root removal deletes configuration rows only and
never touches source files.

The Phase 2 scan console extends that same typed-command boundary:
six commands (`scan_now`, `cancel_scan`, `retry_scan`, `list_scan_statuses`,
`get_library_page`, `get_scan_console_state`) with scoped permissions. The
standard desktop build enables the `scan-console` cargo feature. With that
feature off, every command returns the fixed
`unavailable`/`scan_console_disabled` envelope and no scanner crate is
compiled. Library pages are root-scoped and fenced by an opaque cursor plus an
opaque committed-snapshot ID, with the native boundary clamping page size; a
replaced snapshot returns `stale_cursor` and a malformed or wrong-root token
`invalid_cursor`. Errors carry fixed codes and fixed safe copy only. The
renderer may listen for the `scan-status-changed` event: its payload carries
only root IDs, states, and counters, and no path, lease/correlation token, SQL,
or diagnostic detail is emitted or serialized; the subscription unsubscribes
safely on route changes. The worker reads no file contents, hashes, or parser
data — only bounded metadata traversal through the typed enumeration crate —
and raw storage or traversal diagnostics never cross the boundary.

The default `analysis-jobs` composition connects that scanner to one native
analysis worker and the fixed installed Rust FLP parser. It automatically reads
eligible FLP content after discovery. Renderer requests carry bounded IDs,
an expected size/time fingerprint and an opaque action key; they cannot select
a filesystem path or parser executable. The durable queue permits at most 128
queued/running cells and one globally running lease. A rotating process session,
source/root revisions and publication fences reject stale work, with at most
three attempts for unchanged input. Cancellation/revocation interrupts the
supervised request; shutdown retires the owned parser.

Content-read authority requires a selected enabled local NTFS root and qualified
opened source/ancestor identities. Reparses, offline/recall states and virtual
Drive roots do not grant it. Held Windows handles deny ordinary source writes
and replacement through publication. The worker independently checks length,
modification time and content digest before/after parsing, validates the bounded
reply, and publishes the immutable snapshot and terminal job in one transaction
after rechecking durable authorization. The shared file cap is 64 MiB; supervisor
requests/replies are capped at 64/256 KiB with a ten-second request deadline.
Startup/termination and general CPU/memory containment are not qualified by that
deadline. A failed attempt preserves a still-fresh last good snapshot. See the
[analysis authority contract](crates/analysis-execution/README.md#bounds-and-authority).

[Explicit sample presence](crates/sample-presence/README.md) is a separate
metadata-only operation in the same development composition. Native code
captures root/source/snapshot/session authority; the renderer supplies IDs and
the displayed fingerprint, never saved paths. Only eligible literal absolute
paths inside the selected local NTFS source root are checked. Held-parent,
no-follow/no-recall attributes-only operations and final durable/identity fences
prevent untrusted references from granting wider access. Relative paths,
placeholders, external folders and cloud resolution stay unchecked. No sample
content is read, no directory is enumerated and no media/plugin is loaded.

One host-owned sample worker admits one request with no queue. Bounds include
256 channel slots, 256 KiB aggregate reference text, 2,048 metadata operations,
132 live handles and a two-second monotonic publication deadline. A blocked
kernel call can outlive cancellation/timeout; admission stays busy until the
underlying worker retires. Reports are ephemeral, at most 64 KiB, with fixed
outcomes/reasons and opaque context; they contain no paths, raw errors, file
identities or fingerprints. They are discarded on stale authorization and never
persisted as proof of complete dependency availability.

Phase 8 (formerly Phase 7) export enumeration (issue #503, opt-in `media-enumeration` desktop
feature; default builds return fixed `unavailable`/`media_enumeration_disabled`
envelopes and do not enable the desktop traversal commands, while storage links
the locator-validation crate transitively) is metadata-only. It discovers
ordinary `.wav`, `.mp3`, and `.flac` candidate files inside enabled, qualified
local NTFS roots through the existing handle-bound traversal policy, rejecting
Drive virtual/offline/recall/reparse/changed/denied states fail closed; it
never reads audio bodies, sniffs containers, hashes content, hydrates, decodes,
plays, or writes files. The v1 format matrix is closed to WAV/MP3/FLAC; other
common audio extensions are excluded with fixed reasons and unrelated files are
ignored. Enforceable native limits bound candidates (10,000 audio-family
observations), depth (64 components), directories (100,000), entries
(1,000,000), path bytes (32 KiB per path / 4 MiB total), filename display text
(255 UTF-16 units / 1024 bytes), candidate size (4 GiB; larger candidates are
excluded with fixed `oversized`), and pages (100 items). A breach yields a
fixed non-authoritative outcome and no persisted/rejected provisional rows.

Only a complete authoritative enumeration of an enabled local NTFS root may
apply rows through Rust-owned SQLite (`exported_audio`, `export_location`,
migration 020); partial, denied, offline, cancelled, or missing-root runs leave
committed rows untouched and never mark a candidate missing. Missing is a
reversible presence state, not deletion. Source identity/fingerprint metadata
and hardlink counts are stored; files with multiple links or unknown link count
are flagged `ambiguous_hardlink` and refused for content reads (A4). Export
locators are boundary-owned relative strings conformance-checked against
ADR-007 forbidden syntax (absolute/UNC/device/ADS/dot-parent/controls/bidi/
placeholders/wildcards/reserved/trailing/short-name forms) and are stored
device-local with no syncable media path fields; the renderer receives only
path-free bounded pages with approved display labels. No audio-content read
authority exists in this slice (A1): scanner root configuration alone does not
grant audio reads, and the explicit media-read grant/revocation/existing-root
upgrade contract belongs to the safe local media protocol slice (#506). FLP
sample references grant no enumeration or read authority (A7), and filename/
folder proximity remains suggestion evidence only; no content read/playback or
auto-confirm exists in the enumeration slice. Export commands accept strict
bounded opaque IDs/cursors and no paths, reject malformed/extended requests
before I/O, and log fixed path-free diagnostic codes; `SafeDiagnostic` path
redaction also covers relative audio paths and `.wav`/`.mp3`/`.flac` names. See
the [export enumeration authority review](docs/review/phase7-export-enumeration-503/authority-review.md).

Phase 8 (formerly Phase 7) export matcher (issue #504, opt-in `export-matcher` desktop feature;
default builds return fixed `unavailable`/`export_matcher_disabled` envelopes
without enabling matcher wiring, while storage links the pure matcher crate
transitively) is suggestion-only. `crates/export-matcher` is a pure native
evaluation boundary with no filesystem, audio, hash, network, parser, clock,
playback, or renderer-request dependency. Matching derives stems and folder
proximity only from validated stored display metadata and bounded stored
relative folder components; planted or outside-root saved FLP strings and
sample references are never accepted, read, or probed, and produce zero
filesystem probes/reads. FLP sample references grant no audio-read, playback,
or association-eligibility authority. Filename matching and folder proximity
are suggestion evidence only; every suggestion persists explicit bounded text
evidence, score, and rule/algorithm version (`export-match-v1`), is presented
as `likely`/`unreviewed_suggestion`, and requires explicit later confirmation.
Name heuristics never claim reliable stem/sample/export classification; a
stem/sample-like name remains an explicit unreviewed suggestion. Matching never
reads audio bodies, sniffs content, or computes full-file hashes; hashing
remains reserved for an explicit duplicate confirmation in its own reviewed
slice.

Matcher recomputation (`recompute_export_associations`, migration 021
`export_association`) creates or updates only `suggested` rows through
Rust-owned SQLite. It never writes `confirmed`, never auto-confirms, never
overwrites or deletes manual confirmed/rejected decisions, never starts
playback, and never mints a media capability or read grant (A1/A7/A8). Manual
decisions are authoritative; rejection memory survives rescans, restarts,
missing files, disabled/removed roots, and algorithm-version changes. A
deterministic repeated replay leaves rows unchanged. The closed read command
`list_export_associations` returns bounded path-free pages (maximum 100 items)
with approved bounded display labels, typed validated evidence, state, score,
algorithm version, and manual timestamp; the future Phase 12 (formerly Phase 11) decision projection
is code-level only and excludes suggestions, paths, labels, audio, tokens, and
raw evidence.

Enforceable matcher stops (A5/T-06): 10,000 candidates, 10,000 projects,
1,000,000 pair comparisons, 20,000 suggestions, and 16 evidence clauses per
pass; breaches return fixed `resource_limit` with zero suggestions/writes.
Evidence text labels are bounded/truncated (256 UTF-8 bytes / 128 UTF-16
units), display metadata and folder components are validated, and Unicode/
bidi/control/markup/URL/oversized adversarial text is rejected or bounded as
text only, never interpreted as HTML or used to construct URLs. Frontend
commands accept strict versioned request shapes (schema version 1), reject
malformed/extended requests carrying paths, scores, evidence, or injection
fields before I/O, and log fixed path-free diagnostic codes only (no paths,
filenames, evidence text, raw OS errors, or media metadata); path-bearing
types add no `Debug`/`Serialize` implementation. See the
[export matcher authority review](docs/review/phase7-export-matcher-504/authority-review.md).

Phase 8 (formerly Phase 7) export association confirmation and manual override (issue #505,
migration 022, opt-in `export-matcher` desktop feature; default builds return
fixed `unavailable`/`export_matcher_disabled` envelopes) is explicit-user-action
only and read-only with respect to audio. `confirm_export_association`,
`reject_export_association`, `associate_export_manually`,
`reconfirm_replaced_export`, and `remove_export_association` accept strict
schema-version-1 requests containing only opaque IDs and displayed path-free
SHA-256 fingerprints (64 lowercase hex); unknown/path/locator/filename/score/
evidence fields or malformed sizes/fingerprints reject before database I/O
with fixed error/diagnostic codes (`export_association_not_found`,
`export_association_conflict`, existing `export_matcher_*` codes). Manual
writes update one association row, timestamp, deterministic bounded provenance
JSON (`provenanceVersion: 1`), and one immutable decision-history revision in
one short transaction; repeated identical decisions are idempotent, and
confirmed/rejected overrides append history without losing prior provenance.
Recomputation/rescans/restarts/algorithm-version changes only update
`suggested` rows; rejection memory is preserved and never nags again. Never
auto-confirm on match, refresh, scan completion, focus, render, or selection;
the UI renders no `<audio>` source, no HTML/URL from metadata, uses
`dangerouslySetInnerHTML` nowhere, escapes control/bidi characters with
`channelLabel` inside `<bdi>`, and maps failures to fixed copy. Manual
association selects only an already-enumerated candidate with an active
`present` location in an enabled qualified local-NTFS root matching its
fingerprint; there is no path argument, folder browser, directory search, or
external-folder picker. FLP sample references grant no association or playback
authority (A7); a FLP sample reference cannot create a confirmed association
or media capability. Removal deletes only the association row/decision state,
never `exported_audio`, `export_location`, roots, or audio bytes (sentinel
hashes verified unchanged before/after confirm/reject/remove).

Replacement history (A3/T-05/T-10) is stored in `export_replacement` when
enumeration retires an old active location and inserts a new asset at the same
root locator with a changed identity/size/mtime fingerprint. The old asset,
location, association, manual decision, and decision history remain intact.
The path-free read model displays the previous and replacement fingerprints
and identity-changed flag before replay. A confirmed association whose asset
has a replaced identity reports playback gate
`replacement_reconfirmation_required`; explicit
`reconfirm_replaced_export` verifies both stored fingerprints and the active
present replacement candidate, preserves the old row untouched, and creates or
upgrades a new association linked by `replaces_association_id` with provenance
action `replacement_reconfirm` recording both previous and replacement
fingerprints. Replacement chains are walked transitively (bounded 64 links,
cycles/fingerprint mismatches fail closed): the read model binds pending
re-confirmation and both fingerprints to the nearest valid confirmed ancestor
and terminal replacement (for `A -> B -> C`, active `C` vs last confirmed `A`,
not retired `B`); re-confirming against a superseded/pending intermediate or
using a pending common-confirmed intermediate as anchor is rejected, and a
validly re-confirmed intermediate becomes the anchor for the next replacement.
Common confirmation or manual association of a replacement suggestion does not
clear this pending state and keeps the replacement gate non-current; only the
linked `replacement_reconfirm` decision with the anchor's and replacement's
fingerprints clears it. Playback gate values are fixed
(`not_confirmed`, `replacement_reconfirmation_required`,
`subject_unavailable`, `refused_ambiguous_hardlink`, `confirmed_current`);
they are not a media-read grant or playback capability, and #506 still owns
explicit root media-read authority and session tokens. The Exports UI lives in
Project Detail and consumes only semantic tokens (the current shell exposes one
dark graphite theme; no component-local colors); it covers loading, populated,
empty, error, offline, narrow, keyboard, focus-restoration, and live-region
states, with axe tests in jsdom. Logs and diagnostics contain fixed operation
and diagnostic codes only; path-, filename-, fingerprint-, evidence-, and
token-bearing values never enter logs, error envelopes, or the Phase 12 (formerly Phase 11)
decision projection (exactly `decisionId`, `state`, `decidedAtMs`). See the
[export confirmation authority review](docs/review/phase7-export-confirmation-505/authority-review.md).

Phase 8 (formerly Phase 7) safe local media protocol (issue #506, migration 023, opt-in
`media-playback` desktop feature; default builds return fixed
`unavailable`/`media_playback_disabled` envelopes and the registered protocol
handler stays inert, except that revoking a saved media-read grant always
works so recorded authority can be withdrawn in any build) makes three
authorities distinct (A1): scan-root
configuration (metadata only), a `confirmed_current` export association
(eligibility to ask), and an explicit per-root media-read grant recorded by
`grant_scan_root_media_read`/`revoke_scan_root_media_read` (migration 023
`scan_root_media_grant`, device-local, cascades on root removal). Roots
created before this slice carry no grant: enumeration, matching, and
confirmation are unchanged and only content reads refuse with
`media_read_grant_required` until the owner grants; disabling a root suspends
the grant's effect. Media commands accept strict schema-version-1 opaque
IDs/fingerprints only and add no path authority.
`create_export_playback_session` revalidates gate, fingerprint, grant, and a
bounded 64 KiB container probe (WAV PCM / MP3 / FLAC signatures must match
the stored format; non-PCM WAV and unsupported variants refuse) before
minting an opaque 64-hex token bound natively to one association, root,
fingerprint, window, and revocation generation. The token's sole approved
transport is the returned `mediaSrc` URL query
(`http://fruitboard-media.localhost/play?token=…`, never the URL path;
A6) — an explicit exception to the general response exclusion, absent from
logs, diagnostics, error bodies, durable renderer storage, and sync. The
dedicated Rust `fruitboard-media` protocol (no Tauri `assetProtocol`, no
`convertFileSrc`, no `file://`) accepts only exact scheme/host, `/play`,
one token parameter, `GET`/`HEAD`, and allowlisted app origins (packaged
`http://tauri.localhost`, development `http://127.0.0.1:1420`); responses
echo only an allowlisted `Origin`, omit `Cross-Origin-Resource-Policy`
(same-origin cannot span the distinct media origin, T-04), and carry strict
audio `Content-Type`, `nosniff`, and `no-store` with fixed error bodies and
no redirects. CSP gains exactly
`media-src http://fruitboard-media.localhost`. Enforceable native bounds
(A5): 4 GiB maximum supported file, 16 MiB per single-range response, one
active session globally, four concurrent requests, ten-minute session
lifetime, and no automatic retries; no-range requests on larger files
return a bounded `206` prefix and ordinary RFC 9110 single-range/seek
requests continue from there, while invalid/multi-range requests return a
fixed `416`. A dedicated read-sharing authority (not `authorize_source`,
whose deny-write handles would block FL Studio for the whole song, T-12)
revalidates held ancestors, reparse/offline/recall attributes, NTFS volume,
file identity, size/mtime fingerprint, and single-link state (A4,
multi-link refused) at activation and before every read, holding handles
only for that synchronous read; detected change revokes the session.
Playback is bounded freshness, not an immutable snapshot (A3): same-identity
in-place edits between checks and already-buffered decoder audio are
documented residual risks, and a different-identity replacement still needs
the #505 re-confirmation gate. Sessions are revoked on stop, replacement,
navigation/unmount, window destruction, grant/root changes, expiry, source
change, errors, and shutdown; the client attaches no source before explicit
Play and stores no token persistently. See the
[media protocol design and evidence](docs/review/phase7-media-protocol-506/README.md)
and its native authority review.

Phase 8 (formerly Phase 7) accessible desktop player (issue #507, no migration, no Rust,
capability, or CSP change) consumes the #506 protocol unchanged. One
dedicated player component owns the single media element: it mounts only
with a session minted by an explicit Play click (render, navigation,
selection, match, focus, refresh, and restart mint nothing and attach no
source; `preload="none"` is a hint, never the guarantee), shows the target
export and project display labels before playing, and offers keyboard-operable
Play/Pause/Resume, Stop, seek, and volume controls with accessible names,
spoken slider values, live-region announcements, and focus restoration that
only moves focus when it was inside the ending player. Tokens appear only as
that element's `src` (A6 sole transport), never as rendered text, in storage,
logs, or announcements; labels render as bounded text in `<bdi>` with
control/bidi escaping and fixed error/changed/unavailable/expired copy. The
panel fences the session on stop, replacement by explicit revocation,
removal, any refresh that changes fingerprint/gate/presence or adds a
replacement, project/root changes, `pagehide`, expiry, ended/media errors,
unmount, and late adapter or media events by session generation; a detected
change stops playback and points at the #505 re-confirmation card without
ever auto-confirming (A3/A8). Playback state, position, and volume are
component memory only and never persist. See the
[player UI definition](docs/review/phase7-player-507/README.md) and its
authority review; complete installed end-to-end playback evidence with the
custom controls remains a Phase 8 (formerly Phase 7) exit-gate item (A8).

Phase 8 (formerly Phase 7) unavailable-file recovery (issue #508, migration 024) completes the
export presence model without adding any path authority (A1): recovery is
re-observation through the existing enumeration service inside an enabled,
qualified local-NTFS root — never a filesystem search, never an arbitrary
replacement path, and no new command accepts a path, locator, or filename.
A completed authoritative enumeration writes `present`/`missing` (unseen
`offline`/`permission_denied` rows also become `missing`, so no location can
be stuck unavailable after a successful check), while root-level `Denied`
and `RootUnavailable` outcomes stamp only the reason-shaped
`permission_denied`/`offline` presence on previously-present rows and never
claim absence; partial, cancelled, and stale-fenced runs (root
generation/configuration revision is captured before traversal and
revalidated in the storage transaction) write nothing. Missing, playback
failure, root disable/removal, and restart never delete `exported_audio`,
`export_association`, or a manual decision (A3): root removal detaches
locations, association removal deletes only that row, and a same-path
replacement with a different identity still requires explicit
re-confirmation before replay while the historical association and detached
history stay visible. Presence and its `presence_since_at_ms` stamp are
device-local and excluded from logs/diagnostics (fixed codes only; the
`SafeDiagnostic` relative-audio-path regressions cover this surface) and
from any syncable media path field. Restart preserves presence and
decisions but restores no playback: sessions and tokens remain ephemeral
native state (A8). The residual same-identity in-place-change and
already-buffered-audio risks are those documented for the protocol slice
above; detected changes still stop playback with fixed copy and require
fresh authorization. See the
[unavailable-file recovery design](docs/review/phase7-export-recovery-508/README.md)
and its native authority review.

Malformed command input is rejected before use-case work and is never copied to
logs. Native operations run inside the command panic boundary, while unknown
failures become the fixed `internal` response. The renderer accepts only the six
known error codes with their exact message and retry policy; malformed or future
envelopes also fail closed as `internal`. Diagnostic text remains native-only.
The React root suppresses default callbacks that would print untrusted `Error`
objects, and the application error boundary replaces a failed render with a
fixed restart message. The native panic hook and startup failure path likewise
print only fixed safe text.

### Audio and artwork decoding

- Accept a small allowlist initially: WAV/MP3/FLAC for audio and decoded
  JPEG/PNG/WebP for artwork after content sniffing.
- Delivered export enumeration, suggestion-only matching, and association
  confirmation/manual override are metadata-only and perform no content
  sniffing, header probe, or hashing; matching and confirmation also perform no
  audio-body read. The delivered media protocol (#506) adds content sniffing
  only at explicit playback activation, inside its read-sharing authority and
  bounded probe; optional full-file hashing stays reserved for an explicit
  duplicate workflow in a later reviewed slice (see
  the [Phase 7 (now Phase 8) threat model](docs/review/phase7-media-threat-model/README.md)).
- Apply file-size, pixel-count, duration/metadata, and decompression limits.
- Do not display arbitrary SVG/HTML as artwork; convert or reject it.
- Use a scoped protocol tied to known database asset IDs, never a general
  `file://` path from UI input. Delivered form (#506): the dedicated Rust
  `fruitboard-media` URI-scheme protocol with opaque per-session tokens
  tied to confirmed database associations — not Tauri's path-glob
  `assetProtocol` and not `convertFileSrc`.
- Browser/OS decoders are still attack surfaces; keep runtimes patched and
  include malformed media in security tests.

### SQLite and local data integrity

- Keep the DB in the app-data directory, outside sync/scanned roots.
- Rust is the sole writer; parameterize queries and validate advanced search to
  a query AST.
- Enable foreign keys, short transactions, busy timeout, tested migrations,
  pre-migration backups, and restore checks.
- Verify the embedded SQLite contains the March 2026 WAL-reset fix (3.51.3+ or
  an official fixed backport) before multi-connection WAL operation.
- Never ordinary-copy a live WAL database as backup.
- Provide export/backup without embedding OAuth tokens or logs.

### OAuth and Drive sync

- Local use requires no login. Ask for Google authorization only on “Enable
  sync,” using `drive.appdata` and no broad Drive scope.
- Desktop uses system-browser authorization code + PKCE, random state, and a
  temporary loopback listener. Bind loopback only.
- Store refresh tokens in Windows Credential Manager/macOS Keychain through a
  platform abstraction; keep access tokens in memory where practical.
- PWA tokens are not stored in IndexedDB, Cache Storage, URLs, analytics, or
  logs. Browser authorization may need to be repeated after expiry.
- Validate Drive file schema, compressed/uncompressed sizes, operation IDs,
  checksums, and protocol versions. Reject zip/gzip bombs and unknown required
  versions.
- Sync allowlisted projections only. Absolute paths, FLPs, raw exports, parser
  traces, and secrets are excluded.
- Disconnect revokes/removes credentials without destroying the local library.

### Supply chain and releases

- Commit lockfiles for pnpm, Cargo, and the parser; every GitHub Action reference
  uses a reviewed immutable commit SHA.
- Pull-request CI runs a repository privacy gate, moderate-severity `pnpm audit`,
  and RustSec advisory scanning. Dependabot proposes weekly pnpm, Cargo, and
  GitHub Actions updates for review.
- RustSec fails on every new vulnerability, unsoundness, unmaintained crate, or
  yanked crate. The reviewed exception list contains only Tauri's off-target
  Linux GTK3/WebKit graph and unmaintained Unicode helpers reached through
  Tauri's `urlpattern`; reassess it on every Tauri update and before Linux
  support.
- The CI token is read-only, checkout does not retain credentials, untrusted PR
  code receives no release secrets, and foundation jobs upload no artifacts.
- The separate Windows packaging smoke is also read-only and secret-free. It
  creates an explicitly unsigned installer only on its ephemeral worker, uploads
  nothing, and verifies `NotSigned` rather than implying trust. Public builds
  must sign the application, every sidecar, installer, and update metadata in a
  protected release environment with timestamping and post-build verification.
- GitHub dependency review, CodeQL, and GitHub secret protection were activated
  on 2026-09-29 under issue #148: secret scanning and push protection are
  enabled in the repository settings (validity checks and non-provider patterns
  remain off), Dependabot alerts and security updates are enabled, and the
  informational CodeQL and dependency-review workflows from
  [the issue-148 security proposal](docs/review/security/issue-148-proposal-20260920.md)
  are committed and run on every pull request. The proposal's executable
  positive/clean verification pairs are owner-run procedures and are not
  claimed as evidence until they are recorded; the 2026-12-21
  [activation audit](docs/review/security/issue-148-activation-audit-20261221.md)
  records the live settings, action pin provenance, open findings, and
  remaining owner-only steps (including required-check promotion). The
  executable privacy regressions, `pnpm audit --audit-level moderate`, and
  RustSec checks below remain the baseline, and an unavailable integration is
  never represented as a passing security check.
- The isolated Python research lock has no runtime dependency and no Python
  parser ships. Add Python dependency auditing if that boundary acquires
  dependencies; the selected shipped development parser is Rust.
- Generate an SBOM for production installers including the Rust FLP sidecar.
  The current unsigned development packaging smoke does not generate an SBOM
  and is not a signed production release.
- Build sidecars and installers in controlled CI; sign Windows artifacts and
  future macOS artifacts. Keep signing credentials in protected environments.
- Tauri update manifests must be signed; updates fail closed on invalid
  signatures. Release publishing is tag/manual-only, never from pull-request
  code with signing secrets.
- Resolve PyFLP GPL-3.0 obligations before any future PyFLP adoption. See
  [FLP_PARSER.md](FLP_PARSER.md#licensing-gate-p0-c).

### Denial of service and resource exhaustion

- Bounded scanner/parser queues with cancellation and backpressure.
- Coalesce watcher events; enumerate and parse in batches; cap retries.
- Validate counts before allocating arrays from parser/sync input.
- Paginate database/UI results and bound cached artwork/audio.
- Quarantine a repeatedly failing file without blocking the root.
- Drive sync uses backoff/jitter and bounded batch sizes.

## Privacy defaults

| Data/action                      | Default                                            |
| -------------------------------- | -------------------------------------------------- |
| Telemetry/product analytics      | Disabled and absent                                |
| Crash reporting                  | Absent; any future service must be explicit opt-in |
| Local project metadata           | Stored only on device                              |
| Google Drive metadata sync       | Off until explicitly connected                     |
| FLP upload                       | Never part of metadata sync                        |
| Original audio upload            | Never automatic                                    |
| Optimized artwork/mobile preview | Explicit future opt-in                             |
| Absolute filesystem paths        | Device-local and redacted from logs/sync           |
| Logs                             | Local, bounded retention, path-redacted by default |
| Personal FLP/audio test fixtures | Ignored by Git; explicit review required           |

The repository privacy gate inspects tracked files and unignored untracked
files. Ignored local/generated files are deliberately excluded: this gate guards
what can enter a normal commit, not every private file on the machine. A
force-added ignored file becomes tracked and is inspected. Database blocks
include explicit case-insensitive `.db`, `.sqlite` and `.sqlite3` companion
suffixes (`-wal`, `-shm`, `-journal`), whose extensions differ from the database
itself. Approved public FLP fixtures require their exact path and SHA-256.

The app should provide a readable “What syncs” view before Drive is enabled and
a local data export/delete workflow before sync is called stable.

## Logging policy

### Native storage boundary

Issue #15 opens SQLite only in the native-resolved local application-data
directory. Connections, SQL, backup paths, and recovery targets do not cross
IPC. File operations use fixed owned names, exclusive creation for backup and
recovery staging files, and a process-lifetime owner lock. Existing symlinks,
Windows reparse points, parent traversal, and Windows UNC/device paths are
refused. Unix files use mode 0600 and storage directories 0700. On Windows,
files inherit the current user's local application-data ACL; the app does not
grant additional access. Custom ACL editing and defense against hostile
processes running as the same user are not implemented.

Backups have the same privacy classification as the database. Source databases
and backups are retained during recovery. Under the owner lock, recovery
refuses destinations containing the database or any rollback-journal, WAL,
or SHM companion before staging. Empty companions also block recovery, and
all pre-existing files are preserved.
Database companions, backups, and staged recovery files are ignored by Git.
`StorageError` exposes a closed set of fixed codes and discards underlying
SQLite/io error strings, including their SQL, values, and paths. These codes
are the only storage diagnostics emitted during native startup.

The startup-view commands expose only the closed route enum, never a row key,
database path, SQL statement, or storage error. Unknown storage failures become
the fixed `internal` user response and `storage_failed` diagnostic; contention
becomes the fixed `unavailable` response and `storage_busy` diagnostic. Invalid
or extra request fields are rejected before repository work, and tests prove
that malformed values do not mutate the saved setting.

### Operational logs

Issue #14 writes newline-delimited JSON to `fruitboard.log` in Tauri's app log
directory. Each record is an allowlist of timestamp, level, subsystem, app
version, event, operation, correlation ID, and optional job ID, error code, and
diagnostic. There is no request, response, path, or binary-payload field. Command
errors select a fixed diagnostic code and discard unknown source text. Any
future diagnostic context must first enter the `SafeDiagnostic` value type,
which redacts OAuth tokens/codes/state/PKCE material, bearer credentials,
Windows/Unix/request paths, and relative FLP paths at construction. Because
paths can contain spaces and punctuation, any path signal replaces the complete
diagnostic with `[REDACTED_PATH]`; no path fragment is preserved. Control
characters or invalid-text replacement markers similarly replace the whole
value with a binary-payload marker, and the final diagnostic is at most 512
Unicode characters.

The default retention limit is 1 MiB per file, five files total including the
active file, and 14 days. Rotation and pruning run during writes. If the app log
directory cannot be resolved or initialized, logging disables itself rather
than failing a command or the shell. The active file's first record preserves
its original start timestamp across app restarts, so appending cannot refresh
its age. These logs omit:

- access/refresh tokens and authorization codes;
- absolute paths, usernames, Drive file names, project notes/comments;
- raw parser payloads and plugin state;
- full sync bodies and HTTP authorization headers.

Issue #14 adds no log-export command and no telemetry or crash-reporting
service. Any future diagnostic export must default to the already-redacted log,
show a preview, and require confirmation. Including a separately selected path
would require an explicit per-export choice; existing redactions are never
reversed. Human activity history is a different data set and must not ingest
debug noise.

## PWA origin controls

- Serve only over HTTPS with HSTS after deployment validation.
- Set CSP, `frame-ancestors`, `Referrer-Policy`, `X-Content-Type-Options`, and a
  restrictive `Permissions-Policy` at the static host.
- Do not place confidential secrets in the bundle; a web OAuth client ID is
  public configuration.
- Service worker caches only expected same-origin versioned assets. It does not
  cache OAuth callbacks/tokens or arbitrary Drive API responses.
- Protect against stale shell/schema combinations with a compatible protocol
  range and explicit update/reload path.

## Security verification plan

- Unit/property tests for path containment, symlinks, query parsing, schema
  limits, redaction, operation idempotency, and conflict handling.
- Parser fuzzing and malformed/corrupt/oversized fixtures with timeout checks.
  (Covered by `crates/flp-parser/tests/fuzz_parse_bytes.rs` plus the
  `FIX-RB-*` byte-derived fixtures and `tests/size_limits.rs`; see the
  parser README. Constructed bytes only; per-case wall-clock bound 10 s.)
- Integration tests prove read-only file handles and unchanged FLP hashes before
  and after scan/parse/open flows.
- Tauri capability snapshot review: every command/permission maps to a user flow.
- UI tests for injection strings in every extracted/user-authored surface.
- OAuth tests for state mismatch, loopback interception, revocation, expiry, and
  missing secure-store credentials.
- Sync tests for replay, corrupt batches, decompression limits, clock skew,
  conflict preservation, and remote deletion.
- Dependency/license/SBOM checks in CI; release artifact signature verification.

## Security review gates

1. Phase 1: capability/CSP baseline, SQLite version, logging/redaction, migration
   backup design, unsigned package/sidecar lifecycle and uninstall preservation.
2. Phase 2: scanner path/symlink threat model and non-destructive hash test.
3. Phase 3: parser sandbox limits, fixture/fuzz corpus, GPL decision.
4. Phase 6/8 (formerly Phase 6/7): OS open actions and media stream/decode review.
5. Phase 12 (formerly Phase 11): OAuth, sync protocol, conflict, encryption, deletion/recovery, and
   penetration review.
6. Phase 13 (formerly Phase 12): PWA headers, service worker/cache, IndexedDB migration, and real
   iPhone authorization/offline tests.

## Vulnerability handling

Use [GitHub private vulnerability reporting](https://github.com/guilhermebmichelin-create/fruitboard/security/advisories/new)
to report a suspected vulnerability to the maintainer. Private reporting was
enabled and verified on 2026-10-09. Do not disclose vulnerability details,
credentials, private paths, raw diagnostics or private FLP/audio files in public
issues. Begin with a description and minimized synthetic reproduction; private
reporting does not make uploading personal projects necessary.

### Supported versions

Fruitboard currently has development builds only: no signed production release
or maintained release branch is published. Current work targets the `main`
development baseline; the [README](README.md#current-status---2026-10-09) pins
the source for its status claims. Historical builds and research artifacts are
not maintained release lines. A supported-release policy and response/release
commitments remain an owner decision before production distribution.

Security fixes receive focused changes, regression evidence and clear user
impact. Once signed releases exist, fixes also require coordinated signed
distribution. Never request private FLPs publicly; provide a local minimization
and reproduction process.

## References

- [Tauri capabilities and security boundaries](https://v2.tauri.app/security/capabilities/)
- [Tauri runtime authority](https://v2.tauri.app/security/runtime-authority/)
- [Electron security comparison reference](https://www.electronjs.org/docs/latest/tutorial/security)
- [Google OAuth installed apps and PKCE](https://developers.google.com/identity/protocols/oauth2/native-app)
- [Google Drive app-data scope](https://developers.google.com/workspace/drive/api/guides/api-specific-auth)
- [SQLite WAL safety notes](https://www.sqlite.org/wal.html)
