# PP-3 slice 4 controlled arrangement and duration fixture preregistration

Status: **Draft for Gui review; no candidate has been created or approved.**
Prepared against `main` at `6be1fee3d211b0c7e199a2034ede4e8dd0430eeb` on
2026-12-20. Gui approved the exact-profile change on 2026-12-20 (22:36 BRT):
the first-qualification profile is the installed FL Studio build `26.2.2.5885`,
and fixture evidence will cover that build. This approval changes only the
build number; it does not approve any candidate fixture or replace Gui's
approval of each candidate. This is a documentation-only companion to the
existing slice-4 [design](README.md) and [fixture plan](fixture-plan.md). It
adds no FLP bytes, does not change expectations or the corpus manifest, and
does not define an implementation. Gui's go is required before this critical
design document is merged. A separate written approval of every exact fixture
and its expectations is required before implementation begins.

This packet follows the focused fixture-review pattern in [PP-3 automation
PR #629](https://github.com/guilhermebmichelin-create/fruitboard/pull/629)
and [PP-3 MIDI summaries PR 641](https://github.com/guilhermebmichelin-create/fruitboard/pull/641).
Those patterns do not approve slice-4 facts or fixture bytes.

## Question and proposed fields

Can the exact first-profile layout represent more than one saved arrangement,
preserve each arrangement's maximum pattern-clip endpoint, distinguish the
GUI-current arrangement from the longest arrangement, and keep duration
estimates visibly uncertain?

The proposed read-only fields are bounded by the parent design:

| Field | Proposed meaning | Evidence and status boundary |
| --- | --- | --- |
| `arrangementIndex` | Zero-based position in the recognized arrangement section for this save | Per-save ordinal only; not a stable cross-save identity. |
| `isCurrent` | Whether this arrangement is selected in the saved project | `extracted` only if a stored marker is recognized and agrees with the matching-build GUI observation; otherwise `unavailable`. |
| `patternEndTick` | Greatest start plus length among ordinary pattern clips in that arrangement | `extracted` only for the exact approved layout; never the sum of clip lengths. |
| `spanBars` | Pattern endpoint expressed as bars under the verified PPQ and meter | `inferred`, `low` confidence, with a named method and stated assumptions. |
| `nominalSeconds` | Pattern endpoint converted using the saved base BPM | `inferred`, `low` confidence, with a named method; not rendered or audible duration. |
| `effective.arrangementIndex` | Current arrangement when a current marker qualifies; use the unique longest non-empty arrangement only when the marker is verified absent | Current-marker selection may be `extracted`; an absent-marker fallback is `inferred`, `low` confidence. Ties, unrecognized markers and markers contradicting the GUI stay unknown. |
| `coverage` | Which stored arrangement/pattern-span facts the summary covers | Explicit coverage on every non-failed summary; no implicit complete-project claim. |

This preregistration adds no field to the parser or application. It does not
qualify arrangement names, stable arrangement identity, audio-clip length,
markers, mute state, loop ranges, tails, tempo automation, meter automation,
track normalization, or finished-song duration. The 96 PPQ and 4/4 conversion
assumptions apply only to the positive pattern-only fixture. Any input outside
the separately approved profile remains `unsupported` or `unavailable` with
no guessed numeric value.

## Exact first-qualification profile

The one proposed profile is the installed FL Studio `26.2.2.5885` (FL2026),
saved header format `0`, PPQ `96`, `4/4` meter, and a constant base tempo.
The existing approved F13 baseline is `FIX-FL2026-PATTERNS.flp`, SHA-256
`227b44e0a409e067f59d0e21da7c187537e242e45c48ad015e9396aadc005c2a`; it is a
historical `26.1.0.5530`, 130 BPM, 96 PPQ, single-arrangement pattern fixture.
Gui must use an independent copy of those committed synthetic bytes for every
candidate and must not edit or overwrite F13. Keep the baseline's empty
built-in Samplers. F13 remains the baseline source and historical corpus
control, not evidence of a `26.2.2.5885` save. The first target-build slot is
`ARR-SINGLE-CONTROL`: an independent F13 copy re-saved unchanged in
`26.2.2.5885` to demonstrate the single-arrangement layout and qualify its
raw pattern endpoint before the two-arrangement gate or the tempo/meter
refusal controls rely on that baseline.

Before each candidate is saved, Gui records the About/build display, actual
FL Studio executable SHA-256, saved format, PPQ, base BPM, meter, arrangement
count/order, current arrangement, and exact GUI gestures/readouts in a private
receipt. Build identity must be verified for each save; version labels or a
matching era alone do not qualify a profile. If the installed build differs,
or the GUI cannot establish a registered fact, stop that slot and mark it
blocked. FL2024 `24.1.0.4225`, FL2025 `25.1.3.4922`, FL21 `21.2.2.3914`,
`26.1.0.5530`, other 26.x builds, other PPQ values, and era-only framing are
not substitutes. Any additional build or profile needs its own preregistration
and exact-fixture gate.

The three refusal controls below retain the exact build, format and PPQ, and
start from the same F13 copy. Each deliberately adds just its named refusal
feature. The base tempo or meter conditions may therefore be violated only by
the specific registered tempo-change or alternate-meter control; do not add
unregistered features.

## New fixture slots Gui must supply and approve

Each row is a requested genuine-save slot, not a committed filename or
approved fixture. Before any candidate byte inspection, Gui records exact
arrangement order, clip start/end GUI readouts, expected endpoints, the one
registered contrast, and expected field statuses. Exact endpoints and hashes
are intentionally left blank until the matching-build GUI records them.

| Slot | Matching-build GUI case | Registered expectation and gate |
| --- | --- | --- |
| `ARR-SINGLE-CONTROL` | On an independent F13 copy, make no project, arrangement, placement, audio, tempo or meter change; open and save once in FL Studio `26.2.2.5885`. Record matching-build About/executable provenance, all baseline GUI facts (130 BPM, format 0, 96 PPQ, 4/4 meter, four one-bar pattern placements A/A/B/C on Track 1, endpoint tick readouts), raw/sanitized hashes, and verified registration payload/framing length. | Matching-build and sanitized reopens prove unchanged GUI facts and hashes. After read-only inspection, verify and record the `26.2.2.5885` single-arrangement layout: four consecutive 88-byte pattern records, raw endpoint/order, and endpoint tick 1536 if confirmed by target-build bytes rather than assumed from historical F13; compare structure and measurements with historical F13 separately from GUI facts. This slot qualifies only the target-build single-arrangement layout and raw pattern endpoint baseline; it does not qualify a second arrangement, audio, tempo/meter changes, or extracted zero. If provenance or frame does not match, mark it blocked and do not use historical F13 as a cross-build substitute. This gate must pass before `ARR-MULTI-PATTERN` and before `ARR-TEMPO-REFUSAL`/`ARR-METER-REFUSAL` rely on preserved raw pattern facts. |
| `ARR-MULTI-PATTERN` | On an independent F13 copy, create two pattern-only arrangements with distinct GUI-observed endpoints. Make the GUI-current arrangement shorter than the other. Keep one constant tempo, 4/4, no audio clip, and no tempo or meter change. Record every pattern placement's start and end readouts and the current arrangement before saving. | Register each endpoint, arrangement count/order and current arrangement from the GUI without inspecting bytes. Per-arrangement endpoints must match; bars and nominal seconds are low-confidence inferences under the registered assumptions. A stored current marker may be extracted only if recognized and matched to the GUI. If the marker is verified absent, use the unique longest arrangement as a low-confidence inferred fallback. If it is unrecognized or contradicts the GUI, leave the effective choice unknown. This gate runs only after `ARR-SINGLE-CONTROL` qualifies the target-build single-arrangement layout. This is the only first-profile fixture that may qualify the two-arrangement pattern layout. |
| `ARR-AUDIO-REFUSAL` | On a separate F13 copy, keep one arrangement and add exactly one audio-clip placement. Do not add a second arrangement or tempo/meter change. Record the visible audio-clip placement and all pattern placements. Use synthetic audio only; no personal file. | The affected arrangement scope must be `unsupported` with no partial numeric arrangement summary. If FL Studio requires a personal path or the sanitized candidate cannot reopen with its registered facts, mark the slot blocked; do not commit audio or a private path. |
| `ARR-TEMPO-REFUSAL` | On a separate F13 copy, keep one arrangement, pattern placements and 4/4 meter, and add exactly one GUI-visible tempo change. Add no audio clip or second arrangement. Register the GUI tempo readout and its position before saving. | Preserve the raw pattern endpoint independently qualified by `ARR-SINGLE-CONTROL` in the target build; do not rely on historical F13 for that baseline. Do not emit nominal seconds for a tempo-changing scope; report that field `unsupported` or `unavailable` as specified by the implementation gate. A constant-tempo conversion must not be inferred across the change. |
| `ARR-METER-REFUSAL` | On a separate F13 copy, keep one arrangement, pattern placements and constant base tempo, and add exactly one GUI-visible alternate-meter change. Add no audio clip, second arrangement or tempo change. Register the meter readout and its position before saving. | Preserve only raw pattern facts independently qualified by `ARR-SINGLE-CONTROL` in the target build; do not rely on historical F13 for that baseline. Bars and nominal conversion for the affected scope must be `unsupported`; do not apply the 4/4 formula across a meter change. |

No existing `26.1.0.5530` fixture qualifies these five target-build assertions
in `26.2.2.5885`. Historical F13 remains the single-arrangement span baseline
and source copy; `ARR-SINGLE-CONTROL` must re-save it unchanged in the target
build to qualify the `26.2.2.5885` single-arrangement layout and raw pattern
endpoint before the two-arrangement gate or the tempo/meter refusal controls
rely on it. F11 and F12 remain empty-list controls with no endpoint or
duration; they do not prove extracted zero. F16/F17 remain note-content and
absent-payload distinction controls. F23 and F18 remain automation and mixer
non-source controls. F01/F04/F06 remain other-build framing context only.
Their current hashes and GUI observations are unchanged and are already
recorded by the parent fixture plan and manifest.

All five new slots must use one-class-at-a-time contrasts (`ARR-SINGLE-CONTROL`
uses no change). If Gui cannot make one slot while preserving the registered
controls, record the limitation and do not replace it with saved-byte editing,
an oracle guess, another build, or a personal production project. An unfilled
or blocked slot leaves its assertion unqualified.

## GUI-first evidence and privacy sequence

1. Before saving or inspecting candidate bytes, freeze the private recipe and
   GUI expectation: slot, F13 source hash, exact build/executable hash,
   format, PPQ, tempo/meter, arrangement order/current selection, every
   relevant GUI placement readout, and expected per-field status. For
   `ARR-SINGLE-CONTROL`, record the no-change baseline; for a refusal slot,
   also record its single permitted change. Do not consult a parser or oracle
   while registering the expected values.
2. Use only an independent copy of the approved synthetic F13 fixture. Save
   once through the matching FL Studio GUI to a private candidate path. Record
   the raw SHA-256, then reopen in the same build without saving or playback;
   confirm the frozen GUI facts and unchanged raw hash.
3. Sanitize only the exact build-registration data and other narrowly
   identified privacy fields authorized by the fixture plan. Do not rewrite
   arrangement, pattern, audio, tempo or meter content. First verify and
   record the registration payload/framing length in the `26.2.2.5885`
   candidate; do not assume the 16 payload plus 2 framing bytes measured for
   `26.1.0.5530`. Record every removed byte and prove by direct-splice
   comparison that every retained event is byte-identical, with the required
   FLdt length correction.
4. Reopen the sanitized candidate in the same build without saving or
   playback. Confirm the same registered facts and unchanged sanitized hash.
   If a sanitized audio-reference candidate cannot reopen without a personal
   path or external private project data, it fails privacy eligibility.
5. Only after GUI facts, raw/sanitized hashes and sanitation are frozen,
   inspect sanitized bytes read-only. Keep byte observations separate from
   GUI facts. For `ARR-SINGLE-CONTROL`, verify the target-build
   single-arrangement layout and raw endpoint before using it as the baseline
   for the other gates. PyFLP-community `2.3.0` and flpkit `0.9.0` may be used
   only as test-time differential oracles; their agreement cannot assign byte
   meaning or revise a GUI expectation. Disagreement leaves the case
   inconclusive.
6. Prepare one private `FIXTURE_APPROVAL.md` packet per exact candidate with
   final filename, size, raw and sanitized hashes, expectation-file hash,
   build/executable provenance, source and license, GUI receipt, sanitation
   inventory, oracle results, and bounded privacy findings. Ask Gui to
   approve that exact fixture and expectation in writing.
7. Keep raw saves, screenshots, receipts and any temporary synthetic audio
   private and outside Git and compiler caches. Do not add personal project
   files or private `.flp` bytes to the public repository. A personal project
   is never a fixture unless Gui explicitly approves a minimized/sanitized
   derivative in writing; the raw source still stays private. Repository
   admission requires a separate focused fixture PR after exact approval,
   with the manifest, approved SHA-256 privacy allowlist, license/provenance
   and privacy review updated together.

The bounded privacy scan checks Latin-1 and both UTF-16LE alignments for
registration data, non-Public home paths, account identifiers, email,
embedded audio or images, and unexpected nonempty sample/note payloads.
Record opaque state as not exhaustively decoded. Never treat a clean bounded
scan as permission to publish raw personal source data. No fixture filename,
byte count, hash, GUI endpoint, or expectation is claimed by this document.

## Acceptance gates

1. **Design review:** Gui reviews and explicitly approves this spec before
   merge. Review of the recipes is not approval of any fixture bytes and does
   not authorize parser or application implementation.
2. **Exact fixture gate:** Gui supplies and approves all five exact-profile
   fixtures (`ARR-SINGLE-CONTROL`, `ARR-MULTI-PATTERN`, `ARR-AUDIO-REFUSAL`,
   `ARR-TEMPO-REFUSAL`, `ARR-METER-REFUSAL`) and their frozen expectations in
   separate packets. Each packet passes matching-build reopen/hash,
   sanitation, privacy and provenance review. Existing corpus controls do not
   replace these slots. `ARR-SINGLE-CONTROL` must pass first to qualify the
   target-build `26.2.2.5885` single-arrangement layout and raw pattern
   endpoint before the `ARR-MULTI-PATTERN` two-arrangement gate passes and
   before `ARR-TEMPO-REFUSAL` or `ARR-METER-REFUSAL` relies on preserved raw
   pattern facts; historical F13 is not a target-build substitute.
   Implementation does not begin before this gate passes.
3. **Field gate for later implementation:** the target-build
   `ARR-SINGLE-CONTROL` single-arrangement layout and raw endpoint are
   qualified before the two-arrangement positive fixture or the tempo/meter
   refusal controls rely on them; the positive fixture's per-arrangement
   endpoint and GUI-current observations match exactly; an unqualified current
   marker never becomes extracted. Bars/seconds retain low-confidence
   inference provenance and explicit assumptions. The three refusal controls
   withhold only their registered unsupported scope and do not emit
   fabricated zero or partial duration values.
4. **Recognition and fail-soft gate for later implementation:** exact build,
   header format, PPQ, complete unique arrangement payloads, checked lengths,
   recognized pattern-only records and reviewed bounds are required. Missing,
   duplicate, orphan, unfamiliar or contradictory data, audio or unknown clip
   kinds, tempo/meter changes where they invalidate a field, ties, absent
   payloads, and bounds exhaustion remain `unsupported`/`unavailable` with
   fixed reasons. Unknown events are skipped only with valid checked lengths.
5. **Independent corroboration gate:** test-time differential oracles may
   corroborate the frozen GUI endpoints and inputs, but cannot define them.
   Any disagreement is investigated and recorded as inconclusive; it is not
   resolved by editing expectations to match a parser or oracle.
6. **Privacy and corpus gate:** no new fixture enters the public corpus until
   exact owner approval and a separate focused fixture PR updates the manifest
   and privacy allowlist at approved hashes. This preregistration changes no
   corpus, expectation file, privacy allowlist, parser or application file.

## Scope and local validation

This is backend/parser documentation only. It requests no front-end or design
work and no local build, Cargo cache, FL Studio run, fixture generation or
retained binary. Only documentation lint, repository privacy scan and
`git diff --check` are needed for this PR; normal updated-head CI still
applies. No new writable cache is created. Future fixture or implementation
work must follow `DEVELOPMENT.md`: keep evidence outside disposable caches,
name one owner for any writable cache, maintain the 30 GiB reserve on every
volume, and coordinate one exclusive heavyweight build/test window.

Sources: [slice-4 design](README.md), [existing-corpus and future fixture
plan](fixture-plan.md), [ROADMAP.md Phase 3](../../../ROADMAP.md#phase-3-proposed-issues-and-prs),
and [DEVELOPMENT.md parser fixture rules](../../../DEVELOPMENT.md#parser-fixture-rules).
