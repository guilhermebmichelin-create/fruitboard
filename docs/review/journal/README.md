# Timestamped journal and revision behavior — review note

Status: **Implemented v1 journal (merged) and Phase 5 notes slice 1 journal
deletion/history (current PR, awaiting delegated review and owner merge; storage
migration is CRITICAL)**

## What shipped

One timestamped journal per project file, edited from the Board, with full
revision history:

- Migration `015_journal.sql` adds the STRICT `journal_entry` and
  `journal_entry_revision` tables: each entry row holds an editable journal
  timestamp (`occurred_at_ms`, the date the entry is about), a plain-text
  `body` (at most 20,000 characters, never blank), a derived `plain_text`
  copy, `document_version` fixed to 1, an immutable `created_at_ms`, and an
  `updated_at_ms` that advances on every content revision. Each revision row
  preserves one version (revision 1 is the creation) ordered by revision
  number. Document v1 is plain text only, so the v1 sanitization rule is
  bounded text without NUL; nothing is rendered as markup.
- Keying reuses the shipped `project_board_state` identity
  (`project_file_id`) because the Phase 4 logical `project` entity does not
  exist yet. All locations of the same file share one journal, rescans
  publish the same file row and never write the journal tables, and deleting
  the file row cascades its entries and their revisions.
- Storage API (`crates/storage-sqlite/src/journal.rs`):
  `create_journal_entry` inserts the entry with revision 1 in one
  transaction; `list_journal_entries` orders by journal timestamp with an
  exact total and a 500-row v1 read bound; `update_journal_entry` appends
  the next revision (identical saves are a no-op); `journal_history`
  returns the entry with every revision oldest-first. Unknown files and
  entries are `NotFound`; oversize, NUL, blank, or negative-stamp writes
  are `Conflict`.
- Desktop commands on the existing Board surface: `get_journal`,
  `create_journal_entry`, `update_journal_entry`, and
  `get_journal_history` (schema version 1, `deny_unknown_fields`, fixed
  diagnostics — unknown file is `not_found`/`unknown_board_project`,
  unknown entry is `not_found`/`unknown_journal_entry`, oversize or
  malformed input is `invalid_request`), permitted through `board.toml`
  and the `main` capability.
- Client: each Board card has a keyboard-operable "Journal" toggle button
  (`aria-expanded`/`aria-controls`) opening an inline panel with the entry
  list, an add form (date plus body), per-entry editing, and on-demand
  revision history. States covered: loading, load error with retry, empty
  journal, add/edit validation errors, save error (draft retained), and the
  bounded-list total. No new navigation was added.

`DATA_MODEL.md` documents the shipped subset in "Implemented timestamped
journal" and in the `journal_entry` core-table entry.

## Phase 5 notes slice 1: two-stage deletion and history controls

This slice implements NQ-10 (option J3), NQ-11, and NQ-12 from
`docs/review/phase-5-notes-improvement-plan.md`:

- Migration `025_journal_history.sql` adds nullable `deleted_at_ms` to
  `journal_entry` plus the `journal_entry_project_deleted_occurred` index.
- Stage 1 deletion stamps `deleted_at_ms`; the entry and every revision stay
  in the active database and move out of the active list, active totals, and
  the merged Project Detail timeline into a separate journal history section.
  Restore clears only the tombstone, preserving the journal date, body,
  timestamps, and retained revisions; restore is available until purge with
  no timed undo. Edits to deleted entries are rejected with retryable
  `conflict`/`journal_entry_conflict`.
- Each entry history allows removing one older revision without renumbering
  the remaining revisions or changing the current snapshot; the latest/current
  revision cannot be removed individually. A deleted entry can be purged
  together with all remaining revisions (`purge_journal_entry`); active
  entries cannot be purged directly. Both history removals affect only the
  active database with **no UI undo**, while earlier schema backups are not
  erased and stay intact, so restoring a pre-deletion `.backup.db` can bring
  removed text back on restore.
- The exact plan prompts are used verbatim in English: move-to-history
  deletion, entry purge with all revisions, and a revision-number-only prompt
  with the same backup warning for one older revision. Deletion and each
  history removal use two-step inline confirmation; cancel is focused first,
  cancel returns focus to its trigger, success focuses the next available
  entry or the list heading, and a persistent live region announces
  success/failure while failed actions remain retryable.
- No journal action (create, edit, delete, restore, history removal, purge)
  emits an `activity_event`. Deleted entries disappear from the merged
  timeline and active totals and return at their journal date after restore.
- Desktop commands add `delete_journal_entry`, `restore_journal_entry`,
  `purge_journal_entry`, and `remove_journal_revision` on the Board surface:
  schema version 1, `deny_unknown_fields`, fixed `unknown_journal_entry` /
  `journal_entry_conflict` / `invalid_request` diagnostics, explicit
  permissions in `board.toml` and the `main` capability. `get_journal` now
  reports active entries/totals and a separately bounded deleted section; each
  section keeps the 500-row bound and exact totals. User text and IDs stay out
  of logs, diagnostics, and path-bearing payloads.
- `DATA_MODEL.md` records migration 025, the new storage/API semantics, and
  the plainly stated active-database deletion scope versus earlier backups.

## Migration numbering

Merged PR #471 ships migration 013 and merged PR #475 ships migration 014
on `main`. Open PR #472 still claims 013 on its branch; it was not
renumbered by this PR. This branch therefore uses file number **015** —
verified still the next free number after the rebase (`main` ships
`001`–`014`; open claims are 013, 015, and 016 twice by #481/#482).
The migration ledger runner is positional, so on this branch the journal
migration lands as ledger version 15 (15 entries total), matching its file
number — no resequencing is needed for this entry. Do not renumber other
PRs' migrations to make room for this one. Reviewers must confirm the final
number at merge time.

Phase 5 notes slice 1 (this PR) uses file number **025**: live `main` shipped
`001`–`024` and live open PRs held no migration claim when the slice was
prepared (checked with `gh` on 2026-12-17; PR #563 was merged at `be2b6bab`
and `main` is `8bdfbd12`). The sibling project-note revisions slice reserves
**026**; if that slice lands first, this branch rebases onto `main` before
merge. The ledger runner is positional, so 025 lands as ledger version 25,
matching its file number.

## Evidence

Local runs on this Windows shell (PowerShell, `pnpm.cmd` launchers).
`cargo` came from `~/.cargo/bin` (pinned toolchain 1.98.1 per
`rust-toolchain.toml`); `pnpm` 11.25.0 came from the Roaming npm bin.
Builds ran sequentially in this worktree's own `target/` directory, which
was used in place under this task's ownership — never cloned or shared
with a concurrent Cargo process. `pnpm install` needed
`--config.engine-strict=false --config.package-manager-strict=false`
because this shell provides Node 26.4.0 while the repo pins Node 24.20.0;
that waiver applied to the local install invocation only and no committed
config was changed.

- `cargo test -p fruitboard-storage --locked` — 127 passed, 0 failed,
  including 5 new journal tests (create/list/ordering,
  occurred/created separation, revision history and the no-op identical
  save, bounds/NUL/blank/unknown-file rejection, cascade, rescan/restart
  survival, and the v12-to-latest upgrade preserving Board rows).
- `cargo test -p fruitboard-desktop --locked` — 58 passed, 0 failed,
  including 2 new journal command tests (entry/edit/history round-trip
  and the fixed diagnostics).
- `cargo test -p fruitboard-desktop --features scan-console --locked journal` —
  2 passed (journal filter); the scan-console feature combination compiles
  and passes with the new commands registered.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — passed.
- `cargo clippy -p fruitboard-desktop --features scan-console --all-targets --locked -- -D warnings` — passed.
- `cargo fmt --all --check` and `pnpm format:check` — passed.
- `pnpm --filter @fruitboard/client typecheck`, `lint`, `test`, `build` —
  passed (533 client tests across 41 files, including 4 new journal
  tests and an axe run over the open journal panel with history; the
  production web build is green).
- `pnpm --recursive --if-present lint`, `typecheck`, and `test` — passed.
- `pnpm lint:docs` — passed (one MD018 fixed: a wrapped line starting
  with `#472`).
- `pnpm privacy:check` — passed (842 files).
- `pnpm lint:scripts` — passed (52 script/test files).
- `node --test tests/*.test.mjs` — 225 passed, 1 skipped (platform), 0
  failed, including the updated desktop-boundary expectations.

Not run: `pnpm check` end to end. Its toolchain verifier requires the
pinned Node 24.20.0; this shell provides Node 26.4.0, so the client lanes
above were run individually with the engine check waived locally for the
install only (no committed config change). CI on the PR head remains the
authoritative `pnpm check` evidence. No installed-app evidence was
captured for this slice; the panel is covered by component, keyboard
(`user-event`), and axe tests through the fake and native adapters.

Rebase note: the branch was first cut from `main` at `43f3bce`, rebased
onto `82a8883` (PR #469, per-card move-anywhere and progress editing) with
one content conflict in `BoardPage.tsx`, then rebased onto `ff1e552` (the
merged workflow-stage configuration PR #471) with conflicts in ten files —
every hunk kept both sides' intent (new stage commands/diagnostics
alongside the journal additions), and two committed conflict markers
missed during resolution were caught by the storage compile and removed
before re-verification. After pushing, CI's `client` job failed on the
merge with then-current `main`: merged PR #479 had added an inline
seven-method test adapter (`getBoard` through `deleteStage`) that predates
the journal methods, so the merged tree no longer typechecked. The fix
rebases onto `13def76` (merged PR #479) and adds the four journal methods
to that inline stub in its own rejecting style; the failure was real, not
a flake. The branch then rebased onto `b202f51` (merged docs-only PR #478,
conflict-free) and onto `1c867c6` (merged PR #475, persistent project
note), the latter with conflicts in twelve files — every hunk kept both
sides' intent (note and journal commands, adapters, panels, and tests side
by side; the journal migration stays file-numbered 015 and now lands as
ledger version 15). All suites above were re-run on the final head.

Storage preflight note: capacity passed (about 36.3 GiB free at check,
about 35.3 GiB projected after a 1 GiB estimate, above the 30 GiB
reserve). The read-only preflight reported the worktree `target/` cache
as unsafe/uncertain because it contains pre-existing Cargo-internal
hardlink aliases, so the cache was not certified isolated; it was reused
sequentially in place under this task's ownership instead of being
cloned or shared concurrently. Retained generated output is git-ignored:
the worktree `target/` cache (about 6.4 GiB logical) and the pnpm
`node_modules` (about 0.1 GiB plus the shared pnpm store); check logs
live outside the repo under the local temp directory.

### Phase 5 notes slice 1 evidence (2026-12-17)

Local runs on this Windows shell with Node 26.4.0, pnpm 11.25.0 (engine
waiver on local install only; no committed config changed), and pinned Rust
1.98.1 from `~/.cargo/bin`. Cargo ran sequentially with `CARGO_TARGET_DIR`
set to the reusable validation cache's `current-validation` directory (its
absolute path is recorded in the task handoff), owned exclusively by this task
for this run; no other Cargo process was active and no cache was
hardlink-cloned. Read-only preflight measured 36.78 GiB free on `C:\`, 1.00
GiB estimated output, 35.78 GiB projected remaining (above the 30 GiB
reserve); its cache hardlink inspection reported unsafe/uncertain because the
pre-existing cache contains Cargo-internal hardlink aliases, matching the
previously documented condition, so the cache was reused sequentially in
place rather than certified isolated. A retained-evidence directory named
`journal-entry-deletion-20261217` under the machine's local `fruitboard-evidence`
folder was created outside the cache; no generated build products were
committed.

- `cargo test -p fruitboard-storage --locked` — 180 passed, 0 failed,
  including 12 journal tests. New coverage: v24-to-v25 upgrade preserving
  journal rows/revisions and enabling the two-stage flow; every supported
  prior schema loop; migration 025 failure rollback and pre-migration backup
  recovery; backup created before history removals stays byte-identical and
  `recover_to` brings removed text back; deleted entries absent from active
  totals and separate deleted totals; restore preserving journal date,
  timestamps, and retained revisions; individual older-revision removal
  without renumbering or changing the current snapshot; latest/current
  revision rejection; active-entry purge rejection; purge cascade; 500-row
  bounds on active and deleted sections separately; rescan/restart survival
  and project-file cascade for tombstones; invalid/missing targets; no
  `activity_event` rows for any journal action.
- `cargo test -p fruitboard-desktop --locked` — 80 passed, 0 failed,
  including 4 journal tests: delete/restore/older-revision removal/purge
  round-trip and response schemas; unknown-field rejection for each new
  request; bad schema version, blank/NUL IDs, missing bodies, unknown IDs;
  fixed `unknown_journal_entry` / `journal_entry_conflict` /
  `invalid_request` diagnostics; and verification that logs and error
  envelopes do not contain user journal text or path-bearing payloads.
- `pnpm lint` — passed: markdownlint, script syntax (55 files), ESLint with
  warnings denied, and workspace Clippy `--all-targets --locked -- -D
  warnings`.
- `pnpm typecheck` — passed across the workspace.
- `pnpm --filter @fruitboard/client test` — 739 passed, 0 failed across 54
  files. New coverage includes exact delete/purge/revision prompts, focus
  cancel first, cancel returning focus to its trigger, success focus on the
  next available entry or the list heading, persistent polite live-region
  success/failure announcements, retryable failures for delete/restore/purge/
  revision removal, restored journal date and retained revisions, deleted
  entries removed from Project Detail's merged timeline and returned at their
  journal date after restore with no activity events, native adapter command
  schemas and malformed-payload rejection, and axe checks across journal
  loading, empty, error, saved, confirmation, and deleted/history states.
- `pnpm --filter @fruitboard/client build` — passed (production Vite bundle;
  existing chunk-size and tolerated BigInt-target notes only; no dependency
  changes).
- `node --test "tests/*.test.mjs"` — 232 tests, 231 passed, 1 skipped
  (platform-only Linux FIFO), 0 failed, including `tests/desktop-boundary.test.mjs`
  coverage for all four new journal commands, permissions, capability entries,
  native registration, and client command constants.
- `cargo fmt --all -- --check`, `pnpm format:check`, `pnpm lint:docs`, and
  `pnpm privacy:check` (1090 files) — passed.

Not run: full end-to-end `pnpm check` / installed WebView2 NVDA
qualification. Local Node is 26.4.0 while the repository pins 24.20.0, so the
individual lanes above were run and CI on the PR head remains the authoritative
`pnpm check` evidence. Migration 025 was re-verified with `gh` against live
`main` (`8bdfbd12`) and open PRs (no open migration claim); the sibling slice 2
migration 026 had not landed, so no rebase onto `main` was needed. Cleanup
handoff: the validation cache remains the reusable machine cache (not pruned);
the client `node_modules` and build `dist/` are ignored local outputs; no
retained evidence binaries were needed.

## Known limitations and deferred work

- Keyed by `project_file_id`, not the future logical `project_id`; rekey
  when Phase 4 lands. Deleting the underlying file row deletes the
  journal (including deleted-history entries and their revisions).
- Plain-text v1 only: no titled sections, no rich document format, no FTS
  search over `plain_text` yet, and no base-revision conflict detection
  (there is no second writer until sync/PWA exists).
- Device-local only; sync classification and cross-device tombstone retention
  arrive with Phase 12. Local history removals (individual older revision or
  purge of a deleted entry) remove text from the active database only with no
  UI undo and make no promise about other devices or earlier schema backups;
  earlier backups stay intact and can bring removed text back on restore.
- The v1 list/history reads are bounded (500 rows per active/deleted section
  and 500 revisions) with exact totals; cursor pagination is future work.
- Tasks/checklists (item 7), the semantic-activity timeline (item 8), and
  backup/recovery (item 9) are untouched, as are parser, scan, Library,
  and open-in-FL actions.
