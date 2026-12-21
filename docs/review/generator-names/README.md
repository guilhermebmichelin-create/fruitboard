# PP-3 slice 5 design: generator names for other eras

Status: **Spec for review; no parser implementation and no new fixture
approval.** This is PP-3 slice 5 of the owner-ordered list set by the
2026-12-16 11:47 BRT voice call, recorded in
`docs/review/owner-decisions-20261216.md` PP-3 with the matching annotation
in `docs/review/owner-open-questions-20261215.md` PP-3 on `main`: 1.
automation targets/curves/placement, 2. MIDI summaries, 3. mixer
effects/routing/nested plugins, 4. richer arrangements/duration, 5.
generator names for other eras. One field-backed slice at a time with
preregistered genuine fixtures (RM-2). Planning source: `35ce6c05`.
Slices 1, 2, 3 and 4 are specced separately and are not edited here.
The companion [controlled fixture preregistration](generator-names-fixture-preregistration.md)
turns the new installed-build `26.2.2.5885` cases into four Gui-owned
exact-approval slots. It does not approve fixture bytes or authorize
implementation.
Related issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399).
Parent evidence: [field reliability](../flp-intelligence-readiness/field-reliability.md),
[gap ledger](../flp-intelligence-readiness/gap-ledger.md) (G3/G6),
[generator-name result](../../research/parser-generator-200-result.md),
[inferred default decision](../../research/parser-spike-138-inferred-default-result-20260928.md),
[multi-Sampler label result](../../research/parser-multisampler-267-result.md),
[FL 2025 three-Sampler result](../../research/parser-fl2025-multisampler-319-result.md),
[generic parser era report](../../research/generic-parser-era-report-399.md),
[project facts and plugin references](../../research/parser-project-facts-232.md),
[cross-build collection](../cross-build-399/README.md),
[channel display boundary](../library-channels-242/README.md),
[FLP parser boundary](../../../FLP_PARSER.md#adapter-shape),
[parser crate](../../../crates/flp-parser/README.md),
[era mapping](../../../crates/flp-parser/src/era.rs),
[corpus manifest](../../../fixtures/parser-corpus/manifest.md).

The owner decisions of 2026-12-16 apply here. PP-2 (voice calls 11:44 and
11:45 BRT) records that older FL versions matter to the owner's real
projects and approves era coverage investment within the existing
guardrails: do not guess pre-11.5 encoding and collect era representatives
before promoting their eras. Its nuance records that the owner's existing
FL20-23 files can serve as era fixtures; parser tests need only the FLP
file (parser plus test-time PyFLP oracle read it directly), so no old FL
Studio install is required. FL Studio would only be needed to generate a
new save in that version, which the owner will not install. PP-3 (11:47
BRT) makes generator names for other eras slice 5. Those decisions are
recorded in `docs/review/owner-decisions-20261216.md`, with matching
per-question annotations in
`docs/review/owner-open-questions-20261215.md` on `main`.

This PR adds the design and the fixture preregistration only. Parser
extraction, native validation, immutable storage and Library display are a
separate later step and are explicitly out of scope here. No FLP bytes are
added or changed by this PR. Readiness audit (2026-12-21): all four new
`26.2.2.5885` slots remain unfilled and the parser still qualifies generator
names only for exact `26.1.0.5530` (plus the separate FL 21 five-field
promotion); see the
[fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md).

## Owner outcome

After a new analysis, projects from the era families the owner still uses
could show the saved generator or instrument name for each channel without
confusing it with an editable channel label, a default Sampler label, a
mixer effect, or a plugin guess. Unknown, ambiguous or unqualified saved
data would stay explicitly unsupported or unavailable instead of being
marked extracted. The first step is to qualify the saved generator-class
records against preregistered genuine saves per era, then add parsing and
Library display separately.

## Scope

Slice 5 covers **saved per-channel generator/instrument names only**
(`channelGeneratorNames`) for the FL 20, FL 21, FL 2024, FL 2025 and FL 2026
saved-version families. It keeps the existing exact-build qualified profile
for 26.1.0.5530 unchanged, including the existing `Fruity Wrapper`
hosted-name extraction path described below, and defines the evidence
needed before any other era may report a generator name.

Covered aspects (saved name identity only):

- Which stored channel class text may be reported as a generator name for
  a qualified channel declaration in a qualified era profile.
- Which built-in Sampler default may be reported as an explicit inference
  for a qualified empty generator-class record, with named method and
  confidence, and never as extracted text.
- The boundary between generator names and adjacent channel labels:
  `channelNames` (editable labels, including its existing Sampler-label
  inference), mixer/effect records, pattern and playlist names, sample
  references and plugin references remain separate fields; wrapper-hosted
  names use only the existing exact-26.1.0.5530 path and stay gated
  separately everywhere else.
- Per-era fixture preregistration and exact qualification gates, including
  the explicit absence of FL 22 and FL 23 saves.

Out of scope for this slice, remaining `unsupported`/`unavailable`:

- Implementation, native validation changes, snapshot/storage changes,
  renderer details changes, new UI labels or a new wire field. Those follow
  in a separate reviewed implementation slice.
- New fixture bytes, owner PC searches, fixture approval or changes to the
  existing corpus. No proposed fixture below is created or approved here.
- New wrapper-hosted external plugin identities beyond the existing
  exact-26.1.0.5530 hosted-name path, installed-plugin inventory, alias
  merging, VST classification, loading plugins or their saved state (PP-4
  and [plugin references](../../research/parser-project-facts-232.md)).
  Raw event 213 plugin state stays opaque outside the existing bounded
  wrapper metadata walk.
- Mixer slots/effects/routing/sends/nesting, automation targets/curves/
  placement, MIDI summaries, richer arrangements/duration, pattern note
  decoding, sample resolution and rendered audio.
- Pre-11.5 text decoding. Older FL 1 through 11.4 eras stay undecoded and
  unsupported for text/generator fields; the single-byte code page is not
  guessed (PP-2). Unknown and future eras gain nothing from this design.
- Production activation, promotion flag changes, resource/performance
  qualification and Phase 3 acceptance.

One naming clarification is part of the preregistration boundary:
Image-Line skipped FL 22 and FL 23 version numbers (21 to 2024), so there
are no FL 22 or FL 23 saves to preregister. The owner's projects from that
period are FL 21 saves (including 21.2.x projects sometimes described by
those skipped numbers). This design has FL 20, FL 21, FL 2024, FL 2025 and
FL 2026 rows only; it does not invent FL 22 or FL 23 fixtures.

## Source structures

All statements below are bounded by the approved corpus and cited research;
nothing here is a general FLP specification.

### Envelope, era and fail-soft walker

- The envelope (`FLhd` 14-byte header plus `FLdt` event stream) is walked as
  a generic TLV stream with checked lengths. Unknown or future event IDs
  are skipped by their checked length; they never abort the walk. Framing
  errors (truncated stream, out-of-bounds lengths, channel-count
  disagreement) still fail typed.
- Era is detected from the event-199 saved-version string
  (`crates/flp-parser/src/era.rs`). Text is UTF-16LE from FL 11.5 on; event
  172 is the four-byte extended-ID escape from major/minor/patch tuple
  25.2.3 on, and classic dword framing before it. Era selects framing only;
  it never qualifies a field and never selects a generator-name allowlist.
- The implemented mapping places FL 20 in `FL20`, major 21 through 23 in
  `FL21_TO_23`, majors 24-25 in `FL2024_TO_2025`, and major 26 in `FL2026`.
  FL 2024 and FL 2025 share one implemented framing era but are separate
  rows in this slice because their representative fixtures and installed
  builds differ. FL 21 through 23 is one framing bucket, but only actual
  FL 21 saves exist for the owner's projects; no major 22 or 23 save is
  expected. FL 20 through FL 2026 all use the documented UTF-16LE text
  boundary, yet that documented boundary alone does not qualify any saved
  generator class or default.
- Unverified builds warn with `UNVERIFIED_SAVED_BUILD` or
  `UNKNOWN_SAVED_ERA` and parse partially. Raw parsing can emit unverified
  partial FL2026 layout values; default native validation discards an
  unverified build reply as `UnsupportedSavedVersion`, and the experimental
  opt-in remains unqualified and off by default. PP-1 keeps the experimental
  unverified-promotion flag off; promotion is an explicit versioned capability
  with a written per-era checklist. Native validation currently rejects or
  demotes unverified replies, and a raw inferred default on an unverified
  build is never persisted evidence. See the
  [fixture readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md).
- PyFLP-community (2.3.0) and flpkit (0.9.0) are **test-time differential
  oracles only**. They are never embedded, never a dependency, and never
  ground truth. GPL isolation (P0-C, RM-6) is unchanged. Matching-build GUI
  observation is the ground truth where the matching build is runnable.
  Under PP-2's nuance, existing FL 20/FL 21 owner files need no old install;
  their expectations must still come from owner-confirmed project facts and
  frozen independent reads, with oracle output as corroboration only.
- Plugin state (event 213, decimal 0xD5) stays opaque by design and is
  skipped by checked lengths, except for the existing bounded wrapper
  metadata walk that reads only checked name/vendor text subrecords for
  top-level plugin references. Raw event 213 bytes are never allocated or
  decoded as generator-name text. On exact saved build 26.1.0.5530, the
  current parser's existing wrapper path exposes a type-2 `Fruity Wrapper`
  channel's hosted name as `extracted` when one recognized wrapper record
  belongs to the same channel and the name is present in validated saved
  plugin references; slice 5 preserves that exact-build contract unchanged.
  Other builds, eras and wrapper fixtures stay unsupported until their own
  genuine wrapper fixture passes its gate.

### Qualified exact FL 2026 baseline (current parser)

The only approved generator-name profile today is exact build `26.1.0.5530`
in the FL 2026 era. Its observed structure is:

- Event 64 opens a channel context with a saved u16 ID; event 21 carries
  the channel type (`0` Sampler, `2` native generator, `4` audio clip, `5`
  automation clip in the observed layout). Event 201 is the stored
  generator class text (UTF-16LE with one trailing NUL); event 203 is the
  editable channel label text. These are independent fields.
- F14 `FIX-FL2026-3XOSC.flp` is the primary positive case. Its type-0
  channel stores an empty event 201 and no editable label; the parser
  reports the built-in default as **inferred** `Sampler` with method
  `sampler-generator-default-for-known-build` and `high` confidence. Its
  type-2 channel stores event 201 `3x Osc` and event 203 `Fixture Synth A`;
  the parser reports `3x Osc` as **extracted** generator text and keeps the
  editable label `Fixture Synth A` in `channelNames`. The aggregate is
  `inferred` with method `mixed-extracted-and-sampler-generator-default`
  and `medium` confidence, preserving each item's provenance.
- F15 `FIX-FL2026-MULTISAMPLER.flp` has three type-0 channels, each with an
  explicit empty event 201. All three generator names are inferred literal
  `Sampler`; no `Sampler 2` or `Sampler 3` suffix is invented. The three
  cloned channel labels are likewise inferred literal `Sampler` through the
  separate `channelNames` rule.
- F12's stored label `Fixture Sample A`, F16's stored labels
  `Fixture Notes One` / `Fixture Notes Two`, and F17's named empty pattern
  stay channel/pattern label text. Their empty event 201 records still
  produce inferred generator `Sampler`; labels never replace generator
  classes.
- FB5530-Plugin.flp has a second type-2 channel whose editable label and
  stored class are both literally `3x Osc`. The equal text is two
  independent saved fields, not permission to copy one into the other.
- F23 `FIX-FL2026-AUTOMATION.flp` has a type-5 automation clip with an
  empty event 201. It is never treated as a Sampler default: the clip item
  is `unsupported` with `GENERATOR_CLASS_UNVERIFIED`. F48
  `FIX-FL2026-AUTO-REMOVED.flp` removes both automation definitions and
  retains only the empty Sampler, which reports inferred `Sampler`.
- Current fixed reasons include `GENERATOR_NAMES_UNVERIFIED_BUILD` for
  other builds, `ZERO_CHANNEL_PROJECT_UNVERIFIED` for zero channels,
  `GENERATOR_CLASS_UNVERIFIED` for an unrecognized class or type,
  `GENERATOR_NAME_ENCODING_UNVERIFIED` for malformed class text,
  `MULTIPLE_GENERATOR_EVENTS_UNVERIFIED` for repeated class records, and
  `GENERATOR_NAMES_NOT_ADVERTISED` when the descriptor does not advertise
  the field. At the default native validation boundary an unverified
  `26.2.2.5885` reply is discarded wholesale as `UnsupportedSavedVersion`;
  raw partial values are not qualified for reporting or persistence.

What is **not** established by the current baseline:

- No approved genuine save in the corpus carries a non-Sampler native
  generator class in FL 2024 or FL 2025; only Sampler controls exist there.
- No approved genuine save in the corpus has FL 20 or FL 21 saved version.
  F02 and F03 remain owner-recorded `not covered` for their original
  allocation; owner-existing FL 20/FL 21 files are potential future era
  fixtures under PP-2, not committed fixtures.
- No approved genuine save exercises a `Fruity Wrapper` hosted generator.
  The existing exact-26.1.0.5530 wrapper path has constructed tests only (a
  type-2 `Fruity Wrapper` channel with one recognized event 213 wrapper
  record and a matching saved plugin reference); it is preserved unchanged
  but is not a genuine-fixture qualification and must not be counted as
  genuine-fixture evidence for expanding wrapper-hosted names to other
  eras or profiles.
- Event 201/event 21 type semantics, empty class meaning, class string
  spellings, wrapper behavior and channel labels in older eras are not
  established by era framing or by F14 in FL 2026. No class such as
  `3x Osc` is assumed present in FL 20/21/2024/2025 without a genuine save.
- Pending representatives `25.2.4.5242` (FL 2025 family) and `26.1.1.5547`
  (FL 2026 family) have no genuine save in the corpus. Constructed version
  strings prove walker warnings only, not generator-name compatibility. The
  installed `26.2.2.5885` build has its own four preregistered first-profile
  slots in the [companion preregistration](generator-names-fixture-preregistration.md);
  none is created or approved here.

## Qualification boundary: qualified versus unqualified names

A generator-name assertion is **qualified** only when all of the following
hold: a preregistered genuine fixture set in the manifest owns the exact
saved build and era profile; independent expectations were frozen before
byte inspection; the profile passed the field gate for the channel
declaration shape and class; exact owner approval covers the bytes and
expectations; and the implementation test matrix includes the positive and
refusal controls. Era framing, version-string mapping, parser agreement,
oracle agreement alone and constructed byte tests never create
qualification.

The existing exact-26.1.0.5530 `Fruity Wrapper` hosted-name path described
above is a preserved current-parser contract, not a newly qualified
expansion: it is limited to that exact build, has constructed tests only,
and does not qualify wrapper-hosted names for any other era or profile.

| Saved evidence | Role | Required treatment |
| --- | --- | --- |
| Nonempty event 201 class text on a qualified type-2 channel | Stored native generator class | `extracted` only for a class explicitly qualified in that exact profile; never copied from event 203, filename, mixer slot or plugin inventory |
| Empty event 201 on a qualified type-0 Sampler | Built-in Sampler default marker | `inferred` literal `Sampler` with method `sampler-generator-default-for-known-build` and explicit confidence; never `extracted` |
| Nonempty event 203 channel text | Editable channel label | Belongs to `channelNames` only; never a generator name, even when the strings match |
| Event 201 empty on type-4 audio clip, type-5 automation clip or other non-Sampler type | Clip/other class marker | Not Sampler inference; `unsupported` with a fixed reason |
| Event 201 `Fruity Wrapper` plus event 213 wrapper metadata | Wrapper container and hosted-name candidate | Preserved exact-26.1.0.5530 parser contract: a type-2 wrapper with one recognized wrapper record and a hosted name matching validated saved plugin references yields `extracted` (constructed tests only; no genuine wrapper fixture yet). Every other build/era and future wrapper fixture stays not qualified until its own genuine wrapper fixture passes its gate; `pluginReferences` stays separate |
| Missing event 201, missing channel type, duplicate/contradictory types or classes, malformed UTF-16 | Unqualified/absent shape | `unsupported` or `unavailable` with fixed reason; never inferred and never extracted |
| Pre-11.5 text, unknown era or unverified build | Unverified text/profile | Not decoded by guess; `unsupported`/`unavailable`; never extracted or inferred as a stored fact |
| Pattern, mixer, automation, sample, plugin or file names | Other field scopes | Never a generator-name source |

### What counts as generator-name data

- A stored native generator class string in event 201 for a qualified
  channel type in a qualified exact profile, limited to the classes listed
  in that profile's preregistered manifest evidence.
- A qualified built-in Sampler default inference derived only from a
  verified type-0 channel with an explicitly stored empty event 201 in a
  qualified exact profile, reported as `inferred` with its method and
  confidence.
- For exact 26.1.0.5530 only, the preserved existing wrapper-hosted path:
  a type-2 `Fruity Wrapper` channel with one recognized event 213 wrapper
  record whose checked hosted name matches validated saved plugin
  references. This is current-parser behavior with constructed tests only,
  not a new slice-5 qualification and not evidence for other eras.

### What is NOT generator-name data

- Editable labels, pattern names, playlist clip labels, mixer insert
  names, effect names, sample paths, filenames, comments, project metadata
  or installed plugin inventory.
- Raw plugin wrapper metadata or event 213 bytes other than the checked
  hosted-name subrecord used by the preserved exact-26.1.0.5530 path.
- A default name inferred merely from a channel position, a saved numeric
  ID, a GUI label, an absent record, zero channels, an automation clip,
  an audio clip, an empty mixer slot or a generic "Sampler" string found
  elsewhere.
- An arbitrary native class string, an external VST hosted name outside the
  preserved exact-26.1.0.5530 path, the `Fruity Wrapper` class name itself
  or pre-11.5 text that is not in a qualified profile's evidence.
  Constructed examples are not genuine class qualification.
- Any inferred or calculated value presented as `extracted`.

## Per-era coverage and permitted reporting

Only framing inherits per era, and only after a genuine save verifies the
relevant structure; field support stays per-field with its own per-era
checklist (PP-1). No era gains generator-name support from this design PR.

| Era / saved-version family | Implemented era | Existing approved corpus evidence | Current parser contract | What may be reported after this slice's gate |
| --- | --- | --- | --- | --- |
| FL 20 (major 20) | `FL20` | No committed genuine save; F02 historical `not covered`; owner has genuine FL 20 files (PP-2) | Generator names `unsupported`; no name decoded from empty class or label | No name is preclaimed here. After owner-approved existing-save fixture(s) pass the FL 20 gate, only observed/qualified stored native class text as `extracted` and a qualified default `Sampler` as `inferred`; other names stay `unsupported` |
| FL 21 (major 21; projects sometimes called FL 22/FL 23 are FL 21 saves) | `FL21_TO_23` (no major 22 or 23 saves exist) | No committed genuine save; F03 historical `not covered`; owner has genuine FL 21 files (PP-2) | Generator names `unsupported`; no name decoded from empty class or label | No name is preclaimed here. After owner-approved existing-save fixture(s) pass the FL 21 gate, only observed/qualified stored native class text as `extracted` and a qualified default `Sampler` as `inferred`; no FL 22/23 fixture row |
| FL 2024 (major 24; corpus build 24.1.0.4225) | `FL2024_TO_2025` | F01, F04, F05: one built-in Sampler with stored label `Sampler` and empty event 201; F07-F10 derived robustness controls | Generator names `unsupported` (`GENERATOR_NAMES_UNVERIFIED_BUILD`); channel labels remain their separate field | Proposed F49 positive fixture required. After approval/gate: inferred `Sampler` from verified type-0 empty class; extracted observed native class `3x Osc` only if F49 confirms it; all other classes unsupported |
| FL 2025 (major 25; corpus build 25.1.3.4922; pending 25.2.4.5242) | `FL2024_TO_2025` | F06, F22 (three cloned empty classes), FB4922-B/N/S/T: Sampler-only controls; stored labels in FB files; F22 labels inferred; no native generator class | Generator names `unsupported` (`GENERATOR_NAMES_UNVERIFIED_BUILD`); channel label inference is separate | Proposed F50 positive fixture required. After approval/gate: inferred `Sampler` from verified type-0 empty class; extracted observed native class `3x Osc` only if F50 confirms it; pending 25.2.4.5242 remains unsupported with its own future gate |
| FL 2026 (major 26; qualified corpus build 26.1.0.5530; installed first-profile target `26.2.2.5885`; pending 26.1.1.5547) | `FL2026` | F14 primary positive (Sampler inferred plus `3x Osc` extracted, label separate); F11/F12/F13/F15/F16/F17/F48 Sampler inferred controls; F23 clip refusal; FB5530-Plugin second channel `3x Osc`; other approved FL 2026 rows | Exact 26.1.0.5530 current contract unchanged: `Sampler` inferred default, observed `3x Osc` extracted, plus the existing type-2 `Fruity Wrapper` hosted-name path (one recognized event 213 wrapper record validated against saved plugin references; constructed tests only); all other classes/types unsupported | Exact 26.1.0.5530 remains unchanged, including the existing wrapper-hosted path. Installed `26.2.2.5885` needs its four preregistered `GEN-*` slots to pass before its own gate; other FL 2026-era builds including 26.1.1.5547 stay unqualified at the default native boundary (raw partial values are unverified); no inferred default on unverified builds |
| FL 1-11.4 and UNKNOWN | earlier/unknown eras | None; pre-11.5 encoding undecided | Not decoded by guess; text/generator fields unavailable or unsupported | No pre-11.5 guessing; remains unsupported outside named eras |

No existing or proposed era may report unqualified class strings as
extracted. For example, a FL 20/FL 21 owner project containing an
unapproved third-party class, a FL 2024/FL 2025 class other than the
observed and approved one, or a wrapper-hosted name outside the preserved
exact-26.1.0.5530 path stays `unsupported` even after the same file's
Sampler default is inferred. The current qualified FL 2026 class list is
`3x Osc` plus the literal Sampler default, with the existing exact-build
wrapper-hosted path preserved separately; unknown classes are not promoted
by this design.

## Extraction rules (for the later implementation, not this PR)

1. Require the qualified profile before any generator-name value: exact
   saved build and era listed in the manifest's qualified profile, header
   format/PPQ profile, complete channel section with header count
   agreement, unique saved channel declarations, and only channel types
   observed in that profile's evidence. Unverified builds/eras return
   `unsupported` with fixed reasons such as
   `GENERATOR_NAMES_UNVERIFIED_BUILD`; basic metadata stays readable.
2. Keep provenance separate. For every profile other than the preserved
   exact-26.1.0.5530 contract, read stored class text only from event 201
   in the same channel context. Never derive a generator name from event
   203, channel labels, `channelNames` inference, sample paths,
   pattern/mixer names, plugin references, filenames or saved ID values.
   The exact-26.1.0.5530 contract is unchanged: a wrapper container class
   (`Fruity Wrapper`) is not itself an instrument, and its hosted name is
   exposed only through the existing bounded event 213 wrapper metadata
   path validated against saved plugin references. All other builds, eras
   and future wrapper fixtures keep hosted names unsupported until a
   separate genuine wrapper fixture passes its own gate.
3. Apply the status rules strictly:
   - `extracted` only for stored class text in the profile's approved
     class evidence, or the preserved exact-26.1.0.5530 wrapper-hosted
     path, with no label substitution.
   - `inferred` only for the literal built-in `Sampler` default on a
     verified type-0 channel with an explicit empty event 201 in a
     qualified profile, using `sampler-generator-default-for-known-build`
     and `high` item confidence (aggregate mixed method/confidence where
     an item is extracted).
   - Mixed extracted/inferred lists retain both item states and use
     `mixed-extracted-and-sampler-generator-default` with `medium`
     confidence; never label an aggregate `extracted` if any item is
     `inferred` or unsupported.
   - Never append positional suffixes such as `Sampler 2`; cloned empty
     Samplers keep the literal default.
4. Fail soft and scope poison to one field/item. Unknown events are skipped
   by checked length; one malformed, missing, duplicate or contradictory
   generator/type record poisons only its item/field with a fixed reason
   while independent metadata and qualified sibling items remain readable.
   If any item is unsupported, the aggregate is `unsupported` with per-item
   states and no consolidated `value` claim. No partial numeric/name
   summary is emitted for a refused scope.
5. Absence and zero are never inferred data. A missing class record is not
   an empty class record. Zero channels stays unsupported
   (`ZERO_CHANNEL_PROJECT_UNVERIFIED`); an empty event 201 on a type-4/5
   or unknown channel type never becomes `Sampler`; absent/malformed data
   never becomes `extracted` and never produces a guessed default. Text
   bounds follow the existing 4095 UTF-16 unit / 8192 byte limit and
   response ceilings; class counts and lists are bounded.
6. Keep event 213 opaque and length-skipped outside the existing bounded
   wrapper metadata walk for `pluginReferences`. On exact 26.1.0.5530 that
   walk's checked hosted name also feeds the preserved type-2 `Fruity
   Wrapper` generator-name path; no other profile promotes wrapper
   metadata into qualified generator names in this slice. No raw plugin
   state bytes are decoded, logged, displayed or synced.
7. Pre-11.5 and unknown-era text is never decoded by guess
   (`GENERATOR_NAME_ENCODING_UNVERIFIED` / `TEXT_ENCODING_UNVERIFIED`).
   Unverified FL 2026-era or other-era builds do not inherit the
   qualified build's allowlist or default inference; promotion requires
   an explicit versioned capability/checklist and fixture gate, not an
   environment flag.
8. Preserve compatibility and privacy: existing qualified FL 2026 outputs
   (including the exact-26.1.0.5530 wrapper-hosted path) and immutable
   older snapshots are unchanged; new profile rules use an adapter-version
   bump under protocol 1/schema 2 when implemented. Names
   remain inert local text and carry no file, plugin, process or sync
   authority.

## Expected output shape (existing contract, not newly implemented)

No new wire field is proposed. The existing `channelGeneratorNames` shape
continues; the current qualified FL 2026 F14 result is:

```json
{
  "status": "inferred",
  "value": ["Sampler", "3x Osc"],
  "method": "mixed-extracted-and-sampler-generator-default",
  "confidence": "medium",
  "items": [
    {
      "channelIndex": 0,
      "name": {
        "status": "inferred",
        "value": "Sampler",
        "method": "sampler-generator-default-for-known-build",
        "confidence": "high"
      }
    },
    {
      "channelIndex": 1,
      "name": { "status": "extracted", "value": "3x Osc" }
    }
  ]
}
```

The preserved exact-26.1.0.5530 wrapper path is unchanged: a type-2
`Fruity Wrapper` channel with one recognized event 213 wrapper record and
a hosted name matching validated saved plugin references appears as an
`extracted` item (aggregate `extracted` when no item is inferred), while a
wrapper class with missing, malformed or duplicate metadata stays
`unsupported` with `GENERATOR_CLASS_UNVERIFIED`. No new wire field is
proposed.

Unqualified profiles must not emit names as extracted. For FL 2024,
FL 2025, pending builds and unverified eras the current shape remains:

```json
{
  "status": "unsupported",
  "reason": "GENERATOR_NAMES_UNVERIFIED_BUILD"
}
```

Within a qualified profile, an unqualified item (for example the type-5
automation clip in F23, or an unapproved native class) yields an aggregate
`unsupported` with `GENERATOR_CLASS_UNVERIFIED` and per-item states, not a
consolidated name list. A profile with zero channels yields
`unsupported` / `ZERO_CHANNEL_PROJECT_UNVERIFIED`. `channelIndex` is dense
parser order within that save, not FL Studio's saved ID and not a
persistent cross-edit identity.

Future FL 20/FL 21/FL 2024/FL 2025 outputs, once their gates pass, must use
the same per-item statuses, methods and fixed reasons; this PR does not
authorize any value for those eras before their fixtures are approved.

## Acceptance criteria

1. Fixture gate in `fixture-plan.md` is satisfied per era: existing
   approved controls are preregistered for their roles; FL 2024 and FL 2025
   require their proposed positive native-generator save; FL 20 and FL 21
   require owner-approved existing genuine saves under PP-2; expectations
   were recorded before byte inspection; matching-build reopen is recorded
   where a matching installed build exists; FL 20/FL 21 record their
   no-old-install provenance honestly; sanitation and privacy review are
   complete; exact owner approval covers bytes and expectations. This
   design PR adds no FLP and approves no fixture.
2. Independent oracle differential: PyFLP-community and flpkit, run as
   test-time oracles only, corroborate the qualified GUI/owner facts on the
   gate fixtures. Disagreement is a finding, never authority to revise
   registered expectations; oracle agreement never creates qualification.
3. Strict recognition review: the candidate rule is evaluated for exact
   profile/build/era, header/channel agreement, unique channel
   declarations, event 201/type-0/type-2 scoping, approved class list,
   label separation, the preserved exact-build wrapper path, wrapper
   refusal outside that path, encoding checks and bounded sizes.
   Constructed rejection cases cover missing/duplicate/malformed class
   records, contradictory labels, empty class on clip/audio/unknown types,
   unknown classes, wrapper metadata mismatches (including the preserved
   exact-build path), wrong builds/eras/PPQs, zero channels, pre-11.5 text
   and limit failures.
4. No-guess contract: unqualified or unobserved names never become
   `extracted`; default Sampler is always `inferred` with method and
   confidence; labels never become generator names; wrapper hosted names
   outside the preserved exact-26.1.0.5530 path stay unsupported until
   their own genuine fixture; older snapshots are never rewritten; pre-11.5
   text is never guessed; opaque state never enters logs, display or sync
   payloads.
5. Docs-only checks for this PR (no local build or cache needed):
   repository privacy, Markdown lint, script syntax/lint, Node tests and
   normal updated-head CI. Implementation, storage/display, installed and
   performance qualification belong to later slices with their own
   single-owner cache, 30 GiB reserve, exclusive heavyweight windows and
   evidence handoff.

## What counts as a genuine fixture for this slice

- **Installed matching builds (FL 2024 `24.1.0.4225`, FL 2025
  `25.1.3.4922`, FL 2026 `26.1.0.5530`)**: a purpose-built synthetic
  project saved through the matching installed FL Studio GUI from an
  independent approved baseline copy, at a preregistered tempo/PPQ, with
  only empty built-in Samplers plus the studied stock native generator
  and an editable label distinct from its stored class. No personal
  project, imported audio/sample, external plugin, notes, recording,
  playback, artwork, comment or Playlist content beyond the registered
  facts.
- **FL 20 and FL 21 under PP-2**: genuine saves already created by the
  owner in those versions may serve as era fixtures. No old FL Studio
  install is required or implied, and no new save is generated in those
  versions. The owner or the separate inventory thread supplies candidate
  files; this PR does not search the PC. Any minimized or sanitized
  derivative needs explicit owner approval of the exact derivative bytes
  and edits, with privacy review. Only owner-confirmed saved facts and
  frozen independent test-time oracle readings may ground expectations;
  a matching-build GUI reopen is not claimed when no matching build is
  installed. If an owner file cannot supply a distinct stored native
  class and label, or independent facts cannot be established, that
  profile stays pending and generator names remain unsupported.
- **FL 2026 current profile**: existing approved F14 plus the other
  approved FL 2026 controls already satisfy the positive, default,
  duplicate-label, label-separation and clip-refusal roles for exact
  26.1.0.5530. No new FLP is needed for that exact profile. Pending
  `26.1.1.5547` (and `25.2.4.5242` for FL 2025) needs a separate future
  representative fixture; no hash or filename is invented here.
- Preregistration before creation or byte inspection must record the
  intended build/executable provenance, baseline copy and hash, exact GUI
  gestures, expected channel labels, expected generator identities, empty
  versus explicit class separation, expected wrapper refusal outside the
  preserved exact-build path and clip refusal if included, and expected
  saved-version family. Parser output or oracle
  output never sets expectations.
- Reopened matching-build files must retain all registered facts and
  unchanged hashes without saving or playback. Sanitation removes only
  narrowly identified registration/project-data records plus framing,
  preserves every retained event byte by direct-splice comparison and
  corrects `FLdt` length. Bounded Latin-1 and both UTF-16LE alignments
  scan for no registration, non-Public home path, known account, email,
  embedded audio/image signatures or private text; opaque state is noted
  as not exhaustively decoded.
- Exact owner approval of bytes plus expectations (filenames, sizes,
  SHA-256, provenance/license, sanitation inventory and privacy scope) in
  a reviewable packet is required before any corpus addition. Raw saves,
  personal project material, screenshots and detailed receipts stay
  outside Git. See `DEVELOPMENT.md` (parser-fixture-rules),
  `field-reliability.md` and `gap-ledger.md`.

## Preregistered candidates and still-needed era fixtures

The existing corpus supplies the following unchanged controls, with exact
bytes and hashes owned by the [fixture gate](fixture-plan.md) and
[manifest](../../../fixtures/parser-corpus/manifest.md):

- FL 2024: F01, F04, F05 are genuine Sampler saves at 24.1.0.4225 with
  stored labels and empty class records; F07-F10 are derived robustness
  controls. None carries a non-Sampler native generator, so none alone
  qualifies FL 2024 generator extraction.
- FL 2025: F06 and F22 (three cloned empty classes) are genuine Sampler
  saves at 25.1.3.4922 with inferred labels; FB4922-B/N/S/T carry stored
  labels and sample references. None carries a non-Sampler native
  generator, so none alone qualifies FL 2025 generator extraction.
- FL 2026: F11-F17, F23, F48 and FB5530-B/N/S/T/Notes/Plugin/Mixer carry
  the qualified exact-build controls. F14 is the primary positive;
  FB5530-Plugin corroborates a second `3x Osc` channel. F23's automation
  clip refuses the Sampler default; F48's remaining Sampler infers it.
- Frozen expectation files (unchanged): `pattern-note-expectations.json`
  carries F16/F17 generator lists; `fl2025-multisampler-expectations.json`
  records F22 empty classes and the current 2025 unsupported generator
  contract; `fl2026-automation-expectations.json` records F23 generator
  refusal; `cross-build-399-expectations.json` records five-field GUI
  observations only (no generator assertions).

Still needed, proposed in `fixture-plan.md` as uncommitted future slots
(recheck allocation before use; no file or hash exists):

- Four first-profile `26.2.2.5885` slots (`GEN-PRIMARY-CLASS-LABEL`,
  `GEN-MULTI-DEFAULT`, `GEN-CLIP-REFUSAL`, `GEN-WRAPPER-REFUSAL`) in the
  [controlled fixture preregistration](generator-names-fixture-preregistration.md),
  all from independent F11 copies in the installed GUI; none is created or
  approved here.
- FL 2024 positive native-generator genuine save in exact build
  24.1.0.4225 (proposed F49), from an independent approved F01 copy in
  the matching installed GUI, plus existing Sampler controls.
- FL 2025 positive native-generator genuine save in exact build
  25.1.3.4922 (proposed F50), from an independent approved F06 copy in
  the matching installed GUI, plus existing Sampler controls.
- FL 20 owner-approved existing genuine save derivative (proposed F51)
  and FL 21 owner-approved existing genuine save derivative (proposed
  F52), under PP-2 without installing old FL Studio. No FL 22/FL 23 slot
  exists because those saves do not exist; projects from that period are
  FL 21 saves.

No hash, byte count, filename or expectation for these proposed fixtures
is claimed as existing by this PR, and no fixture approval is granted.
Any future fixture needs its own preregistered recipe, independent frozen
expectations, sanitation/digest review and exact owner approval under the
fixture rules before a focused corpus PR can add it. All existing fixture
hashes remain unchanged and are rechecked read-only before and after any
future parser run. Tests must never enumerate the owner's real project
roots.

## Privacy-approval step for this field

Per `DEVELOPMENT.md` parser-fixture-rules and `gap-ledger.md`, this design
is not privacy approval. Any new fixture needs its own exact-byte approval
packet (`FIXTURE_APPROVAL.md` with filenames, sizes, SHA-256, expectation
file hash, provenance and license, sanitation inventory and bounded
privacy review), explicit owner approval of those exact bytes, and only
then a focused corpus PR that force-adds the named FLPs, updates the
manifest and privacy allowlist, and passes privacy review with unchanged
existing hashes. Generator fixtures additionally record the exact
channel labels, stored class texts, empty class records and expected
per-item statuses in the approval packet. FL 20/FL 21 owner files are
never CI fixtures merely because they exist; only an explicitly approved
minimized/sanitized derivative (or exact approved file) may enter.
Personal production projects are never CI fixtures unless the owner
explicitly approves a minimized or sanitized derivative in writing.
