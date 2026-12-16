# Fruitboard — Design system reference

Owner review · 2026-12-14 · drawing 001 · fb-01

Fruitboard is a local desktop library for FL Studio projects. Find a project by name, recognize it by its contents and see what still needs attention. The app never writes to a `.flp`, plays audio or edits music. Removing a scan root leaves its files in place. No account or telemetry.

This sheet specifies the proposed design. Feature status follows the supplied brief. All sample project data is fictional. Dimensions are in CSS pixels unless a unit says otherwise.

## 1. One object, two distances

From across the desk, see a pale aluminum instrument with a row of colored index tabs, one orange action and a clear tempo reading. Up close, see how it was built. A cut corner exposes a solid side wall. A dashed edge shows where the wall ends. A fine rule connects a reading to the part it describes.

Draw each element once. Teenage Engineering supplies the scale and restraint, technical drawing supplies the labels and evidence, and a flat wireframe prism supplies depth. All three belong to the same object. No finish picker, wireframe mode, perspective or rotary controls.

### The project strip

Give every project a recognizable strip. Keep its contents in this order from the Library row through the detail header and onto the Board card.

| Index | Project | Tempo | Channels | Patterns | Mixer | Presence |
| --- | --- | --- | --- | --- | --- | --- |
| 07 | night bus | 128 bpm · extracted | 18 ch · extracted | 12 pat · extracted | 6 mix · extracted | present |

This example shows the reading order. On screen, each value carries its §8.6 seal. The mixer count means inserts. The index belongs to the current filtered list. Omit it outside that context. Never use it as project identity.

In Library, align readings vertically so the eye can follow one column down the list. Open a row and its strip becomes the head of the drawing. The tempo enlarges. The three counts become an index into the detail sections. Return to the same row, keyboard focus, filter and scroll position. On a narrow card, wrap whole value-and-seal pairs below the name in the same order.

On detail only, print the destination figure above each count. Hover or focus `18 ch` and a 1 px construction line joins it to `fig. 02b`. Activate it to bring the channels into view and focus their heading. Pair patterns with 02c and inserts with 02e. When a route would cross text or leave the viewport, highlight the matching figure numbers instead. Use shallow key geometry for these links. Keep the Library row a single target.

**Design test.** Cover the project name. The real readings, missing-file status and saved pattern should still help someone recognize the track. Never generate decorative waveforms or plausible project numbers to fill space.

## 2. Drawing language

| Mark | Meaning and placement |
| --- | --- |
| Solid data edge | A value read directly from the file. Pair with `extracted`. |
| Dashed data edge | A derived value or temporary preview. Pair with `inferred`. |
| Open space and `unverified` | Evidence is missing. Never substitute zero. |
| Fine dashed line | Construction, hidden edge, projection or leader. Keep it off the data baseline. |
| Ticked dimension | A measured extent with a number and unit. Use time, bars or counts for projects and pixels for specimens. |
| Figure number | Reading order within the drawing. Cut the label through the top rule on a patch of the local surface. |
| Colored fin | Identifies a destination. A stage marker identifies a Board lane. Neither proves a fact. |

**Callouts.** Use one 1 px dashed leader per part, a 45° elbow and a 2 px anchor dot on the part. Set the label in 10 px mono, secondary ink on light and construction ink on black. If the line crosses other drawing detail, use a 1.5 px outlined box with a 4 px chamfer and 4 × 8 px padding. Name a real part or reading. Keep leaders clear of type and each other.

**Title block.** Put the figure number at top left and the drawing identity at top right. Use 10 px mono. A full drawing can read `fig. 02 · night bus`, `no. 001 · fb-01`, `scale 1:1 · unit: bars`, `rev. 2026-12-14`. State a scale only when the drawing supports it. Small sections need only their figure and name.

## 3. Color and material

Use role tokens throughout. Matte Plastic controls sit in a pale enclosure. Black is the drawing surface. Keep the work area light, including when it contains a black figure. No gradient, gloss, grain, glass, translucent control or blurred control shadow.

### 3.1 Surfaces and signals

| Token | Value | Use |
| --- | --- | --- |
| `--enclosure` / `--seam` | `#e7e7e2` / `#d0d0c8` | Frame and 1 px module joints |
| `--surface` / `--inset` | `#f6f6f2` / `#ecece6` | Working plane and recessed fields |
| `--face` / `--wall` / `--top` | `#fbfbf8` / `#c8c8bf` / `#ffffff` | Neutral key prism |
| `--ink` / `--secondary` | `#151513` / `#55554f` | Text, structure and secondary copy |
| `--action` / `--action-wall` / `--action-top` | `#ff4d00` / `#d63e00` / `#ff6a2b` | Primary face, wall and top |
| `--nav-library` / `--focus` | `#2e62d6` | Library fin and keyboard focus |
| `--nav-project` / `--present` | `#1d9e63` | Project fin and confirmed presence |
| `--nav-board` / `--working` | `#ff4d00` | Board fin and work in progress |
| `--nav-plugins` | `#9a9a94` | Plugins fin |
| `--warning` / `--missing` | `#f2b705` / `#e0311d` | Concept or warning fill and missing markers |
| `--reverse` / `--reverse-wall` / `--reverse-top` | `#151513` / `#0d0d0c` / `#55554f` | Selected key or transport face, wall and top |

Use ink text on orange, yellow and pale faces, surface text on reverse faces. Pair every status color with words or a distinct mark. Keep small missing counts in ink next to a red mark. Focus is a 3 px solid `--focus` outline, offset 2 px.

### 3.2 Board stages

| Built-in name | Token | Value |
| --- | --- | --- |
| Idea | `--stage-idea` | `#f2b705` |
| Sketch | `--stage-sketch` | `#8dbbff` |
| Arrangement | `--stage-arrangement` | `#ff4d00` |
| Mix | `--stage-mix` | `#35d07f` |
| Finalized | `--stage-finalized` | `#b7aaff` |

Use the color on the lane edge and its marker. Keep the name in ink. Sketch and Mix have their own values even where a navigation color looks similar.

### 3.3 Black drawing surfaces

| Token | Value | Use |
| --- | --- | --- |
| `--drawing` / `--drawing-ink` / `--drawing-note` | `#0d0d0c` / `#f0f0ea` / `#a9a9a0` | Ground, linework and captions |
| `--drawing-header` / `--figure` | `#ff6a2b` / `#f2b705` | Header strip and figure number |
| `--reading` / `--construction` | `#2fbf82` / `#6fd8d8` | Data and wireframe leaders |
| `--playlist` / `--rack` / `--mixer` | `#2fbf82` / `#5b8cff` / `#ff6a2b` | Project linework |
| `--display` / `--phosphor` | `#101010` / `#7fd08a` | Recessed readout table only |

Confine the NERV console language to black drawings. Use mono readings, horizontal scanlines at 6% behind the marks, a 28 px white grid at 5.5% and 1 px construction guides in drawing ink at 45%, dash pattern `4 5`. Cyan marks construction only. Keep figure numbers yellow even inside an orange header.

## 4. Construction and motion

### 4.1 Frame

Use a 4 px spacing grid with steps 4, 8, 12, 16, 20, 24, 28, 32, 40, 48 and 64. Use 2 px structural outlines, 1.5 px secondary divisions and 1 px drawing guides. Related sections share one outline and one internal rule. Use dashed 1.5 px construction dividers for fact cells, detail sections and Board lanes.

Corner radii are 26 px for the enclosure, 14 for the bezel, 7 for the inner screen, 13 for joined panels, 11 for the scan and root housings, 10 for cards and black figures, 9 for inputs, 5 for tracks and steps, 4 for seals and 2 for meter segments. Cut pressable corners by 4 px. Round only passive pills, LEDs and the sliding root switch fully.

### 4.2 Dimensions that fit

Keep construction dimensions in specimens and real project measurements in drawings. A button in the app never grows a ruler on hover.

1. Project both measured endpoints outward with perpendicular 1 px dashed extension lines at 55% opacity. Leave a 4 px break at the object. Extend each line 2 px past the dimension rule.
2. Put the 1 px dashed rule outside the entire painted object, including maximum travel, wall, shadow and focus ring. Start its centerline at least 8 px beyond that envelope. Center a perpendicular 3 px tick at each end.
3. Center a 10 px mono label in a break in the rule with 4 px clear on each side. If it cannot fit between ticks, keep the ticks at true scale and extend a leader to the label beyond the nearer end. For a 3 px wall, the label always goes outside.
4. Reserve layout space for the union of extensions, strokes, ticks, leader and actual text bounds, plus 4 px on every side. Keep at least 4 px between text and object. Shift the rule farther out as needed. Expand the figure or move the annotation to a free edge before clipping. Include this space in the SVG viewBox and parent layout.

Check all four edges at enlarged text size. The `3 px` label measures the resting wall. A live specimen showing a 4 px hover wall must read `4 px`.

### 4.3 Every pressable face

Draw the face, a solid down-right wall and a narrow up-left top with flat paths or pseudo-elements. Bind `--prism-face`, `--prism-side` and `--prism-top` to a §3.1 triplet. Set `--prism-extrude` to the current wall depth. Clip the white 55% dashed 1 px hidden edge to the wall. Mark the four cuts with 2 px ink dots at 60% on full-size faces. Omit dots on shallow and compact faces. All shadows are hard ink offsets with zero blur.

Each triple below reads **rest / hover / pressed** in pixels. Face travel is vertical, positive downward. Top and shadow give visible top width and downward shadow offset.

| Control | Face | Travel | Wall | Top | Shadow |
| --- | --- | --- | --- | --- | --- |
| Screen tab | Neutral with destination fin | 0 / −1 / 2 | 3 / 4 / 1 | 2 / 2 / 0 | 3 / 3 / 1 |
| Compact tab | Neutral with destination fin | 0 / −1 / 1 | 2 / 3 / 1 | 1 / 1 / 0 | 2 / 2 / 1 |
| Action, pager, verify, play or stop | Action, neutral or reverse | 0 / −1 / 2 | 3 / 4 / 1 | 2 / 2 / 0 | 3 / 3 / 1 |
| Board advance | Neutral, reverse on hover | 0 / −1 / 1 | 2 / 3 / 1 | 1 / 1 / 0 | 2 / 2 / 1 |
| Rail, back, figure and chassis keys | Neutral, action for scan | 0 / 0 / 1 | 1 / 1 / 0 | 1 / 1 / 0 | 1 / 1 / 0 |
| Chip, segment and Field choice | Neutral, reverse when selected | 0 / 0 / 1 | 1 / 1 / 0 | 1 / 1 / 0 | 1 / 1 / 0 |
| Rocker, per half | Neutral | 0 / 0 / 2 | 1 / 1 / 0 | 1 / 1 / 0 | 1 / 1 / 0 |
| Project row | Surface with neutral edges | 0 / 0 / 1 | 1 / 1 / 0 | 1 / 1 / 0 | 1 / 1 / 0 |

Shallow neutral and surface faces use inset fill on hover. The shallow scan key brightens its top like the primary action. Selected chips, segments, rail keys and rocker halves hold pressed geometry after release. Keep selected fill on hover. The rocker adds a hard 1 px inset seam on its sunk side. Tabs indicate selection independently of momentary travel. Recessed inputs, sliding tracks and pattern cells have their own direct interactions.

### 4.4 State and label contract

- Apply focus-visible to every interactive target, including rows, steps and drawing links. Keep it visible through hover, press and selection. Reserve 5 px outside the target. Move only the painted face during a press.
- Disabled wins over hover and press. Use 40% opacity, default cursor, no extrusion, dots, shadow, movement or activation. Keep progress and provenance outside the dimmed control.
- Minimum single-line width equals both borders, both horizontal paddings, all fixed marks, 8 px per gap and the widest complete label across states in the rendered font. For a 16 px icon action this is **60 px + label width**. Measure stacked labels by their widest line. Reserve both `verify presence` and `verifying…`.
- Wrap the group first. If one control still exceeds its container, wrap words inside it, grow the height and keep the icon fixed. The minimum wrapped width uses the longest word in the same formula. Break an oversized word only as a last resort. Never clip, ellipsize, shrink type or hide the label. Recheck after fonts load and at 200% text size.

### 4.5 Motion

| Token | Mass | Tension | Friction | Settle | Use |
| --- | --- | --- | --- | --- | --- |
| `--spring-press` | 0.8 | 550 | 30 | ~140 ms | Press, sink and release |
| `--spring-tab` | 1 | 300 | 28 | ~200 ms | Fin growth and diagram separation |

Clamp overshoot at rest. CSS fallback is `cubic-bezier(0.2, 0.9, 0.25, 1)` at the same durations. Ease screen entry over 220 ms with a fade and 5 px rise. Tab color and switch travel take 180 ms. Step the silent playhead at `60000 / bpm / 4` ms without smoothing.

On a drawing's first mount, reveal paths up to 120 px in 300 ms, up to 320 px in 500 ms and longer paths in 800 ms. Stagger by 60 ms with `ease-in-out`. Draw dashed construction last. Overlap starts to finish within 1.2 s. Never replay on hover or rerender.

| Effect | Single home and trigger |
| --- | --- |
| `split-flap` | Tempo digits that change, 180 ms each |
| `dot-matrix` | Black figure readout display, static after paint |
| `scanline` | One horizontal sweep down the scan meter in 1.6 s linear, repeated only during scanning |
| `marching-border` | Concept panel perimeter, 1.2 s per cycle while marked concept |
| `outline-draw` | First paint of custom icons, path timings capped at 400 ms per icon |
| `extrude-text` | Documentation hero wordmark only, static 3 px down-right ink extrusion |

Allow one animated treatment per region. The status LED and meter occupy separate regions. Pause decorative motion during dragging or painting. With reduced motion, jump to final geometry, show solid icons and complete paths, swap digits instantly, hide the sweep, hold concept dashes still and keep working LEDs steadily lit. Preserve the stepped playhead and real progress updates.

## 5. Typography and copy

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
| Fact and wordmark | Sans | 23 / 500 and 22 / 600 | −0.03em and −0.04em |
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

Draw on `0 0 24 24` in `currentColor` with circles, rectangles, triangles and open paths. Use one stroke weight per icon, normally 2 px with round caps and joins. No emojis, stock library glyphs or brand assets. Mark icons beside labels `aria-hidden` and `focusable="false"`; omit titles, roles, tab stops and handlers. Supply a specific English `aria-label` for any icon-only control. Keep meaning in visible text or control state, never in fill alone.

| Symbols (aliases once)           | Meaning                                                               | Construction                                                                                               | Weight and state pair                                                                                                    |
| -------------------------------- | --------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------ |
| `fruit`                          | wordmark home link                                                    | Radius 7.5 circle under a curved leaf arc.                                                                 | 2.2; one contour on pale or reverse fill.                                                                                |
| `home`                           | home action                                                           | House outline under a roof chevron with a doorway.                                                         | 2; paired with "open home".                                                                                              |
| `library`                        | Library tab and project index                                         | Three spines, last leaning.                                                                                | 2.4; same drawing for tab and index.                                                                                     |
| `project`                        | Project tab and Detail identity                                       | Two solid note heads with stems and a slanted beam.                                                        | 2; solid heads plus one beam stroke.                                                                                     |
| `board`                          | Board tab                                                             | Three top-aligned unequal columns, outer two outlined and longest middle filled.                           | 2; one drawing.                                                                                                          |
| `plugins`                        | Plugins tab and Explorer link                                         | Two prongs, U body and cable stub.                                                                         | 2; one drawing.                                                                                                          |
| `setup`                          | Preferences setup key                                                 | Three horizontal sliders with ring handles.                                                                | 2; one drawing.                                                                                                          |
| `search`                         | find/search controls and no-match state                               | Radius 6.5 circle with 45° handle.                                                                         | 2.2; lens reused in folder search.                                                                                       |
| `folder-search`                  | folder/root empty state                                               | Tabbed folder beside the shared lens construction.                                                         | 2; paired with explicit empty copy.                                                                                      |
| `folder` (`root`, `open folder`) | root row, root field, folder setup, unavailable Board and open folder | One tabbed folder outline with a horizontal lip.                                                           | 2; action text distinguishes opening.                                                                                    |
| `scan`                           | scan status, scan now and retry                                       | Four inward corner brackets and one horizontal sweep line.                                                 | 2.2; paired with state text.                                                                                             |
| `play`, `stop`                   | playback reference controls                                           | Solid direction triangle and solid square.                                                                 | 2; filled; the separate media player stays outside this migration.                                                       |
| `back`, `forward`                | Back and forward actions                                              | Left and mirrored right chevrons.                                                                          | 2.4; Back returns and forward opens.                                                                                     |
| `previous`, `next`               | paging                                                                | Solid direction triangles facing separate end bars.                                                        | 2; disabled states keep visible words.                                                                                   |
| `advance`                        | advance to next stage                                                 | Horizontal shaft ending in a right chevron, no end bar.                                                    | 2.2; busy text replaces the label.                                                                                       |
| `check`                          | present or complete presence                                          | Complete tick.                                                                                             | 2.6; paired with "present".                                                                                              |
| `missing-check`                  | missing file presence                                                 | Same tick contour broken visibly in its rising arm.                                                        | 2.6; state pair with `check`, always beside "missing".                                                                   |
| `star`                           | rating and favorite                                                   | Closed five-point contour with alternating long and short radii; outline and filled keep the same contour. | 2; pressed value has an outline and visible numeric reading; favorite changes text and `aria-pressed`; never fill alone. |
| `move-up`, `move-down`           | stage reorder                                                         | Centered vertical shaft with open head, reflected vertically.                                              | 2; first and last disabled states keep visible names.                                                                    |
| `add`                            | add stage                                                             | Equal horizontal and vertical arms crossing at center.                                                     | 2; paired with "add stage".                                                                                              |
| `history`                        | Board history disclosure                                              | Open-rim clock with two hands meeting at the center and a short return at the open rim.                    | 2; show/hide label; distinct from timeline drawings.                                                                     |
| `refresh`                        | scan retry and refresh details                                        | Open circular return ending in an arrowhead.                                                               | 2; spins only while active and stays steady under reduced motion.                                                        |
| `freshness`                      | Board freshness and stale results                                     | Two vertical measures with short end ticks.                                                                | 2; paired with stale or current words.                                                                                   |
| `unavailable`                    | unavailable root or view                                              | Outlined frame with one diagonal slash.                                                                    | 2; paired with reason copy.                                                                                              |
| `cancel`                         | cancel scan or action                                                 | Diagonal cross.                                                                                            | 2; paired with "cancel".                                                                                                 |
| `disclosure`                     | details and section disclosure                                        | One downward hinge, rotated while expanded.                                                                | 2; label and `aria-expanded` carry state.                                                                                |
| `alert`                          | warning or error                                                      | Triangle with stem and solid dot.                                                                          | 2; paired with alert text, never alone.                                                                                  |
| `sort`                           | sort field                                                            | Three shortening rules with left end ticks.                                                                | 2; visible "sort by" label.                                                                                              |
| `project-file`                   | Library file row and project identity                                 | Folded sheet with two rules.                                                                               | 2; decorative beside filename.                                                                                           |
| `open-project`                   | open project action                                                   | Diagonal shaft leaving a frame through its open corner.                                                    | 2; paired with action text.                                                                                              |
| `timeline-scale`                 | Detail dates group ("project timeline")                               | Ruled horizontal time scale with measured ticks.                                                           | 2; distinct from Board history clock.                                                                                    |
| `channels`                       | channels and instruments                                              | Three vertical channel lines with short cross ticks.                                                       | 2; captioned group.                                                                                                      |
| `patterns`                       | patterns and notes                                                    | Divided pattern grid.                                                                                      | 2; captioned group.                                                                                                      |
| `automation`                     | automation counts                                                     | Stepped envelope.                                                                                          | 2; captioned group.                                                                                                      |
| `mixer`                          | mixer inserts                                                         | Two vertical tracks with staggered faders.                                                                 | 2; captioned group.                                                                                                      |
| `samples` (`audio`)              | samples and plugins; reference waveform                               | Five-peak polyline.                                                                                        | 2; captioned group.                                                                                                      |
| `tempo`                          | tempo reference mark                                                  | Full clock circle with two hands.                                                                          | 2; reference only; history clock has the open-rim return.                                                                |
| `placeholder`                    | future or empty sections only                                         | Empty frame with projected corner.                                                                         | 2; never enables future sections.                                                                                        |
| `detail-header`                  | Project Detail header                                                 | Offset sheets.                                                                                             | 2; captioned by project.                                                                                                 |
| `detail-metadata`                | metadata section                                                      | Inspection frame with diagonal stem and return corner.                                                     | 2; captioned section.                                                                                                    |
| `detail-versions`                | versions section                                                      | Overlapping files with folded corners.                                                                     | 2; captioned section.                                                                                                    |
| `detail-dependencies`            | dependencies section                                                  | Three connected nodes.                                                                                     | 2; captioned section.                                                                                                    |
| `detail-exports`                 | exports section                                                       | Unequal bars on a baseline.                                                                                | 2; captioned section.                                                                                                    |
| `detail-tasks`                   | tasks section                                                         | Checked cell and end tick.                                                                                 | 2; captioned section.                                                                                                    |
| `detail-timeline`                | timeline section                                                      | Vertical rail with three dated ticks.                                                                      | 2; distinct from Board history clock and timeline scale.                                                                 |

Display at 21 px on full index tabs, 19 px in the rail, 22 px on the brand mark, root rows and black icon sheet, 17 px in search fields and compact tabs, 16 px on actions, Back, paging, disclosures, stars and section glyphs, and 14 px on advance. Caption each specimen. Document new drawings here before use.

## 7. Controls

Use §§4.3–4.5 for travel, hover, press, release, selection, focus, disabled behavior and sizing throughout.

### 7.1 Index tabs

| Key | Name | Mono subtitle | Fin |
| --- | --- | --- | --- |
| 1 | library | `01 · collection` | `--nav-library` |
| 2 | project | `02 · detail` | `--nav-project` |
| 3 | board | `03 · production` | `--nav-board` |
| 4 | plugins | `04 · explorer` | `--nav-plugins` |

Minimum height 58 px, padding 8 × 16 px, 1.5 px outline. Place the icon before the stacked name and subtitle. Cut a 5 px colored fin into the left edge with 45° hatching at 60%. Project it down-left 3 px at rest, 4 on hover, 1 during press and 5 when selected. Use `--spring-tab` on selection. Keep the face neutral.

At right, draw a 9 px target with 1 px ticks at top and right. Inactive ring 22%, empty center. Hover strengthens the ring. Selected (`aria-pressed="true"`) lights the ring and 4 px center steadily. Compact specimens use 40 px minimum height, 13 px label, 4 px fin and 2 px resting projection. Ignore number shortcuts while typing.

### 7.2 Rail and back key

Use a 158 px rail with fruit and wordmark, then 44 px minimum keys with 13.5 px/500 labels and mono indices 01–05. Repeat the tabs and add Preferences. Current page uses `aria-current="page"` and reverse fill. Footer shows the root LED and two 11.5 px lines for root, format and last scan. The back key uses a chevron, 13 px/550 label, 0.06em tracking and 38 px minimum height.

### 7.3 Actions

Use 40 px minimum height, 16 px horizontal padding, 2 px outline and 8 px icon gap. Reserve action fill for one primary task per view, such as `scan now` or `add folder`. Use neutral for paging and verification, reverse for the silent playhead. On primary hover brighten the top to `--action-hover-top` (`#ff7a3d`). Keep the front fill steady. Disable scan and verify during work and show `scanning…` or `verifying…` with a separate orange LED blinking at 1 s `steps(2)` per §8.2.

### 7.4 Chassis key specimen

Minimum height 48 px, outline 2 px, 10 px secondary mono sublabel. Map six keys to real operations. Scan opens Library and scans the current root. Previous and next move within the filtered projects. Search opens Library and focuses search. Missing toggles the missing-only filter. Setup opens Preferences. Disable unavailable actions. Shipping this row remains open.

### 7.5 Selection, switches and Fields

- **Chips** use 38 px minimum height, 16 px horizontal padding, 2 px outline and `aria-pressed`. Use for all/present/missing, pattern selection and startup choice. Joined segments share a 2 px outline and dividers, 36 px minimum height, 12 px/550 type and 0.08em tracking.
- **Root switch** uses a 54 × 30 px track, 2 px outline and 22 px ink thumb. Hover strengthens the outline from secondary to ink. Press toggles `aria-checked`. On moves the white thumb right over presence fill. Use `role="switch"` and the root name. The entire Switch Field activates once.
- **Rocker** uses a 54 × 30 px split key with 2 px outline. Press either side to sink it and raise the other. Use for hardware binary choices such as missing-only. Name both positions and expose the checked state.
- **Search and sort** use recessed 42 px minimum fields with 2 px secondary outlines that turn ink on hover. Press focuses search or opens sort. Use a secondary placeholder, 13.5 px/550 select text and the shared focus ring. Sort by most recent, name a–z, path, largest or oldest.
- **Settings** occupy one inset row each, name first, value last, 1 px seam between rows. Parameter supports type, step and scrub with units and precision. Slider fills to value and supports horizontal drag and arrow steps. Choice sinks the selected segment. Switch toggles across the row. Select opens a menu. Use input states for editable surfaces and shallow key states for pressable parts. Never make a saved project fact settable.
- **Advance** spans the card, minimum height 36 px, 1.5 px outline, 12 px/550 type. Show the next stage with the advance arrow. Finalized shows `open project`.
- **Shortcut specimens** use 12 px mono inside a 1.5 px outline with a 3 px bottom edge. They are static legends.

## 8. Components

### 8.1 Screen head

Use a 2 px bottom rule, lowercase screen title, 13.5 px secondary metadata with mono counts and right-aligned status tags. Under a project title, show the full path in 12.5 px mono.

### 8.2 Tags and LEDs

Tags are passive pills, minimum height 24 px, 1.5 px outline, padding 2 × 12 px. Outline for metadata, reverse for outcome, yellow for `concept · phase 5` and `analytics · phase 9`, red outline for missing, presence or Library marker for `exists today`. Keep text visible alongside the marker.

Every status LED is a 9 px circle. Off uses secondary ink at 35%. Lit uses its own signal with an 8 px halo at 55%. **Working always blinks orange at 1 s `steps(2)` while work runs**, including the header, rail, tags, scan and verification. Reduced motion holds orange steady with the progress text. Complete and present are steady green, missing steady red. Destination and stage markers never signal work.

### 8.3 Library rows

Use full-width project strips with 58 px minimum height and 1.5 px shared rules. Set the 13 px index and 11.5 px path, size and modified time in secondary mono. Place a missing-samples tag by the name if needed. Right-align values over 10 px keys. End with presence LED and text. Open on activation. Never mix roots.

Center a 19 px title and 15 px explanation in an empty list. Below results, show mono range, cursor-pagination note and previous/next actions. Disable each unavailable direction.

### 8.4 Scan and level meters

Group working LED (§8.2), 13 px status, 12 px secondary counts, meter and scan action in a 2 px inset frame. During scan, blink at 1 s `steps(2)`, update counts and disable the action. Completion holds green and fills the meter.

Use 18 segments 14 px tall, 3 px gaps, ink at 14% when off, presence fill when lit and action fill for the final three hot segments. On falling levels, hold the highest segment for 1.5 s with a 2 px marker in its color and a 1 px dashed tick above, then drop to the real level. Omit peak hold on Board progress.

### 8.5 Tempo and facts

Set a 76 px fixed-width mono reading beneath `base tempo` with its unit and seal. Keep the digit slots stable. Use action fill, ink type, 2 px ink outline, 13 px radius, hard shadow `0 4px 0`, 24 px grid in white at 16% and a cropped white circle at top right. Keep grid and circle clear of numerals.

Share one 2 px fact frame. Pair each 10.5 px key with its seal, 23 px value and optional 12.5 px unit. Show FL version in 17 px mono, channels, patterns, mixer inserts, automation clips and points, time in FL, span, duration and creation date. Span and duration are inferred. Bind every other seal to actual evidence.

### 8.6 Provenance seals

Set seals in 10 px mono with a 1.5 px edge, 4 px radius and 4 px horizontal padding. Place one beside each fact and channel row, including compact readings. Keep it visible through selection, wrapping and focus.

| Seal | Edge | Condition |
| --- | --- | --- |
| `extracted` | Solid | Read directly from the saved file |
| `inferred` | Dashed | Calculated, estimated or changed in a preview |
| `unverified` | Open ends | No confirmed value or check |

Never put a solid data line or an extracted seal on an inference. A frame outlines a module. It cannot establish the provenance of its contents. A file can be present while its tempo remains unverified.

### 8.7 Detail sections

Use 16 × 20 px padding, a panel title and optional count. Punch the figure label through the top edge. List rows are at least 40 px tall with a 1.5 px rule except after the last row. Reserve 26 px for a 12 px mono position. Use 14 px/550 names, 12.5 px subtext and trailing seals. Samples lead with presence and a 13 px mono filename. Pair insert numbers with names and show plugins in outline tags.

### 8.8 Pattern preview

Show pattern choices above four rows of 16 steps. Use a 64 px label column, 11 px/550 labels tracked 0.10em, 26 px cells and 4 px gaps. Off is ink at 12%, every fourth at 22%. Lit kick, snare, hat and bass use action, Library, warning and presence fills respectively. Hover outlines the cell in secondary ink. Focus uses §4.4. The playhead is a 2.5 px inset ink ring. Disable its clock when tempo is unavailable.

Play and stop move only the visual cursor. Click or Space toggles a step on a **preview copy**. Arrows move focus. Capture the pointer on press, toggle the first cell and paint its resulting state across each entered cell in that row. Ignore vertical crossings. Keep the clock running and show painted steps on the next pass. Release retains the preview locally. Mark it `preview · inferred` from the first change. Escape or `discard preview` restores the saved pattern and its original seals. Never write back.

### 8.9 Board

Use five joined inset lanes in §3.2 order, minimum height 300 px, 2 px shared frame, 16 px/500 headers, colored stage markers and mono counts. Each surface card has a 2 px outline, hard `0 3px 0` shadow, 14.5 px/550 name, folded project strip, 11 px mono time in FL, ten 8 px progress segments and an advance action. Progress represents workflow only.

### 8.10 Usage and distribution

Plugin rows use a 150 px name column at 14 px/550, an 18 px track with a 2 px outline, and 12.5 px mono count. Cycle Library, action, presence and warning fills. Histogram bars rise from a 2 px baseline, top corners 4 px, ink fill, highest bucket in action color and 10.5 px mono bucket labels. No decorative chart furniture.

### 8.11 Preferences

Open inside the screen with the screen-entry motion. Back returns to the prior view. Each root row has a 2 px outline, 22 px folder, medium-weight name, 11.5 px mono path, format and status, count tag and root switch. Mark the active count with presence color. Include `add folder`, startup Choice Field and this footnote.

> Removing a folder from Fruitboard leaves your files in place. Everything stays on this device. No account or telemetry.

### 8.12 Drawing and Anatomy

On the black figure, set the number top left, title beside it, scale opposite and a 1 px white rule at 35% below. Draw playlist, channel rack and mixer in §3.3 inks with 1.4 px strokes, flat clip rectangles, dashed guides and mono layer names tracked 3 px. Place the interaction hint bottom left and the recessed BPM/CH/PAT/MIX table bottom right. Use dashed row rules and an 11 px legend for evidence and dimensions.

**One model drives both views.** Bind each number, layer label and callout to the same value and provenance. Hover or focus either a row or its part to highlight both. Activation toggles assembled and separated views on `--spring-tab`. Keep the figure static when no corresponding data exists.

For a control specimen, separate face, wall, shadow, construction copy and dimensions along one vertical axis. Join corresponding vertices with 1 px dashed guides. Label each part once and dimension it in red (`--redline` aliases `--missing`) using §4.2. Show rest, hover, pressed and disabled beside it. Keep every face parallel to the screen.

## 9. Screen composition

Frame fixed working panels with `fruitboard fb-01`, orange model suffix, ready LED and a strip showing model, mode, root and version. In the enclosure specimen, inset 16 px screws 12 px from each corner with 2 px secondary rings, slots at 38° and 75% opacity. The grille uses 9 × 3 dots of 7 px with 6 px gaps at 28% ink. Neither responds to input.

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

The brief identifies four existing areas. Library maps to the browser, Project detail to the rack and mixer, Plugin Explorer to usage bars, and Preferences to Fields. The Board lane treatment and BPM analytics remain two separately tagged concepts. The proposed visual system replaces the generic dark shell, Segoe UI, Cascadia and Lucide with the enclosure, §5 type and §6 pictograms.

## 13. Sources and exclusions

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

1. Replaced finish switching and layered revisions with one pale enclosure and black figures to keep the drawing distinct from the workspace.
2. Carried a single project strip through three views and linked counts to figures to preserve recognition and shorten navigation.
3. Used ink on orange and available mono weights for large readings to improve legibility and avoid unsupported font weights.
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
