# Phase 7 media threat model

Status: **Accepted 2026-12-15 by the owner, with amendments A1–A8 incorporated. Phase 7 entry gate: accepted.**
Date: 2026-12-14; amended 2026-12-15 with mentor amendments A1–A8.
Source boundary: `3f4c502f58c0609e8f677d94488996fbbb130609` plus this document.
Review evidence: [Astra mentor review](astra-mentor-review.md). Amendments A1–A8
are incorporated; owner acceptance was recorded on 2026-12-15.
Documentation only: no application code, schema, capability, dependency, or CI
change is included, and no Phase 7 export or playback implementation exists at
this boundary.

Related sources: [ROADMAP Phase gates and outline](../../../ROADMAP.md#phase-gates),
[SECURITY audio decoding and review gates](../../../SECURITY.md#audio-and-artwork-decoding),
[Astra mentor review](astra-mentor-review.md),
[ADR-005](../../adr/005-google-drive-sync.md),
[ADR-007](../../adr/007-sample-presence-boundary.md),
[ADR-008](../../adr/008-project-relative-sample-candidates.md),
[ARCHITECTURE audio export discovery](../../../ARCHITECTURE.md#audio-export-discovery),
[DATA_MODEL exports and playback](../../../DATA_MODEL.md#exports-and-playback),
[SYNC.md](../../../SYNC.md), and the
[Project Detail open-command contract](../project-detail-design/README.md#safe-open-commands).

## Reading this draft

- `[Existing]` marks a control already present at the source boundary above.
- `[Must add]` marks a control the Phase 7 implementation must supply.
- `[Open]` points to an owner decision in
  [Open questions](#open-questions-for-the-owner).
- Component paths named as "new" do not exist yet; they are the intended
  boundary and must be named precisely in each implementation PR.
- Acceptance of this document authorizes design only. It does not activate
  Phase 7, accept proposed resource numbers as budgets, or replace the native
  authority review and final-head CI required for each implementation PR.

A plain-language summary: Fruitboard will find audio exports near FL Studio
projects, ask the producer to confirm which exports belong to which project,
and play those files inside the desktop app without exposing the file system to
the page. This draft lists what could go wrong, which existing boundary each
risk touches, and what must be built and tested before that work starts.

## 1. Scope and assets

### 1.1 Phase 7 scope

The [Phase 7 outline](../../../ROADMAP.md#later-phase-issue-outlines) is:

1. export enumeration;
2. export matcher;
3. confirmation and manual override;
4. safe local media protocol;
5. player controls and accessibility;
6. unavailable-file recovery.

In scope for this threat model: discovering existing local audio exports inside
authorized project folders, recording suggested and manually confirmed/rejected
associations, streaming one confirmed export locally for desktop playback, and
showing reversible missing/unavailable states. Phase 7 is local-only: no
network, account, upload, telemetry, or sync path is added.

This draft assumes Phase 7 **does not create, render, transcode, move, rename,
copy, or delete audio files**. It enumerates, associates, and plays existing
files read-only. "Export destination" therefore covers both the stored
`export_location` that identifies where an export lives and any user-chosen
folder if a later slice adds export writing or copying. The read-only
assumption and any future write scope are explicitly open to the owner
([OQ-1](#open-questions-for-the-owner), [OQ-2](#open-questions-for-the-owner));
see [T-08](#t-08-unsafe-export-destinations).

FLP sample references grant no audio-read or playback authority. A file
independently discovered within an authorized export scope may become playable
only through the reviewed export-association workflow. Filename matching and
folder proximity are suggestion evidence only. Define how stems and sample-like
candidates are presented or excluded without claiming reliable classification
from names alone.

### 1.2 Assets

| Asset | Where it lives / component | Why it matters |
| --- | --- | --- |
| Original FLP files | Selected local NTFS scan roots; `crates/filesystem-enumeration`, `crates/flp-parser`, `foundation/open_actions.rs` | Irreplaceable; Phase 7 must not read, lock out, mutate, or lose them. Media work must stay out of FLP open/write paths. |
| Local audio exports and stems | Selected roots; new enumeration, `export_location` rows, new media protocol handler | Creative work; may be missing, restored, replaced, or concurrently saved by FL Studio or the user. Must stay byte-identical under Fruitboard operations. |
| Export associations and decisions | Native SQLite: `exported_audio`, `export_association` ([DATA_MODEL](../../../DATA_MODEL.md#exports-and-playback)); future migration | User intent ("this export belongs to this project"); losing or silently changing it is data loss. |
| Playback state and session capability | Renderer player state plus new native host session map | Authorizes playback of one file. If leaked or forged it becomes an arbitrary-read capability. Treated as ephemeral, not a user document. |
| Absolute paths and scan roots | `scan_root` and future `export_location` in local SQLite; native memory and typed scan-root IPC | Private device-local structure and read authority. Existing scan-root management exchanges paths through typed IPC; Phase 7 media commands must introduce no additional path-based authority. Playback media-read permission is a separate explicit grant on an enabled, qualified root, not an automatic consequence of scanner configuration. Paths must not enter logs, diagnostics, sync, or media URLs. |
| Local database and backups | Tauri app-data `storage/`; Rust-owned SQLite | Durable product data; forward migration, backup, and recovery rules apply. |
| Operational logs and diagnostics | `fruitboard.log` in the app log directory; `foundation/logging.rs` | Durable local records; bounded but a common path-leak surface. |
| WebView2 session and Tauri capability surface | `apps/client`, `apps/desktop/src-tauri/capabilities/main.json`, `tauri.conf.json` | A decoder or content-injection bug in the page must not become general filesystem or process access. |
| Availability of the app | Scanner worker, media protocol worker, renderer, and player | A huge, malformed, or surprising file must not freeze the Library, trap the single worker, or cause an unbounded retry loop. |

### 1.3 Current baseline at `3f4c502`

| Area | Current repository state | Phase 7 implication |
| --- | --- | --- |
| Tauri shell and capability | Main window is local-only with an explicit permission list in `capabilities/main.json`; no filesystem, shell, SQL, process, or opener permission. `tests/desktop-boundary.test.mjs` rejects broad permissions and remote CSP destinations. `tauri.conf.json` sets `default-src 'self'`, `base-uri 'none'`, `frame-ancestors 'none'`, `object-src 'none'`, `img-src 'self' data:`, `freezePrototype`, and `withGlobalTauri: false`. No `assetProtocol`, no `media-src`, and no media command exist. | A new media protocol and control commands must be added explicitly with capability/CSP tests; no general path or `file://` authority is available to reuse. |
| Typed IPC and errors | Versioned request/response envelopes, strict decoding, closed error and diagnostic code sets in `foundation/errors.rs`, panic containment, and no renderer diagnostic transport. Existing scan-root commands (`pick_scan_root`, `add_scan_root`, `list_scan_roots`, `set_scan_root_enabled`, and related commands) exchange paths through typed IPC; `ScanRoot.canonicalPath` returns canonical paths to the client. | Existing scan-root management exchanges paths through typed IPC. Phase 7 media commands must introduce no additional path-based authority. Before reading audio content, the native host must establish that an enabled, qualified root has explicit authority for media reads. Existing scanner configuration alone must not silently expand into unrestricted audio-content permission. Document the grant, revocation and existing-root upgrade behavior before implementation. Media commands must accept opaque IDs and fingerprints, return fixed codes, and reject malformed or extended requests before I/O. |
| Safe open actions (#467) | `foundation/open_actions.rs` takes root/location IDs plus displayed size/mtime, resolves stored path natively, revalidates through `fruitboard_flp_parser::authorize_source` held handles, launches a fixed program with one path argument, logs no path, and keeps missing rows. | Reuse the identity/fingerprint and held-handle lessons, but not the long-lived lock behavior; see [T-12](#t-12-playback-locks-or-mutates-creative-files). |
| Scanner, parser, and non-destructive rules | `crates/filesystem-enumeration` is handle-bound metadata traversal with reparse rejection, no content reads, and bounded batches; `crates/scan-execution` publishes only after authoritative completion and cancels on stale fences; `crates/flp-parser` is bounded, read-only, and fails soft per field while structural failures stay typed; missing is reversible and source hashes are tested unchanged. | Audio enumeration should follow the same bounded traversal and authoritative completion rules; no partial run may mark an export missing or mutate a file. |
| Sample-presence boundary (ADR-007/008) | Native authority is rooted in an enabled qualified local NTFS root; renderer supplies no paths; exact-child metadata only; conservative path syntax rejects UNC/device/ADS/dot-parent/controls/placeholders; reports are ephemeral and path-free; no content read, audio decode, or playback method exists. | This is the reference model for export path eligibility and freshness fences, not an existing media opener. Broader export-folder grants would need review. |
| Logging/redaction | Allowlisted JSONL with fixed operation names and codes; `SafeDiagnostic` replaces secrets, paths, and binary payloads; retention is 1 MiB per file, five files, 14 days. `PATH_SIGNAL` currently matches drive paths, UNC, leading slash, `file:///`, and `.flp`, but does not match a bare relative audio path such as `exports/bounce.wav`. | Fixed codes alone are safest for media operations; if future diagnostic context is unavoidable, extend redaction tests for audio paths. See [T-07](#t-07-paths-filenames-and-tokens-in-logs-responses-and-sync). |
| Export/playback data and UI | Only `ARCHITECTURE.md`, `DATA_MODEL.md`, and `SECURITY.md` describe exports/playback. Repository migrations stop at `018_activity_timeline.sql`; no `exported_audio`, `export_location`, `export_association`, matcher, media protocol, or player exists. | Everything in this draft's Phase 7 sections marked `[Must add]` is unimplemented. |
| WebView2 audio | Issue #18 ran `HTMLMediaElement.canPlayType` only; WAV PCM, MP3, and FLAC reported `probably`, plus AAC/Ogg informational. No media file was opened, generated, committed, or played, and seek/device/decode safety was not measured. | This proves only API availability. It is not a decoder-safety or playback qualification. |
| Sync policy | ADR-005 and `SYNC.md` exclude absolute paths, logs, FLPs, and master exports; `DATA_MODEL.md` marks paths device-local and original exports never metadata-synced. No sync code exists. | Phase 7 must keep paths, tokens, and audio local and avoid creating syncable media path fields. |

## 2. Trust boundaries

```mermaid
flowchart LR
    Media[Untrusted audio exports in selected roots] --> Enum[Native export enumeration and optional header probe]
    FLP[Untrusted FLP metadata and filenames] --> Matcher[Export matcher]
    Enum --> Matcher
    Matcher --> DB[(Local SQLite)]
    Enum --> DB
    DB --> Protocol[Native media protocol handler]
    Media --> Files[Filesystem and reparse/cloud states]
    Files --> Enum
    Files --> Protocol
    DB --> Commands[Typed Tauri commands]
    WebView[WebView2 renderer and audio decoder] -->|opaque IDs and fingerprint only| Commands
    Commands --> DB
    Protocol -->|audio bytes, strict MIME, opaque token| WebView
```

| Boundary | Untrusted side | Trusted side / rule |
| --- | --- | --- |
| B1 Filesystem to native enumeration | File names, extension spellings, sizes, timestamps, reparse/offline attributes, hardlink alias relationships, and future bounded header bytes from user folders or FL projects | Native code with an explicit user root grant and, before any audio content read, an explicit media-read grant on an enabled, qualified root. Only qualified local NTFS roots qualify; traversal is handle-bound and no reparse or cloud hydration is followed. Existing scanner configuration alone does not expand into audio-content permission. Saved strings inside an FLP grant zero access, and FLP sample references grant no audio-read or playback authority. |
| B2 Enumeration/matcher to storage | Candidate evidence, matched names, parser-extracted strings, and future media tags | Native Rust is the sole writer. Renderer supplies no paths or scores. Suggestions remain separate from confirmed associations. |
| B3 Native media protocol to WebView2 | Audio file bytes and container headers | WebView2's decoder handles untrusted media. The native protocol handler is the authority for which bytes exist; it accepts only an opaque short-lived session capability, not a path, and returns strict allowlisted audio responses. One reviewed, compatible origin, media-request, CORS and response-policy contract must cover the packaged Windows and development origins; the ephemeral capability has one approved transport to the player and no other. |
| B4 WebView2 renderer to Tauri IPC | DOM state, user input, filenames, tags, error text, and any content-injection payload | The renderer is less trusted than Rust (`SECURITY.md`). Only versioned commands with explicit `main.json` permissions are reachable; no raw filesystem, shell, SQL, process, or opener authority. Existing scan-root management exchanges paths through typed IPC; Phase 7 media commands must introduce no additional path-based authority. Protocol requests do **not** pass the Tauri command permission list, so the protocol handler needs its own authorization and tests. |
| B5 Native host to filesystem | Paths resolved from the database plus concurrent external changes | Root, source ancestor chain, leaf identity, hardlink multiplicity, size/mtime fingerprint, and current authorization are rechecked. Directory traversal escapes, alternate streams, device/UNC paths, reparse points, offline/recall placeholders, ambiguous multi-link ownership, and replacement races fail closed. |
| B6 Logs, diagnostics, and future sync | Log sinks, error envelopes, future sync projections | Allowlisted fixed records only. Paths, export filenames when part of a free-form message, session tokens, raw OS errors, and audio bytes never enter logs, IPC responses, or sync payloads. Define the sole approved transport of the ephemeral playback capability to the player. Its presence in that transport is an explicit exception to the general response exclusion. It must never appear in persisted logs, diagnostic context, error responses, browser history, durable renderer storage, sync projections or unrelated IPC. Distinguish approved display labels from private filesystem locators. Test each permitted and prohibited destination separately. |

The user-selected root is a grant of scope, not a claim that files inside it are
safe. Media bytes, tags, filenames, and FLP-saved strings are all untrusted
input. Protection against another process running as the same user, an
administrator, a compromised OS/WebView2 installation, or direct local database
editing remains outside this model, matching the storage boundary in
[SECURITY.md](../../../SECURITY.md#native-storage-boundary).

## 3. Threats and mitigations (STRIDE-style)

### 3.1 STRIDE summary

| ID | STRIDE | Threat |
| --- | --- | --- |
| [T-01](#t-01-spoofed-export-candidate-or-misleading-association) | Spoofing, Tampering | Spoofed export file or misleading matcher association |
| [T-02](#t-02-crafted-or-malicious-audio-exploits-the-decoder) | Tampering, Elevation | Crafted or malicious audio exploits the decoder |
| [T-03](#t-03-path-traversal-and-reparse-escape) | Elevation, Information disclosure | Path traversal and symlink/reparse escape from project roots |
| [T-04](#t-04-media-protocol-origin-token-and-content-confusion) | Spoofing, Elevation, Information disclosure | Local media protocol origin, token, and content-type confusion |
| [T-05](#t-05-source-change-and-playback-session-forgery) | Tampering, Spoofing | Source swap after scan or during playback; forged or replayed session |
| [T-06](#t-06-resource-exhaustion) | Denial of service | Resource exhaustion from huge, corrupt, or numerous media |
| [T-07](#t-07-paths-filenames-and-tokens-in-logs-responses-and-sync) | Information disclosure | Paths, filenames, and tokens in logs, diagnostics, responses, or sync |
| [T-08](#t-08-unsafe-export-destinations) | Tampering, Elevation | Unsafe export destinations or arbitrary-path read/write |
| [T-09](#t-09-renderer-injection-and-unsafe-player-behavior) | Elevation, Spoofing | Renderer injection or unsafe player behavior from untrusted media text |
| [T-10](#t-10-unavailable-file-recovery-loses-or-misrepresents-state) | Tampering, Repudiation | Unavailable-file recovery loses or misrepresents state |
| [T-11](#t-11-confirmation-and-override-provenance) | Repudiation | Confirmation/override provenance is lost or auto-confirmed |
| [T-12](#t-12-playback-locks-or-mutates-creative-files) | Tampering, Denial of service | Playback locks or mutates creative files |

### T-01 Spoofed export candidate or misleading association

**Component hit:** new export enumeration in the scanner/storage path,
`ExportMatcher` port named in `ARCHITECTURE.md`, `export_association` storage,
parent/child `crates/flp-parser` snapshot fields, and the client suggestion UI.

**Threat:** a planted or renamed file with a `.wav`, `.mp3`, or `.flac` name may
contain HTML, SVG, a playlist, an executable, or truncated audio. A filename
may contain misleading Unicode, bidirectional controls, or separators. A saved
FLP sample/plugin path or title could point outside the root or name a private
file. An extension cannot establish whether an ordinary audio file near a
project is a sample, stem, or finished export, so filename matching or folder
proximity could misclassify it. A high matcher score could be presented as fact
or auto-confirmed, causing the producer to trust or play the wrong file and
persist a wrong association.

**Mitigations:**

- `[Existing]` `ARCHITECTURE.md` stores candidates separately from confirmed
  exports, shows high scores only as "likely", never silently confirms, and
  makes manual association or rejection authoritative. The parser treats
  saved strings and metadata as inert untrusted data. ADR-007/008 saved paths
  grant no filesystem access. The renderer renders text with React escaping and
  `bdi`, and CSP blocks remote assets.
- `[Must add]` Enumerate only ordinary candidate files inside a qualified
  enabled root; derive the matching stem only from validated display metadata,
  never from a saved FLP path used as authority. Keep suggestions, confirmed,
  and rejected states distinct in storage and UI, always require an explicit
  user action to confirm, and never auto-play a newly matched file. Show
  evidence and rule/algorithm version, not a bare score. Sniff content and
  verify the container/extension before a play session is created (see
  [OQ-4](#open-questions-for-the-owner)); do not render media tags as HTML.
  Display filenames and tag strings as bounded text with control/bidi
  handling consistent with existing saved-string display. Hash only during an
  explicit duplicate confirmation, not every scan.
- `[Must add]` FLP sample references grant no audio-read or playback authority.
  A file independently discovered within an authorized export scope may become
  playable only through the reviewed export-association workflow. Filename
  matching and folder proximity are suggestion evidence only. Define how stems
  and sample-like candidates are presented or excluded without claiming
  reliable classification from names alone.
- **Required tests:** extension/content mismatch, duplicate stems,
  sample-like/stem classification remains an explicit unreviewed suggestion,
  FLP sample references produce zero audio reads or playback sessions, planted
  outside-root saved strings producing zero probes, Unicode/bidi/control
  filenames, and an assertion that no scan or refresh auto-confirms or
  auto-plays a suggestion.

### T-02 Crafted or malicious audio exploits the decoder

**Component hit:** WebView2/Chromium audio decoding behind `<audio>` in
`apps/client`; new media protocol responses; the Tauri capability surface in
`capabilities/main.json`; any future native audio decoder or metadata crate.

**Threat:** a malformed WAV, MP3, or FLAC payload could exploit a decoder bug
or cause memory/CPU corruption in the renderer. Because the decoder runs in the
less-trusted webview, a renderer compromise could then attempt every allowed
Tauri command or read rendered DOM state. Serving untrusted bytes with a
permissive MIME type could turn a media URL into HTML/script navigation.

**Mitigations:**

- `[Existing]` `SECURITY.md` sets an initial WAV/MP3/FLAC allowlist after
  content sniffing. Issue #18 proved only `canPlayType` capability signals, not
  safe decoding. `tauri.conf.json` loads local content only with no remote
  scripts and `object-src 'none'`; `withGlobalTauri` is false, prototypes are
  frozen, and capability tests reject filesystem, shell, SQL, process, and
  opener permissions. Native command panics are contained and no diagnostic or
  crash payload is uploaded.
- `[Must add]` Keep the v1 format matrix small (WAV/MP3/FLAC only; AAC/Ogg are
  informational and not enabled without an owner decision). Verify extension
  and container signature before minting a session, and serve only matching
  audio bytes with a strict allowlisted `Content-Type`,
  `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`, and no redirect
  or HTML/JSON/SVG fallback. Prefer WebView2's own patched decoder; do not add a
  native audio decoder or unpinned codec crate without dependency audit and a
  separate design review. If a native metadata probe is added, parse bounded
  headers only. Keep new media commands narrowly permissioned and read-only,
  with a capability snapshot test. Define the supported codec/container
  variants and the enforceable resource guarantees required by A5 and
  [T-06](#t-06-resource-exhaustion) before the implementation is accepted,
  including what Fruitboard cannot enforce in the decoder. Record the WebView2
  update prerequisite and test malformed/truncated containers; treat a decoder
  compromise as a renderer compromise and do not claim a complete media
  sandbox.
- **Required tests:** synthetic malformed/truncated/oversized-header media for
  every supported codec/container variant, explicit unsupported-variant
  outcomes, protocol MIME/header assertions, capability/remote-origin policy
  tests, limit-breach cases, and an installed smoke case where a malformed file
  fails with fixed UI state without crashing the native host. Do not claim
  coverage-guided decoder fuzzing.

### T-03 Path traversal and reparse escape

**Component hit:** new export enumeration/storage; new media protocol resolver;
`foundation/open_actions.rs`; `crates/flp-parser/src/authorized_input.rs`;
`crates/filesystem-enumeration`; `crates/sample-presence`; `storage-sqlite`
root/location records; client request contracts.

**Threat:** a forged or corrupted `export_location`, a crafted filename or
locator, a renderer-supplied path, or a saved FLP reference could open a file
outside the selected root or read a sensitive file. Attacks include `..` and
drive-relative paths, sibling-prefix confusion (`Projects2` versus `Projects`),
UNC/device namespaces, alternate data streams, short-name/trailing-dot
spellings, a symlink/junction at any ancestor or leaf, a directory swap during
open, an offline/recall placeholder causing hydration, an ambiguous hardlink
alias that crosses or obscures in-root ownership, or a manual "link export"
action accepting an arbitrary path. A stale handle surviving a same-name
replacement must not authorize the replacement.

**Mitigations:**

- `[Existing]` Scan-root management accepts paths through typed IPC
  (`pick_scan_root`, `add_scan_root`, `list_scan_roots`,
  `set_scan_root_enabled`, and related commands), canonicalizes and stores
  them, and returns `ScanRoot.canonicalPath` to the client; scan-root overlap
  is rejected and removing a root deletes configuration only
  (`apps/desktop/src-tauri/src/lib.rs`,
  `apps/client/src/platform/contracts.ts`). Existing scan-root management
  exchanges paths through typed IPC. Phase 7 media commands must introduce no
  additional path-based authority. Before reading audio content, the native
  host must establish that an enabled, qualified root has explicit authority
  for media reads. Existing scanner configuration alone must not silently
  expand into unrestricted audio-content permission. Document the grant,
  revocation and existing-root upgrade behavior before implementation.
  Enumeration uses parent-handle-relative traversal, `FILE_OPEN_REPARSE_POINT`,
  directory-junction coverage failure, leaf-reparse exclusion, and
  filesystem-owned case/identity checks ([enumeration README](../../../crates/filesystem-enumeration/README.md)).
  `authorize_source` opens every ancestor and leaf without reparse, rejects
  offline/recall attributes, and checks canonical containment. `open_actions.rs`
  accepts only IDs and fingerprint, never a path. ADR-007/008 define
  conservative path syntax and exact-child checks with no placeholder expansion,
  search, or fallback. Capability tests reject raw filesystem permissions.
- `[Must add]` Store exports like `file_location`: native root ID plus a
  boundary-owned relative locator, never a renderer-provided or absolute-path
  argument. The media protocol handler must map an opaque session token to a
  current database row and authorize it against an enabled qualified local
  NTFS root with held ancestors, reject every ADR-007 forbidden form, require a
  regular local resident file, verify root/source identity and fingerprint, and
  revalidate the parent/name binding before reading. Prefer a dedicated
  read-sharing media authority rather than treating `authorize_source` as a
  generic opener; see [T-12](#t-12-playback-locks-or-mutates-creative-files).
  Fail closed for `drive_virtual`, offline/recall, denied, uncertain, or
  changed states. Manual association may only choose an enumerated in-root
  candidate; any external folder requires a separate explicit native grant and
  review. No directory search or canonicalize-then-reopen pattern is allowed.
  Define the media-read policy for files with multiple hardlinks. Do not treat
  a path, file identity or extension alone as proof of exclusive in-root
  ownership. Until a reviewed policy establishes acceptable behavior, refuse
  ambiguous multi-link candidates for content reads. Include synthetic Windows
  hardlink cases in the authority review.
- **Required tests:** real Windows junction/symlink and replacement races at
  root, ancestor, and leaf; synthetic Windows hardlink cases including aliases
  inside and outside the root and same-identity links with different names;
  outside/sibling/other-root paths; UNC, device, ADS, dot/parent, control/bidi,
  wildcard, and reserved/spelling forms; a recording port proves zero forbidden
  reads; stale database locator fails closed; media-read grant, revocation, and
  existing-root upgrade behave as documented; Drive virtual and offline/recall
  states never read or hydrate.

### T-04 Media protocol origin, token, and content confusion

**Component hit:** new custom protocol registration in
`apps/desktop/src-tauri/src/lib.rs`; `tauri.conf.json` CSP;
`capabilities/main.json`; new player component in `apps/client`;
`tests/desktop-boundary.test.mjs`.

**Threat:** if Fruitboard enables a broad Tauri asset protocol or a custom
scheme that serves arbitrary paths, any content in the webview (or a future
untrusted navigation/data URL) can read local files. Origin confusion can arise
from loose host/prefix checks, wildcard CORS, serving a protocol URL in the app
origin or navigating to it, returning untrusted `Content-Type` so an HTML/SVG
payload renders, token guessing/replay, redirects, or a CSP widened to
`media-src *`/`blob:`/remote HTTP. Protocol requests bypass the Tauri command
permission list, so a handler that trusts its URL is an unreviewed filesystem
API. Note that issue #18 observed the packaged app origin as
`http://tauri.localhost`; dev content uses `http://127.0.0.1:1420`. The
proposed media origin differs from the packaged application origin, so requiring
`Cross-Origin-Resource-Policy: same-origin` can block default cross-origin media
loading; the policy combination must be coherent for both packaged and
development builds.

**Mitigations:**

- `[Existing]` CSP is local-only with `default-src 'self'`, `object-src 'none'`,
  `frame-ancestors 'none'`, `base-uri 'none'`, `connect-src` limited to IPC,
  `img-src 'self' data:`, and no remote URL. No media surface exists: an absent
  `media-src` inherits `default-src`, so the current CSP does not categorically
  prohibit every media load but does not authorize a new protocol either. No
  asset protocol is configured. `SECURITY.md` requires a scoped protocol tied to
  known database asset IDs, never a general `file://` path from UI input. The
  boundary test rejects remote CSP destinations and broad permissions.
- `[Must add]` Implement a dedicated Rust URI-scheme protocol (for example
  `fruitboard-media`) rather than enabling Tauri's path-glob `assetProtocol` or
  exposing `convertFileSrc` with a path. Accept only `GET`/`HEAD`, only the
  exact expected scheme/host parsed (not string-prefix/suffix), and only an
  opaque random per-playback token; keep the token-to-authorized-location map
  native and bind it to one window/session, one export row, and the displayed
  fingerprint. Do not put a path or filename in the URL, and do not put the
  token in the URL path; use the sole approved transport defined under A6 and
  [T-07](#t-07-paths-filenames-and-tokens-in-logs-responses-and-sync). Reject
  encoded separators, NUL/traversal, unknown routes, invalid or unsupported
  `Range` requests, and redirects. Return only fixed status/body text for
  errors and a strict audio `Content-Type` with `nosniff` and `no-store`; the
  CORS and `Cross-Origin-Resource-Policy` headers follow one coherent contract
  rather than assuming `same-origin` works across distinct origins. Add the
  exact protocol origin to `media-src` only (no `*`, `blob:`, `data:`, or
  remote origin), keep the rest of the CSP intact, update the capability/CSP
  policy test deliberately, and never navigate the main window to the protocol.
  Document the handler as part of the Phase 7 media stream/decode review gate.
- `[Must add]` Specify one reviewed, compatible origin, media-request, CORS and
  response-policy contract for packaged Windows and development builds.
  Constrain access to the intended application context and authorized playback
  session. Do not assume that CSP alone authorizes protocol requests. Require
  installed WebView2 evidence demonstrating successful authorized playback and
  rejection of unauthorized contexts before accepting the protocol
  implementation.
- `[Must add]` Define the sole approved transport of the ephemeral playback
  capability to the player. Its presence in that transport is an explicit
  exception to the general response exclusion. It must never appear in persisted
  logs, diagnostic context, error responses, browser history, durable renderer
  storage, sync projections or unrelated IPC. Distinguish approved display
  labels from private filesystem locators. Test each permitted and prohibited
  destination separately.
- `[Must add]` Do not mint a playback capability or attach a media source before
  explicit playback activation, except for a separately authorized bounded
  metadata operation. Define revocation on stop, replacement, navigation, window
  destruction, renderer failure, root changes, expiration and shutdown. Include
  cancellation of outstanding work and clearing of player state. Require
  installed playback evidence when the protocol/player integration exists, with
  scope-appropriate checks for earlier implementation slices and complete
  end-to-end evidence at Phase 7 exit.
- `[Must add]` Document the ordinary browser range policy: support for ordinary
  range requests, partial responses, seeking, and requests without a range must
  be compatible with [HTTP range semantics](https://www.rfc-editor.org/rfc/rfc9110.html#section-14).
  Reject invalid, overflowing, or multi-range requests with a fixed response.
- **Required tests:** host/method/path/header rejection, token randomness and
  expiry, token-transport permitted/prohibited destinations tested separately,
  no wildcard CORS, reviewed CORS/CORP policy compatibility for packaged and
  development origins, strict MIME/headers, ordinary range/partial-response/
  seek/no-range behavior and invalid-range rejection, CSP snapshot with only the
  exact media origin added, navigation to the protocol blocked, no capability or
  source attached before explicit activation, revocation/cancellation/player
  clearing for every lifecycle event, and installed WebView2 evidence proving
  successful authorized playback and rejection of unauthorized contexts.

### T-05 Source change and playback session forgery

**Component hit:** new media protocol session map; `export_location` and
`export_association` rows; existing held-handle/freshness helpers in
`foundation/open_actions.rs`, `crates/analysis-execution`, and
`crates/sample-presence`; client player state.

**Threat:** the file may be replaced, rewritten, made a link, or removed
between scan, confirmation, and playback, or between range reads. A renderer
could alter a token or reuse a stale token from another project/window, or
continue displaying a player after a root is disabled/removed or a file is
missing. An old handle that survives replacement must not keep authority for a
new name, and a late native response must not overwrite newer UI state. A
replacement can reuse the same path with a different file identity, and a
same-identity in-place edit may be undetectable between bounded checks.

**Mitigations:**

- `[Existing]` `open_actions.rs` checks displayed size/mtime against stored
  data and revalidates through held handles before launching. Analysis execution
  hashes before/after and rejects stale source/root/session/lease fences.
  Sample presence captures root/source/revision/session authority and discards
  results on any change; reports are ephemeral. Scanner publication only
  accepts authoritative completion. React panels key state by source
  fingerprint and discard disposed responses. ADR-007 already states that this
  is bounded freshness checking, not a globally atomic snapshot, and Windows may
  delay modification-time updates until writing handles close.
- `[Must add]` Playback provides bounded freshness checks and does not guarantee
  an immutable filesystem snapshot. Detected changes revoke playback and
  require fresh authorization. Preserve the historical association and manual
  decision, but require explicit user re-confirmation before playing a
  replacement with a different file identity. Document the residual risk of
  undetectable in-place changes and the treatment of already-buffered audio.
- `[Must add]` Bind each playback session to the current host session, window,
  root/location/export identity, displayed fingerprint, and revocation
  generation. Re-resolve and revalidate authority at session creation and at
  bounded checkpoints during streaming/resumed seeks; reject changed identity,
  namespace binding, or fingerprint rather than serving unreviewed bytes. Never
  retain a deny-write lock for the playback duration; use read sharing and stop
  with a fixed changed/unavailable state if the file changes. Clear audio and
  revoke tokens on stop, replacement, navigation, window destruction, renderer
  failure, root changes, expiration, missing state, timeout, and shutdown;
  cancel outstanding work, clear player state, and fence late
  chunks/responses in the client. Keep playback state ephemeral and never store
  a token or path in the database, logs, or renderer storage unless
  [OQ-8](#open-questions-for-the-owner) approves a bounded ID/position form.
  The ephemeral capability appears only in its sole approved transport under A6
  and [T-07](#t-07-paths-filenames-and-tokens-in-logs-responses-and-sync).
- **Required tests:** replace/rename/make-reparse before and during playback,
  same-path replacement with different identity requires explicit
  re-confirmation while preserving historical association, detected change
  revokes playback and requires fresh authorization, residual in-place-change
  and already-buffered-audio behavior is documented and exercised, stale token
  after root disable/removal/session change, cross-window replay, late response
  after navigation, cancellation/player clearing for every lifecycle event, and
  unchanged source hashes before/after.

### T-06 Resource exhaustion

**Component hit:** new export enumeration and any header/metadata probe; new
media protocol worker; WebView2 decoder; player UI; existing bounded patterns
in `crates/filesystem-enumeration`, `crates/scan-execution`,
`crates/analysis-execution`, and `crates/sample-presence`.

**Threat:** a huge audio file, sparse file, corrupt container with a claimed
huge duration/sample count/chunk list, deep tag metadata, or an endless frame
loop can consume memory, CPU, handles, or UI responsiveness. Many candidate
files near a project or repeated scan/matcher passes can delay scanning or
grow queues. A protocol handler reading synchronously can block the UI thread;
rapid play/seek/pause can create unbounded workers or open handles; full-file
hashing or preloading a large master can duplicate gigabytes of memory or disk.
A failed playback retry loop can hammer a corrupt file indefinitely.

**Mitigations:**

- `[Existing]` Enumeration and scanning have bounded batches, path/depth/count
  limits, cooperative cancellation, and no content read. The parser caps files
  at 64 MiB and bounds events/counts. Analysis uses one worker, a bounded queue,
  leases, and capped attempts. Sample presence uses one global worker with no
  queue, fixed operation/handle/deadline limits, and retires blocked work.
  Library/list reads are paginated. File sizes/hashes are never trusted as
  metadata proof.
- `[Must add]` Keep enumeration metadata-only (no audio body reads) and bound
  candidates, search depth, response pages, and evidence strings. Any optional
  header probe reads a small fixed prefix only, never allocates from claimed
  counts/lengths, and caps chunks/blocks/frame/tag handling. Stream playback with
  bounded single-range responses (no whole-file preload, no JS `arrayBuffer`/blob
  copy, no automatic full hash except explicit duplicate confirmation). Use an
  off-main-thread native stream worker/gate with bounded concurrency and no
  unbounded queue, and stop/cancel on player teardown or deadline. Reject
  invalid/multi-range requests and clamped/overflowing lengths. Map media decode
  errors to a fixed failed state without automatic retry loops or repeated
  fetches. Proposed starting principles are listed below for owner acceptance or
  amendment; they are not accepted performance budgets.
- `[Must add]` Before the relevant implementation is accepted, specify
  enforceable numeric limits for candidate counts, traversal, metadata
  inspection, supported file size, duration, audio characteristics, response
  bytes, aggregate in-flight memory, outstanding requests, session lifetime and
  worker deadlines. Define the outcome when each limit is reached. Distinguish
  native-enforced limits from decoder behavior that Fruitboard cannot directly
  enforce. Record measurement evidence separately from product acceptance
  budgets.
- `[Must add]` Also require a documented policy for ordinary browser range
  requests, partial responses, seeking and requests without a range. The chosen
  behavior must be compatible with [HTTP range semantics](https://www.rfc-editor.org/rfc/rfc9110.html#section-14).

| Boundary | Proposed Phase 7 stop (owner to confirm) |
| --- | --- |
| Enumeration | Metadata only; numeric traversal/candidate count/path depth limits required before acceptance; oversized or unsupported candidate excluded with fixed reason, not read. |
| Header probe (if needed) | Fixed-prefix metadata inspection with numeric byte/frame/tag limits; no allocation from declared lengths; explicit unsupported/indeterminate outcomes for truncated/inconsistent headers. |
| Playback session | One active stream per window; global bound proposed as one initially (mentor recommendation, owner to confirm); bounded single-range response; ordinary range/partial-response/seek/no-range policy documented; numeric response-byte, aggregate in-flight memory, outstanding-request, session-lifetime and worker-deadline limits required; no whole-file preload; no unbounded worker queue. |
| Size / duration | Unresolved: avoid arbitrary ceilings today because legitimate high-resolution WAV masters can be large; propose limits from representative synthetic files and measured memory consumption before acceptance, while satisfying `SECURITY.md` limits. Streaming must not imply whole-file memory. |
| Retries | Media errors stop; no automatic loop. A user retry starts a fresh authorized session after revalidation. |

- **Required tests:** huge sparse/oversized file without content load,
  header lengths/counts that overflow or contradict file size, zero-length and
  truncated files, ordinary range/partial-response/seek/no-range requests and
  invalid range overflow/multi-range rejection, demo of each numeric limit and
  its fixed outcome, rapid play/seek/stop and blocked-worker retirement, many
  candidates, and a check that the main UI remains responsive. Measurement
  evidence is recorded separately from product acceptance budgets; native
  limits remain unaccepted until measured.

### T-07 Paths, filenames, and tokens in logs, responses, and sync

**Component hit:** `apps/desktop/src-tauri/src/foundation/logging.rs`
(`SafeDiagnostic`, `PATH_SIGNAL`, JSONL records), `foundation/errors.rs`,
new media commands and protocol error paths, client error display, local
database rows, and future sync projection (`SYNC.md`, ADR-005).

**Threat:** a media error could include an absolute path, private folder or
filename, raw OS error string, URL query, session token, or media metadata in
`fruitboard.log` or a renderer response. `SafeDiagnostic` currently redacts
whole values containing drive-letter/UNC/leading-slash/`file:///` paths,
control/binary data, and `.flp`, but `PATH_SIGNAL` does **not** match a bare
relative audio path such as `exports/bounce.wav` or a filename with `.wav`; a
future diagnostic using that existing type could retain private text. Putting a
path or filename in the media URL would leak it into DOM/devtools/network
state; copying export paths into a future sync payload or mobile preview would
violate ADR-005/SYNC exclusions. Raw `Debug` output of a path/token-bearing type
is another leak path.

**Mitigations:**

- `[Existing]` Logs use allowlisted JSONL fields (no request/response/path/
  payload field), fixed diagnostic codes, bounded 512-character diagnostics,
  whole-value path/secret redaction, fixed panic text, and 1 MiB/five-file/14-day
  retention. Renderer receives a closed error vocabulary; open actions return
  only an action label and fixed codes (tests assert no path/filename);
  sample-presence reports contain no paths. `SYNC.md` and ADR-005 mark absolute
  paths and master exports device-local/never metadata-synced. No diagnostic
  export, telemetry, or crash reporting exists.
- `[Must add]` Media commands and protocol operations log fixed operation and
  diagnostic codes only; never pass paths, filenames, tokens, raw OS errors, URL
  queries, range headers, or media tag text to diagnostics. Do not derive
  `Debug`/`Serialize` for types carrying paths or session tokens (follow
  `AuthorizedSource`/`CapturedInput` practice). Phase 7 must define the sole
  approved transport of the ephemeral playback capability before
  implementation; this draft proposes the media request URL's opaque query
  component, never the URL path and never a command envelope, as that sole
  transport. Define the sole approved transport of the ephemeral playback
  capability to the player. Its presence in that transport is an explicit
  exception to the general response exclusion. It must never appear in persisted
  logs, diagnostic context, error responses, browser history, durable renderer
  storage, sync projections or unrelated IPC. Distinguish approved display
  labels from private filesystem locators. Test each permitted and prohibited
  destination separately. Return fixed protocol error bodies and `no-store`
  headers; show only bounded display names or relative labels explicitly
  intended for the UI, never private filesystem locators. Extend
  `SafeDiagnostic`/`PATH_SIGNAL` tests for media extensions and relative audio
  paths as defense in depth, even if media operations avoid free-form context.
  Keep export paths and decisions device-local: Phase 11 may sync only
  confirmed/rejected decision projections if later approved, never paths,
  tokens, audio, or original masters. Playback privacy in the UI extends to
  unexpected audible playback, restoring playback after restart (excluded by
  ephemeral playback under OQ-8), and avoiding private filename exposure through
  operating-system media features if those features are introduced.
- **Required tests:** sentinel absolute path, relative audio path, filename,
  and token tested separately against each permitted and prohibited
  destination: the sole approved transport (positive case), persisted
  `fruitboard.log`, diagnostic context, error responses/UI, browser history,
  durable renderer storage, unrelated command envelopes/IPC, protocol
  headers/body, and future sync test vectors; token absent from URL path;
  redaction regression for a relative `.wav` diagnostic; playback privacy UI
  checks for no unexpected audible playback and no restart restoration; privacy
  gate confirms no personal audio committed.

### T-08 Unsafe export destinations

**Component hit:** `DATA_MODEL.md` `export_location`/`export_association`; new
association/confirmation commands and UI; new enumeration; native scan-root
configuration boundary in `apps/desktop/src-tauri/src/lib.rs`; read-only
precedent in `foundation/open_actions.rs`; `storage-sqlite` file-safety rules.

**Threat:** if an export location or "destination" is accepted from the
renderer, a crafted request, or a persisted stale row, the app could read or
write outside the authorized root. A user-chosen output folder could be a
junction/symlink, UNC/device path, the app database/log directory, a synced
folder, or an existing master; a write/copy or "cleanup" could overwrite,
truncate, move, or delete irreplaceable audio. Removing a root or association,
or a missing-file recovery action, could incorrectly delete source audio. If
Phase 7 never writes audio, the remaining risk is that the read-only
`export_location` path itself is trusted too broadly, that existing scanner
configuration silently expands into audio-content permission, or that a later
write path is reused without review. Root configuration, media-read content
grants, and export-association eligibility are distinct authorities.

**Mitigations:**

- `[Existing]` Scan-root management exchanges paths through typed IPC
  (`pick_scan_root`, `add_scan_root`, `list_scan_roots`,
  `set_scan_root_enabled`), canonicalizes/validates roots, rejects duplicates
  and overlaps, and root removal deletes configuration only. Open actions are
  read-only and a missing file keeps its database row. Scanner/parser tests
  hash sources before and after. Storage refuses existing symlinks, reparse
  points, parent traversal, and UNC/device paths for its own writes. Renderer
  has no dialog, filesystem, or opener permission. ADR-005/SYNC exclude original
  exports from sync; `SECURITY.md` says no rename/move API exists before a
  separate reviewed phase.
- `[Must add]` Existing scan-root management exchanges paths through typed IPC.
  Phase 7 media commands must introduce no additional path-based authority.
  Before reading audio content, the native host must establish that an enabled,
  qualified root has explicit authority for media reads. Existing scanner
  configuration alone must not silently expand into unrestricted audio-content
  permission. Document the grant, revocation and existing-root upgrade behavior
  before implementation.
- `[Must add]` Phase 7 stays read-only: no create/rename/move/copy/delete/
  transcode command for audio. Store only a root-scoped relative locator and
  presence fields in `export_location`; manual association selects only an
  enumerated in-root candidate. FLP sample references grant no audio-read or
  playback authority. A file independently discovered within an authorized
  export scope may become playable only through the reviewed
  export-association workflow. Filename matching and folder proximity are
  suggestion evidence only. Define how stems and sample-like candidates are
  presented or excluded without claiming reliable classification from names
  alone. Any external export folder requires a separate explicit native-picker
  grant and ADR/design review. Removing an association deletes only the
  association row, never the audio file; root removal never deletes exports;
  missing recovery never deletes or moves files. If the owner later adds
  writing/exporting to a destination ([OQ-1/OQ-2](#open-questions-for-the-owner)),
  that work is not covered by this acceptance and needs a separate amendment
  and review: native destination picker/grant, confirmed destination shown
  before write, no overwrite or explicit collision handling, atomic temporary
  file in the destination with same-volume rename, reparse/UNC/device rejection,
  app-data/log/database protection, bounded output, and failure cleanup that
  preserves existing files.
- **Required tests:** no write commands in capability snapshot; scanner root
  configuration without media-read grant cannot read audio content; explicit
  grant/revocation/existing-root upgrade tests; sentinel audio bytes/hashes
  unchanged after scan/confirm/play/remove; FLP sample references and
  unclassified stem/sample-like candidates cannot start playback without the
  reviewed association workflow; rejection of traversal/symlink/UNC/device/
  protected destinations; missing/removal leaves files and rows per contract;
  if write scope is later approved, dedicated overwrite/reparse/atomic-failure
  tests.

### T-09 Renderer injection and unsafe player behavior

**Component hit:** new project-detail/Library player and suggestion UI in
`apps/client`; shared error/announcement rendering; CSP and Tauri capability
surface.

**Threat:** untrusted filenames, media tag text, matcher evidence, or error text
could attempt HTML/script injection or visually spoof a control, leading to an
allowed IPC action or misleading the producer about which file is playing or
associated. Autoplay/preload could start media decoding or network-like fetches
without a user gesture; keyboard/focus misuse could trigger unintended
confirmation. A link or media source built from file metadata could navigate or
load an unintended target.

**Mitigations:**

- `[Existing]` React text escaping, no `dangerouslySetInnerHTML` in the client,
  `bdi`/escaped control-character handling for saved text, local-only CSP with
  no `unsafe-eval`/remote scripts, frozen prototypes, fixed error boundary copy,
  and explicit capability allowlist tests. Board/Project Detail interactions
  already define focus restoration, announcements, and narrow/large-text states.
- `[Must add]` Render every filename, tag, evidence string, and error as text;
  never construct HTML or URLs from media metadata. `preload="none"` is only a
  browser hint and cannot be the no-preload guarantee. Do not mint a playback
  capability or attach a media source before explicit playback activation,
  except for a separately authorized bounded metadata operation. Define
  revocation on stop, replacement, navigation, window destruction, renderer
  failure, root changes, expiration and shutdown. Include cancellation of
  outstanding work and clearing of player state. Require installed playback
  evidence when the protocol/player integration exists, with scope-appropriate
  checks for earlier implementation slices and complete end-to-end evidence at
  Phase 7 exit. Display which export and project/file the player targets before
  playing. Add only specific permission TOML entries and retain boundary tests
  rejecting broad defaults; player controls require accessible names, states,
  focus order, and keyboard operation, with no auto-confirm on focus. Keep tags
  and cover art out of Phase 7 unless separately reviewed (artwork is a later
  concern), and avoid unexpected audible playback or exposing private filenames
  through OS media features if those are ever introduced.
- **Required tests:** injection strings in filenames/tags/evidence/errors,
  autoplay absent, no capability minted or source attached before explicit
  gesture (not merely `preload="none"`), stale source cleanup and cancellation
  on every lifecycle event, keyboard and accessible-name checks, and updated
  capability policy tests; installed playback evidence scoped to each slice and
  complete end-to-end evidence at Phase 7 exit.

### T-10 Unavailable-file recovery loses or misrepresents state

**Component hit:** new export presence/location storage and migration;
`crates/reconciliation`; `crates/scan-execution`; media protocol error states;
player UI; existing open-action missing-state handling.

**Threat:** a partial, denied, offline, or cancelled scan could mark an export
missing; missing/playback-failure handling could delete an association or
export row; a rename/restore could create a duplicate or silently bind a
different file at the same path; disabling/removing a root could erase export
relationships; an "unavailable-file recovery" action could search outside the
root or open an arbitrary replacement path. The producer then loses confirmed
work or plays a different file believing it is the original.

**Mitigations:**

- `[Existing]` The scanner publishes only authoritative completed runs;
  denied/offline/partial/cancelled runs leave committed rows untouched;
  missing is reversible, not deletion. Root removal deletes configuration only.
  Open actions keep missing rows and return fixed `not_found`. Parser failures
  preserve the last good snapshot. Storage has forward migrations,
  backup/recovery rules, and source-preservation tests.
- `[Must add]` Model export presence like `file_location` (present/missing/
  offline/permission_denied) and mark missing only from a completed
  authoritative scan of an enabled available root. Never delete
  `exported_audio`, `export_association`, or a manual decision on missing,
  playback failure, root disable/removal, or restart. Stop playback with fixed
  unavailable/changed copy; recovery re-observes/relinks only through an
  authorized scan or explicit user grant inside a qualified root, never a
  filesystem search. Preserve the historical association and detached history,
  including manual decisions, when a file disappears or is replaced. Show
  changed identity/fingerprint before replay, and require explicit user
  re-confirmation before playing a replacement with a different file identity
  while keeping the old association history intact. Document the residual risk
  of undetectable in-place changes and the treatment of already-buffered audio.
  Include the migration backup/upgrade test and preserve source hashes.
- **Required tests:** partial/offline/denied/cancelled runs cannot mark missing;
  missing then restored; root disable/remove; same-path replacement preserves
  historical association but requires explicit re-confirmation before playback
  when identity differs; detached history remains visible; restart persistence
  does not restore playback; no filesystem search or deletion; UI labels match
  state.

### T-11 Confirmation and override provenance

**Component hit:** `DATA_MODEL.md` `export_association` state, score,
algorithm version, evidence, and manual override timestamp; new storage
repository/commands; matcher; client suggestion UI; future sync decision
projection.

**Threat:** a suggested association could become indistinguishable from a
manual confirmation; a rescan could overwrite a rejection and nag again; the
score/rule version/evidence behind a suggestion could disappear, making a wrong
association hard to review; a future sync implementation could send raw
evidence or paths instead of only confirmed/rejected decisions.

**Mitigations:**

- `[Existing]` `DATA_MODEL.md` already separates `suggested`, `confirmed`, and
  `rejected` states, stores score/algorithm version/evidence/manual override
  timestamp, and makes manual override authoritative; rejection memory is an
  established pattern for version suggestions. Rust is the sole SQLite writer
  and mutations use short transactions; `SYNC.md` says confirmed/rejected
  decisions, not every candidate, are the future syncable unit.
- `[Must add]` Persist manual state with timestamp and deterministic replay in
  one transaction; recomputation updates suggestions without overwriting
  manual confirmed/rejected rows; show suggestion state as "likely" with
  evidence and rule version; never auto-confirm. Keep future sync projection
  limited to decision identity/state metadata and exclude paths, audio,
  tokens, and raw evidence unless separately approved in Phase 11.
- **Required tests:** confirm/reject idempotency and persistence across
  rescans/restart; algorithm-version change behavior; migration backup/recovery;
  path-free decision payload.

### T-12 Playback locks or mutates creative files

**Component hit:** new media protocol stream; reuse of
`crates/flp-parser/src/authorized_input.rs` / `authorize_source`; compare
`foundation/open_actions.rs`; storage/scan cleanup paths.

**Threat:** `authorize_source` opens source and ancestor handles with
`FILE_SHARE_READ`, so while held it interferes with the opened objects and
replacement operations (writes, deletes, renames, and overwrites) for those
handles. Reusing it unchanged for a long playback session would block FL Studio
or the producer from overwriting, re-exporting, or replacing the file for the
whole song, an accidental availability/data-workflow failure. A media path that
writes temp files into a project root, truncates on error, or "cleans up"
missing files would directly damage creative work.

**Mitigations:**

- `[Existing]` Parser and open actions hold deny-write handles only for the
  bounded parse/validation window and drop them before launching FL Studio.
  No rename/move/delete audio API exists. Source-hash tests and missing-state
  rules establish non-destructive behavior.
- `[Must add]` Use a dedicated read-sharing media authority for streaming:
  open read-only handles that permit normal concurrent use/replacement, drop
  them promptly, and stop/revalidate on change per [T-05](#t-05-source-change-and-playback-session-forgery).
  Never create temp copies or caches inside scanned roots; never rename,
  truncate, delete, or rewrite an export on error/missing/cleanup. Retain the
  concurrent-use requirement and record its freshness tradeoff: playback
  provides bounded freshness checks, cannot guarantee an immutable snapshot,
  may not detect every in-place change, and must define treatment of
  already-buffered audio. Record the concurrent-save tradeoff as
  [OQ-5](#open-questions-for-the-owner).
- **Required tests:** an external write/overwrite/replacement during playback
  is not blocked by Fruitboard's handle; player stops/reports changed state on
  detected change and requires fresh authorization; bounded-freshness residual
  risk and buffered-audio behavior are documented; stop/cancel releases handles;
  sentinel hashes remain unchanged after all flows.

## 4. Repository contradictions and tensions

These are stated explicitly because they affect what a mitigation can assume:

1. **"No audio body read during enumeration" versus "content sniffing".**
   `ARCHITECTURE.md#audio-export-discovery` says enumeration records candidates
   without reading audio bodies, while `SECURITY.md` says formats are accepted
   after content sniffing. These reconcile only if sniffing happens during an
   explicit confirm/play step (or a separately authorized bounded probe), not
   during filesystem enumeration. [OQ-4](#open-questions-for-the-owner) records
   the decision.
2. **`authorize_source` is not a long-lived media opener.** Its Windows handles
   use `FILE_SHARE_READ` and deny writes/deletes while held, which is correct for
   bounded parsing and open-action validation but interferes with the opened
   objects and replacement operations during playback and conflicts with the
   non-destructive/ordinary-concurrent-use principles in ADR-007 and the
   creative-file rules. The draft's earlier wording slightly overstated effects
   on unrelated neighboring files; the primary concern is interference with the
   opened objects and replacement operations. A read-sharing media authority is
   required; reusing the parser helper unchanged would be a regression.
3. **The current capability/CSP baseline has no dedicated media surface.**
   `tauri.conf.json` has no `assetProtocol` or `media-src`, and
   `tests/desktop-boundary.test.mjs` rejects every `http(s)://` CSP destination
   except `http://ipc.localhost`. An absent `media-src` inherits `default-src`,
   so the current CSP does not categorically prohibit every media load.
   Adding a custom protocol origin (for example
   `http://fruitboard-media.localhost`) requires a deliberate, reviewed test and
   CSP update. The proposed media origin differs from the packaged
   `http://tauri.localhost` application origin and the development
   `http://127.0.0.1:1420` origin, so `Cross-Origin-Resource-Policy: same-origin`
   would block default cross-origin media loading; A2 requires one coherent
   origin/media-request/CORS/response-policy contract rather than assuming CSP
   alone authorizes protocol requests. Tauri's generic asset protocol is
   path-glob scoped rather than database-ID-aware, so it should not be the
   chosen mechanism without review.
4. **Existing path redaction is not complete for media names.** `logging.rs`
   `PATH_SIGNAL` matches `.flp` and absolute-looking paths but not relative
   paths ending in `.wav`, `.mp3`, or `.flac`. Relying on free-form
   diagnostics would leak names; fixed codes plus redaction tests are required.
5. **No contradiction found with sync exclusions.** ADR-005, `SYNC.md`, and
   `DATA_MODEL.md` already keep absolute paths and original audio exports
   device-local/unsynced, matching this draft. Keeping confirmed/rejected
   decisions as the only future syncable projection is consistent with
   `SYNC.md`'s suggestion-table rule.
6. **Phase 7 has not started.** Repository migrations end at 018 at the pinned
   source boundary and no export or media code exists, so this draft claims no
   implemented Phase 7 control; every `[Existing]` item refers only to the
   grounded baseline above.
7. **Existing scan-root IPC already carries paths and is not media-content
   authority.** `add_scan_root` accepts a path through typed IPC and
   canonicalizes it, `ScanRoot.canonicalPath` returns canonical paths to the
   renderer, and `pick_scan_root` is not the sole way a root enters the system
   (`apps/desktop/src-tauri/src/lib.rs`,
   `apps/client/src/platform/contracts.ts`). The draft therefore cannot claim
   absolute paths never cross IPC or that roots enter exclusively through the
   native picker. Existing scan-root management exchanges paths through typed
   IPC; Phase 7 media commands must introduce no additional path-based
   authority. Existing scanner configuration alone must not silently expand into
   unrestricted audio-content permission; an enabled, qualified root needs an
   explicit media-read grant with documented revocation and existing-root
   upgrade behavior before audio content is read.

## 5. Out of scope

- Creating, rendering, bouncing, transcoding, mastering, or editing audio
  inside Fruitboard; any write/copy/rename/move/delete of audio exports or
  destination-folder writing (unless the owner explicitly expands scope and
  accepts a separate write review; see T-08).
- Reading or playing FLP sample files as exports; loading VST/plugin state,
  scripts, or embedded project data; changing parser fail-soft rules. FLP
  sample references grant no audio-read or playback authority. A file
  independently discovered within an authorized export scope may become playable
  only through the reviewed export-association workflow. Filename matching and
  folder proximity are suggestion evidence only. Define how stems and
  sample-like candidates are presented or excluded without claiming reliable
  classification from names alone.
- Network streaming, remote URLs, cloud/Drive hydration, and any audio upload
  or sync of masters/previews. Phase 11 sync implementation and Phase 12 PWA
  audio are separate; only their existing privacy constraints are referenced.
- Artwork/cover extraction or rendering, waveform analysis, loudness/spectral
  analysis, playlists/queues across releases, and mobile preview derivatives.
- Opening audio in an external player or revealing exports in Explorer unless
  separately scoped through the #467 open-action pattern (fixed program,
  single validated path, no shell).
- Protecting against hostile processes running as the same user, administrators,
  compromised OS/WebView2, malicious cloud providers, or direct local database
  tampering; these inherit the storage/security boundary exclusions.
- Claiming a complete decoder sandbox, codec fuzzing qualification, or
  performance budgets. Proposed limits in T-06 are stops for review, not
  accepted targets or measured results; enforceable numeric limits and
  measurement evidence are required by A5 before the relevant implementation is
  accepted.
- Release signing, installer/update behavior, macOS/Linux portability, and
  Phase 8+ features.

## Open questions for the owner

1. **[OQ-1] Read-only Phase 7?** Does Phase 7 only enumerate, associate, and
   stream existing local audio, or does it also write/copy/export audio to a
   destination? Recommended: keep Phase 7 read-only; any write feature returns
   to design review and T-08 amendment first.
2. **[OQ-2] Where may exports live?** Only inside selected, enabled, qualified
   local NTFS scan roots, or also in a separately granted export folder?
   Recommended: selected roots only, with explicit media-read authority
   (A1); an external folder needs an explicit native-picker grant and updated
   ADR/review.
3. **[OQ-3] Formats and size/codec limits.** Confirm WAV PCM/MP3/FLAC only for
   v1 (excluding AAC/Ogg even though WebView2 advertises them), the exact
   codec/container variants, and whether a maximum export size/duration is
   shown or rejected versus streamed. Recommended provisionally: WAV PCM, MP3
   and FLAC; exact variants and numerical limits require a reviewed matrix and
   measured evidence under A5 before acceptance. Keep bounded streaming with
   clear unsupported/too-large states.
4. **[OQ-4] When does content sniffing/duration metadata happen?** Confirm
   enumeration reads no audio body, and sniffing/bounded header inspection
   happens only at explicit confirm/play or through a separately reviewed
   probe. Should duration/sample-rate/channel extraction be implemented in
   Phase 7, deferred, or obtained after playback starts?
5. **[OQ-5] Playback sharing behavior.** Confirm the media stream should allow
   ordinary concurrent writes/replacement and stop/recover if the file changes,
   rather than holding deny-write handles for the duration. Recommended: allow
   concurrent use and show changed/unavailable state; stop on detected change,
   disclose bounded-freshness limitations, and define buffered-audio treatment
   per A3.
6. **[OQ-6] Drive virtual and mapped roots.** Confirm Phase 7 uses the same
   qualified local-NTFS source authority as analysis and rejects experimental
   `drive_virtual`/offline/recall roots. Mirrored Drive folders on local NTFS
   remain ordinary local paths.
7. **[OQ-7] Protocol design and CSP change.** Approve a dedicated Rust custom
   protocol with opaque per-session tokens and the exact-origin `media-src` +
   boundary-test update, instead of enabling Tauri's generic asset protocol;
   decide whether this needs a small ADR or accepted design review. Recommended:
   dedicated Rust protocol with a short ADR; require one reviewed compatible
   origin, media-request, CORS and response-policy contract for packaged and
   development builds plus installed WebView2 authorized/unauthorized playback
   evidence (A2) before protocol implementation acceptance.
8. **[OQ-8] Playback state persistence.** Should playback state/token be
   ephemeral only (recommended), or should last export/position persist? If
   persisted, limit it to opaque IDs and position, never paths/tokens.
9. **[OQ-9] Changed file at the same path.** If a confirmed export is replaced
   at the same path, keep the confirmed association and show changed/recheck
   state, or require re-confirmation before playing? **Recommended (revised per
   Astra's mentor review, which disagrees with the draft's earlier weaker
   recommendation): REQUIRE explicit user re-confirmation before playing a
   replacement with a different file identity.** Preserve the historical
   association, manual decision, and detached history, display changed state,
   and require fresh authorization after any detected change; never silently
   treat replacement bytes as the confirmed export.
10. **[OQ-10] External actions.** Should Phase 7 include "open folder" or "open
    in external player" for exports? Recommended: no in this phase; if added,
    reuse #467 fixed-program rules and update this threat model.
11. **[OQ-11] Inherited trust assumption.** Confirm the owner accepts that
    same-user malicious processes, admin access, compromised OS/WebView2, and
    direct database edits are out of scope as in `SECURITY.md`.
12. **[OQ-12] Proposed stops.** Accept or amend the T-06 proposed limits,
    including file-size/duration policy and stream concurrency, before they
    are described as requirements. They are not performance budgets.
    Recommended: accept principles only; do not approve the complete limits
    section yet. Require A5 enforceable numeric limits (including candidate
    counts, traversal, metadata inspection, supported file size, duration,
    audio characteristics, response bytes, aggregate in-flight memory,
    outstanding requests, session lifetime and worker deadlines), defined
    outcomes, and measured implementation evidence before acceptance. The
    mentor recommends one global stream initially given the single-window
    application.

## 7. Acceptance and validation

### Accepted owner decision (ACCEPTED 2026-12-15 by the owner, with amendments A1–A8 incorporated)

This is Astra's recommended decision text from the
[mentor review](astra-mentor-review.md), accepted by the owner on 2026-12-15
with amendments A1–A8 incorporated.

> Accept the Phase 7 media threat model with amendments A1–A8. Phase 7 covers read-only discovery, explicit association and local playback of authorized WAV PCM, MP3 and FLAC exports. Playback state is ephemeral. Replaced files require renewed confirmation. External actions and audio writing remain excluded. Numeric resource limits and protocol compatibility require documented validation before the corresponding implementation is accepted.

**Current gate status — ACCEPTED 2026-12-15 by the owner, with amendments A1–A8 incorporated.**

To accept or amend this draft, the owner records the accepted text and answers
or delegates the open questions in the review issue/PR. After acceptance,
Phase 7 implementation issues must cite this document, update `SECURITY.md`
media controls and `DATA_MODEL.md` schema notes with delivered behavior, and
record its implementation evidence under `docs/review/` like the Phase 2/3
security boundaries. Every implementation PR needs a native authority review
and tests comparable to the
[sample-presence authority review](../sample-presence-278/authority-review.md),
final-head required CI, capability/CSP policy tests, and install-level playback
and malformed/unavailable checks. The native authority review must include
explicit media-read grant/revocation/upgrade behavior (A1), synthetic Windows
hardlink cases (A4), and scope-appropriate checks for earlier implementation
slices with complete end-to-end installed evidence at Phase 7 exit (A8).
Protocol acceptance requires the reviewed origin/media-request/CORS/
response-policy contract and installed WebView2 evidence of authorized playback
and unauthorized-context rejection (A2). A5 requires enforceable numeric
resource limits and outcomes before the relevant implementation is accepted,
with measurement evidence recorded separately from product acceptance budgets;
the complete limits section is not accepted by principles alone. Synthetic or
generated audio fixtures need privacy approval and hashes under the repository
fixture rules; no personal audio or FLPs belong in Git.

This draft itself is documentation-only. Validation is pinned Markdown lint,
link/privacy policy checks, and diff scope; no local build, Cargo cache, fixture
generation, or installed test is required by `DEVELOPMENT.md`. Installed
playback evidence required by A2 and A8 applies to implementation slices when
the protocol/player integration exists, not to this documentation-only draft.
