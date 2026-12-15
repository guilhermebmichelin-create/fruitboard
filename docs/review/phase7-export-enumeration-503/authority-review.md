# Phase 7 export enumeration native authority review

Status: **Issue #503 implementation for owner review; not merged, no Phase 7
acceptance claim.**
Date: 2026-12-15.
Issue: [#503](https://github.com/guilhermebmichelin-create/fruitboard/issues/503).
Entry gate: accepted media threat model
([README](../phase7-media-threat-model/README.md), SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`, merged
`5c16d5c30802b979ff0e9958c0c6e70e79e1313f`) with amendments A1-A8.
Scope: the **first** Phase 7 slice only (export enumeration). Issues #504
(matcher), #505 (confirmation/override), #506 (safe local media protocol),
and #507 (player) plus #508 (unavailable recovery) are separate follow-ups and
are not implemented here.

## Owner summary

Fruitboard can now discover existing WAV, MP3, and FLAC audio export files near
projects by reading only their filesystem metadata (name, size, modified time,
file identity, and hard-link count). It never opens audio contents, hashes,
plays, or modifies them. Discovered files are stored with a private relative
locator and reversible present/missing state; a complete successful scan is
required before anything is changed or marked missing. Files with multiple
hard links are stored but flagged and refused for any future content read. The
new commands only accept opaque IDs and never paths from the page, and default
builds keep them disabled. No audio-content read permission exists yet; that
explicit grant belongs to the later media protocol slice.

## Delivered boundary and files

- `crates/media-enumeration/` (new workspace crate): metadata-only audio
  candidate enumeration policy, closed v1 format matrix, ADR-007 relative
  locator validation, enforceable limits, fixed outcome/exclusion codes,
  hardlink ambiguity state, and portable plus real Windows tests.
- `crates/filesystem-enumeration/`: additive policy hook
  (`EnumerationPolicy::AUDIO_EXPORT`), `max_depth`, hardlink count propagation,
  offline/recall fail-closed policy, optional file-identity requirement, and
  sibling-directory depth coverage failure. Legacy FLP selection, identity,
  and Drive-virtual policy switches remain unchanged; the shared default
  `max_depth: 64` now also tightens FLP scans so trees deeper than 64 path
  components return non-authoritative `ResourceLimit` instead of traversing
  unboundedly. The Windows port reads the existing `FileStandardInfo` link
  count; it still requests metadata attributes only and has no content-read
  method.
- `crates/storage-sqlite/migrations/020_export_enumeration.sql`: forward
  migration adding `exported_audio` and `export_location` with path-free safe
  read model, root-removal detachment, reversible presence, source
  identity/fingerprint, hardlink flags, and replacement retirement history.
  Numbered 020 after live `origin/main` held 001-019 and open PRs #499-#502
  claimed no migration.
- `crates/storage-sqlite/src/exports.rs` and wiring in `lib.rs`/`execution.rs`:
  Rust-owned application/read pages (max 100 items, opaque root/offset cursor),
  ADR-007-form rejection at the writer boundary, rollback-on-failure and
  backup/upgrade/recovery tests, and root-removal preservation.
- `apps/desktop/src-tauri/src/foundation/media_exports.rs`: strict versioned
  commands `enumerate_exports` and `list_export_candidates` behind the opt-in
  `media-enumeration` feature; default builds return fixed
  `unavailable`/`media_enumeration_disabled` envelopes and do not enable the
  desktop traversal commands, while storage links the locator-validation crate
  transitively. Enumeration runs off the command path via `spawn_blocking`,
  captures only an opaque root ID from the database, releases the database
  guard during traversal, re-locks only for authoritative persistence, and
  rejects malformed/extended requests before I/O. Both `enumerate_exports` and
  `list_export_candidates` reject disabled and non-local-NTFS roots with
  `access_denied`/`media_root_not_authorized`; the storage page reader enforces
  the same enabled local-NTFS check for non-command callers.
- `apps/desktop/src-tauri/src/foundation/logging.rs`: `PATH_SIGNAL` now also
  redacts relative audio paths and `.wav`/`.mp3`/`.flac` names as complete
  values; regression tests added.
- Capability/permission files and `tests/desktop-boundary.test.mjs`: only the
  two specific new command permissions are added; broad filesystem/shell/SQL/
  process/opener permissions remain rejected.
- `DATA_MODEL.md`, `SECURITY.md`, and this review record the delivered schema
  and media controls. No client UI or copy is added or changed.

## Threat-model and amendment mapping

| Requirement | Delivered control and evidence |
| --- | --- |
| Metadata-only enumeration, v1 matrix (T-01/T-02/T-06) | Only `.wav`, `.mp3`, `.flac` become candidates; engine port exposes metadata only and no content-read method. Recording-port tests count zero content operations and prove a synthetic >4 GiB candidate is excluded `oversized` without reading; Windows fixture preserves synthetic sentinel bytes and FLP/outside sentinel bytes. No sniff/header/hash/duration extraction. |
| Scanner-consistent authority and authoritative completion | Reuses `enumerate_with_policy` from `crates/filesystem-enumeration`: parent-handle-relative Windows traversal, reparse/DirectoryChanged failure, leaf-reparse exclusion, qualified local-NTFS-only policy; additionally rejects Drive virtual, offline/recall roots and entries, and missing qualified identities. Non-authoritative runs return zero candidates/exclusions; storage apply is only called for authoritative `Complete`, and storage itself only transitions rows when given a valid complete batch for an enabled local-NTFS root. |
| A1 no new path-based authority; explicit media-read boundary | Export commands accept only strict bounded opaque root IDs/cursor; unknown fields, path-like IDs, paths, extensions and oversized bodies reject before I/O. Native code resolves the stored root path; no renderer path enters enumeration or storage. No audio-content read exists in this slice, every candidate reports `content_read_eligible == false`, and stored pages report `refused_media_read_grant_required`. Scanner root configuration alone does not grant content reads; grant/revocation/upgrade behavior is explicitly deferred to the safe local media protocol slice (#506) and documented in SECURITY.md. |
| T-03 path traversal and forbidden locator forms | Storage writer and media boundary call the shared ADR-007 relative-locator validator and reject empty/absolute/UNC/device/ADS/dot-parent/control/bidi/placeholder/wildcard/reserved/trailing-dot-space/short-name/over-depth/over-size/non-v1-extension forms before any write; a rejected batch leaves committed rows unchanged. Locator keys are canonical `LocatorKeyV1` non-root strings. Root scoping and unique active `(root, locator_key)` index prevent cross-root aliasing. |
| A4 hardlinks and ambiguous ownership | Windows port propagates `FileStandardInfo.number_of_links`. Only explicit link count 1 is `Exclusive`; count >1 or missing is `Ambiguous`, stored with enforced `hardlink_count`/`ambiguous_hardlink` consistency and refused in the content-read gate (`refused_ambiguous_hardlink`). Synthetic Windows fixtures create two in-root aliases and an outside-root origin hardlinked into the root; all are observed, flagged ambiguous, and refused. Same-identity/different-name aliases remain separate locators. |
| T-06/A5 bounded enumeration, pages, and evidence | Native limits: 10,000 audio-family observations, depth 64, 100,000 directories, 1,000,000 entries, 32 KiB per path, 4 MiB total path bytes, 4 GiB candidate size, 255 UTF-16/1024-byte display filename, 100-item response page. Limit breaches return fixed `resource_limit`/`invalid` or fixed exclusion reasons with no provisional persistence. Tests cover each public limit, 300-candidate and 65-deep fixtures, page-size rejection, cursor rejection, and bounded exclusion labels. Measurements are recorded separately from these acceptance stops below. |
| T-07/A6 privacy, logging, and sync | Fixed operation/diagnostic codes only (`media_enumeration_disabled`, `media_enumeration_busy`, `media_root_not_authorized`, `media_invalid_cursor`, `media_enumeration_conflict` plus existing closed codes); path-, locator-, and identity-bearing types have no `Debug`/`Serialize`/`Deserialize`. Page/response DTOs contain only opaque IDs, approved bounded display filename, format, size/time, presence, hardlink flag, refusal policy and timestamps; no locator, absolute path, identity, or raw OS error. `SafeDiagnostic`/`PATH_SIGNAL` tests cover relative audio paths and media extensions; persisted logs keep `[REDACTED_PATH]`. Storage has no syncable media path fields; all tables are device-local. |
| A7 sample/export eligibility boundary | No FLP parser/content is invoked by enumeration; API accepts only a native root path, and portable tests prove a planted `.flp` saved-string fixture and unknown formats produce zero candidate observations and zero outside-root requests. FLP sample references grant no enumeration/read/playback authority. Enumeration does not classify stems or sample-like files from names: every supported ordinary file is stored as an unreviewed candidate (with no matcher score/state/confirmation); name/folder proximity cannot auto-confirm or auto-play, and future presentation must label everything unreviewed until the reviewed association workflow. |
| T-08 read-only and safe destinations | No create/rename/move/copy/delete/transcode audio command exists; enumeration is read-only metadata; root removal deletes configuration only and detaches both active and retired export locations, preserving `exported_audio`, locations, and manual history; missing is reversible present→missing→present. Sentinel bytes in storage and Windows tests remain unchanged. |
| T-10 unavailable-file state | Presence includes present, missing, offline, and permission-denied states; this slice writes only `present` and authoritative unseen present-to-missing transitions. Partial/denied/offline/cancelled/root-missing/changed runs never mark missing and leave rows untouched (host and storage tests). Missing rows are retained and restore to present on the next authoritative observation; changed identity/fingerprint retires old rows instead of deleting history. Offline/permission-denied transitions remain later recovery slice work. |
| A8 scope-appropriate validation | No capability is minted and no media source is attached/played in this slice; no autoplay or player exists. Host command is async `spawn_blocking` with one-at-a-time busy gate; no UI was added, so installed playback evidence does not apply to this slice. Installed/malformed playback evidence remains owned by #506/#507 and complete end-to-end evidence by Phase 7 exit. |

## Hardlink policy

`HardlinkState::from_count` maps only `Some(1)` to `Exclusive`; `None`, `0`,
and `>1` map to `Ambiguous`. Storage enforces
`ambiguous_hardlink == (hardlink_count != 1)` for every row, and
`ExportContentReadPolicy` refuses present ambiguous rows with
`refused_ambiguous_hardlink` before the separate media-read grant check.
Enumeration still records ambiguous candidates so the producer can see them,
but they cannot become content-read candidates until a reviewed policy and
protocol slice explicitly change this decision. Synthetic Windows evidence
covers in-root aliases, same identity with different names, and an
outside-root origin linked into the root; the outside name is not enumerated
and the link count exposes the ambiguity.

## Sample/stem boundary (A7)

Names alone cannot reliably distinguish samples, stems, or finished exports.
This slice therefore performs no filename-based stem/sample classification and
never grants playback or read authority. Every supported ordinary file inside
an enabled qualified root is an unreviewed metadata candidate; unsupported
formats and over-limit candidates are excluded with fixed reasons. FLP sample
references are never read or accepted as input. Later matcher UI must present
suggestions as likely/unreviewed with evidence and rule version, never
auto-confirm, and still require the explicit association workflow.

## Limits and measurement evidence (separate)

Product acceptance stops are the enforceable numeric limits listed above.
Measurement evidence below is local host observation only, not a performance
budget or DriveFS/network/decoder qualification.

| Measurement | Environment and result | Limit |
| --- | --- | --- |
| Portable fake-port limit suite | Local Windows debug test harness: 300 candidates accepted in one authoritative run, 65-level traversal returned `resource_limit`; no benchmark timer or throughput claim | Correctness of stops only |
| Windows NTFS fixture suite | Local Windows debug test harness: disposable synthetic-only roots, sparse-size extension, in-root/outside hardlinks, junction and root-junction rejection completed with sentinel bytes unchanged; `cargo test -p fruitboard-media-enumeration --locked` reported 11 passed in 0.05 s | Correctness only |
| `filesystem-enumeration` existing benchmark/profiling | Not re-run for this slice; the added checks are a scalar depth compare, one link-count copy, and an enum-selected extension check; its existing suite reported 51 passed, 2 ignored (ACL/DriveFS host gaps) | No new performance claim |

These stops are enforced natively; they are not accepted as final product
performance budgets, and no decoder/stream limits are claimed here.

## Migration, backup, recovery, and fixture privacy

Migration 020 is a forward-only schema addition with no data rewrite of prior
tables. Tests prove: latest creation includes both tables/indexes; every
supported prior fixture upgrades to latest; a deliberately failing migration
containing the real 020 SQL rolls back schema, ledger, and version to 19;
pre-migration backup is retained and recoverable; export rows survive backup
and `recover_to` with the latest schema; root removal detaches active and
retired rows without deleting assets; and rejected applies leave committed
rows untouched. No audio or FLP fixture is committed: all test files are
generated synthetically inside disposable temporary directories, and existing
repository privacy rules were not weakened. No extension/format/state data is
written to logs or sync; no personal audio or FLP was opened or added.

## Explicit limitations and deferred work

- No content sniffing, header probe, hashing, duration/sample-rate/channel
  extraction, media-read grant, protocol, playback, matcher, association,
  confirmation/override UI, or unavailable-file recovery UI. Issues #504-#508
  own those slices.
- Windows is the authoritative platform; real ACL-denied and streamed
  offline/DriveFS provider hydration behavior is not qualified by this host.
  Offline/recall and Drive-virtual states are covered by deterministic injected
  ports and fail-closed policy tests; real junctions/root junctions and
  hardlinks are covered on disposable NTFS fixtures. macOS/Linux portability
  is untested and unclaimed.
- `offline`/`permission_denied` presence values are reserved in schema/read
  policy; this slice does not write those transitions because non-authoritative
  enumeration leaves committed rows untouched (#508 owns recovery states).
- In-place content edits that preserve identity, size, and modification time
  remain undetectable by metadata enumeration (documented threat-model limit).
- No installed UI playback evidence is applicable to this enumeration-only
  slice (A8 scope-appropriate check); later protocol/player slices require it.

## Checks and handoff

Local checks on this implementation head (2026-12-15, Windows host):

- `cargo fmt --all --check`: passed.
- Warning-denied Clippy passed for `fruitboard-media-enumeration` and
  `fruitboard-filesystem-enumeration`; `fruitboard-storage` (default and
  `--features parser-metadata`); `fruitboard-scan-execution`; and
  `fruitboard-desktop` (default, `--features scan-console`, and
  `--features media-enumeration`).
- `cargo test -p fruitboard-media-enumeration --locked`: 11 passed, 0 failed
  (including real NTFS fixture tests).
- `cargo test -p fruitboard-filesystem-enumeration --locked`: 51 passed, 0
  failed, 2 ignored (existing host-gated ACL/DriveFS fixtures).
- `cargo test -p fruitboard-storage --locked`: 152 passed, 0 failed.
- `cargo test -p fruitboard-scan-execution --locked`: 68 passed, 0 failed, 1
  ignored (existing host-gated fixture).
- `cargo test -p fruitboard-desktop --locked`: 67 passed, 0 failed.
- `cargo test -p fruitboard-desktop --features scan-console --locked`: 145
  passed, 0 failed (includes the feature-gated `FileMetadata` fixtures).
- `cargo test -p fruitboard-desktop --features media-enumeration --locked`: 67
  passed, 0 failed.
- `node --test "tests/*.test.mjs"`: 227 passed, 1 skipped, 0 failed (includes
  capability/CSP boundary and privacy tests); `verify-repository-privacy`
  passed (954 files); `markdownlint` and Prettier checks passed;
  `scripts/check-script-syntax.mjs` syntax-checked 52 files.
- `pnpm.cmd verify:toolchains` is blocked on this host (Node 26.4.0 instead
  of pinned 24.20.0; `rustc`/`uv`/`rustup` not on the default PATH and no
  local `.venv`), so the full root `pnpm check` is left to final-head GitHub
  CI. Cargo checks above used the pinned Rust 1.98.1 binaries explicitly with
  an isolated temporary validation cache; the read-only storage preflight
  passed with 49.16 GiB available before building.

Required final-head CI includes `docs-policy`, `client`, `rust-portable`,
`migration`, `windows-foundation`, `security`, `windows-packaging-smoke`,
`enumeration-windows`, `filesystem-watcher-windows`, and
`scan-execution-windows` (plus `flp-parser-portable`). Exact PR number, head
SHA, and live CI state are recorded in the PR and final handoff; pending checks
are not presented as passing evidence.
