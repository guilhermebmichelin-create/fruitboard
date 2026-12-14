# Genuine FL Studio saves and Windows open actions

On 2026-12-14 all 11 projects matched their five frozen GUI observations
in Fruitboard and PyFLP-community. The [manifest](../../../fixtures/parser-corpus/manifest.md#installed-build-supplements-for-399)
lists each approved file, build, size, hash and result. Both Library actions
passed after correcting the Windows Explorer executable path.

## Which builds were tested

| Installed Windows build | Supplemental files | Reserved cases still open |
| --- | --- | --- |
| 26.1.0.5530 | FB5530-B/T/N/S, Notes, Plugin, Mixer | CB26-B/T/N/S on 26.1.1.5547 |
| 25.1.3.4922 | FB4922-B/T/N/S | CB25-B/T/N/S on 25.2.4.5242 |

The signed Image Line executables, About screens and saved versions agreed.
Both versions already have examples in the corpus. The [eight registered cases](../../research/cross-build-collection-399.md)
still need their exact builds. These observations cannot establish a
25.2.4 framing change or support for other builds.

## Authoring and privacy

Each build opened its own installed Empty template. The baseline changed
140 to 130 BPM and explicitly named the sole empty Sampler
`Compatibility Sampler`. It had no notes, clips, effects or recording.
Every T, N and S started as an independent, hash-checked copy of that
build's B. FL Studio wrote every project through its GUI.

- T changed only tempo to 131 BPM. N changed only the name to
  `Compatibility Renamed`.
- S loaded the [specified silence](../../research/cross-build-collection-399.md#2-authoring-checklist-per-build).
  Both builds automatically renamed the channel to `compatibility-silence`.
  The original name was restored in the GUI before saving. S therefore
  required a corrective edit. The final five observations differ from B
  only in the sample reference. The File hint showed the full path.
  The generated WAV had 44,100 zero-valued mono 16-bit PCM frames at
  44.1 kHz. The audio stays private and is unnecessary for parsing.
- Notes added C5, E5 and G5 to Pattern 1 on a copy of FB5530-T. Plugin
  added the stock 3x Osc to a copy of FB5530-B. Mixer routed a copy of
  FB5530-S to Insert 1. Plugin state remained opaque.

Comparing ordered payloads within each event ID against B showed changes
to event 237 (project information) on every T/N/S save. T also changed
156, N changed 203 and S added 196. FB5530-S additionally lost the
43-byte payload of event 251. Its meaning was not established. Preserve
that difference in any future sample-reference comparison.

The [expectations](../../../fixtures/parser-corpus/cross-build-399-expectations.json)
were frozen and hashed before extraction. The owner approved the exact
sanitized files and expectation bytes after the matching-build reopens.
The packet retains its original CRLF bytes. The parsed event boundaries
in each save gave the following sanitation diff, with zero-based offsets.

| Build | Removed event 200 including framing | FLdt length correction |
| --- | --- | --- |
| 25.1.3.4922 | Bytes 50–91, 40 payload and 2 framing | Subtract 42 |
| 26.1.0.5530 | Bytes 110–127, 16 payload and 2 framing | Subtract 18 |

Reinserting that event and restoring the length reconstructed each source.
No other bytes changed. The bounded event scan found no remaining registration
event. Latin-1 and both UTF-16LE alignments showed no non-Public home path,
account name or email. Media signature checks found no embedded audio or
image. These checks cannot exhaustively interpret opaque state. Each derivative
reopened in its authoring build without playback or saving. All hashes held
through reopening and parser checks. Raw saves, full desktop captures and
machine-specific records remain private.

## Parser and independent comparison

Source `b202f51721541e4c358606f7e9cdfbbca38a1b4d`, parser 0.1.9,
release executable SHA-256
`167f9c20c9a82ebed898ee1af09bc748f705ffea81003b5de0bc532a14b93a0e`.
The production protocol used one authorized directory per set, with size
and modification time checked and returned SHA-256 compared to disk.
All 22 reads returned `complete`. The repository's `compareResearchFields`
matched all 110 field checks across original and sanitized pairs. The
isolated oracle produced the same values. Each set had 55 matching fields.

- Saved version, base tempo, channel count and ordered names were extracted
  for every file. The three files with silence returned the exact path.
  For the other eight files, the GUI's empty list corresponds to
  `unavailable` with `SAMPLE_REFERENCE_NOT_STORED` in Fruitboard.
- Outside those five fields, Rust counted three notes. The detailed
  sequence returned `PATTERN_NOTE_RECORD_UNQUALIFIED`. It identified
  3x Osc and counted 16 explicit mixer inserts. That count does not
  establish channel routing. Insert 1 was verified in FL Studio.
- Production selects event 172 framing from the saved version. The 2026
  files use extended IDs. The 2025 files had no event 172 at a boundary.
  The fixed-width research probe ran separately on its four original
  controls. Its deliberately incorrect four-byte hypothesis failed on
  F11 and F12. The normal baseline matched all 20 fields.

After rebasing onto `8b6671f7a36b91e15b225b9b5e45af3bb1925e2d`, source
`cb5e8dcc79eef6b85dc6974b80a8151bf07ef83c` produced parser SHA-256
`b89f40e6486637f03b4dbc031a7b551e5e776a7395982762d13651639de86f53`.
The focused Rust corpus test and the independent PyFLP-community check
each matched five fields on all 11 sanitized files. The fixed baseline
matched 20 of 20 fields, and all 10 desktop open-action tests passed.
The full 179-test parser suite passed in the earlier validation. The
post-rebase parser run used the focused corpus test.

Run these checks from the repository root. Use the retained parser hash
corresponding to the actual build for the four-control baseline.

```text
cargo test --release --locked -p fruitboard-flp-parser --features compatibility-research
cargo run --release --locked -p fruitboard-flp-parser --features compatibility-research --example compatibility_probe
node scripts/research-cross-build-baseline.mjs --parser <parser.exe> --sha256 <sha256>
```

For the independent check, run the following with Python 3.11 on Windows
in an isolated environment containing only the test-time oracle
`pyflp-community==2.3.0` and its dependencies. No oracle code or dependency
ships with Fruitboard.

```python
import json
from hashlib import sha256
from importlib.metadata import version
from pathlib import Path

import pyflp

assert version("pyflp-community") == "2.3.0"
root = Path("fixtures/parser-corpus")
packet = (root / "cross-build-399-expectations.json").read_bytes()
assert sha256(packet).hexdigest() == "34f062c9dab1f45238a4f81543e633c78ba8022d9aaf300197ddda93512386c0"
for case in json.loads(packet)["cases"]:
    path = root / case["file"]
    before = sha256(path.read_bytes()).digest()
    project = pyflp.parse(path)
    channels = list(project.channels)
    facts = dict(
        savedVersion=str(project.version),
        baseTempoBpm=project.tempo,
        channelCount=len(channels),
        channelNames=[c.display_name for c in channels],
        sampleReferences=[str(c.sample_path) for c in channels if getattr(c, "sample_path", None)],
    )
    assert facts == case["expected"], path.name
    assert sha256(path.read_bytes()).digest() == before, path.name
    print(path.name, "5/5")
```

## Library to FL Studio and Explorer

The local release build used a separate Tauri identifier and reused the
isolated test profile from the first pass. Only the synthetic OpenTest
folder was added. The scan-enabled composition exposes both actions without
enabling analysis jobs. The metadata checks above ran separately. The
desktop was rebuilt with Node 24.20.0 and pnpm 11.25.0 without an installer.

```text
pnpm.cmd --filter @fruitboard/desktop exec tauri build --no-bundle --features scan-console --config <isolated-identifier.json>
cargo test --release --locked -p fruitboard-desktop --features scan-console --lib foundation::open_actions
```

On the original source, `open_in_fl_studio` succeeded and
`open_containing_folder` returned `os_open_failed`. The launcher looked
for Explorer in System32. The fix uses the Windows root for Explorer and
keeps System32 for the registry utility. The regression test checks the
whole executable path and the single selection argument.

Both Library buttons passed on the rebuilt desktop from source
`cb5e8dcc79eef6b85dc6974b80a8151bf07ef83c`, desktop SHA-256
`2c2177bd745c14613267c7a78297a9739a8530e39613176ae6289d8a8e3724bf`.
Native logs recorded successful completion for both commands.
The screenshots show the relevant regions of the live windows.

1. Library showed the 46,551-byte copy of FB5530-Notes as present.
   Both actions were invoked from Details.

   ![Fruitboard Library with FB5530-Notes selected and both actions visible](library-actions.png)

2. Open folder launched Explorer, which selected that file under OpenTest.

   ![Explorer showing OpenTest with FB5530-Notes.flp selected](explorer-selection.png)

3. Open in FL Studio launched the associated 2026 executable as a child
   of Fruitboard with the exact FLP argument. FL Studio displayed the
   expected filename, 131 BPM and all three notes. The file retained its
   manifest SHA-256 after closing.

   ![FL Studio showing FB5530-Notes.flp at 131 BPM](fl-project.png)

   ![Piano roll for Compatibility Sampler showing C5, E5 and G5](fl-notes-clean.png)
