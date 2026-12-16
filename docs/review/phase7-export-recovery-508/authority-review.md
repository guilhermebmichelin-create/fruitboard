# Phase 7 unavailable-file recovery — native authority review (issue #508)

Date: 2026-12-16. Companion to the
[design](README.md). Entry gate: accepted media threat model (SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`),
amendments A1 (authorized recovery only, no extra path authority), A3
(historical association preserved, explicit re-confirmation for
different-identity replacements, residual in-place/buffered risk), and
A8 (ephemeral playback, revocation lifecycle, scope-appropriate
evidence).

## Boundary reviewed

- Storage: `crates/storage-sqlite/src/exports.rs` (presence writers,
  fence, unavailable-outcome stamp), `associations.rs` (summary
  `presenceSinceAtMs`), migration `024_export_presence_since.sql`
  registered last in `migrations.rs`.
- Desktop host: `apps/desktop/src-tauri/src/foundation/media_exports.rs`
  (`enumerate_exports` service: fence capture, outcome routing),
  `logging.rs` (`SafeDiagnostic` regression extension). No capability,
  CSP, permission, or protocol change: the existing
  `allow-enumerate-exports` permission and command envelope are reused.
- Client: `apps/client/src/exports/contracts.ts` (strict
  `EnumerateExportsResult` parser, summary field), `native.ts`
  (`enumerate_exports` adapter method, opaque root ID only), `fake.ts`
  (scripted transitions), `ExportAssociationsPanel.tsx` (presence meta,
  recovery notes, Check again). The `<audio>` element, Play/Stop
  controls, and playback session code are untouched; player work remains
  with the parallel player slice.

## Authority decisions

- **Recovery trigger (A1).** "Check again" calls the existing
  `enumerate_exports` command with the panel's opaque `rootId` only.
  Native resolves the root row, requires enabled + `local_ntfs` mode
  before traversal and again inside the storage transaction, and
  traverses with the existing handle-bound `AUDIO_EXPORT` policy
  (reparse/offline/recall/Drive-virtual fail closed). No search, no
  path picker, no renderer-supplied locator exists anywhere in the
  slice.
- **Stale fence (T-10).** The service captures root
  generation/configuration revision (`scan_root_execution`) before
  traversal. `apply_export_enumeration_fenced` and
  `apply_export_unavailable_outcome` revalidate enabled/mode/generation/
  revision inside their transactions; mismatch is `Conflict` with zero
  writes. This closes the disable-then-reenable-during-traversal race
  the enumeration slice inherited.
- **Presence writers (T-10).** Exactly two storage writers exist.
  Completed authoritative enumeration: observed -> `present` (in-place
  restore, same IDs), changed fingerprint -> retire + replacement lineage
  (unchanged #505 behavior), unseen `present`/`offline`/
  `permission_denied` -> `missing`. Root-level `Denied` ->
  `permission_denied` and `RootUnavailable` -> `offline` stamps affect
  only previously-present rows (plus reason updates between the two
  unavailable states); `missing`, retired, and detached rows are
  untouched, and absence is never claimed by these outcomes. Every other
  outcome (partial, cancelled, resource-limit, sink-failed, invalid,
  unsupported-filesystem) writes nothing. `presence_since_at_ms` stamps
  only on real transitions (migration 024, backfilled from
  `updated_at_ms`).
- **Never lose intent.** No writer deletes or rewrites `exported_audio`,
  `export_association`, or decision rows. The sole association `DELETE`
  remains the pre-existing explicit, fingerprint-gated
  `remove_export_association`. Root removal still detaches locations.
  A confirmed association whose file reappears unchanged returns to
  `confirmed_current` by itself; a different-identity replacement still
  requires the existing explicit `reconfirm_replaced_export` before
  replay (A3/OQ-9), with historical rows visible. `file_location`
  presence is intentionally not extended: project files keep their
  two-state model with root-level availability, per the "like
  `file_location`" pattern; the four-state export model lives only on
  `export_location`.
- **Restart (A8).** Presence, decisions, and `presence_since_at_ms` are
  durable SQLite state and survive restart (covered by reopen/backup
  tests). Playback sessions/tokens remain in-memory native state only;
  a restart starts with no session and nothing mints or attaches media
  before an explicit Play. The panel's existing no-autoplay/no-mint
  tests remain green.
- **Privacy (T-07/B6).** New/changed operations emit only existing fixed
  diagnostic codes and count-only response fields. No path, filename,
  locator, token, fingerprint-as-capability, raw OS error, or media
  metadata enters logs, diagnostics, error copy, or the new client
  contract. Display filenames remain approved bounded `<bdi>` text.
  Locator/token-bearing native types gained no `Debug`/`Serialize`;
  the new fence/summary types carry no path or token data. The
  `SafeDiagnostic` audio-path regression list grew (backslash segments
  with spaces, mixed-case extensions, UNC, drive-relative, and
  query-bearing forms) as defense in depth.
- **Freshness residual risk (A3/T-05/T-12).** Unchanged from the
  protocol slice and documented in the design: bounded checks cannot
  detect every same-identity in-place edit between checkpoints (Windows
  modification-time delay included), and already-buffered decoder audio
  may finish its buffered range after a detected change stops the
  session at the next checkpoint. Detected identity/fingerprint changes
  still revoke playback and require fresh authorization plus explicit
  re-confirmation; this slice does not weaken any of those gates and was
  not given a long-lived deny-write handle anywhere (enumeration is
  metadata-only; playback authority is the protocol slice's read-sharing
  opener).

## Evidence (local, this worktree at the PR head)

All Rust builds ran sequentially against the warm primary development
cache (the primary checkout's `target/` directory, owner: this #508
session; no concurrent Cargo process observed at build starts; cache
reused in place, never hardlink-cloned). The read-only storage preflight could
not certify that cache isolated (Cargo-internal hardlinks in the
primary target) and free space on C: fluctuated ~30.3–35.2 GiB while a
parallel thread also built; each batch below was run only when free
space was above the 30 GiB reserve, and raw logs are retained outside
the repository under the session evidence directory
(`fruitboard-508-evidence` in the machine temp root), not committed.

- `cargo fmt --all --check` — clean.
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings`
  — clean.
- `cargo test -p fruitboard-storage --locked` — **172 passed**, including
  new `unavailable_outcomes_stamp_reason_without_marking_missing_and_restore`,
  `stale_fence_and_disabled_root_write_nothing`,
  `migration_024_rolls_back_on_failure_and_backup_recovery_preserves_presence`
  (v23 fixture, failing-SQL rollback leaves version/ledger 23 and no new
  column, real upgrade backfills and creates the pre-migration backup,
  `recover_to` preserves the missing row), and associations'
  `unavailable_presence_surfaces_in_summary_without_touching_decisions`.
  Sentinel audio bytes and source hashes are asserted unchanged by the
  pre-existing enumeration/host tests, which remain green.
- `cargo clippy -p fruitboard-desktop --features media-enumeration,media-playback --all-targets --locked -- -D warnings`
  — clean.
- `cargo test -p fruitboard-desktop --features media-enumeration,media-playback --locked`
  — **83 passed**, including the updated moved-root host flow
  (`root_unavailable` now stamps offline, then a restored root recovers
  to present with `restored=1`) and the extended `SafeDiagnostic`
  relative-audio-path regressions.
- `cargo test -p fruitboard-reconciliation --locked` — **17 passed**.
- `cargo test -p fruitboard-scan-execution --locked` — **68 passed**,
  1 ignored (pre-existing).
- `cargo test -p fruitboard-desktop --features scan-console --locked`
  — **154 passed** (CI windows-foundation lane surface).
- Client: `typecheck` clean; `lint` clean (0 warnings);
  `vitest run` — **697 passed / 53 files**, including 7 new panel
  recovery tests (missing→recovered with focus to the surviving remove
  control, still-offline focus return to Check again,
  access-denied copy, unavailable-replacement recovery re-enabling
  explicit re-confirmation without confirming or playing, offline
  suggestion recovery without auto-confirm, failed-check fixed copy,
  and the page-2 regression from Dots audit 7758400274: preserve-refresh
  now re-fetches every previously loaded page, so a Load-more card that
  enumeration restored announces recovery and stays in the list instead
  of announcing its stale pre-check presence) and the new
  native-adapter enumerate contract test; production
  `build` succeeds. No player code was changed; the existing
  exactly-one-`<audio>` and no-mint-before-click style tests stay green.
- `node --test tests/desktop-boundary.test.mjs` — **11 passed** (no
  capability/CSP/permission change was needed).
- `pnpm lint:docs` — clean. `pnpm privacy:check` — passed;
  no personal audio/FLP committed.

Not run locally: full `pnpm check` (the pinned-toolchain Windows gate
runs in CI, including the packaging smoke) and installed-app
unavailable/playback qualification. Per A8 this slice adds no protocol
or player surface — it reuses both — so scope-appropriate evidence is
the host/storage/client suites above plus CI on the PR head; installed
end-to-end unavailable/malformed checks remain Phase 7 exit work.

## Known limitations and deferrals

- A **denied at the host level** is covered at the storage layer
  (permission-denied stamp transitions) and by the client contract
  test; the desktop host test exercises `root_unavailable` (moved root)
  end-to-end because reliably revoking ACLs in a shared test host is
  flaky. The service maps both outcomes through the same fenced storage
  boundary.
- Export enumeration remains single-flight and non-cancellable
  (`NeverCancelled`), as in the enumeration slice; the generation fence
  bounds staleness but does not add progress/cancellation. Aligning
  export enumeration with the durable scan-run lifecycle is future
  work, not this slice.
- Renames are not detected for exports (same identity, new locator is a
  create + old-missing), matching the enumeration slice; recovery
  never guesses a new location.
- `presenceSinceAtMs` is surfaced on association summaries only; the
  manual-picker candidate list continues to show labels without
  timestamps.
