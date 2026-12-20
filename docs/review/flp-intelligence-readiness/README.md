# FLP intelligence readiness review

Status: **Review packet; budgets and Phase 3 exit are not accepted.**

Owner decisions 2026-12-16 (RM-2/RM-3) annotation: Phase 3 exit scope is
defined by RM-2 as the generic parser path (event walker plus era detection,
fail soft); the three exact builds 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530
are verified test fixtures only, not the exit scope, and era support, sample
resolution, arrangements/duration, MIDI, automation, and mixer-effects are
backlog slices, one field at a time with preregistered fixtures. Performance
budgets are targets for future validation, not certification; current
measurements are characterization only. The original "not accepted" and
pending wording below is kept as historical record. Full record:
[owner-decisions-20261216](../owner-decisions-20261216.md).

Updated status: 2026-11-16. Related issue:
[#259](https://github.com/guilhermebmichelin-create/fruitboard/issues/259).
Current source baseline: merged PR416, `341f449`. Earlier installed evidence
keeps its original source boundary; the metadata-read optimization does not
promote historical performance results.
The [current resource/checkpoint review](../phase3-qualification-306/README.md)
records complete installed scale/refusal checks and resource characterization.
The original review found omitted FL Studio CPU activity; its six reclassified passes remain withdrawn. The [October 14 repeat](../resource-repeat-20261014/README.md) records guarded worker observations, Explorer guard failures including an idle active-session attempt, and a close timeout after installed 1,000-entry preparation. A debugging repeat closed normally but did not explain that earlier failure. Installed resource windows and budget/phase decisions remain open. The [next-slice proposals](../phase3-next-slices-20261014/README.md) define further G3/G5/G6 work without accepting it.

Owner decision 2026-12-16 (RM-2/RM-3) annotation: installed resource windows
remain characterization only; performance budgets are targets for future
validation, not certification, and Phase 3 exit scope is defined by RM-2 (see
top annotation). The pending budget/phase wording above is superseded.
Historical application baseline: merged
[PR #261](https://github.com/guilhermebmichelin-create/fruitboard/pull/261),
`19b95362a66a82c91cba56fc8f2226c6ef899cc2` (tree identical to its tested head
`d32a6e358a6a91e3cc133dc3a3ce553334688690`).
Pattern delivery is merged PR264. The [earlier combined installed review](../installed-combined-265/README.md)
covers that integration plus the enlarged-text fix at source `e1e00c6`; it does
not promote earlier dated evidence or accept whole-app resource budgets.

## Owner summary

The development app can safely analyze selected local projects, retain saved
facts, explain missing or unsupported values, and group saved plugin references.
Its current evidence covers three exact saved FL Studio builds and a small
approved synthetic corpus. It supports ordinary project sizes, but that does
not establish support for every project or plugin.

The bounded development workflow is delivered. The broader Phase 3 roadmap is
not complete: saved pattern counts/names are integrated in issue #263, and PR285
adds explicit within-root sample metadata observations. Broader dependency
resolution, automation/MIDI, mixer effects/nested plugins, richer arrangements
and remaining resource qualification are gaps. Saved ordinary mixer record
counts/names are delivered by PR305. Keep development inside FLP intelligence; this
packet does not authorize Phase 4, production activation or public distribution.

Use the [field reliability matrix](field-reliability.md) to distinguish real
saved-file evidence from constructed tests and from fields visible in the app.
The [gap ledger](gap-ledger.md) records what remains and the next focused change.

The exact approved [F23 fixture](../../research/parser-automation-322-result.md)
adds independent GUI evidence of one saved automation clip with three points.
Its regression checks retain unsupported automation/Playlist interpretation.
The [issue #324 count research](../../research/parser-automation-counts-324-result.md)
confirms complete outer-event framing for F11/F23 but no qualified object,
placement, point-count or reference grammar. Automation extraction and Library
display remain separate future G6 steps.
The corpus now has fifty-eight files, including the four exact approved
[automation differentials](../../research/automation-differentials-324-result.md)
and the 2026-12-19 FL 21 promotion derivative
[`FIX-FL21-3914.flp`](../../../fixtures/parser-corpus/FIX-FL21-3914.flp) for
exact build `21.2.2.3914` (profile `FL21` version 1, five qualified fields;
see the [verification record](../pp3-slice-6-fl21-verification-20261219.md)).
Three approved [object/minimum-point examples](../../research/automation-objects-324-result.md)
add same-count/two-object evidence and a failed empty-curve attempt that retained
one point. Three approved [reorder/removal controls](../../research/automation-enumeration-324-result.md)
add controlled named-curve association and a genuine empty native clip set.
Strict recognition/rejection rules still need review before extraction.
No automation runtime field is delivered. PR376/378/380 deliver F24-F30's bounded
ordinary-note parser/storage/Library list. PR383 adds eight pilot fixtures;
merged PR396 promotes the six clean cases while retaining both negative controls.
Merged PR398 records seventeen passing installed cases and fixes narrow
enlarged-text readability at its exact source. Both final PR heads passed all
fifteen checks. PR348 delivered bounded same-root project-relative sample checks.
The owner deferred [additional-build experiments](../../research/cross-build-pilot-399.md)
on 2026-11-12. Existing-build controls pass; additional builds remain not tested.
Phase 3 continues with automation qualification under #324. The maintained field matrix supersedes older
next-step recommendations below; dated delivery/resource rows preserve their
original evidence boundaries.

## Delivered behavior and evidence

| Surface                                | Delivery reference         | Evidence and boundary                                                                                                                                                                                                                                                                   |
| -------------------------------------- | -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Read-only parser and authority         | PRs #224, #227, #231, #233 | [Parser contract](../../../crates/flp-parser/README.md), approved corpus, Windows/Linux supervision tests; exact builds and per-field restrictions remain.                                                                                                                              |
| Windows development packaging          | PR #235                    | [Installed lifecycle](../parser-packaging-234/README.md): fixed sibling, reuse, crash recovery, rejection, missing binary and reinstall; unsigned development identity.                                                                                                                 |
| Immutable metadata                     | PR #237                    | [Storage](../parser-metadata-236/README.md): bounded typed projection, source/publication fences, current/history distinction, atomic publication and rollback.                                                                                                                         |
| Durable native analysis                | PR #239                    | [Worker](../analysis-jobs-238/README.md): local NTFS held-source observations and independent hashes, lease/session fencing, bounded attempts, cancellation and recovery.                                                                                                               |
| Library scalar facts and channels      | PRs #241, #243             | [Facts](../library-project-details-240/README.md), [channels](../library-channels-242/README.md): authorized current results, explicit provenance, unsupported/older states.                                                                                                            |
| Analysis status and request controls   | PRs #245, #247             | [Status](../analysis-status-244/README.md), [requests](../analysis-request-246/README.md): durable attempt state, explicit Analyze/Retry, unchanged-input attempt limits.                                                                                                               |
| Saved sample and plugin references     | PRs #249, #251             | [Samples](../library-samples-248/README.md), [plugins](../library-plugins-250/README.md): inert saved text and coverage; no embedded target is opened.                                                                                                                                  |
| Installed Library workflow             | PR #253                    | [Installed record](../installed-library-details-252/README.md): real renderer/native/parser/storage, restart, source/root changes, unavailable parser, interrupted work and accessibility. Source is the earlier `2d5c769` boundary; not a current-head combined Explorer run.          |
| Ordinary-size analysis                 | PR #256                    | [Size policy](../analysis-size-255/README.md): 4,601,596/25,000,000/64 MiB constructed inputs, typed over-limit rejection, unchanged hashes; parser adapter 0.1.1.                                                                                                                      |
| Saved Plugin Explorer                  | PR #257                    | [Explorer](../plugin-explorer-254/README.md): exact provenance-aware groups, complete counts or limited state, bounded input/output, freshness and root isolation; native screenshots, not installed qualification.                                                                     |
| Native resource observations           | PRs #260, #261             | [Quiet before/after](../explorer-performance-259/README.md): full native Explorer plus serialization and real supervised worker; independent artifacts and source hashes. [Earlier characterization](../metadata-resources-258/README.md) retains its failed noise guard.               |
| Saved pattern counts and names         | PR #264                    | [Patterns](../library-patterns-263/README.md): typed validation, immutable projection, authorized display and backward reading; exact verified 2026 build only.                                                                                                                         |
| Current combined installed workflow    | Issue #265 / this review   | [Installed journey and text reflow](../installed-combined-265/README.md): fresh identity, scan/analysis/patterns/Explorer, restart/failure/root gates and a11y; narrow whole-app characterization, not approved resource/scale qualification.                                           |
| Bounded saved sample observations      | PRs #281, #283, #285       | [Explicit checks](../sample-presence-ui-284/README.md): policy, Windows attributes-only adapter and authorized ephemeral Library report. Eligible exact absolute paths inside the selected local NTFS root only; broader resolution remains open.                                       |
| Saved pattern note records             | PRs #291, #293, #295       | [Library delivery and installed qualification](../library-pattern-notes-294/README.md): approved F16 counts 3/2/4, F17 absent payload unavailable, strict validation, immutable projection, older-result states and authorized display. Exact 26.1.0.5530 initial content series only.  |
| Saved ordinary mixer records           | PRs #299, #301, #305       | [Application delivery and installed qualification](../library-mixer-inserts-304/README.md): approved F18-F21, sixteen ordinary positions, immutable selected storage, honest name/older-result states and Library display. Exact qualified layout only.                                 |
| Current resource and checkpoint review | Issue #306                 | [Current-source review](../phase3-qualification-306/README.md): genuine installed pipeline at 100/1,000/2,000 and 2,001 refusal; all current resource windows are characterization after the FL Studio guard correction. Resource qualification and budget/phase decisions remain open. |

These rows identify the relevant delivery PRs and current review, not every prerequisite.
The dated reports retain their original source and build boundaries. Current
CI tests code integration; it does not retrospectively rerun a historical
installed journey or expand GUI-verified compatibility.

## Phase 3 roadmap assessment

The [roadmap](../../../ROADMAP.md#phase-3-proposed-issues-and-prs) is broader
than the selected initial parser/development slice. A limited milestone review
must not be presented as the full phase exit.

| Proposed Phase 3 item                          | Current assessment                                                                       | Remaining acceptance work                                                                                                                  |
| ---------------------------------------------- | ---------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ |
| 1. Compatibility matrix and approved corpus    | Narrow corpus and tests; three verified builds plus promoted FL 21 21.2.2.3914           | Broader coverage: FL 20, other builds, absent tempo and zero-channel saves remain unverified.                                              |
| 2. Metadata normalization and provenance       | Selected facts have typed validation, immutable storage and honest display               | Broader project/arrangement fields and independent field ground truth.                                                                     |
| 3. Duration/bar estimates                      | Verified pattern-clip endpoint and explicitly low-confidence bars/nominal seconds        | Richer arrangements, audio clips, tempo automation and tails; no finished-song duration claim.                                             |
| 4. Channel/pattern/automation/MIDI summaries   | Channels, saved patterns and saved note-record counts displayed                          | Automation/MIDI remain absent; pattern/note support covers only the qualified exact 2026 build and ordering.                               |
| 5. Mixer/plugin normalization                  | Saved top-level plugin facts/classes and sixteen qualified ordinary mixer records        | Mixer effects, nested coverage, broader external VST identity and classification.                                                          |
| 6. Sample/reference resolution                 | Raw references and explicit ephemeral within-root NTFS metadata checks                   | Relative/placeholder/external/cloud resolution, relocation and complete dependency availability remain unqualified.                        |
| 7. Diagnostics/reparse UI                      | Fixed analysis states and explicit retry/reanalysis                                      | Broader compatibility/error qualification; no FLP modification or repair.                                                                  |
| 8. Plugin Explorer MVP                         | Delivered bounded saved-reference query and installed complete/refusal scale checks      | Richer representative reference matrix; installed-plugin discovery remains separate.                                                       |
| 9. Resource/error qualification and checkpoint | Historical native observations; current resource characterization after guard correction | Repeat all current native/installed resource windows with a complete guard; budgets and checkpoint remain open; scanner failures retained. |

## Performance decision to review

The [complete proposal](../explorer-performance-259/budget-proposal.md) defines
the timed boundaries, excluded work, process counters and narrow constructed
matrix. Its proposed warm p95 limits are:

- Explorer native command plus outer serialization: 200 ms.
- Native worker: 1,000 ms through 25 MB; 3,000 ms at the 64 MiB bound.
- Supervised parse request: 2,000 ms; the hard 10-second deadline is unchanged.
- Worker parent and parser, separately: each 128 MiB peak working set and
  128 MiB peak private commit. This is not full desktop/WebView2 memory.

Historical PR261 quiet results meet these candidates on their recorded matrix;
no target is accepted by this packet. At 2,000 Explorer entries, warm p95 was 104.06 ms
after optimization versus 332.56 ms before. Worker p95 was about 404 ms at
25 MB and 1,164 ms at 64 MiB. Ten measured warm samples per case are small
single-host observations; OS caches were not flushed. These are older source
boundaries, not current-head qualification.

The [2026-10-11 proposal](../phase3-qualification-306/budget-proposal.md)
adds explicit populated-launch, Explorer IPC/UI, mixer refresh and concurrent
whole-app memory candidates. [Current results](../phase3-qualification-306/README.md)
remain characterization throughout: review found active FL Studio omitted
from the CPU guard, invalidating six original quiet passes. Settled scan
boundaries do not establish host quietness. The final noisy native 2,000-entry
matrix measured 203.61 ms against proposed 200 ms. Obtain valid quiet native
and installed windows before performance conclusions; an old-source comparison
alone is not a controlled regression study. Budget/phase acceptance remains pending.

Owner decision 2026-12-16 (RM-3) annotation: performance budgets are targets
for future validation, not certification; current measurements are
characterization only. Phase 3 exit scope is defined by RM-2 (see top
annotation). The pending wording above is superseded.

Accepting these budgets would establish targets for future validation at these
boundaries. It would not approve overall app latency/memory, all real projects,
the scanner's older failures, or a Phase 3 exit. Record any approved decision
with its date, scope, explicit limitations and evidence; preserve the original
proposal and raw samples rather than rewriting historical results as accepted.

## Owner decisions and next work

Decisions are currently **pending**, including after merging this documentation:

1. Accept or revise the specific native and current whole-app test budgets.
2. Review the bounded development milestone with the listed limitations.
   This is separate from accepting the full Phase 3 exit.
3. Confirm the remaining Phase 3 scope and deliberate exclusions before any
   later-phase entry. No missing roadmap item is silently removed here.
   The [current checkpoint packet](../phase3-qualification-306/checkpoint.md)
   recommends continuing in Phase 3 and lists concrete remaining work.

Owner decisions 2026-12-16 (RM-2/RM-3) annotation: the pending framing above
is superseded. Phase 3 exit scope is defined by RM-2 as the generic parser
path (three exact builds are verified test fixtures only; era support, sample
resolution, arrangements/duration, MIDI, automation, and mixer-effects are
backlog slices, one field at a time with preregistered fixtures). Performance
budgets are targets for future validation, not certification; current
measurements are characterization only. Later-phase entry remains a separate
phase-gate decision. Full record:
[owner-decisions-20261216](../owner-decisions-20261216.md).

Issue #263 delivers [G2](../library-patterns-263/README.md): the already verified
2026 pattern count and names now pass through typed validation, immutable
persistence and the authorized Library view, using unchanged approved F13.
Issue #265 now covers the bounded fresh-identity installed workflow (G4), while
whole-app resource decisions remain open. Independently approved compatibility
fixtures (G3) remain needed. Saved note-record counts are now delivered through
PR291/293/295 with exact-build, registered F16/F17 expectations. The bounded
G6 mixer slice is now delivered through PR299/301/305:
[saved mixer insert counts and names](../library-mixer-inserts-304/README.md),
with approved genuine records, native validation, immutable projection and
authorized Library display. Effects/nested plugins and automation/MIDI remain open.
Keep production activation and later phases outside these changes.

Issue #267 begins G3 with [independent multi-Sampler GUI qualification](../../research/parser-multisampler-267-result.md).
It exposed invented numbered channel labels; the correction retains duplicate
`Sampler` defaults and distinguishes new results from immutable older numbered
inferences. The owner approved the exact F15 bytes and expectations on 2026-10-05;
PR268 includes its immutable fixture and read-only regression. Other
compatibility cases and the full Phase 3 checkpoint remain open.

Issue #319 adds an exact owner-approved FL 2025 case: cloning the original empty
Sampler twice yields three literal `Sampler` labels in the already-covered
25.1.3.4922 build. The [F22 result](../../research/parser-fl2025-multisampler-319-result.md)
records the approved hashes and limits. It adds one authoring path, not a saved
version; publication regressions and updated-head checks remain part of this
change. G3 and the full Phase 3 checkpoint remain open.

Issue #278 supplied the accepted [bounded sample presence design](../sample-presence-278/README.md)
for G5. It checks literal saved absolute paths only within the
selected qualified source root after an explicit action; unsupported references
remain unchecked. PR281/283/285 subsequently delivered the policy, Windows
metadata adapter and authorized ephemeral Library report under ADR-007.
Broader reference resolution remains open.

The [development checkpoint rule](../../../DEVELOPMENT.md#phase-review-checkpoint)
requires an explicit owner acceptance before a later phase starts. Approval or
merge of an implementation/docs PR alone is not that checkpoint decision.

## Current pattern integration and validation

Issue #263 changes application validation, projection and display on merged
PR262 (`7b6a7d1e0b0fe1e2e3fc8ebe5b5275e3d167db48`). Its
[review packet](../library-patterns-263/README.md) owns focused/default/native
checks, fresh-profile visual evidence and final-head CI. It does not rerun or
promote historical installed/performance evidence. Budget/phase decisions above
remain pending.

Owner decision 2026-12-16 (RM-2/RM-3) annotation: performance budgets are
targets for future validation, not certification; Phase 3 exit scope is
defined by RM-2 (see top annotation).

The [#265 installed review](../installed-combined-265/README.md) supplies current
combined scan/analysis/patterns/Explorer evidence, a Library enlarged-text fix
and an installed layout regression. Its default full check and real installed
results supplement PR264's unchanged native checks. Fresh final-head checks and
owner review remain required for this change; the seven-entry characterization
does not qualify representative FLPs, limit-scale UI or approved resource budgets.

## Historical documentation-only validation

The original PR262 packet changed documentation only. Application/corpus/lockfiles are
byte-identical to merged PR261, whose exact head passed all 15 checks, including
Windows enabled native features, packaging smoke and CodeQL. No local native
rebuild, installer, app launch, benchmark or profile operation is needed.
Run pinned documentation, privacy, script and repository Node policy checks;
fresh final-head PR CI remains required before review and manual merge.

The existing reusable validation cache remains owned by Codex `/root` and is
not written by this task. No new compiler cache or cleanup is introduced.
Private check logs, exact source/CI provenance and storage/cache handoff remain
outside Git and outside compiler caches. Earlier binaries, fixtures, databases
and reports must remain; no personal project or profile is read or changed.
