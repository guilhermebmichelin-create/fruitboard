//! Deterministic structured-mutation fuzz target for `parse_bytes`.
//!
//! Promise context: `SECURITY.md` asks for parser fuzzing with retained
//! non-sensitive crash fixtures. This target is the minimal honest slice:
//! it runs on the pinned stable toolchain (`cargo test`, no nightly, no
//! `cargo-fuzz`/libFuzzer), mutates seed bytes with a deterministic PRNG,
//! and asserts the production entry point never panics, never hangs past a
//! generous per-case wall-clock bound, and keeps its output inside the
//! parser's documented ceilings.
//!
//! Seeds are constructed bytes only:
//! - every `*.flp` under `fixtures/parser-corpus/` (approved synthetic GUI
//!   saves and byte-derived robustness fixtures, read read-only), and
//! - small streams built in memory below (valid, truncated, framing-edge).
//!   Genuine pilot-build saves (CB26/CB25, issue #462) are not collected
//!   and no genuine-save coverage is claimed. Any crash fixture retained
//!   from this target must likewise be constructed bytes, never a genuine
//!   save.
//!
//! Reproduce any case deterministically: the PRNG seed and per-seed case
//! count come from `FLP_FUZZ_SEED` and `FLP_FUZZ_CASES_PER_SEED`
//! (defaults below). A failing assertion prints the seed name, case index,
//! input SHA-256 and input length, which is enough to rebuild the exact
//! input for minimization.
//!
//! Longer local sessions: raise the case count, e.g.
//! `FLP_FUZZ_CASES_PER_SEED=500`. Short sessions must never be reported
//! as "fuzzed clean"; report duration, corpus size and findings instead.

use fruitboard_flp_parser::{MAX_FILE_BYTES, parse_bytes, sha256_hex};
use std::time::Instant;

const DEFAULT_PRNG_SEED: u64 = 0x9E37_79B9_7F4A_7C15;
const DEFAULT_CASES_PER_SEED: usize = 25;
/// Generous anti-hang tripwire per mutated input. Ordinary parses finish
/// in milliseconds; this bound only catches pathological blowup without
/// making CI flaky.
const MAX_CASE_MILLIS: u128 = 10_000;
/// Generous anti-blowup tripwire on serialized output. Ordinary outputs
/// are a few kilobytes; this only catches unbounded growth.
const MAX_OUTPUT_BYTES: usize = 4 * 1024 * 1024;
const MAX_EVENTS: u64 = 100_000;
const MAX_CHANNELS: u64 = 256;
const MAX_PATTERNS: u64 = 1024;
const MAX_MUTATED_BYTES: usize = 1024 * 1024;

fn env_usize(name: &str, fallback: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|raw| raw.parse::<usize>().ok())
        .unwrap_or(fallback)
}

fn env_u64(name: &str, fallback: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|raw| {
            let body = raw.strip_prefix("0x").unwrap_or(&raw);
            u64::from_str_radix(body, 16)
                .ok()
                .or_else(|| raw.parse::<u64>().ok())
        })
        .unwrap_or(fallback)
}

/// Minimal xorshift64* generator. Deliberately dependency-free so the
/// target needs no new crate on the pinned toolchain.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: usize) -> usize {
        debug_assert!(bound > 0);
        (self.next_u64() % bound as u64) as usize
    }

    fn byte(&mut self) -> u8 {
        self.next_u64() as u8
    }
}

fn mutate(rng: &mut Rng, seed: &[u8]) -> Vec<u8> {
    const INSERT_CAP: usize = 32;
    let mut bytes = seed.to_vec();
    // Empty seeds only support insertion; every other operator needs a
    // non-empty input.
    let op = if bytes.is_empty() { 4 } else { rng.below(9) };
    match op {
        // Flip one random bit.
        0 => {
            let at = rng.below(bytes.len());
            bytes[at] ^= 1 << rng.below(8);
        }
        // Replace one random byte.
        1 => {
            let at = rng.below(bytes.len());
            bytes[at] = rng.byte();
        }
        // Truncate at a random point (possibly to empty).
        2 => {
            let at = rng.below(bytes.len() + 1);
            bytes.truncate(at);
        }
        // Delete a random span of 1..=32 bytes.
        3 => {
            let at = rng.below(bytes.len());
            let len = rng.below(INSERT_CAP.min(bytes.len() - at)) + 1;
            bytes.drain(at..at + len);
        }
        // Insert 1..=32 random bytes at a random position.
        4 => {
            let at = rng.below(bytes.len() + 1);
            let len = rng.below(INSERT_CAP) + 1;
            let mut chunk = vec![0u8; len];
            for slot in &mut chunk {
                *slot = rng.byte();
            }
            bytes.splice(at..at, chunk);
        }
        // Duplicate a random span at a random position.
        5 => {
            let from = rng.below(bytes.len());
            let len = rng.below(INSERT_CAP.min(bytes.len() - from)) + 1;
            let chunk = bytes[from..from + len].to_vec();
            let at = rng.below(bytes.len() + 1);
            bytes.splice(at..at, chunk);
        }
        // Swap two random bytes.
        6 => {
            let first = rng.below(bytes.len());
            let second = rng.below(bytes.len());
            bytes.swap(first, second);
        }
        // Rewrite the declared header channel count (offsets 10..12).
        7 => {
            if bytes.len() >= 12 {
                let channels = rng.next_u64() as u16;
                bytes[10..12].copy_from_slice(&channels.to_le_bytes());
            } else {
                let at = rng.below(bytes.len());
                bytes[at] = rng.byte();
            }
        }
        // Rewrite the declared FLdt length (offsets 18..22) with a value
        // near the real one or a random small one.
        _ => {
            if bytes.len() >= 22 {
                let real = bytes.len().saturating_sub(22) as u32;
                let declared = if rng.below(2) == 0 {
                    real.wrapping_add(rng.below(64) as u32)
                } else {
                    rng.next_u64() as u32
                };
                bytes[18..22].copy_from_slice(&declared.to_le_bytes());
            } else {
                let at = rng.below(bytes.len());
                bytes[at] = rng.byte();
            }
        }
    }
    if bytes.len() > MAX_MUTATED_BYTES {
        bytes.truncate(MAX_MUTATED_BYTES);
    }
    bytes
}

/// Build a minimal FLP stream in memory: FLhd header plus `events` after
/// the automatic version event. Constructed bytes only.
fn stream(version: &str, channels: u16, events: &[u8]) -> Vec<u8> {
    let mut body = vec![199, (version.len() + 1) as u8];
    body.extend_from_slice(version.as_bytes());
    body.push(0);
    body.extend_from_slice(events);
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&96_u16.to_le_bytes());
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&body);
    bytes
}

fn varlen(mut length: usize) -> Vec<u8> {
    let mut out = Vec::new();
    while length >= 128 {
        out.push((length as u8 & 127) | 128);
        length >>= 7;
    }
    out.push(length as u8);
    out
}

fn constructed_seeds() -> Vec<(&'static str, Vec<u8>)> {
    let mut seeds = vec![
        ("constructed-empty", Vec::new()),
        ("constructed-one-byte", vec![0x46]),
        ("constructed-header-only", b"FLhd".to_vec()),
        (
            "constructed-minimal-valid",
            stream("26.1.0.5530", 0, &[156, 0x50, 0xC3, 0x01, 0x00]),
        ),
        ("constructed-empty-events", stream("26.1.0.5530", 0, &[])),
        (
            "constructed-unknown-era",
            stream("99.0.0.0", 0, &[156, 0x50, 0xC3, 0x01, 0x00]),
        ),
        (
            "constructed-truncated-tail",
            stream("26.1.0.5530", 1, &[64, 0]),
        ),
    ];
    // Varlen-length event (id 250) with a declared payload larger than the
    // stream: the walker must fail typed, not read out of bounds.
    let mut overrun = vec![250];
    overrun.extend_from_slice(&varlen(64));
    overrun.extend_from_slice(&[0x41; 8]);
    seeds.push((
        "constructed-varlen-overrun",
        stream("26.1.0.5530", 0, &overrun),
    ));
    // Oversized buffer: must fail fast with FILE_SIZE_LIMIT.
    seeds.push((
        "constructed-oversized",
        vec![0u8; MAX_FILE_BYTES as usize + 1],
    ));
    seeds
}

fn corpus_seeds() -> Vec<(String, Vec<u8>)> {
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures/parser-corpus");
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .expect("parser corpus directory must exist")
        .map(|entry| entry.expect("corpus entry must be readable").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "flp"))
        .collect();
    entries.sort();
    entries
        .into_iter()
        .map(|path| {
            let name = path
                .file_name()
                .expect("corpus file must have a name")
                .to_string_lossy()
                .into_owned();
            let bytes = std::fs::read(&path).expect("corpus fixture must be readable");
            (format!("corpus-{name}"), bytes)
        })
        .collect()
}

fn check_output(seed_name: &str, case_index: usize, input: &[u8], output: &serde_json::Value) {
    let context = format!(
        "seed={seed_name} case={case_index} input_len={} input_sha256={}",
        input.len(),
        sha256_hex(input)
    );
    let outcome = output["outcome"]
        .as_str()
        .expect("outcome must be a string");
    assert!(
        matches!(outcome, "complete" | "partial" | "failed" | "unsupported"),
        "unexpected outcome {outcome} ({context})"
    );
    if matches!(outcome, "failed" | "unsupported") {
        assert!(
            output["code"].is_string(),
            "typed outcome without code ({context})"
        );
    }
    if let Some(count) = output["eventCount"].as_u64() {
        assert!(
            count <= MAX_EVENTS,
            "eventCount {count} exceeds {MAX_EVENTS} ({context})"
        );
    }
    if let Some(count) = output["channelCount"]["value"].as_u64() {
        assert!(
            count <= MAX_CHANNELS,
            "channelCount {count} exceeds {MAX_CHANNELS} ({context})"
        );
    }
    if let Some(count) = output["patternCount"]["value"].as_u64() {
        assert!(
            count <= MAX_PATTERNS,
            "patternCount {count} exceeds {MAX_PATTERNS} ({context})"
        );
    }
    if let Some(clips) = output["playlistPatternClips"]["value"].as_array() {
        assert!(
            clips.len() <= MAX_PATTERNS as usize,
            "playlist clips exceed {MAX_PATTERNS} ({context})"
        );
    }
    let serialized = serde_json::to_string(output).expect("output must serialize");
    assert!(
        serialized.len() <= MAX_OUTPUT_BYTES,
        "output {} bytes exceeds {MAX_OUTPUT_BYTES} ({context})",
        serialized.len()
    );
}

#[test]
fn fuzz_parse_bytes_with_structured_mutations() {
    let prng_seed = env_u64("FLP_FUZZ_SEED", DEFAULT_PRNG_SEED);
    let cases_per_seed = env_usize("FLP_FUZZ_CASES_PER_SEED", DEFAULT_CASES_PER_SEED);
    let mut seeds: Vec<(String, Vec<u8>)> = corpus_seeds();
    seeds.extend(
        constructed_seeds()
            .into_iter()
            .map(|(name, bytes)| (name.to_owned(), bytes)),
    );
    assert!(
        !seeds.is_empty(),
        "fuzz target needs at least one seed (corpus missing?)"
    );

    let mut rng = Rng(prng_seed.wrapping_add(0x9E37_79B9_7F4A_7C15));
    let mut total = 0usize;
    let mut max_millis = 0u128;
    let mut max_output = 0usize;
    for (seed_name, seed_bytes) in &seeds {
        for case_index in 0..cases_per_seed {
            let input = if case_index == 0 {
                seed_bytes.clone()
            } else {
                mutate(&mut rng, seed_bytes)
            };
            let started = Instant::now();
            let output = parse_bytes(&input);
            let elapsed = started.elapsed();
            // Catch hangs without killing the suite: the bound is
            // generous on purpose; tripping it means real blowup.
            assert!(
                elapsed.as_millis() <= MAX_CASE_MILLIS,
                "parse took {} ms (seed={seed_name} case={case_index} input_len={})",
                elapsed.as_millis(),
                input.len()
            );
            max_millis = max_millis.max(elapsed.as_millis());
            let serialized_len = serde_json::to_string(&output)
                .expect("output must serialize")
                .len();
            max_output = max_output.max(serialized_len);
            check_output(seed_name, case_index, &input, &output);
            total += 1;
        }
    }
    eprintln!(
        "fuzz_parse_bytes: seeds={} cases_per_seed={cases_per_seed} total={total} \
         prng_seed=0x{prng_seed:016x} max_case_ms={max_millis} \
         max_output_bytes={max_output}",
        seeds.len()
    );
}
