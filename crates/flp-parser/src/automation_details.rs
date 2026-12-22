//! Per-clip automation details for the qualified 26.1.0.5530 layout.
//!
//! The target is the stored event-203 clip label, exposed verbatim as inert
//! text. It is never split or parsed into a channel/parameter reference, and
//! no saved bytes currently qualify a parameter binding. The curve point
//! count reuses the verified curve rule from `automation_counts`; point
//! interiors stay opaque. Playlist placements stay unsupported in this
//! slice: no placement count is computed, exposed or claimed for any file.
use crate::{Channel, ChannelType, GeneratorEvent};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub(crate) const BUILD: &str = crate::automation_counts::BUILD;
pub(crate) const COVERAGE: &str = "stored-native-automation-clips";
pub(crate) const UNVERIFIED_BUILD: &str = "AUTOMATION_DETAILS_UNVERIFIED_BUILD";
pub(crate) const UNVERIFIED_LAYOUT: &str = "AUTOMATION_DETAILS_UNVERIFIED_LAYOUT";
pub(crate) const TARGET_NOT_STORED: &str = "AUTOMATION_TARGET_NOT_STORED";
pub(crate) const TARGET_BINDING_UNVERIFIED: &str = "AUTOMATION_TARGET_BINDING_UNVERIFIED";
pub(crate) const PLACEMENT_GRAMMAR_UNVERIFIED: &str = "AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED";

pub(super) fn summary(
    layout_qualified: bool,
    channels: &[Channel],
    rack_complete: bool,
    empty_playlist: bool,
) -> Value {
    let unavailable = |reason| json!({"status":"unavailable","reason":reason,"coverage":COVERAGE});
    if !layout_qualified {
        return unavailable(UNVERIFIED_BUILD);
    }
    if !rack_complete {
        return unavailable(UNVERIFIED_LAYOUT);
    }
    let mut ids = BTreeSet::new();
    let mut items = Vec::new();
    for channel in channels {
        if !ids.insert(channel.id) {
            return unavailable(UNVERIFIED_LAYOUT);
        }
        match (
            channel.channel_type,
            channel.automation_curve,
            &channel.generator_event,
        ) {
            (
                ChannelType::AutomationClip,
                crate::automation_counts::Curve::Verified(count),
                GeneratorEvent::Name(name),
            ) if name.is_empty() => {
                if channel
                    .name
                    .as_deref()
                    .is_some_and(|label| label.chars().any(unsafe_display_character))
                {
                    return unavailable(UNVERIFIED_LAYOUT);
                }
                let target = match &channel.name {
                    Some(name) => crate::field("extracted", json!(name), None),
                    None => crate::field("unavailable", Value::Null, Some(TARGET_NOT_STORED)),
                };
                items.push(json!({
                    "clipIndex": items.len(),
                    "target": target,
                    "targetBinding": crate::field(
                        "unsupported",
                        Value::Null,
                        Some(TARGET_BINDING_UNVERIFIED),
                    ),
                    "curve": crate::field(
                        "extracted",
                        json!({"pointCount": count}),
                        None,
                    ),
                    "placements": crate::field(
                        "unsupported",
                        Value::Null,
                        Some(PLACEMENT_GRAMMAR_UNVERIFIED),
                    ),
                }));
            }
            (
                ChannelType::Sampler | ChannelType::NativeGenerator | ChannelType::AudioClip,
                crate::automation_counts::Curve::Missing,
                _,
            ) => {}
            _ => return unavailable(UNVERIFIED_LAYOUT),
        }
    }
    // An extracted empty list requires the same complete recognized empty
    // set that qualifies the zero totals in `automationCounts`.
    if items.is_empty()
        && !(empty_playlist
            && matches!(channels, [channel] if channel.channel_type == ChannelType::Sampler
                && channel.sample.is_none()
                && matches!(&channel.generator_event, GeneratorEvent::Name(name) if name.is_empty())))
    {
        return unavailable(UNVERIFIED_LAYOUT);
    }
    json!({"status":"extracted","coverage":COVERAGE,"value":items})
}

// Reject C0/C1 controls, Unicode Cf format characters, and line/paragraph
// separators so a saved clip label cannot spoof UI or log text.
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
                | '\u{2028}'..='\u{2029}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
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

#[cfg(test)]
mod tests {
    use super::*;

    fn automation_channel(name: Option<&str>) -> Channel {
        Channel {
            id: 1,
            channel_type: ChannelType::AutomationClip,
            name: name.map(str::to_owned),
            generator_event: GeneratorEvent::Name(String::new()),
            sample: None,
            automation_curve: crate::automation_counts::Curve::Verified(1),
        }
    }

    #[test]
    fn unsafe_clip_target_labels_fail_closed() {
        for value in [
            "Line\nBreak",
            "R\u{202e}eplace",
            "Left\u{2066}Right",
            "Soft\u{00ad}Hyphen",
            "Tag\u{e0041}Label",
        ] {
            let result = summary(true, &[automation_channel(Some(value))], true, false);
            assert_eq!(
                result["status"], "unavailable",
                "unsafe target label was accepted: {value:?}"
            );
            assert_eq!(result["reason"], UNVERIFIED_LAYOUT);
            assert!(result.get("value").is_none());
        }
    }

    #[test]
    fn ordinary_clip_target_labels_remain_extracted() {
        let result = summary(true, &[automation_channel(Some("Mélodie"))], true, false);
        assert_eq!(result["status"], "extracted");
        assert_eq!(result["value"][0]["target"]["value"], "Mélodie");
    }
}
