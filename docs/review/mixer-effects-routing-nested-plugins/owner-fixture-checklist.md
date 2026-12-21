# PP-3 slice 3 owner fixture checklist: mixer effects, routing and sends

Status: **Owner checklist only; no fixture created or approved.** Derived from
the merged [controlled fixture preregistration](controlled-fixture-preregistration.md)
(PR #643, merge commit `eecb76b0`; profile amended to `26.2.2.5885` by PR #653
under Gui's 2026-12-20 22:36 BRT decision), its parent [design](README.md) and
[fixture plan](fixture-plan.md). Audit status (2026-12-21): all six slots
remain unfilled and the parser still has no slice-3 implementation for the
`26.2.2.5885` profile; see the
[fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md).
This checklist changes no parser, code,
corpus, manifest or expectation file, and creates no FLP. Related issue #399
stays open; this document does not close it.

Use one candidate per slot, starting each time from a separate copy of F18.
Make only the registered GUI change for a slot (`MIXER-UNTOUCHED-CONTROL`
takes no project or mixer change). Fill every blank privately **before**
opening or inspecting candidate bytes. A blank, a changed fact, or an
unobservable fact means stop: mark the slot blocked/inconclusive.

## 0. Profile gate — stop if any line does not match

Gui approved the exact-profile change on 2026-12-20 (22:36 BRT): the
first-qualification profile is installed FL Studio `26.2.2.5885`, and fixture
evidence covers that build. The prior `26.1.0.5530` executable hash
`a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67` is
historical and does not identify `26.2.2.5885`; the 16 payload + 2 framing
sanitation sizes in section 3 are 26.1-measured and must be re-measured for
`26.2.2.5885` before use.

- [ ] FL Studio build is exactly `26.2.2.5885`. Record the actual executable
      SHA-256 used for every candidate; do not reuse the historical
      `26.1.0.5530` hash.
- [ ] Baseline is a fresh copy of F18 `FIX-FL2026-MIXER-DEFAULT.flp`,
      46,571 bytes, SHA-256
      `d66225e0b36a39ed27e2473d7ad51b410e1f2f6b5ec21009ebf8a011b86126c3`.
      Never overwrite F18. The committed F18 is historical `26.1.0.5530` and
      never serves as the target-build empty control.
- [ ] Project facts confirmed in the GUI: 130 BPM, FLP format 0, PPQ 96, one
      built-in Sampler with File `(none)`, complete eighteen-record mixer
      section (ordinary positions 1–16; Master position 0; Current
      position 17), and no notes/steps, media, external plugins, automation
      or other unregistered content.

No other 26.x build, PPQ, format or era is covered by this checklist. The
historical `26.1.0.5530` corpus (including F18-F21) remains historical
context and is not a substitute for `26.2.2.5885`.

## 1. Register before saving (private note per slot)

Record, before any byte, parser or oracle inspection: slot label; F18 source
hash; FL Studio build and executable hash; format/PPQ; tempo; baseline
channel/project facts; the exact GUI operation (none for
`MIXER-UNTOUCHED-CONTROL`); field-specific expected values; and explicit
absence claims (what must remain untouched).

## 2. The exact slots — one gesture, one expected fact set

| Slot | The one GUI gesture | Write down before saving | Reopen must confirm | Proves only |
| --- | --- | --- | --- | --- |
| `MIXER-UNTOUCHED-CONTROL` (first target-build gate, paired with `MIXER-SLOT-POSITIVE`) | Open a fresh F18 copy in FL Studio `26.2.2.5885`; make no project, mixer or other GUI change; save once | Build/executable SHA-256; confirmed baseline GUI facts (no-change gesture) | Matching-build reopen confirms unchanged GUI facts and raw hash; sanitized reopen confirms unchanged facts and sanitized hash; read-only inspection confirms common eighteen-record section frame (section 3) | Target-build single/empty baseline and common frame only. Never extracted zero or populated-slot grammar; historical `26.1.0.5530` F18 is not a cross-build substitute |
| `MIXER-SLOT-POSITIVE` (first populated gate; paired with `MIXER-UNTOUCHED-CONTROL`) | Load one stock built-in effect into one GUI-visible slot on a named ordinary insert; leave other slots untouched | Insert position/name: ____; slot position: ____; stock effect: ____; populated/empty state of the relevant selectors | Effect remains at the registered position | Populated-slot occupancy for that variant, compared only with `MIXER-UNTOUCHED-CONTROL` saved in `26.2.2.5885`. Both sides must pass their gates and confirm the common eighteen-record section frame. Not effect identity, routing, send or nesting; empty slots are not zero |
| `MIXER-EFFECT-IDENTITY` | Load one stock built-in effect at a registered ordinary insert/slot; do not change preset or parameters | Insert/slot: ____; exact GUI-visible effect name and any GUI-shown class/category text: ____ | Same visible identity and placement | Top-level effect identity as inert text, separate from saved bytes. Independent of the occupancy gate |
| `MIXER-CHANNEL-ROUTING` | From the F18 one-Sampler baseline, make one explicit channel-to-insert assignment in the GUI | Source channel: ____; destination insert position/name: ____; GUI control used: ____; all displayed routing state: ____ | Same GUI assignment | Nothing until a distinct complete byte rule passes; the existing `FB5530-Mixer.flp` GUI fact ("Sampler routed to Insert 1") is not byte-binding evidence |
| `MIXER-INSERT-SEND` | Make one explicit send assignment between the preregistered source and destination insert (or Master, if chosen); alter no other mixer control | Source: ____; destination: ____; exact GUI gesture and direction: ____; displayed level: ____ | Same assignment and displayed level | Presence/count first; saved level only with its own qualified meaning. No audible-routing or dB claim |
| `MIXER-NESTED-PLUGIN` | Load one stock built-in container effect and place exactly one stock built-in effect inside it, where this build's GUI exposes the nesting | Container: ____; nested item: ____; visible hierarchy: ____ | Same hierarchy | Presence/count only after its own bounded grammar qualifies. Plugin state stays opaque; no plugin binary is loaded |

Use the smallest stock effect that makes the intended state visible. Add no
custom name, third-party plugin, audio/sample data, notes, playback,
recording, comments or other project change. A candidate may serve more than
one gate only if each field's facts were separately registered before the
save; a candidate with several changed properties cannot be a one-variable
contrast for any field they confound.

## 3. Save, reopen, sanitize — in this order

1. Open a separately copied F18 in the matching build `26.2.2.5885`, confirm
   section 0, and apply only the slot's one GUI change
   (`MIXER-UNTOUCHED-CONTROL` takes no project or mixer change). Do not play
   the project. Capture the GUI facts before saving and before any
   byte/parser/oracle inspection.
2. Save once to a private candidate path; record the raw byte size and
   SHA-256.
3. Reopen in the same build without saving or playback. Every registered GUI
   fact and the raw hash must be unchanged, or the candidate is inconclusive.
4. Sanitize only the exact-build registration event, if present. First verify
   and record the payload/framing length in the `26.2.2.5885` candidate; do
   not assume the 16-byte event-200 payload and 2-byte framing measured for
   `26.1.0.5530`. Remove only the verified registration bytes, correct the
   FLdt length, and prove by direct-splice comparison that every other
   retained event is byte-identical. Never normalize, reconstruct or patch
   mixer content.
5. Reopen the sanitized candidate without saving or playback; confirm the
   GUI state and unchanged sanitized hash. Only then inspect complete event
   framing read-only, recording structural differences separately from GUI
   observations. Verify the common eighteen-record section frame on the
   sanitized target-build bytes; for `MIXER-UNTOUCHED-CONTROL`, do this
   before pairing it with `MIXER-SLOT-POSITIVE` and compare its structure and
   measurements with historical F18 separately from GUI facts. A frame
   mismatch blocks the slot.
6. PyFLP-community `2.3.0` and flpkit `0.9.0` are test-time oracles only,
   never ground truth. Any disagreement with GUI expectations is an
   unresolved finding; never edit an expectation to match an oracle.

## 4. Approval package (private, per exact sanitized candidate)

Prepare a private `FIXTURE_APPROVAL.md` containing: provisional/final name;
byte size; raw and sanitized SHA-256; expectation-file hash; exact
application/executable provenance; F18 baseline hash; source/license; GUI
evidence; sanitation inventory (including the verified `26.2.2.5885`
registration payload/framing length); oracle findings; and bounded privacy
results.
Keep raw saves, screenshots, GUI receipts and the approval packet private —
outside Git and outside compiler caches.

- [ ] Bounded privacy scan passes: Latin-1 and both UTF-16LE alignments show
      no registration data, non-Public home path, account/email identifier or
      embedded audio/image signature, and no unexpected nonempty sample/note
      payload. Opaque plugin state is recorded as not exhaustively decoded;
      that is not a privacy certification of its contents.
- [ ] Owner approves the exact sanitized bytes and exact expectation hash in
      writing. Only then may a separate fixture-only PR add the sanitized
      FLP, expectation record, manifest entry and hash-specific privacy
      allowlist entry, preserving all existing hashes and passing
      `node scripts/verify-repository-privacy.mjs`. Parser/application
      behavior stays out of that PR; each field's implementation is a later
      backend PR, and approval of one field never approves another.

## 5. Blockers — stop and report, do not improvise

- Build/executable hash, tempo, PPQ, format or baseline facts differ from
  section 0, or a registered fact is unobservable or changes on reopen.
- This build's GUI does not expose the registered fact: mark the slot
  blocked/inconclusive. Never substitute a hand-edited FLP, another build or
  an oracle guess, and never search private project folders for candidate
  FLPs.
- Any extra content was added (third-party plugin, custom name, notes,
  samples, automation, playback/recording): the candidate proves nothing.
- Empty or absent slots are never extracted zero; that needs its own
  separately qualified empty-state rule. Committed F18 is historical
  `26.1.0.5530` framing/control, not a populated-slot example and not a pair
  for `26.2.2.5885`. If `MIXER-UNTOUCHED-CONTROL` has mismatched provenance
  or fails the common eighteen-record section frame, stop and mark
  `MIXER-SLOT-POSITIVE` blocked; never compare across builds.
- Other builds/eras (`25.2.4.5242`, `26.1.1.5547`, FL20, FL21–23,
  FL2024–2025, any second 26.x) need their own owner inventory,
  preregistration and fixture gate. Era framing alone grants no field
  support, and the historical `26.1.0.5530` corpus (F18-F21, F11, F13,
  `FB5530-*`; see the [fixture plan](fixture-plan.md)) supplies framing and
  refusal behavior only, never a positive slice-3 assertion or a
  target-build control pair.

## Validation for this checklist document

Docs-only: no FL Studio run, fixture generation, local build or Cargo cache
is needed, and no storage preflight applies. Run `pnpm.cmd lint:docs` and
`pnpm.cmd privacy:check`; normal required PR CI applies to the new head.
Future fixture evidence stays in a private owner-controlled location, with
raw/sanitized files separate and hashes recorded, never in a compiler cache.
