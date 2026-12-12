# Decision record — generic .flp parser direction (fail-soft on unknown builds)

**Status: DECIDED by Gui (voice call 2026-12-11 ~22:05 BRT) and approved for
publication as a docs-only annotation. Published in this PR; no code or
production behavior changes.**

## The decision

Adopt the **generic event walker + era detection** direction for the Fruitboard
`.flp` parser, and **fail soft (warn + partial parse) on unknown builds**
instead of the current hard `UNSUPPORTED_SAVED_VERSION` refusal. The per-build
blocking should be avoided.

## Who, when, in whose words

- **Decided by:** Gui (Guilherme Bougleux Michelin Assuncao).
- **When:** voice call, 2026-12-11 ~22:05 BRT.
- **Rationale, in his words:** the generic approach makes more sense —
  FL Studio files do not change that much from version to version or build
  to build, so the per-build blocking should be avoided. He also asked that
  the deep research be cited as the reference/source for this update.

## What it changes

- **Parser direction:** the 3-build allowlist (24.1.0.4225, 25.1.3.4922,
  26.1.0.5530) stops being the long-term boundary. It remains a provisional
  safety constraint only until the generic walker is implemented and
  qualified per era. The new direction is a generic TLV event walker with
  unknown-event passthrough; the few framing decisions are keyed off the
  event-199 version string mapped to ~8 eras and detected from the file
  itself wherever the data carries an invariant (flpkit model: "detect,
  don't assume").
- **Failure posture:** unknown builds warn and partially parse instead of
  hard-erroring. The repo is deliberately fail-closed today; this decision
  changes that posture.
- **Cross-build work (issue #399):** re-scoped era-first. The two installer
  candidates (26.1.1.5547 and 25.2.4.5242) become era representatives (FL
  2026 era and FL 2025 era), with one ground-truth fixture set per era
  instead of one set per exact build, and exit becomes per-era (see
  `cross-build-pilot-399.md`).
- **Where it is recorded:** the `[DECISION NEEDED]` blocks in
  `../../FLP_PARSER.md` (§9) and
  `cross-build-pilot-399.md` (§8) are now
  `[DECISION — APPROVED 2026-12-11]`; the proposed direction in
  `../../FLP_PARSER.md` §9 is now an approved direction.

## What it does NOT change

- **Plugin state stays opaque.** Event 0xD5 / Fruitboard event 213 is
  per-plugin opaque and is carried as opaque bytes. This decision does not
  open a workstream to decode plugin parameters.
- **The Wit FL25 keystream claim stays UNVERIFIED.** The claim that FL 25
  adds an offset-dependent obfuscation keystream over scalars is unverified
  and contradicted in effect by three independent FL 25 parsers. It must be
  checked directly on a fixture, not stated as fact.
- **Production acceptance does not change yet.** The allowlist stays in
  production until the generic walker is implemented and qualified per era
  (ground-truth fixtures per era, differential tests against
  PyFLP-community as oracle, GUI verification). This decision approves the
  direction, not a production rollout.
- **PyFLP-community remains oracle-only.** GPL-3.0; ADR-002 (independent
  Rust parser) stands; gate P0-C still open for any distribution question.
  Using it at test time to generate expected values is not a packaging
  decision.
- **Reviewed and approved before publication.** Gui reviewed the annotation
  pack (summary read aloud on a voice call, 2026-12-11) and approved publishing
  it as a docs-only PR.

## Research sources (cited as reference for this decision)

- Deep research report on generic .flp parser feasibility
  (Dec 2026; bottom line: generic parser FEASIBLE, no hard ceiling).
  Key facts relied on:
  - Format envelope (`FLhd` 14 B + `FLdt` event stream) unchanged since the
    late 1990s; breaking changes are rare and era-banded (~8 eras in 27
    years), not per build.
  - pyflp-community 2.3.0 (10 Dec 2026,
    <https://pypi.org/project/pyflp-community/2.3.0/>) parses real FL 24.1,
    25.1, 25.2 and 26.x projects — proof one generic parser covers those
    builds.
  - flpkit 0.9.0 (MIT, <https://pypi.org/project/flpkit/>) goes further with
    "detect, don't assume": playlist stride detected per blob via the
    `pattern_base` signature, records templated from the same file.
  - Best spec: <https://fileformats.org/audio/music-project/flp/> and the
    flpdiff clean-room FL 25 spec.
  - Hard ceiling is semantic, not structural: plugin state is per-plugin
    opaque (Wit measured 96.7% of one file's bytes as opaque
    variable-length payload). Generically parseable: BPM, channels/names/
    levels, patterns/notes, playlist/arrangements, mixer structure, plugin
    identities, sample paths, automation points.
- Code review of the Fruitboard parser (2026-12-11, HEAD `8020dd50`) — §4
  (parser: 3 exact builds, biggest incompleteness) and §4.3 (cross-build
  expansion as process, not code).
- Related summary page (Muse artifact, not part of this repo):
  "FLP Parser — Viabilidade do parser genérico".
