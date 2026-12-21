# PP-3 event-automation and plugin-configuration fixture gate

Status: **Preregistered controls from the existing corpus; no new fixture
generated or approved.** Parent [design](README.md), companion
[controlled fixture preregistration](controlled-fixture-preregistration.md).
This document adds no FLP bytes, approves no fixture and changes no existing
expectation or manifest entry. A separate fixture PR is required for any new
file. All hashes, bytes, provenance, license and GUI expectations below are
owned by the [manifest](../../../fixtures/parser-corpus/manifest.md) and the
frozen expectation files; this plan only records their candidacy as controls.

The retired raw-MIDI [fixture plan](../midi-summaries/fixture-plan.md) and its
six requested slots are not reused here. No private raw-MIDI candidate
(including the blocked `MIDI-EMPTY` save) is an approved fixture or a
substitute for any slot below.

## Preregistered existing-corpus controls (unchanged)

No existing file carries GUI-registered Event Automation data-set facts or a
qualified built-in MIDI Out configuration fact in the exact `26.2.2.5885`
profile. The files below are preregistered by slot, exact filename and path
(`fixtures/parser-corpus/<file>`) for the stated control role and the exact
assertion the future implementation slice must satisfy. Bytes and SHA-256 are
unchanged and remain as recorded in the manifest.

| Slot / file | Registered GUI scope | Control role | Assertion the implementation must satisfy |
| --- | --- | --- | --- |
| F11 `FIX-FL2026-MIN.flp` | 1 empty Sampler, 130 BPM, File `(none)`, empty Playlist | Baseline source and absence control | Existing F11 bytes are saved by `26.1.0.5530`, not the new `26.2.2.5885` profile. They are the approved source for independent copies in future slots, never a qualified extracted-zero fixture. Absent records stay `unavailable`/`unsupported`, never zero. |
| F17 `FIX-FL2026-NAMED-EMPTY.flp` | Named pattern survives, note payload absent | Absence precedent | Absent payload stays `unavailable`, not extracted zero; event-automation and plugin-configuration absence follow the same rule. |
| F16 `FIX-FL2026-NOTES.flp` | 3/2/4 note records incl. slides and steps across three patterns | Notes-vs-summary control | Ordinary/slide/step records never become Event Automation data-sets or MIDI Out configuration records. |
| F24-F30 `FIX-FL2026-NOTE-*.flp` | One ordinary note each with single-property differentials | Isolation precedent | Single-property note changes never qualify Event Automation or plugin-configuration mappings; saved channel words never become MIDI channels or data-set identities. |
| F31-F38 pilot `FIX-FL2026-NOTE-*-*.flp` | Six clean cases plus N09/N15 negative controls | Refusal precedent | N09/N15 remain refusal controls; neither velocity bytes nor unknown record bytes become automation values or plugin settings. |
| F13 `FIX-FL2026-PATTERNS.flp` | 3 patterns, 4 placements, endpoint 1536 | Pattern/placement context | Pattern names/counts and Playlist reuse remain existing fields; placements never multiply Event Automation data-sets or create plugin-configuration records. |
| F23 `FIX-FL2026-AUTOMATION.flp`, F39-F48 automation series | Native Automation Clip objects/curves/placements | Native-clip non-source control | Event 234 curve payloads and event 233 Playlist bytes are native Automation Clip data, never Event Editor data-sets or MIDI Out configuration. Slice-1 fields remain unchanged. |
| F18-F21 mixer records | Sixteen ordinary inserts plus Master/Current | Mixer non-source control | Mixer records never become event-automation data-sets or built-in MIDI Out configuration summaries. |
| `FB5530-Plugin.flp` and other FB supplements | 26.1.0.5530 five-field GUI observations, one recognized wrapper path | Plugin reference context | Existing top-level plugin references/wrapper metadata remain separate; wrapper state is not a new plugin-configuration count without its own qualified gate. |
| F01/F04/F06/F22/FIX-FL21-3914.flp | Other verified builds/era framing | Era-framing context | No Event Automation or plugin-configuration assertions; other builds never inherit field support. |
| F07-F10 robustness derivatives | Typed failure/partial length discipline | Length discipline | Truncation, malformed lengths, unknown events and limit failures retain typed behavior; new recognizers must use the same checked-length discipline. |

Independent GUI expectations (frozen, hash-pinned, unchanged by this document)
that bound the distinction controls:

- `fixtures/parser-corpus/pattern-note-expectations.json` (F16/F17 counts and
  absence).
- `fixtures/parser-corpus/note-sequence-expectations.json` (F24-F30
  ordinary-note differentials and channel binding).
- `fixtures/parser-corpus/ordinary-note-coverage-expectations.json` (F31-F38
  clean cases and both negative controls).
- `fixtures/parser-corpus/fl2026-automation-expectations.json` and the
  automation expectation files for F23/F39-F48 (native Automation Clip
  evidence; no Event Automation facts).
- `fixtures/parser-corpus/cross-build-399-expectations.json` (five-field
  cross-build observations; no event-automation or MIDI Out facts).

These controls cover: empty and absent-payload layouts; notes-vs-summary
separation; two refusal precedents; pattern reuse non-multiplication for
existing pattern counts; native Automation Clip data; mixer non-source
separation; existing wrapper metadata; robustness length discipline; and
other-build era framing. They do **not** cover: any Event Editor data-set
payload, any number of data-sets/targets/patterns, a qualified built-in MIDI
Out configuration record, any empty-set rule, plugin state decoding, or the
new exact `26.2.2.5885` profile.

## First-qualification fixtures (required before any extraction)

The extraction profile is exact: build `26.2.2.5885`, FL2026 era, header
format 0, PPQ 96, 130 BPM, derived from independent copies of approved F11.
Because extraction rule 1 accepts no other profile, first qualification cannot
be satisfied by older-era saves or by any existing corpus control above.
Before either new field may report `extracted`, the [controlled fixture
preregistration](controlled-fixture-preregistration.md) requires Gui-owned
genuine saves in that exact target profile with fixed GUI expectations,
narrow sanitation, bounded privacy review and exact owner approval:

- For `eventAutomation`: `EVENT-AUTO-ONE`, `EVENT-AUTO-TWO-TARGETS`,
  `EVENT-AUTO-TWO-PATTERNS` and the shared `EMPTY-CONTROL`, all from fresh
  independent F11 copies opened and saved in the matching build.
- For `pluginConfiguration`: `PLUGIN-MIDI-OUT-ONE`, `PLUGIN-MIDI-OUT-TWO` and
  the shared `EMPTY-CONTROL`, all from fresh independent F11 copies opened and
  saved in the matching build.

None of these slots is filled by any existing candidate above, by F11/F17, or
by the retired private raw-MIDI save. No hash, filename or expectation for
them is preregistered by this document. Do not fabricate them from another
build, from oracle agreement, from byte editing or from personal production
projects. Each field is gated independently; a fixture or qualification for
one field never authorizes the other.

## Expansion matrix: other builds, classes and routes (separate later gates)

Other builds, eras, formats, PPQs, plugin classes, Event Automation target
classes and acquisition routes are a separate expansion matrix, not first
qualification. Extraction rule 1 rejects unqualified builds with fixed
`*_UNVERIFIED_BUILD` reasons without guessing until each row is separately
promoted. Awaiting the separate FL20-23 owner-inventory thread; do not
re-search the PC for `.flp` files. Once an owner inventory reports, preregister
each row in a later packet (never in this design PR), under the genuine-fixture
rules in the parent design:

- Per exact build/era/profile, one event-automation battery (one data-set, two
  data-sets/targets, multi-pattern, empty control) and one built-in MIDI Out
  battery (one instance, two instances, empty control), each with matching
  GUI observations.
- Later target/plugin classes (other built-in controls/plugins, external
  plugins, MIDI CC-linked targets, MIDI import-created Event Automation, live
  recorded controller automation) require their own preregistered recipes,
  GUI-visible binding facts, exact approvals and per-class gates. Event
  Automation created by live recording or MIDI import is still Event
  Automation, never a raw saved MIDI message count; recording/playback/hardware
  routes need separate review before use.
- Each fixture needs its own exact approval and its own per-era/per-profile
  gate; era framing never inherits field support.

No hash, filename or expectation for expansion fixtures is preregistered by
this document. Do not fabricate them from another build, from oracle
agreement, from byte editing or from personal production projects.

## Evidence and approval sequence for any new fixture

1. Preregister the recipe privately (F11 baseline copy, exact build/executable
   hash, tempo/PPQ/format, baseline facts, exact GUI operations/readouts,
   expected field presence/counts and explicit absence claims) before creation
   or byte inspection. Record the matching FL Studio executable/build
   provenance privately.
2. Save once through the matching GUI; record GUI facts (Event Editor target
   list/Browser entries per pattern, exact drawn-event readouts, MIDI Out
   Channel/Patch/Bank/Port values or other registered settings, tempo, PPQ,
   channel/pattern context) before saving and before any byte/parser/oracle
   inspection. Do not play the project, import MIDI or use external hardware
   unless a later slot explicitly registers that path.
3. Hash the original raw save and reopen it in the matching build without
   saving or playback. Confirm all registered GUI facts and the raw hash are
   unchanged; unexplained notes/content make the candidate blocked/inconclusive.
4. Before any sanitation, obtain Gui's explicit written authorization for
   narrow registration-event removal. Only if authorized, sanitize only the
   exact-build registration event if present. First measure and record the
   payload/framing length in the `26.2.2.5885` candidate; do not assume the
   historical 16+2 bytes from `26.1.0.5530` or 40+2 from `25.1.3.4922`. Remove
   only the verified registration bytes and correct the FLdt length; prove
   every retained event byte-identical by direct-splice comparison. Never edit
   Event Automation, pattern, plugin-state, MIDI Out or other project-data
   bytes. Reopen the sanitized candidate in the matching build without saving
   or playback and require every registered GUI fact and the sanitized hash
   unchanged. If authorization is withheld, or the exact-build registration
   event cannot be isolated and removed without changing other bytes, the
   candidate is blocked; preserve it privately and do not edit it.
5. Only after GUI expectations, sanitized hashes and sanitation are frozen,
   inspect sanitized bytes read-only: complete event framing, channel/pattern
   declaration order/scope, event-automation payload count/scope, built-in
   MIDI Out state-record association and opaque boundaries, and explicit
   separation of GUI facts from structural observations. Run
   PyFLP-community/flpkit differentials as test-time oracles only; disagreement
   never revises GUI expectations, and missing oracle coverage is recorded as
   missing evidence.
6. Prepare `FIXTURE_APPROVAL.md` with exact filenames, sizes, raw and
   sanitized SHA-256, expectation-file hash, provenance/license, sanitation
   inventory and bounded privacy review (Latin-1 + both UTF-16LE alignments;
   no registration, non-Public home path, account, email, embedded
   audio/image, or nonempty unexpected sample/note payload; opaque plugin
   state noted as not exhaustively decoded and kept out of expectation/test
   text). Keep raw saves, screenshots and detailed receipts private.
7. Ask the owner to approve those exact bytes/expectations. Only after exact
   approval, publish in a focused corpus PR: force-add named FLPs, update the
   manifest and the privacy allowlist at their approved hashes, preserve all
   existing hashes, and keep the design/parser unchanged in that PR. A design
   or parser PR is never privacy approval.

## Constructed defense cases (no GUI proof)

In-memory byte arrays only (never committed FLPs without their own approval):
missing/duplicate/orphan Event Automation records; unfamiliar data-set
signatures; contradictory counts, lengths or pattern scopes; zero on a present
data-set; missing/duplicate/unknown built-in MIDI Out state records; malformed
or oversized event-213 state; wrong plugin class; native Automation Clip
event-234/233 bytes offered as event-automation input; notes/mixer/unknown
events offered as sources; truncated records and arithmetic/aggregate
overflow; wrong PPQ/format/header counts; duplicate saved IDs or version
markers; N15-shaped unknown record bytes; and familiar-but-unqualified saves
refused as non-zero. They verify refusal defenses; they never qualify a layout,
a field, a plugin class, an era or an empty-set rule.
