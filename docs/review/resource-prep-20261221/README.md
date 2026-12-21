# Resource measurement preparation, 2026-12-21

Status: **Preparatory characterization only. Quiet-host qualification has
not been achieved and is not claimed.** The host was in normal owner use for
every measurement below, so the unchanged quiet-host guard fails. No latency
number in this file is a qualification pass, a budget acceptance, or evidence
that current code is faster or slower than older code.

Related issues:
[#259](https://github.com/guilhermebmichelin-create/fruitboard/issues/259)
(qualify limit-sized Plugin Explorer reads on a quiet host, proposed 200 ms
comparison) and
[#306](https://github.com/guilhermebmichelin-create/fruitboard/issues/306)
(measure current FLP intelligence resources and prepare the checkpoint
review). Both issues remain open; this preparation packet is the input to
their remaining quiet-window work, not its completion.

Measurement head for the checks run on 2026-12-21:
`1cf43918440bf4d486e2a5a2a6c20df73e327436` (branch
`docs/259-306-measurement-prep-20261221`, docs-only change; no parser,
storage, or application behavior change).

## What ran on 2026-12-21, and what it showed

### Live host-condition window (existing noise assessor)

A ten-second boundary snapshot of per-process CPU deltas was assessed with
the existing harness, `scripts/assess-resource-noise.mjs` (limits: initial
processor load at most 20%, and at most 0.5 CPU-seconds per unrelated
process; only explicitly recorded instrumentation/measured identities may be
excluded, and none were excluded here).

```text
LOAD t0=12 t10=15 (%)
TOP_DELTAS_10s: node 5.25 CPU-s; T3 Code (Beta) 1.59375; opencode 0.8125;
  muse-bin 0.59375; muse-bin 0.53125; powershell 0.25; ...
{"initialPreconditionPassed":true,"noiseGuardPassed":false,
 "classification":"characterization; quiet-host guard failed",
 "violations":[node 5.25, T3 Code (Beta) 1.59375, opencode 0.8125,
               muse-bin 0.59375, muse-bin 0.53125]}
```

The initial-load precondition passed (12% to 15%), but five processes each
consumed more than the unchanged 0.5 CPU-second allowance in ten seconds.
That is the expected result while the owner is actively using this PC and
agent tooling is running. It confirms, with the project's own assessor, that
**no timing taken in this state can be a quiet-host qualification**, exactly
as the October 14 repeat found (an idle-but-open agent session still failed
on agent-process CPU). A separate earlier snapshot the same day showed
12 logical processors at 10% load rising to 19% over three seconds, high
performance power plan, about 4.93 GiB free RAM, and long-running owner
applications (agent hosts, browsers, overlays) resident. The raw receipt
stays in private evidence outside Git (temporary directory
`fb-noise-ea89b414/receipt.json` on the measurement host); only the scalar
summary above is published.

Deliberately not run today: the release latency probes themselves. Building
the desktop test executable, worker probe, and parser and then timing them
while the owner works would contend with the owner, violate the
exclusive-window rule in
[DEVELOPMENT.md](../../../DEVELOPMENT.md#local-build-and-disk-space-rules),
and still only produce characterization. The preparatory checks below are
the parts that can be run honestly now; the timed matrices are listed under
"Exactly what remains" with their preconditions.

### Storage preflight for a future build window

`node scripts/preflight-build-storage.mjs` passed with explicit source,
build, cache, and evidence directories and a 6 GiB estimated output: volume
`C:` had 42.81 GiB available, leaving an estimated 36.81 GiB against the
30 GiB reserve. The cache inspected for this check was a fresh empty
temporary directory (0 entries), so this proves capacity and path
separation only; it does not certify the reusable validation cache. A future
window must still run the preflight against the one named, owned validation
cache and its real hardlink inventory before any build.

### Stored-sample recount (independent arithmetic check)

Every ten-sample warm series in the five versioned result files was
recomputed from the raw samples (median = middle-pair average; nearest-rank
p95 for ten samples = maximum, per `scripts/native-resource-probe.rs`):
161 series across
[phase3-qualification-306](../phase3-qualification-306/results.json),
[explorer-current-read-259](../explorer-current-read-259/results.json),
[explorer-performance-259](../explorer-performance-259/results.json),
[metadata-resources-258](../metadata-resources-258/results.json), and
[resource-repeat-20261014](../resource-repeat-20261014/results.json).
All headline values in those packets' tables reproduce exactly, including:

- #306 final native Explorer 2,000 entries: 203.61 ms (and 11.19 / 102.46 /
  3.71 ms at 100 / 1,000 / 2,001);
- #306 settled installed Explorer IPC at 2,000: 297.60 ms warm p95
  (100: 24.00 ms; 1,000: 177.30 ms), UI refresh 299.00 ms, startup
  1,188.10–1,402.76 ms, mixer details refresh 15.00 ms;
- #259 current-read before/after at 2,000: 177.55 ms / 175.85 ms command
  plus serialization p95, with storage medians 87.93 ms / 91.62 ms;
- #259 query-preparation before/after at 2,000: 332.56 ms / 104.06 ms;
- #258 origin at 2,000: 328.89 ms (1,000: 161.53 ms);
- 2026-10-14 repeat: guarded worker p95s 9.75 / 97.74 / 445.56 /
  1,163.68 ms across the four sizes, Explorer 195.00 ms at 2,000 in a
  guard-failed window, and 276.87 ms in the later idle-session retry that
  also failed the guard.

So the published tables are arithmetically faithful to their retained raw
samples. The open problem is not arithmetic; it is that no 2,000-entry
Explorer window on current code has yet satisfied both the quiet guard and
the proposed 200 ms comparison, and the code has moved since those windows
(next section).

### Fixture and harness readiness for the rerun

- Approved sample `fixtures/parser-corpus/FIX-FL2026-SAMPLE.flp` is
  46,703 bytes with SHA-256
  `dc11a613e34f2ec4918addf1ec2562d6a2c75ebc8c322f56bcb42d280e607b39`,
  matching the recorded approved source hash in the #258 packet.
- `scripts/assess-resource-noise.mjs`,
  `scripts/prepare-native-resource-fixtures.mjs`, and
  `scripts/run-benchmark.mjs` pass `node --check`.
- The probes themselves are unchanged in shape: native Explorer via
  `explorer_resource_probe` in the desktop `analysis-jobs` test binary
  (100 / 1,000 / 2,000 complete, 2,001 limited with no partial aggregate),
  and the worker via `crates/analysis-execution/examples/resource_probe.rs`
  (46,703 / 4,601,596 / 25,000,000 / 67,108,864 bytes through publication).

## Why the existing numbers do not qualify current code

The measured baselines predate several changes to the probed paths. Since
the #306 baseline (merged PR305, `0e86b8e`) and the #259 current-read
implementation (`834350c`, merged PR318), the Explorer/metadata and parser
projection paths changed in, among others: automation counts in Library
(#429), batched current Plugin Explorer reads (#430), era-profile promotion
behind the experimental flag (#463), FL21 profile promotion (#635), and the
automationDetails target/curve field (#638). Each can move Explorer
serialization size, storage read shape, or worker parse time. The historical
numbers therefore characterize those older sources; they are neither a pass
nor a regression claim for `1cf43918`. Owner decisions 2026-12-16 (RM-3)
already frame all performance budgets as targets for future validation,
not certification:
[owner-decisions-20261216](../owner-decisions-20261216.md).

## Exactly what remains for quiet-host qualification

All of the following, in order, in one coordinated window with the owner.
No item may be skipped, relaxed, or relabeled after the fact.

1. **Exclusive host state.** Owner idle; agent/T3 processes stopped or
   verifiably quiescent for the whole window (October 14 showed an open but
   idle agent session still exceeds 0.5 CPU-seconds per process); FL Studio
   closed; no builds, tests, browsers, or update activity. Initial
   processor load at most 20% and every unrelated process at most
   0.5 CPU-seconds, assessed with `scripts/assess-resource-noise.mjs`
   counting all non-owned processes (only exact collector/instrumentation
   identities excluded). A failed guard keeps every sample as
   characterization; do not rerun-until-pass or discard slow samples.
2. **Storage gate.** Fresh `preflight-build-storage.mjs` pass against the
   one named validation cache (single owner recorded in the handoff),
   maintaining at least 30 GiB free after estimated output (at least 6 GiB
   for probe builds, plus about 1.09 GiB for 48 prepared fixture copies).
   Today's 42.81 GiB free on `C:` passes a 6 GiB estimate but leaves little
   headroom; recheck at window start.
3. **Build from the measured head.** From the exact source to be qualified:
   release worker probe, `analysis-jobs` desktop library test binary, and
   matching parser, each independently copied (never hardlinked) into
   evidence outside the cache with SHA-256 hashes and build provenance,
   per the repeat instructions in
   [metadata-resources-258](../metadata-resources-258/README.md#repeat-safely).
   Preparation finishes completely before any timing window opens.
4. **Native matrices, unchanged protocol.** Explorer at 100 / 1,000 /
   2,000 / 2,001 entries and worker at the four constructed sizes; each
   case one recorded first request, one excluded warm-up, ten measured
   warm requests in original order; OS caches not flushed; correctness
   assertions (complete counts or bounded refusal, source digest, saved
   facts) on every case. Compare against the predeclared candidates in
   [budget-proposal-306](../phase3-qualification-306/budget-proposal.md)
   (Explorer 200 ms; worker 1,000 ms through 25 MB and 3,000 ms at 64 MiB;
   supervised parse 2,000 ms; 128 MiB per-process lifetime peaks) without
   editing them after seeing results.
5. **Installed windows (#306 remainder).** From a fresh owned review
   identity through the real scan/parse/publication pipeline: populated
   startup, Explorer IPC and UI refresh at 100 / 1,000 / 2,000 settled
   entries, mixer details refresh, and concurrent whole-app memory —
   against the whole-app candidates in the same budget proposal (startup
   1,500 ms; IPC 300 ms; UI 500 ms; mixer 100 ms; steady 512/384 MiB;
   analysis 768/512 MiB). Include exact-process graceful-close diagnostics:
   the October 14 ten-second shutdown timeout at 1,000 entries was not
   reproduced in the debugging repeat and remains unexplained; if it
   recurs, record elapsed time per shutdown phase before proposing any
   behavioral fix (none is proposed here; no parser behavior changes).
6. **Owner budget decision.** Only after a guard-passing window: record,
   with date and scope, whether each candidate boundary/target is accepted,
   revised, or left unmet, per RM-3. A guard pass alone accepts no budget,
   no Phase 3 exit, and no production activation. Failed guards and unmet
   targets stay visible in the retained record either way.
7. **Retention and handoff.** Raw samples, first/warm-up values, guard
   receipts, process inventories, fixture/database copies, logs, and
   copied binaries stay in private evidence outside Git and compiler
   caches; the committed packet publishes only scalar results and hashes.
   Record cache path/owner, capacity before and after, and cleanup scope
   (obsolete intermediates only; preserve fixtures, profiles, and evidence).

Known limitations that survive even a passing window: ten samples give a
nearest-rank p95 equal to the maximum, not a production tail estimate;
constructed byte-identical copies at scale test count/transport/rendering,
not diverse real projects; boundary CPU snapshots can miss terminated or
inaccessible processes; populated-profile launch is not cold-start.

## Handoff

Cache: none written today (docs-only preparation; the temporary preflight
directories and the noise receipt are disposable private artifacts under
`%TEMP%`, not a compiler cache). Disk on `C:`: 42.81 GiB free at preflight.
Retained evidence: this packet plus the private noise receipt; all earlier
packets and raw evidence remain in their recorded locations. Rebuild cost
for the future window is the probe/parser build in the single named cache
plus fixture preparation; no cleanup is authorized or needed by this packet.
