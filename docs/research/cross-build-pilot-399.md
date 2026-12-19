# Cross-build parser pilot and baseline controls

Issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399).
Prepared against merged `c6527c562a5799a7c6e6be06707216d53e391f4e`.
Status: **Existing-build baseline passes; additional-build experiment has not
started. Exact candidate builds and genuine saves remain prerequisite inputs.**

## What is complete

PR396 promotes the independently qualified ordinary-note pilot values and PR398
records the installed workflow and narrow enlarged-text correction. Those
changes are merged. Their [installed review](../review/installed-notes-397/README.md)
passes seventeen cases on its recorded source; 437 client tests passed. The
default desktop did not activate automatic parsing at this baseline. Gui later
approved default activation on 2026-12-19; this does not complete the parser or
accept Phase 3. See the [owner decision](../review/owner-decisions-20261219.md).

The parser covers selected saved facts in three exact builds: 24.1.0.4225,
25.1.3.4922 and 26.1.0.5530. Per-field restrictions remain in the
[maintained matrix](../review/flp-intelligence-readiness/field-reliability.md).
Additional builds, automation/MIDI, richer mixer/arrangement interpretation,
broader dependency resolution and resource qualification remain unfinished.

## Executable baseline

The [control specification](../../research/cross-build-controls.json) freezes
four already approved genuine-save derivatives before any new-build experiment:

| Control | Exact saved build | Independently recorded facts                                                                |
| ------- | ----------------- | ------------------------------------------------------------------------------------------- |
| F01     | 24.1.0.4225       | 120 BPM; one Sampler; no stored sample reference                                            |
| F06     | 25.1.3.4922       | 130 BPM; one Sampler; no stored sample reference                                            |
| F11     | 26.1.0.5530       | 130 BPM; one Sampler; no stored sample reference                                            |
| F12     | 26.1.0.5530       | 137 BPM; one channel named Fixture Sample A; exact approved synthetic sample-reference text |

The [manifest](../../fixtures/parser-corpus/manifest.md) owns the existing GUI
observations, privacy approvals and hashes. Existing parser contracts/tests
establish field status: F06/F11 default labels are inferred, not extracted;
absent reference text remains unavailable, never an empty or zero value.
These four controls do not replace the complete 36-file regression corpus.

Run the dependency-free Node tool using the pinned runtime and an independently
retained parser with known build provenance:

```text
node scripts/research-cross-build-baseline.mjs --parser <retained-parser.exe> --sha256 <expected-lowercase-sha256>
```

The tool reads only the four fixed corpus files. It accepts no project path,
candidate manifest or version override. It checks exact lengths/hashes before
launch, supplies only the fixed corpus root as native authority, and verifies
the native result fingerprint plus independently reread bytes/identity/time
after each child and after the entire run. Each parser process gets one normal
protocol request, EOF, a ten-second limit, a 256 KiB output bound and a 64 KiB
accepted stderr limit. Process failures produce a fixed diagnostic and no
qualifying report. The supplied executable hash is verified before/after; a hash
identifies bytes but does not independently prove their build source.

The report distinguishes matched extracted values, matched inferences, matched
unavailable fields, mismatches, policy-blocked versions, unsupported layouts and
failures. An overall complete parse cannot hide a mismatching field. Process
text, arbitrary returned values/reasons and local paths are not echoed; reports
include only known expectations and classifications. A mismatch needs separate
private inspection before drawing a format conclusion.

The [baseline result](cross-build-baseline-399.json) passes all **four controls /
twenty field comparisons**. The retained parser SHA-256 is
`329860b011bf48ad3390335bbabc20d09bac5a19dad9f513316a07fd8a899d66`, built at
`1de0a6c4329ce5da1fffa7cc3a977f7d51ae1f31`. Its parser crate, Cargo manifest/lock
and toolchain inputs match the merged baseline above. The previous build receipt
and independent binary remain private; no native rebuild was needed. The initial
runner request used an incorrect fingerprint key and was rejected without a
report; that runner-only error was corrected before this successful run.

This is an existing-build control pass, **not new-build compatibility evidence**.
It performs no allowlist bypass, writes no FLP and does not store/display results
in the application. No new fixture, capability, schema or support row is added.

## Next experiment registration

The [shared-decoder research probe](shared-decoder-research-401.md) now supplies
the isolated experimental decoder entry point. It is feature-gated, keeps the
production parser strict, and compares explicit framing hypotheses on the four
approved controls. Genuine additional-build files and independent expectations
remain pending; this tooling adds no supported version row.

The [supervised field comparison](cross-build-probe-409.md) now validates the
fixed probe's complete output and compares all twelve hypotheses against the
registered independent expectations. It reproduces the F11/F12 framing
ambiguity without choosing a width. Additional-build inputs remain pending.

The [public version-comparison survey](flp-version-literature-399.md) identifies
existing research and release information. It prioritizes the 25.2.4 release
line and an adjacent 26.1.x release for investigation; exact runnable builds
remain unverified. The owner does not need to supply versions from memory for
literature and format analysis to continue.

After merged PR410, [the exact Windows candidate registration](cross-build-candidates-411.md)
identifies 26.1.1.5547 and 25.2.4.5242 in Image-Line's official archive and freezes
eight equivalent-save recipes and a separate observation sheet. Archive listings
are verified; acquisition, About confirmation, genuine saves and independent
expectations are not collected. Downloads require sign-in, and local capacity
remains below the 30 GiB fixture/build reserve.

The owner's cross-build workstream specifies two additional lawfully runnable
builds: an adjacent build and, where available, one near the known event-172
width transition. The archive-listed exact candidates below require matching
program/About confirmation before experimentation. The format-transition
hypothesis in existing code is not an independently qualified version family.

| Candidate role                  | Exact build                                        | Current state |
| ------------------------------- | -------------------------------------------------- | ------------- |
| Adjacent to a represented build | Windows 26.1.1.5547; archive-listed, About pending | Not tested    |
| Near a format transition        | Windows 25.2.4.5242; archive-listed, About pending | Not tested    |

For each available candidate, complete the following before inspecting events:

1. Pin the parser/harness source and binary hashes, exact About build, lawful
   availability, recipe and observation sheet. Record unavailable programs as
   not tested. Do not relabel an existing supported build as an additional one.
2. Create the same disposable Empty-template project in the matching build:
   130 BPM, one empty built-in Sampler explicitly named `Compatibility Sampler`,
   File `(none)`, and no notes, Playlist clips, recording or external plugin.
   Register expected version, base tempo, channel count/name and absence of a
   sample-reference string from the GUI before parser inspection.
3. Register controlled variants separately: 131 BPM only; a different explicit
   channel name only; then a generated-silence sample-reference case with exact
   GUI-confirmed inert text. Preserve any unexpected GUI result and reassess the
   recipe before looking at bytes. Default-label inference is a separate case.
4. Independently preserve raw saves, sanitize under existing fixture rules,
   reopen candidates in the matching build without saving, verify exact GUI
   values and unchanged hashes, and obtain exact-byte/expectation approval
   before public inclusion. No personal project is a substitute.
5. Record current production refusals as policy-blocked, not proof of a format
   incompatibility. Any experimental shared-decoder bypass needs a separate
   reviewed research harness and locked genuine-save expectations; no production
   override or patched version string belongs in this runner.
6. Compare each field with the independent observations and document framing,
   payload and semantic differences. Patterns, notes, Playlist, mixer and plugins
   are separate groups. Do not infer support for intervening builds from two
   passing endpoints or promote research output directly into stored app facts.

Exit: publish a reproducible per-field report recommending retention of the
current boundary, selected support expansion or specific further research.
Production extraction/validation/persistence/Library changes require their own
implementation and genuine corpus regressions. This stage can finish with an
honest not-tested outcome when matching programs are unavailable.

## Validation and storage

Owned primary-checkout files are the fixed research specification, Node runner,
comparison helper, defensive tests and matching research/readiness documents.
No Rust, client, protocol or fixture byte changes are included. Required local
checks are Node tests, script syntax, scoped formatting/Markdown, privacy and
whitespace; normal full updated-head PR CI remains required. Merged CI applies
only to unchanged application code. The baseline uses the retained binary above.

No local compiler cache or installed host window is needed. Owner `/root`
preserves the primary `target` and existing reusable `desktop-feature-tests`
validation cache. Absolute paths, provenance, source equivalence, corpus hashes,
failed/successful receipts and current capacity remain in the private
`cross-build-pilot-20261104` handoff outside compiler caches. Maintain the 30 GiB
reserve after the small evidence allowance; future builds require new explicit
four-path preflights and an exclusive cache window. No cleanup, new compiler
cache or additional rebuild cost is introduced. Preserve owner planning drafts
and all prior evidence.

---

## Annotations — 2026-12-12: generic .flp parser direction (docs-only)

> These notes annotate the text above; they do not replace or rewrite it.
> The original wording is kept intact. Each quoted passage is followed by its
> annotation, labelled `[OUTDATED]`, `[OUTDATED FRAMING — FACT STILL TRUE]`,
> `[STILL CURRENT]`, `[GAP — NOTE TO ADD]` or `[DECISION — APPROVED 2026-12-11]`.
>
> Decision record: [decision-generic-parser.md](decision-generic-parser.md) — Gui's 2026-12-11
> decision for a generic event walker + era detection, failing soft (warn +
> partial parse) on unknown builds instead of the hard `UNSUPPORTED_SAVED_VERSION`
> refusal.
>
> Research cited: deep research on generic .flp parser feasibility (Dec 2026);
> pyflp-community 2.3.0; flpkit 0.9.0; <https://fileformats.org/audio/music-project/flp/>.
> The Wit FL25 keystream claim is marked UNVERIFIED wherever it appears; era
> boundaries the sources disagree on are marked "detect from the file", not
> stated as fact.

### 1. Status line

**ORIGINAL (verbatim):**

> Status: **Existing-build baseline passes; additional-build experiment has not
> started. Exact candidate builds and genuine saves remain prerequisite inputs.**

**ANNOTATION — `[STILL CURRENT]` (fact), with a scoping note:**

- Still true: the baseline (four controls / twenty field comparisons) passes
  and the additional-build experiment has not started.
- Scoping note: the experiment is now re-scoped **era-first**. The "exact
  candidate builds" below become the first **era representatives** rather
  than one-off additional builds (see annotation 3).

---

### 2. Three-build coverage paragraph

**ORIGINAL (verbatim):**

> The parser covers selected saved facts in three exact builds: 24.1.0.4225,
> 25.1.3.4922 and 26.1.0.5530. Per-field restrictions remain in the
> [maintained matrix](../review/flp-intelligence-readiness/field-reliability.md).
> Additional builds, automation/MIDI, richer mixer/arrangement interpretation,
> broader dependency resolution and resource qualification remain unfinished.

**ANNOTATION — `[STILL CURRENT]` (fact):**

- Still accurate as a statement of current coverage. The annotation to add
  beside it: the 3-build boundary is a **provisional safety constraint, not
  a property of the format** — breaking changes are era-banded (~8 eras in
  27 years). Source: research report §2; <https://fileformats.org/audio/music-project/flp/>

---

### 3. Candidate table (section "Next experiment registration")

**ORIGINAL (verbatim):**

> | Candidate role                  | Exact build                                        | Current state |
> | ------------------------------- | -------------------------------------------------- | ------------- |
> | Adjacent to a represented build | Windows 26.1.1.5547; archive-listed, About pending | Not tested    |
> | Near a format transition        | Windows 25.2.4.5242; archive-listed, About pending | Not tested    |

**ANNOTATION — `[STILL CURRENT]` (registrations), with a reframing note:**

- Both registrations stand as written; neither build has been tested.
- Reframing note: under the era model these are the first **era
  representatives**, not two more one-off builds —
  - 26.1.1.5547 → representative of the **FL 2026 era** (playlist 80→88 B;
    clip offsets in ticks; event 172 is 1 byte per flpkit).
  - 25.2.4.5242 → representative of the **FL 2025 era** (playlist 60→80 B;
    event 172/0xAC escape; notes 0xD0→0xE0, Levels 0xCB→0xDB relocations).
- The eight equivalent-save recipes and the observation sheet (frozen in
  `cross-build-candidates-411.md`) stay as written; they now serve as the
  **era fixture set** (empty, notes, playlist, markers, mixer per era).
- Sources: research report §2 (era table); `docs/research/cross-build-candidates-411.md`.

---

### 4. Experiment step 6 — the "do not infer" rule

**ORIGINAL (verbatim, step 6 of "For each available candidate"):**

> Compare each field with the independent observations and document framing,
> payload and semantic differences. Patterns, notes, Playlist, mixer and plugins
> are separate groups. Do not infer support for intervening builds from two
> passing endpoints or promote research output directly into stored app facts.

**ANNOTATION — `[OUTDATED]` (first sentence of the rule; second half stands):**

- "Do not infer support for intervening builds from two passing endpoints"
  is outdated under the era model. Current rule (proposed): support is
  claimed **per era after era-level verification** — framing verified on a
  genuine save of that era plus oracle differential (see annotation 5).
  Builds inside a verified era inherit the era's **framing**; field support
  still stays per-field and per-evidence, and nothing is promoted into
  stored app facts without its own implementation slice and corpus
  regression.
- "or promote research output directly into stored app facts" is
  `[STILL CURRENT]` — unchanged.
- Source: research report §2–§3.

---

### 5. Experiment protocol — missing steps

**ANNOTATION — `[GAP — NOTE TO ADD]` (two steps to add to the protocol):**

> Add after the GUI-expectation registration step:
>
> **(a) Oracle differential.** Run the same genuine save through
> **pyflp-community 2.3.0** (<https://pypi.org/project/pyflp-community/2.3.0/>,
> 10 Dec 2026 — parses real FL 24.1/25.1/25.2 and 26.x) and compare
> field-by-field with the Rust decoder's output and with the GUI
> expectations (Rust vs. oracle vs. GUI). PyFLP-community is a **test-time
> oracle only** (GPL-3.0; ADR-002 and gate P0-C unchanged) — same kind of
> use as the 2026-09-04 research clone, not a packaging decision.
>
> **(b) Detection check.** For each framing decision, record whether it was
> **detected from the file** or taken from a version table: playlist stride
> via the `pattern_base`=20480 signature, note size, text encoding
> (single-byte vs UTF-16LE), event-172 width. Prefer detection (flpkit
> model: "detect, don't assume", <https://pypi.org/project/flpkit/>).
> A framing decision that only a version table supports is flagged as
> weaker evidence.
>
> Sources: research report §Summary (practical path) and §3.

---

### 6. Shared-decoder probe paragraph — the #401 ambiguity

**ORIGINAL (verbatim):**

> The [shared-decoder research probe](shared-decoder-research-401.md) now supplies
> the isolated experimental decoder entry point. It is feature-gated, keeps the
> production parser strict, and compares explicit framing hypotheses on the four
> approved controls. Genuine additional-build files and independent expectations
> remain pending; this tooling adds no supported version row.

**ANNOTATION — `[STILL CURRENT]` + `[GAP — NOTE TO ADD]`:**

- Still accurate.
- Note to add: the probe already reproduced a concrete framing ambiguity on
  approved bytes — for F11/F12, the 1- and 3-byte event-172 hypotheses both
  complete with identical five-field observations but report **1,423 vs
  1,421 events** and different framing prefixes; 4-byte framing fails with
  `EVENT_LENGTH_OUT_OF_BOUNDS`. (Source: `shared-decoder-research-401.md`,
  "Executed results".) The FL 2026-era framing claim must resolve this
  ambiguity via detection and oracle comparison before it is asserted — a
  parser reaching the end of a file is not proof of correct framing.
- Related TBD: the three published descriptions of event 172 disagree in
  framing (flpdiff: 3-byte payload on FL 25; pyflp-community: u32 ID whose
  top nibble gives payload width; flpkit: 1-byte override on FL 2026).
  Source: research report §2.

---

### 7. Exit criterion

**ORIGINAL (verbatim):**

> Exit: publish a reproducible per-field report recommending retention of the
> current boundary, selected support expansion or specific further research.
> Production extraction/validation/persistence/Library changes require their own
> implementation and genuine corpus regressions. This stage can finish with an
> honest not-tested outcome when matching programs are unavailable.

**ANNOTATION — `[OUTDATED]` (scope of the recommendation):**

- "recommending retention of the current boundary, selected support expansion
  or specific further research" is framed per exact build. Current version
  (proposed): publish a reproducible **per-era, per-field** report
  recommending **era coverage** (which eras are verified, which framing
  decisions were detected vs tabled, which fields are supported per era) or
  specific further research.
- The rest is `[STILL CURRENT]`: production changes still require their own
  implementation and genuine corpus regressions, and an honest not-tested
  outcome remains acceptable when matching programs are unavailable.

---

### 8. Fail-soft — decided

**ANNOTATION — `[DECISION — APPROVED 2026-12-11]`:**

> **DECIDED — Gui, voice call 2026-12-11 ~22:05 BRT.** Fail soft (warn +
> partial parse) on unknown builds instead of the current hard
> `UNSUPPORTED_SAVED_VERSION` refusal. Rationale in Gui's words: FL Studio
> files do not change that much from version to version or build to build,
> so the generic approach makes more sense and the per-build blocking should
> be avoided. Reference: deep research report
> the deep research report on generic .flp parser feasibility (Dec 2026)
> — the format envelope (`FLhd` 14 B + `FLdt` event stream) is unchanged
> since the late 1990s and breaking changes are era-banded (~8 eras in 27
> years), not per build; pyflp-community 2.3.0 (10 Dec 2026) parses real FL
> 24.1/25.1/25.2 and 26.x; flpkit's model is "detect, don't assume". Full
> decision record: `decision-generic-parser.md`. The pilot
> doc's "Record current production refusals as policy-blocked, not proof of
> a format incompatibility" is `[STILL CURRENT]` and already makes the
> right distinction. Implementation still requires its own work and per-era
> qualification; production acceptance does not change until the generic
> walker is implemented and qualified.
