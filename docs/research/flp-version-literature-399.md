# Public FLP version-comparison research

Issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399).
Reviewed 2026-11-04 for the [cross-build pilot](cross-build-pilot-399.md).
Status: **Literature findings and test hypotheses, not additional Fruitboard
compatibility qualification. No external parser or fixture was installed.**

## Owner summary

Yes, other projects have compared FLP versions. Their findings give us concrete
changes to investigate and useful candidate releases, even before another
matching FL Studio program is available. A literature survey cannot establish
which additional builds run on this machine or validate Fruitboard's output.
The existing four-control baseline remains the only new executed result here.

## Sources and useful findings

| Primary source                                                                                                                                                                                                                        | Findings reported by its authors                                                                                                                                       | Use for Fruitboard                                                                                                                                              |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [flpdiff FL25 format report](https://github.com/dawhubapp/flpdiff/blob/28aae8f66471be9bf83e342089bbf5b627cfe309/docs/fl-format/fl25-event-format.md)                                                                                  | Observes FL25.2.4.4960 on macOS. Event `0xAC`/172 has three payload bytes; reading four consumes the following event marker and misaligns the stream.                  | Prioritize exact-build event framing, then compare selected basic fields. This is a reported observation, not proof of the first release containing the change. |
| [flpdiff compatibility overview](https://github.com/dawhubapp/flpdiff/blob/28aae8f66471be9bf83e342089bbf5b627cfe309/README.md#fl-studio-compatibility)                                                                                | Reports testing 85 projects across FL9-25.                                                                                                                             | A useful wider survey; its parser success percentages do not establish independently checked correctness for every field/build.                                 |
| [PyFLP format documentation](https://pyflp.readthedocs.io/en/stable/architecture/flp-format.html) and [version-dependent decoding](https://github.com/demberto/PyFLP/blob/f937126b888ce94271bfea631b89166c74056530/pyflp/__init__.py) | Documents the event-stream structure; source switches text decoding at FL11.5.                                                                                         | Historical encoding boundary; not a modern-build compatibility certificate.                                                                                     |
| [PyFLP Playlist source](https://github.com/demberto/PyFLP/blob/f937126b888ce94271bfea631b89166c74056530/pyflp/arrangement.py)                                                                                                         | Handles 32/60-byte records and marks the additional tail as new in FL21.                                                                                               | Another field-specific transition to investigate, rather than treating all fields as one format version.                                                        |
| [flpkit reader and verification notes](https://github.com/clarkipeng/flpkit/blob/5f8fc4f9824b618a3437b4ecd0e985cca171b8c9/README.md)                                                                                                  | Reports Playlist record sizes of 32/60/80/88 bytes, a one-byte event-172 override for FL2026, differential reading across 164 projects and selected live macOS checks. | Investigate layout detection and exact-build differences. Its automation observations are also a lead for #324, not a qualified Fruitboard grammar.             |
| [SpendLess 1.3.3 changelog](https://spendlessdaw.app/changelog)                                                                                                                                                                       | Reports fixing FL25/26 stream alignment, replacing heuristic event sizing and adding FL26 preamble regressions in its bundled ts-flp parser.                           | Independent evidence that modern framing deserves targeted tests; its private corpus is not independently reproduced here.                                      |

Repository sources are pinned to the inspected revisions. PyFLP's inspected
revision dates to 2023; modern third-party claims need their own evidence review.
No implementation was copied or dependency selected by this survey.

## What needs resolution

The flpdiff report describes three-byte event172 in its exact FL25/macOS case;
flpkit describes a one-byte FL2026 override without an exact build in that
README statement. These are different claimed scopes. They do not establish a
contradiction on the same bytes, nor a universal width for FL25 or FL26.

The [flpdiff correction discussion](https://github.com/dawhubapp/flpdiff/issues/1)
also records an earlier mistaken event interpretation. Fruitboard should test
event boundaries against an exact genuine file and independent expectations,
not choose a width merely because a parser reaches the end of a file.
Fruitboard's existing qualified three-byte handling stays unchanged.

## Official release information

[Image-Line's changelog](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/WhatsNew.htm)
lists FL25.2.4 on February 5, 2026 and FL26.1.1 on July 9, 2026. It also records
a project-file identity change in FL26 beta9: storing a license plate instead
of a username. This is useful for planning renewed privacy inspection of future
fixture candidates. Release notes describe selected behavior changes; they are
not a complete binary format specification.

[Image-Line's older-installer instructions](https://support.image-line.com/action/knowledgebase?ans=300)
point owners to the authenticated customer archive. The
[FL25.2.4 RC announcement](https://forum.image-line.com/viewtopic.php?t=339034)
lists different Windows/macOS build suffixes. Therefore the literature's
macOS build4960 must not be assumed to identify a Windows installer.
No installer was downloaded and no installed build availability was inferred.

## Updated next work

1. Prioritize the **25.2.4 release line** for the reported framing transition,
   and an adjacent **26.1.x release** for a neighboring-build comparison.
   These are candidate families, not registered exact-build experiments.
2. Continue read-only format/provenance analysis without waiting for the owner
   to remember build numbers. Use official release/archive information to
   identify an exact available platform/build before authoring new saves.
3. Register independent GUI expectations, exact bytes and per-field hypotheses
   before extraction. Resolve event framing first, followed by the pilot's
   version/tempo/channels/sample-text fields. Playlist, automation and mixer
   interpretation remain separate groups.
4. Treat upstream corpora as leads. Establish provenance, redistribution terms,
   privacy and independent expected values before using any outside file as
   Fruitboard evidence. No external FLP is added by this documentation update.
5. Keep the production allowlist, limits, unsupported states and current report
   unchanged until genuine-file checks justify a separately reviewed expansion.

Owned changes are this literature note and the pilot pointer only. Scoped
Markdown/format/privacy/whitespace checks and normal changed-head CI are required.
No local build/cache or installed/qualification window is needed. Existing
baseline/runtime evidence remains tied to its original source. Owner `/root`
preserves the existing caches and evidence; absolute paths, capacity and this
survey's source pins remain in the private cross-build-pilot-20261104 handoff.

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

### 1. Sources table — still current, plus new rows to add

**ORIGINAL (verbatim, status line):**

> Status: **Literature findings and test hypotheses, not additional Fruitboard
> compatibility qualification. No external parser or fixture was installed.**

**ANNOTATION — `[STILL CURRENT]`:**

- Unchanged. The Dec 2026 research is also literature findings, not
  qualification; no external parser or fixture was installed by it either.

**ANNOTATION — `[GAP — NOTE TO ADD]` (new source rows for the table):**

| Primary source | Findings reported by its authors | Use for Fruitboard |
| --- | --- | --- |
| [pyflp-community 2.3.0](https://pypi.org/project/pyflp-community/2.3.0/) (PyPI, 10 Dec 2026) | Community fork of PyFLP; parses real FL 24.1, 25.1, 25.2 (24 files) and FL 26 from comparison with FL 26.2's own loader; fixes the FL 24+ event-172 framing break | Test-time oracle for differential tests (GPL-3.0; oracle-only, ADR-002 and P0-C unchanged). Not a packaging candidate. |
| [fileformats.org FLP family page](https://fileformats.org/audio/music-project/flp/) | Most complete current spec; envelope unchanged since the late 1990s; 8 format variants; "most versions only add" events | Best current format reference; basis for the era framing. |
| [Wit FORMATS.md (FL section)](https://github.com/sep-lab/wit/blob/HEAD/docs/FORMATS.md) | Measured FL 8.5–25.2 walking (178 files); plugin-state flavours; **claims FL 25 adds an offset-dependent obfuscation keystream over scalars — labelled "[cited]", NOT verified** | **UNVERIFIED — do not state as fact.** See annotation 3. |
| [flpdiff clean-room FL25 spec](https://github.com/dawhubapp/flpdiff/blob/HEAD/docs/fl-format/flp-format-spec.md) | Opcode catalog, 0xAC 3-byte override, FL 25 event-ID relocations, tempo, plugin-state TLV; confidence tags | Already in the table via the FL25 format report; the spec (not just the report) is the citable reference. |

Sources: research report §1 and §5.

---

### 2. "PyFLP's inspected revision dates to 2023"

**ORIGINAL (verbatim):**

> Repository sources are pinned to the inspected revisions. PyFLP's inspected
> revision dates to 2023; modern third-party claims need their own evidence review.
> No implementation was copied or dependency selected by this survey.

**ANNOTATION — `[STILL CURRENT]` + `[GAP — NOTE TO ADD]`:**

- Still true as written for the 2026-11-04 survey.
- Note to add: the Dec 2026 research performed that evidence review for the
  modern claims — pyflp-community 2.3.0 (10 Dec 2026) and flpkit 0.9.0
  (26 Oct 2026, MIT, zero deps; live-verified against FL Studio 2026;
  differential vs PyFLP on 164 projects). The review is literature-level,
  not Fruitboard qualification. Sources: research report §1;
  <https://pypi.org/project/pyflp-community/2.3.0/> ;
  <https://pypi.org/project/flpkit/>

---

### 3. "What needs resolution" — event-172 widths

**ORIGINAL (verbatim):**

> The flpdiff report describes three-byte event172 in its exact FL25/macOS case;
> flpkit describes a one-byte FL2026 override without an exact build in that
> README statement. These are different claimed scopes. They do not establish a
> contradiction on the same bytes, nor a universal width for FL25 or FL26.

**ANNOTATION — `[STILL CURRENT]` + `[GAP — NOTE TO ADD]`:**

- Still accurate — and the picture is now **three** descriptions, not two:
  flpdiff (3-byte payload on FL 25), flpkit (1-byte override on FL 2026),
  and pyflp-community (0xAC is a u32 ID whose top nibble gives payload
  width). The three descriptions differ in framing but agree 0xAC is *not*
  a plain DWORD. Source: research report §2.
- Note to add: the repo's own #401 probe reproduces the ambiguity on
  approved bytes (F11/F12: 1- and 3-byte hypotheses both complete, 1,423 vs
  1,421 events). Source: `docs/research/shared-decoder-research-401.md`.

---

### 4. Wit keystream claim — new unresolved item

**ANNOTATION — `[GAP — NOTE TO ADD]` (UNVERIFIED, do not state as fact):**

> **UNVERIFIED —** Wit claims FL 25 adds an offset-dependent obfuscation
> keystream over scalar events. Wit itself labels the claim "[cited]" (not
> verified). It is contradicted in effect by PyFLP-community, flpkit and
> flpdiff all parsing FL 25 files cleanly, and is plausibly a misdiagnosis of
> the 0xAC 3-byte desync (which garbles every downstream scalar in exactly
> the way Wit describes). No other source corroborates encryption/obfuscation,
> and no whole-file encryption was found anywhere. **Verify directly with a
> 0xAC-fixed parse of a FL 25 fixture before relying on FL 25 scalars.**
> Treat as unresolved, not as a ceiling.
>
> Source: research report §Summary and §4; <https://github.com/sep-lab/wit/blob/HEAD/docs/FORMATS.md>

---

### 5. "Keep the production allowlist ... unchanged"

**ORIGINAL (verbatim, item 5 of "Updated next work"):**

> 5\. Keep the production allowlist, limits, unsupported states and current report
> unchanged until genuine-file checks justify a separately reviewed expansion.

**ANNOTATION — `[STILL CURRENT]`:**

- Unchanged by this draft. This annotation pack *is* the material for that
  separately reviewed expansion; it changes no production behavior by itself.
