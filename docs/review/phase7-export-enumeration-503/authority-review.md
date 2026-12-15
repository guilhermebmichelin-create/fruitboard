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

> **Reconciliation annotations - 2026-12-15 (docs-only).** The original review
> text is kept verbatim; these notes are added beside it against live `main` at
> `fdc44fd10b0927078efd0c211bcf935ec868a5f1`.
>
> - **`[OUTDATED]` Status:** Issue #503 landed as PR
>   [#510](https://github.com/guilhermebmichelin-create/fruitboard/pull/510),
>   merged 2026-12-15 as squash commit
>   `4cb87d4067b356210102def28309d2bf90d1272c` (PR head
>   `fe64458f1cb32d820863f7425688f9191a83674e`), adding migration 020 and the
>   enumeration slice described here. The "no Phase 7 acceptance claim" caveat
>   remains.
> - **`[SUPERSEDED BY #515]` Scope:** This scope statement is historical to the
>   #503 slice. On live main, issue #504's suggestion-only matcher and
>   association storage landed separately in PR
>   [#515](https://github.com/guilhermebmichelin-create/fruitboard/pull/515),
>   merged 2026-12-15 as squash commit
>   `b0fff3d6e96d09142db4ee7dc69222f00a97de43` (PR head
>   `f48a618a6c4b2c8987574e328be7595eee978610`), adding migration
>   `021_export_associations.sql` (`export_association`, schema version 21).
>   Migration 020 and its enumeration boundary are unchanged by #515.
> - **`[OPEN - #505]`:** Issue #505 (confirmation and manual override) remains
>   open, with the implementation under review in PR
>   [#522](https://github.com/guilhermebmichelin-create/fruitboard/pull/522),
>   not yet merged into main as of 2026-12-15; the confirmation/override and
>   manual-write contract is not delivered or decided here. Issues #506 (safe
>   local media protocol/media-read grant), #507 (player), and #508
>   (unavailable-file recovery) remain unimplemented follow-ups on main.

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

> **Annotations for the delivered-boundary list - 2026-12-15:**
>
> - **`crates/filesystem-enumeration` bullet - `[IMPRECISE - CORRECTION]`:**
>   There is no sibling-specific depth coverage code or test. The shared
>   `max_depth` check emits `CoverageFailureKind::DepthLimit` and
>   non-authoritative `Outcome::ResourceLimit`
>   (`crates/filesystem-enumeration/src/lib.rs` lines 1463-1471), exercised by
>   portable `fruitboard-media-enumeration` limit/deep-traversal tests; the FLP
>   policy still uses the default `max_depth: 64`. The other described policy
>   switches and the Windows metadata-only
>   `FileStandardInfo.number_of_links` read match main.
> - **`020_export_enumeration.sql` bullet - `[VERIFIED; SCHEMA NOW 21]`:**
>   Migration 020 and its numbering rationale are unchanged on main. PR #515
>   later appended migration `021_export_associations.sql`, so the executable
>   schema version is now 21 and "latest" below includes migration 021.
> - **`media_exports.rs` bullet - `[IMPRECISE - CORRECTION]`:** Default builds
>   still register both commands (and their capability entries), but
>   `Service::{enumerate,list}` return the fixed
>   `unavailable`/`media_enumeration_disabled` envelope before database work;
>   traversal wiring is not enabled. `fruitboard-storage` depends
>   unconditionally on the full `fruitboard-media-enumeration` crate (which
>   re-exports `WindowsFilesystemPort` and depends on
>   `fruitboard-filesystem-enumeration`), not only a locator-validation crate.
>   The renderer supplies an opaque root ID; the service resolves the stored
>   `canonical_path` under the database guard, drops the guard for traversal,
>   and re-locks only to persist authoritative results.
> - **Capability/permission bullet - `[SUPERSEDED BY #515]`:** PR #510 added
>   only the two enumeration permissions; PR #515 later added
>   `permissions/media-associations.toml` plus
>   `allow-recompute-export-associations` and
>   `allow-list-export-associations`. Current main therefore exposes four
>   narrow media command permissions while still rejecting broad
>   filesystem/shell/SQL/process/opener permissions and adding no media
>   capability, `media-src`, or asset protocol.
> - **Docs bullet - `[UPDATED BY #515]`:** `DATA_MODEL.md` and `SECURITY.md`
>   now also record the #504 matcher/migration 021 controls, and PR #515
>   updated `ARCHITECTURE.md`; neither PR added client UI or copy. The private
>   path/locator/identity types introduced by #510 still have no
>   `Debug`/`Serialize`/`Deserialize`, while pre-existing
>   `filesystem-enumeration` path-bearing types (`DisplayRelativePath`,
>   `NormalizedLocator`, `LocatorKeyV1`, `QualifiedIdentity`, `FileMetadata`,
>   `Observation`) retain their existing `Debug` derives.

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

> **Annotations for the threat-model table - 2026-12-15:**
>
> - **Scanner-consistent authority row - `[IMPRECISE - CORRECTION]`:** The host
>   command calls storage only after an authoritative `Complete` enumeration
>   (`media_exports.rs`), but `Database::apply_export_enumeration` receives no
>   outcome or completeness flag. It validates the observation batch and
>   requires an enabled `local_ntfs` root transactionally
>   (`crates/storage-sqlite/src/exports.rs` lines 342-383); completeness remains
>   a caller precondition documented at lines 343-351, and a partial valid
>   observation slice passed directly would mark unseen rows missing.
> - **A1 row - `[IMPRECISE - CORRECTION]`:** Every enumeration candidate has
>   `content_read_eligible() == false`, but stored page rows report one of three
>   refusal policies: `refused_media_read_grant_required` for present
>   exclusive-link rows, `refused_ambiguous_hardlink` for present ambiguous
>   rows, and `refused_not_present` for non-present rows
>   (`ExportContentReadPolicy::for_location`, `exports.rs` lines 91-106; tested
>   at lines 704-717 and 781-819). All remain refusal-only.
> - **A4 row - `[IMPRECISE - CORRECTION]`:** The outside-root origin name
>   (`outside-origin.mp3`) is not enumerated; the observed ambiguous in-root
>   names are `inside-a.wav`, `inside-b.WAV`, and
>   `linked-from-outside.mp3`. Both same-identity in-root names remain separate
>   locators. The Windows fixture also leaves the outside sentinels unchanged.
> - **A7 row - `[UPDATED BY #515; IMPRECISE - CORRECTION]`:** Enumeration still
>   does not classify stems/samples; PR #515 / migration 021 now adds the
>   suggestion-only matcher and `export_association` storage (`suggested` rows
>   only, evidence/score/rule version `export-match-v1`; never auto-confirms or
>   plays), while confirmation/override UI and manual writes remain
>   **open/pending** in issue #505 (under review in PR #522, not yet merged into
>   main as of 2026-12-15). Attribution
>   correction: the portable fake-port test registers a `project.flp` filename
>   (no file content); the synthetic planted `.flp` saved-string fixture is in
>   the Windows NTFS test, which also proves outside sentinel bytes are
>   untouched. "Unsupported formats" exclusions cover the ten common audio
>   extensions in `EntrySelection::AudioCandidate`; unrelated/unknown files are
>   ignored, not emitted as exclusions.
> - **T-07/A6 row - `[SCOPE NOTES AFTER #515]`:** No syncable media path field
>   exists; PR #515 adds `export_association`, classified device-local with a
>   code-level future Phase 11 decision-only projection (`decisionId`, `state`,
>   `decidedAtMs` for confirmed/rejected rows only; no paths, labels, evidence,
>   or audio). The no-`Debug`/`Serialize`/`Deserialize` property holds for the
>   new private media-enumeration/storage path/locator/identity types, while
>   pre-existing `filesystem-enumeration` path-bearing types
>   (`DisplayRelativePath`, `NormalizedLocator`, `LocatorKeyV1`,
>   `QualifiedIdentity`, `FileMetadata`, `Observation`) still derive `Debug`.
> - **T-08 row - `[IMPRECISE; #505 OPEN/PENDING]`:** Migration 020 has no
>   manual-history table. Root removal detaches active and retired
>   `export_location` rows and preserves `exported_audio` (tested in
>   `exports.rs`); PR #515's `export_association` references
>   `exported_audio`/`project_file` and root removal does not delete it, but no
>   dedicated association root-removal test exists. Manual decision writes and
>   history remain **open/pending** in issue #505 (under review in PR #522, not
>   yet merged into main as of 2026-12-15); no #505 contract is decided here.
> - **T-10/A8 rows - `[EVIDENCE / SCOPE NOTES]`:** Fake-port media tests cover
>   denied/offline/cancelled/changed non-authoritative outcomes; host tests
>   cover root-missing and disabled roots; storage tests cover
>   disabled/Drive-virtual roots and rejected applies. Host/storage tests do not
>   exercise outcome-specific partial/denied/offline/cancelled storage calls
>   because storage is called only after authoritative completion. After #515,
>   no capability, media protocol, player, autoplay, confirmation UI, or manual
>   write command exists; #515 adds only suggestion-only
>   matcher/storage/commands (see `[OPEN - #505]` above; #506-#508 remain
>   unimplemented).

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

> **Reconciliation annotation - 2026-12-15:** `HardlinkState::from_count` is a
> private helper used by `ExportCandidate::hardlink_state`, and its mapping
> matches this section. There is no separate media-read grant check yet for
> `ExportContentReadPolicy::for_location` to precede: the function returns
> `refused_not_present`, `refused_ambiguous_hardlink`, or the fallback
> `refused_media_read_grant_required`. PR #515's matcher uses the stored
> `ambiguous_hardlink` flag only as suggestion evidence
> (`ambiguous_hardlink_unreviewed`, weight `-5`) and adds no content-read
> authority.

## Sample/stem boundary (A7)

Names alone cannot reliably distinguish samples, stems, or finished exports.
This slice therefore performs no filename-based stem/sample classification and
never grants playback or read authority. Every supported ordinary file inside
an enabled qualified root is an unreviewed metadata candidate; unsupported
formats and over-limit candidates are excluded with fixed reasons. FLP sample
references are never read or accepted as input. Later matcher UI must present
suggestions as likely/unreviewed with evidence and rule version, never
auto-confirm, and still require the explicit association workflow.

> **Reconciliation annotation - `[PARTIALLY SUPERSEDED BY #515; #505 OPEN]`:**
> Enumeration still performs no filename-based classification or content read.
> PR #515 / migration 021 now provides the suggestion-only native matcher and
> `export_association` storage: suggestions are stored only as `suggested`, with
> evidence, score, and rule version `export-match-v1`, presentation `likely`,
> review state `unreviewed_suggestion`, explicit unreviewed stem/sample-like
> heuristic classification, and `requiresExplicitConfirmation: true`; they never
> auto-confirm or play. No matching UI, explicit confirmation/override UI, or
> manual-decision writer exists yet; that remains **open/pending** in issue #505
> (under review in PR #522, not yet merged into main as of 2026-12-15).

## Limits and measurement evidence (separate)

Product acceptance stops are the enforceable numeric limits listed above.
Measurement evidence below is local host observation only, not a performance
budget or DriveFS/network/decoder qualification.

| Measurement | Environment and result | Limit |
| --- | --- | --- |
| Portable fake-port limit suite | Local Windows debug test harness: 300 candidates accepted in one authoritative run, 65-level traversal returned `resource_limit`; no benchmark timer or throughput claim | Correctness of stops only |
| Windows NTFS fixture suite | Local Windows debug test harness: disposable synthetic-only roots, sparse-size extension, in-root/outside hardlinks, junction and root-junction rejection completed with sentinel bytes unchanged; `cargo test -p fruitboard-media-enumeration --locked` reported 11 passed in 0.05 s | Correctness only |
| `filesystem-enumeration` existing benchmark/profiling | Not re-run for this slice; the added checks are a scalar depth compare, one link-count copy, and an enum-selected extension check; its existing suite reported 51 passed, 2 ignored (ACL/DriveFS host gaps) | No new performance claim |

> **Annotations for the measurement table - 2026-12-15:**
>
> - **`[IMPRECISE - CORRECTION]` Windows NTFS fixture:** The oversized fixture is
>   extended with `set_len(4096)` and tested against a lowered 1024-byte limit
>   (`windows_tests.rs` lines 108-115, 138, 190), not a sparse-attribute or
>   4 GiB fixture; the `>4 GiB` exclusion is the portable fake-port metadata
>   test (`MAX_EXPORT_CANDIDATE_BYTES + 1`).
> - **`[IMPRECISE - CORRECTION]` filesystem-enumeration changes:** PR #510 also
>   added `EnumerationPolicy`/`EntrySelection` (replacing the FLP-only name
>   check), `CoverageFailureKind::{OfflineOrRecall, FileIdentityUnavailable,
>   DepthLimit}`, offline/recall and required-identity rejection branches, and
>   the extended Windows metadata-only `FileStandardInfo.number_of_links` read,
>   in addition to the depth compare, link-count propagation, and extension
>   selection. These are correctness controls, not a performance claim. The
>   existing 51 passed / 2 ignored count matches current test definitions.
> - **`[HISTORICAL]` Local observations:** These are dated local host
>   observations for the PR #510 head, not a benchmark or current-main test
>   count (later PR #515 added the matcher suite and more tests; see PR #515's
>   review and the checks annotation below).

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

> **Reconciliation annotation - `[IMPRECISE; SCHEMA NOW 21]`:** Migration 020
> and its rollback/backup/recovery tests remain on main, and the supported
> fixture upgrade loop covers `0..=MIGRATIONS.len()` (now 21 after PR #515's
> migration 021). There is no single explicit test that asserts both new tables
> and all export indexes on fresh latest creation; export tables/indexes are
> exercised by storage tests, the 020 rollback test asserts both tables are
> absent at v19, and the backup/recovery test asserts the active
> `export_location_active_locator` index. PR #515 added analogous 021
> rollback/backup/recovery coverage without altering migration 020. The
> repository-wide sentence "No audio or FLP fixture is committed" is
> inaccurate: `fixtures/parser-corpus/` contains 57 committed `.flp` files
> under its manifest (no audio). This slice adds no audio or FLP fixture; all
> of its tests generate synthetic temp data and existing privacy rules were
> unchanged.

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

> **Reconciliation annotation - `[OUTDATED IN PART]`:** Matcher and association
> storage/commands are no longer deferred: PR #515 / migration 021 delivered the
> suggestion-only matcher, `export_association`, and
> `recompute_export_associations`/`list_export_associations`. Still absent on
> main: confirmation/override UI and manual-decision writes (#505,
> **open/pending**, under review in PR #522, not yet merged into main as of
> 2026-12-15), media-read grant/protocol (#506),
> player (#507), and unavailable-file recovery UI (#508). The other
> metadata-only, platform, offline/permission-denied, in-place-edit, and
> no-UI-playback limitations above remain current.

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

> **Reconciliation annotation - `[UPDATED HANDOFF]`:** PR #510 merged as
> `4cb87d4067b356210102def28309d2bf90d1272c` with PR head
> `fe64458f1cb32d820863f7425688f9191a83674e`; GitHub reports its required checks
> passed. The test counts above are historical observations at the #510 head:
> PR #515 later added the matcher crate (7 tests), storage association tests
> (its review records 157 storage tests), desktop tests (69), node policy tests
> (230 tests / 229 passed / 1 skipped), and added `fruitboard-export-matcher`
> and `--features export-matcher` CI steps. Current main privacy verification
> reports 978 files (977 tracked files in the landed `b0fff3d` tree), not the
> 969 recorded in PR #515's review. `fruitboard-media-enumeration` (11 tests)
> and filesystem-enumeration (51 passed / 2 ignored) definitions remain as
> stated. Exact current CI state for merged PR #510 is no longer pending.
