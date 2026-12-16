# F3 100,000-entry qualification measurement - 2026-12-16

Status: **measured on current `main`; non-qualifying; the provisional
`<=128 MiB` working-memory target did not hold.** This record is measurement
only. It changes no application code, fixture design, acceptance wording,
budget, or quota, and it does not implement or propose the #96 bounded
chunked-snapshot design.

## Result summary

| Item                             | Recorded value                                                                                                                                                                                                                                                                                                                                                                                                                                 |
| -------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Source commit                    | `e77b7040510198b35c8afd6c90ab9ae8feb60f49` (`HEAD` = fetched `origin/main`; clean worktree)                                                                                                                                                                                                                                                                                                                                                    |
| Fixture                          | `qualification`, seed `0`, hardlinks `created`; manifest SHA-256 `5808c8264befdcee7017e57a88997b230918f093ea219c780365480033b1d22a`                                                                                                                                                                                                                                                                                                            |
| Fixture contents                 | 100,000 primary `.flp`-named files + 50 hardlink alias locations = **100,050 scanner-observable entries**; 40 other files; 10,000 leaf directories; 10,115 directories; 100 empty directories; 50 hardlink groups                                                                                                                                                                                                                              |
| Profile                          | Reference Windows host, local NTFS NVMe SSD, AC power, High performance power scheme; measured with the repository release benchmark driver and `scripts/run-benchmark.mjs` (one warm-up, 10 measured fresh-driver iterations, 3 cancellation measurements, 100 ms working-set sampling, 300 ms settle, 250 ms cancellation trigger)                                                                                                           |
| Scan outcome                     | Warm-up and all 10 measured iterations: `Failed` / `ResourceLimit`, `authoritative: false`, `exitCode: 1`, `locationCount: null`; durable runs also end `failed` / `resource_limit` with 0 `scan_stage_observation` rows and 0 `file_location` rows                                                                                                                                                                                            |
| Scanner entry progression        | Each durable stage recorded **9,728 staged observations** (19 full 512-record batches; 1,275,034 path bytes) before the run ended `ResourceLimit`; the current defaults bound observations at 10,000 (`WorkerConfig::default` uses `MAX_STAGED_RECORDS = 10,000`) and pending directories at 4,096, both far below this fixture's 100,050 observations and 8,000-leaf `roots` shard. No 100,000-entry scan completed and 0 rows were published |
| Measured incremental working set | **Peak 264.6 MiB** across the 10 measured iterations (median 255.65 MiB, min 245.2 MiB); peak working set max 270.6 MiB (median 261.65 MiB, min 251.2 MiB); idle working set 6.0 MiB in every measured iteration                                                                                                                                                                                                                               |
| Warm-up memory                   | Incremental 255.8 MiB; peak working set 263.3 MiB; idle 7.5 MiB                                                                                                                                                                                                                                                                                                                                                                                |
| Elapsed scan time (`scanMs`)     | Measured n=10: median **5315.5 ms**, max/nearest-rank p95 **5857 ms**, min 5056 ms; warm-up 5640 ms; total process time median 5703 ms, max 6298 ms                                                                                                                                                                                                                                                                                            |
| Cancellation                     | 3/3 terminal `Cancelled` / `Cancelled`, `exitCode: 0`; stop latency 22, 22, 24 ms (median 22 ms, max/nearest-rank p95 24 ms)                                                                                                                                                                                                                                                                                                                   |
| `<=128 MiB` target               | **Did not hold**: 264.6 MiB incremental working-set peak exceeds 128 MiB by 136.6 MiB (about 2.07x); the run also did not complete the 100,000-entry qualification                                                                                                                                                                                                                                                                             |

## Method and exact commands

The measurement used the repository's own synthetic fixture generator, native
release benchmark driver (`crates/scan-execution/examples/benchmark.rs`), and
Node harness (`scripts/run-benchmark.mjs`) from the measured source commit.
Private raw evidence, the generated fixture, the independently copied binary,
the raw report, and inspection output are retained outside Git under the local
run ID `f3-100k-evidence-20261216`.

### 1. Fixture generation and verification

The pinned Node 24.20.0 from the primary checkout's ignored `.tools` directory
and the repository generator were used:

```powershell
$node = "<primary-checkout>\.tools\node-v24.20.0-win-x64\node.exe"
& $node scripts/generate-synthetic-tree.mjs --size qualification --seed 0 `
  --out "<evidence-root>\fixture"
```

Generator and verification output confirmed:

- directories: 10,115 (10,000 leaf, 100 empty);
- files: 100,000 `.flp`-named primary files (+40 other files);
- hardlink groups: 50 (`support: created`, 50 alias locations);
- manifest SHA-256:
  `5808c8264befdcee7017e57a88997b230918f093ea219c780365480033b1d22a`;
- manifest file SHA-256:
  `c87c5d9ff6fbb3d64ebd9097e3173e3f7abd8c97682b0457d307e07e075a22cd`;
- total manifest entries: 100,090; total manifest path bytes: 6,250,794;
  maximum path 240 bytes.

### 2. Release driver build

The already-existing reusable validation cache target was reused sequentially
as the single writer. Copying the resulting executable to the evidence root
created an independent byte copy (not a hardlink) with the same hash.

```powershell
$env:CARGO_HOME = "$env:USERPROFILE\.cargo"
$env:RUSTUP_HOME = "<primary-checkout>\.tools\rustup-home"
$env:RUSTUP_TOOLCHAIN = "1.98.1-x86_64-pc-windows-msvc"
$env:CARGO_TARGET_DIR = "<validation-cache>\fruitboard-validation-reusable"
cargo build --release -p fruitboard-scan-execution --example benchmark --locked
Copy-Item "<validation-cache>\fruitboard-validation-reusable\release\examples\benchmark.exe" `
  "<evidence-root>\benchmark.exe"
```

Build and tool provenance:

| Item                                                  | Value                                                                                       |
| ----------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| Cargo                                                 | `cargo 1.98.1 (797e8a9bc 2026-08-05)`                                                       |
| Rustc                                                 | `rustc 1.98.1 (48a229cea 2026-09-01)`                                                       |
| Target                                                | `x86_64-pc-windows-msvc`                                                                    |
| Retained driver                                       | 2,829,824 bytes; SHA-256 `5ae1b4bf4bd2575180e38b83ea40db9e09d0bfcdead93390e61ffd70940e3ab9` |
| `Cargo.lock` SHA-256                                  | `9d8006b53b96a8841e546401d586d91d669af293933a91ee41580a09fade627f`                          |
| `rust-toolchain.toml` SHA-256                         | `d9fcaa39d559fbf29db5d330392335c24db765b2b489ba75bae6ebb36c1a3783`                          |
| `scripts/run-benchmark.mjs` SHA-256                   | `eba7f3c6688493f40aefeebfba51cbb5874d0e1be3ddbf1e1d974945a07a48a1`                          |
| `crates/scan-execution/examples/benchmark.rs` SHA-256 | `b49490c169ae23194f2128cd70d3cafd138685c7834f9f9fd71b6b526b35b4f2`                          |
| `scripts/generate-synthetic-tree.mjs` SHA-256         | `1f4f6d82a736027bcd68486019db12f1edeaf8bb947b2ba38fe6030d16e190d6`                          |

Storage preflight (read-only) reported the C: volume at 32.11 GiB available,
with a 0.60 GiB output estimate leaving 31.51 GiB against the 30.00 GiB
reserve, but reported the reused cache as unsafe for isolation because it
already contained Cargo-internal hardlink aliases (5,026 regular files scanned
across 5,947 entries). No evidence was stored inside that cache, no hardlinks
were created into evidence, and the driver was retained as an independent
copied file.

### 3. Qualification run

```powershell
$env:TEMP = "<evidence-root>\harness-tmp"
$env:TMP = "<evidence-root>\harness-tmp"
& $node scripts/run-benchmark.mjs `
  --manifest "<evidence-root>\fixture\manifest.json" `
  --bin "<evidence-root>\benchmark.exe" `
  --iterations 10 `
  --cancel-iterations 3 `
  --cancel-after-ms 250 `
  --settle-ms 300 `
  --memory-interval-ms 100 `
  --keep-fixture `
  --out "<evidence-root>\benchmark-qualification-raw.json"
```

The harness exited `0` after writing the measured report; individual scan
attempts exited `1` because they ended non-terminal/non-authoritative
`ResourceLimit`. The report retained all 11 scans (warm-up + 10 measured) and
all 3 cancellation measurements; no attempt was discarded or replaced.

The custom-9995 report validator was not used because its expected fixture
counts are hardcoded for `custom-9995` (9,995 FLP files, 5 aliases, 4 other
files, 1,000 leaves). The statistics below were derived from the retained raw
report with the harness formulas (median, maximum, and nearest-rank p95 at
`ceil(0.95 * n)`).

### 4. Host profile and observations

| Field                        | Observed value                                                                                                                                                                                                                                  |
| ---------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Platform                     | Windows 11 Home Single Language, version 10.0.26300, `win32` / `x64`                                                                                                                                                                            |
| CPU                          | Intel(R) Core(TM) i7-10750H CPU @ 2.60 GHz; 6 physical cores, 12 logical processors                                                                                                                                                             |
| RAM                          | 17,041,244,160 bytes (15.87 GiB)                                                                                                                                                                                                                |
| Storage                      | C: local NTFS, fixed disk, 510,421,626,880 bytes total; backing physical disk `INTEL SSDPEKNW512G8L` (NVMe SSD)                                                                                                                                 |
| Free space at report capture | 33,847,873,536 bytes (31.52 GiB) on C:                                                                                                                                                                                                          |
| Power                        | `Alto desempenho` (High performance) scheme; battery status 2 (AC connected), 100%                                                                                                                                                              |
| Process/tooling observations | No `cargo`, `rustc`, or `benchmark` process was running immediately before the run; Node benchmark host used pinned v24.20.0; Defender real-time protection observed enabled; Google DriveFS presence observed (2 processes) but not controlled |

The run used the standard `scripts/benchmark-scan.md` one-warm-up,
ten-measured-iteration, three-cancellation protocol and recorded host profile.
No `strict-quiet-host` controls (Defender fixture exclusion, DriveFS
quiescence, or 60-sample idle thresholds) were selected or certified. The
working-set samples describe the benchmark driver process; they are not a
measurement of the installed desktop app's incremental private memory.

## Attempt details

### Scan attempts

| Attempt      | Exit | Status / outcome       | Authoritative | Location count | `scanMs` | Total ms | Idle MiB | Peak working set MiB | Incremental MiB | Samples |
| ------------ | ---: | ---------------------- | ------------- | -------------: | -------: | -------: | -------: | -------------------: | --------------: | ------: |
| warmup       |    1 | Failed / ResourceLimit | no            |           null |     5640 |     6154 |      7.5 |                263.3 |           255.8 |      53 |
| iteration-1  |    1 | Failed / ResourceLimit | no            |           null |     5635 |     5998 |      6.0 |                255.2 |           249.2 |      51 |
| iteration-2  |    1 | Failed / ResourceLimit | no            |           null |     5321 |     5683 |      6.0 |                268.7 |           262.7 |      50 |
| iteration-3  |    1 | Failed / ResourceLimit | no            |           null |     5857 |     6298 |      6.0 |                262.0 |           256.0 |      52 |
| iteration-4  |    1 | Failed / ResourceLimit | no            |           null |     5173 |     5530 |      6.0 |                266.9 |           261.0 |      51 |
| iteration-5  |    1 | Failed / ResourceLimit | no            |           null |     5743 |     6155 |      6.0 |                256.7 |           250.7 |      51 |
| iteration-6  |    1 | Failed / ResourceLimit | no            |           null |     5382 |     5804 |      6.0 |                257.9 |           251.9 |      50 |
| iteration-7  |    1 | Failed / ResourceLimit | no            |           null |     5056 |     5438 |      6.0 |                270.6 |           264.6 |      49 |
| iteration-8  |    1 | Failed / ResourceLimit | no            |           null |     5095 |     5446 |      6.0 |                269.1 |           263.1 |      50 |
| iteration-9  |    1 | Failed / ResourceLimit | no            |           null |     5197 |     5583 |      6.0 |                251.2 |           245.2 |      50 |
| iteration-10 |    1 | Failed / ResourceLimit | no            |           null |     5310 |     5723 |      6.0 |                261.3 |           255.3 |      51 |

All scan attempts had `stderrObserved: false`, complete sanitized driver lines
(`ready`, `scan_started`, `scan_finished`), and no changed locations
(`changesComputed: false`). The report has no scan timing statistics because
all measured attempts were non-authoritative.

### Cancellation attempts

| Attempt  | Exit | Status / outcome      | Stop latency ms | `scanMs` | Total ms | Idle MiB | Peak MiB | Incremental MiB | Samples |
| -------- | ---: | --------------------- | --------------: | -------: | -------: | -------: | -------: | --------------: | ------: |
| cancel-1 |    0 | Cancelled / Cancelled |              22 |      272 |      641 |     12.8 |     58.6 |            45.8 |       5 |
| cancel-2 |    0 | Cancelled / Cancelled |              22 |      272 |      634 |     13.2 |     57.8 |            44.5 |       5 |
| cancel-3 |    0 | Cancelled / Cancelled |              24 |      274 |      651 |     14.1 |     39.4 |            25.3 |       5 |

All three cancellation attempts had `authoritative: false` (cancellation is
not an authoritative publication) and `locationCount: null`, consistent with
the accepted cancellation contract.

### Durable state inspection

A read-only SQLite inspection of the harness database created for the
warm-up/measured runs confirmed:

- `scan_job`: 11 rows, all `state = failed`, `last_error_code = resource_limit`;
- `scan_run`: 11 rows, all `state = failed`, `outcome = failed`,
  `error_code = resource_limit`;
- `scan_stage`: 11 rows, all `state = discarded`, `record_count = 9728`,
  `path_bytes = 1,275,034`; `scan_stage_observation`: 0 rows; `file_location`:
  0 rows.

The driver's sanitized `scan_finished` line reports `status: Failed`,
`outcome: ResourceLimit`, `error_code: null`, `location_count` absent/null; the
durable `resource_limit` error code is retained in the database. No partial
file list was published.

## Interpretation and boundaries

- This run did **not** qualify the 100,000-entry set on current `main`: all
  warm-up and measured scans ended `ResourceLimit` before publication after
  each durable stage had recorded 9,728 observations (19 full batches), and no
  authoritative `Complete` location count was produced. The fixture's 100,050
  observable entries and 8,000-leaf `roots` shard exceed the current
  10,000-observation and 4,096-pending-directory bounds.
- The measured incremental working-set peak during the attempted run was
  **264.6 MiB**, above the provisional `<=128 MiB` target even though the run
  aborted early. The target therefore **did not hold** on this measurement.
- The 5,056-5,857 ms scan times are the elapsed time of the aborted attempts,
  not a completion time for 100,000 entries.
- This is a driver-process working-set measurement, not installed desktop
  incremental private memory; no GUI interaction or installed application was
  used. It does not amend the Phase 2 plan, acceptance record, quotas, budgets,
  or production-scanning boundary.
- No application code, fixture definition, plan, or acceptance document was
  modified. The pre-existing #96 bounded chunked-snapshot work was read only
  as proposal history and is not implemented here.
