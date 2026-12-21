# PP-3 slice 5 fixture gate: generator names for other eras

Status: **Preregistered candidates and proposed future slots; no new fixture
generated or approved; all four target-build `26.2.2.5885` slots remain
unfilled (2026-12-21 readiness audit: [readiness audit](../pp3-slices-3-5-fixture-readiness-20261221.md)).** Parent [design](README.md). Planning source:
`35ce6c05`. This PR adds no FLP bytes and approves no fixture. A separate
fixture PR is required for any new file. All hashes, bytes, provenance,
license and GUI expectations below are owned by the
[manifest](../../../fixtures/parser-corpus/manifest.md) and the frozen
expectation files; this plan only records their candidacy and future roles
for slice 5. No existing expectation is rewritten here.

For the four new first-profile GUI cases, see the [controlled fixture
preregistration](generator-names-fixture-preregistration.md) and
[owner checklist](owner-fixture-checklist.md). Their `26.2.2.5885` slots are
`GEN-PRIMARY-CLASS-LABEL`, `GEN-MULTI-DEFAULT`, `GEN-CLIP-REFUSAL` and
`GEN-WRAPPER-REFUSAL` (the last is refusal-only and may be recorded blocked
if no stock-only GUI case exists). They do not replace the existing-corpus
controls below, and no fixture is approved or implementation authorized by
that document.

Owner decisions of 2026-12-16 apply (PP-2 and PP-3; PP-2 voice calls 11:44
and 11:45 BRT, PP-3 11:47 BRT), recorded in
`docs/review/owner-decisions-20261216.md` with matching annotations in
`docs/review/owner-open-questions-20261215.md` on `main`. Older FL versions
matter to the owner's real projects; existing
owner FL 20-23 files can serve as era fixtures without installing old FL
Studio because parser tests read only the FLP file with a test-time PyFLP
oracle. No new save is generated in FL 20/21.
FL 22 and FL 23 version numbers were skipped by Image-Line (21 to 2024),
so no FL 22/FL 23 saves exist; the owner's projects from that period are
FL 21 saves and belong in the FL 21 row only. Do not fabricate FL 22 or
FL 23 fixtures.

## Existing approved candidates (unchanged)

No existing file with a non-Sampler stored native generator class exists
in FL 2024 or FL 2025, and no FL 20/FL 21 genuine save is committed. The
files below are preregistered by slot, exact filename and path
(`fixtures/parser-corpus/<file>`) for the stated slice-5 role and the
exact assertion the future implementation slice must satisfy. Bytes and
SHA-256 are unchanged and remain as recorded in the manifest.

| Slot / file | Era / registered GUI scope | Slice-5 role | Assertion the implementation must satisfy |
| --- | --- | --- | --- |
| F01 `FIX-BASE-MIN.flp` | FL 2024 `24.1.0.4225`, 120 BPM, one empty built-in Sampler, stored label `Sampler`, empty generator class | FL 2024 default Sampler and label-vs-class control | Current generator names `unsupported` (`GENERATOR_NAMES_UNVERIFIED_BUILD`); after the FL 2024 gate, label `Sampler` remains extracted `channelNames` while generator `Sampler` is separately `inferred`, never copied from the label |
| F04 `FIX-FL2024-A.flp` | FL 2024 `24.1.0.4225`, 140 BPM, one built-in Sampler | FL 2024 tempo/control | Tempo 140 never qualifies or changes generator names; current and pre-gate behavior stays unsupported; after gate, same class rule as F01 independent of BPM |
| F05 `FIX-FL2024-B.flp` | FL 2024 `24.1.0.4225`, 141 BPM, one built-in Sampler | FL 2024 tempo-pair control | The 140/141 BPM pair never supplies generator evidence; generator rule is independent of tempo |
| F07 `FIX-RB-TRUNC.flp` | Derived from F01 by final-byte deletion | Refusal/length discipline | Typed failed outcome keeps generator field failed; no partial extracted name |
| F08 `FIX-RB-UNKNOWN.flp` | Derived from F01, inserted event id 255 | Refusal/length discipline | Partial outcome with `UNSUPPORTED_EVENT` preserves basic metadata; unknown event never becomes a generator name |
| F09 `FIX-RB-MALFORM.flp` | Derived from F01, malformed event length | Refusal/length discipline | Typed failed outcome keeps generator field failed; no guessed class |
| F10 `FIX-RB-LIMIT.flp` | Derived from F01, declared channel count 65535 | Refusal/limit discipline | Typed channel-count limit failure keeps generator field failed; no allocation or extracted name |
| F06 `FIX-FL2025-MIN.flp` | FL 2025 `25.1.3.4922`, 130 BPM, one empty built-in Sampler, no stored label, empty generator class | FL 2025 default Sampler control | Current channel label `Sampler` is inferred by the separate label rule while generator names stay `unsupported` (`GENERATOR_NAMES_UNVERIFIED_BUILD`); label inference never becomes generator extraction |
| F22 `FIX-FL2025-MULTISAMPLER.flp` | FL 2025 `25.1.3.4922`, 130 BPM, three cloned empty Samplers, three empty generator class events, no stored labels | FL 2025 duplicate/default control | Current generator names remain `unsupported` despite three empty class records; after FL 2025 gate, three literal inferred `Sampler` values, never extracted or numbered suffix |
| FB4922-B.flp | FL 2025 `25.1.3.4922`, five-field GUI observation, stored label `Compatibility Sampler`, empty class | FL 2025 stored-label control | Stored channel label is extracted; current generator names `unsupported`; label and sample/tempo fields never supply generator names |
| FB4922-N.flp | FL 2025 `25.1.3.4922`, stored label `Compatibility Renamed`, empty class | FL 2025 renamed-label control | Renamed editable label stays extracted text in `channelNames`; after gate generator default remains literal `Sampler`, not the renamed label |
| FB4922-S.flp | FL 2025 `25.1.3.4922`, stored label `Compatibility Sampler`, sample reference | FL 2025 sample-reference control | Sample path/text never becomes a generator name; current generator names unsupported |
| FB4922-T.flp | FL 2025 `25.1.3.4922`, 131 BPM, stored label `Compatibility Sampler`, empty class | FL 2025 tempo control | Tempo change never qualifies generator names; current unsupported and post-gate default independent of BPM |
| F11 `FIX-FL2026-MIN.flp` | FL 2026 `26.1.0.5530`, 130 BPM, one empty built-in Sampler, no stored label | FL 2026 qualified default baseline | Generator names `inferred` value `["Sampler"]`, method `sampler-generator-default-for-known-build`, `high` confidence |
| F12 `FIX-FL2026-SAMPLE.flp` | FL 2026 `26.1.0.5530`, 137 BPM, stored label `Fixture Sample A`, sample reference, empty class | FL 2026 explicit-label and sample control | Generator remains inferred literal `Sampler`; explicit label and sample path are separate fields, never generator class |
| F13 `FIX-FL2026-PATTERNS.flp` | FL 2026 `26.1.0.5530`, 130 BPM, one empty Sampler, three named patterns, four placements | FL 2026 pattern non-source control | Pattern/placement names and counts never become generator names; default remains inferred `Sampler` |
| F14 `FIX-FL2026-3XOSC.flp` | FL 2026 `26.1.0.5530`, 130 BPM, one unchanged Sampler plus one `3x Osc` renamed `Fixture Synth A` | FL 2026 primary positive class/label separation | Qualified exact profile: item 0 Sampler `inferred` method `sampler-generator-default-for-known-build`/`high`; item 1 `3x Osc` `extracted`; aggregate `inferred`, mixed method, `medium`; label `Fixture Synth A` stays `channelNames` only |
| F15 `FIX-FL2026-MULTISAMPLER.flp` | FL 2026 `26.1.0.5530`, 130 BPM, three cloned empty Samplers, no stored labels | FL 2026 duplicate/default control | Three inferred generator values literal `Sampler`, no position suffix; labels inferred through separate `channelNames` rule |
| F16 `FIX-FL2026-NOTES.flp` | FL 2026 `26.1.0.5530`, two empty Samplers with stored labels `Fixture Notes One` / `Fixture Notes Two` | FL 2026 stored-label and generator-list control | Frozen expectation lists generators `["Sampler","Sampler"]`; stored labels stay text, never generator classes; default inference keeps literal `Sampler` |
| F17 `FIX-FL2026-NAMED-EMPTY.flp` | FL 2026 `26.1.0.5530`, one empty Sampler, named empty pattern, no note payload | FL 2026 absent-content control | Frozen expectation lists generator `["Sampler"]`; absent note payload/pattern naming never alters generator inference or become extracted class |
| F23 `FIX-FL2026-AUTOMATION.flp` | FL 2026 `26.1.0.5530`, one Sampler plus one type-5 automation clip with empty event 201 | FL 2026 non-Sampler type refusal | Aggregate generator names `unsupported` (`GENERATOR_CLASS_UNVERIFIED`); item 0 may infer Sampler, item 1 stays unsupported; clip empty class/label `Sampler - Channel volume` never becomes generator `Sampler` |
| F48 `FIX-FL2026-AUTO-REMOVED.flp` | FL 2026 `26.1.0.5530`, both automation definitions deleted, only empty Sampler remains | FL 2026 empty-clip-set control | Generator names inferred `["Sampler"]`; removed clips contribute no generator/residual class |
| FB5530-B.flp | FL 2026 `26.1.0.5530`, stored label `Compatibility Sampler`, empty class | FL 2026 stored-label control | Five-field GUI control only; channel label extracted, generator default inferred under current rule; no extra generator oracle claimed |
| FB5530-N.flp | FL 2026 `26.1.0.5530`, stored label `Compatibility Renamed`, empty class | FL 2026 renamed-label control | Renamed label extracted only in `channelNames`; generator default remains inferred `Sampler`, not label |
| FB5530-S.flp | FL 2026 `26.1.0.5530`, stored label `Compatibility Sampler`, sample reference | FL 2026 sample-reference control | Sample path never becomes generator; five-field GUI control only |
| FB5530-T.flp | FL 2026 `26.1.0.5530`, 131 BPM, stored label `Compatibility Sampler`, empty class | FL 2026 tempo control | Tempo pair never changes generator inference; five-field GUI control only |
| FB5530-Notes.flp | FL 2026 `26.1.0.5530`, 131 BPM, one stored `Compatibility Sampler`, three piano-roll notes | FL 2026 notes non-source control | Notes/default generator inference are separate; note content never generator name |
| FB5530-Plugin.flp | FL 2026 `26.1.0.5530`, second channel added `3x Osc` (stored label and class both `3x Osc`) | FL 2026 second-class corroboration | Class and label are equal text but independent fields; existing parser test checks `channelGeneratorNames.value[1] == "3x Osc"`; F14 remains primary label-separation oracle |
| FB5530-Mixer.flp | FL 2026 `26.1.0.5530`, routed to Insert 1, stored label `Compatibility Sampler` | FL 2026 mixer non-source control | Mixer routing/insert names never become generator names; five-field GUI control only |

Other approved note/automation/mixer rows (F18-F21, F24-F47) remain
non-source controls for generator names and are unchanged by this PR.

## Proposed future genuine-save slots (not committed, no hashes)

These are the next free proposed public slots after F48. Recheck manifest
allocation before use; no file, byte count, SHA-256 or approval exists for
them here. Filenames are placeholders pending owner-approved collection;
the qualifying bytes and exact expectations must be frozen in a later
approval packet.

| Proposed slot / file | Era / build profile | Source and preregistered recipe | Required future assertion after approval and gate |
| --- | --- | --- | --- |
| F49 `FIX-FL2024-3XOSC.flp` | FL 2024, exact `24.1.0.4225` (installed matching build) | Independent approved F01 copy opened in matching FL Studio 2024 GUI; keep 120 BPM and original empty Sampler unchanged; add stock built-in `3x Osc`, rename editable label `Fixture Synth A`; no notes, sample file, playlist, effects, external plugin or playback. GUI must show labels `["Sampler","Fixture Synth A"]`, generator identities `["Sampler","3x Osc"]`, File `(none)` for both. If the matching build lacks or exposes a different class/type, stop and record the finding before amending registration. | After exact approval and gate passes for 24.1.0.4225: type-0 Sampler with explicit empty event 201 reports inferred literal `Sampler`; type-2 channel with stored `3x Osc` reports extracted `3x Osc`; label `Fixture Synth A` stays `channelNames` only; other classes/types remain unsupported. Existing F01/F04/F05 default controls corroborate empty class behavior. |
| F50 `FIX-FL2025-3XOSC.flp` | FL 2025, exact `25.1.3.4922` (installed matching build) | Independent approved F06 copy opened in matching FL Studio 2025 GUI; keep 130 BPM and original empty Sampler unchanged; add stock built-in `3x Osc`, rename editable label `Fixture Synth A`; no notes, sample file, playlist, effects, external plugin or playback. GUI must show labels `["Sampler","Fixture Synth A"]`, generator identities `["Sampler","3x Osc"]`, File `(none)` for both. Stop and record any different class/type before amending registration. | After exact approval and gate passes for 25.1.3.4922: type-0 explicit empty event 201 reports inferred literal `Sampler`; type-2 stored `3x Osc` reports extracted `3x Osc`; label stays `channelNames` only; other classes/types remain unsupported. Existing F06/F22/FB4922 controls corroborate default/label/duplicate behavior. |
| F51 `FIX-FL20-GENERATOR.flp` | FL 20, owner-existing genuine save under PP-2; no old install and no new save generated | Owner or separate inventory thread supplies an existing genuine FL 20 save; this PR does not search for it. Use only an exact owner-approved file or explicitly approved minimized/sanitized derivative after privacy review. Prefer a file containing one unchanged built-in Sampler/default channel and one non-Sampler native generator channel whose stored class differs from its editable label; record owner-confirmed facts and freeze independent test-time PyFLP/flpkit reads before implementation. If only one role exists, qualify only that observed role or preregister another file; never synthesize a class name or FL Studio GUI claim. | After exact owner approval and FL 20 gate: only stored native class text actually observed and preregistered may be `extracted`; literal `Sampler` may be `inferred` only for verified type-0 plus explicit empty class; all other classes/types, wrappers and unverified FL 20 builds stay unsupported. No named value is claimed by this PR. |
| F52 `FIX-FL21-GENERATOR.flp` | FL 21 (actual major 21 saved version; including owner projects colloquially called FL 22/FL 23); no old install and no new save generated | Same PP-2 owner-existing collection and privacy/expectation rules as F51, for a genuine FL 21 save. No FL 22 or FL 23 slot exists because those version numbers were skipped and no such saves exist. Prefer one default Sampler channel and one non-Sampler native generator channel with stored class distinct from label; freeze owner facts and independent test-time oracle differential corroboration before implementation. | After exact owner approval and FL 21 gate: only observed/qualified stored native class text as `extracted` and qualified default `Sampler` as `inferred`; all other classes/types, wrappers and unverified FL 21-23 builds stay unsupported. No named value is claimed by this PR. |

FL 2026 exact `26.1.0.5530` needs no new proposed slot: F14 and the listed
controls are already approved. Its existing type-2 `Fruity Wrapper`
hosted-name path (checked event 213 wrapper metadata validated against
saved plugin references; constructed tests only) is preserved unchanged
without a new genuine wrapper fixture. The installed first-profile target
`26.2.2.5885` has the four separately preregistered `GEN-*` slots above (not
created, hashed or approved here); they are not F49-F52. Pending
representatives `25.2.4.5242`
(FL 2025 family) and `26.1.1.5547` (FL 2026 family) remain unqualified and
are not preregistered by hash here; a genuine save for either needs a
later preregistration and its own gate before expansion. Other generator
classes beyond observed `3x Osc` and the literal Sampler default are
likewise not preregistered by this design.

## Per-era permitted names after qualification

| Era | Current qualified names | Future permitted names after this slice's gate | Never permitted without its own evidence |
| --- | --- | --- | --- |
| FL 20 | None (`unsupported`) | Only classes observed and frozen in an approved F51-equivalent file; inferred `Sampler` only if verified type-0 empty class is observed | Guessed `3x Osc`, arbitrary plugin names, wrapper hosted names, label-derived names |
| FL 21 | None (`unsupported`) | Only classes observed and frozen in an approved F52-equivalent file; inferred `Sampler` only if verified type-0 empty class is observed | Same as FL 20; no FL 22/FL 23 fixtures or names |
| FL 2024 | None (`unsupported`) | Inferred literal `Sampler` for verified type-0 empty class; extracted `3x Osc` only after F49 confirms it | Other native classes, wrapper names, labels, sample/pattern/mixer text |
| FL 2025 | None (`unsupported`) | Inferred literal `Sampler` for verified type-0 empty class; extracted `3x Osc` only after F50 confirms it | Other native classes, wrapper names, labels, sample/pattern/mixer text, 25.2.4 claims |
| FL 2026 | `Sampler` inferred; `3x Osc` extracted; preserved existing wrapper-hosted path for exact `26.1.0.5530` | Exact 26.1.0.5530 unchanged, including the existing wrapper-hosted path; other exact profiles only after their own future gate | Other native classes, wrapper hosted names outside the preserved exact-build path, clip/audio defaults, unverified 26.x inference, labels |

## Exact bytes and hashes (recomputed from committed files, unchanged)

Every SHA-256 below was recomputed from the committed bytes, checked to be
exactly 64 lowercase hex characters, and matched to the existing manifest
row. No fixture bytes change in this PR.

| Slot / exact committed file | Bytes | SHA-256 |
| --- | ---: | --- |
| F01 `FIX-BASE-MIN.flp` | 111315 | `d3caba4e6e1a2cd47074b7b6e0f115d9d896e6da2e95705baff0777ef06b30ae` |
| F04 `FIX-FL2024-A.flp` | 111342 | `02ed4f6fc4e3f471a7f0619ac31e64049eb34d9eaccc4b6bded15300b5644b72` |
| F05 `FIX-FL2024-B.flp` | 111342 | `347aedcb7cc503a3f166bca2fa8e6c03099fc18de958e70a9cd2834c73a9fed7` |
| F07 `FIX-RB-TRUNC.flp` | 111314 | `38837f28cf0723434b9a089decc617af8e0069e19b12bd8d6d4cee612e59a9cd` |
| F08 `FIX-RB-UNKNOWN.flp` | 111317 | `06c5b2c4cc6c2f2b647cb40bb745d2c2f5d92293aa36daab6e05b62d0ab0e9f6` |
| F09 `FIX-RB-MALFORM.flp` | 111317 | `561fd951e783bcb111980f33ee287a5da928ea2f3770d97fced01823deedbb45` |
| F10 `FIX-RB-LIMIT.flp` | 111315 | `950fb8dbd33b090d5f78c9b3c635a4cc316a3aa36d4fd1d44913674addefa743` |
| F06 `FIX-FL2025-MIN.flp` | 46460 | `745f3cbb7ec095b8e03ab010ad6463c90e2c3616d4d671b868ef6fdbc9fe5fc5` |
| F22 `FIX-FL2025-MULTISAMPLER.flp` | 48062 | `2216b6d131360c0cafb20d2bee2ab82c0217e21303c3a1260c5c8f4a7cd42eeb` |
| FB `FB4922-B.flp` | 46363 | `45b7961b67ee00af762816ba649d5a6b96895f69c492edfd6b6d83a38372a7ff` |
| FB `FB4922-N.flp` | 46363 | `3b272586187541f9f7c6d87833b290f23c4f1a8eec239325925d247278b58e79` |
| FB `FB4922-S.flp` | 46530 | `c444573d8bb3481310727e813add46bd09a74038c8cdc79f5b7466c18ea81c7e` |
| FB `FB4922-T.flp` | 46363 | `b57601444a8826694256b4f2b23b1e7047dbd7189ca9878c225b7913ccbb1e9e` |
| F11 `FIX-FL2026-MIN.flp` | 46589 | `e0471d55032b7dfaa8bbcd496c487147149b9ce18e0b250882cc6f67f47480ee` |
| F12 `FIX-FL2026-SAMPLE.flp` | 46703 | `dc11a613e34f2ec4918addf1ec2562d6a2c75ebc8c322f56bcb42d280e607b39` |
| F13 `FIX-FL2026-PATTERNS.flp` | 47449 | `227b44e0a409e067f59d0e21da7c187537e242e45c48ad015e9396aadc005c2a` |
| F14 `FIX-FL2026-3XOSC.flp` | 47881 | `d4acf044b447ff578a59070c2020aeacf5a473de2ce97821e8d2dc25a5904ec5` |
| F15 `FIX-FL2026-MULTISAMPLER.flp` | 48263 | `d9f09c8f61293ce1ea95ee925af0bdb67b4978668cc273966e553cc6f2e5a71e` |
| F16 `FIX-FL2026-NOTES.flp` | 48431 | `be58afee914e10ab95f73f55405d8ea72f607430016a4264ecd1d5a488ef041f` |
| F17 `FIX-FL2026-NAMED-EMPTY.flp` | 46697 | `32cee5af3969d61c54f6bb6703fc1f3406be509d33a81e57b571d1c83cf7f78b` |
| F23 `FIX-FL2026-AUTOMATION.flp` | 47788 | `23b764e4220fc5e48ffbd4a99c602bda092c032ef35b9b2d5b785250b622cf7f` |
| F48 `FIX-FL2026-AUTO-REMOVED.flp` | 46593 | `99411e15d5004a24e0566fb9562a748797df749e1ed146a3950a241f3c043c0b` |
| FB `FB5530-B.flp` | 46474 | `b67a7df28d3e88f075204bc99793f3d0c6e70b1620ef14f0495950eaafc7cad8` |
| FB `FB5530-N.flp` | 46474 | `77e0cee2964d823e75d7374386b9c22cfd1967dd055a1b17ee3cfdaa05b09b86` |
| FB `FB5530-S.flp` | 46596 | `34f6750b89f948e7b3e911717c272121748384d365be37a1dc68d0a011c2ff0c` |
| FB `FB5530-T.flp` | 46474 | `7c074d0ba669484c7a8e2c60d7a8ba3569ac5203454c958c255d264c636f6a54` |
| FB `FB5530-Notes.flp` | 46551 | `494927a99b95c2bc9aad5e80a14b0d600731f64b83ecfceeac568f39d477f2db` |
| FB `FB5530-Plugin.flp` | 47766 | `65cf26d030893e9639082d6f468cb34b93ef8f84ba75b3486ff94f2e6f6ef59a` |
| FB `FB5530-Mixer.flp` | 46596 | `cb0902bb8575320c19dcc90ac6c0f7832f8214dc975f2ae395dee447c7ee2d88` |

## Frozen independent expectations (unchanged by this PR)

- `fixtures/parser-corpus/pattern-note-expectations.json`: 2,934 bytes,
  SHA-256
  `6a7b161bc9d2d6240887a1ae04d5e0978bb4f9fcf072aa41e803a46b6f9a6295`.
  Records F16/F17 channel labels and generator lists (`["Sampler","Sampler"]`
  and `["Sampler"]`).
- `fixtures/parser-corpus/fl2025-multisampler-expectations.json`: 3,546
  bytes, SHA-256
  `b7715ef0c57a27adc3fcb0c22700fa321d668bd3a2b8eb172cc4486b1621637d`.
  Records F22 three empty generator class events and the current 2025
  unsupported generator-name contract.
- `fixtures/parser-corpus/fl2026-automation-expectations.json`: 5,942
  bytes, SHA-256
  `f59bee2a0f2860cb5fc1739b7381113c2eb0db6d6aec5dc4b3356c1f972b64a9`.
  Records F23 automation clip/generator refusal context; automation counts
  and GUI facts remain separate.
- `fixtures/parser-corpus/cross-build-399-expectations.json`: 4,063 bytes,
  SHA-256
  `34f062c9dab1f45238a4f81543e633c78ba8022d9aaf300197ddda93512386c0`.
  Records only the five GUI-observed fields for the FB supplements; it
  contains no generator-name assertions.

## Evidence and approval sequence for any new fixture

1. Preregister the recipe privately before creation or byte inspection:
   exact intended build/executable provenance for installed FL 2024/2025/2026,
   baseline copy and SHA-256, tempo/PPQ, exact GUI gestures, expected
   channel labels, expected generator identities, empty versus explicit
   class records, and refusal expectations. For FL 20/FL 21, record the
   owner-existing source, exact saved-version family, owner-confirmed facts
   and the no-old-install boundary instead of claiming a matching GUI
   session.
2. For FL 2024/FL 2025 matching builds, save once through the GUI and record
   actual GUI facts before saving and before any byte/parser/oracle
   inspection: channel rows, labels, generator identities, File `(none)`,
   tempo/PPQ, notes/playlist/effects/external-plugin absence. Do not play
   the project. If actual facts differ from the registered recipe, record a
   finding and amend the preregistration before proceeding.
3. For FL 20/FL 21, take only owner-supplied existing genuine saves (do not
   search the PC here). Minimize/sanitize only with explicit owner approval
   of the exact derivative; preserve every retained event byte by
   direct-splice comparison and correct `FLdt` length. Do not claim a
   matching GUI reopen when no matching build is installed; freeze
   owner-confirmed facts plus independent test-time PyFLP/flpkit reads.
4. For FL 2024/FL 2025/FL 2026, hash original and candidate; remove only the
   narrowly identified registration/project-data records plus framing with
   verified direct-splice byte identity. Reopen the sanitized candidate in
   its matching installed build without saving or playback; require all
   registered facts and hashes unchanged. Run bounded Latin-1 and both
   UTF-16LE scans for no registration, non-Public home path, known account,
   email, embedded audio/image signature, nonempty unexpected sample/note
   payload or private text; note that opaque state is not exhaustively
   decoded.
5. Inspect sanitized bytes read-only: complete event framing, event 64/21
   channel declaration order, scoped event 201 class UTF-16LE and event 203
   label separation, type-0 empty class versus type-2 stored class,
   wrapper/type-5 refusal controls and text bounds. Run pyflp-community and
   flpkit differentials as test-time oracles only; disagreement is a
   finding, never authority to revise registered GUI/owner expectations.
6. Prepare `FIXTURE_APPROVAL.md` with exact filenames, sizes, SHA-256,
   expectation-file hash, provenance/license, registered expectations,
   sanitation inventory and bounded privacy review. Keep raw saves,
   screenshots, personal project files and detailed receipts private.
7. Ask the owner to approve those exact bytes and expectations. Only after
   exact approval, publish in a focused corpus PR: force-add named FLPs,
   update the manifest and privacy allowlist at approved hashes, preserve
   all existing hashes, and keep the design/parser unchanged in that PR. A
   design or parser PR is never privacy approval.

## Constructed defense cases (no GUI proof)

In-memory byte arrays only (never committed FLPs without their own
approval): missing, duplicate, malformed, truncated or contradictory event
201 classes; duplicate or contradictory event 21 types; empty event 201 on
type-4 audio clip, type-5 automation clip and unknown types; contradictory
editable labels; unapproved native classes; wrapper class with missing,
duplicate, malformed or oversized event 213 metadata; approved class plus
unapproved sibling; zero channels; wrong saved build/era/PPQ/header count;
pre-11.5 single-byte text; unknown era; oversized text and list ceilings;
and familiar-but-unqualified saves refused as non-zero. The preserved
exact-26.1.0.5530 wrapper-hosted positive path remains covered by its
existing constructed project-facts tests. They verify refusal defenses;
they never qualify a layout, class, binding, era, or default rule.

## Checks and storage boundary

This is a docs-only slice; no local build, Rust test, fixture generation or
local cache write is needed. Required local checks are `pnpm privacy:check`,
`pnpm lint:docs`, `pnpm lint:scripts` and the Node test files; normal
updated-head CI remains the merge gate. Do not change any approved FLP
byte; hash checks are read-only and existing fixture hashes remain
unchanged. Future fixture generation needs its own storage preflight with
the 30 GiB free reserve, explicit single cache ownership and exclusive
matching-build GUI window; private raw saves, owner project material and
screenshots stay outside Git and compiler caches.
