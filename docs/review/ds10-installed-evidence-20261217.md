# DS-10 installed-app and GUI evidence — 2026-12-17

**Scope:** evidence collection only. No Fruitboard source, component tests, or accessibility finding was changed or fixed.

This report supplies installed-app evidence requested by the [DS-10 re-audit](a11y-ds10-reaudit-20261217.md), the [owner decision DS-10](owner-decisions-20261216.md#L307-L312), and section 6 of the [Phase 8 gate-readiness audit](phase-8-gate-readiness-20261217.md#L265-L296). Rendered evidence is stored separately from component-test evidence on the dedicated branch [evidence/ds10-installed-gui-20261217](https://github.com/guilhermebmichelin-create/fruitboard/tree/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217).

## Build and install provenance

- The installed app was built from **2076cef3e72d6f510fc553b6856ce2e11e3c6680**, the then-current origin/main head (#575). The source worktree was clean and detached at that commit.
- The evidence build used the analysis-jobs package feature with the repository's Windows NSIS package configuration and a private, external evidence overlay. Command:
  **pnpm --filter @fruitboard/desktop exec tauri build --ci --no-sign --config src-tauri/tauri.package.conf.json --config <external DS-10 overlay> --features analysis-jobs --bundles nsis**
- Existing isolated Cargo outputs were reused. A preliminary packaging-smoke artifact was not used for evidence because Library scanning was disabled in that package. The successful analysis-jobs package was installed and run from the isolated per-user application identity **com.fruitboard.desktop.ds10evidence20261217**; Fruitboard version **0.1.0**.
- NSIS installer SHA-256: **8358D863D65A1B965A300F663E90FD58842FB302BF1C9F3876F3D8975B82C6C6**. Installed executable SHA-256: **7CC978BBFF2E7FEF8F90390303AF4663AEC646233D0829207E199968DCAF1771**. WebView2/Edge runtime: **159.0.4402.55**.
- The installed app scanned an owner-approved synthetic FL Studio template (DS10 Sample.flp; SHA-256 **d3caba4e6e1a2cd47074b7b6e0f115d9d896e6da2e95705baff0777ef06b30ae**). Library showed one file; Board showed the project in Idea; Project Detail opened. The UI reported that metadata and dependencies could not be read safely, and exports were unavailable in this package. These visible states are retained as evidence, not changed.
- Storage readings: C: was **41.30 GiB** free before the successful package build; its estimated 8 GiB output left **33.30 GiB**, above the required 30 GiB reserve. It was **41.36 GiB** after build, **41.08 GiB** after screenshot capture, and **41.03 GiB** after closing the app and releasing the host lock. The post-build cache recheck later detected hardlink aliases and did not certify that cache for another build; no further Cargo build was run.
- After the build, live origin/main advanced to **db9aece1cf3f4b721f69e6ab49517a8bb5ff05b7** (#573, “Add full-store Board and Library filters”). The captured app and every result below remain pinned to **2076cef3**; none of the #573 code was built or mixed into the evidence. Since #573 changes Library and Board, this evidence must not be treated as a run of the newer main UI.

## Rendered axe and contrast results

Axe Core **4.14.0** ran inside the installed WebView2 app with the color-contrast rule enabled. Counts below are from rendered states, not jsdom/component tests.

| View | CSS viewport | Axe pass groups | Violations | Incomplete rules | Contrast pass / fail / incomplete nodes | Minimum measured passing ratio |
| --- | --- | ---: | ---: | ---: | --- | --- |
| Library | 1280×800 | 49 | 0 | 1 | 54 / 0 / 12 | 4.64:1 |
| Board | 1280×800 | 51 | 0 | 2 | 35 / 0 / 12 | 4.55:1 |
| Project Detail | 1280×800 | 48 | 0 | 1 | 40 / 0 / 21 | 8.41:1 |
| Library | 400×844 | 48 | 0 | 1 | 25 / 0 / 8 | — |
| Board | 400×844 | 50 | 0 | 2 | 24 / 0 / 5 | — |
| Project Detail | 400×844 | 48 | 0 | 1 | 29 / 0 / 10 | — |

The measured desktop minima were selector #library-root-select (foreground #f0f0ea, background #686b75), selector #board-sort (#f0f0ea on #516f91), and selector .rail-wordmark__board (#62a9ed on #000000). Axe could not determine backgrounds for some text over pseudo-elements, so those nodes remain incomplete. Zero axe contrast failures applies only to pairs axe could evaluate; it is not a complete manual contrast pass. Manual readings for stage marks, badges, LED outlines, control boundaries, and focus-ring contrast remain outstanding.

Full rendered results:

- Desktop: [Library axe JSON](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-library-1280x800.json), [Board axe JSON](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-board-1280x800.json), [Project Detail axe JSON](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-project-detail-1280x800.json).
- Narrow: [Library axe JSON](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-library-400x844.json), [Board axe JSON](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-board-400x844.json), [Project Detail axe JSON](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-project-detail-400x844.json).

## Keyboard and focus

Each trace sent 30 real VK_TAB key events through Win32 and recorded UI Automation focus after every key plus WebView focus events, outline styles, and visible bounds.

| View | CSS viewport | UIA Tab steps | WebView focus events | :focus-visible events | Temporarily off-viewport |
| --- | --- | ---: | ---: | ---: | ---: |
| Library | 1280×800 | 30 | 28 | 28 | 2 |
| Board | 1280×800 | 30 | 29 | 29 | 0 |
| Project Detail | 1280×800 | 30 | 28 | 28 | 1 |
| Library | 400×844 | 30 | 29 | 29 | 1 |
| Board | 400×844 | 30 | 30 | 30 | 0 |
| Project Detail | 400×844 | 30 | 28 | 28 | 1 |

Visible focus generally used a solid 2.4px outline. One Board and one Project Detail trace also encountered a visible browser auto outline (0.8px) on the edit-summary control. The off-viewport events were transient skip-link transitions. In the 1280×800 Board trace, the 30th Tab moved UI Automation focus to the WebView document root; the last DOM focus event was visible, but the document root had no DOM focus ring.

The JSON logs contain the full focus order: [Library desktop](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/focus-library-1280x800.json), [Board desktop](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/focus-board-1280x800.json), [Project Detail desktop](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/focus-project-detail-1280x800.json), [Library narrow](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/focus-library-400x844.json), [Board narrow](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/focus-board-400x844.json), [Project Detail narrow](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/focus-project-detail-400x844.json).

## Forced-colors and reduced-motion

**Forced colors:** Windows High Contrast was enabled for the installed app. WebView2 reported forced-colors active on Library, Board, and Project Detail; each rendered axe run had zero violations. The original Windows High Contrast flags (102) were restored and verified, and WebView2 then reported forced-colors none. Contrast pass/fail/incomplete nodes were Library 54/0/14, Board 35/0/14, and Project Detail 40/0/21. Results: [mode/restoration record](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/forced-colors-results.json); [Library axe/contrast](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-forced-colors-library-1280x800.json), [Board axe/contrast](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-forced-colors-board-1280x800.json), [Project Detail axe/contrast](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-forced-colors-project-detail-1280x800.json).

**Reduced motion:** Windows Settings > Accessibility > Visual effects > Animation effects was turned Off through UI Automation. Windows reported client-area animations disabled; WebView2 reported prefers-reduced-motion reduce. After each route settled, body/button/link computed animation and transition durations were 0.01ms, scroll behavior was auto, and zero animations were running. All three views returned zero axe violations. The original Animation effects setting was restored to On and verified; WebView2 returned to no-preference. Contrast pass/fail/incomplete nodes were Library 54/0/14, Board 35/0/14, and Project Detail 40/0/21. Results: [mode/restoration record](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/reduced-motion-results.json); [Library axe/contrast](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-reduced-motion-library-1280x800.json), [Board axe/contrast](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-reduced-motion-board-1280x800.json), [Project Detail axe/contrast](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/axe-reduced-motion-project-detail-1280x800.json).

## Screenshots

The captures are direct CopyFromScreen images of the running installed app. The physical display was 1920×1080 at 120 DPI (devicePixelRatio=1.25): the 1280×800 CSS viewport is a 1600×1000 PNG, and the 400×844 CSS viewport is a 500×1055 PNG. The app supports the narrow layout.

| State | Screenshot evidence |
| --- | --- |
| Normal Library | [1280×800](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/library-1280x800-css.png) · [400×844](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/library-400x844-css.png) |
| Normal Board | [1280×800](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/board-1280x800-css.png) · [400×844](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/board-400x844-css.png) · [project card after scroll](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/board-card-1280x800-css.png) |
| Normal Project Detail | [1280×800](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/project-detail-1280x800-css.png) · [400×844](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/project-detail-400x844-css.png) |
| Visible keyboard focus | [Library skip link](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/library-focus-skip-link-1280x800.png) · [Board search](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/board-focus-visible-tab-1280x800.png) · [Project Detail open action](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/project-detail-focus-visible-tab.png) |
| Forced colors | [Library](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/forced-colors-library-1280x800-css.png) · [Board](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/forced-colors-board-1280x800-css.png) · [Project Detail](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/forced-colors-project-detail-1280x800-css.png) |
| Reduced motion | [Library](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/reduced-motion-library-1280x800-css.png) · [Board](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/reduced-motion-board-1280x800-css.png) · [Project Detail](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/reduced-motion-project-detail-1280x800-css.png) |

## NVDA and remaining gaps

NVDA was not installed. This was rechecked against running processes, command lookup, AppX packages, common per-user/system paths, and uninstall registry entries. No software was installed beyond the authorized isolated Fruitboard app build. There is no NVDA speech log and no human interpretation of screen-reader output; this remains a material DS-10 gap.

The #561 re-audit snapshot classifies 4 of 19 findings as closed by code/component tests, 3 as partial, and 12 as open. These installed captures add rendered evidence but do not change those source/test classifications or fix findings. In addition to NVDA and manual contrast readings, the wider DS-10 coverage still needs other routes and states (Plugin Explorer, Preferences, Home, loading, empty, error, fatal, and startup), 320/390/1100 widths, 200% text, coarse-pointer checks, and review against the newer #573 Library/Board UI.

The evidence bundle contains 16 screenshots, raw rendered axe JSON, six keyboard/focus traces, mode/restoration records, and SHA-256 provenance in the [capture manifest](https://github.com/guilhermebmichelin-create/fruitboard/blob/evidence/ds10-installed-gui-20261217/docs/review/evidence/ds10-installed-gui-20261217/capture-manifest.json). No component suite or full pnpm check was run; component tests and this installed-app evidence remain separate.
