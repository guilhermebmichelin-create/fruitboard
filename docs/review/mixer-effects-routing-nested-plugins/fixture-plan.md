# PP-3 slice 3 fixture gate: mixer effects, routing and nested plugins

Status: **Preregistered controls from the existing corpus; no new fixture
generated or approved; all six target-build `26.2.2.5885` slots remain
unfilled (2026-12-21 readiness audit: [readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md)).** Parent [design](README.md). This PR adds no FLP
bytes and approves no fixture. A separate fixture PR is required for any new
file. All hashes, bytes, provenance, license and GUI expectations below are
owned by the [manifest](../../../fixtures/parser-corpus/manifest.md) and the
frozen expectation files; this plan only records their candidacy for slice 3.
No expectation is rewritten here.

## Preregistered candidate fixtures (existing corpus, unchanged)

No existing file has GUI-registered effect, routing, send or nesting
observations, so none qualifies a positive or an extracted-zero slice-3
assertion. The files below are preregistered by slot, exact filename and path
(`fixtures/parser-corpus/<file>`) for the stated slice-3 role and the exact
assertion the future implementation slice must satisfy. Bytes and SHA-256
are unchanged and remain as recorded in the manifest.

| Slot / file | Registered GUI scope | Slice-3 role | Assertion the implementation must satisfy |
| --- | --- | --- | --- |
| F18 `FIX-FL2026-MIXER-DEFAULT.flp` | Untouched mixer; eighteen explicit records, sixteen ordinary inserts with omitted name events, plus Master/Current | Empty-slot baseline and complete-section framing | No extracted slot/effect/routing/send/nesting summary; populated-slot grammar refused; existing `mixerInserts` (16 + all-unavailable names) unchanged |
| F19 `FIX-FL2026-MIXER-NAMES.flp` | Ordinary positions 2/7 retain `Fixture Mixer A` / `Fixture Mixer B`; channel/pattern context names outside the mixer section | Positional binding precedent | Names bind by section ordinal only; name presence never qualifies slot occupancy, effect identity, routing or nesting |
| F20 `FIX-FL2026-MIXER-DUPLICATE.flp` | Positions 2/7 both save `Fixture Mixer Same` as separate records | Identity-vs-label control | Two records never merge into one entry or one tally; label reuse never becomes effect identity |
| F21 `FIX-FL2026-MIXER-SPECIAL.flp` | Master/Current retain `Fixture Master Context` / `Fixture Current Context`; all ordinary names omitted | Special-track exclusion | Master/Current names and records never enter ordinary slot/effect/routing/send summaries |
| F11 `FIX-FL2026-MIN.flp` | 1 empty Sampler, 130 BPM, File `(none)`, empty Playlist; default mixer, no registered mixer expectations | Default-mixer framing input | Absent populated-slot data stays `unavailable`, never extracted zero (no qualified empty-slot rule exists yet) |
| F13 `FIX-FL2026-PATTERNS.flp` | 3 patterns, 4 placements, endpoint 1536 | Reuse precedent | Playlist reuse never multiplies slot/effect tallies; definitions count once |
| FB `FB5530-Mixer.flp` | Five-field observations for 26.1.0.5530; extra "Sampler routed to Insert 1" | Routing-fact-without-grammar control | The GUI routing fact stays GUI-only; no channel-to-insert byte binding is inferred |
| FB `FB5530-Plugin.flp` | Five-field observations for 26.1.0.5530; extra "3x Osc added" (channel generator) | Non-source control | A channel generator is never a slot effect or a nested plugin |
| F12/F14/F15/F22 generator fixtures | Explicit sample reference, `3x Osc` channel, cloned Samplers | Channel-scope precedent | Channel labels/classes never supply slot effect identity; mixer slots never supply instrument names |
| F16/F24-F38 note series | Ordinary/slide/step records with single-property differentials and two negative controls | Cross-field distinction | Note bytes never become slot, effect, routing or nesting tallies |
| F23/F39-F48 automation series | GUI automation objects/placements/points | Non-source control | Clip curve/placement bytes never become slot/effect/routing tallies; event-213 state stays opaque |
| F07-F10 robustness derivatives | Typed failure/partial outcomes | Length discipline | Truncation, malformed lengths, unknown events and limit failures keep typed behavior; slot/routing/nesting length handling must follow the same checked-length discipline |
| FB supplements `FB4922-*`, remaining `FB5530-*` | Five-field GUI observations for 25.1.3.4922 and 26.1.0.5530 | Era-framing context | No slice-3 assertions, including era text/stride framing only |

Independent GUI expectations (frozen, hash-pinned, unchanged by this PR)
that bound the distinction controls:

- `fixtures/parser-corpus/mixer-insert-expectations.json` (19,969 bytes,
  `cb89b238d9c7b836a6a5ddebaf044ae3f95559b0943364b4faa098fac1cb9d8e`).
- `fixtures/parser-corpus/cross-build-399-expectations.json` (4,063 bytes,
  `34f062c9dab1f45238a4f81543e633c78ba8022d9aaf300197ddda93512386c0`).

These candidates cover: the complete eighteen-record framing with sixteen
ordinary positions; positional identity with duplicate-label and
special-track controls; default-mixer absence; Playlist reuse
non-multiplication; one GUI routing fact without a byte grammar; channel
vs slot scope separation; note/automation non-source separation; robustness
length discipline; and two-build era-framing context. They do **not**
cover: any loaded effect, any routing edit, any send assignment, any nested
container, any populated slot-selector value, any channel-binding byte,
other builds/eras/PPQs, or extracted-zero semantics.

## Still-needed first-profile and era fixtures (not committed or hashed here)

The currently installed first-qualification profile `26.2.2.5885` has six
preregistered exact-approval slots in the
[controlled fixture preregistration](controlled-fixture-preregistration.md):
`MIXER-UNTOUCHED-CONTROL`, `MIXER-SLOT-POSITIVE`,
`MIXER-EFFECT-IDENTITY`, `MIXER-CHANNEL-ROUTING`, `MIXER-INSERT-SEND` and
`MIXER-NESTED-PLUGIN`; none is created or approved. Awaiting the separate
FL20-23 owner-inventory thread for later-era expansion. Do not re-search the
PC for `.flp` files. Once it reports, preregister in a later packet (never
in this design PR), each under the genuine-fixture rules in the parent
design:

- First, in the target build `26.2.2.5885`, register the first
  empty-vs-populated slot-selector differential: one mixer-varied genuine
  save (`MIXER-SLOT-POSITIVE`) with a loaded stock built-in effect at a
  known GUI slot position plus its paired untouched-mixer control
  (`MIXER-UNTOUCHED-CONTROL`), an independent F18 copy re-saved unchanged in
  `26.2.2.5885`. Both saves must record target-build provenance and pass
  their gates, including confirming the common eighteen-record section
  frame; do not pair a `26.2.2.5885` candidate with historical `26.1.0.5530`
  F18. That pair qualifies any populated slot-selector variant for the
  occupancy field only; the common qualified section frame does not require
  empty-state selectors, so the populated record reaches the occupancy gate
  instead of being refused early, and no other build or era is needed to
  establish that first differential. Until its own gate passes, a populated
  selector value stays `unsupported` for `slots` only and never becomes an
  extracted count or extracted zero.
- Per other era that supports mixer inserts (at minimum FL20, FL21-23 and
  FL2024-2025 representatives, plus any second 26.x representative the
  inventory surfaces): one mixer-varied genuine save (named insert, one
  loaded stock built-in effect with its GUI slot position, one routing/send
  assignment with its GUI gesture and shown level, one stock container
  effect holding a nested effect where the build's GUI can demonstrate it)
  plus one untouched-mixer control.
- Each recipe preregisters the exact effect choice, slot position, routing
  gesture, send level shown, nesting arrangement and expected per-insert
  presence/counts before creation or byte inspection.
- Each fixture needs its own exact approval; era framing never inherits
  field support.

No hash, filename or expectation for those era fixtures is preregistered by
this PR. Do not fabricate them from another build, from oracle agreement, or
from personal production projects.

## Evidence and approval sequence for any new fixture

1. Preregister the recipe privately (baseline copy, exact build, tempo/PPQ,
   named insert, exact loaded effect and slot position, routing/send
   gesture with shown level, container/nesting arrangement, expected
   per-insert presence/counts) before creation or byte inspection. Record
   the matching FL Studio executable/build provenance privately.
2. Save once through the matching GUI; record GUI facts (insert names and
   positions, loaded effect per slot, routing/send lane readouts, nested
   container contents, tempo and PPQ) before saving and before any
   byte/parser/oracle inspection. Do not play the project.
3. Hash the original. Sanitize only narrowly identified registration and
   project-data fields; prove every retained event byte-identical by
   direct-splice comparison with FLdt correction. Reopen sanitized in the
   matching build without saving/playback; require all registered facts and
   hashes unchanged.
4. Inspect sanitized bytes read-only: complete mixer section framing, record
   order/scope, slot-selector positions and values, effect identity record
   placement, routing/send record framing and binding, container framing,
   label encoding, and explicit separation of GUI facts from structural
   observations. Run pyflp-community/flpkit differentials as test-time
   oracles only; disagreement never revises GUI expectations.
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
approval): missing/duplicate/orphan mixer records, populated but
unqualified slot values, unfamiliar routing/send/nesting shapes,
contradictory lengths/references, truncated opaque blobs with declared
length beyond remaining data, oversized blob/total ceilings, wrong
PPQ/format/header counts, duplicate saved IDs or version markers, and
familiar-but-unqualified saves refused as non-zero. They verify refusal
defenses; they never qualify a layout, a binding, a container, an era, or
an empty-slot rule.
