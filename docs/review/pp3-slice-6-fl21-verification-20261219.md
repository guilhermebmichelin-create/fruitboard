# FL 21 owner-existing save verification: 21.2.2.3914

Status: **Read-only verification and promotion-readiness record only; no
fixture approval, no era-profile promotion, no parser behavior change, and no
raw owner project content in Git.** Date: 2026-12-19. Related:
[slice-6 scope proposal](pp3-slice-6-scope-proposal.md), [slice-6 era design
and fixture preregistration](pp3-slice-6-era-support-design.md), [parser
fixture manifest](../../fixtures/parser-corpus/manifest.md), and [field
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
  outside compiler caches. This document commits none of them, and no fixture
  byte is added to the corpus, manifest or privacy allowlist.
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

All profile rows remain unpromoted. For the proposed FL 21 profile at exact
build `21.2.2.3914`, the current gate state is:

| Item | Status | Evidence or remaining gap |
| --- | --- | --- |
| C1 identity/versioning | Pending | Contract version `era-profile-promotion-v1` is defined, but no profile version or owner promotion approval exists. |
| C2 exact build/family | Observed | Saved version `21.2.2.3914` (FL 21 major, `FL21_TO_23`). No FL 22 or FL 23 row is invented. |
| C3 framing basis | Partial | Version mapping and delivered basic/text fields agree with both oracles on this genuine save. Layout framing (including the 60-byte playlist layout) remains version-table-based and unverified. |
| C4 approved fixture/expectations | **Blocked** | No approved public fixture, expectation file hash or manifest entry exists. The raw owner file stays private; no sanitized derivative is prepared or approved. |
| C5 evidence route/provenance | Partial | Owner-existing route and private provenance recorded. No matching-build About/GUI reopen was possible or claimed. D3 GUI-expectation equivalence remains OPEN. |
| C6 sanitation/privacy approval | **Blocked** | No bounded sanitation review, redacted derivative or `FIXTURE_APPROVAL.md` packet has been approved. Private project content is not committed. |
| C7 independent oracle differential | **Passed** | PyFLP-community 2.3.0 and flpkit 0.9.0 corroborate the parser on every delivered field and absence state; disagreement rule not triggered. |
| C8 field-by-field status matrix | Draft only | Observed field statuses are recorded privately for this candidate; exact values are not owner-confirmed GUI expectations and are not approved. |
| C9 no field inheritance | Observed | Existing parser keeps layout/generator fields unsupported; no era or neighboring-build inheritance is added. |
| C10 fail-soft/warnings/defense | Partial | Existing fail-soft `UNVERIFIED_SAVED_BUILD` behavior is confirmed. No profile-specific implementation, registration or constructed promotion-rejection tests exist yet. |
| C11 snapshot/display compatibility | Unchanged | No storage, schema, snapshot or display change; no older snapshot rewrite. |
| C12 experimental flag retirement | Unchanged | `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS` stays off and is not a promotion mechanism; no flag behavior changed. |
| C13 owner promotion decision | **Blocked** | D5 first promotion set and explicit registration approval remain pending. |
| C14 limits/open gates | Recorded | One owner-existing save; no GUI reopen, no single-property controls, no layout evidence, and no coverage of all `21.2.2.3914` or `21.2.3.4004` saves. |

Overall: the differential gate (C7) passes without divergence, but fixture
approval/privacy (C4/C6), D3 GUI-expectation equivalence and the owner
promotion decision (C13) are not satisfied. The profile stays **unpromoted**
and no parser promotion implementation is included.

## Promotion preparation (draft, not registered)

If the owner later resolves D3 and approves the fixture/privacy path, the
draft promotion row would be:

- contract: `era-profile-promotion-v1`; profile id `FL21`; draft profile
  version 1 (not approved or registered); exact build `21.2.2.3914`; no
  FL 22/FL 23 slot;
- candidate fields only after all gates pass: `savedVersion`, `baseTempoBpm`,
  `channelCount`, stored `channelNames` and stored raw `sampleReferences`.
  Numeric and text stored qualified values would be `extracted` (UTF-16LE
  applies only to text); absent values stay `unavailable` with fixed reasons;
  no Sampler-default inference is claimed from this save;
- layout-qualified fields (patterns, notes, playlist, mixer, automation)
  remain unsupported; generator names remain under slice 5; sample resolution
  remains deferred under D6/PP-5; no field is added;
- `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS` is never used as promotion.

Required before any implementation or registration PR:

1. Explicit owner D3 choice (Option A accept owner-confirmed facts plus frozen
   oracle reads, Option B keep matching-build GUI evidence required, or Option C
   defer) with allowed fields and limits.
2. If proceeding, exact fixture/privacy approval: decide whether any public
   sanitized/redacted derivative is allowed, perform bounded privacy review,
   freeze expectation hashes and prepare `FIXTURE_APPROVAL.md`; the raw personal
   project must not be committed.
3. Owner D5 first promotion set decision.
4. Separate reviewed parser/validation implementation using the versioned
   capability, complete C1-C14 evidence, updated tests and normal updated-head
   CI. A documentation or parser PR is never privacy approval.

Until those steps exist, no manifest, privacy allowlist, fixture corpus,
parser, validation, storage, UI or flag behavior changes are made here.
