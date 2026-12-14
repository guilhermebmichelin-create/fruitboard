# Board drag-and-drop between stages

Status: **Pointer drag-and-drop remainder of Phase 5 item 2, ready for review.**

## Scope

- Drag a project card with pointer/mouse from one workflow-stage lane to
  another on the Board page.
- The target lane shows a clear drop indicator (accent outline plus
  `Release to move here`) while dragging.
- Dropping persists the stage change through the existing `set_board_stage`
  desktop command and refreshes the board snapshot from the single-card
  mutation reply.
- The existing keyboard move path (Advance button) is unchanged; no keyboard
  affordance was removed or duplicated. The per-card move-anywhere select
  from the companion branch remains the keyboard-first path and is untouched.
- No storage migration, no schema change, no new navigation, no emojis.
  Stage colors, lane order, icons, and routes are unchanged.

## Bounded-read compatibility

This change builds on the bounded Board snapshot from #473 (100 cards per
lane with exact counts, freshness line, and single-card mutation replies).
The drop persistence merges the single-card `set_board_stage` reply and
adjusts the exact per-lane counts through the shared `moveProject` path, so
a move stays correct even when the moved card sits beyond the visible lane
page. The client never assumes the moved card's page index.

## Files

- `apps/client/src/board/BoardPage.tsx` — draggable cards, droppable lanes,
  drop-target indicator, generalized stage persistence (`moveProject`)
  that merges the single-card reply and adjusts exact lane counts;
  unchanged keyboard Advance action.
- `apps/client/src/board/BoardPage.test.tsx` — drag-to-lane and
  same-lane-no-op tests.
- `apps/client/src/styles.css` — drop-target outline/hint and
  dragging opacity, including a forced-colors rule.
- `crates/storage-sqlite/src/board.rs` — `board_single_card_lookup`
  regression test for the single-card mutation-reply path.
- `apps/desktop/src-tauri/src/foundation/board.rs` — no change needed:
  the single-card mutation reply it relies on landed with #473.

## Evidence

- `pnpm --filter @fruitboard/client typecheck` — pass.
- `pnpm --filter @fruitboard/client lint` — pass.
- `pnpm --filter @fruitboard/client test` — 40 files, 497 tests pass
  (bounded-read suite plus the two drag-and-drop tests).
- `cargo fmt --all --check` — pass.
- `cargo test -p fruitboard-storage --locked board` — 7 pass, including the
  new single-card lookup test.
- `cargo test -p fruitboard-desktop --locked foundation::board` — 2 pass.
- `cargo clippy -p fruitboard-storage --all-targets --locked -- -D warnings`
  — clean.
- `pnpm lint:docs` — pass.
- `pnpm privacy:check` — pass (831 files).
- `node --test tests/*.test.mjs` — 225 pass, 1 skipped.

## Known limitations

- Pointer/mouse HTML5 drag-and-drop only; touch drag is deferred and the
  Advance button remains the path on narrow stacked layouts.
- Full 100-per-lane truncation with exact counts and freshness comes from
  #473; this change builds on it (single-card replies merged with exact
  count adjustment) and does not duplicate it.
- Progress editing and move-anywhere select belong to the companion
  keyboard-first branch and are intentionally not duplicated here.
