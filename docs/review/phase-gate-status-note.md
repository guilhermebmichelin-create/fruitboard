# Fruitboard phase gate-status note (RM-1)

Status: **ACCEPTED by the owner on 2026-12-16 (RM-1): the per-phase status
table, the closed status vocabulary, and the maintenance rule are accepted.
Re-verification ACTIVE: the watch-job body wording update was applied on
2026-12-16 (~20:43 BRT, Gui-approved via cron.update); RM-1 re-verification
is active in the general watch and reads the Last verified stamp live from
this note (Section 3). This note records verified repository state and owner decisions recorded in
source documents and PRs through 2026-12-28; it decides nothing else. Owner scope
decision 2026-12-17 (13:32 BRT): the broader note scope for PR #542 is
APPROVED and the #556 updates ride with it (not stripped to stamp-only); this
is a PR-scope decision, not phase acceptance or merge approval.**
Last verified: **2026-12-28** against `origin/main` at
`a9d89f457577ce5695b04ee72b5395fcf3166731` (PR #835, docs:
DEVELOPMENT.md pin table sync). At that stamp, no phase label
changed.
Previous stamp: **2026-12-28** against `origin/main` at
`deb413ca45c18bc92409fdc2cbe0f20c420b529e` (PR #834, releases
follow-up step 5 backend, no migration). At that stamp, no phase
label changed.
Earlier stamp: **2026-12-28** against `origin/main` at
`30e30f27dd1864e47b799eb69cf6cf6979134425` (PR #831, markdownlint-cli
0.50.1 plus the MD052 citation-spacing fix). At that stamp, no phase
label changed.
Earlier stamp: **2026-12-28** against `origin/main` at
`da7ed2c5ade142fc33214784f664c7d1b3ffb7d7` (PR #824, releases follow-up
step 3, migration 035). At that stamp, no phase label changed.
Earlier stamp: **2026-12-28** against `origin/main` at
`31c7db0fe9444a76fe37f41e4978b3ca7c21cf15` (PR #823, releases/albums
step 2, migration 034). At that stamp, no phase label changed.
Earlier stamp: **2026-12-27** against `origin/main` at
`141ac2527c1db3b86b5005649dc3e0f70fe951a9` (PR #822, release foundation
tests + foundation-check doc). At that stamp, no phase label changed.
Earlier stamp: **2026-12-27** against `origin/main` at
`692edb5d851a7e51b24aa2d9764fffc528a041a7` (PR #820, backend release and
album foundation, migration 033). At that stamp, Phase 9 Releases moved
from `blocked` to `working-ahead` and Phase 4 Project Identity & Versions
moved from `not started` to `in progress`; no other phase label changed.
Earlier stamp: **2026-12-20** against `origin/main` at
`a6a579b99ca83583d782fd8a2f0dedbbd6c29307` (PR #645, PP-3 MIDI profile amendment).
At that stamp, the note recorded PRs #643-#645 since the 6be1fee3 stamp;
no phase label changed.
Earlier stamp: **2026-12-20** against `origin/main` at
`6be1fee3d211b0c7e199a2034ede4e8dd0430eeb` (PR #641, PP-3 MIDI fixture preregistration).
At that stamp, the note recorded PRs #639-#642 since the 94ea4f99 stamp;
no phase label changed.
Earlier stamp: **2026-12-20** against `origin/main` at
`94ea4f99496e1e4bd0fa0df6f25e30f52e4b8010` (PR #638, PP-3 slice 1 Phase A).
At that stamp, the note recorded PR #598 and #600-#638, plus the 2026-12-19
feature-scope decisions behind #627 and #635; neither was phase acceptance.
Phase 5 note-search was complete, with Phase 5 checkpoint acceptance still
pending.
Earlier stamp: **2026-12-18** against `origin/main` at
`887b2c65dd939e5e65b59872a04036a89ec447e4` (PR #599).
Current re-verification: since the 2026-12-28 `da7ed2c5` stamp, eight
later merges landed the same day, each with all 15/15 checks passing:
PR #825 (`76241e6c8a5e0c90921a9deaf4c5aed459d7eb56`, releases follow-up
step 4 backend, migration 036, no closing references) carries FLP
Genre evidence from parser event 206 to project flags: a bounded
saved `genre` field distinguishing present, confirmed-empty, unknown
and unsupported states, per-project manual Genre choices (max 8, 80
chars each) stored apart from Tags in `project_manual_genre` with
native get/set commands, and effective-Genre resolution preferring
the current file's saved Genre per owner answer Q8/D13 (2026-12-27);
Board/Library genre display remained unwired, and filter matching
still forced no match for non-empty `genres` at that point (step 5,
since landed backend-only in #834 below), FL21 promoted-profile
builds report the field unsupported
pending requalification, and manual merge/unmerge, the bounded
release-notes write command (step 6) and owned covers (step 7)
remain pending. PRs #826 (`2035de4e`), #828 (`9720a464`), #830
(`6e7d5288`), #827 (`9e83aef3`) and #829 (`11861bd3`) are dependency
bumps only (uuid, @types/node, typescript-eslint, jsdom and
@tauri-apps/cli; no closing references; the `DEVELOPMENT.md` pin
table then lagged the lockfiles, C31; resolved by #835 below). PR #833
(`7f748c7980e8141ae5aed279c88ae126d65cbb62`, the Blueprint workspace;
closing reference #832 only) brings the client surfaces: a Studio
project map with stage colors and active-album links, a reworked
Board (movable stage range across more than five columns,
release-ID filtering resolved in SQLite before pagination),
Releases/Albums views (ordered tracks, version choices, archived
releases, liner-notes editing over existing release fields, local
artwork, audio status/readiness display) and plugin/pattern view
rework, with exactly ten release commands allowlisted and no
migration; covers stay local to the WebView profile outside
backup/restore, and no controls were added for the per-release
audio rule or undo-removed-membership. PR #831
(`30e30f27dd1864e47b799eb69cf6cf6979134425`, markdownlint-cli 0.50.1
plus the MD052 citation-spacing fix in the streaming cover standards
doc, no closing references). Since that stamp, one later merge
landed the same day: PR #834
(`deb413ca45c18bc92409fdc2cbe0f20c420b529e`, releases follow-up step 5
backend, no migration, no closing references) wires full-store
Album/Genre/Tags filtering in the shared Board/Library predicate:
non-empty Genre selections now match the effective Genre (saved FLP
Genre when present, otherwise a manual choice) with all/any inside
each category and AND across categories, exact filtered totals beyond
the Board lane cap, and Board/root-scoped Library agreement; genre
display on cards and client controls remain unwired. Since that
stamp, one later merge landed the same day: PR #835
(`a9d89f457577ce5695b04ee72b5395fcf3166731`, docs only: sync the
`DEVELOPMENT.md` pin table with the merged Dependabot bumps, no
closing references), which resolves the C31 pin-table drift. PR #835
(`a9d89f45`) is the tip. Phase 9 remains
`working-ahead`; Phase 4 remains `in progress`; no phase status label
changed, and no owner acceptance for either phase is recorded.
Issue #399 was verified CLOSED live, and issues #148, #259 and #306
were verified OPEN live (no closing reference from #834). A merge
alone is not owner acceptance.
Earlier baselines: `6aebb3a3b28875a0ec825aec88136d1620e02d0c` (#597),
`7750d33219c99b912e9429e963b25ce1b4619355` (#596),
`7b2ed0d870d1cf9d7c6cbd25c27361340513bbc9` (#595),
`0c50de39a922b1690086463d2275e015f4d9fbc5` (#594),
`686ea7e07c79199efe1902a96b38ca1641ddcdc6` (#591),
`d65ef2e8024a7cc6faeedf2b397ee3e3374df5b7` (#592),
`0615ea5be8b25d1e6030380ae751035e858a3a90` (#593),
`d18c6b04c2dd11f6f9476eed9c83d74bfab61225` (#589),
`758d6b2f605a230d9005d76a570727868f9fd6ed` (#590),
`1839a9295727c9ad045df1ba0110e2b0a4ae1b6e` (#588),
`a35cfb4f378c59c16d8219c4c3e0697f08611ba6` (#587),
`4be19fe8e852589a3bb19313eddc2f0cb912d654` (#586),
`0b42c5d51ec4b8b84cdfcb3aedddf78b820a3db2` (#584),
`dcecda22fdebda461a4f10aaeba875425107c9a8` (#581),
`b9c38076a8348832669ad29b3dc69b4bc25ad7fd` (#582),
`c738a0199405393aebefafd111aea9f4c5011ffa` (#580),
`de96d48ebcd4d871fe9754aac763a39462ba063c` (#579),
`8634b1409bc5deea871b158a5e6dd85eac1e89de` (#577),
`7d3e06238e76a32a810cc46719e3cb1f0d4f64a4` (#578),
`f9bac01826c3db71d03ba9018dffd43ef040fc04` (#576),
`db9aece1cf3f4b721f69e6ab49517a8bb5ff05b7` (#573),
`2076cef3e72d6f510fc553b6856ce2e11e3c6680` (#575),
`fa9966443ed521110585ec862601a62235c5f11e` (#574),
`d5e0c9c99f5957b0d009556acbc5eba83fd818f2` (#572),
`dcb7364b668d6b39ef65f1ffc157fffd01bd3067` (#571),
`b839827d8828b307eda3052b9573d420f1ee1dbc` (#570),
`6b2ec12ae92bdea85fdbde8e159133d4e97474c1` (#566),
`763e5a38580780b47d61a0a5b9dfebfafa44e2a8` (#569),
`456306a67b99306435a529762f89d0057b7ece3d` (#567), `bc2b3869` (#542),
`5980d88c` (#561), `b7a0ebc3` (#564),
`8bdfbd12` (#565),
`a0358131a0adaabec10124219721996711f52a4e` (#560), `4a3a0e9b` (#562),
`be2b6bab` (#563), `c2e6307c` (#559), `f4921ddf` (#557), `1c004cef` (#558),
`19398bdb` (#555), `3e74e5ed` (#556), `cbc3c33f` (#546), `1860d2b0` (#553),
`8c18ec0a` (#554), `c4830299` (#552), `6c877538` (#545), `2bd67e61` (#543),
`5b8a1413` (#549), `d3bcd4ca` (#547), `4b4df4bc` (#550), `656bdbb5` (#548),
`3ba27e03` (#551), `51f29858` (#544), `54df8bda` (#538), `9740d7da` (#535,
F3 design approved/merged, closing F3), `b066849f` (#537 F3 measurement),
`35ce6c05` (#539), `43e1f840` (#541), and `04d6a4c6` (#536).
PR #542 is docs-only: it adds this `docs/review/phase-gate-status-note.md`
(RM-1) to main (`bc2b38692a4db6efa177928bdf5247cdea406671`, merged
2026-12-17 15:45 BRT after the owner's merge go at 15:44 BRT). The merge puts
the accepted note on main; it is not phase acceptance, changes no phase
status, and preserves the owner scope decision (broader note scope; #556
updates ride with it) recorded above.
PR #599 (`887b2c65dd939e5e65b59872a04036a89ec447e4`, merged 2026-12-18
22:04 BRT; final head `76a0b9d4`) is a Phase 6 Preferences/scan-root fix
(application code/tests only, 2 files; no docs, migration, schema, native
or storage change): it removes the "add Google Drive virtual drive
(experimental)" button and its `drive-virtual-help` text from
`ScanRootsManager`, drops the now-dead `ScanRootMode` threading
(`addFolder()`/`addFolderFromButton()` take no mode and `addScanRoot` is
called without one), and replaces the Drive-add tests with a regression
test asserting the add-folder button stays, the Drive add action and
help are gone, and an already-stored `driveVirtual` root still shows its
"Google Drive virtual drive · experimental" badge. This implements the
RM-8 owner decision of 2026-12-16 (the experimental Preferences add
action is not supported; Drive folders are a later-phase exploration
item with no phase number assigned). Normal folder add/scan flows, the
playback-availability behavior from #596, the `ScanRootMode` type and
stored `driveVirtual` roots are unchanged. Checks 15/15 green, no closing
references, issue #399 remains open. The PR claims no DS-10 finding
closure, so the C28 recount at `7b2ed0d8` (CLOSED 17/19, PARTIAL 13/16,
OPEN none) is unchanged. No phase label changed: Phase 6 remains
`working-ahead` with no acceptance recorded, Phase 11 Google Drive Sync
(current Phase 12) remains `not started` (removing the unsupported add
action is not Drive-sync implementation; no OAuth, sync, protocol or
conflict work exists), and Phase 2 remains `accepted` (folder add/scan
flows and P2-08 Partial are unchanged). The RM-8 context in
`owner-open-questions-20261215.md` still says the Preferences UI still
exposes the action (C30). Open PRs at verification (2026-12-18 ~22:16
BRT) are #598 (stage FLP parser beside app executables), #600
(decouple analysis-jobs from packaging-smoke), #601 (DS-10 re-audit
against `7750d332`), #602 (plan RM-5 guided setup), #603 (show scanning
availability in preference scan roots), #604 (Board stage/progress
editors on card), #605 (correct scan-console default-build
documentation) and #606 (Library scan error copy/refresh-error tests),
all unmerged, so they change no status here (superseding the #597
paragraph's open-PR sentence). A merge alone is not owner acceptance.
PR #597 (`6aebb3a3b28875a0ec825aec88136d1620e02d0c`, merged 2026-12-18
21:19 BRT; final head `e83162a9`) makes `scan-console` a default feature
of the desktop build (`default = ["scan-console"]` in
`apps/desktop/src-tauri/Cargo.toml`), so the scanner host/worker behind
the always-registered Library scan commands now ship in standard builds
instead of answering with the feature-disabled envelope; `analysis-jobs`,
`plugin-inventory` and `media-playback` remain opt-in features outside
the default set (boundary tests switch from `default = []` assertions to
not-default assertions and add a desktop-boundary test pinning the
default composition, handler registration and capabilities). No docs,
migration, schema or client change; the packaging-smoke harness now
seeds a custom workflow stage and requires it (by `customStageId`) to
survive reinstall/relaunch, and default-mode relaunch no longer requires
the whole database to stay byte-identical (scanner sessions legitimately
change operational rows; both uninstalls still require byte preservation
and the `-AnalysisJobs` immutable snapshot/payload/source checks remain).
Checks 15/15 green, no closing references. The PR claims no DS-10 finding
closure, so the C28 recount at `7b2ed0d8` (CLOSED 17/19, PARTIAL 13/16,
OPEN none) is unchanged. No phase label changed: Phase 2 remains
`accepted` (default-build scanner activation alters neither the
2026-09-14 acceptance nor P2-08 Partial), Phase 6 remains
`working-ahead` with no acceptance recorded, Phase 3 remains `accepted`
with backlog (FLP analysis stays behind opt-in `analysis-jobs`), and no
other phase changed. `ARCHITECTURE.md` on main still describes the hidden
feature-only runner (C29). Open PRs at verification (2026-12-18 ~21:37
BRT) are #598 (stage FLP parser beside app executables), #599 (remove
Google Drive virtual-drive add action), #600 (decouple analysis-jobs from
packaging-smoke), #601 (DS-10 re-audit against `7750d332`), #602 (plan
RM-5 guided setup), #603 (show scanning availability in preference scan
roots) and #604 (Board stage/progress editors on card), all unmerged, so
they change no status here (superseding the #596 paragraph's only-open-PR
sentence). A merge alone is not owner acceptance.
PR #596 (`7750d33219c99b912e9429e963b25ce1b4619355`, merged 2026-12-18
19:57 BRT; final head `3e3d511a`) is a Phase 6 Preferences/scan-root
capability-truthfulness fix (application code/tests and two Windows
Foundation CI steps; no docs/migration/schema change and no
feature-default or scan-authority change): the native health response and
typed platform contract now expose `mediaPlaybackAvailable` (an older host
response without the field is treated as unknown), and Preferences disables
each scan root's audio-permission switch with the explanation associated
via `aria-describedby` when playback is unavailable in the current build,
keeping the stored grant and the scan-enabled setting independent; when
availability cannot be checked the switch stays disabled with a retry that
does not change the saved grant. Windows Foundation CI now runs
`health_command_matches_the_client_envelope` with and without the
`media-playback` feature. Checks 15/15 green, no closing references, issue #399
remains open. The PR claims no DS-10 finding closure, so the C28
recount at `7b2ed0d8` (CLOSED 17/19, PARTIAL 13/16, OPEN none) is unchanged
and no document on main is left describing the old always-usable switch
(no new C-item); screenshots were not captured and manual visual/
accessibility verification remains outstanding per the PR body. Phase 6
remains `working-ahead` with no acceptance recorded, and no other phase
status changed. The only open PR at verification is PR #597 (scan-console
activation in the default desktop build, head `e83162a9`, checks 15/15
green), unmerged, so it changes no status here (superseding the #595
paragraph's no-open-PRs sentence). A merge alone is not owner acceptance.
PR #595 (`7b2ed0d870d1cf9d7c6cbd25c27361340513bbc9`, merged 2026-12-18
17:04 BRT with Gui go; final head `ba2ff7e8`) is Phase 6 DS-10
accessibility implementation (A11Y-01 and A11Y-03 closures plus A11Y-16
contrast-coverage extension; application code/tests only, no
docs/migration): Board field/tag saves capture focus before editors
disable and restore in `finally` (A11Y-01 Board residual fixed in code,
with load-more buttons switched to `aria-disabled` focus retention);
the three remaining conditional alerts (Library refresh-error, checklist
addError, Board tagError) now live in always-mounted status/alert regions
(A11Y-03 source-closed; caveat: no dedicated transition tests for the
Library refresh-error and tagError instances, so closure rests on
unconditional JSX plus existing persistent-alert tests); contrast policy
test extended with documented exemptions (A11Y-16 coverage subpart).
Checks 15/15 green, no closing references, issue #399 remains open by
design. Recount at `7b2ed0d8`: CLOSED 17/19, PARTIAL 13/16, OPEN none
(C28; supersedes the C26 count as the live reading - C26 stands as the
dated `686ea7e0` record, and the A11Y-01 scoping swing is resolved by the
code fix, not by scoping). A11Y-13 remains partial (search-border
declaration still not linked to the locked tokens) and A11Y-16 remains
partial for its rendered-pass subpart; rendered axe, NVDA, forced-colors
and installed traces remain outstanding per the PR body (NVDA deferral
unchanged), so the DS-10 release bar stays open, Phase 6 remains
`working-ahead` with no acceptance recorded, and no other phase status
changed. No open PRs at verification (superseding the #594 paragraph's
open-PR sentence). A merge alone is not owner acceptance.
PR #594 (`0c50de39a922b1690086463d2275e015f4d9fbc5`, merged 2026-12-18
16:23 BRT; final head `43093301`) is the Phase 5 notes slice 4 FTS
implementation: migration 030 adds a content-storing FTS5 index
(`project_note_fts`, unicode61, backfilled from current-note plain text
with insert/update/delete triggers and a singleton search revision), and
Board/Library gain a local Search notes filter over the current saved
note title/visible text inside the Active or Archive view, composing with
existing filters. 25 files (storage, desktop commands, client,
DATA_MODEL/ROADMAP docs); checks 15/15 green, no closing references,
issue #399 remains open. With #594 merged, all four pulled-in RM-10 notes
items are now on main (#567 journal deletion migration 025, #566 revision
history 026, #574 rich formatting 028, #594 FTS 030); the #592
implementation-plan document still says preparatory/no implementation
delivered (C27). No Phase 5 checkpoint acceptance or owner acceptance is
recorded (the merge adds no docs/review acceptance document), so Phase 5
remains `working-ahead` under the RM-10 hold pending an explicit owner
acceptance decision; Phase 4 remains `not started` (030 adds no logical
project table). This supersedes the later-re-verification annotation
below that recorded PR #594 as OPEN. The only open PR at verification is
PR #595 (DS-10 accessibility partials for focus/announcements, rebasing onto
this main, head `e8e78f6b`); unmerged, so Phase 6 remains `working-ahead`
and the C26 recount is unchanged. A merge alone is not owner acceptance.
PR #591 (`686ea7e07c79199efe1902a96b38ca1641ddcdc6`, merged 2026-12-18
14:48 BRT; final head `01d7b89c`) adds reversible project Archive views in
Board and Library and migration 029. Archive scope is applied before counts
and pagination; restoring preserves manual project state. The owner approved
visuals and merge at 14:16 BRT (per owner direction); that is not phase
acceptance. Final-head checks passed 15/15 and closing references are empty;
issue #399 remains open. The PR body still says desktop/narrow captures pending and
retains pre-merge checklist wording; do not infer additional installed evidence
from that text. Notes FTS remains a plan (#592), requiring its archive/ledger
recheck before implementation. Phase 5 and Phase 6 remain `working-ahead`,
Phase 4 remains `not started` (029 is archive state, not a logical project
spine), and Releases (Phase 9) remains `blocked`. No phase label changed.
At that verification there were no open PRs (PR #594 opened later; see the
re-verification note below).

Later re-verification the same day (2026-12-18) against the same
`686ea7e0` main adds two annotations and changes no phase status: PR #594
(`Search current project notes on Board and Library`, head `43093301` on
`feat/project-note-search`) is OPEN not merged, so the notes FTS slice
remains unlanded on main (highest migration is 029; #592 proposes a future
migration 030) and Phase 5 remains `working-ahead` with acceptance held
under RM-10; and the DS-10 source/test recount at `686ea7e0` is CLOSED
02/04/05/06/07/08/09/10/11/12/14/15/17/18/19 (15/19), PARTIAL 01/03/13/16,
OPEN none - the owner's 16/3 audit count holds only if A11Y-01 is scoped to
its enumerated surfaces excluding the Board card fields/tags focus-restore
residual, a scoping choice left to the owner (C26). Gate blockers 01/03/16
remain partial and 08/09/15/17 are source-closed (superseding the earlier
"all seven gate blockers remain not closed" wording at source/test level
only); rendered/installed evidence on the current head remains pending for
every finding (#576 bundle pinned to `2076cef3`), so the DS-10 release bar
stays open and Phase 6 remains `working-ahead` with no acceptance recorded.

At the preceding verification, PR #592 (`d65ef2e8024a7cc6faeedf2b397ee3e3374df5b7`, merged 2026-12-18
14:09 BRT; final head `1ab9146f`) adds a preparatory Phase 5 current-note
FTS5 search plan, including a proposed migration 030, recovery, active/archive
scope and future validation. It delivers no implementation or migration; it
requires rechecking the final merged #591 archive code and migration ledger
before implementation. At that verification #591 was open at head `4ef215d0`,
newer than the `7915c18b` diff examined by the plan; it has since merged as
recorded above. All 15 final-head checks passed; #592
has no closing issue references and #399 remains open. The owner authorized
the merge, not Phase 5 acceptance. Notes search remains pending and Phase 5
remains `working-ahead`; dependent Phase 6 remains `working-ahead` and
Releases (Phase 9) remains `blocked`. No phase label changed.

At the previous verification, PR #593 (`0615ea5be8b25d1e6030380ae751035e858a3a90`, merged 2026-12-18
13:35 BRT; final head `90fa3efa`) distinguishes scan-root enabled-switch and
audio-playback permission-switch error messages and tests both failures and
unchanged checkbox state. It is client text/tests only; it does not establish
which switch caused the original report. All 15 final-head checks passed, no
issue-closing references were present, and #399 remains open. This improvement
does not close DS-10 or establish owner acceptance: Phase 6 remains
`working-ahead`, Phase 5 remains `working-ahead`, and Releases (Phase 9)
remained `blocked`. No phase label changed. At that verification PRs #591
and #592 were open; #592 has since merged as recorded above.

At the preceding verification, three Phase 6 working-ahead changes had landed:

- PR #585 (`dbcc3c168c8e890aa23fb9d7fa38311e3ad1388c`, 2026-12-18
  11:39 BRT; final head `370b9e2e`) scopes Board disclosure targets and
  preserves the timeline trigger, focus and announcement regions; tests cover
  aliases, lazy reads, reopening, paging and retry. Board A11Y-15 and timeline
  A11Y-03 still need rendered and installed accessibility evidence.
- PR #583 (`6bedb7afb091aef6aae2f5bf003f87ecbe46447c`, 2026-12-18
  12:10 BRT; final head `e44a7dee`) improves Library project action focus,
  availability reasons, status/error announcements and disclosure targets,
  with component and host tests. Rendered and installed accessibility
  evidence remains outstanding; the sample-check reason combines two
  prerequisites.
- PR #589 (`d18c6b04c2dd11f6f9476eed9c83d74bfab61225`, 2026-12-18
  12:47 BRT; final head `21c8ca0c`) corrects responsive Library grid areas
  for narrow filenames. Mobile and desktop visual verification remains open;
  desktop album/genre filter crowding is deferred.

Each PR has 15/15 final-head checks passing and no closing issue references;
issue #399 remains open. These are code/test or CSS changes, with no roadmap or
review-doc updates. The #561 DS-10 audit remains an earlier snapshot; none of
these PRs claims DS-10 closure. Phase 6 remains `working-ahead`; Phase 5 remains
`working-ahead` with checkpoint acceptance held, and Releases (current Phase 9)
remains `blocked` by its prerequisites. No owner phase acceptance or label
change was recorded. At that verification only PR #591 (Archive) was open;
the current open PRs are recorded above.
PR #590 is Phase 6 DS-10 accessibility implementation (A11Y-19 and the
pagination-notice portion of A11Y-03; application code/tests only; three
Library client files, no docs/migration/storage/privacy/security/visual
change): it consumes `pendingPageFocus` on any terminal
(`pageState.kind !== "loading"`) page commit and attaches
`listHeadingReference` to empty, no-match and error headings as well as
populated results while respecting later user interaction; includes the page
number in empty-page announcements; keeps the `paginationNotice` polite
`role="status"` `aria-atomic="true"` region mounted (visually hidden when null)
before snapshot restarts; and marks `pageAnnouncement`, `scanNotice` and
`scanAlert` with `aria-atomic="true"` and separate classes. Tests cover
keyboard paging, empty and failed pages, later refresh without stealing focus,
and the persistent snapshot notice. Merged
`758d6b2f605a230d9005d76a570727868f9fd6ed` on 2026-12-18 11:13 BRT (final head
`f2a458fd`), checks 15/15 green, closes no issue; no comments or reviews
recorded. No docs changed, so #561 re-audit/guide still show A11Y-19 OPEN and
A11Y-03 OPEN (C25); rendered keyboard, forced-colors and NVDA/installed-app
evidence remains outstanding and wider A11Y-03 surfaces remain; none of the
seven DS-10 gate blockers is recorded closed, no DS-10 closure, owner
acceptance or phase label change (Phase 6 remains `working-ahead`).
PR #588 is Phase 3 PP-4 Plugin Explorer Slice 7 docs-only closure
(`ARCHITECTURE.md` and `docs/review/plugin-explorer-mvp/README.md`; no product
code, migration, ADR status or ROADMAP gate change): it documents the
`fruitboard-plugin-inventory` crate, default-disabled `plugin-inventory` Tauri
commands, migration 027 complete-refresh atomicity, path-free renderer
projections and separation from saved plugin references in `ARCHITECTURE.md`,
and records synthetic installed-device qualification from unchanged Slice 6
baseline `8634b1409bc5deea871b158a5e6dd85eac1e89de` (fresh
`com.fruitboard.pp4review.slice7` profile at schema 28, synthetic
VST3/VST2/CLAP placeholders and storage-helper complete refresh without
invoking the app's `Refresh inventory` action on real folders/registry/
`CLAP_PATH`). Merged `1839a9295727c9ad045df1ba0110e2b0a4ae1b6e` on 2026-12-18
10:24 BRT (final head `31f857bf`), checks 15/15 green, closes no issue; comment
on pre-final head `0a858053` confirmed missing accessibility-tree evidence was
qualified. Open limits in the closure record: missing
`synthetic-ui-accessibility-tree.txt` capture leaves installed
renderer/accessibility-tree path-freeness PARTIAL, 200% forced WebView2 scale
has right-edge clipping (PARTIAL), installed axe reports zero violations with
1 incomplete `color-contrast` result covering eight nodes (PARTIAL), actual
pre-feature binary downgrade was NOT RUN, and performance qualification remains
NOT RUN (Phase 3 item 9); saved plugin references and installed inventory
remain separate models with alias merging and saved-reference identity
undecided, and the doc explicitly marks no ROADMAP phase gate complete. No
owner acceptance recorded; Phase 3 remains `accepted` with backlog (PP-4
slices 1-7 merged with Slice 7 open limits and other Phase 3 backlog items
open), Phase 4 remains `not started`, and no phase label changed.
PR #587 is Phase 6 DS-10 accessibility implementation (Library scan feedback
and disabled scan-control reasons; application code/tests only; three Library
client files, no docs/migration/storage/privacy/security change): it keeps
separate atomic polite (`scanNotice`) and urgent (`scanAlert`) scan
announcement regions mounted and announces root-specific scan state transitions
without announcing counter updates (clearing on root change and announcing
stopped runtime or scan-status errors once), and associates disabled
scan/retry/cancel controls in the selected-root scan bar and scan status card
with visible `disabledReason` explanations via `aria-describedby` (`useId`);
tests cover transitions, repeated actions, root switching, counter updates,
stopped workers, status errors and disabled reasons. Merged
`a35cfb4f378c59c16d8219c4c3e0697f08611ba6` on 2026-12-18 09:56 BRT (final head
`0a026056`), checks 15/15 green, closes no issue (related to #399, still open);
no comments or reviews recorded. No docs changed, so #561 re-audit/guide still
show A11Y-03 OPEN, A11Y-05 OPEN and A11Y-08 PARTIAL (C24); rendered axe,
keyboard/focus traces, installed WebView2/NVDA speech, forced-colors and
reduced-motion evidence remain outstanding and other A11Y-03/A11Y-08 surfaces
remain; none of the seven DS-10 gate blockers is recorded closed, no DS-10
closure, owner acceptance or phase label change (Phase 6 remains
`working-ahead`).
PR #586 is Phase 6 DS-10 tests-only regression coverage (A11Y-13, A11Y-14,
A11Y-16; application tests only; two test files, no production/CSS/docs/
migration/security/privacy change): it adds alias-aware color-token resolution
and contrast assertions for stage colors on dark planes plus primary/secondary
key fills, search and focus colors bound to current desktop CSS declarations,
and adds reduced-motion CSS assertions plus Library scan queued/running/cancel
tests with simulated `matchMedia` preference changes. Merged
`4be19fe8e852589a3bb19313eddc2f0cb912d654` on 2026-12-18 08:29 BRT (final head
`6160c63c`), checks 15/15 green, closes no issue (related to #399, still
open); no comments or reviews recorded. No docs changed, so #561 re-audit/guide
still show A11Y-13 PARTIAL, A11Y-14 OPEN and A11Y-16 OPEN (C23); token and
jsdom tests are not rendered contrast or motion evidence and no finding is
claimed closed; focus-ring geometry, routed states, installed reduced-motion,
rendered contrast, axe with contrast/incomplete classification, forced colors,
keyboard traces and NVDA remain outstanding; none of the seven DS-10 gate
blockers is recorded closed, no DS-10 closure, owner acceptance or phase label
change (Phase 6 remains `working-ahead`).
PR #584 is Phase 6 DS-10 accessibility implementation (partial A11Y-15 Export
picker slice; application code/tests only; two export client files, no docs/
migration/security/privacy change): it omits `aria-controls` on the manual
export picker trigger while the picker is absent and uses stable
instance-specific IDs via `useId` for the picker, candidate select and manual
section heading, so the trigger describes its current expanded state and
points to an existing unique target; tests cover closed, open and reopened
states, two simultaneous instances, keyboard focus, lazy candidate reads and
preserved selection/association behavior. Merged
`0b42c5d51ec4b8b84cdfcb3aedddf78b820a3db2` on 2026-12-18 07:45 BRT (final head
`fc97a201`), checks 15/15 green, closes no issue (related to #399, still
open); no comments or reviews recorded. No docs changed, so #561 re-audit/guide
still show A11Y-15 OPEN (C22); other A11Y-15 surfaces remain and unrelated
whole-panel IDs may still collide when multiple entire panels mount;
rendered/installed accessibility evidence remains outstanding; none of the
seven DS-10 gate blockers is recorded closed, no DS-10 closure, owner
acceptance or phase label change (Phase 6 remains `working-ahead`).
PR #581 is Phase 6 DS-10 accessibility implementation (preference and
scan-root actions, DS-10 slice 2 per PR body; A11Y-01, A11Y-03, A11Y-18;
application code/tests only; four app client files, no docs/migration/privacy/
security change): it keeps separate atomic polite status and urgent alert
regions mounted for preference and scan-root actions including working and
success messages and across load transitions, restores focus after preference
saves and root toggles unless later interaction cancels the request, keeps both
add-folder action names stable (local add folder and experimental virtual
drive) while putting the working action in persistent status, and adds focused
regression cases including delayed toggle outcomes, failed toggle preserving
later focus, and stable names for both add actions. Merged
`dcecda22fdebda461a4f10aaeba875425107c9a8` on 2026-12-18 05:19 BRT (final head
`170e1431`), checks 15/15 green, closes no issue (related to #399, still open);
no comments or reviews recorded. No docs changed, so #561 re-audit/guide still
show A11Y-01 PARTIAL, A11Y-03 OPEN and A11Y-18 OPEN (C21);
rendered/installed verification remains pending and the PR body records NVDA
as deferred by the owner; A11Y-01/A11Y-03 remain gate blockers (other areas
remain) and A11Y-18 is not a gate blocker; none of the seven DS-10 gate
blockers is recorded closed, no DS-10 closure, owner acceptance or phase label
change (Phase 6 remains `working-ahead`).
PR #582 is Phase 6 DS-10 accessibility implementation (Plugin Explorer portion
of A11Y-03 and A11Y-15, DS-10 slice 7; application code/tests only; two
Library client files, no docs/migration/privacy/security change): it keeps the
hidden Explorer body and plugin-match containers mounted while mounting their
contents only when open, scopes disclosure and nested detail IDs per React
instance and plugin group via `useId`, and preserves/transfers the legacy
`plugin-explorer-title` navigation focus hook while keeping instance labels
unique; it keeps one persistent polite status region mounted in the Explorer,
announcing loading, updated, limited, unavailable and read-failure outcomes
without repeating an error in another live region; tests cover simultaneous
instances and aliases, unique stable disclosure targets, collapse/reopen
without eager detail reads, refresh status transitions and focus-hook
transfer, preserving #577 installed inventory behavior. Merged
`b9c38076a8348832669ad29b3dc69b4bc25ad7fd` on 2026-12-18 04:53 BRT (final head
`06fd787a`), checks 15/15 green, closes no issue (related to #399, still
open); no comments or reviews recorded. No docs changed, so #561 re-audit/guide
still show A11Y-03 OPEN and A11Y-15 OPEN (C20); rendered/installed verification
remains outstanding and the PR body records NVDA as deferred by the owner and
not a blocker; other A11Y-03/A11Y-15 surfaces (Project Details, Board panels,
Export picker, Timeline) remain; none of the seven DS-10 gate blockers is
recorded closed, no DS-10 closure, owner acceptance or phase label change
(Phase 6 remains `working-ahead`).
PR #580 is Phase 6 DS-10 accessibility implementation (Board feedback/focus;
application code/tests only; five Board client files, no docs/migration/storage/
security/privacy change): it announces and focuses the stage-deletion warning
with an id, status live region and `aria-describedby` on the replacement select
and delete confirm, and associates the only-stage reason with the disabled
delete control; restores focus after Board progress saves (heading fallback);
adds a persistent polite filter-results status separate from write feedback
that announces settled results including repeated identical counts, no matches,
listed scope and clearing without moving focus while typing; keeps polite
status and urgent alert regions mounted for Board settings, note, journal and
checklist feedback; and uses one current checklist action error so an earlier
edit failure cannot hide a later add/complete/delete failure. Merged
`c738a0199405393aebefafd111aea9f4c5011ffa` on 2026-12-18 04:25 BRT (final head
`2d8bc34d`), checks 15/15 green, closes no issue (related to #399, still open);
no comments or reviews recorded. No docs changed, so #561 re-audit/guide still
show the earlier A11Y-01 PARTIAL, A11Y-03 OPEN, A11Y-08 PARTIAL, A11Y-09 OPEN
and A11Y-17 OPEN snapshot (C19); rendered/installed verification remains
pending and the PR body records NVDA as deferred by the owner and not a
blocker; none of the seven DS-10 gate blockers is recorded closed (Board
portions of A11Y-01/03/08/09/17 improved in code/tests, while other
A11Y-01/03/08 areas remain), no DS-10 closure, owner acceptance or phase label
change (Phase 6 remains `working-ahead`).
PR #579 is Phase 6 DS-10 accessibility implementation (application code/tests
only; 16 client files, no docs, migration, storage, privacy or FLP fixture
change): it removes repeated named `<section aria-label>` landmarks from
expanded Project Detail subsections (`ProjectChannels`, `ProjectSamples`,
`ProjectPlugins`, `SavedPatterns`, `SavedMixerInserts`,
`SavedAutomationCounts`, `SavedNoteSequence`) while retaining visible headings
and adding contextual note-record headings; adds a dedicated
`labelInName.test.tsx` SavedNoteSequence regression covering the first batch
("show next 64 notes"), short final batch ("show next 2 notes") and collapse
("show fewer notes") under the axe `label-content-name-mismatch` rule; and
improves the Detail header portions of A11Y-01/A11Y-03: pending open/stage
actions remain focusable via `aria-disabled` with duplicate activation
suppressed, persistent polite status and alert regions stay mounted, stage
pending/error state is held at project-page scope across location changes,
late open results are discarded after a location switch, and focus moves to
the header after a terminal stage advance when focus would otherwise be lost.
Merged `de96d48ebcd4d871fe9754aac763a39462ba063c` on 2026-12-18 03:52 BRT
(final head `3bddae63`), checks 15/15 green, closes no issue (related to #399,
still open); no comments or reviews recorded. No docs changed, so #561
re-audit/guide still show A11Y-10 OPEN, the A11Y-07 dedicated labelInName
fixture pending, and the earlier A11Y-01/A11Y-03 Detail snapshot (C18);
A11Y-07/A11Y-10 are not gate blockers; A11Y-01 remains PARTIAL and A11Y-03
OPEN among the seven DS-10 gate blockers, which all remain not closed.
Rendered/installed verification remains outstanding and the PR body records
NVDA verification as deferred by the owner and not a blocker; no DS-10 gate
closure, owner acceptance or phase label change (Phase 6 remains
`working-ahead`).
At the previous verification, PRs #583, #585, #589 and #591 were open;
PRs #583, #585 and #589 have since merged as recorded above. No PRs above change
any phase label.
PR #577 is Phase 3 PP-4 Slice 6 implementation (application code/tests/styles
only; client Library/Plugins inventory view plus strict decoding, native
adapter/fake and component/accessibility tests; no migration and no docs/ADR
update, which the PR body defers to slice 7). Merged
`8634b1409bc5deea871b158a5e6dd85eac1e89de` on 2026-12-18 01:16 BRT (final head
`03b4e39d`), checks 15/15 green, closes no issue (related to #399, still
open); no comments or reviews recorded. It adds an explicitly refreshed
device-local plugin inventory alongside saved plugin references in the
existing Plugins view: source disclosure, refresh/cancel, fixed filters,
bounded artifact/class paging, native-picker folder management, inline clear
confirmation and inert untrusted display text; inventory stays independent of
saved references (no matching or aliasing). Installed-device rendered evidence
at desktop, narrow and 200% text sizes, visual/keyboard/contrast/forced-colors/
reduced-motion and performance qualification, plus docs/ADR updates remain
pending and owned by slice 7; no DS-10 closure, owner acceptance or phase label
change (Phase 3 remains `accepted` with backlog, PP-4 slices 1-6 merged and
slice 7 pending at that baseline; Slice 7 docs closure later merged via #588).
The merged PR body still carries draft/pending-check/
known-limitation wording from its draft state; live GitHub shows 15/15 checks
green and merged state.
PR #578 is Phase 6 A11Y-11 implementation (application code and component
tests only; four client app files, no docs, migration, data or UI styling
change): it focuses the explanatory heading when a startup preference error or
fatal application error appears, so keyboard users start at the heading and
can proceed through the recovery actions. `SafeApplicationError` and the
`StartupRouter` error view attach refs to their `tabIndex={-1}` headings and
focus them on entry (`StartupRouter` on `state.kind === "error"`, including a
repeated startup failure) without stealing focus on unrelated rerenders; tests
cover heading focus, safe alert text without private diagnostics, startup Tab
order retry then Home, the fatal action, repeated entry and refocus. Merged
`7d3e06238e76a32a810cc46719e3cb1f0d4f64a4` on 2026-12-18 00:33 BRT (final head
`f6a00032`), checks 15/15 green, closes no issue (part of #399, still open).
Rendered keyboard/axe and installed evidence for startup/fatal error states
remain pending and the PR records NVDA proof as deferred by the owner; no docs
were updated, so #561 re-audit/guide still list A11Y-11 OPEN (C17). A11Y-11 is
not one of the seven DS-10 gate blockers; no DS-10 gate closure, Phase 6
acceptance or phase label change is recorded.
PR #576 is docs-only: [DS-10 installed-app evidence](ds10-installed-evidence-20261217.md)
records rendered axe, keyboard/focus, forced-colors, reduced-motion and
screenshots for Library, Board and Project Detail at desktop and narrow sizes.
The installed build was `2076cef3` (#575), before #573 changed Board/Library;
it does not verify the newer UI. Axe reported zero violations in sampled
states but incomplete contrast nodes remain; manual contrast, NVDA (not
installed), other routes/states, widths and text scaling remain outstanding.
The report fixes no findings, changes no #561 source/test classifications and
does not close the DS-10 gate or record owner acceptance. Phase 5 and Phase 6
remain `working-ahead`, Releases (current Phase 9) remains `blocked`, and no
phase label changed. Raw evidence remains on the separately linked evidence
branch.
PR #573 is Phase 5 checkpoint gap #4 implementation (application code/tests
plus one checkpoint-doc annotation; no migration): it adds expanded full-store
Board and Library filtering in the native store before applying lane/page
limits - rating, priority, disposition, query expressions, selectable all/any
tag matching, Board filter preservation across in-app navigation, and Library
saved project creation-date ranges and creation-date sorting alongside existing
name/modification/folder/size sorts. Board reads filter before the 100-card
per-lane limit and return a full-store `matchedProjects` count plus filtered
per-stage counts; Library reads filter before paging. Release/album and genre
storage and allocation do not yet exist, so the filter contract accepts those
dimensions (`albums`/`albumMode`/`genres`/`genreMode`) but their controls
remain disabled and selected values cannot match until real data is available
(no parallel model invented). Library creation date is the saved FL Studio
local project date when extracted (projects without one do not match a date
range; unknown dates sort first in oldest-first order); Library stage
filtering accepts a stage ID and query expressions can use `stage:name`.
Dots audit comment 7820148721 findings were fixed in `cf134863`: shared
Unicode-aware SQLite matching (`fb_search_path`/`fb_file_name`, later plus
registered `fb_lower` for `stage:`) fixes accented-capital Board
search/name/path/stage queries, and Clear filters remains available after an
invalid query follows zero results. The later head `bba0431b` added the
`fb_lower` `stage:` fix, Board/Library copy fixes, lowercase Library filter
labels and a Library UI control test while keeping Rust Unicode escapes in
test fixtures at 0 non-ASCII added lines (acknowledging Dots comments
7820148721/7820973062). Final head `5d0776fe`, checks 15/15 green; closes no
issue. The +3-line annotation in
`docs/review/phase5-checkpoint-refresh-20261215.md` records Gui's 2026-12-17
owner decision that the remaining filter model blocks the checkpoint and is
not deferred to Phase 9 (the item text describes the checkpoint state; see the
implementing change for current status). No migration; no visual screenshots
were captured, and manual visual/accessibility review remains pending. Merge
alone is not owner acceptance: gap #4 implementation is now merged on main;
Phase 5 remains `working-ahead` with acceptance held under RM-10 while FTS
inside notes (slice 4) remains pending; Phase 8 Releases remains `blocked`
(album/genre storage/data still absent and other blockers open); no phase label
changed.
PR #575 is Phase 3 PP-4 Slice 5 implementation (code, tests, CI and workflow;
no new migration, no docs change, no UI): it adds six typed Tauri commands over
the device-local plugin inventory storage/Windows adapter -
`get_plugin_inventory`, `refresh_plugin_inventory`,
`cancel_plugin_inventory_refresh`, `clear_plugin_inventory`,
`add_plugin_search_folder` and `remove_plugin_search_folder`. Default builds
register the commands and return fixed `unavailable` /
`plugin_inventory_disabled` envelopes without linking the adapter; an explicit
`plugin-inventory` Cargo feature (default remains `[]`) enables the optional
dependency, host/worker and command implementation. Strict decoders reject
unknown fields, paths, registry values, extensions, oversize payloads,
non-opaque IDs/cursors and wrong schema versions before I/O; one bounded
refresh worker holds cooperative cancellation, a shared 60-second deadline,
stale-generation fencing/state-lock publication and releases SQLite during
filesystem I/O, with native-only path/opened-identity handling and a Rust
folder picker on a blocking thread. Successful responses contain only opaque
IDs/cursors, fixed enums/flags, bounded display fields, counts and source
kinds (no paths, registry values, file identities, raw metadata or raw OS
errors); six scoped permissions and exact capability entries are added with
no broad dialog/fs/shell/sql/process/opener renderer capability; fixed
`plugin_inventory_*` diagnostics and `SafeDiagnostic` redaction for plugin
folders/sidecars/extensions are added; CI gains feature-enabled
plugin-inventory tests and warning-denied Clippy inside the existing
`windows-foundation` job without changing jobs or required-check policy. The #570
delegated-review follow-ups are addressed: M1 class pages use a 512 KiB
serialized-item budget to chunk deterministically within the 1 MiB response
ceiling with a keyset cursor, M2 user-folder paths are canonicalized at
storage time, and M3 deduplicated-root contract accepts only opened-identity
or nested-path covered descendants; L4-L7/N8/N9 remain follow-ups. There is no
new migration (latest stays 028), no Slice 6 Plugin Explorer UI at that
baseline (Slice 6 later merged in #577), no sync projection change, no alias
merging or saved-reference linkage, and no issue closed. Final head `79fab437`,
checks 15/15 green; merge alone is not owner acceptance: Phase 3 remains
`accepted` with backlog, PP-4 slices 1-5 merged and slices 6-7 were pending at
that baseline (Slice 6 later merged in #577 leaving slice 7: synthetic
installed-device qualification and MVP closure), Phase 4 remains `not started`,
and no phase label changed.
PR #574 is Phase 5 notes slice 3 implementation (code, storage migration 028,
desktop bound updates, client UI, tests, CI and docs): it implements rich
formatting for the main project note body from plan NQ-1 F1, NQ-2 and NQ-3,
without FTS/search (slice 4), sync or Phase 4 rekey. Migration
`028_project_note_rich_format.sql` rebuilds `project_note` and
`project_note_revision` to allow `document_version IN (1, 2)` and v2 bounds
(plain title <= 200, stored body <= 40,000, derived `plain_text` <= 40,202);
populated v1 notes are escaped into literal v2 Markdown-subset text with
visible text/`plain_text`/`updated_at_ms` preserved and one v2 upgrade
revision, while every v1 snapshot stays untouched; cleared/never-saved notes
get no upgrade revision; restoring a v1 snapshot converts literally to v2 and
unchanged restores (including legacy cleared v1) no-op. `board.rs` adds the
native document-v2 subset/parser and one version-aware `plain_text` routine
(paragraphs/line breaks, one `##` heading level, same-line bold/italic without
nesting, flat bulleted/numbered lists; links, bare URLs, images, raw HTML,
code, quotes, `#`/`###`, checklists, nested lists and underscores stay
literal; client never writes `plain_text`; formatting-only changes append
revisions without changing visible text). Client `projectNoteFormat.ts`
mirrors the subset/escapes/toolbox edits; `ProjectNotePreview.tsx` renders only
plain React headings, paragraphs, lists, `<strong>` and `<em>` (never anchors,
images, scripts or raw HTML) for Board draft/conflict/revision previews and
Project Detail's saved view, with v1 snapshots rendered literally. The Board
note editor adds a keyboard-accessible formatting toolbar (heading, bold,
italic, bullet list, numbered list), Ctrl/Cmd+B/I shortcuts, restored
focus/selection, persistent `aria-atomic` polite status region and a preview
toggle (`aria-pressed`, `aria-controls` only while open); contracts/adapters
accept v1/v2 and the 40,000 body bound, and no new desktop command/permission
was needed. The branch was rebased after #570 so migration 028 follows 027 at
ledger position 28; the plugin-inventory 027 upgrade test was made positional;
`DATA_MODEL.md` and `docs/review/project-note/README.md` are updated (README
retains stale pre-merge "awaiting owner review and merge" wording, C15).
Installed WebView2/NVDA rendered capture was not run locally; automated
component, keyboard/focus/live-region and axe tests were added, and history
comparison/extra formatting/sync remain deferred. Final head `e656647f`, checks
15/15 green; closes no issue; merge alone is not owner acceptance: Phase 5
remains `working-ahead` with acceptance held under RM-10 because FTS inside
notes (slice 4) is the only remaining pulled-in notes item after #574 (third
of four) lands; no phase label changed.
PR #572 is Phase 6 implementation (application code and tests only; tokens,
client CSS, component class changes and tests; no docs, migration, parser,
notes or storage change): it begins the #569 borderless surface/revised
action-key treatment while preserving DS-8a identity tokens - adds
panel/card/tab/action/scrollbar roles, sets the decorative outline/division/
guide border-width tokens to 0 (focus remains an independent 3px indicator),
imports `visual-treatment.css` and `navigation-treatment.css` in the desktop
entry, applies cut-corner borderless controls/planes/fields/navigation,
restyles action keys (empty-Board manage folders primary, open library
supporting; Library/startup actions prioritized; scan/retry supporting),
keeps empty progress cells visible and restores the journal focus outline
after decorative widths become zero. `navigation-treatment.css` also sets the
disabled Project reason to wrap (`overflow: visible; overflow-wrap: anywhere;
text-overflow: clip; white-space: normal`), addressing the desktop truncation
finding in source pending rendered confirmation; `shellSession.ts` is
unchanged so the `.app-shell` scroll-history finding remains code-unresolved.
Dots audit comment 7819148660 findings were fixed in the final code: empty
Board primary/supporting action priority is explicit, hover does not apply
while a key is held (pressed face/displacement wins), and selector/action
tests cover simultaneous hover+press and the Board hierarchy. No screenshots
were captured; installed Windows WebView2 desktop and narrow populated states,
long Library names, keyboard focus, forced colors, text scaling and contrast
remain unverified, the remaining surface/control inventory still needs review
against #569, and this is not visual or DS-10 sign-off. PR checks were 15/15
green on final head `8406007d`; closes no issue, and no phase label changed:
Phase 6 remains `working-ahead` with no checkpoint or acceptance.
PR #571 is docs-only: it adds `docs/review/phase-8-gate-readiness-20261217.md`
(325 lines), a read-only audit of the six **Phase 5 checkpoint items and
Releases preparation (Phase 9, formerly Phase 8)** gate-readiness blockers at
audit boundary `456306a67b99306435a529762f89d0057b7ece3d` (PR #567; with #542
the only two merges after the note's old `5980d88c` baseline). It explicitly
does not evaluate the current Phase 8 Audio Exports gate; future album/release
and genre filters are not, by themselves, blockers of Audio Exports. Per-blocker
verdicts at that boundary: (1) Phase 5 acceptance STILL OPEN (RM-10 hold; #567
only slice 1; #566 was still open then and #566/#570/#574 have since landed
without owner acceptance, #574 adding rich formatting while FTS remains
pending); (2) RM-1 status note PARTIALLY MET because the main
`bc2b3869` copy still had stamp `5980d88c` and pre-#567 Phase 5 text (RM-1
re-verifications live on the unmerged note branch; this update does not merge
the note and no Gui go for a note PR exists); (3) one-click Board editing STILL
OPEN (move/progress behind `<details>`/`<summary>edit project</summary>`);
(4) accessibility gate blockers STILL OPEN (A11Y-01/08 partial,
A11Y-03/09/15/16/17 open; no post-re-audit merge closes them); (5) filter-model
classification STILL OPEN implementation - Gui decided in main chat on
2026-12-17 17:12 BRT that completing the partial filter model is **BLOCKING
work**, not deferred to Phase 9, and a Terra thread (`mcp:a7458011`) is
implementing the expanded Board/Library filter model now in PR #573
(Board: album/release, genre, rating, priority, disposition, free search,
AND/OR tags, whole-library filtering; Library: all the same plus project
creation-date filter and sort options; no implementation was merged at the
audit boundary, and PR #573 has since merged the implementation recorded above
without owner acceptance); the report also
notes the note's "no session persistence" wording was stale because PR #517
already added session-scoped in-memory Board filter persistence (resets on app
close/restart); (6) installed-app/GUI evidence STILL OPEN - Gui ordered Luna
(`mcp:8630f2a8`, running since 2026-12-17 17:17 BRT) to build/install/run the
app and collect axe/contrast on the real screen, keyboard/focus,
forced-colors, reduced-motion and NVDA if installed; owner path is collect, not
accept-or-defer, and evidence later landed via #576, with gaps remaining. Dots scope findings
7818397094/7818618294 were resolved by correcting the report title/summary and
the PR title/body to separate the Phase 5 checkpoint/Releases preparation
(Phase 9) items from the current Phase 8 Audio Exports gate. The PR closes no
issue, changes no code/tests/migrations, and its final head `b57f523d` had
15/15 green checks; no phase label changed: Phase 5 remains `working-ahead`,
Phase 8 Releases (current Phase 9) remains `blocked`, and the current Phase 8
Audio Exports phase remains `working-ahead`.
PR #570 is Phase 3 PP-4 Slice 4 implementation (code, storage migration 027,
tests, CI and `DATA_MODEL.md` docs): it adds device-local installed-plugin
inventory storage with five strict `plugin_inventory_*` tables and explicit
indexes in `crates/storage-sqlite/migrations/027_plugin_inventory.sql`;
complete-only generation-fenced transactional commits; non-authoritative
outcomes return `NotCommitted` without writing committed
inventory/presence/generation, with separately fenced outcome history;
user-folder add/remove and clear/reset semantics (adding a folder advances
generation in the same transaction, removal deletes its config and derived
observations, clear/reset preserves configured folders while invalidating
stale cursors and late refreshes); and bounded path-free read models (100-item
page cap, limit+1 continuation, format/presence filters before paging,
serialized page ceiling, generation/shape-bound opaque cursors, indexed
class-UID lookup, duplicate UID preservation, missing-only-on-authoritative-
present-root behavior). `DATA_MODEL.md` records the additive tables, sync
exclusion, complete-only semantics and saved-reference `read_plugin_explorer`
query-plan audit. It is storage-only and inactive in apps: no desktop command,
UI, scanner wiring, parser, registry access, binary open/load, sync projection
or saved-reference linkage; alias merging and saved-reference matching remain
undecided; closes no issue. Dots audit comment 7813034704 findings were
addressed in the final merged state: migration 027 now follows landed 025/026
in the ledger, and user-folder add advances generation with a regression test
preserving published inventory. Final head `65a417a8`, checks 15/15 green;
merge alone is not owner acceptance: Phase 3 remains `accepted` with backlog;
PP-4 slices 1-4 were merged at that baseline, and Slice 5 later merged
in #575 and Slice 6 in #577 leaving slice 7 (synthetic installed-device
qualification and MVP closure); Phase 4 remains `not started`, and no phase
status changed.
PR #566 is Phase 5 notes slice 2 implementation (code, storage migration 026,
desktop commands, client UI, tests, CI and docs): it implements project-note
revision history from plan NQ-7 R1, NQ-8 and NQ-9 - migration
`026_project_note_revision.sql` adds the STRICT append-only
`project_note_revision` snapshot table, backfilling each existing populated
note as revision 1, retained for the life of the owning `project_file` with
no automatic pruning and cascade on file deletion; storage `board.rs` now
returns `revision_number`/`document_version` (never-saved revision 0 versus a
retained clear revision), checks `base_revision`, no-ops identical saves,
appends every changed save including formatting-only edits and cleared
snapshots, and adds restore plus cursor-paged history where the 500-row
ceiling is per read only, never a cap on accessible history (a test restores
revision 1 beyond the 500 most recent); desktop adds
`get_project_note_history`/`restore_project_note_revision`, extends
`set_project_note` with `baseRevision`, adds fixed
`project_note_revision_conflict`/`unknown_project_note_revision` diagnostics
and Board permissions/capability entries; Board and Project Detail expose
dated history/preview/restore-as-new-revision, empty-editor history access
and stale-draft/stale-restore protection (never silent retry);
`DATA_MODEL.md`, the Phase 5 plan and `docs/review/project-note/README.md`
document the semantics. Dots's comments were addressed in the final heads:
restoring a revision while an unsaved Board draft exists now preserves the
draft with an explicit keep/discard notice (comment 7810004649, fixed in
`55edbef5`), and the migration-order finding was closed by rebasing onto #567
so 025 precedes 026, with an every-prefix upgrade test plus a disposable
025-to-026 validation (Dots confirmed for `6fa72c8`; the migration job log
passed in CI); PR #566 checks were 15/15 green. It closes no issue, produced
no installed WebView2/NVDA capture (jsdom component tests only), and its
merge alone is not owner acceptance: Phase 5 remains `working-ahead` with
acceptance held under RM-10; at that baseline rich formatting and FTS inside
notes remained pending (journal deletion #567 and note revision history #566
were two of the four pulled-in items), and rich formatting has since landed
via PR #574 (above), leaving FTS inside notes pending; the merged
project-note review README still carries stale pre-merge status wording
(C15).
PR #569 is docs-only (Phase 6 design specification, with no CSS, component,
asset or runtime change): it specifies borderless surfaces and a new action
hierarchy after Gui reviewed Luna's #565 prints on 2026-12-17 at 13:01 BRT
and directed removing the white lines and redesigning the buttons -
decorative rules, hatching, joints and button edges are replaced by six dark
planes and measured gaps (the four shared border-width tokens go to 0 for
decoration, scrollbar fallback tokens included), one ivory primary next
action and slate supporting keys with a single cut corner, preserving DS-8a
colors/drawings, English copy and the dark-only theme, and retaining the
independent 3px focus indicator with a dark 2px gap; it documents contrast
calculations, selection/disabled cues and the DS-10 rendered evidence
required on the separate implementation head, and records a separate narrow
Library scroll/wrapping check (removing lines cannot recover clipped text).
It updates only `docs/review/visual-unification-guide/README.md` and
`docs/design/fruitboard-design-system-reference.md`, closes issue #568, and
its checks were 15/15 green. Dots's audit (on `3487a0d`) reported no new
findings preventing review and recalculated the tightest pairs (hover-blue
text 4.55:1; secondary-key fill outline 3.06:1 on plane 4, avoided on plane 5
at 2.30:1), without running the app. Implementation, rendered
contrast/WebView2/NVDA evidence, new Luna captures and Gui's visual
acceptance of the implemented result remain pending: Phase 6 remains
`working-ahead` with no checkpoint or acceptance, a merge alone is not owner
acceptance, and the merged specification still carries pre-merge "proposed
for Gui's review" status wording (C16), while its "no implementation or
visual acceptance claimed" substance remains true. The #565 Luna capture
itself now exists as the specification's Before evidence (capture commit
`795c15c4`, reviewed by Gui), but the C12 code findings are not fixed by this
docs-only specification.
PR #567 is Phase 5 notes slice 1 implementation (code, storage migration 025,
desktop commands, client UI, tests, CI and docs): it implements journal entry
deletion/history from plan NQ-10 J3, NQ-11 and NQ-12 - migration
`025_journal_history.sql` adds nullable `deleted_at_ms` and a
`(project_file_id, deleted_at_ms, occurred_at_ms, id)` index; storage adds
delete/restore/purge and older-revision removal with active/deleted sections
bounded at 500 rows each and exact totals; desktop adds four Board commands
with strict schemas, permission/capability entries and fixed diagnostics;
Board shows a separate journal history section with restore, revision history,
remove-one-older-revision and purge controls using the exact plan prompts,
two-step inline confirmation/focus return/persistent live region, while
Project Detail filters deleted entries from the timeline and no journal action
emits `activity_event` rows; `DATA_MODEL.md` and
`docs/review/journal/README.md` document the semantics. Dots's concurrency
finding (comment 7809972100: late restore/remove responses overwriting newer
state) was addressed in the final head by atomic updates to one latest
JournalList state, stale-getJournal sequence guarding, same-row pending-action
gating and a controlled out-of-order regression test; PR #567 checks were
15/15 green on the final head. It closes no issue and its merge alone is not
owner acceptance: Phase 5 remains `working-ahead`, acceptance stays held under
RM-10, and the other pulled-in notes improvements (rich formatting, FTS
inside notes, note revision history) remained unimplemented on main at that
baseline; project-note revision history has since landed via PR #566 and rich
formatting via PR #574 (recorded above), leaving FTS inside notes pending; the
merged journal review README still carries stale pre-merge status wording
(C14).
PR #561 is docs-only: it re-audits all 19 DS-10 accessibility findings at
source/component-test level against main `1c004cef` (all nine fixing
PRs #517, #528, #532, #533, #534, #535, #539, #541 and #558 verified merged)
and adds `docs/review/a11y-ds10-reaudit-20261217.md` plus a re-audit notice
and updated status table in `docs/review/visual-unification-guide/README.md`.
Status summary at source/test level: CLOSED for A11Y-02, 06, 07 and 12;
PARTIAL for A11Y-01, 08 and 13; OPEN for A11Y-03, 04, 05, 09, 10, 11, 14, 15,
16, 17, 18 and 19. Rendered axe with contrast enabled, keyboard/focus traces,
NVDA, forced-colors, reduced-motion and installed Luna captures were not
executed and remain pending; missing rendered evidence keeps the DS-10
release bar open, and all seven gate blockers remain not closed (01/08
partial; 03/09/15/16/17 open). No client code or tests changed; no phase
status changed and no Phase 6 acceptance is recorded. Dots's audit comment on
PR #561 (2026-12-17T09:15:48Z) found A11Y-07 and A11Y-12 lack the specific
regression tests for their fixes while marked CLOSED (code/test); the merged
re-audit keeps those labels with gap notes, recorded in C13, not owner
accepted.
PR #564 is a Phase 3 PP-4 implementation PR (code, tests, CI and docs): it
implements Slice 3's Windows read-only inventory source adapter behind Slice 2
injected ports - Known Folder resolution (`SHGetKnownFolderPath` with
`KF_FLAG_DONT_VERIFY`), allowlisted read-only VST2/FL Studio registry hints
with explicit 32/64-bit local-machine views and bounded `REG_SZ`/
`REG_EXPAND_SZ` reads, `%FLPath%` substitution only from the verified
FL Studio install-path value, bounded `CLAP_PATH` read/expansion, read-only
handle-relative `InventoryPort` with opened-identity dedupe and fixed sidecar
reads/refusal of reparse/offline/recall entries, never opening candidate
plugin binaries for content, and a fixed unavailable adapter on non-Windows
builds. It adds native/injected-port/Windows synthetic tests, policy/static
boundary checks, target-gated exact `windows-sys` features, `Cargo.lock`
updates, a `fruitboard-plugin-inventory` Clippy/test step in the
`rust-portable` Foundation job (`DEVELOPMENT.md` row 570 and `ci-policy`
test), and the Slice 3 registry hint allowlist decision record
(`docs/review/plugin-explorer-mvp-slice3-registry-allowlist-20261217.md`)
with ADR-010/decisions-record references. No migration is added and the
adapter remains inactive in the desktop app, storage, commands and UI;
alias merging and saved-reference linkage remain open; it closes no issue.
Status-neutral: Phase 3 remains `accepted` with backlog (slices 4-7 remained
at that baseline; Slice 4 has since merged in #570, Slice 5 in #575 and Slice
6 in #577, leaving slice 7: synthetic installed-device qualification and MVP
closure), Phase 4 remains `not
started` (plugin inventory is not the project-identity spine), no phase
status change and a merge alone is not owner acceptance. Dots's audit comment
7804031157 on an earlier head flagged source resolution starting a separate
deadline/cancellation after resolution; final merged code shares one
worker-start 60-second monotonic deadline and cancellation checks before/
between source queries and into traversal, with injected-port/fake-clock
tests (addressed in final head; no owner acceptance).
PR #565 is application code and tests only (Phase 6 compact-shell and desktop
top-tab navigation fix): below 48rem the compact shell uses a 100dvh flex
column with `.main-content` scrolling and a non-shrinking footer nav, adds a
16rem `.shell-column` content floor and vertical `.app-shell` scroll fallback
for low-height/enlarged-text/on-screen-keyboard cases, tightens compact tab
card spacing/growing copy so active labels stay one line and the disabled
Project reason wraps by whole words, and switches desktop `.index-tabs` to a
grid (2 balanced columns below 64rem, 4 equal columns at 64rem+) with
single-line ellipsis for the disabled Project reason and 8px gaps;
`apps/client/src/app/shellStyles.test.ts` adds computed-style/cascade tests.
Hairline tokens from #562 are preserved unchanged; no docs, migration, color
palette or phase status changed. The PR reports local headless Chromium
measurements only; the post-merge Luna capture was pending in the PR and was
later made (capture commit `795c15c4`), reviewed by Gui and made the Before
evidence for the docs-only #569 specification; implementation began via
PR #572, whose screenshots/installed/rendered verification remain pending.
Dots's
audit comments: the low-height collapse finding was fixed in `43b5bf8a` and
confirmed resolved; two findings were unresolved on #565 final head `37470d96` -
`.app-shell` scroll position is not captured/restored in shellSession history
(still unresolved in code), and the desktop disabled Project reason is
truncated to "choose a project..." against DS-2's no-truncation rule (PR #572
later sets it to wrap in source pending rendered confirmation); recorded in
C12, not owner accepted. A
merge alone is not owner acceptance.
PR #560 is docs-only: it syncs `DEVELOPMENT.md` with current main and corrects
remaining #545-sweep status notes, touching only `DEVELOPMENT.md`, `README.md`,
`docs/PHASE_2_EXECUTION_PLAN.md`, `docs/review/owner-decisions-20261216.md`
and `docs/review/owner-open-questions-20261215.md`. It updates
`DEVELOPMENT.md` status lines (line 3 and 232-234 now say Phase 3 FLP
Intelligence active - a stale phase-status contradiction recorded in C11),
Foundation CI table scopes/rows (lines 566-577), local pre-merge gate wording
(lines 579-581), and packaging-smoke wording (lines 631-649, separating
hosted, default local and `-AnalysisJobs` modes and addressing Dots's PR #560
audit comment); it marks #535/#539 merged in `README.md:64`,
`docs/PHASE_2_EXECUTION_PLAN.md` lines 45/128/318/345/463/564,
`docs/review/owner-decisions-20261216.md:64,94` and
`docs/review/owner-open-questions-20261215.md:194,324`. No app source, tests,
workflow, migration, or phase acceptance changed; no phase status changed, and
a merge alone is not owner acceptance.
PR #562 is application code and tests only (Phase 6 UI stroke/shape polish):
it thins shared dark-theme border tokens (`--border-width-outline` 2px -> 1px,
`--border-width-division` 1.5px -> 0.5px, `--border-width-guide` 1px ->
0.5px; `--border-width-standard` stays 1px; focus outline 3px / offset 2px
unchanged), updates shell/prism/Board/Library/Preferences/Detail stroke
weights plus responsive and forced-colors rules, reduces prism depth/travel,
removes the white prism drop-shadow filters and white `.board-card`/
`.project-detail-tempo-figure` box-shadows, and updates
`apps/client/src/app/shellStyles.test.ts` token/no-drop-shadow assertions.
No color palette, icon artwork, typography, docs, or phase status changed.
The PR reports local headless-Chromium checks; native Tauri/populated
Library/Board/Project Detail/Export verification and final comparison with
PR #558 captures remain pending; a Luna capture of merged main after #565
(which includes #562) was later made as #569 Before evidence, but it does not
supply the populated/native verification described here or close C10.
Dots's audit comment on PR #562 (2026-12-17T09:33:26Z) flags the Library
shortcuts' remaining 1.93:1 wall-vs-surface contrast after the light bottom
outline removal against A11Y-13's 3:1 functional-border rule; merged code
keeps 0.5px light side borders and no bottom drop shadow, so the finding is
recorded (C10), not resolved or owner accepted. A merge alone is not owner
acceptance.
PR #563 is docs-only: it updates `docs/review/phase-5-notes-improvement-plan.md`
only, settling NQ-1 through NQ-13 by delegation on 2026-12-17 (Gui delegated
the follow-up decisions to Astra; section 6 preserves every question and
section 7 records the answers). The plan selects F1 Markdown-subset note
formatting with preview (project-note body only; separate 200-character plain
title), S2 local rebuildable FTS5 search over the current saved project-note
title/visible body with Library notes-search mode and word/prefix `unicode61`
matching, R1 full-snapshot note revisions retained indefinitely with
history/preview/restore, cleared-state history and base-revision stale-save
checks, and J3 two-stage journal deletion with restore, history removal,
active-database-only purge with backup warning, two-step inline
confirmation/focus/live-region behavior, and no journal activity events;
delivery order is journal deletion, note revisions, formatting, then search.
The plan remains plan-only: no code, migration, dependency, command,
permission, UI, other existing-doc rewrite or owner-question wording change;
it closes no issue.
Phase 5 remains `working-ahead` and acceptance stays on hold under RM-10
pending the remaining notes implementation (the NQ decisions are delegated
plan choices, not owner acceptance; the same-day PR #567 journal-deletion
slice is recorded above, not owner acceptance); no other phase status changed
and a merge alone is not owner acceptance.
PR #559 is a Phase 3 PP-4 implementation PR (code plus prerequisite docs and
tests): it adds the Slice 1 records
`docs/adr/010-installed-plugin-inventory-boundary.md`,
`docs/review/plugin-explorer-mvp-decisions-20261216.md` and the ADR index row,
and the pure platform-independent `crates/plugin-inventory/` policy crate
(`fruitboard-plugin-inventory` workspace member: fixed inventory vocabulary,
budgets including the 60-second cooperative deadline, injected observation
ports, bounded metadata-only traversal, bounded in-house JSON5
`moduleinfo.json` parser, normalization, tests; workspace/Cargo.lock updated;
zero package dependencies). No OS adapter, storage schema, native command,
sync projection, telemetry or UI is activated; candidate plugin binaries are
never opened, loaded, validated or executed; it closes no issue. It is
status-neutral: Phase 3 remains `accepted` with backlog (PP-4 slices 3-7
remained at #559; Slice 3 has since merged in #564, Slice 4 in #570, Slice 5
in #575 and Slice 6 in #577, leaving slice 7, and
alias merging/saved-reference linkage stay open), and Phase 4 Project
Identity & Versions remains `not started` because plugin inventory is not the
project-identity spine; no Phase 3 exit acceptance is implied and a merge
alone is not owner acceptance.
PR #557 is docs-only: it adds `docs/review/pp3-slice-6-era-support-design.md`,
the PP-3 slice-6 era-profile promotion design and fixture preregistration
following merged #556 scope proposal and owner decisions D1-D7. It records
the versioned `era-profile-promotion-v1` contract, written per-era checklist
C1-C14, current unpromoted status for FL 20, FL 21, FL 2024, FL 2025, FL 2026,
FL 11.5-19 and FL 1-11.4/UNKNOWN, and preregistered genuine era-representative
fixture requirements under PP-1/PP-2; only the one new document is added, with
no code, fixture, manifest, CI, privacy-allowlist or existing-doc change. D3
GUI-expectation equivalence for FL 20/FL 21 is explicitly OPEN with options
A/B/C and neither era is promoted; the D4 collection check records zero
`25.2.4.5242` saves and zero `26.1.1.5547` saves among the 2,938 owner files
(all 455 FL 2025-family saves are `25.1.3.4922`; all 289 FL 2026-family saves
are `26.1.0.5530`), matching-build acquisition/install is NOT authorized, both
representatives remain uncollected, and no era profile, fixture or field is
approved or promoted. The Dots audit correction (comment 7787912337 on #556)
is adopted in the contract: `extracted` applies to stored and qualified
numeric and text values, UTF-16LE applies only to text, estimates/defaults
remain `inferred`, and absent/unqualified values stay
`unavailable`/`unsupported`. No parser implementation, fixture approval, era
promotion, experimental-flag change, sample-resolution grant or Phase 3
acceptance is included; no phase status changed and a merge alone is not owner
acceptance.
PR #558 is application code and tests only: it applies the DS-9 dark-only
theme (`color-scheme: dark` in `packages/ui/src/tokens.css` and
`apps/client/index.html`, removing the light theme values/fallback), replaces
stock/Lucide icons with the 32 owner-approved custom control pictograms plus
tab/shared shapes (shared/domain drawings outside the 32 controls await Gui's
personal screenshot review), removes `lucide-react` from the client and lockfile, and
applies the #546 identity direction to client/desktop assets and the packaged
ICO. The 32 control drawings, six tab faces, wordmark typography and dark-only
theme were owner-approved in earlier `65247134` prints; Gui's personal visual
sign-off for the DS-8b app icon and revised DS-8c wordmark is still pending,
as are installed WebView2 populated captures and installed
ICO/Explorer/taskbar/window checks. The PR keeps the shipped four-tab
rectangular navigation (no DS-2 six-tab route redesign) and does not bundle
Archivo/IBM Plex Mono fonts; no docs changed and no phase status changed. A
merge alone is not owner acceptance.
PR #555, merged between #556 and #558, is docs-only: it adds
`docs/review/plugin-explorer-mvp-implementation-plan-20261216.md`, a draft
implementation plan for owner review with seven ordered slices and ten v1
decisions made by Astra under Gui's delegation recorded in its Section 6. It
changes no app code, migration, dependency, fixture, manifest, or existing
doc, closes no issue, and changes no phase status; alias merging and matching
installed artifacts to saved project references remain undecided, and the
plan does not accept Phase 3 checkpoint item 9 or phase exit.
Earlier records remain on `main`: PR #556 PP-3 slice-6 era-support scope
proposal (`3e74e5ed`), PR #546 design decisions/DS-7b icon set (`cbc3c33f`),
PR #553 parser license wording (`1860d2b0`), PR #554 Phase 2 p95
upper-bound-only clarification (`8c18ec0a`), PR #552 PP-3 slice-5 spec
(`c4830299`), PR #545 owner-decisions application (`6c877538`), PR #543
ADR-009, PR #549 AU-3 measurement, PR #547/#548/#550/#551 PP-3 slice-1 to
slice-4 specs, PR #544 PP-4 design, and PR #538 RM-6 license record (P0-C
legal review pending).
Phase 7 remains `working-ahead` (entry gate accepted 2026-12-15; no exit
acceptance), Phase 3 remains accepted with backlog (#557 docs-only design,
PR #559 PP-4 slices 1-2, PR #564 Slice 3 Windows adapter, PR #570 Slice 4
device-local inventory storage and PR #575 Slice 5 native commands/worker are
status-neutral), Phase 4 remains `not
started` (#559/#564/#570/#575 plugin inventory work is not the
project-identity spine), Phase 6
remains `working-ahead` with no checkpoint (#558, #562, #565 and #572 are code
only - #572 begins the #569 borderless UI/action-key treatment with Dots
findings addressed in code but no screenshots, installed visual or DS-10
verification yet; PR #561 is docs-only re-audit and #569 is a docs-only
borderless-surface design specification; not acceptance; PR #573 adds Board/
Library filter controls without rendered/installed WebView2 or visual/a11y
review; not acceptance), and Phase 5
acceptance still waits on the remaining notes implementation after PR #539's
docs-only plan (updated by PR #563 with NQ-1 through NQ-13 delegated plan
decisions), the merged PR #567 journal-deletion slice, PR #566
note-revision-history slice and PR #574 rich-formatting slice (three of four
pulled-in items; only FTS inside notes remains pending; no owner acceptance).
The Phase 5 checkpoint gap #4 filter-model implementation merged via PR #573
without owner acceptance: full-store Board/Library filters and creation-date
ranges/sorts are on main, while album/release and genre dimensions remain
disabled and cannot match until Phase 8 storage/data exists and manual visual/
accessibility review remains pending.
PR #571 is a docs-only gate-readiness audit of
Phase 5 checkpoint items and Releases preparation (Phase 9, formerly Phase 8),
status-neutral: at audit boundary `456306a6` the six blockers remain
open/partial (#566, #570 and #574 have since landed but do not supply owner
acceptance, and #574 leaves only FTS inside notes pending for the notes work), the report records Gui's 2026-12-17 17:12 BRT classification of
the partial filter model as blocking work (implementation later merged via
PR #573, recorded above, without owner acceptance) and the 17:17 BRT order for
Luna (`mcp:8630f2a8`) to collect
DS-10 installed-app evidence (reported on main via #576, with gaps remaining), and it does not evaluate the
current Phase 8 Audio Exports gate; Releases preparation (Phase 9) remains
`blocked`. PR #560 is a docs-only sync and status-neutral; its "Phase 3
FLP Intelligence active" status wording is recorded in C11, not a status
change.
Live GitHub merged-PR and issue state was checked with `gh` on the same date,
including the merged PR #573 (`db9aece1`) and issue #399 still open.

Prepared for RM-1 in
[owner-open-questions-20261215.md](owner-open-questions-20261215.md), which asks
what the accepted status of Phases 4 through 8 is today and recommends
recording "one dated gate-status note that states what is accepted, what is
working-ahead, and which checkpoint comes next". This note covers Phases 0-13
with depth on Phases 3-8.

Provenance: this note builds on the earlier local-only
`docs/review/phase8-gate-status-note-DRAFT.md`, recovered untracked in the
local `t3/phase8-gate-status-draft` worktree at `1fba5b52` (it was never
merged or opened as a PR). That draft is superseded by this note at
`docs/review/phase-gate-status-note.md`. This is a documentation-only change,
opened as a docs PR and not merged without Gui's go; no application code
changed.

## 1. Status vocabulary (accepted by owner 2026-12-16)

No closed phase-status vocabulary existed before this note in `ROADMAP.md`,
`DEVELOPMENT.md`, or the phase review documents; status words such as
"pending", "open", "accepted", and "proposed" were used ad hoc. The only
closed status vocabulary found is field-level parser vocabulary (`extracted`,
`unavailable`, `unsupported`, `failed`;
[`fixtures/parser-corpus/manifest.md`](../../fixtures/parser-corpus/manifest.md)),
which does not apply to phases.

**Accepted by the owner on 2026-12-16 (RM-1):** this small closed vocabulary
is accepted. Every phase below carries exactly one status. Merged code alone
is never acceptance; blockers and carried gaps are listed separately in the
table and phase sections.

<!-- markdownlint-disable MD060 -->

| Status          | One-line definition                                                                                                            |
| --------------- | ------------------------------------------------------------------------------------------------------------------------------ |
| `not started`   | No phase implementation is merged; only outline, design, or decision material exists.                                         |
| `in progress`   | Implementation is being delivered within the phase and its exit is not yet accepted.                                          |
| `working-ahead` | Phase implementation is merged on `main` while the phase checkpoint or exit acceptance is not recorded.                       |
| `blocked`       | A named pending owner decision or unmet prerequisite stops the defined next step.                                            |
| `accepted`      | An explicit dated owner decision accepts the phase checkpoint or exit, with any carried gaps, deferrals, or backlog recorded. |
| `complete`      | Accepted with all phase exit scope delivered and no carried phase gaps.                                                       |

<!-- markdownlint-enable MD060 -->

## 2. Per-phase status table

The new dedicated performance phase is decided (section 6) and is shown in its
decided slot before the former Phase 7; `ROADMAP.md` was renumbered by merged
PR #545 (`6c877538`, 2026-12-16): current Phase 7 is Performance and former
Phases 7-13 are now Phases 8-14 (directory names unchanged). This note's table
keeps the pre-renumber labels for traceability with the current repository
label after `->`; no phase status changed.

<!-- markdownlint-disable MD060 -->

| Phase (pre-renumber label -> current repository label) | Status | Done (verified merged evidence; details below) | Accepted? | Missing / blocking | Next checkpoint |
| -------------------------------------------- | ------ | ----------------------------------------------- | --------- | ------------------ | --------------- |
| 0 Product & Architecture | `complete` | #6, #7, #8, #9, #19; epic #1 closed | `docs/PHASE_0_REVIEW.md` (2026-09-04) | None | Closed; Phase 1 followed |
| 1 Application Foundation | `complete` | #20-#26, #29; #30-#31 follow-ups; epic #10 closed | `docs/PHASE_1_REVIEW.md` (2026-09-06) | None | Closed; Phase 2 followed |
| 2 Scanner MVP | `accepted` | #52, #55, #59, #60, #62, #68, #70, #80, #92, #110, #121, #123, #132, #143, #466, #535 (F3 design doc), #536 (RM-4 #107 annotation), #537 (F3 measurement doc); #554 (Phase 2 p95 upper-bound-only clarification doc); #597 (scan-console enabled in the default desktop build, `default = ["scan-console"]`; code/tests/packaging-smoke only, no migration/client/docs change; Phase 2 acceptance and P2-08 Partial unchanged); #613 (790c1be0) carries live and terminal directoriesVisited; #630 (712494d2) reports honest live file counters and a terminal total only after successful publication. | `acceptance-2026-09-14.md` (accepted with known gaps; Phase 2 acceptance stands as recorded - a merge is not owner acceptance); F1/F2 decided (F2 closed as met under the 11,000 ms upper-bound-only decision; #554 (`8c18ec0a`, 2026-12-16 19:34 BRT) records that clarification across the Phase 2 plan/evidence docs, docs-only with no code/threshold change); F3 closed (measurement recorded non-qualifying via #537; design approved and merged via #535 `9740d7da`, 2026-12-16 13:22 BRT); #107 closed by owner 2026-09-15 (#536 annotated RM-4); #47/#48 closed as NOT_PLANNED out of scope 2026-12-16 | P2-08 remains Partial (unsupported/worker_failed installed evidence and owner disposition); #40 open; RM-4 pending | No further Phase 2 checkpoint; RM-4 dispositions pending |
| 3 FLP Intelligence | `accepted` | Parser/Library/automation/genuine-save slices #224-#493; generic parser #461/#463/#464; fuzz #468/#487/#491; #493; #538 (RM-6 license record doc); #544 (PP-4 inventory design doc); #547 (PP-3 slice-1 spec/fixture preregistration doc); #548 (PP-3 slice-2 spec/fixture preregistration doc); #550 (PP-3 slice-3 spec/fixture preregistration doc); #551 (PP-3 slice-4 spec/fixture preregistration doc); #552 (PP-3 slice-5 spec/fixture preregistration doc); #553 (parser license-wording update doc); #556 (PP-3 slice-6 era-support scope proposal doc); #555 (Plugin Explorer MVP implementation plan doc); #557 (PP-3 slice-6 era-profile promotion design/fixture preregistration doc); #559 (PP-4 slices 1-2: ADR-010/decisions records + pure inventory policy crate); #564 (PP-4 slice-3 Windows read-only source adapter code/tests/CI/docs); #570 (PP-4 slice-4 device-local inventory storage code/tests/CI/docs; migration 027); #575 (PP-4 slice-5 native Tauri commands/worker code/tests/CI/workflow/permissions; feature-gated default-disabled; no migration/UI); #577 (PP-4 slice-6 device-local inventory view client code/tests/styles; no migration/docs; installed-device/visual evidence and docs/ADR deferred to slice 7); #588 (PP-4 slice 7 docs-only synthetic installed-device qualification and ARCHITECTURE.md boundary note; no product code/migration/ROADMAP gate change); #598 parser sidecar staged for dev/build; #600 decoupled analysis from packaging-smoke; #616 synthetic PP-4 tests for slices 2-3 and 5; #627 default analysis activation; #629 PP-3 Playlist-visibility preregistration; #633/#635 FL21 21.2.2.3914 verification and exact-profile promotion; #638 PP-3 Phase A automationDetails target labels and curve-point counts; #641 PP-3 MIDI controller fixture preregistration (six exact-profile slots, none filled; exact owner approval required before implementation); #642 exposes saved parser-detail snapshots in Smoke builds without enabling analysis-jobs; #643 PP-3 slice-3 mixer routing fixture preregistration (five exact-profile slots, none created or approved; docs-only, no implementation); #644 PP-3 slice-4 arrangement and duration fixture preregistration (four exact-profile slots, none created or approved; docs-only, no implementation); #645 amends the MIDI first-qualification profile from 26.1.0.5530 to 26.2.2.5885 (owner-approved profile change only; no fixture approved); #825 adds bounded FLP event-206 Genre extraction to the versioned parser result and saved analysis (present/confirmed-empty/unavailable/unsupported per-field states; FL21 promoted-profile builds report it unsupported pending requalification; parser crate 0.1.12); #833 reworks the Plugin Explorer and installed-plugin views over the existing PP-4 inventory data (no new inventory behavior or migration; alias merging/saved-reference linkage still open). | Owner decision 2026-12-16: RM-2 scope and exit accepted with generic-parser framing + Phase 3 backlog; RM-3 accepted as targets only; RM-5 first-run guided setup decided; RM-6 PolyForm Noncommercial 1.0.0 decided and PyFLP oracle-only decided; #538 merged (`54df8bda`, 2026-12-16 13:53 BRT) records LICENSE/LICENSE_INTENT on main; #553 (`1860d2b0`, 2026-12-16 19:56 BRT) updates stale parser license wording in FLP_PARSER.md/ADR-002 to that decision (docs-only; P0-C legal review still pending); PP-4 inventory design record merged #544 (`51f29858`, 2026-12-16 14:57 BRT; design only, alias merging undecided); PP-3 slice-4 spec/fixture preregistration merged #551 (`3ba27e03`, 2026-12-16 15:27 BRT; spec only, no implementation/fixture approval); PP-3 slice-2 spec/fixture preregistration merged #548 (`656bdbb5`, 2026-12-16 15:54 BRT; spec only, no implementation/fixture approval); PP-3 slice-3 spec/fixture preregistration merged #550 (`4b4df4bc`, 2026-12-16 16:17 BRT; spec only, no implementation/fixture approval); PP-3 slice-1 spec/fixture preregistration merged #547 (`d3bcd4ca`, 2026-12-16 16:43 BRT; spec only, no implementation/fixture approval); PP-3 slice-5 spec/fixture preregistration merged #552 (`c4830299`, 2026-12-16 19:06 BRT; spec only, no implementation/fixture approval); PP-3 slice-6 era-support scope proposal merged #556 (`3e74e5ed`, 2026-12-16 21:54 BRT; scope proposal + D1-D7 owner decisions, era support only, sample resolution deferred; no parser implementation, fixture approval, era promotion, sample-resolution grant, or Phase 3 acceptance; no phase status change); PP-4 MVP implementation plan merged #555 (`19398bdb`, 2026-12-16 22:50 BRT; docs-only draft implementation plan for owner review, seven slices, ten Astra-delegated v1 decisions in Section 6; no implementation, fixture approval, or existing-doc rewrite; closes no issue; alias merging and saved-reference matching still open; no phase status change); PP-3 slice-6 era-profile promotion design/fixture preregistration merged #557 (`f4921ddf`, 2026-12-17 06:51 BRT; docs-only: `era-profile-promotion-v1` contract, C1-C14 checklist, all era profiles unpromoted, PP-1/PP-2 fixture requirements; D3 GUI-expectation equivalence for FL20/FL21 remains OPEN, D5 first promotion set pending; D4 collection check found zero `25.2.4.5242` and zero `26.1.1.5547` saves among 2,938 owner files, matching-build acquisition/install NOT authorized; no parser implementation, fixture approval, era promotion, experimental-flag change, sample-resolution grant, or Phase 3 acceptance; no phase status change); PP-4 Slice 1 prerequisite records and Slice 2 pure policy crate merged #559 (`c2e6307c`, 2026-12-17 07:19 BRT; adds ADR-010, plugin-explorer MVP decisions record, ADR index row, and `fruitboard-plugin-inventory` crate with fixed vocabulary/budgets/ports/metadata-only traversal/JSON5 moduleinfo parser/normalization/tests; no OS adapter, storage schema, native command, sync, telemetry or UI; binaries never opened/loaded/validated/executed; closes no issue; alias merging/saved-reference linkage still open; Phase 3 remains accepted with backlog; Phase 4 remains not started; no phase status change); PP-4 Slice 3 Windows read-only source adapter merged #564 (`b7a0ebc3`, 2026-12-17 12:41 BRT; Windows Known Folder/registry/`CLAP_PATH`/handle-relative source adapter behind Slice 2 injected ports, read-only allowlisted registry views and `%FLPath%` verification, fixed sidecar reads and reparse/recall refusal, never opens candidate plugin binaries for content, non-Windows unavailable adapter; tests/policy checks, target-gated `windows-sys` features, `Cargo.lock`, rust-portable CI + DEVELOPMENT row 570, Slice 3 registry allowlist record and ADR-010/decisions references; no migration; adapter inactive in desktop app/storage/commands/UI; closes no issue; alias merging/saved-reference linkage open; Dots deadline/cancellation comment addressed in final code; Phase 3 remains accepted with backlog, slices 4-7 remained pending at #564; Phase 4 remains not started; no phase status change); PP-4 Slice 4 device-local inventory storage merged #570 (`b839827d`, 2026-12-17 18:57 BRT; adds migration 027 with five strict device-local `plugin_inventory_*` tables and explicit query indexes, complete-only generation-fenced transactional commits, non-authoritative outcomes returning NotCommitted without writing with separately fenced outcome history, user-folder add/remove/clear/reset semantics, bounded path-free query pages with 100-item cap/cursors/indexed class-UID lookup, and saved-reference query-plan audit; storage-only/inactive in apps; final head `65a417a8`, checks 15/15 green; Dots comment 7813034704 addressed via landed 025/026 ledger order and add-folder generation advance with regression test; alias merging/saved-reference linkage open); PP-4 Slice 5 native commands/worker merged #575 (`2076cef3`, 2026-12-17 21:55 BRT; six typed Tauri commands default-registered returning fixed unavailable/plugin_inventory_disabled envelopes without linking adapter, explicit default-off `plugin-inventory` Cargo feature enabling host/worker/optional dependency; strict request decoding, one bounded worker with cooperative cancellation/60s deadline/stale-generation fencing/state-lock publication, SQLite released during I/O, native-only paths/Rust folder picker; opaque path-free projections; six scoped permissions/exact capability entries, SafeDiagnostic redaction and fixed diagnostics; feature-enabled CI tests/Clippy in existing windows-foundation job; #570 review M1-M3 addressed and L4-L7/N8/N9 follow-ups; no new migration, no UI/sync/alias/saved-reference linkage; final head `79fab437`, checks 15/15 green; closes no issue; Phase 3 remains accepted with backlog, PP-4 slices 1-5 merged and slices 6-7 were pending at that baseline; Slice 6 later merged in #577 leaving slice 7 synthetic installed-device qualification/MVP closure, Phase 4 not started); PP-4 Slice 7 docs closure merged #588 (1839a929, 2026-12-18 10:24 BRT; docs-only qualification from Slice 6 baseline 8634b140; missing installed a11y-tree capture leaves path-freeness PARTIAL, 200% scale right-edge clipping PARTIAL, installed axe 0 violations/1 incomplete color-contrast on 8 nodes PARTIAL, pre-feature downgrade NOT RUN, performance qualification item 9 NOT RUN; alias merging/saved-reference identity undecided; no ROADMAP gate complete and no owner acceptance; Phase 3 remains accepted with backlog, Phase 4 not started); 2026-12-19 PP-2 and analysis decisions are feature-scope approvals, not a new Phase 3 acceptance; #643/#644 preregistrations merged docs-only with no fixture approval or phase acceptance; #645 records Gui approval on 2026-12-20 of the MIDI exact-profile change to 26.2.2.5885 only, not fixture or phase acceptance; Phase 3 remains `accepted` with backlog. | Phase 3 backlog slices open (PP-3 slice-6 D3 Option A accepted for FL21; FL20 GUI-expectation equivalence remains open; 25.2.4.5242 and 26.1.1.5547 representatives uncollected; PP-4 implementation partial: slices 1-7 merged (policy crate + Windows read-only source adapter + device-local inventory storage/query indexes with migration 027 + native Tauri commands/worker feature-gated default-disabled + slice 6 device-local inventory view + slice 7 docs-only synthetic installed-device qualification and ARCHITECTURE.md note via #588 with open limits: missing installed a11y-tree path capture, 200% right-edge clipping, incomplete axe contrast on 8 nodes, pre-feature binary downgrade not run, no real-folder installed refresh, performance qualification item 9 not run and no owner acceptance of closure; inventory remains separate from saved references, no matching/aliasing), alias merging/saved-reference linkage open); RM-6 license is recorded on main via #538 (`54df8bda`), P0-C legal review still pending before public binary; RM-5 first-run guided setup implementation pending (scan-console and analysis-jobs enabled by default; plugin-inventory and media-playback remain opt-in); quiet-host evidence is characterization; #259/#306/#324/#366/#399 remain open; budget list owner-flagged incomplete; PP-3 placements remain unsupported in #638; one-tick saved-record treatment is undecided; #324 and #399 remain open. | Phase 3 exit accepted with backlog; new performance phase decided; RM-1 next-milestone choice pending |
| 4 Project Identity & Versions | `in progress` | Minimal logical spine plus version picks/branching: #820 migration 033 adds the `project` table and required `project_file.project_id` (one-to-one backfill plus a default-mapping trigger for new discoveries) as the G1 logical identity key; #823 migration 034 adds `project_version_selection` (independent current-FLP and final-export picks per project) and `release_track_version` (candidate files with at most one selected version per release track), native pick read/update and album-version listing, and branching of an existing unedited file into the source release track only (editable state copied; observed activity and file-specific export decisions stay with the source; no FLP bytes copied), with grouping and manual same-song merge/unmerge still absent/deferred and logical projects kept one-to-one; no Phase 4 issue set; #637 migration 031 persists the last successful FL Studio install choice only (029 adds project-file archive state and 030 adds the Phase 5 note FTS5 index, neither is the logical spine) | None | No Phase 4 issue set; the minimal G1 spine is now merged via #820 migration 033 and version picks/branching via #823 migration 034, but grouping and manual merge/unmerge operations are absent; PR #559/#564/#570/#575/#577 plugin-inventory work is Phase 3 PP-4, not the Phase 4 project-identity spine (migration 027 is device-local plugin inventory storage; Slice 5 native commands/worker and Slice 6 client inventory view add no migration); PR #567 migration 025 is Phase 5 journal history, PR #566 migration 026 is Phase 5 note revision history, and PR #574 migration 028 is Phase 5 note rich formatting, none is the project-identity spine; RM-1 next-milestone choice pending; #637 is a launch preference, not project-file identity, grouping, or version-history implementation; #639 grants the chooser command access without adding identity or history. | No checkpoint exists; owner must choose next milestone |
| 5 Project Management | `working-ahead` | #591 (reversible project Archive in Board/Library, migration 029; no phase acceptance); #592 (preparatory note-search plan, proposed migration 030; no implementation or migration; conditional on final #591 and ledger); #594 (notes FTS implementation; migration 030 FTS5 index and Board/Library Search notes within Active/Archive views; code/tests/docs; all four pulled-in RM-10 notes items now merged; merge alone is not owner acceptance); #585 and #583 improve Board/Library accessibility code/tests but do not close the DS-10 checkpoint evidence gap; #465, #469, #471-#475, #479-#483, #496, #521, #529, #539 (docs-only plan); #563 (docs-only plan update: NQ-1..NQ-13 settled by delegation); #567 (Phase 5 notes slice 1 journal deletion/history; migration 025; code/tests/CI/docs); #566 (Phase 5 notes slice 2 project-note revision history; migration 026; code/tests/CI/docs); #574 (Phase 5 notes slice 3 project-note rich formatting; migration 028; code/tests/CI/docs); #573 (Phase 5 checkpoint gap #4 full-store Board/Library filters; code/tests plus checkpoint-doc annotation; no migration); #576 (partial installed DS-10 evidence, pre-#573 build); #571 (docs-only gate-readiness audit at boundary 456306a6; no status change); #604 makes stage/progress editors direct on Board cards; #612 adds BR-1 backup-now only; #626 records the #594 FTS implementation closeout; #632 restores Board drag-and-drop; #833 (Blueprint Board rework: stage range spanning more than five columns, release-ID Board filtering resolved in SQLite before pagination, accessible stage controls; no migration; no Phase 5 acceptance). | **RM-10 NOT accepted as-is (2026-12-16)**; Phase 5 acceptance held until notes work lands (journal deletion landed via #567, note revision history via #566, rich formatting via #574 and notes FTS via #594 `0c50de39` migration 030; all four pulled-in items merged, acceptance decision pending the owner; no owner acceptance recorded); checkpoint gap #4 filter-model implementation merged via #573 without owner acceptance (release-ID filtering wired via #833 and genre storage/data landed via #825 with genre filter matching since landed via #834 (backend only; no migration) and genre display still unwired; visual/a11y review pending); #626 explicitly says this is not Phase 5 checkpoint acceptance. | Notes improvements pulled into scope: rich formatting, FTS inside notes, revision history, journal entry delete; PR #539 docs-only plan merged (`35ce6c05`) and updated by PR #563 (`be2b6bab`) settling NQ-1 through NQ-13 by delegation (plan only; merge alone is not owner acceptance); PR #567 implements journal deletion/history (migration 025; code/tests/CI/docs; final head Dots concurrency comment addressed; merge alone is not owner acceptance), PR #566 implements note revision history (migration 026; code/tests/CI/docs; Dots draft-preservation and migration-order findings addressed in final heads) and PR #574 implements rich formatting (migration 028; document v2 subset/escape, Board formatting toolbar/safe preview, shared rendering; final head e656647f, checks 15/15 green; no installed WebView2/NVDA capture; code/tests/CI/docs; merge alone is not owner acceptance), with notes FTS (slice 4) since landed via #594 (migration 030), leaving all four pulled-in notes items merged and the owner acceptance decision pending; plus checkpoint gaps #3 a11y, #4 Board filter model, #5 one-click edit, #6 progress clearing UI (desktop #529 fixed, no UI change); PR #573 merges gap #4 full-store Board/Library filters (rating, priority, disposition, query, all/any tags, Board `matchedProjects` and filtered counts before the 100-card lane cap, Library creation-date ranges/sorts, Board session-scoped filter preservation across in-app navigation extending #517's in-memory persistence) without owner acceptance, while the album/release control was later wired by #833 (release-ID filtering resolved in SQLite before pagination) and genre storage/data landed via #825 (migration 036) with genre filter matching since landed via #834 (backend only; no migration), so manual visual/a11y review of the still-unwired genre display is pending; #571 docs-only audit at boundary 456306a6 keeps these readiness blockers open: accessibility seven blockers not closed, filter-model completion classified BLOCKING work by Gui 2026-12-17 17:12 BRT (implementation merged via #573 after the audit boundary without owner acceptance; existing filters have session-scoped in-memory persistence that resets on app close/restart), one-click edit was behind details at the #571 audit; #604 fixes that source/test gap, installed-app DS-10 evidence ordered from Luna `mcp:8630f2a8` (17:17 BRT; reported on main via #576, with gaps remaining); state keyed by `project_file_id`; all four RM-10 note changes, including FTS, are landed; remaining checkpoint gaps and owner review still block acceptance. | Phase 5 checkpoint acceptance held under RM-10 pending the owner's explicit acceptance after implementation completion (PR #539 plan merged; #563 updated/settled NQ-1..NQ-13; #567 journal deletion, #566 note revision history, #574 rich formatting and #594 notes FTS landed (all four pulled-in items merged); owner acceptance decision pending; #571 audit keeps acceptance open; filter-model implementation merged via #573 without owner acceptance, release-ID filtering wired via #833 with genre filter matching landed via #834 (backend only) and genre display/visual-a11y review pending; DS-10 partial installed evidence recorded via #576; remaining coverage and acceptance pending) |
| 6 Project Workspace & Polish | `working-ahead` | #599 (unsupported Google Drive virtual-drive add action removed from Preferences per RM-8: button/help text and dead `ScanRootMode` threading gone, regression test asserts absence; add-folder flow unchanged and already-stored `driveVirtual` roots keep their badge/mode; code/tests only, no migration/native/storage/docs change; no DS-10 finding claimed closed, C28 recount unchanged; stale RM-8 context wording recorded C30); #597 (scan-console enabled in the default desktop build so the scan-root/Library scan commands run in standard builds; `analysis-jobs`/`plugin-inventory`/`media-playback` remain opt-in; code/tests/packaging-smoke only, no migration/client/docs change; no DS-10 finding claimed closed, C28 recount unchanged; stale `ARCHITECTURE.md` hidden-runner wording recorded C29); #596 (scan-root audio playback availability truthful: Preferences disables the audio-permission switch with an associated explanation when media playback is unavailable in the current build, an unknown capability state is retryable without changing the saved grant, and the stored grant and scan-enabled setting stay independent; `mediaPlaybackAvailable` health flag with older hosts read as unknown; code/tests/CI only, no docs/migration/defaults/scan-authority change; manual visual/accessibility verification pending; related open #399); #595 (DS-10 A11Y-01/A11Y-03 source closures and A11Y-16 contrast-coverage extension; code/tests only, no migration/docs; rendered/NVDA evidence still deferred per PR body; related open #399); #591 (Board/Library Archive views and restore controls; owner visual approval is not phase acceptance); #585 (Board disclosure and timeline accessibility code/tests; rendered/installed evidence pending); #583 (Library project action accessibility code/tests; rendered/installed evidence pending); #589 (narrow Library filename responsive grid CSS; mobile/desktop visual verification pending); #590 (A11Y-19 and A11Y-03 pagination-notice slice: terminal-page heading focus on ready/empty/no-match/error states, empty-page number announcement, persistent paginationNotice region and atomic scan regions; code/tests only; no docs/migration/visual change; rendered/installed evidence pending); #587 (Library scan portions of A11Y-03/A11Y-05/A11Y-08: persistent atomic scanNotice/scanAlert transition regions and aria-describedby disabled reasons on scan/retry/cancel controls; code/tests only; no docs/migration; rendered/installed evidence pending); #586 (tests-only DS-10 A11Y-13/A11Y-14/A11Y-16 regression guards: alias-aware stage/control/focus color contrast assertions bound to CSS declarations and reduced-motion CSS plus simulate-matchMedia Library scan tests; no production code/docs/migration; rendered/installed evidence pending); #584 (Export picker A11Y-15 portion: conditional aria-controls plus instance-scoped picker/select/heading IDs; code/tests only; no docs/migration; rendered/installed evidence pending); #581 (preference/scan-root portions of A11Y-01/A11Y-03/A11Y-18: persistent atomic status/alert regions through load transitions, focus restore after saves/toggles, stable add-folder action names; code/tests only; no docs/migration; rendered/installed evidence pending); #582 (Explorer portion of A11Y-03/A11Y-15: stable hidden disclosure targets/scoped IDs, single persistent read/refresh status; code/tests only; no docs/migration; rendered/installed evidence pending); #580 (Board portions of A11Y-01/03/08/09/17: stage-delete warning/focus/describedby and only-stage reason, progress focus restore, settled filter status, persistent status/alert regions; code/tests only; no docs/migration; rendered/installed evidence pending); #579 (A11Y-10/A11Y-07 and Detail header portions of A11Y-01/A11Y-03 code/tests only; no docs/migration; rendered/installed evidence pending); #578 (A11Y-11 startup/fatal error heading focus code/tests only; no docs/migration; rendered/installed evidence pending); #576 (partial installed DS-10 evidence, pre-#573 build); #467, #485, #486, #488-#490, #492, #494, #495, #501, #502, #511, #514, #517, #520, #525, #528, #532, #533, #534, #541; #558 (DS-9 dark-only theme + approved custom icon set code; pending DS-8b/DS-8c visual sign-off and installed captures); #562 (hairline strokes + reduced prism depth code/tests only; Luna visual capture and Dots A11Y-13 Library-shortcut contrast finding pending); #565 (compact tab nav visible/unwrapped + desktop top-tab grid project fix; code/tests only; Luna capture made/Gui-reviewed leading to #569 spec; Dots label/scroll findings: truncation wrap later added by #572 pending rendered confirmation, scroll history remains unresolved in code); #561 (DS-10 a11y re-audit doc/status table; source/test closed 02/06/07/12, partial 01/08/13, others open; rendered/installed evidence partly recorded via #576; remaining coverage pending); #569 (borderless-surface/action-button design specification, docs only, closes #568; implementation started via #572, remaining surface/control inventory, remaining Luna captures and rendered DS-10 coverage pending (#576 records partial evidence)); #572 (borderless dark UI + revised action keys implementation start; code/tests only; Dots comment 7819148660 addressed; partial installed WebView2 screenshots, keyboard and forced-colors evidence in #576; further populated states, text scaling and contrast checks pending); #573 (Board/Library filter controls UI plus native full-store filters; code/tests plus checkpoint-doc annotation; no migration; rendered/installed visual, keyboard, contrast and a11y verification pending); #601 DS-10 re-audit at 7750d332; #611, #614-#615, #617-#621 and #623-#624 individual accessibility/error/focus fixes; #616 PP-4 qualification and #622 playback announcements; #628 compact-shell history scroll restore; #631 Project explanation wrap; #636 six-tab navigation; #637 FL Studio install chooser; #639 grants chooser access; #640 clarifies disabled playback-setting copy while preserving saved-grant revocation; #642 displays saved project details in Smoke builds without enabling new analysis; #833 (Blueprint workspace rework: Studio project map, Board stage-range/columns and plugin/pattern view updates, custom controls with reduced-motion behavior, synthetic-fixture screenshots in `docs/review/blueprint-832/`; no migration; no DS-10 finding claimed closed and no Phase 6 acceptance recorded). | None recorded; no Phase 6 checkpoint document found | No Phase 6 checkpoint/acceptance; Phase 5 acceptance precedence; #561 DS-10 a11y re-audit: source/test CLOSED 02/06/07/12, PARTIAL 01/08/13, OPEN 03/04/05/09/10/11/14/15/16/17/18/19 at that audit boundary; A11Y-11 startup/fatal heading focus fixed in code/tests by #578 (docs still list it OPEN, C17; rendered/installed evidence pending); A11Y-10 named detail landmarks and A11Y-07 dedicated labelInName fixture fixed/added in code/tests and Detail header portions of A11Y-01/A11Y-03 improved by #579 (docs still #561 snapshot, C18; rendered/installed evidence pending; A11Y-01/03 gate blockers remain open/partial); Board portions of A11Y-01/03/08/09/17 improved/fixed by #580 (stage-delete focus/announcement/association, only-stage reason, progress focus restore, settled filter status, persistent status/alert regions; docs still #561 snapshot, C19; rendered/installed evidence pending; none of seven gate blockers recorded closed); Explorer portion of A11Y-03/A11Y-15 improved/fixed by #582 (stable hidden/scoped disclosure targets, single persistent read/refresh status; docs still #561 snapshot, C20; rendered/installed evidence pending; other surfaces remain; none of seven gate blockers recorded closed); preference/scan-root portions of A11Y-01/A11Y-03/A11Y-18 improved/fixed by #581 (persistent atomic status/alert regions through load transitions, focus restore after saves/toggles, stable add-folder action names; docs still #561 snapshot, C21; rendered/installed evidence pending; other areas remain; none of seven gate blockers recorded closed); Export picker A11Y-15 portion improved/fixed by #584 (conditional aria-controls, instance-scoped picker/select/heading IDs, tests for closed/open/reopened/two instances/keyboard/lazy reads; docs still #561 snapshot, C22; rendered/installed evidence pending; other surfaces remain; none of seven gate blockers recorded closed); tests-only regression guards for A11Y-13/A11Y-14/A11Y-16 added by #586 (token contrast assertions bound to CSS and reduced-motion CSS/scan status tests; docs still #561 snapshot, C23; rendered/installed evidence pending; no finding claimed closed); Library scan portions of A11Y-03/A11Y-05/A11Y-08 improved/fixed by #587 (persistent atomic scanNotice/scanAlert transition regions and aria-describedby disabled reasons on scan/retry/cancel controls; docs still #561 snapshot, C24; rendered/installed evidence pending; other A11Y-03/A11Y-08 areas remain; none of seven gate blockers recorded closed); A11Y-19 and A11Y-03 pagination-notice slice improved/fixed by #590 (terminal-page heading focus, empty-page number announcement, persistent paginationNotice region; docs still #561 snapshot, C25; rendered/installed evidence pending; wider A11Y-03 surfaces remain; none of seven gate blockers recorded closed); all seven gate blockers remain not closed; partial rendered/installed evidence recorded via #576; coverage and acceptance remain incomplete (#571 audit at boundary 456306a6 confirms no post-re-audit merge closes them and records Gui's 17:17 BRT order for Luna `mcp:8630f2a8` to collect DS-10 installed-app evidence; reported on main via #576, with gaps remaining); Dots regression gaps for A11Y-07/12 recorded C13; Board/Library filter UI added by #573 (expanded model classified blocking work for Phase 5/Releases preparation; implementation merged without owner acceptance; no screenshots or rendered/installed visual, keyboard, contrast or a11y verification yet; album/genre controls disabled until data exists); device-local plugin inventory UI added by #577 (component/axe tests only; installed-device desktop/narrow/200% text and visual/keyboard/contrast/forced-colors/reduced-motion evidence deferred to slice 7; no DS-10 or Phase 6 acceptance); one-click edit still behind `<details>` (#571 confirmed); project artwork design only; #558 visual gates pending (Gui sign-off for DS-8b app icon and revised DS-8c wordmark, installed WebView2 and ICO/Explorer/taskbar/window checks); six-tab route redesign and font bundling absent; #562 pending native/populated visual verification and Luna capture; Dots audit flagged Library shortcut border contrast (1.93:1 wall vs surface vs A11Y-13 3:1; Section 8 C10; superseded in source by #572 borderless filled keys but token guard/rendered contrast remains pending); #565 Luna capture now exists as #569 Before evidence (Gui reviewed the prints 2026-12-17 13:01 BRT); #572 begins the borderless UI/action-key implementation and replaces those hairline edges with borderless filled keys in source, and partial installed WebView2 desktop/narrow, keyboard and forced-colors evidence exists via #576, while long Library names, broader populated states, text scaling, manual contrast and visual sign-off remain pending; C12 truncation wrap added in source by `navigation-treatment.css` pending rendered confirmation, while `.app-shell` scroll position remains missing from `shellSession.ts` navigation history; #569 records a separate narrow-Library scroll/wrapping check that removing lines cannot satisfy; Section 8 C10/C12/C16; at `686ea7e0` the DS-10 source/test recount is CLOSED 02/04/05/06/07/08/09/10/11/12/14/15/17/18/19 (15/19), PARTIAL 01/03/13/16, OPEN none (C26; the owner's 16/3 count requires scoping A11Y-01 to its enumerated surfaces, owner to settle); gate blockers 01/03/16 remain partial and 08/09/15/17 are source-closed, and rendered/installed evidence on the current head remains pending for every finding so the release bar stays open; at `7b2ed0d8` (#595 merged, Gui go 17:04 BRT) the recount is CLOSED 17/19 (01/03 source-closed by #595; A11Y-01 swing resolved in code), PARTIAL 13/16, OPEN none (C28), leaving A11Y-16 the only remaining gate blocker and only for rendered evidence, with NVDA deferral unchanged); at `7750d332` (#596 merged 2026-12-18 19:57 BRT) the audio-permission switch reports unavailable playback truthfully with an associated reason and a grant-preserving retry (no DS-10 finding claimed closed, C28 recount unchanged, rendered/NVDA deferrals stand); at `6aebb3a3` (#597 merged 2026-12-18 21:19 BRT) scan-console is in the default desktop build (`default = ["scan-console"]`), with `analysis-jobs`/`plugin-inventory`/`media-playback` still opt-in; no DS-10 finding claimed closed so C28 stands and no Phase 6 acceptance is recorded; `ARCHITECTURE.md` hidden-runner wording is stale (C29); at `887b2c65` (#599 merged 2026-12-18 22:04 BRT) the unsupported Drive add action is removed per RM-8 with no DS-10 finding claimed closed (C28 stands) and no Phase 6 acceptance recorded; `owner-open-questions` RM-8 context still says the UI exposes the action (C30); #628/#631/#636 supersede the two C12 source findings about compact-shell scroll and Project explanation truncation; no current-head aggregate DS-10 re-audit or complete installed evidence was found. At `30e30f27` (#833 merged 2026-12-28) the Blueprint rework claims no DS-10 finding closure, so the C28 recount stands and no Phase 6 acceptance is recorded; rendered/installed DS-10 evidence on the current head remains pending. | No checkpoint document; RM-1 gate sequence pending |
| New performance phase -> 7 Performance (inserted after Phase 6 / before former Phase 7) | `not started` | Decision recorded 2026-12-16; `ROADMAP.md` renumbered by PR #545 (`6c877538`) | Creation + placement decided 2026-12-16; scope/budget details are proposals | Scope, entry gate, and additional budget targets pending | New phase checkpoint; current label Phase 7 Performance |
| 7 Audio Exports -> 8 | `working-ahead` | Threat model #498 (accepted entry gate); #510, #515, #522, #523, #526, #527, #530, #531; migrations 020-024; #543 (AU-5 ADR-009 doc); #549 (AU-3 audio streaming measurement record); #609 makes saved media-read grants revocable in every build; #622 removes duplicate export-playback announcements; #640 clarifies the disabled audio-playback setting while preserving saved-grant revocation. | Entry gate accepted 2026-12-15 (#498); no exit acceptance recorded; AU-5 ADR-009 merged #543 (`2bd67e61`, 2026-12-16 17:34 BRT; docs-only, implementation/evidence pending); AU-3 measurement record merged #549 (`5b8a1413`, 2026-12-16 17:06 BRT; measurement only; Gui reaffirmed the current AU-3/A5 limits on 2026-12-26 11:36 BRT via #818 with no numeric changes) | No Phase 7 exit checkpoint; A8 installed custom-control end-to-end evidence deferred to exit; A5 numeric limits reaffirmed unchanged on 2026-12-26 (#818) after the synthetic master measurements recorded via #549; whether a future session expiry should be idle-based or remains absolute is still open; issue #503 still OPEN; AU-1..AU-8 decided 2026-12-16 | Phase 7 exit checkpoint (missing) - candidate next checkpoint; RM-1 pending |
| 8 Releases -> 9 | `working-ahead` | #591 (project Archive state; future album archive remains distinct; no release gate acceptance); #585 and #583 improve Board/Library accessibility code/tests but do not establish closure of the DS-10 prerequisite; #576 (partial installed DS-10 evidence, pre-#573 build); decisions #499, #512, #513, #518, #524 (docs only); #571 (docs-only gate-readiness audit of Phase 5 checkpoint items and Releases preparation/Phase 9 at boundary 456306a6; no status change); #573 (full-store Board/Library filter contract with rating/priority/disposition/query/all-any tags and Library creation-date ranges/sorts; album/genre dimensions accepted but controls disabled/unmatchable until storage/data exists); #817 (docs-only Phase 9 follow-up plan mapping missing data, owner questions and acceptance checks; no implementation or checkpoint approval); #820 (backend-only release/albums foundation, migration 033: `release` and `release_track` tables with ordered many-to-many membership, native release commands, derived completion reads and native album-ID filtering; genre, covers and the disabled client album selector remain outside the slice); #821 records all eight 2026-12-27 owner answers in the follow-up plan (decisions only, no implementation); #822 adds backend tests and the step-1 foundation audit note (no production/schema/migration/client/design change); #823 (backend-only step-2 version preservation, migration 034: `project_version_selection` current-FLP/final-export picks per project, `release_track_version` candidates with at most one selected version per release track, native pick read/update and album-version listing, and branching of an existing unedited file into the source release track only with editable state copied and no FLP bytes copied; readiness follows an explicit project-current pick when selected, otherwise the earlier any-file behavior; manual merge/unmerge and grouping deferred, projects kept one-to-one, no client/UI change); #824 (backend-only step-3 follow-up, migration 035: active/archive `ReleaseListScope` list scopes with scoped totals, one-slot undo-removal restoring the prior track ID/rank/stamps/album-version picks, per-release `requires_audio` default-off with confirmed/suggested candidate reads where a suggested file satisfies an enabled requirement, native toggle/undo/candidate-list commands and a scope parameter on the list commands; no client/UI change); #636 adds only a Releases navigation route with an unavailable state, unchanged until client wiring; superseded for the client surfaces by #833 below, with genre storage/data recorded from #825 below. #825 (backend-only step-4 genre follow-up, migration 036: FLP event 206 saved Genre carried as a bounded parser/saved-analysis field with present/confirmed-empty/unknown/unsupported states, per-project manual Genre choices in `project_manual_genre` separate from Tags with native get/set commands, and effective-Genre resolution preferring the current file's saved Genre per owner answer Q8/D13; Board/Library genre display and filter matching still unwired, the shared Board predicate still forces no match for non-empty `genres`, which is step 5; FL21 promoted-profile builds report genre unsupported until requalified; no client/UI change); #834 (backend-only step-5 follow-up, no migration: full-store Album/Genre/Tags filtering resolved in the shared Board/Library predicate with effective-Genre matching (saved Genre when present, otherwise manual), all/any within each category and AND across categories, exact filtered totals beyond the Board lane cap, Board and root-scoped Library agreement; genre display and client controls remain unwired, no client/UI change); #833 (Blueprint workspace client, no migration: Studio project map with stage colors and active-album links, Board rework with movable stage range across more than five columns and release-ID filtering resolved in SQLite before pagination, Releases/Albums views with ordered tracks, version choices, archived releases, liner-notes editing over existing release fields and local artwork, audio status/readiness display from the existing release service, and plugin/pattern/progress view rework; exactly ten release commands allowlisted for the main window; covers are WebView-profile-local and outside backup/restore, and no controls are added for the per-release audio rule or undo-removed-membership; closing reference #832 only; synthetic-fixture screenshots in `docs/review/blueprint-832/`). | P8-D1-D17 decisions recorded 2026-12-15; phase/gate not accepted; #571 audit keeps six Phase 5 checkpoint/Releases-preparation blockers open/partial at boundary 456306a6; #573 later merges the Phase 5 gap #4 filter-model implementation without owner acceptance; #820 implements the P8-D1/P8-D6/P8-D9-P8-D11/P8-D14/P8-D15 backend slice (migration 033) without any phase or gate acceptance; #821 records owner answers without phase/gate acceptance; #822 adds test and audit coverage without acceptance; #823 implements the step-2 backend version-preservation slice (migration 034) without any phase or gate acceptance; #824 implements the step-3 backend slice (migration 035: scopes, undo-removal, per-release audio reads) without any phase or gate acceptance; #825 implements the step-4 backend slice (migration 036: parser Genre evidence, manual choices, effective resolution) without any phase or gate acceptance; #833 lands client surfaces without any phase or gate acceptance and records no owner acceptance; genre display, the bounded release-notes write command, owned-cover backup and other blockers remain open | Gate blockers B1-B8 for the Phase 9 checkpoint; the G1 minimal logical spine is now supplied by #820 migration 033 and version picks/branching by #823 migration 034 and step-3 scopes/undo/audio reads by #824 migration 035 (grouping and manual merge/unmerge operations still absent); Phase 7 checkpoint question; expanded Board/Library filter model classified BLOCKING work by Gui 2026-12-17 17:12 BRT (implementation merged via #573 without owner acceptance; native album-ID filtering now accepts release IDs via #820; the client selector was later wired by #833 (release-ID filtering resolved in SQLite before pagination) and genre storage/data landed via #825 (migration 036), and genre filter matching landed via #834 (backend only; no migration)); installed-app DS-10 evidence collection ordered via Luna `mcp:8630f2a8` (17:17 BRT; reported on main via #576, with gaps remaining); #571 clarifies these are not blockers of the current Phase 8 Audio Exports gate; P8-D7/D8 owner answers recorded 2026-12-27 (P8-D7 is per release and initially off; for the D7/D8 missing-confirmed audio case, a suggested file may satisfy the enabled requirement); audio associations and required-audio reads landed via #824 (migration 035, backend only); #833 adds read-only audio status/readiness display but no per-release audio-rule or undo controls, and its covers sit outside backup/restore (step 7 owned-cover storage remains pending) | Phase 9 checkpoint not defined and not accepted; backend foundation merged ahead of it (#820), audited by #822, with step-2 version preservation merged via #823 (migration 034; picks and branching only) and step-3 backend merged via #824 (migration 035; scopes, undo and audio reads only). #821 records the owner answers, including the 20,000 UTF-16-unit notes bound; step-4 genre backend merged via #825 (migration 036) and Blueprint client surfaces merged via #833 (no migration; covers WebView-profile-local); scope/undo/audio-rule client controls, genre display (step 5 backend filter matching landed via #834), the bounded release-notes write command (step 6), owned covers with backup (step 7), grouping/manual merge-unmerge, and the remaining follow-ups (#817 steps 5-8 plus the deferred remainder of step 2) remain pending; no Phase 9 checkpoint acceptance is recorded |
| 9 Analytics -> 10 | `not started` | None; no issues/PRs/design | None | Roadmap outline only; entry gate "Reliable source data" not met; earlier gates unresolved | No checkpoint; RM-1 next-milestone pending |
| 10 Work-Time Tracking -> 11 | `not started` | None; no issues/PRs/design | None | Needs Windows FL process/window signal spike; entry gate "Signals validated on Windows" not met | No checkpoint |
| 11 Google Drive Sync -> 12 | `not started` | None for Drive sync; no phase issues/design; RM-8 and SP-1..SP-5 decisions recorded 2026-12-16 (docs only); #599 (Phase 6 Preferences code/tests, merged `887b2c65`) removed the unsupported experimental add action per RM-8 but is not Drive-sync implementation (stored `driveVirtual` mode/badge retained) | None | RM-8: Drive support is a later-phase exploration item pending placement (no phase number assigned yet); experimental "Add Google Drive virtual drive" action in Preferences is NOT a current supported feature and was removed by #599 (`887b2c65`); entry gate protocol/security/encryption ADR not met; all Drive-sync implementation absent; SP-1..SP-5 decided 2026-12-16 and annotated in `owner-open-questions` by PR #545 (`6c877538`); RM-8 context there still says the UI exposes the action (C30) | No checkpoint; item placement `[OWNER DECISION PENDING]` |
| 12 PWA -> 13 | `not started` | None; no issues/PRs/design | None | Entry gate "Sync stable; real-device PoC passed" not met | No checkpoint |
| 13 Advanced -> 14 | `not started` | None; no accepted feature epics/ADRs | None | Entry gate "Usage evidence" not met; safe rename needs research/threat review; Phase 3 deferred fields are explicitly not moved here | No checkpoint |

<!-- markdownlint-enable MD060 -->

## 3. Maintenance rule and verification boundary

- **Last verified:** 2026-12-27 against `origin/main`
  `692edb5d851a7e51b24aa2d9764fffc528a041a7` (PR #820 backend release and
  album foundation, migration 033; PR #817 Phase 9 follow-up plan and
  PR #818 backend owner-decision docs also checked, each 15/15 checks).
  Phase 9 Releases `blocked` -> `working-ahead` and Phase 4 Project
  Identity & Versions `not started` -> `in progress` on the migration
  033 evidence; no other phase label changed. Earlier baseline
  `887b2c65dd939e5e65b59872a04036a89ec447e4` (PR #599 removes the
  unsupported Google Drive virtual-drive add action from Preferences per
  RM-8; add-folder flow and stored `driveVirtual` roots/badge unchanged;
  no DS-10 finding claimed closed so the C28 recount stands; RM-8 context
  wording in `owner-open-questions` stale, C30; no phase label changed).
  Earlier baseline
  `6aebb3a3b28875a0ec825aec88136d1620e02d0c` (PR #597 scan-console enabled
  in the default desktop build; `analysis-jobs`/`plugin-inventory`/
  `media-playback` remain opt-in; no DS-10 finding claimed closed so the
  C28 recount stands; `ARCHITECTURE.md` hidden-runner wording stale, C29;
  no phase label changed). Earlier baseline
  `7750d33219c99b912e9429e963b25ce1b4619355` (PR #596 scan-root audio
  playback availability; no DS-10 finding claimed closed so the C28
  recount stands; no phase label changed). Earlier baseline
  `7b2ed0d870d1cf9d7c6cbd25c27361340513bbc9` (PR #595 DS-10 partial fixes;
  recount 17/19 source-closed, PARTIAL 13/16, C28; rendered/NVDA evidence
  deferral unchanged; no phase label changed). Earlier baseline
  `0c50de39a922b1690086463d2275e015f4d9fbc5` (PR #594 notes FTS, migration
  030; all four pulled-in RM-10 notes items now merged; no owner acceptance
  recorded). Earlier baseline `686ea7e07c79199efe1902a96b38ca1641ddcdc6`
  (#591): PR #591 adds reversible
  project Archive and migration 029, with 15/15 final-head checks passing;
  the owner approved visuals and merge, not phase acceptance. No phase label
  changed. Earlier baseline:
  `d65ef2e8024a7cc6faeedf2b397ee3e3374df5b7`. PR #592 adds the Phase 5
  note-search plan only, conditional on the final merged #591 and ledger;
  it delivers no implementation or migration, and Phase 5 acceptance remains
  held. No phase label changed. Earlier baseline:
  `0615ea5be8b25d1e6030380ae751035e858a3a90`. PR #593 distinguishes
  scan-root switch errors with client tests, 15/15 final-head checks passing;
  it closes no issue and does not establish phase acceptance or DS-10 closure.
  No phase label changed. Earlier baseline:
  `d18c6b04c2dd11f6f9476eed9c83d74bfab61225`. Since #590, #585 and #583
  improved Board/Library accessibility in code and tests, and #589 corrected
  narrow Library filename layout in CSS. Each final head has 15/15 checks
  passing, no closing issue references and outstanding rendered/installed or
  visual verification as applicable. No DS-10 closure or phase acceptance is
  recorded; Phase 6 and Phase 5 remain `working-ahead`, Releases (Phase 9)
  remains `blocked`, and no phase label changes. Earlier baseline:
  `758d6b2f605a230d9005d76a570727868f9fd6ed` (PR #590 merged, Phase 6 DS-10
  accessibility implementation for A11Y-19 and the pagination-notice portion
  of A11Y-03 with application code/tests only and no docs/migration/storage/
  privacy/security/visual change: consumes `pendingPageFocus` on any terminal
  `pageState.kind !== "loading"` commit and attaches `listHeadingReference` to
  empty, no-match and error headings as well as populated results while
  respecting later user interaction; includes the page number in empty-page
  announcements; keeps the `paginationNotice` polite `role="status"`
  `aria-atomic="true"` region mounted before snapshot restarts; marks
  `pageAnnouncement`, `scanNotice` and `scanAlert` with `aria-atomic="true"`
  and separate classes; tests cover keyboard paging, empty and failed pages,
  later refresh without focus theft, and persistent snapshot notice; final head
  `f2a458fd`, checks 15/15 green; closes no issue; rendered keyboard,
  forced-colors and NVDA/installed-app evidence outstanding and wider A11Y-03
  surfaces remain; #561 audit/guide still show A11Y-19 OPEN and A11Y-03 OPEN,
  C25; status-neutral: none of the seven DS-10 gate blockers is recorded
  closed, Phase 6 remains `working-ahead`, no owner acceptance and no phase
  label change). Earlier baselines:
  `1839a9295727c9ad045df1ba0110e2b0a4ae1b6e` (PR #588 merged, Phase 3 PP-4
  Plugin Explorer Slice 7 docs-only closure in `ARCHITECTURE.md` and
  `docs/review/plugin-explorer-mvp/README.md` with no product code, migration,
  ADR status or ROADMAP gate change: documents the `fruitboard-plugin-inventory`
  crate, default-disabled `plugin-inventory` commands, migration 027
  complete-refresh atomicity, path-free renderer projections and saved-
  reference separation, and records synthetic installed-device qualification
  from unchanged Slice 6 baseline `8634b140`; final head `31f857bf`, checks
  15/15 green; closes no issue; open limits: missing
  `synthetic-ui-accessibility-tree.txt` capture leaves installed path-freeness
  PARTIAL, 200% scale has right-edge clipping PARTIAL, installed axe 0
  violations/1 incomplete `color-contrast` across 8 nodes PARTIAL, pre-feature
  binary downgrade NOT RUN, performance qualification item 9 NOT RUN,
  `Refresh inventory` not run on real folders, alias merging/saved-reference
  identity undecided, no ROADMAP gate complete; status-neutral: Phase 3 remains
  `accepted` with backlog, Phase 4 remains `not started`, no owner acceptance
  and no phase label change),
  `a35cfb4f378c59c16d8219c4c3e0697f08611ba6` (PR #587 merged, Phase 6 DS-10
  accessibility implementation for Library scan feedback and disabled
  scan-control reasons with application code/tests only and no docs/migration/
  storage/privacy/security change: keeps separate atomic polite (`scanNotice`)
  and urgent (`scanAlert`) scan transition regions mounted without announcing
  counter updates, clears on root change, announces stopped runtime/status
  errors once, and links disabled scan/retry/cancel controls in the selected-
  root scan bar and scan status card to visible `disabledReason` text via
  `aria-describedby` (`useId`); tests cover transitions, repeated actions,
  root switching, counters, stopped workers, errors and disabled reasons; final
  head `0a026056`, checks 15/15 green; closes no issue, related to #399 still
  open; rendered axe, keyboard/focus traces, installed WebView2/NVDA,
  forced-colors and reduced-motion evidence outstanding and other A11Y-03/
  A11Y-08 surfaces remain; #561 audit/guide still show A11Y-03 OPEN, A11Y-05
  OPEN and A11Y-08 PARTIAL, C24; status-neutral: none of the seven DS-10 gate
  blockers is recorded closed, Phase 6 remains `working-ahead`, no owner
  acceptance and no phase label change),
  `4be19fe8e852589a3bb19313eddc2f0cb912d654` (PR #586 merged, Phase 6 DS-10
  tests-only regression coverage for A11Y-13/A11Y-14/A11Y-16 with no
  production/CSS/docs/migration/security/privacy change: adds alias-aware
  color-token resolution and contrast assertions for stage colors on dark
  planes and primary/secondary key fills, search and focus colors bound to
  current desktop CSS declarations; adds reduced-motion CSS assertions and
  Library scan queued/running/cancel tests with simulated `matchMedia`
  preference changes; final head `6160c63c`, checks 15/15 green; closes no
  issue, related to #399 still open; token/jsdom tests are not rendered
  contrast or motion evidence and no finding is claimed closed; rendered/
  installed and other DS-10 evidence remains outstanding; #561 audit/guide
  still show A11Y-13 PARTIAL, A11Y-14 OPEN and A11Y-16 OPEN, C23;
  status-neutral: none of the seven DS-10 gate blockers is recorded closed,
  Phase 6 remains `working-ahead`, no owner acceptance and no phase label
  change). Earlier baselines:
  `0b42c5d51ec4b8b84cdfcb3aedddf78b820a3db2` (PR #584 merged, Phase 6 DS-10
  accessibility implementation for the partial A11Y-15 Export picker slice
  with application code/tests only and no docs/migration/security/privacy
  change: omits `aria-controls` on the manual export picker trigger while the
  picker is absent; uses stable instance-specific IDs via `useId` for picker,
  candidate select and manual section heading; tests cover closed, open and
  reopened states, two simultaneous instances, keyboard focus, lazy candidate
  reads and preserved selection/association behavior; final head `fc97a201`,
  checks 15/15 green; closes no issue, related to #399 still open; rendered/
  installed accessibility evidence outstanding; #561 audit/guide still show
  A11Y-15 OPEN, C22; status-neutral: none of the seven DS-10 gate blockers is
  recorded closed, Phase 6 remains `working-ahead`, no owner acceptance and no
  phase label change),
  `dcecda22fdebda461a4f10aaeba875425107c9a8` (PR #581 merged, Phase 6 DS-10
  accessibility implementation for preference and scan-root actions (DS-10
  slice 2 per PR body; A11Y-01, A11Y-03, A11Y-18) with application code/tests
  only and no docs/migration/privacy/security change: separate atomic polite
  status and urgent alert regions stay mounted for preference and scan-root
  actions including working and success messages and across load transitions;
  focus is restored after preference saves and root toggles unless later
  interaction cancels the request; both add-folder action names stay stable
  while the working action is announced in persistent status; focused
  regression tests cover delayed and failed toggles, later-focus preservation
  and stable action names; final head `170e1431`, checks 15/15 green; closes no
  issue, related to #399 still open; rendered/installed verification
  outstanding and NVDA deferred by the owner per PR body; #561 audit/guide
  still show A11Y-01 PARTIAL, A11Y-03 OPEN and A11Y-18 OPEN, C21;
  status-neutral: none of the seven DS-10 gate blockers is recorded closed,
  Phase 6 remains `working-ahead`, no owner acceptance and no phase label
  change),
  `b9c38076a8348832669ad29b3dc69b4bc25ad7fd` (PR #582 merged, Phase 6 DS-10
  accessibility implementation for the Plugin Explorer portion of A11Y-03/
  A11Y-15, DS-10 slice 7, with application code/tests only and no docs/
  migration/privacy/security change: hidden Explorer body and plugin-match
  containers stay mounted while contents mount only when open; disclosure and
  nested detail IDs are scoped per React instance/group via `useId`; the legacy
  `plugin-explorer-title` navigation focus hook is preserved and transferred
  when its owner unmounts while labels stay unique; one persistent polite
  status region announces loading, updated, limited, unavailable and
  read-failure outcomes without repeating an error in another live region;
  tests cover simultaneous instances and aliases, stable unique targets,
  collapse/reopen without eager detail reads, refresh transitions and
  focus-hook transfer, preserving #577 installed inventory; final head
  `06fd787a`, checks 15/15 green; closes no issue, related to #399 still open;
  rendered/installed verification outstanding and NVDA deferred by the owner
  per PR body; #561 audit/guide still show A11Y-03/A11Y-15 OPEN, C20;
  status-neutral: none of the seven DS-10 gate blockers is recorded closed,
  Phase 6 remains `working-ahead`, no owner acceptance and no phase label
  change),
  `c738a0199405393aebefafd111aea9f4c5011ffa` (PR #580 merged, Phase 6 DS-10
  accessibility implementation for Board feedback/focus with application
  code/tests only and no docs/migration/storage/security/privacy change:
  stage-deletion warning gets id, status live region, `aria-describedby` on
  replacement select/confirm and only-stage disabled delete reason; progress
  saves restore focus; persistent polite filter-results status announces
  settled results including repeated identical counts, no matches, listed
  scope and clearing; polite status/urgent alert regions stay mounted for
  settings/note/journal/checklist feedback; single current checklist action
  error; final head `2d8bc34d`, checks 15/15 green; closes no issue, related to
  #399 still open; rendered/installed verification pending and NVDA deferred by
  the owner per PR body; #561 audit/guide still show the earlier
  A11Y-01/03/08/09/17 snapshot, C19; status-neutral: none of the seven DS-10
  gate blockers is recorded closed, Phase 6 remains `working-ahead`, no owner
  acceptance and no phase label change),
  `de96d48ebcd4d871fe9754aac763a39462ba063c` (PR #579 merged, Phase 6 DS-10
  accessibility implementation with application code/tests only and no
  docs/migration/storage/privacy/FLP fixture change: removes repeated named
  section landmarks from expanded Project Detail subsections while retaining
  visible headings and adding contextual note-record headings; adds a
  dedicated SavedNoteSequence labelInName regression for first, short-final
  and collapse note batches; improves Detail header portions of A11Y-01/
  A11Y-03 with focusable `aria-disabled` pending actions, duplicate activation
  suppression, persistent status/alert regions, project-wide pending stage
  state across location changes, late open-result discard and terminal-advance
  focus handling; final head `3bddae63`, checks 15/15 green; closes no issue,
  related to #399 still open; rendered/installed verification outstanding and
  NVDA deferred by the owner per PR body; #561 audit/guide still show the
  earlier A11Y-10/A11Y-07/A11Y-01/A11Y-03 snapshot, C18; status-neutral: all
  seven DS-10 gate blockers remain open/partial, Phase 6 remains
  `working-ahead`, no owner acceptance and no phase label change),
  `8634b1409bc5deea871b158a5e6dd85eac1e89de` (PR #577 merged, Phase 3 PP-4
  Slice 6 device-local inventory view with client application code/tests/
  styles only and no migration/docs: existing Plugins view adds explicitly
  refreshed inventory alongside saved references with source disclosure,
  refresh/cancel, fixed filters, bounded artifact/class paging, native-picker
  folder management, inline clear confirmation and inert untrusted display
  text; inventory independent of saved references/no matching or aliasing;
  component/accessibility tests added; installed-device rendered
  desktop/narrow/200% text evidence, visual/keyboard/contrast/forced-colors/
  reduced-motion/performance qualification and docs/ADR updates deferred to
  slice 7; merged PR body still retains draft/pending-check wording while live
  checks are 15/15 green; final head `03b4e39d`, closes no issue, related to
  #399 still open; status-neutral: Phase 3 remains `accepted` with backlog,
  PP-4 slices 1-6 merged and slice 7 pending, Phase 4 remains `not started`,
  no owner acceptance and no phase label change),
  `7d3e06238e76a32a810cc46719e3cb1f0d4f64a4` (PR #578 merged, Phase 6 A11Y-11
  startup/fatal error heading focus fix with application code/tests only and
  no docs/migration: `SafeApplicationError` and `StartupRouter` error h1 refs
  receive focus on entry and repeated startup error entry without focus theft
  on unrelated rerenders; tests cover focus, safe alert text, Tab order retry
  then Home, fatal action and no diagnostic leak; final head `f6a00032`,
  checks 15/15 green; closes no issue, part of #399 still open; rendered
  keyboard/axe and installed error-state evidence pending; #561 audit/guide
  still show A11Y-11 OPEN, C17; status-neutral: all seven DS-10 gate blockers
  remain open/partial, Phase 6 remains `working-ahead` with no acceptance,
  no owner acceptance and no phase label change),
  `f9bac01826c3db71d03ba9018dffd43ef040fc04` (PR #576 merged, docs-only DS-10
  installed-app/GUI evidence report adding
  `docs/review/ds10-installed-evidence-20261217.md` with rendered axe,
  keyboard/focus, forced-colors, reduced-motion and 16 screenshots for
  Library/Board/Project Detail at 1280x800 and 400x844 from build `2076cef3`
  before #573; raw evidence on the separate linked evidence branch; axe zero
  violations in sampled states but incomplete contrast nodes remain; NVDA not
  installed and manual contrast, other routes/states, widths and text scaling
  outstanding; fixes no findings, changes no #561 source/test classification
  and closes no DS-10 gate; status-neutral: Phase 5/Phase 6 remain
  `working-ahead`, Releases `blocked`, no owner acceptance and no phase label
  change),
  `db9aece1cf3f4b721f69e6ab49517a8bb5ff05b7` (PR #573 merged, Phase 5
  checkpoint gap #4 full-store Board/Library filter implementation with
  application code/tests plus a 3-line checkpoint-doc annotation and no
  migration: native-store filtering before lane/page limits adds rating,
  priority, disposition, query expressions with quoted phrases and
  name/path/tag/stage/presence/rating/priority/disposition/favorite fields,
  selectable all/any tag matching, full-store `matchedProjects` count and
  filtered per-stage counts before the 100-card lane cap, Board filter
  preservation across in-app navigation via `BoardSessionState.filters`,
  Library filters before paging plus saved local FL Studio project
  creation-date ranges and creation-date sorts alongside
  name/modification/folder/size sorts; album/release and genre contract
  dimensions are accepted but controls stay disabled and selected values
  cannot match until Phase 8 storage/data exists (no parallel model invented);
  Library creation date uses the extracted saved local project date only,
  projects without one do not match a date range and unknown dates sort first
  in oldest-first order; Library stage filtering takes a stage ID while query
  expressions support `stage:name`; Dots comment 7820148721 findings were fixed
  in `cf134863` (shared Unicode-aware `fb_search_path`/`fb_file_name`
  matching; Clear filters still available when an invalid query follows zero
  results) and final head `5d0776fe` includes registered `fb_lower` `stage:`
  matching, Board/Library copy and lowercase label fixes, a Library filter UI
  test and Rust Unicode escapes keeping added non-ASCII lines at 0; no visual
  screenshots were captured and manual visual/accessibility review remains
  pending; checks 15/15 green; closes no issue; the +3-line checkpoint
  annotation records Gui's 2026-12-17 17:12 BRT decision that remaining
  filter-model work blocks the checkpoint and is not deferred to Phase 9;
  status-neutral: gap #4 implementation merged without owner acceptance,
  Phase 5 remains `working-ahead` with acceptance held under RM-10 pending FTS
  inside notes (slice 4), album/genre storage/data absent keeps Phase 8
  Releases `blocked`, no phase label changed),
  `2076cef3e72d6f510fc553b6856ce2e11e3c6680` (PR #575 merged, Phase 3 PP-4
  Slice 5 native commands and worker with code/tests/CI/workflow and no
  migration/docs/UI: six typed Tauri commands default-registered with fixed
  `unavailable`/`plugin_inventory_disabled` envelopes without linking the
  adapter; explicit `plugin-inventory` Cargo feature (default remains `[]`)
  enables the host/worker and optional dependency; strict request decoding,
  one bounded worker with cooperative cancellation, 60-second deadline,
  stale-generation fencing/state-lock publication, SQLite released during
  filesystem I/O, native-only paths and Rust folder picker on a blocking
  thread; opaque path-free projections; six scoped permissions/exact
  capability entries with no broad renderer capabilities, `SafeDiagnostic`
  redaction and fixed diagnostic codes; feature-enabled plugin-inventory
  tests/Clippy in the existing `windows-foundation` job without changing job
  or required-check policy; #570 review follow-ups addressed (M1 class-page
  512 KiB item budget within 1 MiB ceiling, M2 user-folder canonicalization at
  storage, M3 deduplicated-root nested/identity contract); L4-L7/N8/N9 remain
  follow-ups; no new migration (latest stays 028), no sync/alias/saved-ref
  linkage, no Slice 6 UI at that baseline (Slice 6 later merged in #577);
  final head `79fab437`, checks 15/15 green; closes no
  issue; status-neutral: Phase 3 remains `accepted` with backlog, PP-4 slices
  1-5 merged and slices 6-7 were pending at that baseline (Slice 6 later
  merged in #577 leaving slice 7: synthetic installed-device qualification and
  MVP closure), Phase 4 remains `not
  started`, no owner acceptance and no phase label change),
  `fa9966443ed521110585ec862601a62235c5f11e` (PR #574 merged, Phase 5 notes
  slice 3 rich formatting with code, storage migration 028, desktop bound
  updates, client UI, tests, CI and docs: `project_note` and
  `project_note_revision` allow document_version 1/2 with v2 title 200/body
  40,000/plain_text 40,202 bounds; populated v1 notes escaped literally to v2
  with visible text/plain_text/updated_at preserved and one v2 upgrade
  revision while v1 snapshots remain untouched; cleared/never-saved notes get
  no upgrade revision; restoring v1 snapshots converts literally and unchanged
  restores no-op; native version-aware v2 subset/plain_text derivation plus
  client mirror and safe React preview; Board formatting toolbar, Ctrl/Cmd+B/I
  shortcuts, focus/selection restore, persistent polite status and preview
  toggle; no new desktop command/permission; migration 028 follows landed 027
  in ledger after rebase; no FTS/search, sync or Phase 4 rekey; no installed
  WebView2/NVDA rendered capture; final head `e656647f`, checks 15/15 green;
  closes no issue; README retains stale pre-merge "awaiting owner review and
  merge" wording C15; status-neutral: rich formatting is the third of four
  RM-10 notes items, only FTS inside notes (slice 4) remains pending, Phase 5
  remains `working-ahead` with acceptance held under RM-10 and no owner
  acceptance),
  `d5e0c9c99f5957b0d009556acbc5eba83fd818f2` (PR #572 merged, Phase 6
  borderless dark UI and revised action-key implementation with application
  code/tests only: tokens/CSS/component class changes add panel/card/tab/
  action/scrollbar roles, zero the decorative outline/division/guide border
  widths (focus remains independent), import `visual-treatment.css` and
  `navigation-treatment.css` in the desktop entry, apply cut-corner borderless
  controls/planes/fields/navigation and action-key styling, prioritize empty
  Board/Library/startup actions, keep empty progress cells and restore the
  journal focus outline; disabled Project reason wraps in
  `navigation-treatment.css` pending rendered confirmation, while
  `shellSession.ts` is unchanged so `.app-shell` scroll history remains
  code-unresolved; Dots comment 7819148660 findings fixed in final code with
  selector/action tests; no screenshots or installed WebView2 desktop/narrow
  populated, long Library names, keyboard focus, forced colors, text scaling
  or contrast verification; no docs/migration/parser/notes/storage change;
  final head `8406007d`, checks 15/15 green; closes no issue; status-neutral:
  Phase 6 remains `working-ahead` with no checkpoint/acceptance, C10/A11Y-13
  token guard/rendered measurement still pending, C12 scroll-history finding
  still open in code),
  `dcb7364b668d6b39ef65f1ffc157fffd01bd3067` (PR #571 merged, docs-only: adds
  `docs/review/phase-8-gate-readiness-20261217.md`, a read-only audit of six
  Phase 5 checkpoint items and Releases preparation (Phase 9, formerly Phase
  8) gate-readiness blockers at audit boundary `456306a6`, explicitly not the
  current Phase 8 Audio Exports gate: Phase 5 acceptance STILL OPEN; RM-1 note
  PARTIALLY MET because the main `bc2b3869` copy still had stamp `5980d88c`
  and pre-#567 Phase 5 text; one-click Board editing STILL OPEN behind
  `<details>`/`<summary>edit project</summary>`; accessibility gate blockers
  STILL OPEN (01/08 partial; 03/09/15/16/17 open); filter-model classification
  STILL OPEN implementation (Gui decided 2026-12-17 17:12 BRT that completing
  the partial filter model is BLOCKING work, not deferred to Phase 9; the
  expanded Board/Library filter model was in PR #573 at that boundary and has
  since merged (above) without owner acceptance; existing Board filters have
  session-scoped in-memory persistence via #517, and #573 extends it to
  preserve the expanded Board filters across in-app navigation); installed-app/GUI
  evidence STILL OPEN (Gui ordered Luna `mcp:8630f2a8`, since 17:17 BRT, to
  collect DS-10 installed-app evidence; owner path collect, not
  accept-or-defer; evidence reported on main via #576, with gaps remaining); Dots scope findings
  7818397094/7818618294 resolved by report title/summary and PR title/body
  corrections; final head `b57f523d`, checks 15/15 green; closes no issue;
  changes no code/tests/migrations and no phase label: Phase 5 remains
  `working-ahead`, Phase 8 Releases (current Phase 9) remains `blocked`, and
  current Phase 8 Audio Exports remains `working-ahead`),
  `b839827d8828b307eda3052b9573d420f1ee1dbc` (PR #570 merged, Phase 3 PP-4
  Slice 4 device-local installed-plugin inventory storage with code, storage
  migration 027, tests, CI and DATA_MODEL docs: additive `plugin_inventory_*`
  state/root/refresh/artifact/class tables and explicit query indexes;
  complete-only generation-fenced transactional commits with non-authoritative
  outcomes returning `NotCommitted` without writing, separately fenced
  outcome history, user-folder add/remove/clear/reset semantics (add advances
  generation in the same transaction), bounded path-free query pages (100-item
  cap, limit+1 continuation, filters before paging, serialized page ceiling,
  generation/shape-bound opaque cursors, indexed class-UID lookup) and
  saved-reference `read_plugin_explorer` query-plan audit; storage-only and
  inactive in apps - no desktop command, UI, scanner wiring, parser, registry
  access, binary open/load, sync projection or saved-reference linkage; final
  head `65a417a8`, checks 15/15 green; Dots comment 7813034704 addressed:
  migration 027 now follows landed 025/026 in the ledger and user-folder add
  advances generation with regression test; closes no issue; status-neutral:
  Phase 3 remains `accepted` with backlog; PP-4 slices 1-4 were merged at that
  baseline, and Slice 5 later merged in #575 and Slice 6 in #577 leaving
  slice 7 (synthetic installed-device qualification and MVP closure);
  Phase 4 remains `not started`, no owner acceptance),
  `6b2ec12ae92bdea85fdbde8e159133d4e97474c1` (PR #566 merged, Phase 5 notes
  slice 2 project-note revision history with code, storage migration 026,
  desktop commands, client UI, tests, CI and docs: STRICT append-only
  `project_note_revision` snapshots backfilled as revision 1, no automatic
  pruning, `base_revision` stale-save checks, never-saved versus cleared
  states, cursor-paged history with a per-read 500-row ceiling, dated
  history/preview/restore-as-new-revision in Board and Project Detail and
  stale-draft protection; Dots draft-preservation comment 7810004649 fixed in
  `55edbef5` and the 025-before-026 migration-order/upgrade validation
  confirmed for `6fa72c8`; PR checks 15/15 green; closes no issue; no
  installed WebView2/NVDA capture; status-neutral: note revision history is
  the second of four RM-10 notes items, rich formatting and FTS inside notes
  still pending, Phase 5 remains `working-ahead` and acceptance stays held
  under RM-10 with no owner acceptance; merged project-note review README
  pre-merge status wording recorded C15),
  `763e5a38580780b47d61a0a5b9dfebfafa44e2a8` (PR #569 merged, docs-only Phase
  6 borderless-surface/action-button design specification: six dark planes,
  ivory primary and slate supporting keys with a single cut corner, retained
  independent 3px focus indicator, documented contrast pairs and a separate
  narrow Library scroll/wrapping check; Dots audit on `3487a0d` reported no
  new findings preventing review; closes #568; checks 15/15 green;
  status-neutral: implementation, rendered DS-10 evidence, new Luna captures
  and Gui visual acceptance of the implemented result remain pending, Phase 6
  remains `working-ahead` with no checkpoint or acceptance; merged
  specification "proposed for Gui's review" wording recorded C16),
  `456306a67b99306435a529762f89d0057b7ece3d` (PR #567 merged, Phase 5 notes
  slice 1 journal deletion/history with code, storage migration 025, desktop
  commands, client UI, tests and docs; final head `6736a3dd` addresses Dots
  concurrency comment 7809972100; checks 15/15 green; closes no issue;
  at that baseline rich formatting/FTS/note revision history were still
  pending; merged journal review README pre-merge status wording recorded
  C14), `bc2b3869` (#542 docs-only: adds this RM-1 note;
  the merge puts the accepted note on main and is not phase acceptance),
  `5980d88c` (#561 docs-only DS-10 accessibility re-audit: source/test CLOSED
  02/06/07/12, PARTIAL 01/08/13, OPEN others; rendered/installed evidence
  pending; Dots A11Y-07/12 regression gaps C13), `b7a0ebc3` (#564
  Phase 3 PP-4 Slice 3 code/tests/CI/docs: Windows read-only inventory source
  adapter behind Slice 2 injected ports; tests/policy/CI/DEVELOPMENT row 570,
  Slice 3 registry allowlist record + ADR-010/decisions references; no
  migration; adapter inactive in desktop app/storage/commands/UI; status-
  neutral: Phase 3 accepted with backlog, Phase 4 not started),
  `8bdfbd12` (#565 application code/tests only: compact-shell/desktop top-tab
  nav fix; Dots C12 findings unresolved in code and Luna capture pending at
  that baseline; the capture was later made/Gui-reviewed and led to #569),
  `a0358131a0adaabec10124219721996711f52a4e` (#560 docs-only DEVELOPMENT/
  status-notes sync), `4a3a0e9b` (#562
  application code/tests only: hairline stroke/prism-depth CSS and token
  changes; Dots A11Y-13 Library-shortcut contrast finding unresolved C10 and
  Luna capture pending at that baseline), `be2b6bab` (#563 docs-only Phase 5
  plan updated,
  NQ-1 through NQ-13 settled by delegation), `c2e6307c` (#559 code+docs/tests PP-4 Slice 1
  records and Slice 2 pure policy crate), `f4921ddf` (#557 docs-only PP-3
  slice-6 era-profile promotion design/fixture preregistration), `1c004cef`
  (#558 application code/tests only: DS-9 dark-only theme and approved custom
  icon set; Gui visual sign-off for DS-8b/DS-8c and installed captures
  pending), `19398bdb` (#555 docs-only
  Plugin Explorer MVP implementation plan), `3e74e5ed` (#556 docs-only PP-3
  slice-6 scope proposal), `3895d94c` (#531), `e77b7040` (#533),
  `d62ef5aa` (#534),
  `b066849f` (#537 F3 measurement), `04d6a4c6` (#536 RM-4 #107 annotation),
  `43e1f840` (#541 stale #518 refs + LP-8 decisions), `35ce6c05` (#539 docs-only
  Phase 5 plan), `9740d7da` (#535 F3 design approved/merged, closing F3),
  `54df8bda` (#538 docs-only RM-6 license record), `51f29858` (#544 docs-only
  PP-4 inventory design record), `3ba27e03` (#551 docs-only PP-3 slice-4
  spec/fixture preregistration), `656bdbb5` (#548 docs-only PP-3 slice-2
  spec/fixture preregistration), `4b4df4bc` (#550 docs-only PP-3 slice-3
  spec/fixture preregistration), `d3bcd4ca` (#547 docs-only PP-3 slice-1
  spec/fixture preregistration), `5b8a1413` (#549 measurement-only AU-3 audio
  streaming record and scripts), `2bd67e61` (#543 docs-only AU-5 ADR-009
  record), `6c877538` (#545 owner-decisions application across repository
  docs), `c4830299` (#552 docs-only PP-3 slice-5 spec/fixture preregistration),
  `8c18ec0a` (#554 docs-only Phase 2 p95 clarification), `1860d2b0` (#553
  docs-only parser license-wording update), `cbc3c33f` (#546 docs-only design
  decisions and DS-7b icon set).
  PR #571, #576, #569, #542, #561, #560, #563, #557, #556, #555, #546, #553, #554,
  #552, #543,
  #547, #550, #548, #551, #544, #538, #535, #539, #541, #536, and #537 are
  docs-only;
  PR #549 is measurement
  tooling plus record; PR #545 applies decision docs plus test-expectation
  wording, with no application behavior change; PR #558 is application code
  and tests only (tokens, client/desktop assets and sources, lockfile, and
  shell/workspace tests) with no docs changes; PR #559 is code plus
  documentation/tests only (new pure `fruitboard-plugin-inventory` crate,
  ADR-010, MVP decisions record, ADR index row, workspace/Cargo.lock, and
  crate/policy tests; no app/UI/native/storage/sync activation) and closes no
  issue; PR #562 is application code and tests only (shared border-width
  tokens, client stroke/prism styles, shellStyles tests; no docs changes);
  PR #565 is application code and tests only (client compact-shell/top-tab
  styles and shellStyles computed-style tests; no docs changes); PR #572 is
  application code and tests only (tokens, visual/navigation treatment CSS,
  component class priority changes and focused tests; no docs changes); PR #564 is
  code plus tests/CI/docs only (Windows plugin-inventory source adapter,
  native/policy/windows-synthetic tests, rust-portable CI/DEVELOPMENT row,
  Slice 3 registry allowlist record and ADR-010/decisions references, Cargo
  files; no migration and no desktop app/storage/command/UI activation) and
  closes no issue; PR #567 is code, storage migration 025, tests/CI and docs
  (Phase 5 notes slice 1 journal deletion/history; Board history UI, desktop
  commands/permissions, tombstone/restore/purge/older-revision removal,
  timeline filtering, no journal activity events; closes no issue; no owner
  acceptance or phase status change); PR #566 is code, storage migration 026,
  tests/CI and docs (Phase 5 notes slice 2 project-note revision history;
  append-only revision snapshots, base-revision checks, cursor-paged history,
  Board/Project Detail history UI; closes no issue; no owner acceptance or
  phase status change); PR #574 is code, storage migration 028, tests/CI and
  docs (Phase 5 notes slice 3 project-note rich formatting; v2 document
  subset/escape migration, Board toolbar/safe preview and shared rendering;
  no FTS/sync/Phase 4 rekey; closes no issue; no owner acceptance or phase
  status change); PR #573 is application code plus tests and one checkpoint-doc
  annotation (Phase 5 checkpoint gap #4 full-store Board/Library filters:
  native-store filtering before lane/page limits, rating/priority/disposition/
  query/all-any tags, Board `matchedProjects` and filtered per-stage counts,
  Board filter session persistence across in-app navigation, Library
  creation-date ranges/sorts; album/genre dimensions accepted but controls
  disabled/unmatchable until storage/data exists; no migration; closes no
  issue; no owner acceptance or phase status change); PR #570 is code, storage migration 027, tests/CI and
  docs (Phase 3 PP-4 Slice 4 device-local installed-plugin inventory storage;
  additive strict inventory tables and indexes, complete-only generation-
  fenced commits, path-free bounded query pages; storage-only/inactive in
  apps; closes no issue; no owner acceptance or phase status change); PR #575
  is code plus tests/CI/workflow/permissions only (Phase 3 PP-4 Slice 5 native
  Tauri commands and feature-gated default-disabled worker; no migration, no
  UI and no docs change; closes no issue; no owner acceptance or phase status
  change); PR #590 is application code and tests only (Phase 6 DS-10 A11Y-19
  and pagination-notice portion of A11Y-03: terminal-page heading focus,
  empty-page number announcement, persistent `paginationNotice` region and
  atomic scan regions; three Library client files, no docs/migration/storage/
  visual change; closes no issue; no owner acceptance or phase status change);
  PR #588 is docs-only (Phase 3 PP-4 Plugin Explorer Slice 7 synthetic
  installed-device qualification and `ARCHITECTURE.md` boundary note; no
  product code/migration/ROADMAP gate change; closes no issue; no owner
  acceptance or phase status change); PR #587 is application code and tests
  only (Phase 6 DS-10 Library scan transition announcements and
  `aria-describedby` disabled reasons on scan/retry/cancel controls; three
  Library client files, no docs/migration/storage; closes no issue; no owner
  acceptance or phase status change); PR #586 is application tests only (Phase 6 DS-10 A11Y-13/A11Y-14/
  A11Y-16 regression guards: alias-aware token contrast assertions bound to
  desktop CSS declarations and reduced-motion CSS plus simulated-matchMedia
  Library scan tests; two test files, no production/CSS/docs/migration/
  security/privacy change; closes no issue; no owner acceptance or phase
  status change); PR #584 is application code and tests only (Phase 6 DS-10 partial
  A11Y-15 Export picker slice: conditional aria-controls plus instance-scoped
  picker/select/heading IDs and closed/open/reopen/two-instance tests; two
  export client files, no docs/migration/security/privacy; closes no issue; no
  owner acceptance or phase status change); PR #581 is application code and
  tests only (Phase 6 DS-10
  preference/scan-root portions of A11Y-01/A11Y-03/A11Y-18: persistent atomic
  status/alert regions through load transitions, focus restore after
  saves/toggles, stable add-folder action names; four app client files, no
  docs/migration/privacy/security; closes no issue; no owner acceptance or
  phase status change); PR #582 is application code and tests only (Phase 6 DS-10 Plugin
  Explorer portion of A11Y-03/A11Y-15: stable hidden/scoped disclosure
  targets, single persistent read/refresh status, focus-hook preservation;
  two Library client files, no docs/migration/privacy/security; closes no
  issue; no owner acceptance or phase status change); PR #580 is application
  code and tests only (Phase 6 DS-10 Board
  portions of A11Y-01/03/08/09/17: stage-delete warning/focus/describedby and
  only-stage reason, progress focus restore, settled filter status, persistent
  status/alert regions; five Board client files, no docs/migration/storage;
  closes no issue; no owner acceptance or phase status change); PR #579 is
  application code and tests only (Phase 6 DS-10 A11Y-10, A11Y-07 dedicated
  fixture, and Detail header portions of A11Y-01/A11Y-03; 16 client files, no
  docs/migration/storage; closes no issue; no owner acceptance or phase
  status change); PR #577 is application code/tests/styles only (Phase 3 PP-4 Slice 6
  device-local inventory view in client Library/Plugins UI; no migration/docs;
  closes no issue; no owner acceptance or phase status change); PR #578 is
  application code and tests only (Phase 6 A11Y-11 startup/fatal error heading
  focus; four client app files, no docs, migration or style change; closes no
  issue; no owner acceptance or phase status change); PR #576 is docs-only
  (DS-10 installed-app/GUI evidence report; no code/tests/migration; closes no
  issue; no phase status change); PR #569
  is docs-only (Phase 6 borderless-surface
  design specification in the visual-unification guide and design-system
  reference; closes #568; no implementation, captures or phase status change).
- **Owner acceptance (2026-12-16, RM-1):** the per-phase status table, the
  closed status vocabulary, and this maintenance rule are ACCEPTED; the RM-1
  acceptance includes recurring re-verification in the general watch.
  **Re-verification ACTIVE:** the watch-job body wording update was applied
  on 2026-12-16 (~20:43 BRT, Gui-approved via cron.update); the watch's live
  re-verification is active and reads the Last verified stamp live from this
  note.
- **When to re-verify:** whenever relevant work lands on `main` - a merge, a
  recorded owner acceptance, a new checkpoint document - re-run the
  verification for phases still pending, update the last-verified date and
  `main` HEAD SHA above, update the status table and the affected phase
  section, and re-check every quoted contradiction against live docs and
  GitHub issue/PR state. If this note's last-verified SHA differs from live
  `origin/main`, treat it as stale.
- **How to verify:** check `gh` merged state and `mergeCommit.oid` for every
  cited PR; check issue states separately from docs; inspect migrations and
  run only read-only repository checks. Docs-only verification needs no build,
  Cargo cache, or installed test unless a claim depends on runtime behavior.
- **Evidence scope:** this check read `ROADMAP.md`, `DEVELOPMENT.md`,
  `docs/PHASE_0_REVIEW.md`, `docs/PHASE_1_REVIEW.md`, the Phase 2 acceptance
  and qualification records, the F3 design record, `LICENSE_INTENT.md`, the
  PP-4 inventory design record, the #555 Plugin Explorer MVP implementation
  plan, the #559 ADR-010/plugin-explorer MVP decisions record/ADR index and
  `crates/plugin-inventory/` crate/README/tests plus `Cargo.toml`/`Cargo.lock`
  workspace changes, the #564 Windows plugin-inventory adapter source/tests
  (`crates/plugin-inventory/src/native*`, `tests/policy.rs`,
  `tests/windows_sources.rs`, `.github/workflows/foundation.yml`,
  `docs/review/plugin-explorer-mvp-slice3-registry-allowlist-20261217.md`,
  ADR-010/decisions-record references and DEVELOPMENT table row), the #570
  device-local plugin-inventory storage (`crates/storage-sqlite/migrations/
  027_plugin_inventory.sql`, `crates/storage-sqlite/src/plugin_inventory/`
  `mod.rs`/`refresh.rs`/`query.rs`/`tests.rs`, `crates/storage-sqlite/src/
  lib.rs` and `migrations.rs`, `DATA_MODEL.md`, PR body/comments/checks), the
  #571 gate-readiness audit report (`docs/review/phase-8-gate-readiness-20261217.md`,
  PR title/body/comments/checks, PR #573 merge state/comments/checks), the #572 borderless UI
  and action-key source/tests (`packages/ui/src/tokens.css`,
  `apps/client/src/visual-treatment.css`, `navigation-treatment.css`,
  `styles.css`, `visual-treatment.test.ts`, `app/shellStyles.test.ts`,
  `board/BoardPage.tsx` and test, `library/LibraryPage.tsx` and test,
  `app/StartupRouter.tsx`, `entries/desktop.tsx`, PR body/comments/checks),
  the #562
  hairline/prism source and tests
  (`packages/ui/src/tokens.css`, `apps/client/src/styles.css`,
  `apps/client/src/app/shellStyles.test.ts`, PR body and Dots audit comment),
  the #565 compact-shell/desktop-nav source and tests
  (`apps/client/src/styles.css`, `apps/client/src/app/shellStyles.test.ts`,
  `apps/client/src/app/shellSession.ts`, PR body/comments), the #561
  DS-10 accessibility re-audit (`docs/review/a11y-ds10-reaudit-20261217.md`,
  updated `docs/review/visual-unification-guide/README.md` status table,
  PR body/comments), the #558 dark-only token/icon/identity source and tests
  (`packages/ui/src/tokens.css`, `apps/client/index.html`,
  `apps/client/src/icons.tsx`, identity assets,
  `apps/desktop/src-tauri/icons/icon.ico`,
  `apps/client/src/app/shellStyles.test.ts`,
  `tests/workspace-policy.test.mjs`), the PP-3 slice-4 richer
  arrangements/duration spec and fixture preregistration, the PP-3 slice-2
  MIDI summaries spec and
  fixture preregistration, the PP-3 slice-3 mixer effects/routing/nested
  plugins spec and fixture preregistration, the PP-3 slice-1 automation
  targets/curves/placement spec and fixture preregistration, the PP-3
  slice-5 generator names spec and fixture preregistration, the PP-3
  slice-6 era-support scope proposal and its recorded owner decisions D1-D7,
  the #557 PP-3 slice-6 era-support design and fixture preregistration
  (`docs/review/pp3-slice-6-era-support-design.md`), the #554
  Phase 2 p95 upper-bound-only clarification across the Phase 2 plan and
  evidence docs, the #553 parser license-wording update in `FLP_PARSER.md`
  and ADR-002, the #546 DS-7b icon set and design-system/visual-guide
  update (including the stale DS-8b/DS-8c packaging/sign-off statements in
  C8), Phase 3 checkpoint/readiness/budget records, the
  Phase 5 checkpoint refresh and the #563-updated Phase 5 notes/journal plan
  (NQ-1 through NQ-13 delegated decisions), the merged #567 journal
  deletion/history implementation (`crates/storage-sqlite/migrations/
  025_journal_history.sql`, `crates/storage-sqlite/src/journal.rs` and
  `migrations.rs`, `apps/desktop/src-tauri/src/foundation/journal.rs`,
  `apps/desktop/src-tauri/src/lib.rs`, `capabilities/main.json` and
  `permissions/board.toml`, `apps/client/src/board/BoardPage.tsx` and
  `BoardPage.test.tsx`, `apps/client/src/project-detail/projectDetail.ts` and
  tests, `tests/desktop-boundary.test.mjs`, `DATA_MODEL.md`,
  `docs/review/journal/README.md`, PR body/comments/checks), the merged #566
  project-note revision-history implementation (`crates/storage-sqlite/
  migrations/026_project_note_revision.sql`, `crates/storage-sqlite/src/
  board.rs` and `migrations.rs`, `apps/desktop/src-tauri/src/foundation/
  board.rs` and `errors.rs`, `apps/desktop/src-tauri/src/lib.rs`,
  `capabilities/main.json` and `permissions/board.toml`,
  `apps/client/src/board/ProjectNoteHistory.tsx`, `BoardPage.tsx`,
  `contracts.ts`, `native.ts` and `projectNote.ts`,
  `apps/client/src/project-detail/ProjectDetailPage.tsx`, `styles.css`,
  `tests/desktop-boundary.test.mjs`, `DATA_MODEL.md`,
  `docs/review/phase-5-notes-improvement-plan.md`,
  `docs/review/project-note/README.md`, PR body/comments/checks), the merged
  #574 project-note rich-formatting implementation (`crates/storage-sqlite/
  migrations/028_project_note_rich_format.sql`, `crates/storage-sqlite/src/
  board.rs`, `lib.rs` and `migrations.rs`, `crates/storage-sqlite/src/
  plugin_inventory/tests.rs`, `apps/desktop/src-tauri/src/foundation/board.rs`,
  `apps/client/src/board/ProjectNotePreview.tsx`, `projectNoteFormat.ts`,
  `BoardPage.tsx`, `ProjectNoteHistory.tsx`, `contracts.ts`, `fake.ts` and
  tests, `apps/client/src/project-detail/ProjectDetailPage.tsx` and tests,
  `styles.css`, `DATA_MODEL.md`, `docs/review/project-note/README.md`, PR
  body/checks), the merged #573 full-store Board/Library filter implementation
  (`apps/client/src/board/contracts.ts`, `BoardPage.tsx` and tests, `fake.ts`,
  `native.ts` and test, `apps/client/src/library/contracts.ts`,
  `LibraryPage.tsx` and test, `fake.ts`, `apps/client/src/app/shellSession.ts`,
  `apps/desktop/src-tauri/src/foundation/board.rs`, `crates/storage-sqlite/src/
  board.rs`, `publication.rs`, `lib.rs` and `tests.rs`,
  `docs/review/phase5-checkpoint-refresh-20261215.md` annotation, PR
  body/comments/checks), the merged #575 PP-4 Slice 5 native commands/worker
  implementation (`apps/desktop/src-tauri/src/foundation/plugin_inventory.rs`,
  `plugin_inventory/{request,projection,host,tests}.rs`, `lib.rs`,
  `foundation/{mod,errors,logging}.rs`, `permissions/plugin-inventory.toml`,
  `capabilities/main.json`, `Cargo.toml`/`Cargo.lock`, `crates/plugin-inventory/
  src/{model,native,traversal,tests}.rs`, `crates/storage-sqlite/src/
  plugin_inventory/{mod,query,refresh,tests}.rs` and `lib.rs`,
  `.github/workflows/foundation.yml`, `tests/{ci-policy,desktop-boundary,
  workspace-policy}.test.mjs`, PR body/checks), the merged #590 Library
  pagination focus and persistent notice implementation
  (`apps/client/src/library/LibraryPage.tsx`, `LibraryPage.test.tsx`,
  `LibraryPage.accessibility.test.tsx`, PR body/checks), the merged #588 PP-4
  Plugin Explorer Slice 7 closure docs (`ARCHITECTURE.md`,
  `docs/review/plugin-explorer-mvp/README.md`, PR body/comment/checks), the
  merged #587 Library scan feedback and disabled-reason implementation
  (`apps/client/src/library/LibraryPage.tsx`, `LibraryPage.test.tsx`,
  `LibraryPage.accessibility.test.tsx`, PR body/checks), the merged #586 tests-only
  accessibility regression coverage (`apps/client/src/test/reducedMotion.test.tsx`,
  `tests/workspace-policy.test.mjs`, PR body/checks), the merged #584 Export
  picker accessibility implementation (`apps/client/src/exports/ExportAssociationsPanel.tsx`
  and test, PR body/checks), the merged #581 preference/
  scan-root accessibility implementation
  (`apps/client/src/app/StartupViewPreference.tsx` and test,
  `ScanRootsManager.tsx` and test, PR body/checks), the merged #582 Plugin
  Explorer accessibility implementation
  (`apps/client/src/library/PluginExplorerPanel.tsx` and test, PR body/checks),
  the merged #580 Board
  accessibility feedback implementation
  (`apps/client/src/board/BoardPage.tsx` and test, `BoardSettings.tsx` and
  test, `ProjectTaskChecklist.tsx`, PR body/checks), the merged #579
  project-detail accessibility implementation
  (`apps/client/src/library/ProjectChannels.tsx`, `ProjectSamples.tsx`,
  `ProjectPlugins.tsx`, `SavedAutomationCounts.tsx`, `SavedMixerInserts.tsx`,
  `SavedPatterns.tsx`, `SavedNoteSequence.tsx` and tests,
  `apps/client/src/project-detail/ProjectDetailPage.tsx` and test,
  `apps/client/src/test/labelInName.test.tsx`, PR body/checks), the merged
  #578 A11Y-11 startup/fatal error heading focus implementation
  (`apps/client/src/app/AppErrorBoundary.tsx` and test,
  `StartupRouter.tsx` and test, PR body/checks), the merged #576 DS-10
  installed-app/GUI evidence report (`docs/review/ds10-installed-evidence-20261217.md`,
  linked evidence branch, PR body/files/checks), the merged #577 device-local
  inventory view implementation (`apps/client/src/library/InstalledPluginsPanel.tsx`
  and test, `installedPlugins.ts` and test, `LibraryPage.tsx` and tests,
  `contracts.ts`, `fake.ts` and test, `native.ts` and test,
  `pluginExplorer.test.ts`, `styles.css`, PR body/checks; merged PR body
  retains draft/pending-check wording), the merged
  #569 borderless-surface design specification
  (`docs/review/visual-unification-guide/README.md`,
  `docs/design/fruitboard-design-system-reference.md`, PR body/comments/
  checks and closed issue #568), this
  phase-gate-status note (merged via PR #542), the Phase 7 threat-model and slice
  review
  records, the Phase 7 audio streaming measurement record (PR #549), ADR-009
  dedicated Rust-protocol audio transport, the
  Phase 8 prep/cover standards, the #560 docs sync (`DEVELOPMENT.md`,
  `README.md`, `docs/PHASE_2_EXECUTION_PLAN.md`, owner decisions/questions,
  PR body and Dots comment), `owner-open-questions-20261215.md`,
  `owner-decisions-20261216.md`,
  migrations 001-028, and relevant client/native/parser source for the
  P2-08 finding. Live `gh` state was checked on 2026-12-18 for the merged
  PR list (including #542, #566, #567, #569, #570, #571, #572, #573, #574,
  #575, #576, #577, #578, #579, #580, #581, #582, #584, #586, #587, #588 and
  #590, #585, #583, #589, #593, #592 and #591), no open PRs, issue
  #568 (closed by #569) and issue #399 (still open); every merged PR/SHA cited
  below was verified against its live merged commit.

## 4. Phase detail (0-13, depth on 3-8)

### Phase 0 - Product & Architecture (`complete`)

- **Done:** PRs
  [#6](https://github.com/guilhermebmichelin-create/fruitboard/pull/6)
  `5ac539c8825cd2eec2fbe7edb8c6d5fa3c5fe8b5`,
  [#7](https://github.com/guilhermebmichelin-create/fruitboard/pull/7)
  `9e9c86da391ecefd237ae28e986f00f39f383a47`,
  [#8](https://github.com/guilhermebmichelin-create/fruitboard/pull/8)
  `8da722ae71262aab271fa4742ee36407f73635bf`,
  [#9](https://github.com/guilhermebmichelin-create/fruitboard/pull/9)
  `3cf76abd0b31e4ac8cca28ea64138b72f358d104`, and closeout
  [#19](https://github.com/guilhermebmichelin-create/fruitboard/pull/19)
  `c487605d719c39e5ae999f13946fe493f4204940`; epic #1 closed COMPLETED
  2026-09-04.
- **Accepted:** [PHASE_0_REVIEW.md](../PHASE_0_REVIEW.md) status
  "Accepted - GitHub Free manual-governance exception approved" dated
  2026-09-04; license direction is recorded in RM-6 (PolyForm Noncommercial
  1.0.0 decided 2026-12-16 and recorded on main via PR #538 `54df8bda`; PyFLP
  oracle-only decided; P0-C legal review pending before any public binary),
  not a Phase 0 gate gap.
- **Missing/blocking:** none.
- **Next checkpoint:** closed; Phase 1 acceptance followed 2026-09-06.

### Phase 1 - Application Foundation (`complete`)

- **Done:** PRs
  [#20](https://github.com/guilhermebmichelin-create/fruitboard/pull/20)
  `1667dbed5e93d317b3b371f061aae08f85020018`,
  [#21](https://github.com/guilhermebmichelin-create/fruitboard/pull/21)
  `02fa18f5ec17eb2d075e3035eca4dea3c86b3930`,
  [#22](https://github.com/guilhermebmichelin-create/fruitboard/pull/22)
  `bc0af3474a2daa76b39536e3c33ab80c8dcf50ab`,
  [#23](https://github.com/guilhermebmichelin-create/fruitboard/pull/23)
  `b201cef2a87a50e0a0d8f1089f17f77739e2abd6`,
  [#24](https://github.com/guilhermebmichelin-create/fruitboard/pull/24)
  `bff32143c18045ec22388e607c182b1da5019eb1`,
  [#25](https://github.com/guilhermebmichelin-create/fruitboard/pull/25)
  `bd5faaef3a1572a7a8e0cc3f16cc2ffd5b674583`,
  [#26](https://github.com/guilhermebmichelin-create/fruitboard/pull/26)
  `2cf969700563db2fe713d71b6f8d20db829ca884`,
  [#29](https://github.com/guilhermebmichelin-create/fruitboard/pull/29)
  `8251f43f422a1a1a337cb74fbb7215f76b178d86`; follow-ups #30
  `8c7c6d5d25704591e9dfa2fb0c63239a9d4aed89`, #31
  `b67f26fa36258915bfa337758f014ec39b3538e5`; #44
  `a86596265cf373a62b349ea225947f43dc7d3587` recorded acceptance.
- **Accepted:** [PHASE_1_REVIEW.md](../PHASE_1_REVIEW.md) "Accepted by the
  owner on 2026-09-06; Phase 2 may proceed"; epic #10 closed.
- **Missing/blocking:** none.
- **Next checkpoint:** closed; Phase 2 acceptance followed 2026-09-14.

### Phase 2 - Scanner MVP (`accepted`, with known gaps and 2026-12-16 decisions)

- **Current re-verification (2026-12-20 at 94ea4f99):** PR #613 wires the
  existing directory-visit progress count through live and terminal scan
  execution; #630 reports honest partial file and directory counts, with
  totalFiles unknown until a scan is successfully published. These are
  scanner reporting updates only. They do not add the missing installed
  unsupported/worker_failed evidence or owner disposition for P2-08. Issue
  #40 remains open; the 2026-09-14 Phase 2 acceptance and accepted status are
  unchanged.

- **Done:** PRs
  [#52](https://github.com/guilhermebmichelin-create/fruitboard/pull/52)
  `5b1a6b6a89380b2a9abe72ca3aec61fd98ee7647`,
  [#55](https://github.com/guilhermebmichelin-create/fruitboard/pull/55)
  `5c30c2f636e4ddf767faba35f8fa1c16c71999ea`,
  [#59](https://github.com/guilhermebmichelin-create/fruitboard/pull/59)
  `c5264a2d6ac11c334126ca7d951dbfa4c5ae455c`,
  [#60](https://github.com/guilhermebmichelin-create/fruitboard/pull/60)
  `7870377cff084023f8e158142c0003e67cbdfac3`,
  [#62](https://github.com/guilhermebmichelin-create/fruitboard/pull/62)
  `857de7d088925d35f88880945f2d9c38434ad47b`,
  [#68](https://github.com/guilhermebmichelin-create/fruitboard/pull/68)
  `4219e0cb20f29462ee7f6cb7446f90fd687b9823`,
  [#70](https://github.com/guilhermebmichelin-create/fruitboard/pull/70)
  `b78e715f9923de6c9713e4ce9cd57d2d02aab954`, evidence/acceptance
  #80 `dbabb50ea4fe1bf8d90b327a725b57a4b9b9e128`, #92
  `300c2a437a23e9541dccaa9ff1dd428eaf9c4e78`, #110
  `e2948f1bcc03af162ff95ba06ddd6033f2547da6`, #121
  `13c0ba2af88673746a96e787fae315d2eca920a0`, #123
  `c73fc1e548364795dc0b94e96c4cb6cbd2d134da`, #132
  `1454fb3ddc64e5ac5b2703a68619314ab65af3f3`, #143
  `12b0a39bfe080dfd2b1089c80e2828dc1314468f`; later P2-08 retry/interrupted
  regression #466 `2964b4dff906c7c076b078f036dfb91352d46dc2`; RM-4
  #107-closure annotation #536 `04d6a4c635d5620c72f66703970baeb95d8d6cd5`;
  F3 design #535 `9740d7da9587a3385b6a3c0c79bea37fa5bb24e6`; F3 measurement
  #537 `b066849f06ae0713c0b1bd97fc31a643a27f1d5c`. PR #597
  (`6aebb3a3b28875a0ec825aec88136d1620e02d0c`, merged 2026-12-18 21:19 BRT)
  then enables `scan-console` in the default desktop build
  (`default = ["scan-console"]`): the scanner previously compiled only
  under the explicit feature now ships in standard builds, while
  `analysis-jobs`, `plugin-inventory` and `media-playback` remain opt-in.
  Code/tests/packaging-smoke only (no migration, client or docs change);
  Phase 2 acceptance and P2-08 Partial are unchanged, and a merge alone
  is not owner acceptance.
- **Accepted:** [acceptance-2026-09-14.md](phase-2-integration/acceptance-2026-09-14.md)
  "Accepted by the owner with known gaps on 2026-09-14". P2-01-P2-07 and
  P2-09-P2-12 accepted (P2-11 carried performance non-qualification);
  P2-08 remains **Partial**.
- **2026-12-16 owner decisions recorded:**
  - **Gap 2 / F2 (warm scanner p95) - CLOSED as met (owner decision 2026-12-16,
    12:44 BRT, clarified 12:45 BRT).** The old target was `<=10,000 ms` warm
    reconciliation p95
    ([PHASE_2_EXECUTION_PLAN.md](../PHASE_2_EXECUTION_PLAN.md) lines 318,
    332, 506; [qualification-evidence-20260913.md](phase-2-integration/qualification-evidence-20260913.md)
    line 27; acceptance record line 42/67: "Warm nearest-rank p95 `10,173 ms`
    versus the then-current `10,000 ms` target"). The owner replaced the exact
    10,000 ms target with an acceptance range of 9,000-11,000 ms, then decided
    at 12:44 BRT (clarified 12:45 BRT) that **any warm p95 below 9,000 ms is
    ok - only the 11,000 ms upper bound applies**; the acceptance range keeps
    its upper bound only. Recorded evidence includes warm p95 **6,719 ms**
    (median 6,268 ms, n=10, main `04d6a4c6`) and morning p95 **8,800 ms**;
    the earlier 10,173 ms result also falls under the 11,000 ms upper bound.
    The gap and F2 are closed as met. PR #545 (`6c877538`) added RM-4 owner
    annotations to the plan and acceptance records; PR #554 (`8c18ec0a`,
    2026-12-16 19:34 BRT) then clarified those docs to the upper-bound-only
    criterion (pass = warm-scanner p95 <= 11,000 ms, no lower bound;
    re-measured p95 6,719 ms, median 6,268 ms, n=10) across the owner
    decisions, Phase 2 plan and evidence docs, scanner target tables, and
    historical packets, leaving scanner code, code thresholds, test
    expectations, and raw evidence untouched; no phase status change.
  - **F1 - DECIDED.** `custom-9995` (exactly 10,000 observations, seed 0,
    owner-approved; already used for qualification) is the documented standard
    baseline fixture. The 10,000-FLP-named fixture's quirk (10,005 observations
    including hardlink aliases, ending `ResourceLimit`, never authoritative) is
    a recorded **known limitation**, not fixed now. PR #545 annotated the plan
    and acceptance records with this RM-4 decision while retaining old wording
    as historical record.
  - **F3 - CLOSED (design approved and merged 2026-12-16, 13:22 BRT; no
    longer in progress).** The owner decided to measure the 100,000-entry
    qualification and draft a large-scale design for 100k+ entries; two
    parallel docs-only efforts were launched 2026-12-16. **Measurement
    recorded 2026-12-16 via merged PR #537**
    `b066849f06ae0713c0b1bd97fc31a643a27f1d5c`
    (`docs/review/phase-2-integration/f3-100k-measurement-20261216.md`):
    measured on source `e77b7040`; the result is **non-qualifying** - all
    warm-up/measured scans ended `ResourceLimit` after 9,728 staged
    observations (no 100,000-entry authoritative scan published), and the
    provisional `<=128 MiB` working-memory target **did not hold** (peak
    incremental working set 264.6 MiB, about 2.07x the target). **Design PR
    #535** (`docs(f3): fix index budget, land 100k baseline, ascii-only
    revision`) is approved and merged as
    `9740d7da9587a3385b6a3c0c79bea37fa5bb24e6` on 2026-12-16 (13:22 BRT),
    adding `docs/review/phase-2-integration/f3-large-scale-design-20261216.md`
    (design only; no code, quota, budget, plan, or acceptance change).
    **Closure condition:** F3 closes once the measurement is recorded AND
    the large-scale design is approved. Both are now met, so **F3 is closed**
    (measurement recorded non-qualifying as the pre-design baseline; design
    approved and merged). A merge alone is never owner acceptance: Phase 2
    remains `accepted` with known gaps as recorded 2026-09-14, and P2-08 and
    the other gaps are unchanged.
- **P2-08 finding (verified in code, 2026-12-16):** the remaining gap is
  mostly installed evidence and owner disposition, not missing scanner
  implementation.
  - Scanner emits the durable outcomes: `durable_error_code` maps
    `Denied` -> `access_denied`, `UnsupportedFilesystem` -> `unsupported`,
    `ResourceLimit` -> `resource_limit`, `RootUnavailable` -> `unavailable`,
    and `Partial`/`Invalid`/`SinkFailed` -> `worker_failed`
    (`crates/scan-execution/src/lib.rs:1303-1318`). `ScanJobState::Interrupted`
    and `ScanRunOutcome::Interrupted` exist in
    `crates/storage-sqlite/src/execution.rs:115-214`; the desktop status maps
    them to `ScanExecutionState::Interrupted`
    (`apps/desktop/src-tauri/src/foundation/scan_console.rs:908-920`), and
    `map_job_error_code` maps `worker_failed` -> `ErrorCode::Internal`,
    `access_denied`, `resource_limit`, and `unsupported` to typed codes
    (`scan_console.rs:966-979`).
  - The client accepts and renders those states: `ScanErrorCode` includes
    `access_denied`, `unavailable`, `unsupported`, `resource_limit`,
    `cancelled`, `internal` (`apps/client/src/library/contracts.ts:385-404`;
    parser `apps/client/src/library/native.ts:185-200`); typed copy exists in
    `apps/client/src/library/LibraryPage.tsx:106-120`; `interrupted` and
    `lastFinishedAttempt` render at `LibraryPage.tsx:160,2015-2057,2342-2411`;
    jsdom tests cover failed/interrupted labels and successor-queued behavior
    (`LibraryPage.test.tsx:817-889`).
  - Installed evidence: `access_denied` and `resource_limit` were evidenced
    2026-09-15 ([run-20260915-p2o8-gaps-evidence.md](phase-2-integration/installed-journey/run-20260915-p2o8-gaps-evidence.md));
    `unsupported` and `worker_failed` remain unproduced (same record, lines
    134-153). A 2026-09-30 installed recovery run captured the interrupted
    history presentation ("Queued, Last finished attempt: Interrupted") with
    desktop/narrow screenshots and keyboard/axe evidence
    ([run-20260930-scanner-recovery.md](phase-2-integration/installed-journey/run-20260930-scanner-recovery.md))
    but records that installed `unsupported` and `worker_failed` presentation
    remain unproduced; the acceptance record still lists P2-08 as Partial.
  - What closing requires: `unsupported` needs either an owner scope
    exclusion or an isolated non-NTFS fixture outside the accepted local-NTFS
    scope; `worker_failed` currently collapses to generic `internal` copy, so
    a distinct typed presentation would be a small native/client mapping plus
    a deterministic test/fault producer and installed capture; interrupted
    evidence exists but owner full-criterion disposition is still absent.
    This is a small UI/evidence/owner-disposition gap, not deep scanner work.
- **#107 - CLOSED, not a gap:** live GitHub shows issue #107 CLOSED COMPLETED
  at 2026-09-15T01:46:45Z by the owner; closing comment 2026-09-15: "Owner-
  approved contract decision recorded 2026-09-15" (S5 evidence PR #106: same
  job stayed interrupted 1/4 after 120s; successor completed 1/4 with rows
  intact). It was the unanswered same-job-vs-successor recovery contract
  question, not a defect, and the owner answered it. The RM-4 entry quoted the
  2026-09-14 acceptance record, which predates the closure by one day; that
  entry is stale.
- **#47/#48 - CLOSED as NOT_PLANNED (out of scope, not qualified),
  2026-12-16:** live GitHub shows both issues CLOSED `not_planned` at
  2026-12-16T12:05:32Z. Closing comments at 2026-12-16T12:05:28-29Z state
  that the owner directed on 2026-12-16 that these issues be resolved or
  taken out, that the remaining DriveFS host run (#47) and FAT32/cross-volume
  identity (#48) work are out of the supported local-NTFS scope per
  `docs/research/non-ntfs-scope-decision-20260915.md` (merged via PR #139
  `eeea1b6908c2ae8959958261d6520d7782c0bbde`), and that
  closure makes no support, fallback, or qualification claim. Reopening
  requires the decision record's evidence plus new explicit owner approval.
  The 2026-09-15 scope-decision record, 2026-09-14 acceptance record, and
  RM-4 wording still describe #47/#48 as open markers; those statements
  predate the closure and are stale.
- **Missing/blocking:** P2-08 Partial and RM-4 disposition pending
  (`[OWNER DECISION PENDING]`); #47/#48 CLOSED as NOT_PLANNED out of scope
  2026-12-16; #40 open with owner comment 2026-09-15 "Keep open for the
  narrowed P2-08 Library/list residual"; epic #33 closed 2026-09-15. F3 is
  closed (design approved/merged via #535); Phase 2 acceptance is unchanged.
- **Next checkpoint:** none for Phase 2; remaining dispositions are RM-4 and
  the owner's next-milestone choice (RM-1).

### Phase 3 - FLP Intelligence (`accepted` with Phase 3 backlog; generic parser)

- **Prior re-verification (2026-12-20 at 94ea4f99):** PR #598 stages the
  parser beside normal dev/build executables; #600 separated analysis-jobs
  from packaging-smoke, and the 2026-12-19 owner decision enabled analysis in
  the default desktop build through #627 (media playback remains disabled).
  PR #602 is a docs-only guided setup plan; implementation remains pending.
  PR #616 adds synthetic-device tests for PP-4 slices 2-3 and 5; it does not
  close PP-4 or issue #399. PR #629 preregisters Playlist-visibility
  contrast; it is not fixture approval. The 2026-12-19 owner decision selected
  PP-2 D3 Option A for FL21; #633 records the owner-existing 21.2.2.3914 save
  verification and #635 promotes only that exact FL21 profile version 1,
  without GUI-reopen evidence or an FL2024/FL22/FL23 profile. PR #638
  implements PP-3 Phase A automationDetails for qualified automation clips on
  exact build 26.1.0.5530: inert saved labels and verified curve-point counts.
  Placement remains unsupported, the visible-rectangle placement definition
  does not settle one-tick saved-record treatment, and the client display is
  still a follow-up. These changes do not revise RM-2 Phase 3 acceptance.
  Issue #324 remains open; #399 remains open and its 2026-12-14 reopen comment
  predates this stamp; #259, #306 and #366 remain open.
- **Current re-verification (2026-12-20 at 6be1fee3):** PR #641 preregisters
  six MIDI-controller fixture slots for exact FL2026 build 26.1.0.5530; the
  document says none is filled and exact owner approval is required before
  implementation. Its post-stamp discussion asks for merge go after re-review;
  this does not approve fixture bytes or Phase 3. PR #642 makes the read-only
  projection of saved parser snapshots available in Smoke builds independently
  of `analysis-jobs`; new background analysis remains disabled there. Phase 3
  remains `accepted` with backlog.

- **Corrected scope (owner confirmed 2026-12-16):** the parser is **generic** -
  generic event walker + era detection, failing soft on unknown builds - as
  decided 2026-12-11 in
  [decision-generic-parser.md](../research/decision-generic-parser.md) (PR
  #459 `166f15a0526d7bc4cf869173853d7116c240914e`). The three builds
  24.1.0.4225, 25.1.3.4922, and 26.1.0.5530 are verified test
  fixtures/evidence only, **not** the scope the phase is pinned to. Any
  wording that defines Phase 3 exit by those three exact builds is stale and
  superseded by the 2026-12-11 decision and the 2026-12-16 owner correction.
- **Done (verified merged evidence):**
  - Parser/auth/storage/analysis: #227
    `e9f3000cca9017fe62c95ed92fa2ad40cd69839c`, #231
    `183081e52662bb73bd7c3d80f4815562cc843623`, #233
    `725dd8fe778239196b6a9cde54549c9407b5b663`, #235
    `097920b3f09cb0afa4cea72df2a4dec829fbfdc1`, #237
    `fc554b22096aed904a98a81ec8fcec325dfa0b2c`, #239
    `d26cd22fce95d5b082e1510b571d023473f21d12`, #256
    `60a796f519e2dfe56bf38098e91235aba1f3f1cc`.
  - Library workflow: #241 `fdcc9ee2949cda88c91f5345bb8b6bfc542c7024`,
    #243 `80b65f250c2b2683b90510ad1a54438679b1dff2`, #245
    `24ff211248fe27ef0dfa5e86d597050e36f29c77`, #247
    `7da524be49d76b1fc64c7905bfe0426b88a26fd3`, #253
    `ee02201606249674fa5e1cb61efa6bfd48e012e9`.
  - Saved fields and Explorer: #224 `a4b19234209ebdd41cdd3475df6b79a1fe8e52bd`,
    #249 `9eeea843a1a48d6f997e8c3b9d3a092d0724a8cf`, #251
    `2d5c769ba76afe182d9ce9141445348c845f687a`, #257
    `249a72ac71e972d6f5b0338befb0ad7f51a2c417`, #260
    `ee76e47611d3e15d62514b14e99abb95221d59df`, #261
    `19b95362a66a82c91cba56fc8f2226c6ef899cc2`, #264
    `48de3df2b1731a448c015325e2ac24f509593bc5`, #281
    `aecf880e515540c3bce012c0508d81dba2c31e68`, #283
    `b8c065c3f10b6b64d96b8224fadcdbb4e19af3d6`, #285
    `d19587f52132f31065bbaab97a572d3c5487cf00`, #291
    `0a3fbaca9da978d0d3737589a3e9732fc239dce5`, #293
    `ff48da24fc15151cc81d82edb168126811825706`, #295
    `2bb2c187eef0d4faee56e96f5774af6b9b7b8251`, #299
    `b27b761349b8779678a1049319adc69b89dbe3ef`, #301
    `266327058fbf3f6dfd2cfa2fedd51ceb09ea3fa2`, #305
    `0e86b8efb2ccdeeed37caec37ca1ac175c2a2583`, #348
    `001b007690f07e07c29c1cd8b56c7cf01d7aa5b6`, #376
    `d8d80f926276eb38d83b9828a41c23c638ef5616`, #378
    `3ee7d7a48a42fac14aedca3c2abf8e9c9ad76a3b`, #380
    `e2ba0eea4fc29e42efd829b7c35b287004c1e4bf`, #396
    `fc4777faa0810464a00dafef94281614492b49cb`, #398
    `c6527c562a5799a7c6e6be06707216d53e391f4e`, #404
    `8b318a14afe300fe2fd9089e9e89e294705e0184`, #427
    `a2c9e27a935225822bc42d8218630f89665c2be1`, #429
    `73132daf8a8770cc59a104dbf1925938ae633db5`, #430
    `28fc508edc4c9e26e2b095b86aa683708a257b14`, #440
    `ea621d7fb0e8f069b5a81b216de52719c6ee8882`, #441
    `8020dd50f5ffc03bbfa51dcedb6d527b4695b7ba`, #453
    `bd1d739cb8364d4a46ae7616ea241d18724489e0`.
  - Generic parser and era evidence: #459 `166f15a0...` (decision record),
    #461 `17eadbd532866f403f49b58c41299ed8950b103e` (generic walker,
    fail-soft), #463 `76339ee4aaeb658553ba48d52e14e8b5ca1f927f` (experimental
    unverified-era promotion), #464
    `71e43c877d9e89b5256b0fdd3052a035ed90c976` (event-172 framing/FL 11.5 text
    boundary), #468 `4845d062e522e5f9754bfe6247bc47065298644e`, #487
    `0a095de1ccc98d7e521e7b626cfd79ef08d12ade`, #491
    `5b0f6971f442b32cecb8ff5922cfdf17bf3c33e6` (fuzz seeds/target), #493
    `8c4bab673baabc001a0497d226ab1c23a1ae4049` (11 genuine FL Studio saves).
  - RM-6 license record: #538 `54df8bda621a23b57eed5524f7cf9a7283de436d`
    (`docs: record PolyForm Noncommercial 1.0.0 license`) adds the canonical
    `LICENSE`, updates `LICENSE_INTENT.md`, and aligns `ROADMAP.md` Phase 3
    license wording; docs-only, no code change, P0-C legal review still
    pending.
  - Parser license-wording update: #553
    `1860d2b0d28dfc8e5a96a88a4725a66a2ec5a9b7`
    (`docs: update stale parser license wording`) updates stale license
    wording in `FLP_PARSER.md` and `docs/adr/002-flp-parser-process.md` to
    the RM-6 PolyForm Noncommercial 1.0.0 decision (PyFLP/pyflp-community
    test-time oracles only, never in installers); docs-only, no code change,
    P0-C legal review still pending; no phase status change.
  - PP-4 inventory design record: #544
    `51f298586527ed8a3aed2be9d9d974a01e3cad77`
    (`docs(review): design inventory-based installed plugin discovery (PP-4)`)
    adds `docs/review/installed-plugin-inventory-design-20261216.md`; design
    only, no implementation, schema, or UI change; alias merging remains
    undecided; no phase status change.
  - PP-3 slice-4 spec and fixture preregistration: #551
    `3ba27e0319d59721c7c9192a4e122c3b6dabfb96`
    (`docs(pp3): slice-4 richer arrangements/duration spec and fixture preregistration`)
    adds `docs/review/richer-arrangements-duration/README.md`,
    `fixture-plan.md`, and a preregistration section in
    `fixtures/parser-corpus/manifest.md`; spec-only, no parser implementation,
    no new FLP bytes, no fixture approval; no phase status change.
  - PP-3 slice-2 spec and fixture preregistration: #548
    `656bdbb596fb339e8095fbb9b415b21c4a71fccb`
    (`docs(pp3): slice-2 MIDI summaries spec and fixture preregistration`)
    adds `docs/review/midi-summaries/README.md`, `fixture-plan.md`, and a
    preregistration section in `fixtures/parser-corpus/manifest.md`; spec-only,
    no parser implementation, no new FLP bytes, no fixture approval; no phase
    status change.
  - PP-3 slice-3 spec and fixture preregistration: #550
    `4b4df4bc20deb149acaf68582102847770112aa2`
    (`docs(pp3): slice-3 mixer effects/routing/nested plugins spec and fixture preregistration`)
    adds `docs/review/mixer-effects-routing-nested-plugins/README.md`,
    `fixture-plan.md`, and a preregistration section in
    `fixtures/parser-corpus/manifest.md`; spec-only, no parser implementation,
    no new FLP bytes, no fixture approval; no phase status change.
  - PP-3 slice-1 spec and fixture preregistration: #547
    `d3bcd4cae47bd01a4ce7f6ef55f78324764f5482`
    (`docs(pp3): slice-1 automation targets/curves/placement spec and fixture preregistration`)
    adds `docs/review/automation-targets-curves-placement/README.md`,
    `fixture-plan.md`, and a preregistration section in
    `fixtures/parser-corpus/manifest.md`; spec-only, no parser implementation,
    no new FLP bytes, no fixture approval; no phase status change.
  - PP-3 slice-5 spec and fixture preregistration: #552
    `c4830299e09f04ef0d042b80e84d8cc7e4c5af9d`
    (`docs(pp3): slice-5 generator names spec and fixture preregistration`)
    adds `docs/review/generator-names/README.md`, `fixture-plan.md`, and a
    preregistration section in `fixtures/parser-corpus/manifest.md`;
    spec-only, no parser implementation, no new FLP bytes, no fixture
    approval; no phase status change.
  - PP-3 slice-6 era-support scope proposal: #556
    `3e74e5ed55d63d0fded61092c0939f735f377e41`
    (`docs(pp3): propose slice-6 scope for era support`) adds
    `docs/review/pp3-slice-6-scope-proposal.md`; recommends slice 6 cover era
    support only (versioned per-era promotion contract, written per-era
    checklist, genuine era-representative fixture gates) and defer sample
    resolution to separate later slices under PP-5; records seven owner
    decisions D1-D7 (2026-12-16 20:28 BRT); no parser implementation, no new
    fixture approval, no era promotion, no sample-resolution grant, no Phase 3
    acceptance; GUI-expectation equivalence (D3) remains open, first promotion
    set (D5) deferred until fixture gates pass, each matching-build evidence
    window explicitly scheduled; no phase status change.
  - Plugin Explorer MVP implementation plan: #555
    `19398bdb362471231f63d18416a6f183029c8cfb`
    (`docs(review): add Plugin Explorer MVP implementation plan`) adds
    `docs/review/plugin-explorer-mvp-implementation-plan-20261216.md`; a
    docs-only draft implementation plan for owner review sequencing seven
    independently testable slices for the PP-4 inventory design and recording
    ten delegated v1 decisions made by Astra under Gui's delegation in its
    Section 6; no app code, migration, dependency, fixture, manifest,
    existing-doc rewrite, or issue closure; alias merging and saved-reference
    matching remain undecided; the plan does not accept Phase 3 checkpoint
    item 9 or phase exit; no phase status change.
  - PP-3 slice-6 era-profile promotion design and fixture preregistration: #557
    `f4921ddfd4e2c3f65bb39e2e86edf598b46fff7b`
    (`docs(pp3): design slice-6 era-profile promotion contract and fixtures`)
    adds `docs/review/pp3-slice-6-era-support-design.md` only; docs-only
    design/preregistration following #556 D1-D7: the versioned
    `era-profile-promotion-v1` contract, written per-era checklist C1-C14,
    all era profiles unpromoted (FL 20, FL 21, FL 2024, FL 2025, FL 2026,
    FL 11.5-19, FL 1-11.4/UNKNOWN), prerequisite genuine era-representative
    fixture requirements under PP-1/PP-2, and the Dots audit correction
    (`extracted` applies to stored and qualified numeric and text values;
    UTF-16LE applies only to text; estimates/defaults remain `inferred`;
    absent/unqualified values stay without a value). D3 GUI-expectation
    equivalence for FL 20/FL 21 is explicitly OPEN with options A/B/C; D5
    first promotion set remains deferred until fixture gates pass; the D4
    collection check records zero `25.2.4.5242` and zero `26.1.1.5547` saves
    among the 2,938 owner `.flp` files (all 455 FL 2025-family saves are
    `25.1.3.4922`; all 289 FL 2026-family saves are `26.1.0.5530`),
    matching-build acquisition/install is NOT authorized, and both
    representatives remain uncollected; zero FL 22/FL 23 saves exist (no
    fabricated slots). No parser implementation, fixture approval, era
    promotion, experimental-flag change, sample-resolution grant, or Phase 3
    acceptance; no phase status change.
  - PP-4 Slice 1 prerequisite records and Slice 2 pure policy crate: #559
    `c2e6307c07ea08c451f40c6cbeaafe74086edb72`
    (`feat(plugin-inventory): implement PP-4 Slice 2 bounded policy crate`)
    adds `docs/adr/010-installed-plugin-inventory-boundary.md` (Accepted
    2026-12-16, PP-4), `docs/review/plugin-explorer-mvp-decisions-20261216.md`
    (the ten delegated decisions carried into the implementation contract
    without reopening them), and the ADR index row; adds the pure
    platform-independent `crates/plugin-inventory/` `fruitboard-plugin-inventory`
    workspace crate (fixed inventory vocabulary, budgets including the
    60-second cooperative deadline, injected observation ports, bounded
    metadata-only traversal, bounded in-house JSON5 `moduleinfo.json` parser,
    normalization, tests; workspace/Cargo.lock updated; zero package
    dependencies). No OS adapter, storage schema, native command, sync
    projection, telemetry or UI is activated; candidate plugin binaries are
    never opened, loaded, validated or executed; no issue is closed. Status is
    neutral: Phase 3 remains `accepted` with backlog (PP-4 slices 3-7
    remained at #559; Slice 3 has since merged in #564, Slice 4 in #570, Slice
    5 in #575 and Slice 6 in #577, leaving slice 7, and alias merging/
    saved-reference linkage stay open) and Phase 4 Project
    Identity & Versions remains `not started` because plugin inventory is not
    the project-identity spine; a merge alone is not owner acceptance.
  - PP-4 Slice 3 Windows read-only source adapter: #564
    `b7a0ebc3b30f913d1268373e3925468b3bfcc684`
    (`feat(plugin-inventory): implement PP-4 Slice 3 Windows read-only source adapter`)
    adds `crates/plugin-inventory/src/native.rs`,
    `src/native/{known_folders,registry,env,fs}.rs` (Windows Known Folder/
    allowlisted read-only registry/`CLAP_PATH`/handle-relative filesystem
    source adapter behind Slice 2 injected ports; non-Windows fixed
    unavailable adapter), `src/native/tests.rs`, `tests/windows_sources.rs`,
    updated `tests/policy.rs` static boundary checks, target-gated exact
    `windows-sys` features and Cargo updates, a `fruitboard-plugin-inventory`
    Clippy/test step in the `rust-portable` Foundation job with
    `DEVELOPMENT.md` row 570 and `ci-policy` test, and
    `docs/review/plugin-explorer-mvp-slice3-registry-allowlist-20261217.md`
    plus ADR-010/decisions-record references. Source queries share one
    worker-start 60-second monotonic deadline with cancellation checks
    before/between queries and inherited by traversal (Dots comment
    7804031157 addressed in final code with injected-port/fake-clock tests).
    No migration is added; adapter is inactive in desktop app, storage,
    commands and UI; candidate plugin binaries are never opened/loaded/
    validated for content; alias merging and saved-reference linkage remain
    open; no issue closed. Status neutral: Phase 3 remains `accepted` with
    backlog (slices 4-7 remained pending at #564; Slice 4 has since merged in
    #570, Slice 5 in #575 and Slice 6 in #577, leaving slice 7: synthetic
    installed-device qualification and MVP closure) and Phase 4
    remains `not started` (plugin inventory is not the
    project-identity spine); a merge alone is not owner acceptance.
  - PP-4 Slice 4 device-local inventory storage: #570
    `b839827d8828b307eda3052b9573d420f1ee1dbc`
    (`feat(plugin-inventory): implement PP-4 Slice 4 device-local inventory storage`)
    adds `crates/storage-sqlite/migrations/027_plugin_inventory.sql`
    (five strict additive device-local `plugin_inventory_state`/`root`/
    `refresh`/`artifact`/`class` tables, fixed value checks and explicit query
    indexes), `crates/storage-sqlite/src/plugin_inventory/{mod,refresh,query,tests}.rs`
    (complete-only generation-fenced transactional commits; non-authoritative
    outcomes return `NotCommitted` without writing and have separately fenced
    outcome history; user-folder add/remove and clear/reset semantics with
    generation advance on add/remove/clear; bounded path-free read models with
    100-item page cap, limit+1 continuation, format/presence filters before
    paging, serialized page ceiling, generation/shape-bound opaque cursors,
    indexed class-UID lookup, duplicate UID preservation and
    missing-only-on-authoritative-present-root behavior), `lib.rs` exports and
    the `migrations.rs` 027 ledger entry, and updates `DATA_MODEL.md` with the
    additive tables, sync exclusion, complete-only semantics and saved-
    reference `read_plugin_explorer` query-plan audit (no new saved-reference
    index justified; semantics unchanged). It is storage-only and inactive in
    apps: no desktop command, UI, scanner wiring, parser, registry access,
    binary open/load, sync projection or saved-reference linkage; alias
    merging and saved-reference matching remain undecided; no issue is closed.
    Dots comment 7813034704 findings were addressed in the final merged state:
    migration 027 now follows landed 025/026 in the ledger and adding a
    user-folder advances generation in the same transaction with a regression
    test preserving published inventory; final head `65a417a8`, checks 15/15
    green. Status neutral: Phase 3 remains `accepted` with backlog (PP-4
    slices 1-4 merged; Slice 5 has since merged in #575 and Slice 6 in #577,
    leaving slice 7: synthetic installed-device qualification and MVP closure)
    and Phase 4
    remains `not started` (plugin inventory storage is not the
    project-identity spine); a merge alone is not owner acceptance.
  - PP-4 Slice 5 native commands and worker: #575
    `2076cef3e72d6f510fc553b6856ce2e11e3c6680`
    (`feat(plugin-inventory): implement PP-4 Slice 5 native commands and worker`)
    adds `apps/desktop/src-tauri/src/foundation/plugin_inventory.rs` with
    `request.rs`/`projection.rs`/`host.rs`/`tests.rs`, permissions
    `plugin-inventory.toml` and exact `capabilities/main.json` entries,
    `SafeDiagnostic` redaction/fixed `plugin_inventory_*` diagnostics,
    optional `fruitboard-plugin-inventory` dependency behind explicit
    default-off `plugin-inventory` feature, command registration/shutdown,
    feature-enabled tests/Clippy in the existing `windows-foundation` job and
    boundary/CI/workspace policy tests. Six typed commands
    (`get_plugin_inventory`, `refresh_plugin_inventory`,
    `cancel_plugin_inventory_refresh`, `clear_plugin_inventory`,
    `add_plugin_search_folder`, `remove_plugin_search_folder`) are registered
    by default but return fixed `unavailable`/`plugin_inventory_disabled`
    envelopes without linking the adapter unless the feature is enabled;
    strict decoders reject unknown fields, paths, registry values, extensions,
    oversize payloads, non-opaque IDs/cursors and wrong schema versions before
    I/O; one bounded worker provides cooperative cancellation, shared
    60-second deadline, stale-generation fencing/state-lock publication,
    releases SQLite during filesystem I/O, native-only path/opened-identity
    handling and a Rust folder picker on a blocking thread; successful
    payloads contain only opaque IDs/cursors, fixed enums/flags, bounded
    display fields, counts and source kinds; six scoped permissions add no
    broad dialog/fs/shell/sql/process/opener renderer capability. Addresses
    #570 review follow-ups M1 (class pages chunked with 512 KiB item budget
    within 1 MiB ceiling), M2 (user-folder canonicalization at storage) and
    M3 (deduplicated-root identity/nested-path contract); L4-L7/N8/N9 remain
    follow-ups. No new migration (latest stays 028), no Slice 6 UI at that
    baseline (Slice 6 later merged in #577), no sync/alias/saved-reference
    linkage; final head `79fab437`, checks 15/15
    green; closes no issue. Status neutral: Phase 3 remains `accepted` with
    backlog (PP-4 slices 1-5 merged; slices 6-7 were pending at that baseline;
    Slice 6 later merged in #577 leaving slice 7: synthetic installed-device
    qualification and MVP closure) and Phase 4
    remains `not started` (native commands/worker are not the
    project-identity spine); a merge alone is not owner acceptance.
- **Accepted (2026-12-16 owner decisions, recorded here):**
  - **RM-2 scope and Phase 3 exit: ACCEPTED** with corrected generic-parser
    framing (generic event walker + era detection, fail soft on unknown
    builds). The generic-parser contract is the exit criterion; the three
    exact builds remain verified evidence only.
  - **RM-2 deferrals: DECIDED to the Phase 3 backlog**, as follow-up slices
    one field at a time with preregistered genuine fixtures. They are tracked
    backlog slices - not hidden and not moved to Phase 13. The 2026-12-16
    mapping is:

    | Deferred item | Where it fits today | Decided home |
    | --- | --- | --- |
    | Additional era support (25.2.4.5242 / 26.1.1.5547 representatives, older eras, PP-2) | Parser fields; no later roadmap phase owns parser fields except Phase 13 catch-all; PP-3 recommends field-backed slices tied to Phase 3 | Phase 3 backlog, one field-backed era slice at a time with preregistered fixtures |
    | Broader sample resolution (PP-5: placeholders, external folders, cloud, persistence) | Phase 3 sample boundary ADR-007/008; no later phase owns parser fields except Phase 13 | Phase 3 backlog, separate field-backed slice(s) with grants/review |
    | Richer arrangements/duration | Phase 3 item 3; parser fields | Phase 3 backlog, one field-backed slice at a time |
    | MIDI | Phase 3 item 4; parser fields | Phase 3 backlog, one field-backed slice at a time |
    | Automation targets/curves (and placement) | Phase 3 item 4; automation counts delivered #427/#429/#453 | Phase 3 backlog, one field-backed slice at a time |
    | Mixer effects/routing/nested plugins | Phase 3 item 5; ordinary mixer records delivered #299/#301/#305 | Phase 3 backlog, one field-backed slice at a time; plugin state stays opaque |

  - **RM-3 budgets: ACCEPTED as targets for future validation, NOT
    certification.** Accepted targets: native Explorer 200 ms p95; worker
    1,000 ms through 25 MB and 3,000 ms at 64 MiB; supervised parse 2,000 ms;
    128 MiB per worker/parser; installed startup 1,500 ms; Explorer invoke
    300 ms; refresh 500 ms; mixer refresh 100 ms; whole-app memory 512/384 MiB
    steady and 768/512 MiB during analysis. Current measurements are
    characterization only; the all-process quiet guard failed, so certification
    is explicitly not claimed.
  - **Budget list flagged incomplete by owner:** additional budget items are
    proposed in section 7; candidate targets there are proposals only
    (`[OWNER DECISION PENDING]`), not accepted.
- **RM-5 first-run guided setup - DECIDED 2026-12-16:** on first launch the
  app does **not** open ready to use; it presents an introductory
  step-by-step guided setup flow where the user configures folders, paths,
  and the scanner, and those settings persist across later opens. This is a
  recorded product decision; the guided-setup implementation is future
  work. PR #597 (`6aebb3a3`, merged 2026-12-18 21:19 BRT) has since put
  `scan-console` into the default desktop build
  (`default = ["scan-console"]`), so scanning is active in standard
  builds while the guided setup flow itself remains unimplemented and
  `analysis-jobs`/`plugin-inventory` stay opt-in.
- **RM-6 decision (2026-12-16; license recorded on main via PR #538):**
  - **License - DECIDED: PolyForm Noncommercial 1.0.0.** The owner approved
    this suggestion. Public code; nobody may monetize it (no selling, no use
    in a paid application). Note honestly: with this restriction the project
    is **source-available rather than open source in the strict OSI sense**
    (OSI open source allows commercial use); GPL would not satisfy the owner
    because GPL allows selling.
  - **PyFLP - DECIDED:** PyFLP and `pyflp-community` remain test-time oracles
    only and never ship in installers.
  - **License record merged (2026-12-16, 13:53 BRT):** PR #538
    `54df8bda621a23b57eed5524f7cf9a7283de436d`
    (`docs: record PolyForm Noncommercial 1.0.0 license`) merged docs-only. It
    adds the canonical `LICENSE` file verbatim from the PolyForm Project's
    official source, updates `LICENSE_INTENT.md` (permitted/forbidden use,
    PyFLP test-time-oracle-only, pending P0-C review), and aligns `ROADMAP.md`
    Phase 3 license wording. The RM-6 license decision is now on `main`; no
    code, quota, budget, plan, or acceptance wording changed. A merge alone is
    not owner acceptance: Phase 3 acceptance stands as recorded (accepted with
    backlog). **Parser license-wording update merged (2026-12-16, 19:56 BRT):**
    PR #553 `1860d2b0d28dfc8e5a96a88a4725a66a2ec5a9b7`
    (`docs: update stale parser license wording`) updates the stale license
    wording in `FLP_PARSER.md` and ADR-002 to the RM-6 decision above
    (docs-only; P0-C legal review remains pending). Phase 3 status is
    unchanged.
  - **P0-C legal review remains pending** (`[OWNER DECISION PENDING]`) before
    any public binary or installer is distributed.
  - **PP-1 - DECIDED (2026-12-16):** follow Gabumon's opinion (same as the doc
    recommendation) - keep the flag off until genuine era representative saves
    and GUI expectations exist, then make promotion an **explicit versioned
    capability with a written per-era checklist** rather than an environment
    variable.
  - **PP-2 - DECIDED (2026-12-16; older-FL scope decided 11:44-11:46 BRT
    voice call; era labels clarified same day):** follow the doc
    recommendation - do not guess pre-11.5 encoding; **collect the two era
    representatives (25.2.4.5242, 26.1.1.5547) before promoting their eras**.
    **Older FL versions matter:** era coverage investment for older FL
    versions is approved. **Era-label clarification (Section 8, C7):** the
    inventory/clarification record behind this note says Gui's real projects
    use FL20 and FL21 and **no FL22/FL23 saves exist** - Image-Line skipped
    those numbers (21 -> 2024), and projects from that period are FL21 saves;
    PR #545 records the older 11:44 BRT wording "FL20, FL21, FL22, FL23 in
    use" with FL20-23 coverage approved (`owner-open-questions-20261215.md:1159`;
    `owner-decisions-20261216.md:245-248`), while PR #556 D4 (2026-12-16
    20:28 BRT) records "FL 22/FL 23 remain FL 21 saves; no fabricated slots"
    and no FL22/FL23 fixture slot is invented. **Saved-version recheck
    recorded by #557 (`f4921ddf`, 2026-12-17 06:51 BRT) section 5:** the
    2,938-file inventory was checked by exact saved-version event; zero
    FL 22/FL 23 saves exist, zero `25.2.4.5242` saves (455 FL 2025-family
    saves all `25.1.3.4922`), and zero `26.1.1.5547` saves (289 FL 2026-family
    saves all `26.1.0.5530`). D4 matching-build acquisition/install is NOT
    authorized, both pending representatives stay uncollected, FL 20/FL 21
    stay unpromoted pending D3 GUI-expectation equivalence (OPEN), and the
    era inventory 2026-12-16 remains **2,938 owner `.flp` files, FL21 853**
    (inventory thread `mcp:2ecbebc9`). His old `.flp` files can serve as
    fixtures; parser tests need only the file, no old FL install; he will
    **NOT** install old FL versions.
  - **PP-3 - DECIDED (2026-12-16; slice order decided 11:47 BRT voice
    call):** follow the doc recommendation - tie to the Phase 3 exit decision
    (already taken in RM-2: deferrals stay as Phase 3 backlog slices) and
    **pick one field-backed slice at a time with preregistered genuine
    fixtures** rather than bundling several unqualified layouts. **Slice order
    is the order listed in the PP-3 question:** (1) automation
    targets/curves/placement, (2) MIDI summaries, (3) mixer
    effects/routing/nested plugins, (4) richer arrangements/duration, (5)
    generator names for other eras; the order does not matter to him. **Slice-1
    automation targets/curves/placement spec/fixture preregistration merged
    2026-12-16 (16:43 BRT) via PR #547**
    `d3bcd4cae47bd01a4ce7f6ef55f78324764f5482`: adds
    `docs/review/automation-targets-curves-placement/README.md`,
    `fixture-plan.md`, and a preregistration section in
    `fixtures/parser-corpus/manifest.md` (spec-only; no parser implementation,
    no new FLP bytes, no fixture approval; automation fixtures still needed).
    **Slice-2
    MIDI summaries spec/fixture preregistration merged 2026-12-16 (15:54 BRT)
    via PR #548** `656bdbb596fb339e8095fbb9b415b21c4a71fccb`: adds
    `docs/review/midi-summaries/README.md`, `fixture-plan.md`, and a
    preregistration section in `fixtures/parser-corpus/manifest.md`
    (spec-only; no parser implementation, no new FLP bytes, no fixture
    approval; MIDI fixtures still needed). **Slice-3 mixer
    effects/routing/nested plugins spec/fixture preregistration merged
    2026-12-16 (16:17 BRT) via PR #550**
    `4b4df4bc20deb149acaf68582102847770112aa2`: adds
    `docs/review/mixer-effects-routing-nested-plugins/README.md`,
    `fixture-plan.md`, and a preregistration section in
    `fixtures/parser-corpus/manifest.md` (spec-only; no parser implementation,
    no new FLP bytes, no fixture approval; mixer fixtures still needed).
    **Slice-4
    spec/fixture preregistration merged 2026-12-16 (15:27 BRT) via PR #551**
    `3ba27e0319d59721c7c9192a4e122c3b6dabfb96`: adds
    `docs/review/richer-arrangements-duration/README.md`, `fixture-plan.md`,
    and a preregistration section in `fixtures/parser-corpus/manifest.md`
    (spec-only; no parser implementation, no new FLP bytes, no fixture
    approval; multi-arrangement and era fixtures still needed). **Slice-5
    generator names spec/fixture preregistration merged 2026-12-16
    (19:06 BRT) via PR #552**
    `c4830299e09f04ef0d042b80e84d8cc7e4c5af9d`: adds
    `docs/review/generator-names/README.md`, `fixture-plan.md`, and a
    preregistration section in `fixtures/parser-corpus/manifest.md`
    (spec-only; no parser implementation, no new FLP bytes, no fixture
    approval; generator-name era fixtures still needed). **Slice-6 era-support
    scope proposal merged 2026-12-16 (21:54 BRT) via PR #556**
    `3e74e5ed55d63d0fded61092c0939f735f377e41`: adds
    `docs/review/pp3-slice-6-scope-proposal.md` (scope proposal only: era
    support for slice 6; sample resolution deferred to separate later slices
    under PP-5; records owner decisions D1-D7 at 20:28 BRT; D3 GUI-expectation
    equivalence still open; D5 first promotion set deferred until fixture
    gates pass; no parser implementation, no new fixture approval, no era
    promotion, no sample-resolution grant, no Phase 3 acceptance). **Slice-6
    era-profile promotion design and fixture preregistration merged 2026-12-17
    (06:51 BRT) via PR #557**
    `f4921ddfd4e2c3f65bb39e2e86edf598b46fff7b`: adds
    `docs/review/pp3-slice-6-era-support-design.md` (design/preregistration
    only: `era-profile-promotion-v1` contract, C1-C14 checklist, all era
    profiles unpromoted, PP-1/PP-2 fixture requirements, Dots audit correction
    on `extracted` numeric/text provenance; D3 GUI-expectation equivalence for
    FL 20/FL 21 remains OPEN with options A/B/C; D5 first promotion set
    pending fixture gates; D4 collection check finds zero `25.2.4.5242` and
    zero `26.1.1.5547` saves among the 2,938 owner files, matching-build
    acquisition/install NOT authorized, both representatives uncollected; no
    parser implementation, fixture approval, era promotion, experimental-flag
    change, sample-resolution grant, or Phase 3 acceptance). Phase 3 status
    is unchanged.
  - **PP-4 - DECIDED (2026-12-16):** the owner wants **installed-plugin
    discovery**. This **overrides** the doc recommendation to keep exact
    saved-reference groups. Constraints that still stand: `SECURITY.md`
    forbids loading VST/native DLLs, so discovery must be **inventory-based
    without loading binaries**, and it needs a separately reviewed
    normalization/inventory design. **Alias merging was NOT decided** (he
    asked for installed discovery, not canonical alias merging). **Design
    record merged 2026-12-16 (14:57 BRT) via PR #544**
    `51f298586527ed8a3aed2be9d9d974a01e3cad77`:
    `docs/review/installed-plugin-inventory-design-20261216.md` is a
    design-only packet (no implementation, schema, or UI); its open questions,
    including alias merging and saved-reference linkage, remain undecided and
    are not owner acceptance. **MVP implementation plan merged 2026-12-16
    (22:50 BRT) via PR #555**
    `19398bdb362471231f63d18416a6f183029c8cfb`:
    `docs/review/plugin-explorer-mvp-implementation-plan-20261216.md` is a
    docs-only draft implementation plan for owner review (seven slices, ten
    Astra-delegated v1 decisions in Section 6; no implementation or fixture
    approval, and no existing-doc rewrite; alias merging and saved-reference
    matching remain undecided). It closes no issue. **Slice 1 prerequisite
    records and Slice 2 pure policy crate merged 2026-12-17 (07:19 BRT) via
    PR #559** `c2e6307c07ea08c451f40c6cbeaafe74086edb72`: adds
    `docs/adr/010-installed-plugin-inventory-boundary.md` (Accepted
    2026-12-16, PP-4),
    `docs/review/plugin-explorer-mvp-decisions-20261216.md` (ten delegated
    decisions carried into the implementation contract without reopening),
    the ADR index row, and the pure platform-independent
    `crates/plugin-inventory/` `fruitboard-plugin-inventory` crate (fixed
    vocabulary, budgets, injected ports, bounded metadata-only traversal,
    bounded in-house JSON5 `moduleinfo.json` parser, normalization, tests;
    workspace/Cargo.lock; zero package dependencies). No OS adapter, storage
    schema, native command, sync projection, telemetry or UI is activated;
    binaries are never opened/loaded/validated/executed; no issue closed;
    alias merging and saved-reference linkage remain undecided. Phase 3
    remains accepted with backlog; Phase 4 remains `not started` (not the
    project-identity spine); a merge alone is not owner acceptance. **Slice 3
    Windows read-only source adapter merged 2026-12-17 (12:41 BRT) via
    PR #564** `b7a0ebc3b30f913d1268373e3925468b3bfcc684`: adds Windows Known
    Folder/registry/`CLAP_PATH`/handle-relative filesystem source adapter
    behind Slice 2 injected ports, injected-port/synthetic Windows tests,
    policy checks, target-gated `windows-sys` features/Cargo updates,
    `rust-portable` CI and `DEVELOPMENT.md` row 570, and Slice 3 registry
    allowlist record + ADR-010/decisions references; shares one worker-start
    60-second monotonic deadline/cancellation across source resolution and
    traversal (Dots comment addressed); no migration; adapter inactive in
    desktop app/storage/commands/UI; binaries never opened/loaded/validated
    for content; closes no issue; alias merging/saved-reference linkage open.
    **Slice 4 device-local inventory storage merged 2026-12-17 (18:57 BRT) via
    PR #570** `b839827d8828b307eda3052b9573d420f1ee1dbc`: adds migration 027
    with five strict device-local `plugin_inventory_*` tables and explicit
    query indexes, complete-only generation-fenced commits and fenced
    non-authoritative outcome history, user-folder add/remove/clear/reset
    semantics (add advances generation), bounded path-free query pages/cursors
    and saved-reference query-plan audit; storage-only/inactive in apps (no
    command, UI, scanner, parser, registry, binary open/load, sync or
    saved-reference linkage); final head `65a417a8`, checks 15/15 green; Dots
    comment 7813034704 addressed via landed 025/026 ledger order and
    add-folder generation advance with regression test; closes no issue;
    alias merging and saved-reference linkage remain undecided. **Slice 5
    native commands and worker merged 2026-12-17 (21:55 BRT) via PR #575**
    `2076cef3e72d6f510fc553b6856ce2e11e3c6680`: adds six typed
    default-registered Tauri commands with fixed
    `unavailable`/`plugin_inventory_disabled` envelopes unless the explicit
    default-off `plugin-inventory` feature is enabled, strict request decoding,
    one bounded refresh worker (cooperative cancellation, 60-second deadline,
    stale-generation fencing/state-lock publication, SQLite released during
    I/O), native-only paths/Rust folder picker, opaque path-free projections,
    six scoped permissions/exact capability entries, SafeDiagnostic redaction
    and fixed diagnostics, feature-enabled CI tests/Clippy in existing
    `windows-foundation` job; addresses #570 review M1-M3 and leaves
    L4-L7/N8/N9 follow-ups; no new migration, no Slice 6 UI at that baseline
    (Slice 6 later merged in #577), no
    sync/alias/saved-reference linkage; final head `79fab437`, checks 15/15
    green; closes no issue. Phase 3 remains accepted with backlog (PP-4
    slices 1-5 merged; Slice 6 later merged in #577 leaving slice 7: synthetic
    installed-device qualification and MVP closure); Phase 4 remains
    `not started` (not the project-identity spine); a merge alone is not owner
    acceptance. Phase 3 status is unchanged. **Slice 6 device-local inventory
    view merged 2026-12-18 (01:16 BRT) via PR #577**
    `8634b1409bc5deea871b158a5e6dd85eac1e89de`: adds the device-local plugin
    inventory view alongside saved plugin references in the existing Plugins
    UI (`InstalledPluginsPanel.tsx`, `installedPlugins.ts`, contracts/native/
    fake and component/accessibility tests, `LibraryPage.tsx` integration and
    styles) with strict inventory command decoding, native adapter
    methods/deterministic fake, source disclosure, refresh/cancel, fixed
    filters, bounded artifact/class paging, native-picker folder management,
    inline clear confirmation and inert untrusted text; inventory stays
    independent of saved references (no matching/aliasing); no migration and
    no docs/ADR update (deferred to slice 7); closes no issue, related to #399
    still open; final head `03b4e39d`, checks 15/15 green; merged PR body
    retains draft/pending-check wording. Phase 3 remains accepted with backlog
    (PP-4 slices 1-6 merged; slice 7 pending at that baseline; Slice 7 docs
    closure later merged via #588); Phase 4 remains `not started`
    (not the project-identity spine); a merge alone is not owner acceptance.
    **Slice 7 synthetic installed-device qualification and MVP closure docs
    merged 2026-12-18 (10:24 BRT) via PR #588**
    `1839a9295727c9ad045df1ba0110e2b0a4ae1b6e`: docs-only closure adding
    the `Installed plugin inventory` section to `ARCHITECTURE.md` and
    `docs/review/plugin-explorer-mvp/README.md` (no product code, migration,
    ADR status or ROADMAP gate change; final head `31f857bf`, checks 15/15
    green; closes no issue). Records synthetic installed-device qualification
    from unchanged Slice 6 baseline `8634b140` (fresh
    `com.fruitboard.pp4review.slice7` profile at schema 28, synthetic
    VST3/VST2/CLAP placeholders and storage-helper complete refresh; the app's
    `Refresh inventory` action was never invoked on real plugin folders,
    registry or `CLAP_PATH`). Qualification open limits recorded in the doc:
    missing `synthetic-ui-accessibility-tree.txt` capture leaves installed
    renderer/accessibility-tree path-freeness PARTIAL, 200% forced WebView2
    scale (`--force-device-scale-factor=2`) has right-edge clipping (PARTIAL),
    installed axe reports zero violations with 1 incomplete `color-contrast`
    result across eight nodes (PARTIAL), actual downgrade to a pre-feature
    binary was NOT RUN, and performance qualification remains NOT RUN (Phase 3
    item 9); saved plugin references and installed inventory remain separate
    models with alias merging and saved-reference identity undecided, and the
    doc explicitly states no ROADMAP phase gate is marked complete. Phase 3
    remains `accepted` with backlog; Phase 4 remains `not started`; no owner
    acceptance is recorded.
  - **PP-5 - DECIDED (2026-12-16):** follow the doc recommendation (and
    Gabumon's opinion, same) - keep sample reports **ephemeral and
    non-authoritative**; require a separate explicit grant and design review
    for each expansion; do not claim FL Studio's resolver semantics.
  - **PP-6 - DECIDED (2026-12-16):** follow the doc recommendation - define
    one shared **status/provenance/confidence contract** and show it wherever
    a value is shown; keep manual data visually distinct from extracted and
    **never put an extracted seal on an inference**. Block 7 (Parser) is now
    complete.
- **Missing/blocking:** Phase 3 backlog slices open (PP-3 slice-6 D3
  GUI-expectation equivalence for FL20/FL21 open; `25.2.4.5242` and
  `26.1.1.5547` representatives uncollected, matching-build
  acquisition/install not authorized; PP-4 implementation partial: slices 1-7
  merged (policy crate + Windows read-only source adapter + device-local
  inventory storage/query indexes with migration 027 + native Tauri
  commands/worker feature-gated default-disabled + slice 6 device-local
  inventory view in existing Plugins UI + slice 7 docs-only synthetic
  installed-device qualification and `ARCHITECTURE.md` boundary note via #588
  with documented open limits: missing installed accessibility-tree path
  capture, 200% right-edge clipping, incomplete installed axe contrast on eight
  nodes, pre-feature binary downgrade not run, no real-folder installed
  refresh, performance qualification item 9 not run and no owner acceptance of
  closure; inventory remains separate from saved references, no matching/
  aliasing), alias merging/saved-reference linkage open); RM-6 license is recorded
  on main via merged PR #538 `54df8bda` (LICENSE/LICENSE_INTENT/ROADMAP docs),
  and P0-C legal review remains pending before any public binary/installer;
  RM-5 first-run guided setup implementation pending; quiet-host resource
  evidence remains characterization (#259/#306 open); #399, #324, #366 open.
  PR #545 (`6c877538`) applied the 2026-12-16 owner-decision annotations
  across repository docs (central record, owner questions, ROADMAP phase
  renumbering, DEVELOPMENT RM-9, phase checkpoints); some historical wording
  remains as annotated record (the ADR-002/FLP_PARSER license lines were
  later updated by PR #553 `1860d2b0`, and the earlier Phase 2 range wording
  was later clarified by PR #554 `8c18ec0a`).
- **Next checkpoint:** Phase 3 exit accepted with backlog; the new dedicated
  performance phase is decided after Phase 6/before current Phase 7; the next
  accepted milestone choice remains with RM-1 (`[OWNER DECISION PENDING]`).

### Phase 4 - Project Identity & Versions (`not started`)

- **Prior re-verification (2026-12-20 at 94ea4f99):** PR #637 adds a
  Windows chooser for the installed FL Studio version used to open a project,
  and migration 031 remembers the last successful choice. That preference
  does not implement candidate matching, project identity, grouping,
  merge/split, or project version history. The Phase 4 identity/grouping scope
  and logical project table remain absent, with no Phase 4 checkpoint or owner
  acceptance; status remains not started.
- **Current re-verification (2026-12-20 at 6be1fee3):** PR #639 grants the
  main window the scoped permission needed for the existing installed-version
  chooser from #637 to run. Migration 031 stores the selected launch version;
  no candidate matching, project identity, grouping, merge/split, or version
  history exists. No Phase 4 checkpoint or owner acceptance is recorded; status
  remains `not started`.

- **Done:** none. No Phase 4 issues or PRs exist; migrations 001-028 contain no
  logical `project` table (PR #567 migration 025 adds journal history only,
  PR #566 migration 026 adds project-note revision history only, PR #570
  migration 027 adds device-local plugin-inventory storage only, PR #574
  migration 028 adds project-note rich formatting only, and
  PR #559/#564/#570/#575 add plugin-inventory work only). Migration 017 states the
  logical `project` table
  "does not exist yet (Phase 4 grouping is still open)"
  (`crates/storage-sqlite/migrations/017_board_quick_fields.sql:3-8`); manual
  state is keyed by `project_file_id`.
- **Re-verification check (2026-12-17):** PR #559 (`c2e6307c`) adds the Phase 3
  PP-4 Slice 1 records and Slice 2 `fruitboard-plugin-inventory` policy crate,
  PR #564 (`b7a0ebc3`) adds the Slice 3 Windows read-only source adapter with
  no migration, PR #570 (`b839827d`) adds the Slice 4 device-local
  plugin-inventory storage with migration 027, PR #567 (`456306a6`) adds
  journal history with migration 025, PR #566 (`6b2ec12a`) adds project-note
  revision history with migration 026, PR #574 (`fa996644`) adds project-note
  rich formatting with migration 028, PR #575 (`2076cef3`) adds PP-4 Slice 5
  native commands/worker with no migration, PR #576 (`f9bac018`) is docs-only
  evidence, PR #578 (`7d3e0623`) is client app error-focus code/tests only
  with no migration, PR #577 (`8634b140`) adds client-only inventory view
  with no migration, PR #588 (`1839a929`) is docs-only PP-4 Slice 7 closure
  with no migration, PR #587 (`a35cfb4f`) and PR #590 (`758d6b2f`) are client
  Library accessibility fixes with no migration, and PR #569 (`763e5a38`) is a docs-only
  Phase 6 design specification with no migration; plugin inventory, journal
  history, note revisions/rich formatting, accessibility fixes and the design specification are not
  the project-identity spine. No Phase 4 issue/PR or logical `project` table
  exists; Phase 4 remains `not started`.
- **Accepted:** none. G1 minimal logical project spine is decided as Phase 8
  technical direction (P8-D1/P8-D2), not implemented.
- **Missing/blocking:** no Phase 4 issue set or checkpoint; G1 spine absent;
  owner next-milestone choice (RM-1) pending (`[OWNER DECISION PENDING]`).
- **Next checkpoint:** no Phase 4 checkpoint document exists; owner must
  choose the next milestone.

### Phase 5 - Project Management (`working-ahead`)

- **Current re-verification (2026-12-20 at 94ea4f99):** PR #626 closes out
  documentation for the FTS implementation in #594 and explicitly keeps
  Phase 5 owner acceptance separate. All four RM-10 additions are now on main
  (#567 journal deletion, #566 note revision history, #574 rich formatting,
  #594 FTS), superseding the earlier FTS-pending wording. PR #604 puts Board
  stage/progress controls directly on the card, closing the old one-click-edit
  source/test gap. PR #612 adds backup-now only, without retention, guided
  restore, or scheduling; #632 restores Board drag-and-drop. No Phase 5
  checkpoint acceptance or owner acceptance was found, so Phase 5 remains
  working-ahead.

- **Done:** PRs #465 `a4219df91ff40e111f9514f2d8ed92b1ad919017` (workflow v1),
  #469 `82a8883e06bf6d59c0238cf01c512e715be351a9` (move-anywhere/progress),
  #471 `ff1e552e42110921a0d00594ca26b52f1619fbf9` (stage config), #472
  `21013e612d6f1d3ef02fcdc7d260c2f34ce2504d` (quick fields/sort/filter), #473
  `22a6af740f0aa866cad9676a0efcf34935e20273` (bounded reads/freshness), #474
  `43f3bce257a906275f8efe520366a2e2423e69cc` (drag/drop), #475
  `1c867c6f183f287bd85a3d3b1512f1c06fbd0a1b` (note), #479
  `13def769760f121dc05166d9ef21339d3732bf5e`, #480
  `8905398a4f2a7afc801582132c8c4d70dc63cd2c` (journal), #481
  `5fc5acdcb1ae1774bd4ef0b67b4926c0ea63c133` (tasks), #482
  `3f4c502f58c0609e8f677d94488996fbbb130609` (activity timeline), #483
  `8b6671f7a36b91e15b225b9b5e45af3bb1925e2d` (backup/recovery checkpoint),
  #496 `a04f0d97e9a3cff99168b88ee3d345fa0fee10bd` (English stage migration
  019), #521 `c2a9cfce91559b52bde876f6307a50751da06473` (refreshed checkpoint),
  #529 `6e53cf9ad2c3057d50965e5b3577cd989ec1d196` (desktop accepts null to
  clear progress; no UI change), #539
  `35ce6c058c1155187477f2a8d841b54c3cac2a99` (docs-only notes/journal
  improvement plan; no code, migration, or dependency change), and #563
  `be2b6bab359291619253676006d556adb859018e` (docs-only plan update: NQ-1
  through NQ-13 settled by delegation on 2026-12-17; no code, migration,
  dependency, command, permission, UI, other existing-doc rewrite or
  acceptance change), and #567
  `456306a67b99306435a529762f89d0057b7ece3d` (Phase 5 notes slice 1 journal
  deletion/history implementation: storage migration 025, desktop commands,
  Board history UI, tests, CI and docs; no owner phase acceptance), and #566
  `6b2ec12ae92bdea85fdbde8e159133d4e97474c1` (Phase 5 notes slice 2
  project-note revision history implementation: storage migration 026,
  desktop commands, Board/Project Detail history UI, tests, CI and docs; no
  owner phase acceptance), and #574
  `fa9966443ed521110585ec862601a62235c5f11e` (Phase 5 notes slice 3
  rich formatting implementation: storage migration 028, document v2
  subset/escape and plain-text derivation, Board formatting toolbar and safe
  preview, shared rendering, tests, CI and docs; no FTS/search, sync or Phase
  4 rekey; no owner phase acceptance), and #573
  `db9aece1cf3f4b721f69e6ab49517a8bb5ff05b7` (Phase 5 checkpoint gap #4
  full-store Board/Library filter implementation: rating, priority,
  disposition, query expressions, all/any tags, filtered counts before the
  100-card lane cap, Board filter preservation across in-app navigation,
  Library creation-date ranges/sorts, code/tests plus checkpoint-doc
  annotation; no migration; album/genre controls disabled until storage/data
  exists; no owner phase acceptance).
- **Accepted:** **RM-10 NOT ACCEPTED as-is (owner decision 2026-12-16).** The
  Phase 5 shipped slices (project note, journal, tasks, activity timeline,
  quick fields, drag-and-drop) are not accepted with their v1 limits: the
  owner says the notes need improvement and the whole thing feels incomplete.
  Acceptance is **held until the notes work lands**. Tasks, timeline, quick
  fields, and drag-and-drop were not objected to, but acceptance is held with
  the notes work. The Phase 5 checkpoint refresh
  (`phase5-checkpoint-refresh-20261215.md`, merged via #521) remains a
  "Refreshed verification checkpoint for owner review".
- **Pulled into scope now (RM-10):**
  1. rich formatting in notes (not plain-text only) - implemented by merged
     PR #574 (below), without owner acceptance;
  2. full-text search inside notes - pending (slice 4);
  3. revision/version history for notes - implemented by merged PR #566
     (below), without owner acceptance;
  4. journal entry delete (not possible at the 2026-12-16 decision) -
     implemented by merged PR #567 (below), without owner acceptance.
- **Improvement plan merged/updated (docs-only):** PR #539
  `35ce6c058c1155187477f2a8d841b54c3cac2a99` merged
  `docs/review/phase-5-notes-improvement-plan.md` as a draft plan with owner
  questions flagged. PR #563
  `be2b6bab359291619253676006d556adb859018e` updated that same document only,
  settling **NQ-1 through NQ-13 by delegation on 2026-12-17** (Gui delegated
  the follow-up decisions to Astra; section 6 preserves every question and
  section 7 records the answers). Selected choices:
  - **Formatting NQ-1..NQ-3:** F1 - edit a Markdown subset in a textarea
    with keyboard-accessible toolbar and formatted preview; support
    paragraphs, line breaks, one section heading level (`##`), bold, italic
    and flat bulleted/numbered lists; all other syntax including links, bare
    URLs, images and HTML stays literal text (no active links, code, quotes,
    nested lists or checklists); escape v1 text on upgrade. Scope is the main
    project-note body only (journals, task text and release notes stay plain
    text); keep the separate plain title with its 200-character limit, saved
    and restored with the body.
  - **Search NQ-4..NQ-6:** S2 - rebuildable local FTS5 index of current saved
    project-note title and visible body text, excluding syntax, drafts,
    cleared notes, old revisions, journals, tasks, releases and other
    metadata; update atomically on save/clear/restore. Add a notes search mode
    in Library for the selected root and current active or Archive view,
    searching all eligible notes before paging and opening a result at the
    note in Project Detail. Use word/prefix matches for every term in any
    order with `unicode61` case folding and `remove_diacritics 2`, no query
    operators, BM25 rank with stable file ID ties, and a short plain-text
    excerpt with text-range highlight readable without color.
  - **Revisions NQ-7..NQ-9:** R1 - full snapshots retained indefinitely for
    the life of the owning project file with no automatic age/count/size
    pruning; record every changed save including formatting-only changes, skip
    identical saves, and page reads so every version stays reachable. Offer a
    dated read-only history list, preview and restore-as-new-revision
    (comparison deferred); a blank save after a populated note appends a
    cleared state that removes the search hit and keeps history accessible
    from the empty editor; restoring v1 text uses literal text in v2 and an
    unchanged restore is a no-op. Check the base revision now for note saves,
    clears and restores; keep a clear revision to distinguish cleared from
    never-saved; on mismatch reject atomically, keep the draft as a local copy
    in the editor, show the latest saved version, and let the user reload or
    reapply and save without silently retrying.
  - **Journal deletion NQ-10..NQ-12:** J3 - keep deleted entries and their
    revisions in a separate section of journal history until the user
    restores or removes them; restore preserves journal date and retained
    revisions. Allow removing an individual older revision without renumbering
    or changing the current snapshot; to remove the last saved text, purge the
    deleted entry and all remaining revisions together. Both history removals
    apply only to the active database with no undo; earlier backups stay
    intact and can bring removed text back on restore. Use separate
    two-stage prompts with the backup warning. Use two-step inline
    confirmation for deletion and each history removal: focus cancel first;
    cancel returns focus to the trigger; success focuses the next available
    entry or list heading; announce success/failure in a persistent live
    region and keep failed actions retryable; restore is available until
    purge with no timed undo. Remove the entry from the merged timeline and
    active totals on delete, restore it at its journal date, and emit no
    journal activity events for create, edit, delete, history removal or
    restore.
  - **Delivery order NQ-13:** journal deletion, project-note revisions, rich
    formatting, then full-text search; deletion can ship independently.
  The #563 plan update itself remained docs-only: no code, migration,
  dependency, command, permission, UI, migration number, implementation start,
  merge, other existing-doc rewrite or phase acceptance; merge alone is not
  owner acceptance. Phase 5 acceptance remains held under RM-10 until the
  remaining notes work lands; see implementation progress next.
- **Notes implementation progress (2026-12-17):** PR #567 merged
  (`456306a67b99306435a529762f89d0057b7ece3d`, 2026-12-17 16:10 BRT; final
  head `6736a3dd`) implements **Phase 5 notes
  slice 1 - journal deletion/history** from plan NQ-10 J3, NQ-11 and NQ-12
  (code, storage migration 025, desktop commands, client UI, tests, CI and
  docs). Migration `025_journal_history.sql` adds nullable `deleted_at_ms` and
  the `journal_entry_project_deleted_occurred` index; storage adds
  `delete_journal_entry`, `restore_journal_entry`, `purge_journal_entry` and
  `remove_journal_revision`, with active and deleted sections each bounded at
  500 rows and exact totals, restore preserving journal date/stamps/body and
  retained revisions, current/active guards, conflict on editing deleted
  entries, and no journal `activity_event` rows. Desktop exposes the four new
  Board commands with schema version 1, fixed diagnostics, `board.toml`
  permissions and `main` capability entries. Board adds a separate journal
  history section with restore, revision history, remove-one-older-revision
  and purge controls using the exact plan prompts, two-step inline
  confirmation, cancel-focused-first/focus-return and persistent polite live
  region; Project Detail filters deleted entries from the merged timeline.
  `DATA_MODEL.md` and `docs/review/journal/README.md` are updated (the latter
  retains stale pre-merge status wording, C14). Dots's concurrency comment
  7809972100 was addressed in the final head by applying changes atomically to
  one latest JournalList state, discarding stale `getJournal` refreshes with a
  monotonic request-sequence guard, gating same-row restore/purge overlap and
  adding a controlled out-of-order regression test; PR checks were 15/15 green
  on the final head. It closes no issue. At that baseline this was one of four
  pulled-in notes improvements, and a merge alone is not owner acceptance:
  Phase 5 remained `working-ahead` with acceptance held under RM-10 while
  rich formatting, FTS inside notes and project-note revision history remained
  pending on main; note revision history has since landed via PR #566 (next
  bullet) and rich formatting via PR #574 (below).
- **Notes slice 2 progress (2026-12-17):** PR #566 merged
  (`6b2ec12ae92bdea85fdbde8e159133d4e97474c1`, 2026-12-17 18:04 BRT; final
  pre-merge head `5ceee7f8`) implements **Phase 5 notes slice 2 - project-note
  revision history** from plan NQ-7 R1, NQ-8 and NQ-9 (code, storage migration
  026, desktop commands, client UI, tests, CI and docs). Migration
  `026_project_note_revision.sql` adds the STRICT append-only
  `project_note_revision` table (unique per-file revision number, bounded
  title/body/plain_text, stored document_version), backfills each populated
  note as revision 1, retains every revision for the life of the owning file
  with no automatic pruning, and cascades on file deletion. Storage adds
  `revision_number`/`document_version` to `get_project_note` (never-saved 0
  versus a retained clear revision), `base_revision` checks in
  `set_project_note` and `restore_project_note_revision` (an identical save
  no-ops; changed and formatting-only saves append; a blank save appends a
  cleared snapshot and deletes the current row/search projection), and
  cursor-paged `get_project_note_history` with exact totals where the 500-row
  ceiling is per read only (a test pages through all revisions and restores
  revision 1 beyond the 500 most recent). Desktop adds the two
  history/restore commands, `baseRevision` on save, fixed
  `project_note_revision_conflict`/`unknown_project_note_revision`
  diagnostics and Board permissions/capability entries. Board and Project
  Detail expose dated read-only history, preview and
  restore-as-new-revision (comparison deferred, no delete/prune UI), older
  page loading, empty-editor history access and stale-draft/stale-restore
  protection with explicit reload/reapply (never silent retry).
  `DATA_MODEL.md`, the plan and `docs/review/project-note/README.md` are
  updated (the latter retains stale pre-merge status wording, C15). Dots's
  draft-preservation comment 7810004649 was fixed in `55edbef5` (restore
  preserves an unsaved draft with a keep/discard notice; restoring the
  current revision is a no-op) and Dots confirmed that protection; the
  migration-order finding was closed by rebasing onto #567 (025 at position
  25, 026 at 26) with an every-prefix upgrade test and a disposable
  025-to-026 validation, confirmed by Dots for `6fa72c8` from the CI migration
  job log. PR checks were 15/15 green on the final head; it closes no issue
  and produced no installed WebView2/NVDA capture (jsdom tests only). This is
  the second of four pulled-in notes improvements, and a merge alone is not
  owner acceptance: Phase 5 remains `working-ahead` with acceptance held
  under RM-10; at that baseline rich formatting (document v2) and FTS inside
  notes remained pending, and rich formatting has since landed via PR #574
  (next bullet), leaving FTS inside notes pending at that baseline; FTS has
  since landed via PR #594 (migration 030), completing all four pulled-in
  items without owner acceptance.
- **Notes slice 3 progress (2026-12-17):** PR #574 merged
  (`fa9966443ed521110585ec862601a62235c5f11e`, 2026-12-17 20:49 BRT; final
  head `e656647f`) implements **Phase 5 notes slice 3 - project-note rich
  formatting** from plan NQ-1 F1, NQ-2 and NQ-3 (code, storage migration 028,
  desktop bound updates, client UI, tests, CI and docs). Migration
  `028_project_note_rich_format.sql` rebuilds `project_note` and
  `project_note_revision` to allow `document_version IN (1, 2)` and v2 bounds
  (plain title <= 200, stored body <= 40,000, derived `plain_text` <= 40,202);
  existing populated v1 notes are escaped into literal v2 Markdown-subset text
  with visible text, `plain_text` and `updated_at_ms` preserved, gaining one
  v2 upgrade revision while every v1 snapshot stays untouched; cleared and
  never-saved notes get no upgrade revision; restoring a v1 snapshot converts
  literally to v2 and unchanged restores (including legacy cleared v1) are
  no-ops. `board.rs` adds the native document-v2 subset/parser and one
  version-aware `plain_text` routine: paragraphs and line breaks, one `##`
  heading level, same-line bold/italic without nesting, flat bulleted and
  numbered lists; links, bare URLs, images, raw HTML, code, quotes, `#`/`###`,
  checklists, nested lists and underscores stay literal text; the client never
  writes `plain_text`; formatting-only changes append revisions while leaving
  the visible projection unchanged. Client `projectNoteFormat.ts` mirrors the
  subset, escapes and toolbox edits; `ProjectNotePreview.tsx` renders only
  plain React headings, paragraphs, lists, `<strong>` and `<em>` (never
  anchors, images, scripts or raw HTML) in Board draft/latest-conflict/
  revision previews and Project Detail's saved view, with v1 snapshots
  rendered literally. The Board note editor adds a keyboard-accessible
  formatting toolbar (heading, bold, italic, bullet list, numbered list),
  Ctrl/Cmd+B and Ctrl/Cmd+I shortcuts, restored focus/selection, a persistent
  `aria-atomic` polite status region, and a preview toggle (`aria-pressed`,
  `aria-controls` only while open); contracts/adapters accept v1/v2 and the
  40,000 body bound; the fake adapter mirrors v1 restore conversion and
  cleared no-op; no new desktop command or permission was needed. The branch
  was rebased after #570 so migration 028 follows 027 at ledger position 28;
  the plugin-inventory 027 upgrade test was made positional;
  `DATA_MODEL.md` and `docs/review/project-note/README.md` are updated (the
  README retains stale pre-merge "awaiting owner review and merge" wording,
  C15). Installed WebView2/NVDA rendered capture was not run locally;
  automated component, keyboard/focus/live-region and axe tests were added;
  history comparison, extra formatting, FTS/search, sync and Phase 4 rekey
  remain deferred. PR checks were 15/15 green on final head; closes no issue.
  This is the third of four pulled-in notes improvements, and a merge alone is
  not owner acceptance: Phase 5 remains `working-ahead` with acceptance held
  under RM-10 while FTS inside notes (slice 4) is the only remaining pulled-in
  notes item pending on main.
- **Checkpoint gap #4 filter-model implementation (2026-12-17):** PR #573
  merged (`db9aece1cf3f4b721f69e6ab49517a8bb5ff05b7`, 2026-12-17 22:54 BRT;
  final head `5d0776fe`) implements the expanded Board/Library filter model in
  the native store with code/tests plus a +3-line checkpoint annotation (no
  migration; closes no issue). Storage adds `BoardFilters` (search, query,
  presence, stage, favorites, all/any tags, rating, priority, disposition plus
  contract-only album/genre fields), `parse_board_query` (quoted phrases and
  `name:`/`path:`/`tag:`/`stage:`/`presence:`/`rating:`/`priority:`/
  `disposition:`/`favorite:` fields) and a shared `board_filter_predicate`
  using Unicode-aware SQLite `fb_search_path`/`fb_file_name`/`fb_lower`
  matching; Board reads filter before the 100-card lane cap, return the
  full-store `matchedProjects` count plus filtered per-stage counts, and
  preserve filters across in-app navigation through `BoardSessionState.filters`
  (in-memory session state extending #517; resets on app close/restart);
  Library reads filter before paging and adds saved local FL Studio
  `projectCreatedLocal` creation-date ranges plus `createdNewest`/
  `createdOldest` sorts; Library stage filtering takes a stage ID while query
  expressions accept `stage:name`. Release/album and genre storage/allocation
  do not exist yet, so those contract dimensions cannot match and Board/Library
  controls stay disabled; no parallel model was invented. Dots comment
  7820148721 findings were fixed (`cf134863`: shared Unicode matching and Clear
  filters remaining available after an invalid query follows zero results) and
  final head `5d0776fe` includes `fb_lower` `stage:` matching, Board/Library
  copy and lowercase label fixes, a Library filter UI test and 0 added
  non-ASCII lines; checks 15/15 green. The checkpoint note annotation records
  Gui's 2026-12-17 17:12 BRT decision that remaining filter-model work blocks
  the checkpoint and is not deferred to Phase 9. No screenshots or installed
  WebView2/NVDA/rendered checks were run; manual visual/accessibility review
  remains pending. Merge alone is not owner acceptance: the gap #4
  implementation is on main without owner acceptance, and Phase 5 remains
  `working-ahead` with the RM-10 acceptance hold still open (FTS inside notes
  is the only pending pulled-in notes item; the filter-model owner
  classification remains recorded in #571/owner decisions).
- **Owner decision LP-5 (2026-12-16) - DECIDED (journal delete):** journal
  entries **can be deleted**. A revision history is kept for the user, but the
  user can also choose to delete from the history (i.e. delete the history
  too). The #563 plan update settles the retention/recovery part with NQ-10
  J3 two-stage deletion: keep deleted entries and revisions in a separate
  history section until restore or removal; removal/purge affects only the
  active database with no undo, earlier backups stay intact and can restore
  removed text; separate prompts state that backup scope. This is consistent
  with LP-5; the Dots Medium 7770898784 caveat remains a wording clarification
  for the plan, not a change to this decision. Implemented by merged PR #567
  (`456306a67b99306435a529762f89d0057b7ece3d`, Phase 5 notes slice 1 journal
  deletion/history, storage migration 025, code/tests/CI/docs; final head
  `6736a3dd`; closes no issue; merge alone is not owner acceptance of
  Phase 5).
- **Owner decision BR-1 (2026-12-16) - DECIDED (backup/restore workflow):**
  follow the doc recommendation - keep never-overwriting-live safety; add a
  native backup-now action and a guided restore that validates into a fresh
  location, then offers an explicit switch/relaunch while preserving
  originals.
- **Owner decision BR-2 (2026-12-16) - DECIDED (retention/portable export):**
  follow the doc recommendation - keep pre-migration backups; add a **bounded
  retention rule** (recent N plus one per schema version); add a **manual
  portable backup/export** that excludes tokens, logs, and private paths.
- **Owner decision BR-3 (2026-12-16) - DECIDED (copied assets in backups):**
  follow the doc recommendation - one owned app-data asset store with content
  hashes; asset manifest included in backup/restore validation; restore into a
  fresh location; show the existing placeholder plus a clear warning if an
  asset is missing rather than blocking database restore.
- **Owner decision BR-4 (2026-12-16) - DECIDED (local export/delete and sync
  disclosure):** follow the doc recommendation - define an **explicit export
  format** and a **local delete flow** with clear scope and confirmation; show
  the **sync category list and exclusions** (paths, audio, FLPs, tokens)
  before the user enables Drive.
- **Owner decision BR-5 (2026-12-16) - DECIDED (immutable history retention):**
  follow the doc recommendation - keep immutable history until storage
  measurements justify a policy; if pruning is added, define it as a separate
  reviewed maintenance operation that never rewrites or deletes the current
  good snapshot. Block 6 (Backup, restore and data lifecycle) is now complete.
  Next: block 7, PP-1 (when unverified-era partial results become default
  product behavior). Implementation not done in this thread.
- **Missing/blocking (current main):**
  - Phase 5 acceptance held pending the pulled-in notes improvements; PR #539
    docs-only improvement plan is merged (`35ce6c05`) and updated by PR #563
    (`be2b6bab`) settling NQ-1 through NQ-13 by delegation, PR #567 merged
    (`456306a6`) implements notes slice 1 journal deletion/history (migration
    025; code/tests/CI/docs), PR #566 merged (`6b2ec12a`) implements notes
    slice 2 project-note revision history (migration 026; code/tests/CI/docs)
    and PR #574 merged (`fa996644`) implements notes slice 3 rich formatting
    (migration 028; code/tests/CI/docs); those are three of four pulled-in
    items and a merge is not owner acceptance: FTS inside notes (slice 4) is
    the only remaining pulled-in notes item pending on main, so Phase 5
    acceptance remains held under RM-10 and the delegated NQ choices govern
    the remaining implementation.
  - **#571 gate-readiness audit (docs-only, merged 2026-12-17, audit boundary
    456306a6):** records six Phase 5 checkpoint items and Releases preparation
    (Phase 9, formerly Phase 8) blockers still open/partially met at that
    boundary (Phase 5 acceptance open; main RM-1 note copy partially met at
    `bc2b3869`; one-click edit open; accessibility gate blockers open/partial;
    filter-model implementation open; installed-app/GUI evidence open). It
    explicitly does not evaluate the current Phase 8 Audio Exports gate and
    clarifies future album/release and genre filters are not, by themselves,
    blockers of Audio Exports. No phase label changes. Later #574 rich
    formatting landed (above) without owner acceptance and #573 merged the
    filter-model implementation (above) without owner acceptance; FTS inside
    notes remains pending.
  - Checkpoint gap #2: installed-app/interactive GUI evidence is absent from
    the 2026-12-15 refresh. #571 records Gui's 2026-12-17 17:17 BRT order to
    Luna (`mcp:8630f2a8`, running since then) to build, install and run the
    app and collect rendered axe/contrast, keyboard/focus, forced-colors,
    reduced-motion and NVDA if installed; the owner path is collect the
    evidence, not accept-or-defer; partial evidence later landed via #576.
  - Checkpoint gap #3: A11Y-01, A11Y-03, A11Y-08, A11Y-09, A11Y-15, A11Y-16
    and A11Y-17 remain open/partial; #571 source checks on boundary `456306a6`
    confirm A11Y-01 and A11Y-08 partial and A11Y-03/09/15/16/17 open, with no
    post-re-audit merge closing them.
  - Gap #4: Board/Library filter implementation merged via PR #573
    (`db9aece1`, 2026-12-17 22:54 BRT; final head `5d0776fe`, checks 15/15
    green) without owner acceptance; the checkpoint state was search,
    presence, stage, favorite and tags only, client-side over at most 100
    cards/lane, with in-memory session-scoped filter persistence across
    in-app navigation from PR #517 resetting on app close/restart. The merged
    native-store model filters before lane/page limits with rating, priority,
    disposition, query expressions, user-selectable all/any tags, full-store
    `matchedProjects`/filtered stage counts, Board filter preservation across
    in-app navigation (still in-memory session state, resets on app close/
    restart, not durable), Library expanded filters and saved project
    creation-date ranges plus `createdNewest`/`createdOldest` sorts. Remaining
    limits: no album/release or genre storage/allocation, so those contract
    dimensions and UI controls remain disabled and selected values cannot
    match (Phase 8 dependency; no parallel model invented); Library creation
    date uses the extracted saved local project date only (a project without
    one does not match a range; unknown dates sort first oldest-first);
    Library stage filtering takes a stage ID while query expressions accept
    `stage:name`; no screenshots, installed/rendered WebView2 checks or manual
    visual/accessibility review. Gui decided in main chat on 2026-12-17 17:12
    BRT that completing the partial filter model is **BLOCKING work**, not
    deferred to Phase 9; the implementation is merged but no owner acceptance
    is recorded, and #571's audit at boundary `456306a6` observed the
    filter-model item open before this merge, so the owner-classified blocker
    is not recorded closed or accepted.
  - Gap #5: one-click Board editing is not satisfied; move/progress editing
    still sits behind `<details>` / `<summary>edit project</summary>`
    (`apps/client/src/board/BoardPage.tsx:1978-2007` on verified main
    `dcb7364b`; #571 confirms open at boundary `456306a6`).
  - Gap #6: desktop progress clear was fixed after the checkpoint by #529, but
    that PR explicitly made "No UI change"; UI clearing remains deferred.
  - Deliberate v1 limits not pulled into scope: plain-text v1 limits remain for
    journal/tasks (while note rich formatting/FTS/revision history and journal
    delete are now pulled into scope; journal delete is implemented via #567,
    note revision history via #566 and note rich formatting via #574; only FTS
    search remains pending),
    no task categories/history, per-project
    timeline only, no renderer backup/recovery UI; all manual state keyed by
    `project_file_id` until Phase 4.
- **Next checkpoint:** Phase 5 checkpoint acceptance is held under RM-10
  pending the owner's acceptance decision (all pulled-in notes implementation
  has landed: PR #539 merged the docs-only plan, PR #563 updated it settling
  NQ-1 through NQ-13 by delegation, PR #567 implemented journal
  deletion/history, PR #566 implemented project-note revision history,
  PR #574 implemented project-note rich formatting and PR #594 (`0c50de39`)
  implemented notes FTS with migration 030, so all four pulled-in items are
  merged; no checkpoint acceptance is recorded and #594 adds no
  docs/review acceptance document). #571
  keeps the six Phase 5 checkpoint/Releases-preparation blockers open/partial
  at its audit boundary; the owner-classified expanded filter model in #573
  has since merged without owner acceptance (album/release and genre storage/
  data remain absent, and manual visual/accessibility review is pending), and
  DS-10 installed-app evidence collection was ordered from Luna
  (`mcp:8630f2a8`); partial evidence landed via #576, with gaps remaining; Phase 5 acceptance remains under the
  RM-10 hold.

### Phase 6 - Project Workspace & Polish (`working-ahead`)

- **Prior re-verification (2026-12-20 at 94ea4f99):** PR #601 is the
  latest full DS-10 re-audit record and is pinned to 7750d332. Later PRs #611,
  #614-#615, #617-#621 and #623-#624 make individual code/test changes to
  live regions, error announcements, focus and history behavior; #616 is
  PP-4 synthetic qualification and #622 is export-playback announcements.
  No newer consolidated DS-10 matrix was found. PR #628 restores compact-shell
  scroll on history navigation; #631 wraps the Project explanation and
  includes desktop/compact captures; #636 applies the six-tab navigation
  decision; #637 adds the installed FL Studio chooser under a 2026-12-19
  feature decision recorded in its PR body, not as phase acceptance. These
  changes do not provide the remaining complete current-head installed
  accessibility/visual evidence, and no Phase 6 checkpoint or acceptance is
  recorded. The two C12 source findings from the older note are superseded by
  #628/#631/#636 in code, subject to the missing current-head aggregate
  audit/evidence.
- **Current re-verification (2026-12-20 at 6be1fee3):** PR #639 grants access
  to the existing FL Studio version chooser; #640 updates the helper text for a
  disabled playback setting and keeps saved-grant revocation available; #642
  displays saved detail snapshots in Smoke builds even when background analysis
  is disabled. These changes add no current-head installed DS-10 evidence and
  close no findings. No newer consolidated DS-10 audit or Phase 6 checkpoint
  acceptance is recorded; Phase 6 remains `working-ahead`.

- **#576 installed evidence:** partial DS-10 rendered testing is recorded for
  build `2076cef3`, before #573; NVDA, manual contrast and wider coverage
  remain open. No findings or phase acceptance changed. See the linked report
  at the top of this note.

- **#590 Library pagination focus and persistent notice:** merged 2026-12-18
  11:13 BRT (`758d6b2f`, final head `f2a458fd`, checks 15/15 green), application
  code/tests only with no docs/migration/storage/privacy/security/visual
  change. Consumes `pendingPageFocus` on any terminal
  (`pageState.kind !== "loading"`) commit and attaches `listHeadingReference`
  to empty, no-match and error headings as well as populated results while
  respecting later user interaction; includes the page number in empty-page
  announcements; keeps `paginationNotice` polite `role="status"`
  `aria-atomic="true"` mounted before snapshot restarts; marks
  `pageAnnouncement`, `scanNotice` and `scanAlert` with `aria-atomic="true"`
  and separate classes; tests cover keyboard paging, empty/failed pages, later
  refresh without focus theft, and persistent snapshot notice. The #561
  re-audit/guide still show A11Y-19 OPEN and A11Y-03 OPEN (C25); rendered
  keyboard, forced-colors and NVDA/installed-app evidence remain outstanding
  and wider A11Y-03 surfaces remain; none of the seven gate blockers is
  recorded closed; no DS-10 closure, owner acceptance or Phase 6 acceptance
  follows.

- **#587 Library scan feedback and disabled scan-control reasons:** merged
  2026-12-18 09:56 BRT (`a35cfb4f`, final head `0a026056`, checks 15/15 green),
  application code/tests only with no docs/migration/storage/privacy/security
  change. Keeps separate atomic polite (`scanNotice`) and urgent (`scanAlert`)
  scan transition regions mounted without announcing counter updates (clearing
  on root change and announcing stopped runtime or scan-status errors once),
  and associates disabled scan/retry/cancel controls in the selected-root scan
  bar and scan status card with visible `disabledReason` explanations via
  `aria-describedby` (`useId`); tests cover transitions, repeated actions,
  root switching, counters, stopped workers, status errors and disabled reasons.
  The #561 re-audit/guide still show A11Y-03 OPEN, A11Y-05 OPEN and A11Y-08
  PARTIAL (C24); rendered axe, keyboard/focus traces, installed WebView2/NVDA
  speech, forced-colors and reduced-motion evidence remain outstanding and
  other A11Y-03/A11Y-08 surfaces remain; none of the seven gate blockers is
  recorded closed; no DS-10 closure, owner acceptance or Phase 6 acceptance
  follows.

- **#586 accessibility contrast/reduced-motion regression tests:** merged
  2026-12-18 08:29 BRT (`4be19fe8`, final head `6160c63c`, checks 15/15 green),
  tests-only with no production/CSS/docs/migration/security/privacy change.
  Adds alias-aware color-token resolution and contrast assertions for stage
  colors on dark planes plus primary/secondary key fills, search and focus
  colors bound to current desktop CSS declarations; adds reduced-motion CSS
  assertions and Library scan queued/running/cancel tests with simulated
  `matchMedia` preference changes. The #561 re-audit/guide still show A11Y-13
  PARTIAL, A11Y-14 OPEN and A11Y-16 OPEN (C23); token and jsdom tests are not
  rendered contrast or motion evidence and no finding is claimed closed;
  focus-ring geometry, routed states, installed reduced-motion, rendered
  contrast, axe with contrast/incomplete classification, forced colors,
  keyboard traces and NVDA remain outstanding; none of the seven gate blockers
  is recorded closed; no DS-10 closure, owner acceptance or Phase 6 acceptance
  follows.

- **#584 Export picker accessibility relationship:** merged 2026-12-18 07:45
  BRT (`0b42c5d5`, final head `fc97a201`, checks 15/15 green), application
  code/tests only with no docs/migration/security/privacy change. Omits
  `aria-controls` on the manual export picker trigger while the picker is
  absent; uses stable instance-specific IDs via `useId` for picker, candidate
  select and manual section heading; tests cover closed/open/reopened states,
  two simultaneous instances, keyboard focus, lazy candidate reads and
  preserved selection/association behavior. The #561 re-audit/guide still show
  A11Y-15 OPEN (C22); other A11Y-15 surfaces remain and unrelated whole-panel
  IDs may still collide when multiple entire panels mount; rendered/installed
  accessibility evidence remains outstanding; none of the seven gate blockers
  is recorded closed; no DS-10 closure, owner acceptance or Phase 6 acceptance
  follows.

- **#581 preference/scan-root accessibility:** merged 2026-12-18 05:19 BRT
  (`dcecda22`, final head `170e1431`, checks 15/15 green), application
  code/tests only with no docs/migration/privacy/security change. Keeps
  separate atomic polite status and urgent alert regions mounted for
  preference and scan-root actions including working/success messages and
  across load failure/retry/success; restores focus after preference saves and
  root enabled/audio toggles unless later interaction cancels the request;
  keeps both add-folder action names stable (local add folder and experimental
  virtual drive) while announcing the working action in persistent status;
  tests cover delayed and failed toggle outcomes, later-focus preservation,
  stable names and load transitions. The #561 re-audit/guide still show
  A11Y-01 PARTIAL, A11Y-03 OPEN and A11Y-18 OPEN (C21); rendered/installed
  evidence pending and NVDA deferred by the owner per PR body; A11Y-01/A11Y-03
  remain gate blockers and other areas remain; none of the seven gate blockers
  is recorded closed; no DS-10 closure, owner acceptance or Phase 6 acceptance
  follows.

- **#582 Plugin Explorer disclosure/refresh accessibility:** merged
  2026-12-18 04:53 BRT (`b9c38076`, final head `06fd787a`, checks 15/15
  green), application code/tests only with no docs/migration/privacy/security
  change. Keeps hidden Explorer body and plugin-match containers mounted while
  mounting contents only when open; scopes disclosure and nested detail IDs
  per React instance/group via `useId`; preserves and transfers the legacy
  `plugin-explorer-title` navigation focus hook with unique labels; keeps one
  persistent polite status region mounted announcing loading, updated,
  limited, unavailable and read-failure outcomes without a duplicate alert;
  tests cover simultaneous instances/aliases, stable unique targets,
  collapse/reopen without eager detail reads, refresh transitions and
  focus-hook transfer while preserving #577 installed inventory. The #561
  re-audit/guide still show A11Y-03/A11Y-15 OPEN (C20); other A11Y-03/A11Y-15
  surfaces remain (Project Details, Board panels, Export picker, Timeline);
  rendered/installed evidence pending and NVDA deferred by owner per PR body;
  none of the seven gate blockers is recorded closed; no DS-10 closure, owner
  acceptance or Phase 6 acceptance follows.

- **#580 Board accessibility feedback:** merged 2026-12-18 04:25 BRT
  (`c738a019`, final head `2d8bc34d`, checks 15/15 green), application
  code/tests only with no docs/migration/storage/security/privacy change.
  Announces and focuses the stage-deletion warning with id/status/
  `aria-describedby` and associates the only-stage reason; restores focus
  after Board progress saves; adds a persistent polite filter-results status
  separate from write feedback announcing settled results including repeated
  identical counts, no matches, listed scope and clearing; keeps polite status
  and urgent alert regions mounted for Board settings/note/journal/checklist
  feedback and uses one current checklist action error. The #561 re-audit/guide
  still show the earlier A11Y-01 PARTIAL/03 OPEN/08 PARTIAL/09 OPEN/17 OPEN
  snapshot (C19); rendered/installed evidence remains pending and NVDA is
  deferred by the owner per PR body; none of the seven gate blockers is
  recorded closed (Board portions of A11Y-01/03/08/09/17 improved, other
  A11Y-01/03/08 areas remain), and no DS-10 closure, owner acceptance or
  Phase 6 acceptance follows.

- **#579 project-detail accessibility navigation:** merged 2026-12-18 03:52
  BRT (`de96d48e`, final head `3bddae63`, checks 15/15 green), application
  code/tests only with no docs/migration/storage/privacy/FLP fixture change.
  Removes repeated named section landmarks from expanded Project Detail
  subsections while keeping visible headings and adding contextual note-record
  headings; adds dedicated SavedNoteSequence labelInName coverage for the
  first batch, short final batch and collapse; Detail header pending
  open/stage actions stay focusable via `aria-disabled` with duplicate
  activation suppressed, status/alert regions remain mounted, stage pending/
  error state stays at project-page scope across location changes, late open
  results are discarded after a location switch, and focus moves to the header
  after a terminal stage advance when focus would otherwise be lost. The #561
  re-audit/guide still show A11Y-10 OPEN, the A11Y-07 dedicated fixture
  pending, and the old A11Y-01/A11Y-03 Detail snapshot (C18); rendered/
  installed verification remains outstanding and NVDA is deferred by the owner
  per PR body; A11Y-01 remains PARTIAL and A11Y-03 OPEN among the seven DS-10
  gate blockers, all seven remain not closed, and no DS-10 closure, owner
  acceptance or Phase 6 acceptance follows.

- **#578 A11Y-11 startup/fatal heading focus:** merged 2026-12-18 00:33 BRT
  (`7d3e0623`, final head `f6a00032`, checks 15/15 green), application
  code/tests only with no docs/migration change. Focuses the startup error and
  fatal error headings on entry (including repeated startup failure) without
  stealing focus on unrelated rerenders; tests cover focus, safe alert text,
  startup retry/Home Tab order, fatal action and no diagnostic leak. The #561
  re-audit/guide docs still list A11Y-11 OPEN (C17); rendered keyboard/axe and
  installed startup/fatal error evidence remain pending (the PR body records
  NVDA proof as deferred by the owner), and no DS-10 closure, owner acceptance
  or Phase 6 acceptance follows.

- **Done:** PRs #467 `68a02410d5099216e030dd6422457f29531ae73f` (Open in FL
  Studio/open folder), #485 `bd5b0a7e8feca6c6438cfa7cf0f07fa60690a39c`
  (project-detail design), #486 `292b6c36dd2210fc51aa265968938a40e45e0e8b`
  (a11y audit), #488 `aa9ec434a3e8261a5d18a75a53267e418a9dbd3d` (Board visual
  design), #489 `5e9e1be37dd27334bbc865e7f50781b26549b7ce` (responsive
  states), #490 `e558f885c04504cd1597029889f1bf73ed2af1a0` (artwork design),
  #492 `8f1af888dad818be122ec9c46924c14b2bd2464e` (Project Detail), #494
  `e7109a067906c155146b97fe9d3ec5790913d5f5` (responsive Library/Projects),
  #495 `bd1c69c3d5bf10a756c2005290343d613be8f588` (design reference), #501
  `81c6316fab907aaaf2dc7434a38bd4d0395a81f8`, #502
  `e660e72d47d3c29d93364c5d689cdd03d3e7d04d` (saved project detail), #511
  `253c9f8b491f05ea9917b7dd30db0e3ab08efefe` (visual guide), #514
  `cd0cf399e5f57d9b70e15d8af5f579b0826577c0`, #517
  `4ea7f7aa525dddb4cac227ca89fa24ba94b3fa1d`, #520
  `dc7639c6c480f958ca5b06fdb42fa07ecafe8cab`, #525
  `aa82b2ac7d6dd269aa2c9c30b10cb8089a949bdb`, #528
  `d6d05176bbb7a8d29465f7b4bdf976ad7844f4c3`, #532
  `f99509cce0a2b8287f496191ab9dd53b62fe533d`, #533
  `e77b7040510198b35c8afd6c90ab9ae8feb60f49`, #534
  `d62ef5aa0316c79c2dbe03bc6ddb2a78586a0130` (Project Detail identity/controls
  and rail/readings polish), #541
  `43e1f84063e7170ebfb078cbc22a9088cd7d9090` (docs: stale #518 refs + LP-8
  decisions), #558 `1c004cef7050f886fd99bf8420c6ca71671f65a6`
  (`feat(ui): apply dark-only theme and approved icon set`; applies the DS-9
  dark-only theme and the 32 owner-approved custom control pictograms plus
  tab/shared shapes in app code, removes Lucide/`lucide-react`, and applies
  the #546 DS-8b/DS-8c identity direction to client/desktop assets and the
  packaged ICO pending Gui visual sign-off; keeps the shipped four-tab
  rectangular navigation, does not bundle fonts, and changes no docs; no
  phase status change), #562 `4a3a0e9b49b1ed7eb46c6f11feaddc15b951a1b1`
  (`feat(ui): thin dark-theme strokes and reduce prism depth`; thins shared
  border-width tokens (outline 2px -> 1px, division 1.5px -> 0.5px, guide
  1px -> 0.5px; standard stays 1px; focus 3px/2px unchanged), updates
  shell/prism/Board/Library/Preferences/Detail stroke weights plus responsive/
  forced-colors rules, reduces prism depth/travel, removes white prism
  drop-shadow filters and white `.board-card`/`.project-detail-tempo-figure`
  box-shadows, and updates `shellStyles.test.ts`; code/tests only, no docs/
  color palette/icon artwork/typography/phase status change), #565
  `8bdfbd128f6fb5d98d7f2a3ca6803ae890a9f628` (`fix(ui): keep compact tab
  navigation visible and unwrapped`; compact shell 100dvh flex layout with
  `.main-content` scrolling and non-shrinking footer nav; 16rem content floor
  and vertical `.app-shell` scroll fallback for low-height/enlarged-text/
  keyboard cases; tighter compact tab cards/growing copy and whole-word
  disabled-reason wrapping; desktop `.index-tabs` grid with 2 balanced columns
  below 64rem and 4 equal columns at 64rem+; desktop disabled Project reason
  single-line ellipsis with 8px gap; computed-style tests in
  `shellStyles.test.ts`; #562 hairline tokens preserved; code/tests only, no
  docs/color palette/migration/phase status change), and #561
  `5980d88c12cf63c3b182798de353d376a8f40954` (`docs(review): re-audit DS-10
  accessibility findings against 1c004cef`; docs-only adds
  `docs/review/a11y-ds10-reaudit-20261217.md` and updates the DS-10 status
  table/re-audit notice in `docs/review/visual-unification-guide/README.md`;
  source/test classification CLOSED 02/06/07/12, PARTIAL 01/08/13, OPEN
  03/04/05/09/10/11/14/15/16/17/18/19; all seven gate blockers remain not
  closed; rendered/installed checks not run; Dots regression gaps for
  A11Y-07/12 recorded C13; no client code/tests or phase status change), and
  #569 `763e5a38580780b47d61a0a5b9dfebfafa44e2a8` (`docs(design): specify
  borderless surfaces and new action buttons`; docs-only specification after
  Gui reviewed Luna's #565 prints at 13:01 BRT on 2026-12-17 and directed
  removing the white lines and redesigning the buttons: six dark planes and
  measured gaps replace decorative rules, hatching, joints and button edges,
  one ivory primary next action and slate supporting keys with a single cut
  corner, DS-8a colors/drawings, English copy and the dark-only theme
  preserved, the independent 3px focus indicator with a dark 2px gap retained,
  contrast calculations, selection/disabled cues and the required DS-10
  rendered evidence documented, and a separate narrow Library scroll/wrapping
  check recorded; updates only the visual-unification guide and the
  design-system reference, closes #568, checks 15/15 green; Dots's audit on
  `3487a0d` reported no new findings preventing review and recalculated the
  tightest pairs (4.55:1 hover-blue text; 3.06:1 secondary-key outline on
  plane 4) without running the app; no implementation, rendered evidence or
  Gui visual acceptance of an implemented result; the merged specification
  retains "proposed for Gui's review" wording, C16; no phase status change),
  and #572 `d5e0c9c99f5957b0d009556acbc5eba83fd818f2` (`Introduce borderless
  dark UI and revised action keys`; application code/tests only - adds
  panel/card/tab/action/scrollbar roles, sets decorative outline/division/guide
  border-width tokens to 0 while keeping the independent focus indicator,
  imports `visual-treatment.css` and `navigation-treatment.css` in the desktop
  entry, applies borderless cut-corner controls/planes/fields/navigation and
  revised action-key faces, makes empty-Board manage folders primary with open
  library supporting and keeps Library/startup actions prioritized (scan/retry
  supporting), keeps empty progress cells visible and restores journal focus
  outline; `navigation-treatment.css` wraps the disabled Project reason
  pending rendered confirmation; `shellSession.ts` unchanged so `.app-shell`
  scroll history remains open; Dots comment 7819148660 findings fixed in final
  code with selector/action tests; final head `8406007d`, checks 15/15 green;
  no screenshots/installed WebView2 desktop/narrow populated/long Library
  names/keyboard focus/forced colors/text scaling/contrast verification and
  remaining surface/control inventory review against #569 pending; no docs/
  migration/parser/notes/storage change or phase status change), and #578
  `7d3e06238e76a32a810cc46719e3cb1f0d4f64a4` (`fix(399): focus startup and
  fatal error headings`; A11Y-11 startup/fatal error heading focus in
  `AppErrorBoundary.tsx` and `StartupRouter.tsx` plus tests; code/tests only,
  no docs/migration/styles/phase status change; final head `f6a00032`, checks
  15/15 green; closes no issue, part of #399 still open), and #579
  `de96d48ebcd4d871fe9754aac763a39462ba063c` (`fix(399): improve project
  detail accessibility navigation`; removes repeated named detail-section
  landmarks, adds dedicated SavedNoteSequence labelInName regression, and
  improves Detail header pending/status/focus handling for A11Y-01/A11Y-03
  portions; code/tests only, no docs/migration/storage/privacy change; final
  head `3bddae63`, checks 15/15 green; closes no issue, related to #399 still
  open), and #580
  `c738a0199405393aebefafd111aea9f4c5011ffa` (`fix(399): improve Board
  accessibility feedback`; Board portions of A11Y-01/03/08/09/17: stage-
  deletion warning focus/announcement/describedby and only-stage reason,
  progress focus restore, settled filter-results status, persistent status/
  alert regions, single current checklist action error; code/tests only, no
  docs/migration/storage/security/privacy change; final head `2d8bc34d`,
  checks 15/15 green; closes no issue, related to #399 still open), and #582
  `b9c38076a8348832669ad29b3dc69b4bc25ad7fd` (`fix: stabilize Plugin Explorer
  disclosures and refresh announcements`; Plugin Explorer portion of
  A11Y-03/A11Y-15: stable hidden/scoped disclosure and detail IDs, single
  persistent polite read/refresh status, preserved/transferred navigation
  focus hook, tests for instances/aliases/reopening; code/tests only, no
  docs/migration/privacy/security change; final head `06fd787a`, checks 15/15
  green; closes no issue, related to #399 still open), and #581
  `dcecda22fdebda461a4f10aaeba875425107c9a8` (`fix: make preference and
  scan-root actions accessible`; preference/scan-root portions of
  A11Y-01/A11Y-03/A11Y-18: persistent atomic status/alert regions through load
  transitions, focus restore after saves/toggles, stable add-folder action
  names, delayed/failed toggle tests; code/tests only, no docs/migration/
  privacy/security change; final head `170e1431`, checks 15/15 green; closes no
  issue, related to #399 still open), and #584
  `0b42c5d51ec4b8b84cdfcb3aedddf78b820a3db2` (`fix: make the export picker
  accessibility relationship reliable`; partial A11Y-15 Export picker slice:
  prevents `aria-controls` pointing to absent picker, adds stable
  instance-specific picker/candidate-select/manual-heading IDs, tests
  closed/open/reopened, two simultaneous instances, keyboard focus, lazy
  candidate reads and preserved selection behavior; code/tests only, no docs/
  migration/security/privacy change; final head `fc97a201`, checks 15/15
  green; closes no issue, related to #399 still open), and #586
  `4be19fe8e852589a3bb19313eddc2f0cb912d654` (`test: guard accessibility
  contrast and reduced motion`; tests-only DS-10 A11Y-13/A11Y-14/A11Y-16
  regression guards: alias-aware stage/control/focus token contrast
  assertions bound to CSS declarations and reduced-motion CSS plus simulated-
  matchMedia Library scan tests; no production/CSS/docs/migration/security/
  privacy change; final head `6160c63c`, checks 15/15 green; closes no issue,
  related to #399 still open), #587
  `a35cfb4f378c59c16d8219c4c3e0697f08611ba6` (`fix: announce Library scan
  feedback accessibly`; Library scan portions of A11Y-03/A11Y-05/A11Y-08:
  persistent atomic scanNotice/scanAlert transition regions without counter
  chatter and aria-describedby disabled reasons on scan/retry/cancel controls;
  code/tests only, no docs/migration/storage/privacy/security change; final
  head `0a026056`, checks 15/15 green; closes no issue, related to #399 still
  open), and #590
  `758d6b2f605a230d9005d76a570727868f9fd6ed` (`fix: restore focus after
  Library pagination`; A11Y-19 and pagination-notice portion of A11Y-03:
  terminal-page heading focus across ready/empty/no-match/error states,
  empty-page number announcement, persistent paginationNotice region and
  atomic scan regions; code/tests only, no docs/migration/storage/visual
  change; final head `f2a458fd`, checks 15/15 green; closes no issue).
- **Accepted:** none recorded; no Phase 6 checkpoint document was found.
- **Owner decision LP-1 (2026-12-16) - DECIDED:** follow the document
  recommendation - the route addresses the stable logical project; the
  selected version/location is explicit state; "versions" and
  "locations/aliases" are distinct concepts; old file-based links redirect to
  the matching project/location. Implementation depends on the G1 logical
  project spine (Phase 4/8) and is not implemented yet.
- **Owner decision LP-3 (2026-12-16) - DECIDED:** Project Detail becomes the
  main place to edit the project note, journal entries, and tasks. The Board
  keeps only quick access (a shortcut).
- **Owner decision LP-6 (2026-12-16) - DECIDED:** Library keeps showing one
  scan root at a time as the default (isolation keeps reads bounded); an
  explicit multi-root view only if cross-root browsing becomes a real need.
  The owner agreed with the reasoning that mixing roots risks the same
  unbounded-query problems as the 100k-entry work.
- **Owner decision LP-7b (2026-12-16) - DECIDED:** the owner liked and approved
  the recommendation - embedded FLP artwork stays behind a separate bounded
  parser spike; no current-scope promise. Project artwork stays limited to
  user-assigned local images for now.
- **Owner decision LP-9 (2026-12-16) - DECIDED:** keep 50 timeline entries per
  page and the 500-row journal read bound as accepted v1 limits; both are
  bounded with exact totals; revisit only if usage shows paging friction.
- **Owner decision LP-10 (2026-12-16) - DECIDED:** keep the guide's
  root-relative policy; it is just a wording fix - update the design-reference
  wording to "full distinguishing root-relative path" so it cannot be read as
  requesting an absolute path. Block 3 (Library/Project Detail/workspace) is
  complete. Next: block 4, RL-1.
- **LP-4 global activity/journal feed - DEFERRED to Astra design (item 2):**
  the owner finds a global feed interesting but does not know how to design
  it; it joins the Astra design batch as item 2. **Astra batch is now 15
  items:** (1) BW-5 touch interaction on narrow layouts, (2) LP-4 global feed
  design (Library or Home entry point; per-project timeline stays), (3) BW-4
  pagination of cards beyond the 100-card lane cap, (4) RL-1 Releases tab
  design, (5) DS-1 Archivo/IBM Plex Mono font licensing and bundling, (6)
  DS-3a chassis keys/corner screws/grille, (7) DS-3b 48rem boundary rule,
  (8) DS-4 tooltip/context-menu/toast interactions, (9) DS-5 keyboard guide
  as single source of truth, (10) DS-6a minimum desktop window size, (11)
  DS-7a future icon drawings (all Phase 7/8 surfaces), (12) DS-8a additional
  domain colors / color palette, (13) DS-8b app icon redesign, (14) DS-8c
  wordmark/logo lockup, (15) DS-13 `docs/design` filenames. Do not launch the
  Astra session yet - keep collecting design items.
- **DS-1 font licensing/bundling - DEFERRED to Astra batch (item 5):** the
  owner passed this decision to Astra's list together with the other items.
  Font license confirmation itself remains a follow-up; Astra advises on the
  font choice/bundling approach.
- **DS-2 - DECIDED/COMPLETED (2026-12-16), six-tab mapping:** six tabs -
  **Library, Home, Plugin, Board, Preferences, Releases/Albums** - each its
  own tab. **Project Detail opens by click from Library and Board (no Project
  tab).** This replaces the doc's proposed mapping (four tabs: library,
  project, board, plugins; Home via brand link; Preferences via setup key).
  Open responsive follow-up: six tabs vs the settled 48rem rule (four full
  rectangular tabs at 48rem+, bottom nav below) - the responsive rule may need
  revisiting for six tabs.
- **DS-3a - DEFERRED to Astra batch (item 6):** chassis keys, corner screws,
  grille - Astra decides the best way to do this design.
- **DS-3b - DEFERRED to Astra batch (item 7):** 48rem boundary rule - another
  Astra decision. Note the six-tab tension: the guide's rule says four full
  rectangular tabs at 48rem+, but Gui decided six tabs in DS-2, so the layout
  rule needs Astra's take.
- **DS-4 - DEFERRED to Astra batch (item 8):** tooltip, context-menu, toast
  interactions - another Astra decision.
- **DS-5 - DEFERRED to Astra batch (item 9):** keyboard guide as single
  source of truth - moved to Astra's list too.
- **DS-6a - DEFERRED to Astra batch (item 10):** minimum desktop window size -
  also an Astra decision. **Astra batch is now 15 items:** (1) BW-5 touch,
  (2) LP-4 feed, (3) BW-4 pagination, (4) RL-1 Releases tab, (5) DS-1 fonts,
  (6) DS-3a chassis details, (7) DS-3b 48rem boundary, (8) DS-4
  tooltip/context-menu/toast, (9) DS-5 keyboard guide, (10) DS-6a minimum
  window size, (11) DS-7a future icon drawings, (12) DS-8a additional domain
  colors / color palette, (13) DS-8b app icon redesign, (14) DS-8c
  wordmark/logo lockup, (15) DS-13 `docs/design` filenames.
- **DS-6b - DECIDED (2026-12-16):** **single window**. Follow the
  recommendation - keep Fruitboard single-window for v1; multi-window is a
  separate reviewed expansion only if a real need appears.
- **DS-7a - DEFERRED to Astra batch (item 11):** everything will need new
  icons, and Astra will make them - future icon drawings (all Phase 7/8
  surfaces).
- **DS-7b - DECIDED (2026-12-16):** owner approves each new icon drawing
  personally, via screenshots - after the items are created, Astra or Luna
  sends a print, or saves the print of the items in the repository, and
  Gabumon sends it to Gui so he can approve or reject the created icons. Same
  mechanism as the existing Luna-capture rule (prints on a repo branch,
  Gabumon downloads and sends to Gui in main chat). **DS-7b icon set landed
  (2026-12-16, 20:19 BRT):** PR #546 `cbc3c33f5c7bfbb920d9c36c69e9d3dbce2b0670`
  adds the 32 control drawings under `docs/design/icons/`, the Fruitboard
  identity/small lockup, and the updated visual-unification guide with dark
  1280/390 prints; Gui approved the 32 controls, six tabs, and wordmark
  (recorded in the design-system reference), while DS-8b app icon and
  revised DS-8c wordmark visual sign-off remain pending; #546 itself was
  docs/design only with the installed app, packaged icon, and shared tokens
  unchanged at that baseline and no phase status change. **#558 code
  application landed (2026-12-17, 01:18 BRT):** PR #558
  `1c004cef7050f886fd99bf8420c6ca71671f65a6` applies the 32 control drawings
  and tab/shared glyphs in client code and removes `lucide-react`;
  shared/domain drawings outside the 32-control set remain subject to Gui's
  personal screenshot review, and installed captures remain pending.
- **DS-8a - DEFERRED to Astra batch (item 12):** additional domain colors -
  Astra decides / will evaluate the best color palette for the application.
- **DS-8b - DEFERRED to Astra batch (item 13):** whether the installed app
  icon stays the Split Fruit icon or is redesigned is **not decided here**
  (`owner-open-questions-20261215.md:1581`: "DEFERRED to the Astra batch.
  Not decided here."). The icon question goes to the Astra batch as
  **item 13**; no redesign mandate or override of the doc recommendation to
  keep the Split Fruit icon is recorded as decided. **Later direction applied
  pending sign-off:** PR #546 (`cbc3c33f`) recorded the proposed DS-8b peeled
  wireframe fruit app icon based on Gui's drawing, with
  `visual-unification-guide/README.md:3-5` and
  `fruitboard-design-system-reference.md:501-504` stating Gui's visual
  sign-off is still pending; PR #558 (`1c004cef`, 2026-12-17 01:18 BRT)
  copies that SVG into `apps/client/src/assets/fruitboard-small.svg` and
  updates `apps/desktop/src-tauri/icons/app-icon.svg`, `app-icon-small.svg`
  and the regenerated `icon.ico` as documented direction. Gui's personal
  visual sign-off for the new app icon and installed ICO/Explorer/taskbar/
  window checks remain pending; see Section 8 C8 for the stale doc lines.
- **DS-8c - DEFERRED to Astra batch (item 14):** in-app wordmark/logo lockup -
  leave it for an Astra decision too. **Astra batch is now 15 items:** (1)
  BW-5 touch, (2) LP-4 feed, (3) BW-4 pagination, (4) RL-1 Releases tab,
  (5) DS-1 fonts, (6) DS-3a chassis details, (7) DS-3b 48rem boundary, (8)
  DS-4 tooltip/context-menu/toast, (9) DS-5 keyboard guide, (10) DS-6a minimum
  window size, (11) DS-7a future icon drawings, (12) DS-8a color palette,
  (13) DS-8b app icon redesign, (14) DS-8c wordmark/logo lockup, (15) DS-13
  `docs/design` filenames. **Later direction applied pending sign-off:** PR
  #546 (`cbc3c33f`) recorded the revised DS-8c lockup using the DS-8b fruit,
  `fruit` in ink, `board` in blue (`--wordmark-blue`, `#62a9ed`) and `fb-01`
  in Mix green (`#35d07f`), with Gui visual sign-off pending; PR #558
  (`1c004cef`, 2026-12-17 01:18 BRT) applied it to the rail wordmark
  (keeping the blue `board` and green suffix on active and inactive Home via
  a separate Home indicator) pending that sign-off; see Section 8 C8.
- **DS-9 - DECIDED (2026-12-16):** **one theme only for the foreseeable
  future - dark-only, no light mode scheduled**
  (`owner-decisions-20261216.md:305-306`). This differs from the
  recommendation, which kept dark mode deferred as a separate future theme.
  **Code applied by PR #558 (`1c004cef`, 2026-12-17 01:18 BRT):**
  `packages/ui/src/tokens.css` now declares `color-scheme: dark` (with dark
  role tokens and the light theme values/fallback removed), and
  `apps/client/index.html` sets the dark color scheme; tests assert no light
  `color-scheme` remains. The earlier shipped light-token follow-up quoted in
  Section 8 C6 is historical and resolved; no owner acceptance of Phase 6 is
  implied, and installed captures remain pending.
- **DS-10 - DECIDED (2026-12-16):** follow the recommendation - treat the
  **19 accessibility findings and rendered checks** (axe, keyboard,
  screen-reader/NVDA, forced-colors, reduced-motion, installed Luna evidence)
  as a **required program** that lands with each touched component and closes
  before new UI-heavy phases and before public release; record installed
  Windows WebView2/NVDA and rendered contrast evidence separately from
  component tests. Note: PR #539 (docs-only Phase 5 notes/journal improvement
  plan) is merged (`35ce6c05`); that merge is not owner acceptance and does
  not start implementation. PR #562 (hairline stroke/prism-depth code) merged
  with Dots's A11Y-13 Library-shortcut border contrast finding unresolved
  (Section 8 C10) and native/populated/Luna verification pending; no
  acceptance. PR #565 (compact-shell/desktop top-tab nav code) merged with
  Dots's DS-2 label-truncation and shell-scroll-history findings unresolved
  (Section 8 C12); the #565 Luna capture was made and reviewed by Gui
  (leading to docs-only #569), while verification of any #569 implementation
  remains pending; no acceptance.
  PR #561 (docs-only DS-10 re-audit: source/test closed 02/06/07/12, partial
  01/08/13, others open; all seven gate blockers not closed; rendered/
  installed evidence absent at that boundary) merged; partial evidence later
  landed via #576 while #578 fixes A11Y-11 heading focus in code/tests without
  updating those docs (C17), #579 fixes A11Y-10 named detail landmarks,
  adds the dedicated A11Y-07 labelInName fixture and improves Detail header
  portions of A11Y-01/A11Y-03 without updating those docs (C18), #580
  improves/fixes Board portions of A11Y-01/03/08/09/17 without updating those
  docs (C19), #582 improves/fixes the Plugin Explorer portion of A11Y-03/
  A11Y-15 without updating those docs (C20), and #581 improves/fixes
  preference/scan-root portions of A11Y-01/A11Y-03/A11Y-18 without updating
  those docs (C21); rendered/installed evidence remains pending and all seven
  gate blockers remain not closed.
  Dots's missing-regression finding for A11Y-07/12 is recorded in C13
  (the A11Y-07 fixture was later added by #579; A11Y-12 gap remains) and no
  Phase 6 acceptance follows. PR #569
  (docs-only borderless-surface specification, closes #568) merged afterwards;
  implementation began via PR #572 (code/tests only, Dots comment 7819148660
  findings addressed) but screenshots, installed WebView2/populated-state
  checks, contrast/keyboard/forced-colors/text-scaling rendered verification
  and DS-10 evidence remain pending with no acceptance.
- **DS-12a - DECIDED (2026-12-16):** follow the recommendation - adopt the
  **state matrices** already specified by the Board, Library, Detail, and
  visual documents as **complete for current surfaces**; revisit only when new
  surfaces or artwork ship.
- **DS-12b - DECIDED (2026-12-16):** follow the recommendation - distinguish
  invalid/empty project IDs from missing/unknown/deleted IDs with clear return
  actions, preserving the guide's other Detail states.
- **DS-13 - DEFERRED to Astra batch (item 15):** `docs/design` filenames -
  nobody is going to decide this one; Astra can put it on his list. **Astra
  batch is now 15 items:** (1) BW-5 touch, (2) LP-4 feed, (3) BW-4 pagination,
  (4) RL-1 Releases tab, (5) DS-1 fonts, (6) DS-3a chassis details, (7) DS-3b
  48rem boundary, (8) DS-4 tooltip/context-menu/toast, (9) DS-5 keyboard
  guide, (10) DS-6a minimum window size, (11) DS-7a future icon drawings,
  (12) DS-8a color palette, (13) DS-8b app icon redesign, (14) DS-8c
  wordmark/logo lockup, (15) DS-13 `docs/design` filenames.
- **PD-1 - DECIDED (2026-12-16):** follow the recommendation - **keep
  telemetry and crash reporting absent**; if support diagnostics are requested
  later, limit to **explicit local, previewed export of already-redacted logs
  with no automatic upload**. **LP-7a - DECIDED (2026-12-16, 11:25 BRT):**
  project artwork is **COPY into the app (owned copy)**, not a local-file
  reference; matches the document recommendation. **AU-1 - DECIDED
  (2026-12-16, 11:25 BRT):** follow the recommendation - keep v1 to selected
  local NTFS roots with explicit media-read grants; external export folders
  are a separate reviewed expansion. **RM-1 - APPROVED by the owner
  2026-12-16 (11:32 BRT):** both parts accepted - (1) per-phase status table,
  closed vocabulary, and maintenance rule; (2) recurring re-verification
  accepted into the general watch and now ACTIVE: the watch-job body wording
  update was applied on 2026-12-16 (~20:43 BRT, Gui-approved via
  cron.update), and live re-verification reads the Last verified stamp live
  from this note. **Walkthrough status:** all 79
  questions are decided/deferred (RM-1 approved; PP-2 and PP-3 later decided
  2026-12-16 11:44-11:47 BRT). No walkthrough loose ends remain.
- **Missing/blocking:**
  - No Phase 6 checkpoint/acceptance; Phase 5 checkpoint says no Phase 6 work
    should start before its owner acceptance (`phase5-checkpoint-refresh-20261215.md:668-669`),
    yet Phase 6 work is already merged - working-ahead.
  - **DS-10 accessibility re-audit (merged #561, docs-only, 2026-12-17 13:55
    BRT, baseline `1c004cef`):** source/test status at that audit boundary is
    CLOSED for A11Y-02, 06, 07 and 12; PARTIAL for A11Y-01, 08 and 13; OPEN
    for A11Y-03, 04, 05, 09, 10, 11, 14, 15, 16, 17, 18 and 19 (A11Y-11 was
    later fixed in code/tests by #578, C17; A11Y-10 named detail landmarks
    fixed and A11Y-07 dedicated labelInName fixture added in code/tests by
    #579, with Detail header portions of A11Y-01/A11Y-03 improved, C18; Board
    portions of A11Y-01/03/08/09/17 improved/fixed by #580, C19; Plugin
    Explorer portion of A11Y-03/A11Y-15 improved/fixed by #582, C20;
    preference/scan-root portions of A11Y-01/A11Y-03/A11Y-18 improved/fixed by
    #581, C21; Export picker A11Y-15 portion improved/fixed by #584, C22;
    tests-only A11Y-13/A11Y-14/A11Y-16 regression guards added by #586, C23;
    Library scan portions of A11Y-03/A11Y-05/A11Y-08 improved/fixed by #587,
    C24; A11Y-19 and A11Y-03 pagination-notice slice improved/fixed by #590,
    C25;
    docs not updated). All seven gate blockers remain not closed
    (01/08 partial; 03/09/15/16/17 open); rendered axe with contrast,
    keyboard/focus traces, NVDA, forced-colors, reduced-motion and installed
    Luna evidence were not executed and missing rendered evidence keeps the
    DS-10 release bar open. #571 docs-only audit on boundary `456306a6`
    confirms no post-re-audit merge closes the seven gate blockers and records
    Gui's 2026-12-17 17:17 BRT order for Luna (`mcp:8630f2a8`) to collect the
    DS-10 installed-app evidence (build/install/run, rendered axe/contrast,
    keyboard/focus, forced-colors, reduced-motion and NVDA if installed); the
    owner path is collect evidence, not accept-or-defer; partial evidence later
    landed on main via #576, with gaps remaining. PR #572 (merged after that audit) changes CSS/controls only and
    adds no rendered/installed evidence, and PR #573 (also merged after the
    audit) adds Board/Library filter controls (including disabled album/genre
    selects and creation-date inputs) without screenshots or rendered/installed
    checks, so the seven gate blockers and rendered DS-10 bar remain open.
    Dots's audit comment on PR #561 (2026-12-17T09:15:48Z) found A11Y-07 and
    A11Y-12 lack the specific regression tests while labeled CLOSED
    (code/test); merged audit keeps the labels with gap notes (C13). A11Y-07's
    dedicated fixture was later added by #579 (C18), while A11Y-12's
    class-assertion gap remains. No client code/tests or phase acceptance
    changed by those audits. Manual
    visual/accessibility review of the #573 Board/Library filter controls in
    responsive, keyboard, focus, contrast and forced-colors states remains
    pending; #571 confirms one-click Board editing remains behind `<details>`,
    and the owner-classified expanded Board/Library filter model has since
    merged via #573 without owner acceptance (album/genre storage/data and
    rendered evidence pending).
  - **#590 Library pagination focus and persistent notice (merged 2026-12-18,
    11:13 BRT; code/tests only):** consumes `pendingPageFocus` on any terminal
    (`pageState.kind !== "loading"`) commit and attaches `listHeadingReference`
    to empty, no-match and error headings as well as populated results while
    respecting later user interaction; includes the page number in empty-page
    announcements; keeps `paginationNotice` polite `role="status"`
    `aria-atomic="true"` mounted before snapshot restarts; marks
    `pageAnnouncement`, `scanNotice` and `scanAlert` with `aria-atomic="true"`
    and separate classes. No docs updated: #561 re-audit/guide still show
    A11Y-19 OPEN and A11Y-03 OPEN (C25); rendered keyboard, forced-colors and
    NVDA/installed-app evidence remain necessary and wider A11Y-03 surfaces
    remain; none of the seven gate blockers is recorded closed, and no DS-10
    closure or Phase 6 acceptance is recorded.
  - **#587 Library scan feedback and disabled scan-control reasons (merged
    2026-12-18, 09:56 BRT; code/tests only):** keeps separate atomic polite
    (`scanNotice`) and urgent (`scanAlert`) scan transition regions mounted
    without announcing counter updates (clearing on root change and announcing
    stopped runtime or scan-status errors once), and associates disabled
    scan/retry/cancel controls in the selected-root scan bar and scan status
    card with visible `disabledReason` explanations via `aria-describedby`
    (`useId`). No docs updated: #561 re-audit/guide still show A11Y-03 OPEN,
    A11Y-05 OPEN and A11Y-08 PARTIAL (C24); rendered axe, keyboard/focus
    traces, installed WebView2/NVDA speech, forced-colors and reduced-motion
    evidence remain outstanding and other A11Y-03/A11Y-08 surfaces remain; none
    of the seven gate blockers is recorded closed, and no DS-10 closure or
    Phase 6 acceptance is recorded.
  - **#586 accessibility contrast/reduced-motion regression tests (merged
    2026-12-18, 08:29 BRT; tests only):** adds alias-aware color-token
    resolution and contrast assertions for stage colors on dark planes plus
    primary/secondary key fills, search and focus colors bound to current
    desktop CSS declarations; adds reduced-motion CSS assertions and Library
    scan queued/running/cancel tests with simulated matchMedia preference
    changes. No docs updated: #561 re-audit/guide still show A11Y-13 PARTIAL,
    A11Y-14 OPEN and A11Y-16 OPEN (C23); token/jsdom tests are not rendered
    contrast or motion evidence and no finding is claimed closed; focus-ring
    geometry, routed states, installed reduced-motion, rendered contrast, axe
    with contrast/incomplete classification, forced colors, keyboard traces
    and NVDA remain outstanding; none of the seven gate blockers is recorded
    closed, and no DS-10 closure or Phase 6 acceptance is recorded.
  - **#584 Export picker accessibility relationship (merged 2026-12-18, 07:45
    BRT; code/tests only):** omits `aria-controls` on manual export picker
    trigger while picker absent, uses stable instance-specific IDs for picker/
    candidate select/manual heading via `useId`, and tests closed/open/reopened
    states, two simultaneous instances, keyboard focus, lazy candidate reads
    and preserved selection/association behavior. No docs updated: #561
    re-audit/guide still show A11Y-15 OPEN (C22); other A11Y-15 surfaces remain
    and unrelated whole-panel IDs may still collide when multiple entire panels
    mount. No rendered/installed accessibility evidence; none of the seven gate
    blockers is recorded closed, and no DS-10 closure or Phase 6 acceptance is
    recorded.
  - **#581 preference/scan-root accessibility (merged 2026-12-18, 05:19 BRT;
    code/tests only):** keeps separate atomic polite status and urgent alert
    regions mounted for preference and scan-root actions including working/
    success messages and across load failure/retry/success; restores focus
    after preference saves and root enabled/audio toggles unless later
    interaction cancels the request; keeps both add-folder action names stable
    while announcing the working action in persistent status; tests cover
    delayed/failed toggles, later-focus preservation, stable names and load
    transitions. No docs updated: #561 re-audit/guide still show A11Y-01
    PARTIAL, A11Y-03 OPEN and A11Y-18 OPEN (C21); A11Y-01/A11Y-03 remain gate
    blockers and other areas remain, A11Y-18 is not a gate blocker. No
    rendered/installed evidence (NVDA deferred by owner per PR body); none of
    the seven gate blockers is recorded closed, and no DS-10 closure or Phase
    6 acceptance is recorded.
  - **#582 Plugin Explorer disclosure/refresh accessibility (merged
    2026-12-18, 04:53 BRT; code/tests only):** keeps hidden Explorer body and
    plugin-match containers mounted while contents mount only when open, scopes
    disclosure and nested detail IDs per React instance/group via `useId`,
    preserves and transfers the legacy `plugin-explorer-title` navigation focus
    hook with unique labels, and keeps one persistent polite status region
    announcing loading, updated, limited, unavailable and read-failure outcomes
    without a duplicate alert; tests cover simultaneous instances/aliases,
    unique stable targets, collapse/reopen without eager detail reads, refresh
    transitions and focus-hook transfer while preserving #577 installed
    inventory. No docs updated: #561 re-audit/guide still show A11Y-03 OPEN and
    A11Y-15 OPEN (C20); other A11Y-03/A11Y-15 surfaces remain (Project
    Details, Board panels, Export picker, Timeline). No rendered/installed
    evidence (NVDA deferred by owner per PR body); none of the seven gate
    blockers is recorded closed, and no DS-10 closure or Phase 6 acceptance is
    recorded.
  - **#580 Board accessibility feedback (merged 2026-12-18, 04:25 BRT;
    code/tests only):** adds stage-deletion warning id/status/aria-describedby
    focus handling and only-stage reason association, restores focus after
    progress saves, adds persistent polite Board filter-results status
    separate from write feedback (settled results including repeated identical
    counts, no matches, listed scope and clearing), keeps polite status/urgent
    alert regions mounted for Board settings/note/journal/checklist feedback
    and uses one current checklist action error. No docs updated: #561
    re-audit/guide still show A11Y-01 PARTIAL, A11Y-03 OPEN, A11Y-08 PARTIAL,
    A11Y-09 OPEN and A11Y-17 OPEN (C19). No rendered/installed evidence (NVDA
    deferred by owner per PR body); none of the seven gate blockers is
    recorded closed (Board portions improved/fixed; other A11Y-01/03/08 areas
    remain), and no DS-10 closure or Phase 6 acceptance is recorded.
  - **#578 A11Y-11 startup/fatal error heading focus (merged 2026-12-18,
    00:33 BRT; code/tests only):** fixes the A11Y-11 focus gap in
    `AppErrorBoundary.tsx`/`StartupRouter.tsx` with component tests; no docs,
    migration, styling or installed/rendered evidence changed. The #561
    re-audit and visual guide still list A11Y-11 OPEN (C17); rendered
    keyboard/axe and installed startup/fatal error evidence remain pending
    (NVDA proof deferred by the owner per the PR body), all seven DS-10 gate
    blockers remain not closed, and no DS-10 closure or Phase 6 acceptance is
    recorded.
  - **#579 project-detail accessibility navigation (merged 2026-12-18, 03:52
    BRT; code/tests only):** removes repeated named detail-section landmarks
    while keeping contextual headings (A11Y-10), adds dedicated
    SavedNoteSequence labelInName regression for first/short-final/collapse
    note batches (A11Y-07), and improves Detail header portions of A11Y-01 and
    A11Y-03 (focusable `aria-disabled` pending actions, duplicate activation
    suppression, persistent status/alert regions, project-wide stage pending/
    error state across location changes, late open-result discard, terminal-
    advance focus handling). No docs updated: the #561 re-audit/guide still
    show A11Y-10 OPEN, the A11Y-07 fixture pending and the old A11Y-01/03
    Detail snapshot (C18). No rendered/installed evidence (NVDA deferred by
    owner per PR body); A11Y-01 remains PARTIAL and A11Y-03 OPEN among the
    seven gate blockers, all seven remain not closed, and no DS-10 closure or
    Phase 6 acceptance is recorded.
  - **#577 device-local inventory view (merged 2026-12-18, 01:16 BRT;
    client code/tests/styles only; no docs/migration):** adds the Plugins
    inventory view alongside saved references with strict decoding/native
    adapter/deterministic fake, source disclosure, refresh/cancel, fixed
    filters, bounded artifact/class paging, folder management, inline clear
    confirmation, inert untrusted text and component/accessibility tests;
    inventory stays separate from saved references. Installed-device rendered
    evidence at desktop/narrow/200% text, visual/keyboard/contrast/
    forced-colors/reduced-motion/performance qualification and docs/ADR
    updates are deferred to PP-4 slice 7; no DS-10 or Phase 6 acceptance.
  - **#562 hairline stroke/prism-depth follow-up (merged 2026-12-17, 08:53
    BRT):** the PR reports local headless-Chromium checks only; native Tauri
    launch, populated Library/Board/Project Detail/Export states, final
    comparison with the genuine #558 captures, and the planned Luna capture
    on merged main remain pending. Dots's audit comment on PR #562
    (2026-12-17T09:33:26Z) flags the Library shortcuts' 1.93:1 wall-vs-surface
    contrast after the light bottom outline/drop shadow removal against
    A11Y-13's 3:1 functional-border requirement (Section 8 C10); PR #572 later
    replaces shared button hairline edges with borderless filled keys in
    source, but no token-guard/rendered contrast measurement or owner acceptance
    exists, so A11Y-13 remains partial/C10 not rendered-closed. The 400x844
    primary nav below the initial viewport behavior at #562 is addressed by
    #565 (below).
  - **#565 compact-shell/desktop-nav follow-up (merged 2026-12-17, 11:24
    BRT):** code/tests only; local headless Chromium measurements only, no
    screenshots or claimed visual evidence in the PR; the post-merge Luna
    capture was subsequently made (capture commit `795c15c4`) and Gui reviewed
    its Library/Board prints at 13:01 BRT, directing the #569 borderless
    specification (below); captures of that not-yet-implemented specification
    remain pending. Dots's low-height collapse finding was fixed in
    `43b5bf8a` and confirmed resolved; two findings remain unresolved on
    final head `37470d96` (no author fix/reply): `.app-shell` scroll position
    is not captured/restored in `shellSession.ts` navigation snapshots (on a
    low-height shell, Back from Detail can restore the wrong external scroll;
    Section 8 C12), and the desktop disabled Project reason was truncated to
    "choose a project..." with ellipsis although DS-2 says never truncate
    labels (Section 8 C12); PR #572 later sets that reason to wrap in source
    pending rendered confirmation, while the `.app-shell` scroll-history
    finding remains unresolved in `shellSession.ts`. Not owner accepted.
  - **#569 borderless-surface specification (merged 2026-12-17, 16:53 BRT,
    docs-only, closes #568):** specification only, with no CSS, component,
    asset or runtime change at merge; implementation began in PR #572 (below),
    which adds the disabled Project-reason wrap in source pending rendered
    confirmation while `.app-shell` scroll position remains missing from
    navigation history. The specification preserves DS-2
    readability (the complete disabled Project reason may wrap at both widths)
    and records a separate narrow Library check: on Luna capture, scroll
    within main to show the clipped paragraph continuation and tab to the
    action, because removing lines cannot recover lost text. Dots's audit
    reported no new findings preventing review and recalculated the tightest
    contrast pairs without running the app; rendered contrast, keyboard/NVDA/
    WebView2 evidence, new Luna captures and Gui's visual acceptance of the
    implemented result remain pending. The merged guide/reference still label
    the treatment "proposed" / "proposed for Gui's review" (C16); their
    no-implementation substance remains true at the #569 merge. Not owner
    accepted; no Phase 6 acceptance.
  - **#572 borderless dark UI and revised action keys (merged 2026-12-17,
    20:18 BRT; application code/tests only):** begins the #569 treatment with
    new panel/card/tab/action/scrollbar roles, zero decorative border-width
    tokens while preserving independent focus, `visual-treatment.css` and
    `navigation-treatment.css` imported by the desktop entry, borderless
    cut-corner controls/planes/fields/navigation, revised key faces and
    explicit action priority (empty-Board manage folders primary, open library
    supporting; Library/startup retain priority; scan/retry supporting); Dots
    comment 7819148660 findings fixed in final code with selector/action tests;
    final head `8406007d`, checks 15/15 green; no docs/migration/parser/notes/
    storage change. Screenshots and installed Windows WebView2 desktop/narrow
    populated states, long Library names, keyboard focus, forced colors, text
    scaling and contrast verification remain pending; the remaining
    surface/control inventory still needs review against #569; this is not
    visual or DS-10 sign-off. The disabled Project reason wrap is added in
    source (C12 rendered confirmation pending) and the old hairline key edges
    are replaced by borderless filled keys, while A11Y-13 token guard/rendered
    measurements remain pending (C10); no Phase 6 acceptance.
  - **#573 Board/Library filter controls (merged 2026-12-17, 22:54 BRT;
    application code/tests plus checkpoint-doc annotation; no migration):**
    adds Board filter controls (rating, priority, disposition, query with
    help text, all/any tag matching, disabled album/genre selects, filtered
    count/no-match states, Clear filters and error recovery) and Library filter
    controls (query, stage ID, favorites, rating, priority, disposition, tags
    all/any, disabled album/genre inputs with a note that they will be
    available when data is stored, creation-date from/to fields and
    `createdNewest`/`createdOldest` sorts), plus saved project creation-date
    range filtering in storage and Board filter preservation in shell session
    state. No screenshots or installed Windows WebView2/rendered axe/keyboard/
    focus/contrast/forced-colors/text-scaling/Luna captures were run; manual
    visual/accessibility review remains pending. Not DS-10 or Phase 6 sign-off;
    no phase label change.
  - Project artwork remains design-only (#490); **LP-7a decided 2026-12-16:
    project artwork is COPIED INTO the app (owned copy), not a local-file
    reference - matches the document recommendation**; LP-7b decided
    (embedded FLP artwork behind a separate bounded parser spike, no
    current-scope promise; project artwork limited to user-assigned local
    images for now); LP-8 shared image-asset policy decided 2026-12-16 (see
    below), its UX sub-items still open.
  - **LP-8 correction (2026-12-16):** LP-8 is **not** open research - the album
    artwork standards research already exists in merged PR #518 `6c9e4186`
    (`docs/review/phase8-grouping-release-rules/streaming-album-cover-standards.md`,
    checked 2026-12-15). Release-cover validation profile FC-1..FC-9: exactly
    3000x3000, 1:1 square, JPEG `.jpg` only, RGB/sRGB 24bpp no alpha, no
    embedded ICC/orientation metadata, `<10,000,000` bytes, 300 DPI metadata
    SHOULD / >=72 DPI MUST, no upscaling, human content checklist.
    The merged #518 profile originally said non-conforming images are rejected
    non-destructively and refused as release cover by default. **RL-9a
    (2026-12-16) REFINES that rule:** cover validation is **advisory guidance,
    not an upload block** - the app recommends 3000x3000 as the streaming
    standard and guides the user to upload following streaming album-art
    standards, but **never rejects or blocks other resolutions**; unfinished
    art must be uploadable because the correct resolution may not exist yet.
    No Apple-first 4000x4000 export mention in v1. **LP-8 research part:
    CLOSED by the ordered docs update, merged via PR #541 `43e1f840`
    (2026-12-16):** `docs/review/owner-open-questions-20261215.md` was
    updated - pre-#541 stale "open PR #518" references (lines 8, 67, 529, 721,
    747) corrected to merged PR #518 (SHA `6c9e4186`) with a link to the
    standards doc; at baseline `43e1f840` (unchanged at `35ce6c05`,
    `9740d7da`, `54df8bda`, `51f29858`, `3ba27e03`, `656bdbb5`, `4b4df4bc`,
    `d3bcd4ca`, `5b8a1413`, and `2bd67e61`), #518 appeared at lines 4, 10, 72,
    524, 541, 740, 766, 778; after PR #545 annotations, at baseline `6c877538` (unchanged at
    `c4830299`) #518 appeared at lines 4, 10, 72, 566, 572, 589, 804, 810,
    832, 838, 850; at baseline `8c18ec0a` (#554 RM-4 clarification) #518
    appears at lines 4, 10, 72, 574, 580, 597, 812, 818, 840, 846, 858;
    FC profile summary recorded in LP-8, and LP-8 narrowed to the owner
    decision. **LP-8 shared image-asset policy - DECIDED 2026-12-16:**
    project artwork follows the **same policy** as the release cover - one
    shared image-asset policy (FC-1..FC-9 profile from merged PR #518) for
    project artwork and release covers; and **Library rows show display-only
    artwork, no quick-assign shortcut unless proven useful later**. Both
    decisions were recorded in `owner-open-questions-20261215.md` via merged
    PR #541 `43e1f840`. Thumbnail/cache behavior and removal-confirmation
    wording were not separately decided - recorded as design-doc follow-ups,
    not owner decisions. LP-8 is fully decided. LP-9 is decided (50 timeline
    entries/page and 500-row journal read bound accepted as v1 limits); LP-7a
    is decided (owned-copy project artwork).
- **#595 DS-10 partial fixes (merged `7b2ed0d8`, Gui go 2026-12-18 17:04 BRT):**
  A11Y-01 Board fields/tags focus restore and load-more `aria-disabled`
  retention close the C26 residual in code/tests; A11Y-03's three named
  conditional alerts are now always-mounted (caveat: no dedicated transition
  tests for Library refresh-error/tagError instances); A11Y-16 contrast
  coverage extended with documented exemptions. Recount: CLOSED 17/19,
  PARTIAL 13 (search-border declaration linkage still missing) and 16
  (rendered-pass subpart open), OPEN none (C28). Rendered axe, NVDA,
  forced-colors and installed traces remain outstanding per the PR body
  (NVDA deferral unchanged; #399 intentionally stays open), so the DS-10
  release bar stays open and no Phase 6 acceptance is recorded.
- **#596 scan-root audio playback availability (merged `7750d332`,
  2026-12-18 19:57 BRT; final head `3e3d511a`):** Preferences disables
  the audio-permission switch with an `aria-describedby` explanation when
  the current build lacks media playback (`mediaPlaybackAvailable` in the
  health response; older hosts read as unknown, retryable without
  changing the saved grant) and Windows Foundation CI now exercises the
  health envelope with and without the `media-playback` feature. No DS-10
  finding is claimed closed, so the C28 recount stands; no screenshots or
  manual visual/accessibility verification (PR body), #399 stays open,
  and no Phase 6 acceptance is recorded.
- **#597 scan-console in default build (merged `6aebb3a3`, 2026-12-18
  21:19 BRT; final head `e83162a9`):** `default = ["scan-console"]` ships
  the scanner host/worker in standard builds, while `analysis-jobs`,
  `plugin-inventory` and `media-playback` remain opt-in. Packaging-smoke
  now requires the seeded custom workflow stage (`customStageId`) to
  survive reinstall/relaunch instead of whole-database byte-identity on
  default-mode relaunch (scanner sessions change operational rows; both
  uninstalls and the `-AnalysisJobs` snapshot checks remain). No DS-10
  finding is claimed closed (C28 stands) and no Phase 6 acceptance is
  recorded; `ARCHITECTURE.md` hidden-runner wording is stale (C29).
- **#599 unsupported Drive add action removed (merged `887b2c65`,
  2026-12-18 22:04 BRT; final head `76a0b9d4`):** Preferences no longer
  offers the "add Google Drive virtual drive (experimental)" button or
  its help text, and the dead `ScanRootMode` threading is gone
  (`addFolder()` takes no mode); add-folder flow is unchanged and an
  already-stored `driveVirtual` root still shows its
  "Google Drive virtual drive · experimental" badge. This implements
  RM-8 (experimental add action not supported; Drive is a later-phase
  exploration item). Code/tests only (2 files; no migration, native,
  storage or docs change), checks 15/15 green, no closing references,
  #399 stays open. No DS-10 finding is claimed closed (C28 stands) and
  no Phase 6 acceptance is recorded; `owner-open-questions` RM-8 context
  wording is stale (C30).
- **Next checkpoint:** no Phase 6 checkpoint exists; gate sequence/checkpoint
  question is RM-1 (`[OWNER DECISION PENDING]`).

### Phase 7 - Audio Exports (`working-ahead`; renumbers to Phase 8 by decided renumbering)

- **Prior re-verification (2026-12-20 at 94ea4f99):** PR #609 allows a
  saved media-read grant to be revoked in builds without media playback; #622
  removes duplicate announcements from export playback notices. Neither
  changes the accepted entry gate, settles final A5 numeric limits, or records
  Phase 7 exit acceptance. Issue #503 remains open; Phase 7 remains
  working-ahead.
- **Current re-verification (2026-12-20 at 6be1fee3):** PR #640 changes the
  explanation for disabled playback in a build without the media-playback
  feature and preserves revocation of an existing grant. It does not enable
  playback, settle the final A5 limits, or record Phase 7 exit acceptance.
  Issue #503 remains open; Phase 7 remains `working-ahead`.

- **Done:**
  - Entry gate accepted: [phase7-media-threat-model/README.md](phase7-media-threat-model/README.md)
    "Accepted 2026-12-15 by the owner, with amendments A1-A8 incorporated.
    Phase 7 entry gate: accepted." merged via PR #498
    `5c16d5c30802b979ff0e9958c0c6e70e79e1313f`.
  - Implementation slices merged: #510
    `4cb87d4067b356210102def28309d2bf90d1272c` (export enumeration, migration
    020), #515 `b0fff3d6e96d09142db4ee7dc69222f00a97de43` (matcher, migration
    021), #522 `cf9de718081c3430e69bf6bdd7361622f581f859` (confirmation/manual
    override, migration 022), #527
    `1fba5b528ed2bf17d80bc0fd6057b121762e23a9` (safe local media protocol,
    migration 023; includes A5 numeric limits table and installed WebView2
    protocol evidence), #530
    `1f2f6526c5396de515a497c3add54c3a76e4c18d` (accessible desktop player),
    #531 `3895d94c3374093d0884484f17dff5701622e9da` (unavailable-export
    recovery, migration 024); fixes/docs #523
    `18b35ff26d655184ccbdf1e9fc0c39e18119c690`, #526
    `90c3df57e5360444e55c4c077275d1c2918000fd`.
  - Review records exist under `docs/review/phase7-*` for issues #503-#508;
    issues #504, #505, #506, #507, #508 are CLOSED COMPLETED on live GitHub.
  - AU-3 audio streaming measurement record: #549
    `5b8a141335223c69cf1e9ed406f014076a4a26e6`
    (`docs: record Phase 7 audio streaming measurement (AU-3)`) adds
    `docs/review/phase7-audio-streaming-measurement-20261216/README.md` plus
    measurement-only scripts (`scripts/lib/synthetic-audio-masters.mjs`,
    `scripts/generate-synthetic-audio-masters.mjs`,
    `scripts/measure-phase7-audio-streaming.mjs`); records synthetic
    WAV/MP3/FLAC master streaming/seeking/session measurements and a
    47-variant decoder-limit matrix; no application source, acceptance
    wording, or numeric budget change; final A5/AU-3 numeric limits remain an
    owner decision.
  - AU-5 ADR-009 record: #543 `2bd67e6178395bbd056591bc86b49b488de347eb`
    (`docs(adr): record dedicated Rust-protocol audio transport (ADR-009)`)
    adds `docs/adr/009-dedicated-rust-audio-transport.md` and its
    `docs/adr/README.md` index row; records the dedicated Rust URI-scheme
    protocol (`fruitboard-media`) with opaque session token in the request URL
    query, packaged/development origin rules, installed WebView2 evidence
    requirements, and rejected generic asset protocol; docs-only, no
    application source or behavior change; the ADR records the AU-5 decision
    only and implementation/evidence remain pending.
- **Accepted:** entry gate only (2026-12-15). No Phase 7 exit checkpoint or
  exit acceptance was found (`[OWNER DECISION PENDING]`).
- **Missing/blocking:**
  - No Phase 7 exit checkpoint/acceptance.
  - Player README states: "Installed WebView2 end-to-end playback evidence with
    the final custom controls is completed at the Phase 7 exit gate (A8)"
    (`phase7-player-507/README.md:268-273`); the protocol slice has installed
    WebView2 evidence, but final player end-to-end installed qualification is
    deferred to exit.
  - A5 numeric limits are implemented/documented in the #527 README section 4
    (header probe 64 KiB, 1 byte-4 GiB supported size, 16 MiB response cap,
    1 active session, 4 concurrent requests, 10-minute session, no duration
    ceiling, single range, no auto-retry). AU-2 decided format-based allowlist
    with no new numeric limits and the 4 GiB exclusion kept; AU-3 accepted
    one-global-stream + bounded single-range principles now, with final
    numbers set only after representative synthetic master measurements and
    browser-decoder limits documented. **Measurement record merged 2026-12-16
    via PR #549 `5b8a141335223c69cf1e9ed406f014076a4a26e6`**
    (`docs/review/phase7-audio-streaming-measurement-20261216/README.md`;
    synthetic-master streaming, seek, session/revocation, and 47-variant
    decoder-limit measurements). Threat model text still says numeric limits
    "remain unaccepted until measured" (lines 496-525, 905-907, 1009-1014);
    measurement is now recorded, while final numeric limits remain an owner
    decision.
  - Live issue #503 remains OPEN even though PR #510 merged; no disposition
    comment was recorded. Open questions AU-1..AU-8 in
    `owner-open-questions-20261215.md` were all decided on 2026-12-16 (AU-1
    last at 11:25 BRT: keep v1 selected local NTFS roots with explicit
    media-read grants; external export folders a separate reviewed expansion;
    AU-2..AU-8 as recorded above). A5 final numeric numbers await the owner's
    decision after the synthetic master measurements recorded via PR #549
    (AU-3).
  - **AU-2 - DECIDED (2026-12-16):** format-based only - the allowlist is
    **WAV PCM, MP3, FLAC** by file format; **no new numeric limits** for size,
    duration, sample rate, or channel count. The existing **4 GiB exclusion
    stays as-is**. Reasoning: a gigantic file might affect performance, but a
    4 GB audio file is very unlikely, so no new limit now; revisit only if
    gigantic files ever show a real performance impact.
  - **AU-3 - DECIDED (2026-12-16):** follow the doc recommendation - accept
    the **one-global-stream** and **bounded single-range** principles now;
    set final numbers only after representative synthetic master measurements,
    and document what the browser decoder cannot enforce. **Measurement record
    merged 2026-12-16 (17:06 BRT) via PR #549**
    `5b8a141335223c69cf1e9ed406f014076a4a26e6` (measurement only; final numeric
    limits remain an owner decision; no Phase 7 exit acceptance).
  - **AU-4 - DECIDED (2026-12-16):** follow the doc recommendation - explicit
    per-root audio-read toggle, **off by default for new and existing roots**,
    with a clear explanation and a one-time prompt on first audio use;
    revoking stops playback but preserves export rows and association history.
  - **AU-5 - DECIDED (2026-12-16):** follow the doc recommendation - approve
    the **dedicated Rust-protocol ADR** and the **opaque-query transport**;
    require packaged and development origin tests plus installed WebView2
    evidence; keep the generic asset protocol rejected. **ADR-009 record
    merged 2026-12-16 (17:34 BRT) via PR #543**
    `2bd67e6178395bbd056591bc86b49b488de347eb` (`docs-only`; records the
    dedicated Rust URI-scheme protocol and opaque-query transport;
    implementation and required packaged/development origin and installed
    WebView2 evidence remain pending).
  - **AU-6 - DECIDED (2026-12-16):** follow the doc recommendation - show all
    candidates with an explicit **"unreviewed"** state and recency-ordered
    suggestions; let users confirm/reject/ignore; never hide or classify by
    name alone.
  - **AU-7 - DECIDED (2026-12-16):** follow the doc recommendation - keep
    discovery **metadata-only**; if duration/sample-rate/channel values are
    shown, extract only a **bounded fixed-prefix header** at explicit
    confirm/play or a reviewed metadata action, with fixed unsupported
    outcomes.
  - **AU-8 - DECIDED (2026-12-16):** follow Gabumon's opinion (same as the
    doc recommendation) - keep the **fail-closed refusal for v1**; if a
    legitimate workflow needs hardlinked exports, add a separate reviewed
    policy with explicit user confirmation showing why playback is ambiguous.
    Block 5 (Audio exports, playback and media) is now complete (AU-1 decided
    2026-12-16: keep v1 selected local NTFS roots with explicit media-read
    grants; external export folders a separate reviewed expansion). Block 6
    (Backup, restore and data lifecycle) followed BR-1..BR-5.
  - Default desktop build features are `default = ["scan-console"]` in
    `apps/desktop/src-tauri/Cargo.toml` since PR #597 (`6aebb3a3`,
    2026-12-18 21:19 BRT): scanning is compiled in by default, while the
    media (`media-playback`), `analysis-jobs` and `plugin-inventory`
    features remain opt-in. RM-5
    first-run guided setup (folders/paths/scanner, persisted across opens;
    app does not open ready to use) was decided 2026-12-16; implementation
    remains future work.
- **Next checkpoint:** Phase 7 exit checkpoint is the natural next gate for
  this phase, but no document exists and RM-1 asks the owner which checkpoint
  comes next (`[OWNER DECISION PENDING]`).

### Phase 8 - Releases (`blocked`; renumbers to Phase 9 by decided renumbering)

- **Current re-verification (2026-12-20 at 94ea4f99):** PR #636 adds a
  Releases route with an unavailable state while release data is absent. It
  adds no release/album/genre/artwork data or tables and does not clear the G1
  or B1-B8 prerequisites; no Phase 8 checkpoint or acceptance was found.
  Phase 8 remains blocked.

- **Done (design/decisions only):** prep #499
  `584c47b9cc8df8d03df95a3ed1a245854d47c51a`; owner decisions #512
  `e9138e3fed243288af4b5e85766062f6f9a91018`; Kanban filter/Board direction
  #513 `e769116f7660988c20ade9031e4a6258519c2df5`; streaming album-cover
  standards #518 `6c9e4186ee2579a97db9711620bfe95ab5a1d183`; link fix #524
  `3fbf0668c460f2dc395833f2473eefa279af2004`; and #571
  `dcb7364b668d6b39ef65f1ffc157fffd01bd3067` (docs-only adds
  `docs/review/phase-8-gate-readiness-20261217.md`, a read-only audit of six
  Phase 5 checkpoint items and Releases preparation (Phase 9, formerly Phase
  8) gate-readiness blockers at audit boundary `456306a6`; explicitly not the
  current Phase 8 Audio Exports gate; no code/migration/acceptance change).
  All are documentation-only.
- **Accepted:** P8-D1 through P8-D17 decisions recorded 2026-12-15; the phase
  gate itself is not accepted. Release, album, genre, cover and allocation
  storage do not exist on verified main: migrations 001-028 contain no logical
  `project`, `release`, `release_track`, `artwork` or genre tables. The
  full-store Board/Library filter contract merged via PR #573 (`db9aece1`,
  2026-12-17 22:54 BRT) without owner acceptance: rating, priority,
  disposition, query expressions, all/any tags, full-store filtered counts and
  Library creation-date ranges/sorts are implemented; album/release and genre
  dimensions are accepted by the contract but their controls remain disabled
  and selected values cannot match until storage/data exists (no parallel
  model invented). Phase 8 Releases remains `blocked`; no release
  implementation or phase acceptance is recorded.
- **Additional owner decisions (2026-12-16):**
  - **BW-1a - DECIDED:** archived projects disappear from the default active
    Board lanes and go to a separate Archive view - they do not appear in the
    same place as active projects. Archived is a reversible project flag
    independent of file presence; archived projects are hidden from default
    active Board lanes, with an explicit Archived filter/view to see them.
  - **BW-1b - DECIDED:** archived projects in Library follow the Board
    (BW-1a) - they disappear from default active Library results and go to a
    separate Archive view, with counts separate from active totals.
  - **BW-2 - DECIDED:** keep the quick-field dispositions as they are - normal,
    abandoned, and deprecated stay as separate creative states, distinct from
    Archived. Do not remove, rename, or fold abandoned/deprecated into
    Archived. Archived remains the single cancelled-like status (P8-D6),
    separate from the disposition field.
  - **BW-3 - DECIDED (already decided in the 2026-12-15 session, confirmed by
    Gui on the 2026-12-16 call):** the built-in Finalized stage is **protected
    from deletion** (rename allowed). Basis: the 2026-12-15 P8-D11 decision -
    only Finalized counts as ready, custom stages cannot become terminal, and
    built-in stages ship with the app; deleting Finalized would leave no
    stage carrying readiness semantics and no way to restore one.
  - **BW-4 - DEFERRED to Astra batch (item 3):** how a user browses beyond
    the 100-card lane cap is **not decided here** - do not mark decided
    (`owner-open-questions-20261215.md:417`). Whether pagination, a
    show-more style control, or another approach is used, and the exact
    pagination contract, are the design work in the Astra design batch
    (item 3) per the Kanban filter plan.
  - **BW-5 - DECIDED** (supersedes the earlier deferred status): touch
    drag-and-drop vs Advance/selector - on **desktop**, both options make
    sense (pointer drag AND touch drag); on a **phone or narrow screen**,
    having **only the touch option** is fine for moving a card. The movable
    unit is a **card** (not a track, not a project). **Astra batching timing -
    DECIDED:** BW-5 touch-interaction design work and all other design-related
    items are gathered and sent to Astra together in **one session**, not one
    at a time; do not launch the BW-5 Astra session now - keep collecting
    design items and batch them for a single Astra session later. Current
    batch (15 items): (1) BW-5 touch interaction on narrow layouts, (2) LP-4
    global activity/journal feed design, (3) BW-4 pagination of cards beyond
    the 100-card lane cap, (4) Releases tab design, (5) DS-1 Archivo/IBM Plex
    Mono font licensing and bundling, (6) DS-3a chassis keys/corner
    screws/grille, (7) DS-3b 48rem boundary rule, (8) DS-4
    tooltip/context-menu/toast interactions, (9) DS-5 keyboard guide as single
    source of truth, (10) DS-6a minimum desktop window size, (11) DS-7a future
    icon drawings (all Phase 7/8 surfaces), (12) DS-8a additional domain
    colors / color palette, (13) DS-8b app icon redesign, (14) DS-8c
    wordmark/logo lockup, (15) DS-13 `docs/design` filenames. Astra batch is
    still NOT launched - it waits for Gui's word once assembled. The
    interaction decision itself is now made.
  - **RL-1 - DEFERRED to Astra batch (item 4):** where releases/albums live
    in navigation and what the first release views are is **not decided
    here** (`owner-open-questions-20261215.md:655`: "DEFERRED to the Astra
    batch. Not decided here."). The Releases tab placement/design question
    becomes Astra batch item 4, together with the other batch items (BW-5
    item 1, LP-4 item 2, BW-4 item 3, DS-1 item 5, DS-3a item 6, DS-3b item
    7, DS-4 item 8, DS-5 item 9, DS-6a item 10, DS-7a item 11, DS-8a item
    12, DS-8b item 13, DS-8c item 14, DS-13 item 15). Astra batch is still NOT
    launched - it waits for Gui's word once assembled.
  - **RL-2a - DECIDED (2026-12-16):** follow the doc recommendation - the
    first slice ships **title and kind only** (`album`/`ep`/`soundtrack`/
    `collection`); description, target release date, actual release date and
    other optional metadata are deferred until a real need appears.
  - **RL-2b - DECIDED (2026-12-16):** follow Gabumon's recommendation -
    release notes are **plain text with a stated length bound for v1**,
    matching the project-note baseline; rich text deferred. Exact bound number
    is an implementation detail, not decided now. Reasons recorded: one
    editor/format; RM-10 rich-formatting work for project notes hasn't started
    yet (don't open the same front twice); release notes are short by nature;
    the bound keeps a giant note from breaking the release view.
  - **RL-2c - DECIDED (2026-12-16):** follow the doc recommendation - display
    **automatic 1..N from order** for v1; keep an optional manual display
    number only if real releases need it. The underlying stable rank still
    controls order.
  - **RL-4 - DECIDED (2026-12-16):** follow Gabumon's recommendation -
    archived albums follow the same rule as archived projects (BW-1a/BW-1b):
    disappear from active release views and the Board album filter, go to the
    Archive view, can be unarchived, and do not count toward active readiness
    totals. Inside the Archive view an album may show its readiness normally.
  - **RL-5 - DECIDED (2026-12-16):** follow Gabumon's suggestion - durable,
    explicitly user-chosen pointers: a **current/master FLP per logical
    project**, a **final export per project** (NOT per album track - the
    per-track album version pointer already covers the album side; a third
    pointer would duplicate it), and a **chosen album version per release
    track**. Never infer "current" from modification time or filename; merge
    reads the persisted current-project-version pointer and shows the selected
    version clearly. "Make current" persists instead of only changing a URL
    param.
  - **RL-6 - DECIDED (2026-12-16):** follow the doc recommendation - the D4
    duplicate/branch rule stands (copy current state, diverge independently).
    The three leftovers are settled as: **copy user-authored current state
    including current journal text AND its revisions**; **keep immutable
    observed activity history scoped to the source (does not copy)**; **album
    track branch enters the same album as a version per P8-D5**. Whether other
    album flags copy is part of the preservation matrix to define before
    implementation.
  - **RL-8 - DECIDED (2026-12-16):** keep the user-facing concepts, badges,
    and filter labels **separate and typed** (Album, Genre, Tags) so an album
    name and a genre name cannot be confused, even if storage is shared.
  - **RL-9a - DECIDED (2026-12-16):** no Apple-first 4000x4000 export mention
    in v1. The app **recommends 3000x3000** as the streaming standard and
    guides the user to upload following streaming album-art standards, but
    **never rejects or blocks other resolutions** - unfinished art must be
    uploadable (the correct resolution may not exist yet). This **refines**
    the merged #518 FC profile's "non-conforming images refused as release
    cover by default" rule: cover validation is **advisory guidance, not an
    upload block**.
  - **RL-9b - DECIDED (2026-12-16):** guidance-only for v1 - no opt-in cover
    fix/conversion flow now; add it later only if usage shows a real need,
    under the #518 constraints (explicit crop rectangle confirmed by the user,
    no upscaling, new derived copy, original kept separately), never silently
    convert. Block 4 (Releases/albums/genre/tags) is now complete. Next:
    block 5, AU-1 (exports outside scan roots).
  - No archive column, command, or UI exists on verified main yet.
- **Missing/blocking - eight gate blockers (reconstructed from the prep
  document's seven dependencies plus RM-1; owner confirmation of the list is
  pending):**

  | # | Blocker | Status on 2026-12-16 |
  | --- | --- | --- |
  | B1 | Phase 7 checkpoint and implementation (prep `:781-789`) | Partly cleared: entry accepted #498; all six implementation slices #510-#531 merged. No Phase 7 exit acceptance; P8-D7 decouples readiness from audio only. Owner decision pending on whether Phase 7 exit is required before Phase 8 implementation. |
  | B2 | Logical project entity / G1 spine (prep `:790-795`; P8-D1/D2) | Open: decided manual-only minimal spine, not implemented; migrations have no logical project table. |
  | B3 | Existing Board and Phase 5 state preservation (prep `:796-799`; P8-D3/D4) | Open: rules decided; Phase 5 acceptance pending (RM-10; #571 audit still open at boundary 456306a6); checkpoint gap #4 implementation merged via #573 without owner acceptance (album/genre storage/data and visual/a11y review pending), gap #5 remains open. |
  | B4 | File-scoped export decisions (prep `:800-803`) | Open: associations exist (migrations 021-022, PRs #515/#522) but are keyed by `project_file_id`; regrouping behavior not implemented. |
  | B5 | Release cover ownership and artwork (prep `:804-814`; P8-D12) | Open: rules and streaming-cover numbers recorded (#518); no cover storage, validation, or UI. |
  | B6 | Migration and backup rules (prep `:815-818`) | Open: SQLite-only backups; no asset manifest/backup policy for copied covers; no renderer backup/recovery UI. |
  | B7 | Board filter read contract (prep `:819-822`) | Partly cleared: specified (full-store filtered counts, AND across categories, user-selectable AND/OR within category, P8-D16/D17) and implemented via PR #573 (native filtering before lane/page limits, rating/priority/disposition/query, all/any tags, Library creation-date ranges/sorts) without owner acceptance; #571 records Gui 2026-12-17 17:12 BRT classification of completing the partial filter model as BLOCKING work, not deferred to Phase 9; album/release and genre storage/data still absent, so those contract dimensions cannot match and controls stay disabled. |
  | B8 | RM-1 formal gate status | **Cleared 2026-12-16:** RM-1 approved by owner - note, closed vocabulary, and maintenance rule accepted. Re-verification ACTIVE: the watch-job body wording update was applied on 2026-12-16 (~20:43 BRT, Gui-approved via cron.update), and live re-verification reads the Last verified stamp live from this note. |

- **#571 gate-readiness audit (docs-only, merged 2026-12-17 19:42 BRT, audit
  boundary 456306a6):** `docs/review/phase-8-gate-readiness-20261217.md`
  evaluates six Phase 5 checkpoint items and Releases preparation (Phase 9,
  formerly Phase 8) readiness blockers, not the current Phase 8 Audio Exports
  gate; all six remain open/partially met at that boundary. Future
  album/release and genre filters are not by themselves blockers of Audio
  Exports. Dots scope findings 7818397094/7818618294 were resolved by report
  title/summary and PR title/body corrections; final head `b57f523d`, checks
  15/15 green; closes no issue. The report records the owner filter-model
  blocking decision (expanded Board/Library implementation in PR #573 was
  unmerged at that boundary and has since merged without owner acceptance;
  album/release and genre storage/data and manual visual/a11y review remain
  pending) and the DS-10 installed-app evidence collection order to Luna
  (`mcp:8630f2a8`, since 17:17 BRT; evidence reported on main via #576, with gaps remaining); no phase label
  changes and Releases remains `blocked`.
- **Owner decisions pending:** decide whether the Phase 5/6/7 checkpoints/exit are prerequisites, waived, or
  re-scoped for Phase 8 (current 9) start; decide P8-D7 scope (per release vs
  global); authorize or defer Phase 8/Releases preparation implementation and
  G1 spine; confirm/revise the reconstructed B1-B8 blocker list. Two related
  post-audit owner directions are recorded in #571 rather than left deferred:
  completing the partial filter model is blocking work (implementation merged
  via PR #573 without owner acceptance; album/release and genre storage/data
  remain absent and manual visual/a11y review is pending), and DS-10
  installed-app evidence was collected via Luna (`mcp:8630f2a8`; partial
  evidence landed via #576, with gaps remaining) (`[OWNER DECISION PENDING]` for the remaining prerequisites).
- **Next checkpoint:** Phase 8 checkpoint is not defined; prerequisite
  decisions must be made first.

### Phase 9 - Analytics (`not started`; renumbers to 10)

No issues, PRs, or design docs; only the ROADMAP outline
(`ROADMAP.md:20-36,512-513`; current label Phase 10 Analytics). Entry gate "Reliable source data" is not met;
no checkpoint. **Accepted:** none. **Missing/blocking:** roadmap outline only;
earlier gates unresolved. **Next checkpoint:** none; RM-1 next-milestone
pending.

### Phase 10 - Work-Time Tracking (`not started`; renumbers to 11)

No issues, PRs, or design docs; the ROADMAP outline calls for a Windows FL
process/window signal spike (`ROADMAP.md:514-515`; current label Phase 11 Work-Time Tracking). Entry gate "Signals
validated on Windows" is not met; no checkpoint. **Accepted:** none.
**Missing/blocking:** no signal spike or session state machine.
**Next checkpoint:** none.

### Phase 11 - Google Drive Sync (`not started`; renumbers to 12)

No issues, PRs, or design docs; ADR-005 exists from Phase 0 architecture, but
the entry gate "Protocol/security/encryption ADR accepted" is not met; no
OAuth/replay/conflict implementation; no checkpoint. **SP-1..SP-5 decided
2026-12-16:** SP-1 provider encryption baseline for v1 (Drive app-data,
minimized payloads; client-side end-to-end encryption stays a later option,
not foreclosed); SP-2 record field-by-field syncable classification and
conflict rules before OAuth work, work-session/activity history behind
explicit preview with per-category opt-out, never sync paths, raw audio,
FLPs, tokens, or logs; SP-3 measure synthetic 10k/100k replay first, preserve
unresolved conflict copies, conservative explicit device-retirement window,
never auto-delete under uncertainty; SP-4 iPhone PWA supports full Board,
notes, tasks, journal, release editing offline with foreground sync (not a
browse/preview-only companion); SP-5 keep everything desktop-local for now,
PWA is only a reference to information stored in the user's Drive, artwork
and audio previews stay desktop-local in v1, PWA content scope is the
Drive-synced subset refining SP-4. **RM-8 decided 2026-12-16:** using the
Google Drive folder is a later-phase item to explore adding to the app; the
experimental "Add Google Drive virtual drive" action in Preferences is
**NOT** a current supported feature; that add action was removed from
Preferences by PR #599 (`887b2c65`, merged 2026-12-18 22:04 BRT;
Phase 6 code/tests only), while already-stored `driveVirtual` roots
retain their mode and badge - removing the unsupported action is not
Drive-sync implementation, so this phase remains `not started`. Drive
support moves to a later phase as an exploration item, with no phase
number assigned yet pending placement.
**Accepted:** none. **Missing/blocking:** protocol conformance/encryption ADR
acceptance and all implementation; SP-1..SP-5 are decided (and annotated in
`owner-open-questions-20261215.md` by PR #545 `6c877538`); exploration-item
placement pending. **Next checkpoint:** none.

### Phase 12 - PWA (`not started`; renumbers to 13)

No issues, PRs, or design docs; entry gate "Sync stable; real-device PoC
passed" is not met; no checkpoint. **Accepted:** none. **SP-4 decided
2026-12-16:** the iPhone PWA supports the **FULL Board** - full Board, notes,
tasks, journal, and release editing offline with foreground sync (not a
browse/preview-only companion). **SP-5 decided 2026-12-16:** keep everything
desktop-local for now; iPhone PWA is only a reference to information stored in
the user's Drive - whatever is not saved to Drive does not appear in the PWA;
artwork and audio previews stay desktop-local in v1; PWA content scope is
exactly the Drive-synced subset (refines SP-4: full-Board editing applies to
the Drive-synced subset only; desktop-local-only data never appears there);
block 8 complete; next block 9 PD-1. **Missing/blocking:** sync not stable; no
real-device PoC; no PWA shell or IndexedDB; design/accessibility questions
remain. **Next checkpoint:** none.

### Phase 13 - Advanced (`not started`; renumbers to 14)

No issues, PRs, or design docs; entry gate "Usage evidence" is not met; safe
rename requires its own filesystem/reference research and threat review
(`ROADMAP.md:521-522`; current label Phase 14 Advanced). Deferred Phase 3 parser fields are explicitly **not**
moved here (owner decision 2026-12-16); Phase 13 remains only the roadmap's
catch-all outline for evaluated optional features; no checkpoint.
**Accepted:** none. **Missing/blocking:** no usage evidence or accepted
advanced-feature epics/ADRs. Future-phase exploration items (auto-updates and
Google Drive folder support) are pending placement and are **not** assigned to
Phase 13 here. **Next checkpoint:** none.

## 5. Phase 3 deferred items and Phase 3 backlog

The six RM-2 deferrals are assigned to the **Phase 3 backlog** as follow-up
slices, one field at a time with preregistered genuine fixtures (owner
decision 2026-12-16; table in Phase 3 section). PP-3 in
`owner-open-questions-20261215.md:1179-1200` (recommendation at 1198-1200;
annotated by PR #545 `6c877538`) recommended tying remaining fields to the
Phase 3 exit and picking one field-backed slice at a time; the owner decided
that placement. No later ROADMAP phase other than the former Phase 13
Advanced (current Phase 14 catch-all) names parser fields, and the owner
explicitly did not move these items there. Phase 3 exit is accepted **with**
this backlog; the generic-parser contract is the exit criterion.

## 6. New dedicated performance phase (decided placement; renumber implemented via PR #545)

- **DECIDED 2026-12-16:** a dedicated performance phase goes **after Phase 6
  (Project Workspace & Polish) and before the former Phase 7 (Audio Exports,
  now Phase 8)**. Phases renumber accordingly: old 7 Audio Exports -> 8, old 8
  Releases -> 9, old 9 Analytics -> 10, old 10 Work-Time Tracking -> 11, old
  11 Google Drive Sync -> 12, old 12 PWA -> 13, old 13 Advanced -> 14; new
  Phase 7 is Performance. PR #545 (`6c877538`) applied this renumbering across
  `ROADMAP.md` and related docs (directory names unchanged). If the phase owns
  the additional app-performance items, Phase 3 keeps only the parser/scanner
  budgets.
- **Scope proposal (for approval):** app-wide performance budgets and
  validation - startup, Board/Library render and scroll, filter/search
  latency, drag-and-drop responsiveness, export enumeration, large-root scan,
  and memory. Entry gate: the surfaces it measures must exist first (after
  Phases 5/6), so qualifying performance before Phases 7/8 gives later work a
  measured baseline instead of discovering slowness after releases ship.
  Placement after Phase 6 matches that entry gate. Detailed scope, entry gate,
  and individual budget targets remain `[OWNER DECISION PENDING]`.
- **Cost recorded honestly:** inserting at Phase 7 renumbers old Phases 7-13
  to 8-14 - a one-time docs/renumbering cost. This note itself does **not**
  edit `ROADMAP.md`; PR #545 (`6c877538`) applied the renumbering there.
  Alternatives considered and not selected: appending after Phase 13 (owner
  ruled out "at the end") or a cross-cutting track with no phase number.

## 7. Performance budgets: accepted targets, incomplete set, proposals

### 7.1 Accepted RM-3 targets (targets only, not certification)

Native Explorer command + outer serialization: 200 ms p95; native worker
through SQLite publication: 1,000 ms through 25 MB and 3,000 ms at the 64 MiB
bound; supervised parse request: 2,000 ms; worker parent and parser: 128 MiB
process-lifetime peak working set and private commit each (separate, not
additive); installed startup: 1,500 ms warm p95; Explorer invoke: 300 ms;
Explorer refresh: 500 ms; mixer refresh: 100 ms; whole-app steady memory:
512 MiB working set / 384 MiB private commit; whole-app during analysis:
768 MiB / 512 MiB. These are accepted as **targets for future validation**,
not certification. Current measurements are characterization only; the
all-process quiet guard failed (`phase3-qualification-306/README.md`,
`phase3-checkpoint-20261122/README.md`).

### 7.2 Owner concern: the budget set is too small

The owner flagged the accepted budget list as incomplete and proposed adding
items grounded in real app surfaces (2026-12-16). The table below is a
proposal only; every candidate target and proposed home is
`[OWNER DECISION PENDING]` and none is accepted or measured.

<!-- markdownlint-disable MD060 -->

| Proposed additional item | Surface measured and why it matters | Candidate target (proposal only) | Proposed home (proposal only) |
| --- | --- | --- | --- |
| Board render with many projects | Board route activation to first usable lanes/cards on a ~600-project bounded snapshot (max 100 cards/lane). Owner cites 600-project Board pollution; render cost matters before filters ship. | Warm p95 <= 1,000 ms | New performance phase (leading) or Phase 5, which owns Board |
| Board drag-and-drop feedback | Pointer drag start, drop-target highlight, and drop-to-persisted lane update. Drag responsiveness affects usability and the keyboard/Advance fallback. | Input-to-paint <= 50 ms; drop persisted lane update <= 300 ms p95 | New performance phase (leading) or Phase 5 |
| Board filter/search latency | Keystroke/filter change to filtered cards and lane counts, both current client-side bounded filtering and future native full-store counts. Bad filtering latency makes 600-project boards unusable. | Bounded local filter <= 150 ms p95; future native full-store filtered counts <= 300 ms p95 | New performance phase (leading) or Phase 5 (Phase 8 for native contract) |
| Library list/scroll with many entries | First populated page render, next-page load, and scroll smoothness on a 2,000-entry root. Library is the main browse surface; existing 300/500 ms proposals cover native Explorer invoke/refresh, not list rendering/scroll. | First page warm p95 <= 500 ms; next page <= 300 ms; <= 5% dropped scroll frames | New performance phase (leading) or Phase 6 Library/workspace polish |
| Startup with populated database | Installed launch with populated 2,000-project DB including DB open/migrations/backup check, beyond the existing 1,500 ms profile endpoint. Real data adds migration/backup/seed work. | Warm p95 <= 2,000 ms; cold <= 4,000 ms | New performance phase (leading) |
| Memory with multiple surfaces open | Whole-app steady/analysis memory already has 512/384 MiB and 768/512 MiB targets; add a case with Library/Board/Project Detail open over real populated data to catch regressions outside the single review profile. | Steady <= 512 MiB working set / 384 MiB private commit; analysis <= 768/512 MiB on the multi-surface profile | New performance phase (leading) |
| Export enumeration | Phase 7 metadata-only enumeration over a large authorized root (e.g. 10,000 audio candidates) plus result render. Large roots must not stall the UI. | Enumerate 10,000 synthetic candidates <= 5,000 ms warm p95; result render <= 500 ms; bounded memory to be specified | New performance phase, or old Phase 7 surface owner (new Phase 8) |
| Large-root scan | Scanner warm unchanged reconciliation at 10,000 observations (already revised to the 11,000 ms upper bound only; any warm p95 below 9,000 ms is ok) and the F3 100,000-entry set. Production scanner activation needs scale evidence. | Keep the 11,000 ms upper bound only for 10k baseline (2026-12-16 decision: any warm p95 below 9,000 ms is ok); 100k candidate e.g. <= 60,000 ms warm p95 and <= 128 MiB private memory remains a proposal pending owner approval (F3 measurement #537 non-qualifying; F3 design #535 approved/merged) | New performance phase (leading) or Phase 3 backlog / Phase 2 historical scanner owner |
| Parser/scanner timing and analysis memory | Parse time, worker time, and memory during analysis. These are the existing Phase 3 engine targets; any new parser throughput/memory items stay with the parser/scanner budget owner. | Existing accepted targets; any new parser/scanner target proposals pending | Phase 3 (leading; keeps parser/scanner budgets if new phase owns app-wide items) |

<!-- markdownlint-enable MD060 -->

- **Update 2026-12-17:** PR #573 merged native full-store Board/Library
  filtering (Phase 5 checkpoint gap #4) without owner acceptance; the proposed
  Board filter/search and Library list targets above remain unmeasured and
  unaccepted.
- **Split proposal (2026-12-16, `[OWNER DECISION PENDING]`):** parser/scanner
  numbers (parse time, worker time, memory during analysis) stay in Phase 3;
  UI-responsiveness numbers go to the phase owning the surface - Board items
  -> Phase 5 Project Management; Library/workspace items -> Phase 6 Project
  Workspace & Polish. The new dedicated performance phase is decided to sit
  after Phase 6/before Phase 7 as the leading home for cross-surface app-wide
  validation; the item-level split and targets remain for owner approval.
- **No certification claim:** accepted targets do not turn characterization
  into a pass; future validation must pass the complete quiet-host guard and
  record unmet cases explicitly.

## 8. Contradictions and stale statements (quoted verbatim, not resolved here)

### C1. Working agreement vs merged later-phase work (`[OWNER DECISION PENDING]`)

`DEVELOPMENT.md:13-16`:

> Do not develop major features directly on `main`. Do not start a later phase
> until the current phase review checkpoint is accepted. A phase may use multiple
> small/medium PRs; each PR should represent one coherent concept and remain
> revertible.

`owner-open-questions-20261215.md:136-145` (RM-1; annotated DECIDED by PR #545 `6c877538`):

> **Context:** `ROADMAP.md` still lists Phase 3 as active and Phases 4-8 as
> outlines, with each phase stopping for explicit owner acceptance. Yet merged
> work already includes most Phase 5 items, Phase 6 Project Detail, the
> accepted Phase 7 threat model plus export enumeration, and the Phase 8
> product decisions, while the Phase 4 logical project spine and Phase 3 exit
> remain incomplete. No recorded acceptance exists for the Phase 5, 6, 7, or
> 8 gates behind the Phase 8 decision record.
>
> **Gap:** The working agreement and the live repository disagree about where
> the project actually stands.

`phase5-checkpoint-refresh-20261215.md:668-669`:

> - No Phase 6 work should start before that owner acceptance, per the working
>   agreement (`DEVELOPMENT.md:13-16`).

Merged Phase 6 work already exists (Project Detail #492 merged 2026-12-14
plus #494, #501, #502, #511, #517, #525, #528, #532, #533). Owner decision on
acceptance and next checkpoint remains pending; PR #545 annotated the RM-1
question as DECIDED and retained the historical text.

### C2. Phase 7 checkpoint as Phase 8 gate vs P8-D7 independence (`[OWNER DECISION PENDING]`)

`phase8-grouping-release-rules/README.md:781-789`:

> - **Phase 7 checkpoint and implementation:** the mentor review says prepare
>   Phase 8 on paper, then implement after the Phase 7 checkpoint. The accepted
>   media threat model record is in PR #498; Phase 7 storage and player controls
>   are not on `main` at this baseline. Owner decision P8-D7: whether a track
>   needs confirmed audio is the USER's decision, not a hard rule; readiness is
>   independent of audio by default, so it does not depend on Phase 7. Phase 7
>   `export_association` and export presence supply the separate "Has audio"
>   fact; the scope of that choice (per release versus global) is an
>   implementation detail to settle later.

`phase8-grouping-release-rules/README.md:877`:

> ### For the later implementation (after owner decisions and Phase 7 checkpoint)

`phase8-grouping-release-rules/README.md:577-582`:

> Owner decision P8-D7: whether a track needs confirmed audio is the USER's
> decision, not a hard rule; sometimes the user wants no exported audio
> required. Readiness is independent of audio by default, so readiness is not
> conflated with "has audio" and remains implementable before or independently
> of Phase 7. "Has audio" is shown separately. The scope of that choice (per
> release versus global) is an implementation detail to settle later.

P8-D7 decouples readiness from audio, but the same document still gates
implementation on "Phase 7 checkpoint"; the document does not reconcile the
two. PR #545 added the 2026-12-16 owner-decision annotation block at the top
(recording the Phase 9 renumber and decisions) while retaining the original
Phase 7 checkpoint wording. Also note the baseline statement "Phase 7
storage and player controls are not on `main` at this baseline" is stale
against merged #510-#531 (prep baseline was `e9138e3f`).

### C3. Gate chain and stale Phase 3 wording vs recorded state

`ROADMAP.md:3`:

> Status: **Accepted; create only the next accepted milestone's issues**

`ROADMAP.md:27,31`:

> | 5 Project Management          | Core creative workflow                                  | Project identity stable                              | Kanban, fields, notes, journal, tasks, timeline                                        |
> | 9 Releases                    | Albums/EPs/collections                                  | Project workflow stable                              | Ordered M:N releases and completion summary                                            |

`ROADMAP.md:314-315`:

> Resource
> budgets and the full Phase 3 exit remain unaccepted; no roadmap item is silently
> removed and no later-phase entry is authorized by merging that packet.

`owner-open-questions-20261215.md:159-165` (RM-2 - **stale/incorrect scope
wording, superseded by 2026-12-11 generic-parser decision and 2026-12-16 owner
correction/acceptance; annotated DECIDED by PR #545 `6c877538`**):

> The 2026-11-22 checkpoint proposed keeping the opt-in local Windows Library for exact builds 24.1.0.4225, 25.1.3.4922, and 26.1.0.5530 and deferring additional era support, broader sample resolution, richer arrangements/duration, MIDI, automation targets/curves, and mixer effects. It also states the owner must approve or revise each deferral; no exit acceptance has been recorded (`docs/review/phase3-checkpoint-20261122/README.md`,
> `docs/review/flp-intelligence-readiness/README.md`).

`phase3-checkpoint-20261122/README.md:74-78` (stale three-build scope; annotated by PR #545 `6c877538`):

> - **Proposed Phase 3 scope.** Keep the opt-in local Windows Library.
>   Acceptable fields and unsupported states follow the maintained matrix
>   for exact saved builds 24.1.0.4225, 25.1.3.4922 and 26.1.0.5530.
>   Use the current saved facts, bounded note and automation summaries,
>   ordinary mixer records, within-root sample checks, and Plugin Explorer.

Label: the three-exact-build scope wording is **superseded/incorrect**; the
parser is generic event walker + era detection, fail-soft on unknown builds
(2026-12-11 decision; 2026-12-16 owner correction and RM-2 acceptance with
Phase 3 backlog). PR #545 (`6c877538`) annotates the source records with the
RM-2/RM-3 decisions while retaining original wording as historical record,
and renumbers ROADMAP display phases (new Phase 7 Performance; former 7-13
now 8-14). The Phase 5 and Phase 9 (formerly Phase 8) entry gates ("Project
identity stable", "Project workflow stable") and RM-1 next milestone remain
`[OWNER DECISION PENDING]`.

### C4. Phase 2 open-issue list drift and RM-4 wording (`[OWNER DECISION PENDING]`)

`owner-open-questions-20261215.md:200-208` (RM-4; annotated DECIDED by PR #545 `6c877538`; F2 context clarified by PR #554 `8c18ec0a`):

> Phase 2 was accepted with known gaps on 2026-09-14. P2-08
> stays Partial with missing typed `unsupported`/`worker_failed`/stable
> `interrupted` installed presentations; warm scanner p95 measured 10,173 ms
> against the then-current 10,000 ms target (superseded by the 2026-12-16 RM-4
> decision; see the clarification below); F1/F2/F3 remain unresolved and the
> 100,000-entry memory target is unmeasured; issue #107 has no defect finding
> but stays open (`docs/review/phase-2-integration/acceptance-2026-09-14.md`).
> The accepted local-NTFS scope decision leaves #47/#48 open as unverified
> markers.

`acceptance-2026-09-14.md:119-131`:

> ## Issues explicitly left open
>
> - [#107](https://github.com/guilhermebmichelin-create/fruitboard/issues/107):
>   the S5 restart-contract follow-up. The terminal-follow-up/successor path and
>   the genuine running-lease same-job recovery are both recorded, and no
>   product or contract defect was found, but the issue keeps its open
>   disposition.
> - [#47](https://github.com/guilhermebmichelin-create/fruitboard/issues/47):
>   the DriveFS host run remains unverified; merged #90 holds the blocker report
>   and setup requirements.
> - [#48](https://github.com/guilhermebmichelin-create/fruitboard/issues/48):
>   cross-volume and FAT32 identity remain unverified; local-NTFS identity is
>   the accepted scope.

Live GitHub state (2026-12-16): #107 is CLOSED COMPLETED since
2026-09-15T01:46:45Z by the owner; closing comment 2026-09-15: "Owner-approved
contract decision recorded 2026-09-15" (S5 evidence PR #106: same job stayed
interrupted 1/4 after 120s; successor completed 1/4 with rows intact). The
RM-4/acceptance-record text predated that closure by one day and was stale;
**PR #536 (`04d6a4c6`) merged 2026-12-16** annotating RM-4 with the #107
closure while retaining the original text. Issue #107 was never a defect, it
recorded the unanswered same-job-vs-successor recovery contract question,
which the owner answered. Epic #33 closed 2026-09-15T02:41:05Z. **#47 and #48
are CLOSED `not_planned` since 2026-12-16T12:05:32Z** (closing comments
2026-12-16T12:05:28-29Z: the owner directed on 2026-12-16 that these issues
be resolved or taken out; the remaining DriveFS host run and FAT32/cross-volume
identity work are out of supported local-NTFS scope per the scope decision,
out of scope not qualified, with no support/fallback/qualification claim;
reopening needs the decision record's evidence plus new owner approval). The
RM-4/acceptance text and scope-decision record quoting #47/#48 as open markers
predate the closure and are stale (PR #545 `6c877538` now annotates
`owner-open-questions` with the closure and updates ROADMAP and the
research-policy test to record closed #47/#48 markers). **#40 is OPEN** with
owner comment 2026-09-15: "Keep open for the
narrowed P2-08 Library/list residual..." and the acceptance record says the
epic remains open at publication boundary. F1/F2/F3 have the 2026-12-16
decisions recorded above (F2 closed as met under the 11,000 ms
upper-bound-only decision; F1 standard fixture; F3 closed after #535 design
approval/merge and #537 non-qualifying measurement); P2-08 remains Partial
with the code finding above. PR #535's merge alone is not owner acceptance;
Phase 2 acceptance stands as recorded. Disposition remains
`[OWNER DECISION PENDING]` for the remaining P2-08/#40 drift (RM-4).

### C5. Historical baseline statements (stale, not live acceptance conflicts)

- Phase 7 threat model `README.md:860`: "**Phase 7 has not started.**
  Repository migrations end at 018 at the pinned source boundary..." - true at
  pinned boundary `3f4c502`; migrations now run 001-028 (025 via #567, 026
  via #566, 027 via #570, 028 via #574) and PRs #510-#531 are merged.
  Historical baseline,
  not a live
  claim.
- Phase 8 prep `README.md:4,38-47` (now annotated by PR #545 `6c877538` as
  Phase 9): "Source baseline: `origin/main` at `e9138e3f` (PR #510 export
  enumeration and PR #512 owner decisions are merged...)" and "no code,
  schema, or migration changes" - still true for the prep document, but its
  statements that Phase 7 storage/player controls are not on main and that no
  `export_association` exists are superseded by migrations 020-024 and merged
  #510-#531.
- Phase 2/3 records retain `10,000 ms` warm-target and old three-build wording;
  PR #545 (`6c877538`) annotated `PHASE_2_EXECUTION_PLAN.md` and the Phase 3
  checkpoint/qualification records with the 2026-12-16 decisions while
  retaining original wording as historical record. PR #560 (`a0358131`,
  2026-12-17 09:25 BRT) later marked #535/#539 merged where stale in
  `README.md:64`, `docs/PHASE_2_EXECUTION_PLAN.md` lines
  45/128/318/345/463/564, `owner-decisions-20261216.md:64,94` and
  `owner-open-questions-20261215.md:194,324`; no phase acceptance changed.
- `DEVELOPMENT.md` was updated by PR #545 (`6c877538`) to document RM-9:
  `flp-parser-portable` is a required check on `main` (now lines 557-560 and
  644-649), matching the implemented 11 required contexts (`strict: true`).
  PR #560 (`a0358131`, docs-only, 2026-12-17 09:25 BRT) then synced
  `DEVELOPMENT.md` with current main: status lines 3 and 232-234 now say
  Phase 3 FLP Intelligence active (recorded as stale wording in C11),
  Foundation check scopes/table rows 566-577 are updated, pre-merge gate
  lines 579-581 are updated, and packaging-smoke lines 631-649 distinguish
  hosted, default local and `-AnalysisJobs` modes (addressing Dots's PR #560
  audit comment); no code, tests, workflow, migration or phase acceptance
  changed. PR #564 (`b7a0ebc3`) then updated Foundation table row 570's
  `rust-portable` scope/local equivalent to include plugin-inventory
  Clippy/tests and added those commands to
  `.github/workflows/foundation.yml`; no phase acceptance changed.
- `owner-open-questions-20261215.md` had called #518 an "open PR" with head
  `f93fe4c2`; live GitHub showed #518 merged `6c9e4186` (checked 2026-12-16).
  **Resolved by merged PR #541 `43e1f840`**, which corrected the pre-#541
  stale references (lines 8, 67, 529, 721, 747), recorded the FC profile
  summary, and recorded LP-8's decisions. Before PR #545 (at baseline
  `43e1f840`, unchanged through `2bd67e61`), #518 appeared at lines 4, 10, 72,
  524, 541, 740, 766, 778; after PR #545 annotations, at baseline `6c877538`
  (`6c8775381412faa058bedb51f85f4ef7751b85dc`; unchanged at `c4830299`),
  #518 appeared at lines 4, 10, 72, 566, 572, 589, 804, 810, 832, 838, 850;
  at baseline `8c18ec0a` (#554 RM-4 clarification) #518 appears at lines 4,
  10, 72, 574, 580, 597, 812, 818, 840, 846, 858.
  The album-cover standards research is on `main`
  (`docs/review/phase8-grouping-release-rules/streaming-album-cover-standards.md`).

### C6. DS-9 dark-only decision vs shipped light-token baseline (resolved by #558; historical quote retained)

`owner-decisions-20261216.md:305-306`:

> - DS-9: ONE theme only for the foreseeable future, dark-only. No light
>   mode is scheduled.

`DEVELOPMENT.md:330-334` records the same 2026-12-16 decision (DS-9:
dark-only; no light mode scheduled; the earlier "deliberate future theme"
wording is kept as historical record).

`packages/ui/src/tokens.css:2` at baseline `cbc3c33f` (unchanged since
`6c877538`) read:

> color-scheme: light;

Label: that was true at the quoted baseline, so the DS-9 dark-only decision
was not yet reflected in application tokens then. **Resolved by merged PR #558
(`1c004cef7050f886fd99bf8420c6ca71671f65a6`, 2026-12-17 01:18 BRT):**
`packages/ui/src/tokens.css:4` now declares `color-scheme: dark` with dark
role tokens and the light theme values/fallback removed;
`apps/client/index.html:6` sets `<meta name="color-scheme" content="dark" />`;
`apps/client/src/app/shellStyles.test.ts:44-45` and
`tests/workspace-policy.test.mjs:176-177` assert dark and reject light
`color-scheme`. No open code follow-up remains for DS-9 tokens; the merge
is not Phase 6 acceptance, and installed captures remain pending.

### C7. PP-2 era premise: FL22/FL23 saves (clarified by #556 D4; saved-version recheck recorded by #557 section 5; historical #545 wording retained)

`owner-open-questions-20261215.md:1159` (PR #545 `6c877538` annotation):

> **Owner decision 2026-12-16: DECIDED (voice call 11:44 BRT).** Older FL
> versions DO matter to the owner's real projects (FL20, FL21, FL22, FL23
> in use); era coverage investment for FL20-23 plus pending 25.2.4.5242
> and 26.1.1.5547 representatives is approved...

`owner-decisions-20261216.md:245-248` records the same voice call: older FL
versions matter to the owner's real projects "(FL20, FL21, FL22, FL23 in
use)", with era coverage investment for FL20-23 approved.

The inventory/clarification record behind this note (Sections 6 and 9)
states the opposite era premise:

> **No FL22/FL23 saves exist** - Image-Line skipped those numbers
> (21 -> 2024); Gui's projects from that period are FL21 saves. Era
> inventory 2026-12-16: **2,938 owner `.flp` files, FL21 853**
> (inventory thread `mcp:2ecbebc9`).

Label: **clarified by merged PR #556 (`3e74e5ed`) owner decision D4:**
"FL 22/FL 23 remain FL 21 saves; no fabricated slots." The proposal also
states actual saves are FL21 (including projects colloquially called
FL22/FL23 because Image-Line skipped those numbers) and invents no FL22 or
FL23 fixture slot. This matches the inventory clarification above; PR #545's
older "FL20, FL21, FL22, FL23 in use" wording remains retained as
historical record. The agreed PP-2 core is unchanged (older FL versions
matter; do not guess pre-11.5 encoding; collect 25.2.4.5242 and 26.1.1.5547
before promoting their eras; existing files may serve as fixtures; no old FL
install). **Saved-version follow-up `PP-2 era-label reconciliation` completed
by merged PR #557 (`f4921ddf`) design section 5:** the existing 2026-12-16
inventory of 2,938 valid owner `.flp` files was checked by exact saved-version
event (not filename/era shorthand): 632 `20.0.1.451`; 557 `21.2.2.3914` plus
296 `21.2.3.4004` (FL21 853); 675 `24.1.0.4225`; 455 `25.1.3.4922`; 0
`25.2.4.5242`; 289 `26.1.0.5530`; 0 `26.1.1.5547`; 34 `12.1.2`. Zero FL22/
FL23 saved versions exist and no FL22/FL23 fixture slot is fabricated. The
D4 check for the two pending representatives is complete with a negative
result: all 455 FL 2025-family saves are `25.1.3.4922`, all 289 FL 2026-family
saves are `26.1.0.5530`, matching-build acquisition/install is NOT authorized,
and both representatives remain uncollected/unpromoted. Cite #556 D4 and #557
section 5 wherever the era list matters; FL 20/FL 21 remain unpromoted pending
the still-OPEN D3 GUI-expectation equivalence decision (options A/B/C in #557
section 4).

### C8. DS-8b/DS-8c visual sign-off gate and packaging hold vs merged #558 code (`[OWNER DECISION PENDING]`)

`docs/review/visual-unification-guide/README.md:491-493`:

> **Visual sign-off pending.** Keep the PR in draft and hold review until
> Gui approves the app icon and wordmark. Leave the installed app and shared
> inventory unchanged until approval.

`docs/review/visual-unification-guide/README.md:527`:

> | `app/FruitboardApp.tsx:1-4,33-60,125-145`, `app/pages.tsx:1-6,27-50,85` | Use the shared DS-8b fruit beside the wordmark, LED for connecting, warning triangle, folder and forward chevron. Leave installed app packaging assets alone. |

`docs/design/fruitboard-design-system-reference.md:501-504`:

> Gui's visual sign-off gates review. After sign-off, verify native-size
> exports in ICO entries and PNGs, including 48 and 256px, and on the
> installed shortcut, Explorer, taskbar and window at native sizes and Windows
> scaling. This handoff leaves the packaged Split Fruit icon unchanged.

`docs/design/fruitboard-visual-reference.html:2522`:

> The installed app still uses its packaged icon.

`docs/review/owner-decisions-20261216.md:326,335` and
`docs/review/owner-open-questions-20261215.md:1581` still list DS-8b and DS-8c as
deferred to the Astra batch. Against those statements, merged PR #558
(`1c004cef7050f886fd99bf8420c6ca71671f65a6`, 2026-12-17 01:18 BRT) copies
`docs/design/identity/fruitboard-small.svg` to
`apps/client/src/assets/fruitboard-small.svg`, updates
`apps/desktop/src-tauri/icons/app-icon.svg`, `app-icon-small.svg` and the
regenerated `icon.ico`, and applies the DS-9 dark tokens and custom icon set.
The PR body records that the 32 control drawings, six tab faces, wordmark
typography and dark-only theme were owner-approved in earlier `65247134`
prints, but that **Gui visual sign-off of the DS-8b app icon and revised
DS-8c wordmark remains PENDING** and that **installed WebView2 populated
captures and installed ICO/Explorer/taskbar/window checks are PENDING**.
Label: the docs' hold/review gate and "unchanged"/"leave alone" statements
are stale against the merged code; installed-state claims remain unverified
because installed captures are pending. Gui's personal visual sign-off for
the app icon, revised wordmark/blue `board`, and installed packaged icon
remains an open owner gate, and no Phase 6 acceptance is recorded.

### C9. Phase 5 note-history read ceiling vs every-version reachability (plan wording; implementation must reconcile)

`docs/review/phase-5-notes-improvement-plan.md:280-281` (section 3, Option R1):

> appends a new revision if the state changes (NQ-8). Reads are bounded
> with newest-first pages, a 500-row ceiling and exact totals.

`docs/review/phase-5-notes-improvement-plan.md:569` (section 7, NQ-7):

> Page reads so every version stays reachable. This follows the journal's
> snapshot model and makes recovery independent of a chain of patches.

Dots's audit comment on PR #563 (2026-12-17T09:37:20Z, on commit `260682f`)
flagged that a 500-row read ceiling copied from the journal pattern would
leave versions beyond the 500 most recent unreachable without pagination
beyond the ceiling, and suggested stating that the ceiling is per read, not on
accessible history. The merged plan still carries both sentences.

Label: **resolved by merged PR #566 implementation/docs wording** (retained
above as the historical plan tension). The merged plan now states a per-read
page ceiling of 500 rows that bounds one response only, never accessible
history, with older pages reachable by cursor; migration 026 carries the same
rule, `get_project_note_history` pages newest-first with exact totals, and a
storage test pages through all revisions and restores revision 1 beyond the
500 most recent (answering Dots's PR #563 comment 7801675028). No Phase 5
acceptance follows from this resolution.

### C10. PR #562 hairline refinement vs A11Y-13 functional border contrast (superseded in source by #572 borderless keys; token guard/rendered measurement still pending; no Phase 6 acceptance)

PR #562 (`4a3a0e9b49b1ed7eb46c6f11feaddc15b951a1b1`, merged 2026-12-17
08:53 BRT) removes the white prism `filter: drop-shadow(...)` declarations
and the white `box-shadow` on `.board-card` and
`.project-detail-tempo-figure`, thins `--border-width-division` and
`--border-width-guide` to 0.5px, and leaves the shared Library shortcut
buttons without a light bottom outline: the shared block sets `border: 0`,
and the `::after` wall uses 0.5px `border-inline: ... solid var(--ink)` with
only a 0.5px dashed bottom edge in `color-mix(in srgb, var(--surface) 55%,
transparent)`. The remaining wall `#45454b` sits against `--surface`
`#141416`.

`docs/review/visual-unification-guide/README.md:587` (A11Y-13, still partial;
the #561 re-audit row says "source borders strong; token guard + rendered
measurement pending") requires the shared field/key edge to measure at least
3:1 against adjacent surfaces in every applicable state, and the guide's
contrast rule at line 635 covers meaningful graphics, boundaries and focus at
3:1 or greater. PR #561's audit doc line 103 also marks A11Y-13 PARTIAL with
dark-token contrast computed >=3:1 but token contrast guard and rendered
measurements pending; it does not resolve this #562 finding.

Dots's audit comment on PR #562 (2026-12-17T09:33:26Z, reviewing commit
`5bbe893`; original in Portuguese, translated/summarized here) reports:

- Library shortcuts lose the light bottom outline: the shared block still
  zeros the button border and this PR removes the light-ink shadow that drew
  the base; the sides become thinner too.
- In the remaining outline, wall `#45454b` against surface `#141416` has only
  **1.93:1** nominal contrast. Light-ink side borders still exist, but that
  does not prove the thin outline is perceptible; A11Y-13 already asks 3:1 on
  the functional border of shortcuts.
- Preserve a thin light stroke on these buttons or include populated Library
  shortcuts in the Luna verification, measuring the rest and hover border;
  the skip-link ring test does not cover this.
- Static review only, no screen measurement; Dependency Review passed while
  the other workflows consulted were still running.

The merged #562 tree kept the same 0.5px light side borders and removed light
bottom outline/drop shadow; there is no author reply or review resolution on
the PR. PR #572 (`d5e0c9c9`, merged 2026-12-17 20:18 BRT) later replaces
shared action/key hairline edges with borderless filled prism keys in source
(`visual-treatment.css` sets border 0 and `--key-secondary`/`--key-primary`
faces; the #562 `#45454b` wall is no longer the Library-jump/key edge).
The #562 finding is superseded in source, but A11Y-13 remains PARTIAL pending
token-guard and rendered measurements (#561 audit; guide A11Y-13 row), #572
has no screenshots/installed contrast evidence or visual sign-off, and no
Phase 6 or owner acceptance is recorded; the planned Luna
capture/populated Library verification must cover it.

### C11. PR #560 DEVELOPMENT.md sync says Phase 3 FLP Intelligence active vs Phase 3 accepted with backlog (stale phase-status wording)

`DEVELOPMENT.md:3` (changed by PR #560 `a0358131`, 2026-12-17 09:25 BRT):

> Status: **Active workflow; Phase 0-2 accepted (Phase 2 with known gaps); Phase 3 FLP Intelligence active**

`DEVELOPMENT.md:232-234`:

> closed. Phase 2 was accepted with known gaps on 2026-09-14 under epic #33
> (issues #34-#41 and spikes #42 (P0-D) and #43 (P0-E)); Phase 3 FLP
> Intelligence is active.

Against the recorded owner decisions: RM-2 (2026-12-16) made the
generic-parser contract the Phase 3 exit criterion and accepted the Phase 3
exit with backlog, so this note's table records Phase 3 as `accepted`
(`owner-decisions-20261216.md`; note Sections 2 and 4). `ROADMAP.md:314-315`
also still says "Resource budgets and the full Phase 3 exit remain
unaccepted" despite the PR #545 annotation at `ROADMAP.md:344-352` (see C3).
PR #560 calls itself a sync of `DEVELOPMENT.md` with current main (audit
baseline `1c004cef`) but added/retained the non-vocabulary "active" wording
for Phase 3 and did not mark Phase 3 accepted; no owner decision reopened
Phase 3 or changed its `accepted` status.

Label: stale phase-status wording in `DEVELOPMENT.md` (and existing stale
`ROADMAP.md:314-315` wording); Phase 3 remains `accepted` with backlog as
recorded, this note does not resolve the wording, and a docs merge is not
owner acceptance.

### C12. PR #565 nav changes vs DS-2 label readability and shell-scroll history (truncation wrap added in source by #572 pending rendered confirmation; `.app-shell` scroll history still unresolved in code; #572 captures pending)

`docs/review/visual-unification-guide/README.md:91-94` (DS-2 guidance):

> - Recheck the widest label with loaded fonts, icon, fin, internal spacing
>   and focus clearance. Wrap whole words before forcing a break. Drop the
>   decorative subtitle first on compact faces. Fall back to fewer columns at
>   any width if needed. Never shrink type, truncate or scroll sideways.

Merged PR #565 (`8bdfbd128f6fb5d98d7f2a3ca6803ae890a9f628`, 2026-12-17
11:24 BRT, final head `37470d96`) changes the desktop disabled Project tab
reason at `apps/client/src/styles.css:6241-6252` to `white-space: nowrap`
with `overflow: hidden; text-overflow: ellipsis`, so at 1280x800 it displays
"choose a project..." instead of the full "choose a project in library or
board" (the full text remains in the DOM). Its compact shell at
`apps/client/src/styles.css:6650-6687` adds vertical `.app-shell` scrolling
with a 16rem `.shell-column` floor, but `apps/client/src/app/shellSession.ts:236-274`
still captures/restores only `.main-content` and window scroll, not
`.app-shell.scrollTop`.

Dots's final audit comments on PR #565 (2026-12-17T12:48:57Z and
2026-12-17T13:16:26Z; original in Portuguese, translated/summarized here)
report:

- The new shell scrolling is not in the navigation history: capture/restore
  records `.main-content` and window only, so two low-height shell scroll
  positions are recorded as the same state; opening a project and using Back
  can restore the wrong list position. Suggested including `.app-shell`
  position in save/restore/reset and testing Library -> Detail -> Back with
  external scroll active; at 13:16 Dots confirmed this remains unaddressed.
- The truncated desktop Project tab reason is an instruction, not a
  decorative subtitle: "choose a project..." loses where to choose a project,
  while DS-2 asks labels stay legible without truncating; suggested preserving
  the grid and wrapping the instruction to two lines, or using a short
  instruction that still names Library and Board. No author fix/reply is
  recorded on the final head.

The post-merge Luna
capture was subsequently made (capture commit `795c15c4`) and Gui reviewed
its Library/Board prints at 13:01 BRT on 2026-12-17, directing the docs-only
PR #569 borderless specification (merged `763e5a38`, closes #568); that
specification preserves DS-2's wrap-the-complete-reason direction and records
a separate narrow Library scroll/wrapping check, but changes no code itself.
PR #572 (`d5e0c9c9`, merged 2026-12-17 20:18 BRT) later adds
`apps/client/src/navigation-treatment.css`, imported after `styles.css` in
`apps/client/src/entries/desktop.tsx`; `.index-tab--disabled .index-tab__reason`
sets `overflow: visible; overflow-wrap: anywhere; text-overflow: clip;
white-space: normal`, so the disabled desktop Project reason wraps in source
instead of the #565 ellipsis. The truncation finding is addressed in source
pending rendered/installed confirmation (no #572 screenshots or Luna capture
yet); `shellSession.ts` is unchanged by #572 (PR #573 later adds
`BoardSessionState.filters` there for Board filter preservation, not
`.app-shell` scroll capture), so the `.app-shell` scroll history finding
remains unresolved in code.

Label: the truncation issue is addressed in source by #572 pending rendered
confirmation, while the `.app-shell` scroll-history finding remains unresolved
in code; no owner acceptance or Phase 6 acceptance is recorded. Captures and
rendered checks for #572, plus the DS-2 accessibility/visual requirements, must
still cover both findings.

### C13. PR #561 re-audit marks A11Y-07 and A11Y-12 CLOSED (code/test) despite missing specific regression tests (Dots finding; A11Y-07 fixture later added by #579; A11Y-12 gap remains; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:97,102` summary table:

> | A11Y-07 | CLOSED (code/test) | `SavedNoteSequence` accessible name begins with visible label text; batch/focus regression passes | Dedicated `labelInName` fixture and NVDA/rendered check pending |
> | A11Y-12 | CLOSED (code/test) | Plugin batching button uses `library-button library-button--secondary`; focus/batch test passes | Rendered size/forced-colors check pending |

`docs/review/visual-unification-guide/README.md:581,586` also renders both
as closed (code/test; rendered pending). The audit detail itself says
(`docs/review/a11y-ds10-reaudit-20261217.md:278-280`):

> A dedicated SavedNoteSequence case in `labelInName.test.tsx` is still
> absent, and rendered/NVDA verification was not run.

and at lines 379-380:

> No rendered size/forced-colors check; no explicit class assertion.

Dots's audit comment on PR #561 (2026-12-17T09:15:48Z, reviewing commit
`35e2dd6`; original in Portuguese, translated/summarized here) reported that
two items marked closed in code/test still lack the regression verifying the
fix: A11Y-07's test checks the accessible name only for the first batch and
would still pass if the name diverged in the final batch or collapse button;
A11Y-12's batch/focus test does not assert the class and would pass with the
old class. It suggested recording "fixed in code; specific test pending" for
both without expanding the doc PR or changing the DS-10 blockers. The merged
re-audit keeps CLOSED (code/test) labels with the gap notes above; no author
reply is recorded in the PR comments.

Update 2026-12-18: merged PR #579 (`de96d48e`) adds the dedicated
SavedNoteSequence `labelInName` regression covering first batch ("show next 64
notes"), short final batch ("show next 2 notes") and collapse ("show fewer
notes") under the axe `label-content-name-mismatch` rule, so the A11Y-07
fixture gap is now closed in code/tests (C18); rendered/NVDA evidence remains
pending and the merged #561 audit/guide still show the old gap note. A11Y-12's
missing explicit class assertion remains unaddressed by #579.

Label: the #561 audit/guide A11Y-07 gap note is overtaken by #579's dedicated
fixture while A11Y-12's regression gap remains; all seven DS-10 gate blockers
remain not closed, rendered/installed evidence remains absent, and no Phase 6
acceptance or owner acceptance is recorded.

### C14. PR #567 merged journal review README retains pre-merge status wording (stale docs wording; no acceptance change)

`docs/review/journal/README.md:3-5` on verified main `456306a6` says:

> Status: **Implemented v1 journal (merged) and Phase 5 notes slice 1 journal
> deletion/history (current PR, awaiting delegated review and owner merge; storage
> migration is CRITICAL)**

PR #567 merged on 2026-12-17 (`456306a67b99306435a529762f89d0057b7ece3d`) with
migration 025, storage, desktop commands, Board UI and tests on main, so
"current PR, awaiting delegated review and owner merge; storage migration is
CRITICAL" is stale pre-merge wording. The same doc still says "this PR"/"this
branch" for migration 025 at lines 107-112 and instructs rebasing before
merge. The implementation and migration are on main; this is stale
documentation only and does not change phase status or imply owner acceptance.

Label: stale docs wording left by merged #567; no code, migration or status
rollback is implied. Phase 5 remains `working-ahead` with acceptance held
under RM-10.

### C15. PR #566/#574 merged project-note review README retains pre-merge status wording (stale docs wording; no acceptance change)

`docs/review/project-note/README.md:3-5` on verified main `fa996644` says:

> Status: **Implemented slice (v1 note, Phase 5 notes slice 2 revision history,
> and slice 3 rich formatting); awaiting owner review and merge (ROADMAP Phase 5
> item 5)**

PR #566 merged on 2026-12-17 (`6b2ec12ae92bdea85fdbde8e159133d4e97474c1`) with
migration 026, storage, desktop commands, Board/Project Detail UI and tests
on main, so "awaiting owner review and merge" is stale pre-merge wording.
PR #574 (`fa9966443ed521110585ec862601a62235c5f11e`, merged 2026-12-17 20:49
BRT) then added slice 3 rich formatting and updated this README while
retaining the same "awaiting owner review and merge" status line, so the stale
wording persists on the verified main after both merges. The same doc also
retains the preparation-time migration-numbering note ("Live `gh` verification
on 2026-12-17 found `origin/main` migrations `001`-`024`... This PR therefore
never touches 025 and stays additive after 024 (and stays after 025 if the
sibling slice lands first and this branch is rebased onto `main`)"); that
numbering history is accurate, but its present-tense PR/branch framing
predates the merges and landed migration order.

Label: stale docs wording retained through merged #566 and #574; no code,
migration or status rollback is implied. Phase 5 remains `working-ahead` with
acceptance held under RM-10 (rich formatting now landed via #574; only FTS
inside notes remains pending).

### C16. PR #569 merged specification retains pre-merge "proposed" status wording (stale proposal-status wording; #572 later began implementation, rendered evidence/acceptance still pending)

On verified main `763e5a38` (unchanged at `6b2ec12a`),
`docs/review/visual-unification-guide/README.md` describes Gui's 2026-12-17
13:01 BRT verdict ("Buttons look ugly and let's remove all white lines") as
"a proposed treatment for independent review and Gui's decision. It does not
claim implementation, visual acceptance or audit closure.", and
`docs/design/fruitboard-design-system-reference.md` labels Revision 004
"proposed for Gui's review", adding "This is a design change only. The
captured build still uses #562 hairlines."

PR #569 merged on 2026-12-17 (16:53 BRT) after Dots's audit reported no new
findings preventing review (recalculating the tightest pairs at 4.55:1 and
3.06:1 without running the app) and the specification was recorded as
conforming to Gui's verdict; the merge closes issue #568. The
"proposed for Gui's review/decision" framing is therefore pre-merge
proposal-status wording. The no-implementation disclaimer and "captured build
still uses #562 hairlines" statement were accurate at the #569 merge, but
PR #572 (`d5e0c9c9`, merged 2026-12-17 20:18 BRT) has since begun the
borderless UI/action-key implementation in client tokens/CSS/classes, so they
are now stale documentation against the partial implementation on main. No
rendered DS-10 evidence, new Luna captures or Gui visual acceptance of an
implemented result exists yet, and the remaining surface/control inventory
still needs review against #569.

Label: stale proposal/no-implementation wording left by merged #569, now
partly overtaken by #572's code; no code or status rollback is implied. Phase
6 remains `working-ahead` with no checkpoint or acceptance; C10/C12 rendered
verification remains pending, the C12 truncation wrap is added in source
pending rendered confirmation, and the C12 `.app-shell` scroll-history finding
remains unresolved in code.

### C17. PR #561 re-audit and guide still list A11Y-11 OPEN after merged PR #578 heading-focus fix (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:101` summary table:

> | A11Y-11 | OPEN | - | Fatal and startup error headings are `tabIndex={-1}` but never focused on mount |

and `:353-366` says "**Status: OPEN.**" while noting the fatal/startup headings
have `tabIndex={-1}` without a focus call on mount and the listed tests do not
assert `document.activeElement`. `docs/review/visual-unification-guide/README.md:697`
also lists A11Y-11 as open with the requirement to focus the error heading
with `tabIndex={-1}` on entry, hear one safe explanation, and let startup Tab
reach retry then Home.

PR #578 (`7d3e06238e76a32a810cc46719e3cb1f0d4f64a4`, merged 2026-12-18 00:33
BRT, final head `f6a00032`) fixes that gap in
application code/tests only: `SafeApplicationError` and `StartupRouter` attach
refs to their error headings and focus them on entry (the startup view when
`state.kind === "error"`, including repeated startup failure) without stealing
focus on unrelated rerenders; tests assert heading `document.activeElement`
focus, safe alert text, startup Tab order retry then Home, the fatal action,
re-entry refocus and no private diagnostic leak. It changes no docs, so the
merged audit/guide still show A11Y-11 OPEN; rendered keyboard/axe and installed
startup/fatal error evidence remain pending, and the PR body records NVDA proof
as deferred by the owner (it was not installed).

Label: stale source/test status in merged #561 docs after #578; no docs or
code rollback is implied. A11Y-11 was not one of the seven DS-10 gate blockers
(01/08 partial; 03/09/15/16/17 open), all seven remain unresolved, and no
DS-10 gate closure, Phase 6 acceptance or owner acceptance is recorded.

### C18. PR #561 re-audit and guide still list A11Y-10 OPEN and the A11Y-07 dedicated labelInName fixture pending after merged PR #579 (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:97,100` summary table:

> | A11Y-07 | CLOSED (code/test) | `SavedNoteSequence` accessible name begins with visible label text; batch/focus regression passes | Dedicated `labelInName` fixture and NVDA/rendered check pending |
> | A11Y-10 | OPEN | - | Repeated named `<section>` landmarks remain across detail subsections |

and `:274-280` says the dedicated SavedNoteSequence case in
`labelInName.test.tsx` is still absent, while `:330-351` marks A11Y-10 OPEN
with named `<section aria-label>` landmarks in `ProjectChannels`,
`ProjectSamples`, `ProjectPlugins`, `SavedPatterns`, `SavedMixerInserts`,
`SavedAutomationCounts` and `SavedNoteSequence`. The visual guide's A11Y-07
row at line 693 and A11Y-10 row at line 696 retain the same pre-#579 status.

PR #579 (`de96d48ebcd4d871fe9754aac763a39462ba063c`, merged 2026-12-18 03:52
BRT, final head `3bddae63`) changes this in application code/tests only:
removes the repeated named section landmarks from all seven detail subsections
while keeping visible headings and adding contextual note-record headings;
adds a two-expanded-record test asserting only the two outer named regions
remain and heading navigation reaches both; adds the dedicated
SavedNoteSequence labelInName regression for first, short final and collapse
batches; and improves Detail header portions of A11Y-01/A11Y-03 (focusable
`aria-disabled` pending actions, duplicate activation suppression, persistent
polite status/alert regions, project-page-scoped stage pending/error across
location changes, late open-result discard and terminal-advance focus
handling). No docs were updated, so the merged audit/guide still show A11Y-10
OPEN, the A11Y-07 fixture pending and the earlier A11Y-01/A11Y-03 Detail
snapshot; rendered keyboard/axe and installed evidence for these states remain
pending and the PR body records NVDA verification as deferred by the owner and
not a blocker.

Label: stale source/test status and gap notes in merged #561 docs after #579;
no docs or code rollback is implied. A11Y-07 and A11Y-10 are not among the
seven DS-10 gate blockers; A11Y-01 remains PARTIAL and A11Y-03 remains OPEN
gate blockers (only Detail header portions improved), all seven remain
unresolved, and no DS-10 gate closure, Phase 6 acceptance or owner acceptance
is recorded.

### C19. PR #561 re-audit and guide still show A11Y-01 PARTIAL, A11Y-03 OPEN, A11Y-08 PARTIAL, A11Y-09 OPEN and A11Y-17 OPEN after merged PR #580 Board feedback/focus work (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:91,93,98,99,107` summary table:

> | A11Y-01 | PARTIAL | Board move/progress stable editor and `prepareFocus`; add/remove/rename focus restored | Analysis, refresh details, open actions, sample check, startup save/select and scan-root toggles still disable focused controls without restoration; Board progress success path does not restore focus |
> | A11Y-03 | OPEN | Some persistent announcers exist on Board, Library page count and Detail | Confirmations, working/error messages and scan/task/note/journal/Explorer statuses are still conditionally mounted with their text |
> | A11Y-08 | PARTIAL | Unavailable-root action and Detail-header open actions have `aria-describedby` reasons | Selected-root scan bar/cards, Library detail open actions, only-stage delete and sample check still lack associated reasons |
> | A11Y-09 | OPEN | - | Board filter summary/no-match state have no live announcement; persistent status is not updated by filters |
> | A11Y-17 | OPEN | - | Stage-delete warning has no id/live role/describedby; focus still jumps to the replacement select |

The audit detail at `:180-214`, `:282-328` and `:473-488` retains those gaps
(including only-stage delete at `:303-304`, filter summary/no-match at
`:318-324`, and the stage-delete warning/focus at `:477-487`); the
visual-guide rows at lines 687, 689, 694, 695 and 703 retain the same pre-#580
statuses.

PR #580 (`c738a0199405393aebefafd111aea9f4c5011ffa`, merged 2026-12-18 04:25
BRT, final head `2d8bc34d`) changes these Board portions in application
code/tests only: gives the stage-deletion warning an id, `role="status"`,
`aria-live="polite"`, `aria-atomic="true"` and focus on open, links the
replacement select and confirm action with `aria-describedby`, and links the
only-stage reason to the disabled delete control; restores focus after Board
progress saves (falling back to the heading); adds a persistent polite filter
results status separate from write feedback that debounces settled
announcements for matched/zero/listed/cleared results including repeated
identical counts without moving focus; keeps Board settings, note, journal and
checklist polite status and urgent alert regions mounted and uses a single
current checklist action error so earlier edit failures cannot hide later
add/complete/delete errors. No docs were updated, so #561 audit/guide retain
the old statuses; rendered/installed verification remains outstanding and the
PR body records NVDA as deferred by the owner and not a blocker.

Label: stale source/test status in merged #561 docs after #580 Board
feedback/focus work; no docs or code rollback is implied. All five are DS-10
gate blockers and none is recorded closed (other A11Y-01/03/08 areas remain;
rendered/installed evidence pending), all seven gate blockers remain
unresolved, and no DS-10 gate closure, Phase 6 acceptance or owner acceptance
is recorded.

### C20. PR #561 re-audit and guide still show A11Y-03 OPEN and A11Y-15 OPEN after merged PR #582 Plugin Explorer disclosure/status work (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:93,105` summary table:

> | A11Y-03 | OPEN | Some persistent announcers exist on Board, Library page count and Detail | Confirmations, working/error messages and scan/task/note/journal/Explorer statuses are still conditionally mounted with their text |
> | A11Y-15 | OPEN | - | `aria-controls` still dangles for collapsed Project Details, Plugin Explorer, Board note/journal/history/tasks and Export picker; Timeline toggle is replaced on expand |

The audit detail at `:180-214` lists the Explorer loading/error/limited/status
paragraphs and remounting refresh as conditional status gaps, and `:420-446`
lists Plugin Explorer `aria-controls` targets mounted only when open
(`:423-429`); the visual-guide rows at lines 689 and 702 retain the same
pre-#582 statuses.

PR #582 (`b9c38076a8348832669ad29b3dc69b4bc25ad7fd`, merged 2026-12-18 04:53
BRT, final head `06fd787a`) changes the Plugin Explorer portion in application
code/tests only: keeps the hidden Explorer body and plugin-match containers
mounted while mounting their contents only when open; scopes disclosure and
nested detail IDs per React instance/plugin group via `useId`; preserves the
legacy `plugin-explorer-title` navigation focus hook and transfers it when its
owning instance unmounts while keeping labels instance-specific; keeps one
persistent polite status region mounted for loading, updated, limited,
unavailable and read-failure outcomes without a duplicate error live region;
tests cover simultaneous instances and aliases, unique stable targets,
collapse/reopen without eager detail reads, refresh transitions and focus-hook
transfer, preserving #577 installed inventory. No docs were updated, so #561
audit/guide retain the old statuses; rendered/installed verification remains
outstanding and the PR body records NVDA as deferred by the owner and not a
blocker.

Label: stale source/test status in merged #561 docs after #582 Plugin Explorer
work; no docs or code rollback is implied. A11Y-03 and A11Y-15 remain DS-10
gate blockers and neither is recorded closed (other A11Y-03/A11Y-15 surfaces
remain including Project Details, Board panels, Export picker and Timeline;
rendered/installed evidence pending), all seven gate blockers remain
unresolved, and no DS-10 gate closure, Phase 6 acceptance or owner acceptance
is recorded.

### C21. PR #561 re-audit and guide still show A11Y-01 PARTIAL, A11Y-03 OPEN and A11Y-18 OPEN after merged PR #581 preference/scan-root accessibility work (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:91,93,108` summary table:

> | A11Y-01 | PARTIAL | Board move/progress stable editor and `prepareFocus`; add/remove/rename focus restored | Analysis, refresh details, open actions, sample check, startup save/select and scan-root toggles still disable focused controls without restoration; Board progress success path does not restore focus |
> | A11Y-03 | OPEN | Some persistent announcers exist on Board, Library page count and Detail | Confirmations, working/error messages and scan/task/note/journal/Explorer statuses are still conditionally mounted with their text |
> | A11Y-18 | OPEN | - | Local Add folder button still rewrites its name to the active action and busy text is not announced persistently |

The audit detail at `:113-158` lists startup save/select and scan-root toggle
focus gaps (`:140-145`), `:180-214` lists ScanRootsManager/StartupViewPreference
conditional notice/error/working gaps (`:193-196`), and `:490-506` lists the
ScanRootsManager add-button name replacement and missing persistent working
region (`:494-499`); the visual-guide rows at lines 687, 689 and 704 retain the
same pre-#581 statuses.

PR #581 (`dcecda22fdebda461a4f10aaeba875425107c9a8`, merged 2026-12-18 05:19
BRT, final head `170e1431`) changes the preference/scan-root portions in
application code/tests only: keeps separate atomic polite status and urgent
alert regions mounted for preference and scan-root actions including working
and success messages and across load failure/retry/success; restores focus
after preference saves and root enabled/audio toggles unless later interaction
cancels the request; keeps both add-folder action names stable (local add
folder and experimental virtual-drive action) while putting the working action
in persistent status; tests cover focus restoration, delayed and failed toggle
outcomes, preserved later focus, stable action names and load transitions. No
docs were updated, so #561 audit/guide retain the old statuses; rendered/
installed verification remains outstanding and the PR body records NVDA as
deferred by the owner.

Label: stale source/test status in merged #561 docs after #581 preference/
scan-root work; no docs or code rollback is implied. A11Y-01 remains PARTIAL
and A11Y-03 remains OPEN gate blockers (other areas remain), A11Y-18 is not a
gate blocker, all seven gate blockers remain unresolved, and no DS-10 gate
closure, Phase 6 acceptance or owner acceptance is recorded.

### C22. PR #561 re-audit and guide still show A11Y-15 OPEN after merged PR #584 Export picker disclosure work (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:105` summary table:

> | A11Y-15 | OPEN | - | `aria-controls` still dangles for collapsed Project Details, Plugin Explorer, Board note/journal/history/tasks and Export picker; Timeline toggle is replaced on expand |

and `:433-434` flags `apps/client/src/exports/ExportAssociationsPanel.tsx:1519-1541`
referencing `export-manual-picker` while the picker exists only when open;
`:441-446` notes no test asserts every `aria-controls` IDREF resolves in the
current DOM. The visual-guide row at line 702 retains the same pre-#584
status.

PR #584 (`0b42c5d51ec4b8b84cdfcb3aedddf78b820a3db2`, merged 2026-12-18 07:45
BRT, final head `fc97a201`) changes the Export picker portion in application
code/tests only: omits `aria-controls` while the picker is closed and gives
picker, candidate select and manual section heading stable instance-specific
IDs via `useId`; tests cover closed/open/reopened states, two simultaneous
instances, keyboard focus, lazy candidate reads and preserved selection/
association behavior. No docs were updated, so #561 audit/guide still show
A11Y-15 OPEN; other A11Y-15 surfaces remain and unrelated whole-panel IDs may
still collide when multiple entire panels mount; rendered/installed
accessibility evidence remains outstanding.

Label: stale source/test status in merged #561 docs after #584 Export picker
work; no docs or code rollback is implied. A11Y-15 remains a DS-10 gate blocker
and is not recorded closed (other A11Y-15 surfaces remain; rendered/installed
evidence pending), all seven gate blockers remain unresolved, and no DS-10
gate closure, Phase 6 acceptance or owner acceptance is recorded.

### C23. PR #561 re-audit and guide still show A11Y-13 PARTIAL, A11Y-14 OPEN and A11Y-16 OPEN after merged PR #586 regression-test guards (stale test-coverage notes; rendered/installed evidence still pending; no finding closed; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:103-104,106` summary table:

> | A11Y-13 | PARTIAL | Both jump buttons and Explorer search resolve to strong borders in current CSS; dark-token contrast is >=3:1 by calculation | Token contrast table does not lock these pairs; rendered state measurements pending |
> | A11Y-14 | OPEN | Global CSS reduced-motion override exists | No matchMedia/reduced-motion component test, JS motion guard or rendered/installed evidence |
> | A11Y-16 | OPEN | Axe runs cover many jsdom states; #558 expanded contrast pairs from 19 to 26 (20 text and 6 non-text) | color-contrast still disabled in jsdom; stage marks and jump/search boundaries absent from token contrast test; no rendered pass |

The audit detail at `:399-403` says the token contrast table does not include
the boundary pairs; `:409-417` says no test stubs `prefers-reduced-motion`
matchMedia; `:464-471` says token tests omit stage-mark/jump/search boundaries
and no rendered axe contrast pass exists. Visual-guide rows for A11Y-13 (line
699), A11Y-14 (line 700) and A11Y-16 (line 702) retain the same pre-#586
statuses.

PR #586 (`4be19fe8e852589a3bb19313eddc2f0cb912d654`, merged 2026-12-18 08:29
BRT, final head `6160c63c`) adds tests-only regression coverage in
`tests/workspace-policy.test.mjs` and
`apps/client/src/test/reducedMotion.test.tsx`: resolves color aliases and
asserts stage colors on dark planes plus primary/secondary key fills, search
and focus colors meet contrast calculations against current desktop CSS
declarations; asserts reduced-motion CSS rules and runs Library scan queued/
running/cancelled states while simulating matchMedia preference changes. No
production/CSS/docs changed, so #561 audit/guide still show the earlier
statuses; token calculations and jsdom are not rendered contrast or motion
evidence, and focus-ring geometry, routed states, installed reduced-motion,
rendered contrast/axe with contrast/incomplete classification, forced colors,
keyboard traces and NVDA remain outstanding.

Label: stale test-coverage notes in merged #561 docs after #586; no docs/code
rollback or finding closure is implied. A11Y-13 remains PARTIAL, A11Y-14
remains OPEN and A11Y-16 remains OPEN (gate blocker coverage; rendered/
installed evidence pending), all seven gate blockers remain unresolved, and no
DS-10 gate closure, Phase 6 acceptance or owner acceptance is recorded.

### C24. PR #561 re-audit and guide still show A11Y-03 OPEN, A11Y-05 OPEN and A11Y-08 PARTIAL after merged PR #587 Library scan announcement and disabled-reason work (stale source/test status; rendered/installed evidence still pending; no finding closed; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:93,95,98` summary table:

> | A11Y-03 | OPEN | Some persistent announcers exist on Board, Library page count and Detail | Confirmations, working/error messages and scan/task/note/journal/Explorer statuses are still conditionally mounted with their text |
> | A11Y-05 | OPEN | - | Terminal scan outcomes are plain text; counters live region is removed; no persistent scan transition region |
> | A11Y-08 | PARTIAL | Unavailable-root action and Detail-header open actions have `aria-describedby` reasons | Selected-root scan bar/cards, Library detail open actions, only-stage delete and sample check still lack associated reasons |

The audit detail at `:180-214` lists Library scan working/error/status gaps
(`:198-200`), `:240-264` lists plain terminal scan outcomes and conditionally
mounted progress counters, and `:310-346` lists the selected-root scan bar
and scan status card disabling scan/retry without `id` or `aria-describedby`
(`:327-329`); the visual-guide rows at lines 689, 691 and 694 retain the same
pre-#587 statuses.

PR #587 (`a35cfb4f378c59c16d8219c4c3e0697f08611ba6`, merged 2026-12-18 09:56
BRT, final head `0a026056`) changes the Library scan portion in application
code/tests only (`apps/client/src/library/LibraryPage.tsx`,
`LibraryPage.test.tsx`, `LibraryPage.accessibility.test.tsx`): keeps separate
atomic polite (`scanNotice`) and urgent (`scanAlert`) scan transition regions
mounted without announcing counter updates, clears them on root change,
announces stopped runtime or scan-status errors once, and associates disabled
scan/retry/cancel controls in the selected-root scan bar and scan status card
with visible `disabledReason` explanations via `aria-describedby` (`useId`);
tests cover transitions, repeated actions, root switching, counters, stopped
workers, status errors and disabled reasons. No docs were updated, so #561
audit/guide retain the old statuses; rendered axe, keyboard/focus traces,
installed WebView2/NVDA speech, forced-colors and reduced-motion evidence
remain outstanding, and other A11Y-03/A11Y-08 surfaces remain.

Label: stale source/test status in merged #561 docs after #587 Library scan
work; no docs or code rollback is implied. A11Y-03 and A11Y-08 remain DS-10
gate blockers (A11Y-05 is not a gate blocker) and none is recorded closed
(other A11Y-03/A11Y-08 areas remain; rendered/installed evidence pending), all
seven gate blockers remain unresolved, and no DS-10 gate closure, Phase 6
acceptance or owner acceptance is recorded.

### C25. PR #561 re-audit and guide still show A11Y-19 OPEN and A11Y-03 OPEN after merged PR #590 Library pagination focus and persistent notice work (stale source/test status; rendered/installed evidence still pending; no Phase 6 acceptance)

`docs/review/a11y-ds10-reaudit-20261217.md:93,109` summary table:

> | A11Y-03 | OPEN | Some persistent announcers exist on Board, Library page count and Detail | Confirmations, working/error messages and scan/task/note/journal/Explorer statuses are still conditionally mounted with their text |
> | A11Y-19 | OPEN | - | Pagination focus restores only to populated results heading; empty/no-match page leaves pending focus armed |

The audit detail at `:198-199` lists conditional `paginationNotice` / refresh
error paragraphs in `LibraryPage.tsx`, and `:508-525` states `pendingPageFocus`
restores focus only when `listHeadingReference.current` is non-null on a
populated page while empty/no-match panels render separate headings and lack
empty-next-page, stale-intent and later-refresh tests; the visual-guide rows
at lines 689 and 705 retain the same pre-#590 statuses.

PR #590 (`758d6b2f605a230d9005d76a570727868f9fd6ed`, merged 2026-12-18 11:13
BRT, final head `f2a458fd`) changes the Library pagination portion in
application code/tests only (`apps/client/src/library/LibraryPage.tsx`,
`LibraryPage.test.tsx`, `LibraryPage.accessibility.test.tsx`): consumes
`pendingPageFocus` on any terminal (`pageState.kind !== "loading"`) page
commit and attaches `listHeadingReference` to empty, no-match and error
headings as well as populated results while respecting later user interaction;
includes the page number in empty-page announcements; keeps `paginationNotice`
polite `role="status"` `aria-atomic="true"` mounted (visually hidden when null)
before snapshot restarts; and marks `pageAnnouncement`, `scanNotice` and
`scanAlert` with `aria-atomic="true"` and separate classes. Tests cover keyboard
paging, empty and failed pages, later refresh without stealing focus, and the
persistent snapshot notice. No docs were updated, so #561 audit/guide retain
the old statuses; rendered keyboard, forced-colors and NVDA/installed-app
evidence remain outstanding and wider A11Y-03 surfaces remain.

Label: stale source/test status in merged #561 docs after #590 Library
pagination work; no docs or code rollback is implied. A11Y-03 remains a DS-10
gate blocker (A11Y-19 is not a gate blocker) and is not recorded closed (wider
A11Y-03 areas remain; rendered/installed evidence pending), all seven gate
blockers remain unresolved, and no DS-10 gate closure, Phase 6 acceptance or
owner acceptance is recorded.

### C26. Consolidated DS-10 recount at `686ea7e0` supersedes the per-fix snapshots (15/19 source-closed, 4 partial, 0 open; A11Y-01 scoping swing vs the owner's 16/3 count; rendered/installed evidence still pending; no DS-10 gate closure; no Phase 6 acceptance)

The #561 re-audit/guide snapshot (CLOSED 02/06/07/12, PARTIAL 01/08/13, OPEN
the other twelve at `1c004cef`) and the per-fix C17-C25 entries above record
each post-#561 fix separately. Consolidated at `686ea7e0`, the source/test
classification is CLOSED 02/04/05/06/07/08/09/10/11/12/14/15/17/18/19 (15/19),
PARTIAL 01/03/13/16 and OPEN none. Residuals keeping the four partials open:
A11Y-01 Board card fields/tags have no focus preparation or restore while
rating/priority/disposition/favorite/tag controls disable during field
updates; A11Y-03 conditional alerts (Library refresh-error, checklist
addError, Board tagError) are not mounted before updates; A11Y-13 Explorer
search border is not ratio-locked to its CSS declarations; A11Y-16 has no
rendered axe/contrast pass on the current head (jsdom suites still disable
color-contrast). The owner's audit count of 16/19 source-closed with 3
partial is reproduced only if A11Y-01 is scoped to its enumerated surfaces
excluding the Board fields/tags residual; that scoping choice is left to
the owner and is not settled here.

Label: consolidated recount annotation only; no docs or code rollback is
implied and the earlier per-fix entries stand as dated records. Gate
blockers 01/03/16 remain partial and 08/09/15/17 are source-closed;
rendered/installed evidence on the current head (axe contrast, keyboard
traces, NVDA, forced-colors, reduced motion, Luna captures) remains pending
for every finding - the #576 installed bundle is pinned to `2076cef3`
(pre-#573, pre-#577-#591) - so the DS-10 release bar stays open and no
DS-10 gate closure, Phase 6 acceptance or owner acceptance is recorded.

### C27. PR #592 implementation-plan document still says preparatory after PR #594 delivered the FTS implementation (stale plan-status wording; no acceptance change)

`docs/notes/phase-5/note-search-implementation-plan.md` at `0c50de39` still
reads "Status: preparatory, 2026-12-18. No implementation or migration is
delivered by this document." PR #594
(`0c50de39a922b1690086463d2275e015f4d9fbc5`, merged 2026-12-18 16:23 BRT)
has since delivered that implementation (migration 030 FTS5 index,
Board/Library Search notes) without updating the plan document; the plan
text is scoped to the document itself, so it is not false about itself,
but its status line now understates main. The Phase 5 checkpoint refresh
and notes improvement plan are likewise unchanged by #594 and still record
acceptance on hold under RM-10.

Label: stale plan-status wording after #594; no docs rollback is implied.
All four pulled-in RM-10 notes items are merged and no Phase 5 acceptance
is recorded, so Phase 5 remains `working-ahead` pending an explicit owner
acceptance decision.

### C28. PR #595 closes A11Y-01/A11Y-03 at source level (recount 17/19 closed, PARTIAL 13/16; A11Y-16 rendered subpart and NVDA deferral unchanged; no DS-10 gate closure; no Phase 6 acceptance)

At `686ea7e0` the recount (C26) was 15/19 source-closed with PARTIAL
01/03/13/16, and the owner's 16/3 count depended on scoping A11Y-01 to its
enumerated surfaces. PR #595 (`7b2ed0d870d1cf9d7c6cbd25c27361340513bbc9`,
merged 2026-12-18 17:04 BRT with Gui go, final head `ba2ff7e8`, checks
15/15 green, no closing references, #399 stays open by design) resolves
the swing in code: `updateFields`/`updateTags` now capture focus before
the editors disable and restore in `finally`, and the three conditional
alerts named in C26 are always-mounted. Caveat recorded for A11Y-03: no
dedicated transition tests were added for the Library refresh-error and
Board tagError instances, so closure rests on unconditional JSX plus
pre-existing persistent-alert tests. A11Y-13 remains PARTIAL (#595 locks
boundary tokens but does not link the Explorer search declaration to
them) and A11Y-16 remains PARTIAL (contrast coverage extended; the
rendered axe pass is still absent and jsdom suites still disable
color-contrast). The PR body explicitly defers rendered axe, NVDA,
forced-colors and installed traces and leaves #399 open for them; the
NVDA deferral is therefore unchanged.

Label: recount supersedes C26 as the live reading; C26 stands as the
dated `686ea7e0` record. Among the seven former gate blockers only
A11Y-16 remains, and only for rendered evidence; rendered/installed
evidence on the current head remains pending for every finding, so the
DS-10 release bar stays open and no DS-10 gate closure, Phase 6
acceptance or owner acceptance is recorded.

### C29. PR #597 enables scan-console by default, but `ARCHITECTURE.md` on main still describes the hidden feature-only runner

PR #597 (`6aebb3a3b28875a0ec825aec88136d1620e02d0c`, merged 2026-12-18
21:19 BRT, final head `e83162a9`, checks 15/15 green, no closing
references) sets `default = ["scan-console"]` in
`apps/desktop/src-tauri/Cargo.toml` and updates the manifest and
`scan_console.rs` comments accordingly, so standard desktop builds now
compile and run the scanner. `ARCHITECTURE.md` on main (the
scan-execution/host paragraph) still says "The runner stays hidden: only
the explicit `scan-console` cargo feature compiles the scanner crates,
and production scanning still requires an owner activation." The same
stale `default = []` premise remains in the RM-5 and default-build
passages of main's own copy of this note; this branch note updates its
corresponding passages. No other live main document was found stating
the pre-#597 default: `DEVELOPMENT.md`'s feature-enabled scan-console
test rows remain accurate as explicit test invocations, and its
"default app ... inactive for parser analysis" sentence still holds
because `analysis-jobs` remains opt-in.

Label: stale architecture wording after #597; it needs a correcting docs
change on main (not made by #597, which changed no docs). The activation
changes no phase label: Phase 2 remains `accepted`, Phase 6 remains
`working-ahead`, and Phase 3 remains `accepted` with backlog.

### C30. PR #599 removes the Drive add action, but `owner-open-questions-20261215.md` RM-8 context still says Preferences still exposes it

PR #599 (`887b2c65dd939e5e65b59872a04036a89ec447e4`, merged 2026-12-18
22:04 BRT, final head `76a0b9d4`, checks 15/15 green, no closing
references) removes the "add Google Drive virtual drive (experimental)"
button, its `drive-virtual-help` text and the dead `ScanRootMode`
threading from `ScanRootsManager`, implementing RM-8 (the experimental
Preferences add action is not supported). The RM-8 context in
`owner-open-questions-20261215.md` on main still says, verbatim: "The
Preferences UI still exposes the experimental virtual-drive add action
(`apps/client/src/app/ScanRootsManager.tsx`)." Main's own copy of this
note likewise still refers to the action in the present tense in its
RM-8 records; this branch note updates its corresponding passages. The
dated audits (`a11y-audit-20261214.md` and the DS-10 re-audit against
`1c004cef`) retain pre-#599 descriptions and test line references as
historical snapshots; #599 claims no DS-10 finding closure, so the C28
recount stands and no finding status changed. Already-stored
`driveVirtual` roots are unaffected: the mode remains valid in the
contracts/storage and the stored root still shows its badge (regression
test at `887b2c65`).

Label: stale RM-8 context wording after #599; it needs a correcting docs
change on main (not made by #599, which changed no docs). The removal
changes no phase label: Phase 6 remains `working-ahead`, Phase 11
Google Drive Sync (current Phase 12) remains `not started`, and Phase 2
remains `accepted`.

### C31. Dependency bumps #826/#827/#829/#830 leave the `DEVELOPMENT.md` pin table stale

PRs #826 (uuid), #827 (jsdom), #829 (@tauri-apps/cli) and #830
(typescript-eslint) merged 2026-12-28 with checks 15/15 green and no
closing references, updating the lockfiles to uuid 1.30.0,
jsdom 31.3.0, @tauri-apps/cli 2.13.1 and typescript-eslint 8.77.0
(verified in `Cargo.lock` and `pnpm-lock.yaml` at `30e30f27`). The
Phase 1 pin table in `DEVELOPMENT.md` still lists uuid 1.29.3,
jsdom 31.0.1, typescript-eslint 8.75.0 and Tauri CLI 2.12.4, although
`DEVELOPMENT.md` requires a pin update to refresh the table in the
same PR. PR #828 (@types/node 24.19.2 to 24.19.5) has no pin-table
row.

Label: stale pin-table wording after the bumps; it needs a
correcting docs change (not made by the bump PRs, which changed no
docs for the table). The bumps change no phase label: Phase 1
remains `complete` and no other phase status changed.

## 9. Owner decisions status and remaining pending list

**Recorded DECIDED on 2026-12-16 call (this note is the decision-status
record; PR #545 `6c877538` applied the decisions and annotations across
repository docs):**

1. RM-2 scope accepted with corrected generic-parser framing (generic walker +
   era detection, fail soft on unknown builds; three builds are verified
   evidence only).
2. RM-2 deferrals go to Phase 3 backlog as follow-up slices, one field at a
   time with preregistered genuine fixtures; Phase 3 exit accepted with that
   backlog; generic-parser contract is the exit criterion; deferred fields are
   not moved to Phase 13.
3. RM-3 budgets accepted as targets for future validation, not certification;
   measurements are characterization only (quiet guard failed). Budget set
   flagged incomplete; additional items proposed in section 7 pending approval.
4. Dedicated performance phase created/placed after Phase 6 and before the
   former Phase 7 (Audio Exports); old Phases 7-13 renumber to 8-14; PR #545
   (`6c877538`) applied the ROADMAP/docs renumbering (this note itself does
   not edit ROADMAP).
5. RM-4 gap 2 / F2: exact 10,000 ms warm scanner target replaced by
   acceptance range 9,000-11,000 ms, then clarified 2026-12-16 12:44 BRT
   (12:45 BRT): any warm p95 below 9,000 ms is ok - only the 11,000 ms upper
   bound applies, so the range keeps its upper bound only. Evidence: warm p95
   6,719 ms (median 6,268 ms, n=10, main `04d6a4c6`) and morning 8,800 ms
   p95; 10,173 ms also falls under the upper bound. Gap/F2 closed as met;
   PR #545 annotated Phase 2 records; PR #554 (`8c18ec0a`, 2026-12-16
   19:34 BRT) then clarified them to the 11,000 ms upper-bound-only wording
   across the owner decisions, Phase 2 plan/evidence docs, and scanner
   target tables (docs-only; no code/threshold change; no phase status
   change).
6. F1: `custom-9995` (exactly 10,000 observations, seed 0) is documented
   standard baseline fixture; 10,000-file fixture's 10,005-observation/
   `ResourceLimit` quirk is recorded known limitation, not fixed now.
7. F3: measure 100,000-entry qualification now AND draft large-scale design for
   100k+ entries via two parallel docs-only efforts. Measurement recorded via
   #537 (`b066849f`) and design approved and merged via #535 (`9740d7da`,
   2026-12-16 13:22 BRT); both closure conditions are met, so **F3 is closed**
   (no longer in progress). The merge alone is not Phase 2 acceptance; Phase 2
   remains accepted with known gaps as recorded 2026-09-14.
8. RM-5 first-run guided setup: on first open the app does not open ready to
   use; it presents an introductory step-by-step guide where the user
   configures folders, paths, and the scanner, with those settings saved and
   persisted across later opens.
9. RM-6 license: **PolyForm Noncommercial 1.0.0** decided 2026-12-16
   (public code; nobody may monetize it - no selling, no use in a paid
   application). The project is source-available rather than open source in
   the strict OSI sense because OSI open source allows commercial use.
   Recorded on main via merged PR #538 `54df8bda` (2026-12-16 13:53 BRT):
   canonical `LICENSE`, `LICENSE_INTENT.md`, and `ROADMAP.md` Phase 3 license
   wording; P0-C legal review remains pending before any public
   binary/installer.
10. RM-6 PyFLP confirmation: PyFLP and `pyflp-community` remain test-time
    oracles only and never ship in installers.
11. RM-7 platforms: the first release is **Windows-only, for now**. No
    promises are made about macOS or Linux, and they are **not** placed on the
    roadmap as a phase - no placeholder phase for them. macOS/Linux remain
    unpromised and are not a roadmap phase.
12. RM-7 supported Windows: **Windows 10 and Windows 11 only** - the most
    recent versions.
13. RM-7 signed installer and SBOM: **DEFERRED to later** ("deixa para
    depois") - not decided against, deferred to later. Cost bands researched
    by Gabumon with prices checked December 2026 (recorded as bands, not a
    vendor pick): Microsoft Trusted Signing about $9.99/month (~$120/year);
    standard OV certificate about $129/year (SSL.com) up to ~$700/year
    (DigiCert), plus key storage - hardware token ~$379 one-time or cloud
    signing from ~$180/year; EV (instant SmartScreen trust) about $349/year
    (SSL.com) to ~$1,272/year (DigiCert). Free open-source signing exists
    (e.g. SignPath Foundation) but likely does not apply because PolyForm
    Noncommercial is not an OSI-approved license.
14. RM-7 security response: **DECIDED - an in-app bug-report channel** where
    users can report bugs covering security problems, interface problems, and
    any kind of problem. This is a report channel, **not** a promised fix
    time; no fix-time promise was made.
15. RM-7 auto-updates: **DECIDED - NOT promised.** The owner does not want to
    promise auto-updates because he does not know whether they can be
    implemented. They may become a feature in the future as a step in some
    later phase - a test/exploration phase to see whether this kind of
    auto-update can be done. Recorded as a future-phase exploration item, not
    a promise; feasibility to be tested later.
16. RM-8 Google Drive: **DECIDED - same treatment.** Using the Google Drive
    folder is a later-phase item to explore adding to the app. Both
    auto-updates and Google Drive are very important features the owner wants
    the app to have in the future, but neither is promised now and neither is
    a current feature - both belong in later phases. The experimental "Add
    Google Drive virtual drive" action in Preferences is **NOT** a current
    supported feature, and that add action was removed from Preferences
    by PR #599 (`887b2c65`, merged 2026-12-18 22:04 BRT; already-stored
    `driveVirtual` roots keep their mode/badge); Drive support moves to
    a later phase as an exploration item. **No phase number is assigned to
    either item yet**; both are
    recorded as future-phase items pending placement (`[OWNER DECISION PENDING]`).
17. RM-9 CI branch protection: **DECIDED - promote `flp-parser-portable` to a
    required branch-protection check** (approved Gabumon's recommendation);
    keep `windows-packaging-smoke` as-is (accepted current cost, revisit only
    if CI time becomes a real bottleneck). Decision basis: at decision time
    all four open PRs (#535, #536, #537, #538) passed `flp-parser-portable` on
    their current heads, so promotion blocks nothing; the PR wave the doc
    worried about has mostly merged. **Implementation DONE (2026-12-16):**
    `flp-parser-portable` is now a required check on `main` - 11 required
    contexts, `strict: true`, verified by read-back (live check confirms
    `docs-policy`, `client`, `rust-portable`, `migration`,
    `windows-foundation`, `security`, `windows-packaging-smoke`,
    `enumeration-windows`, `filesystem-watcher-windows`,
    `scan-execution-windows`, `flp-parser-portable`). PR #545 (`6c877538`)
    updated `DEVELOPMENT.md` to document `flp-parser-portable` as required
    (branch-protection section and Foundation checks table).
18. RM-10 Phase 5 shipped slices: **NOT ACCEPTED as-is.** Notes need
    improvement and the whole thing feels incomplete; acceptance is held until
    the notes work lands. Pulled into scope now: rich formatting in notes,
    full-text search inside notes, revision/version history for notes, and
    journal entry delete (not possible at the 2026-12-16 decision). Tasks,
    timeline, quick fields, and drag-and-drop were not objected to, but
    acceptance is held with the notes work. The docs-only improvement plan
    (formatting options, FTS approach, revision-history storage, journal-delete
    behavior) merged via PR #539
    `35ce6c058c1155187477f2a8d841b54c3cac2a99` as a draft plan with owner
    questions flagged; PR #563 `be2b6bab359291619253676006d556adb859018e`
    later updated that plan only, settling NQ-1 through NQ-13 by delegation on
    2026-12-17 (Gui delegated the follow-up decisions to Astra; see Phase 5
    detail); the plan implements no code, and its merge is not owner
    acceptance. **Implementation progress:** PR #567 (`456306a6`) merged
    2026-12-17 implements journal deletion/history (migration 025,
    code/tests/CI/docs; final head `6736a3dd`; closes no issue), PR #566
    (`6b2ec12a`) merged 2026-12-17 implements project-note revision history
    (migration 026, code/tests/CI/docs; final pre-merge head `5ceee7f8`;
    closes no issue; Dots draft-preservation and migration-order findings
    addressed) and PR #574 (`fa996644`) merged 2026-12-17 implements
    project-note rich formatting (migration 028; v2 subset/escape, Board
    formatting toolbar/safe preview and shared rendering; code/tests/CI/docs;
    final head `e656647f`; no installed WebView2/NVDA capture; closes no
    issue), three of the four pulled-in items; only FTS inside notes remains
    pending on main, and a merge alone is not owner acceptance - Phase 5
    acceptance remains held under RM-10.
19. BW-1a archived projects on the Board: **DECIDED.** Archived projects
    disappear from the default active Board lanes and go to a separate Archive
    view - they do not appear in the same place as active projects. Archived
    is a reversible project flag independent of file presence; archived
    projects are hidden from default active Board lanes, with an explicit
    Archived filter/view to see them. (Confirmed the doc's recommendation;
    no archive column/command/UI exists yet.)
20. BW-1b archived projects in Library: **DECIDED.** Follow the Board
    (BW-1a): archived projects disappear from default active Library results
    and go to a separate Archive view, with counts separate from active
    totals. (The owner did not correct this when stated before BW-2.)
21. BW-2 disposition vs Archived: **DECIDED.** Keep the quick-field
    dispositions as they are - normal, abandoned, and deprecated stay as
    separate creative states, distinct from Archived ("pode deixar tudo como
    ativado" - leave everything enabled/as-is). Do not remove, rename, or fold
    abandoned/deprecated into Archived. Archived remains the single
    cancelled-like status (P8-D6), separate from the disposition field.
22. BW-3 Finalized stage protection: **DECIDED** (already decided in the
    2026-12-15 session; confirmed by Gui on the 2026-12-16 call). The built-in
    Finalized stage is **protected from deletion** (rename allowed). Basis:
    P8-D11 of 2026-12-15 - only Finalized counts as ready, custom stages
    cannot become terminal, and built-in stages ship with the app; deleting
    Finalized would leave no stage carrying readiness semantics and no way to
    restore one (a custom stage cannot become terminal), so protection follows
    from that decision.
23. BW-4 browsing beyond the 100-card lane cap: **DEFERRED to Astra batch
    (item 3).** How a user browses beyond the 100-card lane cap is not
    decided here - do not mark decided
    (`owner-open-questions-20261215.md:417`). Whether pagination, a
    show-more style control, or another approach is used, and the exact
    pagination contract, are design work in the Astra design batch
    (item 3) per the Kanban filter plan.
24. BW-5 touch drag-and-drop: **DECIDED** (supersedes the earlier deferred
    status). Touch drag-and-drop vs Advance/selector: on **desktop**, both
    options make sense - pointer drag AND touch drag; on a **phone or narrow
    screen**, having **only the touch option** is fine for moving a card. The
    movable unit is a **card** (owner corrected himself: not a track, not a
    project).
25. Astra design batching timing: **DECIDED.** Gather all design-related items
    and send them to Astra together in **one session**, not one at a time. Do
    not launch the BW-5 Astra session now; keep collecting design items and
    batch them for a single Astra session later. Current batch (15 items):
    (1) BW-5 touch interaction on narrow layouts; (2) LP-4 global
    activity/journal feed design (Library or Home entry point; per-project
    timeline stays); (3) BW-4 pagination of cards - how to show everything
    beyond the 100-card lane cap; (4) Releases tab design; (5) DS-1
    Archivo/IBM Plex Mono font licensing and bundling; (6) DS-3a chassis
    keys/corner screws/grille; (7) DS-3b 48rem boundary rule; (8) DS-4
    tooltip/context-menu/toast interactions; (9) DS-5 keyboard guide as single
    source of truth; (10) DS-6a minimum desktop window size; (11) DS-7a
    future icon drawings (all Phase 7/8 surfaces); (12) DS-8a additional
    domain colors / color palette; (13) DS-8b app icon redesign; (14) DS-8c
    wordmark/logo lockup; (15) DS-13 `docs/design` filenames. Astra batch is
    still NOT launched - waits for Gui's word once assembled. The BW-5
    interaction decision itself is made (item 24); LP-4 is deferred to Astra
    design (item 28); BW-4 is deferred to Astra design (item 23; exact
    pagination contract is design work in this batch); RL-1 is deferred to
    Astra (Releases tab placement/design is item 4; item 36); DS-1 font
    choice/bundling is deferred to item 5 (item 69);
    DS-3a/3b/4/5/6a/7a/8a/8c/13 are deferred
    items 6-12, 14-15 (items 71-75, 77, 79, 81, 86); DS-6b single-window is
    decided (item 76); DS-7b icon approvals decided (item 78); DS-8b app icon
    question deferred and in batch item 13 (items 80, 81); DS-9 dark-only,
    DS-10 a11y program, DS-12a matrices, DS-12b ID states decided (items
    82-85); next PD-1.
26. LP-1 logical-project route and versions: **DECIDED** (follows the document
    recommendation). The route addresses the stable logical project; the
    selected version/location is explicit state; "versions" and
    "locations/aliases" are distinct concepts; old file-based links redirect
    to the matching project/location. Depends on the G1 logical project spine;
    not implemented yet.
27. LP-3 editing placement: **DECIDED.** Project Detail becomes the main place
    to edit the project note, journal entries, and tasks. The Board keeps only
    quick access (a shortcut).
28. LP-4 global activity/journal feed: **DEFERRED to Astra design (batch item
    2).** The owner finds a global feed interesting but does not know how to
    design it. It joins the Astra design batch as item 2 alongside BW-5 touch
    interaction (item 1), BW-4 pagination (item 3), Releases tab design
    (item 4), DS-1 font licensing/bundling (item 5), DS-3a chassis details
    (item 6), DS-3b 48rem boundary (item 7), DS-4 tooltip/context-menu/toast
    (item 8), DS-5 keyboard guide (item 9), DS-6a minimum window size
    (item 10), DS-7a future icon drawings (item 11), DS-8a additional domain
    colors / color palette (item 12), DS-8b app icon redesign (item 13), DS-8c
    wordmark/logo lockup (item 14), and DS-13 `docs/design` filenames (item
    15). Batch (15 items): (1) BW-5 touch interaction on narrow layouts; (2)
    LP-4 global feed design (Library or Home entry point; per-project timeline
    stays); (3) BW-4 pagination of cards - how to show everything beyond the
    100-card lane cap; (4) Releases tab design; (5) DS-1 Archivo/IBM Plex Mono
    font licensing and bundling; (6) DS-3a chassis keys/corner screws/grille;
    (7) DS-3b 48rem boundary rule; (8) DS-4 tooltip/context-menu/toast
    interactions; (9) DS-5 keyboard guide as single source of truth; (10)
    DS-6a minimum desktop window size; (11) DS-7a future icon drawings (all
    Phase 7/8 surfaces); (12) DS-8a additional domain colors / color palette;
    (13) DS-8b app icon redesign; (14) DS-8c wordmark/logo lockup; (15) DS-13
    `docs/design` filenames. Do not launch the Astra session yet - keep
    collecting design items.
29. LP-5 journal entry delete: **DECIDED.** Journal entries can be deleted. A
    revision history is kept for the user, but the user can also choose to
    delete from the history (i.e. delete the history too). The #563 plan
    update selects NQ-10 J3 two-stage deletion (keep deleted entries/revisions
    in a separate history section until restore or removal; removal/purge
    affects only the active database with no undo, earlier backups remain and
    can restore removed text, separate prompts state that scope), consistent
    with this decision; the Dots Medium 7770898784 caveat remains a wording
    clarification for the plan, not a change to this decision. Implemented by
    merged PR #567 (`456306a67b99306435a529762f89d0057b7ece3d`, 2026-12-17
    16:10 BRT, Phase 5 notes slice 1 journal deletion/history, migration 025,
    code/tests/CI/docs; final head `6736a3dd`; closes no issue); its merge
    alone is not owner acceptance and Phase 5 acceptance remains held under
    RM-10.
30. LP-6 Library root scope: **DECIDED** (accepted the recommendation).
    Library keeps showing one scan root at a time as the default (isolation
    keeps reads bounded); an explicit multi-root view only if cross-root
    browsing becomes a real need. The owner agreed with the reasoning that
    mixing roots risks the same unbounded-query problems as the 100k-entry
    work.
31. LP-7b embedded FLP artwork: **DECIDED** (owner liked and approved the
    recommendation). Embedded FLP artwork stays behind a separate bounded
    parser spike; no current-scope promise. Project artwork stays limited to
    user-assigned local images for now.
32. LP-8 research part: **CLOSED by ordered docs update, merged via PR #541
    `43e1f840` (2026-12-16).** `docs/review/owner-open-questions-20261215.md`
    was updated: pre-#541 stale "open PR #518" references (lines 8, 67, 529,
    721, 747) corrected to merged PR #518 (`6c9e4186`) with a link to the
    standards doc; at baseline `43e1f840` (unchanged at `35ce6c05`,
    `9740d7da`, `54df8bda`, `51f29858`, `3ba27e03`, `656bdbb5`, `4b4df4bc`,
    `d3bcd4ca`, `5b8a1413`, and `2bd67e61`), #518 appeared at lines 4, 10, 72,
    524, 541, 740, 766, 778; after PR #545 annotations, at baseline `6c877538` (unchanged at
    `c4830299`) #518 appeared at lines 4, 10, 72, 566, 572, 589, 804, 810,
    832, 838, 850; at baseline `8c18ec0a` (#554 RM-4 clarification) #518
    appears at lines 4, 10, 72, 574, 580, 597, 812, 818, 840, 846, 858;
    FC profile summary recorded in LP-8, and LP-8 narrowed to the owner
    decision.
33. LP-8 shared image-asset policy and Library artwork: **FULLY DECIDED
    (2026-12-16).** (1) Project artwork follows the **same policy** as the
    release cover - one shared image-asset policy (FC-1..FC-9 profile from
    merged PR #518) for project artwork and release covers. (2) Library rows
    show **display-only artwork**, with no quick-assign shortcut unless proven
    useful later. Both decisions were recorded in the open-questions doc via
    merged PR #541 `43e1f840`. Thumbnail/cache behavior and
    removal-confirmation wording were not separately decided - recorded as
    design-doc follow-ups, not owner decisions.
34. LP-9 read bounds: **DECIDED (2026-12-16).** Keep 50 timeline entries per
    page and the 500-row journal read bound as accepted v1 limits; both are
    bounded with exact totals; revisit only if usage shows paging friction.
    LP-7a is decided (owned-copy project artwork).
35. LP-10 root-relative path wording: **DECIDED (2026-12-16).** Keep the
    guide's root-relative policy; it is just a wording fix - update the
    design-reference wording to "full distinguishing root-relative path" so it
    cannot be read as requesting an absolute path. Block 3
    (Library/Project Detail/workspace) is now complete (LP-7a decided:
    owned-copy project artwork).
36. RL-1 Releases destination: **DEFERRED to Astra batch (item 4).** Where
    releases/albums live in navigation and what the first release views are
    is not decided here (`owner-open-questions-20261215.md:655`:
    "DEFERRED to the Astra batch. Not decided here."). The Releases tab
    placement/design question becomes Astra batch item 4, together with the
    other batch items: (1) BW-5 touch interaction on narrow layouts, (2)
    LP-4 global activity/journal feed design, (3) BW-4 card pagination
    beyond 100 cards
    per lane, (5) DS-1 Archivo/IBM Plex Mono font licensing and bundling, (6)
    DS-3a chassis details, (7) DS-3b 48rem boundary, (8) DS-4
    tooltip/context-menu/toast, (9) DS-5 keyboard guide, (10) DS-6a minimum
    window size, (11) DS-7a future icon drawings, (12) DS-8a additional domain
    colors / color palette, (13) DS-8b app icon redesign, (14) DS-8c
    wordmark/logo lockup, (15) DS-13 `docs/design` filenames. Astra batch is
    still NOT launched - it waits for Gui's word once assembled.
37. RL-2a release metadata fields: **DECIDED (2026-12-16).** Follow the doc
    recommendation - first slice ships **title and kind only**
    (`album`/`ep`/`soundtrack`/`collection`); description, target release
    date, actual release date and other optional metadata are deferred until
    a real need appears.
38. RL-2b release notes format: **DECIDED (2026-12-16).** Follow Gabumon's
    recommendation - release notes are **plain text with a stated length
    bound for v1**, matching the project-note baseline; rich text deferred.
    Exact bound number is an implementation detail, not decided now. Reasons:
    one editor/format; RM-10 rich-formatting work for project notes hasn't
    started yet (don't open the same front twice); release notes are short by
    nature; the bound keeps a giant note from breaking the release view.
39. RL-2c release track numbers: **DECIDED (2026-12-16).** Follow the doc
    recommendation - display **automatic 1..N from order** for v1; keep an
    optional manual display number only if real releases need it. The
    underlying stable rank still controls order.
40. RL-4 archived album behavior: **DECIDED (2026-12-16).** Follow Gabumon's
    recommendation - archived albums follow the same rule as archived projects
    (BW-1a/BW-1b): disappear from active release views and the Board album
    filter, go to the Archive view, can be unarchived, and do not count toward
    active readiness totals. Inside the Archive view an album may show its
    readiness normally.
41. RL-5 durable user selections: **DECIDED (2026-12-16).** Follow Gabumon's
    suggestion - durable, explicitly user-chosen pointers: a current/master
    FLP per logical project; a final export per project (NOT per album track -
    the per-track album version pointer already covers the album side; a third
    pointer would duplicate it); and a chosen album version per release track.
    Never infer "current" from modification time or filename; merge reads the
    persisted current-project-version pointer and shows the selected version
    clearly. "Make current" persists instead of only changing a URL param.
42. RL-6 branching copy/keep matrix: **DECIDED (2026-12-16).** Follow the doc
    recommendation - the D4 duplicate/branch rule stands (copy current state,
    diverge independently). Settled leftovers: copy user-authored current
    state including current journal text AND its revisions; keep immutable
    observed activity history scoped to the source (does not copy); album
    track branch enters the same album as a version per P8-D5. Whether other
    album flags copy is part of the preservation matrix to define before
    implementation.
43. RL-8 UI taxonomy: **DECIDED (2026-12-16).** Keep the user-facing concepts,
    badges, and filter labels **separate and typed** (Album, Genre, Tags) so
    an album name and a genre name cannot be confused, even if storage is
    shared.
44. RL-9a Apple-first 4000x4000 export / cover validation posture: **DECIDED
    (2026-12-16).** No Apple-first 4000x4000 export mention in v1. The app
    **recommends 3000x3000** as the streaming standard and guides the user to
    upload following streaming album-art standards, but **never rejects or
    blocks other resolutions** - unfinished art must be uploadable (the
    correct resolution may not exist yet). This **refines** the merged #518 FC
    profile's "non-conforming images refused as release cover by default"
    rule: cover validation is **advisory guidance, not an upload block**. Next:
    RL-9b (opt-in cover fix/conversion flow) - its premise shifts: with no
    rejection, the fix flow is optional help to reach the standard, not a step
    to unblock a rejection.
45. RL-9b cover fix/conversion flow: **DECIDED (2026-12-16).** **Guidance-only
    for v1** - no opt-in cover fix/conversion flow now; add it later only if
    usage shows a real need, under the #518 constraints (explicit crop
    rectangle confirmed by the user, no upscaling, new derived copy, original
    kept separately), never silently convert. Block 4
    (Releases/albums/genre/tags) is now complete.
46. AU-2 codec/format limits: **DECIDED (2026-12-16).** Format-based only -
    allowlist **WAV PCM, MP3, FLAC** by file format; **no new numeric limits**
    for size, duration, sample rate, or channel count. Existing **4 GiB
    exclusion stays as-is**. Revisit only if gigantic files ever show a real
    performance impact.
47. AU-3 streaming/concurrency/range policy: **DECIDED (2026-12-16).** Follow
    the doc recommendation - accept the **one-global-stream** and **bounded
    single-range** principles now; set final numbers only after representative
    synthetic master measurements, and document what the browser decoder
    cannot enforce. **Measurement record merged 2026-12-16 via PR #549**
    `5b8a141335223c69cf1e9ed406f014076a4a26e6` (measurement-only;
    synthetic-master streaming/seek/session record and 47-variant decoder-limit
    matrix; final numeric limits remain an owner decision; no phase status
    change).
48. AU-4 per-root media-read authority: **DECIDED (2026-12-16).** Follow the
    doc recommendation - explicit per-root audio-read toggle, **off by default
    for new and existing roots**, with a clear explanation and a one-time
    prompt on first audio use; revoking stops playback but preserves export
    rows and association history.
49. AU-5 protocol/transport/origin contract: **DECIDED (2026-12-16).** Follow
    the doc recommendation - approve the **dedicated Rust-protocol ADR** and
    the **opaque-query transport**; require packaged and development origin
    tests plus installed WebView2 evidence; keep the generic asset protocol
    rejected. **ADR-009 recorded via merged PR #543**
    `2bd67e6178395bbd056591bc86b49b488de347eb` (docs-only;
    `docs/adr/009-dedicated-rust-audio-transport.md` and ADR index row;
    implementation and required evidence remain pending; no phase status
    change).
50. AU-6 stems/sample-like candidate presentation: **DECIDED (2026-12-16).**
    Follow the doc recommendation - show all candidates with an explicit
    **"unreviewed"** state and recency-ordered suggestions; let users
    confirm/reject/ignore; never hide or classify by name alone.
51. AU-7 audio metadata details: **DECIDED (2026-12-16).** Follow the doc
    recommendation - keep discovery **metadata-only**; if
    duration/sample-rate/channel values are shown, extract only a **bounded
    fixed-prefix header** at explicit confirm/play or a reviewed metadata
    action, with fixed unsupported outcomes.
52. AU-8 ambiguous multi-hardlink exports: **DECIDED (2026-12-16).** Follow
    Gabumon's opinion (same as the doc recommendation) - keep the
    **fail-closed refusal for v1**; if a legitimate workflow needs hardlinked
    exports, add a separate reviewed policy with explicit user confirmation
    showing why playback is ambiguous. Block 5 (Audio exports, playback and
    media) is now complete (AU-1 decided separately, item 89).
53. BR-1 backup/restore workflow: **DECIDED (2026-12-16).** Follow the doc
    recommendation - keep never-overwriting-live safety; add a native
    backup-now action and a guided restore that validates into a fresh
    location, then offers an explicit switch/relaunch while preserving
    originals. Implementation not done in this thread.
54. BR-2 backup retention/portable export: **DECIDED (2026-12-16).** Follow
    the doc recommendation - keep pre-migration backups; add a bounded
    retention rule (recent N plus one per schema version); add a manual
    portable backup/export that excludes tokens, logs, and private paths.
    Implementation not done in this thread.
55. BR-3 copied assets in backups: **DECIDED (2026-12-16).** Follow the doc
    recommendation - one owned app-data asset store with content hashes; asset
    manifest included in backup/restore validation; restore into a fresh
    location; show the existing placeholder plus a clear warning if an asset
    is missing rather than blocking database restore. Implementation not done
    in this thread.
56. BR-4 local export/delete and "What syncs": **DECIDED (2026-12-16).**
    Follow the doc recommendation - define an explicit export format and a
    local delete flow with clear scope and confirmation; show the sync
    category list and exclusions (paths, audio, FLPs, tokens) before the user
    enables Drive. Implementation not done in this thread.
57. BR-5 immutable history retention: **DECIDED (2026-12-16).** Follow the doc
    recommendation - keep immutable history until storage measurements justify
    a policy; if pruning is added, define it as a separate reviewed
    maintenance operation that never rewrites or deletes the current good
    snapshot. Block 6 (Backup, restore and data lifecycle) is now complete.
    Implementation not done in this thread.
58. PP-1 promotion of unverified-era partial results: **DECIDED (2026-12-16).**
    Follow Gabumon's opinion (same as the doc recommendation) - keep the flag
    off until genuine era representative saves and GUI expectations exist;
    then make promotion an **explicit versioned capability with a written
    per-era checklist** rather than an environment variable.
59. PP-2 era coverage and older-FL scope: **DECIDED (2026-12-16; older-FL
    scope 11:44-11:46 BRT voice call; era labels clarified same day).** Follow
    the doc recommendation - do not guess pre-11.5 encoding; collect the two
    era representatives (25.2.4.5242, 26.1.1.5547) before promoting their
    eras. **Older FL versions matter:** era coverage investment for older
    FL versions is approved. **Era-label clarification (Section 8, C7):**
    the inventory/clarification record behind this note says Gui's real
    projects use FL20 and FL21 and no FL22/FL23 saves exist - Image-Line
    skipped those numbers (21 -> 2024), and projects from that period are
    FL21 saves; PR #545 records the older 11:44 BRT wording "FL20, FL21,
    FL22, FL23 in use" with FL20-23 coverage approved
    (`owner-open-questions-20261215.md:1159`;
    `owner-decisions-20261216.md:245-248`), while PR #556 D4 (2026-12-16
    20:28 BRT) records "FL 22/FL 23 remain FL 21 saves; no fabricated slots"
    and no FL22/FL23 fixture slot is invented. **Saved-version recheck
    recorded by #557 (`f4921ddf`, 2026-12-17 06:51 BRT) section 5:** 2,938
    inventory files checked by exact saved-version event; zero FL22/FL23
    saves, zero `25.2.4.5242` saves (all 455 FL 2025-family saves
    `25.1.3.4922`), zero `26.1.1.5547` saves (all 289 FL 2026-family saves
    `26.1.0.5530`); acquisition/install NOT authorized, both representatives
    uncollected, FL20/21 unpromoted pending D3 (OPEN). Era inventory
    2026-12-16: 2,938 owner `.flp` files, FL21 853 (inventory thread
    `mcp:2ecbebc9`); his old `.flp` files can serve as fixtures; parser tests
    need only the file, no old FL install; he will NOT install old FL versions.
60. PP-3 remaining FLP field prioritization: **DECIDED (2026-12-16; slice
    order 11:47 BRT voice call).** Follow the doc recommendation - tie to the
    Phase 3 exit decision (already taken in RM-2: deferrals stay as Phase 3
    backlog slices) and pick one field-backed slice at a time with
    preregistered genuine fixtures rather than bundling several unqualified
    layouts. Slice order is the order listed in the PP-3 question:
    (1) automation targets/curves/placement, (2) MIDI summaries, (3) mixer
    effects/routing/nested plugins, (4) richer arrangements/duration, (5)
    generator names for other eras; the order does not matter to him.
    **Slice-1 automation targets/curves/placement spec and fixture
    preregistration merged 2026-12-16 via PR #547**
    `d3bcd4cae47bd01a4ce7f6ef55f78324764f5482` (spec-only; no parser
    implementation, new FLP bytes, or fixture approval; no phase status
    change). **Slice-2 MIDI summaries spec and fixture preregistration merged
    2026-12-16 via PR #548**
    `656bdbb596fb339e8095fbb9b415b21c4a71fccb` (spec-only; no parser
    implementation, new FLP bytes, or fixture approval; no phase status
    change). **Slice-3 mixer effects/routing/nested plugins spec and fixture
    preregistration merged 2026-12-16 via PR #550**
    `4b4df4bc20deb149acaf68582102847770112aa2` (spec-only; no parser
    implementation, new FLP bytes, or fixture approval; no phase status
    change). **Slice-4 richer arrangements/duration spec and fixture
    preregistration merged 2026-12-16 via PR #551**
    `3ba27e0319d59721c7c9192a4e122c3b6dabfb96` (spec-only; no parser
    implementation, new FLP bytes, or fixture approval; no phase status
    change). **Slice-5 generator names spec and fixture preregistration
    merged 2026-12-16 via PR #552**
    `c4830299e09f04ef0d042b80e84d8cc7e4c5af9d` (spec-only; no parser
    implementation, new FLP bytes, or fixture approval; no phase status
    change). **Slice-6 era-support scope proposal merged 2026-12-16 (21:54
    BRT) via PR #556** `3e74e5ed55d63d0fded61092c0939f735f377e41` adds
    `docs/review/pp3-slice-6-scope-proposal.md` (scope proposal only: era
    support for slice 6; sample resolution deferred to separate later slices
    under PP-5; records owner decisions D1-D7 at 20:28 BRT; D3 GUI-expectation
    equivalence open; D5 first promotion set deferred until fixture gates
    pass; no parser implementation, no new fixture approval, no era promotion,
    no sample-resolution grant, no Phase 3 acceptance; no phase status change).
    **Slice-6 era-profile promotion design and fixture preregistration merged
    2026-12-17 (06:51 BRT) via PR #557**
    `f4921ddfd4e2c3f65bb39e2e86edf598b46fff7b` adds
    `docs/review/pp3-slice-6-era-support-design.md` (design/preregistration
    only: `era-profile-promotion-v1` contract, C1-C14 checklist, all era
    profiles unpromoted, PP-1/PP-2 fixture requirements, Dots audit correction
    on `extracted` numeric/text provenance; D3 GUI-expectation equivalence for
    FL20/FL21 OPEN with options A/B/C; D5 first promotion set pending fixture
    gates; D4 collection check finds zero `25.2.4.5242` and zero `26.1.1.5547`
    saves among 2,938 owner files, matching-build acquisition/install NOT
    authorized, both representatives uncollected; no parser implementation,
    fixture approval, era promotion, experimental-flag change,
    sample-resolution grant, or Phase 3 acceptance; no phase status change).
61. PP-4 plugin identity: **DECIDED (2026-12-16).** The owner wants
    **installed-plugin discovery**, overriding the doc recommendation to keep
    exact saved-reference groups. Constraints that still stand: `SECURITY.md`
    forbids loading VST/native DLLs, so discovery must be inventory-based
    without loading binaries, and it needs a separately reviewed
    normalization/inventory design. **Alias merging was NOT decided** (he
    asked for installed discovery, not canonical alias merging). **Design
    record merged 2026-12-16 via PR #544**
    `51f298586527ed8a3aed2be9d9d974a01e3cad77`, adding
    `docs/review/installed-plugin-inventory-design-20261216.md` (design-only;
    alias merging and saved-reference linkage remain undecided; no phase
    status change). **MVP implementation plan merged 2026-12-16 via PR #555**
    `19398bdb362471231f63d18416a6f183029c8cfb`:
    `docs/review/plugin-explorer-mvp-implementation-plan-20261216.md` (draft
    implementation plan for owner review: seven slices and ten
    Astra-delegated v1 decisions in Section 6; no implementation or fixture
    approval; alias merging and saved-reference linkage remain undecided).
    **Slice 1 prerequisite records and Slice 2 pure policy crate merged
    2026-12-17 (07:19 BRT) via PR #559**
    `c2e6307c07ea08c451f40c6cbeaafe74086edb72`: adds
    `docs/adr/010-installed-plugin-inventory-boundary.md` (Accepted
    2026-12-16, PP-4),
    `docs/review/plugin-explorer-mvp-decisions-20261216.md` (ten delegated
    decisions carried into the implementation contract without reopening),
    the ADR index row, and the pure platform-independent
    `crates/plugin-inventory/` `fruitboard-plugin-inventory` policy crate
    (fixed vocabulary, budgets, injected ports, bounded metadata-only
    traversal, bounded in-house JSON5 `moduleinfo.json` parser,
    normalization, tests; workspace/Cargo.lock; zero package dependencies).
    No OS adapter, storage schema, native command, sync projection, telemetry
    or UI is activated; binaries are never opened/loaded/validated/executed;
    no issue closed. Phase 3 remains accepted with backlog; Phase 4 remains
    `not started` (not the project-identity spine); a merge alone is not
    owner acceptance. **Slice 3 Windows read-only source adapter merged
    2026-12-17 (12:41 BRT) via PR #564**
    `b7a0ebc3b30f913d1268373e3925468b3bfcc684`: adds Windows Known Folder/
    allowlisted registry/`CLAP_PATH`/handle-relative source adapter behind
    Slice 2 injected ports, tests/policy checks, target-gated `windows-sys`
    features/Cargo.lock, rust-portable CI + `DEVELOPMENT.md` row 570, and
    Slice 3 registry allowlist record + ADR-010/decisions references; shares
    one worker-start 60-second deadline/cancellation across resolution and
    traversal (Dots comment addressed); no migration; adapter inactive in
    desktop app/storage/commands/UI; binaries never opened/loaded/validated
    for content; no issue closed; alias merging/saved-reference linkage open.
    **Slice 4 device-local inventory storage merged 2026-12-17 (18:57 BRT) via
    PR #570** `b839827d8828b307eda3052b9573d420f1ee1dbc`: adds migration 027
    (five strict additive device-local `plugin_inventory_*` tables and query
    indexes), complete-only generation-fenced commits and fenced
    non-authoritative outcome history, user-folder add/remove/clear/reset
    semantics (add advances generation), bounded path-free query pages/cursors
    and saved-reference query-plan audit; storage-only/inactive in apps (no
    command, UI, scanner, parser, registry, binary open/load, sync or
    saved-reference linkage); final head `65a417a8`, checks 15/15 green; Dots
    comment 7813034704 addressed via landed 025/026 ledger order and
    add-folder generation advance with regression test; closes no issue;
    alias merging/saved-reference linkage open. **Slice 5 native commands and
    worker merged 2026-12-17 (21:55 BRT) via PR #575**
    `2076cef3e72d6f510fc553b6856ce2e11e3c6680`: adds six typed default-registered
    Tauri commands returning fixed unavailable/plugin_inventory_disabled
    envelopes without linking the adapter unless the explicit default-off
    `plugin-inventory` feature is enabled, strict request decoding, one
    bounded refresh worker (cooperative cancellation, 60-second deadline,
    stale-generation fencing/state-lock publication, SQLite released during
    I/O), native-only paths/Rust folder picker, opaque path-free projections,
    six scoped permissions/exact capability entries, SafeDiagnostic redaction
    and fixed diagnostics, feature-enabled CI tests/Clippy in existing
    windows-foundation job; addresses #570 review M1-M3 and leaves L4-L7/N8/N9
    follow-ups; no new migration, no Slice 6 UI at that baseline (Slice 6 later
    merged in #577), no sync/alias/saved-reference linkage; final head
    `79fab437`, checks 15/15 green; closes no issue. Phase 3
    remains accepted with backlog (PP-4 slices 1-5 merged; Slice 6 later
    merged in #577 leaving slice 7: synthetic installed-device qualification
    and MVP closure); Phase 4 remains `not started` (not the project-identity
    spine); a merge alone is not owner acceptance.
62. PP-5 broader sample resolution/persistence: **DECIDED (2026-12-16).**
    Follow the doc recommendation (and Gabumon's opinion, same) - keep sample
    reports ephemeral and non-authoritative; require a separate explicit grant
    and design review for each expansion; do not claim FL Studio's resolver
    semantics.
63. PP-6 provenance/confidence vocabulary: **DECIDED (2026-12-16).** Follow
    the doc recommendation - define one shared status/provenance/confidence
    contract and show it wherever a value is shown; keep manual data visually
    distinct from extracted and never put an extracted seal on an inference.
    Block 7 (Parser) is now complete.
64. SP-1 Drive sync encryption: **DECIDED (2026-12-16).** Follow Gabumon's
    opinion - **provider encryption baseline** (Drive app-data, minimized
    payloads) for v1; client-side end-to-end encryption stays as a later
    option, not foreclosed.
65. SP-2 sync classification/opt-out/exclusions: **DECIDED (2026-12-16).**
    Follow the doc recommendation - record the syncable field-by-field
    classification and conflict rules before Phase 11 OAuth work; keep
    work-session/activity history behind an explicit preview with a
    per-category opt-out; never sync paths, raw audio, FLPs, tokens, or logs.
66. SP-3 conflict retention/tombstone/device retirement: **DECIDED
    (2026-12-16).** Follow the doc recommendation - measure synthetic
    10k/100k operation replay first; preserve unresolved conflict copies;
    choose a conservative explicit device-retirement window; never auto-delete
    under uncertainty.
67. SP-4 iPhone PWA product scope: **DECIDED (2026-12-16).** The iPhone PWA
    supports the **FULL Board** - full Board, notes, tasks, journal, and
    release editing offline with foreground sync (not a browse/preview-only
    companion). Refined by SP-5 below: applies to the Drive-synced subset only.
68. SP-5 PWA content scope/artwork/audio previews: **DECIDED (2026-12-16), in
    Gui's words:** keep everything desktop-local for now; the iPhone PWA is
    only a reference to the information in the app that is stored in the
    user's Drive - whatever is not saved to Drive does not appear in the PWA.
    Artwork and audio previews stay **desktop-local in v1** (per the doc
    recommendation); PWA content scope is exactly the **Drive-synced subset**.
    **Refinement of SP-4:** full-Board editing applies to the Drive-synced
    subset only; desktop-local-only data never appears there. Block 8 (Sync
    and PWA) is now complete.
69. DS-1 Archivo/IBM Plex Mono font licensing and bundling: **DEFERRED to
    Astra design batch (item 5).** The owner passed this decision to Astra's
    list together with the other items. Font license confirmation itself
    remains a follow-up; Astra advises on the font choice/bundling approach.
    Next: DS-2.
70. DS-2 navigation mapping: **DECIDED/COMPLETED (2026-12-16).** Six tabs -
    Library, Home, Plugin, Board, Preferences, Releases/Albums - each its own
    tab; Project Detail opens by click from Library and Board (no Project
    tab). This replaces the doc's proposed mapping (four tabs: library,
    project, board, plugins; Home via brand link; Preferences via setup key).
    Open responsive follow-up: six tabs vs the settled 48rem rule (four full
    rectangular tabs at 48rem+, bottom nav below) - layout rule needs Astra's
    take. Next: DS-3a.
71. DS-3a chassis details: **DEFERRED to Astra batch (item 6).** Chassis
    keys, corner screws, grille - Astra decides the best way to do this
    design. Next: DS-3b.
72. DS-3b 48rem boundary rule: **DEFERRED to Astra batch (item 7).** Another
    Astra decision; six-tab tension: guide says four full rectangular tabs at
    48rem+, but DS-2 decided six tabs, so layout rule needs Astra's take.
    Next: DS-4.
73. DS-4 tooltip/context-menu/toast interactions: **DEFERRED to Astra batch
    (item 8).** Another Astra decision. Next: DS-5.
74. DS-5 keyboard guide as single source of truth: **DEFERRED to Astra batch
    (item 9).** Moved to Astra's list too.
75. DS-6a minimum desktop window size: **DEFERRED to Astra batch (item 10).**
    Also an Astra decision.
76. DS-6b single-window vs multi-window: **DECIDED (2026-12-16).** Single
    window - follow the recommendation; keep Fruitboard single-window for v1;
    multi-window is a separate reviewed expansion only if a real need appears.
77. DS-7a future icon drawings: **DEFERRED to Astra batch (item 11).**
    Everything will need new icons, and Astra will make them - all Phase 7/8
    surfaces. Next: DS-7b.
78. DS-7b icon approval mechanism: **DECIDED (2026-12-16).** Owner approves
    each new icon drawing personally, via screenshots - after the items are
    created, Astra or Luna sends a print, or saves the print of the items in
    the repository, and Gabumon sends it to Gui so he can approve or reject
    the created icons. Same mechanism as the existing Luna-capture rule
    (prints on a repo branch, Gabumon downloads and sends to Gui in main
    chat). **Icon set landed 2026-12-16 via PR #546**
    `cbc3c33f5c7bfbb920d9c36c69e9d3dbce2b0670` (32 control drawings under
    `docs/design/icons/` plus dark prints in the visual-unification guide;
    Gui approved the 32 controls, six tabs, and wordmark; DS-8b app icon and
    revised DS-8c wordmark visual sign-off still pending; installed app,
    packaged icon, and shared tokens unchanged at #546; no phase status
    change). **Code applied 2026-12-17 via PR #558**
    `1c004cef7050f886fd99bf8420c6ca71671f65a6` (DS-9 dark-only tokens and the
    32 approved control drawings plus tab/shared glyphs in client code;
    removes `lucide-react`; shared/domain drawings outside the 32-control set
    still await Gui's personal screenshot review; installed captures pending;
    no phase status change).
    Next: DS-8a.
79. DS-8a additional domain colors: **DEFERRED to Astra batch (item 12).**
    Additional domain colors - Astra decides and will evaluate the best color
    palette for the application.
80. DS-8b installed app icon: **DEFERRED to Astra batch (item 13).**
    Whether the installed app icon stays the Split Fruit icon or is
    redesigned is not decided here
    (`owner-open-questions-20261215.md:1581`: "DEFERRED to the Astra batch.
    Not decided here."). The icon question goes to the Astra batch as
    item 13; no redesign mandate or override of the doc recommendation to
    keep the Split Fruit icon is recorded as decided. **Later direction
    pending sign-off:** #546 (`cbc3c33f`) recorded the proposed peeled-fruit
    DS-8b app icon, and #558 (`1c004cef`) applied it to client/desktop assets
    and the packaged `icon.ico` pending Gui's personal visual sign-off; see
    Section 8 C8. Installed ICO/Explorer/taskbar/window checks remain pending.
81. DS-8c in-app wordmark/logo lockup: **DEFERRED to Astra batch (item 14).**
    Leave it for an Astra decision too. Astra batch is now 15 items: (1)
    BW-5 touch, (2) LP-4 feed, (3) BW-4 pagination, (4) RL-1 Releases tab,
    (5) DS-1 fonts, (6) DS-3a chassis details, (7) DS-3b 48rem boundary,
    (8) DS-4 tooltip/context-menu/toast, (9) DS-5 keyboard guide, (10) DS-6a
    minimum window size, (11) DS-7a future icon drawings, (12) DS-8a color
    palette, (13) DS-8b app icon redesign, (14) DS-8c wordmark/logo lockup,
    (15) DS-13 `docs/design` filenames. **Later direction pending sign-off:**
    #546 recorded the revised DS-8c lockup (`fruit` ink, blue `board`
    `#62a9ed`, green `fb-01` `#35d07f`) and #558 applied it to the rail
    wordmark, keeping the brand colors on active Home via a separate Home
    indicator; Gui visual sign-off remains pending; see Section 8 C8.
82. DS-9 dark mode: **DECIDED (2026-12-16).** One theme only for the
    foreseeable future - **dark-only, no light mode scheduled**
    (`owner-decisions-20261216.md:305-306`). This differs from the
    recommendation, which kept dark mode deferred as a separate future
    theme. **Code applied 2026-12-17 via PR #558**
    `1c004cef7050f886fd99bf8420c6ca71671f65a6`:
    `packages/ui/src/tokens.css:4` declares `color-scheme: dark` with dark
    role tokens and the light theme values/fallback removed,
    `apps/client/index.html:6` sets the dark color scheme, and tests reject
    light `color-scheme`; the earlier light-token follow-up in Section 8 C6
    is resolved/historical. Next: DS-10.
83. DS-10 accessibility release bar: **DECIDED (2026-12-16).** Follow the
    recommendation - treat the 19 accessibility findings and rendered checks
    (axe, keyboard, screen-reader/NVDA, forced-colors, reduced-motion,
    installed Luna evidence) as a required program that lands with each
    touched component and closes before new UI-heavy phases and before public
    release; record installed Windows WebView2/NVDA and rendered contrast
    evidence separately from component tests. Note: PR #539 (docs-only Phase 5
    notes/journal improvement plan) is merged (`35ce6c05`); that merge is not
    owner acceptance and does not start implementation. Next: DS-12a.
84. DS-12a state matrices: **DECIDED (2026-12-16).** Follow the
    recommendation - adopt the state matrices already specified by the Board,
    Library, Detail, and visual documents as complete for current surfaces;
    revisit only when new surfaces or artwork ship.
85. DS-12b invalid/empty vs missing/deleted project IDs: **DECIDED
    (2026-12-16).** Follow the recommendation - distinguish invalid/empty
    project IDs from missing/unknown/deleted IDs with clear return actions,
    preserving the guide's other Detail states.
86. DS-13 `docs/design` filenames: **DEFERRED to Astra batch (item 15).**
    Nobody is going to decide this one; Astra can put it on his list. Astra
    batch is now 15 items: (1) BW-5 touch, (2) LP-4 feed, (3) BW-4 pagination,
    (4) RL-1 Releases tab, (5) DS-1 fonts, (6) DS-3a chassis details, (7) DS-3b
    48rem boundary, (8) DS-4 tooltip/context-menu/toast, (9) DS-5 keyboard
    guide, (10) DS-6a minimum window size, (11) DS-7a future icon drawings,
    (12) DS-8a color palette, (13) DS-8b app icon redesign, (14) DS-8c
    wordmark/logo lockup, (15) DS-13 `docs/design` filenames.
87. PD-1 telemetry/crash reporting/diagnostic export: **DECIDED (2026-12-16).**
    Follow the recommendation - keep **telemetry and crash reporting absent**;
    if support diagnostics are requested later, limit to explicit local,
    previewed export of already-redacted logs with no automatic upload.
    **Walkthrough status:** all 79 questions are decided/deferred; RM-1
    approved 2026-12-16 (item 90; PP-2 and PP-3 later decided same day
    11:44-11:47 BRT). No walkthrough loose ends remain.
88. LP-7a project artwork storage: **DECIDED (2026-12-16).** Project artwork
    is **COPIED INTO the app (owned copy)**, not a local-file reference;
    matches the document recommendation.
89. AU-1 exports outside scan roots: **DECIDED (2026-12-16).** Follow the
    recommendation - keep v1 to selected local NTFS roots with explicit
    media-read grants; external export folders are a separate reviewed
    expansion.
90. RM-1 phase gate-status note: **APPROVED by the owner on 2026-12-16
    (11:32 BRT).** Both parts accepted: (1) the per-phase status table, the
    closed status vocabulary (`not started`, `in progress`, `working-ahead`,
    `blocked`, `accepted`, `complete`), and the maintenance rule are accepted;
    (2) recurring re-verification is accepted into the general watch and now
    ACTIVE: the watch-job body wording update was applied on 2026-12-16
    (~20:43 BRT, Gui-approved via cron.update), and live re-verification
    reads the Last verified stamp live from this note.

**Post-audit owner developments recorded in merged PR #571 report
(2026-12-17; not yet copied into `owner-decisions-20261216.md`):**

- **Filter-model classification (Gui main chat, 2026-12-17 17:12 BRT):**
  completing the partial filter model is **BLOCKING work**, not deferred to
  Phase 9. A Terra thread (`mcp:a7458011`) then implemented the expanded
  Board/Library filter model in PR #573, which merged 2026-12-17 22:54 BRT
  (`db9aece1`; final head `5d0776fe`) without owner acceptance: Board/Library
  rating, priority, disposition, query expressions, all/any tags, full-store
  filtering/counts, Board filter session preservation and Library
  creation-date ranges/sorts are on main; album/release and genre storage/data
  remain absent so those contract dimensions/controls stay disabled and
  cannot match, and manual visual/a11y review is pending. Only the
  classification question is closed; implementation is merged without owner
  acceptance, so the owner-classified work is not recorded accepted/closed.
- **DS-10 installed-app evidence collection (Gui main chat, 2026-12-17 17:17
  BRT):** Gui ordered Luna (`mcp:8630f2a8`, running since 17:17 BRT) to build,
  install and run the app, run axe/contrast on the real screen,
  keyboard/focus, forced-colors, reduced-motion and NVDA if installed. The
  owner path is **collect the evidence**, not accept-or-defer; partial
  installed-app evidence landed on main via #576, with gaps remaining.

**Implementation status (not done in this note):** PR #590 is merged
(`758d6b2f605a230d9005d76a570727868f9fd6ed`, 2026-12-18 11:13 BRT; final head
`f2a458fd`), Phase 6 DS-10 accessibility implementation for A11Y-19 and the
pagination-notice portion of A11Y-03 with application code/tests only (three
Library client files; no docs/migration/storage/privacy/security/visual
change): consumes `pendingPageFocus` on any terminal
(`pageState.kind !== "loading"`) commit and attaches `listHeadingReference` to
empty, no-match and error headings as well as populated results while
respecting later user interaction; includes the page number in empty-page
announcements; keeps `paginationNotice` polite `role="status"`
`aria-atomic="true"` mounted before snapshot restarts; marks
`pageAnnouncement`, `scanNotice` and `scanAlert` with `aria-atomic="true"` and
separate classes; tests cover keyboard paging, empty and failed pages, later
refresh without focus theft, and persistent snapshot notice; checks 15/15
green; closes no issue. Rendered keyboard, forced-colors and NVDA/installed-app
evidence remains necessary and wider A11Y-03 surfaces remain; #561 audit/guide
still show A11Y-19 OPEN and A11Y-03 OPEN (C25); none of the seven gate
blockers is recorded closed; no DS-10 closure, owner acceptance or Phase 6
acceptance; Phase 6 remains `working-ahead`, no phase label changed. PR #588 is
merged (`1839a9295727c9ad045df1ba0110e2b0a4ae1b6e`, 2026-12-18 10:24 BRT;
final head `31f857bf`), Phase 3 PP-4 Plugin Explorer Slice 7 docs-only closure
(`ARCHITECTURE.md` and `docs/review/plugin-explorer-mvp/README.md`; no product
code, migration, ADR status or ROADMAP gate change): documents the
`fruitboard-plugin-inventory` crate, default-disabled `plugin-inventory` Tauri
commands, migration 027 complete-refresh atomicity, path-free renderer
projections and separation from saved plugin references, and records synthetic
installed-device qualification from unchanged Slice 6 baseline `8634b140`
(fresh `com.fruitboard.pp4review.slice7` profile at schema 28, synthetic
VST3/VST2/CLAP placeholders, storage-helper complete refresh without invoking
`Refresh inventory` on real folders/registry/`CLAP_PATH`); checks 15/15 green;
closes no issue. Open limits in the closure record: missing
`synthetic-ui-accessibility-tree.txt` capture leaves installed path-freeness
PARTIAL, 200% scale has right-edge clipping PARTIAL, installed axe reports zero
violations with 1 incomplete `color-contrast` result covering eight nodes
PARTIAL, pre-feature binary downgrade NOT RUN, performance qualification item
9 NOT RUN, alias merging/saved-reference identity undecided, and no ROADMAP
phase gate is marked complete; no owner acceptance; Phase 3 remains `accepted`
with backlog (PP-4 slices 1-7 merged with Slice 7 open limits), Phase 4 remains
`not started`, no phase label changed. PR #587 is merged
(`a35cfb4f378c59c16d8219c4c3e0697f08611ba6`, 2026-12-18 09:56 BRT; final head
`0a026056`), Phase 6 DS-10 accessibility implementation for Library scan
feedback and disabled scan-control reasons with application code/tests only
(three Library client files; no docs/migration/storage/privacy/security
change): keeps separate atomic polite (`scanNotice`) and urgent (`scanAlert`)
scan transition regions mounted without announcing counter updates (clearing
on root change and announcing stopped runtime or scan-status errors once), and
associates disabled scan/retry/cancel controls in the selected-root scan bar
and scan status card with visible `disabledReason` explanations via
`aria-describedby` (`useId`); tests cover transitions, repeated actions, root
switching, counters, stopped workers, status errors and disabled reasons;
checks 15/15 green; closes no issue (related to #399, still open). Rendered
axe, keyboard/focus traces, installed WebView2/NVDA speech, forced-colors and
reduced-motion evidence remain outstanding and other A11Y-03/A11Y-08 surfaces
remain; #561 audit/guide still show A11Y-03 OPEN, A11Y-05 OPEN and A11Y-08
PARTIAL (C24); none of the seven gate blockers is recorded closed; no DS-10
closure, owner acceptance or Phase 6 acceptance; Phase 6 remains
`working-ahead`, no phase label changed. PR #586 is merged
(`4be19fe8e852589a3bb19313eddc2f0cb912d654`, 2026-12-18 08:29 BRT; final head
`6160c63c`), Phase 6 DS-10 tests-only regression coverage for A11Y-13/A11Y-14/
A11Y-16 with no production/CSS/docs/migration/security/privacy change: adds
alias-aware color-token resolution and contrast assertions for stage colors on
dark planes plus primary/secondary key fills, search and focus colors bound to
current desktop CSS declarations; adds reduced-motion CSS assertions and
Library scan queued/running/cancel tests with simulated matchMedia preference
changes; checks 15/15 green; closes no issue (related to #399, still open).
Token calculations and jsdom are not rendered contrast or motion evidence and
no finding is claimed closed; focus-ring geometry, routed states, installed
reduced-motion, rendered contrast, axe with contrast/incomplete classification,
forced colors, keyboard traces and NVDA remain outstanding; #561 audit/guide
still show A11Y-13 PARTIAL, A11Y-14 OPEN and A11Y-16 OPEN (C23); none of the
seven gate blockers is recorded closed; no DS-10 closure, owner acceptance or
Phase 6 acceptance; Phase 6 remains `working-ahead`, no phase label changed.
PR #584 is merged
(`0b42c5d51ec4b8b84cdfcb3aedddf78b820a3db2`, 2026-12-18 07:45 BRT; final head
`fc97a201`), Phase 6 DS-10 accessibility implementation for the partial
A11Y-15 Export picker slice with application code/tests only (two export client
files; no docs/migration/security/privacy change): omits `aria-controls` on
manual export picker trigger while picker absent; gives picker, candidate
select and manual section heading stable instance-specific IDs via `useId`;
tests cover closed/open/reopened states, two simultaneous instances, keyboard
focus, lazy candidate reads and preserved selection/association behavior;
checks 15/15 green; closes no issue (related to #399, still open). No docs
changed, so #561 re-audit/guide still show A11Y-15 OPEN (C22); other A11Y-15
surfaces remain and unrelated whole-panel IDs may still collide when multiple
entire panels mount; rendered/installed accessibility evidence remains
outstanding; none of the seven gate blockers is recorded closed; no DS-10
closure, owner acceptance or Phase 6 acceptance; Phase 6 remains
`working-ahead`, no phase label changed. PR #581 is merged
(`dcecda22fdebda461a4f10aaeba875425107c9a8`, 2026-12-18 05:19 BRT; final head
`170e1431`), Phase 6 DS-10 accessibility implementation for preference and
scan-root actions (DS-10 slice 2 per PR body; A11Y-01/A11Y-03/A11Y-18) with
application code/tests only (four app client files; no docs/migration/privacy/
security change): separate atomic polite status and urgent alert regions stay
mounted for preference and scan-root actions including working/success
messages and across load failure/retry/success; focus is restored after
preference saves and root enabled/audio toggles unless later interaction
cancels the request; both add-folder action names stay stable (local add
folder and experimental virtual drive) while the working action is announced
in persistent status; tests cover focus restoration, delayed/failed toggles,
preserved later focus, stable names and load transitions; checks 15/15 green;
closes no issue (related to #399, still open). No docs changed, so #561
re-audit/guide still show A11Y-01 PARTIAL, A11Y-03 OPEN and A11Y-18 OPEN
(C21); rendered/installed verification remains pending and NVDA is deferred by
the owner per PR body; A11Y-01/A11Y-03 remain gate blockers and other areas
remain; A11Y-18 is not a gate blocker; none of the seven gate blockers is
recorded closed; no DS-10 closure, owner acceptance or Phase 6 acceptance;
Phase 6 remains `working-ahead`, no phase label changed. PR #582 is merged
(`b9c38076a8348832669ad29b3dc69b4bc25ad7fd`, 2026-12-18 04:53 BRT; final head
`06fd787a`), Phase 6 DS-10 accessibility implementation for the Plugin
Explorer portion of A11Y-03/A11Y-15 (DS-10 slice 7) with application code/
tests only (two Library client files; no docs/migration/privacy/security
change): hidden Explorer body and plugin-match containers remain mounted with
contents only when open; disclosure and nested detail IDs are scoped per React
instance/group via `useId`; the legacy `plugin-explorer-title` navigation focus
hook is preserved and transferred when its owner unmounts while labels remain
unique; one persistent polite status region announces loading, updated,
limited, unavailable and read-failure outcomes without a duplicate error live
region; tests cover simultaneous instances and aliases, stable unique targets,
collapse/reopen without eager detail reads, refresh transitions and focus-hook
transfer, preserving #577 installed inventory; checks 15/15 green; closes no
issue (related to #399, still open). No docs changed, so #561 re-audit/guide
still show A11Y-03/A11Y-15 OPEN (C20); rendered/installed verification remains
pending and NVDA is deferred by the owner per PR body; other A11Y-03/A11Y-15
surfaces remain; none of the seven gate blockers is recorded closed; no DS-10
closure, owner acceptance or Phase 6 acceptance; Phase 6 remains
`working-ahead`, no phase label changed. PR #580 is merged
(`c738a0199405393aebefafd111aea9f4c5011ffa`, 2026-12-18 04:25 BRT; final head
`2d8bc34d`), Phase 6 DS-10 accessibility implementation for Board feedback/
focus with application code/tests only (five Board client files; no docs/
migration/storage/security/privacy change): stage-deletion warning id/status/
`aria-describedby` focus handling and only-stage reason association; progress
focus restore; persistent polite Board filter-results status separate from
write feedback announcing settled results including repeated identical counts,
no matches, listed scope and clearing without moving focus; mounted polite
status/urgent alert regions for Board settings/note/journal/checklist feedback
with one current checklist action error; checks 15/15 green; closes no issue
(related to #399, still open). No docs changed, so #561 re-audit/guide still
show the earlier A11Y-01 PARTIAL/03 OPEN/08 PARTIAL/09 OPEN/17 OPEN snapshot
(C19); rendered/installed verification remains pending and NVDA is deferred by
the owner per PR body; none of the seven gate blockers is recorded closed
(Board portions improved/fixed; other A11Y-01/03/08 areas remain); no DS-10
closure, owner acceptance or Phase 6 acceptance; Phase 6 remains
`working-ahead`, no phase label changed. PR #579 is merged
(`de96d48ebcd4d871fe9754aac763a39462ba063c`, 2026-12-18 03:52 BRT; final head
`3bddae63`), Phase 6 DS-10 accessibility implementation with application code
and tests only (16 client files; no docs/migration/storage/privacy/FLP fixture
change): removes repeated named detail-section landmarks while retaining
visible headings and adding contextual note-record headings (A11Y-10); adds
dedicated SavedNoteSequence `labelInName` regression for first, short final
and collapse note batches (A11Y-07); and improves Detail header portions of
A11Y-01/A11Y-03 with focusable `aria-disabled` pending actions, duplicate
activation suppression, persistent polite status/alert regions, project-page-
scoped stage pending/error across location changes, late open-result discard
and terminal-advance focus handling; checks 15/15 green; closes no issue
(related to #399, still open). No docs changed, so #561 re-audit/guide still
show A11Y-10 OPEN, the A11Y-07 dedicated fixture pending and the earlier
A11Y-01/A11Y-03 Detail snapshot (C18); rendered/installed verification remains
outstanding and NVDA is deferred by the owner per PR body; A11Y-01 remains
PARTIAL and A11Y-03 OPEN among the seven gate blockers, all seven remain not
closed; no DS-10 closure, owner acceptance or Phase 6 acceptance; Phase 6
remains `working-ahead`, no phase label changed. PR #577 is merged
(`8634b1409bc5deea871b158a5e6dd85eac1e89de`, 2026-12-18 01:16 BRT; final head
`03b4e39d`), Phase 3 PP-4 Slice 6 device-local inventory view implementation
with client application code/tests/styles only (no migration/docs; docs/ADR
deferred to slice 7): adds an explicitly refreshed device-local plugin
inventory alongside saved plugin references in the existing Plugins view with
strict inventory command decoding, native adapter methods/deterministic fake,
source disclosure, refresh/cancel, fixed filters, bounded artifact/class
paging, native-picker folder management, inline clear confirmation, inert
untrusted display text and component/accessibility tests; inventory stays
independent of saved references (no matching/aliasing); checks 15/15 green;
closes no issue (related to #399, still open); merged PR body retains
draft/pending-check wording; installed-device rendered evidence at desktop/
narrow/200% text, visual/keyboard/contrast/forced-colors/reduced-motion/
performance qualification and docs/ADR updates remain pending and owned by
slice 7; no DS-10 closure, owner acceptance or phase label change; Phase 3
remains `accepted` with backlog, PP-4 slices 1-6 merged and slice 7 pending
at that baseline (Slice 7 docs closure later merged via #588),
Phase 4 remains `not started`. PR #578 is merged
(`7d3e06238e76a32a810cc46719e3cb1f0d4f64a4`, 2026-12-18 00:33 BRT; final head
`f6a00032`), Phase 6 A11Y-11 startup/fatal error heading focus fix with
application code/tests only and no docs/migration/styles change: adds heading
refs and entry focus for `SafeApplicationError` and the `StartupRouter` error
view (including repeated startup failure) without focus theft on unrelated
rerenders; component tests cover heading focus, safe alert text, startup
retry/Home Tab order, fatal action, re-entry refocus and no diagnostic leak;
checks 15/15 green; closes no issue (part of #399, still open). #561
re-audit/guide docs still list A11Y-11 OPEN (C17); rendered keyboard/axe and
installed startup/fatal error evidence remain pending and NVDA proof is
deferred by the owner per the PR body; all seven DS-10 gate blockers remain
not closed; no DS-10 closure, owner acceptance or Phase 6 acceptance; Phase 6
remains `working-ahead`, no phase label changed. PR #576 is merged
(`f9bac01826c3db71d03ba9018dffd43ef040fc04`, 2026-12-17 23:59 BRT; head
`30f892c2`), docs-only DS-10 installed-app/GUI evidence report adding
`docs/review/ds10-installed-evidence-20261217.md` with rendered axe,
keyboard/focus, forced-colors, reduced-motion and 16 screenshots for
Library/Board/Project Detail at 1280x800 and 400x844 from build `2076cef3`
(before #573; raw evidence on separate linked branch): axe zero violations in
sampled states but incomplete contrast nodes, NVDA not installed, manual
contrast/other states/widths/text scaling outstanding; fixes no findings,
changes no #561 classifications and closes no DS-10 gate; no phase label
changed. PR #573 is merged
(`db9aece1cf3f4b721f69e6ab49517a8bb5ff05b7`, 2026-12-17 22:54 BRT; final head
`5d0776fe`), Phase 5 checkpoint gap #4 implementation with application code,
tests and one 3-line checkpoint-doc annotation (no migration): native
full-store Board and Library filtering before lane/page limits adds rating,
priority, disposition, query expressions, selectable all/any tag matching,
Board `matchedProjects` and filtered per-stage counts before the 100-card lane
cap, Board filter preservation across in-app navigation via
`BoardSessionState.filters` (in-memory session state, resets on app
close/restart), Library filters before paging plus saved FL Studio local
project creation-date ranges and `createdNewest`/`createdOldest` sorts;
Library stage filtering takes a stage ID while queries support `stage:name`;
album/release and genre dimensions are accepted by the contract but controls
stay disabled and selected values cannot match until storage/data exists (no
parallel model invented); Dots comment 7820148721 findings were fixed in
`cf134863` and final head sets registered `fb_lower` `stage:` matching with
shared Unicode-aware matching, copy/label fixes, a Library UI filter test and
0 added non-ASCII lines; checks 15/15 green; closes no issue. No screenshots or
installed WebView2/NVDA/rendered checks; manual visual/accessibility review
pending. The checkpoint annotation records Gui's 2026-12-17 17:12 BRT decision
that remaining filter-model work blocks the checkpoint and is not deferred to
Phase 9. Merge alone is not owner acceptance: gap #4 implementation merged
without owner acceptance; Phase 5 remains `working-ahead` with acceptance held
under RM-10 while FTS inside notes (slice 4) remains the only pending pulled-in
notes item; Phase 8 Releases remains `blocked` (album/genre storage/data absent
and other blockers open); no phase label changed. PR #575 is merged
(`2076cef3e72d6f510fc553b6856ce2e11e3c6680`, 2026-12-17 21:55 BRT; final head
`79fab437`), Phase 3 PP-4 Slice 5 implementation with code, tests,
CI/workflow and permissions (no migration/docs/UI): six typed Tauri commands
(`get_plugin_inventory`, `refresh_plugin_inventory`,
`cancel_plugin_inventory_refresh`, `clear_plugin_inventory`,
`add_plugin_search_folder`, `remove_plugin_search_folder`) default-registered
to return fixed `unavailable`/`plugin_inventory_disabled` envelopes without
linking the adapter unless the explicit default-off `plugin-inventory` Cargo
feature is enabled; strict request decoders; one bounded refresh worker with
cooperative cancellation, 60-second deadline, stale-generation fencing/state-
lock publication, SQLite released during I/O, native-only paths and Rust
folder picker on a blocking thread; opaque path-free projections; six scoped
permissions/exact capability entries with no broad renderer capabilities,
SafeDiagnostic redaction and fixed diagnostics; feature-enabled tests/Clippy
inside the existing windows-foundation job; #570 review M1-M3 addressed
(class-page 512 KiB item budget, user-folder canonicalization, deduplicated-
root nested/identity contract) with L4-L7/N8/N9 remaining follow-ups; no new
migration (latest stays 028), no Slice 6 UI at that baseline (Slice 6 later
merged in #577), no sync/alias/saved-reference linkage; PR checks 15/15 green;
closes no issue. Status-neutral: Phase 3 remains `accepted` with backlog,
PP-4 slices 1-5 merged and slices 6-7 were pending at that baseline (Slice 6
later merged in #577 leaving slice 7: synthetic installed-device qualification
and MVP closure), Phase 4 remains `not started`, no owner acceptance and no
phase label changed. PR #574 is merged
(`fa9966443ed521110585ec862601a62235c5f11e`, 2026-12-17 20:49 BRT; final head
`e656647f`), Phase 5 notes slice 3 rich formatting implementation with code,
storage migration 028, desktop bound updates, client UI, tests, CI and docs:
`project_note`/`project_note_revision` rebuilt for document_version 1/2 and
v2 title 200/body 40,000/plain_text 40,202 bounds; populated v1 notes escaped
literally to v2 preserving visible text/plain_text/updated_at and gaining one
v2 upgrade revision while v1 snapshots stay untouched; cleared/never-saved
notes get no upgrade revision; restoring v1 snapshots converts literally and
unchanged restores no-op; native document-v2 subset/plain_text derivation and
client mirror; safe React-only preview (no anchors/images/scripts/raw HTML);
Board formatting toolbar, Ctrl/Cmd+B/I shortcuts, focus/selection restore,
persistent polite status and preview toggle; no new desktop command/permission;
migration 028 follows 027 at ledger position 28 after rebase; no FTS/search,
sync or Phase 4 rekey; closes no issue. Installed WebView2/NVDA rendered
capture was not run locally; automated component/keyboard/focus/live-region
and axe tests were added; history comparison, extra formatting, FTS/search,
sync and Phase 4 rekey remain deferred. README retains stale pre-merge
"awaiting owner review and merge" wording (C15). Status-neutral: rich
formatting is the third of four pulled-in RM-10 notes items, only FTS inside
notes (slice 4) remains pending, Phase 5 remains `working-ahead` with
acceptance held under RM-10 and no owner acceptance; no phase label changed.
PR #572 is merged
(`d5e0c9c99f5957b0d009556acbc5eba83fd818f2`, 2026-12-17 20:18 BRT; final head
`8406007d`), Phase 6 borderless dark UI and revised action-key implementation
with application code/tests only: adds panel/card/tab/action/scrollbar tokens,
zeroes decorative border-width tokens while keeping independent focus, imports
`visual-treatment.css` and `navigation-treatment.css` in the desktop entry,
applies borderless cut-corner controls/planes/fields/navigation and action-key
faces with explicit priority (empty-Board manage folders primary/open library
supporting; Library/startup actions prioritized; scan/retry supporting), keeps
empty progress cells and restores journal focus outline; Dots comment
7819148660 findings fixed in final code with selector/action tests; checks
15/15 green; closes no issue; no docs/migration/parser/notes/storage change.
Screenshots and installed Windows WebView2 desktop/narrow populated states,
long Library names, keyboard focus, forced colors, text scaling and contrast
verification remain pending, and the remaining surface/control inventory
needs review against #569; no visual or DS-10 sign-off. `navigation-treatment.css`
wraps the disabled Project reason in source pending rendered confirmation
(C12; `.app-shell` scroll history remains unresolved in `shellSession.ts`);
borderless filled keys supersede the #562 hairline edges in source while C10
A11Y-13 token guard/rendered measurements remain pending. Status-neutral:
Phase 6 remains `working-ahead` with no checkpoint or acceptance and no phase
label changed. PR #571 is merged
(`dcb7364b668d6b39ef65f1ffc157fffd01bd3067`, 2026-12-17 19:42 BRT; final head
`b57f523d`), docs-only: adds `docs/review/phase-8-gate-readiness-20261217.md`,
a read-only audit at boundary `456306a6` of six Phase 5 checkpoint items and
Releases preparation (Phase 9, formerly Phase 8) gate-readiness blockers,
explicitly not the current Phase 8 Audio Exports gate; at that boundary Phase
5 acceptance is open, the main RM-1 note copy is partially met (stale
`5980d88c` stamp/pre-#567 Phase 5 text at `bc2b3869`), one-click Board editing
is open behind `<details>`, the seven accessibility blockers remain
open/partial, filter-model implementation remained open at that boundary with
the 17:12 BRT blocking decision and PR #573 still unmerged (PR #573 later
merged the implementation without owner acceptance; album/release and genre
storage/data and manual visual/a11y review remain pending), and installed-app DS-10
evidence remained open at that boundary; Luna collection (`mcp:8630f2a8`, 17:17 BRT) later produced partial evidence via #576; the report
also records the stale "no session persistence" wording at the `bc2b3869` note
copy (PR #517 already added session-scoped in-memory Board filter persistence;
resets on app close/restart). Dots scope findings 7818397094/7818618294 were
resolved by report title/summary and PR title/body corrections; checks 15/15
green; closes no issue; no code/tests/migrations were changed and no phase
label changed: Phase 5 remains `working-ahead`, Phase 8 Releases (current
Phase 9) remains `blocked`, and current Phase 8 Audio Exports remains
`working-ahead`. PR #570 is merged
(`b839827d8828b307eda3052b9573d420f1ee1dbc`, 2026-12-17 18:57 BRT; final head
`65a417a8`), Phase 3 PP-4 Slice 4 implementation with code, storage migration
027, tests, CI and `DATA_MODEL.md` docs: additive strict device-local
`plugin_inventory_state`/`root`/`refresh`/`artifact`/`class` tables and
explicit query indexes; complete-only generation-fenced transactional commits;
non-authoritative outcomes returning `NotCommitted` without writing and
separately fenced outcome history; user-folder add/remove and clear/reset
semantics (add advances generation in the same transaction); bounded
path-free query pages with 100-item cap, limit+1 continuation, filters before
paging, serialized page ceiling, generation/shape-bound cursors and indexed
class-UID lookup; saved-reference `read_plugin_explorer` query-plan audit; no
desktop command, UI, scanner wiring, parser, registry access, binary
open/load, sync projection or saved-reference linkage; closes no issue. Dots
comment 7813034704 addressed: migration 027 now follows landed 025/026 in the
ledger and add-folder generation advance has a regression test preserving
published inventory; PR checks 15/15 green. Status-neutral: Phase 3 remains
`accepted` with backlog; PP-4 slices 1-4 were merged at that baseline, and
Slice 5 later merged in #575 and Slice 6 in #577 leaving slice 7 (synthetic
installed-device qualification and MVP closure); Phase 4 remains `not started`,
and merge alone is not owner acceptance. PR #566 is merged
(`6b2ec12ae92bdea85fdbde8e159133d4e97474c1`, 2026-12-17 18:04 BRT; final
pre-merge head `5ceee7f8`), Phase 5 notes slice 2 implementation with code,
storage migration 026, desktop commands, client UI, tests, CI and docs:
append-only `project_note_revision` snapshots (populated notes backfilled as
revision 1, no automatic pruning, cascade on file deletion), `base_revision`
stale-save checks, never-saved versus cleared states, cursor-paged history
(the 500-row ceiling bounds one read only; revision 1 is restorable beyond
the 500 most recent), dated history/preview/restore-as-new-revision in Board
and Project Detail, and stale-draft protection; Dots draft-preservation
comment 7810004649 fixed in `55edbef5` and the 025-before-026
migration-order/upgrade validation confirmed by Dots for `6fa72c8`; PR checks
15/15 green; closes no issue; no installed WebView2/NVDA capture.
Status-neutral: Phase 5 remains `working-ahead` and acceptance stays held
under RM-10; at that baseline rich formatting and FTS inside notes remained
pending (two of four pulled-in items landed), and rich formatting has since
landed via PR #574 (above), leaving FTS inside notes pending; a merge alone is
not owner acceptance; the merged project-note review README retains stale
pre-merge wording (C15).
PR #569 is merged (`763e5a38580780b47d61a0a5b9dfebfafa44e2a8`, 2026-12-17
16:53 BRT), docs-only: specifies borderless surfaces and a new action
hierarchy in the visual-unification guide and design-system reference (six
dark planes and measured gaps, ivory primary/slate supporting keys with a
single cut corner, retained independent 3px focus indicator, documented
contrast pairs, separate narrow Library scroll/wrapping check) after Gui
reviewed Luna's #565 prints at 13:01 BRT and directed removing the white
lines; closes #568; checks 15/15 green; Dots audit reported no new findings
preventing review. Status-neutral: Phase 6 remains `working-ahead` with no
checkpoint or acceptance; implementation began via #572 (above), while
screenshots, remaining surface/control inventory review, rendered DS-10
evidence, new Luna captures and Gui visual acceptance of the implemented
result remain pending; the merged specification retains "proposed for Gui's
review" wording, now partly overtaken by #572 (C16).
PR #567 is merged
(`456306a67b99306435a529762f89d0057b7ece3d`, 2026-12-17 16:10 BRT; final head
`6736a3dd`), Phase 5 notes slice 1
implementation with code, storage migration 025, desktop commands, client UI,
tests, CI and docs: journal deletion/history per plan NQ-10 J3, NQ-11 and
NQ-12 (nullable `deleted_at_ms` + index, delete/restore/purge and
older-revision removal, active/deleted sections bounded at 500 rows each with
exact totals, Board history controls with exact prompts/two-step inline
confirmation/focus return/persistent live region, timeline filtering, no
journal activity events, `DATA_MODEL.md` and journal review README updates);
final head addresses Dots concurrency comment 7809972100 with atomic latest
JournalList state updates, stale `getJournal` request-sequence guarding,
same-row pending-action gating and a controlled out-of-order regression test;
PR checks 15/15 green on the final head; closes no issue. Status-neutral:
Phase 5 remains `working-ahead` and acceptance stays held under RM-10 because
at that baseline journal deletion was only one of four pulled-in notes items
(rich formatting, FTS inside notes and note revision history remained pending
on main; note revision history has since landed via PR #566 and rich
formatting via PR #574) and a merge
alone is not owner acceptance;
the merged journal review README retains stale pre-merge wording (C14).
PR #542 is merged (`bc2b38692a4db6efa177928bdf5247cdea406671`, 2026-12-17 15:45
BRT; owner merge go 15:44 BRT), docs-only: adds this phase-gate-status note
(RM-1) to main; the merge is not phase acceptance and no phase status changed.
PR #561 is merged
(`5980d88c`, 2026-12-17 13:55 BRT), docs-only: adds
`docs/review/a11y-ds10-reaudit-20261217.md` and updates the DS-10 status
table/re-audit notice in `docs/review/visual-unification-guide/README.md`;
source/test classification CLOSED 02/06/07/12, PARTIAL 01/08/13, OPEN
03/04/05/09/10/11/14/15/16/17/18/19; all seven gate blockers remain not
closed; rendered axe/contrast, keyboard/focus, NVDA, forced-colors,
reduced-motion and installed Luna evidence not executed/pending; no client
code/tests or phase status change; Dots regression gaps for A11Y-07/12
recorded C13; no Phase 6 acceptance. PR #564 is merged
(`b7a0ebc3`, 2026-12-17 12:41 BRT), Phase 3 PP-4 implementation with code,
tests, CI and docs: adds Windows read-only source adapter behind Slice 2
injected ports (Known Folder, allowlisted registry hints with explicit
32/64-bit views and verified `%FLPath%`, bounded `CLAP_PATH`, handle-relative
read-only `InventoryPort`, fixed sidecar reads and reparse/recall refusal,
candidate binaries never opened for content, non-Windows unavailable adapter);
injected-port/synthetic tests/policy checks, target-gated `windows-sys`
features/Cargo.lock, rust-portable CI + DEVELOPMENT row 570, Slice 3 registry
allowlist record and ADR-010/decisions references; no migration; adapter
inactive in desktop app, storage, commands and UI; closes no issue;
status-neutral (Phase 3 accepted with backlog stands; Phase 4 remains not
started; Dots deadline/cancellation comment addressed in final code).
PR #565 is merged
(`8bdfbd12`, 2026-12-17 11:24 BRT), application code and tests only:
compact-shell 100dvh flex layout with `.main-content` scrolling, non-shrinking
footer nav, 16rem content floor and vertical `.app-shell` scroll fallback;
tighter compact tab wrapping; desktop top-tab grid (2 columns below 64rem, 4
equal columns at 64rem+) with disabled Project reason single-line ellipsis;
computed-style tests in `shellStyles.test.ts`; #562 hairline tokens preserved;
no docs/color palette/migration/phase status change; status-neutral (Phase 6
remains `working-ahead`, no acceptance; the post-merge Luna capture was later
made and Gui-reviewed, leading to docs-only #569 whose implementation
began via PR #572 with screenshots/installed/rendered verification pending;
PR #572 wraps the
disabled Project reason in source pending rendered confirmation, while the
`.app-shell` scroll-history finding remains unresolved in code, C12). PR #560 is merged
(`a0358131`, 2026-12-17 09:25 BRT), docs-only: syncs `DEVELOPMENT.md` with
current main and #545 status notes across five docs (status lines 3 and
232-234 now say Phase 3 FLP Intelligence active - stale wording recorded in
C11; Foundation check scopes/table rows 566-577, pre-merge gate lines 579-581
and packaging-smoke lines 631-649 updated); marks #535/#539 merged in
README.md:64, docs/PHASE_2_EXECUTION_PLAN.md lines 45/128/318/345/463/564,
owner-decisions-20261216.md:64,94 and
owner-open-questions-20261215.md:194,324; no code, tests, workflow,
migration or phase acceptance change; status-neutral (Phase 2 remains
accepted with known gaps; Phase 3 remains accepted with backlog). PR #562 is
merged (`4a3a0e9b`, 2026-12-17 08:53 BRT), application code and tests only: thins
shared border-width tokens (outline 2px -> 1px, division 1.5px -> 0.5px,
guide 1px -> 0.5px; standard stays 1px; focus unchanged), updates client
shell/prism/Board/Library/Preferences/Detail stroke weights and responsive/
forced-colors rules, reduces prism depth/travel, removes white prism
drop-shadow filters and white card/tempo box-shadows, and updates
`shellStyles.test.ts`; no docs/color/icon/typography/phase change; status-
neutral (Phase 6 remains `working-ahead`, no acceptance; native/populated
visual verification and planned Luna capture remain pending; #572 later
replaces hairline key edges in source with borderless filled keys, but
A11Y-13 token-guard/rendered contrast (C10) remains pending/open). PR #563 is merged
(`be2b6bab`, 2026-12-17 08:24 BRT), docs-only: updates
`docs/review/phase-5-notes-improvement-plan.md` only, settling NQ-1 through
NQ-13 by delegation on 2026-12-17 (Gui delegated to Astra; plan choices F1
formatting subset, S2 local FTS5 search, R1 full-snapshot revisions,
base-revision stale-save checks, J3 two-stage journal deletion, no journal
activity events, order deletion -> revisions -> formatting -> search). It
remains plan-only (no code, migration, dependency, command, permission, UI,
other existing-doc rewrite, owner-question wording change or issue closure);
Phase 5 remains
`working-ahead` and acceptance remains on hold under RM-10 pending
implementation; no phase status change. PR #559 is merged
(`c2e6307c`, 2026-12-17 07:19 BRT), Phase 3 PP-4 implementation with code,
prerequisite docs and tests: adds ADR-010, the plugin-explorer MVP decisions
record, ADR index row, and the pure platform-independent
`fruitboard-plugin-inventory` policy crate (fixed vocabulary, budgets,
injected ports, bounded metadata-only traversal, in-house JSON5
`moduleinfo.json` parser, normalization, tests; zero package dependencies);
no OS adapter, storage schema, native command, sync projection, telemetry or
UI activated; binaries are never opened/loaded/validated/executed; closes no
issue; status-neutral (Phase 3 accepted with backlog stands; Phase 4 remains
`not started` because plugin inventory is not the project-identity spine; no
phase status change). PR #557 is merged
(`f4921ddf`, 2026-12-17 06:51 BRT), docs-only: adds the PP-3 slice-6
era-profile promotion design and fixture preregistration; records the
`era-profile-promotion-v1` contract, C1-C14 checklist, all era profiles
unpromoted, D3 FL20/FL21 GUI-expectation equivalence OPEN, D5 pending
fixture gates, D4 collection check zero pending representatives with
matching-build acquisition/install NOT authorized, and the Dots audit
provenance correction; no parser implementation, fixture approval, era
promotion, experimental-flag change, sample-resolution grant or Phase 3
acceptance; no phase status change. PR #558 is merged
(`1c004cef`, 2026-12-17 01:18 BRT), application code and tests only: it
applies the DS-9 dark-only theme and the 32 owner-approved custom icon set in
app code, updates client/desktop identity assets and the packaged ICO pending
Gui visual sign-off, and leaves installed captures pending; no phase status
change. PR #555 is merged (`19398bdb`, 2026-12-16 22:50 BRT), docs-only: it
adds the Plugin Explorer MVP implementation plan for owner review (seven
slices, ten Astra-delegated v1 decisions in Section 6; no implementation or
fixture approval; alias merging and saved-reference linkage remain
undecided); no phase status change. PR #538 is merged
(`54df8bda`, 2026-12-16 13:53 BRT), docs-only: it adds the canonical
`LICENSE` file (verbatim from the PolyForm Project's official source), updates
`LICENSE_INTENT.md`, and aligns `ROADMAP.md` Phase 3 license wording; no code
changed and P0-C legal review remains pending. PR #553 (`1860d2b0`,
2026-12-16 19:56 BRT) updates stale parser license wording in
`FLP_PARSER.md`/ADR-002 to the RM-6 decision (docs-only; P0-C legal review
remains pending). PR #539 docs-only Phase 5
notes/journal improvement plan is merged (`35ce6c05`); it is a plan only and
implements no code (Phase 5 acceptance remains held pending remaining notes
implementation; PR #567 later implements journal deletion, PR #566 later
implements note revision history and PR #574 later implements rich formatting,
leaving only FTS inside notes pending).
LP-8 docs corrections/decisions were merged via PR #541 `43e1f840`. F3
measurement PR #537 is merged (`b066849f`) and the F3 design PR #535 is
approved and merged (`9740d7da`, 2026-12-16 13:22 BRT), closing F3; no code,
quota, budget, plan, or acceptance change. RM-9 branch-protection
implementation is DONE (item 17). **P0-C legal review remains pending** before
any public binary or installer is distributed (`[OWNER DECISION PENDING]`).

**Still `[OWNER DECISION PENDING]`:**

1. RM-1 next accepted milestone and gate status for Phases 4-8 (including
   whether Phase 6/7 checkpoints are prerequisites, waived, or re-scoped).
   #571 docs-only audit at boundary `456306a6` keeps the six Phase 5
   checkpoint/Releases-preparation blockers open/partial and records the
   filter-model blocking decision (PR #573 later merged the implementation
   without owner acceptance; album/release and genre storage/data and manual
   visual/a11y review remain pending) and DS-10 installed-evidence collection
   order (Luna `mcp:8630f2a8`; reported on main via #576, with gaps remaining); no phase label changed.
2. Phase 2 P2-08 remaining gaps/owner full-criterion disposition and drift of
   #40/epic #33 (RM-4); #107 is recorded closed by owner decision 2026-09-15
   and RM-4 is annotated via #536; #47/#48 are CLOSED as NOT_PLANNED out of
   scope 2026-12-16 (not qualified; local-NTFS scope decision). F3 is CLOSED:
   measurement recorded non-qualifying via #537 (264.6 MiB > 128 MiB target,
   all runs ResourceLimit) and design approved and merged via #535
   (`9740d7da`, 2026-12-16 13:22 BRT); F3 is no longer in progress. PR #535 is
   docs-only and a merge alone is never owner acceptance; Phase 2 acceptance
   stands as recorded 2026-09-14.
3. Phase 3: RM-6 P0-C legal review before any public binary/installer (license
   PolyForm Noncommercial 1.0.0 decided and recorded on main via merged PR #538
   `54df8bda`; P0-C legal review remains pending), RM-5
   first-run guided setup implementation details/activation timing, PP-1
   decided (keep unverified-era flag off until genuine era saves + GUI
   expectations exist, then explicit versioned capability + written per-era
   checklist, not env var; PP-2 decided do not guess pre-11.5 encoding,
   collect 25.2.4.5242 and 26.1.1.5547 era representatives before promoting
   those eras - older FL versions matter (era-label clarification, Section 8
   C7: this record says FL20/FL21 era coverage approved and no FL22/FL23
   saves exist - Image-Line skipped those numbers 21 -> 2024, projects from
   that period are FL21 saves; PR #545 records older "FL20, FL21, FL22, FL23
   in use" / FL20-23 coverage approved; PR #556 D4 records "FL 22/FL 23
   remain FL 21 saves; no fabricated slots"; PR #557 design section 5 records
   the saved-version recheck of the 2,938 owner .flp files: zero FL22/FL23
   saves, zero 25.2.4.5242 saves, zero 26.1.1.5547 saves, acquisition/install
   NOT authorized, both representatives uncollected; D3 GUI-expectation
   equivalence for FL20/FL21 remains OPEN; era inventory 2026-12-16: 2,938
   owner .flp files, FL21 853 via `mcp:2ecbebc9`; old .flp files may serve as
   fixtures; no old FL install); PP-3 decided field slice order (1 automation
   targets/curves/placement, 2 MIDI summaries, 3 mixer
   effects/routing/nested plugins, 4 richer arrangements/duration, 5
   generator names for other eras; order does not matter; PP-3 slice-1
   automation targets/curves/placement spec and fixture preregistration
   merged via PR #547 `d3bcd4ca` (spec only; no implementation or fixture
   approval); PP-3 slice-2 MIDI summaries
   spec and fixture preregistration merged via PR #548 `656bdbb5` (spec only;
   no implementation or fixture approval); PP-3 slice-3 mixer
   effects/routing/nested plugins spec and fixture preregistration merged via
   PR #550 `4b4df4bc` (spec only; no implementation or fixture approval);
   PP-3 slice-4 richer
   arrangements/duration spec and fixture preregistration merged via PR #551
   `3ba27e03` (spec only; no implementation or fixture approval); PP-3
   slice-5 generator names spec and fixture preregistration merged via
   PR #552 `c4830299` (spec only; no implementation or fixture approval);
   PP-3 slice-6 era-support scope proposal merged via PR #556 `3e74e5ed`
   (scope proposal + owner decisions D1-D7; era support only, sample
   resolution deferred; D3 GUI-expectation equivalence and D5 first
   promotion set choice remain open; no implementation, fixture approval, era
   promotion, sample-resolution grant, or Phase 3 acceptance); PP-3 slice-6
   era-profile promotion design and fixture preregistration merged via PR #557
   `f4921ddf` (docs-only design: era-profile-promotion-v1 contract, C1-C14
   checklist, all era profiles unpromoted, PP-1/PP-2 fixture requirements,
   Dots audit provenance correction; D3 GUI-expectation equivalence for
   FL20/FL21 remains OPEN; D5 first promotion set pending fixture gates; D4
   collection check found zero 25.2.4.5242 and zero 26.1.1.5547 saves among
   2,938 owner files, matching-build acquisition/install NOT authorized, both
   representatives uncollected; no implementation, fixture approval, era
   promotion, experimental-flag change, sample-resolution grant, or Phase 3
   acceptance; no phase status change)); PP-4 decided wants
   installed-plugin discovery, inventory-based without loading VST/native
   DLLs, separate reviewed normalization/inventory design; its design record
   merged via PR #544 `51f29858` (design only; alias merging still NOT
   decided); its docs-only Plugin Explorer MVP implementation plan merged via
   PR #555 `19398bdb` (draft plan for owner review; seven slices, ten
   Astra-delegated v1 decisions; no implementation; alias merging and
   saved-reference linkage still undecided); its Slice 1 prerequisite records
   and Slice 2 pure `fruitboard-plugin-inventory` policy crate merged via
   PR #559 `c2e6307c` (ADR-010, decisions record, ADR index row, pure crate
   and tests; no OS adapter/storage/native command/sync/UI; alias merging and
   saved-reference linkage still undecided; Phase 3 remains accepted with
   backlog; Phase 4 remains `not started`); its Slice 3 Windows read-only
   source adapter merged via PR #564 `b7a0ebc3` (Windows Known Folder/
   registry/`CLAP_PATH`/handle-relative source adapter behind Slice 2
   injected ports; tests/policy checks, target-gated `windows-sys`, CI +
   DEVELOPMENT row 570, Slice 3 registry allowlist record + ADR-010/decisions
   references; no migration; adapter inactive in app/storage/commands/UI;
   slices 4-7 remained pending at #564; alias merging and saved-reference
   linkage still undecided; Phase 3 remains accepted with backlog; Phase 4
   remains `not started`); its Slice 4 device-local inventory storage merged
   via PR #570 `b839827d` (migration 027 with five strict additive
   device-local `plugin_inventory_*` tables and query indexes, complete-only
   generation-fenced commits, fenced non-authoritative outcome history,
   user-folder add/remove/clear/reset semantics, bounded path-free query
   pages/cursors and saved-reference query-plan audit; storage-only/inactive
   in apps; final head `65a417a8`, checks 15/15 green; slices 5-7 remained
   pending at #570; alias merging and saved-reference linkage still undecided;
   Phase 3 remains accepted with backlog; Phase 4 remains `not started`); its
   Slice 5 native commands/worker merged via PR #575 `2076cef3` (six typed
   Tauri commands default-registered returning fixed
   unavailable/plugin_inventory_disabled envelopes without linking adapter
   unless explicit default-off `plugin-inventory` feature is enabled; strict
   decoding, one bounded worker with cooperative cancellation/60s
   deadline/stale-generation fencing/state-lock publication, SQLite released
   during I/O, native-only paths/Rust folder picker, opaque path-free
   projections; six scoped permissions/exact capability entries, SafeDiagnostic
   redaction/fixed diagnostics; feature-enabled CI tests/Clippy in existing
   windows-foundation job; #570 review M1-M3 addressed and L4-L7/N8/N9
   follow-ups; no new migration/UI/sync/alias/saved-reference linkage; final
   head `79fab437`, checks 15/15 green; closes no issue; PP-4 slices 1-5 merged
   at that baseline; Slice 6 later merged via PR #577 `8634b140` (client
   device-local inventory view; no migration/docs); Slice 7 docs-only
   synthetic installed-device qualification and `ARCHITECTURE.md` boundary
   note later merged via PR #588 `1839a929` (missing installed a11y-tree path
   capture, 200% right-edge clipping, incomplete axe contrast on 8 nodes,
   pre-feature binary downgrade not run, no real-folder installed refresh,
   performance qualification item 9 not run and no owner acceptance of closure;
   alias merging/saved-reference identity undecided); Phase 3 remains accepted
   with backlog;
   Phase 4 remains `not started`); PP-5 decided
   sample reports stay ephemeral/non-authoritative, separate explicit grant +
   design review per expansion, no FL Studio resolver semantics claim; PP-6
   decided one shared status/provenance/confidence contract shown wherever a
   value appears, manual visually distinct, never extracted seal on an
   inference; block 7 complete; SP-1 decided provider encryption baseline for
   v1, client-side E2EE later option not foreclosed; SP-2 decided record
   field-by-field syncable classification + conflict rules before Phase 11
   OAuth work, work-session/activity history explicit preview + per-category
   opt-out, never sync paths/raw audio/FLPs/tokens/logs; SP-3 decided measure
   synthetic 10k/100k replay first, preserve unresolved conflict copies,
   conservative explicit device-retirement window, never auto-delete under
   uncertainty; SP-4 decided iPhone PWA supports full Board, notes, tasks,
   journal, release editing offline with foreground sync - not preview-only;
   SP-5 decided keep everything desktop-local for now, PWA is only a reference
   to Drive-stored info, artwork/audio previews stay desktop-local in v1, PWA
   content scope = Drive-synced subset refining SP-4; block 8 complete; next
   block 9 DS-1), and Phase 3 backlog execution (slice-1..5 specs and fixture
   preregistrations merged, implementation pending; PP-3 slice-6 era-support
   scope proposal merged via PR #556 `3e74e5ed` with owner decisions D1-D7,
   and its era-profile promotion design/fixture preregistration merged via
   PR #557 `f4921ddf` (all era profiles unpromoted; D3 GUI-expectation
   equivalence for FL20/FL21 OPEN; D4 collection check zero pending
   representatives and acquisition/install NOT authorized); PP-4 slices 1-2
   (ADR-010/decisions record and pure `fruitboard-plugin-inventory` policy
   crate) merged via PR #559 `c2e6307c`, Slice 3 Windows read-only source
   adapter merged via PR #564 `b7a0ebc3` (slices 4-7 remained pending at
   #564; no migration; adapter inactive in app/storage/commands/UI; alias
   merging and saved-reference linkage undecided; Phase 4 remains not
   started), Slice 4 device-local inventory storage merged via PR #570
   `b839827d` (migration 027; complete-only generation-fenced commits,
   fenced non-authoritative history, user-folder/clear/reset semantics,
   bounded path-free query pages/cursors and saved-reference query-plan
   audit; storage-only/inactive in apps; final head `65a417a8`, checks 15/15
   green; slices 5-7 remained pending at #570; alias merging and
   saved-reference linkage undecided; Phase 4 remains not started), and
   Slice 5 native commands/worker merged via PR #575 `2076cef3` (six typed
   default-registered Tauri commands returning fixed unavailable/disabled
   envelopes without adapter link unless explicit default-off
   `plugin-inventory` feature; strict decoding, one bounded worker with
   cooperative cancellation/60s deadline/stale-generation fencing/state-lock
   publication, SQLite released during I/O, native-only paths/Rust folder
   picker, opaque path-free projections; six scoped permissions/exact
   capabilities, SafeDiagnostic redaction/fixed diagnostics; feature-enabled
   CI tests/Clippy in existing windows-foundation job; #570 review M1-M3
   addressed, L4-L7/N8/N9 follow-ups; no new migration/UI/sync/alias/
   saved-reference linkage; final head `79fab437`, checks 15/15 green; closes
   no issue; Slice 6 device-local inventory view later merged via PR #577
   `8634b140` (client code/tests/styles only, no migration/docs); Slice 7
   docs-only synthetic installed-device qualification and `ARCHITECTURE.md`
   boundary note later merged via PR #588 `1839a929` (missing installed
   a11y-tree path capture, 200% right-edge clipping, incomplete axe contrast on
   8 nodes, pre-feature binary downgrade not run, no real-folder installed
   refresh, performance qualification item 9 not run and no owner acceptance of
   closure); Phase 4 remains not
   started); sample
   resolution
   deferred; older-FL inventory recorded 2026-12-16: 2,938 owner .flp files,
   FL21 853; Phase 5 improvement plan updated via PR #563 `be2b6bab` settling
   NQ-1..NQ-13 by delegation - plan only; PR #567 implements journal
   deletion/history (`456306a6`, migration 025), PR #566 implements
   project-note revision history (`6b2ec12a`, migration 026) and PR #574
   implements rich formatting (`fa996644`, migration 028), leaving only FTS
   inside notes pending and Phase 5 acceptance still held under RM-10); RM-3
   additional budget items and proposed split/homes.
4. Phase 5 acceptance held pending the notes improvements pulled into scope by
   RM-10 (rich formatting, FTS inside notes, note revision history, journal
   delete); PR #539 docs-only improvement plan merged 2026-12-16
   (`35ce6c05`) and PR #563 (`be2b6bab`) updated it only, settling NQ-1
   through NQ-13 by delegation on 2026-12-17 (F1/S2/R1/J3 and order recorded;
   plan only); PR #567 merged 2026-12-17 (`456306a6`) implements notes slice 1
   journal deletion/history with storage migration 025 (code/tests/CI/docs;
   final head 6736a3dd, closes no issue), PR #566 merged 2026-12-17
   (`6b2ec12a`) implements notes slice 2 project-note revision history with
   storage migration 026 (code/tests/CI/docs; final pre-merge head `5ceee7f8`,
   closes no issue; Dots draft-preservation and migration-order findings
   addressed) and PR #574 merged 2026-12-17 (`fa996644`) implements notes slice
   3 project-note rich formatting with storage migration 028
   (code/tests/CI/docs; final head `e656647f`, checks 15/15 green, closes no
   issue; no installed WebView2/NVDA capture; README retains stale pre-merge
   wording, C15), three of four items, and a merge alone is not owner
   acceptance - FTS inside notes (slice 4) remains the only pending pulled-in
   notes item on main, so acceptance still waits on the remaining notes
   work; the delegated choices govern the remaining notes implementation.
   #571 docs-only audit at boundary 456306a6 keeps Phase 5 acceptance and
   six Phase 5 checkpoint/Releases-preparation blockers open/partial:
   installed-app/GUI evidence ordered collected via Luna (`mcp:8630f2a8`,
   17:17 BRT; reported on main via #576, with gaps remaining), filter-model completion classified BLOCKING
   work by Gui 2026-12-17 17:12 BRT (expanded Board/Library implementation
   merged via PR #573 without owner acceptance; album/release and genre
   storage/data absent so those contract dimensions/controls remain disabled
   and unmatchable; Board filters have in-memory session persistence across
   in-app navigation that resets on app close/restart; manual visual/a11y
   review pending), one-click edit remains behind `<details>`, and the seven
   accessibility blockers remain open/partial. Phase 6 checkpoint/acceptance and pending Gui visual
   sign-off for the DS-8b app icon and revised DS-8c wordmark applied by #558
   (with installed captures pending), plus #562 hairline/prism-depth visual
   verification (native/populated states pending; the later Luna capture of
   merged main after #565 supplied #569 Before evidence only, not this
   populated/native verification; Dots's A11Y-13 Library-shortcut border
   contrast finding unresolved, C10; PR #572 replaces hairline key edges with
   borderless filled keys in source but token-guard/rendered contrast remains
   pending),
   plus #565 compact-shell/desktop-top-tab visual verification and #569
   borderless-surface implementation start via #572 (the #565 Luna capture was
   made and Gui-reviewed at 13:01 BRT, leading to docs-only #569; #572 is
   code/tests only, Dots comment 7819148660 findings resolved, but screenshots,
   installed WebView2 desktop/narrow populated states, long Library names,
   keyboard focus, forced colors, text scaling, contrast verification,
   remaining surface/control inventory review and captures remain pending; C12
   truncation wrap is added in source by `navigation-treatment.css` pending
   rendered confirmation, while `.app-shell` scroll position remains missing
   from `shellSession.ts` navigation history, C12/C16), plus #561 DS-10
   re-audit (source/test CLOSED
   02/06/07/12, PARTIAL 01/08/13, seven gate blockers not closed;
   A11Y-11 code/tests fix #578, A11Y-10/A11Y-07 fixture plus Detail header
   A11Y-01/03 portions via #579, Board A11Y-01/03/08/09/17 portions via #580,
   Plugin Explorer A11Y-03/A11Y-15 portions via #582, preference/scan-root
   A11Y-01/A11Y-03/A11Y-18 portions via #581, Export picker A11Y-15 portion
   via #584, tests-only A11Y-13/A11Y-14/A11Y-16 guards via #586, Library scan
   A11Y-03/A11Y-05/A11Y-08 portions via #587, and Library pagination A11Y-19/
   A11Y-03 portions via #590 leave #561
   docs stale, C17/C18/C19/C20/C21/C22/C23/C24/C25; rendered/installed evidence partly
   recorded via #576; remaining coverage pending;
   Dots A11Y-07/12 regression gaps C13: A11Y-07 fixture later added by #579,
   A11Y-12 gap remains);
   Phase 7 exit acceptance
   and A5 numeric/codec limits (AU-2 decided format-only allowlist WAV
   PCM/MP3/FLAC, no new numeric limits, 4 GiB exclusion stays; AU-3 decided
   one-global-stream + bounded single-range principles now; measurement
   recorded via PR #549 `5b8a1413` (measurement only), final numeric limits
   remain owner decision, decoder limits documented;
   AU-4 decided explicit per-root audio-read toggle off by default for new and
   existing roots, one-time first-use prompt, revoke stops playback but keeps
   rows/history; AU-5 decided dedicated Rust-protocol ADR + opaque-query
   transport, packaged/dev origin tests + installed WebView2 evidence, generic
   asset protocol rejected; ADR-009 recorded via PR #543 `2bd67e61` (docs-only;
   implementation/evidence still pending); AU-6 decided show all candidates with explicit
   unreviewed state, recency-ordered suggestions, confirm/reject/ignore, never
   hide/classify by name alone; AU-7 decided discovery metadata-only, bounded
   fixed-prefix header only at explicit confirm/play or reviewed metadata
   action, fixed unsupported outcomes; AU-8 decided keep fail-closed refusal
   for v1, separate reviewed policy only if a legitimate workflow needs
   hardlinked exports; block 5 complete; AU-1 decided keep v1 selected local
   NTFS roots with explicit media-read grants, external export folders as
   separate reviewed expansion; all AU-1..AU-8 decided), BR-1 decided native
   backup-now + guided validated restore
   into a fresh location with explicit switch/relaunch, never overwriting
   live, preserving originals; BR-2 decided keep pre-migration backups,
   bounded retention recent N + one per schema version, manual portable export
   excluding tokens/logs/private paths; BR-3 decided one owned app-data asset
   store with content hashes, manifest in backup/restore validation, restore
   into fresh location, missing asset shows placeholder + clear warning
   without blocking DB restore; BR-4 decided explicit export format + local
   delete flow with scope/confirmation, show sync category list/exclusions
   before enabling Drive; BR-5 decided keep immutable history until storage
   measurements justify a policy, any pruning is a separate reviewed
   maintenance op never rewriting/deleting current good snapshot; block 6
   complete; next block 7, PP-1).
5. Phase 8/Releases preparation (now Phase 9; current Phase 8 is Audio
   Exports) gate prerequisites and P8-D7 scope (per release vs global);
   authorization to start G1 spine/Releases preparation implementation;
   confirm/revise the reconstructed B1-B8 blocker list. #571 docs-only audit
   (boundary 456306a6) keeps the six Phase 5 checkpoint/Releases-preparation
   blockers open/partial and clarifies they are not current Phase 8 Audio
   Exports blockers; filter-model blocking decision (implementation merged via
   PR #573 without owner acceptance; album/release and genre storage/data
   remain absent) and Luna DS-10 installed-app evidence collection
   (mcp:8630f2a8, 17:17 BRT; reported on main via #576, with gaps remaining) are recorded owner directions,
   while P8-D7, G1 spine authorization and B1-B8 confirmation remain pending.
6. New performance phase detailed scope, entry gate, per-item budget targets,
   and home assignment (section 7); PR #545 applied ROADMAP/docs renumbering,
   while scope/entry gate/budget targets remain pending.
7. Future-phase exploration item placement: auto-updates and Google Drive
   folder support (both decided as later-phase exploration items; no phase
   number assigned yet - `[OWNER DECISION PENDING]`). RM-7 has no remaining
   open items: platform decided (Windows-only first release; macOS/Linux
   unpromised and not a roadmap phase); supported Windows decided (Windows 10
   and Windows 11 only, most recent versions); signed installer + SBOM
   deferred to later (not rejected; cost bands recorded above, no vendor pick);
   security response decided (in-app bug-report channel, not a promised fix
   time; no fix-time promise made); auto-updates decided not promised
   (future-phase exploration item). RM-8 decided Drive support is a
   later-phase exploration item pending placement; the experimental
   Preferences virtual-drive action is not a current supported feature
   (the add action was removed by PR #599 `887b2c65`; stored
   `driveVirtual` roots keep their badge). RM-9
   implemented and verified: `flp-parser-portable` is a required
   branch-protection check (11 contexts, strict true); `windows-packaging-smoke`
   kept as-is. Board/workflow items BW-1a, BW-1b, BW-2, BW-3, and BW-5 are
   decided and BW-4 is deferred to Astra (items 19-24); Astra design items
   are batched for one later session
   (15 items: BW-5, LP-4, BW-4 pagination, Releases tab design, DS-1 fonts,
   DS-3a chassis details, DS-3b 48rem boundary, DS-4 tooltip/context-menu/toast,
   DS-5 keyboard guide, DS-6a minimum window size, DS-7a future icon drawings,
   DS-8a additional domain colors, DS-8b app icon redesign, DS-8c wordmark/logo
   lockup, DS-13 `docs/design` filenames; item 25; not launched yet). DS-2
   six-tab mapping decided/completed (item 70); DS-3a/3b/4/5/6a/7a/8a/8c/13
   deferred (items 71-75, 77, 79, 81, 86); DS-6b single-window decided (item
   76); DS-7b icon approval via screenshots decided and icon set landed via
   PR #546 `cbc3c33f`, then applied in app code via PR #558 `1c004cef` (item
   78; DS-8b/DS-8c visual sign-off and installed captures pending); DS-8b app
   icon question deferred (item 80); DS-9 dark-only decided and applied in
   app tokens via PR #558 `1c004cef`, then hairline strokes/prism depth
   applied in app CSS via PR #562 `4a3a0e9b`, compact-shell/top-tab nav
   fixes via PR #565 `8bdfbd12`, and borderless UI/action-key implementation
   start via PR #572 `d5e0c9c9` (its Luna capture was made and Gui-reviewed,
   leading to docs-only borderless-surface specification PR #569 `763e5a38`
   closing #568; #572 is code/tests only, Dots comment 7819148660 findings
   addressed, screenshots/installed WebView2/populated/long Library names/
   keyboard focus/forced colors/text scaling/contrast verification and
   remaining surface/control inventory review pending; C10 hairline edges
   superseded in source with token-guard/rendered measurement pending, C12
   truncation wrap added in source pending rendered confirmation while
   `.app-shell` scroll history remains unresolved in code, and merged #569
   specification retains pre-merge "proposed" wording, C16; no phase
   acceptance), DS-10
   a11y program (re-audited docs-only
   via PR #561 `5980d88c`: source/test CLOSED 02/06/07/12, PARTIAL 01/08/13,
   seven gate blockers open/partial; A11Y-11 heading focus fixed in code/tests
   by #578 without docs update (C17; rendered/installed evidence pending);
   A11Y-10 named detail landmarks and A11Y-07 dedicated labelInName fixture
   fixed/added in code/tests and Detail header portions of A11Y-01/A11Y-03
   improved by #579 without docs update (C18; rendered/installed evidence
   pending; A11Y-01/03 gate blockers remain open/partial); Board portions of
   A11Y-01/03/08/09/17 improved/fixed by #580 without docs update (C19;
   rendered/installed evidence pending; none of seven gate blockers recorded
   closed); Plugin Explorer A11Y-03/A11Y-15 portions improved/fixed by #582
   without docs update (C20; rendered/installed evidence pending; other
   surfaces remain; none of seven gate blockers recorded closed); preference/
   scan-root A11Y-01/A11Y-03/A11Y-18 portions improved/fixed by #581 without
   docs update (C21; rendered/installed evidence pending; other areas remain;
   none of seven gate blockers recorded closed); Export picker A11Y-15
   portion improved/fixed by #584 without docs update (C22; rendered/installed
   evidence pending; other surfaces remain; none of seven gate blockers
   recorded closed); tests-only A11Y-13/A11Y-14/A11Y-16 regression guards added
   by #586 without docs update (C23; rendered/installed evidence pending; no
   finding claimed closed); Library scan A11Y-03/A11Y-05/A11Y-08 portions
   improved/fixed by #587 without docs update (C24; rendered/installed
   evidence pending; other surfaces remain; none of seven gate blockers
   recorded closed); Library pagination A11Y-19 and A11Y-03 pagination-notice
   slice improved/fixed by #590 without docs update (C25; rendered/installed
   evidence pending; wider A11Y-03 surfaces remain; none of seven gate blockers
   recorded closed); rendered/installed evidence partly recorded via
   #576; remaining coverage pending; Dots
   A11Y-07/12 regression gaps C13 (A11Y-07 fixture later added by #579;
   A11Y-12 gap remains); no phase acceptance), DS-12a
   state matrices, DS-12b invalid/empty ID states decided (items 82-85);
   PD-1 decided telemetry/crash reporting absent, only explicit local
   previewed redacted-log export if requested later, no automatic upload
   (item 87); LP-7a decided project artwork copied into app owned copy (item
   88); AU-1 decided keep v1 selected local NTFS roots with explicit
   media-read grants, external export folders separate reviewed expansion
   (item 89). Walkthrough: all 79 questions decided/deferred; RM-1 approved
   2026-12-16 (item 90: per-phase table, closed vocabulary, maintenance rule
   accepted; re-verification ACTIVE - the watch-job body wording update was
   applied on 2026-12-16 (~20:43 BRT, Gui-approved via cron.update), and live
   re-verification reads the Last verified stamp live from this note); PP-2
   older-FL scope decided (era-label clarification, Section 8 C7: this record
   says FL20/FL21 era coverage approved and no FL22/FL23 saves exist -
   Image-Line skipped those numbers 21 -> 2024; PR #545 records older "FL20,
   FL21, FL22, FL23 in use" / FL20-23 approved; PR #556 D4 records "FL 22/FL
   23 remain FL 21 saves; no fabricated slots"; PR #557 design section 5
   records the saved-version recheck of the 2,938 owner files: zero FL22/FL23
   saves, zero 25.2.4.5242 saves, zero 26.1.1.5547 saves, acquisition/install
   NOT authorized, both representatives uncollected; D3 GUI-expectation
   equivalence for FL20/FL21 remains OPEN; era inventory 2026-12-16:
   2,938 owner .flp files, FL21 853; old .flp fixtures allowed, no old FL
   install; item 59); PP-3 slice order decided (automation,
   MIDI, mixer effects/routing/nested plugins, arrangements/duration,
   generator names for other eras; slice-1 automation targets/curves/placement
   spec and fixture preregistration merged via PR #547 `d3bcd4ca`; slice-2
   MIDI summaries spec and fixture preregistration merged via PR #548
   `656bdbb5`; slice-3 mixer effects/routing/nested plugins spec and fixture
   preregistration merged via PR #550 `4b4df4bc`; slice-4 richer
   arrangements/duration spec and fixture preregistration merged via PR #551
   `3ba27e03`; slice-5 generator names spec and fixture preregistration
   merged via PR #552 `c4830299`; slice-6 era-support scope proposal merged
   via PR #556 `3e74e5ed` (owner decisions D1-D7; era support only, sample
   resolution deferred; no implementation/fixture approval/era promotion);
   slice-6 era-profile promotion design/fixture preregistration merged via
   PR #557 `f4921ddf` (era-profile-promotion-v1 contract, C1-C14 checklist,
   all era profiles unpromoted; D3 FL20/FL21 GUI-expectation equivalence
   OPEN; D5 first promotion set pending; D4 representatives uncollected and
   acquisition/install NOT authorized; Dots audit provenance correction; no
   implementation/fixture approval/era promotion); item 60). No walkthrough
   loose ends remain.
   RL-1 deferred to Astra (Releases tab placement/design; item 36);
   RL-2a decided first
   slice title + kind only (item 37); RL-2b decided plain-text release notes
   with a length bound for v1, rich text deferred (item 38); RL-2c decided
   automatic 1..N display from stable rank order (item 39); RL-4 decided
   archived album follows archived-project rule, Archive view/unarchive,
   excluded from active readiness totals (item 40); RL-5 decided durable
   user-chosen pointers (current/master FLP per logical project, final export
   per project, chosen album version per release track; never infer from
   mtime/filename) (item 41); RL-6 decided branching copies user-authored
   state including journal text+revisions, keeps observed activity history
   with source, album branch enters same album as version, other album flags
   copy part of preservation matrix (item 42); RL-8 decided Album/Genre/Tags
   user-facing concepts, badges, and filter labels stay separate and typed
   even if storage shared (item 43); RL-9a decided no Apple-first 4000x4000
   export mention in v1, app recommends 3000x3000 but never rejects/blocks
   other resolutions - validation is advisory, refining #518's refusal rule
   (item 44); RL-9b decided cover fix/conversion is guidance-only for v1,
   optional later only if usage shows need under #518 constraints, never
   silently convert (item 45; block 4 complete). LP-8 is FULLY DECIDED
   (item 33: FC-1..FC-9
   shared image-asset policy for project artwork and release covers;
   Library rows display-only artwork, no quick-assign shortcut unless proven
   useful later; thumbnail/cache and removal-confirmation wording are
   design-doc follow-ups, not owner decisions). LP-9 decided (item 34: 50
   timeline entries/page and 500-row journal read bound accepted as v1
   limits); LP-10 decided (item 35: root-relative policy kept; design-reference
   wording to "full distinguishing root-relative path"). Block 3 is complete
   (LP-7a decided owned-copy project artwork).

## 10. What this note does not do

- It is opened as a docs PR and is not merged without Gui's go; it does not
  renumber `ROADMAP.md`, edit source docs' old targets/wording, or change any
  application code.
- It does not decide the pending items above; those stay
  `[OWNER DECISION PENDING]`.
- It does not resolve contradictions by itself; it quotes them verbatim,
  notes when later merged work resolved or clarified them, and records the
  owner decisions stated on the 2026-12-16 call. It records the PolyForm
  Noncommercial 1.0.0 license decision; the canonical LICENSE,
  LICENSE_INTENT.md, and ROADMAP.md license record landed via merged PR #538
  `54df8bda`, and this note does not complete P0-C legal review.
