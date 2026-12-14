# Responsive states for the Library and Projects views

Status: **design-only proposal, no code changes**.
Source boundary: this document only.
The Board builder thread owns `BoardPage` and board components;
this proposal does not change them.

A producer opens the Library to find a project file by name, confirm what
Fruitboard actually knows about it, and act without guessing. The Projects
view extends that promise to one project: its saved details, its working
sections, and its safe open actions. Both views share one shell, one visual
language, and the same honesty rule: show committed results, label what is
unknown, and never promise a live filesystem check Fruitboard did not run.

## Scope and non-goals

This proposal defines, for the Library view and the proposed Projects view,
at narrow and wide widths:

- responsive breakpoints and layout behavior;
- the populated, loading, empty, error, and offline states of each view:
  what the user sees, which actions are safe, and what is never promised
  that Fruitboard does not know.

Non-goals:

- No change to `apps/client/src/board/BoardPage.tsx` or any file under
  `apps/client/src/board/`. The Board keeps its builder thread.
- No new stored fields, migrations, scan commands, pagination contracts,
  or project-file mutation.
- No new route, adapter method, or IPC command. The Projects view described
  here is a **proposed** workspace; there is no `/projects` route today
  (see `apps/client/src/app/router.tsx` and
  `apps/client/src/app/navigation.ts`: Home, Library, Board, Preferences).
- No artwork generation, audio playback, sync, grouping, or duration
  estimation. Those stay in their roadmap phases.

## Sources this proposal is grounded in

The literal paths `docs/board-design-proposal.md` and
`docs/399-board-implementation-guidance.md` do not exist in this checkout,
so this proposal grounds itself in the actual current sources:

- Library view: `apps/client/src/library/LibraryPage.tsx` (toolbar, states,
  pagination, scan status panel), `apps/client/src/library/contracts.ts`
  (`LIBRARY_PAGE_LIMIT = 4`, per-root pages, cursor restart, decimal-string
  byte sizes, RFC 3339 nanosecond `modifiedAt`, scan states and outcomes),
  `apps/client/src/library/ProjectDetailsPanel.tsx` (per-record details
  expansion, open actions, section groups).
- Shell and layout: `apps/client/src/app/router.tsx`,
  `apps/client/src/app/navigation.ts`,
  `apps/client/src/app/FruitboardApp.tsx`,
  `apps/client/src/styles.css` (shell breakpoint at `48rem`; Library and
  Board content reflow at `66rem` and `36rem`; shell content cap `72rem`;
  reading cap `44rem`), `packages/ui/src/tokens.css` (graphite surfaces,
  `--color-note: #b7aaff`, control sizes `2.5rem` compact and `3rem` touch).
- Approved Board design: `docs/review/board-visual-proposal/README.md`
  (commit `b202f51`, cited in the task as PR #478): one drawing language,
  container breakpoints at `60.75rem`, `36.25rem`, and `24rem`, toolbar
  proportions, freshness line, and the waiting/empty/unavailable state
  table. This proposal reuses its language and state discipline without
  redesigning the Board.
- Board implementation reference: branch `t3/board-visual-design` at commit
  `b38adff` (cited in the task as PR #484). This proposal takes stage
  names, stage colors, and freshness semantics from that direction and
  proposes nothing that contradicts it.
- Roadmap anchor: `ROADMAP.md` (Phase 6 outline: project-detail information
  hierarchy and wireframes, responsive states, artwork, metadata, versions,
  dependencies, tasks, and timeline sections, safe open-in-FL and
  open-folder commands, accessibility and visual review).

## One visual language

Every element combines the same three qualities at once: the measured
precision of a Teenage Engineering instrument, the dimension lines and
projected corners of a blueprint, and the open-frame depth of a wireframe
3D view. There are never alternative finishes, modes, or layers. Concretely:

- Draw a 1 px front edge with one projected top-right corner (a short
  diagonal return ending in a small vertical tick), the same joint used for
  state panels, field frames, card edges, section rules, and the freshness
  line. Draw it once per element and keep the space behind text clear.
- Keep the shell's rectangular navigation tabs and current-route indication.
  Controls stay native (`select`, `input`, `button`, `details`): 1 px
  bounds, the small `3px` radius, a `40px` minimum height (`48px` on coarse
  pointers and narrow layouts), visible labels even when values are set,
  sentence case, and full-width card actions with room for their labels.
- Set type in Segoe UI Variable (stages and names medium, body regular)
  and numbers, byte sizes, and UTC timestamps in Cascadia Mono with tabular
  digits. Filename text wraps anywhere, including long and bidirectional
  names; counts may wrap onto a second line intact.
- Surfaces come from the shared semantic tokens: canvas for cards, surface
  for lanes and panels, strong borders for control bounds, muted ink for
  supporting text, amber for stale attention, danger ink for missing files
  and errors. Focus keeps the `3px` outline with `3px` halo clearance.
  Forced-colors mode keeps text, system borders, open versus filled meter
  cells, and a Highlight destination outline. No interaction depends on
  animation; reduced motion removes it.

All UI copy in this proposal is English-only, including every stage and
state label.

Stage names in order are Idea, Sketch, Arrangement, Mix, and Finalized.
Stage colors used in this proposal:

- Idea gold `#f2b705`;
- Sketch mixer blue (current constant `#2e62d6` in `BoardPage.tsx`);
- Arrangement orange `#ff4d00`;
- Mix green `#35d07f`;
- Finalized note violet `#b7aaff` (semantic token `--color-note`).

Note: `BoardPage.tsx` on this branch still maps the terminal lane to the
provisional `#101014` ink. This proposal uses the approved note violet
`#b7aaff` everywhere and leaves that code change to the Board builder.

## Breakpoints and layout behavior

Both views share the shell and the content breakpoints already in
`styles.css`. Widths below assume `16px` per rem.

- Shell breakpoint `48rem` (`768px`): at or above it the sidebar, header,
  connection panel, and content column render in the wide shell with the
  `72rem` content cap. Below it the shell stacks (brand, header,
  connection, main, bottom navigation), the primary navigation becomes a
  four-item bottom bar with `48px` touch targets, and safe-area padding
  applies. This is the narrow/wide shell boundary for both views.
- Content breakpoints `66rem` (`1056px`) and `36rem` (`576px`): Library
  record grids and control grids step down at `66rem` (four tracks to two;
  record rows from four tracks to two) and stack to one track at `36rem`,
  with detail summaries and fact grids reflowing to `auto-fit` minima.
  The Projects view inherits the same two content breakpoints.
- Reference viewports for review: wide `1280 × 800`, narrow `390 × 844`,
  plus a `320px` minimum width and `200%` text. No viewport may produce
  horizontal page scrolling; long names, counts, and timestamps wrap.
- Reading measure: state panels and explanations stay within the `44rem`
  reading cap so the next action remains easy to find.

### Library layout

The Library view is the existing `LibraryPage`: an index toolbar (scan
root selector, search, file-status filter, sort), a paginated committed
record list with per-record details expansions, the Plugin Explorer panel,
and the scan status panel.

| Width                                                       | Layout behavior                                                                                                                                                                                                                                                                                                                                                                                                               |
| ----------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wide (shell at or above `48rem`; content capped at `72rem`) | Toolbar fields share one row (root selector, search, file status, sort). Records render as full rows: identity, presence, facts, and a Details control on the trailing edge. The details expansion spans the row and lays its primary facts as readout cards (`auto-fit`, `12rem` minimum). Scan status items render facts in columns with actions grouped at the trailing edge.                                              |
| Narrow (shell below `48rem`; reference `390 × 844`)         | Toolbar stacks to one field per row with labels always visible. Records stack to one column: identity first, then presence, then facts, then a full-width Details control aligned to the start. The file icon hides so the filename keeps its width. Details readouts stay `auto-fit` with an `8rem` minimum; scan facts use two columns; pagination wraps. Bottom navigation stays reachable without scrolling past content. |

Pagination reads one root at a time from that root's committed snapshot
(`contracts.ts`); pages never mix roots. A snapshot change restarts
pagination at page 1 with the notice "The committed Library snapshot
changed. Pagination restarted at page 1." Duplicate root display names are
disambiguated with the canonical path for management display only, never
in diagnostics or error text.

### Projects layout (proposed workspace, no route yet)

The Projects view is the proposed single-project workspace for Phase 6:
one project header (filename, presence, saved-facts summary), safe open
actions, and a section stack reusing the `ProjectDetailsPanel` groups as
its implemented precedent: project timeline, channels and instruments,
patterns and notes, automation, mixer inserts, samples and plugins, plus
future Phase 6 sections for versions, dependencies, tasks, timeline
entries, notes, and artwork. It is entered from a Library record (and
later from a Board card); until it ships, the Library details expansion
remains the only project-detail surface.

| Width                                                       | Layout behavior                                                                                                                                                                                                                                                                                                                                                                          |
| ----------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wide (shell at or above `48rem`; content capped at `72rem`) | Header row: filename and presence on the leading edge, saved-facts summary beside it. Open actions sit in one action row under the header. Sections render as a ruled stack with one open section at a time encouraged but never forced; wide sections may use two fact columns. Artwork, when it exists, renders beside the header summary and never displaces the filename or actions. |
| Narrow (shell below `48rem`; reference `390 × 844`)         | Header stacks: filename, presence, then saved-facts summary. Open actions become full-width stacked buttons (`48px` touch height). Sections render one per row as native `details` groups with `48px` summary targets; content never requires horizontal scrolling. Artwork renders below the actions at full content width.                                                             |

The Projects view never duplicates Board lanes, counts, or move controls.
Stage membership stays visible only as a read-only "Stage: {name}" line
using the English stage names and colors above; changing a stage remains
a Board action owned by the Board builder.

## Library states

`data-library-state` values below match `LibraryPage.tsx`: `disabled`,
`loading`, `error`, `empty`, `unavailable`, `stale-results`, `populated`.
"Offline" here never means internet connectivity: Fruitboard is a local
desktop app, and internet access alone never determines local
availability. Offline covers the desktop adapter absent, the scanner
worker stopped, a root unavailable, or live updates disconnected.

### Populated (Library view)

|        | What the user sees                                                                                                                                                                                                                                                           | Safe actions                                                                                                                                            | Never promised                                                                                                                                         |
| ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Wide   | "Project files" with "{n} files on page {p} in {root}", committed rows with filename, relative folder, byte size, modified time, Present or Missing badge, and a Details control. The stale banner appears only when the selected root has non-authoritative work in flight. | Switch roots, search, filter by file status, sort, paginate, expand Details, refresh details, queue Retry or Scan now, Cancel a queued or running scan. | The list never claims to be a live folder read; rows stay on their committed Present or Missing state until an authoritative completed scan publishes. |
| Narrow | Same content stacked: identity, presence badge, facts, full-width Details control. Page position and root name stay visible above the list.                                                                                                                                  | Same actions, one per row; pagination wraps and the bottom navigation stays put.                                                                        | Same as wide; narrow layout never hides the root name, presence, or page position to save space.                                                       |

### Loading (Library view)

|        | What the user sees                                                                                                                                                                                           | Safe actions                                                                                               | Never promised                                                                                               |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Wide   | "Loading your library" with one polite "Reading committed results and scan status…" message and a static open frame; the region is marked busy. Per-record expansions show "Loading saved project details…". | Wait; navigate away and back. No scan or open action is offered until its own data is ready.               | No fabricated counts, no moving shimmer, no focusable placeholders. Loading never implies a scan is running. |
| Narrow | Same copy and single status stacked under the toolbar position; no layout shift when content arrives.                                                                                                        | Same as wide; the toolbar renders only after statuses load, so no action can fire against an unknown root. | Same as wide.                                                                                                |

### Empty (Library view)

|        | What the user sees                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 | Safe actions                                                                            | Never promised                                                                                               |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Wide   | One ruled empty panel. No roots: "No committed files yet" with "Add and scan a root to discover FLP-named files. A run must complete authoritatively before anything is published here." and a "Manage scan roots" link. Unavailable root: "A scan root is unavailable" with "The last committed results were not changed. Restore access or retry the root before expecting new locations." Filtered with no matches: "No matching projects" with "Try another name, folder or file status." and "Clear filters". | Manage scan roots; clear filters (focus returns to search); retry the unavailable root. | Empty never suggests rescanning will invent files, and an unavailable root never discards committed results. |
| Narrow | Same panels and copy stacked within the reading cap; the next action sits directly under the explanation.                                                                                                                                                                                                                                                                                                                                                                                                          | Same as wide with full-width actions.                                                   | Same as wide.                                                                                                |

### Error (Library view)

|        | What the user sees                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        | Safe actions                                                                                                                                                                                         | Never promised                                                                                                  |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Wide   | Page read failure: "Library results unavailable" with "The committed list could not be read. No files were marked missing." and "Try again". Refresh failure on ready data keeps the list and adds "The latest committed page could not be refreshed. Previous results remain unchanged." Per-details failure: "Project details could not be read safely. Refresh details to try again." Open-action failure uses its closed copy (not found, unsupported association, access denied, conflict, temporarily unavailable). | Try again; refresh details; retry the open action after refreshing details. Failed and interrupted scans keep committed data with Retry where the durable budget allows, otherwise a fresh Scan now. | An error never marks files missing, never invents details, and never routes a filesystem path into diagnostics. |
| Narrow | Same copy stacked; alerts keep their `role="alert"` and focus recovery targets the retry control.                                                                                                                                                                                                                                                                                                                                                                                                                         | Same as wide.                                                                                                                                                                                        | Same as wide.                                                                                                   |

### Offline (Library view)

|        | What the user sees                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                  | Safe actions                                                                                                                                                                                                          | Never promised                                                                                                                                        |
| ------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wide   | Feature-disabled build: "Library scanning is not enabled in this build. The library list and scan controls are unavailable here." No-adapter shell: "Library scanning is not enabled" with "Review scan roots". Stopped worker: "Scanning has stopped in this session. Restart Fruitboard to continue. Your saved Library results are still available." Live updates disconnected: "Live scan updates are not connected. Status checks continue every five seconds while work is active, and when you return to this window." Missing file: per-record Missing badge and "The project file is missing, so it cannot be opened. The Library record is kept until a later scan finds the file again." | Browse committed results and saved details; manage roots; restart the app when the worker stopped; retry when access returns. Open actions stay disabled with their reason while missing, ineligible, or unavailable. | Offline never claims the file was deleted, never claims a cloud copy exists, and never opens a path Fruitboard could not verify inside its scan root. |
| Narrow | Same messages stacked; disabled controls keep their reasons in reading order.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       | Same as wide.                                                                                                                                                                                                         | Same as wide.                                                                                                                                         |

## Projects states (proposed)

The Projects view does not exist yet, so every row below is a requirement
on its future implementation, written against the `ProjectDetailsPanel`
behavior that already ships: loading, error, `disabled`, `no_current`,
and available (full or partial) details; open actions with the missing,
ineligible, and unavailable disabled reasons; and unverified-build and
unverified-event warnings.

### Populated (Projects view)

|        | What the user sees                                                                                                                                                                                                                                                                                                                                                                                                     | Safe actions                                                                                                                               | Never promised                                                                                                                                    |
| ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wide   | Project header with full filename, Present badge, saved-facts summary (tempo, FL Studio version, channel count), read-only "Stage: {Idea, Sketch, Arrangement, Mix, or Finalized}" with its stage color, and section stack with verified counts. Partial coverage says "Partial coverage" beside "Matched the scanned file"; unverified builds say which era is unverified and that values are partial and unverified. | Open sections, refresh details, request analysis where offered, open in FL Studio or open the containing folder after native verification. | Saved values are evidence from the last analysis, not a live read of the file; counts never imply playback, arrangement meaning, or plugin sound. |
| Narrow | Same header stacked with the filename first; sections one per row; counts wrap intact.                                                                                                                                                                                                                                                                                                                                 | Same as wide; open actions are full-width and sections open without losing header context.                                                 | Same as wide; narrow never abbreviates the filename or drops the unverified warning.                                                              |

### Loading (Projects view)

|        | What the user sees                                                                                                                                                   | Safe actions                 | Never promised                                                              |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------- | --------------------------------------------------------------------------- |
| Wide   | "Loading project details" with one polite status and a static open frame; the region is marked busy. Open actions render disabled until the details source resolves. | Wait; return to the Library. | No guessed facts, no skeleton values that could be mistaken for saved data. |
| Narrow | Same copy stacked under the header position.                                                                                                                         | Same as wide.                | Same as wide.                                                               |

### Empty (Projects view)

|        | What the user sees                                                                                                                                                                                                                                                                                                       | Safe actions                                                                                                                  | Never promised                                                                                                                     |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Wide   | No current details: "No current saved project details. The file may be missing, changed, not yet analyzed, or unsupported." Future sections with no entries (versions, dependencies, tasks, timeline entries, notes, artwork) each say "Nothing here yet" with what would create the first entry, without inventing one. | Request analysis where offered; open the Library record; add the first note, task, or artwork entry when those sections ship. | Empty never claims the project has no history, no dependencies, or no artwork anywhere; it claims only that Fruitboard holds none. |
| Narrow | Same messages stacked within the reading cap.                                                                                                                                                                                                                                                                            | Same as wide.                                                                                                                 | Same as wide.                                                                                                                      |

### Error (Projects view)

|        | What the user sees                                                                                                                                                                                                     | Safe actions                                                                                | Never promised                                                                             |
| ------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------ |
| Wide   | "Project details could not be read safely. Refresh details to try again." Open-action failures reuse the Library closed copy. A failed analysis keeps existing facts with its failed state beside the request control. | Refresh details; retry the open action after refreshing; re-request analysis where offered. | An error never clears saved facts, never marks the file missing, and never exposes a path. |
| Narrow | Same copy; focus moves to the retry control.                                                                                                                                                                           | Same as wide.                                                                               | Same as wide.                                                                              |

### Offline (Projects view)

|        | What the user sees                                                                                                                                                                                                                                                                                                                                                                                                                                                               | Safe actions                                                            | Never promised                                                                                                                                                                                    |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Wide   | Missing file: "The project file is missing, so it cannot be opened. The Library record is kept until a later scan finds the file again." with the Missing badge and read-only saved facts retained. Changed file: "The file changed since it was scanned. Refresh details before trying again." Disabled root or older adapter: "Open actions are available when this project comes from an enabled scan root." or "Open actions are unavailable in this version of Fruitboard." | Read retained facts; refresh details; retry open actions after refresh. | Offline never deletes the record, never claims the missing file's contents, and never opens an unverified path. Nothing here implies sync, backup, or recovery: those belong to their own phases. |
| Narrow | Same messages stacked; disabled buttons keep their reasons adjacent.                                                                                                                                                                                                                                                                                                                                                                                                             | Same as wide.                                                           | Same as wide.                                                                                                                                                                                     |

## Copy catalog (English-only)

- Views and sections: Library, Projects, Project files, Saved project details, Project timeline, Channels and instruments, Patterns and notes, Automation, Mixer inserts, Samples and plugins, Scan status, Plugin Explorer.
- Stages: Idea, Sketch, Arrangement, Mix, Finalized.
- File status: Present, Missing, All files, Present files, Missing files.
- Scan states: Not scanned yet, Queued, Running, Completed, Cancelled, Failed, Interrupted, Available, Unavailable, Availability unknown.
- Library states: Loading your library, No committed files yet, A scan root is unavailable, No matching projects, Library results unavailable, Showing previous committed results.
- Projects states: Loading project details, No current saved project details, Nothing here yet, Project details could not be read safely, Partial coverage, Supported fields read, No verified count, Not set.
- Freshness (Board-adjacent, for reference only): Updating the board, Refresh failed, Newer scan, No completed scan yet, Refresh board. The Projects view reuses "No completed scan yet" where a scan gate applies and never invents a Board timestamp.

## Reviewing an implementation

1. Render the Library at `1280 × 800`, `1100 × 800`, `390 × 844`, and
   `320px` wide, plus `200%` text: toolbar, one populated page, one
   expanded record, scan status, and empty, error, stale, and unavailable
   states. Check both sides of the `66rem`, `48rem`, and `36rem`
   breakpoints for wrapping, overlap, and horizontal overflow.
2. Exercise a filtered miss, a snapshot change mid-pagination, a missing
   file, an unverified build, partial coverage, and a stopped worker.
3. Check keyboard order, skip link, route focus, focus after pagination and
   after Try again, visible labels on every control, `4.5:1` text contrast
   and `3:1` meaningful-graphics and focus contrast, reduced motion, and
   forced colors.
4. Prototype the Projects view with synthetic data only: long and
   bidirectional filenames, missing and changed files, null and zero
   progress-style values where analogous, and every Phase 6 placeholder
   section. Confirm the Library details expansion and the Projects view
   agree on the same saved facts for the same record.

## Open questions for the owner

1. Should the Projects view ship as a `/projects/{locationId}` route with
   deep links from Library records first, Board cards later, or both at
   once?
2. Should future sections (versions, dependencies, tasks, timeline, notes,
   artwork) appear as visible "Nothing here yet" placeholders in the first
   Projects slice, or stay hidden until their phase ships?
3. Is the `48rem` shell boundary with the `66rem` and `36rem` content
   steps the right shared grid, or should the Projects header introduce
   its own intermediate breakpoint?
