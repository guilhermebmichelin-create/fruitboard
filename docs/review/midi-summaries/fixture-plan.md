# PP-3 slice 2 fixture gate: MIDI summaries

Status: **RETIRED as preregistered on 2026-12-20 (owner decision, 22:25
BRT).** No raw-MIDI fixture was created, sanitized or approved. The six
requested slots below are retired and not reused; the existing corpus files
remain unchanged controls only. Historical text is retained for traceability
and authorizes no fixture work or implementation. Replacement scope:
[PP-3 event-automation and plugin-configuration fixture gate](../event-automation-plugin-summaries/fixture-plan.md)
and its [controlled fixture preregistration](../event-automation-plugin-summaries/controlled-fixture-preregistration.md).

Historical status before retirement: **Preregistered controls from the
existing corpus; no new fixture generated or approved.** Parent
[design](README.md). This PR adds no FLP bytes and approves no fixture. A
separate fixture PR is required for any new file. All hashes, bytes,
provenance, license and GUI expectations below are owned by the
[manifest](../../../fixtures/parser-corpus/manifest.md) and the frozen
expectation files; this plan only records their candidacy for slice 2. No
expectation is rewritten here.

For the owner-created first-profile cases, see the [controlled fixture
preregistration](controller-fixture-preregistration.md). Its six requested
slots do not replace the existing-corpus roles or the later build/era
expansion matrix below.

## Preregistered candidate fixtures (existing corpus, unchanged)

No existing file has GUI-registered MIDI-controller observations, so none
qualifies a positive or an extracted-zero MIDI assertion. The files below
are preregistered by slot, exact filename and path
(`fixtures/parser-corpus/<file>`) for the stated slice-2 role and the exact
assertion the future implementation slice must satisfy. Bytes and SHA-256
are unchanged and remain as recorded in the manifest.

| Slot / file | Registered GUI scope | Slice-2 role | Assertion the implementation must satisfy |
| --- | --- | --- | --- |
| F11 `FIX-FL2026-MIN.flp` | 1 empty Sampler, 130 BPM, File `(none)`, empty Playlist | Empty-project framing input | No extracted MIDI summary; `unavailable`/`unsupported`, never extracted zero (no qualified empty-controller-set rule exists yet) |
| F17 `FIX-FL2026-NAMED-EMPTY.flp` | Named pattern survives, note payload absent | Absence precedent | Absent payload stays `unavailable`, not extracted zero; MIDI absence follows the same rule |
| F16 `FIX-FL2026-NOTES.flp` | 3/2/4 records incl. slides and steps across three patterns | Notes-vs-MIDI distinction | Ordinary/slide/step records never become controller tallies; the slide record (flags `0x4008`) never counts as pitch bend |
| F24-F30 `FIX-FL2026-NOTE-*.flp` (7 files: baseline, pitch, position, duration, velocity, channel-second, channel-reordered) | One ordinary note each with single-property differentials | Isolation precedent | Single-property byte changes do not qualify MIDI mappings; the N05 velocity-only change never becomes a MIDI velocity value; saved channel words never become MIDI channels |
| F31-F38 pilot (`FIX-FL2026-NOTE-*-*.flp`, 8 files) | Six clean cases plus N09/N15 negative controls | Refusal precedent | N09 (stored 90 displays 70 percent) refuses velocity conversion; N15 (byte 19 = 64) refuses the whole pattern; neither byte becomes pressure, CC or pitch data |
| F13 `FIX-FL2026-PATTERNS.flp` | 3 patterns, 4 placements, endpoint 1536 | Reuse precedent | Playlist reuse never multiplies controller tallies; definitions count once |
| F07-F10 robustness derivatives | Typed failure/partial outcomes | Length discipline | Truncation, malformed lengths, unknown events and limit failures keep typed behavior; SysEx length handling must follow the same checked-length discipline |
| F23/F39-F48 automation series | GUI automation objects/placements/points | Non-source control | Native Automation Clip curve/placement bytes never become MIDI CC tallies |
| F18-F21 mixer records | Sixteen ordinary inserts plus Master/Current | Non-source control | Mixer bytes never become controller bindings |
| FB supplements `FB4922-B/N/S/T.flp`, `FB5530-B/N/S/T/Mixer/Plugin.flp` | Five-field GUI observations for 25.1.3.4922 and 26.1.0.5530 | Era-framing context | No MIDI assertions, including `FB5530-Notes.flp` (three piano roll notes with no registered per-note facts) |

Independent GUI expectations (frozen, hash-pinned, unchanged by this PR) that
bound the distinction controls:

- `fixtures/parser-corpus/pattern-note-expectations.json` (F16/F17 counts
  and absence).
- `fixtures/parser-corpus/note-sequence-expectations.json` (F24-F30
  ordinary-note differentials and channel binding).
- `fixtures/parser-corpus/ordinary-note-coverage-expectations.json` (F31-F38
  clean cases and both negative controls).
- `fixtures/parser-corpus/cross-build-399-expectations.json` (FB five-field
  observations; no per-note or MIDI facts).

These candidates cover: empty and absent-payload layouts; ordinary/slide/step
record kinds with single-property isolation; two refusal precedents; reuse
non-multiplication; robustness length discipline; automation/mixer
non-source separation; and two-build era-framing context. They do **not**
cover: any MIDI controller class payload, any decoded controller value,
SysEx framing beyond the generic TLV length rule, controller-to-channel or
controller-to-pattern binding, other builds/eras/PPQs, or extracted-zero
semantics.

## First-qualification fixtures (required before any extraction)

The extraction profile is exact: build `26.2.2.5885`, FL2026 era, header
format 0, header PPQ 96. Because rule 1 accepts no other profile, first
qualification cannot be satisfied by older-era saves or by any existing
corpus control above. Before any MIDI class may report `extracted`, a
focused fixture PR must preregister, create and get exact approval for, in
that target profile under the genuine-fixture rules in the parent design:

- One positive genuine save per message class: CC (including a bank-select
  MSB/LSB pair), pitch bend, channel pressure, program change and SysEx
  presence. Each recipe preregisters the exact controller gestures, the
  GUI-visible binding and the expected per-class presence/counts before
  creation or byte inspection; SysEx fixtures additionally preregister
  sender and byte length.
- One empty-controller control in the same target profile whose recipe
  preregisters the complete recognized empty controller set used to qualify
  extracted zero under rule 4 (that explicit empty-set gate is not claimed
  here).

None of these slots is filled by the existing candidates above (including
`FIX-FL2026-MIN.flp`, `FIX-FL2026-NAMED-EMPTY.flp` and `FB5530-*`), so the
first-qualification gate cannot pass without these new target-profile
saves. Each fixture needs its own exact owner approval. No hash, filename or
expectation for them is preregistered by this PR. Do not fabricate them
from another build, from oracle agreement, or from personal production
projects.

## Expansion matrix: other builds and eras (separate later gates)

Other builds, eras, formats and PPQs are a separate expansion matrix, not
first qualification. Extraction rule 1 rejects them with
`MIDI_DETAILS_UNVERIFIED_BUILD` without guessing until each row is
separately promoted. Awaiting the separate FL20-23 owner-inventory thread;
do not re-search the PC for `.flp` files. Once it reports, preregister each
row in a later packet (never in this design PR), under the genuine-fixture
rules in the parent design:

- Per controller class that the era supports (CC including a bank-select
  MSB/LSB pair, pitch bend, channel pressure, program change, SysEx
  presence): one positive genuine save plus one empty-controller control
  (starting with FL20, FL21-23 and FL2024-2025 representatives, plus any
  second 26.x representative the inventory surfaces).
- Each recipe preregisters the exact controller gestures, the GUI-visible
  binding and the expected per-class presence/counts before creation or byte
  inspection; SysEx fixtures additionally preregister sender and byte length.
- Each fixture needs its own exact approval and its own per-era/per-profile
  gate; era framing never inherits field support.

No hash, filename or expectation for those expansion fixtures is
preregistered by this PR. Do not fabricate them from another build, from
oracle agreement, or from personal production projects.

## Evidence and approval sequence for any new fixture

1. Preregister the recipe privately (baseline copy, exact build, tempo/PPQ,
   controller class and gestures, intended channel/pattern binding,
   expected per-class presence/counts) before creation or byte inspection.
   Record the matching FL Studio executable/build provenance privately.
2. Save once through the matching GUI; record GUI facts (controller lane or
   event-editor readouts, per-class counts, pattern/channel binding, tempo
   and PPQ) before saving and before any byte/parser/oracle inspection. Do
   not play the project.
3. Hash the original. Sanitize only narrowly identified registration and
   project-data fields; prove every retained event byte-identical by
   direct-splice comparison with FLdt correction. Reopen sanitized in the
   matching build without saving/playback; require all registered facts and
   hashes unchanged.
4. Inspect sanitized bytes read-only: complete event framing, channel and
   pattern declaration order/scope, controller payload count/length
   structure, SysEx length framing, and explicit separation of GUI facts
   from structural observations. Run pyflp-community/flpkit differentials as
   test-time oracles only; disagreement never revises GUI expectations.
5. Prepare `FIXTURE_APPROVAL.md` with exact filenames, sizes, SHA-256,
   expectation-file hash, provenance/license, sanitation inventory and
   bounded privacy review (Latin-1 + both UTF-16LE alignments; no
   registration, non-Public home path, account, email, embedded
   audio/image, nonempty unexpected sample/note payload; opaque state noted
   as not exhaustively decoded). Keep raw saves, screenshots and detailed
   receipts private.
6. Ask the owner to approve those exact bytes/expectations. Only after exact
   approval, publish in a focused corpus PR: force-add named FLPs, update
   the manifest and the privacy allowlist at their approved hashes, preserve
   all existing hashes, and keep the design/parser unchanged in that PR. A
   design or parser PR is never privacy approval.

## Constructed defense cases (no GUI proof)

In-memory byte arrays only (never committed FLPs without their own
approval): missing/duplicate/orphan controller records, unfamiliar message
classes, contradictory lengths/references, truncated SysEx with declared
length beyond remaining data, oversized blob/total ceilings, wrong
PPQ/format/header counts, duplicate saved IDs or version markers, N15-shaped
unknown record bytes, and familiar-but-unqualified saves refused as
non-zero. They verify refusal defenses; they never qualify a layout, a
class, an era, or an empty-set rule.
