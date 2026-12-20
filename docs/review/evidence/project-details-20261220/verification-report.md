# Fruitboard project-details GUI evidence

Date: 2026-12-20

## Verification

- Built the Windows analysis Smoke package from `origin/main` at `6be1fee3d211b0c7e199a2034ede4e8dd0430eeb`.
- Used the isolated `com.fruitboard.desktop.foundation-smoke` profile.
- Scanned the `Test` root in Fruitboard: 4 files observed, 1 directory visited, 4 total files.
- All four detail views loaded matched saved details and reported `analysis finished`. The old “project details are unavailable in this version” message did not appear.

| File shown in the Library screenshot | Tempo | Channels | Patterns and notes | Mixer inserts |
| --- | ---: | ---: | --- | --- |
| `Chords 250.flp` | 110 BPM | 55 | Unsupported; no verified count | Unsupported; no verified value |
| `Chords 315.flp` | 130 BPM | 21 | 22 extracted | Unsupported; no verified count |
| `Chords 320.flp` | 130 BPM | 11 | 12 extracted | Unsupported; no verified count |
| `Chrods 251.flp` | 130 BPM | 10 | Unverified; no verified count | Unverified; no verified value |

The details screenshot shows the saved FL Studio version `26.1.0.5530`, tempo `130 BPM`, 21 channels, and 22 patterns and notes for the selected details view. The displayed file name is in the Library screenshot. Other channel names and sample-reference contents are excluded from this repository report; no sample paths are included.

The FL Studio version chooser appeared with multiple choices. I canceled it without selecting a version or launching FL Studio.

## Screenshots

- `library-4-projects-1280x800.png` — 1280×800 Library view with all four Test projects in dark theme.
- `project-details-loaded-1280x800.png` — 1280×800 matched details view in dark theme.

Only these two PNGs and this report are included in this evidence folder. No `.flp` files or source-code changes are included.
