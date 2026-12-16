# Project artwork handling — design proposal

Status: **Design only — no code, storage, or migration changes (ROADMAP Phase 6 outline: "artwork")**

This proposal decides how project artwork reaches the screen, how large it
renders in each view, what shows when there is no artwork, and how loading,
error, and accessibility states behave. It implements no storage, no
migration, and no sync: artwork files stay local, and there is no
upload behavior. Storage and backup consequences are flagged only so a
later implementation issue can pick them up.

## Owner decisions 2026-12-16 (annotation; original proposal below unchanged)

Source: [owner-decisions-20261216](../owner-decisions-20261216.md). This section
annotates the proposal; it does not rewrite the original prose below.

- Phase renumber (RM-3): references below to "Phase 8" now mean Phase 9
  (formerly Phase 8); "Phase 11/12" sync/PWA now mean Phase 12/13 (formerly
  Phase 11/12); "Phase 12" PWA now means Phase 13 (formerly Phase 12).
  Directory names are unchanged.
- LP-7a: Project artwork is COPIED into the app as an owned copy, not kept as
  a local-file reference. The proposal's "references it" wording and the
  open reference-vs-copy question below are superseded.
- LP-7b: Embedded FLP artwork stays behind a separate bounded parser spike,
  with no current-scope promise; artwork remains user-assigned local images
  for now.
- LP-8: One shared image-asset policy covers project artwork AND release
  covers. The release-cover profile FC-1..FC-9 (see the streaming album-cover
  standards record, merged #518) is: exactly 3000x3000, 1:1 square, JPEG
  `.jpg` only (not `.jpeg`), RGB/sRGB 24bpp with no alpha, no embedded
  ICC/orientation metadata, under 10,000,000 bytes, 300 DPI SHOULD and at
  least 72 DPI MUST if DPI metadata is present, no upscaling, human content
  checklist. Library rows show display-only artwork; no quick-assign shortcut
  unless proven useful later. Thumbnail/cache behavior and
  removal-confirmation wording are NOT decided; they stay open follow-ups and
  no values are invented here. RL-9a: cover validation is advisory guidance,
  not an upload block; the app recommends 3000x3000 as the streaming standard,
  guides/orients the user, must NOT reject other resolutions, and must NOT
  block adding album art (artwork may not be finalized). This record
  annotates beside #518 rather than rewriting it.

## Source mapping

The task brief named `docs/board-design-proposal.md` (PR #478) and
`docs/399-board-implementation-guidance.md` (PR #484). Neither path exists
in this checkout, so this proposal grounds itself in the actual artifacts:

- The approved Board design is `docs/review/board-visual-proposal/README.md`,
  landed as `b202f51` ("docs(board): propose a responsive stage layout and
  clearer card states (#478)"). All visual rules below (one drawing
  language, English-only copy, custom-drawn icons, filename-first cards,
  state panels) come from that document.
- The Board implementation guidance lives in issue #484 and in the
  in-flight branch `t3/board-visual-design` (commit `b38adff`,
  "implement approved visual design for production board"). That branch is
  not merged into this line at the time of writing, so display facts are
  verified against the current worktree (`HEAD 1c867c6`); where the
  in-flight branch changes a cited behavior, this proposal follows the
  approved #478 document, not either implementation.
- `DATA_MODEL.md` ("Releases and artwork") already reserves the logical
  `artwork` and `asset_location` tables as Phase 9 (formerly Phase 8)
  proposals. Nothing in this proposal creates, alters, or migrates those
  tables.

## How projects are displayed today (verified)

Routes in `apps/client/src/app/router.tsx` are Home (`/`), Library
(`/library`), Board (`/board`), and Preferences (`/preferences`). There is
no separate Projects view: the Library record list is the projects list,
and "Project Detail" is the expandable `ProjectDetailsPanel` inside each
Library row. Any future Projects view reuses the Library treatment below;
this proposal does not invent one.

- **Library list** (`apps/client/src/library/LibraryPage.tsx`): one
  paginated page per scan root. Each row carries a `PublishedFileLocation`
  (`apps/client/src/library/contracts.ts`): file name, display-relative
  path, byte size, modified timestamp, and `present | missing` presence. No
  row renders any image, and no artwork, thumbnail, or picture field exists
  in the Library contracts, the Board contracts, or the desktop command
  surface.
- **Project Detail** (`apps/client/src/library/ProjectDetailsPanel.tsx`):
  an expandable per-row section with open-in-FL-Studio / open-folder
  actions, saved project facts (`savedVersion`, `baseTempoBpm`,
  `channelCount`, created dates, FL time spent, playlist extents), and
  channel, pattern, automation, mixer, sample, and plugin groups. There is
  no artwork slot and no image rendering.
- **Board card** (`apps/client/src/board/BoardPage.tsx`): filename in
  `bdi` (extension included), one BPM / FL-time meta line, a
  Present-or-Missing marker, a progress treatment, a per-card stage control,
  a progress editor, and an Advance action plus a project-note toggle. No
  card renders any image. (Incidental observation, not part of this
  proposal: the current Board empty state reads "New projects start in
  ideia" — a non-English token that the English-only rule below must not
  repeat.)
- **Parser and metadata**: `PROJECT_FACT_KEYS` in
  `apps/client/src/library/projectDetails.ts` contains version, tempo,
  channel count, dates, time spent, and playlist extents only. `DATA_MODEL.md`
  lists extracted title, comments, author, and genre as additional logical
  `metadata_snapshot` fields that "remain proposals". A text search of the
  `crates/flp-parser` sources finds no image, picture, artwork, thumbnail,
  PNG, or JPEG handling of any kind.

Conclusion: no artwork or thumbnail handling exists anywhere in the client,
the contracts, or the parser today. Everything below is new surface.

## Where artwork comes from

Three candidate sources, with an explicit verified-versus-unverified split:

1. **FL project metadata — checked today, yields nothing.** The facts the
   client can actually read today (paragraph above) contain no
   artwork-bearing field, and the richer title/author/genre fields are
   still `DATA_MODEL.md` proposals. So even if an FLP carried an embedded
   picture next to its textual metadata, the current extraction and display
   pipeline has nowhere to put it. No metadata-sourced artwork without a
   prior parser-and-contract change, which is outside this proposal.
2. **Embedded images inside the FLP — unverified, deferred.** The parser
   crate demonstrably extracts no images today, and whether the FL Studio
   format embeds project artwork at all is unverified in this repository.
   Confirming that requires a bounded parser research spike against
   approved fixtures (same fixture-privacy rules as every other parser
   spike), and any such spike must treat embedded bytes as opaque data:
   never decoded for execution, never rendered without validation. This
   proposal does **not** depend on embedded artwork and must not be read as
   claiming the format contains any.
3. **User-assigned image files — the only Phase 6 source.** Nothing in the
   client lets a user attach an image to a project today (no picker, no
   artwork column, no artwork command). The proposal is explicit assignment
   only: the user picks a local image file for a project, and Fruitboard
   references it. No scanning for "folder.jpg"-style sidecars, no guessing
   from file names, no downloading, no uploading.

Decision: Phase 6 artwork is user-assigned local files only. Embedded
artwork stays behind a future parser spike; metadata-sourced artwork waits
on prior parser/contract work. The display rules below are source-agnostic
on purpose, so a later verified source can reuse them without redesign.

Owner decisions 2026-12-16 (LP-7a/LP-7b) annotation: the assigned image is
COPIED into the app as an owned copy, not referenced in place; embedded FLP
artwork stays behind a separate bounded parser spike with no current-scope
promise, and user-assigned local images remain the only current source. The
earlier reference wording above is kept as historical record.

## Display sizes and aspect ratios per view

All sizes assume the 16 px root and the rem/token conventions from the #478
proposal (`packages/ui/src/tokens.css` shared semantic tokens; graphite
surfaces; Segoe UI Variable text with Cascadia Mono numerals). Artwork is
always subordinate to the filename: it never takes contrast, width, or
reading order away from the project name, and it never moves the #478
layout budgets.

Artwork renders center-cropped (`object-fit: cover` semantics) to its
frame. Source aspect is never stretched or letterboxed in place; the crop
is deterministic (center) and documented in the accessibility label only by
omission — what matters to assistive technology is identity, not crop
geometry.

| View | Frame | Ratio | Behavior |
| --- | --- | --- | --- |
| Library list | 2.5 rem (40 px) square, leading edge of the row, aligned with the filename baseline | 1:1 cover | Fixed size at all widths. On narrow layouts the row wraps text first; the frame never shrinks below 2.5 rem and never pushes the row's action buttons off the visible edge. |
| Project Detail (`ProjectDetailsPanel`) | Header block, at most 20 rem (320 px) wide, 10:8 ratio, full row width on narrow screens | 5:4 cover | Sits above the "Saved project details" facts, below the open-actions row. If the assigned image is smaller than the frame in either dimension, render it centered on the surface at natural size instead of upscaling it. |
| Board card | 2.5 rem (40 px) square, leading the filename row | 1:1 cover | The #478 layout budgets about 229 px of filename width at an 1,100 px window; the frame plus its 0.5 rem gutter is accounted inside lane padding, not taken from the filename. The filename keeps the strongest contrast and first reading position; artwork is leading decoration, never a replacement for the name. |
| Terminal-stage and empty contexts | No artwork frame | — | Empty lanes, "No projects here", "No matches here", and the disabled/unavailable panels keep the #478 text-only treatment. Artwork never appears where there is no project. |

A Board card whose artwork is still resolving shows the card immediately
with the placeholder from the next section; artwork resolution never
delays, shifts, or reflows the filename, meta line, presence, progress, or
actions (reserve the fixed 2.5 rem box at render so insertion is
paint-only).

## Fallback and placeholder treatment

One visual language, combined in each element as it is created — the
precision-instrument contour, blueprint dimension line with short end tick
and projected corner, and 3D wireframe depth from the #478 proposal — never
alternative finishes, modes, or layers. The placeholder is therefore:

- A 2.5 rem (list/card) or proportionally scaled (detail) open frame drawn
  in `--color-border-strong` on `--color-surface`, with the #478 projected
  top-right corner return and 4 px end tick. Inside the frame, a single
  custom-drawn wireframe glyph in the same 1.5-unit stroke, 16 × 16 grid,
  `currentColor` idiom as the Board icons: an open landscape frame (two
  short back-projected edges suggesting depth) with one diagonal stem,
  echoing the #478 search/advance mark vocabulary. Custom-drawn SVG only;
  no emoji, no icon font, no stock imagery.
- No text inside the frame. The accessible name lives on the `img` (or its
  labelled wrapper), not as visible copy.
- Missing artwork is neutral, never an error. The danger ink and broken end
  tick belong to a missing *file*; a present project with no artwork gets
  the neutral placeholder in muted ink. The two "missing" meanings must
  never share treatment, because one demands action and the other does not.
- Grayscale-safe: the placeholder carries no hue, so stage color is never
  implied by artwork state.

## Loading and error states

- **Loading.** While an assigned image is being read or decoded, keep the
  placeholder frame exactly where the artwork frame will be (same box, same
  position), with a single polite `status` announcement such as "Loading
  project artwork." No shimmer, no animation, no focusable skeleton, per
  the #478 waiting-state rules. The row or card is fully usable while
  loading; artwork is never on the critical path.
- **Unreadable or corrupt file.** Fall back to the neutral placeholder and
  keep the project fully functional. A corrupt image is a per-artwork
  condition with a quiet inline note in the management surface where the
  assignment was made ("Artwork could not be read. Choose another file."),
  plus a retry/remove choice. It never marks the project missing, never
  raises a danger panel, and never blocks Library, Board, or detail reads.
- **Removed or moved source file.** If the assigned local file is gone at
  render time, show the placeholder and mark the assignment stale in the
  management surface only ("Artwork file unavailable. Reassign or remove."),
  reusing the #478 unavailable-state wording pattern. The project itself is
  unaffected; presence still reflects the FLP, never the artwork.
  Owner decision 2026-12-16 (LP-7a) annotation: because artwork is copied
  into the app's owned asset store (BR-3), moving or removing the original
  source file does not by itself make the owned copy unavailable; a missing
  owned asset shows a placeholder plus clear warning without blocking
  database restore. The original source-file wording above is kept as
  historical record.
- **Assignment actions.** Assign, replace, and remove are plain native
  buttons in the Project Detail management area. While an assignment write
  is pending, disable the three buttons and announce progress politely;
  on failure keep the previous artwork (or placeholder) and surface the
  error inline with retry. Focus returns to the invoking control after the
  operation completes, following the existing `useFocusAfterCommit` pattern.

## Accessibility

- **Text alternatives.** A rendered artwork image gets
  `alt="Project artwork for {fileName}"`, with the full filename including
  extension, matching the card/row naming. The placeholder frame is
  `aria-hidden` where the filename is already announced in the same row or
  card (pure decoration); in the Project Detail header, where the image is
  the section's visual subject, it keeps the same `alt` pattern instead of
  being hidden. No "image of" prefix, no filename guessing, no
  content-derived description (nothing infers what the picture depicts).
- **Keyboard and focus.** All artwork controls are native buttons reachable
  in reading order; the file choice uses the platform file dialog, never a
  custom drag-only drop zone (a drop affordance may supplement, never
  replace, the button). Focus is never moved into artwork on render; after
  assign/replace/remove, focus returns to the invoking control, and if that
  control is gone it falls back to the section heading, mirroring the Board
  move-focus behavior.
- **Contrast and forced colors.** The placeholder glyph meets 3:1
  non-text contrast against its frame fill, and text-adjacent states keep
  the 4.5:1 text ratios from the #478 review checklist. In forced-colors
  mode the frame and glyph use `CanvasText`/system borders and the artwork
  image itself is left to the platform (no author recoloring), matching the
  #478 forced-colors rule.
- **Motion and scaling.** No animation anywhere in the artwork surface
  (loading included). Frames are sized in rem so 200% text and narrow
  viewports reflow instead of clipping; long and bidirectional filenames
  beside artwork wrap exactly as they do today, with no horizontal page
  scrolling at 320 px.
- **Review coverage.** Any implementation issue must extend the existing
  axe/keyboard suites (initial, loading, empty, error states; focus order
  and restoration; reduced motion) to the new frames and controls, and must
  not regress the current Board/Library contrast assertions.

## Storage implications (flagged only — no design, no migration)

This proposal makes no storage change and authors no migration. The
following is recorded so the later implementation issue scopes correctly:

- Placement now would follow the `project_note` precedent (migration
  `014_project_note.sql`): row keyed by `project_file_id` while the Phase 4
  logical `project` entity does not exist, with the same interim-keying
  caveat — all locations of one file share one artwork, rescans never write
  the artwork table, and file-row deletion cascades. `DATA_MODEL.md` names
  this shape already (`artwork` plus device-local `asset_location`).
  Whether thumbnails are stored rows, derived files, or both is left to the
  implementation issue.
- Artwork bytes would live as device-local files (never in the SQLite row
  beyond a reference/hash, per the existing `asset_location` sketch), inside
  the Tauri application-data directory that already holds the database.
  Backup/recovery would then need to cover the artwork directory together
  with the database, and restore would need to define stale-reference
  behavior; none of that is specified here.
  Owner decision 2026-12-16 (LP-7a/LP-8/BR-3) annotation: artwork bytes are
  an owned copy in the app-data asset store with content hashes; the asset
  manifest is part of backup/restore validation, restore goes to a fresh
  location, and missing assets show a placeholder plus clear warning without
  blocking database restore. The original reference/hash sketch above is
  kept as historical wording.
- The next free migration number must be verified live against `main`
  plus **all** open migration-claiming PRs at implementation time — this
  proposal claims no number, reserves nothing, and ships no SQL. No
  next-free number is asserted here, because the live picture is already
  contested: as observed on 2026-12-14, `main` carries migrations `001`
  through `014`, open PR #480 claims `015` (`015_journal.sql`), open PRs
  #481 and #482 both claim `016` (`016_project_tasks.sql` and
  `016_activity_timeline.sql`, and #482's own body states whichever merges
  second needs the renumber), and open PR #472 claims `017`
  (`017_board_quick_fields.sql`). With duplicate claims open, the
  implementation issue must re-derive the free number from `main` plus
  every open claimant at implementation time and renumber on collision
  (same hazard the project-note review note documents for 013/014).
- Privacy and policy: assigned images are user content that stays on the
  device. The repository privacy check already blocks unapproved binary
  fixtures; any implementation test fixture showing artwork must follow the
  same explicit force-add, manifest, and privacy-review path as parser
  fixtures. No artwork bytes in diagnostics, logs, or sync payloads — and
  there is no sync payload for artwork at all, since Phase 12/13 (formerly
  Phase 11/12) sync and the `asset_location` Drive-blob sketch remain
  proposals this document does not activate.

## What this proposal decides

1. Only user-assigned local image files in Phase 6; embedded and
   metadata-sourced artwork are explicitly deferred, with the verification
   each would need named above.
2. Fixed frames per view (2.5 rem squares in Library rows and Board cards;
   max-20 rem 5:4 header in Project Detail; no artwork in empty/disabled
   states), center-crop, no upscaling, reserved boxes so loading never
   reflows content.
3. A neutral custom-drawn wireframe placeholder in the unified #478 visual
   language, with missing-artwork kept visually distinct from
   missing-file.
4. Loading/error behavior that never blocks or degrades the project record,
   with inline retry/remove and focus restoration.
5. The accessibility contract: filename-based `alt`, decorative hiding
   where the name is already announced, native-button controls, forced-colors
   and reduced-motion rules, and extended axe/keyboard coverage.
6. Local-only: no upload, no sync, no migration, no storage change; the
   dated migration-number observation and the backup/privacy flags are
   handoff notes, not decisions.

## What stays open

- Accepted formats, per-file size caps, dimension limits, and decode policy
  (including any handling of animated, oversized, or exotic files).
- The exact assignment/management UX: where in Project Detail the controls
  live, confirmation wording for remove, and whether the Library row gets a
  shortcut or stays display-only.
- Thumbnail derivation and caching (sizes, invalidation on replace, cache
  location and bounded growth).
- The storage design itself: table shape, reference-vs-copy for the
  assigned file, cascade and rescan rules in SQL, and the migration with
  upgrade/backup tests.
- The embedded-image parser spike (fixtures, era coverage, validation-only
  decoding) and whether its result ever becomes a second source.
- Release-level artwork (Phase 9, formerly Phase 8, `release.artwork_id`),
  which may share the placeholder language and frames but has different
  ownership semantics.
- PWA/offline artwork policy (Phase 13, formerly Phase 12), which inherits the
  local-only constraint until sync exists.

Owner decisions 2026-12-16 (LP-7a/LP-7b/LP-8/RL-9a) annotation: the open
items above are narrowed as follows. Project artwork uses the owned-copy
model (not reference-vs-copy open). One shared image-asset policy covers
project artwork and release covers: FC-1..FC-9 profile (3000x3000, 1:1,
JPEG `.jpg` only, RGB/sRGB 24bpp no alpha, no embedded ICC/orientation
metadata, under 10,000,000 bytes, 300 DPI SHOULD and at least 72 DPI MUST if
DPI metadata is present, no upscaling, human content checklist), with cover
validation as advisory guidance and not an upload block; the app must NOT
reject other resolutions and must NOT block adding album art. Library rows
show display-only artwork; no quick-assign shortcut unless proven useful
later. Embedded FLP artwork stays behind a separate bounded parser spike.
Thumbnail/cache behavior and removal-confirmation wording remain open
follow-ups; no values are invented here. Exact decode policy for exotic
files and the SQL storage design remain for the implementation issue.
