# Export matcher (suggestion-only)

Phase 7 export matcher library (issue #504). `ExportMatcher` evaluates stored
export candidate display metadata against stored project display metadata and
returns persistent suggestion-only associations with explicit evidence, score,
and rule/algorithm version.

## Authority boundary

- Pure native evaluation: no filesystem, audio, network, process, clock, hash,
  parser, or renderer input. Planted or outside-root saved FLP strings are never
  accepted by this API, so they cannot cause a probe or read.
- Matching stems come only from validated display filenames. Folder proximity
  uses bounded stored relative folder components and is evidence only; folder
  components and paths never appear in evidence.
- FLP sample references grant no audio-read or playback authority. This crate
  cannot mint a capability, start playback, sniff content, or hash audio.
- Every result state is `suggested`. Evidence always labels the presentation
  `likely`, the review state `unreviewed_suggestion`, and requires an explicit
  later confirmation. Manual confirmed/rejected decisions are authoritative;
  the matcher never emits them.
- Name heuristics cannot reliably classify stems, samples, or finished exports.
  A stem/sample-like name receives an explicit unreviewed heuristic
  classification clause; it is never excluded as fact or auto-confirmed.

## Limits and fixed outcomes (A5 / T-06)

| Limit | Value | Outcome |
| --- | --- | --- |
| Candidates per pass | 10,000 | `resource_limit`, zero suggestions/writes |
| Projects per pass | 10,000 | `resource_limit`, zero suggestions/writes |
| Pair comparisons | 1,000,000 | `resource_limit`, zero suggestions/writes |
| Suggestions per pass | 20,000 | `resource_limit`, zero suggestions/writes |
| Evidence clauses | 16 | `resource_limit`, zero suggestions/writes |
| Evidence text labels | 256 UTF-8 bytes / 128 UTF-16 units | truncated at a char boundary |
| Display metadata | existing validated display bounds | invalid metadata rejects input |
| Folder components | 64 components / 32 KiB | invalid folder rejects input |

Callers may lower limits but cannot raise them above the constants. Limit
breaches return a fixed outcome and never persist partial work. These are
native operational stops, not measured performance budgets; measurement
evidence lives separately in the implementation authority review.

## Evidence contract

Evidence is versioned (`evidenceVersion: 1`) and carries the rule/algorithm
version, fixed clause codes with deterministic weights, bounded truncated
display labels, ambiguity classification, and the unreviewed heuristic
classification. Persisted evidence validation rejects duplicate or missing
required clause families, weight drift, classification or ambiguity mismatches,
and negative candidate observation timestamps. All text is stored and exposed
as bounded text only; it is never HTML or URL construction input. The later
confirmation/override slice presents suggestions as "likely" with evidence and
rule version, never as fact.

See `docs/review/phase7-export-matcher-504/authority-review.md` for the
authority review and evidence map.
