# Board joint geometry and 400px overflow evidence

Visual verification for the two fixes in this branch. The client was built with
`TAURI_ENV_PLATFORM=windows pnpm --filter @fruitboard/client build` and served
from the generated `dist` bundle. Playwright drove Chrome with synthetic board
data, a classic 15px vertical scrollbar, and device pixel ratio 1.25 for the
400 physical px captures.

## Fix 1: diagonal header and freshness joints

The header and freshness rules now use one `::after` masked with the shared
14x6 `--joint-corner` path `M9 5 L13 1 H1 V5`. The header joint sits at the
trailing end of the rule (`right: 0`, `bottom: 0.125rem`) and uses each
stage's `--stage-color` through `--joint-color`. The freshness joint sits at
the leading end (`left: 0`, `top: 0.125rem`) and uses the border-strong or
stale warning color. Both old `::before` ticks are removed.

| Evidence | File |
| --- | --- |
| Desktop board at 1280x800 | [desktop-board.png](desktop-board.png) |
| Desktop stage header joint | [desktop-header-joint.png](desktop-header-joint.png) |
| Desktop stale freshness joint | [desktop-freshness-joint.png](desktop-freshness-joint.png) |
| Narrow board at 400physical/125% | [narrow-400px-125pct-after-board.png](narrow-400px-125pct-after-board.png) |

Computed styles at desktop and narrow widths showed:

- header `::after`: `14px` x `6px`, `mask-image` containing
  `M9 5 L13 1 H1 V5`, `right: 0px`, `bottom: 2px`, stage colors
  `rgb(242, 183, 5)`, `rgb(141, 187, 255)`, `rgb(255, 77, 0)`,
  `rgb(53, 208, 127)`, and `rgb(183, 170, 255)` for the five stages;
- header `::before`: `content: none`;
- freshness `::after`: `14px` x `6px`, the same diagonal mask,
  `left: 0px`, `top: 2px`, and stale warning color `rgb(255, 191, 123)`;
- freshness `::before`: `content: none`.

## Fix 2: 400 physical px / 125% horizontal overflow

At a 400 physical px window and 125% scaling the CSS viewport is 320px. With
the 15px vertical scrollbar present, only 305px remain for layout.

| State | Viewport | Client width | Scroll width | Horizontal overflow | Body `min-inline-size` |
| --- | --- | ---: | ---: | ---: | --- |
| Old `body { min-inline-size: 320px }` injected for comparison | 320px CSS | 305px | 320px | 15 CSS px (18.75 physical px, about 19px) | 320px |
| This branch | 320px CSS | 305px | 305px | 0px | 0px |
| This branch desktop | 1280px CSS | 1265px | 1265px | 0px | 0px |

The before-rule capture shows the horizontal scrollbar and the exact 15 CSS px
/ 19 physical px shift; the after capture has only the vertical scrollbar and
no horizontal scrollbar or shift.

- [Before-rule narrow capture with horizontal scrollbar](narrow-400px-125pct-before-rule.png)
- [After narrow capture without horizontal scrollbar](narrow-400px-125pct-after.png)

The 11-vs-10 location-card counts behavior was intentionally not changed.
