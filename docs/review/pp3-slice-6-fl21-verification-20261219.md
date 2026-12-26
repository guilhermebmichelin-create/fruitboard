# FL 21 owner-existing save verification: 21.2.2.3914

Status: **Verification record plus owner promotion decision recorded on
2026-12-19 15:05 BRT; implementation and fixture approval are registered in
the follow-up promotion PR. No raw owner project content is in Git.** Date:
2026-12-19. Related:
[slice-6 scope proposal](pp3-slice-6-scope-proposal.md), [slice-6 era design
and fixture preregistration](pp3-slice-6-era-support-design.md), [parser
fixture manifest](../../fixtures/parser-corpus/manifest.md), [fixture approval
packet](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md), and [field
reliability matrix](flp-intelligence-readiness/field-reliability.md).

This record advances the FL 21 part of slice 6 after an installed build
`d0996fa2` displayed "saved build unsupported" without publishing facts for
an owner-existing project saved in FL Studio `21.2.2.3914`. The owner
explicitly authorized using that exact project as a fixture. No FL Studio 21
is installed and the owner will not install one.

## Scope and privacy boundary

- Only the owner's explicitly named Test folder was inspected; the wider
  project library was not scanned.
- The original `.flp` was opened read-only for version-event selection, parser
  verification and oracle verification. It was never modified, moved, saved
  or re-saved; its SHA-256 was checked before and after each read-only step.
- The raw file's name, path, bytes, exact size/hash, channel names, sample
  paths and other project values remain in private evidence outside Git and
  outside compiler caches. This document commits none of them. Only the
  separately approved sanitized derivative later described below enters the
  public corpus, manifest and privacy allowlist.
- PyFLP-community (`2.3.0`, GPL-3.0) and flpkit (`0.9.0`) were used only as
  independent test-time oracles in a temporary isolated Python 3.11.16
  environment. They are never embedded, imported by the product, shipped in
  an installer or accepted as authority.

## Preregistration before oracle or content comparison

A private preregistration record was frozen before any parser, oracle or
project-content inspection:

- inventory of only the four `.flp` files in the named Test folder by size,
  modification time and SHA-256;
- selection rule: the exact file whose FLP event 199 saved-version record is
  `21.2.2.3914`, reading only the 22-byte envelope header and first TLV event;
- selected file identity (size and SHA-256) frozen before parser/oracle reads;
- owner-confirmed facts limited to: existing project in the Test folder,
  saved version `21.2.2.3914`, installed build `d0996fa2` showed "saved build
  unsupported" without publishing facts, explicit fixture-use authorization,
  and no FL Studio 21 installation or planned installation;
- facts explicitly **not** owner-confirmed or GUI-registered before reads:
  base tempo, PPQ, channel count, channel names, generator classes, sample
  references, notes, playlist, mixer and automation. No exact value was
  backfilled from parser or oracle output as an expectation;
- comparison scope limited to already-delivered slice-6 fields; layout and
  generator fields were only checked to confirm they stayed withheld.

## Read-only parser verification

The parser was the existing cached debug executable with adapter version
`0.1.9` built on 2026-12-17; its path, binary SHA-256, timestamps and source
provenance boundary are recorded in private evidence. The parser crate source
in this checkout has no code change after 2026-12-14, before that executable
was built. A cached executable is not independent proof of its source, and no
current-source rebuild was performed for this documentation-only record;
normal updated-head CI remains required.

The parse used protocol 1 / schema 2 with `basic-metadata`, the exact owning
folder as the only allowed root, and the frozen size/modified fingerprint.
The original file hash was unchanged before and after the run, and the
returned fingerprint matched the frozen bytes. Result:

- outcome `partial`, `savedVersion` = `extracted` `21.2.2.3914`,
  `savedEra` = `FL21_TO_23`, `buildVerified` = `false`, and warning
  `UNVERIFIED_SAVED_BUILD`;
- `baseTempoBpm` and `channelCount` = `extracted`;
- stored `channelNames` and `sampleReferences` entries = `extracted` where
  stored, and `unavailable` with their fixed missing reasons where absent.
  The top-level list fields report `unavailable` with per-channel `items`
  whenever at least one channel lacks a stored value; this is the existing
  parser contract and was preserved;
- layout-qualified fields remained withheld with fixed reasons:
  `patternCount`, `patternNames`, `patternNoteCounts`,
  `patternNoteSequences`, playlist clips/end/seconds/bars and mixer inserts
  were `unsupported`; `automationCounts` was `unavailable` with
  `AUTOMATION_COUNTS_UNVERIFIED_BUILD`; `channelGeneratorNames` was
  `unsupported` with `GENERATOR_NAMES_UNVERIFIED_BUILD`. No layout or
  generator value was claimed.

The `d0996fa2` app behavior is consistent with this boundary: unverified
replies are discarded at native validation unless the experimental flag is
enabled, and the flag stayed off and unchanged.

## Independent oracle differential

A fresh temporary environment pinned Python 3.11.16, PyFLP-community `2.3.0`
and flpkit `0.9.0` with recorded transitive versions. Both oracle reads were
read-only; the source file SHA-256 stayed identical before, between and after
the reads.

The comparison was performed only after the parser reply and oracle readings
were frozen privately. Results:

- saved version `21.2.2.3914` matched parser, PyFLP-community and flpkit;
- base tempo and channel count matched across all three readers;
- every per-channel stored name and raw sample-reference text matched on every
  channel, including the absent/unavailable states;
- no divergence was observed in any delivered slice-6 field (`savedVersion`,
  `baseTempoBpm`, `channelCount`, stored `channelNames`, stored raw
  `sampleReferences`). Oracle agreement is corroboration only and is not
  authority to promote a field or era.

## Slice-6 checklist and gate assessment

The owner decision below resolves the FL 21 profile gates; the historical
verification rows remain the evidence record and are updated to the approved
promotion state:

| Item | Status | Evidence or remaining gap |
| --- | --- | --- |
| C1 identity/versioning | Passed | Contract `era-profile-promotion-v1`; `FL21` profile version 1; owner approval 2026-12-19 15:05 BRT in [owner decisions](owner-decisions-20261219.md). |
| C2 exact build/family | Passed | Exact build `21.2.2.3914` (FL 21 major, `FL21_TO_23`); no FL 22/FL 23 slot and no FL 2024 build admitted by this profile. |
| C3 framing basis | Passed with recorded limit | Version mapping and delivered basic/text fields agree with both oracles on this genuine save; UTF-16LE text boundary and classic event framing retained. Layout framing (including the 60-byte playlist layout) remains version-table-based and unverified, so layout fields stay unsupported. |
| C4 approved fixture/expectations | Passed | Public sanitized derivative `FIX-FL21-3914.flp` (1,693 bytes, SHA-256 `900bfdd3642073d657bd29e1f423ce0276f89e0419c0d8099c8f315a1c0b816b`) and frozen expectations `fl21-3914-expectations.json` (7,188 bytes, SHA-256 `5aaa368b47106a4145765d16cdc4b313335a7a8a3ca6fe05db6428e1c4f0c010`) approved in [FIXTURE_APPROVAL.md](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md) and reconfirmed by Gui on 2026-12-26. Raw owner file remains private. |
| C5 evidence route/provenance | Passed | PP-2 FL 21 owner-existing route; private preregistration and provenance recorded; no matching-build About/GUI reopen was possible or claimed. D3 equivalence resolved as Option A by owner decision. |
| C6 sanitation/privacy approval | Passed | Minimized sanitized derivative removes registration event 200 and all private project/plugin/state events, replaces stored text in place with same-length synthetic public fixture text, and passes bounded Latin-1/both UTF-16LE scans; exact approval packet recorded. |
| C7 independent oracle differential | **Passed** | PyFLP-community 2.3.0 and flpkit 0.9.0 corroborate the parser on every delivered field and absence state; disagreement rule not triggered. Oracles test-time only, never embedded. |
| C8 field-by-field status matrix | Passed | Qualified fields: `savedVersion`, `baseTempoBpm`, `channelCount` (numeric `extracted`), stored `channelNames` and raw `sampleReferences` (`extracted` where stored, `unavailable` with fixed reasons where absent; UTF-16LE applies only to text). No Sampler-default inference is claimed. The three profile-external entries `projectCreatedLocal`, `flStudioTimeSpentMs` and `pluginReferences` are `unsupported` (`FIELD_NOT_IN_PROFILE`). Layout, generator and sample-resolution fields remain unqualified. |
| C9 no field inheritance | Passed | Exact-build admission only; no build inherits from an era or neighboring build (`21.2.3.4004` and FL 2024 stay unadmitted). Layout/generator fields remain unsupported; slice-5 generator gate unchanged. |
| C10 fail-soft/warnings/defense | Passed | Promoted profile has no blanket `UNVERIFIED_SAVED_BUILD`; field poison stays per-field; constructed rejection tests cover spoofed markers/contract/version/build, verified claims, missing capability, header/channel mismatch, inferred labels and unlisted neighboring build. |
| C11 snapshot/display compatibility | Passed | Verified outputs and older immutable snapshots stay byte-readable; new promoted snapshots record profile id/version/contract in provenance and normal per-field statuses, with no blanket partial/unverified display badge; no migration or backfill. |
| C12 experimental flag retirement | Passed | `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS` remains off and is never consulted for promoted scope; explicit profile path replaces the experimental partial path for `21.2.2.3914`. |
| C13 owner promotion decision | Passed | D3 = A, C4/C6 approved, D5/C13 confirmed for FL21 profile version 1 exact build `21.2.2.3914` and the five approved fields; separate reviewed implementation PR registers it. |
| C14 limits/open gates | Recorded | One sanitized owner-existing derivative; no FL 21 GUI reopen claim; no layout/generator/sample-resolution qualification; no coverage of all `21.2.2.3914` or `21.2.3.4004` saves. Any future field/build change creates a new profile version. |

Overall: the differential gate (C7) passes without divergence and the owner
decisions below resolve D3, C4/C6 and D5/C13 for the exact build
`21.2.2.3914`. The profile is registered by the separate promotion
implementation PR, opened for owner go and not merged automatically.

## Owner decision (2026-12-19 15:05 BRT)

Gui accepted the evidence and promoted FL 21 only (not FL 2024):

- **D3 = Option A:** accept owner-confirmed facts plus frozen independent
  test-time PyFLP-community 2.3.0 and flpkit 0.9.0 readings; no FL 21 GUI
  evidence or GUI reopen is required or claimed.
- **C4/C6 approved:** sanitized derivative permitted without any private data;
  the raw owner `.flp` never enters the repository.
- **D5/C13 confirmed:** exact build `21.2.2.3914`, qualified fields
  `savedVersion`, `baseTempoBpm`, `channelCount`, stored `channelNames` and
  stored raw `sampleReferences`. Layout-qualified fields, generator names and
  sample resolution remain out of scope; no FL 22/FL 23 slot or FL 2024 row is
  added.
- Exact public fixture and expectation hashes, sanitation inventory, bounded
  privacy review and oracle-only boundary are in
  [FIXTURE_APPROVAL.md](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md) and
  [manifest](../../fixtures/parser-corpus/manifest.md). The implementation PR
  opens for owner go; this record does not merge or activate production release.

## Promotion preparation (registered in separate implementation PR)

The promotion row is:

- contract: `era-profile-promotion-v1`; profile id `FL21`; profile version 1;
  exact build `21.2.2.3914`; no FL 22/FL 23 slot;
- qualified fields: `savedVersion`, `baseTempoBpm`, `channelCount`, stored
  `channelNames` and stored raw `sampleReferences`. Numeric and text stored
  qualified values are `extracted` (UTF-16LE applies only to text); absent
  values stay `unavailable` with fixed reasons; no Sampler-default inference
  is claimed from this save;
- layout-qualified fields (patterns, notes, playlist, mixer, automation)
  remain unsupported; generator names remain under slice 5; sample resolution
  remains deferred under D6/PP-5; no field is added;
- `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS` is never used as promotion.

The parser descriptor advertises the contract and immutable profile registry;
replies for the exact build carry an `eraProfile` marker and validation fails
closed on missing/spoofed markers, versions, builds or verified claims.
