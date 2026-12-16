# PR #532 live resize verification

**Verdict: PASS.** The freshly built PR head reflowed Project Detail to the compact shell immediately after the direct 1280x800 to 400x844 resize. The immediate and after-focus checks both showed no horizontal overflow or visible right-edge clipping, and the compact layout hid the rail footer.

## Build and profile

- Source branch: `fix/detail-resize-clip`
- Built head: `4d23798af2be00038b66d5c555f2a9bc84ac2769`
- Fresh executable SHA-256: `63E46B36429431B5287360F9E5E861AB15D566714538DB8070F5DF0C005C6B2B`
- Client build: Node 24.20.0, `pnpm.cmd` 11.25.0; `tauri build --no-bundle` completed successfully. No automated tests were run for this capture-only task.
- App used the isolated Tauri profile `com.fruitboard.desktop.pr532resize20261216`.
- A clearly labeled synthetic project record was seeded into isolated app storage solely to reach Project Detail. No scanner ran and no scan results were fabricated. The “last scan” timestamp shown in the UI is fixture metadata, not a real scan; the default build’s scanning feature is disabled.

## Exact resize and checks

1. Launched the fresh build with a 1280x800 logical client area, opened the labeled synthetic project from Board, and captured Project Detail.
2. Resized the same native window directly to a 400x844 logical client area with `SetWindowPos` (`SWP_NOZORDER | SWP_NOACTIVATE`). There was no navigation, reopen, or click-away before the immediate screenshot.
3. The immediate 400x844 capture reported `data-shell-layout="compact"`; document width was 385/385 (`clientWidth`/`scrollWidth`), main content was 343/343, no visible content extended outside the viewport, and the rail footer was hidden.
4. After that screenshot, focus was moved away and verified lost (`document.hasFocus=false`). Fruitboard was brought forward, then a native mouse click landed in a blank part of its compact header at client coordinates (250,35 logical; 360,63 physical at 120 DPI). The after-focus capture reported `document.hasFocus=true` and the same compact, unclipped measurements.
5. The 1280x800 baseline reported `data-shell-layout="wide"`, 1280/1280 document width, and the wide rail footer present.

The 400px title and project filename wrap, and the page scrolls vertically as expected. A narrow strip of the underlying green window is visible at the extreme left outside the rounded app content in the after-focus capture; it does not cover project content. There is no right-edge clipping or horizontal overflow.

## Database and storage

- Production database SHA-256 before launch: `2BCFA5280019737C327C6B091F99EF23B6695032D9482960EE4D1917616D66D8`
- Production database SHA-256 after app exit: `2BCFA5280019737C327C6B091F99EF23B6695032D9482960EE4D1917616D66D8`
- C: free space: 33.27 GiB at the first stop-check (33.26 GiB at the recorded build preflight), 31.54 GiB before cache cleanup, and 33.04 GiB after cleanup.
- The single task-owned build cache was `C:\Users\guilh\.t3\caches\fruitboard-capture-pr532-resize-verify-20261216` (owner: Luna, this verification run). It was removed after app exit. Its inventory was 1.671 GiB across 3,875 files and 719 directories; it had no reparse points and no active process references. C: free space increased by 1.51 GiB as measured immediately around deletion. Build logs, provenance, fixture/profile data, screenshots, and this report remain outside the cache in `C:\Users\guilh\fruitboard-evidence\pr532-resize-verify-20261216`.

## Captures

All PNGs have the requested logical dimensions. At 125% Windows scaling, each was captured from the physical client area with `System.Drawing.CopyFromScreen`, then resampled to the requested logical dimensions.

| Capture | Dimensions | SHA-256 |
| --- | ---: | --- |
| `project-detail-1280x800.png` | 1280x800 | `FA14B9D62703B5B3631D125D100906882DB84CF0CB6234CBF36172089982D22A` |
| `project-detail-400x844-after-direct-resize.png` | 400x844 | `37634E376CA8A9A4F846EB3123DC8E34FCF93FAD3E265217B1FB3C42635C4E55` |
| `project-detail-400x844-after-focus.png` | 400x844 | `274C3FA6928FA01BA2C06F046AAA4656B6F6D6056B2A2A6A7B69EF6FB3BBB0C2` |
