# PP-3 slice 1 design: automation targets, curves and placement

Status: **Spec for review; no parser implementation and no new fixture
approval.** This is PP-3 slice 1 of the owner-ordered list recorded in open
PR #545 (commit `8947cc38`), `docs/review/owner-decisions-20261216.md` PP-3
and its annotated `docs/review/owner-open-questions-20261215.md` PP-3 at
line 1151 (2026-12-16 11:47 BRT voice call): 1. automation
targets/curves/placement, 2. MIDI summaries, 3. mixer
effects/routing/nested plugins, 4. richer arrangements/duration,
5. generator names for other eras. One field-backed slice at a time with
preregistered genuine fixtures (RM-2). Planning source: `04d6a4c6`.
Related issue: [#324](https://github.com/guilhermebmichelin-create/fruitboard/issues/324).
Parent evidence: [automation counts result](../../research/parser-automation-counts-324-result.md),
[point/placement differentials](../../research/automation-differentials-324-result.md),
[object/minimum-point examples](../../research/automation-objects-324-result.md),
[reorder/removal controls](../../research/automation-enumeration-324-result.md),
[strict recognizer study](../../research/automation-recognizer-324.md),
[F23 GUI case](../../research/parser-automation-322-result.md),
[field reliability](../../review/flp-intelligence-readiness/field-reliability.md),
[gap ledger](../../review/flp-intelligence-readiness/gap-ledger.md).

This PR adds the design and the fixture preregistration only. Parser
extraction, native validation, immutable storage and Library display are a
separate later step and are explicitly out of scope here. No FLP bytes are
added or changed by this PR.

## Owner outcome

After a new analysis, each saved native Automation Clip could show what it
automates (target), how many editable curve points it holds (curve), and how
many times it is placed on the Playlist (placement). Unknown, ambiguous or
unqualified layouts would stay explicitly unknown instead of guessed. The
first step is to qualify the saved target/curve/placement grammar against
deliberately made projects in the matching FL Studio build, then add parsing
and Library display separately.

## Scope

Slice 1 covers **native Automation Clip objects only** in the already
qualified exact build **26.1.0.5530 at 96 PPQ**: per-object target
descriptor, per-object editable curve-point count, and per-object Playlist
placement occurrences. It builds on the delivered `automationCounts`
(object/point totals) without changing its meaning.

Out of scope for this slice, remaining `unsupported`/`unavailable`:

- Event (channel) automation, initial-controller values, MIDI note/CC/pitch
  summaries, LFO-generated behavior, tension-handle geometry, and any audio
  rendering or audible-duration claim.
- Decoded point time/value semantics (tick position, dB or normalized value,
  curve shape between points). GUI readouts such as `001:09:000` / `-12.8dB`
  are ground truth for what the GUI showed, not a qualified byte decoder.
  The observed one-tick reopen difference in F44 (`001:05:000` before save,
  `001:05:001` after reopen) is retained without a timing-decoder claim.
- Other automated parameter types (anything besides the observed Sampler
  channel-volume path), other saved builds/eras, other PPQ values, multiple
  arrangements, tempo automation, and explicit empty point lists on a present
  object (the GUI refused to author one; F45 retains one point).
- Production activation, persistence schema, renderer display, resource
  qualification and Phase 3 exit. Those need their own review and gates.

## Source structures

All statements below are bounded by the approved 26.1.0.5530 corpus and the
cited research; nothing here is a general FLP specification.

### Envelope, era and fail-soft walker

- The envelope (`FLhd` 14-byte header + `FLdt` event stream) is walked as a
  generic TLV stream with checked lengths. Unknown or future event IDs are
  skipped by their checked length; they never abort the walk. Framing errors
  (truncated stream, out-of-bounds lengths, channel-count disagreement) still
  fail typed.
- Era is detected from the event-199 saved-version string
  (`crates/flp-parser/src/era.rs`): text is UTF-16LE from FL 11.5 on;
  event 172 is the four-byte extended-ID escape from major/minor/patch
  tuple 25.2.3 on, and classic dword framing before it; playlist stride is
  88 bytes only in the FL2026 era (80 in FL2024-2025, 60 in FL21-23, 32 in
  FL20 and earlier 32-byte eras, 28 in FL1-8). Era selects framing only; it
  never qualifies a field. Unverified builds warn with
  `UNVERIFIED_SAVED_BUILD` or `UNKNOWN_SAVED_ERA` and parse partially;
  per-field layouts outside the qualified build stay `unsupported` or
  `unavailable` while verified metadata remains readable.
- PyFLP-community (2.3.0) and flpkit (0.9.0) are **test-time differential
  oracles only**. They are never embedded, never a dependency, and never
  ground truth. GPL isolation (P0-C, RM-6) is unchanged. GUI observation is
  the ground truth; oracle agreement is corroboration, never authority.
- Plugin state (event 213, decimal 0xD5) stays opaque by design: skipped by
  checked lengths, with only identity/name/path exposed elsewhere. It is not
  a target/curve/placement source.

### Channel declarations carry the target frame (unqualified binding)

Observed in the qualified layout (strict-study event order in
`tests/automation-differential-fixtures.test.mjs`):

- `64`: channel marker carrying a u16 saved ID. IDs are **not persistent**:
  F46 reassigns `#2` from 2 to 1 and the original from 1 to 2 on reorder.
  Never use a saved ID as a cross-save object key.
- `21`: channel type; `0` = Sampler, `5` = AutomationClip in this layout.
  Other type values are unqualified here.
- `201`: generator name; observed as the empty (single UTF-16LE NUL)
  generator name on each type-5 declaration in the strict study. A
  contradictory generator name on a clip refuses the layout.
- `203`: stored clip label as UTF-16LE text, e.g. `Sampler - Channel volume`
  and `Sampler - Channel volume #2`. This is inert saved text, not a parsed
  parameter reference. Never split the label on ` - ` or `#` to infer the
  automated channel or parameter.
- `234`: the clip's curve payload, scoped to exactly one type-5 declaration
  (one curve per clip in the observed layout; two curves in F44/F46 bound to
  two declarations). Orphan, duplicate or missing `234` refuses the layout.
- Section scope ends at `65` / `98` / `100` / `233` / `236`. A `233`
  (Playlist) before the channel section is complete refuses the layout, as
  does a second `233`. The full observed declaration order (including
  currently undecoded framing/signature events such as `212`, `155`, `128`,
  `41`, `0`, `209`, `138` and neighbors) is an opaque ordered signature in
  the strict study; only `64` / `21` / `201` / `203` / `234` are
  interpreted, and the rest must match exactly or the layout is unqualified.
  Their bytes are never decoded into target semantics.

What is **not** established: which saved bytes bind a clip to the automated
parameter. Chronological adjacency (last-seen channel marker) does not prove
a reference; neither payload contains the target channel name; repeated
zero/one values do not prove a channel reference; byte differences at curve
offset 67, offset 115 and Playlist byte 32 are retained without meaning.
The controlled reorder (F46) shows names follow curves while IDs change, but
that association is controlled evidence for those saves, not a general
target-binding grammar. A reference-differential experiment is warranted only
if later needed to prove object binding, and target/parameter identity stays
out of scope until that grammar is qualified.

### Curve payloads carry the point count (interiors opaque)

Qualified count relationship from the F23/F39-F42 differentials, preserved
through F43-F48:

- Length rule: `payload.length == 21 + 24 * n + 112`, with the little-endian
  u32 at offset **17** equal to `n`. Offset 13 stays 3 and is falsified as
  the count. First 17 bytes and trailing 112 bytes equal the reviewed
  prefix/suffix signatures (`CURVE_PREFIX` / `CURVE_SUFFIX` in
  `crates/flp-parser/src/automation_counts.rs`). Any mismatch refuses the
  layout. Observed `n` is 1-4 per present object and at most 6 points total
  across the studied saves; those are observed research limits, and the
  implementation slice must set its own reviewed ceilings.
- The `24`-byte interior records per point are **opaque**: no position, value,
  tension or LFO meaning is qualified. F43 (same byte length/count with
  changed offsets 56-59 and 67) proves content can change without changing
  the count; it qualifies no time/value decoder.
- Editable main-curve nodes count once per object; hollow tension handles are
  excluded by GUI definition. A present clip with a zero-length point list is
  explicitly unqualified (the recognizer rejects count 0; the GUI refused to
  author an empty curve, and F45 retains one point). Aggregate zero follows
  only from a complete recognized empty object set (F11/F48 layout), never
  from an absent record, an empty Playlist alone, ambiguity or bounds
  exhaustion.
- LFO is observed disabled (`false`) in every studied save. LFO-enabled
  encoding is unqualified and stays `unsupported`.

### Playlist payloads carry placements (automation grammar unqualified)

- In these saves the single event-`233` payload length is `88 * occurrences`
  (0, 88 or 176 bytes for 0, 1 or 2 occurrences). F41 proves occurrences do
  not multiply the object's point count (same 205-byte curve, 88 -> 176
  Playlist bytes). F42 proves an object survives with zero occurrences
  (205-byte curve, 0-byte Playlist). F44 proves two objects each place once
  (two curves 181 + 229 bytes, 176 Playlist bytes). F48 proves the empty-set
  control (no `234`, 0-byte `233`).
- The **automation placement record grammar is unqualified**: the qualified
  `0x5000`-family pattern-clip item encoding does not transfer to automation
  placements, and no automation item/track/start/length field mapping is
  established. F45 retains a full 88-byte Playlist payload with no visible
  nonempty rectangle (bytes 8, 9, 32 differ from F23); its saved placement
  semantics are `null`/unqualified, not zero. F40 changes Playlist byte 32
  with unknown meaning. No tick/track/duration semantics may be inferred from
  these bytes in slice 1 until the gate qualifies them per record.
- Binding a placement record to its clip object is unqualified in general.
  Same-count and repeated-placement controls separate the hypotheses, but the
  byte-level object-placement link is not established beyond the controlled
  per-file occurrence totals.

## Extraction rules (for the later implementation slice, not this PR)

1. Require the qualified profile before any target/curve/placement value:
   exact build `26.1.0.5530`, FL2026 era, header format 0, header PPQ 96,
   single complete channel section before a single Playlist boundary, header
   channel count agreement, unique saved IDs, contiguous declarations of only
   types 0/5 in the study's exact ordered signature, one scoped `234` per
   type-5 declaration, empty `201` on clips, and no orphan/duplicate records.
   Any deviation yields `unsupported` with a fixed reason; basic metadata
   stays readable. Other builds/eras yield
   `AUTOMATION_DETAILS_UNVERIFIED_BUILD` without guessing.
2. Targets: expose the stored clip label (event `203`) verbatim as inert
   text with per-object `extracted` / `unavailable
   (AUTOMATION_TARGET_NOT_STORED)` / `unsupported` states. Never infer the
   automated channel, parameter, or persistent identity from the label
   substring, saved ID order, or adjacency. True parameter binding
   (which knob on which channel/plugin) is a separate qualification and
   stays `unsupported` (`AUTOMATION_TARGET_BINDING_UNVERIFIED`) in slice 1.
3. Curves: expose the per-object editable point count only through the full
   qualified `21 + 24 * n + 112` + prefix/suffix + offset-17 rule with
   checked arithmetic and reviewed per-object/total ceilings. Interiors stay
   opaque and are never allocated as point objects. LFO, tension values and
   point coordinates/values stay `unsupported`. A zero aggregate requires the
   complete recognized empty set (single-Sampler layout + empty Playlist +
   no type-5 declaration + no stray curve); every other zero-like case stays
   `unavailable`/`unsupported`, never extracted zero.
4. Placements: expose per-object occurrence bindings only after the gate
   qualifies the automation record grammar and the object-placement link for
   the studied shapes (single, repeated, unplaced, two-object, reordered).
   Until then, placements are per-file occurrence evidence with an explicit
   unbound state, never guessed tick/track bindings. F45-like nonempty
   payloads without a visible rectangle stay unqualified, not zero.
5. Fail soft throughout: unknown events skipped by checked length; one
   contradictory/invalid input poisons only its field, never the whole file;
   no partial numeric summary is ever emitted; older snapshots without the
   new field stay missing-result, never backfilled.

## Expected outputs (proposed contract, not implemented here)

Additive detail field alongside the unchanged `automationCounts` summary,
under protocol 1 / schema 2 with an adapter-version bump at implementation.
An unadvertised field is `unsupported`, never an empty list. Every
non-failed summary carries the literal coverage
`stored-native-automation-clips`. Example shape only (values from F23):

```json
{
  "status": "extracted",
  "coverage": "stored-native-automation-clips",
  "value": [
    {
      "clipIndex": 0,
      "target": { "status": "extracted", "value": "Sampler - Channel volume" },
      "curve": { "status": "extracted", "value": { "pointCount": 3 } },
      "placements": {
        "status": "unbound",
        "value": { "scope": "file", "occurrenceCount": 1 }
      }
    }
  ]
}
```

Per-occurrence tick/track bindings, decoded point coordinates/values, LFO
state, and parameter-identity parsing are explicitly **absent** from this
shape until their own gate qualifies them. The F23 placements entry is
deliberately `unbound`: its count is per-file occurrence evidence only and is
not a qualified binding to `clipIndex` 0. The fixed-reason table (final
codes at implementation review) must at least distinguish: unverified
build/era, unverified layout/signature, unverified target binding, target
not stored, unverified curve layout, unverified placement grammar, unverified
placement binding, limit exceeded, and the existing failed-file outcome.
`clipIndex` is the zero-based position in the qualified saved section,
scoped to that save; it is not a persistent cross-save identity.

## Acceptance criteria

1. Fixture gate in `fixture-plan.md` is satisfied: preregistered recipes,
   matching-build GUI oracles recorded before byte inspection, reopen
   without saving with unchanged hashes, narrow sanitation inventory,
   bounded privacy scans, and exact owner approval of bytes + expectations
   before any new file enters the corpus. This design PR adds no FLP and
   approves no fixture.
2. Independent oracle differential: pyflp-community and flpkit agree with
   the GUI on the qualified counts/bindings for the gate fixtures, run as
   test-time oracles only. Disagreement is a finding, never authority to
   revise registered GUI expectations.
3. Strict recognition review: the candidate rule from
   `automation-recognizer-324.md` (or its reviewed successor) is evaluated
   for exact-build/framing, complete unique declarations with header
   agreement, singular recognized classes, scoped point payloads with
   reviewed signatures/count bounds, and explicit empty-set handling.
   Constructed rejection cases cover missing/duplicate/orphan records,
   unfamiliar state signatures, contradictory lengths/references,
   arithmetic/aggregate bounds, and zero-on-present-object refusal.
4. No-guess contract: unfamiliar, ambiguous, truncated or mixed layouts yield
   `unsupported`/`unavailable` with fixed reasons; absent records never
   become zero; older results are never rewritten; text is never decoded
   outside the qualified UTF-16LE era.
5. Docs-only checks for this PR (no local build/cache needed): repository
   privacy, Markdown/script/policy tests and normal updated-head CI.
   Implementation, storage, display, installed and performance qualification
   belong to later slices with their own single-owner cache, 30 GiB reserve,
   exclusive heavyweight windows and evidence handoff.

## What counts as a genuine fixture for this slice

- A purpose-built synthetic project saved through the matching installed FL
  Studio GUI from an approved baseline copy, at a preregistered tempo/PPQ,
  with only empty built-in Samplers plus the studied native volume
  automation (or the explicitly preregistered target-variety case). No
  personal project, imported audio/sample, external plugin, recording,
  playback, artwork, comment or Playlist content beyond the registered
  placements.
- Preregistered before creation: intended GUI construction, expected
  objects/placements/editable points (tension handles excluded), target link
  text and LFO state. GUI facts recorded before saving and before any byte
  inspection; parser/oracle output never sets expectations.
- Reopened in the matching build without saving or playback with all
  registered facts and hashes unchanged; sanitation removes only the narrow
  registration event plus framing with FLdt correction (16 payload + 2
  framing bytes for 26.1.0.5530 saves; 40 + 2 for 25.1.3.4922 saves), proven
  by direct-splice byte identity; bounded Latin-1 and both-UTF-16LE scans
  find no registration, non-Public home path, account, email or embedded
  audio/image signature (opaque state not exhaustively decoded).
- Exact owner approval of bytes + expectations (filenames, sizes, SHA-256,
  provenance/license, sanitation inventory, privacy scope) in a reviewable
  packet before any corpus addition. Raw saves, screenshots and detailed
  receipts stay private outside Git. See `DEVELOPMENT.md`
  (parser-fixture-rules), `field-reliability.md` and `gap-ledger.md`.

## Preregistered candidates and still-needed era fixtures

The existing corpus already holds the slice-1 candidate matrix for the single
qualified target type (Sampler channel volume) in exact build 26.1.0.5530 at
130 BPM / 96 PPQ. Details, byte counts and hashes are recorded in the
[manifest](../../../fixtures/parser-corpus/manifest.md#pp-3-slice-1-preregistration-automation-targets-curves-and-placement):

- F11 empty-Sampler no-clip control; F48 controlled empty native clip set.
- F23 baseline (1 object / 1 placement / 3 points).
- F39 two-point, F40 four-point, F43 same-count moved-point content control.
- F41 repeated placement (1/2/3), F42 unplaced object (1/0/3).
- F44 two objects (2/2/6 with 2 + 4 points), F46 reordered two objects,
  F47 single surviving four-point object after deletion.
- F45 one-point edge with unqualified placement semantics (`null`, not zero).

Limits of these candidates: one target type only; one build/PPQ; LFO always
disabled; no event automation or MIDI; no qualified point time/value,
tension, placement tick/track, or parameter-binding bytes; F45 placement
unqualified. They qualify count/binding controls, not the full slice-1
grammar.

Still needed (pending the separate FL20-23 owner-inventory thread
`mcp:2ecbebc9`; do not re-search the PC for `.flp` files): one
automation-bearing genuine save plus one empty-automation control per era
that supports native Automation Clips (at minimum FL20, FL21-23 and
FL2024-2025 representatives, plus any second 26.x representative the
inventory surfaces), each under the same genuine-fixture rules, plus at
least one additional qualified target type beyond Sampler channel volume if
the inventory contains one. Era representatives inherit era framing for
event 172/text/playlist stride but gain no field support until their own
per-field gate passes. No era fixture is claimed, preregistered by hash, or
approved by this PR.

## Privacy-approval step for this field

Per `DEVELOPMENT.md` parser-fixture-rules and `gap-ledger.md`, this design
is not privacy approval. Any new fixture needs its own exact-byte approval
packet (`FIXTURE_APPROVAL.md` with filenames, sizes, SHA-256, provenance,
license, sanitation inventory and bounded privacy review), explicit owner
approval of those exact bytes, and only then a focused corpus PR that
force-adds the named FLPs, updates the manifest and the privacy allowlist,
and passes privacy review with unchanged existing hashes. Personal
production projects are never CI fixtures unless the owner explicitly
approves a minimized/sanitized derivative in writing.
