# Proposal 4 · One visual system and complete accessibility

**Owner decision record / 2026-12-16.** Gui settled DS-2, DS-6b, DS-7b,
DS-9, DS-10 and DS-12a/b. The DS-8b app icon and revised DS-8c wordmark
await Gui's visual sign-off.
Astra defines the delegated interactions and drawings below and in the
[system reference](../../design/fruitboard-design-system-reference.md).
The dated annotations override conflicting text in this earlier guide.
The original source table and line numbers are historical. Use component
names on the implementation head. No phase advances on design evidence.

**Owner DS-9 and DS-6b / 2026-12-16.** One dark theme on black. No light
mode, theme selector or automatic switching. Respect system forced colors.
One app window in v1, including playback, editing and recovery. Preserve
native system pickers. One restrained Teenage Engineering face, blueprint
alignment and 3D wireframe depth form each element together. No style switches,
separate layers, knobs, emoji or stock marks. English app copy only.

A producer should recognize the same file in Library, Project Detail and
Board, follow its saved readings, and get back to exactly where they left
off. The same buttons, type, focus and feedback must work in Plugins, Home,
Preferences and recovery screens. Use one design throughout.

## Borderless surfaces and action hierarchy

**2026-12-17, 13:01 BRT - Gui's verdict** - "Buttons look ugly and let's
remove all white lines." This is a proposed treatment for independent
review and Gui's decision. It supersedes the earlier paint instructions
in this guide, the visual sheet and the historical checklist. It does
not claim implementation, visual acceptance or audit closure.

Luna captured [main after #565](https://github.com/guilhermebmichelin-create/fruitboard/commit/8bdfbd128f6fb5d98d7f2a3ca6803ae890a9f628).
The four originals are in [capture commit 795c15c4](https://github.com/guilhermebmichelin-create/fruitboard/blob/795c15c446f9fa05bc058f6ffe149bdb301e184a/docs/review/visual-captures/pr565-nav-fix-capture-20261217/capture-provenance.txt).
The client, shared UI and these design documents were unchanged on
`b7a0ebc3`, the base of this specification.

| Before | Desktop | Compact | What draws the eye |
| --- | --- | --- | --- |
| Library | [1280 x 800](https://github.com/guilhermebmichelin-create/fruitboard/blob/795c15c446f9fa05bc058f6ffe149bdb301e184a/docs/review/visual-captures/pr565-nav-fix-capture-20261217/library-1280x800.png) | [400 x 844](https://github.com/guilhermebmichelin-create/fruitboard/blob/795c15c446f9fa05bc058f6ffe149bdb301e184a/docs/review/visual-captures/pr565-nav-fix-capture-20261217/library-400x844.png) | Nested light frames, long heading rule, corner brackets and a large orange setup link. The disabled Project explanation is faint and shortened on desktop. |
| Board | [1280 x 800](https://github.com/guilhermebmichelin-create/fruitboard/blob/795c15c446f9fa05bc058f6ffe149bdb301e184a/docs/review/visual-captures/pr565-nav-fix-capture-20261217/board-1280x800.png) | [400 x 844](https://github.com/guilhermebmichelin-create/fruitboard/blob/795c15c446f9fa05bc058f6ffe149bdb301e184a/docs/review/visual-captures/pr565-nav-fix-capture-20261217/board-400x844.png) | Two equal orange actions compete with each other. Light edges, tab hatching and a line above the timestamp divide an otherwise simple empty state. |

**"Remove all white lines" covers decorative lines, not focus indicators.**
Keep the 3px keyboard outline and its 2px clearance. Remove decorative
lines everywhere, including dark seams, tinted substitutes and details
visible only on hover. The eye should find the heading, the next action
and the current destination without following an outline.

Use [Section 3.1 of the token specification](../../design/fruitboard-design-system-reference.md#31-surfaces-and-signals)
and [Sections 4.3-4.4 for buttons and focus](../../design/fruitboard-design-system-reference.md#43-every-pressable-face).
In every element, combine a quiet Teenage Engineering face, blueprint
alignment of labels and readings, and wireframe 3D depth from the meeting
of solid planes. A panel meets its inset, a card sits above its lane, a
key has a cut corner. Use no decorative wire drawing. Preserve the single
dark theme, English copy, DS-8a colors and approved artwork.

### Surface migration

The before column records the effective #562/#565 treatment in
[shared tokens](../../../packages/ui/src/tokens.css) and
[client styles](../../../apps/client/src/styles.css), including late
overrides. Numbers are CSS pixels at a 16px root. The four shared widths
(`outline`, `standard`, `division`, `guide`) go from **1 / 1 / 0.5 / 0.5**
to **0 / 0 / 0 / 0** for decoration. Use the named planes in Section 3.1.

| Surface | Before | After |
| --- | --- | --- |
| Outer enclosure, bezel, screen, startup and recovery | Black and `#141416` inside 1px `#f0f0ea` frames, 2px transparent bezel allowance | Planes 0 and 2, 0px frames. Preserve the bezel allowance as space. Keep 26/20px enclosure, 14px bezel and 7px screen radii. |
| Sidebar, footer, compact header and bottom navigation | `#000000`, 0.5px `#353538` at rail end, footer start, header bottom and nav top | Rail/header `--color-sidebar #0b0b0d`, nav surround black, no divider. Keep 12px desktop gutter, 8px compact gap and safe-area space. Separate root status by 16px. |
| Desktop and compact tabs | `--face #202023`, 0.5px ink sides and top glint, dashed underside, white SVG hatch at 50%, 0.5px target ring | Rest `#202023`, hover `#353538`, press `#141416`, current `#353538`. Solid destination fin 5px full / 4px compact, current 10 / 8px. Preserve current fin through press. Replace ring with a reserved 9px slot, solid destination dot only when current. No border, hatch or projection outside the hit box. |
| Screen heading, Home, section dividers, lists, tables, metadata, history and footer rules | 0.5px ink or seam, 1px `#353538`, dashed divisions and inset bars | 0px. Keep heading on plane 2 with a section gap below. Use 8px between rows, 12px between groups, aligned columns and a named heading instead of a line. Preserve structural grouping in markup. |
| Panels, toolbars, empty/loading/error states, scan bar, Detail, Preferences, menus and dialogs | `#141416` or `#0b0b0d`, 1px ink or border and 0.5px masked joints | Group on `--panel #1a1a1d`, scan well and root rows `#0b0b0d`, floating surface `#202023`. No outline, bracket, corner tick or shadow. Keep error fill `#2a1512`, message `#ff8278` and named recovery. |
| Library strips, project cards, Board lanes, editors and drops | Card `#141416` with 1px ink, Board 1px frame and 0.5px dashed lane division, list separators 1px, 2px hover inset | Cards `--card #202023`, lanes `#0b0b0d`, 12px gaps, 10px card radius. No edge. Use a filled stage block with name and count. Hover the row label area on plane 5. Show moving source on plane 3 and eligible destination on plane 5 with explicit release text. Keep controls on dark recesses. |
| Primary buttons and links styled as actions | `--action #ff804d`, `#c34b1b` wall, `#ffab85` top -> `#ffc8ad` on hover, ink sides | Ivory `#d6d6cf` -> `#f0f0ea` -> `#b9b9b0` at rest/hover/press. Dark legend, 8px cut, no outline. |
| Secondary buttons, icon keys, rail, jumps, disclosures, chips, choices, paging, player and Board advance | `#202023` / `#45454b` / `#606067` prism, some inset or reverse hovers, 40% disabled | Slate `#686b75` -> `#516f91` -> `#9a9a94`, 4px cut. Shared selected `#b9b9b0` and disabled `#141416`. No reverse flash on advance. Use Sections 4.3-4.4 foregrounds and state precedence. |
| Search including Explorer, selects, textareas, note and numeric editors, switch and validation | Inset or surface, 1px secondary -> ink edge, some literal borders | No edge. Field and off track `#686b75`, field hover `#516f91`, text/placeholder and off thumb `#f0f0ea`. On track `#50daa0`, thumb `#141416`. Keep thumb position, label, native semantics and visible error text. |
| Tags, seals, status, scan and progress, Plugin usage, tempo, figures | 0.5px solid/dashed/open seals, 1px frames, track end caps, data guides | No decorative paint. Inset labels with explicit provenance, solid status shapes with text, spaced meter cells and inset tracks with numeric equivalents. Preserve real data, orange tempo reading with dark digits, icon strokes and meaningful status marks. No ornamental grids, scanlines, leaders or halos. |
| All scrollbars, including main, compact shell, nested lists, dialogs and textareas | Native dark WebView2 track, bright thumb and arrows. No app color token | Native geometry and width. Use the scrollbar tokens in [Section 3.1 of the reference](../../design/fruitboard-design-system-reference.md#31-surfaces-and-signals): `--scroll-track`, `--scroll-thumb`, `--scroll-thumb-hover` and `--scroll-thumb-drag`. No track edge, divider, corner line or thumb stroke. Resting thumb to track 3.70:1. Keep scrolling, arrows and system fallback where styling is unavailable. |
| Keyboard, skip link, main, route headings, fields and drawing links | `--focus #9dceff`, 3px solid, 2px offset, inset main | Unchanged. Keep dark background on both sides of the indicator, never truncate it. System Highlight and native boundaries in forced colors. |

Tab faces group the label and icon. Their dark perimeter carries no state
or control information. The solid fin identifies a destination even at
rest. Keep tab labels, painted icons and fin colors at full contrast.
Use the filled dot plus `aria-current` as the persistent cue. Disabled
Project has no fin, dot or motion. Use Section 4.4 disabled colors on both label
and reason. Allow the complete reason to wrap below the label at **both**
widths. Drop only optional subtitles. Keep #565's four desktop columns,
compact 2 x 2 with `plugins` on one line at 400px and navigation reachable
without covering main. Reflow to fewer columns before any clipping under
text enlargement. Apply this treatment to the existing routes. DS-2's six
destinations and contextual Detail remain the separate navigation target.

### Action priority

| Screen state | Primary | Supporting |
| --- | --- | --- |
| Library, no roots | `manage scan roots` | `scan status`, `preferences` |
| Board, no roots | `manage folders` | `open library`, `refresh board` |
| Home | `open library` | `manage folders` |
| Library, scannable root | The available scan action for the selected root | Other roots, verify, refresh, jumps and paging |
| Populated Board or Detail | None by default. An active editor can promote its save action | Repeated card actions, advance, open, cancel and disclosures |
| Preferences or recovery | The current setup step, active save or sole retry where available | Back, alternate exits and other row commands |

Never promote an unavailable action. A busy primary retains its place
until completion. Avoid changing tab order, link destinations or accessible
names to convey priority. Preserve all available actions.

### Narrow Library decision

**Separate overflow check. Removing strokes cannot fix missing text.**
In the 400 x 844 print the hyphen in `FLP-` is inside the right padding.
The bottom of the visible area cuts across the card while the vertical
thumb is near the top. The desktop print and
[LibraryPage](../../../apps/client/src/library/LibraryPage.tsx) contain
`FLP-named files.` and the rest of the paragraph. The card already grows
with its content and permits wrapping anywhere. The screen clips its
scrolling `.main-content` at the viewport. This looks like a normal wrap
at the hyphen followed by content below the fold. A still cannot prove
the continuation is reachable.

On Luna capture the initial position and then scroll within main to show
`named files.` through `published here.` and `manage scan roots`. Tab to
the action and back. Verify the entire paragraph and focus ring are
reachable without horizontal scroll or nav overlap at 400 x 844, 320px
and 200% text. If any content remains inaccessible, fix wrapping/overflow
separately in the layout. Allow the grid child to shrink to zero minimum
inline size, wrap long tokens, let the card grow and remove local height
caps, clamps or clipping. Retain vertical scrolling on main. Do not trim
the sentence or shrink type to fit the first viewport.

### Acceptance for this revision

- Compare the four exact empty states above plus the populated and failure
  matrix in [Section 7](#7-luna-evidence-and-delivery-gates). Check all routes,
  hover, held, selected, focus, disabled, busy, error and drag. Inspect
  actual computed paint, including pseudo-elements, masks, inline SVG
  backgrounds and native scrollbar fallback. Fail any remaining decorative
  rule, including one shown only at a breakpoint.
- Update the expectations that pin the old widths, joints and prism
  treatments in shell, Board and shared policy tests. Cover the new
  state pairs, the disabled reason, one primary maximum and the scroll
  regression. Keep the route, keyboard and reading-order checks.
- Apply [DS-10](#6-step-5--close-all-19-accessibility-findings) on the
  implementation head. Measure focus, boundaries, text and meaningful
  shapes against actual neighbors. Check forced colors, reduced motion,
  rendered axe, keyboard and installed WebView2/NVDA. This document
  supplies design values only. Gui reviews Luna's new captures separately.

## 1. Start from main after #502

This is an implementation guide. No interface change or rendered test result
ships here. Use the five steps below in order, in small revertible changes.
Run each step's checks on its actual head. Complete the accessibility work
as each component changes, then close the audit across the assembled app in
step 5.

**Source key.** Unmarked line numbers refer to
[main at 81c6316f](https://github.com/guilhermebmichelin-create/fruitboard/tree/81c6316fab907aaaf2dc7434a38bd4d0395a81f8),
including #488, #496 and #501. **P** marks lines in the inspected
[#502 tree at b0881c07](https://github.com/guilhermebmichelin-create/fruitboard/tree/b0881c07c1ba7e5d5114edae9f6cf8bb7720615e),
already based on that main. Treat P as a preview. Fetch main after
[#502](https://github.com/guilhermebmichelin-create/fruitboard/pull/502)
lands, record the integration SHA, compare the eight changed client files
against P and relocate references by component name. Branch from that main.
A squash can change the SHA. Verify the resulting files and tests.

Paths start at [apps/client/src](../../../apps/client/src/) unless rooted
at the repository. Below, **Library** means `library/LibraryPage.tsx`,
**Detail** means `project-detail/ProjectDetailPage.tsx`, **Board** means
`board/BoardPage.tsx` and **CSS** means `styles.css`. Other bare Library
component filenames are in `library/`.

| Boundary | Implementation consequence |
| --- | --- |
| Independent of #502 | Shell, routes and return state, shared tokens, type, control primitives, icon inventory, Home, Preferences, Library, Explorer, Board lane layout and their local audit fixes can be prepared independently. Use the integrated base for delivery. |
| Already on main | Preserve #501's file and location binding, one Library link for a populated ID, same-file refresh handling, Board alias counts and rereads. See Library:1872-1926, Detail:132-245,292-371,469-549 and Board:350-499,526-607. Test these again after changing navigation. |
| Requires the landed #502 code | Style and test real note, dependency, sample-check, task and merged history states on Detail. Migrate both consumers of the extracted checklist and paged reader together. Recheck Board disclosure IDs, icons, focus and announcements on the new components. Discard the literal empties at Detail:1323-1339 and the old inline checklist at Board:2489-2978 as edit targets. |
| Requires integration proof | Shared strip parity, cross-screen Back, delayed operations, two locations, final axe, keyboard, screen-reader and populated Luna evidence all use post-#502 main plus the implementation changes. Neither PR's earlier green checks prove these. |

**How to resolve differences between references.** Use the
[#495 specification](../../design/fruitboard-design-system-reference.md)
for materials, dimensions, type, controls and pictograms. Compare the
[HTML sheet](../../design/fruitboard-visual-reference.html) at 657–815,
1088–1145, 1865–2089 and 2695–2841 for appearance and motion. Its sample
records, simulated scans and concept captions are illustrations. Use the
[#478 Board design](../board-visual-proposal/README.md) and
[#484 guidance](../../399-board-implementation-guidance.md) for operational
behavior, the [Detail design](../project-detail-design/README.md) for the
workspace, and [#489](../responsive-states/README.md) for state coverage.
The specific choices below reconcile older graphite, icon, navigation and
layout instructions. Keep [#490 artwork](../project-artwork-design/README.md)
separate. The [roadmap](../../../ROADMAP.md#phase-gates) governs scope.

## 2. Step 1 · Shell, navigation and surfaces

**Owner DS-2 and RL-1 / 2026-12-16.** The navigation rows and four-tab
geometry below are superseded. Use six rectangular destination links in
order, **Library, Home, Plugin, Board, Preferences, Releases/Albums**.
Use the [fin and route mapping](../../design/fruitboard-design-system-reference.md#71-index-tabs).
Keep the existing Plugin subview as a route target with its root context.
Project Detail opens from its referring item with Back, never as tab seven.
Keep the root and connection summary in the header. Retire the duplicate
rail, Home brand link and separate setup key as global navigation.

**DS-3b / Astra, 2026-12-16.** Use the viewport for navigation placement
and the measured space inside the shell for fit.

- At exactly 48rem and above, place the one navigation landmark before main,
  full faces at least 58px high. Start with six across where the content
  width fits (target 72rem). Otherwise use three per row, then two, then one.
  At 768px with default text expect three by two. At 900px keep that layout.
- Below 48rem move the same ordered links after main, in reading and visual
  order. Use a normal-flow footer with safe-area padding, compact faces and
  48px minimum hit areas. Use two per row or one below 22rem. Reserve no
  fixed overlay. Keep a skip-to-navigation link before long lists.
- Recheck the widest label with loaded fonts, icon, fin, internal spacing
  and focus clearance. Wrap whole words before forcing a break. Drop the
  decorative subtitle first on compact faces. Fall back to fewer columns at
  any width if needed. Never shrink type, truncate or scroll sideways.
  Preserve the focused destination by ID on resize. Keep one focus stop
  per destination. Test 767/768/769px, 200% text and long labels. The Board
  grid still follows its own container widths in step 3.

**DS-6a / Astra, 2026-12-16.** Keep the 900x600 launch size. Set a desktop
minimum of **640x480 logical client pixels** in the future host change.
This keeps two compact controls side by side with vertical room for a
heading, one card and its actions. Allow vertical scroll, including dialogs.
There is no host minimum in the current build. Never set a CSS body minimum.
The host floor does not excuse reflow failures under scaling or at phone
widths. Test the floor, launch size, 1280x800, 390x844, 320px and 200% text
alongside step 7. Include a 305px usable width after a scrollbar. Verify
access to Back, focused input and save with the on-screen keyboard open.

**DS-3a and DS-8a/c / Astra, 2026-12-16.** Use the new static lockup,
contrast pairs and palette in reference sections 3 and 9. No screw, grille
or chassis shortcut bank. Place each action beside its scope.

Start in [tokens.css](../../../packages/ui/src/tokens.css) and
[FruitboardApp](../../../apps/client/src/app/FruitboardApp.tsx). Change the
shared palette and all foreground/background pairs together. Keep light ink
on dark surfaces and switch to dark labels and glyphs on bright keys.

| Current source and gap | Target treatment |
| --- | --- |
| `packages/ui/src/tokens.css:2-19,33-96`, CSS:46-108,169-328,348-375. Dark scheme, graphite plane, mint accent, soft navigation shadow, 12rem sidebar. | Use the opaque planes and placement rules in Section 3.1. Keep `color-scheme: dark`. |
| CSS:94-145,175-318,1415-1524,4816-4859. Header sits outside main, narrow navigation follows the content visually and precedes it in the DOM. | Use the 4px grid, 26px enclosure, 14px bezel, 7px screen and 13px modules. Put the DS-8c wordmark and green `fb-01` suffix by real connection text and version. Use a section gap, left title, secondary metadata and trailing status. Keep one scrolling content area, 72rem cap and 44rem prose limit. |
| `app/navigation.ts:13-70`, `app/router.tsx:29-62`, `app/FruitboardApp.tsx:119-164`. Home, Library, Board and Preferences only. Project borrows Board identity. | Use the six rectangular links and fin colors in §7.1 of the reference. Keep Detail contextual. Preserve startup choices and hash routing. Keep one set of focusable destinations. |
| Library:1133-1155,1474-1486, `PluginExplorerPanel.tsx:13-69`. Explorer is a collapsed, root-scoped panel. Detail requires an ID. | Recommended mapping for the existing routes: Plugins opens the same Explorer expanded in a Library subview (e.g. `#/library?view=plugins`), focusing its heading. Reuse the selected root and snapshot, preserve the Library return entry, offer root selection or setup when absent. The Library jump uses this same path. Mark only Plugins current there. Project reopens the selected file and location. Until selection, show a disabled tab with “choose a project in library or board”. Never guess the first file. |
| `app/FruitboardApp.tsx:18-80,110-164`, Detail:622-635, Library:244-269,438-521,831-855. Two headings on Detail, local list state disappears on departure. | Put one focusable `h1` inside `main`, name main with it, update document title and focus the heading on forward navigation. On ready Detail use the selected filename. Keep the skip link first. Provide a shallow Back key in Detail and Preferences. Preserve originating history entry, root, view, query, filters, sort, cursor stack, snapshot, location, scroll and focus in session memory, including Board lane/card context. |
| `app/pages.tsx:18-59,77-97`, CSS:382-517. Separate Home cards and generic error panel. `app/StartupRouter.tsx:119-169`, `app/AppErrorBoundary.tsx:11-27`, CSS:519-587. | Join Home's folder setup and inspection guidance on one panel with one primary Library action and secondary manage-folders key. Replace foundation wording with a plain unknown-page explanation and Home link. Startup loading, connection unavailable, startup retry/Home and fatal restart instructions use static panels with a clear heading, text and the actual available recovery actions. |

**Navigation geometry.** At ≥48rem use the four full rectangular tabs
across the screen head. Keep the 158px rail for Home, setup and root
status, with 44px shallow keys, selected current state and last scan when
known. Wrap the tabs before squeezing labels. This splits the sheet's two
navigation examples so no destination has duplicate tab stops. Below 48rem use the
bottom navigation after main in both visual and DOM order, including safe
area padding. At ≤680px use a 20px enclosure, two tabs per row, compact
faces with 48px hit areas and no rail footer. Allow growth and wrapping at
200%. Use link semantics and `aria-current="page"` for routes. Reserve
`aria-pressed` for true toggles. No knobs or rotary navigation.

**Return rule.** On Back, restore the matching committed page before
scrolling and focusing the original link by location. Avoid an intervening
route focus jump. If the snapshot changed, restart pagination, keep valid
filters, announce why and focus the results or empty heading if the
original row is absent. Fall back to Library for a direct Detail entry
without an in-app origin. Never persist paths, drafts or searches in URLs.

**Pass.** Compare populated shell captures at both Luna widths in section 7.
Tab from Skip through each layout, resize through 767/768/769px and test
each route, startup choice, unknown URL, direct Detail, no selection, no
root and both connection outcomes. Back from the second location restores
the correct row and query. One current destination and one primary heading
are announced, with no focus loss on resize.

## 3. Step 2 · Lighter typography and English copy

**DS-1 / Astra, 2026-12-16.** The [font check](../../design/fruitboard-design-system-reference.md#5-typography-and-copy)
confirms OFL 1.1 bundling permission with conditions. The earlier request
below now applies to exact binary provenance, notices, installed rendering
and Gui's distribution approval. Keep local fallbacks until checked.

Replace the Segoe/Cascadia stacks and 600/720 defaults at
`packages/ui/src/tokens.css:4-19`. Remove competing weights and uppercase
rules at CSS:70-91,197-208,251-260,309-328,1144-1171,2252-2266,3209-3223,
3284-3301,3432-3466,3875-3890,3945-3966,4064-4072. Use rem equivalents
at a 16px root. Define sizes by role, including native form controls.

| Role | Family and size/weight in CSS pixels |
| --- | --- |
| Screen, panel, lane, project, Board card | Archivo 34–52/500, 19/500, 16/500, 17/550, 14.5/550 |
| Body, input, action, chip, tab | Archivo 14/400, 14.5/500, 13.5/550, 12.5/550, 15/550 |
| Fact, wordmark, figure title | Archivo 23/500, 22/450, 21/450 |
| Tempo, row readings, paths/counts, seals/units | IBM Plex Mono 76/400, 15/500, 12.5/400–500, 10–11/500 with tabular figures |

Follow §5 tracking and line heights (0.95 large titles, 1.5 body). Use
Archivo 300–600 with Helvetica Neue, Helvetica, Arial, sans-serif fallback
and IBM Plex Mono 400/500 with ui-monospace, Menlo, monospace fallback.
Confirm licensing and bundling with the owner before distributing fonts.
Use local fallbacks meanwhile, no remote requests or synthetic bold.
Record the actual faces rendered. Fallback captures leave font fidelity open.

Use lowercase English for app-authored headings and controls. Keep proper
names, FL Studio, technical abbreviations and the five stage spellings.
Include placeholders, titles, tooltips, validation, accessible names and
live messages. Preserve user-entered text, saved plugin names and filenames
verbatim in wrapping `bdi`. No app-authored Portuguese or emoji.

Consolidate `board/contracts.ts:24-57,209-244` into one stage display helper
and one optional Detail declaration. Keep exact legacy seed matching and
custom names. Replace the divergent Sketch fallback at
`packages/ui/src/library-projects-tokens.css:5-10` and raw aliases at
CSS:3174-3188,4694-4718 with the Board roles at CSS:2076-2094. Use
`builtInKey`, never rank or display name. Preserve **Idea #f2b705,
Sketch #8dbbff, Arrangement #ff4d00, Mix #35d07f, Finalized #b7aaff**.
Custom stages use a neutral marker. Pair every color with ink text and an
identifiable solid shape. Disambiguate repeated names by position as in
`board/BoardSettings.tsx:228-239` across Board:1021-1026,1164-1175,
1749-1755,1790-1793 and P Detail:645-651,723-732.

**Pass.** Compare the same populated screens at 100% and 200% after
fonts settle and with fallback forced. Check computed weights, aligned
digits, whole units, duplicate and renamed stages, long bidirectional
names and extensions. Review visible and spoken copy, including errors.
No clipping, text shrinking, missing seals or page-width scrolling.

## 4. Step 3 · Shared controls and screen inventory

### Build the controls once

**DS-4 / Astra, 2026-12-16.** Prefer visible labels, native fields and
persistent inline status. Give transient surfaces the same cut corner
and solid return as their trigger. Keep them inside the viewport with
5px focus clearance. Never obscure the focused control.

| Surface | Open and operate | Close, announce and recover |
| --- | --- | --- |
| Tooltip | Use for supplementary hints only. Show on focus immediately or after 500ms hover. Connect with `aria-describedby` and `role="tooltip"`. No interactive content. Provide the same hint inline on touch. | Remain while trigger or hint is hovered or trigger focused. Escape dismisses without moving focus or reopening until re-entry. |
| Context menu | Duplicate visible actions only. Open by right click, Menu key, Shift+F10 or the labeled actions button. Never require a long press. Anchor to the item. Use a named menu, expanded trigger, focus first enabled action, arrows, Home/End and Enter/Space. | Escape restores trigger. Tab exits in document order. Outside click honors the clicked target. On selection follow the action's focus rule. If the item vanished use the next item or section heading. Preserve native text editing menus. |
| Confirmation | Keep ordinary delete confirmation inline with consequence and cancel. For unavoidable blocking decisions use a named in-window modal dialog, describe impact, make the rest inert, focus cancel and contain Tab/Shift+Tab. | Escape cancels, no destructive outside dismissal. Return to initiator or next surviving item. Leave errors and retry visible in context. |
| Toast | Optional duplicate of durable, low-risk success only. One at a time in a reserved status slot, 6 seconds, pause on hover, focus or hidden window. Provide dismiss. No required action or undo on a timer. | Announce once through the persistent polite status, never steal focus. Coalesce repeats, dismiss on Escape when active. Keep failures inline with recovery and announce urgent failures once. |

**DS-5 / Astra, 2026-12-16.** Put a labeled `keyboard guide` disclosure
in Preferences with a contextual link from each workspace. Open to the
originating section, focus its heading and restore the trigger on Back.
Group by navigation, current surface and editing. Pair each action and
scope with a static mono `kbd` key face per reference 7.5 and a short
condition such as "while a stage selector is focused". Show Tab and
Shift+Tab traversal, native activation, arrow selection and Escape where
implemented. Wrap key groups into a single column on narrow screens.

Use one typed client command inventory for implemented shortcuts, handlers,
scope, enabled conditions, display strings and `aria-keyshortcuts`. Derive
the guide and hints from it. Keep native control behavior with the control
and cover its help text in keyboard tests. Reject conflicting bindings in
the same scope. Ignore composing input, editable fields and native key use.
The sheet's 1-4 keys are demo-only. Do not invent global number keys.
Test every listed binding and fail on a documented command with no handler.

Replace the flat variants together at CSS:329-346,588-676,727-757,
1275-1328,1672-1689,1764-1776,2599-2625,2704-2806,2843-2863,2930-2948,
3038-3119,3602-3627,3656-3783. Remove superseded overrides, including
pseudo-elements at CSS:3467-3557 that would draw a second corner.

Use the [surface migration](#surface-migration) and
[action priority](#action-priority) for **all** controls, including
compact keys and links styled as buttons. Measure the entire rendered
label at the widest state. See Section 4.4 for the 56px plus label icon-key
budget and the independent 5px focus clearance.

### Share the project strip before styling the screens

Library:1872-1918 shows size/date, P Detail:632-684 shows file and stage,
and Board:1540-1587 shows BPM and FL time. Use one ordered presentation
model and one component with row, expanded and folded layouts. Read
**filtered list index (Library only) → filename and location → base tempo
→ channels → patterns → mixer inserts → presence**. Keep extension, root
or folder for duplicates, and whole value/unit/seal groups. Wrap groups
under the name on narrow surfaces. Presence is a separate file observation.

- `library/contracts.ts:164-217` has no compact musical facts.
  `board/contracts.ts:59-78` has BPM and time in FL Studio only. Use
  `library/projectDetails.ts:29-114,541-594` and
  `ProjectDetailsSections.tsx:68-148` for field meanings. An insert count
  says nothing about routing. Time in FL Studio is separate from duration.
- For parity, isolate a bounded read-only projection of **already saved**
  values plus field evidence into the existing page/Board reads. Review
  `apps/desktop/src-tauri/src/foundation/scan_console.rs:182-195,945-961`
  and `apps/desktop/src-tauri/src/foundation/board.rs:156-175,241-260`,
  then validate optional fields in `library/native.ts:499-555` and
  `board/contracts.ts:353-400`. Keep snapshot, root, location and
  fingerprint checks, cursor bounds and per-lane limits. Test old and
  malformed payloads, stale facts, two aliases, and bounded query counts.
  No per-row Detail fetches, fresh parsing or new persistence. An absent
  projection is an explicit parity gap until tested with populated data.
- Label direct saved values `extracted`, calculations `inferred` and
  missing evidence `unverified`. Preserve partial, unsupported,
  unverified-build and manual labels. Never upgrade an unknown to zero
  or give manual data an extracted label. Use 10px mono seals on an
  inset fill with 4px radius and 4px side padding. Keep accessible long names for units.

### Home activity

**LP-4 / Astra, 2026-12-16. Home activity.** Put a single read-only
`activity` section under Home's setup and resume actions. Default to all
accessible local projects across roots, with optional root and project
filters and `all / activity / journal` choices. Show scope, matched total
when known, clear and refresh. This does not change Library's root scope.
Keep Board history and Detail's merged project timeline.

1. Group by local date, newest first. Show time with zone, project link,
   distinguishing root-relative location, source label and a short event
   sentence or plain journal excerpt marked edited when applicable. Example
   row at 10:42 UTC, `night bus.flp / demos / stage changed / Sketch to Mix`.
   Stack those fields in order on narrow screens. Expand text in place.
   Open the source timeline at the entry, then restore Home's query, page,
   scroll and focus on Back. An unavailable project keeps a readable row
   with a reason and no broken action.
2. Page a single merged read in groups of up to 50 using timestamp, source
   kind and stable entry ID as a tie-breaker. Deduplicate by source and ID
   across aliases. Show the current journal revision once at its original
   date. Keep revisions in Detail. No per-card fetches, invented events,
   parser diagnostics or personal paths in URLs. Surface partial coverage.
3. Offer newer and older pages. New arrivals offer `show new entries`
   without shifting the reader. Announce results on commit. Keep stale rows
   during refresh with retry. Distinguish initial loading, setup with no
   roots, no activity yet, no matches with clear, disconnected and failed
   reads. Keep edits in their existing project context.

### Library and inline inspection

| Source and gap | Target treatment and behavior to preserve |
| --- | --- |
| Library:1121-1238,1474-1514,1552-1648,1686-1846, CSS:3577-3689,4244-4364. Scan information follows results and Explorer. | Head with root, page count and presence legend. Bring the selected root's scan summary and action into an inset plane before search. Keep a jump to all root statuses. Preserve queued/running/cancel/retry, observed counters, publication and last outcome. Use 18 segments, 14px high, 3px gaps only for known progress. Unknown total stays indeterminate with real counters. Never infer completion from elapsed time. |
| Library:1162-1238,1403-1472,1849-1926, CSS:3824-3983,4550-4564,4816-5057. Selects, separate identity and sparse fact cells. | Keep root, search, all/present/missing chips and five existing sorts. Use 4/2/1 tracks through 66/36rem, stacking earlier when the narrow shell needs it. Align 58px minimum strips with 8px gaps, 13px index, 11.5px path/size/date, right-aligned readings and explicit presence. Give the strip exactly one `open project` link when the ID exists. Keep inline Details as a sibling control outside the link. Page/range, root, cursor explanation and previous/next stay visible. |
| `ProjectDetailsPanel.tsx:103-196`, `ProjectOpenActions.tsx:21-72`, `ProjectDetailsSections.tsx:68-168,206-260`, CSS:3983-4243. Local badges and disclosures differ from Detail. | Keep refresh, safe open, analysis and saved detail groups until routed parity. Use the shared fact group, seals, spaced disclosures and verification keys. Preserve saved dates, channels, patterns/notes, automation, inserts and references with coverage and paging. No future-section placeholder copy. |
| Library:184-235,1041-1056,1241-1401,1565-1628, CSS:4370-4606. Several independent state panels. | Use one static state panel with 19px title, 15px explanation and next action. Distinguish no adapter/disabled build, loading, no roots, no committed rows, unavailable root, filtered miss, read failure, stale list, disconnected updates and stopped worker. Keep committed rows during refresh failure, retain filters and expose clear/retry/setup as applicable. |

### Routed Project Detail after #502

**Owner DS-12b / 2026-12-16.** Replace the combined not-found treatment.
Focus the state heading on route entry, describe what happened once and
never echo an untrusted ID. Cover both direct links and in-app navigation.

| Condition | Heading and explanation | Actions |
| --- | --- | --- |
| Absent route segment, empty or malformed ID | `invalid project link` / `this link needs a valid project ID.` Reject before a project read. | `back` when there is an origin, plus `open library` to choose again |
| Valid ID, authoritative lookup finds no project, including unknown or deleted | `project not found` / `this project is no longer available here.` Do not infer deletion. | `back to board`, `back to activity` or other named origin when known, plus `open library` |

A known project with a missing file keeps its Detail and presence state.
A failed or disconnected lookup retains the corresponding error and retry.
Never display stale data from a different ID.

| Source and gap | Target treatment and behavior to preserve |
| --- | --- |
| P Detail:142-179,262-310,365-405,452-551,632-805, CSS:3153-3306. Small separate panels, generic title and no return key. | Back, selected filename and permitted root-relative path, strip, position/stage, presence per location, manual progress, open actions, freshness, wrapping shortcuts. Keep the eligibility reason beside both open keys. Show stale Board/scan UTC times, partial coverage and retry. Keep loading, disconnected, missing ID, failed read and retained same-file refresh distinct. No guessed paths or prior file actions. |
| P Detail:409-450,810-950,960-1156, CSS:3307-3310. No linked count destinations. The manual note uses an extracted badge class. | Keep Metadata, Versions, Dependencies, Tasks, Timeline in order. Use 16 x 20px section padding, aligned figure labels, 40px rows. Inside Metadata build **02a** orange tempo with 76px mono digits, 13px corners and no outline or shadow beside a shared fact group. Give manual stage, progress and note their own treatment and retry independent of analysis. |
| P Detail:1061-1089,1241-1454 and `ProjectDetailsSections.tsx:99-168`. Saved groups are richer inline. | Reuse saved channels **02b**, patterns/notes **02c**, samples **02d** and plugins plus inserts **02e** under their relevant sections. Add shallow count links to 02b/02c/02e. Open the group, scroll and focus its heading without changing the route. Highlight both figure numbers on hover/focus. Use black figures for genuine data with real data marks, yellow figure numbers and a text equivalent. No fabricated pattern, chart or waveform. |
| P Detail:1177-1238,1241-1454, CSS:3311-3343. “Versions” lists file locations and claims no pending suggestions. | Show the current location, full distinguishing relative path, presence and temporary selection explicitly. Remove unsupported suggestion claims. Separate unavailable, verified empty and populated dependencies. Show saved reference counts, provenance, basename and reference form, with explicit sample check/cancel/retry. Keep directories out of sample labels. |
| P Detail:1456-1646, P `board/ProjectTaskChecklist.tsx:60-90,297-569`, P `board/usePagedTimeline.ts:28-103`, CSS:2626-2695,2843-2892,3344-3360. Shared controls inherit card styling. | Give checklist and history shared section rows. Pair only at ≥60.75rem of available Detail width when both fit. Stack tasks first otherwise. Preserve add/edit, reorder, completion, due date, delete confirmation, failed drafts and real summary. Keep newest-first journal/activity merge, edited marks, older-page retry and truncation. Show counts only after successful reads. |
| `ProjectsView.tsx:114-163,300-481`, CSS:4608-4815. Separate review workspace. | Transfer useful missing/changed-file reasons, retained authorized facts and retry behavior to the routed view. Keep one production destination. Do not route the harness or treat its screenshots as Detail evidence. |

### Board

**BW-4 / owner paging requirement and Astra design, 2026-12-16.** Keep
the native limit of 100 per lane per read. Replace the listed-only ceiling
below with independent previous and next pages. Every card must be reachable
with filters cleared. Filtering also searches the full eligible set before
paging. The current truncated snapshot alone cannot provide this contract.

- Put a named pager directly under each lane header. Repeat navigation at
  the end of long pages. Show `1-100 of 132`, then `101-132 of 132`.
  With filters show `1-12 of 12 matches / 132 total`. Never derive counts
  from the current page. Disable unavailable directions. Hide paging when
  there is only one page. Keep empty lanes available for drops.
- Request a stable order with a unique identity tie-breaker and opaque
  per-lane continuation bound to scope, query, sort and snapshot. Keep
  previous cursors in session. Replace the page, never append indefinitely.
  Keep other lanes and filters in place. Reset on changed criteria. Restore
  cursors, scroll and focus on Back while valid.
- During a read retain committed cards, mark the lane busy and block repeat
  paging. Commit only the latest matching response. Focus the lane heading
  and announce the range on success. On failure leave the range unchanged
  and focus inline retry. If the snapshot expires, announce the reset and
  reread from page one. If the last page empties, return to the last valid
  page when possible. Distinguish zero cards from no matches.
- After a move, reread affected counts and pages. Never guess the new rank.
  Announce when the moved card is on another page or excluded by a filter.
  Test 0, 1, 100, 101, 132 and 201 records, tied sorts, a match only on
  page three, backtracking, invalidation and a late failure.

**BW-5 / owner input split and Astra interaction, 2026-12-16.** Move
one card between stages. No lane drag, multi-card move or rank change.
Desktop supports mouse/pen drag and touch drag. Below 48rem and on phones,
drag is touch-only. Keep buttons and the selector usable by all inputs.

1. Show a dedicated `move` handle with the [card drawing](../../design/icons/move.svg)
   and a 48px square target. Name the project and current lane. Keep edit,
   links and inputs separate. Tap or Enter/Space focuses the stage selector.
   The card body scrolls normally. Limit gesture capture and suppression of
   native panning to the handle. Avoid a long-press menu on that handle.
2. Start desktop pointer drag after 6px travel. For touch, hold the handle
   300ms within 8px, then drag with pointer capture. Show `hold to move`
   and a filling block during the hold. Early excess travel cancels without
   a click. On lift show the card label above the finger, recessed source
   plane and `moving {project}`. Keep the original slot and counts steady.
3. Accept the entire eligible lane, including its empty body. On narrow
   screens pin a temporary in-window list of ranked stage targets above
   the bottom safe area, with 48px rows, scrollable within half the visible
   height. Disambiguate identical names by position. Hit-test the finger
   against the exposed row or lane. Scroll that list or the Board near a
   32px edge and stop on exit. Keep the current stage and blocked stages
   visibly unavailable. Show a filled destination and `release to move to {stage}`
   on the active target, Highlight in forced colors.
4. Release over a valid destination sends one existing stage command.
   Release elsewhere, Escape, pointer cancellation, lost capture before
   drop, a second touch or layout/route change cancels without a write.
   Suppress the synthetic post-drag click. On failure restore the source,
   focus and counts with retry. On success restore focus to the card when
   visible or the destination heading otherwise. Announce start, changed
   target, cancellation and committed result once each, never every pixel.
5. Keep Advance and the native move-anywhere selector visible, with an
   explicit apply action for a selected destination. Preserve terminal
   open-project behavior. Use the same validation and rollback for all
   paths. Reduced motion removes lifting animation and smooth scrolling.
   Check tap, scroll, hold, edge scroll, cancellation, empty stage, off-page
   move and keyboard equivalence on real touch and installed desktop.

| Source and gap | Target treatment and behavior to preserve |
| --- | --- |
| Board:969-1182,1320-1426, CSS:2448-2558,2894-2956. Page-specific toolbar, shortcuts and retry. | Keep labeled search/status at 2:1 when wide, then stage, tags, sort, direction and favorite controls. Wrap all fields. Put counts, clear, listed-only limit and freshness directly below. Preserve filtered miss, UTC precision, partial coverage, failed refresh and retry. Keep the delivered Board free of concept labels. |
| Board:1180-1255, CSS:2069-2184,2252-2266. Separate thin lane boxes. | Space ranked inset lanes 12px apart. Keep a 12px solid stage block, two-digit position, ink name, mono exact total or listed/total. Use a 300px minimum for populated runs, 80px empty body for a drop target. Retain #488's 1/2/3/5 tracks at container widths below 24, then >=24/36.25/60.75rem. This preserves the tested width budget over the sheet's generic viewport example. |
| Board:1539-1763,1840-1935, CSS:2252-2369,2599-2788. Flat cards, six-pixel cells and local editors. | Use 10px radius, raised card plane, folded strip and 11px mono FL time. Use ten 8px progress cells with 2px gaps, no peak hold. Null gets "not set", zero ten inactive cells, 43% four filled, 100% ten filled. Keep exact accessible percent, keyboard stage selector, progress validation, rating, priority, disposition, favorite and tags. |
| P Board:1753-1830,1940-2074,2096-2460,2490-2521, P `board/TimelineSection.tsx:29-117`, CSS:2376-2447,2559-2598. Terminal cards expose two destinations. | Terminal or no successor gets one full-width `open project` with the initiating location and existing focus hook. Otherwise keep `advance to {actual next stage}` and a secondary project link. Preserve note, journal, revisions, tasks and history disclosures with shared shallow keys. Keep full-column drops, stationary counts, recessed source, filled destination with release text, rollback and bounded reread. |

### Releases and albums

**RL-1 / owner destination and Astra design, 2026-12-16.** Releases/Albums
is tab 06. Give it a dedicated index and in-window detail. The
[Phase 8 decisions](../phase8-grouping-release-rules/README.md#10-owner-decisions-2026-12-15)
govern membership, ordering, archive, versions and readiness.

1. **Index.** Start with active albums, search, an explicit archived view
   and `new album`. Show a spaced row with available cover, title, track
   count, readiness and blockers. No invented art or zero counts on failure.
   Empty offers creation, no matches offers clear, offline explains limits,
   failed reads offer retry. Retain marked stale results during refresh.
2. **Create and edit.** Open a short named form with title, save and cancel.
   Return to the new album after save. Preserve edits and field errors on
   failure. Keep release notes and cover in the album header, with pick,
   replace and guarded remove. Report validation next to the cover. Keep the
   old local copy until replacement succeeds. Project artwork stays separate.
   Use the approved metadata and image rules when those contracts land.
3. **Sequence.** Below Back and the header, show ordered tracks with position,
   song, chosen album version, version count, stage, `has audio` and readiness
   reason. One row per song. Open Project Detail for version breakdown and
   user selection. Link back from its album info. Album flags support multiple
   memberships. Add at the end, remove membership only, reorder with move up
   and down. Announce position and retain row focus. On narrow screens stack
   fields in reading order. Preserve index query and focus on return.
4. **Readiness.** Display the derived result and blockers, with no manual
   completion toggle. Only Finalized qualifies. Zero tracks and all archived
   are not ready. Archived members remain labeled and never count as ready.
   Album archive never archives projects. Keep audio separate by default.
   Do not infer current or final from date. **Owner call if unresolved in
   P8-D7** is whether the optional audio requirement applies per album or
   globally. Show the effective rule here and leave its scope unset until
   confirmed. No new metadata, conversion, publishing or sync policy follows
   from this layout.

### Plugins and Preferences

The original Plugin and Preferences table follows. Its figure numbers
identify specimens, independent of the six route indices.

| Source and gap | Target treatment and behavior to preserve |
| --- | --- |
| `PluginExplorerPanel.tsx:28-69,102-135,148-226,229-274,294-360`, CSS:1665-1729. Text-only groups inside Library. | Use **04a - usage** from the selected root's saved groups. Keep search, refresh and coverage visible. For each group use a 150px name column, 18px inset track and 12.5px mono matching-entry count. Scale by the same root's current saved entry count, label the denominator, omit bars with no denominator. Cycle Library, action, presence and warning fills with matching counts. Stack name, bar and number on narrow screens. |
| Same Explorer and `ProjectPlugins.tsx:41-101`. Matching entries and reference totals differ. | Retain separate reference counts, saved class/vendor, unnamed references, coverage gaps, disclosure, inline inspection and incremental lists. Show distinct loading, disabled, empty, no matches, refresh failure and over-budget states. Never show partial totals on a limited response. No Phase 9 histogram. |
| `app/pages.tsx:61-74`, `app/ScanRootsManager.tsx:241-308,316-485,490-534`, CSS:677-770. Independent root cards and bare checkbox. | Show Preferences inside the bezel with Back. Give each root one inset row, folder pictogram, name, 11.5px mono path/mode/status and a count only if known. Use a named 54 x 30px switch, 22px thumb, a single toggle per activation. Preserve rename, remove/keep, onboarding, local add and experimental virtual-drive explanation. Include Section 8.11's local-file safety note. |
| `app/StartupViewPreference.tsx:14-19,111-208`, `board/BoardSettings.tsx:182-209,427-493,526-573,580-724`, CSS:588-676,2807-2841. Plain select and ad hoc stage forms. | Use a single-choice startup field with the existing four values and explicit save. Use joined stage rows with rank, name, terminal status, reorder, rename, add, guarded delete and replacement. Retain loading, disconnected, retry, validation and confirmation states, with visible reasons and distinct labels. |

**Pass.** Compare populated, expanded, busy, disabled, focused and failed
states at both widths. Cover the filename and compare the remaining strip
readings and seals for the same file in all three places. Verify Back,
all count jumps, inline inspection, both native open eligibility states,
keyboard moves and drag cancellation, save/retry, Explorer totals and root
switch rollback. Fail on lost capabilities, false zeros, hidden labels or
a per-card network/native read.

## 5. Step 4 · Custom icons

**DS-7a/b and DS-8b/c / 2026-12-16.** Gui approved the 32 controls, six
tab faces, wordmark typography and dark-only theme in the `65247134` prints.
At Gui's request, the wordmark and sheet header now use the same
[wireframe fruit](../../design/identity/fruitboard-small.svg) as the app
icon, based on [Gui's drawing](app-icon-reference-gui-20261216.jpg).
The `board` lettering matches the blue outline of the 32px fruit
(`#62a9ed`), with 7.79:1 contrast against the `#0d0d0c` background.
See the [drawing review](../../design/fruitboard-visual-reference.html#review)
and [assignment list](../../design/fruitboard-design-system-reference.md#6-custom-pictograms).

**Visual sign-off pending.** Keep the PR in draft and hold review until
Gui approves the app icon and wordmark. Leave the installed app and shared
inventory unchanged until approval.

**Dark prints / DS-7b, 2026-12-16.** Open the full-page
[desktop print](drawings-1280.png) (1280x800 viewport) or
[phone print](drawings-390.png) (390x844 viewport) at actual size.
At 48, 64 and 96px, check that the peel curls away on the left to reveal
the orange lowercase *f* and that its crossbar flows into the wave.
At 16, 20, 24 and 32px, check whether the leaf and the hook of the *f*
still read as the grid gets simpler. Compare the 32px sample with the
fruit beside `fruitboard fb-01` at the same size.

The control paths and tab shapes match `93b348db`. A 1.25px non-scaling
stroke keeps the 16px and 32px lines equally thick. Use the plain URL
for light ink. Append `#idea`, `#sketch`, `#arrangement`, `#mix` or `#finalized`
for the brighter line colors in §6. Keep the original stage fills on the
Board. Retain labels and omit dotted details, stock icons and emoji.

Headless Chromium 151.0.7922.34 captured the sheet from
`b4d55cea7edf96e6082cc8e46e9041c430035970` at device scale 1 after
fonts and images loaded. The six layouts at 1280, 390 and 320px with
100% and 200% root text passed image, overlap, clipping and page width
checks. Both prints match `fd7a3c0d` pixel for pixel outside the `board`
lettering. The fruit, suffix, seven icon samples, 32 labels, 192 control
images and six tabs are unchanged.
Installed rendering, interaction and accessibility checks remain separate.

| Full-page print | SHA-256 |
| --- | --- |
| 1280x1685 | `057b4edeac0978d725f72f7e4fbb4a607b6d53d450e505b4e3e6449a28f232c5` |
| 390x3123 | `0821e10d9238305b9720654b9c96f27566aab7e2c0800242c75e0eb2b52650f0` |

| Inventory | Replacement |
| --- | --- |
| `app/AppIcon.tsx:1-26`, CSS:1391-1406, `app/navigation.ts:1-41,53-60` | Remove Lucide typing and the forced 1.8 stroke. Let the drawing own stroke weight. Use house, three spines, paired notes, unequal columns, two-prong plug and sliders for Home, Library, Project, Board, Plugins and setup. |
| `app/FruitboardApp.tsx:1-4,33-60,125-145`, `app/pages.tsx:1-6,27-50,85` | Use the shared DS-8b fruit beside the wordmark, LED for connecting, warning triangle, folder and forward chevron. Leave installed app packaging assets alone. |
| Board:1,1579,1638,1704, `board/BoardSettings.tsx:1,593,613,700`, P `board/TimelineSection.tsx:2,41,63` | Draw outline/filled rating star, up/down arrows, add cross and history clock. Keep text for favorite, rating value, direction, add and history. Document new shapes in the pictogram inventory before use. |
| `board/icons.tsx:18-98`, `library/icons.tsx:15-344`, `project-detail/icons.tsx:30-88` | Normalize existing custom paths. Deduplicate search, folder, scan, disclosure, missing tick, freshness, refresh, advance, back and paging. Keep distinct domain symbols for channels, patterns, mixer, dependencies, tasks and timeline. |

Use 21px on tabs, 19px rail, 17px compact/search, 16px actions, 14px
advance and 22px root rows. Label controls visibly. Decorative SVGs use
`aria-hidden="true"` and `focusable="false"`. Give any unavoidable icon-only
action a specific English accessible name. Remove the unused dependency
at `apps/client/package.json:17` and update the lockfile when the last
consumer is gone.

**Pass.** Search production imports and rendered strings for stock glyphs
and emoji. Review icons at native size, enlarged and in forced colors on
both Luna widths. No stray SVG focus stops, clipped strokes, duplicate
announcements or meaning conveyed by fill alone.

## 6. Step 5 · Close all 19 accessibility findings

**Owner DS-10 / 2026-12-16.** Land the relevant audit fixes, regression tests
and rendered evidence with every component touched. Step 5 integrates the
results. Close all 19 findings and the rendered program before starting
new UI-heavy phases and again verify closure before public release.
Require rendered axe, keyboard and focus traces, screen-reader checks with
NVDA, forced colors, reduced motion and installed Luna evidence per step 7.
Record exact head, state, expected and actual result per finding. Missing
evidence stays open. Design approval alone cannot close a finding.

**Owner DS-12a / 2026-12-16.** The existing state matrices for current
[Board](../board-visual-proposal/README.md), [Library](../responsive-states/README.md),
[Detail](../project-detail-design/README.md) and this guide are complete as
design coverage, with DS-12b's explicit split above. Implementation and
rendered passes remain separate. Future surfaces need their own matrices.

Recheck [audit #486](../a11y-audit-20261214.md) against the integrated
tree. These are source assessments, pending rendered proof. For each ID
record the test, Luna observation and remaining defect or verified fix.
Do not close the audit on a count of passing component tests.

**Re-audit 2026-12-17 against main `1c004cef`, refreshed 2026-12-18
against main `7750d332`.** The statuses below reflect the fresh source/test
re-audit in
[a11y-ds10-reaudit-20261217.md](../a11y-ds10-reaudit-20261217.md), which
records exact head, file:line evidence, commands run and unexecuted
rendered/installed checks. `CLOSED (code/test)` means the source fix is in
place and a component/policy test asserts the specific behavior; DS-10
rendered/installed evidence on the current head is still pending for every
finding, and missing evidence stays open for the release bar. At
`7750d332`: CLOSED (code/test) 01, 02, 04, 05, 06, 07, 11, 12, 13, 14, 17,
18; PARTIAL 03, 08, 09, 10, 15, 16, 19; OPEN none at source/test level. Of
the seven gate blockers, 01 and 17 closed at code/test level; 03, 08, 09,
15 and 16 remain not closed. The `2076cef3` installed bundle predates #573
and #578-#595 and does not prove the current UI; NVDA remains deferred per
owner direction and is not proposed in the re-audit.

| Finding and status | Current source | Required fix and passing observation |
| --- | --- | --- |
| A11Y-01 · high, closed (code/test; rendered pending) | `ProjectAnalysisAction.tsx:99-116`, `ProjectDetailsPanel.tsx:127-146`, `SamplePresenceControls.tsx:20-25,81-105`, `app/StartupViewPreference.tsx:161-188`, `app/ScanRootsManager.tsx:381-390`, Board:532-595,1757-1763,1854-1863 | Keep Board's stable progress editor and guarded restoration. Apply `app/useFocusAfterCommit.ts:21-78` to analysis, refresh, open, check/cancel, save and toggle. Prepare before awaiting, restore the enabled initiator or a named status/heading if unavailable. Test success, failure, delayed completion and tabbing away. No focus on body or theft after new input. |
| A11Y-02 - closed (code/test; rendered pending) | `app/FruitboardApp.tsx:52-103,378-429,512-518,570-607` | Apply step 1. Skip reaches named main. Navigation announces the right heading once. Check forward, Back, loading to ready and changed location. |
| A11Y-03 · partial (residual announcement surfaces), includes #502 | `board/BoardSettings.tsx:709-724`, `app/ScanRootsManager.tsx:522-534`, `app/StartupViewPreference.tsx:196-208`, Library:1578-1596, `ProjectOpenActions.tsx:59-72`, `ProjectAnalysisAction.tsx:116`, P `board/ProjectTaskChecklist.tsx:332-336` | Keep empty atomic polite status and separate urgent alert mounted before updates. Cover Board note/journal saves (Board:2060-2064,2262-2266), Detail and Explorer refresh too. One committed change yields one announcement, including repeated saves. No double task summary. |
| A11Y-04 · closed (code/test; rendered pending) | `SamplePresenceControls.tsx:109-117`, P Detail:1428-1448 | Replace the changing role with stable status and alert nodes. Update only one per outcome. Check start, cancel, failure and retry on both screens. |
| A11Y-05 · closed (code/test; rendered pending) | Library:1552-1628,1730-1782 | Announce root and transitions once from a persistent region outside the counters. Verify queued, running, completed, cancelled, failed and interrupted. No counter chatter, silent removal or duplicate page announcements. |
| A11Y-06 - closed (code/test; rendered pending) | CSS:6714-6728, `app/FruitboardApp.tsx:559-566,641-648`, `app/useCompactShell.ts:3` | Match visual and DOM order at both widths. Test forward and reverse Tab across 48rem, including the exact boundary. No positive tabindex or hidden duplicate nav. |
| A11Y-07 - closed (code/test; rendered pending) | `SavedNoteSequence.tsx:100-119` | Derive the accessible name from the visible "show next N notes" or "show fewer notes", then pattern context. Verify first, final short batch and collapse in `test/labelInName.test.tsx`. |
| A11Y-08 · partial (source complete; one association assertion pending) | Library:1351-1390,1784-1843, `board/BoardSettings.tsx:646-675`, `SamplePresenceControls.tsx:81-108` | Reuse the unavailable-root hint association on scan/retry, only-stage delete, sample checks and disabled open actions. Connect a visible, specific reason by unique `aria-describedby`. Check missing, no data, unsupported, stopped and disabled. |
| A11Y-09 · partial (archive scope switch announcement pending) | Board:972-974,1085-1114,1131-1158 | Add a persistent polite filter summary separate from write feedback. Announce settled matches, zero, listed-only scope and clearing without moving focus while typing. Clear returns to search. |
| A11Y-10 · partial (constant-name history landmarks remain) | `ProjectChannels.tsx:17-21`, `ProjectSamples.tsx:22-23`, `ProjectPlugins.tsx:49-50`, `SavedPatterns.tsx:31-40`, `SavedMixerInserts.tsx:14-22`, `SavedAutomationCounts.tsx:17-18`, `SavedNoteSequence.tsx:57-60` | Replace repeated named subsections with groups, lists and contextual headings. Expand two records together. Landmark navigation stays short and heading navigation still reaches the right file and group. |
| A11Y-11 · closed (code/test; rendered pending) | `app/AppErrorBoundary.tsx:11-27`, `app/StartupRouter.tsx:119-155` | Focus the error heading with `tabIndex={-1}` on entry. Hear one safe explanation. Startup Tab reaches retry then Home. Fatal state clearly directs restart. |
| A11Y-12 - closed (code/test; rendered pending) | `ProjectPlugins.tsx:86-98` | Replace the unmatched `button button--secondary` classes with the shared secondary key. Check both next-batch and fewer states, focus, size and forced colors. |
| A11Y-13 - closed (code/test; rendered measurement pending) | CSS:1813-1821,1902-1910,3891-3913,7995-8012 | Check Explorer search, Library jumps and every key against its parent by fill. Measure the 3px focus ring against both neighbors. Both boundaries and focus require >=3:1 in every applicable state. |
| A11Y-14 · closed (code/test; rendered pending) | CSS:1653-1662,270-273,1242-1245 | Keep the global reduction and test `matchMedia` plus real reduced motion. Disable JS motion, blinking, spin, sweep and travel. Icons and readings appear complete, real progress and status still update. |
| A11Y-15 - partial (one Detail toggle remains), also Board/Detail/Explorer/Export picker | `ProjectDetailsPanel.tsx:103-124`, `PluginExplorerPanel.tsx:37-54,311-321`, P Board:1799-1829,2490-2511, P `board/TimelineSection.tsx:27-55`, `exports/ExportAssociationsPanel.tsx:1519-1541` | Keep an empty hidden target mounted or omit `aria-controls` while absent. Keep triggers stable and `aria-expanded` accurate. Scope DOM IDs by instance/location, including history for two aliases of one file. Exercise collapse, reopen and two simultaneous expansions without eager reads. |
| A11Y-16 - partial (token subpart closed by #586/#595; rendered contrast still absent on current head) | `app/accessibility.test.tsx:44-52`, `LibraryPage.accessibility.test.tsx:53-72`, `board/BoardPage.test.tsx:1178-1190`, `tests/workspace-policy.test.mjs:118-235` | Extend axe across all routed states and token tests across new pairs, resolving aliases. Verify rendered contrast separately under section 7. Classify every incomplete result. Recheck the new dark palette, including both key families and small glyphs. |
| A11Y-17 · closed (code/test; rendered pending) | `board/BoardSettings.tsx:356-367,526-573` | Give the deletion warning an ID, announce stage, affected count and replacement requirement before confirmation. Describe the select and confirm action with it. Verify nonempty, empty, cancel, failure, successful migration and focus return. |
| A11Y-18 · closed (code/test; rendered pending) | `app/ScanRootsManager.tsx:490-534` | Keep both add buttons' names stable. Put the actual working action in the persistent status. Rename, remove, toggle and virtual add must never rename local add. |
| A11Y-19 · partial (filtered-no-match branch untested) | Library:831-841,1305-1343,1403-1416 | Resolve pagination focus on populated, empty, no-match or error heading/retry after commit. Consume stale intent. Test an empty next page, snapshot reset and a later unrelated refresh. |

**Pass.** All 19 IDs have regression evidence plus the applicable installed
observations. Verify new #502 interactions too. In both checklist hosts
test edit, complete, reorder, failed save, retry and delete-last focus.
Page older history to exhaustion and through failure. Switch locations
during a check, then navigate to a slow or missing second project. A late
result cannot relabel, announce or focus the wrong record.

## 7. Luna evidence and delivery gates

**Use populated records for every visual sign-off.** On Luna capture
before and after at **1280 × 800 and 400 × 844 CSS pixels** for each
affected screen at each step. Repeat the final matrix on the integrated
head. Use the same approved synthetic data and viewport, wait for fonts
and settled reads, and capture pending states deliberately. Compare
side by side against the [sheet](../../design/fruitboard-visual-reference.html)
and the screen targets above. Record differences and disposition. Existing
[responsive evidence](../library-projects-responsive-states/README.md)
includes the unrouted harness and cannot sign off the routed journey.

| Capture set | Show and exercise at both widths |
| --- | --- |
| Shell and recovery | Home, selected tabs/rail, visible skip/focus, connected and unavailable, startup preference, retry, fatal and unknown route. |
| Library | Populated second page, expanded facts, search and sort, running and completed scan, no matches, stale retained rows, failed read/retry, missing root and stopped worker. |
| Detail | Same file at two locations, full strip and linked figures, manual note without metadata, partial facts, missing file, unavailable versus empty dependencies, explicit check, nonempty checklist and paged journal/activity, pending and failed retry. |
| Board | Five stages, custom/duplicate names, empty destination, 100/132 with hidden alias, null/0/43/100, filtered miss, stale refresh, expanded editor, terminal move, rollback and cancelled drag. |
| Plugins and Preferences | Real saved groups, matches, gaps, search miss and limited root. Populated roots, virtual-drive warning, switch, startup choice, stage replacement and cancellation. |

1. Run Library → Detail → Back, Board → Detail → Back and Library →
   Plugins → Library by keyboard and pointer. Test Tab/Shift+Tab, Enter,
   Space, arrow keys on native choices, disabled guards, section shortcuts
   and drag alternatives. Record focus targets and NVDA speech for the
   audit in installed Windows WebView2. Distinguish installed runs from
   browser fixtures. A missing host or unavailable state remains unverified.
2. Also check 1100 × 800, 540px, 390 × 844 and 320px, 200% text,
   long and bidirectional data, coarse pointers, forced colors and reduced
   motion. Check below, at and above 36/48/66rem viewport widths and
   384/580/972px **Board container** widths at 16px root. Record measured
   widths. Keep system borders, filled/empty cells and Highlight focus/drop
   cues. Fail on clipped labels, obstructed focus or horizontal page scroll.
3. Run axe with contrast enabled on rendered screens, plus manual readings
   for text ≥4.5:1 and meaningful graphics, boundaries and focus ≥3:1.
   Check key legends, tags, badges, stages, LEDs, empty cells,
   ring against each adjacent surface and black figures. Preserve exact
   stage fills on contrasting dark planes. Require
   zero unresolved violations and review incomplete checks.
4. Record exact source and base SHAs, build command, feature flags, binary
   hash, OS/WebView2 and NVDA versions, fixture identity, zoom, fonts,
   viewport, step, state, screenshot and expected/actual outcome. Separate
   the default shell (scan-enabled: `scan-console` is in `default` since
   #597) from opt-in `analysis-jobs` evidence. `analysis-jobs` has been
   independent of `packaging-smoke` since #600, and both remain off by
   default. Never use personal project data or commit private paths.

On the implementation head, compare the baseline and updated states in
`app/accessibility.test.tsx:73-135`, `library/PluginExplorerPanel.test.tsx:38-40`,
`board/BoardSettings.test.tsx:346-360` and the routed Detail suite (main
`project-detail/ProjectDetailPage.test.tsx:353`, updated by #502). Add
regressions alongside each affected component. Use the whole routed DOM
for duplicate IDs, heading order and focus assertions.

Run these from the implementation checkout with the pinned toolchain.
Include the shell, focus, Label in Name, Library, Explorer, Board, settings,
Detail and shared component tests. The last command is the integrated
Windows gate. Schedule it under the build rules below.

```powershell
pnpm.cmd --filter @fruitboard/client lint
pnpm.cmd --filter @fruitboard/client typecheck
pnpm.cmd --filter @fruitboard/client test
pnpm.cmd --filter @fruitboard/client build
pnpm.cmd privacy:check
pnpm.cmd lint:docs
node --test "tests/*.test.mjs"
pnpm.cmd check
```

If the scan-console projection changes, also run the feature-enabled
desktop tests and Clippy from [Pull-request CI](../../../DEVELOPMENT.md#pull-request-ci).
Keep all required checks on every updated head. Prior CI applies only to
unchanged source. It cannot establish rendered or installed results.

**Build handoff.** This guide requires no local build or writable cache.
For implementation, record the owned checkout and file scope, integration
and tested SHAs, existing primary and reusable validation cache paths,
single named writer for each, and exclusive build/installed-test window.
Set `CARGO_TARGET_DIR` explicitly to the absolute validation path. Before
building or generating fixtures, run the
[storage preflight](../../../DEVELOPMENT.md#read-only-storage-preflight)
with actual source, build, cache and separate evidence directories and
estimated additional GiB. Include temp and fixture volumes. Maintain
≥30 GiB free on each after output. Serialize heavyweight builds and
installed tests, honor host locks and run qualification alone. No hardlink
copies. Retain independent hashed binaries, logs, reports and captures
outside disposable caches. Hand off capacity, evidence paths, reusable
outputs and obsolete intermediates. Clean only verified, authorized
intermediates and report reclaimed space and rebuild cost.

## 8. Scope limits and owner decisions

**Update / 2026-12-16.** The old scope notes below describe the original
implementation pass. DS-2, DS-3a/b, DS-7a/b, DS-8b/c and RL-1 now define
navigation, hardware and visual review. Phase 7/8 drawings and layout rules
here confer no runtime scope. The older owner-review bullet is superseded.
See DS-1 for the remaining distribution check and DS-13 for stable filenames.

- **Phase 7 media** stays separate, including discovery, matching, exports,
  grants, streaming, playback and player controls. Saved sample checks
  remain explicit metadata observations.
- **Phase 8** release membership, ordering, covers and completion rules are
  outside this pass. So are grouping, merge/split, inferred suggestions,
  Phase 9 analytics, tracking, sync and PWA work.
- **Parser work** includes new decoding, fields, compatibility claims and
  cross-build qualification. None belongs here. Use existing saved facts.
  No FLP writes, pattern editing, simulated playback or invented data.
- **Artwork** waits for decisions on ownership, formats, decode limits,
  storage, cache, removal and backup. Preserve #490's future 2.5rem square
  and maximum 20rem 5:4 header design in planning only. Add no empty slot,
  picker, decoder or migration here.
- **Owner review** covers font distribution and the proposed mapping of
  Project and Plugins onto current routes. Keep optional chassis keys,
  screws, grille and exploded inspector in the reference sheet pending
  a decision. The unified design, English-only copy, rectangular navigation
  and Mix/Finalized colors are settled.
