# PP-3 slice 2 controlled MIDI fixture preregistration

Status: **RETIRED as preregistered on 2026-12-20 (owner decision, 22:25
BRT).** No MIDI fixture was created, sanitized or approved, and the six
requested slots are retired and not reused. The 2026-12-20 matching-build
attempt and route research found 0 of 6 slots qualifying in FL Studio
`26.2.2.5885`: FL Studio stores controller movements as Event Automation and
MIDI Out settings as opaque plugin configuration, not as raw saved MIDI
channel messages; SysEx had no native project-storage route. The one private
`MIDI-EMPTY` raw save was blocked by an unresolved four-C5-note reopen
discrepancy and was never approved. The historical recipes below are retained
for traceability only and authorize no fixture work, byte editing or
implementation. Replacement scope:
[PP-3 event-automation and plugin-configuration controlled fixture preregistration](../event-automation-plugin-summaries/controlled-fixture-preregistration.md).

Historical status before retirement: **Draft for Gui review; no MIDI fixture
has been created or approved.** This companion preregistration is based on
`main` at `94ea4f99` (after PR #638). Gui approved the exact-profile change on
2026-12-20: the first-qualification profile is the installed FL Studio build
`26.2.2.5885`, and fixture evidence will cover that build. This approval
changes only the build number; it does not approve any candidate fixture or
replace Gui's approval of each candidate. The owner-decided PP-3 order places
MIDI summaries after automation and before mixer effects. The order authorizes
planning this slice; it does not approve these recipes or any fixture bytes.
Gui's go is required before this critical design document is merged, and exact
owner approval of all six first-profile fixtures is required before MIDI
summary implementation begins.

Parent [slice design](README.md) and [fixture plan](fixture-plan.md). This
document adds no FLP bytes, does not change existing expectations or the
corpus manifest, and defines no parser behavior. Its structure follows the
controlled automation preregistration in [PR #629](https://github.com/guilhermebmichelin-create/fruitboard/pull/629).

## Question and bounded output

Can the first MIDI-summary profile count five saved message classes from
genuine, deliberately authored FL Studio saves while keeping event values
opaque and refusing unverified layouts?

The only proposed outputs are per-class presence and bounded counts for:

- Control Change (CC), with CC 0 and CC 32 treated as two ordinary CC records;
- pitch bend;
- channel pressure;
- program change; and
- SysEx blob presence, count, and bounded total byte size.

Do not decode controller numbers or values, bank/program meaning, pitch or
pressure values, channel numbers, tick positions, or musical meaning. Do not
read MIDI from plugin state. Do not count notes, slide/portamento records,
step records, event automation, initial-controller values, or mixer records
as MIDI controller messages. The GUI may show channel or pattern context for
a fixture, but this preregistration does not qualify channel/pattern binding
as an output field.

## Exact first-qualification profile

Every required fixture must be a genuine synthetic save from FL Studio
`26.2.2.5885` (FL2026), with header format `0` and PPQ `96`. The accepted
layout additionally requires the complete channel section, a matching header
channel count, unique saved IDs, and the initial content ordering identified
in the parent design. Keep the project at 130 BPM to match the approved F11
baseline; tempo is a controlled fixture condition, not a MIDI field.

Use an independent copy of the approved F11 baseline,
`FIX-FL2026-MIN.flp`, SHA-256
`e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee`.
F11 is a 130 BPM FL Studio 2026 save with one empty built-in Sampler, File
`(none)`, and an empty Playlist. Do not edit or overwrite F11. The existing
F11 bytes are only a baseline: their GUI record does not register a complete
empty MIDI-controller set and cannot qualify extracted zero.

The prior exact-profile verification in PR #629 recorded the FL Studio
`26.1.0.5530` executable SHA-256
`a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67`. That
hash is historical and does not identify the approved `26.2.2.5885`
executable. Gui must record the executable hash actually used for each new
save; do not reuse the prior hash as evidence for this profile.

Do not use `24.1.0.4225`, `25.1.3.4922`, `21.2.2.3914`, another 26.x build,
or an era-only framing result to satisfy this gate. Those builds have no MIDI
qualification in the current corpus. `25.2.4.5242` and `26.1.1.5547` remain
unverified candidates in the parent design. A later build, era, format, or
PPQ needs its own preregistered per-profile gate.

## Owner fixture slots required before implementation

Gui must supply one separate owner-approved genuine save for each of these
six slots, all from the exact first-qualification profile above. Every
positive save is a one-class case based on an independent F11 copy; other
controller classes stay empty. The expected count below is the minimum GUI
expectation that must be frozen before saving and before byte inspection.

| Required slot | Registered GUI action/content | Expected class result | Extra GUI evidence to record |
| --- | --- | --- | --- |
| `MIDI-CC` | Save one CC 0 (bank-select MSB) and one CC 32 (bank-select LSB), with no other CC events. | CC present, count 2; all other classes absent. | The exact two GUI gestures and displayed CC numbers/values; do not assign program semantics. |
| `MIDI-PITCH-BEND` | Save exactly one pitch-bend event and no other controller class. | Pitch bend present, count 1; all other classes absent. | The GUI control used, the displayed gesture/readout, and its pattern/channel context if shown. |
| `MIDI-CHANNEL-PRESSURE` | Save exactly one channel-pressure event and no other controller class. | Channel pressure present, count 1; all other classes absent. | The GUI control used, the displayed gesture/readout, and its pattern/channel context if shown. |
| `MIDI-PROGRAM-CHANGE` | Save exactly one program-change event and no other controller class. | Program change present, count 1; all other classes absent. | The GUI control used and displayed program/bank selection; values remain opaque to the proposed parser output. |
| `MIDI-SYSEX` | Save exactly one SysEx blob and no other controller class. | SysEx present, count 1, total byte size equal to the preregistered length; all other classes absent. | Register sender and length before creation; use synthetic data only. |
| `MIDI-EMPTY` | Save a separate same-profile control with no CC, pitch-bend, channel-pressure, program-change, or SysEx event. | The complete recognized set is empty; all five classes may qualify extracted zero only after this gate passes. | Show each relevant GUI event/editor view empty and record the complete set being claimed absent. |

These are requested slot names, not approved corpus filenames. This document
does not assign final filenames, hashes, expected-values files, or byte
expectations to any candidate. Gui must write the exact GUI path and gestures,
project tempo/PPQ, channel/pattern context, class presence/counts, and (for
SysEx) sender and byte length into a private preregistration receipt before
creating or inspecting each candidate. If FL Studio cannot produce or show a
registered fact, stop and report the slot as blocked; do not replace it with
a byte edit, an oracle guess, or a save from another build.

The existing files listed in the parent [fixture plan](fixture-plan.md) are
distinction and refusal controls only. In particular, F11 and F17 cannot
stand in for `MIDI-EMPTY`; the piano-roll, automation, mixer, and
`FB5530-*` controls do not register MIDI controller facts. None of the six
required slots is currently filled.

## GUI-first creation and evidence sequence

1. Before touching a candidate, privately record its slot, independent F11
   baseline hash, exact FL Studio build and executable hash, 130 BPM, PPQ 96,
   format 0, channel/pattern setup, exact GUI action, expected per-class
   presence/counts, and the absence claims. For SysEx, also register sender
   and intended byte length. Do not inspect candidate bytes or consult an
   oracle while setting these expectations.
2. Open the independent F11 copy in the matching build. Confirm the About
   build, tempo, PPQ, format, empty built-in Sampler, File `(none)`, and the
   intended channel/pattern context. Add only the one registered positive
   case, or keep the empty control empty. Do not play the project.
3. Record the GUI-visible facts before saving, including the exact gesture,
   class presence/counts, the visible state of other controller classes, and
   any registered sender/length or channel/pattern context. Save once to a
   private candidate path, record the raw SHA-256, then reopen in the same
   build without saving or playback. Confirm the GUI facts and raw hash are
   unchanged.
4. Sanitize only the exact-build registration event if present. First verify
   and record the payload/framing length in the `26.2.2.5885` candidate; do
   not assume the 16-byte payload and 2-byte framing measured for
   `26.1.0.5530`. Remove only the verified registration bytes and correct the
   FLdt length. Prove by direct-splice comparison that every retained event
   byte is unchanged.
   Reopen the sanitized candidate in the matching build without saving or
   playback and confirm the registered GUI facts and sanitized SHA-256 stay
   unchanged. Do not patch MIDI or project-content bytes.
5. Only after the GUI expectations and sanitized hash are frozen, inspect the
   file read-only. Check complete event framing, declaration order/scope,
   class record counts, SysEx length handling, and the exact unrecognized or
   ambiguous records. Keep structural observations separate from GUI facts;
   a byte offset or payload shape alone does not name a MIDI class.
6. Run PyFLP-community `2.3.0` and flpkit `0.9.0` as test-time differential
   oracles only. Compare only registered presence/counts and SysEx blob count
   and size. They are not ground truth, production dependencies, or shipped
   components. If either oracle disagrees with GUI, mark the slot
   inconclusive and investigate; never edit the GUI expectation to match an
   oracle. Record missing oracle coverage as missing evidence.
7. Prepare a private `FIXTURE_APPROVAL.md` packet for each exact candidate:
   final candidate name, size, raw and sanitized SHA-256, expectation-file
   hash, exact build/executable provenance, source/license, GUI evidence,
   sanitation inventory, oracle results, and bounded privacy findings. Scan
   Latin-1 and both UTF-16LE alignments for registration data, non-Public
   home paths, accounts, emails, embedded audio/images, and unexpected
   nonempty sample/note payloads. Record opaque state as not exhaustively
   decoded. Keep SysEx payload contents out of the approval packet and
   expectation file; record only the sender, length, and fixture hash.
8. Request Gui's written approval of that exact candidate and expectations.
   Only after all six first-profile packets are approved may a focused corpus
   PR add the new FLPs, expectation records, manifest entries, and privacy
   allowlist hashes. That fixture PR must not contain parser or application
   behavior changes. Synthetic SysEx payload bytes may be committed only
   inside the exact sanitized FLP after Gui approves that file and hash; its
   expectation record contains no payload contents. Raw saves, screenshots,
   and detailed receipts stay private outside Git and outside disposable
   compiler caches.

## Oracle, extraction, and fail-soft boundary

GUI observations remain the source of expected values. PyFLP-community and
flpkit can corroborate the registered fields but cannot define the expected
result or assign meanings to event bytes. PyFLP-community stays an isolated
test-time oracle under the existing RM-6 decision; it is never packaged or
used as a production parser.

Until the six-fixture gate passes, no MIDI class emits an extracted count.
An unverified build returns `MIDI_DETAILS_UNVERIFIED_BUILD` and keeps all MIDI
classes `unsupported` or `unavailable`; verified metadata outside MIDI stays
readable. Missing payload or an absent record is not zero. Zero is allowed
only for the complete recognized empty set in the exact qualified profile.
Unknown events are skipped only when their checked lengths permit it; an
invalid length remains a typed failure. One contradictory or ambiguous
controller scope withholds that scope without discarding unrelated verified
fields, and no partial count is emitted for the refused scope. SysEx payload
contents never appear in parser outputs, logs, sync payloads, or expectation
files. Synthetic payload bytes may remain inside the exact sanitized FLP
fixture committed after Gui approves that fixture's bytes and hash.

This preregistration does not authorize era-wide support, controller values,
channel/pattern binding, tick decoding, plugin-state inspection, or production
MIDI behavior. Other builds and classes remain withheld until their own
owner-approved genuine-fixture gates pass.

## Storage and validation boundary

This PR is documentation only. It needs no FL Studio run, fixture generation,
local build, Cargo cache, or retained binary. Updated-head docs-policy and
normal required PR checks apply. CI cannot establish the matching-build GUI
facts or replace the fixture approval receipts. The future fixture evidence
must remain in a private owner-controlled location, with raw and sanitized
files clearly separated and hashes recorded; never store source FLPs or
receipts in a Cargo cache. Do not create corpus, manifest, privacy-allowlist,
or expected-value changes in this preregistration PR.

After the fixture gate, implementation, parser tests, native validation,
immutable storage, and Library display remain separate work under the parent
design's acceptance criteria. Any later heavyweight validation must follow
the 30 GiB reserve, one-owner cache, single-build window, and retained-evidence
rules in `DEVELOPMENT.md`; this documentation task creates no build cache.

## Sources and approval

- Owner-decided PP-3 slice order: [owner decisions, PP-3](../owner-decisions-20261216.md).
- Phase 3 remaining-field and one-field-at-a-time direction:
  [ROADMAP.md](../../../ROADMAP.md#phase-3-proposed-issues-and-prs).
- MIDI output boundaries, exact-build gate, and current refusal controls:
  [MIDI slice design](README.md) and [fixture plan](fixture-plan.md).
- F11 baseline provenance, exact bytes, and hash: [parser corpus manifest](../../../fixtures/parser-corpus/manifest.md).
- Automation preregistration pattern:
  [PR #629's Playlist visibility preregistration](../automation-targets-curves-placement/playlist-visibility-preregistration.md).

Gui review is still required before merge. A design-document review does not
approve candidate bytes. The MIDI implementation gate opens only after Gui
approves all six exact first-profile fixtures and expectations.
