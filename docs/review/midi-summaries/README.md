# PP-3 slice 2 design: MIDI summaries

Status: **RETIRED as preregistered on 2026-12-20 (owner decision, 22:25
BRT).** No raw-MIDI fixture was created or approved, and no raw-MIDI parser or
application field was implemented. The 2026-12-20 matching-build attempt and
route research found 0 of 6 preregistered slots qualifying in FL Studio
`26.2.2.5885`: FL Studio stores controller movements as Event Automation and
MIDI Out settings as opaque plugin configuration, not as raw saved MIDI
channel messages; SysEx had no native project-storage route, and the one raw
`MIDI-EMPTY` candidate was blocked with an unresolved four-C5-note discrepancy.
The historical spec below is retained for traceability only and authorizes no
implementation, fixture or field. Its six slots are retired and not reused.
Replacement scope:
[PP-3 event-automation and plugin-configuration summaries](../event-automation-plugin-summaries/README.md).

Historical status before retirement: **Spec for review; no parser
implementation and no new fixture approval.** This is PP-3 slice 2 of the
owner-ordered list set by the
2026-12-16 11:47 BRT voice call, recorded in the pending owner-decision
update of PR #545 (unmerged; `docs/review/owner-decisions-20261216.md`
PP-3). That decision is not yet in
`docs/review/owner-open-questions-20261215.md` PP-3 on `main`: 1. automation
targets/curves/placement, 2. MIDI summaries, 3. mixer effects/routing/nested
plugins, 4. richer arrangements/duration, 5. generator names for other eras.
One field-backed slice at a time with preregistered genuine fixtures (RM-2).
Planning source: `04d6a4c6`. Slice 1 (automation targets/curves/placement)
is specced separately and is not edited here.
Parent evidence: [field reliability](../flp-intelligence-readiness/field-reliability.md),
[gap ledger](../flp-intelligence-readiness/gap-ledger.md) (G6),
[note sequence contract](../../research/note-sequence-contract-366.md),
[note sequence result](../../research/parser-note-sequence-366-result.md),
[ordinary-note pilot result](../../research/ordinary-note-coverage-381-result.md),
[FLP parser boundary](../../../FLP_PARSER.md),
[parser crate](../../../crates/flp-parser/README.md),
[corpus manifest](../../../fixtures/parser-corpus/manifest.md).

The companion [controlled fixture preregistration](controller-fixture-preregistration.md)
turns the first-profile fixture gate into six Gui-owned, exact-approval slots.
It does not approve fixture bytes or authorize implementation.

This PR adds the design and the fixture preregistration only. Parser
extraction, native validation, immutable storage and Library display are a
separate later step and are explicitly out of scope here. No FLP bytes are
added or changed by this PR.

## Owner outcome

After a new analysis, a project that stores MIDI performance data could show
bounded counts of what it stores: how many control-change messages, pitch
bend events, channel pressure events, program changes and SysEx blobs are
saved, without decoding musical meaning. Unknown, ambiguous or unqualified
layouts would stay explicitly unknown instead of guessed. The first step is
to qualify the saved MIDI controller grammar against deliberately made
projects in the matching FL Studio build, then add parsing and Library
display separately.

## Scope

Slice 2 covers **saved MIDI channel-message summaries only**: presence and
bounded counts per message class, reported with explicit per-class states.
It builds on the delivered note fields without changing their meaning.

Covered classes (presence and counts only; values stay opaque until their
own gate qualifies them):

- Control Change (CC), including bank-select MSB/LSB as plain CC 0/32
  records with no program semantics attached.
- Pitch bend events.
- Channel pressure (channel aftertouch) events.
- Program change events (program and bank values stay opaque).
- System Exclusive (SysEx) blobs, handled as opaque variable-length data:
  presence, count and bounded total size only, never decoded.

Out of scope for this slice, remaining `unsupported`/`unavailable`:

- Ordinary note records. Saved note counts (`patternNoteCounts`) and
  ordinary sequences (`patternNoteSequences`) are authoritative for notes
  and are not redefined here. The MIDI summary must never double-count an
  ordinary note record as a controller message.
- Slide/portamento records, step records, unknown articulations and unknown
  record bytes. The F16 slide record (flags `0x4008` vs ordinary `0x4000`)
  is portamento evidence, not pitch bend evidence.
- Decoded musical meaning: MIDI key numbers, pitch names, octave labels,
  velocity percentages, channel numbers, tick-to-bar or tick-to-second
  conversion, tempo integration, audible-note totals and sounding duration.
  Raw saved velocity bytes are not MIDI velocities (N09 proves a stored 90
  displays as 70 percent).
- Event (channel) automation, initial-controller values, native Automation
  Clip internals and LFO behavior. Those belong to PP-3 slice 1 and to a
  separately tracked event-automation scope; MIDI CC must never be inferred
  from automation payloads.
- Mixer records, plugin state decoding, installed-plugin inventory, sample
  resolution, arrangements, tempo automation and production activation.
  Those are other slices with their own gates.

## Source structures

All statements below are bounded by the approved corpus and the cited
research; nothing here is a general FLP specification.

### Envelope, era and fail-soft walker

- The envelope (`FLhd` 14-byte header + `FLdt` event stream) is walked as a
  generic TLV stream with checked lengths. Unknown or future event IDs are
  skipped by their checked length; they never abort the walk. Framing errors
  (truncated stream, out-of-bounds lengths, channel-count disagreement) still
  fail typed.
- Era is detected from the event-199 saved-version string
  (`crates/flp-parser/src/era.rs`): text is UTF-16LE from FL 11.5 on;
  event 172 is the four-byte extended-ID escape from major/minor/patch
  tuple 25.2.3 on, and classic dword framing before it; playlist stride and
  note record size are era-banded and detected from the file where the data
  carries an invariant. Era selects framing only; it never qualifies a
  field. Unverified builds warn with `UNVERIFIED_SAVED_BUILD` or
  `UNKNOWN_SAVED_ERA` and parse partially; per-field layouts outside the
  qualified build stay `unsupported` or `unavailable` while verified
  metadata remains readable.
- PyFLP-community (2.3.0) and flpkit (0.9.0) are **test-time differential
  oracles only**. They are never embedded, never a dependency, and never
  ground truth. GPL isolation (P0-C, RM-6) is unchanged. GUI observation is
  the ground truth; oracle agreement is corroboration, never authority.
- Plugin state (event 213, decimal 0xD5) stays opaque by design: skipped by
  checked lengths, with only identity/name/path exposed elsewhere. It is not
  a MIDI controller source. Any MIDI bytes carried inside plugin state stay
  undecoded with the rest of that blob.

What is **not** established: which saved event IDs carry MIDI controller
messages in any era, what their payload grammar is, how controller records
bind to a channel or pattern, or how variable-length SysEx blobs are framed
outside the generic TLV length rule. No controller byte has GUI-registered
ground truth in the current corpus. A controlled per-class differential is
required before any extraction, and decoded values stay out of scope until
their own gate qualifies them.

### Class boundaries (what each summary must not conflate)

| Class | Counts | Must never be confused with |
| --- | --- | --- |
| Ordinary note records | Existing `patternNoteCounts` only | CC, pressure, program change tallies |
| Slide/portamento records | Existing counts; articulation unqualified | Pitch bend events |
| Step records (zero stored length) | Existing counts; duration unqualified | Any MIDI message timing |
| N09 stored velocity 90 (displays 70 percent) | Refusal precedent, no conversion | MIDI velocity values |
| N15 unexplained record byte 19 = 64 | Refusal precedent, whole pattern refused | Pressure, CC or pitch values |
| Native Automation Clip curves/placements | Slice 1 scope | MIDI CC messages |
| Event automation / initial-controller values | Separately tracked, unqualified | MIDI CC messages |
| Mixer insert records | Mixer scope | Controller-to-insert binding |
| Plugin-state bytes | Opaque by design | SysEx or any controller class |

## Per-era coverage

Only framing inherits per era, and only after a genuine save verifies the
era. Field support stays per-field with its own per-era checklist (PP-1:
promotion is an explicit versioned capability, not an environment flag).
No era gains MIDI support from this design PR.

| Era (implemented mapping) | MIDI-relevant framing | Corpus status for MIDI |
| --- | --- | --- |
| FL 1-5 | 20-byte notes; single-byte text | Not tested; no genuine save |
| FL 6-8 | 20-byte notes; single-byte text | Not tested; no genuine save |
| FL 9-11.4 | Notes 20 to 24 bytes (change at 8.1.0); single-byte text | Not tested; no genuine save |
| FL 11.5-19 | All text UTF-16LE except the version event | Not tested; no genuine save |
| FL 20 | Multiple arrangements; playlist tracks counted down from 499 | Not tested; owner projects exist (PP-2), inventory thread owns discovery |
| FL 21-23 | Playlist stride change; era framing per implemented mapping | Not tested; owner projects exist (PP-2), inventory thread owns discovery |
| FL 2024-2025 | Event-172 escape from 25.2.3; event-ID relocations in that era | Representatives 24.1.0.4225 and 25.1.3.4922 verified for existing fields only; MIDI unqualified; 25.2.4.5242 pending (PP-1) |
| FL 2026 | Escape framing applies; era stride per implemented mapping | Representative 26.1.0.5530 verified for existing fields only; MIDI unqualified; 26.1.1.5547 pending (PP-1) |
| UNKNOWN era | Text not decoded by guess (`TEXT_ENCODING_UNVERIFIED`); layout fields unsupported | No support by definition |

Pre-11.5 text encoding is undecided (PP-2: do not guess the code page), so
program names, instrument names and any other MIDI-adjacent text from those
eras stay `TEXT_ENCODING_UNVERIFIED` instead of decoded. Era boundaries the
sources disagree on are detected from the file, never stated as fact.

## Extraction rules (for the later implementation slice, not this PR)

1. Require the qualified profile before any MIDI value: exact build
   `26.2.2.5885`, FL2026 era, header format 0, header PPQ 96, single
   complete channel section with header channel-count agreement, unique
   saved IDs, and the demonstrated initial content ordering for the studied
   layout. Any deviation yields `unsupported` with a fixed reason; basic
   metadata stays readable. Other builds/eras yield
   `MIDI_DETAILS_UNVERIFIED_BUILD` without guessing; they are a separate
   expansion matrix and never satisfy first qualification.
2. Summaries report presence and bounded counts per message class only.
   Message interiors (controller numbers, bend/pressure/program values,
   SysEx bytes) stay opaque and are never allocated as decoded objects.
   SysEx blobs are skipped by checked length with reviewed per-blob and
   total ceilings; their bytes are never decoded, displayed, logged or
   synced.
3. Ordinary note records, slide/step records and unknown records are never
   controller tallies. A pattern containing any unqualified record kind
   reports that class (or the pattern scope) as `unsupported`, while
   qualified sibling classes and existing note counts remain independently
   available. No partial numeric summary is ever emitted for a refused
   scope.
4. Zero requires a complete recognized empty controller set in a qualified
   layout (its own gate, not claimed here), never an absent record, an
   empty Playlist alone, ambiguity or bounds exhaustion. Every other
   zero-like case stays `unavailable`/`unsupported`, never extracted zero.
5. Fail soft throughout: unknown events skipped by checked length; one
   contradictory/invalid occurrence poisons only its field, never the whole
   file; older snapshots without the new field stay missing-result, never
   backfilled. Per-field provenance follows the shared
   status/provenance/confidence contract (PP-6): manual data stays visually
   distinct from extracted data, and no extracted seal is put on an
   inference.

## Expected outputs (proposed contract, not implemented here)

Additive summary field alongside the unchanged note and automation fields,
under protocol 1 / schema 2 with an adapter-version bump at implementation.
An unadvertised field is `unsupported`, never an empty summary. Every
non-failed summary carries an explicit coverage string. The example shape
below is the pre-gate, current-corpus state (constructed, not observed): no
class is `extracted` until the first-qualification fixture gate in
`fixture-plan.md` passes, and no counts are emitted while a class stays
unqualified. Any post-gate `extracted` values belong to the later
implementation slice, never this spec.

```json
{
  "status": "unsupported",
  "reason": "MIDI_CLASS_UNVERIFIED_LAYOUT",
  "coverage": "stored-midi-controller-records",
  "value": {
    "controlChange": { "status": "unsupported", "reason": "MIDI_CLASS_UNVERIFIED_LAYOUT" },
    "pitchBend": { "status": "unsupported", "reason": "MIDI_CLASS_UNVERIFIED_LAYOUT" },
    "channelPressure": { "status": "unsupported", "reason": "MIDI_CLASS_UNVERIFIED_LAYOUT" },
    "programChange": { "status": "unsupported", "reason": "MIDI_CLASS_UNVERIFIED_LAYOUT" },
    "sysEx": { "status": "unsupported", "reason": "MIDI_CLASS_UNVERIFIED_LAYOUT" }
  }
}
```

Decoded controller numbers, bend/pressure/program values, SysEx contents,
per-occurrence tick bindings, MIDI channel numbers and pitch or velocity
mappings are explicitly **absent** from this shape until their own gate
qualifies them. The fixed-reason table (final codes at implementation
review) must at least distinguish: unverified build/era, unverified
layout/signature, unverified message class, class not stored, text encoding
unverified, limit exceeded, and the existing failed-file outcome.

## Acceptance criteria

1. Fixture gate in `fixture-plan.md` is satisfied: for first qualification,
   per-class positive genuine saves plus an empty-controller control in the
   extraction profile (`26.2.2.5885`, FL2026, format 0, PPQ 96), each with
   preregistered recipes, matching-build GUI oracles recorded before byte
   inspection, reopen without saving with unchanged hashes, narrow
   sanitation inventory, bounded privacy scans, and exact owner approval of
   bytes + expectations before any new file enters the corpus. Other builds
   and eras are a separate expansion matrix, not a substitute. This design
   PR adds no FLP and approves no fixture.
2. Independent oracle differential: pyflp-community and flpkit agree with
   the GUI on the qualified presence/counts for the gate fixtures, run as
   test-time oracles only. Disagreement is a finding, never authority to
   revise registered GUI expectations.
3. Strict recognition review: the candidate rule is evaluated for exact
   build/framing, complete unique declarations with header agreement,
   singular recognized classes, scoped controller payloads with reviewed
   signatures/count bounds, opaque SysEx length handling, and explicit
   empty-set handling. Constructed rejection cases cover
   missing/duplicate/orphan records, unfamiliar state signatures,
   contradictory lengths/references, arithmetic/aggregate bounds, unknown
   record kinds (including the N15 byte-19 shape), and zero-on-present-data
   refusal.
4. No-guess contract: unfamiliar, ambiguous, truncated or mixed layouts yield
   `unsupported`/`unavailable` with fixed reasons; absent records never
   become zero; older results are never rewritten; text is never decoded
   outside the qualified UTF-16LE era; SysEx bytes never enter logs, display
   or sync payloads.
5. Docs-only checks for this PR (no local build/cache needed): repository
   privacy, Markdown/script/policy tests and normal updated-head CI.
   Implementation, storage, display, installed and performance qualification
   belong to later slices with their own single-owner cache, 30 GiB reserve,
   exclusive heavyweight windows and evidence handoff.

## What counts as a genuine fixture for this slice

- A purpose-built synthetic project saved through the matching installed FL
  Studio GUI from an approved baseline copy, at a preregistered tempo/PPQ,
  with only empty built-in Samplers plus the studied MIDI controller data
  (or the explicitly preregistered empty-controller control). No personal
  project, imported audio/sample, external plugin, recording, playback,
  artwork, comment or Playlist content beyond the registered placements.
- Preregistered before creation: intended GUI construction, expected
  per-class message presence/counts, the exact controller gestures used
  (which knob, lane or event editor; which CC number; bend range; pressure
  source; program/bank values; SysEx sender and byte length), and the
  channel/pattern binding shown by the GUI. GUI facts recorded before
  saving and before any byte inspection; parser/oracle output never sets
  expectations.
- Reopened in the matching build without saving or playback with all
  registered facts and hashes unchanged; sanitation removes only the narrow
  registration event and framing measured for that exact saved build, with
  FLdt correction, proven by direct-splice byte identity. Prior measured
  sizes were 16 payload + 2 framing bytes for 26.1.0.5530 saves and 40 + 2
  for 25.1.3.4922 saves; do not assume either size for 26.2.2.5885 without
  measurement. Bounded Latin-1 and both-UTF-16LE scans find no registration,
  non-Public home path, account, email or embedded audio/image signature
  (opaque state not exhaustively decoded).
- Exact owner approval of bytes + expectations (filenames, sizes, SHA-256,
  provenance/license, sanitation inventory, privacy scope) in a reviewable
  packet before any corpus addition. Raw saves, screenshots and detailed
  receipts stay private outside Git. See `DEVELOPMENT.md`
  (parser-fixture-rules), `field-reliability.md` and `gap-ledger.md`.

## Preregistered candidates, first-qualification gate and expansion matrix

No existing corpus file carries GUI-registered MIDI-controller expectations,
so no existing file qualifies a positive or an extracted-zero MIDI
assertion. The existing corpus supplies framing inputs, refusal-behavior
inputs and notes-vs-MIDI distinction controls only. Details, per-file roles
and assertions are recorded in the [fixture gate](fixture-plan.md); hashes
and bytes are owned by the
[manifest](../../../fixtures/parser-corpus/manifest.md) and unchanged by
this PR:

- F11 empty-Sampler control and F17 named-empty-pattern control: absence is
  `unavailable`, never extracted zero.
- F16 (3/2/4 records with slides and steps) and F24-F38 (seven ordinary
  differentials plus six clean pilot cases and two negative controls):
  ordinary records never become controller tallies; slide is not pitch
  bend; N09 refuses velocity conversion; N15 refuses unknown bytes for the
  whole pattern.
- F13 patterns/placements: Playlist reuse never multiplies tallies.
- F07-F10 robustness derivatives: typed failure/partial discipline that
  controller and SysEx length handling must follow.
- F23/F39-F48 automation series and F18-F21 mixer records: automation and
  mixer bytes are never MIDI controller sources.
- FB supplements (`FB4922-*`, `FB5530-*`): era-framing context for
  25.1.3.4922 and 26.1.0.5530 with five-field GUI observations only; they
  carry no MIDI assertions, including `FB5530-Notes.flp`, whose three piano
  roll notes have no registered per-note facts.

First qualification (required before any extraction; none of the existing
controls above satisfies it): extraction rule 1 accepts only the
`26.2.2.5885` / FL2026 / format 0 / PPQ 96 profile, so the first
qualification set must be created in that exact profile under the
genuine-fixture rules. It requires one positive genuine save per message
class (Control Change including a bank-select MSB/LSB pair, pitch bend,
channel pressure, program change and SysEx presence), each with
GUI-registered expected presence/counts, plus one empty-controller control
in the same profile whose complete recognized empty controller set is
preregistered to qualify extracted zero under rule 4 (that empty-set gate
is not claimed here). No existing corpus file fills any of these slots,
including `FB5530-*`: until those target-profile saves are created,
approved and pass the controlled per-class differentials, every class in
every file stays `unavailable`/`unsupported` and no positive or
extracted-zero assertion is qualified. The fixture gate is not satisfied by
other builds or eras.

Expansion matrix (separate later gates, not part of first qualification):
after the target-profile gate passes, other builds, eras, formats and PPQs
are proposed and qualified one row at a time, never inheriting field support
from `26.2.2.5885` or from era framing. Pending the separate FL20-23
owner-inventory thread (do not re-search the PC for `.flp` files), a later
packet outside this design PR preregisters each expansion entry under the
same genuine-fixture rules: per class that the era supports, one positive
genuine save plus one empty-controller control (starting with FL20, FL21-23
and FL2024-2025 representatives, plus any second 26.x representative the
inventory surfaces). Each entry keeps its own per-era/per-profile gate;
extraction rule 1 rejects those builds with `MIDI_DETAILS_UNVERIFIED_BUILD`
until promoted. No expansion fixture is claimed, preregistered by hash or
approved by this PR.

## Privacy-approval step for this field

Per `DEVELOPMENT.md` parser-fixture-rules and `gap-ledger.md`, this design
is not privacy approval. Any new fixture needs its own exact-byte approval
packet (`FIXTURE_APPROVAL.md` with filenames, sizes, SHA-256, provenance,
license, sanitation inventory and bounded privacy review), explicit owner
approval of those exact bytes, and only then a focused corpus PR that
force-adds the named FLPs, updates the manifest and the privacy allowlist,
and passes privacy review with unchanged existing hashes. SysEx-carrying
fixtures additionally record the SysEx sender, byte length and the opaque
handling statement in the approval packet. Personal production projects are
never CI fixtures unless the owner explicitly approves a minimized/sanitized
derivative in writing.
