# PP-3 slices 3, 4 and 5 fixture readiness audit (2026-12-21)

Status: **Documentation-only readiness audit; no fixture created, approved or
modified, no parser slice implemented, and no FLP bytes changed.** Related
issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399),
which stays open. Prepared against `origin/main` at
`3b3e59237b3f1a44f6ad7990a05be22f1dd0cc74` (2026-12-21; dependency commits
after #653 changed no parser or fixture files), after merged
preregistrations and checklists #643, #644, #646, #648 and #649 and the
profile amendment #653 to FL Studio `26.2.2.5885`.

This audit covers:
[mixer effects/routing/nested plugins](mixer-effects-routing-nested-plugins/README.md)
(slice 3), [richer arrangements/duration](richer-arrangements-duration/README.md)
(slice 4), and [generator names for other eras](generator-names/README.md)
(slice 5). It does not alter fixture bytes, expectation JSON, the privacy
allowlist, parser code, validation or application behavior. Every new fixture
still needs its own preregistered recipe, matching-build GUI evidence where
available, sanitation/digest/privacy review and exact owner approval under
[the parser fixture rules](../../DEVELOPMENT.md#parser-fixture-rules).

## Current parser baseline (cross-checked)

The amended `26.2.2.5885` profiles are **preregistration targets only**. The
current parser code has no slice-3, slice-4 or slice-5 implementation for
`26.2.2.5885`:

- Verified exact builds in `crates/flp-parser/src/lib.rs`
  (`supported_saved_version`) remain `24.1.0.4225`, `25.1.3.4922` and
  `26.1.0.5530`. The only registered promoted profile in
  `crates/flp-parser/src/promotion.rs` is `FL21` version 1 for exact build
  `21.2.2.3914`, limited to `savedVersion`, `baseTempoBpm`, `channelCount`,
  `channelNames` and `sampleReferences`.
- `26.2.2.5885` maps to the `FL2026` era and event-172 escape framing, but it
  is not a verified build and has no promoted profile.
- Existing delivered fields stay at their prior qualification boundaries:
  `mixerInsertCount`/`mixerInsertNames` (`mixer_inserts.rs` `BUILD =
  "26.1.0.5530"`), playlist clips/end/seconds/bars (`validation/project_facts.rs`),
  and `channelGeneratorNames` (`validation/channel_generators.rs`, exact
  `26.1.0.5530` only, plus the preserved constructed-tests-only `Fruity Wrapper`
  hosted-name path).
- No slice-3 field or proposed fixed reasons (`MIXER_DETAILS_UNVERIFIED_BUILD`,
  `MIXER_SLOTS_UNVERIFIED_GRAMMAR`, `MIXER_EFFECT_NOT_STORED`,
  `MIXER_ROUTING_UNVERIFIED_LAYOUT`, `MIXER_SENDS_UNVERIFIED_LAYOUT`,
  `MIXER_NESTED_UNVERIFIED_LAYOUT`) exist in code.
- No slice-4 per-arrangement summary fields (`arrangementIndex`, `isCurrent`,
  `effective`, per-arrangement `patternEndTick`/`spanBars`/`nominalSeconds`) or
  `ARRANGEMENT_DETAILS_UNVERIFIED_BUILD` exist in code; the current flat
  playlist fields keep their existing reasons (`PLAYLIST_CLIPS_UNVERIFIED_BUILD`,
  `MULTIPLE_ARRANGEMENTS_UNVERIFIED`, `PLAYLIST_CLIP_LAYOUT_UNVERIFIED`, etc.).
- No `26.2.2.5885` generator-name allowlist, class evidence or new wrapper path
  exists; `validation/channel_generators.rs` admits only exact `26.1.0.5530`
  for qualified items.

### Unverified FL2026-era behavior nuance

The generic walker sets `pattern_layout = era == Era::Fl2026` in
`crates/flp-parser/src/lib.rs`. Therefore a raw `parse_bytes` call on a
`26.2.2.5885` save emits `UNVERIFIED_SAVED_BUILD` and may emit **unverified
partial** FL2026 layout values (including mixer insert names, playlist clips,
span estimates and generator-name items) even though the exact build is not
qualified. At the native boundary, default `UnverifiedBuildPolicy::Discard`
(`validate_reply` / `validate_project_reply`) discards the whole reply as
`UnsupportedSavedVersion` and does not return field-level
`GENERATOR_NAMES_UNVERIFIED_BUILD` or `MIXER_INSERT_UNVERIFIED_BUILD` for
`26.2.2.5885`. With `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS=1`
(`PromotePartial`), validation mirrors representative grammar `26.1.0.5530`:
inferred Sampler defaults are demoted to unsupported per item, but extracted
class text and layout fields can remain as `UnverifiedPartial` values. That
experimental path is not qualification evidence for `26.2.2.5885` and is never
a fixture substitute.

## Drift found and disposition

1. **Manifest still named the pre-amendment `26.1.0.5530` target.**
   `fixtures/parser-corpus/manifest.md` slice-3 and slice-4 preregistration
   sections still described `26.1.0.5530` as the target build and the older
   slot counts. Updated in this PR to the amended `26.2.2.5885` profile and
   the current slot names (`MIXER-UNTOUCHED-CONTROL`, `MIXER-SLOT-POSITIVE`,
   `ARR-SINGLE-CONTROL`, `ARR-MULTI-PATTERN`, `ARR-AUDIO-REFUSAL`,
   `ARR-TEMPO-REFUSAL`, `ARR-METER-REFUSAL`). No hashes or fixture bytes
   changed.
2. **Per-era tables and slice-5 text did not reflect the installed
   `26.2.2.5885` packet.** Slice-3 and slice-4 design tables still listed only
   `26.1.1.5547` as pending, and slice-5 design/fixture-plan pages did not name
   the four `26.2.2.5885` preregistered slots in their pending/readiness text.
   Clarified in the existing documents and this packet; `26.1.1.5547` and
   `25.2.4.5242` remain separate pending representatives.
3. **Slice-5 current-parser sentence was inaccurate for `26.2.2.5885`.**
   `generator-names-fixture-preregistration.md` said a `26.2.2.5885` save
   "returns generator names `unsupported` with `GENERATOR_NAMES_UNVERIFIED_BUILD`".
   Actual code: raw parsing emits unverified FL2026 partial data with
   `UNVERIFIED_SAVED_BUILD`; default native validation discards the whole
   reply as `UnsupportedSavedVersion`; experimental promotion demotes only
   inferred Sampler items. Corrected to state the default-discard boundary and
   the no-name-qualification requirement without claiming a field-level code
   that the default path does not emit.
4. **Slice-4 fixture-plan used internal labels P1/R1-R3.** Those bullets
   describe the same slots as `ARR-MULTI-PATTERN`, `ARR-AUDIO-REFUSAL`,
   `ARR-TEMPO-REFUSAL` and `ARR-METER-REFUSAL` in the preregistration and
   owner checklist. Renamed in the fixture plan so every gate uses one slot
   name.
5. **FL 21 expectation file hash discrepancy — resolved 2026-12-26.** Gui
   confirmed the committed `fixtures/parser-corpus/fl21-3914-expectations.json`
   is the approved exact artifact: 7,188 bytes with SHA-256
   `5aaa368b47106a4145765d16cdc4b313335a7a8a3ca6fe05db6428e1c4f0c010`, as
   pinned by `crates/flp-parser/tests/corpus.rs` and
   `tests/repository-privacy.test.mjs`. This PR corrects the stale approval and
   verification prose; the JSON bytes stay unchanged. The approved set remains
   the five fields `savedVersion`, `baseTempoBpm`, `channelCount`, stored
   `channelNames` and stored raw `sampleReferences`. The three profile-external
   entries `projectCreatedLocal`, `flStudioTimeSpentMs` and `pluginReferences`
   are `unsupported` (`FIELD_NOT_IN_PROFILE`).
6. **No parser/profile implementation drift was hidden by this audit.** The
   merged preregistrations correctly describe `26.2.2.5885` as future
   preregistered profiles; current parser and default native validation stay
   exact-build `26.1.0.5530` for all slice-3/4/5 fields. Implementation must
   not begin until the exact fixtures below pass their gates and a separate
   implementation slice is approved.

## Slice 3 (mixer effects, routing and nested plugins): missing fixtures

All six preregistered slots are **missing/unfilled**. None can be substituted
by an existing corpus file or an owner-existing save from another build; all
require a fresh independent F18 copy saved in the installed FL Studio
`26.2.2.5885` GUI.

| Missing slot | Required genuine save | Creation route | Current blocker/gate |
| --- | --- | --- | --- |
| `MIXER-UNTOUCHED-CONTROL` | F18 copy re-saved unchanged in `26.2.2.5885`; record GUI facts and target executable hash | Installed `26.2.2.5885` GUI | First target-build gate; paired with `MIXER-SLOT-POSITIVE`; confirms common eighteen-record section frame and target-build provenance |
| `MIXER-SLOT-POSITIVE` | F18 copy + one stock built-in effect in one GUI-visible slot on a named ordinary insert | Installed `26.2.2.5885` GUI | Runs only as the pair with `MIXER-UNTOUCHED-CONTROL`; occupancy only, not effect identity/routing/sends/nesting |
| `MIXER-EFFECT-IDENTITY` | F18 copy + one stock built-in effect at a registered insert/slot without parameter changes | Installed `26.2.2.5885` GUI | Independent field gate; record GUI-visible effect name and class/category separately from saved bytes |
| `MIXER-CHANNEL-ROUTING` | F18 copy + one explicit GUI channel-to-insert assignment | Installed `26.2.2.5885` GUI | Independent field gate; `FB5530-Mixer.flp` GUI routing fact is not byte-binding evidence |
| `MIXER-INSERT-SEND` | F18 copy + one explicit GUI send assignment between source/destination inserts or Master | Installed `26.2.2.5885` GUI | Independent field gate; presence/count and displayed level separate; no dB/audibility claim |
| `MIXER-NESTED-PLUGIN` | F18 copy + one stock built-in container effect holding one stock built-in effect, where the GUI exposes nesting | Installed `26.2.2.5885` GUI; mark blocked if stock-only nesting cannot be demonstrated | Independent field gate; opaque event-213 state stays opaque; no plugin binary loading |

**Smallest next slice-3 batch:** the paired two saves
`MIXER-UNTOUCHED-CONTROL` + `MIXER-SLOT-POSITIVE`, both from independent F18
copies in `26.2.2.5885`, approved together with their exact expectations.
The other four slots are later independent approvals.

**Later-era expansion (separate preregistration required):** per eligible era
(FL20, FL21-23, FL2024-2025, and any second 26.x representative the inventory
surfaces), one mixer-varied save plus one untouched-mixer control. These are
not part of the current `26.2.2.5885` batch. FL20/FL21-23 candidates can come
from owner-existing saves under PP-2 with no old install; FL2024-2025 or a
second 26.x candidate requires its own matching-build/owner-existing evidence,
not a `26.2.2.5885` substitute.

## Slice 4 (richer arrangements and duration): missing fixtures

All five preregistered slots are **missing/unfilled**. All require a fresh
independent F13 copy saved in the installed FL Studio `26.2.2.5885` GUI; no
existing corpus file or owner-existing save from another build fills them.

| Missing slot | Required genuine save | Creation route | Current blocker/gate |
| --- | --- | --- | --- |
| `ARR-SINGLE-CONTROL` | F13 copy re-saved unchanged in `26.2.2.5885` | Installed `26.2.2.5885` GUI | First required gate; proves target-build single-arrangement layout and raw endpoint before other slots rely on it |
| `ARR-MULTI-PATTERN` | F13 copy + two pattern-only arrangements with distinct endpoints; GUI-current arrangement shorter; constant tempo, 4/4, no audio/tempo/meter change | Installed `26.2.2.5885` GUI | Runs only after `ARR-SINGLE-CONTROL` passes; only slot allowed to qualify two-arrangement layout |
| `ARR-AUDIO-REFUSAL` | F13 copy + exactly one synthetic audio-clip placement; no second arrangement or tempo/meter change | Installed `26.2.2.5885` GUI; synthetic audio only | Mark blocked if FL Studio requires a personal path or the sanitized candidate cannot reopen with registered facts |
| `ARR-TEMPO-REFUSAL` | F13 copy + exactly one GUI-visible tempo change; no audio clip, second arrangement or meter change | Installed `26.2.2.5885` GUI | Relies on raw pattern endpoint qualified by `ARR-SINGLE-CONTROL`; nominal seconds must stay unsupported/unavailable |
| `ARR-METER-REFUSAL` | F13 copy + exactly one GUI-visible alternate-meter change; no audio clip, second arrangement or tempo change | Installed `26.2.2.5885` GUI | Relies on raw pattern facts qualified by `ARR-SINGLE-CONTROL`; bars/nominal conversion must stay unsupported |

**Smallest next slice-4 batch:** one save, `ARR-SINGLE-CONTROL`, from an
independent F13 copy in `26.2.2.5885`. It gates `ARR-MULTI-PATTERN` and the
tempo/meter refusal controls; the refusal slots are separate approvals.

**Later-era expansion (separate preregistration required):** per era that
supports Playlist arrangements (at minimum FL20, FL21-23, FL2024-2025 plus
any second 26.x representative), one positive multi-arrangement pattern-only
save, one untouched-arrangement control, and separate audio-clip, tempo-change
and alternate-meter refusal controls. FL20/FL21-23 can use owner-existing
saves under PP-2; no FL22 or FL23 fixture exists because those version numbers
were skipped. These are not `26.2.2.5885` GUI saves.

## Slice 5 (generator names for other eras): missing fixtures

### First `26.2.2.5885` profile slots (all missing)

All four preregistered slots are **missing/unfilled**; all require an
independent F11 copy saved in the installed FL Studio `26.2.2.5885` GUI. No
owner-existing save can fill the `26.2.2.5885` profile slots.

| Missing slot | Required genuine save | Creation route | Current blocker/gate |
| --- | --- | --- | --- |
| `GEN-PRIMARY-CLASS-LABEL` | F11 copy + one stock built-in native generator channel with editable label distinct from GUI generator identity; no notes/sample/playlist/effects/external plugin/playback | Installed `26.2.2.5885` GUI | Core positive slot; freeze both channel rows, labels, generator identities and File `(none)` before saving |
| `GEN-MULTI-DEFAULT` | F11 copy + three cloned empty built-in Samplers, no stored labels, no other change | Installed `26.2.2.5885` GUI | Core duplicate/default slot; three literal inferred `Sampler` values, no numbered suffix |
| `GEN-CLIP-REFUSAL` | F11 copy + one GUI-visible non-Sampler clip channel (automation-clip shape), no other change | Installed `26.2.2.5885` GUI | Core refusal slot; clip item stays unsupported `GENERATOR_CLASS_UNVERIFIED` |
| `GEN-WRAPPER-REFUSAL` | F11 copy + one wrapper-hosted channel only if the `26.2.2.5885` GUI exposes a stock-only case with no external plugin and no personal file | Installed `26.2.2.5885` GUI; otherwise mark blocked with a recorded packet (no fixture bytes) | Refusal-only slot; a blocked wrapper slot does not block implementation gated on the other three slots |

**Smallest next slice-5 batch:** three core saves
(`GEN-PRIMARY-CLASS-LABEL`, `GEN-MULTI-DEFAULT`, `GEN-CLIP-REFUSAL`) plus
either the fourth `GEN-WRAPPER-REFUSAL` save if a stock-only wrapper case is
available, or a recorded blocked-wrapper packet. The single smallest first
save is `GEN-PRIMARY-CLASS-LABEL`.

### Later-era expansion slots (not created, no hashes)

| Missing proposed slot | Era / build | Creation route | Notes |
| --- | --- | --- | --- |
| F49 `FIX-FL2024-3XOSC.flp` | FL 2024 exact `24.1.0.4225` | Matching installed FL Studio 2024 GUI from F01 copy; not `26.2.2.5885` | Requires separate later gate/approval; no owner-existing substitute preregistered |
| F50 `FIX-FL2025-3XOSC.flp` | FL 2025 exact `25.1.3.4922` | Matching installed FL Studio 2025 GUI from F06 copy; not `26.2.2.5885` | Requires separate later gate/approval; no owner-existing substitute preregistered |
| F51 `FIX-FL20-GENERATOR.flp` | FL 20 exact saved family | Owner-existing genuine FL 20 save derivative under PP-2; no old install needed | Owner-existing save only; exact bytes/derivative and expectations need owner approval |
| F52 `FIX-FL21-GENERATOR.flp` | FL 21 saved family (major 21) | Owner-existing genuine FL 21 save derivative under PP-2; includes projects colloquially called FL22/FL23 | No FL22/FL23 slot exists; exact bytes/derivative and expectations need owner approval |

Pending representatives `25.2.4.5242` and `26.1.1.5547` have no genuine save
and no preregistered slot; they need a later preregistration and cannot be
created in `26.2.2.5885`.

## Smallest overall next batch

Across all three slices the smallest batch that advances each first gate is
**six genuine saves**, all made in the installed FL Studio `26.2.2.5885` GUI
from independent approved copies (no owner-existing save required for these
six):

1. Slice 3: `MIXER-UNTOUCHED-CONTROL` + `MIXER-SLOT-POSITIVE` (2 saves).
2. Slice 4: `ARR-SINGLE-CONTROL` (1 save).
3. Slice 5: `GEN-PRIMARY-CLASS-LABEL`, `GEN-MULTI-DEFAULT`,
   `GEN-CLIP-REFUSAL` (3 saves), with `GEN-WRAPPER-REFUSAL` as a fourth save
   if a stock-only wrapper case exists or a blocked-wrapper packet otherwise.

If the owner wants the single smallest next step, create only slice 4's
`ARR-SINGLE-CONTROL` (one save) or slice 5's `GEN-PRIMARY-CLASS-LABEL` (one
save); each still needs its exact approval packet before corpus admission.

## What does not change

- No `.flp` bytes, expectation JSON, privacy allowlist, manifest hash,
  parser, validation, storage or UI files change in this audit.
- Existing F18, F13, F11, F14, F16, F17, F23, F48 and FB controls remain
  unchanged historical/pre-amendment context; none is promoted to `26.2.2.5885`.
- Fixture approval remains exact-hash owner approval before any corpus PR.
- Storage preflight/build rules: this docs-only task needs no local build,
  Cargo cache, FL Studio run, fixture generation or retained binary. Future
  fixture work must follow [DEVELOPMENT.md](../../DEVELOPMENT.md#local-build-and-disk-space-rules)
  with the 30 GiB reserve, one named cache owner and exclusive windows; keep
  raw saves, screenshots, receipts and approval packets private outside Git
  and compiler caches.

## Validation for this document

Docs-only: `pnpm.cmd lint:docs`, `pnpm.cmd privacy:check`,
`pnpm.cmd lint:scripts` and `node --test "tests/*.test.mjs"` are the local
checks where the pinned Node environment is available; normal updated-head
CI (`docs-policy` and all required checks) still applies. No Tauri build or
Cargo test is required for this documentation update.

## Sources

- [Slice 3 design](mixer-effects-routing-nested-plugins/README.md),
  [preregistration](mixer-effects-routing-nested-plugins/controlled-fixture-preregistration.md),
  [fixture plan](mixer-effects-routing-nested-plugins/fixture-plan.md) and
  [owner checklist](mixer-effects-routing-nested-plugins/owner-fixture-checklist.md).
- [Slice 4 design](richer-arrangements-duration/README.md),
  [preregistration](richer-arrangements-duration/arrangement-duration-fixture-preregistration.md),
  [fixture plan](richer-arrangements-duration/fixture-plan.md) and
  [owner checklist](richer-arrangements-duration/owner-fixture-checklist.md).
- [Slice 5 design](generator-names/README.md),
  [preregistration](generator-names/generator-names-fixture-preregistration.md),
  [fixture plan](generator-names/fixture-plan.md) and
  [owner checklist](generator-names/owner-fixture-checklist.md).
- [Parser crate](../../crates/flp-parser/README.md),
  [parser library](../../crates/flp-parser/src/lib.rs),
  [promotion registry](../../crates/flp-parser/src/promotion.rs),
  [mixer validation](../../crates/flp-parser/src/validation/mixer_inserts.rs),
  [project-facts validation](../../crates/flp-parser/src/validation/project_facts.rs) and
  [generator validation](../../crates/flp-parser/src/validation/channel_generators.rs).
- [Corpus manifest](../../fixtures/parser-corpus/manifest.md),
  [fixture approval packet](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md),
  [owner decisions 2026-12-16](owner-decisions-20261216.md) and
  [owner decisions 2026-12-19](owner-decisions-20261219.md).
