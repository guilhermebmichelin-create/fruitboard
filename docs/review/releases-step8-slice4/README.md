# Releases step 8 slice 4 — track removal and undo

Captured on 2026-12-29 from the real shell, ReleasesPage and AlbumProvider
in Vite using Chromium 143. The source base was
`1754bba16fb50f6f4fd879b078107437e2e93042` plus this PR's Undo changes.

A temporary fake platform and Board, a note-search stub and an in-memory album
store supplied synthetic tracks, versions and save results. The store
simulated a temporary undo failure and a conflict. These captures show the
browser UI. They do not verify Windows installation, native IPC or persistent
storage.

| File | View |
| --- | --- |
| `desktop-undo-offer.png` | 1440 × 900, removal offer |
| `narrow-undo-offer.png` | 390 × 844, removal offer |
| `narrow-undo-error.png` | 390 × 844, temporary failure and retry |
| `narrow-restored.png` | 390 × 844, restored track |

## Manual reproduction

1. Open an active album with at least three tracks. Give the middle track
   multiple versions and choose a version for this album.
2. Tab to the middle track's remove button and press Space. Check that the
   track disappears and focus moves to **Undo removal**.
3. Activate **Undo removal**. Check the original position and selected
   version, the restored-track announcement and keyboard focus on the row.
4. Repeat with a simulated temporary undo failure. Check that the offer
   remains available for retry. For an uncertain result, check that
   **Reload albums** refreshes the tracklist and clears the offer.
5. Check the last-track case, a later removal that replaces the offer and
   re-adding the same track. Verify that another album keeps its own order and
   version choice.
