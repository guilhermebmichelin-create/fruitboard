# Releases step 8 slice 2 — owned-cover UI screenshots

Captured 2026-12-29 in the Vite browser preview (no Tauri host, no local
Rust build) against the real `ReleasesPage` mounted with a temporary mock
native store that returns owned-cover albums. The harness route and file
were removed before committing; these PNGs are the retained evidence.
The shell's offline "Connection unavailable" banner is a browser-preview
artifact (no desktop service in this environment), not part of the
change.

Source base: `84acf88607ffe2f67af60cb72a317e0aacf23850` (origin/main,
includes #838 `51540866` and #840 `84acf886`) plus the uncommitted slice 2
working tree at capture time. Copies also kept outside the repo at
`%TEMP%\fruitboard-releases-step8-slice2-evidence\`.

| File                         | Shows                                                                  |
| ---------------------------- | ---------------------------------------------------------------------- |
| `desktop-list.png`           | Collection: owned thumbnail card, "Cover unavailable" card, print card |
| `desktop-detail-cover.png`   | Album detail with owned cover, picker, warnings, backend bounds        |
| `desktop-remove-confirm.png` | Remove confirmation ("original file and other albums stay")            |
| `narrow-list.png`            | Narrow collection with owned thumbnail card                            |
| `narrow-detail-cover.png`    | Narrow album detail with owned cover                                   |
| `narrow-detail-picker.png`   | Narrow picker: dimensions, advisory warnings, bounds copy              |
