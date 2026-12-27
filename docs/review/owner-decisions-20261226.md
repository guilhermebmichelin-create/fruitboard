# Owner decisions: 2026-12-26

Date and time: **2026-12-26 11:36 BRT**. Decision maker: Gui.

## U+2065 label handling

Keep the current surface-specific split:

- Event Automation and Mixer reject labels containing U+2065.
- Generator Names and Plugin Explorer accept labels containing U+2065.

Reopen this decision only when an actual saved label containing U+2065 is
available for review. This preserves the existing surface boundary noted in
the [phase-gate status record](phase-gate-status-note.md).

## Schema-3 automation clip labels

Gui approved exposing saved Automation Clip labels as inert `clipLabel` text
in schema 3; the approved result and migration 032 were later delivered in
[PR #813](https://github.com/guilhermebmichelin-create/fruitboard/pull/813).
Parser handling remains fail-soft per item: a malformed clip record is
omitted on its own, valid sibling records remain available, and original clip
indexes are preserved. This confirms the scoped parser result and does not
accept a phase checkpoint.

## FL 21 expectation artifact

Gui reconfirmed the exact approved expectation artifact at this time. The
canonical [fixture packet](../../fixtures/parser-corpus/FIXTURE_APPROVAL.md)
and [verification record](pp3-slice-6-fl21-verification-20261219.md) already
contain the exact size and approved SHA-256; this log records the
reconfirmation time without copying those artifact fields. [PR #812](https://github.com/guilhermebmichelin-create/fruitboard/pull/812)
reconciled the companion references without changing the expectation JSON or
parser implementation.

## Phase 8 audio limits

Keep the existing AU-3 streaming policy and A5 numeric limits as recorded in
the [media protocol](phase7-media-protocol-506/README.md) and
[measurement record](phase7-audio-streaming-measurement-20261216/README.md).
No numeric limit changes were approved. The current implementation uses a
600-second absolute TTL from mint, based on Unix wall-clock milliseconds from
`SystemClock`; whether a future session expiry policy should be idle-based or
absolute was not decided.
