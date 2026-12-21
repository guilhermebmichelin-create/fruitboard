# PP-3 slice 5 owner fixture checklist: generator names for other eras

Status: **Owner checklist only; all four `26.2.2.5885` slots remain unfilled
and no fixture is created or approved.** Derived from the merged
[controlled fixture preregistration](generator-names-fixture-preregistration.md)
(PR #646), the parent [design](README.md) and
[fixture plan](fixture-plan.md). Audit status (2026-12-21): the current parser
still qualifies generator names only for exact `26.1.0.5530` (plus the separate
FL 21 five-field promotion); see the
[fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md).
This checklist changes no parser, code, corpus, manifest or expectation file,
and creates no FLP. Related issue:
[#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399)
stays open; this document does not close it.

Use one candidate per slot, starting each time from a separate independent
copy of approved F11. Make only the registered GUI change for a slot. Fill
every blank privately **before** opening or inspecting candidate bytes. A
blank, changed fact, or unobservable fact means stop: mark the slot
blocked/inconclusive.

## 0. Profile gate - stop if any line does not match

- [ ] FL Studio build is exactly `26.2.2.5885` (FL2026 era). Record the About/build
      display and the actual executable SHA-256 used for every candidate; do
      not reuse the historical `26.1.0.5530` hash
      `a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67`.
- [ ] Baseline is a fresh independent copy of F11 `FIX-FL2026-MIN.flp`,
      46,589 bytes, SHA-256
      `e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee`.
      Never overwrite F11. The committed F11 is historical `26.1.0.5530` and
      never serves as a `26.2.2.5885` fixture by itself.
- [ ] Project facts confirmed in the GUI: header format `0`, PPQ `96`,
      constant `130` BPM, one empty built-in Sampler with File `(none)`, and
      no notes, sample file, Playlist content, effects, automation, external
      plugin or playback beyond the registered change.
- [ ] F14 `FIX-FL2026-3XOSC.flp` (47,881 bytes, SHA-256
      `d4acf044b447ff578a59070c2020aeacf5a473de2ce97821e8d2dc25a5904ec5`) is
      only a historical `26.1.0.5530` shape reference; it is not evidence for
      `26.2.2.5885`.

No other 26.x build, PPQ, format or era-only framing result substitutes for
this profile. Pending representatives `25.2.4.5242` and `26.1.1.5547` remain
unqualified and gain nothing here.

## 1. Register before saving (private note per slot)

Record, before any byte, parser or oracle inspection: slot label; F11 source
hash; FL Studio build and executable hash; format/PPQ; tempo; the exact GUI
gestures; channel rows with editable labels; generator identities the GUI
shows; File state for each channel; the one registered contrast; and expected
per-item statuses.

## 2. The exact slots - one gesture, one expected fact set

| Slot | The one GUI gesture | Write down before saving | Reopen must confirm | Proves only |
| --- | --- | --- | --- | --- |
| `GEN-PRIMARY-CLASS-LABEL` | On an independent F11 copy, keep the original empty Sampler unchanged and add one stock built-in native generator channel; rename its editable label so it differs from the generator identity shown by the GUI | Both channel labels: ____; both generator identities: ____; File `(none)` for both: ____; no notes/sample/playlist/effects/external plugin/playback: ____ | Same channel rows, labels and generator identities | After exact approval and later gate: unchanged Sampler reports inferred literal `Sampler`; native channel reports `extracted` only for the GUI-registered class identity frozen for this candidate; editable label stays in `channelNames` only |
| `GEN-MULTI-DEFAULT` | On a separate F11 copy, clone the empty built-in Sampler to three channels with no stored labels and no other content change | Three GUI channel rows: ____; File `(none)` state: ____ | Same three rows and File state | After gate: three literal inferred `Sampler` values with no positional suffix; channel-label inference stays separate and never supplies generator names |
| `GEN-CLIP-REFUSAL` | On a separate F11 copy, keep the Sampler and add exactly one GUI-visible clip channel of a non-Sampler kind (the automation-clip shape used by F23 at `26.1.0.5530`) | Visible clip row and its label: ____; confirm no other change: ____ | Same clip row and label | Clip item stays `unsupported` with `GENERATOR_CLASS_UNVERIFIED`; aggregate is `unsupported` with per-item states and no consolidated value list; an empty class on a clip type never becomes a Sampler default |
| `GEN-WRAPPER-REFUSAL` | On a separate F11 copy, add one wrapper-hosted channel only if the matching `26.2.2.5885` GUI exposes a stock-only case with no external plugin and no personal file | Wrapper row, displayed hosted identity, and label: ____; stock-only confirmation: ____ | Same wrapper row and displayed identity | Refusal only: no hosted name is extracted for `26.2.2.5885` under this packet; a wrapper container class is not an instrument. If no stock-only case exists, mark this slot blocked with a recorded packet; do not substitute an external plugin or personal project |

A candidate may serve more than one gate only if each field's facts were
separately registered before the save. Add no custom name, third-party plugin,
audio/sample data, notes, playback, recording or other project change beyond
the registered contrast.

## 3. Save, reopen, sanitize - in this order

1. Open a separately copied F11 in the matching build `26.2.2.5885`, confirm
   section 0, and apply only the slot's one GUI change. Do not play the
   project. Capture the GUI facts before saving and before any byte, parser or
   oracle inspection.
2. Save once to a private candidate path; record the raw byte size and raw
   SHA-256.
3. Reopen in the same build without saving or playback. Every registered GUI
   fact and the raw hash must be unchanged, or the candidate is inconclusive.
4. Sanitize only the exact-build registration event, if present. First verify
   and record the payload/framing length in the `26.2.2.5885` candidate; do
   not assume the 16-byte payload and 2-byte framing measured for
   `26.1.0.5530`. Remove only the verified registration bytes, correct the
   `FLdt` length, and prove by direct-splice comparison that every retained
   event is byte-identical. Never patch generator, label or other project
   content.
5. Reopen the sanitized candidate without saving or playback; confirm the same
   GUI facts and unchanged sanitized hash. If the candidate cannot reopen
   without a personal path or external private project data, it fails privacy
   eligibility.
6. Only after GUI facts, raw/sanitized hashes and sanitation are frozen,
   inspect complete event framing read-only: channel declaration order, scoped
   event 201 class text versus event 203 label separation, type-0 empty class
   versus type-2 stored class, and text bounds. PyFLP-community `2.3.0` and
   flpkit `0.9.0` are test-time oracles only; disagreement never edits a GUI
   expectation or defines a name.

## 4. Approval package (private, per exact sanitized candidate)

Prepare a private `FIXTURE_APPROVAL.md` containing: final candidate filename;
byte size; raw and sanitized SHA-256; expectation-file hash; exact
build/executable provenance; F11 source/license; full GUI receipt including
channel rows, labels, generator identities and File state; sanitation
inventory with verified `26.2.2.5885` registration length; oracle findings;
and bounded privacy results.

- [ ] Bounded privacy scan passes: Latin-1 and both UTF-16LE alignments show
      no registration data, non-Public home path, account/email identifier,
      embedded audio/image signature, personal project name or unexpected
      nonempty sample/note payload. Opaque plugin state is noted as not
      exhaustively decoded; that is not a privacy certification.
- [ ] Owner approves the exact sanitized bytes and exact expectation hash in
      writing. Only then may a separate fixture-only PR add the sanitized FLP,
      expectation record, manifest entry and hash-specific privacy allowlist
      entry, preserving all existing hashes and passing
      `node scripts/verify-repository-privacy.mjs`. Parser/application
      behavior stays out of that PR; each profile/era expansion needs its own
      later gate and approval.

For `GEN-WRAPPER-REFUSAL`, if no stock-only GUI case exists, record a blocked
packet documenting the limitation; no fixture bytes exist for that slot, and
its refusal assertion remains unqualified while hosted names stay unsupported.
The blocked packet does not block implementation gated on the other three
slots.

## 5. Blockers - stop and report, do not improvise

- Build/executable hash, tempo, PPQ, format or baseline facts differ from
  section 0, or a registered fact is unobservable or changes on reopen.
- The `26.2.2.5885` build's GUI does not expose the registered fact: mark the
  slot blocked/inconclusive. Never substitute a hand-edited FLP, another
  build, historical `26.1.0.5530` F14/F11 controls, an oracle guess or a
  personal project.
- Any extra content was added (third-party plugin, custom name, notes,
  samples, automation, playback/recording): the candidate proves nothing.
- Do not treat raw generic parser output or the experimental unverified-build
  flag as qualification evidence; default native validation discards an
  unverified `26.2.2.5885` reply and no `26.2.2.5885` name may be emitted
  until all gates pass and a separate implementation slice lands.
- Other builds/eras (`25.2.4.5242`, `26.1.1.5547`, FL 20, FL 21, FL 2024,
  FL 2025, any second 26.x) need their own preregistration and fixture gate.
  FL 20/FL 21 use owner-existing saves under PP-2 with no old install; F49/F50
  use matching installed FL 2024/2025 builds, never `26.2.2.5885`; no FL 22 or
  FL 23 slot exists.

## Validation for this checklist document

Docs-only: no FL Studio run, fixture generation, local build or Cargo cache is
needed, and no storage preflight applies. Run `pnpm.cmd lint:docs` and
`pnpm.cmd privacy:check`; normal required PR CI applies to the new head.
Future fixture evidence stays in a private owner-controlled location, with
raw/sanitized files separate and hashes recorded, never in a compiler cache.
