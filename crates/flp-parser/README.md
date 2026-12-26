# Rust FLP parser process

The opt-in [shared-decoder compatibility probe](../../docs/research/shared-decoder-research-401.md)
uses the `compatibility-research` Cargo feature and a fixed approved-control
example. It records unqualified observations under explicit hypotheses; normal
parser APIs/protocol and the supported-build list stay unchanged, including when
that feature is compiled. It is not enabled by development desktop packaging.

This is the first product implementation slice after the owner selected Rust
under [ADR-002](../../docs/adr/002-flp-parser-process.md). Its code derives from
the bounded research parser at commit `080e825`. It reads one explicit FLP
read-only, returns the four initial metadata fields plus channel and pattern
counts, pattern names, playlist pattern clips and timing summaries, and the
narrow generator-name field and project facts described below. It keeps typed failure/partial
outcomes tested against the approved thirteen-file corpus.

The executable uses protocol version 1 and schema version 3 as newline-delimited
JSON on stdin/stdout. It accepts `describe`, `healthCheck`, and `parse` methods.
`parse` requires an absolute path, a non-empty `allowedRoots` list of enabled
roots, and an expected size and modified timestamp in milliseconds. Parent
traversal, linked/reparse ancestors or leaves, Windows device paths and
alternate streams are rejected. Authorization and parsing use the same open
file, with guarded ancestors on Windows and descriptor/identity checks on
Linux; other platforms fail closed pending qualification. The result reports
the SHA-256 of the bytes parsed, verified by a second bounded read from that
handle after parsing (`INPUT_CHANGED` on a mismatch). This is an observation
window, not a guarantee of future filesystem freshness. Requests whose schema
version is not 3 receive `UNSUPPORTED_SCHEMA_VERSION`.
The only optional feature list is `["basic-metadata"]`. Every
response carries the request ID; malformed requests receive a fixed error
code. Requests are capped at 64 KiB and responses at 256 KiB. The parser caps
files at 64 MiB (67,108,864 bytes), events at 100,000, and channels at 256.
Event 213 (saved plugin data) may occupy the file budget: opaque state and path
subrecords are skipped by checked lengths, with at most 1024 wrapper subrecords
and unchanged name/vendor text bounds. Other event payloads remain capped at
2 MiB. No plugin state is loaded or returned. Unique saved patterns and returned pattern placements
are each capped at 1024.

## Generic walker, era detection and fail-soft parsing (issue #399)

Following the approved [generic-parser decision](../../docs/research/decision-generic-parser.md),
the production walker is generic: it traverses the whole TLV event stream,
interprets the events it knows, and skips unknown/future events by their
checked lengths instead of refusing the file. Saved plugin state (event 213)
is skipped opaquely by length and never returned; only bounded wrapper
name/vendor text is read, as before.

The saved-version string (event 199) is mapped to a format **era**
(`src/era.rs`, the documented era table): FL1–5, FL6–8, FL9–11.4,
FL11.5–19, FL20, FL21–23, FL2024–2025 and FL2026, plus `UNKNOWN` for
unparseable/future majors. Every result now carries additive `savedEra`
and `buildVerified` fields. The three verified builds
(24.1.0.4225, 25.1.3.4922, 26.1.0.5530) keep their previous field outputs
exactly; only the two additive fields are new.

Unverified builds fail soft instead of returning `UNSUPPORTED_SAVED_VERSION`:

- **Known era, unverified build** — outcome `partial` with an
  `UNVERIFIED_SAVED_BUILD` diagnostic. Framing-stable fields (saved version,
  base tempo, channel count/names, sample references, project facts, plugin
  references) are read when present. Layouts qualified on the FL 2026 era
  representative (patterns, playlist clips, note records, mixer sections,
  automation counts, generator names) also read for other FL 2026-era
  builds; for other eras they stay `unsupported` with their existing
  reasons — no layout is guessed from a version string. Sampler-default
  inference never fires for unverified builds. A contradictory/invalid
  field occurrence poisons only that field (`unavailable`/`unsupported`
  with the specific code plus a warning); the rest of the file still parses.
- **Unknown era** — outcome `partial` with an `UNKNOWN_SAVED_ERA`
  diagnostic. Only framing-independent fields (saved version, base tempo,
  channel count) are read; text is not decoded by guess
  (`TEXT_ENCODING_UNVERIFIED`) and layout fields stay unsupported.
- Structural framing failures (truncated stream, out-of-bounds event
  lengths, channel-count disagreement, resource limits) still fail typed.

The native validation boundary is unchanged in effect for unpromoted builds:
a generic unverified-build reply is discarded wholesale and mapped to the typed
`UnsupportedSavedVersion` result, so nothing unverified is persisted by the
default path. The `compatibility-research` probe keeps its strict exact-profile
admission for hypothesis comparison. See the
[per-era report](../../docs/research/generic-parser-era-report-399.md).

## Explicit era-profile promotion (`era-profile-promotion-v1`)

Adapter 0.1.10 adds the versioned promotion capability required by PP-1/D2 and
the slice-6 design. `describe` advertises `promotionContract:
"era-profile-promotion-v1"` and the immutable `promotedProfiles` registry; the
first registered row is `FL21` profile version 1, exact build `21.2.2.3914`,
era `FL21_TO_23`, with qualified fields `savedVersion`, `baseTempoBpm`,
`channelCount`, `channelNames` and `sampleReferences`. No neighboring build or
FL 22/FL 23/FL 2024 row is admitted, and promotion is never selected by
`FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS`.

A promoted exact-build reply carries an additive `eraProfile` marker:
`contract`, `id`, `version` and exact `build`. It keeps `buildVerified:false`,
emits no blanket `UNVERIFIED_SAVED_BUILD` warning, and leaves unqualified
layout, mixer, playlist, automation and generator fields at their fixed
unsupported/unavailable states. Field poison remains fail-soft per field.
Native validation requires the descriptor capability and exact marker match,
verifies era/build/profile/contract pairings, rejects missing markers,
spoofed versions or verified claims, and accepts the promoted profile by
default (independent of the experimental policy). Snapshot provenance records
`state:"promoted-profile"`, contract, profile id/version, era and exact build;
qualified values use normal extracted/unavailable states without the
experimental partial/unverified badge. Existing verified-build outputs,
unpromoted build behavior and immutable older snapshots remain unchanged.

The approved sanitized public fixture and frozen expectations are
[FIX-FL21-3914.flp](../../fixtures/parser-corpus/FIX-FL21-3914.flp) and
[fl21-3914-expectations.json](../../fixtures/parser-corpus/fl21-3914-expectations.json);
the private raw owner save is never committed, and PyFLP-community (GPL-3.0) /
flpkit remain test-time oracles only. See the
[verification record](../../docs/review/pp3-slice-6-fl21-verification-20261219.md),
[approval packet](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md) and
[owner decisions](../../docs/review/owner-decisions-20261219.md).

The native `supervisor` module implements the process-transport slice. A trusted
native caller supplies the absolute executable path, input fingerprint, and
allowed roots; renderer input cannot select an executable or command arguments.
One supervisor owns one child and sends one request at a time, with bounded
64-KiB requests, 256-KiB replies, and at most 256 roots per request. Its default
deadline is ten seconds and its default process lifetime is 256 completed
requests. Both are configurable within fixed limits. Pipe writes and reads run
on one owned worker so a child that stops reading cannot block the caller past
the request deadline. Cancellation, timeout, malformed replies, and transport
failures retire the child without replaying the request. Subsequent requests can
start a replacement after the previous process is stopped and reaped. Explicit
shutdown and dropping the supervisor release the child and worker. Windows
launches hide the console window.

The transport checks protocol/schema versions, correlation IDs, mutually
exclusive result/error envelopes, and bounded rejection-code syntax. Successful
result objects remain untrusted: application integration must validate their
field semantics, capabilities, fingerprint, and current file/root revisions
before persistence. Raw subprocess stderr is discarded rather than captured or
logged; transport errors use fixed categories with no paths. OS process startup
and termination are outside the request timer, and this slice does not qualify
memory/CPU limits or descendant-process containment. Only the trusted parser
executable is supported.

Issue #234 includes this executable in the separate unsigned Windows desktop
development package. Native lifecycle checks cover fixed installed resolution,
validated health/capabilities, reuse, rejected requests, abrupt child exit and
recovery, explicit shutdown, missing-binary containment and reinstall. The host
owns the supervisor; the renderer receives no process permission. The native
`process_id` accessor observes ownership, not liveness or termination authority.

This crate is not yet wired to scanner analysis jobs. The existing
filesystem-only scan path continues to avoid FLP content reads. Metadata
persistence, app integration, richer compatibility, resource qualification and
production distribution remain gates in ADR-002.

## Initial native result validation

Adapter 0.1.3 adds paired `mixerInsertCount` / `mixerInsertNames` and descriptor
caps `maxMixerInserts` / `maxMixerInsertCandidates` (512 each). Protocol 1/schema 2
stay unchanged. Approved F18-F21 qualify only FL Studio 26.1.0.5530's complete
18-record section: sixteen ordinary positions 1-16, excluding Master/Current
positions 0/17. `savedInsertId` means position within that save, not a persistent
ID across edits. Counts describe explicit saved records, not usage or audibility.

The independent bounded observer requires contiguous entry, complete record
ordering/roles and qualified termination at file end. It borrows opaque payloads,
charges candidates before filtering (including rejected/special records) and
keeps only bounded names. Duplicate labels remain separate identities. Omitted
names stay unavailable; no default labels or zero counts are invented. Other
builds/layouts, invalid text/binding, repeated sections and limits return fixed
states for both fields, never a partial list. Text remains bounded by 4095 UTF-16
units / 12285 UTF-8 bytes; JSON escaping also counts against selected output.

Full native validation requires advertised fields/caps together, coverage
`explicit-saved-mixer-insert-records`, exact ordinary IDs/count, strict shapes and
matching aggregate states. Invalid advertised data rejects the complete reply;
initial-only callers and descriptors without the pair keep their earlier
behavior. The typed `mixer_inserts()` getter exposes selected names explicitly,
without automatic logging/serialization. Storage selection and Library display
follow in a separate slice; existing immutable snapshots are unchanged.

See [approved qualification](../../docs/research/parser-mixer-inserts-298-result.md)
and [field contract](../../docs/review/mixer-inserts-296/README.md). Genuine corpus
replies pass supervised/full typed validation; constructed mutations test refusal
and bounds without qualifying additional layouts. Broader G6 remains open.

The `validation` module adds a typed projection of the initial five fields:
saved version, base tempo, channel count, channel names and raw sample
references. A validated descriptor must identify the selected adapter/version,
advertise each initial field once, and stay within the parser's resource
ceilings. `validate_reply` consumes an envelope-checked supervisor reply and
checks field forms, tempo/count ranges, list lengths and per-channel inference
method/confidence. Missing per-channel values stay missing; mixed stored and
inferred names keep their individual provenance. Text is bounded by 4095
UTF-16 code units (the source's 8192-byte limit including its terminator),
allowing valid Unicode output larger than 8192 UTF-8 bytes.

The returned fingerprint must match the requested size/mtime and contain a
lowercase SHA-256 digest. If the caller independently knows a digest, that must
match too. Without an independent digest, hash shape validates the protocol
claim; it does not independently prove the parser read those bytes. The native
caller supplies captured/current root and file IDs, revisions, enablement and
fingerprints. A changed observation discards the result. These observations
must come from native authority, not parser or renderer input; integration
still needs a freshness recheck in the eventual publication transaction.

Complete/partial metadata and fixed failed/unsupported/rejected categories are
distinct. Diagnostics retain only the known unsupported-event category, up to
1024 entries and never more than the declared event count. Unrecognized codes
fail closed. Unknown fields and the currently unvalidated pattern, generator
and playlist/timing extensions are discarded from the initial projection.
Validated metadata has no automatic Debug/Serialize implementation because
names and raw references can contain private text. Raw references are neither
resolved nor read. The development package uses descriptor validation for
lifecycle checks only. Project reply validation has no scanner/application
publication call site, renderer command or persistence effect. Application
integration remains a separate slice.

## Saved pattern note records

Adapter 0.1.2 advertises additive `patternNoteCounts` on protocol 1/schema 2.
Independent approved [F16/F17](../../docs/research/parser-pattern-notes-290-result.md)
qualify exact build 26.1.0.5530: counts 3/2/4 include ordinary, slide and step
records across channels once per saved pattern, independently of Playlist use.
No audible-note total, pitch, flags, position, length or per-note array is returned.

Only the contiguous initial event-65 ID / event-224 payload series is bound.
Before the series, only header event kinds independently observed in the F16
genuine save/candidate pass. The registration header removed during sanitation
is skipped without copying or returning it; it cannot restore later authority.
Any interruption ends authority permanently; later property IDs cannot restore
it. An unbound payload invalidates the whole summary. Duplicate payloads are
unsupported even when identical. A missing payload is unavailable, including
the GUI-empty F17. Zero-length and non-24-byte-multiple payloads are unqualified.
Other saved builds keep an unsupported field without losing existing metadata.

The summary carries `coverage: stored-pattern-note-records`. All extracted
entries use `value`; incomplete entries use `items` and fixed reason
`PATTERN_NOTE_COUNTS_INCOMPLETE`, unavailable unless any entry is unsupported.
Entries are sorted by saved ID and retain individual states. Global build,
binding, missing-pattern and limit failures have no entries. Whole parse failure
keeps its existing failed outcome.

Advertised positive ceilings are `maxNoteRecordsPerPattern: 65536` and
`maxNoteRecordsTotal: 262144`. Borrowed slices are counted using checked lengths;
every candidate charges a ceiling of payload bytes / 24 before classification,
including duplicates, malformed and unbound candidates. No records are traversed
or allocated. Existing file/event/pattern/output/deadline limits remain intact.
These are safety bounds, not performance qualification.

Full typed validation selects the field only when advertised with both limits
and pattern IDs/names. It checks exact shapes, literal coverage, fixed reasons,
verified build, ordered matching IDs, positive integer counts and checked totals.
Zero counts are rejected while explicit-zero encoding remains unqualified.
Malformed advertised fields reject the result; unadvertised extensions are
discarded. Matching adapter-version checks remain exact and initial-only
validation remains usable. Typed accessors retain counts/states only, without
automatic serialization. Storage and Library projection are a separate slice;
no native authority, command, sample read, filesystem grant or migration is added.

## Ordinary pattern note sequences

Adapter 0.1.4 added optional `patternNoteSequences` and full typed validation;
0.1.5 promotes the clean F31-F38 pilot observations alongside F24-F30.
These qualify a deliberately narrow ordinary-note subset in exact
build 26.1.0.5530 at 96 PPQ. Records retain source ordinal, explicitly resolved
channel index, numeric saved key, pattern-local start/duration ticks and raw
stored velocity byte. No MIDI mapping, pitch name, percentage conversion or
seconds is inferred. The implementation accepts only observed keys 60/62/64/67,
starts 0/24/48/96, lengths 24/48/96, velocity bytes 74/89/128, ordinary flags and the
unchanged remaining record bytes. Other values/kinds refuse the entire pattern;
qualified siblings and existing counts remain independently available.

Channel resolution uses unique saved declarations within the same file, never
the raw saved word as a list index. Only the qualified one/two-channel ID set
and built-in Sampler target are accepted. Sparse/deleted IDs, unknown targets,
other PPQs, slide/step records and unfamiliar layouts remain unsupported.
Missing payloads remain unavailable rather than an extracted empty sequence.

The descriptor must advertise sequences together with counts, patterns, project
facts and three positive bounded caps: 512 detailed records per pattern,
1,024 candidate records total and 128 KiB serialized detail data. Every payload
charges the candidate budget, including refused/duplicate/malformed records.
Detail refusal does not reduce the existing count limits. Oversized detail data
is replaced as a whole by a fixed limit state; the final 256 KiB wire limit
still applies, including the outer envelope. No clipped sequences are emitted.

Full validation checks exact shapes/states, advertised limits, qualified values,
pattern order, count/cardinality agreement, ordinals and channel bounds. Invalid
advertised details reject the reply; descriptors without this extension keep
their earlier projection. Typed accessors have no automatic Debug/Serialize.
Immutable storage and Library display are delivered through PR378/380. The
client applies the same qualified numeric sets; old snapshots are not rewritten.
The six clean pilot cases retain complete source-ordered records, including
the descending saved chord order and renumbered same-save channel binding.
N09's raw velocity 90 and N15's unexplained byte19 remain unqualified and refuse
the complete pattern. Stored counts survive both refusals. See the
[pilot promotion review](../../docs/review/note-pilot-395/README.md) for tests and
the remaining installed validation. No new build, PPQ, articulation or conversion
is qualified by this expansion.

## Project facts

Issue #232 adds `projectCreatedLocal` (the embedded creation date with an
unspecified local timezone), `flStudioTimeSpentMs` (FL Studio's saved counter),
and optional `filesystemCreatedAtMs` from the authorized file handle. The
embedded project creation date is separate from the filesystem creation date.
Missing, malformed or repeated project-info records keep explicit states;
neither date nor time spent is guessed. The counter is never tracked work or
automatically summed across project versions.

`pluginReferences` retains bounded top-level saved class names and, for
recognized Fruity Wrapper metadata records, factory name/vendor strings.
Sampler defaults remain inferred; malformed/unknown metadata stays unsupported.
Plugin paths/state are skipped and never returned or loaded. This is a saved
reference list with incomplete nested-plugin coverage, not an installed-plugin
inventory or general VST compatibility claim.

`playlistPatternSpanBars` adds a low-confidence bar-span estimate on the same
verified 96-PPQ, 4/4 pattern-clip layout as nominal seconds. Whole-arrangement
span uses the maximum clip end, including overlap/gaps; it is not a sum of
clip lengths or a rendered song duration.

`validate_project_reply` adds a separate full typed projection containing these
facts, authoritative request size/modified time, plugin references and checked
arrangement end/bars/seconds. It preserves the initial validation and freshness
checks, recomputes the maximum clip end and estimate formulas, and drops
unrelated JSON. It requires an advertising descriptor. The initial-only
`validate_reply` remains unchanged for its callers. No scanner/UI integration
is enabled. [Format evidence and limits](../../docs/research/parser-project-facts-232.md)
distinguish constructed tests from independent GUI compatibility qualification.

`channelCount` is `extracted` only after the bounded channel-event walk agrees
with the FLP header. A malformed file has a typed `failed` count, and an
unverified saved build has an `unsupported` count. The approved valid projects
each have one channel. Arrangement length and plugin details need separate,
pre-registered fixture coverage before they are claimed.

`channelGeneratorNames` reads a type-2 channel's own saved class on
26.1.0.5530. For Fruity Wrapper it selects the hosted name from the same
channel's event 213. The name and vendor records in wrapper versions 8, 10
and 12 use checked lengths. A missing name, duplicate class, ambiguous type
or malformed wrapper produces an unsupported entry for that channel.
A type-0 channel with an explicitly empty class retains its inferred Sampler
label. Editable labels and mixer slots cannot supply an instrument name.

The full validator checks extracted instrument names against validated saved
plugin names, channel count, item order and aggregate provenance. The desktop
and client preserve previously stored instrument details. New analysis uses
parser version 0.1.7. Existing snapshots retain their original evidence.

The owner approved the exact sanitized two-channel F14 file for corpus
inclusion on 2026-09-29. Its ordinary test checks the class and editable
label separately; it does not establish broader compatibility.

The `patternCount` extension counts distinct saved pattern IDs for
26.1.0.5530. That build repeats IDs for note and property sections; repetitions
do not add patterns. When no IDs are stored, the count is `unavailable` with
`PATTERN_DATA_NOT_STORED`, because the GUI can display an implicit empty
`Pattern 1`. Other currently supported builds receive `unsupported` for this field.
The [GUI validation](../../docs/research/parser-pattern-count-184-result.md)
verified three patterns and four playlist placements. The owner approved the
exact sanitized F13 fixture on 2026-09-29, as recorded in the corpus manifest;
PR #185 merged its ordinary corpus test.

`patternNames` reads stored names for that same 2026 build. Its extracted
`value` is an array ordered by saved ID, with entries shaped as
`{"patternId":1,"name":{"status":"extracted","value":"Fixture Pattern A"}}`.
If any name is missing, the field is `unavailable` with
`PATTERN_NAME_NOT_STORED`; `items` retains each ID and its individual name
status. No default name is invented. No stored IDs means
`PATTERN_DATA_NOT_STORED`; supported 2024/2025 builds return `unsupported` with
`PATTERN_NAMES_UNVERIFIED_BUILD`. Identical repeated names are accepted;
conflicting names, malformed UTF-16, and names outside a pattern context fail
with typed codes. Text uses the existing 8192-byte limit and response limits
remain in force. This field does not describe pattern notes or playlist length.

Issue #263 carries both advertised pattern fields through full typed validation
into the application's bounded immutable projection and authorized Library
details view. Count/ID/name relationships and playlist references are checked;
unknown extensions are discarded. Older saved projections without patterns
remain readable without reparsing. See the
[Library patterns review](../../docs/review/library-patterns-263/README.md).

`playlistPatternClips` reads event-233 pattern placements only for the exact
2026 build validated by the [F13 playlist study](../../docs/research/parser-playlist-188-result.md).
The extracted value is an array in saved record order, with entries like
`{"patternId":1,"startTick":0,"lengthTick":384,"trackToken":499}`.
Ticks and the track token are raw stored values; no bar number or track number
is inferred. F13 has A, A, B, C at ticks 0, 384, 768, and 1152, each 384
ticks long. The approved 2026 minimal projects have empty saved arrangement
payloads and return an extracted empty array. An absent payload is
`unavailable`. Other supported builds and unfamiliar layouts, clip kinds,
references, or multiple arrangement payloads return `unsupported` for this
field. The parser recognizes a non-pattern item by its low index when it
resolves to a unique type-4 audio channel with a saved sample reference or
a unique type-5 automation channel with one structurally verified curve.
These items use none of the 1024 returned pattern slots and cannot extend
the pattern endpoint. Exceeding the pattern budget suppresses the four
playlist facts while preserving independent metadata. The 2 MiB interpreted
event bound and checked endpoint arithmetic still apply.

`playlistPatternEndTick` is the greatest saved pattern-clip start plus length,
not a sum of clips. The approved F13 arrangement ends at tick 1536. An empty
saved pattern playlist reports `unavailable`, because it has no pattern-clip
end. Unsupported playlist layouts keep their field-level reason.
`playlistPatternNominalSeconds` is an `inferred`, low-confidence conversion
using the saved base BPM and the verified 96-PPQ, 4/4 timing layout. F13 yields
about 7.385 seconds if its base tempo stays constant. This is a nominal span
through the pattern clips, not the song's rendered length: tempo automation,
other clip kinds, and sound tails are outside this calculation. Unknown PPQ or
meter remains `unsupported`; missing base tempo is `unavailable`. See the
[timing evidence](../../docs/research/parser-extent-190-result.md).

The corpus tests read the exact approved fixtures under `fixtures/parser-corpus/`.
The repository privacy check validates their allowed paths and SHA-256 values;
the parser tests verify fields, typed failures, source-byte preservation, and
the process protocol. Supervisor tests also run a real parser exchange and
stdlib-only subprocess fault fixtures for crashes, stalls, blocked stdin,
oversized/truncated replies, cancellation, stderr flooding, process recycling,
and shutdown. The fault executable is compiled once per test run with the pinned
`rustc` into an independent temporary directory. It has no product parser or
input-file authority. The test command is:

```powershell
cargo test -p fruitboard-flp-parser --locked
```

## Fuzz target (`tests/fuzz_parse_bytes.rs`)

The deterministic structured-mutation target behind the `SECURITY.md`
parser-fuzzing promise. It runs on the pinned stable toolchain as an
ordinary integration test — no nightly, no `cargo-fuzz`/libFuzzer, no new
dependency. Each run feeds every `*.flp` fixture plus small constructed
streams through a fixed-seed PRNG mutator (bit flips, splices,
truncation, header/length corruption) and asserts `parse_bytes` never
panics, finishes each input within a generous wall-clock bound, and keeps
`eventCount`, channel/pattern counts, playlist clips and serialized
output inside the documented ceilings.

```powershell
cargo test -p fruitboard-flp-parser --locked --test fuzz_parse_bytes -- --nocapture
FLP_FUZZ_CASES_PER_SEED=500 cargo test -p fruitboard-flp-parser --locked --test fuzz_parse_bytes -- --nocapture
```

`FLP_FUZZ_SEED` (default `0x9e3779b97f4a7c15`) and
`FLP_FUZZ_CASES_PER_SEED` (default 25) make any case reproducible: a
failure prints seed name, case index, input length and SHA-256. Report
sessions as duration/corpus/findings, never as "fuzzed clean".

Coverage honesty: seeds are constructed bytes only. The corpus fixtures
are approved synthetic saves and byte-derived robustness fixtures; the
genuine pilot-build saves (CB26/CB25) are not collected, and no
genuine-save coverage is claimed. A retained crash fixture must likewise
be minimized constructed bytes with approved provenance — never a
genuine save. This target has no coverage guidance; it complements, not
replaces, the fixed corpus and boundary tests above. It runs inside the
existing `flp-parser-portable` CI job via `cargo test`; there is no
separate fuzz job, because a `cargo-fuzz`/nightly job cannot run on the
pinned stable toolchain the project builds with.

## Saved native Automation Clip counts

The adapter advertises `automationCounts` through Describe. Successful
extraction returns integer `objectCount` and `pointCount` together. The
[recognition study](../../docs/research/automation-recognizer-324.md) records
the exact FL Studio 26.1.0.5530 / 96 PPQ layout and its independent controls.
Adapter 0.1.9 counts unique Automation Clip definitions in a complete
mixed Channel Rack. Every clip must have one verified curve record. Points
are bounded by the existing event and file size limits. Zero is qualified
for a single empty Sampler with an empty Playlist.

Other supported builds and unfamiliar layouts report `unavailable` with a
fixed reason. Basic metadata remains independently available. The native
validator checks the field shape, build, channel count and numeric bounds
when the capability is advertised. The Library displays the total saved
definitions and control points. A clip contributes once even if the Playlist
uses it multiple times or has no placement for it. Parameter targets and
event automation are outside this field's coverage.

### Per-clip automation details

Adapter 0.1.11 introduced `automationDetails` through Describe, with coverage
`stored-native-automation-clips`. Protocol schema 3 calls the stored event-203
clip label `clipLabel`; it remains inert text and is never parsed into a
channel or parameter reference. For the same qualified layout the field lists
saved Automation Clips in order (`clipIndex` is the zero-based source position;
gaps are preserved when a malformed clip is omitted): absent labels stay
`unavailable`, and labels containing display-spoofing control/format characters
withhold only that label as `unsupported` with `AUTOMATION_TARGET_LABEL_UNSAFE`
while sibling clips survive. A malformed clip detail is omitted without
discarding valid siblings; if no valid detail remains, the field stays
`unavailable`. The field also returns the verified editable point count and
fixed `unsupported` states for parameter binding
(`AUTOMATION_TARGET_BINDING_UNVERIFIED`) and Playlist placements
(`AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED`). No placement count is computed or
claimed for any file; a placement remains a visible, nonempty Playlist
rectangle, whose saved-record grammar is still unverified. Unqualified builds
and layouts make the field `unavailable` with
`AUTOMATION_DETAILS_UNVERIFIED_BUILD` or `AUTOMATION_DETAILS_UNVERIFIED_LAYOUT`;
an extracted empty list requires the same complete recognized empty set as the
zero counts. Immutable storage retains the validated projection next to
`automationCounts`. Schema-2 snapshots with `target` remain readable as
immutable history; reads do not rewrite their stored JSON. A source rename or
freshness change removes the current snapshot pointer until new analysis
publishes a recomputed label.
