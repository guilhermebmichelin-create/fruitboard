# Project Detail design

**For review · [source at b202f51](https://github.com/guilhermebmichelin-create/fruitboard/commit/b202f51d4edb6b0ba32a145d1e3af93103f1b70a) · design only**

A producer opens one project and needs a single answer to five questions:
what is this project, which files belong to it, what does it depend on,
what still needs doing, and what has happened so far. This document proposes
the information hierarchy and low-fidelity wireframes for the Project Detail
view, covering the metadata, versions, dependencies, tasks, and timeline
sections required by the
[Phase 6 outline](../../../ROADMAP.md#later-phase-issue-outlines), with
populated, loading, empty, and error states for each section before any
implementation, per the repository cross-cutting rule.

All drawings use invented data. Widths, counts, and timestamps are examples,
not measurements from a running build.

## Scope and non-goals

In scope for this design:

- Information hierarchy and reading order for one project.
- The five sections: metadata, versions, dependencies, tasks, timeline
  (journal entries live inside timeline; see below).
- Whole-view and per-section populated, loading, empty, and error states.
- Entry points, route shape, and safe open-in-FL / open-folder commands.
- Visual language, responsive behavior, and accessibility contract.

Explicitly out of scope (no implementation, no schema change in this design):

- Phase 5 behavior itself (Kanban mechanics, note editing, task mutation
  rules, journal revisions). The detail view presents Phase 5 data; it does
  not redefine it.
- Audio exports and playback (Phase 7), releases and artwork (Phase 8),
  analytics (Phase 9), work-time tracking heuristics (Phase 10).
- There is no artwork slot in this proposal: the data model attaches artwork
  to releases, not to projects, so the view reserves no artwork panel.
  A release link can appear under versions only after Phase 8 exists.
- No new stored fields, migrations, scan commands, pagination contracts,
  or parser capabilities.

## What this reuses

- The approved Board visual language in
  [board-visual-proposal](../board-visual-proposal/README.md) (PR #478):
  one instrument panel combining Teenage Engineering rectangular controls,
  blueprint dimension lines, and 3D wireframe depth in each element; the
  graphite palette and semantic tokens; the type and spacing scale; the
  freshness-line pattern; the state-panel pattern for waiting, empty, and
  unavailable states; English-only copy; custom-drawn icons only, no emoji.
- The implementation mapping in PR #484
  ([guide](https://github.com/guilhermebmichelin-create/fruitboard/pull/484)):
  container-scoped responsive tracks, semantic stage colors keyed by stable
  built-in key, keyboard focus recovery after writes, and the bounded-read
  count vocabulary (`100/132`, matches, listed-cards scope warning).
- The current [BoardPage](../../../apps/client/src/board/BoardPage.tsx)
  card vocabulary: full filename in `bdi`, one-baseline saved values
  (`128 BPM`, `FL 3h12`), plain `Present` / danger `Missing`, ten-cell
  progress meter with right-aligned value and `Not set` rule.
- The current
  [ProjectDetailsPanel](../../../apps/client/src/library/ProjectDetailsPanel.tsx):
  collapsed `Details` disclosure per Library row, identity-only open-action
  requests, disabled reasons (`missing`, `ineligible`, `unavailable`),
  pending / done / error open feedback, provenance badges, and the
  unsupported / unverified-build warnings. The detail view promotes this
  disclosure to a full screen; it does not replace it until implementation
  wires the route (see open questions).
- The data model in [DATA_MODEL.md](../../../DATA_MODEL.md): project manual
  fields and effective-value provenance (`manual`, `extracted`, `inferred`);
  `file_relationship` and `version_suggestion`; immutable
  `metadata_snapshot` with per-field availability; `snapshot_plugin` and
  `sample_reference`; `task`; `journal_entry`; `activity_event`,
  `work_session`, and `historical_activity_signal`.
- Shell conventions: the 72 rem content cap, 44 rem reading measure,
  rectangular navigation tabs with current-route indication, hash routes
  defined in [router](../../../apps/client/src/app/router.tsx), and native
  controls with visible labels via [AppIcon](../../../apps/client/src/app/AppIcon.tsx)
  (to be extended with custom-drawn section glyphs, not stock art).

## Visual language

Every element combines the three approved motifs in one contour, exactly as
on the Board: a 1 px front edge, a projected upper-right corner (4 px right
and 4 px up), a 12 px return to the left, and a 4 px vertical end tick,
drawn once inside the padding of each section rule, field, button, meter,
and state panel. Color the return only where it carries meaning (stage
color on the header rule, amber double tick for attention, danger tick for
missing or failed states). Keep text and focus rings unobstructed.

Custom-drawn 16 by 16 section glyphs use 1.5-unit strokes, square caps,
`currentColor`, hidden decorative paths, and a visible text label beside
each glyph. Glyph concepts (to be drawn as original SVG paths at
implementation time):

- Header: an open project frame, the same family as the Board's three
  parallel open frames.
- Metadata: a square inspection frame with a diagonal stem (shared with
  Board search, because both mean "read the facts").
- Versions: a vertical stack of two offset file frames sharing one edge.
- Dependencies: three nodes joined by one measured link line.
- Tasks: a square cell with a check shaft meeting the next vertical tick
  (shared with the Board advance arrow, because both mean "done moves
  forward").
- Timeline: a vertical rail with three tick marks at measured intervals.

Type, spacing, and surfaces follow the Board specification unchanged: Segoe
UI Variable 16/20 for section titles, 15/20 for filenames, 14/20 for
controls and messages, weight 500 for names and 400 elsewhere; tabular
Cascadia Mono 13/18 for numbers, counts, and UTC timestamps; 4 px between
related lines, 8 px between cards and rows, 12 px section padding, 16 px
between sections, 3 px radii; 40 px minimum control height, 48 px on narrow
or coarse-pointer layouts. Surfaces: lane surface for section frames, canvas
for cards and rows, border for decoration, strong border for controls and
open meter cells; subtle surface on hover, strong on press, muted text with
no hover when disabled. Preserve the 3 px focus outline with 3 px halo
clearance. In forced colors, retain text, system borders, solid versus open
cells, and a Highlight outline on the focused section.

Copy rules: English only throughout, including empty states, tooltips,
validation, accessible names, announcements, and errors. Filenames, folder
names, and user-entered text stay verbatim inside `bdi` or quoted spans.
No emoji anywhere.

## Route and entry points

Proposed hash route, consistent with the existing route table:

```text
#/project/:projectId            Project Detail for one logical project
```

- `:projectId` is the stable `project` UUID, never a path. File identity
  stays native-side; the route never carries a filesystem path.
- Entry points: the Library row action (today a `Details` disclosure, at
  implementation time a link reading `Open project`), and the Board card
  action (today `Advance to {stage}` / terminal `Open Library`; at
  implementation time the terminal action becomes `Open project` and
  non-terminal cards keep `Advance` as the primary with `Open project` as
  the secondary link, keeping the filename association on both).
- Unknown or deleted ids render the whole-view `not_found` state, never a
  guess at another project.
- Section shortcuts (see layout) scroll and focus within the page without
  changing the hash, mirroring the Board shortcut guidance.

## Information hierarchy

Reading order is fixed and independent of viewport width:

1. **Header.** Project display name, stage position and name, presence
   summary, provenance note. Primary open actions. Freshness line.
   Section shortcuts.
2. **Metadata.** Effective values: manual override wins presentation, with
   extracted and inferred values visible beside their provenance badges.
3. **Versions.** The file family: current file, siblings, and pending
   suggestions with evidence.
4. **Dependencies.** Saved plugins and sample references with
   present / missing / unknown state.
5. **Tasks.** Ordered checklist with completion summary.
6. **Timeline.** Newest-first dated history: journal entries, activity
   events, work sessions, and file-observed signals.

Rationale: identity and safe actions first (the producer must know what
they opened and be able to open it in FL Studio); then facts about the
work (metadata); then which files those facts describe (versions); then
what the files need in order to load (dependencies); then what the human
still owes the work (tasks); then what already happened (timeline).
Journal entries sit in timeline because they are timestamped records, not
editable documents in this view; the persistent structured note is
referenced from metadata as a pinned manual source, not duplicated.

## Layout wireframes

### Wide layout (Board inline size at or above 60.75 rem)

Single scroll area, 72 rem cap. Header spans full width; sections stack in
hierarchy order; tasks and timeline share one two-column row only when both
fit without squeezing either below its minimum measure, otherwise they
stack. Prose never exceeds 44 rem.

```text
+------------------------------------------------------------------+
| Project                                    [icon] Production     |
| Glass take 7                                             (frame) |
| 03  Arrangement  ·  2 of 3 files present  ·  Manual name          |
| Current file: Glass take 7 v3.flp .......... Present               |
|                                                                  |
| [ Open in FL Studio ]  [ Open folder ]  [ Advance to Mix ]        |
|                                                                  |
| Board 2026-12-14 14:08 UTC   Scan 2026-12-14 14:11 UTC           |
|                                                                  |
| Sections: Metadata | Versions | Dependencies | Tasks | Timeline    |
+------------------------------------------------------------------+
| METADATA                                          [inspection]   |
| Display name .......... Glass take 7 ............ Manual         |
| Tempo ................. 128 BPM ................. Extracted      |
| Studio time ........... FL 3h12 ................. Extracted      |
| Saved with ............ FL Studio 21 ............ Extracted      |
| Genre ................. (not set) ............... Manual         |
| Note .................. Pinned manual note available            |
+------------------------------------------------------------------+
| VERSIONS (3 files, 1 suggestion)              [stacked frames]   |
| * Glass take 7 v3.flp ..... Current .... Present ... 14:02 UTC   |
|   Glass take 7 v2.flp ..... Version of . Present ... 13:40 UTC   |
|   Glass take 7 idea.flp .... Version of . Missing               |
|   Suggestion: take 7 vox.flp may belong here (Strong, 87)        |
|   [Confirm] [Reject] [View evidence]                            |
+------------------------------------------------------------------+
| DEPENDENCIES                                   [linked nodes]    |
| Fruitboard has not checked what is installed.                  |
| Plugins (4 saved references): FLEX (instrument, 2 references)   |
| 3x Osc (instrument, 1 reference)                               |
| A saved reference does not prove a file is present or missing. |
| Samples (6 saved references): kick.wav (relative reference) ... |
+------------------------------------------------------------------+
| TASKS (2 of 5 done)              | TIMELINE                    |
| [cell] Bounce a reference mix    | 14:02  Opened in FL Studio  |
| [cell] Re-record the bridge .... | 13:40  Version observed    |
| [cell] Fix the low end ......... | 12:15  Journal: bridge idea |
+------------------------------------------------------------------+
```

### Narrow layout (below 36.25 rem)

One column, same order. Actions stack full width. Section shortcuts wrap.
Times stack vertically under their labels, as on the Board freshness block.

```text
+----------------------------------------+
| Project                           (fr) |
| Glass take 7                           |
| 03  Arrangement                        |
| 2 of 3 files present                   |
| Manual name                            |
| Current file: Glass take 7 v3.flp      |
| Present                                |
| [ Open in FL Studio ]                  |
| [ Open folder ]                        |
| [ Advance to Mix ]                     |
| Board 2026-12-14 14:08 UTC             |
| Scan  2026-12-14 14:11 UTC             |
| Sections (wrap):                       |
| Metadata Versions Dependencies         |
| Tasks Timeline                         |
+----------------------------------------+
| METADATA                               |
| (same rows, values wrap whole words)   |
+----------------------------------------+
| VERSIONS                               |
| (same rows, one file per visual row)   |
+----------------------------------------+
```

The shortcut row behaves like the Board stage shortcuts: a wrapping set of
rectangular buttons, each scrolling to and focusing its existing section
heading (`tabIndex="-1"`), preserving filters, scroll position context, and
the hash.

## Section specifications

Conventions used below. `Populated`, `Loading`, `Empty`, and `Error` are
per-section states that compose independently: one failing section never
blocks the others. Each section keeps its heading, glyph, and count visible
in every state so the page skeleton stays stable. Counts use tabular mono.
Announcements use one polite live region per committed change; settled
timestamps stay quiet.

### Header

Content: eyebrow `Project`; display name in `bdi` with primary contrast
and `overflow-wrap: anywhere`, never clamped; stage position (two digits
from rank order), stage name, and stage-colored header return; presence
summary derived from locations (`3 of 3 files present`, `2 of 3 files
present`, `File missing`); provenance note naming the manual source
(`Manual name`, `Manual name, extracted tempo`); the ten-cell progress
meter only when progress is set, with the `Not set` thin rule otherwise;
a `Current file` line naming the exact file the open actions target
(`Current file: Glass take 7 v3.flp` with its `Present` or `Missing`
state); primary actions `Open in FL Studio`, `Open folder`, and the stage
action (`Advance to {next}` or terminal `Open Library` until the route
ships, then `Open project` as specified above), where both open actions
operate on the named current file and each button's accessible name
includes its filename (`Open in FL Studio Glass take 7 v3.flp`); the
freshness line with Board
time, last successful scan time, partial coverage (`2 of 3 folders
scanned`), and `Refresh` behavior identical to the Board; the section
shortcut row.

| State | Content and behavior |
| --- | --- |
| Populated | As drawn above, with the current file named on its own line so the open target is explicit. All actions enabled subject to the open-action rules below. |
| Loading | `Loading project` heading with polite `Reading project and sections…`, busy region, static open frame. No invented names, counts, or shimmer. Shortcuts and actions hidden until the header resolves. |
| Empty | Not applicable: a project without files cannot exist in this view. A project whose files are all missing is populated-with-missing, not empty. |
| Error | `Project unavailable` with the safe alert text and `Try again`. Keep nothing from a previous project: unlike the Board refresh failure, a failed initial read shows no stale header. |

### Metadata

Content: the effective-value list. Each row shows the field label, the
winning value, and a provenance badge (`Manual`, `Extracted`, `Inferred`).
Rows: display name, tempo with confidence, studio time (with `Time spent
in FL Studio` exposed to assistive technology), saved FL Studio build,
time signature, estimated duration and bar estimate with method and
confidence, genre and key overrides with `Not set` rules, the pinned
manual note reference, and current-file pointer. Unavailable values use an
em dash, never zero. The unsupported / unverified-build warnings from the
current details panel are preserved verbatim above the list, as is the
`Partial coverage` versus `Supported fields read` line with its
snapshot-match statement.

| State | Content and behavior |
| --- | --- |
| Populated | Full row list with badges. Long values wrap whole words; badges stay attached to their value. |
| Loading | Heading, glyph, and `Loading saved metadata…` as polite status; rows absent, not skeletonized. |
| Empty | `No saved metadata yet`: the file may be missing, changed, not yet analyzed, or unsupported. Offer `Request analysis` when eligible, else `Refresh details`. |
| Error | `Metadata could not be read safely` with `Refresh details to try again`, as a section alert that leaves sibling sections interactive. |

### Versions

Content: every `project_file` in the project ordered with the current file
first, then by modification time, newest first. Each row: full display
filename in `bdi`, relationship to the current file (`Current`,
`Version of`, `Duplicate of`, `Derived from`, or `Ungrouped` when no
confirmed relationship exists), presence (`Present` muted / `Missing`
danger with broken tick), byte size and UTC modification time in mono,
and the current-file selector. Below the rows, pending
`version_suggestion` items with band (`Strong suggestion`, `Review`,
never `unlikely`, which stays hidden by the engine), score, one-line
evidence summary, and `Confirm` / `Reject` / `View evidence` actions.
Confirmed and rejected items leave the pending list; rejections persist
silently so rescans do not nag again.

```text
VERSIONS (3 files, 1 suggestion)
* Glass take 7 v3.flp ........ Current ... Present ... 2,140,672 bytes ... 14:02 UTC
  Glass take 7 v2.flp ........ Version of  Present ... 2,098,112 bytes ... 13:40 UTC
  Glass take 7 idea.flp ...... Version of  Missing
  Suggestion: take 7 vox.flp may belong here ... Strong, score 87
  Evidence: matching stem, same folder, 6 minutes apart
  [Confirm] [Reject] [View evidence]
```

| State | Content and behavior |
| --- | --- |
| Populated | As drawn. The current-file change announces once (`{name} is now the current file`) and moves focus per the focus-after-commit rule. |
| Loading | Heading with count withheld and `Loading versions…` as polite status. |
| Empty | Impossible for files (a project always lists at least its current file). The suggestions sub-block has its own empty line: `No pending suggestions.` |
| Error | `Versions could not be read` with `Try again` scoped to the section. Suggestion actions disable while the section is in error; confirmed relationships already shown stay visible only if they were read successfully. |

### Dependencies

Content: two bounded groups of saved references from the current
snapshot, shown exactly as information Fruitboard recorded without
claiming it verified anything on disk. Saved plugin references carry
canonical name, role, and reference count in parser order; duplicates are
kept and nested plugins may be omitted. The group stands under the note
`Fruitboard has not checked plugin installation or availability.`, kept
from the current Library panel, so no per-plugin present or missing state
is shown. Saved sample references carry display basename and reference
form under the note `A saved reference does not prove a file is present
or missing.` Sample presence results appear only after an explicit
per-source-root check and are labeled as check results (`Checked in
{root}: found` / `not found`), never as file facts. Absolute resolved
locations are never shown; the view repeats the sync rule that only
display metadata crosses into shared surfaces.

```text
DEPENDENCIES (4 plugin references, 6 sample references)
Fruitboard has not checked plugin installation or availability.
Plugins: FLEX (instrument, 2 references)
         3x Osc (instrument, 1 reference)
A saved reference does not prove a file is present or missing.
Samples: kick.wav (relative reference)
         vocal chop.wav (reference, form unknown)
```

| State | Content and behavior |
| --- | --- |
| Populated | As drawn, grouped under `Plugins` and `Samples` subheadings with per-group counts. |
| Loading | `Loading saved dependencies…` as polite status. |
| Empty | `No saved dependencies`: this snapshot records no plugins or samples. Distinguish from `Not analyzed yet`, which routes to the metadata empty state instead of duplicating it here. |
| Error | `Dependencies could not be read` with `Try again` scoped to the section. |

### Tasks

Content: ordered checklist by `rank_key`: checkbox cell using the task
glyph, title in primary text, due date and notes in muted text, completed
items struck only by color-plus-prefix (`Done` label, never color alone).
Header carries the completion summary (`2 of 5 done`) and the add-task
field. Overdue dates use the warning tick, never red text alone.

```text
TASKS (2 of 5 done)
[check] Bounce a reference mix ................ Due 2026-12-20
[check] Re-record the bridge .................. Done
[     ] Fix the low end ....................... Due 2026-12-10 (overdue)
[ Add a task .................................. ] [Add]
```

| State | Content and behavior |
| --- | --- |
| Populated | As drawn. Completing a task announces once (`{title} done, 3 of 5 done`) and preserves focus on the next task control. |
| Loading | `Loading tasks…` as polite status; the add field stays disabled until the list resolves so a write cannot race the read. |
| Empty | `No tasks yet` with `Add the first task` leading into the same add field. The completion summary reads `0 of 0 done` only in the heading count; body copy avoids the fraction. |
| Error | `Tasks could not be read` with `Try again` scoped to the section. The add field disables in error; already-typed draft text is preserved across retry. |

### Timeline

Content: newest-first merged history. Entry kinds, each with a dated rail
tick, UTC timestamp in mono, and a one-line summary:

- Journal entries: `Journal` prefix, occurred-at date, body excerpt, and
  an `Edited` marker when revisions exist.
- Activity events: semantic type in plain words (`Opened in FL Studio`,
  `Stage moved to Mix`, `Version confirmed`), never raw scanner codes.
- Work sessions: `Worked 1 h 20 min (tracked)` with source and confidence
  on expansion. Prospective sessions only; estimated historical activity
  is labeled `Activity, not tracked time`.
- File-observed signals: `Version observed`, `File seen again after
  missing`, with the explicit note that these convey activity, never hours.
- The FL embedded time value never appears here as duration; if shown, it
  is labeled informational in metadata only.

```text
TIMELINE
14:02  Opened in FL Studio .................. 1 h 20 min tracked
13:40  Version observed ..................... Glass take 7 v3.flp
12:15  Journal .............................. Bridge idea, try minor lift
09:02  Stage moved to Arrangement ........... by the producer
```

| State | Content and behavior |
| --- | --- |
| Populated | As drawn, with `Show older entries` pagination by stable cursor when history exceeds the bound. |
| Loading | `Loading timeline…` as polite status. |
| Empty | `Nothing recorded yet`: journal, tracked sessions, and observed versions will appear here as they happen. |
| Error | `Timeline could not be read` with `Try again` scoped to the section. |

## Safe open commands

The header actions reuse the exact
[ProjectDetailsPanel](../../../apps/client/src/library/ProjectDetailsPanel.tsx)
contract: requests carry only the current file's row identity and
fingerprint, and the header always names that file on its `Current file`
line so the producer knows what will open before acting; native code
resolves and revalidates the stored path. Disabled reasons keep their
wording (`The project file is missing, so it cannot be opened…`,
`Open actions are available when this project comes from an enabled scan
root.`, `Open actions are unavailable in this version of Fruitboard.`).
Pending shows `Opening…` as status; success shows `FL Studio is opening
the project.` or `Opening the containing folder in Explorer.`; failures
show the per-code safe messages with `Refresh details before trying
again.` where the file may have changed. A missing current file disables
both buttons but keeps the rest of the view fully readable and movable.

## Responsive behavior

- The view is one scroll area under the shell cap. Sections stack in
  hierarchy order at every width; the only multi-column row is tasks plus
  timeline at or above 60.75 rem of view width, and only while both columns
  keep their minimum measure. Below that they stack with tasks first.
- The shortcut row wraps at every width and never scrolls horizontally.
- At 390 px the header times stack vertically with labels aligned, and all
  actions go full width. No horizontal page scrolling at 320 px or at 200
  percent text: filenames wrap anywhere, badges wrap with their values,
  and grid children carry `min-inline-size: 0`.
- Reduced motion: no animation carries meaning; loading states are static
  text, never shimmer. Forced colors: system borders, solid versus open
  cells, and Highlight outlines replace surface and accent cues.

## Accessibility contract

- One `h1` (project name), one `h2` per section, native list and table
  semantics for rows where the relationship is tabular (versions,
  dependencies), list semantics for tasks and timeline.
- Every icon decorative (`aria-hidden`); every control labeled, including
  the current-file selector (`Make {name} the current file`) and per-row
  suggestion actions naming the candidate.
- Live regions: one polite announcer for committed changes (moves, current
  file, task completion, suggestion review); status role for loading and
  open-action progress; alert role for errors. Settled timestamps are not
  announced.
- Focus: section shortcuts focus headings with `tabIndex="-1"`; after a
  committed write, focus resolves to the affected control via the shared
  focus-after-commit helper, falling back to the section heading when the
  row leaves the bounded page; failed writes return focus to the initiating
  control.
- Contrast: rendered text at 4.5:1 or better, meaningful graphics and focus
  at 3:1 or better, verified against the repository contrast check, not by
  eye.

## Implementation notes (not implementation)

- New route plus a per-project adapter read composed from existing
  repositories; no migration, no new table, no parser or scanner work.
- Reuse the Board count vocabulary, freshness comparison, focus helper,
  and meter rounding exactly; branch before `progressSegments` for null.
- Stage display keyed by stable built-in key with the English defaults from
  the Board guidance (`Idea`, `Sketch`, `Arrangement`, `Mix`, `Finalized`),
  preserving explicit renames; custom stages get a neutral strong return.
- Keep renderer payloads free of absolute paths: display-relative labels
  only, matching the Library and Board boundary.
- Evidence: synthetic project at 1280 by 800, 1100 by 800, 540 wide,
  390 by 844, and 320 wide, both sides of each container break, at 200
  percent text; exercise present and missing files, null / 0 / 43 / 100
  progress, pending and reviewed suggestions, overdue tasks, unverified
  builds, failed section reads with recovery, and keyboard-only completion
  of every action.

## Open questions for the owner

1. Route identity: one route per logical project (`#/project/:projectId`)
   as proposed, or per file location? The per-project route matches the
   data model, but per-location deep links would survive regrouping.
2. Should the Library `Details` disclosure remain after the detail route
   ships, or does the row action become `Open project` everywhere?
3. Journal placement: timestamped entries inside timeline as proposed, or a
   separate journal section beside tasks?
4. The persistent structured note is referenced, not rendered, in metadata.
   Should the detail view offer note editing in place, or link out to the
   Phase 5 note surface when it exists?
5. Task creation scope: bare title plus optional due date in this view, with
   notes and ranking owned elsewhere, or full task editing inline?
6. Suggestion evidence: inline one-line summary as drawn, or full evidence
   disclosure by default? Full evidence may expose folder structure the
   designer chose to keep muted.
7. Who draws the six custom section glyphs, and do they land as a shared
   icon primitive (extending `AppIcon` beyond its stock-icon assumption,
   as flagged in PR #484) or as view-local SVGs first?
8. Terminal Board card action wording during transition: keep `Open Library`
   until the route ships, then switch to `Open project` in one step?
9. Timeline bound and pagination: same 100-per-section convention as the
   Board bounded read, or a smaller initial page for dated history?

## Review guidance for Astra

- Check hierarchy order against the five producer questions; propose swaps
  with a reading-order argument, not preference.
- Check each section table for a missing state (especially versions-empty,
  which the design claims is impossible, and dependencies-empty versus
  not-analyzed).
- Check that no element uses color alone, invented data as real data, or
  an absolute path in any wireframe or payload.
- Check English-only copy in every string, including accessible names and
  announcements; filenames stay verbatim.
- Confirm the open questions above have owner answers before implementation
  slices are written.
