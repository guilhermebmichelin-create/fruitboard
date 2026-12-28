# Fruitboard — Design system reference

Owner review · 2026-12-14 · drawing 001 · fb-01

**Revision 004 - 2026-12-17 - proposed for Gui's review.** The
[material tokens](#31-surfaces-and-signals), [key states](#43-every-pressable-face)
and [application inventory](../review/visual-unification-guide/README.md#surface-migration)
replace earlier paint instructions, including the HTML specimens and
historical checklist. Keep the interaction, copy and evidence contracts.
This is a design change only. The captured build still uses #562 hairlines.

**Revision 003 / 2026-12-16.** Gui's owner decisions and the design definitions
delegated to Astra appear beside the original proposals. Dated text takes
precedence. It describes the target, without claiming implementation or phase
acceptance. See the [delivery guide](../review/visual-unification-guide/README.md)
and [drawing review](fruitboard-visual-reference.html#review).

**Owner decisions DS-6b and DS-9, 2026-12-16.** One application window for v1,
dark only. The black workspace replaces the earlier light proposal. There is
no light mode, theme selector or automatic switch. Give a restrained
Teenage Engineering instrument face measured blueprint alignment and a projected
3D wireframe return. Never split these into layers, finishes or modes.
Rectangular tabs only, custom drawings only, no emoji. All app-authored copy,
including spoken messages, is English. Preserve user text and system forced colors.

**Scope correction, 2026-12-16 / DS-7a.** The original no-audio description
below dates the sample sheet. See the [player scope](../review/phase7-player-507/README.md)
for confirmed export audio. The sample clock in 8.8 is a specimen only.

**Owner DS-10, DS-12a and DS-12b / 2026-12-16.** The current Board,
Library, Detail and guide state matrices are complete as specifications.
An invalid or empty link offers Back and Library before a read. An unknown
or deleted project gets a distinct not-found explanation and named return
actions after a valid lookup. See the [recovery table](../review/visual-unification-guide/README.md#routed-project-detail-after-502).
Land the relevant fixes and evidence with each touched component. All 19
findings plus rendered axe, keyboard, NVDA, forced colors, reduced motion
and installed Luna checks must close before new UI-heavy phases and before
public release. The [evidence program](../review/visual-unification-guide/README.md#7-luna-evidence-and-delivery-gates)
remains a separate delivery gate.

Fruitboard is a local desktop library for FL Studio projects. Find a project by name, recognize it by its contents and see what still needs attention. The app never writes to a `.flp`, plays audio or edits music. Removing a scan root leaves its files in place. No account or telemetry.

This sheet specifies the proposed design. Feature status follows the supplied brief. All sample project data is fictional. Dimensions are in CSS pixels unless a unit says otherwise.

## 1. One object, two distances

From across the desk, see a black instrument with a row of colored index tabs, one ivory action and a clear tempo reading. Up close, see how it was built. A cut corner exposes a solid side wall. Aligned readings and matching figure numbers connect each value to the part it describes.

Draw each element once. Teenage Engineering supplies the scale and restraint, technical drawing supplies the labels and evidence, and a flat wireframe prism supplies depth. All three belong to the same object. No finish picker, wireframe mode, perspective or rotary controls.

### The project strip

Give every project a recognizable strip. Keep its contents in this order from the Library row through the detail header and onto the Board card.

| Index | Project | Tempo | Channels | Patterns | Mixer | Presence |
| --- | --- | --- | --- | --- | --- | --- |
| 07 | night bus | 128 bpm · extracted | 18 ch · extracted | 12 pat · extracted | 6 mix · extracted | present |

This example shows the reading order. On screen, each value carries its §8.6 seal. The mixer count means inserts. The index belongs to the current filtered list. Omit it outside that context. Never use it as project identity.

In Library, align readings vertically so the eye can follow one column down the list. Open a row and its strip becomes the head of the drawing. The tempo enlarges. The three counts become an index into the detail sections. Return to the same row, keyboard focus, filter and scroll position. On a narrow card, wrap whole value-and-seal pairs below the name in the same order.

On detail only, print the destination figure above each count. Hover or focus `18 ch` and highlight its number and `fig. 02b` together. Activate it to bring the channels into view and focus their heading. Pair patterns with 02c and inserts with 02e. Use shallow key geometry for these links. Keep the Library row a single target.

**Design test.** Cover the project name. The real readings, missing-file status and saved pattern should still help someone recognize the track. Never generate decorative waveforms or plausible project numbers to fill space.

## 2. Drawing language

Align labels, units and figure numbers on the same 4px grid. In the app
use adjacency and matching emphasis for callouts, solid destination fins
and stage blocks for identity, and written provenance per Section 8.6. Omit
ornamental construction marks. Use actual measured extents, time or counts
only where supported by data. Dimension lines and exploded views belong
to documentation specimens.

**Title block.** Put the figure number at top left and the drawing identity at top right. Use 10 px mono. A full drawing can read `fig. 02 · night bus`, `no. 001 · fb-01`, `scale 1:1 · unit: bars`, `rev. 2026-12-14`. State a scale only when the drawing supports it. Small sections need only their figure and name.

## 3. Color and material

Use role tokens throughout. Place matte controls on dark planes and reserve black drawing areas for measured data. No gradient, gloss, grain, glass, translucent control or blurred control shadow.

### 3.1 Surfaces and signals

**Proposed token specification - 2026-12-17.** Gui's "remove all white lines" covers **all decorative lines, not focus
indicators**. Remove the drawn perimeter, seam, divider and highlight in
every app state, including faint, dashed, tinted and animated versions.
Do not substitute a darker stroke. Keep text, functional icon paths, actual
data marks, the caret, accessible link cues and system accessibility paint.
The [surface inventory](../review/visual-unification-guide/README.md#surface-migration)
maps these roles to the application. This revision governs app paint even
where older specimens show rules, grids, light edges or orange keys.

#### Opaque dark planes

Use these sRGB values in the one dark theme. A step names a purpose.
Skip steps where there is no corresponding container. Never lighten
recursively or mix transparent white over an unknown parent.

| Plane | Shared token and alias | Before (#565) | Target and use |
| --- | --- | --- | --- |
| 0 | `--enclosure`, `--color-canvas`, `--drawing` | `#000000` | `#000000` outside the work area, gutters and real data figures |
| 1 | `--inset`, `--color-surface-subtle`, `--color-sidebar-raised` | `#0b0b0d` | `#0b0b0d` wells, lanes and recessed readouts |
| 1 | `--color-sidebar` | `#000000` | `#0b0b0d` desktop rail and compact header |
| 2 | `--surface`, `--color-surface` | `#141416` | `#141416` scrolling screen and heading |
| 3 | `--panel` | No distinct role, often `#141416` | `#1a1a1d` grouped tools, sections and state panels |
| 4 | `--card`, `--face` | No card role, neutral face `#202023` | `#202023` cards, rows, menus and resting tabs |
| 5 | `--color-surface-strong`, `--tab-current` | `#353538`, no current face role | `#353538` current or hovered tab, passive tag, hovered row or drop target |

**Placement.** Light text on these planes uses `--ink #f0f0ea` or
`--secondary #b9b9b0`. The steps provide grouping only. Place enabled
buttons, fields, switches and tracks on planes 0-4. Keep their parent
plane steady during row hover, including a padded recess on plane 4 if
needed. Plane 5 is too light for the slate control boundary. Use a 4px
grid, 8px within a group, 12px between cards, 16px panel padding and
20px between sections. Compact layouts can use 12px padding and 16px
section gaps. Count each gap once. A plain heading and aligned labels
separate related content inside one plane. Avoid nested identical boxes.

#### Scrollbar tokens

| Role | Token | Value |
| --- | --- | --- |
| Track | `--scroll-track` | `#0b0b0d` |
| Thumb | `--scroll-thumb` | `#686b75` |
| Thumb hover | `--scroll-thumb-hover` | `#9a9a94` |
| Thumb drag | `--scroll-thumb-drag` | `#b9b9b0` |

Keep native scrollbar geometry and width. No track edge, divider, corner
line or thumb stroke. Use hover and drag where supported and keep system
fallback where styling is unavailable.

#### Stroke retirement and retained color

All pixel equivalents here assume a 16px root. Specify lengths in rem.

| Role | Before (#562 through #565) | Target |
| --- | --- | --- |
| `--border-width-outline`, `--border-width-standard` | `0.0625rem` (1px) each | 0 each for application chrome |
| `--border-width-division`, `--border-width-guide` | `0.03125rem` (0.5px) each | 0 each, including pseudo-elements |
| `--seam`, `--color-border`, `--color-border-strong`, `--color-danger-border` | `#353538`, `#353538`, `#b9b9b0`, `#ff8278` | Retire decorative use. No painted border. Keep the underlying colors for fills, text and signals |
| `--wall`, `--top`, `--action-wall`, `--action-top`, `--action-hover-top`, `--reverse-wall`, `--reverse-top` | `#45454b`, `#606067`, `#c34b1b`, `#ffab85`, `#ffc8ad`, `#000000`, `#b9b9b0` | Unbind from controls. No highlight, edge shadow, side stroke or full-width bottom strip |
| `--shadow-small`, `--shadow-medium`, `--shadow-navigation` | none | none, including local decorative inset shadows |
| `--focus` / `--color-focus`, `--focus-outline-width`, `--focus-outline-offset` | `#9dceff`, `0.1875rem`, `0.125rem` | Unchanged, independent of all four widths above |

Move functional consumers off shared decorative widths **before** zeroing
them. Audit literal lengths, SVGs, masks, pseudo-elements, images and
component overrides too. Keep necessary forced-color boundaries on their
own system rules. A token-only substitution leaves visible joints and can
erase controls in high contrast.

**DS-8a stays intact.** No identity color, icon path, stroke weight, stage
fill, fin or signal changes. New neutrals below are material roles.
`--action`, `--action-text` and `--working` stay `#ff804d` for emphasis,
readings and status. Remove orange as a button background. Keep
`--on-accent #101012` on light faces, `--reverse #f0f0ea` available for
existing readings and `--present #50daa0` for confirmed presence. Use
the destination assignments in Section 7.1, `--nav-project #50daa0` for the
existing Project tab while present, Section 3.2 for Board and Section 6 for glyphs.

| Role | Assignment | Required second cue |
| --- | --- | --- |
| Release, album membership | `--nav-releases #b7aaff` | Sleeve or album flag and album name |
| Genre, ordinary tag, artwork frame | Inset and secondary ink | Labeled group, text and solid marker. Keep cover pixels unmodified. |
| Note, automation, mixer on panels | `--color-note #b7aaff`, `--color-automation #ff99c6`, `--color-mixer #8dbbff` | Labeled marks. For technical figures use §3.3. |
| Audio, timeline and analytics | Ink tracks, Library blue for measured position, ivory for the primary key | Elapsed time, date and event kind, or value with unit. No genre rainbow. |
| Suggested, confirmed, unavailable | Warning, presence, missing for proven absence only | Words and filled markers. Offline is neutral. Readiness and file presence stay separate. |
| Warning and error copy | `#f2b705` and `#ff8278` on surface | Named condition and recovery action |

Use the [contrast budget](#ds-10-and-a11y-13-contrast-budget) for placement.

### 3.2 Board stages

| Built-in name | Token | Value |
| --- | --- | --- |
| Idea | `--stage-idea` | `#58baff` |
| Sketch | `--stage-sketch` | `#b29aff` |
| Arrangement | `--stage-arrangement` | `#ff6597` |
| Mix | `--stage-mix` | `#ffb463` |
| Finalized | `--stage-finalized` | `#44e3a1` |

**Blueprint workspace update, 2026-12-26.** Keep each built-in color with
its stage through renames and reordering. Where the full list is available,
assign custom stages a different hue in stable ID order. Keep the stage
name and count visible. Color alone never identifies a destination.

On Home, the studio monitor plots project counts by stage. Switch to
**Stage monitor** for the labels and totals. The display follows the selected
stage when more than eight stages exist. Select a folder in **Production
stages** to filter recent projects and highlight the corresponding track.
Select it again to clear the filter. Use an orthographic 3D drawer with
evenly spaced slots running toward the handle. All folders have the same
dimensions. Stagger the tabs and trace each tab and its folder in one closed
outline. Keep the hit area in the slot while the file lifts and its front
pocket hinges open. Apply the same camera rotation to every surface.
Size the tray to include the front panel and handle. For more than seven
stages, divide the folders evenly across drawers of up to seven and retain
the workflow numbering. Browsing drawers keeps the recent-project filter.

**Neural map** shows one point per distinct project file in the Board
snapshot. Copies share a point. Distribute the projects on a sphere, with
near and far points visible through the center. Fit its diameter to the
shorter side of the canvas and use the same scale on both axes. Keep
projects in the same stage close together and use their stage color. Join
two points once when both files are chosen tracks on the same active release.
Keep isolated projects visible. Hover to highlight direct connections.
Select a point to open Project Detail at its listed location.

Drag a point to pull its neighbors, or a line to move the entire connected
group. On release the points settle back onto the globe without changing
project or album data. Drag the background to pan, scroll
or pinch to zoom and Shift-drag to rotate. With the map focused, use the
arrow keys to pan and plus or minus to zoom. Use **Expand** for album names
and **Forces** to adjust centering, repulsion, link strength and distance.
Reset restores the initial layout and forces. With reduced motion, settle
the graph without a moving transition.

Menus open in the available space above or below their field. Mark the
current option with a check and distinguish keyboard focus. Support
type-ahead, arrow keys, Enter and Escape. Keep menus inside their owning
dialog when one is open.

In **Patterns and notes**, give each channel the same horizontal time scale.
Keep the front of each note aligned to its saved start, length and key.
**3D velocity** maps the saved velocity to depth. Keep the flat view, record
values and previous and next note controls available.

The Board title figure shows three tabbed columns in one axonometric
projection. Each column has the same vertical thickness and its cards
share the angle of the surface. Keep the navigation glyph front-facing.

On wide Boards, each mesh links to a stage. Its height shows the mean
progress of listed cards with a recorded percentage. Count zero and omit
unset values. Show a dash when no listed card has progress. Keep **Jump to**
available at every width. During a drag, tint only the destination and show
**Drop** in its header. Keep **Advance** and the move selector available.

With more than five stages, keep a single horizontal sequence of full
columns. The range control pages through the workflow. Swiping the Board
also moves between columns. Drag a card by its title and hold near an edge
to reach a stage outside the current view. Keep the progress meshes in
sync with the visible stages.

**Release / album** uses the same catalog as Releases. Include all locations
of each chosen project version. Keep other versions separate. Show the
release type and omit archived albums. With several selections, **Match
all** finds projects on every selected release and **Match any** finds
projects on at least one. Combine that result with the other Board filters
before applying the per-stage card limit. **All albums** clears just this
filter and includes projects that have no album.

Use the bookmark to toggle a favorite. Hover or focus a star to preview a
rating, use the arrow keys to explore and press Enter to commit. The clear
button removes the rating. In **Tags**, review removals and enter additions
separated by commas. Enter saves the batch and Escape cancels unsaved edits.

With reduced motion, keep all counts, focus targets, filters and the zoom
toggle. Change views immediately and leave the camera still on pointer moves.

In **Releases**, start with active albums, search, archive access and a
creation action. A release has its own title, type, ordered membership,
notes and optional square cover area. Show the whole imported image,
including non-square working art. Only the design fixture supplies sample
artwork. Never make albums by scanning projects. Show version choices on
Project Detail for explicitly grouped songs. An album can use one version
per song and include songs that also appear in other releases. Show stage,
audio status and blockers separately. Only a nonempty sequence of active
Finalized tracks qualifies as ready. Archiving an album or removing a
track leaves the source projects intact. The desktop reads albums and
membership from SQLite. Notes, sequence and version choices survive
restart. The Board sends release IDs to SQLite before counting or paging.
The local WebView profile holds imported images by content hash and a
bounded preview per album. This cache is outside database backup and
restore. Keep the original artwork. The design fixture resets on reload.

In **Plugins**, use compact wireframe instruments as visual cues derived
from the saved label. Preserve exact reference groups and separate device
inventory. A drawing never certifies the plugin type or installation.
Keep the usage denominator visible and disclose class, vendor, provenance
and file locations with the matching entries. Keep cards equal in size.
Open matching entries in a separate dialog with compact file rows, paths,
reference counts and on-demand project details. Use drawn SVG controls
throughout the interface to avoid platform-specific emoji rendering.

### 3.3 Black drawing surfaces

| Token | Value | Use |
| --- | --- | --- |
| `--drawing` / `--drawing-ink` / `--drawing-note` | `#000000` / `#f0f0ea` / `#b9b9b0` | Ground, linework and captions |
| `--drawing-header` / `--figure` | `#ff804d` / `#f2b705` | Header text and figure number on black |
| `--reading` / `--construction` | `#7fd08a` / `#6fd8d8` | Data and wireframe leaders |
| `--playlist` / `--rack` / `--mixer` | `#2fbf82` / `#8dbbff` / `#ff804d` | Project linework |
| `--display` / `--phosphor` | `#101010` / `#7fd08a` | Recessed readout table only |

Keep real readings and meaningful marks on black, with yellow figure
numbers beside orange titles. No decorative grid, scanlines or guide strokes.

## 4. Construction and motion

### 4.1 Frame

Use a 4 px spacing grid with steps 4, 8, 12, 16, 20, 24, 28, 32, 40, 48 and 64. Use Section 3.1 gaps and opaque planes for all grouping.

Corner radii are 26 px for the enclosure, 14 for the bezel, 7 for the inner screen, 13 for joined panels, 11 for the scan and root housings, 10 for cards and black figures, 9 for inputs, 5 for tracks and steps, 4 for seals and 2 for meter segments. See Section 4.3 for pressable corners. Round only passive pills, LEDs and the sliding root switch fully.

### 4.2 Dimensions that fit

These dimension rules apply only to documentation. Keep construction dimensions in specimens and real project measurements in drawings. A button in the app never grows a ruler on hover.

1. Project both measured endpoints outward with perpendicular 1 px dashed extension lines at 55% opacity. Leave a 4 px break at the object. Extend each line 2 px past the dimension rule.
2. Put the 1 px dashed rule outside the entire painted object, including maximum travel, wall, shadow and focus ring. Start its centerline at least 8 px beyond that envelope. Center a perpendicular 3 px tick at each end.
3. Center a 10 px mono label in a break in the rule with 4 px clear on each side. If it cannot fit between ticks, keep the ticks at true scale and extend a leader to the label beyond the nearer end. For a 3 px facet, the label always goes outside.
4. Reserve layout space for the union of extensions, strokes, ticks, leader and actual text bounds, plus 4 px on every side. Keep at least 4 px between text and object. Shift the rule farther out as needed. Expand the figure or move the annotation to a free edge before clipping. Include this space in the SVG viewBox and parent layout.

Check all four edges at enlarged text size. Label the 2px resting facet and 3px hover facet by their actual depth.

### 4.3 Every pressable face

**Revision 004 - 2026-12-17.** A key has one matte face, a measured
corner and a short solid return. Teenage Engineering supplies the quiet
shape and clear label, blueprint the alignment and exact cut, wireframe
3D the projected corner. The silhouette carries all three. Never trace it.

- Replace the four 4px chamfers with a rectangle, 4px radius on three
  corners and a single 45 deg cut at bottom right. Cut 8px on the primary
  and 4px on supporting keys and tabs. Keep the hit box rectangular.
  Use a solid `--key-return` (`--inset #0b0b0d`) facet only in the cut,
  between the diagonal and its parallel copy displaced 2px down at rest,
  3px on hover and 0 on press. No continuous ledge, dots, ticks, hatching,
  top face, stroke, glow, gradient or shadow. No cut through content.
- Full and compact keys replace #562's 0/-0.5/+0.5px travel and 1/1.5/0px
  wall (shallow keys 0/0/+0.5 and 0.5/0.5/0) with **0/-1/+1px** painted
  travel and the local facet above. Keep the face and legend together.
  Hold layout, hit box and focus still. Use `--duration-press` 140ms for
  travel, immediate color swaps to keep contrast, no movement during drag.
  Reduced motion changes fill and facet immediately with zero travel.
- Center the English verb and any existing 16px icon, 8px gap,
  8px vertical and 16px horizontal padding, Archivo action role
  13.5px/550, 1.2 line height, 0.02em tracking. Compact rows may use
  12px horizontal padding. Use `--control-size-compact` 40px minimum
  and `--control-size-touch` 48px minimum on narrow or coarse input,
  both axes. Grow with text. Keep tab sizing in Section 7.1.

| Role | Rest | Hover (hover-capable pointer) | Held down (pointer or keyboard) |
| --- | --- | --- | --- |
| Primary, at most one next action per view | `--key-primary #d6d6cf` | `--key-primary-hover #f0f0ea` | `--key-primary-press #b9b9b0` |
| Secondary, including Back, rail, jump, pager, disclosure, retry, advance and quiet actions | `--key-secondary #686b75` | `--key-secondary-hover #516f91` | `--key-secondary-press #9a9a94` |
| Persistent selection, including checked filters | `--key-selected #b9b9b0` | `--key-selected-hover #d6d6cf` | `--key-selected-press #9a9a94` |
| Disabled or temporarily unavailable, either hierarchy | `--key-disabled #141416` | unchanged | unchanged |

Use `--on-accent` on ivory, selected and pressed button faces. Use `--ink` on
slate and blue-slate. Existing glyphs follow the same foreground where
they inherit color. Keep fixed-color identity art on its approved dark
ground. A destructive action stays secondary with a specific verb, visible
consequence and separate warning in context. Never assign priority by
element type or give every link the primary treatment.

### 4.4 State and label contract

1. **Focus is independent.** "Remove all white lines" covers decorative
   lines, not focus indicators. Keep the solid 3px `#9dceff` outline at
   2px offset on the stationary target through hover, press, selection
   and any focusable disabled state. Leave the gap and at least 5px of
   clearance on the surrounding dark plane. Do not place the ring against
   a bright face, fin or adjacent key. Keep inset focus on scroll containers
   where an outer ring would clip. Scroll the entire indicator into view.
   In forced colors use Highlight, restore system ButtonText/CanvasText
   boundaries independently of the zero tokens and allow native scrollbars.
2. **Disabled wins**, then held, hover, rest. Restore the appropriate
   state on release, cancellation or leaving. Disabled uses `--secondary`
   at full opacity on the disabled plane. Remove the old 40% dimming,
   motion and facet. Suppress activation and expose the reason visibly
   and by description. During work retain the action name and footprint,
   guard repeat activation and show the working LED plus English progress
   in the existing live status. Hold the LED steady under reduced motion.
3. **Persistent state** uses the selected row of the table, no travel or
   return and a visible state word or existing checked glyph. Keep the
   correct native state, `aria-pressed` for toggles, `aria-expanded` for
   disclosures and `aria-current="page"` for routes. A press alone does
   not imply selection. Retain keyboard operation and focus restoration.
4. **Fit** the widest entire label across states plus fixed marks, gaps
   and padding. A full key with one 16px icon needs **56px + label**
   (32 + 16 + 8, zero border). Wrap the group, then words, then a single
   oversized token as a last resort. Grow height. Never shrink, ellipsize
   or hide the label. Recheck loaded and fallback faces at 200% text.

#### DS-10 and A11Y-13 contrast budget

Calculated from opaque sRGB relative luminance, light plus 0.05 divided
by dark plus 0.05. Values rounded to two decimals for reporting only.

| Check | Foreground against background | Ratio |
| --- | --- | --- |
| Text on primary and selected keys | `#101012` on `#d6d6cf` / `#f0f0ea` / `#b9b9b0` | 13.01 / 16.61 / 9.62 to 1 |
| Secondary and field text | `#f0f0ea` on `#686b75` / `#516f91`, then `#101012` on `#9a9a94` | 4.65 / 4.55 / 6.72 to 1 |
| Quietest general copy, disabled reason | `#b9b9b0` on `#353538` / `#141416` | 6.19 / 9.31 to 1 |
| Weakest enabled key or field boundary | `#686b75` / `#516f91` against `#202023` | 3.06 / 3.12 to 1 |
| Focus against planes 0-5 | `#9dceff` against black, inset, surface, panel, card and current | 12.71 / 11.90 / 11.13 / 10.51 / 9.83 / 7.40 to 1 |
| Least contrasting destination marker | `#9a9a94` on `#353538` | 4.32 to 1 |

Require **>=4.5:1** for text and **>=3:1** for meaningful graphics,
control boundaries and focus on both adjacent colors. Focus directly
against ivory would be only 1.13:1. The dark gap is essential. Preserve
DS-2 labels, icons, reasons and current marker at full size and contrast.
Recheck actual adjacent pixels in WebView2. Calculations cannot close
the [rendered audit](../review/visual-unification-guide/README.md#6-step-5--close-all-19-accessibility-findings).

### 4.5 Motion

| Token | Mass | Tension | Friction | Settle | Use |
| --- | --- | --- | --- | --- | --- |
| `--spring-press` | 0.8 | 550 | 30 | ~140 ms | Press, sink and release |
| `--spring-tab` | 1 | 300 | 28 | ~200 ms | Fin growth and diagram separation |

Clamp overshoot at rest. CSS fallback is `cubic-bezier(0.2, 0.9, 0.25, 1)` at the same durations. Ease screen entry over 220 ms with a fade and 5 px rise. Switch travel takes 180 ms. Step the silent playhead at `60000 / bpm / 4` ms without smoothing.

On a drawing's first mount, reveal paths up to 120 px in 300 ms, up to 320 px in 500 ms and longer paths in 800 ms. Stagger by 60 ms with `ease-in-out`. Overlap starts to finish within 1.2 s. Never replay on hover or rerender.

| Effect | Single home and trigger |
| --- | --- |
| `split-flap` | Tempo digits that change, 180 ms each |
| `dot-matrix` | Black figure readout display, static after paint |
| `scanline` | One horizontal sweep down the scan meter in 1.6 s linear, repeated only during scanning |
| `outline-draw` | First paint of custom icons, path timings capped at 400 ms per icon |
| `extrude-text` | Documentation hero wordmark only, static 3 px down-right ink extrusion |

Allow one animated treatment per region. The status LED and meter occupy separate regions. Pause decorative motion during dragging or painting. With reduced motion, jump to final geometry, show solid icons and complete paths, swap digits instantly, hide the sweep and keep working LEDs steadily lit. Preserve the stepped playhead and real progress updates.

## 5. Typography and copy

**DS-1 / Astra license check, 2026-12-16.** The distribution copies for
[Archivo](https://raw.githubusercontent.com/google/fonts/main/ofl/archivo/OFL.txt)
(Archivo Project Authors, 2020) and
[IBM Plex Mono](https://raw.githubusercontent.com/google/fonts/main/ofl/ibmplexmono/OFL.txt)
(IBM, 2017) declare SIL OFL 1.1. The [official conditions](https://openfontlicense.org/open-font-license-official-text/)
permit local bundling with software. Keep each font under OFL, include its
copyright and full license in accessible notices with every copy, and never
sell the fonts on their own. Respect the reserved name `Plex` for modifications.
Do not imply endorsement. The checked Archivo notice lists no reserved name.

**Bundle decision and follow-up.** Choose unmodified upstream files locally,
Archivo variable covering 300-600 and IBM Plex Mono Regular and Medium.
Keep the fallback stacks below, disable synthetic weights and remote loads.
The HTML specimen embeds Latin WOFF2 with Fontsource notices (Archivo 5.3.1,
Plex Mono 5.3.2). Those notices alone cannot verify app binaries. Before
redistribution, pin source revisions and hashes, match each file to its own
notice and naming terms, review any conversion or subsetting, verify offline
installer contents, glyph fallback and rendered weights. Gui retains the
distribution go-ahead after that check. No app fonts are added here.

English only, including captions, stage names, specimen labels and accessible names. Use lowercase for controls and headings. Keep the exact §3.2 capitalization, proper names, filenames and technical abbreviations. Use uppercase layer names inside drawings only.

- `--sans` is `"Archivo", "Helvetica Neue", Helvetica, Arial, sans-serif`, variable 300–600. Build hierarchy with size and space.
- `--mono` is `"IBM Plex Mono", ui-monospace, Menlo, monospace`, weights 400 and 500. Use tabular figures for aligned readings. Keep value and unit together.

| Role | Family | Size / weight | Tracking |
| --- | --- | --- | --- |
| Documentation hero | Sans | 56–138 / 480 | −0.04em |
| Tempo display | Mono | 76 / 400 | −0.04em |
| Screen title | Sans | 34–52 / 500 | −0.035em |
| Drawing reading | Mono | 44 / 400 | −0.03em |
| Documentation heading and lead | Sans | 30–46 / 500 and 18–26 / 400 | −0.035em and −0.02em |
| Fact and wordmark | Sans | 23 / 500 and 22 / 450 | −0.03em and −0.04em |
| Drawing and panel titles | Sans | 21 / 450 and 19 / 500 | −0.02em and −0.03em |
| Project name and column title | Sans | 17 / 550 and 16 / 500 | −0.02em |
| Tab and row reading | Sans and mono | 15 / 550 and 15 / 500 | −0.01em |
| Body and input | Sans | 14 / 400 and 14.5 / 500 | Normal |
| Action and chip | Sans | 13.5 / 550 and 12.5 / 550 | 0.02em |
| Paths and counts | Mono | 12.5 / 400–500 | Normal |
| Key and tag | Sans | 11.5 / 550 and 11 / 550 | 0.10em |
| Legend, figure, seal and unit | Mono | 10–11 / 500 | 0.10em, figures 0.12em |
| Icon caption | Mono | 9.5 / 400 | Normal |

Use 0.95 line height for large titles, 1.5 for body and footer, single-line rows where they fit. Paths wrap anywhere. Resizing text must preserve labels and seals.

## 6. Custom pictograms

**Owner DS-7b / 2026-12-16.** Gui personally approves every new drawing
from screenshots before merge or entry into the shared inventory. This also
covers the app icon and lockup. A set approval inferred from one example is
insufficient. Record each filename, screenshot and Gui's decision on the PR.
Recheck changed drawings. Gui approved the 32 controls, six tabs, wordmark
typography and dark theme in the `65247134` prints. The new fruit and
the revised wordmark color await
[visual sign-off](../review/visual-unification-guide/README.md#5-step-4--custom-icons).

**DS-7a / Astra, 2026-12-16.** The [review sheet](fruitboard-visual-reference.html#review)
draws the [SVG sources](icons/) at 16 and 32px. Each name below is a file
stem. Use the label as the action and the glyph as decoration. These projected
transport drawings supersede the flat play and stop specimens for export audio.
Keep play, pause and stop out of silent project facts.

| Surface | Drawing assignment |
| --- | --- |
| Phase 7 export list and candidate review | `exports` audio file, `match` likely pair, `associate` manual link, `confirm` accept, `reject` decline, `replace` review replacement, `unlink` remove association only |
| Phase 7 permission and recovery | `access` playback permission, `recheck` check again. Reuse folder, scan and alert for location, discovery and exceptions. Keep permission, decision and presence in separate text. |
| Phase 7 confirmed player | `play` start or resume, `pause`, `stop`, `seek` position, `volume` level. Name the export before the controls. No autoplay. |
| Phase 8 list and editor | `releases` record for tab and sleeve for album, `track` membership row, `order` sequence, `cover` release image, `notes` release notes, `archive` archived state, `ready` derived completion |
| Phase 8 Project Detail | `versions` cluster, `current` master/current, `final` final selection, `merge` combine versions, `unmerge` restore, `branch` duplicate forward. Spell out album version separately. |
| Phase 8 Board, Library and flags | `filter` criteria, `album-flag` membership, `genre` genre flag, `tag` ordinary tag. Keep all/any in text. `move` is the BW-5 card handle. |

Use existing add, previous, next, up/down, search, back and history drawings
for shared actions. Use words alone for save, cancel, remove cover, unarchive,
validation, counts and time. Avoid separate glyphs for every status.

**DS-7a and DS-8a / dark drawings, 2026-12-16.** Keep the 32 redo #2 paths,
24-unit grid, round caps and joins. The original half-unit line shrank to a
third of a pixel at 16px. Use a solid 1.25px stroke with `non-scaling-stroke`
at both 16 and 32px, including the color variants. Use the same treatment on
the six tab glyphs. Leave the interior open. Keep the label visible and the
image decorative. No dotted details, stock glyphs, emoji or borrowed logos.

Each control has one path. A plain image URL defaults to light ink
(`#f0f0ea`) on black. To change its color, append the fragment to the SVG
filename, for example `icons/play.svg#mix`. For an inline glyph on a bright
key use `--on-accent`. Keep the control name visible in forced colors.

| Fragment | Line color | Contrast on black |
| --- | --- | --- |
| `#idea` | Gold `#ffda63` | 15.46:1 |
| `#sketch` | Blue `#97cbff` | 12.30:1 |
| `#arrangement` | Orange `#ff9866` | 9.94:1 |
| `#mix` | Green `#68e9a8` | 13.81:1 |
| `#finalized` | Violet `#c7b5ff` | 11.48:1 |

Each printed row shows ink and two colors. The colors demonstrate options
without assigning project state. The table measures solid paint. Check
antialiased edges at actual size, especially at 16px.

The table below records the original sheet's glyphs. Its weights and fills
are historical. Use the revised rules above for the review drawings.

| Set | Construction |
| --- | --- |
| `fruit`, `home` | Circle radius 7.5 with leaf arc, stroke 2.2. House outline under a roof chevron. |
| `library`, `project`, `board` | Three spines, last leaning, stroke 2.4. Two solid note heads with stems and a slanted beam. Three unequal columns with the middle filled. |
| `plugins`, `setup` | Two prongs, U body and cable stub. Three horizontal sliders with ring handles. |
| `search`, `scan` | Circle radius 6.5 and 45° handle. Four corner brackets and horizontal line. Both 2.2. |
| `play`, `stop`, `back`, `forward` | Solid triangle and square. Left and right chevrons at 2.4. |
| `previous`, `next`, `advance` | Solid direction triangle facing an end bar. Advance uses a shaft and right chevron at 2.2. |
| `folder`, `root`, `check`, `alert` | Tabbed folder reused for root. Tick at 2.6. Triangle with stem and solid dot. |
| `audio`, `tempo` | Five-peak polyline. Circle with clock hands. |

Display at 21 px on tabs, 19 in the rail, 22 on the black icon sheet and root rows, 16 on actions, 17 in search and compact tabs, 14 on advance and chassis keys. Caption each specimen. Document new drawings here before use.

## 7. Controls

Use §§4.3–4.5 for travel, hover, press, release, selection, focus, disabled behavior and sizing throughout.

### 7.1 Index tabs

**Owner DS-2 / 2026-12-16.** Replace the four entries, number bindings and
duplicate rail in the historical examples below with exactly six links in
this order. The indices are figure labels. Show one current destination via
`aria-current="page"`, filled target and wider solid fin. Do not use toggle
semantics for routes.

| Index | Destination | Subtitle and fin | Opens |
| --- | --- | --- | --- |
| 01 | Library | collection / `--nav-library #8dbbff` | Root-scoped browser |
| 02 | Home | activity / `--nav-home #50daa0` | Setup, resume links and LP-4 feed |
| 03 | Plugin | explorer / `--nav-plugins #9a9a94` | Expanded saved Explorer using the selected Library root and existing subview |
| 04 | Board | production / `--nav-board #ff804d` | Workflow lanes |
| 05 | Preferences | setup / `--nav-preferences #b9b9b0` | In-window settings page |
| 06 | Releases/Albums | sequence / `--nav-releases #b7aaff` | RL-1 album index and ordered detail |

Use lowercase display labels per section 5. Keep `releases/albums` one link,
wrapping after the slash. Detail is contextual. Keep its origin current and
return to that entry, or Library on direct entry. Never guess a project.
No second navigation for Home or Preferences. The startup preference enum is
a separate contract. No dead routes before their feature lands.

| Key | Name | Mono subtitle | Fin |
| --- | --- | --- | --- |
| 1 | library | `01 · collection` | `--nav-library` |
| 2 | project | `02 · detail` | `--nav-project` |
| 3 | board | `03 · production` | `--nav-board` |
| 4 | plugins | `04 · explorer` | `--nav-plugins` |

Keep a 58px minimum height on full tabs and 48px on compact tabs.
Preserve the icon, readable destination, space for a solid fin and the
current dot. See the [tab states](../review/visual-unification-guide/README.md#surface-migration).
The historical four entries above describe the captured destinations
only. This paint pass does not activate new routes or shortcuts.

### 7.2 Rail and back key

Preserve current navigation behavior during this pass. Apply Section 4.3 secondary
keys to Back and rail actions, with the selected state for current setup.
Use 44px minimum rail keys, 48px on narrow or coarse input. Preserve the
Back chevron, 13px/550 label and 0.06em tracking.

### 7.3 Actions

Use Sections 4.3-4.4. Pick the next task by screen state. Keep scan and verify
unavailable while running with progress in the adjacent status region.
See [action assignments](../review/visual-unification-guide/README.md#action-priority).

### 7.4 Chassis key specimen

**DS-3a / Astra, 2026-12-16.** Omit the six-key bank, all corner screws and
the grille from the app at every width. The old examples here and in section 9
are specimen-only. Put scan, search, missing and paging in Library, setup in
Preferences. Use the same corner as other keys.
Keep the exploded drawing in documentation only.

### 7.5 Selection, switches and Fields

**DS-4 and DS-5 / Astra, 2026-12-16.** Use the
[overlay and keyboard rules](../review/visual-unification-guide/README.md#build-the-controls-once).
The Preferences keyboard guide reflects implemented commands and native
control behavior. Static key faces below cannot define bindings.

- **Chips, segments and rockers** use secondary and persistent selected
  states. Keep labels on both choices, correct pressed or checked semantics
  and 8px gaps. Use 12px/550 type and 0.08em tracking for segments.
- **Root switch** retains a 54 x 30px track and 22px thumb. Use slate
  with an ink thumb on the left when off and presence with a surface thumb
  on the right when on. Keep the named switch, full row target and a
  single activation. Keep native choices operable.
- **Search, select and editing** use a 42px minimum height, 9px radius,
  secondary rest and hover colors with ink values, glyphs and placeholders.
  Keep the label above, the caret visible and the shared focus ring.
  Preserve native input, menu, selection, text editing and keyboard behavior.
- **Settings** use inset rows with spaced name and value. Keep units,
  precision, arrow steps and native control behavior. Keep facts read-only.
- **Advance** spans the card. Name the next stage or offer `open project`
  at the end. Use a secondary face even on hover.
- **Shortcut legends** are static 12px mono on an inset plane.

## 8. Components

### 8.1 Screen head

**DS-12a / 2026-12-16.** Read "full path" below as the full distinguishing
root-relative path allowed by the [guide](../review/visual-unification-guide/README.md).
Never request an absolute device path for this heading.

Use a 20px section gap, lowercase screen title, 13.5 px secondary metadata with mono counts and right-aligned status tags. Under a project title, show the full path in 12.5 px mono.

### 8.2 Tags and LEDs

Tags are passive pills, minimum height 24 px, padding 2 x 12 px. Inset for metadata, strong fill for outcome, yellow for `concept - phase 5` and `analytics - phase 9`, red marker for missing, presence or Library marker for `exists today`. Keep text visible alongside the marker.

Every status LED is a 9 px circle. Off uses a slate fill with a visible status word. Lit uses its own signal without a halo. **Working always blinks orange at 1 s `steps(2)` while work runs**, including the header, rail, tags, scan and verification. Reduced motion holds orange steady with the progress text. Complete and present are steady green, missing steady red. Destination and stage markers never signal work.

### 8.3 Library rows

Use full-width project strips with 58 px minimum height with 8px gaps. Set the 13 px index and 11.5 px path, size and modified time in secondary mono. Place a missing-samples tag by the name if needed. Right-align values over 10 px keys. End with presence LED and text. Open on activation. Never mix roots.

Center a 19 px title and 15 px explanation in an empty list. Below results, show mono range, cursor-pagination note and previous/next actions. Disable each unavailable direction.

### 8.4 Scan and level meters

Group working LED (Section 8.2), 13 px status, 12 px secondary counts, meter and scan action on an inset plane. During scan, blink at 1 s `steps(2)`, update counts and disable the action. Completion holds green and fills the meter.

Use 18 segments 14 px tall, 3 px gaps, inset fill when off, presence fill when lit and action fill for the final three hot segments. On falling levels, hold the highest segment for 1.5 s with a 2 px marker in its color, then drop to the real level. Omit peak hold on Board progress.

### 8.5 Tempo and facts

Set a 76 px fixed-width mono reading beneath `base tempo` with its unit and seal. Keep the digit slots stable. Use action fill, `--on-accent` type, 13 px radius and no overlay.

Share one recessed fact group. Pair each 10.5 px key with its seal, 23 px value and optional 12.5 px unit. Show FL version in 17 px mono, channels, patterns, mixer inserts, automation clips and points, time in FL, span, duration and creation date. Span and duration are inferred. Bind every other seal to actual evidence.

### 8.6 Provenance seals

Set seals in 10px mono on an inset fill with 4px radius and 4px
horizontal padding. Keep the full label beside each fact through wrapping,
focus and selection. Use `extracted` only for directly saved values,
`inferred` for derived values or previews, `unverified` for missing
evidence and `manual` for user entries. Preserve partial and unsupported
wording. No solid, dashed or open perimeter. File presence alone cannot
verify tempo.

### 8.7 Detail sections

Use 16 x 20px padding, aligned figure number, panel title and optional
count. Group 40px minimum rows with 8px gaps. Reserve 26px for a 12px
mono position. Keep 14px/550 names, 12.5px subtext and trailing seals.
Samples lead with presence and a 13px mono filename. Pair insert numbers
with names and show plugins in filled tags.

### 8.8 Pattern preview

Show pattern choices above four rows of 16 steps. Use a 64 px label column, 11 px/550 labels tracked 0.10em, 26 px cells and 4 px gaps. Group empty cells in fours with wider spacing. Lit kick, snare, hat and bass use action, Library, warning and presence fills respectively. Hover raises the cell. Focus uses Section 4.4. Mark the current position with a filled dot and step number. Disable its clock when tempo is unavailable.

Play and stop move only the visual cursor. Click or Space toggles a step on a **preview copy**. Arrows move focus. Capture the pointer on press, toggle the first cell and paint its resulting state across each entered cell in that row. Ignore vertical crossings. Keep the clock running and show painted steps on the next pass. Release retains the preview locally. Mark it `preview · inferred` from the first change. Escape or `discard preview` restores the saved pattern and its original seals. Never write back.

### 8.9 Board

**BW-4 and BW-5 / 2026-12-16.** The five lanes below illustrate seed stages.
Use ranked, editable stages, per-lane pages and card-only movement in the
[delivery guide](../review/visual-unification-guide/README.md#board).
Advance follows the actual next stage. Keep the direct edit key available.
The shipped Board has no concept tag.

Start with the five stages in Section 3.2 order. Give each lane a numbered
folder tab and a fine rule that leads to the project count. Use the stage
color for the tab and the card's progress scale. Position the fader marker
at the exact recorded percentage. Keep zero visible and omit the marker
when progress is unset. Progress represents workflow only.

Give every card the same width and height at a given Board width.
Keep titles within two lines. Share the metadata row between tags,
priority and disposition. Show the modified date when those are unset.
Use the advance row for a stage indicator at the end of the workflow.
Open saved facts, tag editing and project tools inside the card and let
long contents scroll independently. Preserve the close control.

### 8.10 Usage and distribution

Plugin rows use a 150 px name column at 14 px/550, an 18 px inset track, and 12.5 px mono count. Cycle Library, action, presence and warning fills. Histogram bars rise from a shared origin, top corners 4 px, ink fill, highest bucket in action color and 10.5 px mono bucket labels. No decorative chart furniture.

### 8.11 Preferences

Open inside the screen with the screen-entry motion. Back returns to the prior view. Each root row has an inset fill, 22 px folder, medium-weight name, 11.5 px mono path, format and status, count tag and root switch. Mark the active count with presence color. Include `add folder`, startup Choice Field and this footnote.

> Removing a folder from Fruitboard leaves your files in place. Everything stays on this device. No account or telemetry.

### 8.12 Drawing and Anatomy

On the black figure, set the number top left, title beside it, scale opposite and 12px space below. Draw playlist, channel rack and mixer in Section 3.3 inks with 1.4 px strokes, flat clip rectangles and mono layer names tracked 3 px. Place the interaction hint bottom left and the recessed BPM/CH/PAT/MIX table bottom right. Use 8px row gaps and an 11 px legend for evidence and dimensions.

**One model drives both views.** Bind each number, layer label and callout to the same value and provenance. Hover or focus either a row or its part to highlight both. Activation toggles assembled and separated views on `--spring-tab`. Keep the figure static when no corresponding data exists.

For a documentation specimen, separate face, corner facet, construction copy and dimensions along one vertical axis. Join corresponding vertices with 1 px dashed guides. Label each part once and dimension it in red (`--redline` aliases `--missing`) using Section 4.2. Show rest, hover, pressed and disabled beside it. Keep every face parallel to the screen.

## 9. Screen composition

**DS-8b / proposed app icon, 2026-12-16.** In
[Gui's drawing](../review/visual-unification-guide/app-icon-reference-gui-20261216.jpg),
the peel curls away on the left to reveal a lowercase orange *f*. Its
crossbar flows into an audio wave under the thin blue ribs of the fruit.
The [app icon](identity/fruitboard-small.svg) includes its own dark navy
background (`#050914`). Use this same SVG beside the wordmark.

Render the SVG at the intended size so its width rules select the drawing.

| Size | Detail |
| --- | --- |
| 48, 64, 96px | Keep the curled peel, open loop and stem of the *f*, curved grid and double leaf outline. Add finer grid lines as space allows. |
| 24, 32px | Widen the opening, shorten the wave and keep two meridians. The inner leaf line returns at 32px. |
| 16, 20px | Suggest the peel with a break in the outline. Keep the leaf, two curved lines and the orange hook flowing into one wave. |

Gui's visual sign-off gates review. After sign-off, verify native-size
exports in ICO entries and PNGs, including 48 and 256px, and on the
installed shortcut, Explorer, taskbar and window at native sizes and Windows
scaling. This handoff leaves the packaged Split Fruit icon unchanged.

**DS-8c / 2026-12-16.** The [live-text lockup](fruitboard-visual-reference.html#review)
and the sheet header use the [DS-8b fruit](identity/fruitboard-small.svg).
Align the 32px mark, lowercase `fruitboard` in Archivo 22/450 at -0.04em and `fb-01` in
Plex Mono 12/500 on center, with 8px gaps and 8px clear space. On the
`#0d0d0c` ground use drawing ink for `fruit` and the 32px fruit's blue
outline color (`--wordmark-blue`, `#62a9ed`) for `board`. Keep the model
suffix in Mix green (`#35d07f`). Keep the name together as a single word.
Keep actual version and connection text separate. On narrow layouts wrap
the suffix first, then the name as a unit. No ellipsis or duplicate Home
link. Hide decorative imagery from speech and read the name once.

**DS-2, DS-3a/b, DS-6a/b, RL-1 / 2026-12-16.** The table, hardware and
viewport examples below are historical where they differ from 7.1 and the
[revised layout](../review/visual-unification-guide/README.md#2-step-1--shell-navigation-and-surfaces).
Use one in-window route for Preferences, one for Releases/Albums, and
container-based Board tracks. No independent production windows.

**DS-6a / Astra, 2026-12-16.** Launch at 900x600. Target 640x480 logical
client pixels as the desktop host floor while preserving reflow at 320px.
Use [Home activity](../review/visual-unification-guide/README.md#home-activity)
for LP-4 and the [album index and sequence](../review/visual-unification-guide/README.md#releases-and-albums)
for RL-1.

The historical enclosure specimen includes screws, a grille and an orange model suffix. Use the DS-8c wordmark and the revised shell layout for new work.

| Screen | Reading order |
| --- | --- |
| Library | Full-width browser, count and root, present/missing legend, scan bar, search, presence chips, sort, project strips, pager |
| Project detail | Back, strip and path, `fig. 02` dimension, `02a` tempo and facts, `02b` channels and `02c` patterns beside `02d` samples with verify and `02e` plugins + mixer. End with the read-only and provenance notice. |
| Board | Yellow `concept · phase 5` in the head, then arrangement lanes. Keep the concept label until delivered. |
| Plugin Explorer | `exists today` on `fig. 04a · usage` from saved references. Place `fig. 04b · bpm` alongside with yellow `analytics · phase 9`, histogram, project count, missing samples, time in FL and Finalized count. Require trustworthy data before shipping analytics. |
| Preferences | Full-screen overlay within the bezel, root rows, add action, startup choice and safety note |

At **900 px and below**, use two Board columns. Stack facts, paired panels and annotation notes. Keep browser, rack, mixer, arrangement order where present. At **680 px and below**, use a 20 px enclosure radius, reduce padding, hide grille, wrap tabs two per row and turn the rail into a horizontal strip without numbers or footer. Move readings under the name. Use two readout columns with 34 px numbers. If content still cannot fit, §4.4 takes priority.

## 10. Boundaries

Keep the interface English, quiet and read-only. Never add rotary knobs, encoders, patch cables, perspective transforms, `rotateX`, `rotateZ`, floating production windows or idle animation. Keep custom artwork independent of Teenage Engineering branding. Use no generic icon kit or hardcoded component colors. Preserve yellow concept tags and visible evidence in every layout.

“Blueprint” means the drawing language in §2. Exclude Palantir’s Blueprint React toolkit, its components and tokens. Motion references supply behavior only. No GSAP, lazy-line-painter or pixikit runtime is required.

## 11. Open questions

**Historical list / owner decision batch, 2026-12-16.** The ten questions
below are preserved for provenance. Use the December 16 IDs. The
[December 15 questionnaire](../review/owner-open-questions-20261215.md)
used DS-3b for the inspector, DS-4 for pattern preview and DS-5 for overlays.
Those older labels do not authorize an inspector or pattern editing.

| Original question | Current definition |
| --- | --- |
| 1 and 10 | DS-3a, section 7.4. Decorations and exploded controls stay in the sheet. DS-3b now governs the 48rem layout. |
| 2 | DS-8a, section 3.1 |
| 3 | DS-6a in guide step 1, DS-6b in revision 002 |
| 4 and 5 | DS-4 overlays, DS-5 keyboard guide and DS-12a/b recovery in the [delivery guide](../review/visual-unification-guide/README.md) |
| 6 and 7 | DS-7a/b in section 6, DS-8b/c in section 9 |
| 8 | DS-1, section 5. File and distribution checks remain. |
| 9 | DS-13 / Astra, 2026-12-16. Keep the permanent paths below. |

Keep [fruitboard-design-system-reference.md](fruitboard-design-system-reference.md)
for rules, [fruitboard-visual-reference.html](fruitboard-visual-reference.html)
for drawings and [visual-unification-guide/README.md](../review/visual-unification-guide/README.md)
for implementation and evidence. Revise in place to preserve inbound links.
Keep revision dates inside the documents.

Ten decisions remain for owner review.

1. Which physical details ship in the app, including the six keys, screws and grille?
2. Which additional domain colors, if any, are needed beyond the assigned roles?
3. What desktop window minimums and multi-window behavior should be supported?
4. How should tooltips, context menus, dialogs and toasts work?
5. Which error and loading states are needed beyond scan and verify?
6. Which future icons need drawings?
7. What is the app icon and logo lockup beyond the fruit and wordmark?
8. How will Archivo and IBM Plex Mono be licensed and bundled?
9. What permanent filename and location under `docs/design/` should be used?
10. Should the exploded control drawing also ship as an in-app inspector?

## 12. Product mapping

**Superseded / owner DS-2 and RL-1, 2026-12-16.** Section 7.1 replaces
the old product map below. The [guide](../review/visual-unification-guide/README.md)
defines Home activity, contextual Detail and the release journey.

The brief identifies four existing areas. Library maps to the browser, Project detail to the rack and mixer, Plugin Explorer to usage bars, and Preferences to Fields. The Board lane treatment and BPM analytics remain two separately tagged concepts. The proposed visual system replaces the generic dark shell, Segoe UI, Cascadia and Lucide with the enclosure, §5 type and §6 pictograms.

## 13. Sources and exclusions

**DS-1 / 2026-12-16.** Section 5 updates the draft font note below.

| # | Source | What was taken | What was NOT taken |
| --- | --- | --- | --- |
| 1 | [Teenage Engineering UI skill](https://skillmd.com/skills/discountry/teenage-engineering-ui) | Enclosure, modules, labeled hardware, LEDs, status strip, 4 px grid | Uppercase-only copy, single accent, knobs |
| 2 | [Blueprint / Wireframe UI](https://skillsadd.com/superhq-ai/shuru/blueprint-ui) | Connected sections, dimensions, border labels, grid and token checks | Dark page, square-only corners, Inter and JetBrains Mono |
| 3 | [audio/ui](https://www.audio-ui.dev/) | Fields, rocker, meter hold, displays, mixer, LEDs and step gestures | Knob and audio editing |
| 4 | [Bottega Iso 3D Button](https://bottega.ariacode.ca/c/iso-3d-button) | Token-driven prism faces | Tilt and gradients |
| 5 | [OpenStudio](https://github.com/808StaN/OpenStudio) | Browser, rack, arrangement and mixer composition | DAW styling, floating windows, audio and code |
| 6 | [ui-style-skills](https://github.com/jeanclawdvandayum/ui-style-skills) | NERV console, dimensions and callouts | Navy page, knobs, cables and component code |
| 7 | [goozz-ui](https://github.com/goozz-ui/goozz-ui) | Plastic face, wall, shadow and spring | Paper, Liquid Glass, knobs, bounce, toy proportions and soft shadows |
| 8 | [exploded](https://github.com/diip3sh/exploded) | Separated parts, redlines and state strip | Projection, framework and code |
| 9 | [nongeneric](https://github.com/codewithasnari/nongeneric) | Recessed bays, motion curves and reduced motion | GSAP and encoder controls |
| 10 | [lazy-line-painter](https://github.com/merri-ment/lazy-line-painter) | Per-path timing and stagger | Dependency and replay loops |
| 11 | [pixikit](https://github.com/pixikit/pixikit-react) | Six treatments in §4.5 | Rest of kit and idle loops |
| 12 | [archui-lib](https://github.com/devtoti/archui-lib) | Doric edge and border contrast check | Theme, palette and components |
| 13 | [brut-ui](https://www.brut-ui.site/) | Named cut-corner precedent | Styling, palettes and components |
| 14 | [ritmo](https://github.com/Romeu-q/ritmo) | Step painting and Rust/Tauri/React stack comparison | Audio editing, transport and playback |
| 15 | [Locky op1 Lua theme](https://github.com/InsaneArts/locky/blob/main/Sources/Locky/Resources/packages/op1/themes/op1.lua) | Hairline modules, tabular clock and green OLED check | Theme code, Lua runtime and branding |
| 16 | [react-spring](https://github.com/pmndrs/react-spring) | Mass, tension and friction model | Component code and default timed tweens |
| 17 | [motionshelf Anatomy](https://github.com/wheresryan22/anatomy) | Shared model, paired highlights and framed readout | Isometric projection, four-tone shading, WebGL, turning and idle tours |

**License notes from the draft.** Bottega credits a port of mobinkakei’s MIT component on uiverse.io. OpenStudio is GPL-3.0 and informed layout only. React-spring and motionshelf Anatomy are MIT. No reference code, Teenage Engineering logo or brand asset is included. Font distribution remains open.

**Live checks, 2026-12-14.** All three previously missing links returned HTTP 200. The #12 README describes Doric’s sharp edges and contrasting borders. The #14 README names step painting and the Rust/Tauri/React stack. The #15 theme file identifies OP-1 and describes hairline panels, a tabular clock and green OLED. The detailed preview rules in §8.8 are Fruitboard decisions.

## 14. Changelog from the draft

### Four design departures

1. Replaced finish switching with one enclosure. The December 16 DS-9 revision sets a black workspace throughout.
2. Carried a single project strip through three views and linked counts to figures to preserve recognition and shorten navigation.
3. Used dark type on orange and available mono weights for large readings to improve legibility and avoid unsupported font weights.
4. Moved rulers and exploded controls into specimens, simplified tab selection and kept live measurements on the drawing to protect working space.

### Seven inspection items addressed in the specification

1. Clipped ticks — external extensions, measured bounds and short-span leaders (§4.2).
2. Mixed captions — English throughout, including all five owner-specified stages and their exact colors (§3.2).
3. Truncated actions — measured minimum widths, progress labels and wrapping (§4.4).
4. Static working light — one blink rule and reduced-motion exception (§8.2).
5. Incomplete prisms — eight control groups with explicit travel and depth (§4.3).
6. Missing sources — 3 verified, 0 unresolved, 17 rows retained (§13).
7. Unitemized findings — counted here, separately from the 10 open decisions in §11.

These counts cover the supplied inspection list. No rendered implementation was tested.
