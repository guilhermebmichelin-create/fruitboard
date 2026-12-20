# PP-3 slice 1 fixture gate: automation targets, curves and placement

Status: **Preregistered candidates from the existing corpus; no new fixture
generated or approved.** Parent [design](README.md). Planning source
`04d6a4c6`. This PR adds no FLP bytes and approves no fixture. A separate
fixture PR is required for any new file.

Follow-up: the proposed same-curve Playlist visibility / one-tick contrast is
separately preregistered in
[playlist-visibility-preregistration.md](playlist-visibility-preregistration.md).
That proposal does not amend the existing candidate matrix or qualify a
Playlist field.

## Preregistered candidate fixtures (existing corpus, unchanged)

The following approved genuine saves already exercise slice-1 controls for
one target type (Sampler channel volume) in exact build 26.1.0.5530 at
130 BPM / 96 PPQ. All bytes, hashes, provenance, license and GUI expectations
are owned by the [manifest](../../../fixtures/parser-corpus/manifest.md) and
the frozen expectation files below; this plan only records their candidacy
for slice 1. No expectation is rewritten here.

| Slot / file | GUI objects / placements / editable points | Slice-1 role | Bytes | SHA-256 |
| --- | ---: | --- | ---: | --- |
| F11 `FIX-FL2026-MIN.flp` | 1 channel, 0 / 0 / 0 (no-clip control) | Empty-layout control | 46589 | `e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee` |
| F23 `FIX-FL2026-AUTOMATION.flp` | 1 / 1 / 3 | Baseline target/curve/placement | 47788 | `23b764e4220fc5e48ffbd4a99c602bda092c032ef35b9b2d5b785250b622cf7f` |
| F39 `FIX-FL2026-AUTO-2POINT.flp` | 1 / 1 / 2 | Two-point curve | 47764 | `4d8d08360702daa0620f55c309fbec671919b6160db36244d795add565b393d0` |
| F40 `FIX-FL2026-AUTO-4POINT.flp` | 1 / 1 / 4 | Four-point curve | 47812 | `415d194563f9a01823483c91c9830e0162471b4a4cf14d1e17006cc524450a52` |
| F41 `FIX-FL2026-AUTO-REPEATED.flp` | 1 / 2 / 3 | Repeated placement, same curve | 47877 | `3711c9052417a1f7866027256d75f428b00f25cbf2570e29afccd7416fd6197e` |
| F42 `FIX-FL2026-AUTO-UNPLACED.flp` | 1 / 0 / 3 | Unplaced object, curve retained | 47700 | `0af2da3f0dcc80c5380a7e75838ac905819a6504f7a6f55faa5939d92ec5e6b0` |
| F43 `FIX-FL2026-AUTO-MOVED.flp` | 1 / 1 / 3, middle value moved | Same-count content differential | 47788 | `10a12a7b942844b461eeebcae8295855910abe4c0d8c985132adef01ac087f29` |
| F44 `FIX-FL2026-AUTO-TWO-OBJECTS.flp` | 2 / 2 / 6 (2 + 4) | Two objects, two placements | 48966 | `7df2d97b49f1381ef56fa531aa8670206d6c62bcbddec5d7d9ea41a26b17447f` |
| F45 `FIX-FL2026-AUTO-1POINT.flp` | 1 / null / 1 | One-point edge; placement unqualified | 47740 | `095db65915329afe4b9f94a5d65e73663d7b27e127177c846ee5da24c55dc442` |
| F46 `FIX-FL2026-AUTO-REORDERED.flp` | 2 / 2 / 6 (4 + 2, reordered) | Reorder: names follow curves, IDs reassign | 48966 | `d184654f1243dfbfedf643f00e561d79dafc15eb9a3f9e01a4c0a84a88f5c58d` |
| F47 `FIX-FL2026-AUTO-4POINT-ONLY.flp` | 1 / 1 / 4 | Surviving four-point object | 47818 | `ed0f990f1b9ec31731c50111c84491bd1e4db4f2a8e8a3c4737de7381d1b9e14` |
| F48 `FIX-FL2026-AUTO-REMOVED.flp` | 0 / 0 / 0 (empty native clip set) | Empty-set control | 46593 | `99411e15d5004a24e0566fb9562a748797df749e1ed146a3950a241f3c043c0b` |

Independent GUI expectations live in the frozen files (hash-pinned, never
rewritten here):

- `fixtures/parser-corpus/fl2026-automation-expectations.json` (5,942 bytes,
  `f59bee2a0f2860cb5fc1739b7381113c2eb0db6d6aec5dc4b3356c1f972b64a9`).
- `fixtures/parser-corpus/automation-differential-expectations.json`
  (5,977 bytes,
  `a09f62bbe3a432dcec27649c4f469ce073f253734a7995b5e33ce1f68ed81162`).
- `fixtures/parser-corpus/automation-object-expectations.json` (6,777 bytes,
  `c206b82e18abdaf11aa8fbc32c3a695e603824bd0c69f4b84421f43f4bc6dfd7`).
- `fixtures/parser-corpus/automation-enumeration-expectations.json`
  (5,942 bytes,
  `1e9978b757073e885e55659a371a0ea15a1e9ff30525d3733ccb33ad0988831c`).

These candidates cover: single-target clip labels including the `#2`
variant; curve counts 1-4 per object (6 total across two objects);
tension-handle exclusion; LFO-disabled observation; 0/1/2 placements;
repeated and unplaced objects; same-count content change; two-object
enumeration; reorder with ID reassignment; single-survivor deletion; and the
controlled empty set. They do **not** cover: other target types, other
builds/eras/PPQs, LFO-enabled curves, explicit empty point lists, decoded
point time/value, placement tick/track semantics, F45 placement meaning, or
parameter binding bytes.

## Still-needed era fixtures (pending inventory, not preregistered here)

Awaiting the separate FL20-23 owner-inventory thread (`mcp:2ecbebc9`). Do not
re-search the PC for `.flp` files. Once it reports, preregister in a later
packet (never in this design PR):

- One automation-bearing genuine save plus one empty-automation control per
  era that supports native Automation Clips (at minimum FL20, FL21-23 and
  FL2024-2025 representatives, plus any second 26.x representative the
  inventory surfaces).
- At least one additional qualified target type beyond Sampler channel volume
  if the inventory contains one, with its own GUI target-link oracle.
- Each under the genuine-fixture rules below, with its own exact approval;
  era framing never inherits field support.

No hash, filename or expectation for those era fixtures is preregistered by
this PR. Do not fabricate them from another build or from oracle agreement.

## Evidence and approval sequence for any new fixture

1. Preregister the recipe privately (baseline copy, exact build, tempo/PPQ,
   target parameter, intended objects/placements/points, LFO state) before
   creation or byte inspection. Record the matching FL Studio
   executable/build provenance privately.
2. Save once through the matching GUI; record GUI facts (clip labels, target
   links, placements with track/bar readouts, editable point ordinals with
   B:S:T/value readouts, tension-handle exclusion, LFO state) before saving
   and before any byte/parser/oracle inspection. Do not play the project.
3. Hash the original. Sanitize only narrowly identified registration and
   project-data fields; prove every retained event byte-identical by
   direct-splice comparison with FLdt correction. Reopen sanitized in the
   matching build without saving/playback; require all registered facts and
   hashes unchanged.
4. Inspect sanitized bytes read-only: complete event framing, channel
   declaration order/scope, `234` count/length/signature rule, `233`
   occurrence structure, label encoding, and explicit separation of GUI facts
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
   approval, publish in a focused corpus PR: force-add named FLPs, update the
   manifest and the privacy allowlist at their approved hashes, preserve all
   existing hashes, and keep the design/parser unchanged in that PR. A design
   or parser PR is never privacy approval.

## Constructed defense cases (no GUI proof)

In-memory byte arrays only (never committed FLPs without their own approval):
missing/duplicate/orphan `234`, contradictory generator names, unknown
channel types, wrong PPQ/format/header counts, duplicate saved IDs or version
markers, truncated/contradictory curve lengths, unknown prefix/suffix, zero
on a present object, count/length disagreement, aggregate-bound overflow,
duplicate Playlist, unscoped names, and familiar-but-unqualified saves refused
as non-zero. They verify refusal defenses; they never qualify a layout, an
era, or an empty-list rule.
