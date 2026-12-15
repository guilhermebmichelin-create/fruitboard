# Phase 7 export confirmation and manual override (issue #505)

Status: **Implementation design and delivered behavior; awaiting owner review.**
Date: 2026-12-15.
Issue: [#505](https://github.com/guilhermebmichelin-create/fruitboard/issues/505).
Entry gate: accepted media threat model
([README](../phase7-media-threat-model/README.md), SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`)
with amendments A1, A3, A7, and A8 applied. Scope: the **third** Phase 7 slice
only (explicit association confirmation, rejection, manual association,
authoritative override, replacement re-confirmation, and read-only removal).
No playback, streaming protocol, player controls, content sniffing, audio
writes, external-folder grants, artwork/tags, or Phase 8+ work is included.
The native authority review is in [authority-review.md](authority-review.md).

## 1. User goal

A producer needs to turn a matcher suggestion into an explicit, durable
decision about which audio export belongs to a project without accidentally
playing, moving, renaming, copying, replacing, or deleting any audio file. A
suggestion must never look like a fact or confirm itself. A manual decision
must survive rescans, restarts, matcher recomputation, and algorithm-version
changes. A rejected suggestion must stop asking. If a previously confirmed
export is replaced at the same location by a different file identity or
fingerprint, the historical association and manual decision stay visible, the
changed identity/fingerprint is shown, and the replacement cannot be played
until the producer explicitly re-confirms it.

## 2. Information hierarchy

The Exports section lives in Project Detail after Dependencies and before
Tasks. It is scoped to the current project file and its display filename.

1. **Section heading and rule copy.** "Exports" with a count of associated
   exports. One sentence states that association decisions are saved locally
   and that Fruitboard does not play, move, rename, copy, or delete audio files
   in this slice.
2. **Explicit suggestion refresh.** "Find likely matches" is a button, never
   automatic on render, focus, selection, scan completion, or refresh. It only
   runs the suggestion-only matcher; it cannot confirm, reject, or play.
3. **Needs attention first.**
   - Replacement re-confirmation cards for confirmed associations whose stored
     file was replaced with a changed identity/fingerprint.
   - Likely suggestions in review order, labelled "Likely match", not a bare
     score. Each shows the rule/algorithm version, bounded evidence clauses,
     ambiguity notice when present, and any stem/sample-like unreviewed name
     heuristic warning. Actions are `Confirm association` and
     `Reject association`, each naming the export in its accessible name.
4. **Confirmed associations.** Filename in `<bdi>`, state "Confirmed", manual
   decision time and action, origin (`Suggested` vs `Manual association` vs
   `Replacement re-confirmation`), optional link to the replaced association,
   and `Remove association`. Removal states clearly that only the association
   record is removed and the audio file is not changed.
5. **Manual association.** "Associate an export manually" opens an inline
   picker only on explicit click. The picker lists already-enumerated
   candidates inside the project's enabled project folder using opaque IDs and
   fingerprints. There is no path field, folder browser, directory search, or
   external-folder selection. Selecting a candidate and activating `Associate
selected export` is two explicit user actions. Every candidate is labelled
   unreviewed; name-based heuristics cannot reliably classify stems or samples.
6. **Rejected and historical associations.** Rejected rows remain visible in a
   muted "Rejected - not suggested again" group with decision provenance and
   optional removal. Missing/retired historical associations stay visible with
   their decision and replacement lineage; they are never deleted by scan or
   replacement. No confirm action is nagged on rejected rows.

## 3. Low-fidelity layout

```text
+-- Exports --------------------------------------------- 3 decisions --+
| Association records are local. Fruitboard does not play, modify, or  |
| delete audio files here. Suggestions are likely matches only.        |
| [Find likely matches]                                                |
|                                                                      |
| REPLACEMENT RECONFIRMATION REQUIRED                                  |
| Song.wav  [historically confirmed 16:07 UTC]                         |
| Changed file identity/fingerprint before replay:                    |
| Previous fingerprint  a1b2c3d4e5f6...  ->  Replacement 9f8e7d6c5b4a...|
| Replacement file: Song.wav (active)   [Re-confirm replacement]       |
| The old association and manual decision stay in history.             |
|                                                                      |
| LIKELY MATCHES (1 suggestion)                                        |
| Song.wav  <-  Song.flp   [Likely match]   rule export-match-v1       |
| Evidence: normalized stem exact (+100), same folder (+20)             |
| Name heuristic: unclassified                                         |
| [Confirm association Song.wav]  [Reject association Song.wav]       |
|                                                                      |
| CONFIRMED (1)                                                        |
| Song.wav  [Confirmed]  Manual confirm at 16:07 UTC                   |
| [Remove association Song.wav]                                        |
|                                                                      |
| MANUAL ASSOCIATION                                                   |
| [Associate an export manually]                                       |
| (opened)  Export candidate: [ Song.wav (WAV, present) v ]            |
|           [Associate selected export]  [Cancel]                      |
|           Only exports already found inside this enabled folder are  |
|           listed. No folder path can be typed or browsed here.       |
|                                                                      |
| REJECTED - NOT SUGGESTED AGAIN (1)                                   |
| Song.flac [Rejected] Manual reject at 16:07 UTC  [Remove association] |
+----------------------------------------------------------------------+
```

At narrow widths the section is one column: headings and badges wrap, buttons
stack and remain at least 48px touch height, filenames and evidence wrap in
`<bdi>` without page-width scrolling, and long fingerprints wrap in a
breakable monospace block. At 200% text no fixed-height labels or clipped
single-line controls are used; text grows the layout. Motion is limited to
existing focus/status transitions and respects `prefers-reduced-motion`.
The current shell exposes the shared light enclosure theme and role-based
typography tokens via `packages/ui/src/tokens.css` (Steps 1-2, #517 and #525);
this section consumes only shared semantic and typography role tokens
(surface, text, muted, accent, warning, danger, border, focus, spacing, type)
so it stays consistent with the shell without component-local color values or
raw typography values and follows any further shared token updates.

## 4. States

| State                       | Content and behavior                                                                                                                                                                                                                                                                                                                                         |
| --------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Loading                     | `aria-busy="true"` region with heading and `Loading export associations...` polite status; no actions are focusable or auto-triggered.                                                                                                                                                                                                                       |
| Populated                   | Sections above; confirmed first for action, then likely suggestions, then manual association, then rejected/historical. Announcements are concise and committed only after a successful write.                                                                                                                                                               |
| Empty                       | `No export associations yet` with hint to find likely matches or associate an export manually; no false confirmation count.                                                                                                                                                                                                                                  |
| Error                       | Fixed alert copy `Export associations could not be read. Try again.` with a `Try again` button. A failed write keeps existing rows and shows fixed action copy. No raw OS/SQL/error text.                                                                                                                                                                    |
| Offline/unavailable         | When the adapter reports `unavailable`, show `Export associations are offline or unavailable in this build. Saved decisions were not changed.` with retry. A candidate with non-present presence is shown as unavailable/offline and cannot be associated.                                                                                                   |
| Suggestion review           | Explicit `Find likely matches`; likely badge, evidence clauses, rule version, ambiguity/name-heuristic notes; explicit confirm/reject buttons only.                                                                                                                                                                                                          |
| Confirmation                | Updates the row to Confirmed with decision timestamp and provenance; focus returns to the confirmed row's remove control (or section heading if absent); polite announcement.                                                                                                                                                                                |
| Rejection                   | Updates the row to Rejected with provenance/history; the row moves to the rejected group and is not suggested again; no re-confirmation nag.                                                                                                                                                                                                                 |
| Manual association          | Inline picker with loading/empty/error/offline states of its own; candidate selection uses opaque IDs/fingerprints only; explicit associate action; no directory search or path entry.                                                                                                                                                                       |
| Replacement re-confirmation | Warning card displays previous and replacement fingerprints, identity-changed status, output filename, and `Re-confirm replacement`; the left navigation/back behavior does not trigger it. After explicit re-confirmation, new association is confirmed while old confirmed association, manual decision, asset/location rows, and detached history remain. |
| Removal                     | Explicit `Remove association` with read-only copy; deletes only association/decision state, never the audio asset/location or file; focus restores to section heading or adjacent row control.                                                                                                                                                               |

## 5. Safe rendering and accessibility

- Every filename, evidence label, error, provenance/fingerprint value, and
  candidate label is rendered as React text inside `<bdi>`; control/bidi
  characters are escaped with the existing `channelLabel` helper. No
  `dangerouslySetInnerHTML`, HTML string construction, or URL construction from
  media metadata exists.
- Fixed English-only copy; no emoji.
- Controls have unique accessible names including the affected export filename
  where repeated rows appear; state is exposed through text plus
  `aria-pressed`/`aria-current` only where appropriate. Buttons never act on
  focus; only click/keyboard activation (Enter/Space) invokes a command.
- Focus order follows the DOM: refresh, replacement/warning actions, suggestion
  actions, confirmed remove, manual associate toggle, picker controls, rejected
  remove. After an async write, focus is restored with `useFocusAfterCommit` to
  a deterministic surviving control or the section heading. Late responses are
  fenced by request sequence and component disposal.
- Live regions: polite status for loading/announcements, alert for errors.
- `axe` checks cover populated/loading/empty/error/offline/narrow/drawer states
  and every button is keyboard reachable and operable.
- This slice never renders `<audio>`, never attaches a media source, never
  constructs a media URL, and never auto-plays on match/confirm/refresh/focus/
  selection.

## 6. Data, migration, and recovery definition

- Migration 022 extends `export_association` with origin/provenance/replacement
  link, adds immutable `export_association_decision` history, and adds
  `export_replacement` lineage with stored path-free previous/replacement
  fingerprints. Forward-only with pre-migration backup, rollback-on-SQL-failure
  test, backup/recovery test, and restart persistence test.
- Manual decisions are written in one short transaction with a timestamp and a
  deterministic versioned provenance payload (`provenanceVersion: 1`) plus
  history revision; recomputation updates only `suggested` rows and never
  overwrites manual confirmed/rejected rows.
- Removing an association deletes only the association row and its decision
  state; stored assets/locations and audio bytes hashes stay unchanged.
- The future sync projection remains exactly `decisionId`, `state`,
  `decidedAtMs`; no paths, filenames, labels, fingerprints, raw evidence,
  tokens, or audio.
