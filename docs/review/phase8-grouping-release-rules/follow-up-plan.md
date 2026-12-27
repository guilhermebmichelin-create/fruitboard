# Releases and Albums after the native foundation

**Phase 9 planning only · 26 December 2026 · main at `1f0e4f46`.** The
[roadmap](../../../ROADMAP.md#later-phase-issue-outlines) calls for ordered
albums, completion, artwork, notes and filters. The parallel foundation owns
the migration, release records, ordered many-to-many membership, native CRUD
and reorder commands, and completion derived on read. Treat that as an
incoming dependency. Its final identifiers, payloads and tests need checking
when it lands. This plan neither specifies a second implementation nor
accepts a phase gate.

## What the existing records settle

Read the [15 December decisions](README.md#10-owner-decisions-2026-12-15)
alongside the [16 December amendments](../owner-decisions-20261216.md).
The older phase number in the directory and the P8 decision IDs still refer
to Releases. Where this plan uses `D#`, it abbreviates the corresponding
canonical `P8-D#` ID in the Releases record. Earlier options and research
recommendations do not override the owner's decisions.

- **Does a Cancelled track block completion (P8-D11)?** D6, D9–D11, BW-1–3
  and RL-4 settle this under Archived. There is no separate Cancelled stage.
  Cancelling means archiving the whole project. Keep its position in every
  album until explicitly removed. It contributes neither a ready track nor
  an active blocker. The [worked example](README.md#44-worked-examples-english-copy-only)
  gives two ready plus one archived as **ready, 2/2 active, 1 archived**.
  Archiving the last active track makes the album **not ready**. Restoring a
  project re-evaluates it in place. Abandoned and deprecated are separate
  dispositions. Archiving an album hides it from active lists, totals and
  Board album choices without archiving any project. It can be restored.
- **Only Finalized qualifies.** Check the protected built-in stage even
  after a rename. A custom stage, 100% progress or audio alone cannot qualify.
  The [completion rules](README.md#43-completion-rule-set-owner-decided-15-december-2026)
  also require a present source. Preserve missing members and report both
  reasons if a track is unfinished and unavailable. D7 leaves confirmed
  audio optional and off by default. D8 permits newest-first suggestions,
  never automatic current or final picks.
- **Ownership and scope (D12, LP-7/8, RL-2, RL-9, BR-3).** Start with title
  and kind (album, EP, soundtrack, collection). Dates, description and rich
  text are deferred. Plain notes and cover belong to the release. Project
  artwork has separate ownership under the same asset policy. The
  [cover annotation](streaming-album-cover-standards.md) makes the FC-1–9
  profile advisory, including the 3000 × 3000 recommendation. A safely
  decodable draft outside the profile can be added. The older rejection,
  conversion and checklist language must not become an import or track
  completion gate. No optional Apple-first 4000 × 4000 export mention or
  opt-in cover fix/conversion flow in v1.
- **Identity and ordering (D1–D5, D14–D15, RL-2c/5/6).** One song can
  have several file versions and belong to several albums without a primary
  album. One row per song per album. Setting a flag appends, clearing removes
  only that membership. Stable order determines numbers 1..N. Verify whether
  the foundation already supplies G1 (stable logical project identity across
  versions). A file key alone cannot identify a song independently of its
  selected version or preserve the history needed to undo a merge.
- **Genre and filtering (D13, D16–17, RL-8).** The broader
  [model proposals](../../../DATA_MODEL.md#core-tables) do not authorize
  genre inference. Use the FLP Genre field, with manual allocation when
  absent. The historical client-only filter description predates the shared
  [Board predicate](../../../crates/storage-sqlite/src/board.rs) and its
  [Library caller](../../../crates/storage-sqlite/src/publication.rs).
  Album and genre inputs currently force a false match. They need real
  data and matching logic, not a second client-side filter.
- **Destination (DS-2, RL-1).** The early deferral was followed by the
  [index and ordered detail brief](../visual-unification-guide/README.md#releases-and-albums).
  The [route](../../../apps/client/src/app/router.tsx) leads to an
  [unavailable state](../../../apps/client/src/app/pages.tsx). It does not
  establish that an empty library was successfully read.

## Questions for the owner

All eight rows below were answered by the owner on 2026-12-27
(08:39–08:41 BRT). The original recommendations are kept visible for
reference; rows 2 and 3 record answers that differ from the recommendation
in that row. No new vote is needed on the mixed-archive example, draft art
or genre source.

| Decision and example | Recommendation for review | What depends on the answer | Owner answer (2026-12-27) |
| --- | --- | --- | --- |
| D7 · Should requiring confirmed audio on a delivery album also affect a sketch collection containing the same song? | Make it per release, initially off. Keep “Has audio” separate in both. | Setting ownership, effective rule in reads and which summaries change on a write. | **Answered 2026-12-27:** PER RELEASE, initially off. A delivery album’s requirement does not affect a sketch collection with the same song. |
| D7/D8 · If a confirmed WAV goes missing but a suggested MP3 is present, does the requirement pass? | Require a currently available confirmed association when enabled. A suggestion cannot substitute. Keep the final pick separate. | Audio blocker and refresh tests after loss, change or reconfirmation. | **Answered 2026-12-27 — chosen against the recommendation in this row:** If the confirmed WAV is missing but a suggested MP3 is present, the audio requirement PASSES with the suggested file. |
| D8/RL-5 · An album uses V1, the project is current at V2 and only V2 is present. Is the album track ready? | Require the explicitly chosen album version when set, then an explicit current choice, otherwise use the existing any-present rule. Never change a pick automatically. | Source lookup and blocker reasons once durable choices exist. | **Answered 2026-12-27 — chosen against the recommendation in this row:** The album track IS ready with V2 present. |
| D4/D5/RL-6 · A song is in an EP and a compilation. When branched from the EP, what happens in the compilation? | Add the branch as a version in the EP. Leave the compilation's existing membership, rank and selection untouched, with no extra flag copied. | Preservation rules for other albums and undo tests. | **Answered 2026-12-27:** Branching from the EP adds the branch as a version in the EP only; the compilation’s membership, rank and selection stay untouched, with no extra flag copied. |
| D12/LP-8 · After choosing a large draft, should previews survive restart and travel in a backup? | Cache bounded local thumbnails by asset hash, regenerate on demand and back up the owned image only. | Cache lifetime, invalidation, storage cost and restore tests. | **Answered 2026-12-27:** Cover previews are a bounded local cache by asset hash, regenerated on demand; backup carries the owned image only. |
| D12/LP-8 · What should removal say when another album uses the same image? | Use “Remove cover from this album?” and explain that the original and other albums are unaffected. | Confirmation copy and tests for shared references. | **Answered 2026-12-27:** Removing a shared cover removes it from this album only; confirmation copy says the original and other albums are unaffected. |
| RL-2b · Should a 12,000-character liner note fit? | Yes. Use 20,000 UTF-16 units, following the [earlier plain-text project note](../../../DATA_MODEL.md) and native counting convention. Reject over-limit saves with the draft intact. | Shared validation, error reporting and boundary tests. | **Answered 2026-12-27:** Liner notes up to 20,000 UTF-16 units; over-limit saves are rejected with the draft intact. |
| D13 · A user set House and Disco when Genre was blank. A later FLP says Techno. Which values should match? | Keep the manual choices, use the current file's supplied Genre while present, and restore the manual choices when absent again. Confirm the same precedence when switching current versions. | Effective genre, rescan behavior and filter counts. | **Answered 2026-12-27:** Manual genre choices are kept; the current file’s supplied Genre wins while present; manual choices return when absent again. |

## Ordered follow-up work

Before scheduling, reconcile the [phase status and prerequisites](../phase-gate-status-note.md)
with the owner. For example, may logical-project work proceed while earlier
checkpoint reviews remain open? Recommend retaining the recorded checkpoints
and asking for an explicit exception for any early slice. This affects
scheduling, including the DS-10 accessibility review before UI-heavy work.
The foundation alone grants no wider authorization.

Each step uses the preceding contracts it names. Verify existing coverage
before adding work. Behavior dependent on the questions above follows the
2026-12-27 owner answers.

1. **Check the landed foundation against the decision examples.** Depends
   on its merged revision. Map actual commands, IDs, error cases and tests
   to the states below. Check append/remove, repeated flags, two albums,
   atomic reorder, restart, automatic numbering, archive/restore and derived
   counts. Record missing coverage or behavior as focused follow-ups. No
   owner choice is needed for the default cases.
2. **Establish logical identity and version preservation.** Depends on 1
   and G1 authorization. If needed, map existing files one-to-one to
   logical projects and carry forward existing membership IDs and order.
   Test old links, aliases and upgrade without row loss. Then persist user
   picks for current FLP per project, final export per project and album
   version per membership. Test switching one album independently. Manual
   same-song merges keep the current version's Board state and the chosen
   album version's rank. Unmerge restores exact prior state and order.
   Branches copy editable state including journal revisions, leaving observed
   history and file-specific export decisions with their source. Other-album
   flags follow Q4 above; selected-source availability follows Q3 above.
3. **Complete native archive, undo and audio reads.** Depends on 1–2 and
   export associations. Fill only missing behavior. Verify album and project
   archive independently across Board, Library and release reads. Undo
   removal restores rank. Re-read after stage, source, archive and audio
   changes without rewriting memberships. List all dated export candidates
   and review states. Test D7 off with no audio. Apply Q1–Q2 above for
   opt-in storage and blocking behavior.
4. **Carry Genre from the parser to project flags.** Parser evidence can
   start after 1. Project allocation depends on 2. First expose bounded,
   safe optional text from FLP event `0xCE` (206) through the versioned
   parser result and saved analysis. Cover Unicode, blank, absent, malformed,
   oversized and older snapshots without losing unrelated facts. Distinguish
   unknown analysis from a confirmed empty field. Then expose one or more
   manual Genre choices via the dropdown contract when absent. Preserve
   provenance separately from Tags. Test restart and rescan, never write
   to the FLP or infer from filename or BPM. Apply Q8 D13 precedence for
   conflicting values, not the extraction work.
5. **Connect full-store filtering.** Depends on 1–4. Resolve Album, Genre
   and Tags separately before lane and page limits. Test a match past card
   100, a song in two albums counted once, identical names across categories,
   empty selections and archived albums. AND across categories, selectable
   all/any within each, default all. Board, root-scoped Library and release
   project reads agree for the same scope. No new owner choice.
6. **Add plain release notes.** Depends on 1 and the RL-2b bound (Q7:
   20,000 UTF-16 units). Test empty, exact-limit, over-limit and multiline
   text across restart and restore. Updating release notes must leave every
   project note intact.
7. **Add owned covers.** Depends on 1, [image safety rules](../../../SECURITY.md#audio-and-artwork-decoding)
   and BR-3 asset backup. Use a native picker and bounded decoding. Copy
   into app storage, retain the old cover on failed replacement and remove
   only the selected reference. Test source deletion, shared images,
   advisory warnings and unsafe input. Verify a hashed asset manifest on
   restore into a fresh location. Missing images warn and use a placeholder
   without blocking database restore. Caching and confirmation wording
   follow Q5–Q6 above.
8. **Integrate and review the feature.** Depends on the affected native
   contracts, owner design review and applicable phase gates. Verify the
   seams below in the installed app, including Project Detail links in both
   directions, one-click Board editing and keyboard reorder, remove and undo.
   Use the feature checklist for owner review. No layout or client changes
   are part of this plan.

## Design session seams

These are capabilities and data needs. Bind them to the actual native
command names and versioned response envelopes from step 1.

- **List and read** by active/archive scope, search and release ID. Return
  stable IDs, title, kind, ordered tracks, totals, blockers and freshness.
  Distinguish full totals from a bounded result and preserve the index query.
- **Create, update, archive, restore and delete** by release ID where
  applicable. Distinguish deleting a release from removing a membership.
  Return authoritative changes or a safe error. Preserve edits on failure.
- **Add, remove, undo and reorder** by release, project and membership IDs.
  Return canonical positions and refreshed counts. Recover from stale order,
  duplicate submissions or a missing member without a partial reorder.
- **Project and track facts** include project link, album memberships,
  chosen version, version count, stage, archive, source availability,
  progress, audio state, effective audio rule and all blocking reasons.
  Current, final and album-version choices have different owners.
- **Extensions** include typed filter options and counts, manual genre
  assignment, bounded notes, cover pick/replace/remove, opaque preview
  reference, advisory findings and missing-asset warnings. Keep local
  paths and raw decoder errors out of client payloads.

| State to distinguish | Example and expected result |
| --- | --- |
| Empty index | Successful unfiltered read with no releases. No album summary exists. |
| Zero tracks | A saved draft has no memberships. Not ready. |
| All archived | Two memberships, both archived. Keep both positions. No active tracks, not ready. |
| Not ready | One ready, one in Mix with a missing source. 1/2 active, both blockers on the second track. |
| Ready | Two available Finalized tracks plus one archived. 2/2 active, 1 archived. Audio optional by default. |
| Other read and write states | No matches, archived album, loading, bounded, stale, offline, unavailable, failed read, validation failure, failed save and retry. Never substitute zero counts for an error. |

## Feature acceptance

- [ ] One song belongs to two releases with independent order and version
      choices. Flag edits, reorder, undo, grouping and both archive operations
      survive restart and backup/restore without losing project or export data.
- [ ] Native tests and installed reads agree on every state above, including
      a renamed Finalized stage, a custom lookalike, source loss and recovery,
      mixed archives and the approved optional audio behavior.
- [ ] Genre provenance survives reanalysis. Combined filters give exact
      matching and unfiltered counts across read limits. Clearing restores
      totals. Board filters survive navigation and reset on restart.
- [ ] Release notes, owned covers and Project Detail links round-trip.
      Safe draft art works. Unsafe input and interrupted replacement preserve
      prior state. Missing restored assets produce a warning.
- [ ] Upgrades from supported schemas have pre-migration backups, failure
      rollback and fresh-location restore evidence. Document data and sync
      classification. No publishing, sync implementation or auto-grouping
      is implied.
- [ ] English copy, keyboard and focus recovery, reorder announcements,
      narrow views, text scaling, contrast, reduced motion, axe and installed
      screen-reader checks have evidence. Attach the decision outcomes,
      required checks on the final revisions and remaining deferrals to the
      [owner checkpoint](../../../DEVELOPMENT.md#phase-review-checkpoint).
