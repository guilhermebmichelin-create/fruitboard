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
- Event-172 width ambiguity (literature: 3-byte vs flpkit 1-byte for
  FL 2026) — the corpus-qualified 3-byte rule is kept in one place
  (`era::event172_width`) until a genuine FL 25.2/26 save settles it.
- The Wit FL25 "keystream" claim remains UNVERIFIED (see decision record).
