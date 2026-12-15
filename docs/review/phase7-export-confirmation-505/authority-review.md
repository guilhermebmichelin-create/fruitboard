# Phase 7 export confirmation and manual override native authority review

Status: **Issue #505 implementation for owner review; not merged, no Phase 7
acceptance claim.**
Date: 2026-12-15.
Issue: [#505](https://github.com/guilhermebmichelin-create/fruitboard/issues/505).
Entry gate: accepted media threat model
([README](../phase7-media-threat-model/README.md), SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`) with
amendments A1-A8.
Scope: the **third** Phase 7 slice only (confirmation, rejection, manual
association, authoritative manual override, replacement re-confirmation, and
read-only removal). Issues #506 (safe local media protocol/media-read grant),
issue #507 (player controls), and issue #508 (unavailable-file recovery)
remain separate follow-ups and are not implemented here. No playback, streaming, audio
content sniffing, audio writes, external-folder grants, artwork/tags, or
Phase 8+ work is included.

## Owner summary

Fruitboard can now ask the producer to explicitly confirm or reject a likely
export-to-project match instead of treating a suggestion as fact. Confirming,
rejecting, manually choosing an already-discovered export, re-confirming a
replaced file, or removing an association saves a local decision with a time
stamp and replayable provenance in one small database transaction. Rescans,
restarts, and matcher recomputation never overwrite a manual decision, and a
rejected match stays rejected without asking again. Manual association only
chooses from exports already found inside an enabled project folder using
opaque IDs and a display fingerprint; there is no path box, folder search, or
external-folder picker. Removing an association deletes only the association
record, never the audio. If a confirmed file is replaced at the same path with
a different identity/fingerprint, the old decision and history stay visible,
the old and new fingerprints are shown, and the replacement cannot be played
until the producer explicitly re-confirms it. Nothing in this slice plays,
streams, moves, renames, copies, or deletes audio; the player/protocol remain
later slices.

## Delivered boundary and files

- `crates/storage-sqlite/migrations/022_export_association_confirmation.sql`:
  forward migration adding `origin`, bounded deterministic
  `manual_provenance_json`, and nullable `replaces_association_id` to
  `export_association`; backfills provenance for any legacy manual rows; adds
  immutable `export_association_decision` history and `export_replacement`
  lineage storing previous/replacement fingerprints and identity-changed state.
  Numbered 022 after live `origin/main` held 001-021 following #515 and open
  PRs #516-#521 claimed no migration when prepared on 2026-12-15.
- `crates/storage-sqlite/src/exports.rs`: adds path-free SHA-256 source
  fingerprint (`fruitboard-export-source-fingerprint-v1`) to candidate read
  pages and records replacement lineage during authoritative enumeration when
  an active locator's identity/size/mtime changes (retiring the old location and
  preserving old asset/location history).
- `crates/storage-sqlite/src/associations.rs` and wiring in `lib.rs`:
  explicit `set_export_association_decision`/`confirm_export_association`/
  `reject_export_association`, `associate_export_manually`,
  `reconfirm_replaced_export`, `remove_export_association`, immutable
  `list_export_association_decisions`, project-filtered association pages, and
  extended path-free summary with suggestion provenance, manual provenance,
  replacement fingerprints, fixed playback gate, and fingerprint. All writes
  use one short transaction; repeated identical decisions are idempotent;
  confirmed/rejected overrides append history; manual association validates an
  existing project plus an active `present` candidate location in an enabled
  qualified local-NTFS root with expected fingerprint; reconfirmation validates
  the old confirmed association, recorded replacement lineage, active present
  replacement candidate, and both fingerprints while leaving old history
  untouched.
- `apps/desktop/src-tauri/src/foundation/media_associations.rs`: adds strict
  schema-version-1 commands `confirm_export_association`,
  `reject_export_association`, `associate_export_manually`,
  `reconfirm_replaced_export`, and `remove_export_association`; extends
  `list_export_associations` with optional `projectFileId`; rejects paths,
  locators, filenames, scores, evidence, malformed IDs/fingerprints, extended
  fields, and oversized bodies before service/database work; maps failures to
  fixed error/diagnostic codes (`export_association_not_found`,
  `export_association_conflict`, existing cursor/busy/storage codes); logs only
  fixed operation/diagnostic codes.
- `apps/desktop/src-tauri/src/foundation/errors.rs`,
  `permissions/media-associations.toml`, `capabilities/main.json`,
  `tests/desktop-boundary.test.mjs`: adds only the five
  specific confirmation/override permission entries and fixed diagnostics. The
  capability test asserts no playback/media-protocol/audio-write/rename/move/
  copy/delete/transcode/grant permission, no asset protocol, no `media-src`,
  and no `dangerouslySetInnerHTML`/HTML injection in shared export UI files.
- `apps/client/src/exports/`: strict parser/contracts
  (`contracts.ts`), Tauri adapter wrapper (`native.ts` plus
  `platform/tauri.ts`), in-memory fake (`fake.ts`), and the accessible
  `ExportAssociationsPanel.tsx`; integrated as the Exports section in
  `apps/client/src/project-detail/ProjectDetailPage.tsx` and wired through
  `router.tsx`, `StartupRouter.tsx`, `mount.tsx`, and `entries/desktop.tsx`.
- `apps/client/src/styles.css`: Exports section styles use only shared semantic
  tokens, rem/flexible wrapping, 48px touch heights, narrow stacking at 48rem,
  and no component-local colors or animation.
- `docs/review/phase7-export-confirmation-505/README.md` defines the user goal,
  information hierarchy, low-fidelity layout, populated/loading/empty/error/
  offline/picker/replacement states, narrow/large-text behavior, theme
  consistency, and accessibility rules before implementation. This review maps
  the native controls; `DATA_MODEL.md`, `SECURITY.md`, and `ARCHITECTURE.md`
  record the delivered schema and controls.

## Threat-model and amendment mapping

| Requirement                                                        | Delivered control and evidence                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                   |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Authoritative manual state, provenance, replay (T-11/B2)           | Distinct `suggested`/`confirmed`/`rejected` states, origin, deterministic versioned `manual_provenance_json` (`provenanceVersion: 1`, fixed source/action/state/origin codes, prior suggestion metadata/evidence SHA-256, timestamp, replacement link), and immutable decision history revisions are written in one short transaction. Confirm/reject/override/manual/reconfirmation are idempotent for identical repeats; overrides append history. Tests cover idempotency, deterministic replay across two prepared databases, restart persistence, rescans, missing files, and algorithm-version changes (`v1`->`v2`) preserving manual rows byte-identically.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Rejection memory (T-11)                                            | Rejected rows remain authoritative and are never overwritten or recreated as suggestions; recomputation skips any non-suggested row. UI moves rejected rows to "Rejected - not suggested again" with no confirm action. Tests cover repeat reject idempotency, recomputation/rescan preservation, and absence of confirm action for rejected rows.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| Explicit user action only, no auto-confirm/play (A8/T-09/T-11)     | Every confirm/reject/manual-associate/replacement-reconfirm/remove is an explicit button click/keyboard activation through `onClick`; no `onFocus`/`autoFocus`, no confirmation in effects, and no automatic recompute on render/focus/selection. "Find likely matches" is an explicit button that only writes suggestions. No `<audio>`, `new Audio`, media source, or media capability exists anywhere in this slice. Client tests focus controls without activation, fire focus events, rerender/refresh, and assert zero confirm/reject/manual/reconfirm calls until explicit activation.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| Eligible choices only; no path authority (A1/A7/T-01/T-08)         | `associate_export_manually` accepts only opaque project ID, opaque exported-audio ID, and displayed 64-hex fingerprint; storage validates an existing project and candidate with active `present` location in an enabled qualified local-NTFS root and matching fingerprint. No path, locator, filename, extension, external-folder, or directory-search input exists; UI lists only enumerated candidates of the project root via opaque IDs in a native `<select>` and has no text/path input or file picker. Desktop tests reject path-like IDs/paths/extra fields before I/O and assert sentinel outside bytes unchanged; storage tests reject stale fingerprints, unknown project/audio, path-like IDs, missing/retired candidates, disabled roots, and mutation attempts without partial writes. FLP sample references cannot create suggestions/confirmations: planted saved-sample metadata yields zero suggestions/probes and a genuine candidate remains only `suggested` until explicit confirmation.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Read-only removal; audio preservation (T-08/T-12/A3)               | No audio write/rename/move/copy/delete/transcode command or permission exists; capability test rejects those. `remove_export_association` deletes only the association row/decision state (history cascades with the association); `exported_audio`, `export_location`, roots, and sentinel audio bytes remain. Tests assert synthetic sentinel byte/hash equality before/after confirm/reject/manual/reconfirm/remove and retain retired/historical asset/location rows.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |
| Suggestion presentation and safe rendering (T-01/T-07/T-09)        | Suggestions are labelled "Likely match" with rule version, fixed-code evidence clauses and weights, ambiguity notice, unreviewed stem/sample-like heuristic notice, and never a bare score; manual rows carry explicit provenance instead of fabricated suggestion evidence. Filenames, labels, evidence, provenance, and errors render as React text with `<bdi>` and `channelLabel` control/bidi escaping; no `dangerouslySetInnerHTML`, `innerHTML`, HTML/URL construction, `eval`, or metadata-derived link/image/source exists. Component tests inject `<img>/<script>/<b>` filename/evidence strings and a bidi control, verify literal text with zero created elements/links/src attributes. Fixed English-only copy, no emojis.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| Replacement history and explicit re-confirmation (A3/T-05/T-10)    | Enumeration records `export_replacement` with stored previous/replacement path-free SHA-256 fingerprints and identity-changed flag when a same-locator replacement is observed. Old asset/location/association/manual decision/history remain intact. Replacement chains (`A -> B -> C`) are walked transitively with bounded 64-link traversal and fail-closed cycle/fingerprint-mismatch checks: read summaries bind pending re-confirmation and changed identity/fingerprint (anchor's identity/fingerprint vs terminal replacement) to the nearest valid confirmed ancestor, so `A`'s warning targets active `C` instead of retired `B`; a validly re-confirmed intermediate becomes the anchor for the next replacement. Re-confirmation requires the last valid confirmed ancestor and a non-superseded terminal active present candidate, rejects pending/superseded intermediates as target or anchor, records `replaces_association_id` plus the ancestor's and terminal replacement's fingerprints in provenance, and leaves the old row unchanged. Common confirmation/manual association of a replacement suggestion does not link/reconfirm and keeps pending state/non-current gate; read paths count only a confirmed row whose provenance is linked `replacement_reconfirm` with matching ancestor/new fingerprints. Tests cover different-identity and same-identity/changed-fingerprint replacement, wrong fingerprints, historical preservation, idempotent repeat, the confirmed -> replacement -> recompute -> common-confirm regression, and A -> B -> C double-replacement chains (including pending-intermediate rejection and valid-intermediate anchor) in storage, native commands, and client panel. |
| Persistence, migration, backup/recovery, restart (T-10/T-11)       | Migration 022 forward-adds columns/tables with pre-migration backup; a failing probe appended to real 022 SQL rolls schema/ledger/version back to 21 with no new tables; v21 fixture with legacy manual row upgrades and backfills deterministic provenance; backup and `recover_to` preserve decisions/history; reopen/restart preserves rows and provenance. Existing every-version fixture upgrade matrix now covers v0..v22.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| Strict contracts, privacy, path-free decision payload (B4/B6/T-07) | New commands use strict schema-version-1 `deny_unknown_fields` shapes with bounded opaque IDs/fingerprints and reject malformed/extended/oversized requests before database work; fixed error/diagnostic codes only. Logs tests assert fixed operations/diagnostics with no filenames, paths, evidence, or fingerprints. Read pages contain no locator/root/folder/path; fingerprint is an opaque SHA-256 of stored identity/size/mtime, not a filesystem locator. Path- or token-bearing types have no `Debug`/`Serialize`; the future Phase 11 projection remains exactly three keys (`decisionId`, `state`, `decidedAtMs`) with tests asserting no labels, paths, evidence, fingerprints, algorithm versions, or suggestions.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| A8 scope-appropriate validation                                    | No playback protocol, media-read grant, capability mint, or player exists. UI tests cover populated/loading/empty/error/offline/picker states, keyboard activation, accessible names, focus restoration, live announcements, axe checks (jsdom, contrast disabled as existing tests do), hostile text, and narrow/theme-token CSS policy. No installed playback/malformed-audio evidence is claimed for this slice; that remains #506/#507 and Phase 7 exit.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Platform boundary                                                  | Windows path/identity rules remain authoritative through existing stored locator/identity/fingerprint semantics; new logic is portable and tested portably, but no macOS/Linux qualification is claimed.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |

## Deterministic provenance and decision semantics

- `provenanceVersion: 1`, `source: "explicit_user_action"`, `action`
  (`confirm`/`reject`/`manual_associate`/`replacement_reconfirm`),
  `decisionState`, optional previous state/origin/score/algorithm version/
  evidence SHA-256 (captured only for suggestion-derived rows), `decidedAtMs`,
  and optional `replacesAssociationId`. Keys with no value are omitted, so
  serialization is stable and replayable.
- Manual-origin rows (manual association/replacement confirmation without a
  prior suggestion) store bounded manual evidence JSON with fixed rule version
  (`manual-association-v1` or `replacement-reconfirmation-v1`) and
  `requiresExplicitConfirmation: true`; their read model has `suggestion: null`
  and exposes manual provenance instead of fabricating a matcher score.
- Repeated identical confirm/reject/reconfirm/associate calls return the rows
  unchanged (same timestamp/provenance/history length) at any later clock.
  Confirmed<->rejected overrides append the next immutable history revision and
  preserve the original suggestion evidence/algorithm version.
- Decision history is bounded to 100 revisions per association (conflict fixed
  outcome beyond bound); page reads are bounded to 50 default / 100 maximum;
  decision records are bounded to 4096-byte provenance JSON and fixed fields.
- Replacement chains are bounded to 64 links; traversal detects cycles and
  validates each stored fingerprint against the corresponding stored asset
  location fingerprint before resolving the last valid confirmed ancestor or
  terminal replacement. Intermediate common confirmations are skipped as
  anchors; re-confirming a superseded target or a still-pending intermediate
  anchor returns the fixed conflict code.

## Limits and measurement evidence (separate)

Local Windows observations only; correctness evidence, not performance budgets:

- `cargo test -p fruitboard-storage --locked` - 163 passed, 0 failed (includes
  11 new association/replacement/chain/migration tests).
- `cargo test -p fruitboard-desktop --features export-matcher --locked` - 72
  passed, 0 failed (includes strict request, disabled-feature, enabled
  end-to-end decision/replacement/chain removal, and busy/cursor tests).
- Client and policy checks are recorded in the final handoff below.

No audio/decode/stream limits or macOS/Linux qualification are claimed.

## Explicit limitations and scope questions

- No playback protocol, player, media-read grant, content sniffing, duration/
  metadata extraction, hashing of audio content, audio writing, external
  folders, artwork/tags, unavailable-recovery UI, or Phase 8+ behavior.
- `confirmed_current` is an association decision gate only; #506 must still
  require explicit root media-read authority, held-handle read-sharing
  authorization, hardlink/content checks, and short-lived session tokens before
  any bytes are served. In-place edits preserving identity/size/mtime remain a
  documented bounded-freshness limitation.
- The threat model does not settle whether manual association should be limited
  to the project file's own root or may select an enumerated candidate from any
  enabled qualified root. This slice permits any enabled qualified local-NTFS
  root's active present candidate in storage (matching the cross-root
  suggestion evidence model), while the Project Detail picker enumerates only
  the current project location's root. No external-folder grant or path entry
  is possible either way.
- The threat model says removal deletes only the association row/decision state
  while rejection memory must be preserved. Explicit removal of a rejected row
  therefore clears that decision (an explicit user action); ordinary rejection
  never removes or overwrites memory. If a later product wants removal to keep
  a tombstone/rejection, that is a follow-up decision.
- The current accessible shell exposes the shared light enclosure theme and
  role-based typography tokens via `packages/ui/src/tokens.css` after #517 and
  #525; there is no separate dark-theme toggle to test. The Exports stylesheet
  uses only shared semantic and typography role tokens (verified by test) and
  no component-local colors or raw typography values, so it follows the shell's
  theme and any further shared token updates. No screenshot or installed
  playback evidence is claimed; component/axe/css policies are the
  scope-appropriate evidence for this metadata/decision slice.

## Checks and handoff

Local checks on this implementation head (2026-12-15, Windows host):

- `cargo fmt --all -- --check`: passed.
- `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`:
  passed.
- `cargo clippy -p fruitboard-desktop --features export-matcher --all-targets
--locked --offline -- -D warnings`: passed.
- `cargo test --workspace --locked --offline`: passed (storage unified-feature
  suite 222 passed, 2 ignored; all other workspace crates passed).
- `cargo test -p fruitboard-storage --locked --offline`: 163 passed, 0 failed
  (includes 11 new association/replacement/chain/migration tests).
- `cargo test -p fruitboard-storage --features parser-metadata --locked
--offline`: 198 passed, 1 ignored (existing host-gated fixture).
- `cargo test -p fruitboard-desktop --features export-matcher --locked
--offline`: 72 passed, 0 failed.
- `cargo test -p fruitboard-desktop --features media-enumeration --locked
--offline`: 69 passed, 0 failed.
- `node --test "tests/*.test.mjs"`: 231 tests, 230 passed, 1 skipped (existing
  non-Windows FIFO skip), 0 failed, including capability/CSP/boundary tests.
- `pnpm privacy:check`: passed (995 files); `pnpm lint:docs`,
  `pnpm lint:scripts` (52 files), and Prettier check passed.
- `pnpm --recursive --if-present lint` and `typecheck`: passed.
- `pnpm --filter @fruitboard/client exec vitest run`: 53 files / 684 tests
  passed.
- `pnpm --filter @fruitboard/client build`: production bundle passed.
- `pnpm --filter @fruitboard/client lint` and `typecheck`: passed.
- After rebasing onto #525 (`aa82b2a`), conflicted Project Detail section
  headings and Exports stylesheet tokens were aligned to Step 2 lowercase
  headings and role-based typography tokens; policy tests, client
  lint/typecheck, vitest (53 files / 684 tests), build, docs/script lint,
  privacy, and Prettier were rerun on the rebased head. Rust sources were
  unchanged by the rebase, so the Rust checks above still apply.
- `pnpm verify:toolchains` / full `pnpm check` is blocked on this host (Node
  26.4.0 instead of pinned 24.20.0; uv absent/no local `.venv`), so individual
  lanes were run and final-head CI remains authoritative. Required final-head
  CI includes `docs-policy`, `client`, `rust-portable`, `migration`,
  `windows-foundation`, `security`, `windows-packaging-smoke`,
  `enumeration-windows`, `filesystem-watcher-windows`, and
  `scan-execution-windows` (plus `flp-parser-portable`). Pending checks are
  not presented as passing evidence.

Cache/handoff: sequential incremental Cargo checks/tests used the existing
warm task-local temporary validation cache outside the repository, owned by
this task for the duration of the run; no hardlinks were created into retained
evidence and no cleanup/deletion was performed. The read-only preflight passed
capacity at start (about 30.99 GiB free, estimate 0.25 GiB, remaining 30.74 GiB
above the 30 GiB reserve) but reported the cache's pre-existing Cargo hardlink
aliases as not isolated, matching the prior handoff's known host limitation.
The cache grew from about 8.48 GiB to about 14.18 GiB during verification; C:
measured about 30.95 GiB free at handoff (just above the 30 GiB procedural
reserve). No user data, evidence, or other worktree caches were deleted.
Reclaiming verified obsolete intermediates from completed worktrees is a
separate owner-authorized cleanup step. Node on this host is 26.4.0 instead of pinned
24.20.0, so `pnpm check` toolchain verification is blocked locally and
individual lanes were run; final-head CI is authoritative.
