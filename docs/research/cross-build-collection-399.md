# Cross-build genuine-save collection package

Issue: [#399](https://github.com/guilhermebmichelin-create/fruitboard/issues/399).
Parent: [cross-build pilot](cross-build-pilot-399.md).
Frozen registration: [exact candidates and save recipes](cross-build-candidates-411.md).
Direction: [generic-parser decision](decision-generic-parser.md).
Honest limits: [generic-parser era report](generic-parser-era-report-399.md).

Status: **All eight exact-build cases remain uncollected.**
On 2026-12-14 the same four recipes were exercised on each of two already
represented Windows builds, 26.1.0.5530 and 25.1.3.4922. The
[supplemental collection](../review/cross-build-399/README.md) includes
three additional 2026 projects and the desktop open tests. Keep these FB
files separate from the CB registrations below. The blank sheet remains
the starting point for each exact-build observation.

## 0. Stop/go preconditions

Complete this section before installing or authoring anything. Stop and report
instead of working around a failed precondition.

| Precondition                                                   | Required evidence (private)                                  |
| -------------------------------------------------------------- | ------------------------------------------------------------ |
| Lawful installer access for 26.1.1.5547 and 25.2.4.5242        | Archive sign-in or owner-held package with verifiable origin |
| Matching About build per candidate                             | Exact About capture; amend the registration on any mismatch  |
| 30 GiB free reserve after expected output on every used volume | Four-path storage preflight receipt before fixture work      |
| Separate installation folder; existing builds preserved        | Install path plus any shared-settings change recorded        |
| No collection from personal projects or uninspected storage    | Empty-template provenance per case                           |

Run the read-only storage preflight before any heavyweight output:

```text
node scripts/preflight-build-storage.mjs --source <checkout> --build <build-output> --cache <cargo-cache> --evidence <retained-evidence> --estimated-output-gib <GiB>
```

No installation is started by this package. Keep account, session, license
and machine-identity data outside Git.

## 1. Acquisition record (private)

For each candidate installer, record privately: acquisition source and date,
file length, SHA-256, signature verification result, install path, executable
length, SHA-256, version-resource contents and signer. Capture the exact
matching About build string. A different version stops the build's cases until
the registration is amended. An archive filename alone is not executable
identity and never becomes a saved-version claim.

## 2. Authoring checklist per build

Author each build from its own Empty template. Never resave an older-build
fixture as a baseline. Use the private role prefixes `CB26` and `CB25`, not
new corpus F-slots.

Baseline recipe for both builds: **130 BPM**, one built-in empty Sampler
explicitly named `Compatibility Sampler`, File `(none)`, no notes, no
Playlist clips, no recording, no effects, no external plugins. Exactly one
channel must be visible.

| Case   | Starts from                | One intended GUI change only | Intended tempo | Intended channel name   | Intended sample reference      |
| ------ | -------------------------- | ---------------------------- | -------------- | ----------------------- | ------------------------------ |
| CB26-B | 26.1.1.5547 Empty template | None (baseline)              | 130 BPM        | `Compatibility Sampler` | File `(none)`                  |
| CB26-T | Independent copy of CB26-B | Base tempo only              | 131 BPM        | `Compatibility Sampler` | File `(none)`                  |
| CB26-N | Independent copy of CB26-B | Explicit channel name only   | 130 BPM        | `Compatibility Renamed` | File `(none)`                  |
| CB26-S | Independent copy of CB26-B | Load generated silence only  | 130 BPM        | `Compatibility Sampler` | Synthetic path confirmed below |
| CB25-B | 25.2.4.5242 Empty template | None (baseline)              | 130 BPM        | `Compatibility Sampler` | File `(none)`                  |
| CB25-T | Independent copy of CB25-B | Base tempo only              | 131 BPM        | `Compatibility Sampler` | File `(none)`                  |
| CB25-N | Independent copy of CB25-B | Explicit channel name only   | 130 BPM        | `Compatibility Renamed` | File `(none)`                  |
| CB25-S | Independent copy of CB25-B | Load generated silence only  | 130 BPM        | `Compatibility Sampler` | Synthetic path confirmed below |

Rules for every variant:

- Start each T/N/S variant from an independent copy of its own build's
  baseline. Never accumulate edits across variants.
- Loading audio may rename the channel. An unexpected rename fails the
  one-property control until separately resolved; it is not a clean
  sample-only comparison.
- File `(none)` alone does not prove the absence of every saved path.
  Record stale or unexpected references as discrepancies.
- A one-property GUI control does not guarantee a one-byte file
  difference. Retain unrelated changes and distinguish serialization
  metadata from semantic changes.
- Default-label inference is a separate case and is not exercised here.
  Nothing here authorizes inventing a `Sampler` label on an unverified
  build.

Generated-silence recipe (S cases only): one second of zero-valued mono
16-bit PCM at 44.1 kHz. Independently verify encoding, frame count and zero
samples, and retain the WAV hash privately. Use the same intended inert path
in both builds:
`C:\Users\Public\Documents\FruitboardFixtures\CrossBuild\compatibility-silence.wav`.
Confirm the full reference text through the matching GUI. Never infer
serialized text or casing from the intended location or the parser. The audio
stays outside Git.

## 3. Observation sheet (copy per case)

Copy this sheet into private evidence for each of the eight cases. Every
actual entry starts as **not collected**. No hash or GUI observation is
invented here.

| Entry                 | This case (fill privately)                                                       |
| --------------------- | -------------------------------------------------------------------------------- |
| Case ID               | CB__-_ — not collected                                                           |
| Registered build      | 2_._._.____ — not collected                                                      |
| Executable identity   | Path, length, SHA-256, version resource, signer — not collected                  |
| About capture         | Exact About build string and timestamp — not collected                           |
| Starting source       | Empty-template provenance or baseline-copy hash; prompts/actions — not collected |
| GUI tempo             | Actual BPM read in the matching GUI — not collected                              |
| GUI channel           | Actual count, names, Sampler identity — not collected                            |
| GUI File state        | Actual File state or full inert path text — not collected                        |
| Scope guard           | Actual notes / Playlist / effects / recording / plugin state — not collected     |
| Unexpected deltas     | Any value outside the recipe, retained verbatim — not collected                  |
| Raw save              | Private path, length, SHA-256, save timestamp — not collected                    |
| Sanitized candidate   | Private path, length, SHA-256, sanitation diff, privacy findings — not collected |
| Matching-build reopen | Values and prompts on reopen without saving; hashes before/after — not collected |
| Expectations freeze   | Five pilot field expectations with provenance; sheet hash/date — not collected   |
| Publication decision  | Exact approval reference, or not approved; private by default — not collected    |

The five pilot field expectations per case are: saved version, base tempo,
channel count, channel name(s) and sample-reference state. Expectations are
frozen with a sheet hash and date **before** any parser or oracle extraction.
Never revise expectations to fit parser output.

## 4. Sanitization checklist (per candidate)

Apply the [parser fixture rules](../../DEVELOPMENT.md#parser-fixture-rules)
anew for each candidate. Do not reuse older event offsets and do not assume
the same sanitation grammar as the F01-F48 corpus.

- Inspect registration and license identifiers, local paths and opaque
  state anew in the candidate bytes.
- Remove only the approved registration payload plus its framing bytes and
  correct the `FLdt` length. Document every changed event and every length
  adjustment in the independent sanitation diff.
- Keep replacement paths same-length inside the synthetic Public Documents
  fixture tree. No non-Public Windows home path, account name, email or
  embedded audio/image signature may remain in Latin-1 or either UTF-16LE
  alignment. Opaque state is not exhaustively decodable, so these scans
  support but do not replace privacy review.
- Keep raw and sanitized bytes separate. Never hardlink one to the other.
- Reopen each sanitized candidate in its exact matching build without
  saving or playback, dismissing the nonexistent synthetic-folder prompt
  with **Do nothing**. All registered GUI values must match and both
  hashes must be unchanged after closing.
- Stop if an acceptable derivative cannot be established. Existing corpus
  approvals do not cover these eight uncreated cases. Exact-byte public
  inclusion remains a later, separately approved decision with its own
  manifest row, force-add and privacy review.

## 5. Approval template (private)

Public inclusion needs all of the following per case. Until then the case
stays `not collected` / `not approved` and no support claim follows.

```text
Approve this exact candidate and expectations: <CASE ID>, <bytes> bytes,
SHA-256 <lowercase-hex>, expectations <bytes> bytes, SHA-256 <lowercase-hex>.
```

The approval covers only the exact bytes and the frozen expectations above.
Preparation-time wording in the expectations packet stays byte-identical;
the dated approval supersedes it without rewriting those bytes. Raw saves,
screenshots, receipts and failed or discarded attempts remain private
outside Git.

## 6. Handoff back to the repository

When all eight cases are collected, sanitized, reopened and approved, the
follow-up work (separate PRs, not this package) is:

- Manifest rows with source, provenance, license, expected values,
  SHA-256 and privacy approval, following the existing corpus pattern.
- Explicit force-add of each approved `.flp` (the default ignore blocks
  them) plus privacy review of the exact bytes.
- Parser, validation, storage and display promotion slices with genuine
  corpus regression, per the era report's open items.

What never comes back into the repo: installers, account or session data,
raw unsanitized saves, screenshots with account information, private
machine paths, or personal projects as fixtures.

## 7. Standing boundaries

- PyFLP-community (GPL-3.0) is a test-time oracle only. Never embed or
  copy its code into Fruitboard.
- flpkit is MIT and reference-only. Porting anything from it needs its
  copyright notice with the port.
- Plugin state (event 213 / 0xD5) stays opaque bytes. No plugin-parameter
  decoding workstream opens here.
- The FL25 keystream claim stays UNVERIFIED until a genuine 25.2.4 save
  settles it directly.
- Constructed bytes prove walker behavior only. No support, persistence
  or display claim follows without the genuine saves above.
- The app stays read-only over `.flp` files. Fixture authoring happens
  in the FL Studio GUI under the rules above, never by editing bytes to
  fit expectations.
