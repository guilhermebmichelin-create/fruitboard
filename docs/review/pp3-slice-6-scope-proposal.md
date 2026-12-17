# PP-3 slice 6 scope proposal: era support (sample resolution deferred)

Status: **Scope proposal for owner review; no parser implementation, no new
fixture approval, no era promotion, no sample-resolution grant, and no Phase 3
acceptance.** Date: 2026-12-16. Source decisions: owner decisions recorded
2026-12-16 in
[owner-decisions-20261216](owner-decisions-20261216.md) (merged by PR #545),
RM-2, PP-1, PP-2, PP-5 and PP-6. Related PP-3 specs:
[slice 1 automation](automation-targets-curves-placement/README.md),
[slice 2 MIDI](midi-summaries/README.md),
[slice 3 mixer](mixer-effects-routing-nested-plugins/README.md),
[slice 4 arrangements/duration](richer-arrangements-duration/README.md) and
[slice 5 generator names](generator-names/README.md). This PR adds one new
proposal document only; existing documents, fixtures and approved FLP bytes
are unchanged.

## Recommendation

RM-2 leaves two PP-3 fields: **era support** and **sample resolution**. The
recommended slice 6 is **era support only**. Sample resolution is not part of
slice 6; it remains a separate later slice, split by expansion so each
expansion gets its own explicit owner grant and design review under PP-5.

Slice 6 should define the shared, versioned **era-profile promotion contract**
and its written per-era checklist, and preregister the genuine
era-representative fixture requirements and gates needed before any era
profile is promoted. It does not implement parser extraction, change
validation, storage or display, or approve any fixture. It does not add a new
field: era support qualifies which already-delivered field behaviors may be
promoted from unverified/experimental partials to default stored and displayed
results, one era profile at a time.

| Remaining PP-3 field | What it means | Current state | Main gate/risk | Slice 6 recommendation |
| --- | --- | --- | --- | --- |
| Era support | Per-era promotion contract, written per-era checklist and genuine era-representative fixtures under PP-1/PP-2 | Experimental `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS=1` exists; off by default. Only exact builds 24.1.0.4225, 25.1.3.4922 and 26.1.0.5530 have approved genuine saves. FL20/21 have no committed save; 25.2.4.5242 and 26.1.1.5547 are uncollected representatives. | Genuine saves plus independently frozen expectations before promotion; no field inheritance from era framing; FL20/21 have no matching old install. | **Cover in slice 6** as a scoping/promotion-contract slice; fixtures and implementation follow separate reviewed PRs. |
| Sample resolution | Broader sample availability checks beyond delivered absolute and same-root relative candidates | ADR-007 absolute within-root metadata observations and ADR-008 same-root project-relative candidate checks are delivered; reports are ephemeral and non-authoritative. Placeholders/environment mapping, external-folder grants, cloud/Drive, search fallbacks and complete dependency availability remain open. | PP-5: each expansion needs a separate explicit grant and design review; adds filesystem/cloud authority, privacy and interpretation rules; never claim FL Studio resolver semantics. No expansion is granted by this proposal. | **Defer out of slice 6** to separate later slice(s), one expansion per reviewed grant/design. |

Why era support first:

1. PP-1 and PP-2 already approve the shape and investment: the experimental
   flag stays off until genuine era-representative saves and GUI expectations
   exist; promotion is an explicit versioned capability with a written
   per-era checklist, not an environment variable. PP-2 approves era coverage
   investment for FL20 through FL23, allows the owner's existing FL20-23
   files to serve as era fixtures without installing old FL Studio, and keeps
   pending representatives 25.2.4.5242 and 26.1.1.5547 in scope.
2. Slices 1 through 5 each end in per-era expansion gates that await the same
   era-representative evidence and promotion rules. A shared era-support
   contract and checklist prevent each field slice from inventing different
   promotion, provenance or evidence standards.
3. Sample resolution's delivered scope is already bounded and useful
   (explicit checks for eligible absolute and same-root relative candidates).
   Every remaining expansion changes filesystem or cloud authority, so PP-5
   requires a separate explicit grant plus design review per expansion.
   Bundling that into slice 6 would blur the field boundary and preempt that
   grant.

## Proposed slice-6 scope

### Covered

- The versioned, explicit era-profile promotion model required by PP-1,
   including how a promoted era profile replaces the experimental
   `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS=1` path rather than relying on
   an environment flag. The flag stays off until the relevant gate passes and
   is never the promotion mechanism.
- The written per-era checklist content and evidence requirements for each
   saved-version family/profile:
  - FL 20 (implemented framing era `FL20`);
  - FL 21 through FL 23 (implemented framing era `FL21_TO_23`; actual saves
    are FL 21, including projects colloquially called FL 22/FL 23 because
    Image-Line skipped those version numbers; no FL 22 or FL 23 fixture slot
    is invented);
  - FL 2024 and FL 2025 (both map to implemented framing era
    `FL2024_TO_2025`, but remain separate promotion rows because their
    representative builds and evidence differ; build 24.1.0.4225 and
    25.1.3.4922 are represented, pending representative 25.2.4.5242);
  - FL 2026 (build 26.1.0.5530 represented, pending representative
    26.1.1.5547).
- The checklist fields per profile: exact saved-version family and
  representative build(s); approved genuine fixture(s) and expectation hashes;
  framing decisions recorded as detected from the file or version-table-based;
  field-by-field status and fixed reasons; status/provenance/confidence
  contract; privacy approval; remaining limits and open gates.
- Which existing delivered behaviors may be promoted first, only after their
  own evidence gates pass. Candidate baseline behaviors are the
  framing-independent fields (saved version, base tempo, channel count) and
  already-delivered text fields (stored channel names, raw sample-reference
  text) where their per-era evidence is approved. Existing exact-build outputs
  and immutable snapshots remain unchanged. Layout-qualified fields (pattern
  counts/names, saved notes/sequences, playlist spans, mixer inserts,
  automation counts) stay limited to their currently qualified exact-build
  layouts unless separately qualified by their own slice gate. Generator names
  for other eras remain governed by slice 5's per-era gate, not this slice.
- Fail-soft and warning behavior for unpromoted, unknown or future eras
  (`UNVERIFIED_SAVED_BUILD`, `UNKNOWN_SAVED_ERA`, typed `unsupported` or
  `unavailable` fields; no guessing). This slice records the contract only.
- The rule that era framing is inherited only after a genuine save verifies
  the era, and **era framing never qualifies a field**. No build inherits
  field support from a passing neighboring build or from another era.

### Out of scope / explicitly refused

- **Sample resolution expansions:** no placeholder or environment mapping, no
  external-folder grant or picker, no cloud/Drive lookup, no search fallback,
  no persistence or availability index, no new filesystem/network authority,
  no audio reading or playback, and no new resolution UI in slice 6. ADR-007
  and ADR-008 remain unchanged; reports stay ephemeral and non-authoritative;
  no FL Studio resolver semantics are claimed. Any future expansion requires
  its own explicit grant and design review under PP-5.
- **New field semantics from PP-3 slices 1 through 5:** automation
  targets/curves/placement, MIDI summaries, mixer effects/routing/nested
  plugins, richer arrangements/duration, and generator names for other eras
  stay with their own specs and gates. Slice 6 does not pre-approve slice 5's
  proposed F49-F52 fixtures or any era for those fields.
- **Pre-11.5 text decoding:** the single-byte code page is not guessed.
  FL 1 through 11.4 stay undecoded/unsupported for text/generator fields.
  FL 11.5 through 19 has no genuine save preregistered or approved here and
  is not promoted by this proposal.
- **Plugin state, inventory and licensing:** event 213 plugin state stays
  opaque; PP-4 installed plugin discovery and alias merging stay separate;
  PyFLP/pyflp-community and flpkit stay test-time oracles only under RM-6.
- **Implementation and release gates:** no parser, validation, storage,
  schema, adapter, UI, settings, flag behavior or production activation
  change in this proposal. No owner PC search for `.flp` files. No Phase 3
  acceptance, checkpoint acceptance or performance certification; RM-3 keeps
  performance budgets as future validation targets and current measurements
  as characterization only.

## Preregistered-fixture requirements

This proposal approves no fixture, filename, byte count or SHA-256. Exact
existing fixture hashes and GUI expectations remain owned by the
[manifest](../../fixtures/parser-corpus/manifest.md) and frozen expectation
files; they are not rewritten here. Future fixture work follows
[DEVELOPMENT.md](../../DEVELOPMENT.md#parser-fixture-rules),
[field-reliability.md](flp-intelligence-readiness/field-reliability.md) and
[gap-ledger.md](flp-intelligence-readiness/gap-ledger.md).

### Era-profile evidence matrix (preregistered roles)

| Era / saved-version family | Existing approved corpus evidence | Preregistered requirement for promotion |
| --- | --- | --- |
| FL 20 | None committed; F02 historical `not covered`; owner has existing FL 20 projects under PP-2 | Owner-supplied existing genuine FL 20 save(s) or explicitly approved minimized/sanitized derivative, supplied by the separate inventory thread without this slice searching the PC; owner-confirmed facts and frozen independent test-time oracle readings; no old FL Studio install; owner decision needed on GUI-expectation equivalence. |
| FL 21 (FL 22/23 version numbers skipped) | None committed; F03 historical `not covered`; owner has existing FL 21 projects under PP-2 | Same owner-existing genuine-save route as FL 20, with FL 21 saved-version family. No FL 22 or FL 23 fixture slot exists. |
| FL 2024 (major 24) | F01/F04/F05 at 24.1.0.4225; F07-F10 derived robustness controls | Approved genuine controls already supply the baseline, tempo-only and name-only roles for 24.1.0.4225. No new FLP is required for that exact profile's existing basic/text fields; any additional field role follows its own slice plan. |
| FL 2025 (major 25) | F06/F22 at 25.1.3.4922; FB4922-B/N/S/T; pending representative 25.2.4.5242 | Existing controls cover 25.1.3.4922 basic/text/duplicate/absence roles. Promotion of the 25.2.4.5242 representative needs genuine save(s) in that exact build, including its About/build identity and independently recorded GUI facts before byte inspection. |
| FL 2026 (major 26) | F11-F48 and FB5530 controls at 26.1.0.5530; pending representative 26.1.1.5547 | Existing corpus covers 26.1.0.5530 basic/text and qualified layouts. Promotion of the 26.1.1.5547 representative needs genuine save(s) in that exact build and independently recorded matching-build GUI facts before byte inspection. |
| FL 11.5 through 19 | None genuine | Not preregistered for promotion by this proposal; remains untested/unpromoted until an owner-approved genuine fixture exists. |
| FL 1 through 11.4 and UNKNOWN | None genuine; pre-11.5 encoding undecided | Never guessed or promoted; text stays `TEXT_ENCODING_UNVERIFIED`; unknown/future eras stay warning-only and unsupported for layout fields. |

Existing approved controls are preregistered only for their stated era-framing,
evidence, refusal and distinction roles. They do not promote an unrepresented
era or another build in the same era. Slice 5's proposed F49/F50 (FL 2024/2025
native generator) and F51/F52 (owner-existing FL 20/21 generator) slots remain
proposed only in slice 5 and are not approved or duplicated here. The
[registered cross-build candidate recipes](../research/cross-build-candidates-411.md)
CB25-B/T/N/S (25.2.4.5242) and CB26-B/T/N/S (26.1.1.5547) remain registered
but uncreated and untested; constructed bytes and CB26/CB25 tests prove walker
warnings only, not format compatibility. In particular, the event-172 escape
still awaits genuine CB25-B/CB26-B proof.

### Genuine era-representative fixture rules

Any future era-support fixture PR must satisfy all of the following before its
bytes or expectations enter the corpus:

1. **Preregister before creation or byte inspection.** Record privately the
   exact build/executable provenance and matching About confirmation where
   installed, baseline copy and hash, tempo/PPQ, exact GUI construction or
   owner-existing source, intended saved-version family, expected channel
   count/names, stored versus empty generator class, sample-reference presence
   or absence, expected field statuses/provenance and any refusal expectation.
   Parser or oracle output never sets expectations.
2. **Matching installed build route (24.1.0.4225, 25.1.3.4922, 26.1.0.5530
   and any acquired 25.2.4.5242 / 26.1.1.5547 representative).** Save once
   through the matching GUI from an independent approved baseline copy; record
   actual GUI facts before saving and before any byte/parser/oracle inspection;
   do not play the project. Sanitize narrowly, reopen the sanitized candidate
   in the matching build without saving or playback, and require all
   registered facts and hashes to remain unchanged.
3. **FL 20/FL 21 owner-existing route under PP-2.** No old FL Studio install
   is required or implied. The separate inventory thread supplies candidate
   files; the slice does not search the owner's PC. Use only an exact
   owner-approved file or an explicitly approved minimized/sanitized
   derivative after privacy review. Record owner-confirmed saved facts and
   frozen independent test-time oracle readings; do not claim a matching-build
   GUI reopen when no matching build exists. If a file lacks a distinct role
   needed by the checklist, qualify only the observed role or preregister
   another file; never synthesize a name or GUI claim.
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

Constructed in-memory rejection cases (wrong build/era/PPQ, header/channel
count disagreement, duplicate or contradictory markers, malformed/oversized
text, zero channels, pre-11.5 text, unknown era, limit exhaustion, spoofed
verified status) are required for implementation review but never qualify an
era, a build, a class or a field. Existing F07-F10 robustness derivatives keep
their existing roles for their represented build; they are not new-era
evidence.

## Decided 2026-12-16 (owner, per proposal recommendation)

Gui decided on 2026-12-16 20:28 BRT to use the proposal's recommendation for
the seven owner decisions:

1. **D1 scope:** Slice 6 is era support only. Sample resolution is deferred to
   separate later slices, one expansion per explicit grant and design review
   under PP-5.
2. **D2 promotion model:** Approved as proposed: a versioned capability with a
   written per-era checklist. Promoted results replace the experimental
   environment-flag path; provenance, warnings and older immutable snapshots
   are presented per PP-6. The flag stays off until the gate passes. No
   production activation, release distribution or Phase 3 acceptance is
   implied.
3. **D3 FL 20/FL 21 route:** Owner-existing genuine saves, no old FL Studio
   install; owner-confirmed facts plus frozen independent PyFLP/flpkit reads.
   The GUI-expectation equivalence question remains **OPEN**, and the slice-6
   design PR must present it explicitly.
4. **D4 representatives:** Owner-supplied existing saves are preferred per
   Gui's standing no-install rule. Matching-build acquisition/install is **NOT**
   authorized by this decision. The design PR must first check whether Gui's
   collection holds 25.2.4.5242 / 26.1.1.5547 saves. FL 22/FL 23 remain FL 21
   saves; no fabricated slots.
5. **D5 first promotion set:** Decided after fixture gates pass. PP-6 wording
   and display treatment are approved as proposed (manual data visually
   distinct; no extracted seal on an inference). Unqualified layout fields
   stay unsupported.
6. **D6 boundary:** No sample-resolution expansion is granted by slice 6.
   ADR-007/ADR-008 and the ephemeral/non-authoritative reports stay unchanged.
   Each future expansion needs its own explicit grant plus design review.
   FL Studio resolver semantics are never claimed.
7. **D7 evidence authorization:** Procedural authorization is granted in
   principle for future matching-build GUI windows, subject to the 30 GiB free
   reserve, explicit single cache ownership, preflight and evidence-retention
   rules. Each window is still scheduled explicitly.

## Owner grants and decisions still needed

All seven items below were decided or deferred by the owner on 2026-12-16; see
[Decided 2026-12-16 (owner, per proposal recommendation)](#decided-2026-12-16-owner-per-proposal-recommendation).
The original request text is retained below, each marked with its decision or
deferral pointer:

1. **Scope and order - decided (see D1 above):** confirm slice 6 covers
   era support only and sample resolution is deferred to separate later
   slice(s), one expansion per explicit grant and design review under PP-5.
   If the owner prefers sample resolution first, that is a different scope
   decision and still requires the separate expansion grant/design review.
2. **PP-1 promotion model - decided (see D2 above):** approve the versioned
   capability and written per-era checklist shape, including how promoted
   results replace the experimental environment flag and how per-field
   provenance, warnings and older immutable snapshots are presented. Confirm
   the flag remains off until the gate passes and promotion does not itself
   activate production parsing, release distribution or Phase 3 acceptance.
3. **PP-1/PP-2 expectation standard for FL 20/FL 21 - route decided;
   GUI-expectation equivalence remains OPEN (see D3 above):** decide whether
   owner-confirmed saved facts plus frozen independent test-time
   PyFLP/flpkit reads satisfy PP-1's "GUI expectations" when no old FL Studio
   install is available and the owner will not install one, or whether FL 20
   and FL 21 stay unpromoted until matching-build GUI evidence exists. Also
   approve which owner-existing candidate(s), exact files or sanitized
   derivatives may be used and their privacy scope.
4. **PP-2 pending representatives - decided (see D4 above):** decide how
   genuine saves for 25.2.4.5242 and 26.1.1.5547 are obtained (matching-build
   acquisition/install and GUI window versus owner-supplied existing genuine
   saves from those exact builds), authorize any needed
   acquisition/installation and matching-build evidence storage, and confirm
   FL 22/FL 23 remain FL 21 saves with no fabricated slots.
5. **First promotion set and checklist content - first promotion set deferred
   until after fixture gates pass; PP-6 wording/display treatment approved as
   proposed (see D5 above):** after the fixture gates pass, approve which era
   profiles and which existing fields are promoted first, confirm unqualified
   layout fields stay unsupported, and approve the (PP-6)
   status/provenance/confidence wording and display treatment for promoted,
   partial, unverified and inferred values. Manual data stays visually
   distinct; no extracted seal is placed on an inference.
6. **PP-5 sample-resolution boundary - decided (see D6 above):** confirm no
   sample-resolution expansion is granted by slice 6, ADR-007/ADR-008 and the
   current ephemeral/non-authoritative reports remain unchanged, and any
   future expansion (placeholder/environment mapping, external-folder grants,
   cloud/Drive resolution, search fallback, complete dependency availability
   or report persistence) needs its own explicit grant plus design review.
   Confirm the owner will never have FL Studio resolver semantics claimed, and
   choose later which single expansion, if any, receives the next separate
   grant/design review.
7. **Evidence and exclusive-window authorization - decided in principle; each
   window is still scheduled explicitly (see D7 above):** authorize the
   matching-build GUI window(s) for any new fixture creation/reopen and the
   private evidence location, subject to the 30 GiB free reserve, explicit
   single cache ownership, preflight and evidence-retention rules. This is a
   procedural grant for future fixture work, not needed for this documentation
   PR.

## Sample resolution deferred boundary and future prerequisites

The delivered sample-resolution behavior remains exactly as accepted and
merged: [ADR-007](../adr/007-sample-presence-boundary.md) explicit
metadata-only checks for eligible literal absolute paths inside the selected
enabled local-NTFS root, and [ADR-008](../adr/008-project-relative-sample-candidates.md)
same-root project-relative candidate checks delivered by PR348. Reports are
session-local, ephemeral and non-authoritative; `not_checked` never becomes a
missing-file warning; no resolved paths, raw OS errors, audio reads or
persistent index cross the boundary. The
[proposal history](phase3-next-slices-20261014/reference-resolution.md) and
[installed review](project-relative-installed-20261028/README.md) remain
unchanged.

If the owner chooses a later sample-resolution slice, each expansion is
separate (placeholders/environment variables, external-folder grants, cloud or
Drive resolution, search fallbacks, complete dependency availability, or
persistence). Every one needs an explicit grant, a design review and native
authority/threat and privacy reviews before implementation. The slice must
keep reports ephemeral and non-authoritative, keep renderer input to opaque
identifiers and fingerprints, add no audio read/playback/write and no
schema/snapshot/sync/telemetry persistence, and describe any result as
Fruitboard's stated rule rather than FL Studio's resolver unless an exact
build's independent GUI evidence supports that narrower claim.

A future sample-resolution compatibility claim also needs its own approved
fixture: a genuine save with the exact saved relative/placeholder/external
spelling and independent matching-build GUI evidence showing the base,
precedence and target actually loaded using a harmless controlled synthetic
sample, with no personal project or audio in CI. Constructed policy strings
and fake metadata ports prove policy only, never FL Studio semantics. An
app-defined rule still needs the owner to accept its exact base,
normalization, root-escape behavior and UI copy, with installed evidence
proving only Fruitboard's interpretation. Nothing in this proposal is such a
grant or approval.

## Acceptance criteria

### For this scope-proposal PR (docs-only)

1. Only
   `docs/review/pp3-slice-6-scope-proposal.md` is added; existing documents,
   open-PR files, approved FLP bytes, parser code, tests, CI, manifest and
   privacy allowlist are unchanged.
2. The proposal correctly records RM-2, PP-1, PP-2, PP-5 and PP-6 from the
   merged 2026-12-16 owner decisions: era support is recommended for slice 6;
   sample resolution is deferred and not granted; the experimental flag stays
   off; promotion is a versioned capability with a written per-era checklist;
   sample reports remain ephemeral/non-authoritative with separate grants and
   design review per expansion; FL Studio resolver semantics are never
   claimed.
3. No fixture, era promotion, compatibility claim, production activation or
   Phase 3 acceptance is implied. No personal paths, project data or private
   evidence are added.
4. Required checks pass: `pnpm privacy:check`, `pnpm lint:docs`,
   `pnpm lint:scripts`, repository Node policy tests and normal updated-head
   CI. No local build, Rust test, cache write, installed-app window or storage
   preflight is needed for this documentation change.

### For a future accepted slice-6 implementation/fixture PR

1. **Per-era fixture gate:** every promoted era profile has preregistered
   recipes, genuine representative save(s), expectations frozen before byte
   inspection, matching-build GUI evidence where a matching build exists or
   the owner-approved FL 20/FL 21 procedure as decided, sanitized reopen with
   unchanged hashes where applicable, bounded privacy review and exact owner
   approval of bytes and expectations before corpus addition. No fixture is
   fabricated, relabeled from another build, or qualified from oracle agreement
   alone. Existing fixture hashes remain unchanged.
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
   shown; `extracted` only for qualified stored text, `inferred` only with
   explicit method and confidence, absent records never become zero, text is
   never decoded outside a qualified UTF-16LE era, pre-11.5 text is never
   guessed, and opaque plugin state never enters logs, display or sync
   payloads.
5. **Strict validation and defense tests:** constructed rejection cases cover
   wrong build/era/PPQ, header/channel disagreement, missing/duplicate/
   contradictory records, unknown classes/types, malformed/oversized text,
   zero channels, pre-11.5 text, unknown era, limit failures and familiar-but-
   unqualified saves refused as non-zero. Any storage, validation, UI or
   installed slice keeps its own implementation review, accessibility states,
   native authority and evidence handoff; no later-phase scope is pulled in.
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

## Validation and handoff for this proposal

This is a documentation-only change. No local build, Rust test, fixture
generation, installed-app window, cache write or storage preflight is needed.
Required local checks are `pnpm privacy:check`, `pnpm lint:docs`,
`pnpm lint:scripts` and the repository Node tests; normal updated-head CI
remains the merge gate. Existing owner caches and retained evidence are not
modified, and no cleanup or rebuild cost is introduced. No approved FLP byte
is read, changed or added by this proposal.
