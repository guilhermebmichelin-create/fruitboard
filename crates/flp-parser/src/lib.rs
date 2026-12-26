//! Bounded, read-only FLP metadata parser selected under ADR-002.
//! Event interpretation derives from research source commit 080e825.
mod authorized_input;
/// Held read-only source authority for native pre/post observations. Contains
/// no parsing operation, Debug/Serialize implementation, or renderer surface.
pub struct AuthorizedSource(authorized_input::AuthorizedInput);
impl AuthorizedSource {
    pub fn file(&self) -> &std::fs::File {
        &self.0.file
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceAuthorizationError {
    Unavailable,
}
pub fn authorize_source(
    path: &std::path::Path,
    root: &std::path::Path,
) -> Result<AuthorizedSource, SourceAuthorizationError> {
    let root = root.to_str().ok_or(SourceAuthorizationError::Unavailable)?;
    authorized_input::open(path, &[root.to_owned()])
        .map(AuthorizedSource)
        .map_err(|_| SourceAuthorizationError::Unavailable)
}
mod automation_counts;
mod automation_details;
pub mod era;
mod mixer_inserts;
mod pattern_note_sequences;
mod pattern_notes;
mod plugin_references;
mod project_info;
pub mod promotion;
#[cfg(feature = "compatibility-research")]
pub mod research;
pub mod supervisor;
pub mod validation;

pub const PROTOCOL_VERSION: u64 = 1;
pub const SCHEMA_VERSION: u64 = 2;
pub const ADAPTER_ID: &str = "rust-flp-parser";
pub const ADAPTER_VERSION: &str = env!("CARGO_PKG_VERSION");

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{Read, Seek};
use std::path::Path;
use std::time::UNIX_EPOCH;

pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_EVENTS: usize = 100_000;
const MAX_CHANNELS: u16 = 256;
// Opaque plugin-state events can occupy most of an ordinary FLP. Their checked
// slices are skipped without copying state; interpreted events keep a tighter
// budget (including the playlist payload that is retained during the walk).
pub const MAX_EVENT_BYTES: usize = MAX_FILE_BYTES as usize;
const MAX_INTERPRETED_EVENT_BYTES: usize = 2 * 1024 * 1024;
pub const MAX_PATTERNS: usize = 1024;
pub const MAX_PLAYLIST_CLIPS: usize = 1024;
pub const MAX_NOTE_RECORDS_PER_PATTERN: usize = 65_536;
pub const MAX_NOTE_RECORDS_TOTAL: usize = 262_144;
pub const MAX_DETAILED_NOTES_PER_PATTERN: usize = 512;
pub const MAX_DETAILED_NOTES_TOTAL: usize = 1024;
pub const MAX_NOTE_SEQUENCE_BYTES: usize = 128 * 1024;
pub const MAX_MIXER_INSERTS: usize = 512;
pub const MAX_MIXER_INSERT_CANDIDATES: usize = 512;
pub(crate) const MAX_DIAGNOSTICS: usize = 1024;

fn valid_saved_version(version: &str) -> bool {
    version.len() <= 32
        && version.split('.').count() == 4
        && version
            .split('.')
            .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Record a fail-soft warning once per code. Warnings keep the outcome
/// `partial`; they never carry file content beyond the fixed code.
fn warn(diagnostics: &mut Vec<Value>, code: &'static str) {
    if diagnostics.len() < MAX_DIAGNOSTICS && !diagnostics.iter().any(|entry| entry["code"] == code)
    {
        diagnostics.push(json!({"code": code}));
    }
}

fn field(status: &str, value: Value, reason: Option<&str>) -> Value {
    match reason {
        Some(reason) => json!({"status":status,"reason":reason}),
        None => json!({"status":status,"value":value}),
    }
}

pub fn failed(code: &str) -> Value {
    json!({
        "outcome":"failed", "code":code,
        "savedVersion":field("failed",Value::Null,Some(code)),
        "baseTempoBpm":field("failed",Value::Null,Some(code)),
        "channelCount":field("failed",Value::Null,Some(code)),
        "patternCount":field("failed",Value::Null,Some(code)),
        "patternNames":field("failed",Value::Null,Some(code)),
        "patternNoteCounts":field("failed",Value::Null,Some(code)),
        "patternNoteSequences":field("failed",Value::Null,Some(code)),
        "automationCounts":field("failed",Value::Null,Some(code)),
        "automationDetails":field("failed",Value::Null,Some(code)),
        "mixerInsertCount":field("failed",Value::Null,Some(code)),
        "mixerInsertNames":field("failed",Value::Null,Some(code)),
        "playlistPatternClips":field("failed",Value::Null,Some(code)),
        "playlistPatternEndTick":field("failed",Value::Null,Some(code)),
        "playlistPatternNominalSeconds":field("failed",Value::Null,Some(code)),
        "playlistPatternSpanBars":field("failed",Value::Null,Some(code)),
        "channelNames":field("failed",Value::Null,Some(code)),
        "channelGeneratorNames":field("failed",Value::Null,Some(code)),
        "sampleReferences":field("failed",Value::Null,Some(code)),
        "projectCreatedLocal":field("failed",Value::Null,Some(code)),
        "flStudioTimeSpentMs":field("failed",Value::Null,Some(code)),
        "pluginReferences":field("failed",Value::Null,Some(code)),
        "diagnostics":[]
    })
}

fn profile_allows_field(profile: Option<promotion::PromotedProfile>, field: &str) -> bool {
    profile.is_none_or(|profile| profile.fields().contains(&field))
}

fn le_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().expect("checked four-byte slice"))
}

/// Read a variable-length event size (seven bits per byte, low bits
/// first) starting at `cursor`, advancing it past the size bytes.
fn varlen_length(bytes: &[u8], cursor: &mut usize) -> Result<usize, &'static str> {
    let mut value = 0usize;
    let mut shift = 0usize;
    loop {
        if *cursor >= bytes.len() || shift > 28 {
            return Err("MALFORMED_EVENT_LENGTH");
        }
        let byte = bytes[*cursor];
        *cursor += 1;
        value |= ((byte & 127) as usize) << shift;
        if byte < 128 {
            break;
        }
        shift += 7;
    }
    Ok(value)
}

fn known_sampler_default_build(version: Option<&str>) -> bool {
    matches!(version, Some("25.1.3.4922" | "26.1.0.5530"))
}

/// Build the `channelNames` field from stored names and validated channel types.
///
/// An unstored Sampler label stays `Sampler`: cloned empty Samplers can share
/// that label, so channel position cannot justify an invented numeric suffix.
/// Keep the first verified default high confidence and later defaults medium;
/// the multi-channel observation does not qualify every build or authoring path.
/// The new method distinguishes corrected results from immutable old snapshots
/// that used `sampler-default-for-known-build` and numbered later defaults.
fn channel_names_json(
    names: Vec<Option<String>>,
    channel_types: Vec<ChannelType>,
    infer_sampler_default: bool,
) -> Value {
    if names.iter().all(Option::is_some) {
        return field(
            "extracted",
            json!(names.into_iter().flatten().collect::<Vec<_>>()),
            None,
        );
    }
    let mut inferred_samplers = 0usize;
    let items = names
        .into_iter()
        .zip(channel_types)
        .map(|(name, channel_type)| match name {
            Some(value) => field("extracted", json!(value), None),
            None if infer_sampler_default && channel_type == ChannelType::Sampler => {
                inferred_samplers += 1;
                json!({
                    "status":"inferred", "value":"Sampler",
                    "method":"sampler-label-for-known-build",
                    "confidence":if inferred_samplers == 1 { "high" } else { "medium" }
                })
            }
            None => field("unavailable", Value::Null, Some("CHANNEL_NAME_NOT_STORED")),
        })
        .collect::<Vec<_>>();
    if items
        .iter()
        .any(|item| item["status"].as_str() == Some("unavailable"))
    {
        return json!({
            "status":"unavailable", "reason":"CHANNEL_NAME_NOT_STORED",
            "items":items
        });
    }
    // Never stamp the whole array with a single method. When a project mixes a
    // stored name with an inferred default, reporting
    // `sampler-label-for-known-build` for the array implies every element
    // came from that rule, which mislabels the extracted ones in the opposite
    // direction to the rule in FLP_PARSER.md.
    let mixed = items
        .iter()
        .any(|item| item["status"].as_str() == Some("extracted"))
        && items
            .iter()
            .any(|item| item["status"].as_str() == Some("inferred"));
    let method = if mixed {
        "mixed-extracted-and-sampler-label"
    } else {
        "sampler-label-for-known-build"
    };
    // A list cannot be more certain than a name inside it. A later inferred
    // Sampler has medium confidence even when every name uses the same method.
    let confidence = if mixed
        || items
            .iter()
            .any(|item| item["confidence"].as_str() == Some("medium"))
    {
        "medium"
    } else {
        "high"
    };
    json!({
        "status":"inferred",
        "value":items.iter().map(|item| item["value"].clone()).collect::<Vec<_>>(),
        "method":method, "confidence":confidence,
        "items":items
    })
}

#[derive(Default)]
enum GeneratorEvent {
    #[default]
    Missing,
    Name(String),
    Wrapped(Option<String>),
    Invalid,
    Multiple,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ChannelType {
    #[default]
    Missing,
    Sampler,
    NativeGenerator,
    AudioClip,
    AutomationClip,
    Invalid,
    Multiple,
}

impl ChannelType {
    fn from_event(value: u8) -> Self {
        match value {
            0 => Self::Sampler,
            2 => Self::NativeGenerator,
            4 => Self::AudioClip,
            5 => Self::AutomationClip,
            _ => Self::Invalid,
        }
    }
}

struct Channel {
    id: u16,
    channel_type: ChannelType,
    name: Option<String>,
    generator_event: GeneratorEvent,
    sample: Option<String>,
    automation_curve: automation_counts::Curve,
}

impl Channel {
    fn is_verified_non_pattern_clip(&self) -> bool {
        match self.channel_type {
            ChannelType::AudioClip => self.sample.is_some(),
            ChannelType::AutomationClip => {
                matches!(self.automation_curve, automation_counts::Curve::Verified(_))
            }
            _ => false,
        }
    }
}

#[derive(Clone, Copy)]
struct ChannelContext {
    id: u16,
    index: usize,
}

impl ChannelContext {
    fn resolve(self, channels: &[Channel]) -> Option<usize> {
        channels
            .get(self.index)
            .filter(|channel| channel.id == self.id)
            .map(|_| self.index)
    }
}

/// Event 201 names the generator class separately from editable event-203
/// channel text. A wrapped instrument requires its own saved metadata name.
fn channel_generator_names_json(
    pattern_layout: bool,
    channel_types: Vec<ChannelType>,
    events: Vec<GeneratorEvent>,
) -> Value {
    if !pattern_layout {
        return field(
            "unsupported",
            Value::Null,
            Some("GENERATOR_NAMES_UNVERIFIED_BUILD"),
        );
    }
    if channel_types.is_empty() {
        return field(
            "unsupported",
            Value::Null,
            Some("ZERO_CHANNEL_PROJECT_UNVERIFIED"),
        );
    }
    let items = channel_types
        .into_iter()
        .zip(events)
        .enumerate()
        .map(|(channel_index, (channel_type, event))| {
            let name = match (channel_type, event) {
                (ChannelType::Sampler, GeneratorEvent::Name(value)) if value.is_empty() => json!({
                    "status":"inferred", "value":"Sampler",
                    "method":"sampler-generator-default-for-known-build",
                    "confidence":"high"
                }),
                (ChannelType::NativeGenerator, GeneratorEvent::Name(value))
                    if !value.is_empty() && value != "Fruity Wrapper" =>
                {
                    field("extracted", json!(value), None)
                }
                (ChannelType::NativeGenerator, GeneratorEvent::Wrapped(Some(name))) => {
                    field("extracted", json!(name), None)
                }
                (_, GeneratorEvent::Invalid) => field(
                    "unsupported",
                    Value::Null,
                    Some("GENERATOR_NAME_ENCODING_UNVERIFIED"),
                ),
                (_, GeneratorEvent::Multiple) => field(
                    "unsupported",
                    Value::Null,
                    Some("MULTIPLE_GENERATOR_EVENTS_UNVERIFIED"),
                ),
                _ => field(
                    "unsupported",
                    Value::Null,
                    Some("GENERATOR_CLASS_UNVERIFIED"),
                ),
            };
            json!({"channelIndex":channel_index,"name":name})
        })
        .collect::<Vec<_>>();
    if items
        .iter()
        .any(|item| item["name"]["status"].as_str() == Some("unsupported"))
    {
        return json!({
            "status":"unsupported", "reason":"GENERATOR_CLASS_UNVERIFIED",
            "items":items
        });
    }
    let names = items
        .iter()
        .map(|item| item["name"]["value"].clone())
        .collect::<Vec<_>>();
    let inferred = items
        .iter()
        .any(|item| item["name"]["status"].as_str() == Some("inferred"));
    if !inferred {
        return field("extracted", json!(names), None);
    }
    let mixed = items
        .iter()
        .any(|item| item["name"]["status"].as_str() == Some("extracted"));
    json!({
        "status":"inferred", "value":names, "items":items,
        "method":if mixed {"mixed-extracted-and-sampler-generator-default"} else {"sampler-generator-default-for-known-build"},
        "confidence":if mixed {"medium"} else {"high"}
    })
}

/// Exact builds verified by the original per-build fixtures. Promoted era
/// profiles are a separate versioned capability (see `promotion`); they do not
/// join this list and keep `buildVerified` false.
fn supported_saved_version(version: &str) -> bool {
    matches!(version, "24.1.0.4225" | "25.1.3.4922" | "26.1.0.5530")
}

fn unsupported_version(version: &str) -> Value {
    let (mixer_count, mixer_names) =
        mixer_inserts::MixerInserts::default().summary(version == mixer_inserts::BUILD);
    json!({
        "outcome":"unsupported", "code":"UNSUPPORTED_SAVED_VERSION",
        "mixerInsertCount":mixer_count,
        "mixerInsertNames":mixer_names,
        "savedVersion":field("extracted",json!(version),None),
        "baseTempoBpm":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "channelCount":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "patternCount":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "patternNames":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "patternNoteCounts":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "patternNoteSequences":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "automationCounts":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "automationDetails":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "playlistPatternClips":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "playlistPatternEndTick":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "playlistPatternNominalSeconds":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "playlistPatternSpanBars":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "channelNames":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "channelGeneratorNames":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "sampleReferences":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "projectCreatedLocal":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "flStudioTimeSpentMs":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "pluginReferences":field("unsupported",Value::Null,Some("UNSUPPORTED_SAVED_VERSION")),
        "diagnostics":[]
    })
}

fn utf16_text(data: &[u8]) -> Result<String, &'static str> {
    if data.len() < 2 || !data.len().is_multiple_of(2) || data.len() > 8192 {
        return Err("INVALID_TEXT_LENGTH");
    }
    let units: Vec<u16> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    if units.last() != Some(&0) || units[..units.len() - 1].contains(&0) {
        return Err("INVALID_TEXT_TERMINATOR");
    }
    String::from_utf16(&units[..units.len() - 1]).map_err(|_| "INVALID_TEXT_ENCODING")
}

/// Text events are UTF-16LE only from the FL 11.5 era on (see `era`).
/// Earlier/unknown eras do not guess a single-byte encoding.
fn decoded_text(data: &[u8], utf16: bool) -> Result<String, &'static str> {
    if !utf16 {
        return Err("TEXT_ENCODING_UNVERIFIED");
    }
    utf16_text(data)
}

// Reject C0/C1 controls, Unicode Cf format characters, and line/paragraph
// separators so a saved generator class label cannot spoof UI text. The
// ranges mirror the wrapper-metadata check in `plugin_references`.
fn unsafe_display_character(character: char) -> bool {
    character.is_control()
        || matches!(
            character,
            '\u{00ad}'
                | '\u{0600}'..='\u{0605}'
                | '\u{061c}'
                | '\u{06dd}'
                | '\u{070f}'
                | '\u{0890}'..='\u{0891}'
                | '\u{08e2}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206f}'
                | '\u{feff}'
                | '\u{fff9}'..='\u{fffb}'
                | '\u{110bd}'
                | '\u{110cd}'
                | '\u{13430}'..='\u{1343f}'
                | '\u{1bca0}'..='\u{1bca3}'
                | '\u{1d173}'..='\u{1d17a}'
                | '\u{e0001}'
                | '\u{e0020}'..='\u{e007f}'
        )
}

fn playlist_pattern_clips(
    pattern_layout: bool,
    payload: Option<&[u8]>,
    multiple_payloads: bool,
    pattern_ids: &BTreeSet<u16>,
    channels: &[Channel],
) -> Result<(Value, Option<u32>), &'static str> {
    if !pattern_layout {
        return Ok((
            field(
                "unsupported",
                Value::Null,
                Some("PLAYLIST_CLIPS_UNVERIFIED_BUILD"),
            ),
            None,
        ));
    }
    if multiple_payloads {
        return Ok((
            field(
                "unsupported",
                Value::Null,
                Some("MULTIPLE_ARRANGEMENTS_UNVERIFIED"),
            ),
            None,
        ));
    }
    let Some(payload) = payload else {
        return Ok((
            field("unavailable", Value::Null, Some("PLAYLIST_DATA_NOT_STORED")),
            None,
        ));
    };
    // The approved F13 GUI save has four 88-byte event-233 records. The
    // 2026 minimal saves have an empty event-233 payload. Other layouts and
    // ambiguous clip kinds stay unsupported.
    if !payload.len().is_multiple_of(88) {
        return Ok((
            field(
                "unsupported",
                Value::Null,
                Some("PLAYLIST_CLIP_LAYOUT_UNVERIFIED"),
            ),
            None,
        ));
    }
    // A low item ID must resolve to a unique, verified non-pattern channel.
    let mut non_pattern_channels = BTreeMap::new();
    for channel in channels {
        non_pattern_channels
            .entry(channel.id)
            .and_modify(|eligible| *eligible = false)
            .or_insert(channel.is_verified_non_pattern_clip());
    }
    let mut clips = Vec::with_capacity((payload.len() / 88).min(MAX_PLAYLIST_CLIPS));
    let mut end_tick: Option<u32> = None;
    for record in payload.as_chunks::<88>().0 {
        let item = le_u32(&record[4..8]);
        let family = item as u16;
        let encoded_id = (item >> 16) as u16;
        if family == 0x5000
            && encoded_id < 0x5000
            && non_pattern_channels.get(&encoded_id) == Some(&true)
        {
            continue;
        }
        if family != 0x5000 || encoded_id <= 0x5000 {
            return Ok((
                field(
                    "unsupported",
                    Value::Null,
                    Some("PLAYLIST_CLIP_KIND_UNVERIFIED"),
                ),
                None,
            ));
        }
        let pattern_id = encoded_id - 0x5000;
        if !pattern_ids.contains(&pattern_id) {
            return Ok((
                field(
                    "unsupported",
                    Value::Null,
                    Some("PLAYLIST_PATTERN_REFERENCE_UNVERIFIED"),
                ),
                None,
            ));
        }
        let start_tick = le_u32(&record[0..4]);
        let length_tick = le_u32(&record[8..12]);
        if length_tick == 0 {
            return Ok((
                field(
                    "unsupported",
                    Value::Null,
                    Some("ZERO_LENGTH_PLAYLIST_CLIP_UNVERIFIED"),
                ),
                None,
            ));
        }
        let clip_end = start_tick
            .checked_add(length_tick)
            .ok_or("PLAYLIST_POSITION_OVERFLOW")?;
        end_tick = Some(end_tick.map_or(clip_end, |previous| previous.max(clip_end)));
        if clips.len() == MAX_PLAYLIST_CLIPS {
            return Ok((
                field("unsupported", Value::Null, Some("PLAYLIST_CLIP_LIMIT")),
                None,
            ));
        }
        clips.push(json!({
            "patternId":pattern_id,
            "startTick":start_tick,
            "lengthTick":length_tick,
            "trackToken":le_u32(&record[12..16]),
        }));
    }
    Ok((field("extracted", json!(clips), None), end_tick))
}

/// Production entry point: the generic fail-soft walker. Unknown builds
/// and unknown eras warn and partially parse instead of refusing the file;
/// unverified field layouts stay `unsupported`/`unavailable` per field.
/// Framing errors (truncated stream, out-of-bounds lengths, channel-count
/// disagreement) still fail typed, and the native validation boundary
/// still refuses to persist unverified builds (see `validation`).
pub fn parse_bytes(bytes: &[u8]) -> Value {
    parse_inner(
        bytes,
        true,
        |_| true,
        era::event172_framing,
        |_, _, _, _| {},
    )
}

// Only the explicit research feature supplies a different policy. Normal file
// and protocol entry points always call parse_bytes above. Monomorphization
// removes the no-op observer from the production decoder. The strict policy
// keeps the exact-build admission the research probe compares hypotheses
// against; it is never used for production files.
#[cfg_attr(not(feature = "compatibility-research"), allow(dead_code))]
fn parse_bytes_with_policy(
    bytes: &[u8],
    accept_saved_version: impl Fn(&str) -> bool,
    event_172_framing: impl Fn(&str) -> era::Event172Framing,
    observe_event: impl FnMut(u8, usize, usize, usize),
) -> Value {
    parse_inner(
        bytes,
        false,
        accept_saved_version,
        event_172_framing,
        observe_event,
    )
}

fn parse_inner(
    bytes: &[u8],
    generic: bool,
    accept_saved_version: impl Fn(&str) -> bool,
    event_172_framing: impl Fn(&str) -> era::Event172Framing,
    mut observe_event: impl FnMut(u8, usize, usize, usize),
) -> Value {
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return failed("FILE_SIZE_LIMIT");
    }
    if bytes.len() < 22 || &bytes[0..4] != b"FLhd" || le_u32(&bytes[4..8]) != 6 {
        return failed("INVALID_HEADER");
    }
    // The FLhd format word is fixed at zero for the supported FLP save
    // envelope. Any other value leaves event framing/layout unverified, so
    // fail closed instead of extracting fields under a guessed layout.
    if u16::from_le_bytes([bytes[8], bytes[9]]) != 0 {
        return failed("INVALID_HEADER");
    }
    let header_channels = u16::from_le_bytes([bytes[10], bytes[11]]);
    let header_ppq = u16::from_le_bytes([bytes[12], bytes[13]]);
    if header_channels > MAX_CHANNELS {
        return failed("CHANNEL_COUNT_LIMIT");
    }
    if &bytes[14..18] != b"FLdt" {
        return failed("MISSING_DATA_CHUNK");
    }
    let declared_len = le_u32(&bytes[18..22]) as usize;
    if declared_len.checked_add(22) != Some(bytes.len()) {
        return failed("TRUNCATED_DATA_CHUNK");
    }
    if declared_len == 0 {
        return failed("MISSING_SAVED_VERSION");
    }

    let mut cursor = 22usize;
    let mut version: Option<String> = None;
    // Era/framing state is detected from event 199, the first event. The
    // strict research policy keeps its exact-build admission; the generic
    // production policy walks on and only *warns* for unverified builds.
    let mut era = era::Era::Unknown;
    let mut build_verified = false;
    let mut promoted_profile: Option<promotion::PromotedProfile> = None;
    let mut soft = false;
    let mut pattern_layout = false;
    let mut text_utf16 = false;
    // Fail-soft poison markers (generic unverified builds only): the first
    // contradictory/invalid occurrence for a field discards that field's
    // trust, never the whole file. Verified builds keep typed failures.
    let mut tempo_poison: Option<&'static str> = None;
    let mut name_poison: BTreeMap<usize, &'static str> = BTreeMap::new();
    let mut sample_poison: BTreeMap<usize, &'static str> = BTreeMap::new();
    let mut pattern_poison: Option<&'static str> = None;
    let mut plugin_poison: Option<&'static str> = None;
    let mut tempo: Option<f64> = None;
    let mut timing_numerator: Option<u8> = None;
    let mut timing_denominator: Option<u8> = None;
    let mut multiple_timing_events = false;
    let mut diagnostics: Vec<Value> = Vec::new();
    let mut channels: Vec<Channel> = Vec::new();
    let mut current_channel: Option<ChannelContext> = None;
    let mut pattern_ids = BTreeSet::new();
    let mut pattern_names = BTreeMap::new();
    let mut current_pattern = None;
    let mut pattern_notes = pattern_notes::PatternNotes::default();
    let format = u16::from_le_bytes([bytes[8], bytes[9]]);
    let mut automation_rack_unverified = false;
    let mut mixer_inserts = mixer_inserts::MixerInserts::default();
    let mut playlist_payload: Option<Vec<u8>> = None;
    let mut multiple_playlist_payloads = false;
    let mut event_count = 0usize;
    let mut project_info = project_info::ProjectInfo::default();
    let mut plugins = plugin_references::PluginReferences::default();
    let mut plugin_channel_scope = false;
    while cursor < bytes.len() {
        if event_count == MAX_EVENTS {
            return failed("EVENT_COUNT_LIMIT");
        }
        event_count += 1;
        let event_offset = cursor;
        let id = bytes[cursor];
        cursor += 1;
        if event_count == 1 && id != 199 {
            return failed("MISSING_SAVED_VERSION");
        }
        let width = match id {
            0..=63 => 1,
            64..=127 => 2,
            172 => match version
                .as_deref()
                .map_or(era::Event172Framing::Fixed(4), &event_172_framing)
            {
                era::Event172Framing::Fixed(width) => width,
                // Escape: a four-byte extended ID follows, and its top
                // nibble selects the payload size class (0x0 byte, 0x4
                // word, 0x8 dword, 0xC variable-length). Other nibbles
                // take the byte class, matching the reference oracle.
                era::Event172Framing::Escape => {
                    let Some(id_end) = cursor.checked_add(4) else {
                        return failed("EVENT_LENGTH_OUT_OF_BOUNDS");
                    };
                    if id_end > bytes.len() {
                        return failed("EVENT_LENGTH_OUT_OF_BOUNDS");
                    }
                    let extended_id = le_u32(&bytes[cursor..id_end]);
                    cursor = id_end;
                    match extended_id >> 28 {
                        0xC => match varlen_length(bytes, &mut cursor) {
                            Ok(value) => value,
                            Err(code) => return failed(code),
                        },
                        0x8 => 4,
                        0x4 => 2,
                        _ => 1,
                    }
                }
            },
            128..=191 => 4,
            _ => match varlen_length(bytes, &mut cursor) {
                Ok(value) => value,
                Err(code) => return failed(code),
            },
        };
        let event_limit = if id == 213 {
            MAX_EVENT_BYTES
        } else {
            MAX_INTERPRETED_EVENT_BYTES
        };
        if width > event_limit {
            return failed("EVENT_LENGTH_OUT_OF_BOUNDS");
        }
        let Some(end) = cursor.checked_add(width) else {
            return failed("EVENT_LENGTH_OUT_OF_BOUNDS");
        };
        if end > bytes.len() {
            return failed("EVENT_LENGTH_OUT_OF_BOUNDS");
        }
        let data = &bytes[cursor..end];
        observe_event(id, event_offset, cursor, width);
        cursor = end;
        pattern_notes.observe(id, data);
        if pattern_layout {
            mixer_inserts.observe(id, data);
        }
        if profile_allows_field(promoted_profile, "pluginReferences")
            && matches!(id, 64 | 65 | 100 | 233 | 236)
            && let Err(code) = plugins.boundary()
        {
            if soft {
                warn(&mut diagnostics, code);
                plugin_poison = Some(plugin_poison.unwrap_or(code));
            } else {
                return failed(code);
            }
        }
        if id == 64 {
            plugin_channel_scope = true;
            current_pattern = None;
        } else if matches!(id, 65 | 98 | 99 | 100 | 233 | 236) {
            plugin_channel_scope = false;
            current_channel = None;
            current_pattern = None;
        }
        if id == 201 && profile_allows_field(promoted_profile, "pluginReferences") {
            if soft && !text_utf16 {
                warn(&mut diagnostics, "TEXT_ENCODING_UNVERIFIED");
                plugin_poison = Some("TEXT_ENCODING_UNVERIFIED");
            } else {
                let sampler_channel = current_channel
                    .filter(|_| {
                        plugin_channel_scope
                            && !soft
                            && known_sampler_default_build(version.as_deref())
                    })
                    .and_then(|context| context.resolve(&channels))
                    .filter(|index| channels[*index].channel_type == ChannelType::Sampler);
                if let Err(code) = plugins.name(data, sampler_channel) {
                    if soft {
                        warn(&mut diagnostics, code);
                        plugin_poison = Some(plugin_poison.unwrap_or(code));
                    } else {
                        return failed(code);
                    }
                }
            }
        } else if id == 213 && profile_allows_field(promoted_profile, "pluginReferences") {
            let name = plugins.data(data);
            if plugin_channel_scope
                && let Some(index) = current_channel.and_then(|context| context.resolve(&channels))
            {
                let event = &mut channels[index].generator_event;
                if matches!(event, GeneratorEvent::Name(class) if class == "Fruity Wrapper")
                    || matches!(event, GeneratorEvent::Wrapped(_))
                {
                    // Repeated or malformed wrapper data clears the provisional name.
                    *event = GeneratorEvent::Wrapped(name.map(str::to_owned));
                }
            }
        } else if id == 237
            && (profile_allows_field(promoted_profile, "projectCreatedLocal")
                || profile_allows_field(promoted_profile, "flStudioTimeSpentMs"))
        {
            project_info.observe(data);
        }
        match id {
            17 if pattern_layout => {
                multiple_timing_events |= timing_numerator.replace(data[0]).is_some();
            }
            18 if pattern_layout => {
                multiple_timing_events |= timing_denominator.replace(data[0]).is_some();
            }
            64 => {
                automation_rack_unverified |= playlist_payload.is_some();
                if channels.len() >= MAX_CHANNELS as usize {
                    return failed("CHANNEL_COUNT_LIMIT");
                }
                let id = u16::from_le_bytes([data[0], data[1]]);
                let index = channels.len();
                channels.push(Channel {
                    id,
                    channel_type: ChannelType::Missing,
                    name: None,
                    generator_event: GeneratorEvent::Missing,
                    sample: None,
                    automation_curve: automation_counts::Curve::Missing,
                });
                current_channel = Some(ChannelContext { id, index });
            }
            21 if current_channel.is_some() => {
                if let Some(index) = current_channel.and_then(|context| context.resolve(&channels))
                {
                    let channel = &mut channels[index];
                    channel.channel_type = match channel.channel_type {
                        ChannelType::Missing => ChannelType::from_event(data[0]),
                        _ => ChannelType::Multiple,
                    };
                }
            }
            // The GUI-verified 2026 save repeats each pattern ID for note and
            // property sections. Count unique IDs, never marker occurrences.
            65 if pattern_layout => {
                let id = u16::from_le_bytes([data[0], data[1]]);
                if id == 0 {
                    if soft {
                        warn(&mut diagnostics, "INVALID_PATTERN_ID");
                        pattern_poison = Some(pattern_poison.unwrap_or("INVALID_PATTERN_ID"));
                    } else {
                        return failed("INVALID_PATTERN_ID");
                    }
                } else if !pattern_ids.contains(&id) && pattern_ids.len() == MAX_PATTERNS {
                    if soft {
                        warn(&mut diagnostics, "PATTERN_COUNT_LIMIT");
                        pattern_poison = Some(pattern_poison.unwrap_or("PATTERN_COUNT_LIMIT"));
                    } else {
                        return failed("PATTERN_COUNT_LIMIT");
                    }
                } else {
                    pattern_ids.insert(id);
                    current_pattern = Some(id);
                }
            }
            // Approved F13 stores UTF-16 names after repeated event-65 IDs.
            // A channel/arrangement boundary ends that pattern context.
            193 if pattern_layout => {
                if let Some(pattern_id) = current_pattern {
                    match decoded_text(data, text_utf16) {
                        Ok(name) => {
                            if pattern_names
                                .get(&pattern_id)
                                .is_some_and(|old| old != &name)
                            {
                                if soft {
                                    warn(&mut diagnostics, "CONFLICTING_PATTERN_NAMES");
                                    pattern_poison =
                                        Some(pattern_poison.unwrap_or("CONFLICTING_PATTERN_NAMES"));
                                } else {
                                    return failed("CONFLICTING_PATTERN_NAMES");
                                }
                            } else {
                                pattern_names.insert(pattern_id, name);
                            }
                        }
                        Err(_) if soft => {
                            warn(&mut diagnostics, "INVALID_PATTERN_NAME");
                            pattern_poison = Some(pattern_poison.unwrap_or("INVALID_PATTERN_NAME"));
                        }
                        Err(_) => return failed("INVALID_PATTERN_NAME"),
                    }
                } else if soft {
                    warn(&mut diagnostics, "PATTERN_NAME_WITHOUT_ID");
                    pattern_poison = Some(pattern_poison.unwrap_or("PATTERN_NAME_WITHOUT_ID"));
                } else {
                    return failed("PATTERN_NAME_WITHOUT_ID");
                }
            }
            233 if pattern_layout => {
                if playlist_payload.is_some() {
                    multiple_playlist_payloads = true;
                } else {
                    playlist_payload = Some(data.to_vec());
                }
            }
            199 => {
                if version.is_some() || data.len() < 2 || data.last() != Some(&0) {
                    return failed("INVALID_SAVED_VERSION");
                }
                let Ok(s) = std::str::from_utf8(&data[..data.len() - 1]) else {
                    return failed("INVALID_SAVED_VERSION");
                };
                if !valid_saved_version(s) {
                    return failed("INVALID_SAVED_VERSION");
                }
                era = era::Era::from_version(s);
                text_utf16 = era.text_is_utf16();
                if generic {
                    build_verified = supported_saved_version(s);
                    let promoted = if build_verified {
                        None
                    } else {
                        promotion::profile_for_build(s)
                    };
                    soft = !build_verified;
                    pattern_layout = era == era::Era::Fl2026;
                    if soft && promoted.is_none() && diagnostics.len() < MAX_DIAGNOSTICS {
                        diagnostics.push(json!({
                            "code": if era.is_known() {
                                "UNVERIFIED_SAVED_BUILD"
                            } else {
                                "UNKNOWN_SAVED_ERA"
                            },
                            "savedVersion": s,
                            "era": era.name(),
                        }));
                    }
                    promoted_profile = promoted;
                } else {
                    if !accept_saved_version(s) {
                        return unsupported_version(s);
                    }
                    build_verified = supported_saved_version(s);
                    promoted_profile = None;
                    pattern_layout = s == "26.1.0.5530";
                }
                version = Some(s.to_owned());
            }
            156 => {
                let bpm = le_u32(data) as f64 / 1000.0;
                if tempo.is_some() {
                    if soft {
                        warn(&mut diagnostics, "MULTIPLE_BASE_TEMPOS");
                        tempo_poison = Some(tempo_poison.unwrap_or("MULTIPLE_BASE_TEMPOS"));
                        tempo = None;
                    } else {
                        return failed("MULTIPLE_BASE_TEMPOS");
                    }
                } else if !(1.0..=999.0).contains(&bpm) {
                    if soft {
                        warn(&mut diagnostics, "INVALID_BASE_TEMPO");
                        tempo_poison = Some(tempo_poison.unwrap_or("INVALID_BASE_TEMPO"));
                    } else {
                        return failed("INVALID_BASE_TEMPO");
                    }
                } else if tempo_poison.is_none() {
                    tempo = Some(bpm);
                }
            }
            203 if current_channel.is_some() => {
                let Some(index) = current_channel.and_then(|context| context.resolve(&channels))
                else {
                    continue;
                };
                if channels[index].name.is_some() {
                    if soft {
                        warn(&mut diagnostics, "MULTIPLE_CHANNEL_NAMES");
                        name_poison.entry(index).or_insert("MULTIPLE_CHANNEL_NAMES");
                    } else {
                        return failed("MULTIPLE_CHANNEL_NAMES");
                    }
                } else if let Ok(name) = decoded_text(data, text_utf16) {
                    channels[index].name = Some(name);
                } else if soft {
                    let code = if text_utf16 {
                        "INVALID_CHANNEL_NAME"
                    } else {
                        "TEXT_ENCODING_UNVERIFIED"
                    };
                    warn(&mut diagnostics, code);
                    name_poison.entry(index).or_insert(code);
                } else {
                    return failed("INVALID_CHANNEL_NAME");
                }
            }
            201 if plugin_channel_scope && pattern_layout => {
                let Some(index) = current_channel.and_then(|context| context.resolve(&channels))
                else {
                    continue;
                };
                channels[index].generator_event = match &channels[index].generator_event {
                    // An unsafe class label invalidates only this channel's
                    // generator item; every other channel keeps its result.
                    GeneratorEvent::Missing => match decoded_text(data, text_utf16) {
                        Ok(name) if !name.chars().any(unsafe_display_character) => {
                            GeneratorEvent::Name(name)
                        }
                        _ => GeneratorEvent::Invalid,
                    },
                    _ => GeneratorEvent::Multiple,
                };
            }
            234 if pattern_layout => {
                if let Some(index) = current_channel
                    .filter(|_| plugin_channel_scope)
                    .and_then(|context| context.resolve(&channels))
                {
                    let channel = &mut channels[index];
                    channel.automation_curve.observe(channel.channel_type, data);
                } else {
                    automation_rack_unverified = true;
                }
            }
            196 if current_channel.is_some() => {
                let Some(index) = current_channel.and_then(|context| context.resolve(&channels))
                else {
                    continue;
                };
                if channels[index].sample.is_some() {
                    if soft {
                        warn(&mut diagnostics, "MULTIPLE_SAMPLE_REFERENCES");
                        sample_poison
                            .entry(index)
                            .or_insert("MULTIPLE_SAMPLE_REFERENCES");
                    } else {
                        return failed("MULTIPLE_SAMPLE_REFERENCES");
                    }
                } else if let Ok(reference) = decoded_text(data, text_utf16) {
                    if !reference.is_empty() {
                        channels[index].sample = Some(reference);
                    }
                } else if soft {
                    let code = if text_utf16 {
                        "INVALID_SAMPLE_REFERENCE"
                    } else {
                        "TEXT_ENCODING_UNVERIFIED"
                    };
                    warn(&mut diagnostics, code);
                    sample_poison.entry(index).or_insert(code);
                } else {
                    return failed("INVALID_SAMPLE_REFERENCE");
                }
            }
            // One diagnostic per code, like `warn`: a record repeated to
            // the event cap must not crowd real fields out of the bounded
            // transport response.
            255 if diagnostics.len() < MAX_DIAGNOSTICS
                && !diagnostics
                    .iter()
                    .any(|entry| entry["code"] == "UNSUPPORTED_EVENT") =>
            {
                diagnostics.push(json!({"code":"UNSUPPORTED_EVENT","eventId":255}));
            }
            // Generic walker: every other event id is skipped by its checked
            // length. Unknown/future events never abort the walk; observers
            // above may still learn from layout events they recognize.
            _ => {}
        }
    }
    if channels.len() != header_channels as usize {
        return failed("CHANNEL_COUNT_MISMATCH");
    }
    let channel_count = channels.len();
    let automation_counts = automation_counts::summary(
        pattern_layout,
        &channels,
        format == 0
            && header_ppq == 96
            && playlist_payload.is_some()
            && !automation_rack_unverified,
        playlist_payload.as_ref().is_some_and(Vec::is_empty) && !multiple_playlist_payloads,
    );
    // Computed before channel names are taken below: the stored clip label
    // is the target text, and later fields consume `channel.name`.
    // This field has an exact-build qualification; the broader FL2026 era
    // gate used by other summaries is not sufficient here.
    let automation_details_build_qualified =
        build_verified && version.as_deref() == Some(automation_details::BUILD);
    let automation_details = automation_details::summary(
        automation_details_build_qualified,
        &channels,
        format == 0
            && header_ppq == 96
            && playlist_payload.is_some()
            && !automation_rack_unverified,
        playlist_payload.as_ref().is_some_and(Vec::is_empty) && !multiple_playlist_payloads,
    );
    let (parsed_project_created_local, parsed_fl_studio_time_spent_ms) = project_info.into_fields();
    let project_created_local = if profile_allows_field(promoted_profile, "projectCreatedLocal") {
        parsed_project_created_local
    } else {
        field("unsupported", Value::Null, Some("FIELD_NOT_IN_PROFILE"))
    };
    let fl_studio_time_spent_ms = if profile_allows_field(promoted_profile, "flStudioTimeSpentMs") {
        parsed_fl_studio_time_spent_ms
    } else {
        field("unsupported", Value::Null, Some("FIELD_NOT_IN_PROFILE"))
    };
    let plugin_references = if !profile_allows_field(promoted_profile, "pluginReferences") {
        field("unsupported", Value::Null, Some("FIELD_NOT_IN_PROFILE"))
    } else if let Some(code) = plugin_poison {
        field("unsupported", Value::Null, Some(code))
    } else {
        match plugins.into_field(|index| {
            channels
                .get(index)
                .is_some_and(|channel| channel.channel_type == ChannelType::Sampler)
        }) {
            Ok(value) => value,
            Err(code) if soft => field("unsupported", Value::Null, Some(code)),
            Err(code) => return failed(code),
        }
    };
    let channel_types = channels
        .iter()
        .map(|channel| channel.channel_type)
        .collect::<Vec<_>>();
    let names = channels
        .iter_mut()
        .map(|channel| channel.name.take())
        .collect::<Vec<_>>();
    let generator_events = channels
        .iter_mut()
        .map(|channel| std::mem::take(&mut channel.generator_event))
        .collect::<Vec<_>>();
    let pattern_note_sequences =
        pattern_notes.sequences(pattern_layout, header_ppq, &pattern_ids, &channels);
    let (playlist_clips, playlist_end_tick) = match playlist_pattern_clips(
        pattern_layout,
        playlist_payload.as_deref(),
        multiple_playlist_payloads,
        &pattern_ids,
        &channels,
    ) {
        Ok(value) => value,
        // Fail-soft like every other field: a data-level playlist defect
        // (currently only position overflow) refuses just this field on
        // unverified builds instead of discarding the whole file. Framing
        // errors above still fail typed, and verified builds keep the
        // whole-file failure.
        Err(code) if soft => {
            warn(&mut diagnostics, code);
            (field("unsupported", Value::Null, Some(code)), None)
        }
        Err(code) => return failed(code),
    };
    let samples = channels
        .into_iter()
        .map(|channel| channel.sample)
        .collect::<Vec<_>>();
    // Sampler-label inference stays qualified to the two verified builds;
    // unverified builds never invent a default label.
    let infer_sampler_default = !soft && known_sampler_default_build(version.as_deref());
    let pattern_count = if let Some(code) = pattern_poison {
        field("unsupported", Value::Null, Some(code))
    } else if !pattern_layout {
        field(
            "unsupported",
            Value::Null,
            Some("PATTERN_COUNT_UNVERIFIED_BUILD"),
        )
    } else if pattern_ids.is_empty() {
        // FL Studio can display an implicit empty Pattern 1 without saving a
        // pattern marker. Its GUI default is not evidence for a stored count.
        field("unavailable", Value::Null, Some("PATTERN_DATA_NOT_STORED"))
    } else {
        field("extracted", json!(pattern_ids.len()), None)
    };
    let pattern_names = if let Some(code) = pattern_poison {
        field("unsupported", Value::Null, Some(code))
    } else if !pattern_layout {
        field(
            "unsupported",
            Value::Null,
            Some("PATTERN_NAMES_UNVERIFIED_BUILD"),
        )
    } else if pattern_ids.is_empty() {
        field("unavailable", Value::Null, Some("PATTERN_DATA_NOT_STORED"))
    } else {
        let items = pattern_ids
            .iter()
            .map(|id| {
                let name = match pattern_names.get(id) {
                    Some(name) => field("extracted", json!(name), None),
                    None => field("unavailable", Value::Null, Some("PATTERN_NAME_NOT_STORED")),
                };
                json!({"patternId":id,"name":name})
            })
            .collect::<Vec<_>>();
        if pattern_names.len() == pattern_ids.len() {
            field("extracted", json!(items), None)
        } else {
            json!({"status":"unavailable","reason":"PATTERN_NAME_NOT_STORED","items":items})
        }
    };
    let playlist_end = match playlist_end_tick {
        Some(value) => field("extracted", json!(value), None),
        None if playlist_clips["status"] == "extracted" => field(
            "unavailable",
            Value::Null,
            Some("NO_PLAYLIST_PATTERN_CLIPS"),
        ),
        None => field(
            playlist_clips["status"].as_str().expect("field status"),
            Value::Null,
            playlist_clips["reason"].as_str(),
        ),
    };
    let playlist_bars = match playlist_end_tick {
        None => playlist_end.clone(),
        Some(_) if header_ppq != 96 => field("unsupported", Value::Null, Some("PPQ_UNVERIFIED")),
        Some(_)
            if timing_numerator != Some(4)
                || timing_denominator != Some(4)
                || multiple_timing_events =>
        {
            field("unsupported", Value::Null, Some("METER_UNVERIFIED"))
        }
        Some(end_tick) => json!({"status":"inferred","value":f64::from(end_tick)/384.0,
            "method":"pattern-clip-span-at-verified-meter","confidence":"low"}),
    };
    let playlist_nominal_seconds = match playlist_end_tick {
        None => playlist_end.clone(),
        Some(_) if header_ppq != 96 => field("unsupported", Value::Null, Some("PPQ_UNVERIFIED")),
        Some(_)
            if timing_numerator != Some(4)
                || timing_denominator != Some(4)
                || multiple_timing_events =>
        {
            field("unsupported", Value::Null, Some("METER_UNVERIFIED"))
        }
        Some(end_tick) => match tempo {
            Some(bpm) => json!({
                "status":"inferred",
                "value":f64::from(end_tick) / 96.0 * 60.0 / bpm,
                "method":"constant-base-tempo-over-pattern-clips",
                "confidence":"low",
                "assumptions":["tempo remains at base BPM", "only verified pattern clips define span"]
            }),
            None => field("unavailable", Value::Null, Some("BASE_TEMPO_ABSENT")),
        },
    };
    let saved_version = match version.as_ref() {
        Some(value) => field("extracted", json!(value), None),
        None => field("unavailable", Value::Null, Some("SAVED_VERSION_ABSENT")),
    };
    let (mixer_insert_count, mixer_insert_names) = mixer_inserts.summary(pattern_layout);
    let base_tempo = if let Some(code) = tempo_poison {
        field("unavailable", Value::Null, Some(code))
    } else {
        match tempo {
            Some(value) => field("extracted", json!(value), None),
            None => field("unavailable", Value::Null, Some("BASE_TEMPO_ABSENT")),
        }
    };
    let channel_generator_names =
        channel_generator_names_json(pattern_layout, channel_types.clone(), generator_events);
    let channel_names = if name_poison.is_empty() {
        channel_names_json(names, channel_types, infer_sampler_default)
    } else {
        let reason = *name_poison.values().next().expect("non-empty poison");
        json!({
            "status":"unavailable", "reason":reason,
            "items":names.into_iter().enumerate().map(|(index, name)| match name {
                Some(value) => field("extracted",json!(value),None),
                None => field(
                    "unavailable",
                    Value::Null,
                    Some(name_poison.get(&index).copied().unwrap_or("CHANNEL_NAME_NOT_STORED")),
                ),
            }).collect::<Vec<_>>()
        })
    };
    let sample_references = if sample_poison.is_empty() && samples.iter().all(Option::is_some) {
        field(
            "extracted",
            json!(samples.into_iter().flatten().collect::<Vec<_>>()),
            None,
        )
    } else {
        let reason = sample_poison
            .values()
            .next()
            .copied()
            .unwrap_or("SAMPLE_REFERENCE_NOT_STORED");
        json!({
            "status":"unavailable", "reason":reason,
            "items":samples.into_iter().enumerate().map(|(index, sample)| match sample {
                Some(value) => field("extracted",json!(value),None),
                None => field(
                    "unavailable",
                    Value::Null,
                    Some(sample_poison.get(&index).copied().unwrap_or("SAMPLE_REFERENCE_NOT_STORED")),
                ),
            }).collect::<Vec<_>>()
        })
    };
    let promoted_marker = promoted_profile.and_then(|profile| {
        version
            .as_deref()
            .and_then(|saved_version| profile.marker_json(saved_version))
    });
    let mut result = json!({
        "outcome":if diagnostics.is_empty() {"complete"} else {"partial"},
        "savedVersion":saved_version,
        "savedEra":era.name(),
        "buildVerified":build_verified,
        "baseTempoBpm":base_tempo,
        "channelCount":field("extracted",json!(channel_count),None),
        "patternCount":pattern_count,
        "patternNoteCounts":pattern_notes.summary(pattern_layout, &pattern_ids),
        "patternNoteSequences":pattern_note_sequences,
        "automationCounts":automation_counts,
        "automationDetails":automation_details,
        "mixerInsertCount":mixer_insert_count,
        "mixerInsertNames":mixer_insert_names,
        "patternNames":pattern_names,
        "playlistPatternClips":playlist_clips,
        "playlistPatternEndTick":playlist_end,
        "playlistPatternNominalSeconds":playlist_nominal_seconds,
        "playlistPatternSpanBars":playlist_bars,
        "channelNames":channel_names,
        "channelGeneratorNames":channel_generator_names,
        "sampleReferences":sample_references,
        "projectCreatedLocal":project_created_local,
        "flStudioTimeSpentMs":fl_studio_time_spent_ms,
        "pluginReferences":plugin_references,
        "diagnostics":diagnostics,
        "eventCount":event_count
    });
    if let Some(marker) = promoted_marker {
        result["eraProfile"] = marker;
    }
    result
}

#[derive(Clone, Copy, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpectedFingerprint {
    pub size: u64,
    pub modified_at_ms: u64,
}

pub fn modified_at_ms(metadata: &std::fs::Metadata) -> Option<u64> {
    metadata
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_millis()
        .try_into()
        .ok()
}

/// Identifies the bytes read. A same-buffer digest does not establish that
/// another process left the on-disk file unchanged.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

/// Opens only the explicit path supplied by the trusted supervisor. The
/// supervisor owns root authorization and must not pass unvalidated paths.
pub fn parse_file(path: &Path, expected: ExpectedFingerprint) -> Value {
    let Ok(file) = File::open(path) else {
        return failed("INPUT_OPEN_FAILED");
    };
    parse_open_file(&file, expected)
}

/// The protocol path: authorize first, then read that same file handle while
/// keeping its ancestor guards alive. Only fixed codes cross this boundary.
pub fn parse_authorized_file(
    path: &Path,
    roots: &[String],
    expected: ExpectedFingerprint,
) -> Result<Value, &'static str> {
    match authorized_input::open(path, roots) {
        Ok(input) => Ok(parse_open_file(&input.file, expected)),
        Err("INVALID_PATH") => Err("INVALID_PATH"),
        Err(code) => Ok(failed(code)),
    }
}

fn parse_open_file(file: &File, expected: ExpectedFingerprint) -> Value {
    parse_open_file_with(file, expected, || {})
}

fn parse_open_file_with(
    file: &File,
    expected: ExpectedFingerprint,
    after_parse: impl FnOnce(),
) -> Value {
    let Ok(before) = file.metadata() else {
        return failed("INPUT_METADATA_FAILED");
    };
    if !before.is_file() {
        return failed("INPUT_NOT_FILE");
    }
    if before.len() > MAX_FILE_BYTES {
        return failed("FILE_SIZE_LIMIT");
    }
    let Some(before_modified) = modified_at_ms(&before) else {
        return failed("INPUT_FINGERPRINT_UNAVAILABLE");
    };
    if before.len() != expected.size || before_modified != expected.modified_at_ms {
        return failed("INPUT_CHANGED");
    }
    let mut bytes = Vec::with_capacity(before.len() as usize);
    let mut reader = file.take(MAX_FILE_BYTES + 1);
    if reader.read_to_end(&mut bytes).is_err() {
        return failed("INPUT_READ_FAILED");
    }
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return failed("FILE_SIZE_LIMIT");
    }
    let Ok(after) = reader.into_inner().metadata() else {
        return failed("INPUT_METADATA_FAILED");
    };
    let Some(after_modified) = modified_at_ms(&after) else {
        return failed("INPUT_FINGERPRINT_UNAVAILABLE");
    };
    if after.len() != expected.size || after_modified != expected.modified_at_ms {
        return failed("INPUT_CHANGED");
    }
    let digest_before = sha256_hex(&bytes);
    let mut result = parse_bytes(&bytes);
    after_parse();
    // Observe the file again, using the SAME authorized handle. Rehashing the
    // immutable parse buffer alone cannot detect an external file mutation.
    let mut verification_file = file;
    if verification_file.rewind().is_err() {
        return failed("INPUT_READ_FAILED");
    }
    bytes.clear();
    if verification_file
        .take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return failed("INPUT_READ_FAILED");
    }
    let Ok(after_parse_metadata) = file.metadata() else {
        return failed("INPUT_METADATA_FAILED");
    };
    if bytes.len() as u64 != expected.size
        || after_parse_metadata.len() != expected.size
        || modified_at_ms(&after_parse_metadata) != Some(expected.modified_at_ms)
        || sha256_hex(&bytes) != digest_before
    {
        return failed("INPUT_CHANGED");
    }
    result["inputFingerprint"] = json!({
        "size": expected.size,
        "modifiedAtMs": expected.modified_at_ms,
        "hash": {"algorithm": "sha256", "value": digest_before}
    });
    result["filesystemCreatedAtMs"] = match before
        .created()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .and_then(|duration| u64::try_from(duration.as_millis()).ok())
    {
        Some(value) => field("extracted", json!(value), None),
        None => field(
            "unavailable",
            Value::Null,
            Some("FILESYSTEM_CREATION_TIME_UNAVAILABLE"),
        ),
    };
    result
}

#[cfg(test)]
fn test_directory(label: &str) -> std::path::PathBuf {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "fruitboard-parser-{label}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir(&path).unwrap();
    path.canonicalize().unwrap()
}

#[cfg(test)]
mod tests {
    use super::{ChannelType, channel_names_json};

    #[test]
    fn strict_unsupported_version_keeps_every_failed_field_and_marks_note_counts() {
        let unsupported = super::unsupported_version("99.0.0.0");
        let failed = super::failed("INVALID_HEADER");
        let mut unsupported_keys = unsupported
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        let mut failed_keys = failed
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        unsupported_keys.sort();
        failed_keys.sort();
        assert_eq!(unsupported_keys, failed_keys);
        assert_eq!(unsupported["patternNoteCounts"]["status"], "unsupported");
        assert_eq!(
            unsupported["patternNoteCounts"]["reason"],
            "UNSUPPORTED_SAVED_VERSION"
        );
    }

    #[test]
    fn same_size_same_mtime_change_during_parse_is_detected() {
        let fixture = super::test_directory("content-change");
        let path = fixture.join("project.flp");
        let corpus = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/parser-corpus/FIX-FL2026-SAMPLE.flp");
        let mut bytes = std::fs::read(corpus).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let metadata = file.metadata().unwrap();
        let expected = super::ExpectedFingerprint {
            size: metadata.len(),
            modified_at_ms: super::modified_at_ms(&metadata).unwrap(),
        };
        let result = super::parse_open_file_with(&file, expected, || {
            *bytes.last_mut().unwrap() ^= 1;
            std::fs::write(&path, &bytes).unwrap();
            std::fs::OpenOptions::new()
                .write(true)
                .open(&path)
                .unwrap()
                .set_times(std::fs::FileTimes::new().set_modified(metadata.modified().unwrap()))
                .unwrap();
            assert_eq!(std::fs::metadata(&path).unwrap().len(), expected.size);
            assert_eq!(
                super::modified_at_ms(&std::fs::metadata(&path).unwrap()),
                Some(expected.modified_at_ms)
            );
        });
        assert_eq!(result["outcome"], "failed");
        assert!(result.to_string().contains("INPUT_CHANGED"));
        drop(file);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    /// Drive naming edge cases without treating constructed bytes as GUI truth.
    fn names(pairs: &[(Option<&str>, u8)]) -> (Vec<Option<String>>, Vec<ChannelType>) {
        (
            pairs
                .iter()
                .map(|(name, _)| name.map(str::to_owned))
                .collect(),
            pairs
                .iter()
                .map(|(_, channel_type)| ChannelType::from_event(*channel_type))
                .collect(),
        )
    }

    #[test]
    fn successive_inferred_samplers_do_not_invent_numbered_labels() {
        let (stored, kinds) = names(&[(None, 0), (None, 0), (None, 0)]);
        let value = channel_names_json(stored, kinds, true);
        assert_eq!(
            value["value"],
            serde_json::json!(["Sampler", "Sampler", "Sampler"])
        );
    }

    #[test]
    fn the_first_inferred_sampler_is_the_verified_shape_and_later_ones_are_marked_weaker() {
        let (stored, kinds) = names(&[(None, 0), (None, 0)]);
        let value = channel_names_json(stored, kinds, true);
        let items = value["items"].as_array().unwrap();
        assert_eq!(items[0]["value"], "Sampler");
        assert_eq!(items[0]["confidence"], "high");
        assert_eq!(items[1]["value"], "Sampler");
        assert_eq!(items[1]["confidence"], "medium");
    }

    #[test]
    fn a_stored_name_is_not_relabelled_as_an_inferred_default() {
        let (stored, kinds) = names(&[(Some("Kick"), 0), (None, 0)]);
        let value = channel_names_json(stored, kinds, true);
        let items = value["items"].as_array().unwrap();
        assert_eq!(items[0]["status"], "extracted");
        assert_eq!(items[0]["value"], "Kick");
        // The aggregate must not claim every element came from the inference rule.
        assert_eq!(value["method"], "mixed-extracted-and-sampler-label");
        assert_eq!(value["confidence"], "medium");
        // The stored channel must not consume an inferred sampler ordinal.
        assert_eq!(items[1]["value"], "Sampler");
    }

    #[test]
    fn stored_numbered_names_remain_extracted_and_do_not_change_other_defaults() {
        let (stored, kinds) = names(&[(Some("Sampler 2"), 0), (None, 0), (None, 0)]);
        let value = channel_names_json(stored, kinds, true);
        assert_eq!(
            value["value"],
            serde_json::json!(["Sampler 2", "Sampler", "Sampler"])
        );
        assert_eq!(value["items"][0]["status"], "extracted");
        assert_eq!(value["items"][2]["confidence"], "medium");
    }

    #[test]
    fn all_inferred_names_keep_the_method_and_weakest_confidence() {
        let (stored, kinds) = names(&[(None, 0), (None, 0)]);
        let value = channel_names_json(stored, kinds, true);
        assert_eq!(value["status"], "inferred");
        assert_eq!(value["method"], "sampler-label-for-known-build");
        assert_eq!(value["confidence"], "medium");
    }

    #[test]
    fn one_verified_inferred_sampler_keeps_high_aggregate_confidence() {
        let (stored, kinds) = names(&[(None, 0)]);
        let value = channel_names_json(stored, kinds, true);
        assert_eq!(value["value"], serde_json::json!(["Sampler"]));
        assert_eq!(value["confidence"], "high");
    }

    #[test]
    fn a_non_sampler_channel_is_unavailable_and_suppresses_the_array() {
        let (stored, kinds) = names(&[(None, 0), (None, 1)]);
        let value = channel_names_json(stored, kinds, true);
        assert_eq!(value["status"], "unavailable");
        assert_eq!(value["reason"], "CHANNEL_NAME_NOT_STORED");
        let items = value["items"].as_array().unwrap();
        assert_eq!(items[0]["value"], "Sampler");
        assert_eq!(items[1]["status"], "unavailable");
    }

    #[test]
    fn no_inference_happens_for_an_unverified_build() {
        let (stored, kinds) = names(&[(None, 0), (None, 0)]);
        let value = channel_names_json(stored, kinds, false);
        assert_eq!(value["status"], "unavailable");
    }

    #[test]
    fn a_fully_stored_project_is_extracted_and_carries_no_method() {
        let (stored, kinds) = names(&[(Some("Kick"), 0), (Some("Snare"), 0)]);
        let value = channel_names_json(stored, kinds, true);
        assert_eq!(value["status"], "extracted");
        assert_eq!(value["value"], serde_json::json!(["Kick", "Snare"]));
        assert!(value.get("method").is_none());
    }
}
