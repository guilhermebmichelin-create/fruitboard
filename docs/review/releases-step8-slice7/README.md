# Releases step 8 slice 7 — project version choices

The screenshots show the real Fruitboard shell and Releases page in Vite
with Chromium 143 on Linux. The source base is
`4b9c9e9a2b15818e1c94444ab88146b796d8b825` plus this slice's changes.
Captures were prepared on 2026-12-31.

A temporary fake platform, Board and in-memory album store supplied synthetic
projects, exports and choices. The store simulated a failed save and a
previous choice outside the displayed album. No FLP or audio files were opened.
The captures cover browser UI behavior. Windows installation, native IPC and
persistent storage require separate verification.

| File | View |
| --- | --- |
| `desktop-options.png` | 1440 × 900, project choices editor |
| `desktop-saved.png` | 1440 × 900, saved choices |
| `narrow-edit.png` | 390 × 844, project choices editor |
| `narrow-reload.png` | 390 × 844, unconfirmed save and reload |

## Manual reproduction

1. Open a release containing a track with multiple project files and audio
   exports. Choose **View exports** and find **Project choices**.
2. Choose **Edit project choices**. Select a current project file and a final
   audio export. Choose **Save choices** and verify the summary and keyboard
   focus. The release's album version remains unchanged.
3. Open another release containing the same project. Verify that the project
   choices are shared while the album version remains independent. Clear
   either choice and confirm that the other stays unchanged, including when
   it belongs to a file outside the displayed album.
4. Check that rejected or unavailable exports cannot be newly selected. Cancel
   an edit and verify that no choices were saved.
5. Simulate an unconfirmed save. Use **Reload project choices** to read the
   saved state before editing again. Check keyboard focus, long labels and
   narrow layouts. Archived tracks remain read-only.
