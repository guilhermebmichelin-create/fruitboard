# Board freshness and bounded read

Status: implemented on the Board v1 read model from PR #465. No migration is
added by this slice.

## Problem

`get_board` returned every tracked file location in one payload. Stage and
progress totals were then derived in the renderer from that unbounded list. A
large library could therefore create an unbounded IPC response, and the client
had no way to tell whether the displayed cards were generated before the latest
completed scan.

## Bounded read contract

- `BOARD_CARDS_PER_COLUMN_LIMIT` is **100**. A single native Board read returns
  at most 100 cards per effective workflow lane.
- The SQL read assigns a `ROW_NUMBER()` inside each effective lane and keeps
  only ranks up to the limit. Unknown stages and missing manual cells use the
  `ws_idea` lane, matching the visible fallback in Board v1.
- Exact per-lane totals come from a separate bounded aggregate (`GROUP BY`
  effective lane). The response reports them for every seeded stage, including
  zero-card lanes.
- `totalProjects` is the sum of those totals; `truncated` is true when any lane
  exceeds the card ceiling.
- `set_board_stage` and `set_board_progress` reply from a single-card lookup
  instead of reading the bounded page, so an affected card beyond the first 100
  in its lane still returns correctly.
- The renderer shows the true lane total, a `shown/total` count when a lane is
  bounded, and a "Showing first N of M" note. Filters only search the cards
  included in the bounded snapshot; the footer says so when filtering a
  truncated board.

The Board v1 behavior and visual language are otherwise unchanged: five
sequencer lanes, the same card content and actions, and no new navigation.

## Freshness contract

Each `get_board` success carries:

| Field                                | Meaning                                                        |
| ------------------------------------ | -------------------------------------------------------------- |
| `freshness.generatedAt`              | UTC instant at which the native snapshot was read              |
| `freshness.lastSuccessfulScanAt`     | Newest `scan_root.last_successful_at_ms` across roots, or null |
| `freshness.lastSuccessfulGeneration` | Generation of the newest successful root; ties use root ID     |
| `freshness.scannedRoots`             | Roots with at least one completed publication                  |
| `freshness.totalRoots`               | All configured roots                                           |
| `freshness.cardLimit`                | The per-lane card ceiling used for this response               |

The marker describes committed database freshness. It does not prove that the
filesystem still matches the projection.

The Board renders a small freshness line. It marks itself stale when
`generatedAt` precedes `lastSuccessfulScanAt` (or when a refresh after a newer
scan fails) and offers a retry. The Board adapter optionally subscribes to the
existing `scan-status-changed` event; a `completed` transition refreshes the
bounded snapshot and shows a visible updating state while the read is in
flight. Adapters without a stream keep their current data and marker.

## Tests

- Storage: bounded lane size, exact totals, `truncated`, single-card lookup
  beyond the page, and freshness aggregation with no roots, multiple roots and
  a synthetic newer root marker.
- Desktop: `get_board` serializes stages, bounded cards, per-stage counts,
  totals and the freshness marker from a fixed fake clock; mutation replies use
  the single-card lookup.
- Client: freshness parsing and stale comparison, UTC label formatting,
  bounded-column rendering, stale-state rendering, completed-scan subscription
  refresh, and the existing Board behavior/accessibility checks.

## Known limits

- There is no offset/cursor for the cards hidden beyond 100 in a lane yet.
  A later Board slice can add per-lane pagination without changing this
  ceiling.
- Freshness is "latest completed scan across roots". A per-root breakdown and
  filesystem revalidation remain future work.
- Filtering a truncated board searches only the listed cards; the UI states
  this instead of implying a complete search.
