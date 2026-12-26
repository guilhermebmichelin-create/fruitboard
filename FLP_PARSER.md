# FLP parser architecture and feasibility

Status: **Rust selected on 2026-09-28; read-only parser and Windows background
analysis delivered. The owner approved default activation on 2026-12-19 and
the FL 21 exact-build promotion implementation opened for owner go. Broader
compatibility, qualification and production distribution gates remain open.**

## Conclusion

The owner selected an independent, read-only Rust sidecar after the approved
ten-fixture research comparison. Start production implementation with saved FL
version and base tempo, then channel names and raw sample references. The
displayed built-in `Sampler` default is reported as an explicitly labeled
inference for the two verified saved builds. The selection and open gates are
recorded in [ADR-002](docs/adr/002-flp-parser-process.md#2026-09-28-owner-selection).
The [corpus manifest](fixtures/parser-corpus/manifest.md) and
[research results](docs/research/parser-spike-138-inferred-default-result-20260928.md)
provide the tested source boundary. Arrangements, plugin-state decoding, and
duration remain outside the initial implementation slice.

## Owner decisions 2026-12-16

Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md). Stale
license wording in this file is updated to the RM-6 decision below; PR #538
delivered [LICENSE](LICENSE) and [LICENSE_INTENT.md](LICENSE_INTENT.md).

- Scope (RM-2): builds 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530 are
  verified test fixtures only, not the Phase 3 exit scope. The parser
  stays generic (event walker plus era detection, fail soft). Era
  support, sample resolution, arrangements/duration, MIDI, automation,
  and mixer-effects are backlog slices, one field at a time with
  preregistered fixtures.
- Budgets (RM-3): performance budgets are targets for future validation,
  not certification; measurements are characterization only.
- Promotion (PP-1): the experimental flag stays off until genuine
  era-representative saves and GUI expectations exist; promotion is an
  explicit versioned capability with a written per-era checklist. On
  2026-12-19 the owner registered `FL21` profile version 1 under
  `era-profile-promotion-v1` for exact build `21.2.2.3914` only (sanitized
  public derivative, D3 Option A; see
  [owner decisions](docs/review/owner-decisions-20261219.md) and
  [fixture approval](fixtures/parser-corpus/FIXTURE_APPROVAL.md)). The parser
  descriptor advertises the capability, exact-build replies carry an
  `eraProfile` marker, and native validation accepts the five qualified fields
  by default without the experimental flag; layout, generator and
  sample-resolution fields remain unqualified. Neighboring FL 21 builds and
  FL 2024 gain no support, and existing verified-build outputs and immutable
  older snapshots are unchanged.
- Eras (PP-2): do not guess pre-11.5 encoding; collect era
  representatives 25.2.4.5242 and 26.1.1.5547 before promoting their
  eras. Decided 2026-12-16 (voice calls 11:44/11:45 BRT): FL20-23 matter
  to the owner's real projects, so era coverage investment for FL20-23
  is approved within these guardrails. The owner's existing FL20-23
  files can serve as era fixtures; parser tests need only the .flp file
  (parser plus PyFLP oracle read it directly), so no old FL Studio
  install is required.
- Fields (PP-3): one field-backed slice at a time, in the decided order
  (owner voice call 2026-12-16 11:47 BRT): 1. automation
  targets/curves/placement, 2. MIDI summaries, 3. mixer
  effects/routing/nested plugins, 4. richer arrangements/duration, 5.
  generator names for other eras.
- Inventory (PP-4): installed-plugin discovery is approved as an
  inventory-based design with no binary loading (separately reviewed);
  alias merging is not decided.
- Samples (PP-5): reports stay ephemeral and non-authoritative; each
  expansion needs a separate explicit grant plus design review; never
  claim FL Studio resolver semantics.
- Provenance (PP-6): one shared status/provenance/confidence contract
  wherever a value is shown; manual data visually distinct from
  extracted; never put an extracted seal on an inference.
- License and oracle (RM-6): Fruitboard is licensed under the PolyForm
  Noncommercial License 1.0.0: the source code is public, but this is a
  noncommercial source-available license rather than an OSI open-source
  license, and nobody may monetize Fruitboard or its code. P0-C legal review
  remains pending before any public binary or installer; see
  [LICENSE](LICENSE) and [LICENSE_INTENT.md](LICENSE_INTENT.md). PyFLP and
  pyflp-community stay test-time oracles only, never in installers.

Subsequent slices deliver selected pattern-clip estimates, immutable validated
metadata, native analysis jobs, Library details/retry controls and saved Plugin
Explorer. The default desktop enables background FLP parsing for eligible
projects discovered by scanning. The maintained
[readiness packet](docs/review/flp-intelligence-readiness/README.md) maps current
field reliability, merged evidence, proposed resource budgets and remaining
roadmap work. These deliveries do not accept the full Phase 3 exit or public
distribution. The component/research notes below retain their original scope;
the readiness matrix distinguishes parser-only fields from application support.
PR285 adds explicit, ephemeral within-root sample metadata checks alongside
inert saved reference text. The [saved pattern note-count design](docs/review/pattern-notes-288/README.md)
has owner-approved F16/F17 ground truth in PR291. Issue #292 adds bounded
`patternNoteCounts` extraction and full native validation for the qualified
26.1.0.5530 initial content series. F16 yields 3/2/4 saved records; absent F17
payload remains unavailable. [PR295 / issue #294](docs/review/library-pattern-notes-294/README.md)
delivers immutable count/state persistence and per-pattern Library display, with
older results explicitly marked not saved. Refresh reads saved results;
only a new analysis can add counts to an older result. No raw notes are saved;
automation/MIDI summaries and broader G6 remain open. The approved
[mixer qualification](docs/research/parser-mixer-inserts-298-result.md) supplies
F18-F21 ground truth. Issue #300 adds bounded count/name extraction and strict
full native validation on adapter 0.1.3, protocol 1/schema 2. Only the complete
26.1.0.5530 eighteen-record layout is qualified: ordinary positions 1-16,
excluding Master/Current. Saved IDs are section positions, not persistent IDs.
Missing names remain unavailable; counts do not establish usage or audibility.
Issue #304 adds immutable storage and Library display under the
[application slice](docs/review/library-mixer-inserts-304/README.md). Stored reads
and the renderer recheck the qualified build, count and ordinary identity set.
Older results explain that mixer details were not saved; refresh never rewrites
or parses them. Installed evidence is recorded in that slice separately from
parser compatibility and broader Phase 3 acceptance.

The approved [F23 GUI evidence from #322 (merged in #323)](docs/research/parser-automation-322-result.md)
records one saved automation object with three actual control points for FL
Studio 26.1.0.5530; F11 is a no-clip control. Adapter 0.1.6 advertises
`automationCounts` and validates the saved object and editable point totals
for the [qualified 26.1.0.5530 / 96 PPQ layout](docs/research/automation-recognizer-324.md).
A complete, recognized empty set reports zero. Unfamiliar layouts and other
supported builds report unavailable. Playlist placement and parameter binding
remain unsupported. Immutable Library persistence and display are a later
slice, where older results without counts must be treated as not saved.
Adapter 0.1.11 additively advertises `automationDetails` with coverage
`stored-native-automation-clips`: per saved clip in saved order, the stored
clip label verbatim as inert `clipLabel` text plus the verified point count,
while parameter binding and Playlist placements stay `unsupported` with fixed
reasons and no placement count is claimed for any file. Protocol schema 3
replaces the schema-2 `target` key. Stored schema-2 snapshots remain readable as
immutable history without rewriting; source renames invalidate the current
snapshot pointer until analysis recomputes the label.

PyFLP was tested as the comparison candidate. Its stable release returned no
complete parse on the approved corpus. It remains outside the product. The
product license is the PolyForm Noncommercial License 1.0.0: the source code
is public, but this is a noncommercial source-available license rather than
an OSI open-source license, and nobody may monetize Fruitboard or its code.
P0-C legal review remains pending before any public binary or installer; see
[LICENSE](LICENSE) and [LICENSE_INTENT.md](LICENSE_INTENT.md).

PyFLP is unofficial. Its [PyPI package](https://pypi.org/project/pyflp/) is
currently version 2.2.1, published June 5, 2023, marked Alpha, and licensed
GPL-3.0. Its documentation describes project settings, arrangements, playlist,
patterns, channels, mixer inserts/slots, native plugin models, and VST2/VST3.
An [open FL Studio 2025 issue](https://github.com/demberto/PyFLP/issues/200)
reports missing playlist data after an apparent structure change. The format
must therefore be treated as evolving and partially understood.

## Non-destructive contract

The selected parser accepts files up to 64 MiB (67,108,864 bytes). This replaces
the initial 4 MiB development ceiling, which blocked the owner's 4.6 MB project
before an attempt could start. Saved plugin-data event 213 can occupy the file
budget; opaque state is skipped by checked lengths. Other event payloads retain
their 2 MiB ceiling, and count, text, output, authorization and freshness bounds
remain in force. Constructed large-input tests verify this resource policy;
they do not extend the GUI-verified saved-build compatibility matrix.

The production parser surface contains no `save`, mutate, repair, zip, plugin
load, DLL load, or script execution operation.

- Rust opens or validates the selected locator and permits only files inside an
  enabled scan root.
- The sidecar opens the FLP read-only and returns inert JSON.
- Embedded paths, comments, plugin state blobs, and strings are untrusted data.
- The sidecar never resolves an embedded path by executing or loading its
  target. Dependency resolution is a separate Rust service.
- No partially parsed object is written back to the FLP.
- A parser failure affects one file and leaves the last known good snapshot
  active.

## Adapter shape

The Rust core depends on an interface, not PyFLP:

```text
FlpParser
  describe() -> ParserDescriptor
  parse(ParseRequest) -> ParseOutcome
  health_check() -> HealthStatus
```

The initial transport is UTF-8 JSON Lines over stdin/stdout. Avoid a localhost
HTTP server: stdio has no listening port, discovery, or local-origin
authentication problem. Every message contains `protocolVersion`, request ID,
and schema version. Stdout is protocol-only; diagnostics go to stderr.

Initial version-1 request shape (values shown are illustrative). Schema
version 2 added the `allowedRoots` allowlist to `parse` params: the
supervisor passes the enabled scan roots, and the sidecar refuses any path
that is not a descendant of one of them (`INVALID_PATH`). Paths and roots
must be absolute without parent-directory components. Symlinks, junctions,
and other reparse points are refused throughout the ancestor chain and at
the leaf. Windows device paths, alternate streams, and trailing-dot/space
aliases are refused. An empty allowlist denies every path. The parser reads
the same handle it authorized: Windows ancestor/leaf handles deny write and
delete sharing until parsing finishes; Linux checks object identities and
the opened descriptor through `/proc/self/fd`. Authorization fails closed
on other platforms until an equivalent backend is qualified:

```json
{
  "protocolVersion": 1,
  "schemaVersion": 2,
  "id": "01234567-89ab-cdef-0123-456789abcdef",
  "method": "parse",
  "params": {
    "path": "C:\\approved\\project.flp",
    "expected": { "size": 46703, "modifiedAtMs": 1234567890000 },
    "features": ["basic-metadata"],
    "allowedRoots": ["C:\\approved"]
  }
}
```

The absolute path exists only in the private Rust-to-sidecar request needed to
open the selected file. Exact request payloads and paths never enter logs or
sync payloads; logs, progress events, and diagnostics use opaque request,
location, and project-file IDs. Any user-facing path display is fetched through
an explicit local-only use case.

Initial response shape (the actual result includes all six fields). Schema
version 2 replaced the null `hash` with the SHA-256 content digest of the
exact bytes read. After parsing, a second bounded read through the same
authorized handle checks the digest, size, and modified timestamp again;
a difference fails `INPUT_CHANGED`. This detects observed changes even when
size and timestamp were preserved. It is a before/after observation, not a
guarantee against a change-and-restore between observations or a change
after the response; native analysis therefore also owns publication freshness:

```json
{
  "protocolVersion": 1,
  "schemaVersion": 2,
  "id": "01234567-89ab-cdef-0123-456789abcdef",
  "result": {
    "outcome": "complete",
    "savedVersion": { "status": "extracted", "value": "26.1.0.5530" },
    "baseTempoBpm": { "status": "extracted", "value": 137.0 },
    "channelCount": { "status": "extracted", "value": 1 },
    "patternCount": {
      "status": "unavailable",
      "reason": "PATTERN_DATA_NOT_STORED"
    },
    "channelNames": { "status": "extracted", "value": ["Fixture Sample A"] },
    "sampleReferences": { "status": "extracted", "value": ["sample.wav"] },
    "inputFingerprint": {
      "size": 46703,
      "modifiedAtMs": 1234567890000,
      "hash": {
        "algorithm": "sha256",
        "value": "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae"
      }
    },
    "diagnostics": []
  }
}
```

Each potentially absent fact uses a status such as `extracted`, `inferred`,
`unavailable`, `unsupported`, or `failed`. `inferred` values are normally
produced by Rust after parsing; if a parser adapter infers something, it must
label the method and confidence explicitly. An inferred displayed channel name
must never be labeled as text extracted from the FLP, and an extracted name must
never be relabeled as inferred by an aggregate method.

Merged PR268 corrects the former numbering assumption. Approved genuine F15
shows three cloned empty Samplers named `Sampler`, `Sampler`, `Sampler` in
FL Studio 26.1.0.5530. Fresh unstored default labels remain literal `Sampler`
with method `sampler-label-for-known-build`; no positional suffix is invented.
The first default retains `high` confidence, later defaults retain `medium`,
and stored names such as `Sampler 2` remain extracted verbatim. This case does
not qualify every creation path or multi-channel FL Studio 2025 project.

Mixed stored/default names use `mixed-extracted-and-sampler-label` at `medium`
confidence, preserving each item's provenance. An all-inferred array uses the
corrected label method and the weakest included confidence. Earlier immutable
snapshots can retain the bounded numbered `sampler-default-for-known-build`
method; native display explains reanalysis without rewriting them on refresh.
Fresh validation rejects that old channel-name method and mixed naming rules.
Instrument/plugin Sampler inference is separate and keeps its own methods.
See the [independent GUI result](docs/research/parser-multisampler-267-result.md)
and [approved manifest](fixtures/parser-corpus/manifest.md).

Generator names are separate from editable channel labels. A controlled
FL Studio 2026 save shows built-in `3x Osc` stored in event 201, while the
renamed channel label is stored in event 203. On saved build 26.1.0.5530,
type-2 generators expose their explicit class. A Fruity Wrapper exposes the
hosted name when one recognized wrapper record belongs to the same channel.
The type-0 Sampler default remains inferred. The Library cross-checks
extracted instrument names against the saved plugin references.
The owner approved the exact sanitized
two-channel F14 save for corpus inclusion on 2026-09-29 under the
[fixture rules](DEVELOPMENT.md#parser-fixture-rules).

The first selected Rust implementation slice is
[`crates/flp-parser/`](crates/flp-parser/README.md). It implements the four
initial fields, followed by a channel count validated against both the header
and channel events, and a bounded version-1 JSON-lines process. Its verified
saved builds are exactly 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530; other saved
builds return typed `UNSUPPORTED_SAVED_VERSION` until approved fixtures expand
coverage. Issue #234 packages the parser in the separate unsigned Windows
development installer and exercises native lifecycle/recovery checks. The opt-in
development composition now connects it to durable analysis jobs and immutable
metadata storage; default production activation remains outside this delivery.

The merged pattern-count extension counts distinct stored pattern IDs in
26.1.0.5530, with a 1024-pattern resource bound. Repeated note/property markers
do not inflate the result. Absent markers are `unavailable`; the 2024/2025
builds are `unsupported` for this field. The owner approved the exact
three-pattern F13 GUI save, now in the corpus; see the
[validation record](docs/research/parser-pattern-count-184-result.md).

Before persistence, application integration must validate the parser result for
schema, length/count limits, finite numeric values, path/string sizes, and known
enum values. Unknown fields may be ignored for forward compatibility; unknown
required protocol versions fail closed. The initial five-field typed validation
boundary is implemented below; application integration and extended metadata
validation remain open.

## Process supervision

Start with one long-lived parser process and one job at a time. This amortizes
process startup without allowing unbounded memory/concurrency. The Rust
supervisor:

- starts only the configured, bundled sidecar binary;
- passes paths as encoded arguments/messages, never through a shell;
- enforces per-request timeout and maximum response size;
- captures bounded stderr with path redaction;
- cancels by terminating and restarting the sidecar if cooperative cancellation
  fails;
- restarts after crash, malformed protocol, memory growth threshold, or a
  configured number of jobs;
- associates every result with the expected file fingerprint so stale results
  cannot replace a newer scan;
- never exposes sidecar spawn permission to the webview.

If a Python exception is recoverable, the sidecar returns a typed failure and
continues. If native dependencies or the interpreter crash, Rust records a
per-file failure, restarts the sidecar, and continues the queue. Benchmark a
small pool only if one worker cannot meet measured throughput.

### Implemented Rust transport slice

The selected crate now exports a native `ParserSupervisor` that owns one child
and one pipe worker. It sends bounded JSON-lines requests, checks versioned
reply envelopes and correlation IDs, and supports deadlines, cancellation,
crash recovery, configured request-count recycling, and explicit/drop shutdown.
Failed requests are never replayed. Paths travel in JSON rather than shell
commands, and subprocess stderr is discarded so arbitrary private text does
not enter application logs. Real parser exchanges and subprocess fault tests
cover this transport on the existing Windows and Linux CI lanes.

This is the first supervision slice for issue #226. Successful result bodies
remain untrusted until a separate validator checks them. Initial typed
validation is described below; extended validation, authoritative application
integration and publication freshness checks, persistence, memory/CPU
qualification and bounded redacted diagnostic capture remain deferred.
Issue #234 adds fixed installed executable resolution for development lifecycle
validation. No renderer command or automatic FLP content read is enabled
by this module. See the [crate documentation](crates/flp-parser/README.md) for
the exact implemented limits and lifecycle behavior.

### Initial typed validation slice

Issue #230 adds native descriptor validation and a typed projection of saved
version, base tempo, channel count, channel names and raw sample references.
It checks bounded field/list forms, per-channel extraction/inference provenance,
safe diagnostics, request fingerprint agreement and native-supplied current
file/root identity, revision and enablement. An independently known digest must
match; otherwise the digest is a structurally validated parser claim.
Unknown/unvalidated extensions are discarded rather than carried as raw JSON.
The unchanged approved corpus is exercised through the real supervised parser.

This initial validation component alone enables no scanner reads or renderer
command. The optional native analysis integration described below obtains
current state from native authority and rechecks freshness in its publication
transaction. Pattern,
generator and playlist/timing validation, production packaging and resource qualification
remain separate steps. See the crate README for the precise projection limits.

### Native development analysis integration

Issue #238 adds the desktop's explicit `analysis-jobs` feature. Migration 011
persists a bounded scheduling cell per location and one running lease globally,
with three attempts, process-session fencing and restart recovery. A single
worker selects only enabled local NTFS inputs from native storage, verifies
the opened file identity, rejects reparses and offline/recall attributes, and
independently checks size, nanosecond time and digest before and after parsing.
The selected file and ancestor handles remain held through publication.

Filesystem/parser operations release the database mutex. The fixed installed
sibling runs under the existing supervisor; cancellation, root/source changes
and shutdown interrupt work. The final transaction validates the reply and
rechecks source, publication and lease authority, then inserts an immutable
snapshot and completes the job together. Negative results preserve a still-fresh
last good snapshot. No raw embedded reference is opened or executed.

The installed development smoke exercises native enumeration through durable
metadata and verifies snapshot preservation across reinstall. The default
desktop does not enable parsing. Issue #240 adds an explicit local display
projection for current saved metadata in the development composition. See the
[worker documentation](crates/analysis-execution/README.md) for limits, checks
and the exact native boundary. Production enablement, broader compatibility,
extended metadata presentation and performance qualification remain open.

### Library saved project details

Issue #263 adds saved pattern counts and names to this view, using the existing
verified extraction for exact build `26.1.0.5530`. Counts describe distinct
stored IDs, not playlist placements. The validator checks advertised fields,
count/ID/name relationships, playlist references and text/list bounds before
persisting an additive private `patterns` container in projection version 1.
The existing total payload limit and source authority remain unchanged.

The renderer shows 20 names at a time with keyboard paging and visible escaped
control characters. Missing names/default pattern data stay explicitly unknown;
older immutable snapshots explain `not_saved` without being rewritten. A new
analysis can add details; Refresh details only reads results. Other supported
builds remain unsupported for pattern details. See the
[patterns review packet](docs/review/library-patterns-263/README.md).

The expandable Library view reads nine selected scalar facts through
`get_project_details`: saved version, base tempo, channel count, local project
creation time, filesystem creation time, FL Studio's saved time counter and
verified playlist pattern endpoint, bar span and nominal seconds. It preserves
extracted, inferred, unavailable and unsupported labels, fixed reason copy and
low-confidence inference assumptions. Saved local time retains milliseconds and
has no invented timezone. Playlist estimates are not finished-song duration;
the saved FL counter is not independently measured work.

The read-only command accepts only opaque root/location IDs and the displayed
row's size/time fingerprint. It resolves an enabled, present local NTFS source,
uses storage's current-snapshot fences, checks the displayed fingerprint and
projects bounded version-1 display data under the native database guard. It
returns no raw JSON, source paths, sample paths or unrelated plugin references or arbitrary
extensions, and grants no parse/file/process authority. The renderer validates
identity, fact keys/statuses, numeric bounds, date shape and inference copy.
Large integer values remain decimal strings. Missing, changed, detached,
disabled and not-yet-analyzed sources return no current details; default builds
report details unavailable. Expanding/refreshing does not trigger parsing.

Facts describe a saved result that matched the scanned file when read, not a
live file check. New Library scan snapshots, changed row fingerprints and
disabled/unsupported roots clear the open panel, including replacements that
retain size/time/path. Refresh details rechecks authority and freshness. Negative parse
attempts preserve a still-current last good result. Plugin/sample reference lists,
history and retry controls remain deferred. See the
[review packet](docs/review/library-project-details-240/README.md).

Issue #242 adds channel labels and verified built-in instrument names to this
same authorized view. `validate_project_reply` now checks the advertised
`channelGeneratorNames` extension before persistence: exactly saved build
26.1.0.5530, `3x Osc` extracted and `Sampler` inferred, consistent list/item
statuses, dense indexes, values and confidence. Unknown classes retain a fixed
unsupported reason alongside verified siblings. A descriptor without the
extension cannot grant authority to store its raw contents.

The private projection adds `channelGeneratorNames` within version 1; existing
immutable snapshots remain readable and show unsupported instruments when the
field was not saved. Reading them does not reparse or rewrite them. Future
analysis results can contain the new field; Refresh details only rereads stored
data. No database migration or parser decoding change is needed.

Channel position is one-based parser order, not the FL numeric channel ID.
Editable labels and instrument class names are separate, with per-item
extracted/inferred/unavailable/unsupported copy. Up to 256 channels are returned;
the renderer shows 20 at a time with keyboard controls. Empty labels are explicit,
and control/bidi characters appear as visible escape codes. Names are inert
local text, never filesystem/plugin capabilities, logs or sync data. This list
does not inventory mixer effects, nested plugins, external VST identities or
installed instruments. Default builds remain unavailable; broader production
activation and qualification gates remain open. See the
[channel review packet](docs/review/library-channels-242/README.md).

Issue #232 extends the native parser with embedded project creation/local-time
and saved FL time spent, optional filesystem creation time, bounded saved plugin
references and a verified pattern-clip bar-span estimate. A separate full typed
validator exposes these plus authoritative native size/modified time and checked
timeline end/seconds. This is the whole arrangement's maximum clip end, not
summed clip lengths; it still does not include unknown clips, tempo automation
or rendered tails. Plugin references do not claim exhaustive nested or installed
plugin coverage. [The format/evidence record](docs/research/parser-project-facts-232.md)
states exact behavior, provenance and qualification limits. Scanner/application
integration and publication freshness remain open.

## Packaging recommendation

If Python/PyFLP is selected, its candidate package is a PyInstaller **one-directory**
bundle registered as a Tauri external binary. One-directory avoids the unpack
work and antivirus friction commonly associated with self-extracting one-file
bundles; the PoC must validate that assumption on target machines.

Pin Python, PyFLP, all transitive dependencies, and build hashes. Produce an
SBOM. Sign the sidecar and enclosing Windows installer. Build each target on its
native CI runner and name binaries using Tauri's target-triple convention.
Future macOS builds require separate universal/architecture artifacts,
notarization, and the same protocol tests.

Tauri explicitly supports embedding sidecars built in any language, including
Python/PyInstaller examples, through `externalBin`. Run it from trusted Rust
code under the narrowest capability rather than granting generic shell access
to JavaScript.

### Alternatives considered

| Option                        | Advantages                                            | Problems                                                               | Position                                                        |
| ----------------------------- | ----------------------------------------------------- | ---------------------------------------------------------------------- | --------------------------------------------------------------- |
| Packaged Python sidecar       | Reuses PyFLP; process isolation; independent upgrade  | Runtime size, signing/AV, license and compatibility gates              | Not selected; future adoption requires a new decision           |
| Require user Python           | Small app download                                    | Fragile setup, dependency conflicts, poor onboarding                   | Reject for product builds                                       |
| Embed CPython in Rust process | Potentially lower IPC overhead                        | Crash/failure and licensing boundary become tighter; complex packaging | Reject initially                                                |
| Local HTTP parser service     | Familiar API                                          | Port/lifecycle/auth surface with no product benefit                    | Reject; stdio is simpler                                        |
| Independent Rust parser       | No Python runtime; direct control of supported fields | Format research and ongoing compatibility maintenance                  | Selected for the next implementation; distribution gates remain |
| Remote parsing service        | Central upgrades                                      | Uploads private FLPs, breaks offline/privacy goals                     | Reject                                                          |

## Expected metadata reliability tiers

These are historical hypotheses to test, not product promises. PyFLP API
references below describe possible future coverage, not the selected backend.
The selected Rust implementation's current fields and limits are listed in its
[crate documentation](crates/flp-parser/README.md); the other rows stay deferred.

| Metadata                                                    | Likely source                              | Initial status      | Required validation                                                       |
| ----------------------------------------------------------- | ------------------------------------------ | ------------------- | ------------------------------------------------------------------------- |
| Filename/path/size/filesystem times                         | Rust filesystem                            | High                | Windows/DriveFS semantics; creation time is not portable                  |
| FL version, title, author, genre, comments, PPQ, base tempo | PyFLP project API                          | Medium-high         | Version matrix, Unicode, absent and rich-text cases                       |
| Time signature                                              | PyFLP arrangements                         | Medium-high         | Multiple arrangements and old versions                                    |
| Pattern/channel counts and names                            | PyFLP                                      | Medium-high         | Empty/deleted objects, old/new versions                                   |
| Playlist/mixer tracks                                       | PyFLP                                      | Medium              | Current FL versions; open 2025 playlist issue                             |
| VST/native plugin display names                             | PyFLP wrapper/plugin models                | Medium              | VST2 vs VST3 IDs, Patcher, Waves/shell plugins, unknown state             |
| Stable plugin identifier/vendor                             | Wrapper events where present               | Low-medium          | Normalize without inventing missing values                                |
| Sample/audio references                                     | Channel/plugin events                      | Medium              | Encodings, macros, relative/data paths; do not claim resolved/missing yet |
| Automation/markers/MIDI notes                               | PyFLP                                      | Medium              | Summaries vs huge detail; unsupported event handling                      |
| Arrangement duration/bar count                              | Calculated from parsed timeline            | Low-medium/inferred | Tempo automation, clip offsets, markers, multiple arrangements            |
| Project creation time                                       | Filesystem plus possible FL metadata       | Low-medium          | Label sources independently; neither is universal truth                   |
| FL embedded `time_spent`                                    | PyFLP project API                          | Low/uncertain       | Semantics, precision, version behavior; never tracked time                |
| Missing dependencies                                        | Resolver combining references + filesystem | Low/inferred        | Drive placeholders, search roots, plugin inventory limitations            |

Project comments and all strings must be size-limited and rendered as text or
through a sanitizer. Plugin state blobs are neither stored in sync nor exposed
to the UI unless a future diagnostic need is reviewed.

## Priorities from testing representative arrangements

1. **Pattern notes.** Return bounded pages for a selected pattern so a large
   project can still show its first page. Resolve each note's saved rack ID
   against unique declarations. Compare chord starts, lengths, keys and
   velocities against FL Studio using simultaneous notes, reordered synths,
   slide notes and step events. Preserve the count for ambiguous records.
   Track in #366.
2. **Automation.** Identify clip objects from their channel declarations
   and points from each object's own curve. Validate the complete array.
   Compare a mixed rack, unplaced clips, repeated placements, a curve with
   more than four points and a confirmed empty rack against FL Studio.
   Track event automation separately. Track clip coverage in #324.
3. **Mixer.** Test named inserts at known positions in small and expanded
   mixers with effects loaded, repeated names, empty slots and special
   tracks. Confirm section boundaries and distinguish saved slots from used
   inserts before publishing a count or binding a name to an insert number.
4. **Older saves.** Compare the older playlist record layout and note and
   curve fields against independent observations for each exact build.
   Add paired positive and negative controls before enabling those fields.
   Track in #399.

For the qualified 2026 playlist layout, pattern timing now survives referenced
audio placements. Channel instruments can use the hosted name stored inside
the wrapper. Parser version 0.1.7 applies these changes to new analyses.
Private projects and their extracted musical content stay outside the corpus.

## Duration estimation

For each arrangement, find the latest meaningful playlist end in ticks and
retain both raw evidence and the calculated value. A simple constant-tempo
estimate is:

```text
quarter_notes = max_end_ticks / PPQ
seconds = quarter_notes * 60 / BPM
bars = quarter_notes / (time_signature_numerator * 4 / denominator)
```

This formula is valid only when tempo/time-signature behavior is adequately
represented. Tempo automation requires integration over tempo events. Clip end
offsets, muted clips, loop/selection markers, tail effects, unused clips,
multiple arrangements, and a distant accidental clip all affect interpretation.

Store per-arrangement raw max-end and method. The effective project duration
defaults to the current arrangement when known, otherwise the longest
non-empty arrangement, and is labeled “estimated.” Offer a later manual override.
Do not infer audio tail length from plugin state.

## Research-only probe completed

On 2026-09-04, the upstream PyFLP repository was cloned to an OS temporary
directory at commit `f937126b888ce94271bfea631b89166c74056530`. Nothing from the
fixture set was copied into Fruitboard.

Using Python 3.8.5 and the repository code:

- the 190,128-byte upstream `FL 20.8.4.flp` parsed in about 239 ms on the
  current development machine;
- it reported FL 20.8.4.2576, 69.42 BPM, 4/4, PPQ 96, five patterns, nineteen
  channels, two arrangements, and 127 mixer inserts;
- named VST data included Sylenth1 on a channel and OTT on a mixer slot;
- the first arrangement contained 22 playlist items with raw maximum end 1536
  ticks (four 4/4 bars at PPQ 96), while the second had marker data but no clips;
- six deliberately corrupted upstream FLPs each failed quickly with typed
  `HeaderCorrupted` exceptions rather than terminating the process;
- the parsed embedded time was 9,119.258001 seconds, while the upstream test has
  a disabled expectation for 9,353 seconds.

Timing is a single warm developer-machine observation, not a benchmark. The
fixture was created specifically for PyFLP and is FL 20-era data, so it says
little about current compatibility.

Python 3.8.5 is end-of-life and will not be a packaging baseline. P0-A and
P0-B/P0-G must use a supported, pinned Python toolchain (candidate: Python
3.11) and exercise the FL 21, FL 2024, FL 2025/current corpus before PyFLP can
be considered for adoption.

## Required parser matrix PoC (P0-A)

Create a separate research PR containing only harness code, fixture manifests,
expected normalized JSON, and results. Run it with the supported, pinned Python
3.11 candidate rather than the research machine's Python 3.8.5. Proposed corpus:

- empty/minimal projects from representative FL versions that can legally be
  produced: older supported baseline, FL 20, FL 21, FL 2024, FL 2025/current;
- base metadata, Unicode title/comments/path, non-4/4 signatures, fine tempo;
- multiple arrangements, muted/offset/distant clips, tempo automation, markers;
- pattern MIDI, automation clips, audio clips, mixer routing;
- native generators/effects, VST2, VST3, bridged/shell/Patcher where available;
- relative, absolute, missing, Unicode, and DriveFS sample references;
- locked/in-progress save, truncated/corrupt file, random bytes, oversized
  strings/counts, and unsupported event versions.

For each field record: expected value, observed value, status, warning/error,
FL version, parser/library version, elapsed time, and peak memory. Run the same
corpus against stable PyFLP and a reviewed upstream commit if they differ.

Acceptance is field-specific, not “the file parsed.” A successful parse with an
empty playlist is a compatibility failure when the fixture contains clips.

No personal production project may enter the repository. If representative
features can only be captured from a real project, request permission, minimize
and sanitize it, document provenance, and review its binary diff/hash before a
force-add.

## Packaging and update PoC (P0-B/P0-G)

Measure cold/warm start, first/subsequent parse, memory, artifact size, crash and
timeout recovery, paths with spaces/Unicode, read-only enforcement, antivirus
behavior, NSIS/MSI install/uninstall, code signing, and sidecar replacement
during app updates. Test Windows x64 first and keep ARM64/macOS build definitions
explicitly portable.

## Licensing gate (P0-C)

PyFLP and pyflp-community are GPL-3.0 and remain test-time oracles only: they
must never be added as an application dependency, bundled sidecar, or
installer artifact (Owner decision 2026-12-16, RM-6). Process separation is an
engineering boundary, not a promise that copyleft obligations disappear.

Fruitboard's license is the PolyForm Noncommercial License 1.0.0: the source
code is public, but this is a noncommercial source-available license rather
than an OSI open-source license, and nobody may monetize Fruitboard or its
code. The canonical terms are [LICENSE](LICENSE) and the recorded intent is
[LICENSE_INTENT.md](LICENSE_INTENT.md).

Recording the license choice does not close gate P0-C. Before any public
binary or installer is distributed:

1. complete the pending P0-C legal review of the license and distribution
   obligations;
2. record the reviewed decision and any attribution/source-offer requirements
   in an amended ADR-002 where required;
3. keep PyFLP and pyflp-community out of installers and every distributed
   binary; any parser shipped with Fruitboard must be independent of PyFLP
   unless a separate review explicitly approves a different licensing path.

This document identifies the issue; it is not legal advice.

## References

- [PyFLP PyPI metadata and feature summary](https://pypi.org/project/pyflp/)
- [PyFLP project API](https://pyflp.readthedocs.io/en/latest/reference/project.html)
- [PyFLP event model warning](https://pyflp.readthedocs.io/en/stable/reference/events.html)
- [PyFLP GPL-3.0 license](https://github.com/demberto/PyFLP/blob/master/LICENSE)
- [PyFLP FL Studio 2025 playlist issue](https://github.com/demberto/PyFLP/issues/200)
- [Tauri external binary documentation](https://v2.tauri.app/develop/sidecar/)

---

## Annotations — 2026-12-12: generic .flp parser direction (docs-only)

> These notes annotate the text above; they do not replace or rewrite it.
> The original wording is kept intact. Each quoted passage is followed by its
> annotation, labelled `[OUTDATED]`, `[OUTDATED FRAMING — FACT STILL TRUE]`,
> `[STILL CURRENT]`, `[GAP — NOTE TO ADD]` or `[DECISION — APPROVED 2026-12-11]`.
>
> Decision record: [docs/research/decision-generic-parser.md](docs/research/decision-generic-parser.md) — Gui's 2026-12-11
> decision for a generic event walker + era detection, failing soft (warn +
> partial parse) on unknown builds instead of the hard `UNSUPPORTED_SAVED_VERSION`
> refusal.
>
> Research cited: deep research on generic .flp parser feasibility (Dec 2026);
> pyflp-community 2.3.0; flpkit 0.9.0; <https://fileformats.org/audio/music-project/flp/>.
> The Wit FL25 keystream claim is marked UNVERIFIED wherever it appears; era
> boundaries the sources disagree on are marked "detect from the file", not
> stated as fact.

### 1. PyFLP comparison paragraphs (section "Conclusion")

**ORIGINAL (verbatim):**

> PyFLP was tested as the comparison candidate. Its stable release returned no
> complete parse on the approved corpus. It remains outside the product, and the
> owner's intended public open-source release does not select the exact license.
>
> PyFLP is unofficial. Its [PyPI package](https://pypi.org/project/pyflp/) is
> currently version 2.2.1, published June 5, 2023, marked Alpha, and licensed
> GPL-3.0. Its documentation describes project settings, arrangements, playlist,
> patterns, channels, mixer inserts/slots, native plugin models, and VST2/VST3.
> An [open FL Studio 2025 issue](https://github.com/demberto/PyFLP/issues/200)
> reports missing playlist data after an apparent structure change. The format
> must therefore be treated as evolving and partially understood.

**ANNOTATION — `[OUTDATED]` (version facts; partially outdated conclusion):**

- "Its PyPI package is currently version 2.2.1, published June 5, 2023" is
  out of date. Upstream PyFLP (`demberto/PyFLP`) is unmaintained since
  mid-2023, but the community fork **`pyflp-community` 2.3.0 was released
  10 Dec 2026** and parses real FL 24.1, 25.1, 25.2 and 26.x files.
  Source: <https://pypi.org/project/pyflp-community/2.3.0/> ;
  research report §1.
- "Its stable release returned no complete parse on the approved corpus" was
  true for upstream 2.2.1 on the 2026-09-04 research clone. It is **no longer
  a valid blanket statement**: the community fork fixes the FL 24+ framing
  break (event 172/0xAC) with a handful of fixes and parses those builds.
  The follow-up PyFLP issues are #205 (80-byte playlist) and #208 (event 172
  diagnosis, FL 2024+). Source: research report §1, §3.
- "It remains outside the product" is **still current as a decision**:
  pyflp-community is also GPL-3.0, ADR-002 (independent Rust parser) stands,
  and gate P0-C is still open. What changes is its role: from "failed
  candidate" to **oracle for differential tests** (see annotation 6).
- "owner's intended public open-source release does not select the exact
  license" is **outdated** (Owner decision 2026-12-16, RM-6): Fruitboard's
  license is the PolyForm Noncommercial License 1.0.0, the source code is
  public but source-available rather than OSI open source, and nobody may
  monetize Fruitboard or its code. See [LICENSE](LICENSE) and
  [LICENSE_INTENT.md](LICENSE_INTENT.md).
- "The format must therefore be treated as evolving and partially understood":
  the "partially understood" half is still true (unknown events, opaque plugin
  state — see annotation 5). The "evolving" half is reframed: the format
  evolves at **era granularity, not per build** (see annotation 3).

---

### 2. Verified-builds paragraph (section "Conclusion", later)

**ORIGINAL (verbatim):**

> Its verified saved builds are exactly 24.1.0.4225, 25.1.3.4922, and
> 26.1.0.5530; other saved builds return typed `UNSUPPORTED_SAVED_VERSION`
> until approved fixtures expand coverage.

**ANNOTATION — `[OUTDATED FRAMING — FACT STILL TRUE]`:**

- The fact is still true: only those three exact builds are verified, and the
  production parser still refuses everything else.
- What is outdated is the framing "until approved fixtures expand coverage",
  which implies coverage grows one exact build at a time. Current finding:
  breaking changes are rare and **era-banded (~8 eras in 27 years)**, not per
  build, so coverage should grow **per era**, with one genuine save per era
  verifying the era's framing. The allowlist itself is a **provisional safety
  constraint, not a property of the format**.
- Sources: research report §2 (era table); <https://fileformats.org/audio/music-project/flp/>
  ("most versions only add" events).

**Era table (research report §2, for the annotation note):**

| Era | Breaking change |
| --- | --- |
| FL 1–5 | Baseline: 20 B notes, 28 B playlist, single-byte text |
| FL 6–8 | Channel/mixer volume & pan ×100 scale |
| FL 9–11.4 (change at 8.1.0) | Notes 20→24 B, playlist 28→32 B |
| FL 11.5–12 | All text → UTF-16LE except version event |
| FL 20 | Multiple arrangements; playlist tracks counted down from 499, not 198 |
| FL 21 | Playlist 32→60 B (fades/gain) |
| FL 2024/2025 | Playlist 60→80 B; event 172 (0xAC) escape; event-ID relocations (notes 0xD0→0xE0, Levels 0xCB→0xDB) |
| FL 2026 | Playlist 80→88 B; clip offsets in ticks, not floats; event 172 is 1 byte per flpkit |

TBD/unverified: exact boundaries for some switches (UTF-16 at 11.5 vs 12;
note/playlist size change at 8.1.0 vs 9.0) — sources disagree or infer, which
is why framing should be detected from the file, not only trusted from a
version table.

---

### 3. Format model — gap in the doc

**ANNOTATION — `[GAP — NOTE TO ADD]`:**

The doc never states the format's envelope. Add as a note (no existing text
changes):

> The envelope (`FLhd` 14-byte header + `FLdt` event stream) has not changed
> since the late 1990s. Most new FL versions only *add* events, which a
> generic reader can skip. Only a handful of changes break framing — the era
> table in annotation 2. New/unknown events therefore do not abort parsing;
> they are skipped or carried opaquely, as long as framing (event sizes) is
> correct. Sources: research report §2; <https://fileformats.org/audio/music-project/flp/>

---

### 4. Plugin state — event 213 (section "Non-destructive contract")

**ORIGINAL (verbatim):**

> Saved plugin-data event 213 can occupy the file budget; opaque state is
> skipped by checked lengths.

**ANNOTATION — `[STILL CURRENT — CONFIRMED BY RESEARCH]`:**

- This behavior is now confirmed as the correct policy, not a gap to close:
  plugin state (event 0xD5 = decimal 213) is **per-plugin opaque** — VST
  chunks, zlib-compressed native presets (Sytrus/FLEX), fixed structs for
  simple natives. A generic parser carries those blobs opaquely and extracts
  only wrapper name/vendor/path. Per-plugin decoding (e.g. Serum state) is a
  separate reverse-engineering project per plugin.
- Sources: research report §4; <https://github.com/sep-lab/wit/blob/HEAD/docs/FORMATS.md> ;
  <https://pypi.org/project/flpkit/> ("It does not decode plugin state or the
  mixer graph: plugin tuples are captured and spliced as opaque data").
- Security note from the research (for the same annotation): FL Studio
  < 2026.2 has a code-execution bug in the shared bitmap parser reachable
  from plugin state inside crafted .flp/.zip files. A read-only metadata
  parser must not inflate or interpret untrusted plugin blobs beyond
  length-skipping — which is exactly what the current checked-length skip
  does. Source: <https://support.image-line.com/action/knowledgebase?ans=1020>

---

### 5. "Priorities from testing representative arrangements", item 4

**ORIGINAL (verbatim):**

> 4\. **Older saves.** Compare the older playlist record layout and note and
> curve fields against independent observations for each exact build.
> Add paired positive and negative controls before enabling those fields.
> Track in #399.

**ANNOTATION — `[OUTDATED]` (approach, not intent):**

- "for each exact build" is the outdated part. Current direction: compare
  layouts **per era**, not per exact build — one genuine save per era
  verifies the era's framing (note size, playlist stride, text encoding,
  event-172 width), and builds inside a verified era inherit the era's
  framing. Paired positive/negative controls are still required before
  enabling fields. Tracked in #399 as revised (see `docs/research/cross-build-pilot-399.md`).

---

### 6. Required parser matrix PoC (P0-A)

**ORIGINAL (verbatim, excerpt):**

> Create a separate research PR containing only harness code, fixture manifests,
> expected normalized JSON, and results. Run it with the supported, pinned Python
> 3.11 candidate rather than the research machine's Python 3.8.5. Proposed corpus:
>
> - empty/minimal projects from representative FL versions that can legally be
>   produced: older supported baseline, FL 20, FL 21, FL 2024, FL 2025/current;
> - base metadata, Unicode title/comments/path, non-4/4 signatures, fine tempo;
> - multiple arrangements, muted/offset/distant clips, tempo automation, markers;
> - pattern MIDI, automation clips, audio clips, mixer routing;
> - native generators/effects, VST2, VST3, bridged/shell/Patcher where available;
> - relative, absolute, missing, Unicode, and DriveFS sample references;
> - locked/in-progress save, truncated/corrupt file, random bytes, oversized
>   strings/counts, and unsupported event versions.
>
> For each field record: expected value, observed value, status, warning/error,
> FL version, parser/library version, elapsed time, and peak memory. Run the same
> corpus against stable PyFLP and a reviewed upstream commit if they differ.

**ANNOTATION — `[OUTDATED]` (corpus scope and oracle):**

- "Run the same corpus against stable PyFLP" — stable upstream PyFLP (2.2.1,
  2023) cannot parse FL 24+. Current oracle: **pyflp-community 2.3.0**
  (10 Dec 2026), which parses real FL 24.1/25.1/25.2 and 26.x.
  Source: <https://pypi.org/project/pyflp-community/2.3.0/>
- "empty/minimal projects from representative FL versions" — re-scope the
  corpus **by era, not by version list**: one ground-truth fixture set per
  era (empty, notes, playlist, markers, mixer), following the community
  fork's own contributing guidance (fixtures drive discovery: "every format
  change so far was found because someone had a file that failed").
- Add a second reference implementation for cross-checks: **flpkit 0.9.0
  (MIT, zero deps)**, whose model is "detect, don't assume" — playlist
  stride detected per blob from the `pattern_base` signature, never from a
  version table. Source: <https://pypi.org/project/flpkit/>
- The rest of the P0-A text (per-field recording, acceptance is field-specific
  not "the file parsed") is `[STILL CURRENT]`.

---

### 7. Event-172 width — unresolved, already visible in repo evidence

**ANNOTATION — `[GAP — NOTE TO ADD]` (TBD, do not state as fact):**

Three descriptions of event 172 (0xAC) exist and disagree in framing:

- flpdiff: 3-byte payload on FL 25 (FL25.2.4.4960, macOS).
  Source: <https://github.com/dawhubapp/flpdiff/blob/HEAD/docs/fl-format/flp-format-spec.md>
- pyflp-community: 0xAC is a u32 ID whose top nibble gives payload width.
- flpkit: 1-byte override on FL 2026.
- The repo's own #401 probe already reproduces the ambiguity on approved
  bytes: for F11/F12, the 1- and 3-byte hypotheses both complete with
  identical five-field observations but report 1,423 vs 1,421 events and
  different framing prefixes; 4-byte framing fails. Source:
  `docs/research/shared-decoder-research-401.md` ("Executed results").

Note to add: do not choose a width merely because a parser reaches the end
of a file; resolve by detection from the file and oracle comparison on a
genuine FL 25 / FL 2026 fixture.

---

### 8. Wit FL25 "keystream" claim

**ANNOTATION — `[GAP — NOTE TO ADD]` (UNVERIFIED, do not state as fact):**

> **UNVERIFIED —** The Wit project (`sep-lab/Wit`, <https://github.com/sep-lab/wit/blob/HEAD/docs/FORMATS.md>)
> claims FL 25 adds an offset-dependent obfuscation keystream over scalar
> events. Wit itself labels the claim "[cited]" (not verified). It is
> contradicted in effect by PyFLP-community, flpkit and flpdiff all parsing
> FL 25 files cleanly, and is plausibly a misdiagnosis of the 0xAC 3-byte
> desync (which garbles every downstream scalar in exactly the way Wit
> describes). No other source corroborates encryption/obfuscation, and no
> whole-file encryption was found anywhere. **Verify directly with a 0xAC-fixed
> parse of a FL 25 fixture before relying on FL 25 scalars.** Treat as
> unresolved, not as a ceiling.
>
> Source: research report §Summary and §4.

---

### 9. Proposed direction — gap in the doc

**ANNOTATION — `[GAP — NOTE TO ADD]` (approved direction — Gui, 2026-12-11):**

> Approved direction (Gui, 2026-12-11 — see `docs/research/decision-generic-parser.md`): replace the 3-build
> allowlist with a **generic TLV event walker + unknown-event passthrough**;
> key the few framing decisions off the event-199 version string mapped to
> ~8 eras, and detect them from the file itself wherever the data carries an
> invariant (playlist stride via the `pattern_base`=20480 signature, note
> size, text encoding), as flpkit does; use PyFLP-community as oracle in
> differential tests over ground-truth fixtures per era; treat plugin state
> as opaque bytes, exposing only identity/name/path.
>
> Sources: research report §Summary and §3; <https://pypi.org/project/flpkit/> ;
> <https://pypi.org/project/pyflp-community/2.3.0/>

**ANNOTATION — `[DECISION — APPROVED 2026-12-11]` (fail-soft vs fail-closed):**

> **DECIDED — Gui, voice call 2026-12-11 ~22:05 BRT.** Fail soft on
> unknown builds (warn + partial parse) instead of hard-erroring with
> `UNSUPPORTED_SAVED_VERSION`. Rationale in Gui's words: FL Studio files
> do not change that much from version to version or build to build, so the
> generic approach makes more sense and the per-build blocking should be
> avoided. Reference: deep research report
> the deep research report on generic .flp parser feasibility (Dec 2026)
> — the format envelope (`FLhd` 14 B + `FLdt` event stream) is unchanged
> since the late 1990s and breaking changes are era-banded (~8 eras in 27
> years), not per build; pyflp-community 2.3.0 (10 Dec 2026) parses real FL
> 24.1/25.1/25.2 and 26.x; flpkit's model is "detect, don't assume". Full
> decision record: `docs/research/decision-generic-parser.md`. The repo
> is deliberately fail-closed today; changing that posture is now an
> approved direction — implementation still requires its own work and
> per-era qualification, and production acceptance does not change until
> the generic walker is implemented and qualified.
