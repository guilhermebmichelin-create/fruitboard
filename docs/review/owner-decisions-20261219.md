# Owner decision: default analysis activation

Date and time: 2026-12-19 09:37 BRT. Decision maker: Gui.

Gui approved Gabumon's recommendation to enable the existing `analysis-jobs`
feature in the standard/default desktop build. The existing startup hook then
runs the background worker: eligible FLP projects discovered under enabled
local NTFS roots are parsed with the packaged Rust sidecar. Later scans skip
unchanged files with a current successful result.

Media playback remains disabled by default. This composition decision does not
close the broader Phase 3 compatibility, performance qualification, or public
distribution gates.
