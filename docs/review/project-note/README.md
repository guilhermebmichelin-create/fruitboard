# Persistent structured project note — review note

Status: **Implemented slice; awaiting owner review (ROADMAP Phase 5 item 5)**

## What shipped

One persistent structured note per project file, edited from the Board:

- Migration `014_project_note.sql` adds the STRICT `project_note` table:
  `project_file_id` primary key (foreign key to `project_file`, cascade on
  file deletion), `title` (heading, at most 200 characters), `body` (at most
  20,000 characters), derived `plain_text`, `document_version` fixed to 1,
  and `updated_at_ms`. Document v1 is plain text only, so the v1
  sanitization rule is bounded text without NUL; nothing is rendered as
  HTML or markup.
- Keying reuses the shipped `project_board_state` identity
  (`project_file_id`) because the Phase 4 logical `project` entity does not
  exist yet. All locations of the same file share one note, rescans publish
  the same file row and never write the note table, and deleting the file
  row cascades the note away.
- Storage API (`crates/storage-sqlite/src/board.rs`):
  `get_project_note` returns the empty note (`updated_at_ms` null) for a
  known file with no note and `NotFound` for an unknown file;
  `set_project_note` replaces the row in one transaction, and saving a
  blank heading and body clears it.
- Desktop commands on the existing Board surface: `get_project_note` and
  `set_project_note` (schema version 1, `deny_unknown_fields`, fixed
  diagnostics — unknown file is `not_found`/`unknown_board_project`,
  oversize or malformed input is `invalid_request`), permitted through
  `board.toml` and the `main` capability.
- Client: each Board card has a keyboard-operable “Project note” toggle
  button (`aria-expanded`/`aria-controls`) opening an inline editor with a
  heading field, body textarea, and save button. States covered: loading,
  load error with retry, saved, cleared, save error (draft retained), and
  “Last saved” UTC date. No new navigation was added.

`DATA_MODEL.md` documents the shipped subset in “Implemented persistent
project note” and in the `project_note` core-table entry.

## Migration numbering

PRs #471 and #472 both claimed migration 013 on their branches, so this
branch used file number **014** from the start and never touched 013 or
those branches. PR #471 has since landed first (013
`board_stage_configuration`), and this branch was rebased onto it: the note
migration is now ledger version 14 (14 entries total), after 013, with no
SQL change. If PR #472 lands later with its own 013 renumbered, this
branch may need one more rebase, but 014 stays after 013 either way.

## Evidence

Local runs on this Windows shell (2026-12-14). Rust used the primary
development cache (the main checkout’s `target/` directory), owned by this
task sequentially for the build window (no other Cargo process was running
before each heavyweight run; the cache was used in place, never cloned).
The counts below are from the original head; after rebasing onto the
then-current `main` (bounded Board reads, move-anywhere/progress editing,
and drag-and-drop), the affected Board lanes were re-run green: storage
`board::` 11 passed, desktop `board` 3 passed, client Board suites 31
passed, plus client typecheck/lint and Prettier. CI on the rebased head
remains the authoritative full-suite evidence.

- `cargo test -p fruitboard-storage --locked board::` — 8 passed,
  including note round-trip across reopen and rescan, clear-on-blank,
  bounds/NUL/unknown-file rejection, cascade, and the v12-to-latest
  upgrade preserving Board rows.
- `cargo test -p fruitboard-storage --locked` — 114 passed.
- `cargo test -p fruitboard-desktop --locked` — 54 passed, including the
  note get/set/clear command round-trip with fixed diagnostics.
- `cargo test -p fruitboard-desktop --features scan-console --locked board`
  and the matching Clippy lane — passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings` — passed.
- `cargo fmt --all --check` and `pnpm format:check` — passed.
- `pnpm --filter @fruitboard/client typecheck`, `lint`, `test`, `build` —
  passed (495 client tests, 40 files; production build green).
- `pnpm --recursive --if-present lint` and `typecheck` — passed.
- `pnpm lint:docs`, `pnpm privacy:check`, `pnpm lint:scripts` — passed.
- `node --test tests/*.test.mjs` — 225 passed, 1 skipped (platform), 0 failed.

Not run: `pnpm check` end to end. Its toolchain verifier requires the
pinned Node 24.20.0; this shell provides Node 26.4.0, so the client lanes
above were run individually with the engine check waived locally for the
install only (no committed config change). CI on the PR head remains the
authoritative `pnpm check` evidence. No installed-app or screenshot
evidence was captured for this slice; the editor is covered by component,
keyboard (`user-event`), and axe tests through the fake and native
adapters.

Storage preflight note: capacity passed (42.79 GiB free at start, 39.79 GiB
projected after a 3 GiB estimate, above the 30 GiB reserve; about 40.4 GiB
free at handoff). The read-only preflight reported the primary cache as
unsafe/uncertain because it contains pre-existing Cargo-internal hardlink
aliases, so the cache was not certified isolated; it was reused
sequentially in place under this task’s ownership instead of being cloned
or shared concurrently.

## Known limitations and deferred work

- Keyed by `project_file_id`, not the future logical `project_id`; rekey
  when Phase 4 lands. Deleting the underlying file row deletes the note.
- Plain-text v1 only: no titled sections beyond the single heading, no
  rich document format, no revision history or conflict detection, and no
  FTS search over `plain_text` yet.
- Device-local only; sync classification arrives with Phase 11.
- Closing the editor discards unsaved edits; reopening reloads the saved
  note. The saved stamp is shown as a UTC calendar date.
- Journal (item 6), tasks/checklists (item 7), and timeline (item 8) are
  untouched, as are parser, scan, Library, and open-in-FL actions.
