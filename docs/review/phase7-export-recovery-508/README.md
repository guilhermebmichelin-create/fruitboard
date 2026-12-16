# Phase 7 unavailable-file recovery for audio exports (issue #508)

Status: **Design recorded before implementation; implementation in this pull
request.**
Date: 2026-12-16.
Issue: [#508](https://github.com/guilhermebmichelin-create/fruitboard/issues/508).
Entry gate: accepted media threat model
([README](../phase7-media-threat-model/README.md), SHA-256
`DEA16CEF54F5E86CCD7F283FB7E2531AF543B81539262AD390AC6D2D7DF6C6CB`)
with amendments A1, A3, and A8 applied. Scope: the **sixth** Phase 7 slice
only (reversible export presence, authorized re-observation/recovery,
changed-identity handling for unavailable files, and the recovery states in
the existing exports UI). Player controls belong to the parallel player
slice (#507) and are not changed here. No audio writes, filesystem search,
external folders, arbitrary replacement paths, protocol/CSP redesign,
artwork/tags, or Phase 8+ work is included. The native authority review is
in [authority-review.md](authority-review.md).

## 1. User goal

A producer's confirmed audio export disappears, goes offline, loses access,
or is replaced at the same location. The producer needs to know, honestly
and in plain words, what Fruitboard last observed about that file, to keep
every association and manual decision exactly as it was, and to recover
when the file is available again — without Fruitboard searching the
computer for a look-alike, asking for a replacement path, deleting
anything, or silently playing a different file. If the file at the same
location is a different file (changed identity/fingerprint), the producer
must see that change and explicitly re-confirm before any replay, while
the historical association and decision stay visible.

## 2. Information hierarchy

The Exports section keeps its existing order in Project Detail. This slice
changes only how per-export presence is shown on the association cards and
adds one authorized recovery action. The `<audio>` element, Play/Stop
controls, and playback sessions are owned by the player slice and are not
touched.

1. **Section heading and rule copy (unchanged).** Association records are
   local; Fruitboard never modifies, moves, renames, copies, or deletes
   audio files.
2. **Confirmed associations.** Each confirmed card already shows the
   playback-gate badge. It now also shows the stored presence as its own
   meta item — `Present`, `Missing`, `Offline`, or `Access denied` — with
   the time the current presence began when it is not `Present`. A
   non-present confirmed export shows a short fixed note (section 4) and a
   **Check again** button beside `Remove association`. Check again asks
   the native host to re-observe exports inside this project's already
   enabled, qualified folder only. It never searches anywhere else and
   offers no path field or folder picker.
3. **Replacement re-confirmation (existing card, existing copy).** Changed
   identity/fingerprint is already shown before replay and already
   requires explicit re-confirmation. When the replacement file itself is
   not present, its card now also offers **Check again** with the same
   meaning, so a restored replacement can be re-confirmed after a refresh.
4. **Likely suggestions.** Suggestions keep their presence meta and their
   not-present note. A non-present suggestion also gains **Check again**
   so its availability can be refreshed before any confirm decision; the
   confirm button stays disabled until the file is present again.
5. **Manual association (unchanged).** The picker still lists only
   already-enumerated candidates inside the enabled folder, labelled with
   presence. No recovery action is added inside the picker.
6. **Rejected and historical associations (unchanged).** Historical rows
   keep their decision provenance and replacement lineage. They offer no
   recovery action: recovery acts on the live subject or replacement, and
   history is never rewritten.

## 3. Low-fidelity layout

```text
+-- Exports --------------------------------------------- 3 decisions --+
| Association records are local. Fruitboard never modifies, moves,      |
| renames, copies, or deletes audio files.                              |
| [Find likely matches]                                                 |
|                                                                      |
| CONFIRMED (1)                                                        |
| Song.wav  [Confirmed]  Manual confirm at 16:07 UTC                    |
| Missing since 09:41 UTC                                               |
| This export is missing. Your confirmed association and decision       |
| are kept. Fruitboard does not search for it elsewhere.                |
| [Check again]  [Remove association]                                   |
|                                                                      |
| REPLACEMENT RECONFIRMATION REQUIRED                                  |
| Song.wav  [historically confirmed 16:07 UTC]                         |
| File identity changed at 10:02 UTC                                    |
| Previous fingerprint  a1b2c3d4e5f6...  ->  Replacement 9f8e7d6c5b4a...|
| Replacement file: Song.wav | WAV | Offline                             |
| [Check again]  [Re-confirm replacement]                               |
+----------------------------------------------------------------------+
```

At narrow widths the existing one-column stacking applies: meta lines,
notes, and actions wrap, buttons keep their touch size and stack
full-width, and filenames/evidence wrap in `<bdi>` without page-width
scrolling. At 200% text the layout grows; no fixed-height labels are used.
No animation is added, so reduced-motion behavior is unchanged.

## 4. States and fixed copy

Panel-level states (loading, empty, error, offline/unavailable build) are
unchanged. Per-export presence copy is fixed English, rendered as bounded
text, and always matches the stored presence value:

- **`present` (label `Present`).** No recovery note. Existing actions only.
- **`missing` (label `Missing`).** Note: "This export is missing. Your
  confirmed association and decision are kept. Fruitboard does not search
  for it elsewhere. Use Check again after the file is back in this folder."
  Action: `Check again`.
- **`offline` (label `Offline`).** Note: "This export is offline or
  unavailable right now. Your confirmed association and decision are
  kept." Action: `Check again`.
- **`permission_denied` (label `Access denied`).** Note: "Access to this
  export was denied at the last check. Your confirmed association and
  decision are kept. Check the folder access in Preferences, then use
  Check again." Action: `Check again`.
- **Changed (replacement pending).** Existing card with previous/
  replacement fingerprint and identity copy. Action: existing
  `Re-confirm replacement`; `Check again` only when the replacement
  itself is not present.
- **Recovered (transient).** Polite announcement only: "Song.wav is
  present again. Your association is unchanged." (one export) or "N
  exports are present again. Your associations are unchanged." (several).
  No action; the card returns to its normal present-state actions.

Check again behavior:

- Activation is click/keyboard only — never on render, focus, selection,
  or refresh. While a check runs, card actions are disabled and a polite
  announcement says the folder is being checked again and that
  associations are kept.
- The check re-observes exports inside the project's enabled, qualified
  folder through the existing enumeration authority. It is not a
  filesystem search, and no outcome deletes an exported-audio row, an
  association row, or a manual decision.
- Still-unavailable results announce fixed copy naming the presence:
  `Song.wav is still missing. Your association and decision are kept.`
  (and the offline / access-denied equivalents). A busy or failed check
  announces fixed retryable copy and changes nothing.
- After any completed check the section refreshes from the read model, so
  labels always match stored presence. Focus returns to the invoking
  button if it still exists; when recovery removes the button, focus
  moves to that export's card heading (programmatically focusable, not in
  the tab order); if the card leaves the actionable group, focus moves to
  the section heading. This follows the existing focus-restoration
  pattern used by confirm/reject/remove.

## 5. Safe rendering and accessibility

- Filenames, fingerprints, timestamps, evidence, and errors are React
  text inside `<bdi>` with the existing control/bidi escaping. No HTML or
  URL is constructed from media metadata; no filesystem locator is ever
  shown. Display labels stay distinct from private locators.
- Every recovery control has an accessible name including the export
  filename (for example `Check again for Song.wav in this folder`).
  Presence is exposed as text, never color alone. Buttons act only on
  click/Enter/Space, never on focus.
- Live regions keep the existing split: polite status for
  checking/recovered/still-unavailable announcements, alert for action
  errors. Focus order follows the DOM; there are no positive tabindex
  values.
- `axe` coverage extends to the new present/missing/offline/access-denied/
  recovered states at desktop and narrow widths, matching the existing
  panel test patterns. Keyboard operation, focus restoration, and
  announcements are tested with `userEvent`.
- Error and announcement copy is fixed. Raw OS errors, paths, filenames
  outside the approved display `<bdi>`, tokens, and media metadata never
  appear in error text, announcements beyond the approved display name,
  logs, or diagnostics.

## 6. Data, migration, and presence semantics

Migration **024** (`024_export_presence_since.sql`) adds
`export_location.presence_since_at_ms` (backfilled from `updated_at_ms`)
so every presence value carries the time it began. It is forward-only
inside the existing all-pending-in-one-transaction runner:
rollback-on-failure, pre-migration backup, and backup/recovery tests
follow the migration 020/022/023 pattern, and export/association/
decision rows are preserved byte-for-byte apart from the new column.
Presence details stay device-local; no syncable path or presence field is
created, and missing remains a reversible presence state, never a
deletion tombstone.

Presence transitions (the only writers are the export enumeration apply
and the unavailable-outcome stamp below, both inside one storage
transaction each):

- **Completed authoritative enumeration, file observed:** any presence
  becomes `present` (restored counted when previously non-present);
  association rows are never rewritten, so a confirmed association
  becomes playable again by itself.
- **Completed authoritative enumeration, file not observed:**
  `present`/`offline`/`permission_denied` become `missing`; already
  `missing` stays. Only a completed run of an enabled, available,
  qualified local-NTFS root may do this.
- **Enumeration outcome `Denied` (root-level):** `present` becomes
  `permission_denied`; `offline`/`permission_denied` reason updates are
  allowed; `missing` and retired/detached rows are untouched. Never
  marks anything missing.
- **Enumeration outcome `RootUnavailable`:** `present` becomes `offline`;
  reason updates as above; `missing` untouched. Never marks anything
  missing.
- **Partial, cancelled, resource-limit, sink-failed, invalid,
  unsupported, or stale-fenced runs:** no presence writes at all;
  committed presence, association, and decision rows untouched.

Every transition stamps `presence_since_at_ms`; re-observing an already
present file does not restamp it. The enumeration service captures the
root generation/configuration revision before traversal and the storage
transaction revalidates enabled/mode/generation/revision, so a run that
started before a root disable, removal, re-enable, or configuration
change is stale-fenced and writes nothing. Removing a root still only
detaches locations; removing an association still deletes only that
association row and its decision history, never the audio file.

Interpretation note: the issue requires both that denied/offline runs
never mark files missing and that `offline`/`permission_denied` be real,
written states. The table above is the reconciliation: run-level
denied/offline outcomes record *why* a file could not be checked
(`permission_denied`/`offline`) without claiming absence, while absence
(`missing`) still requires a completed authoritative enumeration.
Partial and cancelled runs record nothing, because they observed neither
the file nor why it was unreachable.

Changed identity is deliberately **not** a presence value. A same-path
replacement retires the old location, creates the replacement
asset/location, and records `export_replacement`; the old association's
derived gate requires explicit re-confirmation before replay while the
historical association, manual decision, and detached history remain
visible. This slice keeps that representation and verifies its recovery
edges; it does not add a competing persisted `changed` flag.

Restart persistence keeps presence and decisions, and never restores
playback: playback sessions and tokens stay ephemeral in native memory,
are never written to storage, and a restarted app starts with no session
attached to any export.

## 7. Freshness limits and residual risk (A3)

Playback provides bounded freshness checks, not an immutable snapshot.
The media protocol revalidates root/source identity, relative-locator
binding, reparse/offline/recall/Drive-virtual rules, and the size/mtime/
identity fingerprint at session creation and at bounded checkpoints
during streaming, and the protocol slice already stops with fixed
unavailable copy and revokes the session on a detected change. This
slice adds the storage-side truth that feeds those gates: a detected
replacement keeps the old association but blocks replay until explicit
re-confirmation, and a detected change always requires fresh
authorization before any new session.

Two residual risks are accepted and documented, consistent with the
protocol slice: (1) an in-place edit that keeps the same file identity
and is written between bounded checks (size/mtime unchanged, or Windows
delays the modification-time update until the writer closes) may be
undetectable until a later re-observation; (2) audio already buffered by
the WebView2 decoder may finish playing its buffered range after a
change is detected at the next checkpoint, because Fruitboard cannot
unbuffer the decoder. Neither risk permits silent re-confirmation: any
detected identity/fingerprint change still requires the explicit user
action above.

## 8. Privacy and logging

Recovery operations log fixed operation and diagnostic codes only.
Paths, filenames, locators, fingerprints used as capabilities, session
tokens, URL queries, range headers, raw OS errors, and media metadata
never enter logs, diagnostics, error responses, renderer storage, or
sync projections. Commands accept only opaque IDs and fingerprints. The
existing `SafeDiagnostic` path redaction already covers relative audio
paths and media extensions; this slice extends its regression tests as
defense in depth. Types carrying locators or tokens keep no derived
`Debug`/`Serialize`.
