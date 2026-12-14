# Board design proposal

**For review · [source at 43f3bce](https://github.com/guilhermebmichelin-create/fruitboard/commit/43f3bce257a906275f8efe520366a2e2423e69cc) · design only**

A producer returning to a session should be able to find a file by name,
see where it stands and tell whether a newer scan could change the answer.
Give the filename the strongest contrast, give every stage the same measuring
scale and put the limits of the search beside the search itself.

This review uses the [Board components](../../../apps/client/src/board/BoardPage.tsx),
[styles](../../../apps/client/src/styles.css), [shared tokens](../../../packages/ui/src/tokens.css)
and [desktop shell reference](../wireframe-app-shell/library-desktop.png).
The drawings below use invented data. Widths and contrast are calculated
from source. Live desktop verification remains part of implementation.

## One drawing language

Use the precision of a Teenage Engineering instrument in the shape of each
control. Its edge is a dimension line with a short end tick and a projected
corner, like the cut faces of the [Split Fruit mark](../../../apps/desktop/src-tauri/icons/app-icon.svg).
That single contour gives the control its rectangular face, the measured
alignment of a technical blueprint and 3D wireframe depth. Keep the space
behind text clear.

```text
 Find a project                             File status
 [ Name or folder…                       ]  [ All files        ]
 148 projects   ·   Filters search listed cards only   ·   100 per stage on load
 ├ Newer scan   Board 2026-12-14 14:08 UTC   Scan 2026-12-14 14:11 UTC  [Refresh board]

                    ├─────┐                     ├─────┐
                         ╱                           ╱
 ┌──────────────────────┐    ┌──────────────────────┐
 │ 01  Idea     100/132 │    │ 02  Sketch         0 │
 ├──────────────────────┤    ├──────────────────────┤
 │ ┌──────────────────┐ │    │                      │
 │ │ Glass take 7.flp │ │    │  No projects here    │
 │ │ 128 BPM  FL 3h12 │ │    │                      │
 │ │ Present          │ │    └──────────────────────┘
 │ │ ▰▰▰▰▱▱▱▱▱▱   43% │ │
 │ │ Advance to Sketch│ │
 │ └──────────────────┘ │
```

Detail of the first two stages. The block marks above stand for drawn meter
cells. The numerals give the **stage position**, then the **project count**.

- Draw a 1 px front edge, continue its top-right corner 4 px right and 4 px
  up, then return 12 px to the left. End the return with a 4 px vertical
  tick. Fit the detail inside the padding so adjacent controls cannot overlap.
  Use that same joint at the stage rule, card's meter end, field corner,
  button edge, freshness rule and state panel. Draw it once per element.
- Keep the shell's rectangular navigation tabs and current-route indication.
  Draw the Board symbol as three parallel open stage frames, search as a
  square inspection frame with a diagonal stem, and advance as a shaft
  meeting the next vertical tick. Replace the Board's stock search, folder
  and arrow artwork, including the disconnected state. Draw the folder as
  a stepped front edge with the same projected back edge.
- Use original 16 × 16 SVGs with 1.5-unit strokes, square ends,
  `currentColor` and visible text labels. Hide decorative paths from assistive
  technology. Keep controls native. Exclude emoji, icon fonts and rotary
  navigation.

## Fit the stages to the available width

At a 1,100 px window with a 16 px root, the sidebar and shell padding leave
812 px before scrollbars. Today five lanes share that width above the 66 rem
viewport breakpoint. Subtract four 12 px gutters, divide by five and subtract
54 px of nested padding and borders. **Only 99 px remain for the filename.**
The toolbar also assigns four tracks to two fields, giving search less space
than file status.

Make `.board-page` an inline-size container. Keep the shell's 72 rem cap
and use equal `minmax(0, 1fr)` tracks in `.board-columns`. Budget 11.75 rem
per lane with 0.5 rem gutters. At 1,100 px the new layout leaves about
229 px for each filename.

| Available Board width | Stages per row | Example at default size, before scrollbars |
| --- | --- | --- |
| At least 60.75 rem | 5 | 1280 px window, 992 px Board, 192 px lanes |
| 36.25 to below 60.75 rem | 3 then 2 | 1100 px window, 812 px Board, 265 px lanes |
| 24 to below 36.25 rem | 2 then 2 then 1 | 540 px window, 500 px Board, 246 px lanes |
| Below 24 rem | 1 | 390 px window, 358 px Board |

Keep rank order in the DOM and the last row aligned to the first. When
stages wrap, place a compact row of rectangular stage shortcuts above them
so reaching Mix never requires scrolling past 100 ideas. Wrap the shortcuts
too. Each button scrolls to and focuses its existing heading (`tabIndex=-1`).
Keep the hash route intact and every stage visible. Use one scroll area.

In the Board toolbar only, set search and status to 2fr and 1fr with a
12 px gap. Stack below 36.25 rem. Keep “Production board” as the accessible
section heading, visually hidden under the shell's visible “Board” title.
Move the results summary and **Clear filters** up from the footer, directly
under the fields. Keep the field labels visible even when values are present.

### Stage headers and counts

The owner confirmed that the app UI is English only. Use English for all
copy, labels, messages and built-in stage names. The stages in order are
Idea, Sketch, Arrangement, Mix and Finalized.

Replace each 2 px full-color surround, 13 px radius and round lamp with a
neutral 1 px frame and a colored 12 px projected return on its header rule.
Set a two-digit position from sorted rank order in muted mono, the English
stage name and the count at the trailing edge. Let long counts wrap onto a
second line intact when possible. The position and name still identify the
lane in grayscale.

| Situation | Visible example | Meaning |
| --- | --- | --- |
| All listed | `16` | Exact stage total |
| Some listed | `100/132` | 100 shown of 132 in Idea. Put this expansion in accessible text by the heading. |
| Filter active | `3 matches` | Count only matching listed cards. Show **Clear filters** once. |

Use the [bounded read](../board-freshness-bounded-read/README.md). Take totals
from `counts`, shown counts from the actual group and the limit from
`freshness.cardLimit`. A move can leave 99 cards listed out of 100 even when
`truncated` has become false. Compare each **unfiltered** group size with
its total to decide whether to show “Filters search listed cards only”.
Keep that warning through a filtered miss. Show the per-load limit only
when a total exceeds it.

## Make the card readable at a glance

The current card repeats the stage, uses 11 px metadata, inherits browser
margins on its `h4` and gives unset and zero identical empty meters. Use a
single vertical flow inside `BoardCard`. Reset the heading margin and let
content determine height.

| Row | Treatment | Why |
| --- | --- | --- |
| File | Keep the full filename in `bdi`, including extension. Wrap anywhere. For duplicate names show the distinguishing relative folder or root as muted text. | A version suffix or folder can be the only difference between takes. |
| Saved values | Align `128 BPM` and `FL 3h12` on one baseline. Wrap whole fields. Spell out “Time spent in FL Studio” for assistive technology. Use `—` for unavailable values. | Separates saved work time from playback duration and missing data from zero. |
| File status | Plain “Present” in muted ink. “Missing” in danger ink with a broken end tick. Drop the repeated “in Idea” line. | A missing file remains a readable, movable project. |
| Progress | Ten rectangular cells, 6 px high with 2 px gaps, then a right-aligned value. Outline empty cells and fill completed cells in primary ink. | The same value reads equally well in every stage. |
| Action | A full-width rectangular **Advance to {next stage}** button with a custom arrow. At the terminal stage relabel **Open project** as **Open Library**. | The link goes to `/library`. Keep the filename association on both actions. |

Keep [progressSegments](../../../apps/client/src/board/contracts.ts) rounding
and the exact accessible label. At 43% fill four cells and print **43%**.
At 0% draw ten open cells and print **0%**. For null, substitute a single
thin rule and **Not set**. Keep manual progress independent of stage changes.

### Move feedback

Keep the [pointer drag](../board-drag-drop/README.md) and keyboard Advance
button. Replace 55% source opacity with a dashed frame so the name stays
legible. Give a valid destination a 2 px mint outline. During drag reserve
one row below every header, sized to fit “Release to move here” at the
current text size. Show that status only in the destination, keeping counts
visible and cards stationary as the pointer crosses columns. Suppress the
cue over the source. Keep the full column a drop target.

During a save, show **Moving…** and disable repeat moves. On success follow
a keyboard move to the card's new action if focus has stayed with the move.
Use the existing [focus helper](../../../apps/client/src/app/useFocusAfterCommit.ts)
and fall back to the destination heading if the card disappears. On failure
keep the card in place, restore its action and announce the inline error.
Advance moves one stage forward. Arbitrary keyboard moves remain separate work.

## Put scan freshness beside the decision

Keep `BoardFreshnessLine` below the controls and on the empty Board. Lead
with the reason to act. Align UTC dates in mono and place **Refresh board**
at the trailing edge, wrapping below the message on narrow screens. A short
amber double tick and explicit wording distinguish attention states without
recoloring the entire line.

| First matching condition | Leading copy and detail | Action |
| --- | --- | --- |
| Refresh in flight | “Updating board…” Keep existing cards and filters visible. | Hide retry |
| Refresh failed | “Refresh failed. Showing board from {generated}.” | Refresh board |
| Latest successful scan later than generation | “Newer scan” followed by both labeled UTC timestamps as drawn above | Refresh board |
| No successful scan | “No completed scan yet” and Board time | None |
| Otherwise, including equal times | Board time and latest successful scan time | None |

Compare instants with `isBoardStale` before formatting. If two different
instants print the same minute in a stale row, show seconds and, if needed,
milliseconds for both. Append “2 of 3 folders scanned” for partial coverage,
including zero of a positive total. Never imply a live file check. Refresh
re-reads committed data. Keep one polite status for updates and failures,
quiet settled timestamps and preserve focus on automatic refresh. When a
focused manual retry disappears, move focus to the status group.

At 390 px let the times align vertically. Keep the action in reading order.

```text
 ├─ Newer scan
 │  Board   2026-12-14 14:08 UTC
 │  Scan    2026-12-14 14:11 UTC
 │  2 of 3 folders scanned
 └─ [ Refresh board ]
```

## Distinguish waiting, empty and unavailable

Use the same ruled frame and projected end tick as the populated Board.
Keep these messages left-aligned with the first field. Limit explanations
to 44 rem so the next action stays easy to find.

| State | Content and behavior |
| --- | --- |
| Initial read | “Loading your board” and one polite “Reading stages and projects…” with a static open frame. Mark the region busy. Avoid fabricated counts, moving shimmer and focusable placeholders. |
| Zero projects | “No projects on the board yet” and “Add and scan a folder. New projects start in Idea.” Lead with **Manage folders**, then **Open Library**. Retain freshness and retry. |
| One empty stage | Keep the header and zero. Use an 80 px minimum empty body with “No projects here” in place of today's 300 px minimum column. With filters say “No matches here”. If the unfiltered total is positive but none are listed, show `0/total` and “No cards listed here”. |
| No matches anywhere | Replace the five empty messages and shortcuts with one “No matching projects” beside **Clear filters**. On a partial list say “No matches in listed cards”. Preserve the query, scope warning and freshness. Return focus to search after clearing. |
| Initial read failed | “Board unavailable” with the existing safe alert and **Try again**. Keep previously loaded content for a refresh failure instead. |
| Desktop adapter absent | “The board is not connected” with **Open Library**. Internet connectivity alone does not determine local availability. |

## Type, spacing and color specifications

Use [shared semantic tokens](../../../packages/ui/README.md) and the graphite
palette in the current stylesheet. Preserve the focus and scaling conventions
from the [shell review](../issue-13/README.md).
Dimensions below assume 16 px per rem. Express text, spacing and minimum
sizes in rem and scope overrides to the Board.

- **Type.** Segoe UI Variable at 16/20 px for stages, 15/20 for filenames,
  14/20 for controls and messages. Use weight 500 for names and 400 elsewhere.
  Use Cascadia Mono at 13/18 for numbers and saved values with tabular digits.
  Keep labels in sentence case and avoid synthetic bold.
- **Spacing.** Use 4 px between related lines, 8 px lane and card padding,
  8 px between cards, 12 px toolbar padding and 16 px between sections.
  Use the small 3 px radius. Controls have a 40 px minimum height, 48 px
  for coarse pointers and narrow layouts. Allow labels to wrap and grow.
  Give card actions 8 px horizontal padding so the arrow never crowds the text.
- **Surfaces.** Use `--color-surface` for lanes, `--color-canvas` for cards
  and `--color-border` for decoration. Use `--color-border-strong` for control
  bounds and open meter cells. Use `--color-text` and `--color-text-muted`
  for primary and supporting text, `--color-warning` for stale and
  `--color-danger` for missing and errors.
- **Stage marks.** Move the local color map to semantic tokens. Keep Idea
  gold `#f2b705`, use mixer blue for Sketch, retain Arrangement orange `#ff4d00`
  and Mix green `#35d07f`. The owner approved **note violet** (`--color-note`,
  `#b7aaff`) for **Finalized**, replacing the provisional `#101014` ink.
  Contrast against the lane increases from 1.12:1 to 8.25:1.
  The common meter fill measures 11.83:1 against empty cells filled with
  `--color-surface-strong`. These ratios use the
  [repository contrast calculation](../../../tests/workspace-policy.test.mjs).
- **Controls.** On hover use the subtle surface and on press the strong
  surface. Disabled controls use muted text and no hover. Preserve the
  3 px focus outline and 3 px halo clearance, including search. In forced
  colors retain text, system borders, solid versus open cells and a
  Highlight destination outline. No interaction relies on animation.

## Review an implementation

1. Use [synthetic Board data](../../../apps/client/src/board/fake.ts) at
   1280 × 800, 1100 × 800, 390 × 844 and 320 px wide. Check both sides of
   each container break and 200% text. Keep long and bidirectional filenames,
   counts and actions readable without horizontal page scrolling.
2. Exercise a 132-project stage, a filtered miss, a move across the read
   limit, missing metadata and null, zero, 43% and 100% progress. Check
   partial folders, equal and same-minute timestamps, failed retry and recovery.
3. Check keyboard order, focus after a move, pointer cancellation, empty
   targets, forced colors and reduced motion. Measure rendered text at 4.5:1
   or better and meaningful graphics and focus at 3:1 or better. The current
   [Board tests](../../../apps/client/src/board/BoardPage.test.tsx) exclude
   axe contrast checks. Update copy assertions and test the new status labels.

Keep the [roadmap](../../../ROADMAP.md#phase-5-proposed-issues-and-prs)
boundary. This proposal needs no new stored fields, pagination, scan commands
or changes to project files.
