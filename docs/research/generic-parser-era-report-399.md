# Generic parser per-era report (#399)

Issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399),
implementing the approved direction in
[decision-generic-parser.md](decision-generic-parser.md) (PR #459).
Source boundary: branch `feat/399-generic-flp-parser` based on
`origin/main` at `166f15a`. Parser crate `fruitboard-flp-parser` 0.1.9.
Status: **generic walker implemented; production persistence boundary
unchanged (verified builds only). Genuine saves for the two pilot
candidate builds are still pending — see "Representatives" below.**

## What changed

- The production parser is now a generic TLV event walker: known events
  are interpreted, unknown/future events are skipped by checked length,
  and event 213 plugin state stays opaque bytes (skipped by length,
  never returned).
- The saved-version string (event 199) is mapped to a format era
  (`crates/flp-parser/src/era.rs`) instead of exact-build admission.
  Results carry additive `savedEra` and `buildVerified` fields. The
  three previously verified builds produce identical field outputs.
- Unverified builds fail soft: outcome `partial` with a warning
  diagnostic (`UNVERIFIED_SAVED_BUILD`, or `UNKNOWN_SAVED_ERA` for a
  future/unparseable era). Fields whose era layout is not qualified
  stay `unsupported`/`unavailable` per field; an invalid/contradictory
  field occurrence in an unverified build poisons only that field.
- Native validation still discards unverified-build replies wholesale
  and returns the typed unsupported-version result. Nothing unverified
  is persisted; existing immutable snapshots are untouched. Promoting
  an era to stored metadata is a separate, future slice.
- The `compatibility-research` probe keeps its strict exact-profile
  admission; only its expectations about the *default* parser changed.

## Representatives and method

Per the revised pilot, eras are represented — not exact builds:

| Era | Genuine corpus representative | Pilot candidate (no genuine save yet) |
| --- | ----------------------------- | ------------------------------------- |
| FL2024–2025 | 24.1.0.4225 (F01/F04/F05), 25.1.3.4922 (F06/F22) | 25.2.4.5242 — constructed bytes only |
| FL2026 | 26.1.0.5530 (F11–F48 corpus rows) | 26.1.1.5547 — constructed bytes only |
| All older eras | none in corpus | — |
| Future/unknown | none | constructed 27.0.0.1 / 99.0.0.0 inputs only |

The candidate builds have no genuine saves in the repository (downloads
require sign-in; see [cross-build-pilot-399.md](cross-build-pilot-399.md)).
Their version strings were exercised only over constructed in-memory
inputs (`crates/flp-parser/tests/generic_parser.rs`). That proves
walker/era/warning behavior, **not** format compatibility. PyFLP-community
(GPL-3.0) was not embedded or copied; it remains a test-time oracle only,
and no oracle run was needed for this slice. Hard ceiling, unchanged:
plugin state (event 213 / 0xD5) is per-plugin opaque and is carried by
length only.

## Per-era outcome

Field groups: **basic** = saved version, base tempo, channel count;
**text** = channel names, sample references, generator names, plugin
reference names; **layout** = pattern count/names, pattern notes,
playlist clips + span, mixer inserts, automation counts.
`pass` = extracted/inferred as before; `partial` = warnings/unsupported
fields present; `not tested` = no genuine evidence.

| Era | Genuine result | Basic | Text | Layout | Notes |
| --- | -------------- | ----- | ---- | ------ | ----- |
| FL1–5 | not tested | framing-only | unavailable (pre-UTF16 encoding undocumented) | unsupported | No fixture; walker framing is era-stable, nothing else claimed. |
| FL6–8 | not tested | framing-only | unavailable | unsupported | Same as above. |
| FL9–11.4 | not tested | framing-only | unavailable | unsupported | 11.5 boundary is documented-approximate; sources disagree (11.5 vs 12). |
| FL11.5–19 | not tested | framing-only | UTF-16 documented, not genuine-tested | unsupported | Interval inherits the 11.5 text switch. |
| FL20 | not tested | framing-only | not genuine-tested | unsupported | Multiple-arrangement handling not claimed. |
| FL21–23 | not tested | framing-only | not genuine-tested | unsupported | 60-byte playlist stride recorded; record offsets not interpreted. |
| FL2024–2025 | **pass** (24.1.0.4225, 25.1.3.4922 complete, unchanged) | pass | pass (stored names; verified Sampler inference on 25.1.3 only) | unsupported — as before | Constructed 25.2.4.5242: **partial** — basic/text pass on constructed bytes, layout unsupported, no Sampler inference invented. Genuine 25.2.4 save still pending. |
| FL2026 | **pass** (26.1.0.5530 complete, unchanged; full corpus rows) | pass | pass | pass on the qualified layouts (F13/F16–F21/F23 rows) | Constructed 26.1.1.5547: **partial + warning**, era layouts read on constructed bytes (patterns, 88-byte playlist demonstrated). Genuine 26.1.1 save still pending. |
| UNKNOWN (future) | constructed only | pass (framing-independent fields) | unavailable (`TEXT_ENCODING_UNVERIFIED`) | unsupported | Constructed 99.0.0.0: version/tempo/channel-count extracted, everything else withheld with `UNKNOWN_SAVED_ERA` warning. |

## Test evidence

- `cargo test -p fruitboard-flp-parser --locked`: all parser suites pass
  (corpus, patterns, playlist, generators, mixer, notes, validation,
  protocol, supervision) except one **pre-existing** failure reproduced
  on the unmodified baseline in this environment:
  `supervisor::tests::drop_terminates_and_reaps_the_owned_child` fails
  parsing localized non-UTF-8 `tasklist.exe` output on this Windows
  machine. It is unrelated to parser changes (same failure before them).
- New `tests/generic_parser.rs` (8 tests): unknown-event skipping in
  every framing class, opaque event-213 handling (marker bytes never in
  output), era mapping for both pilot candidates, FL 2025-era partial
  parse with warning, no invented Sampler label on unverified builds,
  FL 2026-era layout inheritance on constructed 26.1.1.5547, unknown-era
  framing-only read, per-field poison fail-soft, and genuine
  representative regression (25.1.3.4922 / 26.1.0.5530 outputs unchanged,
  fixture bytes untouched).
- `tests/validation.rs`: generic unverified partial replies are
  discarded as typed `UnsupportedSavedVersion`; missing warning or a
  false `buildVerified` claim is rejected as invalid.
- Research feature: `cargo test -p fruitboard-flp-parser --features compatibility-research --test research` passes (strict probe unchanged).

## Still unsupported / open

- Genuine FL 25.2.4 and FL 26.1.1 saves (pilot exit evidence) — pending
  lawful availability; era promotion to persisted metadata waits on them.
- Playlist layouts other than the qualified FL 2026 88-byte records
  (80-byte FL2024/25 and 60-byte FL21 records are not guessed).
- Pattern notes/sequences, mixer sections and automation counts outside
  the FL 2026 qualified layouts; generator names outside FL 2026 era.
- Pre-FL11.5 text decoding (single-byte encoding not documented here).
  **Boundary resolved 2026-12-13; pre-11.5 decoding itself still not
  implemented — see annotation 2 below.**
- Event-172 width ambiguity (literature: 3-byte vs flpkit 1-byte for
  FL 2026) — the corpus-qualified 3-byte rule is kept in one place
  (`era::event172_width`) until a genuine FL 25.2/26 save settles it.
  **Resolved 2026-12-13: neither width is the format; 172 is an
  extended-ID escape from FL 25.2.3 — see annotation 1 below.**
- The Wit FL25 "keystream" claim remains UNVERIFIED (see decision record).

---

## Annotations — 2026-12-13: the two open format questions

> These notes annotate the "Still unsupported / open" list above; they do
> not replace or rewrite it. Each quoted passage is followed by its
> annotation. Sources are the two reference oracles (pyflp-community
> 2.3.0, GPL-3.0 test-time oracle only — no code embedded or copied;
> flpkit 0.9.0, MIT reference only), the FL Studio 2026 loader behaviour
> recorded by fileformats.org, PyFLP PR #208, and a read-only scan of
> the approved corpus on 2026-12-13 (no `.flp` file was modified).

### 1. Event-172 width

**ORIGINAL (verbatim):**

> Event-172 width ambiguity (literature: 3-byte vs flpkit 1-byte for
> FL 2026) — the corpus-qualified 3-byte rule is kept in one place
> (`era::event172_width`) until a genuine FL 25.2/26 save settles it.

**ANNOTATION — `[RESOLVED 2026-12-13]`:**

- **Neither 3 bytes nor 1 byte is correct.** From FL 25.2.3 on, event
  172 (`0xAC`) has no payload of its own: it is an escape byte followed
  by a four-byte little-endian extended ID, and the ID's top nibble
  selects the payload size class — `0x0` byte (1 byte), `0x4` word
  (2 bytes), `0x8` dword (4 bytes), `0xC` variable-length. The extended
  IDs known today are `0xC0000101` (program banner, UTF-16 text,
  written once near the stream head), `0xC0000100` and `0xC0000102`
  (variable-length text; written by FL Studio 2026, in no known file
  yet), and `0x100` (one byte, first known in 26.1.0.5528). FL Studio
  2026's own loader reads a byte and, if it is `0xAC`, reads the dword
  ID the same way.
- **Why 1 and 3 bytes both appeared to work:** for the banner bytes
  `AC 01 01 00 C0 …`, the 3-byte reading consumes `01 01 00` and then
  re-reads the top byte `C0` as a phantom variable-length event 192
  holding the banner text; the 1-byte reading consumes `01` and then
  re-reads `01`, `00` as byte events before the same phantom. Both
  land on the next real event by accident — on these low ID bytes —
  and both invent events that are not in the stream. Completing a
  parse was never proof (the #401 probe already showed 1- and 3-byte
  hypotheses both completing F11/F12 with different event counts).
- **What each oracle does:**
  - pyflp-community 2.3.0 implements the escape itself (unconditionally,
    for every era): on `0xAC` it reads the u32 ID and sizes the payload
    by the top nibble (`0xC` variable-length, `0x8` four bytes, `0x4`
    two bytes, otherwise one byte). This arrived via PyFLP PR #208,
    whose author showed a classic 4-byte read desyncing an FL 26.1.6
    project after 66 of 1,710 events, and a confirming commenter
    reported the escape in every 25.2.5 save in 24 real projects and in
    none of the 24.1.0.4225 / 25.1.4 / 25.1.6 saves — the boundary in
    real files is 25.2, not FL 2024 as a whole.
  - flpkit 0.9.0 keeps a measured-looking fallback table `{172: 1}`
    for FL 2026 (and accepts per-call overrides). It stays in step on
    the files flpkit tested only through the accident above; its
    mechanism is wrong even where its landing spot is right.
  - flpdiff and ts-flp use the 3-byte override (the former Fruitboard
    corpus rule): same accident, same landing spot on the known IDs.
  - fileformats.org (fl24/fl26 event pages) records the escape from
    FL Studio 2026's loader behaviour and the files bundled with
    FL Studio 2026: first known escape file 25.2.3.5164 (banner), no
    known file from 21.2.99 to 25.2.2 holds an escaped ID.
- **Fruitboard corpus evidence (read-only scan, 2026-12-13):** at event
  boundaries under the former rule, only the genuine 26.1.0.5530 files
  contain 172 — each exactly twice, the banner `0xC0000101` (54-byte
  UTF-16 payload) and the byte-class `0x100` (payload `0`). No
  24.1.0.4225 or 25.1.3.4922 corpus file contains a boundary 172.
  Under the escape reading every 26.1.0.5530 file reports exactly two
  fewer events (e.g. FIX-FL2026-MIN 1421 → 1419); all extracted field
  outputs are unchanged (full corpus suite passes unchanged).
- **Era rule implemented:** `era::event172_framing` gates on the
  (major, minor, patch) tuple `>= (25, 2, 3)` (fourth component is
  platform-specific build numbering and is not compared); before the
  gate, 172 keeps the classic dword framing (4 payload bytes). The
  `compatibility-research` probe keeps its explicit 1/3/4-byte
  hypotheses as experiments; they are no longer a production option.
- **Still unproven, per collection case:** the mechanism and gate are
  settled, but the exact Windows pilot builds have no genuine save
  yet. **CB25-B** (25.2.4.5242 baseline) is the case that proves this
  build writes the banner escape (CB25-T/N/S then prove the fields
  after it); **CB26-B** (26.1.1.5547 baseline) proves the same there,
  with `0x100` also expected. Word/dword-class extended IDs have no
  known genuine file; their size-class handling is constructed-byte
  coverage only.

Sources: <https://github.com/demberto/PyFLP/pull/208> ;
<https://github.com/ByteBakehouseInc/PyFLP/releases/tag/v2.3.0> ;
<https://github.com/clarkipeng/flpkit/blob/main/src/flpkit/detect.py> ;
<https://fileformats.org/audio/music-project/flp/fl24/events/> ;
<https://fileformats.org/audio/music-project/flp/fl26/events/> ;
`docs/research/flp-version-literature-399.md` ;
`docs/research/shared-decoder-research-401.md`.

### 2. FL 11.5 text boundary

**ORIGINAL (verbatim, per-era table row):**

> | FL9–11.4 | not tested | framing-only | unavailable | unsupported | 11.5 boundary is documented-approximate; sources disagree (11.5 vs 12). |

**ORIGINAL (verbatim, open list):**

> Pre-FL11.5 text decoding (single-byte encoding not documented here).

**ANNOTATION — `[RESOLVED AS THE IMPLEMENTED BOUNDARY 2026-12-13]`**
**(genuine 11.x proof still pending):**

- **The boundary both requested oracles implement is exactly
  (major, minor) >= (11, 5)** — pyflp-community compares the first two
  version components against `(11, 5)`, flpkit against `[11, 5]`.
  Below it, text events are single-byte; from 11.5 on they are
  UTF-16LE, and no later era switches back (FL 12, 20, 21, 2024, 2025
  and 2026 all keep UTF-16LE, the version event excepted). Fruitboard's
  `Era::from_version` already keyed the switch at exactly this tuple
  (11.x with minor < 5 stays in the early era), so **no parser behavior
  changed for this question**; new constructed tests pin 11.4 vs 11.5
  and the later eras.
- **Evidence and its limits:** PyFLP originally switched at 12.0 and
  lowered it to 11.5 after finding UTF-16 text in plugin presets from
  11.5 (PyFLP issue #65) — that is real-file evidence for presets, not
  for an 11.5.0 project save. fileformats.org adopts 11.5 as the
  variant boundary but states the exact version is not documented and
  the placement inferred; other readers disagree (libflp/dawtool at
  12, DawVert at 11), and its examined projects start at 12.3. So the
  boundary is oracle-corroborated and implemented, not genuine-proven
  for FL 11.5.0 itself.
- **Pre-11.5 decoding stays unimplemented:** single-byte storage is a
  settled format fact, but the code page for non-ASCII is undocumented
  (the two oracles themselves disagree: flpkit decodes Latin-1, PyFLP
  ASCII). Fruitboard therefore still refuses to decode pre-11.5 text
  (`TEXT_ENCODING_UNVERIFIED`) rather than guess a code page.
- **No CB26/CB25 case can settle this:** both pilot builds are far
  above 11.5, where UTF-16LE holds under every candidate boundary.
  What would settle it is a genuine save pair outside the #462 package:
  one FL 11.4.x and one FL 11.5.x empty-template save (same CB recipe
  shape: named channel, sample-reference state, matching-build GUI
  expectations frozen before extraction). Until such files exist, the
  11.5 tuple stands as the oracle-corroborated boundary, labelled as
  such wherever the early eras are reported.

Sources: <https://github.com/demberto/PyFLP/issues/65> ;
<https://fileformats.org/audio/music-project/flp/fl11/> ;
<https://fileformats.org/audio/music-project/flp/fl1/events/> ;
flpkit 0.9.0 (`_version_is_unicode`, >= 11.5) ;
pyflp-community 2.3.0 (version tuple >= (11, 5)).
