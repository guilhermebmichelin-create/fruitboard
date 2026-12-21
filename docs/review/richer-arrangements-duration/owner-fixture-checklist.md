# PP-3 slice 4 owner fixture checklist

Status: **Owner working checklist; no candidate created or approved.** Prepared
against `main` at `a6a579b9` after merged [slice-4
preregistration](arrangement-duration-fixture-preregistration.md) (PR #644).
Related issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399);
this document does not close it. It adds no FLP bytes, creates no fixture,
changes no corpus/manifest/privacy allowlist or expectation file, and
authorizes no parser or application work. The parent [design](README.md),
[fixture plan](fixture-plan.md), and [preregistration](arrangement-duration-fixture-preregistration.md)
remain the controlling documents; this page only turns them into an owner
checklist.

## Fixed profile and source boundary

- Exact saved profile: FL Studio `26.1.0.5530` (FL2026), header format `0`,
  PPQ `96`, `4/4` meter, one constant base tempo (`130` BPM for the positive
  control), and empty built-in Samplers plus the registered change only.
- Baseline for every slot: an independent copy of approved F13
  `FIX-FL2026-PATTERNS.flp`, 47,449 bytes, SHA-256
  `227b44e0a409e067f59d0e21da7c187537e242e45c48ad015e9396aadc005c2a`.
  Never edit or overwrite F13. Its GUI record is four one-bar pattern clips on
  Track 1 in order A, A, B, C; it is the single-arrangement span baseline only.
- Before each save, record the About/build display and the actual FL Studio
  executable SHA-256. A prior slice-3 record lists `a3ef478a54d660d763113b04dae0a8b985e8610eca213eb3bf0222eed5df4b67`
  for `26.1.0.5530`; record and verify the executable actually used for each
  candidate rather than assuming that historical hash.
- Stop and mark a slot blocked if the installed build differs, the GUI cannot
  establish a registered fact, or the single registered change cannot be made
  without another change. Other 26.x builds, other eras, other PPQ values, and
  oracle guesses are not substitutes.

## Slots: exact gestures and expected facts

Freeze every GUI readout and expected status below in the private receipt
**before saving** and **before inspecting any bytes or oracle output**.

| Slot | Registered GUI gesture (one controlled change from an F13 copy) | GUI facts to freeze before save | Expected facts and refusal boundary |
| --- | --- | --- | --- |
| `ARR-MULTI-PATTERN` | In the Playlist GUI, create two pattern-only arrangements with distinct endpoints. Make the GUI-current arrangement shorter than the other. Keep one constant tempo, 4/4, no audio clip, no tempo change, and no meter change. | Arrangement count (`2`), order, and current arrangement; every pattern placement's start and end readouts (and bar/beat readouts shown); base tempo, PPQ, meter, and build/executable hash. | The only slot allowed to qualify the two-arrangement layout. Per-arrangement `patternEndTick` is `extracted` and matches the GUI; it is the greatest start plus length, never summed clip lengths. `spanBars` and `nominalSeconds` are `inferred`, `low` confidence, with named methods and stated assumptions. `isCurrent` is `extracted` only if a stored marker is recognized and matches the GUI; otherwise `unavailable`. `effective.arrangementIndex` uses the qualified current marker when available; if the marker is verified absent, the unique longest arrangement is `inferred`/`low` with `longest-non-empty-arrangement-fallback`. Ties, unrecognized markers, or a marker contradicting the GUI stay unknown. |
| `ARR-AUDIO-REFUSAL` | Keep one arrangement and add exactly one audio-clip placement using synthetic audio only; no personal audio file, second arrangement, tempo change, or meter change. | Visible audio-clip placement/readout and all pattern placements; confirm no other change. | Affected arrangement scope is `unsupported` with no partial numeric arrangement summary. If FL Studio requires a personal path or the sanitized candidate cannot reopen with its registered facts, mark the slot blocked; do not commit audio or a private path. |
| `ARR-TEMPO-REFUSAL` | Keep one arrangement with its pattern placements and 4/4 meter; add exactly one GUI-visible tempo change. No audio clip, second arrangement, or meter change. | GUI tempo readout and its position; all pattern placements; confirm no other change. | Preserve the independently qualified raw pattern endpoint. Do not emit `nominalSeconds` for the tempo-changing scope; it is `unsupported` or `unavailable` as settled by the implementation gate. Do not infer a constant-tempo conversion across the change or emit a partial numeric summary. |
| `ARR-METER-REFUSAL` | Keep one arrangement with its pattern placements and constant base tempo; add exactly one GUI-visible alternate-meter change. No audio clip, second arrangement, or tempo change. | GUI meter readout and its position; all pattern placements; confirm no other change. | Preserve only independently qualified raw pattern facts. Bars and nominal conversion for the affected scope are `unsupported`; do not apply the 4/4 formula across the meter change or emit a partial numeric summary. |

All four slots are required and currently unfilled. No final filename, size,
hash, GUI endpoint, readout, or expectation value is assigned here.

## Per-candidate freeze and evidence checklist

Run these in order for each slot; keep raw saves, screenshots, receipts, and
packets private and outside Git and compiler caches.

- [ ] Privately record the slot, F13 copy source hash, exact build/executable
      hash, format, PPQ, tempo, meter, intended arrangement count/order/current
      arrangement, every placement start/end readout, the one permitted change
      for a refusal slot, and expected per-field statuses. Do not set
      expectations from bytes, a parser, or an oracle.
- [ ] Open the independent F13 copy in the matching build; confirm the About
      display and baseline facts; make only the registered GUI change; do not
      play the project.
- [ ] Capture the matching-build GUI facts before saving. Save once to a
      private candidate path and record its raw SHA-256.
- [ ] Reopen the raw save in the same build without saving or playback; verify
      the registered GUI facts and the unchanged raw hash. A changed or
      unobservable fact makes the candidate inconclusive.
- [ ] Sanitize only the exact-build registration event: for `26.1.0.5530`
      saves this is the 16-byte event payload plus 2 framing bytes with the
      required FLdt length correction. Do not rewrite arrangement, pattern,
      audio, tempo, or meter content. Prove every retained event is
      byte-identical by direct-splice comparison and record the inventory.
- [ ] Reopen the sanitized candidate in the same build without saving or
      playback; confirm the same registered GUI facts and unchanged sanitized
      hash.
- [ ] Only after GUI facts and both hashes are frozen, inspect sanitized bytes
      read-only. Keep structural observations separate from GUI facts. Run
      PyFLP-community `2.3.0` and flpkit `0.9.0` only as test-time
      differential oracles; disagreement is an unresolved finding, never
      permission to edit GUI expectations.
- [ ] Run the bounded privacy review and prepare one private
      `FIXTURE_APPROVAL.md` packet for the exact candidate; request Gui's
      written approval of those exact bytes and expectations.
- [ ] Only after exact written approval, publish in a separate focused corpus
      PR: approved FLPs, expectation records, manifest entry, and
      hash-specific privacy allowlist entry. Preserve all existing hashes and
      keep parser/application changes out of that PR.

## Approval package contents

Each exact candidate needs its own private `FIXTURE_APPROVAL.md` packet with:

- final candidate filename and byte size;
- raw and sanitized SHA-256 values and the frozen expectation-file SHA-256;
- exact build/executable provenance (About/build display, build
  `26.1.0.5530`, executable SHA-256, header format `0`, PPQ `96`, tempo and
  meter), F13 baseline hash and source/license;
- full GUI receipt: exact gestures used, arrangement count/order/current
  arrangement, every relevant placement readout, refusal readout/position,
  and confirmation of no playback;
- raw and sanitized reopen receipts showing unchanged hashes and facts;
- sanitation inventory with removed bytes, FLdt correction, and direct-splice
  byte-identity proof for every retained event;
- oracle results recorded separately from GUI facts, including any missing
  coverage or disagreement;
- bounded privacy findings from Latin-1 and both UTF-16LE alignments for
  registration data, non-Public home paths, account identifiers, email,
  embedded audio/images, and unexpected nonempty sample/note payloads; record
  opaque state as not exhaustively decoded. No private audio or paths enter
  the packet or repository.

## Blockers and stop rules

- **Build availability:** slice 4 is pinned to FL Studio `26.1.0.5530`.
  Merged PR #645 records the installed build `26.2.2.5885` for the slice-2 MIDI
  profile and does not amend slice 4. If `26.1.0.5530` is not available, the
  executable/About display does not match, or only another build is installed,
  stop and mark the affected slot blocked. Any profile change needs its own
  preregistration and owner approval; do not reuse another build's save.
- **No substitutes:** existing F13, F11/F12, F16/F17, F23, F18-F21, F01/F04/F06,
  and FB controls cannot fill any of the four slots. An unfilled or blocked
  slot leaves its assertion unqualified; implementation must not begin before
  all four exact fixtures and expectations are approved.
- **One class at a time:** each refusal slot must contain only its single
  registered audio, tempo, or meter change. If the GUI cannot create or
  preserve the one-variable contrast, record the limitation and mark the slot
  blocked; no hand-edited FLP, oracle guess, extra feature, or personal
  production project is permitted.
- **Audio/privacy stop:** if the audio-clip control requires a personal path or
  the sanitized candidate cannot reopen with its registered facts, mark it
  blocked and do not commit audio or a private path. A failed sanitation,
  reopen, or privacy check makes the candidate ineligible.
- **Marker ambiguity is not a guess:** an unrecognized or GUI-contradicting
  current marker, or tied longest arrangements, leaves effective selection
  unknown; `isCurrent` and `effective` are never promoted to `extracted`
  without the qualified match.

No build, cache, or fixture generation is needed for this checklist. Future
fixture work must keep evidence outside disposable caches, maintain the 30 GiB
reserve, and follow the single-owner cache and exclusive-window rules in
[`DEVELOPMENT.md`](../../../DEVELOPMENT.md).
