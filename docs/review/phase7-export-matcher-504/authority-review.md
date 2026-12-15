# Phase 7 export matcher native authority review

Status: **Issue #504 implementation for owner review; not merged, no Phase 7
acceptance claim.**
Date: 2026-12-15.
Issue: [#504](https://github.com/guilhermebmichelin-create/fruitboard/issues/504).
Entry gate: accepted media threat model
([README](../phase7-media-threat-model/README.md), SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`) with
amendments A1-A8.
Scope: the **second** Phase 7 slice only (suggestion-only export matcher).
Issues #505 (confirmation/override UI and manual writes), #506 (safe local
media protocol and explicit media-read grant), #507 (player), and #508
(unavailable-file recovery) are separate follow-ups and are not implemented
here. No new user-facing UI or player is added.

> **Reconciliation annotations - 2026-12-15 (docs-only).** The original review
> text is kept verbatim; these notes are added beside it against live `main` at
> `fdc44fd10b0927078efd0c211bcf935ec868a5f1`.
>
> - **`[OUTDATED]` Status:** Issue #504 landed as PR
>   [#515](https://github.com/guilhermebmichelin-create/fruitboard/pull/515),
>   merged 2026-12-15 as squash commit
>   `b0fff3d6e96d09142db4ee7dc69222f00a97de43` on top of PR #510's migration 020;
>   PR head `f48a618a6c4b2c8987574e328be7595eee978610` has the same tree. The
>   "no Phase 7 acceptance claim" caveat remains.
> - **`[OPEN - #505]`:** Issue #505 (confirmation and manual override) remains
>   open, with the implementation under review in PR
>   [#522](https://github.com/guilhermebmichelin-create/fruitboard/pull/522),
>   not yet merged into main as of 2026-12-15. On main, migration 021 already
>   allows `confirmed`/`rejected` rows with `manual_override_at_ms`, but no
>   confirm/reject command or UI exists; tests seed such rows via direct SQL
>   (`set_manual`), and `list_export_association_decision_projection` only reads
>   them. The #505 contract is not delivered or decided here. Issues #506 (safe
>   local media protocol/media-read grant), #507 (player), and #508
>   (unavailable-file recovery) also remain unimplemented follow-ups on main.

## Owner summary

Fruitboard can now suggest which already-enumerated audio export likely belongs
to which project, and save each suggestion with its evidence, score, and rule
version so the later confirmation screen can show "likely" instead of a bare
number. Matching reads only stored display names and stored folder proximity;
it never touches the filesystem, audio bytes, hashes, a parser, the network, or
playback. Suggestions are always stored as `suggested`; recomputation never
confirms anything, never plays anything, never grants audio-read authority,
and never overwrites a manual confirm/reject or forgets a rejection. The owner
still makes the final association decision in the next slice.

> **Annotations for the owner summary - 2026-12-15:**
>
> - **`[IMPRECISE - CORRECTION]` Matching inputs:** Storage matching reads more
>   than display names and folder proximity. `load_match_candidates` and
>   `load_match_projects` (`crates/storage-sqlite/src/associations.rs` lines
>   146-253) read stored export `display_filename`, `byte_size`,
>   `modified_at_ns`, `ambiguous_hardlink`, locator/folder components, and root
>   ID, plus project `display_filename`, `modified_at_ms`, relative folder
>   components, and root ID (IDs also drive sorting/output). The matcher uses
>   this stored metadata for modified-time, tiny-file, hardlink, and
>   same/different-root evidence. It still reads no filesystem/audio/parser/
>   network/hash data and never touches audio bytes.
> - **`[OPEN - #505]`:** "The owner still makes the final association decision
>   in the next slice" remains pending: no manual confirm/reject command or UI
>   exists on main; see the status annotation above.

## Delivered boundary and files

- `crates/export-matcher/` (new workspace crate): pure deterministic
  `ExportMatcher` boundary with validated candidate/project metadata inputs,
  bounded work limits, fixed outcomes, fixed evidence vocabulary, bounded
  text/evidence labels, ambiguity evidence, stem/sample-like unreviewed
  classification, and portable tests. No `std::fs`, `std::net`,
  `std::process`, audio, network, parser, SQLite, hash, or clock dependency;
  path-bearing inputs have no `Debug`/`Serialize` implementation.
- `crates/export-matcher/src/limits.rs`: enforce 10,000 candidates, 10,000
  projects, 1,000,000 pair comparisons, 20,000 suggestions, 16 evidence
  clauses, 64 folder components / 32 KiB, bounded tokens, and fixed outcomes.
- `crates/export-matcher/src/text.rs`: bounded safe-text validation for
  display metadata, folder components, and evidence labels (256 UTF-8 bytes /
  128 UTF-16 units; rejects controls, bidi controls, path separators,
  HTML/URL punctuation, fullwidth lookalikes, placeholders, and oversized
  text).
- `crates/storage-sqlite/migrations/021_export_associations.sql`: forward
  migration adding `export_association` with one authoritative state per
  project/export pair, bounded/valid evidence JSON, score `0..=100`, bounded
  rule/algorithm version, manual override timestamp, and consistency checks.
  Numbered 021 after live `origin/main` held 001-020 following #510 and open
  PRs #511-#514 claimed no migration when prepared on 2026-12-15.
- `crates/storage-sqlite/src/associations.rs` and wiring in `lib.rs`:
  Rust-owned suggestion recomputation and bounded path-free read pages,
  rollback-on-failure and backup/upgrade/recovery tests, deterministic replay,
  rejection memory, algorithm-version behavior, and decision-only future sync
  projection.
- `apps/desktop/src-tauri/src/foundation/media_associations.rs`: strict
  versioned commands `recompute_export_associations` and
  `list_export_associations` behind the opt-in `export-matcher` feature; default
  builds return fixed `unavailable`/`export_matcher_disabled` envelopes before
  database work. Recompute runs off the command path via `spawn_blocking` with
  a one-at-a-time busy gate; malformed/extended requests carrying paths,
  scores, evidence, or injection fields reject before I/O.
- `apps/desktop/src-tauri/permissions/media-associations.toml`,
  `capabilities/main.json`, `tests/desktop-boundary.test.mjs`: only the two
  specific new command permissions are added; broad filesystem/shell/SQL/
  process/opener permissions remain rejected. No `media-src`, asset protocol,
  or media capability is added.
- `crates/storage-sqlite/src/errors`/desktop `errors.rs`: fixed diagnostic codes
  `export_matcher_disabled`, `export_matcher_busy`, `export_matcher_conflict`,
  and `export_matcher_invalid_cursor`.
- `DATA_MODEL.md`, `SECURITY.md`, `ARCHITECTURE.md`, and this review record the
  delivered schema, suggestion-only/manual-authority contract, and media
  controls. No client UI or copy is added.

> **Annotations for the delivered-boundary list - 2026-12-15:**
>
> - **`crates/export-matcher/` bullet - `[IMPRECISE - DEPENDENCY/SOURCE
>   SCOPE]`:** The matcher's own source is pure (no I/O, audio, clock, hash,
>   parser, or SQLite), and `MatchCandidate`/`MatchProject` have no
>   `Debug`/`Serialize`. Direct dependencies are `fruitboard-media-enumeration`,
>   `serde`, and `serde_json`; through `fruitboard-media-enumeration` the
>   transitive dependency graph includes `fruitboard-filesystem-enumeration`
>   (Windows filesystem FFI/time). The static test inspects only `src/lib.rs`
>   substrings and direct `Cargo.toml` tokens for four names, not
>   `text.rs`/`limits.rs` or transitive dependencies.
> - **`limits.rs` bullet - `[IMPRECISE - CORRECTION]`:** `limits.rs` defines the
>   numeric limit/version constants. `MAX_EVIDENCE_CLAUSES = 16`, `MatchLimits`,
>   `MatchOutcome` (`complete`/`invalid`/`resource_limit`),
>   `MIN_SUGGESTION_SCORE` (40), `MAX_EVIDENCE_JSON_BYTES` (4096), and
>   `EXPORT_MATCH_ALGORITHM_VERSION` (`export-match-v1`) live in `lib.rs` lines
>   33-135; enforcement is in `ExportMatcher::evaluate_with_limits`.
> - **`text.rs` bullet - `[IMPRECISE - CORRECTION]`:** The 256 UTF-8 bytes / 128
>   UTF-16 units bound applies to evidence labels (`MAX_EVIDENCE_TEXT_BYTES` /
>   `MAX_EVIDENCE_TEXT_UTF16`). Display metadata uses 1024 UTF-8 bytes / 255
>   UTF-16 units (`MAX_DISPLAY_TEXT_BYTES`, `MAX_DISPLAY_TEXT_UTF16`; candidate
>   filenames also pass `validate_display_filename`), and folder components are
>   bounded per component at 1024 bytes / 255 UTF-16 and overall at 64
>   components / 32 KiB.
> - **Migration 021 bullet - `[HISTORICAL NUMBERING NOTE]`:** The 021 rationale
>   matches the migration header; on live main #511/#512/#513/#514 have since
>   merged without migrations (#513 was docs-only), with 021 still last on the
>   cited reconciliation base `fdc44fd` (`crates/storage-sqlite/src/migrations.rs`
>   lines 106-112). This does not change migration 021's position on that base.
> - **`associations.rs` bullet - `[IMPRECISE - ROLLBACK SCOPE]`:** The
>   rollback-on-failure test is specifically migration-021 rollback
>   (`association_migration_rolls_back_and_backup_recovery_preserves_decisions`,
>   `associations.rs` lines 1055-1159). There is no failure-injection test for a
>   recompute transaction write failure, though recompute runs in one
>   `self.transaction(...)`.
> - **`media_associations.rs` bullet - `[CLARIFICATION]`:** Desktop feature
>   `export-matcher = []` is an empty feature (`Cargo.toml` line 21). The matcher
>   crate is linked unconditionally through `fruitboard-storage`; both commands
>   are always registered and permitted. The feature toggles service behavior:
>   with it off, schema-valid requests receive the fixed
>   `unavailable`/`export_matcher_disabled` envelope before database work; with
>   it on, enabled recompute/list behavior runs.
> - **`errors` bullet - `[IMPRECISE - CORRECTION]`:** There is no
>   `crates/storage-sqlite/src/errors` path. Storage's closed error type is
>   `crates/storage-sqlite/src/error.rs` (`StorageError` with `storage_conflict`,
>   `storage_invalid_cursor`, `storage_busy`, etc.), which defines no
>   `export_matcher_*` code. The four matcher diagnostic codes live in
>   `apps/desktop/src-tauri/src/foundation/errors.rs` lines 126-137, 180-183;
>   `foundation/media_associations.rs` lines 136-150 maps storage
>   `InvalidCursor`/`Conflict`/`Busy` to them.

## Threat-model and amendment mapping

| Requirement | Delivered control and evidence |
| --- | --- |
| Suggestion-only contract (T-11, T-01) | `ExportMatcher` emits only `suggested` suggestions with `reviewState: unreviewed_suggestion`, `presentation: likely`, and `requiresExplicitConfirmation: true`. Storage recomputation inserts/updates only `state = 'suggested'` rows in one transaction; it never writes confirmed/rejected, never auto-confirms, never overwrites manual rows, and never deletes associations. Matcher and storage tests assert only suggested rows after recompute/rescan/restart and assert manual confirmed/rejected rows are byte-identical after recomputation and algorithm-version changes. |
| Evidence, not bare scores (T-01/T-11) | Every suggestion persists `score`, `algorithm_version` (`export-match-v1`), and typed evidence JSON with fixed clause codes, deterministic weights, ambiguity classification, name-heuristic classification, bounded truncated labels, evidence schema version 1, and rule version. Tests assert evidence/rule-version persistence, deterministic replay, and rule-version change behavior. |
| Authority boundary (A1/A7/T-01) | Candidate/project inputs accept only validated display filenames and bounded stored relative folder components; no saved FLP path or sample reference is an input. The matcher crate has no filesystem/network/process/audio/hash dependency and static source/Cargo tests prove it; planted or outside-root strings are rejected/bounded as text and storage tests prove outside sentinel bytes are unchanged and planted `metadata_snapshot` sample references never become suggestions or evidence. FLP sample references grant no audio-read, playback, or association eligibility authority. |
| A1 no new path authority / no media-read grant | Renderer commands accept no paths or media identities, only strict version fields/page cursor; Rust resolves stored rows from SQLite without touching files. No media-read grant is added: every candidate still reports `refused_media_read_grant_required` or `refused_ambiguous_hardlink`, and the explicit grant/revocation/existing-root upgrade contract remains in #506. No socket, protocol, playback session, or capability mint exists in this slice. |
| Manual-state preservation and rejection memory (T-11) | Unique `(project_file_id, exported_audio_id)` index gives one authoritative state; recomputation skips any non-suggested row and never deletes suggestions/manual rows on missing, rescan, restart, disabled/removed roots, or version change. Manual decisions are authoritative; tests cover confirmed and rejected preservation across rescans, missing files, restart, and v1→v2 matcher version change. |
| Stem/sample-like boundary (A7) | Name heuristics never claim reliable classification. Stem/sample-like names carry `stem_or_sample_like_name_heuristic_unreviewed` classification plus an explicit unreviewed evidence clause and remain suggestion rows until the reviewed confirmation workflow; they are not excluded as fact, confirmed, read, or played. Tests include `kick.wav`, `mixer_2.wav`, and `My Song Loop.wav`. |
| Bounded matching (A5/T-06) | Enforceable numeric limits and fixed outcomes are documented in the matcher README and code; limit breaches return `resource_limit` with zero suggestions and zero writes; invalid metadata returns `invalid`/rejects input; evidence labels are truncated on character boundaries; pages are bounded to 100 items with opaque cursor rejection. Tests cover each limit, many-candidate (300) input, 65-level folder rejection, page-size/cursor rejection, and clause bounds. Matching performs no audio-body read, content sniff, or full-file hash. |
| Strict contracts and privacy (T-07/B2/B4/B6) | Renderer requests are strict `schemaVersion: 1` objects with `deny_unknown_fields`; `recompute_export_associations` accepts no paths/scores/evidence/IDs/version, and `list_export_associations` accepts only page size and opaque cursor. Tests reject paths, scores, evidence, injected algorithm versions, oversized bodies, and malformed cursors before I/O. Read pages contain only opaque IDs, approved bounded display labels, state, score, rule version, validated evidence, and timestamps; no locator, root ID, folder, identity, or raw OS/parser data. Logs/diagnostics use fixed codes only and tests assert no filenames, paths, evidence, or cursors. Path-bearing inputs add no `Debug`/`Serialize`. Future sync projection returns only decision identity/state/decision time for confirmed/rejected rows; tests assert exact keys and no labels/paths/evidence/suggestions. |
| Safe text handling (T-01/T-07/T-09) | Unicode text is preserved literally; bidi controls, controls, separators, markup/URL punctuation, fullwidth lookalikes, placeholders, and oversized labels are rejected or bounded as text; evidence labels are truncated on char boundaries. Evidence/summary labels are plain strings never interpreted as HTML or used to build URLs. Tests cover Unicode, bidi/control rejection, oversized names, hostile markup/URLs, fullwidth angle brackets, and bounded evidence validation. |
| Manual decisions are authoritative; algorithm versions (T-11) | Documented in DATA_MODEL, SECURITY, matcher README, and this review. v1 suggestions update to v2 on deterministic recompute; manual confirmed/rejected rows keep original version/evidence/state/timestamp. |
| Migration, backup, recovery, fixtures | Migration 021 is forward-only with a pre-migration backup; failing-migration test appends a failing probe to real 021 SQL and proves schema/ledger/version roll back to 20 with no `export_association` table; every supported fixture upgrade test covers v0..v21; backup and `recover_to` preserve associations/manual decisions and indexes. No audio or FLP fixture is committed; all repository test data is synthetic and generated in disposable temp directories; sentinel bytes unchanged. |
| A4 hardlink boundary | Matching accepts the stored `ambiguous_hardlink` flag only as suggestion evidence (`ambiguous_hardlink_unreviewed`, small penalty) and never as a content-read authority; every stored candidate still reports `refused_media_read_grant_required` or `refused_ambiguous_hardlink`, and no media-read grant or playback capability exists. |
| A8 scope-appropriate validation | No confirmation/rejection UI, manual write command, playback session, media protocol, capability mint, or player exists in this slice. No autoplay or audio source is attached. Host commands are bounded DB/CPU work; recompute runs off the command path with a busy gate. Installed playback/malformed-media evidence remains owned by #506/#507 and complete end-to-end evidence by Phase 7 exit. |

> **Annotations for the threat-model table - 2026-12-15:**
>
> - **Suggestion-only contract row - `[IMPRECISE; #505 OPEN]`:** The
>   `reviewState: unreviewed_suggestion`, `presentation: likely`, and
>   `requiresExplicitConfirmation: true` fields live inside the persisted
>   `MatchEvidence` (`evidence`) object; the suggestion/read state is
>   `suggested`. Manual confirmed/rejected rows in tests are seeded via the
>   direct-SQL `set_manual` helper (no product writer on main; #505 under review
>   in PR #522, not yet merged into main as of 2026-12-15). Tests assert
>   suggested-only rows after initial recompute and reopen,
>   and compare manual rows using derived `ExportAssociationSummary` equality,
>   not raw byte comparison. See also the manual-state row note below.
> - **Authority boundary row - `[IMPRECISE - CORRECTION]`:** Candidate/project
>   inputs include stored metadata beyond display filenames and folder
>   components: candidate `byte_size`, `modified_at_ns`, `ambiguous_hardlink`,
>   root ID, and folder components; project `modified_at_ms`, root ID, display
>   filename, and folder components (plus opaque IDs). No saved FLP path or
>   sample reference is accepted; the purity/dependency qualification above
>   applies.
> - **A1 row - `[IMPRECISE - CORRECTION]`:** Present non-ambiguous candidates
>   report `refused_media_read_grant_required` and present ambiguous-hardlink
>   candidates report `refused_ambiguous_hardlink`; non-present stored rows can
>   report `refused_not_present` (`exports.rs` lines 91-106). The matcher loader
>   only selects `presence = 'present'` candidates (`associations.rs` lines
>   153-156). No media-read grant, protocol, playback, or capability is added;
>   #506 remains unimplemented/pending.
> - **Manual-state preservation and rejection memory row - `[OPEN - #505; TEST
>   SCOPE CORRECTION]`:** Manual decisions are schema-supported and preservation
>   behavior is implemented, but tests seed confirmed/rejected rows via direct
>   SQL (`set_manual`) because #505 has no manual-decision writer/UI on main yet
>   (#505 under review in PR #522, not yet merged into main as of
>   2026-12-15). Existing tests cover seeded rejected+confirmed rows
>   across rescan, missing-file rescan, and a v2 matcher run (derived-struct
>   equality), plus rejected-row preservation through backup/`recover_to`; the
>   reopen/restart test covers suggested rows only. There is no direct test of
>   disabled/removed-root preservation or of a surviving suggested row updating
>   from v1 to v2. The v2 run uses the test-injected
>   `ExportMatcher::with_algorithm_version("export-match-v2")`; production
>   remains `export-match-v1`. Do not treat #505 scope/design as decided.
> - **Bounded matching row - `[IMPRECISE - CORRECTION]`:** `validate_folder`
>   rejects >64 components and >32 KiB (`lib.rs` lines 956-978) and tokenization
>   bounds tokens, but the matcher/storage tests do not cover folder-component,
>   folder-byte, or token limits, and there is no 65-level folder rejection test
>   (the only `65` is an invalid algorithm-version length test). Covered are
>   limit outcomes for candidates/projects/comparisons/suggestions/evidence
>   clauses, raised-limit rejection, duplicate-ID invalid, the 300-candidate
>   case, clause bounds, and storage/desktop page-size/cursor rejection.
>   Invalid metadata is rejected by matcher constructors or storage
>   `Conflict`/`export_matcher_conflict`; invalid limits, duplicate IDs, or
>   failed internal evidence validation produce summary outcome `invalid`.
>   Page limit 100 and opaque cursor rejection match the code.
> - **A4 row - `[IMPRECISE - CORRECTION]`:** For present stored candidates, the
>   two named refusal policies apply; missing/offline/permission-denied rows
>   report `refused_not_present`. `ambiguous_hardlink_unreviewed` weight is
>   `-5`; matching treats it only as suggestion evidence, never content-read
>   authority.
> - **A8 row - `[STILL TRUE; #505 OPEN]`:** No confirmation/rejection UI,
>   manual write command, playback session, media protocol, capability mint, or
>   player exists on main. However recompute loads all enabled local-NTFS
>   candidate/project rows before matcher bounds (`load_match_*` have no SQL
>   `LIMIT`), so "bounded DB/CPU work" is bounded at evaluation, not explicitly
>   capped at SQL materialization. #505 (manual UI/writes) and #506/#507
>   (protocol/player) remain open/unimplemented.
> - **Migration, backup, recovery, fixtures row - `[IMPRECISE - CORRECTION]`:**
>   No audio fixture and no new FLP fixture is added by this slice; all test
>   data added here is synthetic in disposable temp directories and sentinel
>   bytes are unchanged. Repository-wide, 57 `.flp` files are committed under
>   `fixtures/parser-corpus/` (53 privacy-sanitized GUI-save derivatives plus 4
>   robustness fixtures per its manifest); that manifest-governed corpus
>   predates this slice and is untouched.
> - **Stem/sample-like boundary row - `[STILL CURRENT; #505 OPEN]`:** The
>   classification/clause codes and `kick.wav`, `mixer_2.wav`, and
>   `My Song Loop.wav` tests match main; the reviewed confirmation workflow
>   remains pending in #505 (under review in PR #522, not yet merged into main
>   as of 2026-12-15).
> - **Manual decisions and algorithm versions row - `[OPEN - #505;
>   CLARIFICATION]`:** Current production matcher remains `export-match-v1`;
>   `export-match-v2` is test-injected via
>   `ExportMatcher::with_algorithm_version`. Storage updates a surviving
>   suggested row when version/evidence changes (`associations.rs` lines
>   387-410), but the existing storage test does not include a surviving
>   suggested row in its v2 run, and manual confirmed/rejected rows are
>   direct-SQL seeded pending #505. The matcher README documents manual
>   authority, evidence, and rule version, but not the version-change update
>   scenario; DATA_MODEL and SECURITY do.

## Algorithm and evidence contract (v1)

- Deterministic tokenization normalizes Unicode case and splits on
  non-alphanumeric boundaries with bounded token count/length.
- Evidence clauses include exact normalized stem, stem after recognized export
  suffix/version tokens, bounded token overlap, folder relation (same folder,
  nested export folder, nearby, distant, different root), modified-time
  relation, tiny-file size heuristic, stem/sample-like unreviewed heuristic,
  ambiguous hardlink flag, and ambiguity penalties for multiple candidates per
  project or multiple projects per candidate.
- Duplicate stems/ambiguous candidates produce separate suggestion rows ordered
  by `(project_file_id, exported_audio_id)`; they are never collapsed into one
  auto-confirmation or auto-play result.
- Folder components are used only for proximity comparison and never persisted
  in evidence, responses, or logs. Display labels in evidence are bounded to
  256 UTF-8 bytes / 128 UTF-16 units.
- The matcher is independent of wall-clock time; tests use fixed metadata
  values and sort inputs by opaque ID internally, so replay is order-independent
  and byte-deterministic.

## Limits and measurement evidence (separate)

Product acceptance stops are the enforceable numeric limits in
`crates/export-matcher/src/limits.rs` and the matcher README. Measurement below
is local host observation only, not a performance budget or qualification
claim.

| Measurement | Environment and result | Limit |
| --- | --- | --- |
| Matcher crate test suite | Local Windows debug test harness: 7 tests passed in 0.01 s; includes 300-candidate ambiguity case, limit outcomes, deterministic replay, planted/outside text rejection, and safe-text bounds | Correctness of stops only |
| Storage suggestion suite | Local Windows debug test harness: 157 storage tests passed including 5 new association/migration tests and the existing backup/upgrade matrix; parser-metadata feature suite 192 passed, 1 ignored (existing subprocess helper) | Correctness only |
| Desktop export-matcher suite | Local Windows debug test harness: 69 tests passed in 7.24 s (feature enabled) including strict contracts, off-command-path recompute, disabled default envelope, and no path/evidence log assertions; default workspace suite also 69 passed | Correctness only |
| Policy / node suites | `node --test "tests/*.test.mjs"`: 229 passed, 1 skipped (existing non-Windows FIFO skip), 0 failed; client 642 Vitest tests passed | Policy correctness only |

> **Annotations for the measurement table - 2026-12-15:**
>
> - **`[IMPRECISE - COVERAGE DESCRIPTION]` Desktop suite:** With the feature
>   enabled, the 69-test suite includes strict request contracts, enabled
>   recompute/list, busy gate, and no path/evidence/cursor log assertions; the
>   disabled-default-envelope test is compiled in default builds
>   (`#[cfg(not(feature = "export-matcher"))]`) and appears in the default
>   69-test suite instead. The off-command-path `spawn_blocking` assertion,
>   capability/CSP checks, and media-protocol assertions are Node policy tests
>   in `tests/desktop-boundary.test.mjs` lines 395-430, not desktop Rust tests.
>   Timing is a local observation only.
> - **`[IMPRECISE - PRIVACY FILE COUNT]`:** Current main
>   `node scripts/verify-repository-privacy.mjs` run on 2026-12-15 reports
>   978 files at `fdc44fd` (977 tracked files in landed tree
>   `b0fff3d`/`f48a618`), not 969. The other recorded local test counts match
>   current static test definitions where checked (matcher 7, default storage
>   157, parser-metadata 192 passed/1 ignored, unified 216 passed/2 ignored,
>   desktop 69/69); timings and free-space figures remain local observations.

These stops are enforced natively; they are not accepted as final product
performance budgets, and no audio/decode/stream limits or macOS/Linux
qualification are claimed.

## Explicit limitations and deferred work

- Manual confirmation/rejection commands and UI are owned by #505; this slice
  intentionally has no manual-decision writer command and no user-facing UI.
- No content sniffing, header probe, duplicate hashing, media-read grant,
  media protocol, playback, player, audio writes, external folders,
  artwork/tags, or unavailable-file recovery UI. Matching never hashes audio.
- Existing unreviewed suggestions whose files disappear remain preserved as
  rows (never deleted) and are not re-created for missing candidates; later
  recovery/confirmation slices can present or resolve them.
- Windows is the authoritative platform; matching logic is portable and tested
  portably, but macOS/Linux qualification is unverified and unclaimed.
- Installed playback and malformed-media evidence is not applicable to this
  metadata-only slice (A8 scope-appropriate check); later protocol/player slices
  require it.

> **Reconciliation annotation - `[#505/#506/#507/#508 OPEN]`:** Manual
> confirmation/rejection commands and UI are still absent on main; issue #505 is
> open, with the implementation under review in PR #522, not yet merged into
> main as of 2026-12-15 (manual rows in tests are direct-SQL seeded).
> #506 (safe local media protocol/media-read grant), #507 (player), and #508
> (unavailable-file recovery) remain unimplemented. The metadata-only,
> missing-row-preservation, Windows-authoritative, and no-installed-playback
> limitations above remain current. The future sync projection exists only as
> code-level `list_export_association_decision_projection` and returns rows only
> for manually confirmed/rejected states, which no product command can yet
> create.

## Checks and handoff

Local checks on this implementation head (2026-12-15, Windows host):

- `cargo fmt --all --check`: passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: passed.
- `cargo clippy -p fruitboard-desktop --features export-matcher --all-targets --locked -- -D warnings`: passed.
- `cargo test --workspace --locked`: passed (matcher 7, desktop default 69, storage unified-feature 216 passed / 2 ignored, and existing crate suites).
- `cargo test -p fruitboard-export-matcher --locked`: 7 passed, 0 failed.
- `cargo test -p fruitboard-storage --locked`: 157 passed, 0 failed.
- `cargo test -p fruitboard-storage --features parser-metadata --locked`: 192 passed, 1 ignored (existing subprocess helper).
- `cargo test -p fruitboard-desktop --features export-matcher --locked`: 69 passed, 0 failed.
- `node --test "tests/*.test.mjs"`: 230 tests, 229 passed, 1 skipped, 0 failed (includes capability/CSP boundary tests).
- `pnpm privacy:check`: passed (969 files); `pnpm lint:docs`, `pnpm lint:scripts` (52 files), `pnpm format:check`: passed.
- `pnpm --recursive --if-present lint`, `typecheck`, `test` (client 48 files / 642 tests), and `pnpm --filter @fruitboard/client build`: passed.
- `pnpm verify:sqlite:embedded`: passed (SQLite 3.55.0 meets 3.51.3 minimum).
- `pnpm verify:toolchains` is blocked on this host (Node 26.4.0 instead of
  pinned 24.20.0; `uv` absent from PATH; no local `.venv`), so the full root
  `pnpm check` command cannot pass locally and is left to final-head CI. Cargo
  checks used pinned Rust 1.98.1 explicitly with one isolated temporary
  validation cache; the read-only storage preflight passed with 45.36 GiB
  available before building (estimated output 2 GiB, reserve 30 GiB).

Cache/handoff: one task-local disposable validation cache outside the
repository was used sequentially by this task only; no hardlinks were created
into retained evidence. Private measurement/evidence notes stay outside the
repository so source and evidence remain separate. Rebuilding from this cache
may require only incremental work; no user data or repository files were
deleted.

Required final-head CI includes `docs-policy`, `client`, `rust-portable`,
`migration`, `windows-foundation`, `security`, `windows-packaging-smoke`,
`enumeration-windows`, `filesystem-watcher-windows`, and
`scan-execution-windows` (plus `flp-parser-portable`). Exact PR number, head
SHA, and live CI state are recorded in the PR and final handoff; pending checks
are not presented as passing evidence.

> **Reconciliation annotation - `[UPDATED HANDOFF]`:** PR #515 merged as
> `b0fff3d6e96d09142db4ee7dc69222f00a97de43` with PR head
> `f48a618a6c4b2c8987574e328be7595eee978610` (same tree); GitHub reports its
> required checks passed. The 969-file privacy count above is stale against
> current main; see the measurement-table annotation. Exact current CI state for
> merged PR #515 is no longer pending.
