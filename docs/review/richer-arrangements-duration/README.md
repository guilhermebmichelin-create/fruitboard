# PP-3 slice 4 design: richer arrangements and duration

Status: **Spec for review; no parser implementation and no new fixture
approval.** This is PP-3 slice 4 of the owner-ordered list decided on the
2026-12-16 11:47 BRT voice call and recorded in
[owner decisions](../owner-decisions-20261216.md) and
[owner-open-questions](../owner-open-questions-20261215.md):
(1) automation targets/curves/placement, (2) MIDI summaries, (3) mixer
effects/routing/nested plugins, (4) richer arrangements/duration, (5)
generator names for other eras. One field-backed slice at a time with
preregistered genuine fixtures. Planning source: `35ce6c05`.
Related issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399).
Parent evidence: [field reliability](../flp-intelligence-readiness/field-reliability.md),
[gap ledger](../flp-intelligence-readiness/gap-ledger.md) (G3/G6),
[FLP parser boundary](../../../FLP_PARSER.md) (Duration estimation),
[parser crate](../../../crates/flp-parser/README.md) (Project facts),
[era mapping](../../../crates/flp-parser/src/era.rs),
[playlist study](../../research/parser-playlist-188-result.md),
[extent study](../../research/parser-extent-190-result.md),
[project facts](../../research/parser-project-facts-232.md),
[per-era report](../../research/generic-parser-era-report-399.md),
[cross-build collection](../cross-build-399/README.md),
[corpus manifest](../../../fixtures/parser-corpus/manifest.md).

The companion [controlled fixture preregistration](arrangement-duration-fixture-preregistration.md)
turns the first-profile single-arrangement baseline, multi-arrangement,
audio, tempo and meter cases into five Gui-owned exact-approval slots. It does
not approve fixture bytes or authorize implementation.

This PR adds the design and the fixture preregistration only. Parser
extraction, native validation, immutable storage and Library display are a
separate later step and are explicitly out of scope here. No FLP bytes are
added or changed by this PR. Readiness audit (2026-12-21): all five new
`26.2.2.5885` slots remain unfilled and the parser still has no slice-4
implementation for the amended profile; see the
[fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md).

## Owner outcome

After a new analysis, a project with saved Playlist arrangements could show
which arrangement is current, how far its pattern clips reach, and an
explicitly estimated length in bars and nominal seconds. The display would
make clear that the number is a pattern-clip span under a stated tempo and
meter assumption, not a finished song duration. Unknown, ambiguous or
unqualified layouts would stay explicitly unknown instead of guessed. The
first step is to qualify the saved multi-arrangement grammar and the
duration inputs against deliberately made projects in the matching FL
Studio build, then add parsing and Library display separately.

## Scope

Slice 4 covers **saved arrangement structure and pattern-span duration
only** in the exact build **26.2.2.5885 at 96 PPQ** (profile amended by Gui
on 2026-12-20 from `26.1.0.5530`): per-arrangement pattern-clip endpoints,
current versus longest arrangement selection, and low-confidence bars and
nominal seconds under a constant base tempo. It builds on the delivered
`playlistPatternClips`, `playlistPatternEndTick`,
`playlistPatternNominalSeconds` and `playlistPatternSpanBars` without
changing their meaning.

Covered inputs (read-only span inputs, never rendered audio):

- Pattern-clip records in each saved arrangement payload.
- Saved PPQ from the file header with the verified 96 value.
- Saved base tempo in BPM.
- Saved time-signature numerator and denominator events where the GUI shows
  a non-default meter.
- Saved arrangement count and the GUI-visible current arrangement.

Out of scope for this slice, remaining `unsupported`/`unavailable`:

- Audio clips, automation-clip placements, markers, muted clips, clip
  offsets beyond stored start and length, loop or selection ranges, release
  tails, export settings and anything a listener hears.
- Tempo automation and time-signature automation. The nominal conversion
  assumes one constant base tempo; any tempo change refuses the nominal
  fields while the raw tick endpoint stays independently available.
- Decoded musical meaning: bar numbers as musical positions, downbeat
  alignment, groove, swing, humanization and audible-note totals.
- Event automation, initial-controller values, MIDI note and controller
  values, mixer records, plugin state decoding, installed-plugin
  inventory, sample resolution and production activation. Those are other
  slices with their own gates.

## Source structures

All statements below are bounded by the approved corpus and the cited
research; nothing here is a general FLP specification.

### Envelope, era and fail-soft walker

- The envelope (`FLhd` 14-byte header plus `FLdt` event stream) is walked
  as a generic TLV stream with checked lengths. Unknown or future event
  IDs are skipped by their checked length; they never abort the walk.
  Framing errors (truncated stream, out-of-bounds lengths, channel-count
  disagreement) still fail typed.
- Era is detected from the event-199 saved-version string
  (`crates/flp-parser/src/era.rs`): text is UTF-16LE from FL 11.5 on;
  event 172 is the four-byte extended-ID escape from major/minor/patch
  tuple 25.2.3 on, and classic dword framing before it; playlist stride is
  era-banded and detected from the file where the data carries an
  invariant. Era selects framing only; it never qualifies a field.
  Unverified builds warn with `UNVERIFIED_SAVED_BUILD` or
  `UNKNOWN_SAVED_ERA` and parse partially; per-field layouts outside the
  qualified build stay `unsupported` or `unavailable` while verified
  metadata remains readable. Current raw generic parsing applies FL2026-era
  layout observers to other major-26 builds such as `26.2.2.5885` and emits
  unverified partial values; default native validation discards them,
  experimental promotion is not qualification, and no slice-4 field exists
  yet (see the
  [readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md)).
- PyFLP-community (2.3.0) and flpkit (0.9.0) are **test-time differential
  oracles only**. They are never embedded, never a dependency, and never
  ground truth. GPL isolation stays unchanged. GUI observation is the
  ground truth; oracle agreement is corroboration, never authority.
- Plugin state (event 213, decimal 0xD5) stays opaque by design: skipped by
  checked lengths, with only identity/name/path exposed elsewhere. It is
  not an arrangement or duration source. Audio bytes carried inside plugin
  state stay undecoded with the rest of that blob.

What is **not** established: how multiple arrangement payloads are framed
outside the one verified single-arrangement layout, which saved bytes mark
the current arrangement, how audio-clip records are framed, how tempo or
meter changes are stored, or how track tokens map to normalized track
numbers. No multi-arrangement, audio-clip, tempo-change, or alternate-meter
byte has GUI-registered ground truth in the current corpus. A controlled
per-shape differential (the target-build single-arrangement
`ARR-SINGLE-CONTROL` baseline, a positive pattern-only multi-arrangement
fixture, and separate audio, tempo and meter refusal controls) is required
before any extraction, and rendered seconds stay out of scope until their
own gate qualifies them.

### Current span baseline (qualified narrow layout only)

- F13 carries one event 233 payload of 352 bytes: four consecutive 88-byte
  records at ticks 0, 384, 768 and 1152, each 384 ticks long, all with raw
  track token 499. The greatest start plus length is tick 1536. The parser
  reports the saved pattern ID, raw start, raw length and raw track token
  per record, in saved record order, with duplicate placements kept.
- Empty saved arrangement payloads (F11, F12) report an extracted empty
  clip list. An empty list has no pattern-clip end: `playlistPatternEndTick`
  is `unavailable` with `NO_PLAYLIST_PATTERN_CLIPS`.
- The bar and nominal-second fields divide the verified endpoint by 384 on
  the verified 96-PPQ and 4/4 layout and convert ticks with the saved base
  BPM. F13 at 130 BPM yields about 7.385 seconds. Both estimates carry
  `inferred` status, `low` confidence and an explicit method name. They are
  a nominal span through pattern clips, not a rendered length.
- The span is the maximum clip end, never the sum of clip lengths. Overlap
  and gap handling is pinned by constructed in-memory cases, not by extra
  GUI ground truth. Summing lengths to get duration is explicitly refused.

### Class boundaries (what a duration summary must not conflate)

| Input | Span role | Must never be confused with |
| --- | --- | --- |
| Pattern-clip start plus length | Only qualified span input | Summed clip lengths |
| Repeated pattern placements | Count once per definition for identity; each occurrence keeps its own endpoint for the maximum | Multiplied tallies or summed lengths |
| Automation-clip placements | Slice 1 scope | Pattern-clip endpoints |
| Audio-clip records | Unqualified; never a pattern endpoint | Pattern-clip endpoints |
| Markers, muted clips, loop ranges, tails | Unqualified display or playback concepts | Stored endpoints |
| Mixer insert records | Mixer scope | Arrangement binding |
| Note and controller records | Pattern content scope | Playlist endpoints |
| Plugin-state bytes | Opaque by design | Audio length or tempo data |
| Saved time counter | FL Studio saved observation | Measured productive work or parsed duration |
| Filesystem times | Native held-source authority | Embedded creation date or duration |

## Per-era coverage

Only framing inherits per era, and only after a genuine save verifies the
era. Field support stays per-field with its own per-era checklist.
Promotion is an explicit versioned capability, not an environment flag.
No era gains arrangement or duration support from this design PR.
Implemented era mapping: `crates/flp-parser/src/era.rs`; documented
breaking changes: [FLP_PARSER.md](../../../FLP_PARSER.md) era table.

| Era (implemented mapping) | Arrangement-relevant framing | Corpus status for arrangements and duration |
| --- | --- | --- |
| FL 1-5 | 28-byte playlist stride; single-byte text never decoded by guess | Not tested; no genuine save |
| FL 6-8 | 28-byte stride; channel and mixer volume scale change grants no level semantics | Not tested; no genuine save |
| FL 9-11.4 | 32-byte stride; single-byte text never decoded by guess | Not tested; no genuine save |
| FL 11.5-19 | 32-byte stride; all text UTF-16LE except the version event | Not tested; no genuine save |
| FL 20 | Multiple arrangements; playlist tracks counted down from 499, not 198 | Not tested; owner projects exist, inventory thread owns discovery |
| FL 21-23 | 60-byte stride; era framing per implemented mapping | Not tested; owner projects exist, inventory thread owns discovery |
| FL 2024-2025 | 80-byte stride; event-172 escape from 25.2.3; event-ID relocations in that era | Representatives 24.1.0.4225 and 25.1.3.4922 verified for existing metadata only; arrangement span unqualified there; 25.2.4.5242 pending |
| FL 2026 | 88-byte stride; clip offsets in ticks; escape framing applies | Representative 26.1.0.5530 verified for single-arrangement pattern span only; multiple arrangements, audio clips, tempo changes and alternate meters unqualified; installed first-qualification profile amended to `26.2.2.5885` by PR #653 (pending fixture gate); 26.1.1.5547 pending |
| UNKNOWN era | Text not decoded by guess; layout fields unsupported | No support by definition |

Pre-11.5 text encoding is undecided, so arrangement names and any other
arrangement-adjacent text from those eras stay `TEXT_ENCODING_UNVERIFIED`
instead of decoded. Era boundaries the sources disagree on are detected
from the file, never stated as fact. The era inventory thread reported
2,938 owner files (FL20 632, FL21 853, FL2024 675, FL2025 455, FL2026 289,
FL12 34; no FL22 or FL23 saves exist because Image-Line skipped those
numbers and 21.2.2 and 21.2.3 are the FL22 and FL23 projects). Those counts
are discovery context only; no inventory file is a fixture and no PC
re-search is authorized by this PR.

## Extraction rules (for the later implementation slice, not this PR)

1. Require the qualified profile before any arrangement or duration value:
   exact build `26.2.2.5885`, FL2026 era, header format 0, header PPQ 96,
   single complete channel section with header channel-count agreement,
   unique saved IDs, and a layout demonstrated by an approved fixture. The
   historical `26.1.0.5530` corpus, including F13, qualifies only the
   single-arrangement ordering for that historical build; it does not
   establish the `26.2.2.5885` layout. For `26.2.2.5885`, the preregistered
   `ARR-SINGLE-CONTROL` target-build fixture must first demonstrate the
   single-arrangement layout and qualify its raw pattern endpoint; the
   two-pattern-arrangement layout is recognized only after its separate
   `ARR-MULTI-PATTERN` positive fixture in `fixture-plan.md` passes that
   gate. `ARR-TEMPO-REFUSAL` and `ARR-METER-REFUSAL` may rely only on the raw
   pattern endpoint qualified by `ARR-SINGLE-CONTROL` in the target build,
   never on historical F13. Any unqualified or deviating layout yields
   `unsupported` with a fixed reason; basic metadata stays readable. Other
   builds and eras yield `ARRANGEMENT_DETAILS_UNVERIFIED_BUILD` without
   guessing.
2. Summaries report per-arrangement raw endpoints and explicitly estimated
   bars and nominal seconds only. Clip interiors (audio bytes, automation
   curves, note content, marker text) stay opaque and are never allocated
   as duration objects. Opaque blobs are skipped by checked length with
   reviewed per-blob and total ceilings; their bytes are never decoded,
   displayed, logged or synced.
3. Ordinary pattern clips are the only span inputs. A scope containing any
   unqualified record kind (audio clip, unknown clip kind, an arrangement
   payload outside the qualified single- or two-arrangement layout, tempo or
   meter change, unfamiliar track token or reference) reports that scope as
   `unsupported`, while qualified sibling scopes and existing pattern
   metadata remain independently available. No partial numeric summary is
   ever emitted for a refused scope. The maximum endpoint rule is preserved:
   the span is the greatest start plus length, never the sum of lengths.
4. Zero requires a complete recognized empty-arrangement rule in a
   qualified layout (its own gate, not claimed here), never an absent
   record, an empty Playlist alone, ambiguity or bounds exhaustion. An
   empty clip list has no endpoint and no nominal seconds or bars. Every
   other zero-like case stays `unavailable` or `unsupported`, never
   extracted zero.
5. Effective duration defaults to the GUI current arrangement when the gate
   qualifies a current-arrangement marker; otherwise it uses the longest
   non-empty arrangement when exactly one maximum exists. A current selection
   backed by a qualified stored marker is `extracted`; a longest-extent
   fallback is `inferred` with method `longest-non-empty-arrangement-fallback`
   and `low` confidence, never sealed as extracted. Ties, unknown current
   markers and empty-only sets stay explicitly unknown with fixed reasons. A
   later manual override is out of scope here and must never be stored as an
   extracted value.
6. Fail soft throughout: unknown events skipped by checked length; one
   contradictory or invalid occurrence poisons only its field, never the
   whole file; older snapshots without the new field stay missing-result,
   never backfilled. Per-field provenance follows the shared
   status and provenance contract: manual data stays visually distinct from
   extracted data, and no extracted seal is put on an inference.

## Proposed contract (for the later slice, not implemented here)

Additive detail field alongside the unchanged playlist and project-fact
fields, under protocol 1 and schema 2 with an adapter-version bump at
implementation. An unadvertised field is `unsupported`, never an empty
summary. Every non-failed summary carries an explicit coverage string.
Example shape only (constructed, not observed; counts illustrative):

```json
{
  "status": "inferred",
  "method": "arrangement-pattern-span-summary",
  "confidence": "low",
  "coverage": "stored-arrangement-pattern-spans",
  "value": {
    "arrangements": [
      {
        "arrangementIndex": 0,
        "isCurrent": { "status": "unavailable", "reason": "ARRANGEMENT_CURRENT_UNVERIFIED" },
        "patternEndTick": { "status": "extracted", "value": 1536 },
        "spanBars": {
          "status": "inferred",
          "value": 4.0,
          "method": "pattern-clip-span-at-verified-meter",
          "confidence": "low"
        },
        "nominalSeconds": {
          "status": "inferred",
          "value": 7.385,
          "method": "constant-base-tempo-over-pattern-clips",
          "confidence": "low",
          "assumptions": ["tempo remains at base BPM", "only verified pattern clips define span"]
        }
      }
    ],
    "effective": {
      "status": "inferred",
      "value": { "arrangementIndex": 0 },
      "method": "longest-non-empty-arrangement-fallback",
      "confidence": "low"
    }
  }
}
```

The outer summary is `inferred` because it contains estimated fields, while
each nested field keeps its own provenance: `patternEndTick` stays
`extracted`, `spanBars` and `nominalSeconds` are `inferred` with explicit
methods, `isCurrent` stays `unavailable` while unverified, and a
longest-extent fallback for `effective` is `inferred` rather than an
extracted current-arrangement marker. When the gate qualifies a stored
current-arrangement marker, `effective` is `extracted` with that marker
instead. Decoded audio lengths, tempo curves, meter-change positions,
marker-bound sections, muted-clip filtering, tail estimates, per-track
bindings, stable cross-edit arrangement IDs and rendered song seconds are
explicitly **absent** from this shape until their own gate qualifies them. The
fixed-reason table (final codes at implementation review) must at least
distinguish: unverified build or era, unverified arrangement layout,
unverified current-arrangement marker, unverified clip kind, unverified
tempo or meter input, clip data not stored, text encoding unverified, limit
exceeded, and the existing failed-file outcome. `arrangementIndex` is the
zero-based position in the qualified saved section, scoped to that save; it
is not a persistent cross-save identity.

## Acceptance criteria

1. Fixture gate in `fixture-plan.md` is satisfied: preregistered recipes,
   matching-build GUI oracles recorded before byte inspection, reopen
   without saving with unchanged hashes, narrow sanitation inventory,
   bounded privacy scans, and exact owner approval of bytes plus
   expectations before any new file enters the corpus. This design PR adds
   no FLP and approves no fixture.
2. Independent oracle differential: pyflp-community and flpkit agree with
   the GUI on the qualified per-arrangement endpoints and span inputs for
   the gate fixtures, run as test-time oracles only. Disagreement is a
   finding, never authority to revise registered GUI expectations.
3. Strict recognition review: the candidate rule is evaluated for exact
   build and framing, complete unique arrangement payloads with header
   agreement, singular recognized clip classes, scoped pattern records
   with reviewed signatures and count bounds, opaque audio and tempo
   handling, explicit current-arrangement handling, and explicit empty-set
   handling. Constructed rejection cases cover missing, duplicate and
   orphan records, unqualified additional arrangement payloads, audio and
   unknown clip kinds, tempo or meter changes, unfamiliar track tokens and
   references, contradictory lengths and references, arithmetic and
   aggregate bounds, unknown record kinds, and zero-on-absent-data refusal.
4. No-guess contract: unfamiliar, ambiguous, truncated or mixed layouts
   yield `unsupported` or `unavailable` with fixed reasons; absent records
   never become zero; older results are never rewritten; text is never
   decoded outside the qualified UTF-16LE era; audio and tempo bytes never
   enter logs, display or sync payloads.
5. Docs-only checks for this PR (no local build or cache needed):
   repository privacy, Markdown and script and policy tests and normal
   updated-head CI. Implementation, storage, display, installed and
   performance qualification belong to later slices with their own
   single-owner cache, 30 GiB reserve, exclusive heavyweight windows and
   evidence handoff.

## What counts as a genuine fixture for this slice

- A purpose-built synthetic project saved through the matching installed
  FL Studio GUI from an approved baseline copy, at a preregistered tempo
  and PPQ, with only empty built-in Samplers plus the studied arrangement
  variation. A fixture isolates one registered variation: the
  single-arrangement control is an untouched F13 copy re-saved unchanged in
  the target build; a positive multi-arrangement fixture uses two pattern-only
  arrangements with distinct endpoints and no audio clip, tempo change or
  meter change; audio-clip, tempo-change and alternate-meter cases each use
  their own separate control where the build GUI can demonstrate them. No
  personal project, imported audio or sample, external plugin, recording,
  playback, artwork, comment or Playlist content beyond the registered
  arrangement facts.
- Preregistered before creation: intended GUI construction, expected
  arrangement count and current arrangement, expected per-arrangement
  pattern placements with bar and beat readouts, the exact audio or tempo
  or meter gesture for a refusal control (none for `ARR-SINGLE-CONTROL` or
  the pattern-only positive fixture), and the expected raw endpoints. GUI
  facts recorded before saving and before any byte inspection; parser or
  oracle output never sets expectations.
- Reopened in the matching build without saving or playback with all
  registered facts and hashes unchanged; sanitation removes only the
  narrow registration event and framing measured for that exact saved
  build, with FLdt correction, proven by direct-splice byte identity. Prior
  measured sizes were 16 payload plus 2 framing bytes for 26.1.0.5530 saves
  and 40 plus 2 for 25.1.3.4922 saves; do not assume either size for
  26.2.2.5885 without measurement. Bounded Latin-1 and both-UTF-16LE scans
  find no registration, non-Public home path, account, email or embedded
  audio or image signature (opaque state not exhaustively decoded).
- Exact owner approval of bytes plus expectations (filenames, sizes,
  SHA-256, provenance and license, sanitation inventory, privacy scope) in
  a reviewable packet before any corpus addition. Raw saves, screenshots
  and detailed receipts stay private outside Git. See `DEVELOPMENT.md`
  (parser-fixture-rules), `field-reliability.md` and `gap-ledger.md`.

## Preregistered candidates and still-needed era fixtures

No existing corpus file carries GUI-registered multi-arrangement, audio
clip, tempo-change, or alternate-meter expectations, so no existing file
qualifies a positive richer-arrangement or rendered-duration assertion.
The existing corpus supplies the single-arrangement framing input,
empty-set inputs, reuse and non-source controls, and refusal-behavior
inputs only. Details, per-file roles and assertions are recorded in the
[fixture gate](fixture-plan.md); hashes and bytes are owned by the
[manifest](../../../fixtures/parser-corpus/manifest.md) and unchanged by
this PR:

- F13 single-arrangement span: four 88-byte records and endpoint 1536 with
  checked 96-PPQ and 4/4 nominal math.
- F11 and F12 empty-arrangement payloads: no endpoint, no nominal seconds
  or bars, never extracted zero.
- F16 note-content placements: pattern IDs 1, 1, 2 and 3 with 3, 2 and 4
  stored records; IDs alone never become tick endpoints.
- F23 automation series: clip curve and placement bytes never become
  pattern endpoints.
- F18 through F21 mixer records: mixer bytes never become arrangement
  bindings.
- Note series F24 through F38: note bytes never become arrangement spans.
- F07 through F10 robustness derivatives: typed failure and partial
  discipline that arrangement length handling must follow.
- FB supplements: era-framing context for 25.1.3.4922 and 26.1.0.5530 with
  five-field GUI observations only; they carry no arrangement assertions.

Limits of these candidates: one single-arrangement layout; one build and
PPQ; one meter and one constant tempo per file; no audio clip; no tempo or
meter change; no second arrangement payload; no current-arrangement byte;
no alternate meter; no extracted-zero semantics. They supply framing,
distinction and refusal controls, not the slice-4 grammar.

The preregistered `ARR-SINGLE-CONTROL` untouched F13 re-save in `26.2.2.5885`
must qualify the target-build single-arrangement layout and raw pattern
endpoint before the two-arrangement gate or the tempo/meter refusal controls
rely on it. The separate `ARR-MULTI-PATTERN` positive multi-arrangement
fixture is required before any multi-arrangement extraction: in the initial
qualified profile (`26.2.2.5885`, FL2026, format 0, 96 PPQ, 4/4, one
constant base tempo) it uses two pattern-only arrangements with distinct
endpoints and a GUI-recorded current arrangement, with no audio clip, tempo
change or meter change. Its preregistered recipe is in the
[fixture gate](fixture-plan.md); no file is generated, hashed or approved by
this PR. Audio-clip placement, tempo-change and alternate-meter cases are
separate refusal controls, never bundled into the positive multi-arrangement
save.

Still needed for later era expansion (pending the separate FL20 through FL23
owner-inventory thread; do not re-search the PC for `.flp` files): per era
that supports Playlist arrangements (at minimum FL20, FL21 through FL23 and
FL2024 through FL2025 representatives, plus any second 26.x representative
the inventory surfaces), one positive multi-arrangement pattern-only save
(two pattern-only arrangements with distinct placements, constant tempo,
4/4, and a GUI-recorded current arrangement), one untouched-arrangement
control, and separate audio-clip, tempo-change and alternate-meter refusal
controls, each under the same genuine-fixture rules. The inventory reported
2,938 owner files with FL20 632, FL21 853, FL2024 675, FL2025 455, FL2026
289 and FL12 34, and no FL22 or FL23 saves because Image-Line skipped those
numbers. Era representatives inherit era framing for event 172, text and
playlist stride but gain no field support until their own per-field gate
passes. No era fixture is claimed, preregistered by hash, or approved by
this PR.

## Privacy-approval step for this field

Per `DEVELOPMENT.md` parser-fixture-rules and `gap-ledger.md`, this design
is not privacy approval. Any new fixture needs its own exact-byte approval
packet (`FIXTURE_APPROVAL.md` with filenames, sizes, SHA-256, provenance,
license, sanitation inventory and bounded privacy review), explicit owner
approval of those exact bytes, and only then a focused corpus PR that
force-adds the named FLPs, updates the manifest and the privacy allowlist,
and passes privacy review with unchanged existing hashes. Arrangement
fixtures additionally record the exact arrangement gestures, placement
readouts, the one audio or tempo or meter input for a refusal control (none
for `ARR-SINGLE-CONTROL` or the pattern-only positive fixture) and the
expected raw endpoints in the approval packet. Personal production projects
are never CI fixtures unless the owner explicitly approves a minimized or
sanitized derivative in writing.
