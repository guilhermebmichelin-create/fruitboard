# PP-3 event-automation and plugin-configuration summaries

Status: **Draft preregistration for Gui review; no parser implementation and no
new fixture approval.** Prepared against `main` at
`4054846e238f36bd587580dbfcaf6aa8e34bda23` on 2026-12-20. Owner decision
2026-12-20 22:25 BRT (Gui, option 2) retires the raw-MIDI slice as
preregistered and authorizes drafting this new preregistration for event
automation and plugin summaries. This is a new field scope, not an amendment
of the retired raw-MIDI contract. Gui's written go is required before this
design is merged; exact owner approval of every future fixture and its
expectations is a separate later gate.

Retired predecessor:
[PP-3 slice 2 raw-MIDI summaries](../midi-summaries/README.md). Companion
documents: [fixture plan](fixture-plan.md) and
[controlled fixture preregistration](controlled-fixture-preregistration.md).

This PR is documentation only. It adds no FLP bytes, changes no existing
expectations or corpus manifest, does not create or approve a fixture, does
not edit FLP bytes, and defines no parser or application behavior. Parser
extraction, native validation, immutable storage and Library display remain
separate later steps.

## Background: why raw-MIDI summaries are retired

The 2026-12-20 matching-build fixture attempt and read-only route research
found **0 of 6** raw-MIDI fixture slots qualifying under the retired
preregistration in the installed FL Studio `26.2.2.5885` build:

- `MIDI-CC`, `MIDI-PITCH-BEND`, `MIDI-CHANNEL-PRESSURE` and
  `MIDI-PROGRAM-CHANGE` had no documented native route that saved the raw
  MIDI channel-message records the preregistration required. FL Studio saves
  controller movements as Event Automation and MIDI Out settings as opaque
  plugin configuration, not as a raw saved MIDI message timeline.
- `MIDI-SYSEX` had no documented native project-storage route. SysEx handling
  is documented only through runtime MIDI scripting outside project state.
- `MIDI-EMPTY` had one blocked private raw save whose reopened GUI showed four
  ordinary C5 notes that were not explained; its empty counts were therefore
  inconclusive, and the raw save was never approved or sanitized. The four C5
  notes are ordinary notes, not any of the retired controller classes; their
  display/save origin remained unresolved.

Relevant official FL Studio documentation:

- [Event Editor manual](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/automation_eventeditor.htm):
  Event Editor holds automation data that moves linked controls; Event
  Automation is bound to a specific Pattern/Pattern Clip; one pattern may
  contain multiple Event Automation data-sets; events are recorded from live
  controller movements or drawn by hand; the Target control menu and Browser
  `Current project > Patterns` can show the data-sets.
- [Mouse and controller recording manual](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/recording_automation.htm):
  recorded mouse or controller movements are stored in the Event Editor
  associated with the selected Pattern, or may later be converted into
  Automation Clips.
- [MIDI Out manual](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/MIDI%20Out.htm):
  MIDI Out stores Channel, Patch, Bank, Port and assignable controller
  settings as plugin configuration and sends live MIDI messages when the
  project is played. Those saved settings are not saved program-change or CC
  message records.
- [MIDI import manual](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/automation_midiimport.htm):
  MIDI import places controller data into the Event Editor for a selected
  target; it does not create raw saved MIDI channel-message records.

Public format references describe event 224 as pattern notes and event 223 as
pattern controllers/controller changes, with community readers treating event
223 as parameter/keyframe automation. Neither the public references nor this
repository have qualified the saved `26.2.2.5885` grammar for Event
Automation data-sets or built-in MIDI Out configuration. Event 213 (`0xD5`)
plugin state remains opaque by design.

Gui's decision retires the raw-MIDI slots without reopening them: no raw-MIDI
fixture, summary field, parser output or application behavior is approved by
this document. The new scope describes what FL Studio actually saves instead
of guessing raw MIDI message classes.

## Owner outcome

After a new analysis, a project that stores Event Editor automation or a
configured built-in MIDI Out generator could show a small, honest summary of
what is saved: how many pattern-scoped Event Automation data-sets are present
and whether a qualified built-in MIDI Out configuration record is present.
Unknown, ambiguous or unqualified layouts would stay explicitly unknown
instead of being guessed.

The summary never converts Event Automation into CC, pitch-bend, pressure,
program-change or SysEx counts, and never decodes plugin state, preset values,
automation values or musical meaning. The first step is to qualify the saved
grammar against deliberately made genuine projects in the exact installed
build; parsing, storage and Library display follow only after their own
gates.

## Scope

This preregistration covers two independent, additive summary fields for the
exact first-qualification profile in
[controlled fixture preregistration](controlled-fixture-preregistration.md).
Each field has its own fixture and implementation gate; qualification of one
field never authorizes the other.

### Covered fields (proposed, not implemented)

| Field | Proposed meaning | Status and evidence boundary |
| --- | --- | --- |
| `eventAutomation.patternCount` | Bounded count of distinct saved patterns carrying at least one recognized Event Automation data-set | `extracted` only after the exact-profile saved grammar and GUI binding agree on the approved event-automation fixtures. Never counts native Automation Clips, notes, mixer records or plugin state. |
| `eventAutomation.dataSetCount` | Bounded count of recognized saved Event Automation data-sets across the project; one data-set is one GUI-visible target entry in the Event Editor Target control list / Browser `Current project > Patterns` for a pattern | `extracted` only through the same complete recognized enumeration as `patternCount`. Count definitions once; Playlist placement/reuse behavior is outside the first profile. Never a count of event points, values, ticks or targets. |
| `pluginConfiguration.present` | Whether a qualified built-in MIDI Out plugin instance with a saved nonempty opaque configuration record is present | `extracted` only after the exact-profile built-in MIDI Out fixture gate. Never derived from raw MIDI messages, runtime playback or external plugin inventory. |
| `pluginConfiguration.configuredPluginCount` | Bounded count of qualified built-in MIDI Out plugin instances carrying a saved nonempty opaque configuration record in the qualified layout | `extracted` only through the same complete recognized enumeration as `present`. "Configured" means a saved configuration record is present, not that settings differ from defaults. Not a count of parameters, presets, controller assignments, MIDI messages or installed plugins; configured values stay opaque. |
| `eventAutomation.coverage` | Literal coverage label for the event-automation summary | Fixed string on every non-failed summary, for example `stored-event-automation-datasets`. |
| `pluginConfiguration.coverage` | Literal coverage label for the plugin-configuration summary | Fixed string on every non-failed summary, for example `stored-opaque-built-in-midi-out-configuration`. |

Every summary carries a per-field `status` (`extracted`, `unavailable`,
`unsupported`) and, when not extracted, a fixed `reason`. An unadvertised field
is `unsupported`, never an empty summary.

### Out of scope (remain `unsupported` or `unavailable`)

- **Retired raw-MIDI message classes**: Control Change, pitch bend, channel
  pressure, program change and SysEx presence/counts. MIDI summaries are not
  inferred from Event Automation, plugin configuration, MIDI Out settings,
  ordinary notes, slide/step records or plugin state. No raw-MIDI field is
  proposed here.
- **Decoded Event Automation meaning**: automation target identity/names,
  parameter semantics, plugin or MIDI CC parameter meaning, event values,
  tick positions, event counts, curve shape, LFO behavior, tension handles or
  conversion into native Automation Clips.
- **Decoded plugin configuration**: MIDI Out Patch/Bank/Channel/Port values,
  controller assignments, CC/RPN/NRPN/AFT/Note semantics, transport flush
  options, send-program-change behavior, preset contents, preset names, paths,
  DLL data, external plugin identities, installed-plugin inventory or nested
  plugin state. Plugin state (event 213 / `0xD5`) stays opaque by design.
- **Native Automation Clips**: slice 1 targets/curves/placement and the
  existing `automationCounts`/`automationDetails` fields are unchanged and
  separate. Event Automation is pattern-scoped Event Editor data, not a native
  Automation Clip; event 234/233 clip bytes are never Event Automation sources.
- **Other MIDI-adjacent data**: live MIDI Out sends and playback, transport
  flush behavior, MIDI scripting callbacks/scripts outside project state, MIDI
  import files, recorded external controller input, initial-controller values
  as a separate field, and external MIDI hardware behavior.
- **Other project fields**: ordinary/slide/step note records, pattern notes
  and sequences, mixer records/routing/effects, arrangements/duration,
  generator names, sample references/resolution, installed plugin inventory,
  tempo/meter changes, project facts, playback or audio rendering.
- **Other builds, eras, formats, PPQs, plugin classes and targets**: exact
  `26.2.2.5885` / FL2026 / format 0 / PPQ 96 and built-in MIDI Out plus
  built-in Sampler control targets are the only first-profile cases. Every
  other build/era/class/target needs its own preregistered gate; era framing
  never inherits field support.
- **Production persistence, schema, renderer display, activation and phase
  acceptance**: later separate slices.

## Source structures and unknowns

### Envelope, era and fail-soft walker

- The envelope (`FLhd` 14-byte header + `FLdt` event stream) is walked as a
  generic TLV stream with checked lengths. Unknown or future event IDs are
  skipped by their checked length; they never abort the walk. Framing errors
  (truncated stream, out-of-bounds lengths, channel-count disagreement) still
  fail typed.
- Era is detected from the event-199 saved-version string
  (`crates/flp-parser/src/era.rs`). Event 172 is the extended-ID escape from
  major/minor/patch tuple 25.2.3 on; playlist stride and note-record size are
  era-banded and detected from the file where the data carries an invariant.
  Era selects framing only; it never qualifies a field. Unverified builds warn
  with `UNVERIFIED_SAVED_BUILD` or `UNKNOWN_SAVED_ERA` and parse partially;
  per-field layouts outside the qualified build stay `unsupported` or
  `unavailable` while verified metadata remains readable.
- PyFLP-community (2.3.0) and flpkit (0.9.0) are **test-time differential
  oracles only**. They are never embedded, never dependencies and never ground
  truth. GPL isolation (P0-C, RM-6) is unchanged. GUI observation is the ground
  truth; oracle agreement is corroboration, never authority.
- Plugin state (event 213, decimal `0xD5`) stays opaque by design: skipped by
  checked lengths, with only the existing bounded wrapper metadata/identity
  behavior unchanged. This slice adds no plugin-state content decoding.

### Event Automation (pattern-scoped Event Editor data)

Observed and documented GUI facts, not a saved-byte specification:

- Event Automation is stored per pattern; one pattern can contain multiple
  Event Automation data-sets, each targeting one linked control. The Event
  Editor Target control menu lists the data-sets for the selected pattern, and
  Browser `Current project > Patterns` can list existing Event Automation
  entries.
- Event data can be drawn by hand in the Event Editor or recorded from live
  mouse/controller movement; manual `Insert Current Controller Value` inserts
  an initial value into the Event Editor, and `Turn into Automation Clip`
  converts the data into a native Automation Clip.
- The Event Editor shows one data-set at a time as vertical event lines over
  time and 0-100% value axes. Event point count, timing, values and target
  names are not proposed outputs.

What is **not** established:

- Which saved event ID(s), record sizes, signatures, ordering or scoping rules
  carry Event Automation data-sets in `26.2.2.5885`. Public event-223
  "pattern controllers" references are hypotheses only, not qualified mapping.
- How saved records map one-to-one (or otherwise) to GUI data-sets, how
  multiple patterns and multiple data-sets per pattern delimit, how an empty
  data-set set is encoded, or how unknown events in the same section affect
  scope.
- Whether any opaque event (for example event 225 or plugin state) carries
  Event Automation. Unknown bytes are never guessed or allocated as data-sets.

### Plugin configuration (built-in MIDI Out first profile)

Documented GUI facts, not a saved-byte specification:

- The built-in MIDI Out generator exposes Channel, Patch, Bank, Port and
  eight pages of nine assignable controller knobs, plus transport flush
  options. The manual describes its settings as plugin controls that send
  live MIDI messages when the project is played; they are not a saved message
  timeline.
- The first profile qualifies only the built-in MIDI Out generator class with
  one or two GUI-visible instances and registered visible settings persisted
  across reopen. No external plugin, VST wrapper, third-party preset or MIDI
  hardware is involved.

What is **not** established:

- Which saved record(s)/event 213 layout associate with a built-in MIDI Out
  channel in `26.2.2.5885`, whether one plugin instance can produce more than
  one state record, how existing wrapper metadata differs from generator
  configuration, or how an empty configuration set is encoded.
- Any preset/configuration content, Patch/Bank/Channel semantics, controller
  assignment count or runtime send behavior. Those stay opaque.

### Class boundaries

| Data | Counts in this scope | Must never be confused with |
| --- | --- | --- |
| Event Editor data-sets | `eventAutomation.patternCount` and `eventAutomation.dataSetCount` after gate | Native Automation Clips, event point count, MIDI CC messages |
| Native Automation Clip objects/curves | Slice 1 `automationCounts`/`automationDetails` only | Event Automation data-sets; event 234/233 bytes |
| Pattern notes/slides/steps | Existing note fields only | Event Automation; MIDI note-on/off records |
| Built-in MIDI Out saved configuration | `pluginConfiguration.present` and `configuredPluginCount` after gate | Program change, CC/bend/pressure/SysEx messages, live transport flush |
| Plugin state event 213 bytes | Opaque existing behavior only | Decoded presets, parameters, paths, DLL data or raw MIDI |
| Mixer records | Mixer fields only | Plugin configuration or controller assignments |
| Retired raw-MIDI summaries | Nothing; retired, no field emitted | Event Automation, plugin configuration, notes or automation clips |

## Extraction rules (for later implementation, not this PR)

1. Require the exact qualified profile before any value: exact build
   `26.2.2.5885`, FL2026 era, header format 0, header PPQ 96, 130 BPM,
   complete bounded event framing, single complete channel/pattern layout,
   unique saved IDs and the demonstrated initial content ordering/signature
   for the studied layout. Any deviation yields `unsupported` with a fixed
   reason; basic metadata stays readable. Other builds/eras yield
   `EVENT_AUTOMATION_UNVERIFIED_BUILD` or
   `PLUGIN_CONFIGURATION_UNVERIFIED_BUILD` without guessing.
2. Event Automation emits only the bounded `patternCount` and `dataSetCount`
   after the exact layout recognition rule and GUI binding pass on all
   approved event-automation fixtures. One recognized data-set is counted once
   per saved pattern definition. Native Automation Clips, notes, mixer records,
   plugin state and unknown record kinds never contribute. Target identities,
   values, tick positions and event counts are never decoded or allocated.
3. Plugin configuration emits only `present` and bounded
   `configuredPluginCount` for the qualified built-in MIDI Out class after its
   own fixture gate. Only recognized saved configuration records bound to
   qualified instances count; state contents, preset values and paths stay
   opaque and are never allocated as decoded objects or exposed. Other plugin
   classes stay `unsupported` with `PLUGIN_CONFIGURATION_CLASS_UNVERIFIED`.
4. Zero is allowed only through a complete recognized empty state in the
   qualified profile (each field's own empty-set gate), never from an absent
   record, an omitted payload, an empty Playlist alone, ambiguity, an
   unqualified profile or bounds exhaustion. Every other zero-like case stays
   `unavailable` or `unsupported`, never extracted zero or false. Existing
   files including F11, F17, F23/F48 and the blocked private `MIDI-EMPTY` raw
   candidate do not qualify extracted zero.
5. Fail soft throughout: unknown events are skipped only with valid checked
   lengths; one contradictory, malformed or ambiguous occurrence withholds
   only its own field/scope, never the whole file or an unrelated qualified
   field; no partial numeric summary is emitted for a refused scope; older
   snapshots without a new field stay missing-result, never backfilled.
   Per-field provenance follows the shared status/provenance/confidence
   contract (PP-6); no extracted seal is placed on an inference.

## Expected outputs (proposed contract, not implemented here)

Two additive fields beside unchanged note, mixer and native-automation fields,
under protocol 1 / schema 2 with an adapter-version bump at implementation.
They are not advertised until their own implementation gates pass. Example
pre-gate shape (constructed, not observed):

```json
{
  "eventAutomation": {
    "status": "unsupported",
    "reason": "EVENT_AUTOMATION_LAYOUT_UNVERIFIED",
    "coverage": "stored-event-automation-datasets"
  },
  "pluginConfiguration": {
    "status": "unsupported",
    "reason": "PLUGIN_CONFIGURATION_LAYOUT_UNVERIFIED",
    "coverage": "stored-opaque-built-in-midi-out-configuration"
  }
}
```

Illustrative post-gate shape only; the counts below come from the example
fixture identities, not from an approved fixture or observation:

```json
{
  "eventAutomation": {
    "status": "extracted",
    "coverage": "stored-event-automation-datasets",
    "value": {
      "patternCount": 1,
      "dataSetCount": 2
    }
  },
  "pluginConfiguration": {
    "status": "extracted",
    "coverage": "stored-opaque-built-in-midi-out-configuration",
    "value": {
      "present": true,
      "configuredPluginCount": 1
    }
  }
}
```

Target names, event values/timings/counts, plugin settings/presets/paths and
raw MIDI message semantics are explicitly **absent** from this shape. The
fixed-reason table (final codes at implementation review) must at least
distinguish: unverified build/era, unverified layout/signature, unverified
target/plugin class, absent/not-stored payload, unverified empty-set,
limit exceeded, malformed/contradictory input and the existing failed-file
outcome.

### Unsupported and unavailable semantics

- `unsupported`: the saved build/era/layout/signature is not qualified, the
  target control class or plugin class is outside the first profile, a scope
  contains a contradictory/unknown structure, a reviewed limit is exceeded,
  or the field is not advertised by this parser/adapter. Fixed reasons keep
  build/layout/class/limit cases distinguishable.
- `unavailable`: the qualified build/layout is present but the field's
  required stored source is absent/omitted or its empty-set rule is not yet
  qualified (for example `EVENT_AUTOMATION_NOT_STORED`,
  `PLUGIN_CONFIGURATION_NOT_STORED`,
  `EVENT_AUTOMATION_EMPTY_SET_UNVERIFIED` or
  `PLUGIN_CONFIGURATION_EMPTY_SET_UNVERIFIED`). Absence is not zero.
- A file-level parse failure remains the existing failed-file outcome; a
  basic-metadata warning/partial parse still yields per-field
  `unsupported`/`unavailable`. One field's refusal never erases unrelated
  verified metadata or the other field.
- Older immutable snapshots/results without these fields remain
  missing-result and are never rewritten or backfilled.

## Acceptance criteria

1. Design document review: Gui reviews and approves this design and the
   [controlled fixture preregistration](controlled-fixture-preregistration.md)
   before merge. This does not approve any fixture bytes or implementation.
2. Fixture gates in [fixture plan](fixture-plan.md) and
   [controlled fixture preregistration](controlled-fixture-preregistration.md)
   are satisfied separately for each field: preregistered recipes, matching
   `26.2.2.5885` GUI oracles recorded before byte inspection, raw and
   sanitized reopens with unchanged hashes, narrow direct-splice sanitation,
   bounded privacy scans, and exact Gui approval of bytes and expectations
   before any new file enters the corpus. No existing or private raw candidate
   substitutes for a required slot.
3. Independent oracle differential: PyFLP-community 2.3.0 and flpkit 0.9.0
   agree with the GUI on the qualified presence/counts for the gate fixtures,
   run as test-time oracles only. Disagreement is a finding, never authority
   to revise registered GUI expectations; missing oracle coverage is recorded
   as missing evidence.
4. Strict recognition review: the candidate rule from this preregistration
   and its fixture gate is evaluated for exact build/framing, complete unique
   declarations with header agreement, singular recognized Event Automation
   and built-in MIDI Out classes, scoped records with reviewed signatures and
   count bounds, opaque plugin state, and explicit empty-set handling.
   Constructed rejection cases cover missing/duplicate/orphan records,
   unfamiliar state signatures, contradictory lengths/references,
   arithmetic/aggregate bounds, unknown record kinds, wrong plugin class,
   native-clip/note/mixer non-sources and zero-on-present-data refusal.
5. No-guess contract: unfamiliar, ambiguous, truncated, mixed or over-limit
   layouts yield `unsupported`/`unavailable` with fixed reasons; absent
   records never become zero; older results are never rewritten; plugin state
   and Event Automation interiors never enter logs, display, sync payloads or
   expectation files; text is never decoded outside the qualified UTF-16LE
   era.
6. Docs-only checks for this PR (no local build/cache needed): repository
   privacy, Markdown/script/policy tests and normal updated-head PR CI.
   Implementation, storage, display, installed and performance qualification
   belong to later slices with their own single-owner cache, 30 GiB reserve,
   exclusive heavyweight windows and evidence handoff.

## Privacy-approval step

Per [DEVELOPMENT.md](../../../DEVELOPMENT.md) parser-fixture rules and the
[gap ledger](../flp-intelligence-readiness/gap-ledger.md), this design is not
privacy approval. Any new fixture needs its own exact-byte approval packet
(`FIXTURE_APPROVAL.md` with filenames, sizes, SHA-256, provenance, license,
sanitation inventory and bounded privacy review), explicit owner approval of
those exact bytes and expectations, and only then a focused corpus PR that
force-adds the named FLPs, updates the manifest and the privacy allowlist,
and passes privacy review with unchanged existing hashes. Personal production
projects are never CI fixtures unless the owner explicitly approves a
minimized/sanitized derivative in writing. Raw saves, screenshots, detailed
receipts and any private paths stay outside Git and outside compiler caches.

## Local validation and storage

This change is documentation only. It needs no FL Studio run, fixture
generation, local build, Cargo cache or retained binary. Run documentation
lint, repository privacy, script syntax if applicable and `git diff --check`;
updated-head docs-policy and normal required PR checks apply. Existing CI on
unchanged source does not replace checks on the new PR head. Future fixture
and implementation work must follow `DEVELOPMENT.md`: keep evidence outside
disposable caches, name one owner for any writable cache, maintain at least
30 GiB free on every used volume, coordinate one exclusive heavyweight
build/test window, and record provenance/hashes/cleanup in the handoff.

## Sources and approval

- Owner decision 2026-12-20 22:25 BRT: retire raw-MIDI slice as preregistered;
  draft new preregistration for event-automation/plugin summaries.
- Retired predecessor: [MIDI summaries design](../midi-summaries/README.md),
  [fixture plan](../midi-summaries/fixture-plan.md) and
  [controlled MIDI fixture preregistration](../midi-summaries/controller-fixture-preregistration.md).
- Official GUI behavior:
  [Event Editor](https://www.image-line.com/fl-studio-learning-content/fl-studio-online-manual/html/automation_eventeditor.htm),
  [Mouse and controller recording](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/recording_automation.htm),
  [MIDI Out](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/plugins/MIDI%20Out.htm)
  and [MIDI import](https://www.image-line.com/fl-studio-learning/fl-studio-online-manual/html/automation_midiimport.htm).
- F11 baseline provenance and hash:
  [parser corpus manifest](../../../fixtures/parser-corpus/manifest.md).
- Slice-1 automation boundary:
  [automation targets, curves and placement](../automation-targets-curves-placement/README.md).
- Existing fail-soft/plugin-state boundary:
  [FLP parser](../../../FLP_PARSER.md) and
  [parser crate](../../../crates/flp-parser/README.md).

Gui review is still required before merge. This design's approval does not
approve candidate bytes, sanitized hashes or parser/application behavior;
each field's implementation gate opens only after its exact fixture gate and
will be reviewed separately.
