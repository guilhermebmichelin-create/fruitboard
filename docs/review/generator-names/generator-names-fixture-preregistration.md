# PP-3 slice 5 controlled generator-name fixture preregistration

Status: **Draft for Gui review; no candidate has been created or approved.**
Prepared against `origin/main` at
`a6a579b99ca83583d782fd8a2f0dedbbd6c29307` on 2026-12-20. This is a
documentation-only companion to the existing slice-5 [design](README.md) and
[fixture plan](fixture-plan.md). It adds no FLP bytes, does not change
expectations or the corpus manifest, and defines no parser, native
validation, storage, or UI behavior. Gui's go is required before this
critical design document is merged. A separate written approval of every
exact fixture and its expectations is required before implementation begins.

This packet follows the focused fixture-review pattern in [PP-3 MIDI
summaries PR #641](https://github.com/guilhermebmichelin-create/fruitboard/pull/641),
[PP-3 mixer routing PR #643](https://github.com/guilhermebmichelin-create/fruitboard/pull/643),
and [PP-3 arrangements PR #644](https://github.com/guilhermebmichelin-create/fruitboard/pull/644),
with the exact-build profile updated to the installed FL Studio build in
[PR #645](https://github.com/guilhermebmichelin-create/fruitboard/pull/645).
Those patterns do not approve slice-5 facts or fixture bytes.

## Question and proposed fields

Can genuine, purpose-built saves in one exact FL 2026 profile establish, per
channel, which saved record is an extracted native generator class, which
empty class record is an inferred built-in Sampler default, and which
channels must stay refused, without ever substituting an editable channel
label, a mixer or pattern name, a sample reference, or plugin metadata?

The proposal remains the parent design's narrow scope: the existing
`channelGeneratorNames` field only, with per-item provenance. This
preregistration adds no field and qualifies no wrapper-hosted name, mixer
effect, automation, MIDI, arrangement, sample, or plugin-reference field.

| Item / aggregate | Proposed meaning | Evidence and status boundary |
| --- | --- | --- |
| Per-item `extracted` | Stored native generator class text (event 201) on a qualified type-2 channel in the exact approved profile | `extracted` only for the class identity registered from the matching-build GUI for that exact candidate; never copied from event 203, a label, a filename, a mixer slot, or plugin inventory. |
| Per-item `inferred` | Built-in Sampler default for a verified type-0 channel with an explicitly stored empty event 201 | Literal `Sampler` only, with method `sampler-generator-default-for-known-build` and `high` confidence; never `extracted`, never numbered (`Sampler 2` is not invented). |
| Aggregate | Combination of the per-item states in dense parser order | Mixed extracted/inferred lists keep both item states, method `mixed-extracted-and-sampler-generator-default`, `medium` confidence. An aggregate is never labelled `extracted` while any item is inferred or unsupported, and a refused scope emits no consolidated value list. |
| Per-item `unsupported` / `unavailable` | Clip/other channel types and unapproved classes stay `unsupported`; missing event 201, missing channel type, or duplicate/contradictory/malformed class records stay `unsupported` or `unavailable` (parent design qualification table) | Fixed reason such as `GENERATOR_CLASS_UNVERIFIED`; never inferred and never extracted; sibling items and unrelated metadata stay readable. |

Channel labels stay in the separate `channelNames` field under their own
rules. Equal label and class text in one save is two independent saved
fields, never permission to copy one into the other.

## Exact first-qualification profile for new evidence

New evidence in this packet targets the installed FL Studio build
`26.2.2.5885` (FL2026 era), consistent with the exact-profile decision
recorded for slice 2 in PR #645 and the profile amendments for slices 3 and 4
in PR #653. Proposing that build here changes only the
profile for new candidates; it does not approve any candidate, and Gui's
review of this document is the approval point for the profile choice in
this slice.

| Property | Preregistered requirement |
| --- | --- |
| FL Studio build | Exactly `26.2.2.5885`; saved header format `0`, PPQ `96`, constant 130 BPM. Gui records the About/build display and the actual executable SHA-256 used for every candidate in a private receipt. |
| Baseline copy | An independent copy of approved F11 `FIX-FL2026-MIN.flp` (46,589 bytes, SHA-256 `e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee`): one empty built-in Sampler, File `(none)`. Never overwrite F11. |
| Positive-shape reference | Approved F14 `FIX-FL2026-3XOSC.flp` (47,881 bytes, SHA-256 `d4acf044b447ff578a59070c2020aeacf5a473de2ce97821e8d2dc25a5904ec5`) records the Sampler-plus-native-generator shape at exact `26.1.0.5530` only. It is a recipe reference, not evidence for `26.2.2.5885`. |
| Executable provenance | The previously recorded `26.1.0.5530` executable SHA-256 `a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67` is historical and does not identify the `26.2.2.5885` executable. Do not reuse it as evidence for this profile. |

The existing exact-`26.1.0.5530` qualification (F14 primary positive, F11,
F12, F13, F15, F16, F17, F23, F48 and the FB5530 controls, including the
preserved constructed-tests-only `Fruity Wrapper` hosted-name path) is
unchanged by this packet. It does not transfer to `26.2.2.5885`: the current
parser's verified-build list still admits only exact `26.1.0.5530` for
qualified generator names (plus the separate FL 21 five-field promotion), and
default native validation discards a `26.2.2.5885` reply as an unverified
build (`UnsupportedSavedVersion`). Raw generic parsing may emit unverified
FL2026 partial generator values for this build with `UNVERIFIED_SAVED_BUILD`;
that is not qualification evidence, and no name may be reported for
`26.2.2.5885` until the slots below pass their gate and a separate
implementation slice lands (see the
[fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md)).
No other 26.x build, PPQ, format, or era-only framing result substitutes
for this profile. Pending representatives `25.2.4.5242` and `26.1.1.5547`
remain unqualified and gain nothing here.

## New fixture slots Gui must supply and approve

Each row is a requested genuine-save slot, not a committed filename,
hash, or approved fixture. Every slot starts from a separate independent
F11 copy opened in the exact `26.2.2.5885` build and changes only its
registered contrast. Before saving or inspecting candidate bytes, Gui
records the exact channel rows, editable labels, generator identities
shown by the GUI, File state, tempo/PPQ, and expected per-item statuses
in a private receipt. Spellings, hashes, and byte counts are intentionally
left blank until the matching-build GUI records them; this document claims
no `26.2.2.5885` class spelling, label, or expectation.

| Slot | Matching-build GUI case | Registered expectation and gate |
| --- | --- | --- |
| `GEN-PRIMARY-CLASS-LABEL` | On an independent F11 copy, keep the original empty Sampler unchanged and add one stock built-in native generator channel; rename its editable label so the label differs from the generator identity the GUI shows. No notes, sample file, playlist content, effects, automation, external plugin, or playback. Record both channel labels, both generator identities, and File `(none)` for both before saving. | After exact approval and the later implementation gate: the unchanged Sampler reports inferred literal `Sampler`; the native channel reports `extracted` only for the GUI-registered class identity frozen for this candidate; the editable label stays in `channelNames` only. If the GUI identity differs from the registered recipe, stop and record the finding before amending this registration. |
| `GEN-MULTI-DEFAULT` | On a separate F11 copy, clone the empty built-in Sampler to three channels with no stored labels and no other content change. Record the three GUI channel rows and File `(none)` state before saving. | After the gate, three literal inferred `Sampler` values with no positional suffix; channel-label inference remains the separate `channelNames` rule and never supplies a generator name. |
| `GEN-CLIP-REFUSAL` | On a separate F11 copy, keep the Sampler and add exactly one GUI-visible clip channel of a non-Sampler kind (the automation-clip shape used by F23 at `26.1.0.5530`), with no other content change. Record the visible clip row and its label before saving. | The clip item stays `unsupported` with `GENERATOR_CLASS_UNVERIFIED` and the aggregate is `unsupported` with per-item states and no consolidated value list; an empty class record on a clip type never becomes a Sampler default. |
| `GEN-WRAPPER-REFUSAL` | On a separate F11 copy, add one wrapper-hosted channel only if the matching GUI exposes a stock-only case with no external plugin and no personal file. Record the wrapper row, displayed hosted identity, and label before saving. If no stock-only case exists, mark this slot blocked; do not substitute an external plugin or a personal project. | No hosted name is extracted for `26.2.2.5885` under this packet: a wrapper container class is not itself an instrument, and hosted names outside the preserved exact-`26.1.0.5530` path stay `unsupported` until their own genuine wrapper gate. This slot registers the refusal only. If the slot is blocked, only the wrapper-hosted assertion stays unqualified and hosted names remain `unsupported`; a blocked wrapper slot does not block implementation gated on the other three slots. |

No existing fixture fills any slot above. F14, F15, and F23 remain the
`26.1.0.5530` positive, duplicate-default, and clip-refusal controls for
that exact build only. F01, F04, F05, F06, and F22 remain other-build
controls. All four new slots must use one-contrast-at-a-time recipes; a
candidate that changes unregistered properties cannot serve as evidence
for the fields those changes confound. A blocked or unfilled slot leaves
its assertion unqualified. For `GEN-WRAPPER-REFUSAL`, a blocked slot means
only wrapper-hosted names stay `unsupported` and that assertion remains
unqualified; it does not block implementation gated on the other three
slots, because hosted-name refusal is the default behavior whether or
not a genuine wrapper fixture exists.

## Expansion beyond the first profile (separate later gates)

This packet qualifies nothing outside `26.2.2.5885`. The parent
[fixture plan](fixture-plan.md) already proposes, unchanged here:

- FL 2024 exact `24.1.0.4225` (`F49`) and FL 2025 exact `25.1.3.4922`
  (`F50`) positive native-generator slots from independent approved
  baseline copies in their matching installed builds;
- FL 20 (`F51`) and FL 21 (`F52`) owner-existing genuine saves under PP-2,
  with no old install and no new save generated. Image-Line skipped the
  FL 22 and FL 23 version numbers, so no FL 22/FL 23 slot exists; owner
  projects from that period are FL 21 saves and belong in the FL 21 row.

Each expansion needs its own preregistration amendment or packet, exact
Gui approval of bytes and expectations, and its own gate. No era framing,
neighboring build, oracle agreement, or constructed byte test inherits
qualification to another row, and no FL 20/FL 21 class value is preclaimed.

## GUI-first evidence and privacy sequence

1. Before saving or inspecting candidate bytes, freeze the private recipe
   and GUI expectation: slot, F11 source hash, exact build and executable
   hash, format, PPQ, tempo, channel rows, editable labels, generator
   identities, File state, the one registered contrast, and expected
   per-item statuses. Do not consult a parser or oracle while registering
   the expected values, and record no private path, account, or personal
   project name in any repository-bound note.
2. Open only an independent copy of the approved synthetic F11 fixture in
   the matching build. Save once through the GUI to a private candidate
   path, record the raw SHA-256, then reopen in the same build without
   saving or playback and confirm the frozen GUI facts and unchanged raw
   hash.
3. Sanitize only the exact-build registration data if present. First
   verify and record the payload/framing length in the `26.2.2.5885`
   candidate; do not assume the 16-byte payload and 2-byte framing measured
   for `26.1.0.5530`. Remove only the verified registration bytes, correct
   the FLdt length, and prove by direct-splice comparison that every
   retained event byte is unchanged. Do not patch generator, label, or
   other project-content bytes.
4. Reopen the sanitized candidate in the same build without saving or
   playback. Confirm the same registered facts and unchanged sanitized
   hash. If a candidate cannot reopen without a personal path or external
   private project data, it fails privacy eligibility.
5. Only after GUI facts, raw/sanitized hashes, and sanitation are frozen,
   inspect sanitized bytes read-only: complete event framing, channel
   declaration order, scoped event 201 class text versus event 203 label
   separation, type-0 empty class versus type-2 stored class, and text
   bounds. Keep byte observations separate from GUI facts.
6. PyFLP-community `2.3.0` and flpkit `0.9.0` may be used only as isolated
   test-time differential oracles. They corroborate frozen GUI facts,
   never define them, assign byte meanings, or revise an expectation.
   Any disagreement is recorded as a finding and leaves the case
   inconclusive.
7. Prepare one private `FIXTURE_APPROVAL.md` packet per exact candidate
   with final filename, size, raw and sanitized SHA-256, expectation-file
   hash, build/executable provenance, source and license, GUI receipt,
   sanitation inventory, oracle results, and bounded privacy findings.
   Ask Gui to approve that exact fixture and expectation in writing.
8. Keep raw saves, screenshots, receipts, and personal project material
   private and outside Git and compiler caches. No personal project is a
   fixture unless Gui explicitly approves a minimized/sanitized derivative
   in writing, and the raw source still stays private. Repository admission
   requires a separate focused fixture PR after exact approval, updating
   the manifest and hash-specific privacy allowlist together; a design or
   parser PR is never privacy approval.

The bounded privacy scan checks Latin-1 and both UTF-16LE alignments for
registration data, non-Public home paths, account identifiers, email,
embedded audio or images, personal project names, and unexpected nonempty
sample/note payloads. Record opaque plugin state as not exhaustively
decoded; a clean bounded scan is not permission to publish raw personal
data. No private path or personal name appears in this document or in any
repository-bound expectation.

## Fail-soft and unsupported boundary

Until the slot gates pass, no `26.2.2.5885` name is emitted. The later
implementation remains bound by the parent design:

- Unknown or future events are skipped only by checked length; framing
  errors fail typed. Unknown events never abort the walk and never become
  names.
- One malformed, missing, duplicate, or contradictory class/type record
  poisons only its item or field with a fixed reason; qualified sibling
  items and verified metadata remain readable. A refused scope emits no
  partial or consolidated name list.
- A missing class record is not an empty class record. Zero channels
  stays `unsupported` (`ZERO_CHANNEL_PROJECT_UNVERIFIED`); an absent or
  malformed record is never inferred and never extracted.
- Fixed reasons stay as in the parent design, including
  `GENERATOR_NAMES_UNVERIFIED_BUILD`, `GENERATOR_CLASS_UNVERIFIED`,
  `GENERATOR_NAME_ENCODING_UNVERIFIED`,
  `MULTIPLE_GENERATOR_EVENTS_UNVERIFIED`, and
  `GENERATOR_NAMES_NOT_ADVERTISED`. Pre-11.5 text is never decoded by
  guess, and unverified builds never inherit the qualified allowlist or
  default inference.
- Event 213 plugin state stays opaque and length-skipped outside the
  existing bounded wrapper metadata walk. Only the preserved exact-
  `26.1.0.5530` path may use that walk for a hosted name; raw plugin-state
  bytes are never decoded, logged, displayed, or synced as generator data.

## Acceptance gates

1. **Design review:** Gui reviews and explicitly approves this spec,
   including the `26.2.2.5885` profile choice, before merge. Review of the
   recipes is not approval of any fixture bytes and does not authorize
   parser, native validation, storage, or UI implementation.
2. **Exact fixture gate:** Gui supplies and approves
   `GEN-PRIMARY-CLASS-LABEL`, `GEN-MULTI-DEFAULT`, and `GEN-CLIP-REFUSAL`
   and their frozen expectations in separate packets; each supplied packet
   passes matching-build reopen/hash, sanitation, privacy, and provenance
   review. `GEN-WRAPPER-REFUSAL` is resolved in exactly one of two ways:
   either a supplied fixture packet passing the same checks, or a recorded
   blocked packet documenting the GUI limitation (no fixture bytes exist,
   so no hash/reopen/sanitation check applies). A blocked wrapper slot
   leaves only the wrapper-hosted assertion unqualified, with hosted names
   remaining `unsupported`; it does not prevent implementation gated on
   the other three slots. Existing corpus controls do not replace any
   supplied slot.
3. **Field gate for later implementation:** the positive candidate's
   GUI-registered identities match exactly; inferred `Sampler` keeps its
   method and confidence; labels never become generator names; the clip
   and wrapper refusals withhold only their registered scopes.
4. **Recognition and fail-soft gate:** exact build, header/channel
   agreement, unique channel declarations, event 201/type scoping,
   approved class list, encoding checks, and bounded sizes are required.
   Constructed rejection cases cover missing/duplicate/malformed records,
   empty class on clip/audio/unknown types, unknown classes, wrapper
   metadata mismatches, wrong builds/eras/PPQs, zero channels, pre-11.5
   text, and limit failures. Constructed cases prove defenses only; they
   never qualify a profile.
5. **Independent corroboration gate:** test-time differential oracles may
   corroborate frozen GUI facts but cannot define or revise them. Oracle
   agreement alone never creates qualification.
6. **Privacy and corpus gate:** no new fixture enters the public corpus
   until exact owner approval and a separate focused fixture PR updates
   the manifest and privacy allowlist at approved hashes. This
   preregistration changes no corpus, expectation file, privacy allowlist,
   parser, or application file.

## Scope and local validation

This is documentation only. It requests no FL Studio run, fixture
generation, local build, Cargo cache, or retained binary. Only
documentation lint, repository privacy scan, and `git diff --check` are
needed for this PR; normal updated-head CI still applies. No new writable
cache is created. Future fixture or implementation work must follow
`DEVELOPMENT.md`: keep evidence outside disposable caches, name one owner
for any writable cache, maintain the 30 GiB reserve on every volume, and
coordinate one exclusive heavyweight build/test window.

Sources: [slice-5 design](README.md), [existing-corpus and future fixture
plan](fixture-plan.md), [manifest](../../../fixtures/parser-corpus/manifest.md),
[ROADMAP.md Phase 3](../../../ROADMAP.md#phase-3-proposed-issues-and-prs),
and [DEVELOPMENT.md parser fixture rules](../../../DEVELOPMENT.md#parser-fixture-rules).

Gui review of this design document is still required before merge. This
document's approval does not approve any new fixture bytes; the
generator-name implementation gate opens separately, one exact
profile at a time.
