# FL 21 promotion fixture approval packet

Status: **Approved and public on 2026-12-19 15:05 BRT by Gui; the exact frozen
expectation bytes were reconfirmed on 2026-12-26.** This packet covers only the
exact sanitized derivative and frozen expectations named below. It is the
C4/C6 approval record for the `FL21` profile version 1
(`era-profile-promotion-v1`) exact build `21.2.2.3914`.

## Exact approved public artifacts

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `FIX-FL21-3914.flp` | 1693 | `900bfdd3642073d657bd29e1f423ce0276f89e0419c0d8099c8f315a1c0b816b` |
| `fl21-3914-expectations.json` | 7188 | `5aaa368b47106a4145765d16cdc4b313335a7a8a3ca6fe05db6428e1c4f0c010` |

The privacy allowlist and corpus manifest pin these exact paths and hashes.
The approved promotion remains limited to `savedVersion`, `baseTempoBpm`,
`channelCount`, stored `channelNames` and stored raw `sampleReferences`.
`projectCreatedLocal`, `flStudioTimeSpentMs` and `pluginReferences` remain
`unsupported` with `FIELD_NOT_IN_PROFILE`; they do not expand the approved
field set.
Any changed byte requires a new approval packet; no existing fixture byte or
hash is changed by this approval.

## Provenance and owner decision

The fixture is a minimized, sanitized derivative of one owner-existing
genuine FL Studio 21.2.2.3914 project. Private preregistration was frozen
before parser or oracle reads in PR #633 (commit `ce731bdb`), including the
read-only source identity and hash retained only in private evidence outside
Git and compiler caches. The raw `.flp` is never committed, moved, modified or
re-saved, and its name, path, size, hash and original project values are not
included in this repository.

Gui decided on 2026-12-19 15:05 BRT:

- **D3 = A:** accept owner-confirmed facts plus frozen independent test-time
  PyFLP-community 2.3.0 and flpkit 0.9.0 readings without requiring matching
  FL 21 GUI evidence; no FL 21 GUI reopen is claimed.
- **C4/C6 approved:** a sanitized derivative fixture is permitted with no
  private data; the raw owner `.flp` never enters the public repository.
- **D5/C13 confirmed:** promote only FL 21 (not FL 2024), profile version 1,
  exact build `21.2.2.3914`, qualified fields `savedVersion`,
  `baseTempoBpm`, `channelCount`, stored `channelNames` and stored raw
  `sampleReferences`. No FL 22/FL 23 slot exists.

The independent oracle differential on the original save passed with no
divergence on any delivered field or absence state (PR #633 C7).
PyFLP-community (GPL-3.0) and flpkit were test-time oracles only in a
temporary isolated environment; neither is embedded, imported by the product
or shipped.

## Sanitation inventory

The derivative keeps only the framing-independent core needed for the five
approved fields, using this exact event multiset from the genuine save:
event 199 saved version (1), event 156 base tempo (1), event 64 channel
declarations (10), event 21 channel types (10), event 203 stored channel
names (9) and event 196 stored sample references (6). All 22 non-text core
events are byte-identical to the original save. The 3,661 non-core events
were removed, including registration event 200 and all project-info,
playlist, pattern, note, mixer, automation, plugin-state and VST metadata
events. `FLdt` length was corrected to the retained 1,671-byte body.

The 15 retained text payloads were replaced in place with same-length
synthetic UTF-16LE public fixture strings:

- nine channel names use synthetic `FIXCHnn` padding of the original UTF-16
  lengths; one channel still has no stored name;
- six sample references use synthetic paths under
  `C:\Users\Public\Documents\FruitboardFixtures\FL21\`; four channels still
  have no stored sample reference.

No original channel name, plugin name, sample path, project name, registration
metadata or project content remains in the derivative. The exact replacement
lengths and direct-splice receipt are retained in private evidence outside
Git.

## Bounded privacy review

The candidate bytes were scanned in Latin-1 and both UTF-16LE byte alignments
for Windows user-home paths, email-like text, private project identifiers,
known plugin/sample identifiers, embedded audio/image signatures and event
200 registration metadata. No violation was found. The event walk is bounded,
has no event 200, and uses only the event IDs listed above. Opaque state is
not present because all non-core events were removed; the scan is not a claim
about the removed private source content.

The fixture is not claimed to reopen in a matching FL Studio 21 GUI (none is
installed and none will be installed). Its synthetic expectations are frozen
in `fl21-3914-expectations.json` before repository addition; parser and
oracle reads corroborate the original genuine save's delivered fields, and
the derivative preserves the same version, tempo, channel count, stored/absent
name and stored/absent sample-reference states.
