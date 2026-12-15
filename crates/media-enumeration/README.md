# Bounded export candidate enumeration

Phase 7 export enumeration library (issue #503). It extends the handle-bound
metadata traversal and authoritative-completion rules of
`fruitboard-filesystem-enumeration` with a fail-closed audio-export policy. It
has no content read, header probe, parser, hash, playback, protocol, network,
or write method.

## Authority and format boundary

- Only ordinary `.wav`, `.mp3`, and `.flac` files inside an enabled, qualified
  local NTFS root become candidates. Drive virtual roots, offline/recall
  entries, reparse leaves, directory junctions, missing qualified identities,
  denied/changed entries, cancellation, and resource limits fail closed and
  return no candidates so a caller cannot persist or mark missing anything.
- Other common audio extensions are returned as fixed `unsupported_format`
  exclusions; unrelated files are ignored. AAC/Ogg and other formats are not
  enabled in v1.
- Enumeration is metadata only: name, size, modification time, qualified
  local-NTFS identity, and link count. A4 ambiguity is derived fail-closed:
  only an explicit link count of one is `Exclusive`; multiple links or an
  unreported count are `Ambiguous` and refused for content reads.
- This slice grants no audio-content read authority (A1): every candidate has
  `content_read_eligible() == false`, and the explicit media-read grant is a
  later safe-media-protocol deliverable. FLP sample references grant no
  enumeration or read authority (A7); no FLP string is accepted by this API.
- Stored locators use conservative ADR-007 syntax: relative `\` components,
  bounded depth/bytes, closed extension matrix, and rejection of
  absolute/UNC/device/ADS/dot-parent/control/bidi/placeholder/wildcard/
  reserved/trailing/short-name forms. Path-carrying types have no
  `Debug`/`Serialize`/`Deserialize`.

## Enforceable limits and outcomes

| Limit | Value | Outcome |
| --- | --- | --- |
| Audio-family observations (`max_candidates`) | 10,000 | `resource_limit`, non-authoritative, no candidates |
| Traversal depth (`max_depth`) | 64 components | `resource_limit`, non-authoritative |
| Directories (`max_directories`) | 100,000 | `resource_limit`, non-authoritative |
| Entries examined (`max_entries`) | 1,000,000 | `resource_limit`, non-authoritative |
| Path bytes (`max_path_bytes` / `max_total_path_bytes`) | 32 KiB / 4 MiB | `resource_limit`, non-authoritative |
| Candidate size (`max_candidate_bytes`) | 4 GiB | fixed `oversized` exclusion, not read |
| Display filename | 255 UTF-16 units / 1024 UTF-8 bytes | fixed `filename_too_long` exclusion |
| Unsupported/other audio format | closed v1 matrix | fixed `unsupported_format` exclusion |
| Invalid locator syntax | ADR-007 forms | fixed `invalid_locator` exclusion |
| Response page | 100 items (storage/IPC boundary) | `invalid_request`/clamped storage rejection |

Callers may lower limits but cannot raise them above the acceptance constants.
These are native operational stops, not measured performance budgets; the
implementation review records measurement evidence separately.

## Platform behavior

Windows is authoritative for NTFS identity, junctions, hardlinks, alternate
streams, and spelling. Portable fake-port tests cover the policy, limits,
forbidden syntax, non-authoritative states, and zero content-read proof; real
Windows fixture tests cover disposable NTFS files, hardlink aliases inside and
across the root, junction refusal, metadata-only sentinels, and byte
preservation. macOS/Linux qualification is out of Phase 7 scope.

See `docs/review/phase7-export-enumeration-503/authority-review.md` for the
authority review and evidence map.
