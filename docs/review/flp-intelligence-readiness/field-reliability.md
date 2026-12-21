# Maintained saved-field reliability matrix

Historical baseline: merged PR261, `19b95362a66a82c91cba56fc8f2226c6ef899cc2`.
Current source baseline is merged PR416, `341f449`; installed evidence below
retains its recorded source boundaries. The current matrix includes saved
patterns, notes, ordinary mixer records, separate sample-presence observations
and F23's GUI automation evidence without automation extraction. The 2026-10-31
fixture publication adds ordinary-note research evidence F24-F30. The subsequent
[parser/full-validation slice](../pattern-note-sequences-366/README.md) extracts
only that narrow ordinary-record subset. The [storage slice #377](../note-sequence-storage-377/README.md)
retains it in immutable snapshots with bounded backward-compatible reads;
[Library slice #379](../note-sequence-library-379/README.md) adds a typed,
authorized read-only note list; locked CI passed. The [installed follow-up #397](../installed-notes-397/README.md) records bounded verification and a narrow-text correction on its exact source.
PR383 published F31-F38's six clean pilot cases and two negative controls;
merged PR396 promotes the clean cases, and PR398 completes the bounded installed
follow-up. The owner deferred [additional-build experiments](../../research/cross-build-pilot-399.md)
on 2026-11-12; those builds remain not tested. Approved
[automation differentials](../../research/automation-differentials-324-result.md)
add F39-F42 as point/placement research without runtime automation extraction.
The approved [object/minimum-point examples](../../research/automation-objects-324-result.md)
add F43-F45: same-count, two-object and forced one-point observations.
The approved [reorder/removal controls](../../research/automation-enumeration-324-result.md)
add F46-F48: named curves follow reordered channels while numeric IDs change,
and a controlled empty native clip set survives reopening.
Updated: 2026-12-19. Historical ground truth and measured source boundaries
below are unchanged.
The 2026-12-19 FL 21 promotion registers `FL21` profile version 1 under
`era-profile-promotion-v1` for exact build `21.2.2.3914` only (see the
[verification record](../pp3-slice-6-fl21-verification-20261219.md), [approval packet](../../../fixtures/parser-corpus/FIXTURE_APPROVAL.md)
and [owner decisions](../owner-decisions-20261219.md)).
This records the opt-in Windows development composition, not production enablement
or full Phase 3 acceptance. Changes to extraction, validation, persistence,
display or corpus coverage must update this matrix in the same PR.

## Saved-build coverage

| Exact saved build  | Approved genuine-save derivatives                       | Independently checked coverage                                                                                                                                                                                                                                                                                                                                                                               |
| ------------------ | ------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| 24.1.0.4225        | F01/F04/F05                                             | Minimal Sampler, stored name, tempos 120/140/141 BPM and absent sample references.                                                                                                                                                                                                                                                                                                                           |
| 25.1.3.4922        | F06/F22                                                 | Minimal Sampler and one three-cloned-empty-Sampler path at 130 BPM; displayed default labels by labeled inference and absent sample references.                                                                                                                                                                                                                                                              |
| 26.1.0.5530        | F11/F12/F13/F14/F15/F16/F17/F18/F19/F20/F21/F23/F24-F38 | Minimal; explicit sample/name; patterns/placements; 3x Osc; cloned empty Samplers; note records/absence; one complete mixer section; F23 GUI shows one automation clip/three points, extraction unqualified; F24-F30 note comparisons plus eight pilot cases (six clean, two negative); bounded pilot values are promoted by PR396.                                                                          |
| 21.2.2.3914        | FIX-FL21-3914.flp (sanitized owner derivative)          | Promoted `FL21` profile v1 (`era-profile-promotion-v1`): `savedVersion`, `baseTempoBpm` 130, `channelCount` 10, stored synthetic `channelNames` and raw `sampleReferences` with absence states; no Sampler-default inference; layout/generator unsupported; no FL 21 GUI reopen claim (D3 Option A).                                                                                                         |
| FL Studio 20/21    | F02/F03 historical allocation not covered               | No runnable matching build; FL 21 has only the approved sanitized promotion derivative above. FL 20 remains unpromoted with no committed genuine-save fixture; no neighboring-build or era inheritance.                                                                                                                                                                                                      |
| Other saved builds | No approved row                                         | Parser core partially parses generically by era with a warning (see addendum below); at the app boundary unpromoted builds still discard/unsupported and neighboring builds never inherit persisted support. Experimental partial opt-in remains off by default and is not promotion.                                                                                                                        |

The [manifest](../../../fixtures/parser-corpus/manifest.md) owns approval,
provenance, license, expected values and SHA-256. Fifty-eight files are committed:
fifty-four sanitized genuine-save derivatives and four approved robustness derivatives.
F22-F48 and the FL 21 promotion derivative are included; all earlier fixture bytes remain unchanged. The
[adapter 0.1.5 slice](../note-pilot-395/README.md) promotes the six clean pilot
cases while preserving both negative controls. The three verified-build rows,
96-PPQ and one/two-Sampler restrictions remain; no generic value range is claimed.
F07-F10 exercise failure/partial handling; they add no saved-build coverage.

Addendum (generic parser, issue #399): the production parser core now walks
events generically with era detection from the saved-version string and
fails soft (warning + partial parse, per-field unsupported/unavailable) on
unverified builds instead of hard-refusing them; see the
[per-era report](../../research/generic-parser-era-report-399.md). Verified
builds keep identical field outputs. App reach is unchanged for unpromoted
builds: native validation discards unverified-build replies as typed
unsupported-version results, so no unverified eras are persisted or displayed
by the experimental path.

Addendum (FL 21 promotion, 2026-12-19): adapter 0.1.10 adds the explicit
versioned capability `era-profile-promotion-v1` in the parser descriptor and
an `eraProfile` marker on replies for the registered exact build `21.2.2.3914`.
Native validation accepts that exact profile by default without consulting
`FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS`, rejects missing/spoofed markers or
verified claims, records profile id/version/contract in snapshot provenance,
and keeps layout/generator fields unsupported. Existing verified-build outputs
and immutable older snapshots remain readable and unchanged; unpromoted FL 2024,
FL 2025, FL 2026, FL 20 and neighboring FL 21 builds gain no support.

F39-F42 extend the exact 26.1.0.5530 row above with independent two-/four-point,
repeated-placement and unplaced-object observations. F43-F45
add one observed two-object total of six points and extend the size/count
relationship to one point. The GUI refused an empty curve. F46-F48 strengthen
the controlled association and supply an observed empty object set. Adapter
0.1.6 uses the [bounded recognition rule](../../research/automation-recognizer-324.md)
for saved object and editable point totals. Target identity, general
absence-as-zero and explicit empty point lists remain unqualified.

## Field reliability and application reach

"App" below means typed validation, immutable persistence and current-result
Library display in `analysis-jobs`. A parser-only extension is not app support.
"Constructed" means defensive/formula tests with known synthetic values, not
additional FL Studio GUI ground truth. Status/provenance belongs to each field;
a complete parse does not make every field extracted or universally supported.

| Field                                        | Evidence and supported interpretation                                                                                                                                                                  | App reach                                                                                                                      | Important boundary                                                                                                                                                             |
| -------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Saved version/base BPM                       | GUI-checked exact builds/tempos above; [corpus tests](../../../crates/flp-parser/tests/corpus.rs)                                                                                                      | Stored and displayed                                                                                                           | Missing tempo is typed unavailable; genuine absent-tempo coverage is still missing.                                                                                            |
| Channel count                                | Header/event agreement; one-channel saves, two-channel F14 and three-channel F15/F22                                                                                                                   | Stored and displayed                                                                                                           | Constructed sparse/reordered IDs and inference cases test defenses; no approved zero-channel or large multi-channel fixture.                                                   |
| Editable channel names                       | Stored 2024/F12 names; labeled default Sampler inference; approved 2026 F15 (#267) and 2025 F22 (#319) three-Sampler clone cases                                                                       | Stored and displayed per channel                                                                                               | Names differ from instruments. New defaults repeat Sampler; old numbered snapshots explain reanalysis. F15/F22 qualify one clone path each in their exact builds.              |
| Channel generator names                      | F14: extracted 3x Osc; verified 2026 Sampler inferred; [generator record](../../research/parser-generator-200-result.md)                                                                               | Stored and displayed                                                                                                           | Only the exact 2026 build and verified classes; older builds/unknown classes stay unsupported.                                                                                 |
| Raw sample references                        | F12 explicitly stores the approved synthetic reference; other genuine saves have File `(none)`                                                                                                         | Stored and displayed as inert text                                                                                             | Does not establish existence, availability or missing dependency; no path resolution or audio read.                                                                            |
| Pattern count/names                          | F13: three distinct IDs/names, repeated placements do not inflate count; [pattern record](../../research/parser-pattern-count-184-result.md) and [tests](../../../crates/flp-parser/tests/patterns.rs) | Stored and displayed through bounded typed validation                                                                          | Exact 2026 build. Absent markers do not prove zero patterns; missing names retain an unavailable state.                                                                        |
| Pattern placements/end tick                  | F13's four 88-byte records and endpoint 1536; [playlist record](../../research/parser-playlist-188-result.md)                                                                                          | Endpoint stored/displayed; raw placement list used for validation, not retained/displayed                                      | Narrow verified layout. Other clip kinds, multiple arrangements, unknown pattern references and unsupported layouts do not become guessed lengths.                             |
| Pattern-span bars/nominal seconds            | Four-bar F13 endpoint; checked formula at 96 PPQ/4/4 and saved base BPM; [extent record](../../research/parser-extent-190-result.md)                                                                   | Stored and displayed as low-confidence inference                                                                               | Maximum clip end, not summed clips or rendered duration; no tempo automation, audio clips or tails.                                                                            |
| Embedded creation time/FL saved time counter | Existing corpus records plus constructed calendar/counter tests; [facts record](../../research/parser-project-facts-232.md)                                                                            | Stored and displayed                                                                                                           | No independent GUI ground truth for date/counter behavior. Creation timezone is unspecified-local; saved counter is not measured productive work.                              |
| File size/modified/filesystem-created time   | Native held-handle authority and independent source checks; filesystem creation optional                                                                                                               | Size/modified shown in Library; optional creation in details                                                                   | File creation differs from embedded creation. Details are saved facts matching a scanned observation, not continuous live inspection.                                          |
| Top-level plugin references                  | Verified built-in Sampler/3x Osc and bounded saved strings; recognized wrapper name/vendor handling has constructed tests                                                                              | Stored/displayed; Explorer groups exact name/class/vendor and provenance                                                       | No approved external VST wrapper fixture. No exhaustive mixer/nested coverage, installed-plugin inventory or plugin load. Empty coverage is not proof of no plugins.           |
| Saved pattern note records                   | Approved F16 counts 3/2/4, F17 omitted payload; PR291/293/295 and [installed delivery](../library-pattern-notes-294/README.md)                                                                         | Validated, immutably stored and displayed per pattern                                                                          | Exact 26.1.0.5530 initial content series; no explicit-zero qualification, raw notes, audible count or Playlist multiplication.                                                 |
| Saved ordinary-note sequences                | Approved F24-F30 and six clean F31-F38 pilot cases; [independent GUI result](../../research/parser-note-sequence-366-result.md), issue #366                                                            | Bounded parsing/storage and typed Library list; Installed review #397 at its recorded source; updated-head CI remains required | Exact build/96 PPQ, discrete observed values and one/two-Sampler subset. Both pilot negative controls remain refused; no general conversion, sparse IDs, slides/steps or MIDI. |
| Saved mixer insert records                   | Approved F18-F21, PR299/301 and [application slice #304](../library-mixer-inserts-304/README.md)                                                                                                       | Validated, immutably stored and displayed                                                                                      | Exact complete 26.1.0.5530 layout only: sixteen ordinary positions; no usage/audibility, effects, routing, sparse layouts or persistent IDs.                                   |
| Saved Automation Clip counts                 | F11, F23 and F39–F48 GUI controls; [bounded recognizer](../../research/automation-recognizer-324.md)                                                                                                   | Validated, stored in immutable snapshots and displayed in Project Details. Older snapshots omit the field.                     | Exact 26.1.0.5530 / 96 PPQ layout. Zero requires a complete empty-set layout. Playlist placements, targets and curve semantics remain unsupported.                             |
| MIDI summaries                               | No qualified evidence; raw-MIDI slice retired 2026-12-20 (0/6 slots qualifying in `26.2.2.5885`)                                                                                                       | No summary advertised or emitted                                                                                               | Raw-MIDI retired; [event-automation/plugin summaries](../event-automation-plugin-summaries/README.md) is a new preregistration for review.                                     |
| Ephemeral sample metadata observations       | ADR-007/PR285; actual NTFS rights/race and authorized-host tests, installed constructed host mapping plus unchanged F12 outside-root/F15 no-reference cases                                            | Explicit Library checks in `analysis-jobs`; no persisted availability                                                          | Eligible absolute paths and bounded project-relative candidates in the selected local NTFS root; metadata only, no complete FL Studio resolution.                              |

The [saved pattern note-count proposal](../pattern-notes-288/README.md), #288,
starts a narrow G6 scope with preregistered fixture and native authority reviews.
Its [fixture slice #290](../../research/parser-pattern-notes-290-result.md)
adds owner-approved F16/F17 expectations: A/B/C contain 3/2/4 records; the named
empty pattern omits note data. Exact-build GUI/byte qualification is complete
for the demonstrated ordering, with no explicit-zero payload qualification.
Issue #292 delivers bounded parser extraction and full typed validation of saved
record counts for this exact build/order, with approved counts 3/2/4 and absent
F17 kept unavailable. [Parser tests](../../../crates/flp-parser/tests/pattern_notes.rs)
cover limits/ambiguity; [native validation tests](../../../crates/flp-parser/tests/pattern_note_validation.rs)
reject malformed advertised data. [PR295 / issue #294](../library-pattern-notes-294/README.md)
delivers immutable count/state persistence and per-pattern Library display, with
older-result explanations, strict matching-ID/limit checks and existing source
freshness fences. [Mixer insert design #296](../mixer-inserts-296/README.md)
now has approved F18-F21 evidence in PR299 and bounded parsing/full validation
in PR301. [Application slice #304](../library-mixer-inserts-304/README.md) adds
immutable storage and authorized display with independent installed validation.
Only the complete qualified sixteen-ordinary-record layout is supported;
broader mixer effects/nested plugins and automation/MIDI summaries remain open.

## Tests and independent checks

G5's [sample presence design](../sample-presence-278/README.md), issue #278,
was accepted in PR279 for a separate ephemeral within-root metadata report.
The [policy slice #280](../sample-presence-policy-280/README.md) implements an
inactive library with injected-port tests, merged in PR281. The
[Windows slice #282](../sample-presence-windows-282/README.md) adds a metadata
adapter and actual NTFS rights/race tests, merged as PR283. The
[app slice #284](../sample-presence-ui-284/README.md), merged as PR285, adds
authorized ephemeral observations for eligible exact paths inside the selected
local NTFS root: present/not-found when checked, not-checked and no-reference.
Saved reference provenance remains unchanged and raw sample text stays inert.
PR348 delivers bounded same-root project-relative candidates. Placeholder/external-folder/cloud resolution remains unqualified.

Issue #267 [qualifies approved three-Sampler F15](../../research/parser-multisampler-267-result.md)
in the exact 2026 build. Duplicate GUI labels refute the old assumption that
unstored later labels should be numbered. New results retain literal `Sampler`
defaults with labeled inference; old immutable numbered results stay readable
with an explanation to reanalyze. The owner approved the exact F15 bytes and
registered expectations on 2026-10-05. The corpus table includes this clone path;
the exact supported builds remain unchanged.

The ordinary [parser tests](../../../crates/flp-parser/tests/) exercise corpus,
patterns, generators, playlist, project facts, authorization, supervision and
resource limits. The [full typed projection](../../../crates/flp-parser/src/validation/project_facts.rs),
[private persisted projection](../../../crates/storage-sqlite/src/metadata/payload.rs)
and [details projection](../../../apps/desktop/src-tauri/src/foundation/project_details.rs)
define the application reach in the table. Unknown/unvalidated JSON does not
gain authority merely because a parser returned it.

The [installed Library record](../installed-library-details-252/README.md)
checks approved known values through real native components, plus recovery and
inert display. It predates the latest Explorer/size changes; retain that exact
source boundary. Constructed 25 MB/64 MiB opaque-state inputs and repeated
Sampler Explorer entries characterize size/resource policies, not diverse
plugin compatibility or new independent per-field ground truth.

Future fixture work needs preregistered expected values, matching-build GUI
inspection, exact sanitation/digest/privacy approval and unchanged-byte checks
under [the fixture rules](../../../DEVELOPMENT.md#parser-fixture-rules).
Do not change approved corpus bytes, substitute parser output for ground truth,
or enumerate the owner's personal project roots to fill a coverage row.

---

## Annotations — 2026-12-12: generic .flp parser direction (docs-only)

> These notes annotate the text above; they do not replace or rewrite it.
> The original wording is kept intact. Each quoted passage is followed by its
> annotation, labelled `[OUTDATED]`, `[OUTDATED FRAMING — FACT STILL TRUE]`,
> `[STILL CURRENT]`, `[GAP — NOTE TO ADD]` or `[DECISION — APPROVED 2026-12-11]`.
>
> Decision record: [../../research/decision-generic-parser.md](../../research/decision-generic-parser.md) — Gui's 2026-12-11
> decision for a generic event walker + era detection, failing soft (warn +
> partial parse) on unknown builds instead of the hard `UNSUPPORTED_SAVED_VERSION`
> refusal.
>
> Research cited: deep research on generic .flp parser feasibility (Dec 2026);
> pyflp-community 2.3.0; flpkit 0.9.0; <https://fileformats.org/audio/music-project/flp/>.
> The Wit FL25 keystream claim is marked UNVERIFIED wherever it appears; era
> boundaries the sources disagree on are marked "detect from the file", not
> stated as fact.

### 1. Saved-build coverage — "Other saved builds" row

**ORIGINAL (verbatim):**

> | Other saved builds | No approved row | Typed `UNSUPPORTED_SAVED_VERSION`; neighboring build numbers do not inherit support. |

**ANNOTATION — `[OUTDATED FRAMING — FACT STILL TRUE]`:**

- The fact is still true today: there is no approved row for other builds,
  and the production parser returns `UNSUPPORTED_SAVED_VERSION` for them.
- The rule "neighboring build numbers do not inherit support" is outdated
  under the era model. Current finding: breaking changes are era-banded
  (~8 eras in 27 years), so once an era's framing is verified on a genuine
  save, builds **inside that verified era inherit the era's framing** —
  field support still stays per-field and per-evidence. The rule as written
  remains in force until an era is qualified; this annotation proposes the
  replacement rule, it does not enact it.
- Sources: research report §2 (era table); <https://fileformats.org/audio/music-project/flp/>

---

### 2. Allowlist sentence (section "Saved-build coverage", after the table)

**ORIGINAL (verbatim):**

> The three-build allowlist, 96-PPQ and one/two-Sampler restrictions remain; no
> generic value range is claimed.

**ANNOTATION — `[OUTDATED FRAMING — FACT STILL TRUE]`:**

- The restrictions themselves remain in force in production (three builds,
  96 PPQ, one/two-Sampler subset). What is outdated is presenting the
  allowlist as the shape of the work: it is a **provisional safety
  constraint, not a property of the format**. The format envelope (`FLhd`
  14 B + `FLdt` event stream) is unchanged since the late 1990s; most new FL
  versions only add skippable events.
- Source: research report §2.

---

### 3. Deferred #399 experiments line

**ORIGINAL (verbatim):**

> The owner deferred [additional-build experiments](../../research/cross-build-pilot-399.md)
> on 2026-11-12; those builds remain not tested.

**ANNOTATION — `[STILL CURRENT]` (fact), with a scoping note:**

- Still true: the experiments have not run and the builds remain not tested.
- Scoping note: the deferred work is now re-scoped **era-first, not
  build-first** (see `../../research/cross-build-pilot-399.md`). The two
  registered candidates (26.1.1.5547 and 25.2.4.5242) become the first
  **era representatives** (FL 2026 era and FL 2025 era), not one-off
  additional builds.

---

### 4. Field table — automation row (lead, not a change)

**ORIGINAL (verbatim, row "Saved Automation Clip counts", boundary column):**

> Exact 26.1.0.5530 / 96 PPQ layout. Zero requires a complete empty-set layout.
> Playlist placements, targets and curve semantics remain unsupported.

**ANNOTATION — `[STILL CURRENT]` + `[GAP — NOTE TO ADD]` (lead for #324):**

- The boundary is still accurate.
- Lead to note: flpkit reports automation clip **points** as decodable
  (delta-encoded f64, verified point-identical to PyFLP across 1,100 blobs),
  while creating a new automation clip is out of scope until the target-link
  bytes are decoded. That is a lead for #324, not a qualified Fruitboard
  grammar. Source: research report §4; <https://pypi.org/project/flpkit/> ;
  already noted in `docs/research/flp-version-literature-399.md`.

---

### 5. Plugin-state row — missing from the matrix

**ANNOTATION — `[GAP — NOTE TO ADD]`:**

- The matrix has no row for plugin state. Add as a note: saved plugin state
  (event 0xD5 / Fruitboard event 213) is **opaque by design, not a gap to
  close** — per-plugin layout (VST chunks, zlib native presets, fixed structs
  for simple natives); carried as opaque bytes with only identity/name/path
  exposed. The current "skipped by checked lengths" behavior is the policy.
  Sources: research report §4; <https://github.com/sep-lab/wit/blob/HEAD/docs/FORMATS.md>
- Related: the "Top-level plugin references" row ("No approved external VST
  wrapper fixture") is `[STILL CURRENT]`; note that for VSTs the Fruity
  Wrapper exposes name, vendor, DLL path and FourCC/GUID generically —
  identities are parseable, parameters are not. Source: research report §4.

---

### 6. Fixture-work rules (end of doc)

**ORIGINAL (verbatim):**

> Future fixture work needs preregistered expected values, matching-build GUI
> inspection, exact sanitation/digest/privacy approval and unchanged-byte checks
> under [the fixture rules](../../../DEVELOPMENT.md#parser-fixture-rules).

**ANNOTATION — `[STILL CURRENT]`:**

- Unchanged by the research. Era fixtures follow exactly the same rules:
  preregistered expected values, matching-build GUI inspection, sanitation /
  digest / privacy approval, unchanged-byte checks. The only change is
  **which** fixtures are collected first: one ground-truth set per era
  (empty, notes, playlist, markers, mixer) instead of one set per exact
  build. Source: research report §Summary (practical path, item 3).

---

### 7. Proposed new section (note, not a rewrite)

**ANNOTATION — `[GAP — NOTE TO ADD]`:**

> Proposed addition (draft 2026-12-12, unqualified): an "Era coverage"
> section beside "Saved-build coverage", listing the ~8 format eras
> (FL 1–5, 6–8, 9–11.4, 11.5–12, 20, 21, 2024/2025, 2026) with status
> "not tested" for each and what would qualify it (one genuine save per era
> \+ oracle differential). The existing three-build table stays as the
> verified baseline; the era section records the direction of travel, not
> a support claim.

---

## Addendum — 2026-12-13: experimental promotion of unverified partials (issue #399)

Status: **implemented behind an explicit opt-in flag, off by default.**
No genuine saves for 26.1.1.5547 or 25.2.4.5242 exist yet; nothing below is
proven with a real file from either build.

With `FRUITBOARD_EXPERIMENTAL_UNVERIFIED_BUILDS=1`, native validation
accepts fail-soft partials from the two eras that have a genuine-save
representative in the corpus (FL2024–2025, profile 25.1.3.4922; FL2026,
profile 26.1.0.5530) instead of discarding them. With the flag unset the
behavior is byte-identical to before: every unverified reply is discarded
as a typed unsupported-version result.

- Each retained field carries provenance: verified (verified builds only),
  partial (a value read from an unverified build of a known era), or
  unverified (withheld, never invented). Empty generator slots never
  inherit the qualified-build Sampler default on unverified builds; that
  inference is demoted to absent.
- Promoted snapshots persist with a stored provenance signal
  (`unverified-partial`, saved era, warning, representative profile) and
  project as outcome partial. Verified snapshots keep byte-identical
  payloads and projections: the signal is absent, never `"verified"`.
- Project details show promoted facts with per-field partial/unverified
  badges plus a visible era/build warning banner. Unknown eras, missing
  warnings, spoofed `buildVerified` and mismatched era/profile pairs are
  rejected, never displayed.
- Library rows for promoted snapshots read as analyzed/partial through the
  existing outcome; the trust level is visible only in project details.
  Plugin state stays opaque by design.

Constructed-byte coverage only (test files mark every case as
constructed): the CB26/CB25 collection matrix (B/T/N/S per build) is
exercised over built bytes — discard with the flag off, promotion with
warning and provenance with the flag on, generator demotion, unknown-era
discard, spoof rejection, and verified-build identity with and without the
flag. Genuine-save proof waits on the eight uncollected CB26/CB25 cases.

---

## Annotations — 2026-12-13: event-172 escape and the 11.5 text boundary

> These notes annotate the era report's open items
> ([generic-parser-era-report-399.md](../../research/generic-parser-era-report-399.md),
> "Still unsupported / open"); the original wording there is kept intact
> and quoted here. Full evidence is in that report's 2026-12-13
> annotations. Nothing below changes the experimental flag, validation,
> storage or display; the verified-build field outputs are unchanged.

### 8. Event 172 — escape, not a width

**ORIGINAL (verbatim, era report open list):**

> Event-172 width ambiguity (literature: 3-byte vs flpkit 1-byte for
> FL 2026) — the corpus-qualified 3-byte rule is kept in one place
> (`era::event172_width`) until a genuine FL 25.2/26 save settles it.

**ANNOTATION — `[RESOLVED 2026-12-13]`:**

- From FL 25.2.3 (first known file 25.2.3.5164) event 172 is an escape
  byte for a four-byte extended ID whose top nibble sizes the payload
  (`0x0` byte, `0x4` word, `0x8` dword, `0xC` variable-length). Neither
  the 3-byte reading (flpdiff/ts-flp; Fruitboard's former corpus rule)
  nor flpkit's 1-byte FL2026 override is the format: both re-read the
  remaining ID bytes as phantom events and land on the next real event
  only by accident on the known IDs (`0xC0000101` banner, `0x100`
  byte flag). pyflp-community 2.3.0 implements the escape;
  fileformats.org records the same reading from FL Studio 2026's own
  loader; PyFLP PR #208 demonstrates the classic 4-byte desync on a
  genuine FL 26.1.6 project.
- The parser now gates on the (major, minor, patch) tuple
  `>= (25, 2, 3)` (`era::event172_framing`); earlier eras keep the
  classic 4-byte dword framing. Read-only corpus scan: only genuine
  26.1.0.5530 files contain boundary 172 (banner + `0x100` each), so
  their raw `eventCount` drops by exactly two per file while every
  extracted field output — and therefore every stored snapshot — is
  unchanged (corpus suite passes as before).
- Still pending genuine proof, per case: **CB25-B** for the exact
  25.2.4.5242 Windows build and **CB26-B** for 26.1.1.5547; the T/N/S
  variants add field evidence after the escape, not framing evidence.

---

### 9. Text boundary at FL 11.5

**ORIGINAL (verbatim, era report open list):**

> Pre-FL11.5 text decoding (single-byte encoding not documented here).

**ANNOTATION — `[RESOLVED AS THE IMPLEMENTED BOUNDARY 2026-12-13]`:**

- Both reference oracles switch text to UTF-16LE at exactly
  (major, minor) `>= (11, 5)` (pyflp-community and flpkit); earlier
  PyFLP evidence (issue #65: UTF-16 in 11.5 plugin presets) is why the
  boundary sits at 11.5 rather than the originally assumed 12.0, and
  no later era switches back. Fruitboard already keyed the switch
  there, so this changes no parser behavior; constructed tests now pin
  11.4 vs 11.5 per era.
- The boundary is oracle-corroborated, not genuine-proven for an
  FL 11.5.0 project save: fileformats.org marks the placement
  inferred, other readers sit at 11 or 12, and no examined project
  covers 11.5–12.2. No CB26/CB25 case can settle it (both builds are
  far above any candidate boundary); a genuine FL 11.4.x / 11.5.x
  save pair outside the #462 package would.
- Pre-11.5 text remains undecoded by design: single-byte storage is
  settled, its code page is not (flpkit reads Latin-1, PyFLP ASCII);
  fields stay `TEXT_ENCODING_UNVERIFIED` instead of guessing.
