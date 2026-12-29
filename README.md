# Fruitboard

A local-first FL Studio project library and production tracker for organizing,
analyzing, and finishing music.

## Current status - 2026-12-19

Reviewed merged baseline: [28fc508](https://github.com/guilhermebmichelin-create/fruitboard/commit/28fc508).
Phases 0 and 1 are accepted. The owner marked
[Phase 2 accepted with known gaps](docs/review/phase-2-integration/acceptance-2026-09-14.md),
and P2-08 remains Partial. Phase 3 FLP Intelligence is active. The owner
approved default `analysis-jobs` activation on 2026-12-19; broader Phase 3 exit,
performance qualification and public distribution remain separately gated.

Owner decisions 2026-12-16 (RM-2/RM-3) annotation: Phase 3 exit scope is
defined by RM-2 as the generic parser path (event walker plus era detection,
fail soft); the three exact builds 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530
are verified test fixtures only, and era support, sample resolution,
arrangements/duration, MIDI, automation, and mixer-effects are backlog slices,
one field at a time with preregistered fixtures. Performance budgets are
targets for future validation, not certification; current measurements are
characterization only. P0-C legal review remains pending under RM-6. Full
record: [owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

- **Windows development workflow:** the default desktop build scans enabled
  local NTFS roots and automatically analyzes eligible FLP projects through the
  supervised Rust parser. Later scans skip unchanged files with a current
  successful result. Gui approved this default activation on 2026-12-19; media
  playback remains disabled by default. See the
  [owner decision](docs/review/owner-decisions-20261219.md).
  [field reliability matrix](docs/review/flp-intelligence-readiness/field-reliability.md)
  records the supported fields and limitations across 58 committed files and
  four exact saved builds (the three verified builds plus the promoted FL 21
  build `21.2.2.3914`). [PR #404](https://github.com/guilhermebmichelin-create/fruitboard/pull/404)
  displays the detected saved version when a build is unverified.
- **Library:** the development app displays saved project facts, channels,
  sample and plugin references, Plugin Explorer groups, pattern names and
  counts, qualified ordinary-note sequences and ordinary mixer record names.
  Explicit sample checks observe eligible absolute paths and project-relative
  candidates within the selected local NTFS root. Placeholder, external-folder
  and cloud resolution remain open.
  [Installed notes review](docs/review/installed-notes-397/README.md) ·
  [Installed sample checks](docs/review/project-relative-installed-20261028/README.md)
- **Open in FL Studio:** Windows detection checks FL Studio uninstall entries
  and standard Image-Line install folders. With multiple detected versions,
  Fruitboard offers the version chooser whenever the user opens a project and
  preselects the last successfully opened version. One detected version opens
  directly; with none detected, the existing `.flp` Windows association
  remains the fallback.
- **Saved automation counts:** Project Details displays Automation Clip and
  editable control-point totals for the qualified FL Studio 26.1.0.5530 /
  96 PPQ layout. The installed review checked confirmed zero, one clip with
  two points, an unverified-build explanation and persistence across restart.
  Curve targets, coordinates, Playlist placement and MIDI summaries remain open.
  [PR #429](https://github.com/guilhermebmichelin-create/fruitboard/pull/429) ·
  [Installed validation](https://github.com/guilhermebmichelin-create/fruitboard/actions/runs/44521556690)
- **Resources:** batching current Plugin Explorer reads reduced the observed
  native 2,000-entry p95 from 491 ms to 161 ms. Both windows exceeded the
  background CPU guard. A current-source repeat passed the guard at 2,000
  entries with a p95 of 161.96 ms against the proposed 200 ms target.
  Installed checks verified the 2,001-entry limit and a 64 MiB analysis
  job. Startup and whole-app resource qualification remain open.
  Separately, the scanner's historical warm p95 was 10,173 ms against its
  original 10,000 ms target.
  Owner decision 2026-12-16 (RM-4, clarified 12:44/12:45 BRT): the earlier
  9,000-11,000 ms range was replaced by an upper-bound-only criterion -
  pass = warm-scanner p95 <= 11,000 ms, with no lower bound (no floor). The
  10,173 ms measurement and the re-measured 6,719 ms p95 (median 6,268 ms,
  n=10) are inside it, and the gap is closed as met. F1
  `custom-9995` is the documented standard baseline (its 10,005-observation
  ResourceLimit quirk is a known limitation, not fixed now); F3 100k was
  measured in merged #537 (failed ResourceLimit, peak 264.6 MiB vs 128 MiB
  limit) and design PR #535 is merged. Per RM-3, the resource budgets are
  targets for future validation, not certification; current measurements are
  characterization only.
  [PR #430](https://github.com/guilhermebmichelin-create/fruitboard/pull/430) ·
  [Phase 3 resource plan](docs/review/phase3-qualification-306/budget-proposal.md)
- **Repository:** GitHub requires pull requests and the eleven configured
  checks on up-to-date branches (Owner decision 2026-12-16 RM-9:
  `flp-parser-portable` is now required on `main`; the earlier wording counted
  ten). Secret scanning, push protection and Dependabot are enabled. CodeQL and
  dependency review are informational and not required contexts yet; the
  [2026-12-21 audit](docs/review/security/issue-148-activation-audit-20261221.md)
  records the exact settings, open findings, and owner-only steps.
  [Development workflow](DEVELOPMENT.md#github-governance) ·
  [Security reporting](SECURITY.md#vulnerability-handling)

The [Phase 3 follow-through](docs/review/development-status-20261121/README.md)
maps open issues to merged evidence and records the next Windows checks,
the cross-build prerequisite and the decisions still needed for the checkpoint.
The [November 11 assessment](docs/review/development-status-20261111/README.md)
and [archived README status](docs/archive/readme-status-20260929.md) preserve
historical evidence at their recorded sources.

## Development

The repository pins Node, pnpm/Corepack, Rust, and an isolated Python research
environment. Start with [DEVELOPMENT.md](DEVELOPMENT.md); after installing the
pinned tools, `pnpm check` is the single local verification entry point and
`pnpm dev` launches the Windows desktop shell.

CI mirrors that gate through stable per-area jobs. The working agreement
requires eleven checks before an owner merge, now enforced by GitHub on `main`
(Owner decision 2026-12-16 RM-9: `flp-parser-portable` is now required; the
earlier wording counted ten); see [the live governance verification and
historical policy](DEVELOPMENT.md#github-governance).

The foundation shell's information hierarchy, responsive evidence,
accessibility coverage, and intentional limitations are recorded in the
[Issue #13 visual review](docs/review/issue-13/README.md) (historical
low-fidelity shell evidence; the current Blueprint workspace, Board, and
album views landed in PR #800 and PR #833). The first persisted
workflow has separate [Issue #16 interaction evidence](docs/review/issue-16/README.md).
The [Issue #18 Windows evidence](docs/review/issue-18/README.md) feeds the
[Phase 1 checkpoint](docs/PHASE_1_REVIEW.md).

The historical virtual Google Drive scan-root experiment is described in
[its safety and validation note](docs/research/drive-virtual-experimental.md).
It is manual-scan-only, does not infer missing files, and passed one partial
Stream-files host run for manual scans of freshly created, hydrated files
(offline placeholders, mirrored comparison, and disconnect remain untested).
Filesystem scanning is included in the default desktop build; FLP analysis is
enabled by default through `analysis-jobs` (owner decision 2026-12-19, above).

Owner decision 2026-12-16 (RM-8): Google Drive folders are a later-phase
exploration item, not a current feature. The experimental Preferences add
action is not supported, and no phase number is assigned. The linked
experimental note records historical research only; it is not a currently
supported opt-in path. Full record:
[owner-decisions-20261216](docs/review/owner-decisions-20261216.md).

Start with [the Phase 1 review brief](docs/PHASE_1_REVIEW.md); Phase 0 remains
available in its [accepted review brief](docs/PHASE_0_REVIEW.md).

## Architecture documents

- [Architecture](ARCHITECTURE.md)
- [Data model](DATA_MODEL.md)
- [FLP parser boundary](FLP_PARSER.md)
- [License and distribution intent](LICENSE_INTENT.md)
- [Synchronization](SYNC.md)
- [Security and privacy](SECURITY.md)
- [Development workflow](DEVELOPMENT.md)
- [Roadmap](ROADMAP.md)
- [Architecture Decision Records](docs/adr/README.md)

## Product principles

- FLP files are read-only inputs. Fruitboard never edits their binary content.
- Core desktop functionality is local-first and requires no account.
- Google Drive metadata sync is explicit and optional.
- Extracted, inferred, and manually entered data remain distinguishable.
- Automatic grouping and matching suggestions are reversible.
- No telemetry or third-party tracking is enabled by default.

Distribution and third-party parser licensing remain gated; see
[LICENSE_INTENT.md](LICENSE_INTENT.md).

## Repository

The canonical repository is public since 2026-09-07 at
`github.com/guilhermebmichelin-create/fruitboard`. Public visibility changes the
repository, not the product rules: privacy rules are unchanged (no telemetry or
third-party tracking), FLP files remain read-only inputs, private paths and
project data stay out of commits and logs, review evidence discipline still
applies, and merge authority is exercised only for reviewed, checked pull
requests; agents prepare and review changes, while owner acceptance and
decision authority remain separate. A documentation merge does not accept
Phase 2 or authorize production scanning.
