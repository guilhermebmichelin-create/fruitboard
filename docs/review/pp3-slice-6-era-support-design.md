# PP-3 slice 6 design: era-profile promotion contract, checklist and fixture preregistration

Status: **Design and fixture preregistration for owner review; no parser
implementation, no new fixture approval, no era promotion, no
experimental-flag change, no sample-resolution grant, and no Phase 3
acceptance.** Date: 2026-12-16. Source decisions: owner decisions recorded
2026-12-16 in [owner-decisions-20261216](owner-decisions-20261216.md)
(RM-2, PP-1, PP-2, PP-5 and PP-6) and the merged
[slice-6 scope proposal](pp3-slice-6-scope-proposal.md) (#556, merged
2026-12-16 at `3e74e5ed`), including owner decisions D1-D7 accepted
2026-12-16 20:28 BRT. This design also addresses Dots audit comment
7787912337 on PR #556 (see
[Dots audit 7787912337](#6-dots-audit-7787912337-on-pr-556-provenance-vs-bpmchannel-count)).
Related PP-3 specs:
[slice 1 automation](automation-targets-curves-placement/README.md),
[slice 2 MIDI](midi-summaries/README.md),
[slice 3 mixer](mixer-effects-routing-nested-plugins/README.md),
[slice 4 arrangements/duration](richer-arrangements-duration/README.md) and
[slice 5 generator names](generator-names/README.md). This PR adds one new
design document only; existing documents, fixtures, parser/validation/storage
code, tests, CI, manifest and approved FLP bytes are unchanged.

## Recommendation and scope

Slice 6 is **era support only** (D1, D6). This design defines the three
deliverables requested by the merged scope proposal and records the two D3/D4
inputs required by the owner decision:

1. the versioned **era-profile promotion contract** (section 1);
2. the written **per-era checklist** (section 2);
3. the **preregistered genuine era-representative fixture requirements**
   under PP-1/PP-2 (section 3);
4. the **D3 GUI-expectation equivalence question**, explicitly left OPEN for
   the owner (section 4);
5. the **owner collection check** for the pending representatives
   `25.2.4.5242` and `26.1.1.5547` (section 5);
6. the **Dots audit correction** to the `extracted` provenance rule
   (section 6).

This design promotes no era profile, no field, no build and no fixture. The
first promotion set remains an owner decision after fixture gates pass (D5).
No sample-resolution expansion is granted (D6); ADR-007 and ADR-008 and the
ephemeral, non-authoritative reports remain unchanged; FL Studio resolver
semantics are never claimed. No production activation, release distribution
or Phase 3 acceptance is implied.

## 1. Versioned era-profile promotion contract

### 1.1 Contract identity and terms

The contract version is **`era-profile-promotion-v1`** (referred to below as
version 1 of the era-profile promotion contract). Any semantic change to
promotion, profile versioning, field status/provenance rules, warning rules,
snapshot compatibility or the checklist requires a new contract version and
its own design review. Changing one profile does not silently change the
contract version.

| Term | Meaning in this contract |
| --- | --- |
| Saved-version family | The major saved-version family described by a promotion row: FL 20, FL 21, FL 2024, FL 2025 or FL 2026. FL 22 and FL 23 version numbers were skipped by Image-Line; there are no FL 22 or FL 23 saves or fixture slots, and projects colloquially called FL 22/FL 23 are FL 21 saves. |
| Framing era | The implemented mapping returned as `savedEra` by [era.rs](../../crates/flp-parser/src/era.rs): `FL20`, `FL21_TO_23`, `FL2024_TO_2025`, `FL2026`, `FL11_5_TO_19`, earlier eras or `UNKNOWN`. Era framing selects which framing rules are used; it never qualifies a field value. |
| Era profile (promotion row) | An explicit, versioned promotion unit keyed by a stable profile id (`FL20`, `FL21`, `FL2024`, `FL2025`, `FL2026`). Its immutable version pins the exact saved-version family, framing era, representative build(s), approved fixture/expectation hashes, framing basis, field-by-field status rules, limits and owner approval record. |
| Profile version | A monotonic revision of one era profile. Every promotion, field addition, field removal, reason change, fixture replacement or suspension creates a new profile version with its own review and owner approval. An existing profile version is never edited in place. |
| Representative build | An exact four-part saved-version string (for example `24.1.0.4225` or `21.2.3.4004`) listed in the profile version's approved evidence. Only listed exact builds are admitted by that profile version. |

A promoted era profile version admits **only the exact builds listed in its
frozen evidence matrix**. Every listed build has its own approved genuine
fixture(s), frozen expectations and field evidence. No build inherits field
support from an era, from another row sharing the same framing era, or from a
neighboring passing build. FL 2024 and FL 2025 share framing era
`FL2024_TO_2025` but remain separate promotion rows with separate builds and
evidence.

### 1.2 What promotion covers and what it never covers

Promotion adds no new field. It qualifies which already-delivered field
behaviors are accepted, stored and displayed by default for a promoted era
profile version, instead of remaining behind the experimental unverified-build
path or being refused.

| Field group | Fields | Slice-6 contract boundary |
| --- | --- | --- |
| Framing-independent baseline fields | `savedVersion`, `baseTempoBpm`, `channelCount` | Candidate for promotion only after the profile's own fixture and field gates pass. Existing exact-build verified outputs and immutable snapshots remain unchanged. |
| Already-delivered stored text fields | Stored `channelNames` text and raw saved `sampleReferences` text | Candidate for promotion only after the profile's own fixture and field gates pass. A `channelNames` Sampler-label inference stays a separate `inferred` value; raw sample-reference text is never sample resolution or availability. |
| Layout-qualified fields | Pattern counts/names, saved notes/note sequences, playlist spans, mixer inserts, automation counts | Stay limited to their currently qualified exact-build layouts and their own slice gates. Unqualified layout fields stay `unsupported`; era framing never qualifies them. |
| Slice-5 generator names | `channelGeneratorNames` for other eras | Governed by [slice 5's per-era gate](generator-names/README.md), not promoted or duplicated by slice 6. |
| Sample resolution | Placeholder/environment mapping, external-folder grants, cloud/Drive lookup, search fallback, complete dependency availability, report persistence | Out of scope and not granted (D6, PP-5). ADR-007 and ADR-008 behavior remains ephemeral, non-authoritative and unchanged. |

Other explicit exclusions remain: no pre-11.5 text decoding by guess; FL 1
through 11.4 text stays `TEXT_ENCODING_UNVERIFIED`; FL 11.5 through 19 is not
promoted here; event 213 plugin state stays opaque; PyFLP/pyflp-community and
flpkit remain test-time oracles only under RM-6; no new filesystem, network,
plugin-loading or audio authority is added.

### 1.3 Promotion lifecycle and replacement of the experimental flag

An era profile moves through these states. Only an explicit separate
implementation PR can cause the transition to `promoted`; a design or
fixture PR never promotes by itself.

1. **Unpromoted (current default).** Only the approved exact builds keep their
   existing verified behavior. Other builds fail soft with typed warnings and
   per-field `unavailable`/`unsupported` states. The experimental
   `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS=1` opt-in remains off by default
   and is not a promotion mechanism.
2. **Preregistered.** The profile has written requirements and recipes; no
   fixture bytes, hashes or expectations are approved.
3. **Fixture-approved.** Exact owner-approved bytes and frozen expectations
   enter the corpus, manifest and privacy allowlist in a focused corpus PR.
   Fixture approval alone promotes no profile or field.
4. **Promoted.** After every required fixture and field gate for that profile
   version passes, a separate reviewed implementation registers the versioned
   profile and its exact builds. Qualified fields become default stored and
   displayed results. The experimental blanket-partial path is replaced for
   that promoted profile/field scope, so there are never two competing
   promotion paths with different rules.
5. **Suspended or superseded.** A reviewed contract/code change may suspend a
   profile version or publish a successor version. New analyses follow the
   new state; existing immutable snapshots remain readable and unchanged.

Promotion must be represented by an explicit, versioned capability (contract
version plus promoted profile ids/versions and their exact builds) at the
parser/native boundary, not by an environment variable. The implementation
shape and any adapter/schema version bump are reviewed in the implementation
PR; no wire field, schema or storage change is made by this design PR.
`FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS` is never consulted to decide
promotion, cannot widen a promoted profile, cannot promote an unpromoted
profile or build, and stays off until the applicable gate passes. When a
profile is promoted, its qualified fields are accepted by default through the
versioned capability, and the experimental path no longer governs that
promoted scope.

No production activation, release distribution or Phase 3 acceptance follows
from a promotion or from this contract. Each implementation keeps its own
review, validation, storage/display and evidence handoff.

### 1.4 Status, provenance, confidence, warnings and snapshots (PP-6)

The shared status/provenance/confidence contract applies wherever a value is
shown. Manual data stays visually distinct from extracted data, and no
extracted seal is placed on an inference. This design does not invent new
display wording; the PP-6 wording and display treatment approved in D5 apply.

The **Dots audit correction** (comment 7787912337 on PR #556) is part of the
contract: `extracted` is not limited to text. `extracted` applies to **stored
and qualified values**, numeric as well as text, read from a recognized stored
record or header field and validated for the exact qualified profile. The
UTF-16LE/text-decoding qualification applies only to text fields; it never
excludes a numeric value from `extracted`.

| Status or term | Contract definition | Allowed sources and examples | Prohibited |
| --- | --- | --- | --- |
| `extracted` | A stored and qualified value read from a recognized stored record or header field of a genuine save in the exact qualified profile. Applies to numeric and text values whose evidence is approved. | `savedVersion` from the stored version record; `baseTempoBpm` from a recognized stored base-tempo record; `channelCount` read from the header and validated against the complete channel section; stored `channelNames` and raw sample-reference text when stored text and encoding are qualified. | Estimated, calculated, defaulted, guessed or inferred values; values from an unlisted build or unqualified field; label substitution; absent records. |
| `inferred` | A default, calculated or estimated value with explicit method and confidence. Never sealed as `extracted`. | Existing Sampler-label default inference; duration/bar estimates with named method and confidence. | Displaying an inference as extracted; omitting method or confidence; inventing a default on an unverified build. |
| `unavailable` | Recognized absence of a stored value, with a fixed reason. Never becomes zero or an empty invention. | Missing optional record or absent payload in a qualified layout. | Turning absence into `0`, `""`, a default or a guessed value. |
| `unsupported` | Unqualified build, era, field, layout, value shape or encoding, with a fixed reason. | Unqualified layout fields; unverified builds; pre-11.5 text (`TEXT_ENCODING_UNVERIFIED`); unknown eras. | Guessing, partial numeric summary for a refused scope, or presenting unsupported data as extracted. |
| `failed` | Typed parser failure, refusal or resource limit. | Truncated, malformed, contradictory or over-limit input refused fail-soft or as a typed failure. | Inventing a partial value for the failed scope. |

Encoding and field rules:

- UTF-16LE/text decoding requirements apply only to text fields. Numeric
  fields such as `baseTempoBpm` and the validated header `channelCount` do not
  acquire a text-encoding precondition.
- Pre-11.5 text is never decoded by guess; it stays `TEXT_ENCODING_UNVERIFIED`
  with no guessed code page.
- Missing, duplicate, contradictory or malformed records poison only their
  field/item with a fixed reason while independent qualified fields remain
  readable; absent data is never zero and never extracted.
- Promoted profile results use these normal per-field states for qualified
  fields. They do not carry an experimental blanket partial/unverified badge
  for qualified fields and never claim verified status for anything outside
  the profile version's approved evidence.
- Unpromoted known-era builds keep fail-soft warnings (`UNVERIFIED_SAVED_BUILD`)
  and typed per-field states; unknown or future eras keep warning-only
  behavior (`UNKNOWN_SAVED_ERA`) and unsupported layout fields with no
  guessing. A promoted exact build does not keep a blanket
  `UNVERIFIED_SAVED_BUILD` warning over its qualified fields; unqualified
  fields carry their own fixed reasons.

Snapshot and compatibility rules:

- Existing exact-build verified outputs and immutable older snapshots remain
  readable and unchanged in every byte and projection.
- Older snapshots are never rewritten or backfilled. A refresh or new
  analysis may create a new snapshot under the current profile/contract;
  stored history keeps its original provenance.
- New analyses under a promoted profile record their profile id, profile
  version and per-field status/reason/method/confidence as required by the
  implementation review. Exact storage/wire shape is not fixed by this design
  PR; any change requires its own migration, backup and display review.
- Validation fails closed on missing warnings, spoofed profile/contract
  versions, spoofed verified status, mismatched era/profile/build pairs or
  unrepresentative exact builds. Constructed rejection tests are required for
  every promoted profile implementation.

## 2. Per-era checklist

### 2.1 Required checklist for every era profile version

Every profile version must record each item below with evidence before any
promotion. A profile missing any item stays `unpromoted`.

1. **C1 - Identity and versioning:** contract version (`era-profile-promotion-v1`),
   profile id, profile version, date and owner approval reference.
2. **C2 - Exact saved-version family and representative build(s):** the major
   family, implemented framing era, every required exact build string, and
   the explicit statement that FL 22/FL 23 have no row or slot.
3. **C3 - Framing basis recorded:** for each framing rule used by the profile
   (for example event-172 escape framing, playlist stride, channel/mixer
   framing, text encoding boundary), record whether it is evidenced as
   detected from the genuine file or is version-table-based. No unrecorded
   framing assumption is allowed, and framing never qualifies a field.
4. **C4 - Approved genuine fixture(s) and expectation hashes:** exact
   filenames, byte sizes, SHA-256 values, manifest entries and expectation-file
   hashes. Expectations were preregistered and frozen before creation or byte
   inspection; parser/oracle output never sets expectations.
5. **C5 - Evidence route and provenance:** matching-build GUI route or the
   PP-2 FL 20/FL 21 owner-existing route; private evidence location;
   matching-build reopen where a matching build exists; honest no-old-install
   record where none exists; D3 equivalence resolved for FL 20/FL 21 or the
   profile remains unpromoted.
6. **C6 - Sanitation and privacy approval:** exact owner approval of the exact
   bytes and expectations through `FIXTURE_APPROVAL.md`, bounded Latin-1 and
   both UTF-16LE alignment scans, privacy allowlist update only in the focused
   corpus PR, raw saves and private receipts outside Git and compiler caches.
7. **C7 - Independent oracle differential:** pinned test-time
   pyflp-community 2.3.0 and flpkit 0.9.0 reads corroborate the independent
   ground truth; disagreement is a recorded finding, never authority to
   revise expectations; oracle agreement alone never qualifies.
8. **C8 - Field-by-field status matrix:** each candidate field lists its
   allowed `extracted` sources (numeric and text), `inferred` methods and
   confidence, fixed `unavailable`/`unsupported` reasons, evidence fixture
   role and size limits. Numeric fields are not excluded from `extracted`;
   UTF-16LE applies only to text fields.
9. **C9 - No-inheritance check:** every admitted exact build has its own
   evidence; no build inherits from an era, another build or a neighboring
   row; unqualified layout fields stay `unsupported`; slice-5 generator names
   follow their own gate.
10. **C10 - Fail-soft and warning behavior:** unpromoted, unknown and future
    builds fail soft with typed warnings and no guessing; constructed defense
    cases cover wrong build/era/PPQ, header/channel disagreement,
    missing/duplicate/contradictory markers, malformed/oversized text, zero
    channels, pre-11.5 text, unknown era, limit exhaustion and familiar-but-
    unqualified saves refused as non-zero.
11. **C11 - Snapshot, storage and display compatibility:** existing verified
    outputs and immutable snapshots stay unchanged and readable; no rewrite
    or backfill; promoted provenance records profile id/version; PP-6 display
    rules apply; manual data stays visually distinct and no extracted seal is
    put on an inference; adapter/schema changes are separately reviewed.
12. **C12 - Experimental flag retirement:** the flag is never the promotion
    mechanism, remains off, and promoted results replace the experimental
    partial path for the promoted scope. No production activation, release
    distribution or Phase 3 acceptance is implied.
13. **C13 - Owner promotion decision and registration:** D5 first promotion
    set and exact promoted fields/builds approved after fixture gates pass;
    the approved profile version is registered by separate implementation PR.
14. **C14 - Remaining limits and open gates:** unresolved fields, limits,
    expected behavior for neighboring/unrepresented builds, and follow-up
    gates are recorded. Any later change creates a new profile version.

### 2.2 Per-era checklist status (2026-12-16)

All rows below are **unpromoted**. No row has been approved for promotion by
this design PR. Existing approved exact-build behavior remains exactly as
merged; this table records what exists and what is still missing for a future
promotion.

| Profile | Exact saved-version family / builds | Framing era | Approved genuine evidence today | Framing basis and field status | Open gates and blockers | Promotion state |
| --- | --- | --- | --- | --- | --- | --- |
| FL 20 | Major 20; owner collection has 632 saves, all `20.0.1.451` | `FL20` | None committed; F02 historical `not covered`; no fixture hash or expectation approved | Era mapping is version-table-based; per-rule framing basis (detected from file or version-table-based) must be recorded at gate; no field qualified or promoted; all candidate fields remain unpromoted/fail-soft | D3 GUI-expectation equivalence OPEN; owner-approved existing candidate/derivative and privacy scope not granted; no old FL Studio install; C3-C14 pending | Unpromoted |
| FL 21 | Major 21; owner collection has 853 saves: 557 at `21.2.2.3914` and 296 at `21.2.3.4004`; zero FL 22/FL 23 saves | `FL21_TO_23` | None committed; F03 historical `not covered`; no fixture hash or expectation approved | Era mapping and implemented framing (including 60-byte playlist stride) are version-table-based until a genuine file confirms them; per-rule basis must be recorded at gate; no field qualified or promoted; no FL 22/FL 23 slot invented | D3 GUI-expectation equivalence OPEN; owner-approved existing candidate/derivative and privacy scope not granted; no old FL Studio install; C3-C14 pending | Unpromoted |
| FL 2024 | Major 24; owner collection has 675 saves, all `24.1.0.4225` | `FL2024_TO_2025` | Approved genuine controls at `24.1.0.4225`: F01/F04/F05 baseline, tempo-only pair, observed stored default `Sampler` label and absent sample-reference (`unavailable`, File `(none)`) behavior; all three have channel names `["Sampler"]` and no sample reference; F04/F05 differ only at tempo-event bytes; F07-F10 derived robustness controls; exact bytes/hashes owned by manifest and verified fixture docs | Genuine `24.1.0.4225` fixtures evidence the framing and field behaviors they exercise; any other framing rule not exercised by those fixtures stays version-table-based and must be recorded per rule; exact-build verified baseline/tempo/default-label/absent-sample behavior unchanged; explicit-name-only and sample-reference-positive controls are absent, so broader stored-name or present-sample-reference promotion requires separately approved controls if included in the first promotion set; candidate era-profile fields await checklist approval; layout fields remain unqualified; slice-5 F49 remains proposed there only | D5 first promotion set and separate profile approval/implementation pending; no new FLP required for the existing baseline/tempo/default-label/absent-sample behaviors of `24.1.0.4225`; explicit-name-only and sample-reference-positive controls must be separately approved if broader stored-name or present-sample-reference behavior is included; C1/C13 owner promotion decision pending | Unpromoted as era-profile promotion |
| FL 2025 | Major 25; owner collection has 455 saves, all `25.1.3.4922`; **zero `25.2.4.5242` saves** | `FL2024_TO_2025` | Approved genuine controls at `25.1.3.4922`: F06/F22 and FB4922-B/N/S/T; no genuine `25.2.4.5242` save or approved fixture; CB25 registered but uncreated/untested | Existing `25.1.3.4922` saves evidence their own framing (none has event 172 at a boundary); the event-172 escape rule from `25.2.3` is version-table-based and still awaits genuine `25.2.4.5242` proof (CB25-B); per-rule basis must be recorded at gate; existing `25.1.3.4922` fields stay as merged; no `25.2.4.5242` field promoted; layout fields unqualified; slice-5 F50 proposed there only | Pending representative `25.2.4.5242` absent from owner collection (section 5); D4 matching-build acquisition/install NOT authorized; profile cannot be promoted while required representative evidence is missing; C3-C14 pending | Unpromoted |
| FL 2026 | Major 26; owner collection has 289 saves, all `26.1.0.5530`; **zero `26.1.1.5547` saves** | `FL2026` | Approved genuine controls at `26.1.0.5530`: F11-F48 and FB5530-B/N/S/T/Notes/Plugin/Mixer; no genuine `26.1.1.5547` save or approved fixture; CB26 registered but uncreated/untested | Event-172 escape framing is detected in approved `26.1.0.5530` genuine saves for that exact build; constructed `26.1.1.5547` bytes prove walker warnings only, not compatibility, so `26.1.1.5547` framing basis stays unconfirmed; per-rule basis must be recorded at gate; existing exact `26.1.0.5530` behavior and slice-5 wrapper path unchanged; no `26.1.1.5547` field promoted; unqualified layout fields remain unsupported | Pending representative `26.1.1.5547` absent from owner collection (section 5); D4 matching-build acquisition/install NOT authorized; profile cannot be promoted while required representative evidence is missing; C3-C14 pending | Unpromoted |
| FL 11.5 through 19 | No preregistered profile row; owner collection has 34 FL 12 saves at `12.1.2` as discovery context only | `FL11_5_TO_19` | None approved or preregistered; no fixture hash or expectation approved | Not preregistered for promotion by slice 6; text encoding boundary for the upper era is version-table/oracle-corroborated, not genuine-proven at 11.5; no field qualified | Requires a future owner-approved genuine fixture and separate design/fixture gate before any promotion; collection counts alone approve nothing | Unpromoted and not preregistered |
| FL 1 through 11.4 and UNKNOWN | No genuine save; pre-11.5 encoding undecided | Earlier eras or `UNKNOWN` | None; never guessed | Text stays `TEXT_ENCODING_UNVERIFIED`; unknown/future eras warn `UNKNOWN_SAVED_ERA` and stay warning-only/unsupported for layout fields | Never guessed or promoted without separate evidence that first resolves encoding; no slice-6 promotion path | Never promoted |

The owner collection counts in this table are discovery context only; no
inventory file is a fixture, and this design PR does not copy or approve any
owner file.

## 3. Preregistered genuine era-representative fixture requirements under PP-1/PP-2

This section approves no fixture, filename, byte count or SHA-256. Exact
existing fixture hashes and GUI expectations remain owned by the
[manifest](../../fixtures/parser-corpus/manifest.md) and frozen expectation
files; they are not rewritten here. Future fixture work follows
[DEVELOPMENT.md](../../DEVELOPMENT.md#parser-fixture-rules),
[field-reliability.md](flp-intelligence-readiness/field-reliability.md) and
[gap-ledger.md](flp-intelligence-readiness/gap-ledger.md).

### 3.1 Era-profile evidence matrix (preregistered roles)

| Era / saved-version family | Existing approved corpus evidence | Preregistered requirement for promotion |
| --- | --- | --- |
| FL 20 | None committed; F02 historical `not covered`; owner collection has 632 saves at `20.0.1.451` under PP-2 | Owner-supplied existing genuine FL 20 save(s) or explicitly approved minimized/sanitized derivative, supplied in a separate approved fixture PR without this slice searching or copying the PC; owner-confirmed saved facts and frozen independent test-time oracle readings; no old FL Studio install; D3 GUI-expectation equivalence must be decided before expectations qualify; framing decisions recorded as detected from file or version-table-based. |
| FL 21 | None committed; F03 historical `not covered`; owner collection has 853 saves at `21.2.2.3914` and `21.2.3.4004` under PP-2 | Same owner-existing genuine-save route as FL 20, with FL 21 saved-version family. No FL 22 or FL 23 fixture slot exists. D3 equivalence applies equally; no fabricated GUI claim or slot. |
| FL 2024 | F01/F04/F05 at `24.1.0.4225`; F07-F10 derived robustness controls | Approved genuine controls supply the baseline, tempo-only pair, observed stored default `Sampler` label and absent sample-reference (`unavailable`, File `(none)`) behavior for `24.1.0.4225`. F01/F04/F05 all have channel names `["Sampler"]` and no sample reference, and F04/F05 differ only at tempo-event bytes; they do not isolate an explicit-name-only change or prove reading a present sample reference. No new FLP is required for those existing baseline/tempo/default-label/absent-sample behaviors; if the first promotion set includes broader stored-name or present-sample-reference behaviors, explicit-name-only and sample-reference-positive controls are absent and must be separately approved. Any additional field role follows its own slice plan. Promotion decision/proposal remains separate (D5). |
| FL 2025 | F06/F22 at `25.1.3.4922`; FB4922-B/N/S/T; pending representative `25.2.4.5242` | Existing controls cover `25.1.3.4922` basic/text/duplicate/absence roles only. Promotion of the FL 2025 profile still requires a genuine save in the exact `25.2.4.5242` build, including its About/build identity and independently recorded matching-build GUI facts before byte inspection. Collection check found zero `25.2.4.5242` files and acquisition/install is NOT authorized; the representative remains uncollected. |
| FL 2026 | F11-F48 and FB5530 controls at `26.1.0.5530`; pending representative `26.1.1.5547` | Existing corpus covers `26.1.0.5530` basic/text and qualified layouts. Promotion of the FL 2026 profile still requires genuine save(s) in exact `26.1.1.5547` and independently recorded matching-build GUI facts before byte inspection. Collection check found zero `26.1.1.5547` files and acquisition/install is NOT authorized; the representative remains uncollected. |
| FL 11.5 through 19 | None approved; owner collection has 34 FL 12 `12.1.2` saves as discovery context | Not preregistered for promotion by slice 6; remains untested/unpromoted until an owner-approved genuine fixture and separate design/fixture gate exist. |
| FL 1 through 11.4 and UNKNOWN | None genuine; pre-11.5 encoding undecided | Never guessed or promoted; text stays `TEXT_ENCODING_UNVERIFIED`; unknown/future eras stay warning-only and unsupported for layout fields. |

Existing approved controls are preregistered only for their stated
era-framing, evidence, refusal and distinction roles. They do not promote an
unrepresented era or another build in the same era. Slice 5's proposed
F49/F50 (FL 2024/2025 native generator) and F51/F52 (owner-existing FL 20/21
generator) slots remain proposed only in slice 5 and are not approved or
duplicated here. The
[registered cross-build candidate recipes](../research/cross-build-candidates-411.md)
CB25-B/T/N/S (`25.2.4.5242`) and CB26-B/T/N/S (`26.1.1.5547`) remain
registered but uncreated and untested; constructed bytes and CB26/CB25 tests
prove walker warnings only, not format compatibility. In particular, the
event-172 escape still awaits genuine CB25-B/CB26-B proof.

### 3.2 Genuine era-representative fixture rules

Any future era-support fixture PR must satisfy all of the following before its
bytes or expectations enter the corpus:

1. **Preregister before creation or byte inspection.** Record privately the
   exact build/executable provenance and matching About confirmation where
   installed, baseline copy and hash, tempo/PPQ, exact GUI construction or
   owner-existing source, intended saved-version family, expected channel
   count/names, stored versus empty generator class, sample-reference presence
   or absence, expected field statuses/provenance and any refusal expectation.
   Record framing basis (detected from file or version-table-based). Parser or
   oracle output never sets expectations.
2. **Matching installed build route (`24.1.0.4225`, `25.1.3.4922`,
   `26.1.0.5530`, and any future representative only if separately
   authorized).** Save once through the matching GUI from an independent
   approved baseline copy; record actual GUI facts before saving and before
   any byte/parser/oracle inspection; do not play the project. Sanitize
   narrowly, reopen the sanitized candidate in the matching build without
   saving or playback, and require all registered facts and hashes to remain
   unchanged. D4 does not authorize acquiring or installing
   `25.2.4.5242`, `26.1.1.5547` or any other build; any future acquisition or
   install needs its own explicit owner authorization and scheduling under
   D7 and the storage rules.
3. **FL 20/FL 21 owner-existing route under PP-2.** No old FL Studio install
   is required or implied. A separate approved inventory/fixture step supplies
   candidate files; this design PR does not search for, copy or approve them.
   Use only an exact owner-approved file or an explicitly approved
   minimized/sanitized derivative after privacy review. Record owner-confirmed
   saved facts and frozen independent test-time oracle readings; do not claim
   a matching-build GUI reopen when no matching build exists. If a file lacks
   a distinct role needed by the checklist, qualify only the observed role or
   preregister another file; never synthesize a name or GUI claim. The D3
   equivalence question remains open (section 4).
4. **Single-property controls.** Where a matching build can author them,
   preregister the equivalent baseline (B), tempo-only (T), explicit-name-only
   (N) and sample-reference-only (S) controls so field expectations are
   isolated, following the registered CB25/CB26 recipes. Where only existing
   FL 20/FL 21 saves exist, isolate facts from owner-confirmed project
   behavior and frozen reads; do not assume one-property byte deltas.
5. **Sanitation and privacy review.** Remove only narrowly identified
   registration/project-data records plus framing, prove every retained event
   byte-identical by direct-splice comparison with `FLdt` length correction,
   and scan bounded Latin-1 plus both UTF-16LE alignments for registration
   metadata, non-Public home paths, account names, emails, embedded
   audio/image signatures and private text. Note that opaque state is not
   exhaustively decoded. Keep raw saves, personal project material,
   screenshots and detailed receipts private outside Git and compiler caches.
   Personal production projects are never CI fixtures unless the owner
   explicitly approves a minimized/sanitized derivative in writing.
6. **Independent oracle differential.** Run pyflp-community 2.3.0 and flpkit
   0.9.0 as test-time oracles only. Matching-build GUI or owner-confirmed facts
   are ground truth; oracle agreement is corroboration and never creates
   qualification. Disagreement is a recorded finding, never authority to
   revise registered expectations.
7. **Exact approval packet.** Prepare `FIXTURE_APPROVAL.md` with exact
   filenames, sizes, SHA-256, expectation-file hash, provenance/license,
   sanitation inventory and bounded privacy review. Only after explicit owner
   approval of those exact bytes and expectations may a focused corpus PR
   force-add the named FLPs, update the manifest and privacy allowlist at the
   approved hashes, preserve all existing hashes, and keep design/parser
   changes out of that PR. A design or parser PR is never privacy approval.

### 3.3 Evidence window and storage rules for future fixture work

D7 grants procedural authorization in principle for future matching-build GUI
windows, subject to the existing rules: maintain at least 30 GiB free on every
volume used, verify with the read-only four-path storage preflight, record the
absolute single-owner cache path, run one heavyweight build/window at a time,
and retain evidence outside disposable compiler caches and Git. Each GUI
window is still scheduled explicitly; no window, build, acquisition, install,
local cache write or storage preflight is needed or created by this
documentation PR. Evidence retention, provenance and hashes follow
[DEVELOPMENT.md](../../DEVELOPMENT.md#local-build-and-disk-space-rules).

Constructed in-memory rejection cases (wrong build/era/PPQ, header/channel
count disagreement, duplicate or contradictory markers, malformed/oversized
text, zero channels, pre-11.5 text, unknown era, limit exhaustion, spoofed
verified/profile status) are required for implementation review but never
qualify an era, a build, a class or a field. Existing F07-F10 robustness
derivatives keep their existing roles for their represented build; they are
not new-era evidence.

## 4. Open owner decision D3: GUI-expectation equivalence for FL 20 / FL 21

**Status: OPEN - not decided by this design PR.** The route for FL 20/FL 21 is
decided (owner-existing genuine saves, no old FL Studio install;
owner-confirmed facts plus frozen independent test-time PyFLP/flpkit reads).
What remains open is whether that evidence satisfies PP-1's "GUI expectations"
requirement when no old FL Studio build is installed.

### 4.1 The question

> For FL 20 and FL 21, where no matching old FL Studio build is installed and
> the owner will not install one, do owner-confirmed saved facts plus frozen
> independent test-time PyFLP/flpkit reads satisfy PP-1's "GUI expectations"
> requirement for promotion, or do FL 20 and FL 21 stay unpromoted until
> matching-build GUI evidence exists?

This PR does not answer the question and does not approve any FL 20 or FL 21
file. Until the owner decides explicitly, FL 20 and FL 21 remain unpromoted.

### 4.2 Options open to the owner

| Option | What it would mean | Consequences and limits if chosen |
| --- | --- | --- |
| A - Accept the PP-2 alternative expectation set | For named FL 20/FL 21 profiles and fields, treat owner-confirmed saved facts plus frozen independent test-time PyFLP/flpkit readings as satisfying the expectation requirement, subject to the rest of the checklist and exact file/privacy approval. | FL 20/FL 21 field gates could proceed after exact fixture approval and separate reviewed implementation, with explicit provenance showing owner-confirmed facts plus frozen oracle readings. Records must state no matching-build GUI reopen was performed and claim no FL Studio GUI facts beyond the confirmed route. The owner would still need to define the exact allowed fields/roles and any limits. |
| B - Keep matching-build GUI evidence required | Keep PP-1's GUI-expectation requirement literal for FL 20/FL 21: promotion waits until matching-build GUI evidence exists. | FL 20 and FL 21 stay unpromoted with current fail-soft warnings and unsupported/unavailable fields while no matching old install exists. Owner-existing files may still be inventoried/preregistered later, but they cannot promote these eras under this option. |
| C - Defer the equivalence decision | Leave the question open and keep FL 20/FL 21 unpromoted for now while any candidate files, preregistration and oracle differential readings are prepared later. | No behavior change; FL 20/FL 21 remain unpromoted. The decision must still be made explicitly before any FL 20/FL 21 promotion checklist can pass. |

Any owner choice may narrow the field/role scope or add conditions; those
conditions must be recorded explicitly in writing. Silence, this PR, or the
existence of the collection is not a decision, and FL 20/FL 21 stay unpromoted
unless the owner explicitly chooses otherwise.

### 4.3 What evidence would settle it

The owner can decide with these inputs; none is created or approved by this
PR:

1. **Concrete candidate file(s) and privacy scope.** At least one exact
   owner-approved FL 20 or FL 21 file or sanitized derivative and the owner's
   approval of its privacy scope. The collection inventory shows owner files
   exist in these versions (section 5), but no file is approved, copied or
   supplied here.
2. **A completed expectation preview for the candidate(s).** A preregistration
   that separates what the owner confirms about the saved project from frozen
   independent pyflp-community 2.3.0 and flpkit 0.9.0 readings, lists which
   fields/roles the candidate can actually support, and states every fact
   that remains unavailable without a matching GUI (so no GUI claim is
   invented).
3. **Oracle agreement and limits record.** Pinned oracle versions, reproducible
   frozen expectation hashes, agreement/disagreement results on the candidate
   files and known coverage gaps. Under Option A this record defines the
   honest provenance/label; under Option B it may still help future fixture
   work, but cannot replace matching-build GUI evidence.
4. **Explicit owner decision with scope.** A written owner decision selecting
   Option A (with allowed fields/roles and limits), Option B, or Option C,
   recorded against this open item. Only then can the FL 20/FL 21 checklist
   items C3/C5/C8 be completed for a future promotion review.

## 5. Collection check for pending representatives (D4)

The existing collection inventory dated 2026-12-16 covered 2,938 valid
owner `.flp` files outside the repository checkout and read the saved-version
event of every file. This design PR used that existing inventory report only:
it did not run a new collection search, did not copy any project file, and
did not acquire, download or install any FL Studio build or file. Counts by
exact saved version:

| Saved version | Family / era | Owner collection count |
| --- | --- | ---: |
| `20.0.1.451` | FL 20 (`FL20`) | 632 |
| `21.2.2.3914` | FL 21 (`FL21_TO_23`) | 557 |
| `21.2.3.4004` | FL 21 (`FL21_TO_23`) | 296 |
| `24.1.0.4225` | FL 2024 (`FL2024_TO_2025`) | 675 |
| `25.1.3.4922` | FL 2025 (`FL2024_TO_2025`) | 455 |
| `25.2.4.5242` | FL 2025 pending representative | **0** |
| `26.1.0.5530` | FL 2026 (`FL2026`) | 289 |
| `26.1.1.5547` | FL 2026 pending representative | **0** |
| `12.1.2` | FL 12 (`FL11_5_TO_19`) | 34 |
| **Total** | | **2,938** |

Exact result for the two requested builds:

- **`25.2.4.5242`: 0 files found.** All 455 FL 2025 family files in the
  collection are `25.1.3.4922`.
- **`26.1.1.5547`: 0 files found.** All 289 FL 2026 family files in the
  collection are `26.1.0.5530`.

No FL 22 or FL 23 saved version exists in the collection (0 files), matching
the skipped version numbers; FL 22/FL 23 projects are FL 21 saves and no
fixture slot is fabricated.

Consequence: the D4 check for owner-supplied existing saves is complete with a
negative result for both pending representatives. Neither pending build is
available from the owner collection, matching-build acquisition/install is
**NOT authorized** (D4), and no fixture, filename, hash, field or era profile
is approved or promoted by this check. Both representatives remain
uncollected; the FL 2025 and FL 2026 profiles stay unpromoted, and the
event-172 escape proof (CB25-B/CB26-B) remains open. Any later decision to
collect, acquire or install a build would need explicit owner authorization
and scheduling; nothing is acquired here.

## 6. Dots audit 7787912337 on PR #556: provenance vs BPM/channel count

Dots audit comment **7787912337** on PR #556 found that the proposal's
candidate fields included numeric `baseTempoBpm` and `channelCount`, while
acceptance criterion 4 limited `extracted` to "qualified stored text". Read
literally, that would leave a BPM read from a recognized stored tempo record
or a channel count read from the header and validated without an appropriate
status even with approved evidence. Dots suggested changing the rule to
"stored and qualified values", with the UTF-16LE requirement applied only to
text, so estimates/defaults stay `inferred` and absent or unqualified data
stays without a value.

This design adopts that correction in the promotion contract
([section 1.4](#14-status-provenance-confidence-warnings-and-snapshots-pp-6)):

- `extracted` applies to stored and qualified **values**, numeric as well as
  text, read from recognized stored records or header fields and validated
  for the exact qualified profile. `baseTempoBpm` from a recognized stored
  tempo record and `channelCount` from the header validated against the
  complete channel section are explicitly eligible for `extracted` once
  their evidence is approved, alongside text such as saved version, stored
  channel names and raw sample-reference text.
- The UTF-16LE/text-decoding requirement applies only to text fields and never
  blocks a qualified numeric `extracted` value.
- Estimates, defaults and calculations remain `inferred` with explicit method
  and confidence, never extracted or sealed as extracted.
- Absent, missing or unqualified data remains `unavailable` or `unsupported`
  with a fixed reason, never zero and never a guessed value.

This is a design-contract correction for future promotion; existing parser and
validation behavior already emits `extracted` for `savedVersion`,
`baseTempoBpm` and `channelCount` on qualified profiles, and no existing code,
snapshot or fixture byte is changed by this PR. A reply in the PR #556 thread
acknowledges comment 7787912337 and points here.

## 7. Owner decisions still open or deferred

1. **D3 GUI-expectation equivalence for FL 20/FL 21 remains OPEN** (section
   4). No file or privacy scope for those eras is approved here.
2. **D4 pending representatives remain uncollected:** the owner collection
   holds zero `25.2.4.5242` and zero `26.1.1.5547` saves (section 5), and
   matching-build acquisition/install is not authorized. FL 22/FL 23 remain
   FL 21 saves with no fabricated slots.
3. **D5 first promotion set:** decided only after fixture gates pass. PP-6
   wording/display treatment is approved as proposed; manual data stays
   visually distinct; no extracted seal is placed on an inference; unqualified
   layout fields stay unsupported. No era profile is promoted by this PR.
4. **D6 sample-resolution boundary:** unchanged. No expansion is granted;
   ADR-007/ADR-008 and ephemeral/non-authoritative reports stay unchanged;
   each future expansion needs its own explicit grant plus design review; FL
   Studio resolver semantics are never claimed.
5. **D7 evidence windows:** procedural authorization in principle only; every
   future matching-build GUI window still needs explicit scheduling and must
   follow the 30 GiB reserve, single cache ownership, preflight and
   evidence-retention rules.

## 8. Acceptance criteria

### For this design/preregistration PR (docs-only)

1. Only `docs/review/pp3-slice-6-era-support-design.md` is added; existing
   documents, open-PR files, approved FLP bytes, parser/validation/storage
   code, client, tests, CI, manifest and privacy allowlist are unchanged.
2. The design records a versioned era-profile promotion contract
   (`era-profile-promotion-v1`): explicit profile versions, exact-build
   admission, field-scoped promotion, replacement of the experimental
   environment-flag path (flag stays off and is never the promotion
   mechanism), no field inheritance from era framing or neighboring builds,
   PP-6 status/provenance/confidence/warnings/snapshots, and no production
   activation, release distribution or Phase 3 acceptance.
3. The per-era checklist covers FL 20, FL 21 (with no fabricated FL 22/FL 23
   slots), FL 2024, FL 2025, FL 2026, FL 11.5-19 and FL 1-11.4/UNKNOWN,
   including required builds, genuine fixture and expectation hashes, framing
   basis recorded as detected from file or version-table-based, field-by-field
   statuses/reasons, privacy approval, limits and open gates.
4. Fixture requirements are preregistered under PP-1/PP-2 with no fixture
   created, approved, hashed or copied; the collection check records exact
   build results: zero `25.2.4.5242` saves and zero `26.1.1.5547` saves; no
   FL Studio build or file was acquired, downloaded or installed.
5. The D3 GUI-expectation equivalence question is explicitly presented as an
   OPEN owner decision with its question, options and settling evidence; this
   PR does not decide it, and FL 20/FL 21 stay unpromoted.
6. Dots audit comment 7787912337 on PR #556 is addressed in the contract
   (`extracted` for stored and qualified numeric and text values; UTF-16LE
   only for text; inferred/absent rules preserved) and acknowledged in a
   reply on PR #556.
7. Required checks pass: `pnpm privacy:check`, `pnpm lint:docs`,
   `pnpm lint:scripts`, repository Node policy tests, zero non-ASCII
   characters in added lines, and normal updated-head CI. No local build,
   Rust test, cache write, installed-app window or storage preflight is
   needed for this documentation change.

### For a future accepted slice-6 implementation/fixture PR

1. **Per-era fixture gate:** every promoted era profile version has
   preregistered recipes, genuine representative save(s), expectations frozen
   before byte inspection, matching-build GUI evidence where a matching build
   exists or the owner-approved FL 20/FL 21 procedure as decided (including
   the explicit D3 owner decision), sanitized reopen with unchanged hashes
   where applicable, bounded privacy review and exact owner approval of bytes
   and expectations before corpus addition. No fixture is fabricated,
   relabeled from another build or qualified from oracle agreement alone.
   Existing fixture hashes remain unchanged.
2. **Independent oracle differential:** pyflp-community 2.3.0 and flpkit 0.9.0
   corroborate the qualified GUI/owner facts as test-time oracles only;
   disagreement is a finding, never authority to revise registered
   expectations.
3. **Promotion contract and checklist:** promotion uses the explicit versioned
   capability and written per-era checklist, not an environment flag; no era
   or build inherits field support from framing or a neighboring build; each
   promoted field has its own approved evidence and fixed statuses; existing
   qualified exact-build outputs and immutable older snapshots remain
   readable and unchanged; unpromoted/unknown/future builds fail soft with
   typed warnings and no invented values.
4. **No-guess and provenance contract:** PP-6 applies everywhere a value is
   shown; `extracted` only for stored and qualified values, numeric or text,
   with UTF-16LE applied only to text; `inferred` only with explicit method
   and confidence; absent records never become zero; absent/unqualified
   values stay `unavailable`/`unsupported` with fixed reasons; pre-11.5 text is
   never guessed; opaque plugin state never enters logs, display or sync
   payloads.
5. **Strict validation and defense tests:** constructed rejection cases cover
   wrong build/era/PPQ, header/channel disagreement, missing/duplicate/
   contradictory records, unknown classes/types, malformed/oversized text,
   zero channels, pre-11.5 text, unknown era, limit failures, spoofed
   profile/verified status and familiar-but-unqualified saves refused as
   non-zero. Any storage, validation, UI or installed slice keeps its own
   implementation review, accessibility states, native authority and evidence
   handoff; no later-phase scope is pulled in.
6. **Sample-resolution boundary preserved:** no sample-resolution expansion,
   persistence, placeholder, external-folder, cloud or search behavior is
   added; ADR-007/ADR-008 behavior remains ephemeral and non-authoritative;
   any future expansion has its own explicit owner grant and design review and
   makes no FL Studio resolver claim.
7. **Evidence and phase status:** the field reliability matrix and gap ledger
   record only verified, reviewed behavior after its implementation PR; no
   Phase 3 exit, checkpoint acceptance, production activation, release,
   performance certification or later phase is implied. Performance remains
   characterization and future validation targets under RM-3.

## 9. Validation and handoff for this design

This is a documentation-only change. No local build, Rust test, fixture
generation, installed-app window, cache write or storage preflight is needed.
Required local checks are `pnpm privacy:check`, `pnpm lint:docs`,
`pnpm lint:scripts` and the repository Node tests; normal updated-head CI
remains the merge gate. Existing owner caches and retained evidence are not
modified, and no cleanup or rebuild cost is introduced. No approved FLP byte
is read, changed, copied or added by this design; no FL Studio build or file
is acquired, downloaded or installed.
