# PP-3 slice 3 design: mixer effects, routing and nested plugins

Status: **Spec for review; no parser implementation and no new fixture
approval.** This is PP-3 slice 3 of the owner-ordered list recorded in
`docs/review/owner-open-questions-20261215.md` PP-3 (2026-12-16 11:47 BRT
voice call): 1. automation targets/curves/placement, 2. MIDI summaries,
3. mixer effects/routing/nested plugins, 4. richer arrangements/duration,
5. generator names for other eras. One field-backed slice at a time with
preregistered genuine fixtures (RM-2). Planning source: `43e1f840`.
Slices 1 (automation targets/curves/placement) and 2 (MIDI summaries) are
specced separately and are not edited here.
Parent evidence: [mixer insert qualification](../../research/parser-mixer-inserts-298-result.md),
[mixer insert design](../mixer-inserts-296/README.md),
[application slice](../library-mixer-inserts-304/README.md),
[saved plugin references](../../research/parser-project-facts-232.md),
[field reliability](../flp-intelligence-readiness/field-reliability.md),
[gap ledger](../flp-intelligence-readiness/gap-ledger.md) (G6),
[FLP parser boundary](../../../FLP_PARSER.md),
[parser crate](../../../crates/flp-parser/README.md),
[corpus manifest](../../../fixtures/parser-corpus/manifest.md).

This PR adds the design and the fixture preregistration only. Parser
extraction, native validation, immutable storage and Library display are a
separate later step and are explicitly out of scope here. No FLP bytes are
added or changed by this PR. Readiness audit (2026-12-21): all six new
`26.2.2.5885` slots remain unfilled and the current parser still has no
slice-3 fields or `26.2.2.5885` profile; see the
[fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md).

## Owner outcome

After a new analysis, a project could show which effects are loaded on each
mixer insert's slots, how inserts are routed (which inserts feed which,
including sends and Master), and which plugins are nested inside container
effects, without decoding musical or audible meaning. Unknown, ambiguous or
unqualified layouts would stay explicitly unknown instead of guessed. The
first step is to qualify the saved slot/routing/nesting grammar against
deliberately made projects in the matching FL Studio build, then add parsing
and Library display separately.

## Scope

Slice 3 covers **saved mixer slot occupancy, loaded effect identity,
insert routing, send structure and nested plugin chains only**: presence and
bounded counts per insert and slot, reported with explicit per-item states.
It builds on the delivered `mixerInserts` (insert count and names) without
changing its meaning.

Covered aspects (presence and counts only; interiors stay opaque until their
own gate qualifies them):

- Slot occupancy: which of an insert's effect slots hold a loaded effect.
- Loaded effect identity: top-level saved class/name strings as inert text,
  never preset decoding.
- Insert routing: which inserts receive a track's signal, including routing
  to Master. Channel-to-insert assignment belongs here, not with channel
  fields.
- Send structure: presence, counts and bounded levels of send assignments.
  Level, pan and mute values stay opaque until their own gate qualifies
  them.
- Nested plugin chains: plugins hosted inside a container effect's saved
  state (for example a stock container holding nested effects). Presence and
  bounded counts only; nested preset state stays opaque by design.

Out of scope for this slice, remaining `unsupported`/`unavailable`:

- Insert count and insert names. `mixerInsertCount` / `mixerInsertNames`
  are authoritative for the qualified layout and are not redefined here.
- Channel generator instruments. Rack instruments (including `3x Osc` on a
  channel) are channel scope, never slot effects or nested plugins.
- Decoded effect behavior: preset values, knob positions, enabled/bypass
  state, latency, gain staging, and any audio rendering or audibility
  claim.
- Decoded routing meaning: which routing assignment is audible, solo/mute
  behavior, sidechain intent, send-level-to-dB conversion, and Master bus
  processing.
- Pattern/playlist content, automation clips, MIDI controller data, sample
  references, tempo/time-signature behavior, project dates/counters and
  arrangement span. Those are other slices with their own gates.
- Installed-plugin inventory, plugin alias merging, VST classification
  (VST2/VST3), availability, and plugin loading. Those belong to PP-4 with
  their own design; this slice never loads a plugin binary.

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
  tuple 25.2.3 on, and classic dword framing before it; playlist stride is
  era-banded and detected from the file where the data carries an invariant.
  Era selects framing only; it never qualifies a field. Unverified builds
  warn with `UNVERIFIED_SAVED_BUILD` or `UNKNOWN_SAVED_ERA` and parse
  partially; per-field layouts outside the qualified build stay
  `unsupported` or `unavailable` while verified metadata remains readable.
  Current raw generic parsing applies FL2026-era layout observers to other
  major-26 builds such as `26.2.2.5885` and emits unverified partial values;
  default native validation discards them, experimental promotion is not
  qualification, and no slice-3 field exists yet (see the
  [readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md)).
- PyFLP-community (2.3.0) and flpkit (0.9.0) are **test-time differential
  oracles only**. They are never embedded, never a dependency, and never
  ground truth. GPL isolation (P0-C, RM-6) is unchanged. GUI observation is
  the ground truth; oracle agreement is corroboration, never authority.
- Plugin state (event 213, decimal 0xD5) stays opaque by design: skipped by
  checked lengths, with only identity/name/path exposed elsewhere. Every
  nested chain lives inside such a blob until its own gate qualifies it.

### Delivered insert section grammar (stays unchanged)

Qualified in exact build 26.1.0.5530 for F18-F21 (see the [mixer insert
qualification](../../research/parser-mixer-inserts-298-result.md)):

- One two-byte event 103 with value **18**, preceded by the identical
  boundary sequence 242 (28-byte payload), 100 (two-byte value 0), then
  one-byte events 29/39/40/31/38 with values 1/1/0/0/1.
- Eighteen complete records in order. Each record is: event 42 (one-byte
  payload), optional event 204 name (UTF-16LE with one trailing NUL)
  between 42 and 236, event 236 with exactly 12 payload bytes, ten event-98
  two-byte values in order 0 through 9, then events 235, 165, 166, 49, 154
  and 147.
- Termination is event 225 with 6,924 payload bytes, then 133/243/47 and
  exact file end.
- Identity is positional within the complete saved section: ordinary IDs are
  exactly 1 through 16 (count 16); Master at position 0 and Current at
  position 17 are excluded. No independent per-record numeric ID payload
  was observed, and no persistent cross-edit identity is claimed.

This grammar qualifies insert records and names only. It qualifies no
effect, routing, send or nesting meaning.

### What the qualified bytes do not yet establish

- **Slot selectors.** The ten event-98 two-byte values 0 through 9 per
  record are observed only in the empty state: all four saves were made
  with no effects loaded and no routing edits. A populated selector value
  is unqualified. The empty-state shape is slot content, not the common
  section frame: it can support only a separately qualified empty-slot rule
  (not claimed here), and a populated variant needs its own occupancy gate.
  A selector value must never be read as an effect identity, a bypass flag,
  or a slot count.
- **Record body bytes.** Every non-name byte of each record is identical
  across all four saves. The event-236 body is `000000004c00000000000000`
  for ordinary records and `000000000c00000000000000` for both special
  records. These are controlled observations, not a general flag, routing
  or audio interpretation. The single differing byte does not qualify a
  Master/Current routing rule or a send rule.
- **Remaining control events.** Events 42, 235, 165, 166, 49, 154, 147, the
  entry events 242/100/29/39/40/31/38, and the termination events
  225/133/243/47 carry no qualified effect, routing, send or nesting
  meaning. Their bytes are never decoded into slice-3 semantics.
- **Routing assignment.** `FB5530-Mixer.flp` carries the GUI observation
  "Sampler routed to Insert 1" with five-field expectations only. No byte
  binding between a channel and an insert position is established, and no
  insert-to-insert or insert-to-Master routing byte is established.
- **Send structure.** No send assignment byte, send-level byte, or
  send-count rule is qualified in any corpus file. The existence of sends
  in the application does not authorize a byte claim.
- **Nested chains.** `pluginReferences` coverage is explicitly
  `top-level-saved-references`: it does not claim a complete nested
  (Patcher-style) inventory. For `Fruity Wrapper` only, recognized markers
  permit a bounded walk to factory name/vendor tags; plugin paths, preset
  state, IDs and DLL data are neither returned nor loaded. Any plugin
  hosted inside another plugin's event-213 state is unqualified content of
  an opaque blob.
- **Channel-to-insert binding.** No saved byte binding a channel (or its
  generator) to a mixer insert position is established. GUI routing facts
  stay GUI-only until a byte grammar is qualified per record shape.

## Hard boundaries

### What counts as mixer data for this slice

- Per-insert slot occupancy: how many of an insert's effect slots hold a
  loaded effect, once a populated-slot grammar is qualified per layout.
- Loaded effect identity as inert saved text: top-level saved class/name
  strings bound to a qualified slot, never preset or parameter decoding.
- Routing assignments: channel-to-insert, insert-to-insert, and
  insert-to-Master signal assignments, once each binding is qualified per
  layout.
- Send structure: send assignments with bounded counts and bounded levels,
  once framing and binding are qualified per layout.
- Nested chains: plugins hosted inside a container effect, as bounded
  presence/counts with inert identity text, once container framing is
  qualified per layout.

### What is NOT mixer data

- Channel rack instruments and generator names, including `3x Osc` and any
  wrapper-hosted channel instrument. Mixer slots never supply an instrument
  name, and channel labels never supply a slot effect identity.
- Pattern/note records, Playlist placements, arrangement span, automation
  clips, MIDI controller data, sample references, tempo, time signature,
  project dates and counters.
- Anything inside event-213 plugin state beyond the already qualified
  top-level name/vendor walk: presets, parameter values, embedded audio,
  nested plugin interiors, and DLL data.
- Installed-plugin inventory, alias merging, availability, VST2/VST3
  classification, plugin loading, and any audio rendering or audibility
  interpretation.

### What stays with existing fields

- `mixerInsertCount` / `mixerInsertNames` keep their exact qualified
  meaning: sixteen ordinary positions 1-16 in the complete 26.1.0.5530
  eighteen-record layout, Master/Current excluded, omitted names
  `unavailable` with fixed reasons. Slice 3 adds alongside them and never
  redefines them.
- `pluginReferences` keeps its `top-level-saved-references` coverage. Slot
  effect identities, once qualified, are reported by the new slice-3 field,
  not by widening plugin references into nested coverage.
- `channelGeneratorNames` keeps its channel scope. A mixer slot effect is
  never a channel generator, and a channel generator is never a slot
  effect.
- Arrangement span, pattern counts, note fields and automation fields keep
  their scopes. Routing or slot tallies are never inferred from Playlist,
  pattern, note or automation bytes.

### What is refused

- Populated slot-selector values, record-body bytes, control-event bytes,
  routing bytes, send levels, nested interiors, and stable cross-edit IDs:
  all `unsupported` with fixed reasons until their own gate qualifies them.
  A populated selector refuses `slots` only; it never rejects the common
  section frame or lends a reason to another independently qualified
  subfield.
- Sparse or expanded mixer layouts (anything other than the complete
  eighteen-record section), other saved builds/eras, explicit-zero effect
  encodings, and explicit-empty slot encodings: unqualified, never
  extracted zero.
- Master/Current records as ordinary inserts; special-track names leaking
  into ordinary slot/effect summaries; duplicate labels merged into one
  entry; GUI labels reused as byte bindings; invented default effect
  names.
- Absent slot/effect/routing/nesting records becoming zero; older snapshots
  rewritten with the new field; text decoded outside the qualified
  UTF-16LE era; opaque state bytes entering logs, display or sync
  payloads.

## Per-era coverage

Only framing inherits per era, and only after a genuine save verifies the
era. Field support stays per-field with its own per-era checklist (PP-1:
promotion is an explicit versioned capability, not an environment flag).
No era gains effect/routing/nesting support from this design PR. Implemented
era mapping: `crates/flp-parser/src/era.rs`; documented breaking changes:
[FLP_PARSER.md](../../../FLP_PARSER.md) era table.

| Era (implemented mapping) | Mixer-relevant framing | Corpus status for mixer effects/routing/nested |
| --- | --- | --- |
| FL 1-5 | Single-byte text, never decoded by guess (`TEXT_ENCODING_UNVERIFIED`); 28-byte playlist stride | Not tested; no genuine save |
| FL 6-8 | Channel/mixer volume and pan x100 scale change; framing otherwise as FL 1-5 | Not tested; no genuine save; scale change grants no level semantics |
| FL 9-11.4 | Single-byte text, never decoded by guess; notes 20 to 24 bytes (change at 8.1.0) | Not tested; no genuine save |
| FL 11.5-19 | All text UTF-16LE except the version event | Not tested; no genuine save |
| FL 20 | Multiple arrangements; playlist tracks counted down from 499 | Not tested; owner projects exist (PP-2), inventory thread owns discovery |
| FL 21-23 | Playlist stride change; era framing per implemented mapping | Not tested; owner projects exist (PP-2), inventory thread owns discovery |
| FL 2024-2025 | Event-172 escape from 25.2.3; event-ID relocations in that era | Representatives 24.1.0.4225 and 25.1.3.4922 verified for existing fields only (inserts/names unqualified there too); default mixer present but carries no effect/routing/nesting assertions; 25.2.4.5242 pending (PP-1) |
| FL 2026 | Escape framing applies; 88-byte playlist stride | Representative 26.1.0.5530 verified for existing fields including sixteen ordinary inserts; slot occupancy, effect identity, routing, sends and nesting unqualified; installed first-qualification profile amended to `26.2.2.5885` by PR #653 (pending fixture gate); 26.1.1.5547 pending (PP-1) |
| UNKNOWN era | Text not decoded by guess (`TEXT_ENCODING_UNVERIFIED`); layout fields unsupported | No support by definition |

Pre-11.5 text encoding is undecided (PP-2: do not guess the code page), so
effect names, insert names and any other mixer-adjacent text from those
eras stay `TEXT_ENCODING_UNVERIFIED` instead of decoded. Era boundaries the
sources disagree on are detected from the file, never stated as fact.

## Extraction rules (for the later implementation slice, not this PR)

1. Require the common qualified section frame before any
   slot/effect/routing/send/nesting value: exact build `26.2.2.5885`,
   complete eighteen-record mixer section with entry/boundary/termination
   rules, exact ordinary ID set 1-16 with Master/Current excluded at 0/17,
   and unique section positions. Any deviation from this common frame yields
   `unsupported` with a fixed reason; basic metadata and existing
   `mixerInserts` stay readable. Other builds/eras yield
   `MIXER_DETAILS_UNVERIFIED_BUILD` without guessing. Selector values and
   other record-body content are subfield content, not part of this common
   frame: the demonstrated empty-state selector shape is only the basis for
   a future explicit-empty zero rule (its own gate, not claimed here), while
   populated selector variants are qualified for slot occupancy by their own
   genuine empty-vs-populated differential in target build `26.2.2.5885`,
   never by another era or by the common frame. Until such a gate passes, a
   populated selector value refuses `slots` with a fixed unverified-grammar
   reason, never a guessed count, zero, or authority over another subfield,
   and does not reject the common frame or poison independently qualified
   subfields.
2. Summaries report presence and bounded counts per insert and slot only.
   Interiors (preset values, parameter bytes, send levels, nested state
   bytes) stay opaque and are never allocated as decoded objects. Opaque
   blobs are skipped by checked length with reviewed per-blob and total
   ceilings; their bytes are never decoded, displayed, logged or synced.
3. Slot occupancy, effect identity, routing, sends and nesting are separate
   subfields with independent states. One qualified subfield never lends
   authority to another: qualified insert names do not qualify slot
   occupancy; qualified occupancy does not qualify effect identity; nothing
   qualifies a routing or nesting binding until its own byte grammar and
   its own object-binding control pass.
4. Zero requires a complete recognized empty-slot rule in a qualified
   layout (its own gate, not claimed here), never an absent record, an
   untouched default mixer alone, ambiguity or bounds exhaustion. The
   demonstrated empty-state selector shape alone is not that rule. Every
   other zero-like case stays `unavailable`/`unsupported`, never extracted
   zero.
5. Fail soft throughout: unknown events skipped by checked length; one
   contradictory/invalid occurrence poisons only its field, never the whole
   file; no partial numeric summary is ever emitted for a refused scope;
   older snapshots without the new field stay missing-result, never
   backfilled. Per-field provenance follows the shared
   status/provenance/confidence contract (PP-6): manual data stays visually
   distinct from extracted data, and no extracted seal is put on an
   inference.

## Expected outputs (proposed contract, not implemented here)

Additive summary field alongside the unchanged `mixerInserts` summary,
under protocol 1 / schema 2 with an adapter-version bump at implementation.
An unadvertised field is `unsupported`, never an empty summary. Every
non-failed summary carries an explicit coverage string. The aggregate is
`extracted` with `value` only when every published subfield entry has a
qualified extracted state; otherwise it carries `items` instead of `value`,
preserving each subfield's independent state, as `unsupported` with that
fixed reason if any entry is unsupported or as `unavailable` with a fixed
incomplete reason when only unavailable entries remain. No unqualified,
unavailable or inferred data is placed in an extracted aggregate or given a
numeric `occupiedCount`.

No populated slot-selector shape, loaded effect identity, routing, send or
nesting grammar, or extracted-zero rule is qualified by this design PR. A
populated slot value therefore refuses `slots` with a fixed
unverified-grammar reason; a future occupied count is published only after
the target-build empty-vs-populated differential qualifies that slot
variant, and even then only for `slots`. Example shape only (constructed,
not observed; refusal state, not a fixture result):

```json
{
  "status": "unsupported",
  "reason": "MIXER_SLOTS_UNVERIFIED_GRAMMAR",
  "coverage": "stored-mixer-slot-effect-routing-records",
  "items": [
    {
      "savedInsertId": 2,
      "slots": { "status": "unsupported", "reason": "MIXER_SLOTS_UNVERIFIED_GRAMMAR" },
      "effects": { "status": "unavailable", "reason": "MIXER_EFFECT_NOT_STORED" },
      "routing": { "status": "unsupported", "reason": "MIXER_ROUTING_UNVERIFIED_LAYOUT" },
      "sends": { "status": "unsupported", "reason": "MIXER_SENDS_UNVERIFIED_LAYOUT" },
      "nested": { "status": "unsupported", "reason": "MIXER_NESTED_UNVERIFIED_LAYOUT" }
    }
  ]
}
```

Decoded preset values, send levels, per-slot tick bindings, stable
cross-edit IDs, Master-bus processing and audibility are explicitly
**absent** from this shape until their own gate qualifies them. The
fixed-reason table (final codes at implementation review) must at least
distinguish: unverified build/era, unverified layout/signature, unverified
slot grammar, unverified effect identity, unverified routing binding,
unverified send layout, unverified nesting layout, slot/effect/routing/send
not stored, text encoding unverified, limit exceeded, and the existing
failed-file outcome. `savedInsertId` is the zero-based position in the
qualified saved section, scoped to that save; it is not a persistent
identity.

## Acceptance criteria

1. Fixture gate in `fixture-plan.md` is satisfied: preregistered recipes,
   matching-build GUI oracles recorded before byte inspection, reopen
   without saving with unchanged hashes, narrow sanitation inventory,
   bounded privacy scans, and exact owner approval of bytes + expectations
   before any new file enters the corpus. This design PR adds no FLP and
   approves no fixture.
2. Independent oracle differential: pyflp-community and flpkit agree with
   the GUI on the qualified presence/counts/bindings for the gate fixtures,
   run as test-time oracles only. Disagreement is a finding, never
   authority to revise registered GUI expectations.
3. Strict recognition review: the candidate rule is evaluated for exact
   build/framing, complete unique mixer records with positional identity
   and special-track exclusion, scoped slot payloads with reviewed
   signatures/count bounds, opaque nested-blob length handling, and explicit
   empty-set handling. Constructed rejection cases cover
   missing/duplicate/orphan records, populated but unqualified slot
   values, unfamiliar state signatures, contradictory lengths/references,
   arithmetic/aggregate bounds, unknown routing/nesting shapes, and
   zero-on-present-data refusal.
4. No-guess contract: unfamiliar, ambiguous, truncated or mixed layouts yield
   `unsupported`/`unavailable` with fixed reasons; absent records never
   become zero; older results are never rewritten; text is never decoded
   outside the qualified UTF-16LE era; opaque state bytes never enter
   logs, display or sync payloads.
5. Docs-only checks for this PR (no local build/cache needed): repository
   privacy, Markdown/script/policy tests and normal updated-head CI.
   Implementation, storage, display, installed and performance qualification
   belong to later slices with their own single-owner cache, 30 GiB reserve,
   exclusive heavyweight windows and evidence handoff.

## What counts as a genuine fixture for this slice

- A purpose-built synthetic project saved through the matching installed FL
  Studio GUI from an approved baseline copy, at a preregistered tempo/PPQ,
  with only empty built-in Samplers plus the studied mixer variation (a
  named insert, a loaded stock built-in effect, a routing/send assignment,
  or a stock container effect holding a nested effect). No personal
  project, imported audio/sample, external plugin, recording, playback,
  artwork, comment or Playlist content beyond the registered mixer facts.
- Preregistered before creation: intended GUI construction, expected
  per-insert slot occupancy, the exact loaded effect and slot position
  shown by the GUI, the exact routing/send gesture (source insert,
  destination insert or Master, send creation and level shown), the exact
  container/nesting arrangement, and the channel-to-insert assignment. GUI
  facts recorded before saving and before any byte inspection;
  parser/oracle output never sets expectations.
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

## Preregistered candidates and still-needed era fixtures

No existing corpus file carries GUI-registered effect, routing, send or
nesting expectations, so no existing file qualifies a positive or an
extracted-zero slice-3 assertion. The existing corpus supplies the
complete-section framing input, binding-precedent inputs, refusal-behavior
inputs and cross-field distinction controls only. Details, per-file roles
and assertions are recorded in the [fixture gate](fixture-plan.md); hashes
and bytes are owned by the
[manifest](../../../fixtures/parser-corpus/manifest.md) and unchanged by
this PR:

- F18 untouched-mixer control and F19/F20/F21 name-variation controls:
  complete eighteen-record framing with sixteen ordinary positions;
  positional (not numeric) identity; duplicate names stay separate;
  Master/Current stay excluded.
- F11 default-mixer framing input: absence of populated slots is
  `unavailable`, never extracted zero.
- F13 patterns: Playlist reuse never multiplies slot tallies.
- `FB5530-Mixer.flp`: the GUI routing fact ("Sampler routed to Insert 1")
  stays GUI-only; its byte binding is unqualified.
- `FB5530-Plugin.flp`: the channel `3x Osc` generator is never a slot
  effect or a nested plugin.
- F12/F14/F15/F22 generator fixtures: channel labels/classes never supply
  slot effect identity; mixer slots never supply instrument names.
- Note series (F16/F24-F38) and automation series (F23/F39-F48): note and
  clip bytes are never effect/routing/send sources; event-213 state stays
  opaque everywhere.
- F07-F10 robustness derivatives: typed failure/partial discipline that
  slot/routing/nesting length handling must follow.
- FB supplements (`FB4922-*`, `FB5530-*`): era-framing context for
  25.1.3.4922 and 26.1.0.5530 with five-field GUI observations only; they
  carry no slice-3 assertions.

Limits of these candidates: no loaded effect, no routing edit, no send
assignment, no nested container, no populated slot value, no channel
binding byte, no other builds/eras/PPQs, and no extracted-zero semantics.
They supply framing/distinction/refusal controls, not the slice-3 grammar.

Still needed (pending the separate FL20-23 owner-inventory thread; do not
re-search the PC for `.flp` files): first, in target build `26.2.2.5885`,
the first empty-vs-populated slot-selector differential: one
`MIXER-SLOT-POSITIVE` target-build save with one loaded stock built-in effect
at a known GUI slot position plus its paired `MIXER-UNTOUCHED-CONTROL`, an
independent F18 copy re-saved in `26.2.2.5885` with no project change, to
qualify a populated slot variant for occupancy only. Both saves must confirm
the common eighteen-record section frame and target-build provenance; never
compare a `26.2.2.5885` candidate against historical `26.1.0.5530` F18. Then,
per other era that supports mixer inserts (at minimum FL20,
FL21-23 and FL2024-2025 representatives, plus any second 26.x
representative the inventory surfaces), one mixer-varied genuine save
(named insert, one loaded stock built-in effect, one routing/send
assignment, one stock container effect holding a nested effect where the
build's GUI can demonstrate it) plus one untouched-mixer control, each
under the same genuine-fixture rules. Era representatives inherit era
framing for event 172/text/note stride but gain no field support until
their own per-field gate passes. No era fixture is claimed, preregistered
by hash, or approved by this PR.

## Privacy-approval step for this field

Per `DEVELOPMENT.md` parser-fixture-rules and `gap-ledger.md`, this design
is not privacy approval. Any new fixture needs its own exact-byte approval
packet (`FIXTURE_APPROVAL.md` with filenames, sizes, SHA-256, provenance,
license, sanitation inventory and bounded privacy review), explicit owner
approval of those exact bytes, and only then a focused corpus PR that
force-adds the named FLPs, updates the manifest and the privacy allowlist,
and passes privacy review with unchanged existing hashes. Effect/routing
fixtures additionally record the exact loaded effect, slot position,
routing/send gesture and container arrangement in the approval packet.
Personal production projects are never CI fixtures unless the owner
explicitly approves a minimized/sanitized derivative in writing.
