# PP-3 slice 1 controlled Playlist visibility preregistration

Status: **Draft for Gui review; controlled fixture not created or approved.**
This document was prepared against fresh `origin/main` at
`16c3ee7a814adbf7017818d571d3abb091813d56` on 2026-12-19. Gui approved the
PP-3 automation slice on 2026-12-19. This is a critical supplemental design
record: Gui's go is still required before this document is merged. The
visible-rectangle decision below was settled on 2026-12-19; the one-tick
treatment remains open.

Parent [slice design](README.md) and
[fixture plan](fixture-plan.md). This is a documentation-only preregistration.
It adds no FLP bytes, changes no existing expectation, approves no fixture,
and defines no parser implementation or heuristic.

Follow-up context: implementation commit `58058ef6` stopped before edits, and
investigation `d7f180ec` found no verified F23/F45 discriminator.

## Question and bounded contrast

Owner decision (2026-12-19): automation placement is the visible, nonempty
Playlist rectangle. A saved Playlist record without a visible nonempty rectangle
does not count as a placement.

- F23 has one native Automation Clip, three editable points, a visible Track 1
  rectangle from bar 1 to bar 2, and an 88-byte event-233 payload.
- F45 has one native Automation Clip and one editable point. The GUI showed no
  visible nonempty rectangle, yet the saved event-233 payload is also 88
  bytes. Its point curve differs from F23, so F23 and F45 do not isolate
  Playlist visibility.
- The reported raw observations are: event-233 offset 8 is 384 in F23 and 1
  in F45; byte 32 is 1 in F23 and 8 in F45. F40 has byte 32 equal to 2 in a
  different four-point save. These differences have no verified field
  meanings. `payload length > 1` remains a candidate only.
- An 88-byte record was observed in the FL2026 corpus. Its stride is
  FL2026-specific and must not be carried into another build or era.

The proposed contrast uses F23 as the existing visible control and authors a
private variant in the matching GUI. The intended sole project-content change
is to the Playlist occurrence: shorten its displayed extent to one tick while
leaving the Automation Clip object and its three-point curve unchanged. At
96 PPQ, the intended edge readout is `001:01:001`, one tick after the existing
start `001:01:000`. Record what the GUI actually shows at the same Playlist
zoom and track height as the F23 observation. Do not assume in advance that a
one-tick occurrence will be invisible, or that its saved bytes represent a
placement.

F42 remains the existing control for an explicitly removed occurrence (empty
event-233 payload with the F23 curve retained). It is not a substitute for
this contrast: it does not test a saved record with no visible nonempty
rectangle.

## Owner creation steps

All raw candidates, screenshots, receipts, and intermediate files stay in a
private owner-controlled location outside Git. Do not edit or overwrite the
approved F23 file.

1. Start from an independent copy of F23
   `FIX-FL2026-AUTOMATION.flp`, SHA-256
   `23b764e4220fc5e48ffbd4a99c602bda092c032ef35b9b2d5b785250b622cf7f`.
   Keep F23 itself as the visible control. Use a new private candidate name
   such as `FIX-FL2026-AUTO-1T-CANDIDATE.flp`; this is not an approved corpus
   filename.
2. Open the copy in FL Studio 2026 v26.1, build 5530
   (`26.1.0.5530`; executable SHA-256
   `a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67`).
   Confirm the About display, 130 BPM, 96 PPQ, the unchanged empty built-in
   Sampler, and the single native `Sampler - Channel volume` Automation Clip.
3. Before saving or inspecting bytes, record the GUI baseline: one automation
   object; target-link text `Sampler - Channel volume`; three editable points
   at `001:01:000` / `-5.2dB`, `001:09:000` / `-12.8dB`, and `002:01:000` /
   `-5.2dB`; tension handles excluded; LFO disabled; one Playlist occurrence
   on Track 1 from bar 1 to bar 2. These are F23's registered observations.
4. In the Playlist only, use the FL Studio GUI to shorten the right edge of
   that same occurrence to one tick after its unchanged start. Use the finest
   GUI snap/zoom needed and record the displayed start and end readouts. Do
   not add, remove, clone, rename, move, or edit the automation object or any
   curve point. Do not play the project. If the GUI cannot make the one-tick
   edge without changing the curve, stop and record that this authoring path
   could not produce the registered contrast; do not substitute a byte edit,
   a deleted occurrence, or a changed curve.
5. Record the Playlist appearance at the same zoom and track height used for
   the F23 observation, including whether a nonempty rectangle is visible.
   Capture the actual GUI facts before saving and before any byte, parser, or
   oracle inspection. If the one-tick occurrence is still visibly nonempty,
   record that result as-is; do not relabel it as invisible.
6. Save once to the private candidate path. Record its raw SHA-256. Reopen the
   raw save in the same build without saving or playback; verify the registered
   automation facts and Playlist readouts, and confirm the raw hash is
   unchanged.
7. Sanitize only the exact-build registration event, if present: remove its
   16-byte payload and 2-byte framing, correct the FLdt length, and prove by
   direct-splice comparison that every other retained event is byte-identical.
   Do not normalize or patch Playlist or curve bytes. Run the fixture-plan's
   bounded privacy review, including Latin-1 and both UTF-16LE alignments.
8. Reopen the sanitized candidate in the matching build without saving or
   playback. Confirm the same registered GUI facts and unchanged sanitized
   hash. Keep raw saves, screenshots, and detailed receipts private.
9. Only after the GUI facts and hashes are frozen, compare the bounded event
   framing read-only. Compare event 234 with F23 to confirm the curve stayed
   byte-identical, and record the complete event-233 payload and all observed
   differences without assigning field meanings. Run PyFLP/flpkit only as
   test-time differential oracles; neither may revise the registered GUI
   facts.
10. Prepare a separate `FIXTURE_APPROVAL.md` packet with exact candidate name,
    size, SHA-256, expectation-file hash, build/executable provenance,
    license, sanitation inventory, privacy findings, and the one-tick GUI
    observation. Ask Gui to approve those exact bytes and expectations before
    any corpus, manifest, privacy allowlist, or test change.

If sanitation, reopen, privacy, or direct-splice checks fail, the candidate is
not eligible for approval. Preserve the failure receipt privately and do not
repair the file by changing unregistered bytes.

## Acceptance criteria for the controlled candidate

1. F23 remains byte-identical and is the registered visible control at
   26.1.0.5530, 130 BPM, 96 PPQ.
2. The candidate reopens with the same saved build, tempo, PPQ, channel
   declarations, target-link text, three point ordinals/positions/values,
   tension-handle treatment, and disabled LFO as F23. The only intended edit
   is the Playlist occurrence's right edge.
3. The GUI reports a one-tick extent from `001:01:000` to `001:01:001` after
   reopen. The candidate meets the planned visible-vs-no-visible contrast
   only if it shows no visible nonempty rectangle at the registered F23 zoom.
   If it remains visible, record the one-tick result but mark the visibility
   contrast inconclusive. Under the 2026-12-19 decision, a visible nonempty
   rectangle is a placement; how to treat an invisible one-tick saved record
   remains open.
4. After exact sanitation, the event-234 curve payload is byte-identical to
   F23. Every retained event outside event 233 and necessary FLdt framing is
   byte-identical. If the curve changes or unrelated event data changes, the
   candidate fails the controlled contrast.
5. The candidate has complete bounded event framing and its event-233 bytes
   are recorded in full. An 88-byte payload, an offset value, or a payload
   length comparison alone does not prove the record's meaning. If event 233
   is absent, treat the result as a failed/inconclusive visibility contrast,
   not as proof that the GUI showed zero placements.
6. Raw and sanitized reopens preserve their respective hashes. The bounded
   privacy scan finds no registration event, non-Public home path, account,
   email, embedded audio/image, or nonempty unexpected sample/note payload;
   opaque state is recorded as not exhaustively decoded.
7. No new fixture enters the repository until Gui approves its exact bytes and
   expectations in a separate reviewable packet. This document's approval is
   not fixture-byte approval.

The proposed `length > 1` comparison is not an acceptance rule. No byte offset,
stride, or event length is promoted to a Playlist grammar by this experiment.

## Era and feature limits

This candidate is limited to FL Studio `26.1.0.5530`, FL2026 framing, 130 BPM,
96 PPQ, one built-in Sampler channel, one native channel-volume Automation
Clip, and the registered three-point curve. It does not qualify other FL2026
builds, FL2024-2025, FL21-23, FL20, other PPQ values, targets, event
automation, LFO-enabled curves, or MIDI. The observed 88-byte Playlist record
size is not an era-wide stride. Every later-era or earlier-era field claim
requires its own genuine preregistered fixtures and GUI expectations under the
parent fixture plan.

This design does not qualify placement-to-object binding, tick/track decoding,
automation target binding, or any parser output. Unrecognized or ambiguous
layouts remain unsupported/unavailable; no threshold or heuristic is defined
here.

## Open owner decision - awaiting Gui

1. **How should a one-tick saved record be treated?** If its GUI appearance is
   not a visible nonempty rectangle, should that one-tick record count as a
   placement, remain unqualified, or receive another owner-defined treatment?
   **Awaiting Gui; no choice is made here.**

Record the GUI observation and saved bytes independently. Apply the settled
visible-rectangle meaning above. Do not turn the one-tick question or the
candidate contrast into parser code, a heuristic, a zero-placement claim, or a
corpus expectation before Gui's written decision on one-tick treatment and
exact fixture approval.

## Local validation and storage

This change is documentation only. No local build, Cargo cache, fixture
generation, FL Studio run, or heavy validation output is needed. Updated-head
docs-policy CI and the repository's normal PR checks apply. The future private
fixture work owns its own evidence location and follows the parent fixture
plan's privacy, approval, and storage rules.
