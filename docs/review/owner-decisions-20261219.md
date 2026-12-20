# Owner decisions: 2026-12-19

## Owner decision: default analysis activation

Date and time: 2026-12-19 09:37 BRT. Decision maker: Gui.

Gui approved Gabumon's recommendation to enable the existing `analysis-jobs`
feature in the standard/default desktop build. The existing startup hook then
runs the background worker: eligible FLP projects discovered under enabled
local NTFS roots are parsed with the packaged Rust sidecar. Later scans skip
unchanged files with a current successful result.

Media playback remains disabled by default. This composition decision does not
close the broader Phase 3 compatibility, performance qualification, or public
distribution gates.

## Owner decision: FL 21 era-profile promotion

Date and time: 2026-12-19 15:05 BRT. Decision maker: Gui.

Following PR #633 (`21.2.2.3914` owner-existing save verification), Gui
authorized promotion of the FL 21 era only (not FL 2024):

- **D3 = Option A:** accept the PP-2 alternative expectation set of
  owner-confirmed facts plus frozen independent test-time PyFLP-community
  2.3.0 and flpkit 0.9.0 readings with no divergence; no FL 21 GUI evidence
  or GUI reopen is required or claimed because FL 21 is no longer installed.
- **C4/C6 approved:** a sanitized derived fixture is permitted with no private
  owner data; the raw owner `.flp` never enters the public repository.
- **D5/C13 confirmed:** `FL21` profile version 1, exact build `21.2.2.3914`,
  qualified fields `savedVersion`, `baseTempoBpm`, `channelCount`, stored
  `channelNames` and stored raw `sampleReferences`; layout-qualified fields
  and generator names remain unsupported and no FL 22/FL 23 slot is created.
- The exact approved sanitized fixture, frozen expectations and privacy packet
  are recorded in
  [fixtures/parser-corpus/FIXTURE_APPROVAL.md](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md)
  and the Fixture corpus manifest.

This is a CRITICAL parser activation. The implementation PR opens for the
owner's explicit go and is not merged automatically; production release and
Phase 3 acceptance are not implied.
