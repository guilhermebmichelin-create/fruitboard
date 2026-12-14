# Board implementation guidance for #399

Build from the [approved design in #478](https://github.com/guilhermebmichelin-create/fruitboard/blob/b35dd858e9498446ca469b931c7e03859f4089d5/docs/review/board-visual-proposal/README.md).
This guide checks its drawings against [main at 13def76](https://github.com/guilhermebmichelin-create/fruitboard/commit/13def769760f121dc05166d9ef21339d3732bf5e).
The drawings predate per-card editing (#469), configurable stages (#471)
and the bounded reread after moves (#479). Preserve all three.

Start in [BoardPage.tsx](../apps/client/src/board/BoardPage.tsx) and the
Board section of [styles.css](../apps/client/src/styles.css). Keep the
existing adapter, hash routes, single scroll area and shell width cap of
72rem. No database edits, new scan commands, pagination or project file
changes are needed. The implementation choices flagged below cover cases
the five-stage drawing leaves open.

## Resolve labels and colors once

**All app UI copy must be English only. No Portuguese or emoji anywhere
in app-authored UI.** Include Preferences, empty states, placeholders,
tooltips, validation, accessible names, move announcements and errors.
Preserve filenames, folder names and user-entered text verbatim.

Use this default order and spelling. Key the display rules by
`BoardStage.builtInKey`, independent of position. Replace `STAGE_COLORS`
with semantic variables in [tokens.css](../packages/ui/src/tokens.css)
and consume them through the existing `data-stage` attribute.

| Key | Default label | Header return |
| --- | --- | --- |
| `idea` | Idea | Gold `#f2b705` |
| `sketch` | Sketch | Mixer blue `--color-mixer` / `#8dbbff` |
| `arrangement` | Arrangement | Orange `#ff4d00` |
| `mix` | Mix | Keep green `#35d07f` |
| `finished` | Finalized | Note violet `--color-note` / `#b7aaff` |

Finalized replaces the near-black mark (calculated lane contrast rises
from 1.12:1 to 8.25:1). Give custom stages a neutral strong return.
Use position and text to carry meaning in grayscale.

The [seed rows](../crates/storage-sqlite/migrations/013_board_stage_configuration.sql)
still supply legacy names. Changing [fake.ts](../apps/client/src/board/fake.ts)
alone leaves installed users behind. Add a shared display helper alongside
[contracts.ts](../apps/client/src/board/contracts.ts). Match the stable key
and its exact original seed name to display the English default. Preserve
explicit renames and custom names. A rename identical to the legacy seed
cannot be distinguished from an untouched default with this payload.
Do not rewrite stored names on read.

Use the helper for headings, shortcuts, count descriptions, destinations,
options, confirmations and live messages. In
[BoardSettings.tsx](../apps/client/src/board/BoardSettings.tsx) also use it
for duplicate detection, the rename draft and unchanged-value checks.
Disambiguate equal labels by position. Keep IDs for writes and keys.
Test both legacy responses and English defaults. Remove the hardcoded
legacy empty-state name and replace the current `formatBoardMeta` wording.

## Size lanes by usable Board width

Set `container: board / inline-size` on `.board-page`. Replace the current
`auto-fit` rule and both viewport overrides for `.board-columns`. Preserve
the separate narrow Preferences rule for `.board-stage-add`. Use ascending
`@container board` minimum widths with `repeat(N, minmax(0, 1fr))`,
0.5rem gaps and start alignment. Each additional track needs 11.75rem
plus its gap. Keep the last row left aligned in the same tracks.

| Board inline size | Tracks | Default stages by row | Example window / Board / lane at 16px root |
| --- | --- | --- | --- |
| Below 24rem | 1 | 1 + 1 + 1 + 1 + 1 | 390 / 358 / 358px |
| 24rem to below 36.25rem | 2 | 2 + 2 + 1 | 540 / 500 / 246px |
| 36.25rem to below 60.75rem | 3 | 3 + 2 | 1100 / 812 / 265px |
| 60.75rem and above | 5 | 5 | 1280 / 992 / 192px |

**Filename budget at 1100px.** Before scrollbars the proposal allows
812px. Two 8px gaps leave `(812 - 16) / 3 = 265.3px` per lane. Lane and
card each cost two 8px insets and two 1px borders, leaving **about 229px**
for text. The proposal's **99px** baseline assumes five tracks,
`(812 - 48) / 5 - 54`. At this checkout the 11rem minimum actually needs
928px for five tracks at that root size. Four fit at 812px, implying
`(812 - 36) / 4 - 54 = 140px`. These are estimates. Record the rendered
Board, lane and heading widths before and after with the same scrollbar.

Sort by `rankKey` in DOM order. Render every configured stage, including
empty ones. If stage count exceeds the track count, show wrapping rectangular
shortcut buttons above the grid, even for six stages on a wide screen.
Focus the existing `h3` with `tabIndex={-1}` and scroll it into view without
changing the hash. Avoid a separate scroller per column.

Scope the shared Library toolbar overrides to the Board. Keep the visible
shell title **Board** and visually hide the **Production board** heading.
Use labeled **Find a project** and **File status** fields in 2fr / 1fr
tracks with a 12px gap, stacking below 36.25rem. Put the result summary,
scope warning and a single **Clear filters** directly below the fields.
Follow with freshness, shortcuts and lanes. Give grid children and native
controls `min-inline-size: 0` so long content cannot widen a track.

## Draw one instrument panel

Combine Teenage Engineering's rectangular controls, blueprint dimension
lines and 3D wireframe depth **in each element**. Draw a 1px front edge,
project its upper-right corner 4px right and 4px up, return 12px left
and finish with a 4px vertical tick. Reuse this joint once inside the
padding of each header rule, meter end, field, button, freshness rule
and state panel. Keep text and focus rings unobstructed. Remove the
colored lane surround and round lamp. Color only the header return.

Hand-draw original 16 × 16 SVG paths with 1.5-unit strokes, square caps,
`currentColor`, `aria-hidden="true"` and `focusable="false"`. Keep native
controls, visible labels, rectangular navigation and current-route indication.
No stock substitutions, icon fonts or rotary navigation.

- Board uses three parallel open frames. Replace `Columns3` in
  [navigation.ts](../apps/client/src/app/navigation.ts). Its type and
  [AppIcon](../apps/client/src/app/AppIcon.tsx) assume Lucide and a 1.8
  stroke. Allow the custom SVG to own its stroke without changing other routes.
- Search uses a square inspection frame with a diagonal stem in the toolbar
  and any retained search state. Draw a stepped folder with a projected back
  edge for `BoardDisabled`, which currently sits outside `.board-page`.
- Advance uses a shaft ending at the next vertical tick. Replace both
  stock card arrows and check the terminal link.

Use rem equivalents at a 16px root for type, spacing and minimum sizes.
Set Segoe UI Variable at 16/20px for stage names, 15/20 for filenames
and 14/20 for controls and messages. Use weight 500 for names, 400 elsewhere.
Set tabular Cascadia Mono at 13/18 for numbers and saved values. Allow
4px between related lines, 8px between cards, 12px toolbar padding,
16px between sections and 3px corner radii. Controls need at least 40px
height, 48px on narrow layouts or coarse pointers.

Use surface for lanes, canvas for cards, border for decoration and strong
border for controls and open cells. Use subtle surface on hover, strong
on press and muted text without hover when disabled. Preserve the 3px
focus outline and 3px halo clearance, including search.

## Build the card around the filename

Keep `BoardCard` a list item containing a labeled article. Use one vertical
flow with natural height. In reading order, show the following.

1. Reset the `h4` margin. Keep the complete `project.fileName` including
   extension in `bdi` with primary contrast and `overflow-wrap: anywhere`.
   Never clamp. For duplicate names in the unfiltered snapshot, show the
   distinguishing relative folder or `rootDisplayName` in muted text.
2. Place **128 BPM** and **FL 3h12** on one baseline. Use two spans in a
   wrapping flex row so whole fields move together when necessary. Reuse
   `formatFlTime` on non-null `flTimeMs`. Expose **Time spent in FL Studio**
   to assistive technology. Use an em dash for missing data and retain zero.
3. Show **Present** in muted ink or **Missing** in danger ink with a broken
   tick. Missing projects remain movable. Drop the repeated stage line.
4. Give the meter ten equal rectangular cells, 6px high with 2px gaps,
   and a separate right-aligned value. Use primary text ink over strong
   surface with outlined open cells across all stages. Keep `role="img"`,
   the exact accessible label and hidden decorative cells.
5. Keep the existing native move selector and `ProgressEditor` usable by
   keyboard. See the placement recommendation below.
6. Finish with a full-width **Advance to Sketch** style button using
   `nextStageId` and the actual next display name. Use 8px horizontal padding,
   allow wrapping and keep the arrow clear. Terminal cards link to
   **Open Library** at `/library`. Keep both actions described by the filename.

| Manual value | Drawing | Accessible label |
| --- | --- | --- |
| null | Thin rule and **Not set** | Progress not set |
| 0 | Ten open cells and **0%** | Progress 0 percent |
| 43 | Four filled, six open and **43%** | Progress 43 percent |
| 100 | Ten filled and **100%** | Progress 100 percent |

Branch before calling `progressSegments` for null. Keep its nearest-ten
rounding for numbers. Stage moves never change manual progress.

### Cases the drawing leaves open

- **Editor placement.** Recommended compact default is a native **Edit project**
  disclosure between meter and primary action containing the existing stage
  and progress controls. Keep validation visible on failure, preserve the
  whole-number 0–100 rule and test keyboard access. Confirm the extra click
  during visual review. Always-visible controls are the current behavior.
- **Reordered stages.** Keep `isTerminal` authoritative even in mid-row.
  A last nonterminal stage can have no successor. Recommend **Open Library**
  there too, retaining the selector. Avoid an action advancing to itself.
  If Idea was deleted or renamed, use the actual default from the workflow
  when known or omit the default-stage sentence.

## Count projects and handle empty results

Show a muted mono position padded to at least two digits, stage name and
trailing count. Let a long count wrap intact. Derive three values per ID
in `ConnectedBoardPage` using `counts[].totalCount`, an unfiltered grouping
of `data.projects` and the existing filtered grouping respectively.

- With no filter show the total, e.g. **16**, or **100/132** when fewer
  are listed. Associate “100 shown of 132 in Idea” with the heading.
- With trimmed search or presence active show **1 match** or **3 matches**
  from listed cards. Keep the overall project total separate from matches.
- If any unfiltered group is short, show **Filters search listed cards only**
  even on a miss. Only show **100 per stage on load** when a total exceeds
  `freshness.cardLimit`, interpolating that limit. During an optimistic
  move 100/101 can become 99/100 with `truncated` false. Keep the warning
  until the #479 reread fills the gap. Remove duplicate footer hints.
- A zero lane keeps its header and an 80px minimum body with **No projects
  here** or **No matches here** under filters. For a positive total with
  nothing listed, show **0/total** and **No cards listed here**.
- On a filtered miss replace the grid and shortcuts with **No matching
  projects** or **No matches in listed cards** for partial data. Preserve
  the query, warning and freshness. Clear both fields and return focus to
  search. A board with zero total projects has its own state.

## Preserve moves, refresh and recovery

Keep full-column drops, including empty lanes. Replace 55% source opacity
with a dashed frame. During drag reserve a text-sized row under every
header. Only a valid different destination gets **Release to move here**
and a 2px mint outline. Keep counts visible and cards stationary between
targets. Clear cues on leave, cancel and drop. Preserve same-stage guards.

Keep optimistic updates, rollback and the quiet post-move reread. Distinguish
pending operations by project file ID and kind. The shared `updating` set
currently conflates **Moving…** and **Saving…**. Block repeat writes and
drag while pending. Show move feedback even when entering a terminal lane.
Announce success once. On failure restore the original card, counts and
action, and announce the safe inline alert.

Replace the eager `pendingFocus` heading effect with
[useFocusAfterCommit](../apps/client/src/app/useFocusAfterCommit.ts).
Capture keyboard intent with `prepareFocus` before the write. Resolve the
enabled destination action by `locationId` after reconciliation, falling
back to the destination heading if the bounded page excludes the card.
On rollback target the initiating control. Respect intervening input.
Pointer moves and automatic refresh must leave the user's focus alone.

Keep `BoardFreshnessLine` on populated and empty Boards. Use this priority.

| First applicable state | Message and action |
| --- | --- |
| Refreshing | **Updating board…** Keep cards and filters. Hide retry. |
| Refresh failed | **Refresh failed. Showing board from {generated}.** Keep content and offer **Refresh board**. |
| Stale | **Newer scan** with labeled Board and Scan UTC times and **Refresh board**. |
| No successful scan | **No completed scan yet** and Board time. |
| Current, including equal instants | Board and Scan UTC times. |

Compare instants with `isBoardStale`. Keep #479's UTC seconds and show
milliseconds on both sides if distinct instants still print alike. Append
partial coverage such as **0 of 3 folders scanned** whenever scanned roots
fall short. Use an amber double tick for attention. Stack times at 390px.
Refresh reads committed data. Use one polite freshness status for updates
and failures, quiet settled times and a focusable status group when a
focused manual retry disappears.

Use a static ruled state panel aligned with the first field, prose up to
44rem wide. Keep these initial states distinct.

- Busy region with **Loading your board** and polite **Reading stages and
  projects…**. Avoid invented counts and shimmer.
- **No projects on the board yet** with **Add and scan a folder. New
  projects start in Idea.** for defaults. Lead with **Manage folders**
  (`/preferences`), then **Open Library**. Retain freshness and retry.
- **Board unavailable** with the existing safe alert and **Try again**
  for an initial read failure.
- **The board is not connected** and **Open Library** when the desktop
  adapter is absent. Network status alone does not determine availability.

## Verify the implementation

1. Extend [BoardPage tests](../apps/client/src/board/BoardPage.test.tsx)
   and [settings tests](../apps/client/src/board/BoardSettings.test.tsx).
   Exercise all rows above, duplicates, renamed and reordered stages,
   long bidirectional filenames, missing values, filtered misses, rollback,
   a move across the cap in both directions, failed reread and recovery.
   Test keyboard focus after a delayed response and after the user tabs away.
2. Capture synthetic data at 1280 × 800, 1100 × 800, 540px, 390 × 844
   and 320px. Measure immediately below and at 384, 580 and 972px of
   **Board** width at a 16px root. Repeat with 200% text. Check for clipped
   selects, lost extensions, obscured focus and horizontal page scrolling.
3. Verify keyboard shortcuts, editor access, pointer cancellation and empty
   targets. Check reduced motion and forced colors with system borders,
   solid/open cells and Highlight destination outline. Measure rendered
   text at 4.5:1 and meaningful graphics and focus at 3:1 minimum. The
   current axe tests exclude color contrast.
4. Run the [client checks and delivery gates](../DEVELOPMENT.md#pull-request-ci)
   on the implementation head. This document needs no build or writable
   cache. Prior CI covers unchanged code only. Follow the
   [storage rules](../DEVELOPMENT.md#local-build-and-disk-space-rules)
   before builds or fixture generation. Record the implementation worktree,
   SHA, single cache owner and absolute path, preserve 30 GiB after output
   on every volume, serialize heavyweight builds and installed tests, and
   run qualification alone. Keep screenshots and reports outside compiler
   caches. Identify reusable outputs and obsolete intermediates at handoff.
