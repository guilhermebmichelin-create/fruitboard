# PP-3 controlled event-automation and plugin-configuration fixture preregistration

Status: **Draft for Gui review; no fixture has been created or approved.**
Prepared against `main` at `4054846e238f36bd587580dbfcaf6aa8e34bda23` on
2026-12-20. Owner decision 2026-12-20 22:25 BRT (Gui, option 2) retires the
raw-MIDI slice as preregistered and authorizes drafting this new
preregistration. That decision changes scope; it does not approve these
recipes, any fixture bytes or implementation. Gui's written go is required
before this critical design document is merged. Each exact fixture and its
expectations also need separate written owner approval before corpus
publication or field implementation.

Parent [design](README.md) and [fixture plan](fixture-plan.md). This is a
documentation-only preregistration. It adds no FLP bytes, does not change
existing expectations, corpus, manifest, privacy allowlist or parser behavior,
and does not run FL Studio or edit any FLP byte. Verified statements below are
limited to the cited existing corpus and documented GUI behavior; requested
future cases are recipes, not observations.

## Question and bounded fields

Can genuine, purpose-built FL Studio saves in the installed `26.2.2.5885`
build establish bounded summaries of what FL Studio actually stores for the
retired MIDI-adjacent data: pattern-scoped Event Editor automation data-sets
and saved opaque built-in MIDI Out configuration, while keeping all values,
targets, preset contents and MIDI semantics opaque and withholding unverified
layouts?

Two independent fields are proposed, each with its own exact fixture gate:

| Field | Proposed value | Meaning and boundaries |
| --- | --- | --- |
| `eventAutomation.patternCount` | Bounded integer | Number of distinct saved patterns carrying at least one recognized Event Automation data-set. |
| `eventAutomation.dataSetCount` | Bounded integer | Number of recognized saved Event Automation data-sets across the project; one data-set is one GUI-visible target entry in the Event Editor Target control list / Browser `Current project > Patterns` for a pattern. Not an event-point count; targets, values, timings and musical meaning stay opaque. |
| `eventAutomation.coverage` | Fixed string | Literal `stored-event-automation-datasets` on every non-failed summary. |
| `pluginConfiguration.present` | Boolean | Whether at least one qualified built-in MIDI Out plugin instance with a saved nonempty opaque configuration record is present. Not a claim about raw MIDI messages, preset content or external plugins. |
| `pluginConfiguration.configuredPluginCount` | Bounded integer | Number of qualified built-in MIDI Out plugin instances carrying a saved nonempty opaque configuration record in the qualified layout. "Configured" means a saved configuration record is present, not that settings differ from defaults. Not a parameter, controller-assignment, MIDI-message or installed-plugin count. |
| `pluginConfiguration.coverage` | Fixed string | Literal `stored-opaque-built-in-midi-out-configuration` on every non-failed summary. |

Every field carries `status` (`extracted`, `unavailable` or `unsupported`) and,
when not extracted, a fixed `reason`. These fields do not authorize raw-MIDI
CC/pitch-bend/channel-pressure/program-change/SysEx counts, native Automation
Clip changes, event values/ticks/targets, plugin state decoding, other plugin
classes or other builds. No existing corpus file carries qualified facts for
these fields.

## Exact first-qualification profile

Every required fixture must be a genuine synthetic save from FL Studio
`26.2.2.5885` (FL2026), with header format `0` and PPQ `96`, kept at 130 BPM
with one empty built-in Sampler, File `(none)`, and an empty Playlist unless
the registered slot below adds a named MIDI Out channel. Tempo, PPQ, baseline
channel and empty-Playlist facts are controlled conditions, not summary
fields. The accepted layout additionally requires complete bounded framing,
matching header channel count, unique saved IDs, and the initial content
ordering/signature demonstrated by the approved fixtures for that slot.

Use an independent copy of the approved F11 baseline, `FIX-FL2026-MIN.flp`,
SHA-256
`e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee`
(46,589 bytes), for every slot. F11 itself was saved by `26.1.0.5530`; do not
edit or overwrite F11. Its existing bytes are a baseline source only and do not
register Event Automation or MIDI Out facts in the new profile.

The 2026-12-20 matching-build session recorded the installed build as FL
Studio Producer Edition `26.2.2`, build `5885`, with executable SHA-256
`c716e8ceeded80cda5912ef032933d1a5c4759b59ad62010f145b33d46704e2b`. That hash
is recorded context for this profile; Gui must still verify the About display
and executable hash actually used for each new save and stop if the installed
build/hash differs. Do not use `26.1.0.5530`, `24.1.0.4225`, `25.1.3.4922`,
`21.2.2.3914`, another 26.x build or an era-only framing result to satisfy
this gate; those have no qualified facts for these fields. Any later build,
era, format, PPQ, plugin class or target class needs its own preregistered
per-profile gate.

## Required fixture slots Gui must supply and approve

Gui must supply one separate owner-approved genuine save for each slot below
from the exact profile. Every positive save starts from an independent F11
copy and changes only its registered fact; the other summary field and all
unregistered project content stay absent. A slot's expected values must be
frozen in a private preregistration receipt before saving and before any byte
inspection. Slot names are private preregistration labels, not approved corpus
filenames.

| Required slot | Registered GUI action/content | Expected field result | Extra GUI evidence to record |
| --- | --- | --- | --- |
| `EVENT-AUTO-ONE` | Open an independent F11 copy in `26.2.2.5885`. In one registered pattern (for example Pattern 1), open the Event Editor for `Sampler - Channel volume` (right-click control > Edit events) and hand-draw a simple registered curve of a few visible events with recorded time/value readouts. Do not convert to an Automation Clip, do not use Import MIDI, do not record live controller input, and keep the Playlist empty. | `eventAutomation`: `extracted`, `patternCount` 1, `dataSetCount` 1. `pluginConfiguration`: not qualified by this slot. | Record the exact target control name, the Event Editor Target control list / Browser `Current project > Patterns` entry count, the visible event positions/values before saving and after reopen, and confirm no native Automation Clip object was created. |
| `EVENT-AUTO-TWO-TARGETS` | On a separate F11 copy, one pattern with two Event Automation data-sets for two distinct registered built-in Sampler controls (for example `Sampler - Channel volume` and `Sampler - Channel panning`), each with simple registered hand-drawn events. Keep the Playlist empty; do not convert to Automation Clips, import MIDI or record live input. | `eventAutomation`: `extracted`, `patternCount` 1, `dataSetCount` 2. `pluginConfiguration`: not qualified by this slot. | Record both exact target names, the Target control list showing exactly two data-sets, each data-set's visible time/value readouts, and confirm no native Automation Clip object. |
| `EVENT-AUTO-TWO-PATTERNS` | On a separate F11 copy, create/select two registered patterns (for example Pattern 1 and Pattern 2), each with one Event Automation data-set for a registered built-in Sampler control and simple registered hand-drawn events. Keep the Playlist empty if the GUI retains both patterns; if FL cannot retain a second pattern without a Playlist placement, stop and mark the slot blocked rather than adding an unregistered placement. | `eventAutomation`: `extracted`, `patternCount` 2, `dataSetCount` 2. `pluginConfiguration`: not qualified by this slot. | Record pattern names/order, per-pattern Target control list / Browser entries, each data-set's visible readouts, and confirm no native Automation Clip object or Playlist content. |
| `PLUGIN-MIDI-OUT-ONE` | On a separate F11 copy, add one built-in MIDI Out generator channel through the Channel Rack GUI (no external or third-party plugin). Set one registered visible configuration, for example Channel 2, Patch 5, Bank coarse 1 / fine 0 and Port 1, recording the exact GUI controls and displayed values. Do not play the project, configure external MIDI hardware, send messages or add Event Automation. | `pluginConfiguration`: `extracted`, `present` true, `configuredPluginCount` 1. `eventAutomation`: not qualified by this slot. | Record exact Channel/Patch/Bank/Port or other registered displayed values before saving and after reopen, the one MIDI Out channel presence, and confirm the baseline Sampler stays File `(none)` and Playlist stays empty. Keep plugin state contents out of receipts. |
| `PLUGIN-MIDI-OUT-TWO` | On a separate F11 copy, add two built-in MIDI Out generator channels with two distinct registered visible configurations (for example Channel 2/Patch 5 and Channel 3/Patch 6). Record exact values; do not play, configure external hardware, send messages, add Event Automation or use external plugins. | `pluginConfiguration`: `extracted`, `present` true, `configuredPluginCount` 2. `eventAutomation`: not qualified by this slot. | Record both channel identities/order and displayed configuration values before saving and after reopen; confirm no Event Automation, no external plugin/audio/notes and one baseline Sampler File `(none)`. Keep plugin state contents out of receipts. |
| `EMPTY-CONTROL` | On a separate F11 copy opened and saved once in `26.2.2.5885` without adding Event Automation, MIDI Out, notes, samples, audio, external plugins or Playlist content. Confirm the Event Editor / Browser `Current project > Patterns` has no Event Automation entries, the Channel Rack still has only the one empty built-in Sampler with File `(none)`, and the Playlist is empty. | Both fields may qualify extracted zero / `present` false only after each field's complete recognized empty-set rule and this slot pass. `eventAutomation`: `patternCount` 0, `dataSetCount` 0. `pluginConfiguration`: `present` false, `configuredPluginCount` 0. | Record each relevant view empty (Event Editor target list, Browser patterns, Channel Rack, Playlist, Piano Roll/notes); if unexpected notes (such as the retired `MIDI-EMPTY` four-C5 observation) or other unregistered content appear, stop and mark the slot blocked/inconclusive. Do not reuse the retired private raw-MIDI save. |

`EVENT-AUTO-ONE`, `EVENT-AUTO-TWO-TARGETS` and `EVENT-AUTO-TWO-PATTERNS` are
required for the event-automation field gate; `PLUGIN-MIDI-OUT-ONE` and
`PLUGIN-MIDI-OUT-TWO` are required for the plugin-configuration field gate;
`EMPTY-CONTROL` is shared only when both fields' expected facts are frozen in
its private receipt before saving. No slot qualifies the other field, no
existing F11/F17/F23/F48/FB fixture fills any slot, and no unfilled or blocked
slot may be replaced by a byte edit, an oracle guess, another build, another
plugin class or a personal project.

## GUI-first creation and evidence sequence

1. Before touching a candidate, privately record its slot, independent F11
   baseline hash, exact FL Studio About build and executable hash, 130 BPM,
   format 0, PPQ 96, baseline channel/pattern/Playlist facts, exact GUI
   operations and displayed readouts, expected per-field presence/counts and
   absence claims. Do not inspect candidate bytes or consult an oracle while
   setting these expectations.
2. Open the independent F11 copy in the matching build. Confirm About build,
   tempo, PPQ, format, one empty built-in Sampler, File `(none)` and the
   registered channel/pattern setup. Apply only the slot's registered change.
   Do not play the project, record live controller input, import MIDI or use
   external hardware/plugins unless a later registered slot authorizes it.
3. Record GUI-visible facts before saving, including Event Editor Target
   control list/Browser entries per pattern, visible event readouts, MIDI Out
   displayed settings and empty-view states for other fields. Save once to a
   private candidate path, record the raw SHA-256, then reopen in the same
   build without saving or playback. Confirm the GUI facts and raw hash are
   unchanged; unexplained notes/content make the candidate blocked/inconclusive.
4. Before any sanitation, obtain Gui's explicit written authorization for
   narrow registration-event removal. Only if authorized, sanitize only the
   exact-build registration event if present. First measure and record the
   payload/framing length in the `26.2.2.5885` candidate; do not assume the
   historical 16+2 bytes from `26.1.0.5530` or 40+2 from `25.1.3.4922`.
   Remove only the verified registration bytes and correct the FLdt length;
   prove by direct-splice comparison that every retained event byte is
   unchanged. Do not patch Event Automation, pattern, plugin-state, MIDI Out or
   other project-data bytes. Reopen the sanitized candidate in the matching
   build without saving or playback and confirm the registered GUI facts and
   sanitized hash stay unchanged. If authorization is withheld, or the
   exact-build registration event cannot be isolated and removed without
   changing other bytes, the candidate is blocked; preserve it privately and do
   not edit it.
5. Only after GUI expectations and sanitized hashes are frozen, inspect the
   file read-only. Check complete event framing, declaration order/scope,
   Event Automation data-set record count/scope, built-in MIDI Out state
   record association, opaque state boundaries, limits and exact
   unrecognized/ambiguous records. Keep structural observations separate from
   GUI facts; a byte offset, payload shape or oracle result alone does not name
   a data-set or plugin configuration.
6. Run PyFLP-community `2.3.0` and flpkit `0.9.0` as test-time differential
   oracles only when available in an isolated research environment. Compare
   only registered presence/counts and structural record mapping. They are not
   ground truth, production dependencies or shipped components. If either
   oracle disagrees with GUI, mark the slot inconclusive and investigate;
   never edit the GUI expectation to match an oracle. Record missing oracle
   coverage as missing evidence.
7. Prepare a private `FIXTURE_APPROVAL.md` packet for each exact candidate:
   final candidate name, size, raw and sanitized SHA-256, expectation-file
   hash, exact build/executable provenance, F11 baseline hash, source/license,
   GUI evidence, sanitation inventory, oracle results and bounded privacy
   findings. Scan Latin-1 and both UTF-16LE alignments for registration data,
   non-Public home paths, accounts, emails, embedded audio/images and
   unexpected nonempty sample/note payloads. Record opaque plugin state as not
   exhaustively decoded and keep its contents out of the packet and
   expectation file; record only presence/count/hash/size facts.
8. Request Gui's written approval of that exact candidate and exact
   expectation file. Only after the required slots for a field are approved may
   a focused corpus PR add the new FLPs, expectation records, manifest entries
   and privacy allowlist hashes for that field. That fixture PR must not
   contain parser or application behavior changes. Raw saves, screenshots,
   detailed receipts and private paths stay private outside Git and outside
   disposable compiler caches.

## Extraction, fail-soft and unsupported/unavailable boundary

GUI observations remain the source of expected values. PyFLP-community and
flpkit can corroborate registered fields but cannot define expected results or
assign meanings to bytes. Gui-approved expectation files own the exact
expected values; no expectation is edited to match a parser or oracle.

- **`extracted`**: only when the exact `26.2.2.5885` profile, complete layout
  recognition, reviewed limits and GUI binding pass for that field's required
  fixtures. `eventAutomation` reports only `patternCount` and `dataSetCount`;
  `pluginConfiguration` reports only `present` and `configuredPluginCount` for
  the qualified built-in MIDI Out class. Event interiors, targets, values,
  ticks, plugin state, presets, paths, DLL data and MIDI semantics are never
  decoded or displayed.
- **`unsupported`**: unverified build/era
  (`EVENT_AUTOMATION_UNVERIFIED_BUILD`,
  `PLUGIN_CONFIGURATION_UNVERIFIED_BUILD`), unverified layout/signature
  (`*_LAYOUT_UNVERIFIED`), unqualified target/plugin class
  (`EVENT_AUTOMATION_TARGET_UNVERIFIED`,
  `PLUGIN_CONFIGURATION_CLASS_UNVERIFIED`), contradictory/unknown structure,
  reviewed limit exceeded, or field not advertised. Fixed reasons keep these
  cases distinguishable; final codes are decided at implementation review.
  Native Automation Clip bytes, note/slide/step records, mixer records and
  unknown events never become new-field positives.
- **`unavailable`**: qualified build/layout exists but the field's source is
  absent/omitted or its complete empty-set rule is not yet qualified
  (`EVENT_AUTOMATION_NOT_STORED`, `PLUGIN_CONFIGURATION_NOT_STORED`,
  `EVENT_AUTOMATION_EMPTY_SET_UNVERIFIED`,
  `PLUGIN_CONFIGURATION_EMPTY_SET_UNVERIFIED`). Missing payload or absent
  record is not zero. Zero/false requires the complete recognized empty set in
  the exact profile; F11/F17/other existing files and the blocked retired
  `MIDI-EMPTY` save are not substitutes.
- **Fail soft**: unknown events are skipped only when their checked lengths
  permit it; an invalid length or malformed framing remains a typed failure.
  One contradictory or ambiguous Event Automation or plugin-configuration
  scope withholds that field without discarding unrelated verified metadata or
  the other field; no partial numeric summary is emitted for the refused
  scope. Older immutable snapshots without the new fields remain
  missing-result and are never backfilled or rewritten.
- **Opaque privacy**: plugin state event 213/`0xD5` and Event Automation
  interiors never enter parser outputs, logs, sync payloads, expectation files
  or public receipts. The retired raw-MIDI field stays retired; no raw MIDI
  class is inferred from these new fields.

## Approval gates

1. **This design document:** Docs lint, repository privacy checks and normal
   updated-head docs-policy/required CI pass; no fixture, expectation,
   manifest, privacy allowlist, parser, native, storage or UI file is changed.
   Gui's written go is required before this critical design PR is merged.
2. **Each field's genuine-fixture gate:** All required slots for that field
   (`EVENT-AUTO-ONE`, `EVENT-AUTO-TWO-TARGETS`,
   `EVENT-AUTO-TWO-PATTERNS` and `EMPTY-CONTROL` for event automation;
   `PLUGIN-MIDI-OUT-ONE`, `PLUGIN-MIDI-OUT-TWO` and `EMPTY-CONTROL` for plugin
   configuration) were preregistered before creation/inspection; matching-build
   GUI observations are recorded; raw and sanitized reopens preserve facts and
   hashes; narrow sanitation passes direct-splice comparison; bounded privacy
   review passes; and Gui approves each exact sanitized hash and exact
   expectations. No implementation for that field starts before this gate.
   Approval of one field or slot never approves the other field or any other
   slot.
3. **Field-specific implementation gate:** Independently reviewed saved-byte
   grammar and GUI binding match every approved case for that field. Checked
   arithmetic, reviewed ceilings, unique declarations and explicit empty-set
   recognition are required. Unknown, ambiguous, truncated, over-limit, wrong
   class or unverified data stays `unsupported`/`unavailable` with fixed
   reasons. Absent or incomplete records are never zero; unknown data in one
   field cannot erase an unrelated qualified field or lend it authority.
   Parser/native validation, immutable storage and Library display remain
   separate reviewable later slices with their own checks.
4. **Additional builds/classes/targets:** No cross-era, cross-plugin-class or
   cross-target claim without its own preregistered recipe, matching GUI
   evidence, byte/hash/privacy review and Gui approval. Era framing alone is
   not field support. Raw-MIDI classes remain retired, not an expansion row.

## Privacy and storage rules

- Never commit a raw FL Studio save, personal project, screenshot, GUI
  receipt, private path, or private approval packet. Keep them in a private
  owner-controlled evidence location outside Git and outside compiler caches.
- Public fixture content must be an owner-approved purpose-built synthetic
  project (or an explicitly approved, minimized/sanitized derivative). No
  personal production project enters the corpus without explicit written
  approval for the exact derivative and exact hash.
- Scan candidate bytes in Latin-1 and both UTF-16LE alignments for
  registration data, non-Public home paths, account/email identifiers,
  embedded audio/image signatures and unexpected nonempty sample/note
  payloads. Record opaque plugin state as not exhaustively decoded; that
  statement is not a privacy certification of its contents.
- Keep plugin state opaque. Use no external effect/plugin or plugin binary
  loading, no playback and no export/logging of presets, paths, DLL data or
  nested state bytes. Do not include raw MIDI message fixtures or SysEx
  payloads under this preregistration.
- The repository accepts only exact sanitized hashes Gui approves. Fixture PRs
  must preserve all existing fixture hashes and pass
  `node scripts/verify-repository-privacy.mjs`; a parser/design PR is never
  fixture-byte or privacy approval.

## Local validation and storage

This PR is documentation only. No FL Studio run, fixture generation, local
build, Cargo cache, byte editing or retained binary is needed. Run
`pnpm.cmd lint:docs`, `pnpm.cmd privacy:check` and `git diff --check`;
updated-head docs-policy and normal required PR CI apply. Existing CI on
unchanged source does not replace checks on the new PR head. Future fixture
evidence belongs in a private owner-controlled location, with raw/sanitized
files separate and hashes recorded, never in a compiler cache. Future heavyweight
validation must use one named cache owner and the exclusive build window,
preserve at least 30 GiB free on every used volume, retain evidence outside the
cache, and follow the cleanup/handoff rules in
[DEVELOPMENT.md](../../../DEVELOPMENT.md).

## Sources and approval

- Owner decision 2026-12-20 22:25 BRT: retire raw-MIDI slice as preregistered;
  draft this new event-automation/plugin-contract preregistration.
- Retired predecessor and research finding (0/6 raw-MIDI slots qualifying):
  [MIDI summaries design](../midi-summaries/README.md),
  [MIDI fixture plan](../midi-summaries/fixture-plan.md) and
  [MIDI controller fixture preregistration](../midi-summaries/controller-fixture-preregistration.md).
- Official GUI storage behavior:
  [Event Editor](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/automation_eventeditor.htm),
  [Mouse and controller recording](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/recording_automation.htm),
  [MIDI Out](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/MIDI%20Out.htm)
  and [MIDI import](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/automation_midiimport.htm).
- F11 baseline provenance/hash and existing corpus controls:
  [parser corpus manifest](../../../fixtures/parser-corpus/manifest.md) and
  [fixture plan](fixture-plan.md).
- Slice-1 native Automation Clip boundary and
  [PP-3 slice 3 preregistration pattern](../mixer-effects-routing-nested-plugins/controlled-fixture-preregistration.md).
- Parser fixture/privacy/storage rules:
  [DEVELOPMENT.md](../../../DEVELOPMENT.md).

Gui review of this design document is still required before merge. This
document's approval does not approve any new fixture bytes; the event-automation
and plugin-configuration implementation gates open separately, each only after
its exact first-profile fixtures and expectations are approved.
