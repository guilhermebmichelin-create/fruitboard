# PP-3 slice 3 controlled mixer fixture preregistration

Status: **Draft for Gui review; no new mixer/routing fixture has been created
or approved.** Prepared against `origin/main` at
`6be1fee3d211b0c7e199a2034ede4e8dd0430eeb` on 2026-12-20. Gui approved the
exact-profile change on 2026-12-20 (22:36 BRT): the first-qualification
profile is the installed FL Studio build `26.2.2.5885`, and fixture evidence
will cover that build. This approval changes only the build number; it does
not approve any candidate fixture or replace Gui's approval of each
candidate. PP-3's ordering authorizes planning slice 3; it does not approve
these recipes, any fixture bytes, or implementation. Gui's written go is
required before this critical design document is merged. Each exact fixture
and its expectations also needs separate owner approval before corpus
publication or field implementation.

Parent [slice design](README.md) and [fixture plan](fixture-plan.md). This is
a documentation-only preregistration. It adds no FLP bytes, changes no
existing expectations or corpus/privacy records, and defines no parser or
application behavior. Verified statements below are limited to the exact
existing corpus and build records cited here; requested future cases are
recipes, not observations.

## Question and bounded outputs

Can genuine, purpose-built FL Studio saves establish saved mixer slot
occupancy, top-level effect identity, insert routing, send structure, and
nested-plugin presence/counts for one exact build profile, with each field
withheld until its own saved-byte grammar and GUI binding are independently
qualified?

The proposal remains the parent design's narrow scope: presence and bounded
counts per saved insert/slot; top-level saved class/name strings as inert text;
which insert receives a channel or another insert's signal; send presence,
counts and (only if separately qualified) bounded saved levels; and presence
and bounded counts of nested plugins inside a container effect. These are
independent fields. A fixture or qualified field cannot authorize another.
No effect parameters, bypass/audibility, send-level conversion, sidechain
meaning, plugin loading, or preset/nested state decoding is proposed.

## Exact first-profile boundary

The first candidate profile is the exact FL Studio `26.2.2.5885` (FL2026)
saved layout only:

| Property | Preregistered requirement |
| --- | --- |
| Baseline | An independent copy of approved F18 `FIX-FL2026-MIXER-DEFAULT.flp`, 46,571 bytes, SHA-256 `d66225e0b36a39ed27e2473d7ad51b410e1f2f6b5ec21009ebf8a011b86126c3`. Never overwrite F18. |
| FL Studio build | `26.2.2.5885`. The prior exact-profile verification recorded the FL Studio `26.1.0.5530` executable SHA-256 `a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67`; that hash is historical and does not identify the approved `26.2.2.5885` executable. Gui records the actual executable hash used for every candidate and stops if the installed build/hash does not match the registered profile. |
| Project profile | 130 BPM, FLP format 0, PPQ 96, one built-in Sampler with File `(none)`, and the same complete eighteen-record mixer section as F18. Preserve F18's baseline channel, Playlist, and other project facts; no notes/steps, media, external plugins, automation or other unregistered content. |
| Mixer identity frame | The historically qualified complete section has ordinary saved positions 1–16, with Master/Current at positions 0/17. This is per-save positional identity only, not stable identity across edits. No effect, routing, send, or nested-plugin meaning is inherited from that frame. |

The F18-F21 records support the F18 project profile and the historical
`26.1.0.5530` layout; they do not establish build `26.2.2.5885`. Format 0 and
PPQ 96 are the F18 header values and must be recorded for each matching-build
save. Do not widen the profile to another 26.x build, another PPQ or format, or
another FL Studio era from these facts.

The historical `26.1.0.5530` build remains the source of the F18 baseline and
existing corpus controls; it is not a substitute profile for new `26.2.2.5885`
candidates. The already verified `24.1.0.4225` and `25.1.3.4922` fixtures
provide only existing field/era-framing context; they have no slice-3 GUI
assertions. `25.2.4.5242` and `26.1.1.5547` are pending candidates in the
parent design, not qualified slice-3 profiles. FL20, FL21-23, FL2024-2025,
and any second 26.x build need an exact version from the separate owner
inventory, a matching installed build, a new preregistration, and their own
fixture gates. Do not search private project folders for candidate FLPs or
substitute a build from another era.

## Fixtures Gui must supply and approve

Existing F18 (`26.1.0.5530`) is the unchanged, owner-approved empty-mixer
framing/control fixture and the source baseline for copies. It is not a
populated-slot example, does not qualify extracted zero (the parent design
explicitly withholds an empty-slot rule), and is not a same-build control for
`26.2.2.5885` candidates: cross-build comparison cannot isolate the populated
slot-selector. The paired target-build control is the new
`MIXER-UNTOUCHED-CONTROL` slot below: an independent F18 copy opened and
re-saved in `26.2.2.5885` with no project change. All new names below are
private preregistration slot labels, not approved corpus filenames. Gui
records the exact intended GUI readout and expected result before saving or
inspecting bytes. Begin each candidate from a separate F18 copy, still using
`26.2.2.5885` for every candidate save, and change only the registered mixer
fact (none for the control).

| Preregistration slot | One controlled GUI case to register before creation | Evidence needed for that field gate |
| --- | --- | --- |
| `MIXER-UNTOUCHED-CONTROL` | Open an independent F18 copy in FL Studio `26.2.2.5885` and save once with no project, mixer, or other GUI change. Record that the GUI shows the same 130 BPM, one empty built-in Sampler/File `(none)`, and untouched mixer state as F18. | Matching-build reopen proves the untouched facts and unchanged raw hash. Record the candidate's byte size, raw and sanitized SHA-256, `26.2.2.5885` executable provenance, and verified registration payload/framing length. After sanitization, verify and record the common qualified section frame required by extraction rule 1 (eighteen complete records at positions 0–17, ordinary 1–16, Master/Current at 0/17, entry/boundary/termination rules) and compare its structure and measurements with historical F18 separately from GUI facts. This is the only paired empty/untouched control for the `MIXER-SLOT-POSITIVE` differential in target build `26.2.2.5885`; it does not qualify extracted zero or any populated-slot grammar. If its build provenance or common frame does not match, mark it blocked and do not use historical F18 as a cross-build substitute. |
| `MIXER-SLOT-POSITIVE` | Load one stock built-in effect into one GUI-visible slot on a named ordinary insert; leave other effect slots untouched. Register the exact insert/slot position and the visible populated/empty state of the relevant selectors. | Matching-build reopen proves the effect remains at the registered position. Compare only this target-build candidate with `MIXER-UNTOUCHED-CONTROL` re-saved in `26.2.2.5885` for the populated slot-selector variant; never compare a `26.2.2.5885` candidate against historical `26.1.0.5530` F18. Both sides must pass their gates and confirm the common eighteen-record section frame. This gate concerns occupancy only; it does not establish effect identity or any routing/send/nesting rule. Do not emit zero for empty slots until an explicit empty-state grammar is separately qualified. |
| `MIXER-EFFECT-IDENTITY` | Load one stock built-in effect at a registered ordinary insert/slot, without changing its preset or parameters. Register the exact GUI-visible effect name and any class/category text the GUI actually shows. | Reopen confirms the visible effect identity and placement. Keep the observed GUI strings separate from saved-byte strings; a byte spelling or oracle label alone cannot define identity. This gate is independent of the occupancy gate. |
| `MIXER-CHANNEL-ROUTING` | From the F18 one-Sampler baseline, make one explicit channel-to-insert assignment using the GUI. Register source channel, destination insert position/name, the GUI control used, and all displayed routing state. | Reopen confirms the same GUI assignment. Establish the saved channel-to-insert binding only if a distinct, complete byte rule and its binding control pass; the existing `FB5530-Mixer.flp` GUI fact is not byte-binding evidence. |
| `MIXER-INSERT-SEND` | Make one explicit send assignment between the preregistered source and destination insert (or Master, if that is the chosen case). Register the exact GUI gesture, direction, destination, and displayed level; do not alter other mixer controls. | Reopen confirms the same assignment and displayed level. Presence/count and saved level each need their own qualified meaning; no audible-routing or dB claim follows. |
| `MIXER-NESTED-PLUGIN` | Load one stock built-in container effect and place exactly one stock built-in effect inside it, where the matching build's GUI exposes the nesting. Register the exact container, nested item, and visible hierarchy. | Reopen confirms the hierarchy. A nested record/count may be proposed only after its own complete bounded grammar is established; opaque plugin state stays opaque and no plugin binary is loaded. |

Use the smallest stock effect that makes each intended GUI state visible. Do
not add a custom name, third-party plugin, audio/sample data, notes, playback,
recording, comments, or other project change to make the case easier. If a
build does not expose a registered fact, mark that slot blocked/inconclusive;
do not replace it with a hand-edited FLP, another build, or an oracle guess.

The first required qualification sequence is the `MIXER-SLOT-POSITIVE` case
paired with `MIXER-UNTOUCHED-CONTROL`, both saved in the target build
`26.2.2.5885`. It can qualify only the populated selector variant for slot
occupancy, and only when both target-build saves pass their gates and confirm
the common eighteen-record section frame. The other four slots
(`MIXER-EFFECT-IDENTITY`, `MIXER-CHANNEL-ROUTING`, `MIXER-INSERT-SEND`,
`MIXER-NESTED-PLUGIN`) are separate field gates. A candidate may be reused for
more than one gate only when each field's expected GUI facts
and binding evidence were separately preregistered before the save; no
post-hoc reuse or cross-field inference is allowed. If one candidate contains
multiple changed properties, it cannot serve as a one-variable contrast for
any field that those changes confound.

For another exact build/era, follow the parent fixture plan only after the
owner inventory identifies a runnable version. Register one mixer-varied
genuine save and an untouched-mixer control for that exact build, with the
specific visible insert name, effect/slot, route/send assignment and level,
and nesting arrangement that the GUI can demonstrate. Do not infer any of
those profiles from FL2026 framing or from the current F18-F21 files.

## GUI-first evidence and approval sequence

1. Before opening or inspecting a candidate, privately preregister its slot,
   F18 source hash, exact FL Studio build and executable hash, format/PPQ,
   tempo, baseline channel/project facts, exact GUI operation, field-specific
   expected values, and explicit absence claims. Record the effect, route,
   send, or nested item only where that slot requires it. Do not inspect bytes
   or consult parser/oracle results to set expectations.
2. Open a separately copied F18 in the matching build `26.2.2.5885`. Confirm
   the About version and executable hash, 130 BPM, one empty built-in
   Sampler/File `(none)`, and that the baseline project facts remain as
   registered. For `MIXER-UNTOUCHED-CONTROL`, make no project or mixer
   change; for every other slot apply only that slot's one GUI change. Do
   not play the project. Capture GUI facts before saving and before any
   byte/parser/oracle inspection.
3. Save once to a private candidate path, record the raw SHA-256, and reopen
   in the same build without saving or playback. Confirm every registered
   GUI fact and the unchanged raw hash. A changed or unobservable fact makes
   the candidate inconclusive.
4. Sanitize only the exact-build registration event, if present. First verify
   and record the payload/framing length in the `26.2.2.5885` candidate; do
   not assume the 16-byte event-200 payload and 2-byte framing measured for
   `26.1.0.5530`. Remove only the verified registration bytes, correct the
   FLdt length, and prove by direct-splice comparison that every other
   retained event is byte-identical. Do not normalize, reconstruct, or patch
   mixer content.
5. Reopen the sanitized candidate in the matching build without saving or
   playback. Confirm the registered GUI state and unchanged sanitized hash.
   Only then inspect complete event framing read-only and record the full
   structural differences separately from the GUI observations. For
   `MIXER-UNTOUCHED-CONTROL`, verify the common eighteen-record section frame
   (entry/boundary/termination rules and positions 0–17 with ordinary 1–16)
   before pairing it with `MIXER-SLOT-POSITIVE`; record structural
   differences from historical F18 without assuming historical bytes carry
   into `26.2.2.5885`.
6. PyFLP-community `2.3.0` and flpkit `0.9.0` may be used only as isolated
   test-time differential oracles. They are corroboration, never ground
   truth, production dependencies, or authorities for event meanings. Any
   disagreement with the GUI expectations is an unresolved finding; do not
   edit the expectation to match an oracle.
7. Prepare a private `FIXTURE_APPROVAL.md` packet per exact sanitized
   candidate: provisional/final name, byte size, raw and sanitized SHA-256,
   expectation-file hash, exact application/executable provenance, F18
   baseline hash, source/license, GUI evidence, sanitation inventory,
   oracle findings, and bounded privacy results. Keep detailed receipts and
   screenshots private.
8. Gui must approve the exact candidate bytes and exact expectation hash in
   writing. Only then may a separate fixture-only PR add the sanitized FLP,
   expectation record, manifest entry, and hash-specific privacy allowlist
   entry. Keep parser/application behavior out of that fixture PR. The
   approved field's implementation remains a later backend PR with its own
   exact-profile validation; approval of one field does not approve another.

## Privacy rules

- Never commit a raw FL Studio save, personal project, screenshot, GUI
  receipt, or private approval packet. Keep them in a private owner-controlled
  evidence location outside Git and outside compiler caches.
- Public fixture content must be an owner-approved purpose-built synthetic
  project (or an explicitly approved, minimized/sanitized derivative).
  No personal production project enters the corpus without explicit written
  approval for the exact derivative and exact hash.
- Scan candidate bytes in Latin-1 and both UTF-16LE alignments for
  registration data, non-Public home paths, account/email identifiers, and
  embedded audio/image signatures. Confirm no unexpected nonempty
  sample/note payload. Record opaque plugin state as not exhaustively decoded;
  that statement is not a privacy certification of its contents.
- Keep plugin state opaque. Use no external effect, no plugin binary loading,
  and no export or logging of presets, paths, DLL data, or nested state bytes.
- The repository accepts only the exact sanitized hashes Gui approves.
  Fixture PRs must preserve all existing fixture hashes and pass
  `node scripts/verify-repository-privacy.mjs`; a parser/design PR is never
  fixture-byte or privacy approval.

## Acceptance gates

1. **This design document:** Docs lint and repository privacy checks pass;
   no fixture, expectation, manifest, privacy allowlist, parser, or UI file is
   changed. Gui's written go is required before this critical design PR is
   merged.
2. **Each field's genuine-fixture gate:** The exact profile and single
   controlled GUI operation were preregistered before creation/inspection;
   the matching-build GUI observation is recorded; raw and sanitized reopens
   preserve the facts and hashes; narrow sanitation passes direct-splice
   comparison; bounded privacy review passes; and Gui approves the exact
   sanitized hash and exact expectations. For `slots`, both the populated
   `MIXER-SLOT-POSITIVE` candidate and its paired `MIXER-UNTOUCHED-CONTROL`
   must be target-build `26.2.2.5885` saves that pass this gate and confirm
   the common eighteen-record section frame. No implementation for that field
   starts before this gate.
3. **Field-specific implementation gate:** Independently reviewed saved-byte
   grammar and GUI binding match every approved case for that field. Unknown,
   ambiguous, truncated, over-limit, or unverified data stays
   `unsupported`/`unavailable` with the parent's fixed-reason behavior. An
   absent or incomplete record is never zero; an exact empty-state result
   requires a separately qualified complete empty rule. Unknown data in one
   subfield cannot erase an unrelated qualified field or lend it authority.
4. **Additional builds:** No cross-era claim until the exact version has its
   own preregistered recipe, matching GUI evidence, byte/hash/privacy review,
   and Gui approval. Era framing alone is not field support.

## Local validation and storage

This PR is documentation only. No FL Studio run, fixture generation, local
build, Cargo cache, or retained binary is needed. Run `pnpm.cmd lint:docs` and
`pnpm.cmd privacy:check`; updated-head docs-policy and normal required PR CI
apply. Existing CI on unchanged source does not replace checks on the new PR
head. Future fixture evidence belongs in a private owner-controlled location,
with raw/sanitized files separate and hashes recorded, never in a compiler
cache. This PR creates no build/cache output; no storage preflight is needed.
Future builds must use one named cache owner and the exclusive build window,
preserve at least 30 GiB free on every used volume, retain evidence outside
the cache, and follow the cleanup/handoff rules in `DEVELOPMENT.md`.

## Sources and approval

- PP-3 slice order and one-field-at-a-time decision:
  [owner decisions, PP-3](../owner-decisions-20261216.md) and
  [ROADMAP Phase 3](../../../ROADMAP.md#phase-3-proposed-issues-and-prs).
- Slice-3 scope, refusal boundaries, and future field contract:
  [mixer effects/routing/nested plugins design](README.md).
- Current corpus controls and exact first-profile candidate requirements:
  [slice-3 fixture plan](fixture-plan.md).
- F18 exact hash and already-qualified insert-only observations:
  [parser corpus manifest](../../../fixtures/parser-corpus/manifest.md) and
  [genuine mixer insert result](../../research/parser-mixer-inserts-298-result.md).
- Structure follows the merged
  [PP-3 slice 1 preregistration, PR #629](../automation-targets-curves-placement/playlist-visibility-preregistration.md)
  and [PP-3 slice 2 preregistration, PR #641](../midi-summaries/controller-fixture-preregistration.md).

Gui review of this design document is still required before merge. This
document's approval does not approve any new fixture bytes; the mixer field
implementation gates open separately, one exact field/profile at a time.
