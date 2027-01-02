# Releases step 8 slice 6 — track audio exports

The screenshots show the Fruitboard shell and Releases page in Vite with
Chromium. The source base is
`a5866cc02c46494add3d367df140f6c1c4af5688` plus this slice's changes.
Captures were prepared on 2026-12-31.

A temporary fake platform and Board, a note-search stub and an in-memory
album store supplied synthetic tracks and export metadata. The store simulated
a delayed read and a temporary failure. No audio files were opened. The
captures cover browser UI behavior. They do not establish Windows installation,
native IPC or persistent storage.

| File | View |
| --- | --- |
| `desktop-audio.png` | 1440 × 900, export list with review and availability states |
| `narrow-audio.png` | 390 × 844, export list with a long filename |
| `narrow-error.png` | 390 × 844, temporary read failure and retry |
| `narrow-empty.png` | 390 × 844, no associated exports |

## Manual reproduction

1. Open a release with a track that has several associated audio exports.
   Tab to **View audio exports** for the track and press Enter.
2. Check the export names, source project versions, dates, formats, review
   states and availability. Newest exports appear first. An available
   suggested or confirmed export counts toward audio availability, while
   missing, offline, denied, unavailable and rejected exports do not.
3. Press Escape or choose **Close**. Verify focus returns to the track action.
   Open the same song in another release and check that it shows only that
   release's associated versions.
4. Use **Refresh exports** to read the current data again. With a simulated
   read failure, use **Try again** and verify the list loads. Open a track
   without associated exports to check the empty state.
5. At narrow widths, check that a long filename wraps and the dialog remains
   usable with the keyboard. Viewing the list does not select a final export
   or change the release.
