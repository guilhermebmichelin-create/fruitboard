//! Explicit, unqualified observations for separately reviewed compatibility
//! experiments. No file IO, native protocol method or production policy change.
use serde_json::{Value, json};

/// Never inferred from successful parsing. A caller must register its choice.
#[derive(Clone, Copy, Debug)]
pub enum Event172Width {
    One,
    Three,
    Four,
}

impl Event172Width {
    pub fn bytes(self) -> usize {
        match self {
            Self::One => 1,
            Self::Three => 3,
            Self::Four => 4,
        }
    }
}

/// Exact four-component build only; deliberately has no wire deserializer.
pub struct Profile<'a> {
    saved_build: &'a str,
    event_172_width: Event172Width,
}

impl<'a> Profile<'a> {
    pub fn new(saved_build: &'a str, event_172_width: Event172Width) -> Result<Self, &'static str> {
        if saved_build.len() > 32 {
            return Err("RESEARCH_EXACT_BUILD_REQUIRED");
        }
        let parts: Vec<_> = saved_build.split('.').collect();
        if parts.len() != 4
            || parts.iter().any(|part| {
                part.is_empty()
                    || !part.bytes().all(|b| b.is_ascii_digit())
                    || part.parse::<u32>().is_err()
                    || (part.len() > 1 && part.starts_with('0'))
            })
        {
            return Err("RESEARCH_EXACT_BUILD_REQUIRED");
        }
        Ok(Self {
            saved_build,
            event_172_width,
        })
    }
}

const MAX_PREFIX: usize = 32;

/// Extract the first saved-version event only after validating the same header
/// and event framing bounds as the shared walker. This preserves exact-profile
/// admission before any field interpretation without forking the decoder.
fn header_saved_version(bytes: &[u8]) -> Option<&str> {
    if bytes.len() as u64 > super::MAX_FILE_BYTES || bytes.len() < 22 {
        return None;
    }
    if &bytes[0..4] != b"FLhd" || super::le_u32(&bytes[4..8]) != 6 {
        return None;
    }
    // Header-format policy belongs to the shared walker. Keeping this precheck
    // independent of bytes 8..10 ensures a nonzero format word cannot bypass
    // exact-profile saved-version admission.
    let header_channels = u16::from_le_bytes([bytes[10], bytes[11]]);
    if header_channels > super::MAX_CHANNELS {
        return None;
    }
    if &bytes[14..18] != b"FLdt" {
        return None;
    }
    let declared_len = super::le_u32(&bytes[18..22]) as usize;
    if declared_len.checked_add(22) != Some(bytes.len()) || declared_len == 0 {
        return None;
    }
    let mut cursor = 22usize;
    if bytes.get(cursor).copied() != Some(199) {
        return None;
    }
    cursor += 1;
    let width = super::varlen_length(bytes, &mut cursor).ok()?;
    if width > super::MAX_INTERPRETED_EVENT_BYTES {
        return None;
    }
    let end = cursor.checked_add(width)?;
    if end > bytes.len() {
        return None;
    }
    let data = &bytes[cursor..end];
    if data.len() < 2 || data.last() != Some(&0) {
        return None;
    }
    let version = std::str::from_utf8(&data[..data.len() - 1]).ok()?;
    super::valid_saved_version(version).then_some(version)
}

fn observation_result(
    parsed: &Value,
    profile: &Profile<'_>,
    observed: usize,
    prefix: Vec<Value>,
) -> Value {
    let fields = [
        "savedVersion",
        "baseTempoBpm",
        "channelCount",
        "channelNames",
        "sampleReferences",
    ]
    .into_iter()
    .map(|name| (name.to_owned(), parsed[name].clone()))
    .collect::<serde_json::Map<_, _>>();
    json!({
        "researchOnly":true,
        "qualified":false,
        "profile":{"exactSavedBuild":profile.saved_build,"event172Bytes":profile.event_172_width.bytes()},
        "decoderOutcome":parsed["outcome"],
        "decoderCode":parsed.get("code"),
        "fieldObservations":fields,
        "observedEvents":observed,
        "framingPrefix":prefix,
        "framingPrefixTruncated":observed > MAX_PREFIX
    })
}

/// Inspect bounded bytes with the SAME decoder, keeping exact-build admission
/// and the selected event172 width while matching production fail-soft policy.
/// Verified builds keep the strict field rules; exact unverified or unknown
/// profiles use the production partial/field-poison path instead of rejecting
/// the whole file for a malformed non-structural field. This is neither a
/// native metadata envelope nor evidence that its observations are correct.
pub fn inspect(bytes: &[u8], profile: &Profile<'_>) -> Value {
    let mut prefix = Vec::new();
    let mut observed = 0usize;
    let parsed = {
        let mut observe =
            |id: u8, event_offset: usize, payload_offset: usize, payload_bytes: usize| {
                observed += 1;
                if prefix.len() < MAX_PREFIX {
                    prefix.push(json!({
                        "id":id, "eventOffset":event_offset,
                        "payloadOffset":payload_offset,"payloadBytes":payload_bytes
                    }));
                }
            };
        match header_saved_version(bytes) {
            Some(version) if version != profile.saved_build => super::unsupported_version(version),
            _ if super::supported_saved_version(profile.saved_build) => {
                super::parse_bytes_with_policy(
                    bytes,
                    |version| version == profile.saved_build,
                    |_| crate::era::Event172Framing::Fixed(profile.event_172_width.bytes()),
                    &mut observe,
                )
            }
            _ => super::parse_inner(
                bytes,
                true,
                |_| true,
                |_| crate::era::Event172Framing::Fixed(profile.event_172_width.bytes()),
                &mut observe,
            ),
        }
    };
    observation_result(&parsed, profile, observed, prefix)
}
