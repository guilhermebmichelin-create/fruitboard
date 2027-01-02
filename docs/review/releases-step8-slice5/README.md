# Releases step 8 slice 5 — album version selection

The screenshots use the real Fruitboard shell, Releases page and AlbumProvider
in Vite with Chromium. The source base is the local undo tree
`d7647b24d469645e00d311b3746f4c34e81ee76b` (the Git tree of commit
`de41007912dd3eb581fca71a023cc3f87befc77b`), plus this PR's version-picker
changes. Captures were prepared on 2026-12-30.

A temporary fake platform and Board, a note-search stub and an in-memory album
store supplied synthetic tracks, versions and save results. The store simulated
a delayed save and an unconfirmed result. The captures cover browser UI behavior.
They do not establish Windows installation, native IPC or persistent storage.

| File | View |
| --- | --- |
| `desktop-picker.png` | 1440 × 900, version menu open |
| `narrow-picker.png` | 390 × 844, version menu open |
| `narrow-error.png` | 390 × 844, unconfirmed save with previous version |
| `narrow-success.png` | 390 × 844, selected version after a successful save |

## Manual reproduction

1. Open an active release with at least three tracks. Give the middle track
   multiple project files and include the same project in a second release.
2. Tab to the middle track's **Album version** selector. Press Enter, use the
   arrow keys to choose another file and press Enter. Verify the row stays in
   position, its project link points to the selected file and focus returns
   to the selector.
3. Open the second release. Its version stays as previously selected. The
   project's current and final versions stay unchanged.
4. Simulate an unconfirmed save. Check that the previous version stays
   visible and the alert offers **Reload albums**. Reload to check the saved
   selection, then retry if needed.
5. Repeat with a release that has no selected version. Choose the first file
   and verify it becomes selected. Check a long filename in the menu at narrow
   widths and confirm archived releases remain read-only.
