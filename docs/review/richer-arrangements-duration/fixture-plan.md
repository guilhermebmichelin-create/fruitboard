# PP-3 slice 4 fixture gate: richer arrangements and duration

Status: **Preregistered controls from the existing corpus; no new fixture
generated or approved; all five target-build `26.2.2.5885` slots remain
unfilled (2026-12-21 readiness audit: [readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md)).** Parent [design](README.md). This PR adds no FLP
bytes and approves no fixture. A separate fixture PR is required for any
new file. All hashes, bytes, provenance, license and GUI expectations
below are owned by the [manifest](../../../fixtures/parser-corpus/manifest.md)
and the frozen expectation files; this plan only records their candidacy
for slice 4. No expectation is rewritten here.

For the five new first-profile GUI cases, see the [controlled fixture
preregistration](arrangement-duration-fixture-preregistration.md). Its slots
do not replace the existing-corpus controls below, and no fixture is approved
or implementation authorized by that document.

## Preregistered candidate fixtures (existing corpus, unchanged)

No existing file has GUI-registered multi-arrangement, audio-clip,
tempo-change, or alternate-meter observations, so none qualifies a
positive richer-arrangement or rendered-duration assertion. The files below
are preregistered by slot, exact filename and path
(`fixtures/parser-corpus/<file>`) for the stated slice-4 role and the exact
assertion the future implementation slice must satisfy. Bytes and SHA-256
are unchanged and remain as recorded in the manifest.

| Slot / file | Registered GUI scope | Slice-4 role | Assertion the implementation must satisfy |
| --- | --- | --- | --- |
| F13 `FIX-FL2026-PATTERNS.flp` | 3 patterns, 4 placements, endpoint 1536 | Single-arrangement span framing | Report the verified endpoint only through the existing qualified fields; richer per-arrangement selection stays unqualified while the four-record 88-byte layout is the only arrangement grammar |
| F11 `FIX-FL2026-MIN.flp` | 1 empty Sampler, 130 BPM, File `(none)`, empty Playlist | Empty-arrangement input | Empty clip list has no endpoint and no bars or seconds; `unavailable`, never extracted zero |
| F12 `FIX-FL2026-SAMPLE.flp` | Explicit sample reference, 137 BPM, empty Playlist | Empty-arrangement input with sample | Sample reference never becomes an arrangement span; empty list stays `unavailable` |
| F16 `FIX-FL2026-NOTES.flp` | 3 patterns with IDs 1, 1, 2 and 3; 3, 2 and 4 stored records | Content-vs-span distinction | Stored IDs and note counts never become tick endpoints; reuse never multiplies a span tally |
| F17 `FIX-FL2026-NAMED-EMPTY.flp` | Named pattern survives, note payload absent | Absence precedent | Absent payload stays `unavailable`; absence never becomes zero span |
| F23 `FIX-FL2026-AUTOMATION.flp` | 1 automation object, 1 placement, 3 points | Non-source control | Automation curve and placement bytes never become pattern endpoints |
| F18 `FIX-FL2026-MIXER-DEFAULT.flp` | Untouched mixer; eighteen records, sixteen ordinary | Non-source control | Mixer bytes never become arrangement bindings |
| F24 `FIX-FL2026-NOTE-BASELINE.flp` | One ordinary note, single pattern | Content-vs-span distinction | Note bytes never become arrangement spans; one note never proves an endpoint |
| F01 `FIX-BASE-MIN.flp` | Minimal 24.1.0.4225 save, 120 BPM | Cross-era framing input | Other-era minimal save carries no arrangement span assertion; span stays `unsupported` outside the qualified build |
| F04 `FIX-FL2024-A.flp` | Minimal 24.1.0.4225 save, 140 BPM | Cross-era framing input | Tempo difference alone never qualifies nominal math outside the verified layout |
| F06 `FIX-FL2025-MIN.flp` | Minimal 25.1.3.4922 save, 130 BPM | Cross-era framing input | 25.1 save carries no span assertion; stride and escape differences stay framing only |
| F07 through F10 robustness derivatives | Typed failure and partial outcomes | Length discipline | Truncation, malformed lengths, unknown events and limit failures keep typed behavior; arrangement length handling must follow the same checked-length discipline |
| FB supplements `FB4922-B`, `FB4922-T`, `FB5530-B`, `FB5530-T`, `FB5530-Notes`, `FB5530-Mixer` | Five-field GUI observations for 25.1.3.4922 and 26.1.0.5530 | Era-framing context | No arrangement assertions, including tempo 130 versus 131 BPM pairs which never alone qualify nominal math, the three piano roll notes in `FB5530-Notes.flp` with no registered per-note facts, and the GUI routing fact in `FB5530-Mixer.flp` which stays GUI-only |

Exact bytes and hashes (recomputed from the committed files, unchanged by
this PR):

| Slot / exact committed file | Bytes | SHA-256 |
| --- | ---: | --- |
| F13 `FIX-FL2026-PATTERNS.flp` | 47449 | `227b44e0a409e067f59d0e21da7c187537e242e45c48ad015e9396aadc005c2a` |
| F11 `FIX-FL2026-MIN.flp` | 46589 | `e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee` |
| F12 `FIX-FL2026-SAMPLE.flp` | 46703 | `dc11a613e34f2ec4918addf1ec2562d6a2c75ebc8c322f56bcb42d280e607b39` |
| F16 `FIX-FL2026-NOTES.flp` | 48431 | `be58afee914e10ab95f73f55405d8ea72f607430016a4264ecd1d5a488ef041f` |
| F17 `FIX-FL2026-NAMED-EMPTY.flp` | 46697 | `32cee5af3969d61c54f6bb6703fc1f3406be509d33a81e57b571d1c83cf7f78b` |
| F23 `FIX-FL2026-AUTOMATION.flp` | 47788 | `23b764e4220fc5e48ffbd4a99c602bda092c032ef35b9b2d5b785250b622cf7f` |
| F18 `FIX-FL2026-MIXER-DEFAULT.flp` | 46571 | `d66225e0b36a39ed27e2473d7ad51b410e1f2f6b5ec21009ebf8a011b86126c3` |
| F24 `FIX-FL2026-NOTE-BASELINE.flp` | 46600 | `92e718add58c185804f16131cc904717d0ec799f59152d82de341093275e81f7` |
| F01 `FIX-BASE-MIN.flp` | 111315 | `d3caba4e6e1a2cd47074b7b6e0f115d9d896e6da2e95705baff0777ef06b30ae` |
| F04 `FIX-FL2024-A.flp` | 111342 | `02ed4f6fc4e3f471a7f0619ac31e64049eb34d9eaccc4b6bded15300b5644b72` |
| F06 `FIX-FL2025-MIN.flp` | 46460 | `745f3cbb7ec095b8e03ab010ad6463c90e2c3616d4d671b868ef6fdbc9fe5fc5` |
| F07 `FIX-RB-TRUNC.flp` | 111314 | `38837f28cf0723434b9a089decc617af8e0069e19b12bd8d6d4cee612e59a9cd` |
| F08 `FIX-RB-UNKNOWN.flp` | 111317 | `06c5b2c4cc6c2f2b647cb40bb745d2c2f5d92293aa36daab6e05b62d0ab0e9f6` |
| F09 `FIX-RB-MALFORM.flp` | 111317 | `561fd951e783bcb111980f33ee287a5da928ea2f3770d97fced01823deedbb45` |
| F10 `FIX-RB-LIMIT.flp` | 111315 | `950fb8dbd33b090d5f78c9b3c635a4cc316a3aa36d4fd1d44913674addefa743` |
| FB `FB4922-B.flp` | 46363 | `45b7961b67ee00af762816ba649d5a6b96895f69c492edfd6b6d83a38372a7ff` |
| FB `FB4922-T.flp` | 46363 | `b57601444a8826694256b4f2b23b1e7047dbd7189ca9878c225b7913ccbb1e9e` |
| FB `FB5530-B.flp` | 46474 | `b67a7df28d3e88f075204bc99793f3d0c6e70b1620ef14f0495950eaafc7cad8` |
| FB `FB5530-T.flp` | 46474 | `7c074d0ba669484c7a8e2c60d7a8ba3569ac5203454c958c255d264c636f6a54` |
| FB `FB5530-Notes.flp` | 46551 | `494927a99b95c2bc9aad5e80a14b0d600731f64b83ecfceeac568f39d477f2db` |
| FB `FB5530-Mixer.flp` | 46596 | `cb0902bb8575320c19dcc90ac6c0f7832f8214dc975f2ae395dee447c7ee2d88` |

Independent GUI expectations (frozen, hash-pinned, unchanged by this PR)
that bound the distinction controls:

- `fixtures/parser-corpus/pattern-note-expectations.json` (2,934 bytes,
  `6a7b161bc9d2d6240887a1ae04d5e0978bb4f9fcf072aa41e803a46b6f9a6295`).
- `fixtures/parser-corpus/fl2026-automation-expectations.json` (5,942
  bytes, `f59bee2a0f2860cb5fc1739b7381113c2eb0db6d6aec5dc4b3356c1f972b64a9`).
- `fixtures/parser-corpus/cross-build-399-expectations.json` (4,063 bytes,
  `34f062c9dab1f45238a4f81543e633c78ba8022d9aaf300197ddda93512386c0`).

These candidates cover: the single verified four-record arrangement with
its 1536-tick endpoint and constant-tempo nominal math; empty-arrangement
payloads with and without a sample reference; ID-only placements without
tick facts; absent-payload handling; automation and mixer non-source
separation; note-content non-source separation; robustness length
discipline; cross-era minimal-save framing for 24.1.0.4225 and 25.1.3.4922;
and two-build era-framing context with tempo pairs and GUI-only routing.
They do **not** cover: any second arrangement payload, any current
arrangement marker, any audio clip, any tempo or meter change, any
alternate meter, any track-token normalization, any tail or marker or mute
rule, other builds or eras or PPQ values, or extracted-zero semantics. They
therefore cannot qualify the slice-4 multi-arrangement grammar; that needs
a separate positive fixture below.

## Required first-qualification fixtures (not generated or approved here)

Preregistered recipe for the initial qualified profile: saved build
`26.2.2.5885`, FL2026 era, header format 0, 96 PPQ, 4/4 meter, one constant
base tempo. All fixtures use only empty built-in Samplers and an approved
baseline copy, and follow the genuine-fixture and approval sequence below.
Each candidate must be re-saved in `26.2.2.5885` with target-build
provenance; historical F13 alone does not establish the `26.2.2.5885`
single-arrangement layout, which must be demonstrated by an approved
target-build fixture before extraction accepts it.

- **`ARR-SINGLE-CONTROL` single-arrangement target-build control (required;
  unnamed pending approval packet):** an independent copy of historical F13
  opened and re-saved unchanged in `26.2.2.5885`, with no arrangement,
  placement, audio, tempo or meter change. Record matching-build
  About/executable provenance, frozen baseline GUI facts (one arrangement,
  four one-bar pattern placements A/A/B/C on Track 1, 130 BPM, 96 PPQ, 4/4),
  raw and sanitized hashes, verified registration payload/framing length,
  and target-build sanitized framing read-only. Compare structure and
  measurements with historical F13 separately from GUI facts. Expected
  result: confirms the `26.2.2.5885` single-arrangement layout and raw
  pattern endpoint (four consecutive 88-byte records, endpoint tick 1536 if
  confirmed by target-build bytes rather than assumed from historical F13).
  It does not qualify a second arrangement, audio, tempo/meter changes or
  extracted zero. If provenance or frame does not match, mark it blocked and
  do not use historical F13 as a cross-build substitute. This gate must pass
  before `ARR-MULTI-PATTERN` and before `ARR-TEMPO-REFUSAL`/`ARR-METER-REFUSAL`
  rely on an independently qualified raw pattern endpoint.
- **`ARR-MULTI-PATTERN` positive multi-arrangement span fixture (required;
  unnamed pending approval packet):** two pattern-only arrangements with
  distinct endpoints and a GUI-recorded current arrangement; no audio clip,
  no tempo change, no meter change, no unqualified payload. Expected raw
  endpoints, arrangement count and current arrangement are recorded from the
  matching-build GUI before saving and before any byte inspection. Make the
  current arrangement the shorter one so current-marker selection and
  longest-extent fallback are distinguishable. Expected result: per-arrangement
  `patternEndTick` `extracted`; `spanBars` and `nominalSeconds` `inferred`/`low`
  with their methods; and `effective` selected from the qualified current
  arrangement only if a stored current-arrangement marker qualifies, otherwise
  the longest-extent fallback stays `inferred`/`low` with its method. This
  gate runs only after `ARR-SINGLE-CONTROL` qualifies the target-build
  single-arrangement layout. This is the only fixture allowed to qualify the
  two-arrangement layout, and it must pass before extraction accepts that
  layout.
- **`ARR-AUDIO-REFUSAL` audio-clip control (separate refusal control):** one
  audio-clip placement in an otherwise qualified single-arrangement profile,
  with no second arrangement, tempo change or meter change; expected
  `unsupported` for the affected scope with no partial numeric summary.
- **`ARR-TEMPO-REFUSAL` tempo-change control (separate refusal control):** one
  tempo change in an otherwise qualified single-arrangement profile, with no
  audio clip, second arrangement or meter change; expected the raw tick
  endpoint independently qualified by `ARR-SINGLE-CONTROL` available and
  nominal conversion `unsupported`/`unavailable` with no partial numeric
  summary for the refused scope.
- **`ARR-METER-REFUSAL` alternate-meter control (separate refusal control):**
  one alternate meter in an otherwise qualified single-arrangement profile,
  with no audio clip, second arrangement or tempo change; preserves only raw
  pattern facts independently qualified by `ARR-SINGLE-CONTROL` in the target
  build; expected bars/nominal conversion `unsupported` with no partial
  numeric summary for the refused scope.
- Each recipe preregisters the exact arrangement gestures, placement
  readouts, the one audio or tempo or meter input for a control (none for
  `ARR-SINGLE-CONTROL` or `ARR-MULTI-PATTERN`) and expected raw endpoints
  before creation or byte inspection. Keep the positive `ARR-MULTI-PATTERN`
  fixture free of refusal triggers; do not bundle audio, tempo or meter
  changes into it.

No filename, hash, byte size or expectation for `ARR-SINGLE-CONTROL`,
`ARR-MULTI-PATTERN` or `ARR-AUDIO-REFUSAL`/`ARR-TEMPO-REFUSAL`/`ARR-METER-REFUSAL`
is preregistered by this PR, and none is approved until its own exact
approval packet. Do not fabricate them from another build, from oracle
agreement, or from personal production projects.

## Still-needed later-era fixtures (pending inventory; no hashes preregistered here)

First-profile `26.2.2.5885` slots are preregistered in the
[controlled fixture preregistration](arrangement-duration-fixture-preregistration.md);
the five slots remain unfilled. Awaiting the separate FL20 through FL23
owner-inventory thread. Do not re-search the PC for `.flp` files. That thread reported 2,938 owner files
(FL20 632, FL21 853, FL2024 675, FL2025 455, FL2026 289, FL12 34; no FL22
or FL23 saves exist because Image-Line skipped those numbers). Once it
reports paths for collection, preregister in a later packet (never in this
design PR), each under the genuine-fixture rules in the parent design:

- Per era that supports Playlist arrangements (at minimum FL20, FL21
  through FL23 and FL2024 through FL2025 representatives, plus any second
  26.x representative the inventory surfaces): one positive multi-arrangement
  pattern-only save (two pattern-only arrangements with distinct placements,
  constant tempo, 4/4, and a GUI-recorded current arrangement), one
  untouched-arrangement control, and separate audio-clip, tempo-change and
  alternate-meter refusal controls.
- Each recipe preregisters the exact arrangement gestures, placement
  readouts, the one audio or tempo or meter input for a control (none for the
  positive multi-arrangement save) and expected raw endpoints before creation
  or byte inspection.
- Each fixture needs its own exact approval; era framing never inherits
  field support.

No hash, filename or expectation for those era fixtures is preregistered
by this PR. Do not fabricate them from another build, from oracle
agreement, or from personal production projects.

## Evidence and approval sequence for any new fixture

1. Preregister the recipe privately (baseline copy, exact build, tempo and
   PPQ, arrangement count and current arrangement, placements with bar and
   beat readouts, the one audio or tempo or meter gesture for a refusal
   control or none for `ARR-SINGLE-CONTROL` or the pattern-only positive
   fixture, expected raw endpoints) before creation or byte inspection.
   Record the matching FL Studio executable and build provenance privately.
2. Save once through the matching GUI; record GUI facts (arrangement names
   and order, current arrangement, pattern placements per arrangement,
   audio lane readouts where a control uses audio, tempo and meter readouts,
   PPQ) before saving and before any byte or parser or oracle inspection. Do
   not play the project.
3. Hash the original. Sanitize only narrowly identified registration and
   project-data fields; prove every retained event byte-identical by
   direct-splice comparison with FLdt correction. Reopen sanitized in the
   matching build without saving or playback; require all registered facts
   and hashes unchanged.
4. Inspect sanitized bytes read-only: complete event framing, arrangement
   payload count and order, per-arrangement record framing, current
   arrangement marker if one exists, clip-kind bytes, tempo and meter
   record framing, label encoding, and explicit separation of GUI facts
   from structural observations. Run pyflp-community and flpkit
   differentials as test-time oracles only; disagreement never revises GUI
   expectations.
5. Prepare `FIXTURE_APPROVAL.md` with exact filenames, sizes, SHA-256,
   expectation-file hash, provenance and license, sanitation inventory and
   bounded privacy review (Latin-1 plus both UTF-16LE alignments; no
   registration, non-Public home path, account, email, embedded audio or
   image, nonempty unexpected sample or note payload; opaque state noted
   as not exhaustively decoded). Keep raw saves, screenshots and detailed
   receipts private.
6. Ask the owner to approve those exact bytes and expectations. Only after
   exact approval, publish in a focused corpus PR: force-add named FLPs,
   update the manifest and the privacy allowlist at their approved hashes,
   preserve all existing hashes, and keep the design and parser unchanged
   in that PR. A design or parser PR is never privacy approval.

## Constructed defense cases (no GUI proof)

In-memory byte arrays only (never committed FLPs without their own
approval): missing, duplicate and orphan arrangement payloads, second
payloads with unfamiliar framing, audio and unknown clip kinds,
tempo-change and meter-change records, unfamiliar track tokens and
references, contradictory lengths and references, truncated blobs with
declared length beyond remaining data, oversized blob and total ceilings,
wrong PPQ and format and header counts, duplicate saved IDs and version
markers, and familiar-but-unqualified saves refused as non-zero. They
verify refusal defenses; they never qualify a layout, a binding, an era,
or an empty-arrangement rule.
