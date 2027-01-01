# Releases step 8 slice 3 — audio requirement screenshots

Captured on 2026-12-29 from the real shell, ReleasesPage and AlbumProvider
in Vite using Chromium 143. A temporary fake platform and Board, note-search
stub and in-memory album store supplied the data and simulated readiness and
save failures. The captures do not establish installed Windows behavior,
persistent storage or native IPC operation.

The source base was `278c36b899b49c6abddf2ad299e11e6f9168e1c7` plus the source
changes in this PR.

| File | View |
| --- | --- |
| `desktop-required.png` | 1440 × 900, audio required |
| `narrow-optional.png` | 390 × 844, audio optional |
| `narrow-required.png` | 390 × 844, audio required |
| `narrow-save-error-alert.png` | 390 × 844, failed save and reload action |

## Manual reproduction

1. Open an active album with a mix of finalized tracks, a suggested export,
   a track without audio and an archived track.
2. Tab to **Require audio for this album** and press Space. Check that the
   suggested export counts, the silent track becomes not ready and the
   archived track remains excluded from the active count.
3. Open another album containing the same project. Its audio requirement
   remains unchanged. Return to the first album and clear the checkbox.
4. Simulate a save failure when toggling the setting. Check that the previous
   value remains visible and the alert offers **Reload albums**. Reload to
   verify the current value, then retry the change.
5. At a narrow width, check that track readiness and its blocking reasons
   remain readable across the available width.
