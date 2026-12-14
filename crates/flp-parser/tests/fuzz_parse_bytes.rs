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
//! - small streams built in memory below (valid, truncated at envelope and
//!   event boundaries, event-172 extended-ID size classes, text around the
//!   FL 11.5 UTF-16LE switch, unknown ids, malformed/oversized length
//!   prefixes, and the round-3 families: systematic FLhd/FLdt header-field
//!   sweeps, era/version-boundary patterns, tail-focused truncations, and
//!   extended-ID edge cases around the FL 25.2.3 escape gate).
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

/// Build the FLdt body: the saved-version event (id 199) followed by the
/// caller's events. Constructed bytes only.
fn body(version: &str, events: &[u8]) -> Vec<u8> {
    let mut body = vec![199, (version.len() + 1) as u8];
    body.extend_from_slice(version.as_bytes());
    body.push(0);
    body.extend_from_slice(events);
    body
}

/// Wrap a body in the exact FLhd/FLdt envelope. The declared data length
/// always matches the body, so rejection comes from the event walk.
fn envelope(channels: u16, body: &[u8]) -> Vec<u8> {
    let mut bytes = b"FLhd".to_vec();
    bytes.extend_from_slice(&6_u32.to_le_bytes());
    bytes.extend_from_slice(&0_u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&96_u16.to_le_bytes());
    bytes.extend_from_slice(b"FLdt");
    bytes.extend_from_slice(&(body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(body);
    bytes
}

/// Build a minimal FLP stream in memory: FLhd header plus `events` after
/// the automatic version event. Constructed bytes only.
fn stream(version: &str, channels: u16, events: &[u8]) -> Vec<u8> {
    envelope(channels, &body(version, events))
}

/// Truncate the event stream while keeping the declared FLdt length
/// consistent, so the walker (not the envelope check) sees the cut.
fn truncated_stream(version: &str, channels: u16, events: &[u8], cut: usize) -> Vec<u8> {
    let mut body = body(version, events);
    body.truncate(cut.min(body.len()));
    envelope(channels, &body)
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

/// One channel-list event (id 64) carrying a 16-bit channel id.
fn channel_event(id: u16) -> Vec<u8> {
    let mut out = vec![64];
    out.extend_from_slice(&id.to_le_bytes());
    out
}

/// One variable-length event (`id` >= 192) with `payload` bytes.
fn text_event(id: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![id];
    out.extend_from_slice(&varlen(payload.len()));
    out.extend_from_slice(payload);
    out
}

/// UTF-16LE text with the mandatory trailing NUL code unit.
fn utf16_units(text: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(&0_u16.to_le_bytes());
    out
}

/// Event-172 escape: a four-byte extended id whose top nibble selects the
/// payload class (0x0 byte, 0x4 word, 0x8 dword, 0xC variable-length;
/// other nibbles fall back to the byte class).
fn escaped_event(extended_id: u32, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![172];
    out.extend_from_slice(&extended_id.to_le_bytes());
    if extended_id >> 28 == 0xC {
        out.extend_from_slice(&varlen(payload.len()));
    }
    out.extend_from_slice(payload);
    out
}

/// Raw event-172 escape prefix: the escape byte plus the four-byte
/// extended ID, with no payload framing implied. Round-3 families use
/// it to hand-frame truncated or malformed payloads (for example a
/// variable-length prefix cut short, or an overlong length encoding)
/// that [`escaped_event`] cannot express.
fn escape_prefix(extended_id: u32) -> Vec<u8> {
    let mut out = vec![172];
    out.extend_from_slice(&extended_id.to_le_bytes());
    out
}

fn constructed_seeds() -> Vec<(String, Vec<u8>)> {
    let mut seeds: Vec<(String, Vec<u8>)> = vec![
        ("constructed-empty".to_owned(), Vec::new()),
        ("constructed-one-byte".to_owned(), vec![0x46]),
        ("constructed-header-only".to_owned(), b"FLhd".to_vec()),
        (
            "constructed-minimal-valid".to_owned(),
            stream("26.1.0.5530", 0, &[156, 0x50, 0xC3, 0x01, 0x00]),
        ),
        (
            "constructed-empty-events".to_owned(),
            stream("26.1.0.5530", 0, &[]),
        ),
        (
            "constructed-unknown-era".to_owned(),
            stream("99.0.0.0", 0, &[156, 0x50, 0xC3, 0x01, 0x00]),
        ),
        (
            "constructed-truncated-tail".to_owned(),
            stream("26.1.0.5530", 1, &[64, 0]),
        ),
    ];
    // Varlen-length event (id 250) with a declared payload larger than the
    // stream: the walker must fail typed, not read out of bounds.
    let mut overrun = vec![250];
    overrun.extend_from_slice(&varlen(64));
    overrun.extend_from_slice(&[0x41; 8]);
    seeds.push((
        "constructed-varlen-overrun".to_owned(),
        stream("26.1.0.5530", 0, &overrun),
    ));
    // Oversized buffer: must fail fast with FILE_SIZE_LIMIT.
    seeds.push((
        "constructed-oversized".to_owned(),
        vec![0u8; MAX_FILE_BYTES as usize + 1],
    ));

    // Event-172 extended ids. From FL 25.2.3 on, 172 escapes to a
    // four-byte id whose top nibble selects the payload class.
    for (name, version, events) in [
        (
            "constructed-extended-id-word",
            "26.1.0.5530",
            escaped_event(0x4000_0101, &[0xAA, 0xBB]),
        ),
        (
            "constructed-extended-id-dword",
            "26.1.0.5530",
            escaped_event(0x8000_0102, &[0xAA, 0xBB, 0xCC, 0xDD]),
        ),
        (
            "constructed-extended-id-varlen",
            "26.1.0.5530",
            escaped_event(0xC000_0103, &[0x01, 0x02, 0x03]),
        ),
        (
            "constructed-extended-id-byte",
            "26.1.0.5530",
            escaped_event(0x0000_0104, &[0xAA]),
        ),
        // Nibbles other than 0x0/0x4/0x8/0xC take the byte class.
        (
            "constructed-extended-id-other-nibble",
            "26.1.0.5530",
            escaped_event(0x1000_0105, &[0xAA]),
        ),
        (
            "constructed-extended-id-banner",
            "26.1.0.5530",
            escaped_event(0xC000_0101, &[0x01]),
        ),
        (
            "constructed-extended-id-word-missing-payload",
            "26.1.0.5530",
            escaped_event(0x4000_0106, &[]),
        ),
        (
            "constructed-extended-id-truncated-id",
            "26.1.0.5530",
            vec![172, 0x01, 0x01],
        ),
        (
            "constructed-extended-id-classic-framing",
            "24.1.0.4225",
            vec![172, 0x01, 0x02, 0x03, 0x04],
        ),
        (
            "constructed-extended-id-classic-truncated",
            "24.1.0.4225",
            vec![172, 0x01, 0x02, 0x03],
        ),
        (
            "constructed-extended-id-varlen-malformed",
            "26.1.0.5530",
            vec![
                172, 0x01, 0x01, 0x00, 0xC0, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00,
            ],
        ),
    ] {
        seeds.push((name.to_owned(), stream(version, 0, &events)));
    }

    // Text events around the FL 11.5 UTF-16LE switch. The single-byte
    // payload is deliberately not decoded for any era.
    for (name, version, payload) in [
        (
            "constructed-text-fl11-4-single-byte",
            "11.4.0.0",
            b"Kick\0".to_vec(),
        ),
        (
            "constructed-text-fl11-4-utf16",
            "11.4.0.0",
            utf16_units("Kick"),
        ),
        (
            "constructed-text-fl11-5-single-byte",
            "11.5.0.0",
            b"Kick\0".to_vec(),
        ),
        (
            "constructed-text-fl11-5-utf16",
            "11.5.0.0",
            utf16_units("Kick"),
        ),
        (
            "constructed-text-fl11-4-9-utf16",
            "11.4.9.9999",
            utf16_units("Kick"),
        ),
        (
            "constructed-text-fl11-10-utf16",
            "11.10.0.0",
            utf16_units("Kick"),
        ),
        (
            "constructed-text-fl12-utf16",
            "12.0.0.0",
            utf16_units("Kick"),
        ),
    ] {
        let mut events = channel_event(0);
        events.extend_from_slice(&text_event(203, &payload));
        seeds.push((name.to_owned(), stream(version, 1, &events)));
    }
    let mut max_text = [b'A', 0x00].repeat(4095);
    max_text.extend_from_slice(&[0x00, 0x00]);
    let mut over_max_text = [b'A', 0x00].repeat(4096);
    over_max_text.extend_from_slice(&[0x00, 0x00]);
    for (name, payload) in [
        ("constructed-text-odd-length", vec![b'A', 0x00, b'B']),
        (
            "constructed-text-missing-terminator",
            utf16_units("Kick")[..8].to_vec(),
        ),
        (
            "constructed-text-embedded-nul",
            vec![b'A', 0x00, 0x00, 0x00, b'B', 0x00, 0x00, 0x00],
        ),
        (
            "constructed-text-lone-high-surrogate",
            vec![0x00, 0xD8, 0x00, 0x00],
        ),
        (
            "constructed-text-lone-low-surrogate",
            vec![0x00, 0xDC, 0x00, 0x00],
        ),
        ("constructed-text-empty-payload", Vec::new()),
        ("constructed-text-one-byte", vec![0x41]),
        ("constructed-text-max-8192", max_text),
        ("constructed-text-over-max-8192", over_max_text),
    ] {
        let mut events = channel_event(0);
        events.extend_from_slice(&text_event(203, &payload));
        seeds.push((name.to_owned(), stream("11.5.0.0", 1, &events)));
    }

    // Unknown ids across every one-byte size class.
    for (name, events) in [
        ("constructed-unknown-id-0", vec![0, 0x00]),
        ("constructed-unknown-id-1", vec![1, 0xFF]),
        ("constructed-unknown-id-62", vec![62, 0x7F]),
        ("constructed-unknown-id-63", vec![63, 0xAA]),
        ("constructed-unknown-id-66", vec![66, 0xAA, 0xBB]),
        ("constructed-unknown-id-127", vec![127, 0xBB, 0xCC]),
        (
            "constructed-unknown-id-170",
            vec![170, 0x01, 0x02, 0x03, 0x04],
        ),
        (
            "constructed-unknown-id-191",
            vec![191, 0x01, 0x02, 0x03, 0x04],
        ),
        ("constructed-unknown-id-192", vec![192, 0x00]),
        ("constructed-unknown-id-200", vec![200, 0x01, 0x41]),
        ("constructed-unknown-id-254", vec![254, 0x02, 0x41, 0x42]),
        ("constructed-unknown-id-255", vec![255, 0x00]),
        (
            "constructed-unknown-ids-mixed",
            vec![
                0, 0x00, 1, 0xFF, 62, 0x7F, 66, 0xAA, 0xBB, 170, 0x01, 0x02, 0x03, 0x04, 173, 0x00,
                210, 0x00, 250, 0x00,
            ],
        ),
    ] {
        seeds.push((name.to_owned(), stream("26.1.0.5530", 0, &events)));
    }

    // Malformed and oversized variable-length prefixes.
    let length_seeds = [
        ("constructed-length-continuation-eof", vec![250, 0x80]),
        (
            "constructed-length-continuation-too-long",
            vec![250, 0x80, 0x80, 0x80, 0x80, 0x80, 0x00],
        ),
        (
            "constructed-length-declared-huge",
            vec![250, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F],
        ),
        ("constructed-length-zero", vec![250, 0x00]),
        ("constructed-length-127", vec![250, 0x7F]),
    ];
    for (name, events) in length_seeds {
        seeds.push((name.to_owned(), stream("26.1.0.5530", 0, &events)));
    }
    for (name, id, length) in [
        (
            "constructed-length-interpreted-at-limit",
            250u8,
            2 * 1024 * 1024usize,
        ),
        (
            "constructed-length-interpreted-over-limit",
            250,
            2 * 1024 * 1024 + 1,
        ),
        (
            "constructed-length-event213-over-interpreted",
            213,
            2 * 1024 * 1024 + 1,
        ),
        (
            "constructed-length-event213-at-file-limit",
            213,
            MAX_FILE_BYTES as usize,
        ),
        (
            "constructed-length-event213-over-file-limit",
            213,
            MAX_FILE_BYTES as usize + 1,
        ),
    ] {
        let mut events = vec![id];
        events.extend_from_slice(&varlen(length));
        seeds.push((name.to_owned(), stream("26.1.0.5530", 0, &events)));
    }

    // Envelope truncation at every byte of the fixed header/version prefix,
    // then a self-consistent walker truncation at every body byte.
    let canonical = stream("26.1.0.5530", 0, &[156, 0x50, 0xC3, 0x01, 0x00]);
    for cut in 0..=22usize {
        seeds.push((
            format!("constructed-envelope-truncated-{cut:02}"),
            canonical[..cut.min(canonical.len())].to_vec(),
        ));
    }
    let mut tour = vec![156];
    tour.extend_from_slice(&120_000_u32.to_le_bytes());
    tour.extend_from_slice(&channel_event(0));
    tour.extend_from_slice(&text_event(203, &utf16_units("Kick")));
    tour.extend_from_slice(&escaped_event(0x4000_0101, &[0xAA, 0xBB]));
    tour.extend_from_slice(&[255, 0x02, 0x41, 0x42]);
    let tour_body_len = body("26.1.0.5530", &tour).len();
    for cut in 0..=tour_body_len {
        seeds.push((
            format!("constructed-body-truncated-{cut:02}"),
            truncated_stream("26.1.0.5530", 1, &tour, cut),
        ));
    }

    // Envelope field corruption on an otherwise valid stream.
    let mut patched = canonical.clone();
    patched[4..8].copy_from_slice(&5_u32.to_le_bytes());
    seeds.push(("constructed-envelope-header-length-5".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[4..8].copy_from_slice(&7_u32.to_le_bytes());
    seeds.push(("constructed-envelope-header-length-7".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[10..12].copy_from_slice(&(MAX_CHANNELS as u16 + 1).to_le_bytes());
    seeds.push(("constructed-envelope-channels-over".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[10..12].copy_from_slice(&(MAX_CHANNELS as u16).to_le_bytes());
    seeds.push(("constructed-envelope-channels-max".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[12..14].copy_from_slice(&0_u16.to_le_bytes());
    seeds.push(("constructed-envelope-ppq-zero".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[14] = b'X';
    seeds.push(("constructed-envelope-missing-fl-dt".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[18..22].copy_from_slice(&0_u32.to_le_bytes());
    seeds.push(("constructed-envelope-declared-zero".to_owned(), patched));
    let mut patched = canonical.clone();
    patched[18..22].copy_from_slice(&u32::MAX.to_le_bytes());
    seeds.push(("constructed-envelope-declared-max".to_owned(), patched));
    let declared = (canonical.len() - 22) as u32;
    let mut patched = canonical.clone();
    patched[18..22].copy_from_slice(&(declared - 1).to_le_bytes());
    seeds.push((
        "constructed-envelope-declared-minus-one".to_owned(),
        patched,
    ));
    let mut patched = canonical.clone();
    patched[18..22].copy_from_slice(&(declared + 1).to_le_bytes());
    seeds.push(("constructed-envelope-declared-plus-one".to_owned(), patched));
    let mut patched = canonical.clone();
    patched.push(0x00);
    seeds.push(("constructed-envelope-trailing-byte".to_owned(), patched));
    let mut patched = canonical.clone();
    patched.pop();
    seeds.push(("constructed-envelope-missing-last-byte".to_owned(), patched));
    seeds.push((
        "constructed-envelope-21-bytes".to_owned(),
        canonical[..21].to_vec(),
    ));

    // Channel-list overrun: header admits 256 channels, the 257th event
    // must trip the walker's own ceiling.
    let mut channels_overrun = Vec::new();
    for id in 0..=(MAX_CHANNELS as u16) {
        channels_overrun.extend_from_slice(&channel_event(id));
    }
    seeds.push((
        "constructed-channel-count-overrun".to_owned(),
        stream("26.1.0.5530", MAX_CHANNELS as u16, &channels_overrun),
    ));

    // ---- Round 3 families. Appended last so every round 1-2 seed
    // keeps its exact PRNG mutation sequence; each family below uses
    // a base stream or tail the earlier rounds never built, so no
    // seed here is byte-identical to an earlier one. ----

    // Systematic mutation of a valid header: every field of the fixed
    // 22-byte envelope swept on a two-channel base stream. Round 2
    // patched single values (header size 5/7, channels 256/257, PPQ
    // 0, declared length 0/MAX/+/-1, one FLdt byte) on the minimal
    // stream; these sweeps take the remaining values, both magics
    // byte by byte, big-endian spellings, and FLdt displacement.
    let mut header_base_events = channel_event(0);
    header_base_events.extend_from_slice(&channel_event(1));
    header_base_events.extend_from_slice(&[156, 0x50, 0xC3, 0x01, 0x00]);
    let header_base = stream("26.1.0.5530", 2, &header_base_events);
    for pos in 0..4 {
        let mut patched = header_base.clone();
        patched[pos] ^= 0x20;
        seeds.push((
            format!("constructed-header3-flhd-byte{pos}-case"),
            patched.clone(),
        ));
        patched[pos] = 0x00;
        seeds.push((format!("constructed-header3-flhd-byte{pos}-zero"), patched));
    }
    for pos in 14..18 {
        let mut patched = header_base.clone();
        patched[pos] ^= 0x20;
        seeds.push((
            format!("constructed-header3-fldt-byte{pos}-case"),
            patched.clone(),
        ));
        patched[pos] = 0x00;
        seeds.push((format!("constructed-header3-fldt-byte{pos}-zero"), patched));
    }
    for header_size in [0_u32, 1, 4, 8, 255, 65_536, 0x7FFF_FFFF, u32::MAX] {
        let mut patched = header_base.clone();
        patched[4..8].copy_from_slice(&header_size.to_le_bytes());
        seeds.push((format!("constructed-header3-size-{header_size}"), patched));
    }
    let mut patched = header_base.clone();
    patched[4..8].copy_from_slice(&6_u32.to_be_bytes());
    seeds.push(("constructed-header3-size-be6".to_owned(), patched));
    for declared_format in [1_u16, 2, 0x00FF, 0xFF00, 0x8000, 0xFFFF] {
        let mut patched = header_base.clone();
        patched[8..10].copy_from_slice(&declared_format.to_le_bytes());
        seeds.push((
            format!("constructed-header3-format-{declared_format}"),
            patched,
        ));
    }
    for ppq in [1_u16, 48, 95, 97, 384, 0x8000, 0xFFFF] {
        let mut patched = header_base.clone();
        patched[12..14].copy_from_slice(&ppq.to_le_bytes());
        seeds.push((format!("constructed-header3-ppq-{ppq}"), patched));
    }
    let mut patched = header_base.clone();
    patched[12..14].copy_from_slice(&96_u16.to_be_bytes());
    seeds.push(("constructed-header3-ppq-be96".to_owned(), patched));
    for channels in [1_u16, 3, 255, 511, 512, 0x7FFF, 0x8000, 0xFFFF] {
        let mut patched = header_base.clone();
        patched[10..12].copy_from_slice(&channels.to_le_bytes());
        seeds.push((format!("constructed-header3-channels-{channels}"), patched));
    }
    let actual_declared = (header_base.len() - 22) as u32;
    for declared in [
        actual_declared - 2,
        actual_declared + 2,
        actual_declared + 16,
        actual_declared + 65_536,
        0x7FFF_FFFF,
        0x8000_0000,
    ] {
        let mut patched = header_base.clone();
        patched[18..22].copy_from_slice(&declared.to_le_bytes());
        seeds.push((format!("constructed-header3-declared-{declared}"), patched));
    }
    let mut patched = header_base.clone();
    patched[18..22].copy_from_slice(&actual_declared.to_be_bytes());
    seeds.push(("constructed-header3-declared-be".to_owned(), patched));
    let mut patched = header_base.clone();
    patched.splice(14..14, [0x00]);
    seeds.push(("constructed-header3-fldt-shifted-1".to_owned(), patched));
    let mut patched = header_base.clone();
    patched.splice(14..14, [0x00, 0x00, 0x00, 0x00]);
    seeds.push(("constructed-header3-fldt-shifted-4".to_owned(), patched));
    let mut patched = header_base.clone();
    patched.splice(14..14, *b"FLdt");
    seeds.push(("constructed-header3-fldt-duplicated".to_owned(), patched));
    let mut patched = header_base[..14].to_vec();
    patched.extend_from_slice(&header_base[18..]);
    seeds.push(("constructed-header3-fldt-removed".to_owned(), patched));

    // Era-boundary version patterns. The walker admits only
    // digit/dot version strings of at most 32 bytes, so these split
    // into patterns that reach era detection (boundary majors,
    // u32 component overflows, empty/missing components, leading
    // zeros, the exact 32-byte limit) and patterns its version gate
    // rejects first (33 bytes, spaces, signs, letters, empty,
    // embedded NUL, non-ASCII). The channel + UTF-16 text tail is
    // fixed so only era framing varies; the FL 11.5 text-switch
    // neighbours were round 2, the remaining era-table edges are
    // new here.
    let mut era_tail = channel_event(0);
    era_tail.extend_from_slice(&text_event(203, &utf16_units("Kick")));
    let era_versions: Vec<String> = vec![
        "0.0.0.0".to_owned(),
        "1.0.0.0".to_owned(),
        "6.0.0.0".to_owned(),
        "8.1.0.0".to_owned(),
        "9.0.0.0".to_owned(),
        "11.6.0.0".to_owned(),
        "19.99.0.0".to_owned(),
        "20.0.0.0".to_owned(),
        "21.0.0.0".to_owned(),
        "26.0.0.0".to_owned(),
        "27.0.0.0".to_owned(),
        "4294967295.255.255.255".to_owned(),
        "4294967296.0.0.0".to_owned(),
        "11.4294967296.0.0".to_owned(),
        "11.5.4294967296.0".to_owned(),
        "011.05.0.0".to_owned(),
        "00026.0001.0000.5530".to_owned(),
        "11.005.0.0".to_owned(),
        "11..5.0".to_owned(),
        "11.5.0.".to_owned(),
        ".".to_owned(),
        "26".to_owned(),
        "11.5".to_owned(),
        "25.2".to_owned(),
        "26.1.0.5530.99999".to_owned(),
        format!("26.1.0.{}", "0".repeat(25)),
        format!("26.1.0.{}", "0".repeat(26)),
        "26.1.0.5530 ".to_owned(),
        "+26.1.0.0".to_owned(),
        "26.1.0.553a".to_owned(),
        String::new(),
        "é.5.0.0".to_owned(),
        "2\u{0}6.1.0.0".to_owned(),
    ];
    for (index, version) in era_versions.iter().enumerate() {
        seeds.push((
            format!("constructed-era3-{index:02}"),
            stream(version, 1, &era_tail),
        ));
    }
    // Pattern-layout probes: events 17/18/65/193 are interpreted
    // only in the FL2026 era, so the same tail under the 25.x/26.x/
    // 27 boundaries exercises both sides of that gate.
    let mut pattern_tail = channel_event(0);
    pattern_tail.extend_from_slice(&[65, 7, 0, 17, 3, 18, 4]);
    pattern_tail.extend_from_slice(&text_event(193, &utf16_units("Main")));
    for version in ["25.9.9.9", "26.0.0.0", "26.99.0.0", "27.0.0.0"] {
        seeds.push((
            format!("constructed-era3-pattern-{version}"),
            stream(version, 1, &pattern_tail),
        ));
    }

    // Truncated tails. Round 2 cut the minimal stream at every
    // envelope byte and one tour at every body byte, always with
    // the declared length kept consistent. Round 3 instead cuts
    // raw tails that leave the declared length stale, sweeps the
    // last 20 body bytes of a stream ending in surrogate-pair
    // UTF-16 text (mid-unit and mid-surrogate cuts), and cuts at
    // every structural boundary of a two-byte varlen prefix plus
    // the escaped event that carries it.
    let mut text_tail_events = channel_event(0);
    text_tail_events.extend_from_slice(&text_event(203, &utf16_units("AB\u{1D11E}")));
    let text_body_len = body("26.1.0.5530", &text_tail_events).len();
    for cut in text_body_len.saturating_sub(20)..=text_body_len {
        seeds.push((
            format!("constructed-tail3-text-cut-{cut:02}"),
            truncated_stream("26.1.0.5530", 1, &text_tail_events, cut),
        ));
    }
    let mut varlen_tail_events = channel_event(0);
    varlen_tail_events.extend_from_slice(&escaped_event(0xC000_0203, &[0x5A; 128]));
    varlen_tail_events.extend_from_slice(&[7, 0xEE]);
    let tail_body_len = body("26.1.0.5530", &varlen_tail_events).len();
    // Start of the escaped event's two-byte varlen prefix: back the
    // final byte event (2), the 128 payload bytes and the prefix
    // (2) off the body end.
    let prefix_at = tail_body_len - 2 - 128 - 2;
    for cut in [
        prefix_at - 2,
        prefix_at - 1,
        prefix_at,
        prefix_at + 1,
        prefix_at + 2,
        prefix_at + 3,
        tail_body_len - 3,
        tail_body_len - 2,
        tail_body_len - 1,
        tail_body_len,
    ] {
        seeds.push((
            format!("constructed-tail3-varlen-cut-{cut:02}"),
            truncated_stream("26.1.0.5530", 1, &varlen_tail_events, cut),
        ));
    }
    let raw_text_tail = stream("26.1.0.5530", 1, &text_tail_events);
    for minus in [1usize, 2, 3] {
        seeds.push((
            format!("constructed-tail3-raw-text-minus-{minus}"),
            raw_text_tail[..raw_text_tail.len() - minus].to_vec(),
        ));
    }
    let raw_varlen_tail = stream("26.1.0.5530", 1, &varlen_tail_events);
    for minus in [1usize, 2, 5] {
        seeds.push((
            format!("constructed-tail3-raw-varlen-minus-{minus}"),
            raw_varlen_tail[..raw_varlen_tail.len() - minus].to_vec(),
        ));
    }

    // Extended-ID edges. Round 2 sampled one precise-fit payload per
    // size class, one other-nibble ID (0x1), a two-byte truncated ID
    // and classic framing at 24.1. Round 3 sweeps every top nibble
    // with an overlong payload, takes the boundary IDs, hand-frames
    // the variable-length class (declared-zero, 128-byte, overlong
    // and truncated length prefixes, over-limit through the escape
    // path), truncates each fixed class short, and straddles the
    // FL 25.2.3 escape gate with identical event bytes.
    for nibble in 0..16_u32 {
        let extended_id = (nibble << 28) | 0x0000_0207;
        let mut events = escaped_event(extended_id, &[0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6]);
        events.extend_from_slice(&[0, 0x2A]);
        seeds.push((
            format!("constructed-ext1723-nibble-{nibble:x}"),
            stream("26.1.0.5530", 0, &events),
        ));
    }
    for (name, extended_id, payload) in [
        ("zero", 0x0000_0000_u32, vec![0x11]),
        ("word-max-low", 0x4FFF_FFFF_u32, vec![0xAA, 0xBB]),
        ("dword-max-low", 0x8FFF_FFFF_u32, vec![1, 2, 3, 4]),
        ("varlen-zero-id", 0xC000_0000_u32, Vec::new()),
        ("varlen-max-low", 0xCFFF_FFFF_u32, vec![1, 2]),
        ("nibble-f-max", 0xFFFF_FFFF_u32, vec![0x11]),
    ] {
        let mut events = escaped_event(extended_id, &payload);
        events.extend_from_slice(&[0, 0x2A]);
        seeds.push((
            format!("constructed-ext1723-boundary-{name}"),
            stream("26.1.0.5530", 0, &events),
        ));
    }
    let varlen_id = 0xC000_0203_u32;
    let mut events = escape_prefix(varlen_id);
    events.extend_from_slice(&[0x00, 0, 0x2A]);
    seeds.push((
        "constructed-ext1723-varlen-declared-zero".to_owned(),
        stream("26.1.0.5530", 0, &events),
    ));
    let mut events = escape_prefix(varlen_id);
    events.extend_from_slice(&varlen(128));
    events.extend_from_slice(&[0x5A; 128]);
    events.extend_from_slice(&[0, 0x2A]);
    seeds.push((
        "constructed-ext1723-varlen-128".to_owned(),
        stream("26.1.0.5530", 0, &events),
    ));
    let mut events = escape_prefix(varlen_id);
    events.extend_from_slice(&[0x81, 0x80, 0x00, 0xAA]);
    seeds.push((
        "constructed-ext1723-varlen-overlong-1".to_owned(),
        stream("26.1.0.5530", 0, &events),
    ));
    for (index, suffix) in [Vec::new(), vec![0x80], vec![0x80, 0x80]]
        .into_iter()
        .enumerate()
    {
        let mut events = escape_prefix(varlen_id);
        events.extend_from_slice(&suffix);
        seeds.push((
            format!("constructed-ext1723-varlen-prefix-truncated-{index}"),
            stream("26.1.0.5530", 0, &events),
        ));
    }
    let mut events = escape_prefix(varlen_id);
    events.extend_from_slice(&varlen(5));
    events.extend_from_slice(&[1, 2, 3]);
    seeds.push((
        "constructed-ext1723-varlen-overrun".to_owned(),
        stream("26.1.0.5530", 0, &events),
    ));
    let mut events = escape_prefix(varlen_id);
    events.extend_from_slice(&varlen(2 * 1024 * 1024 + 1));
    seeds.push((
        "constructed-ext1723-varlen-over-limit".to_owned(),
        stream("26.1.0.5530", 0, &events),
    ));
    for (name, extended_id, payload) in [
        ("byte-missing", 0x0000_0210_u32, Vec::new()),
        ("word-one-of-two", 0x4000_0211_u32, vec![0xAA]),
        ("dword-none", 0x8000_0212_u32, Vec::new()),
        ("dword-one", 0x8000_0213_u32, vec![0xAA]),
        ("dword-three", 0x8000_0214_u32, vec![0xAA, 0xBB, 0xCC]),
        ("varlen-exact-fit", 0xC000_0215_u32, vec![1, 2, 3, 4]),
    ] {
        seeds.push((
            format!("constructed-ext1723-short-{name}"),
            stream("26.1.0.5530", 0, &escaped_event(extended_id, &payload)),
        ));
    }
    // Identical 172 bytes across the escape gate: classic dword
    // framing consumes the ID bytes as payload below 25.2.3, the
    // escape reading takes them as a varlen-class ID at/above it.
    // Overflow and incomplete version triples parse to the classic
    // side; later majors the era table calls unknown still escape.
    let gate_tail = [172, 0x01, 0x02, 0x03, 0x04, 0xAA, 0xBB, 0, 0x2A];
    for version in [
        "25.2.2.9999",
        "25.2.3.5164",
        "25.2.99.5180",
        "25.3.0.0",
        "25.2.3",
        "25.2",
        "25.2.4294967296",
        "4294967295.2.3.0",
        "99.0.0.0",
    ] {
        seeds.push((
            format!("constructed-ext1723-gate-{version}"),
            stream(version, 0, &gate_tail),
        ));
    }
    let mut chain = escaped_event(0x4000_0221, &[0xAA, 0xBB]);
    chain.extend_from_slice(&escaped_event(0xC000_0222, &[0x68, 0x69]));
    chain.extend_from_slice(&escaped_event(0x0000_0223, &[0xCC]));
    chain.extend_from_slice(&escaped_event(0x8000_0224, &[1, 2, 3, 4]));
    seeds.push((
        "constructed-ext1723-chain-escape".to_owned(),
        stream("26.1.0.5530", 0, &chain),
    ));
    seeds.push((
        "constructed-ext1723-chain-classic".to_owned(),
        stream("25.1.3.4922", 0, &chain),
    ));
    seeds.push((
        "constructed-ext1723-id-all-escape-bytes".to_owned(),
        stream("26.1.0.5530", 0, &escaped_event(0xACAC_ACAC, &[0x00])),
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
    let constructed = constructed_seeds();
    let constructed_count = constructed.len();
    seeds.extend(constructed);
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
        "fuzz_parse_bytes: seeds={} constructed={constructed_count} cases_per_seed={cases_per_seed} \
         total={total} prng_seed=0x{prng_seed:016x} max_case_ms={max_millis} \
         max_output_bytes={max_output}",
        seeds.len()
    );
}
