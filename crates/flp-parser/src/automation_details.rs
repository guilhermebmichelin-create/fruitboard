//! Per-clip automation details for the qualified 26.1.0.5530 layout.
//!
//! The clip label is the stored event-203 label, exposed verbatim as inert
//! text when safe. A label containing display-spoofing characters withholds
//! only that label as unsupported while sibling clips survive. It is never
//! split or parsed into a channel/parameter reference, and no saved bytes
//! currently qualify a parameter binding. The curve point count reuses the
//! verified curve rule from `automation_counts`; point interiors stay opaque.
//! Playlist placements stay unsupported in this slice: no placement count is
//! computed, exposed or claimed for any file.
use crate::display_text::{U2065Policy, is_unsafe_display_text};
use crate::{Channel, ChannelType, GeneratorEvent};
use serde_json::{Value, json};
use std::collections::BTreeSet;

pub(crate) const BUILD: &str = crate::automation_counts::BUILD;
pub(crate) const COVERAGE: &str = "stored-native-automation-clips";
pub(crate) const UNVERIFIED_BUILD: &str = "AUTOMATION_DETAILS_UNVERIFIED_BUILD";
pub(crate) const UNVERIFIED_LAYOUT: &str = "AUTOMATION_DETAILS_UNVERIFIED_LAYOUT";
pub(crate) const TARGET_NOT_STORED: &str = "AUTOMATION_TARGET_NOT_STORED";
pub(crate) const TARGET_LABEL_UNSAFE: &str = "AUTOMATION_TARGET_LABEL_UNSAFE";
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
    let mut clip_index = 0_u64;
    let mut malformed_clip_seen = false;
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
                let label = match &channel.name {
                    Some(name) if is_unsafe_display_text(name, U2065Policy::Reject) => {
                        crate::field("unsupported", Value::Null, Some(TARGET_LABEL_UNSAFE))
                    }
                    Some(name) => crate::field("extracted", json!(name), None),
                    None => crate::field("unavailable", Value::Null, Some(TARGET_NOT_STORED)),
                };
                items.push(json!({
                    "clipIndex": clip_index,
                    "clipLabel": label,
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
                clip_index += 1;
            }
            (ChannelType::AutomationClip, _, _) => {
                // A malformed clip cannot make valid siblings disappear. Keep
                // the original clip index so the omission is not mistaken for
                // a binding to the next saved clip.
                malformed_clip_seen = true;
                clip_index += 1;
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
        && (malformed_clip_seen
            || !(empty_playlist
                && matches!(channels, [channel] if channel.channel_type == ChannelType::Sampler
                && channel.sample.is_none()
                && matches!(&channel.generator_event, GeneratorEvent::Name(name) if name.is_empty()))))
    {
        return unavailable(UNVERIFIED_LAYOUT);
    }
    json!({"status":"extracted","coverage":COVERAGE,"value":items})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn automation_channel(id: u16, name: Option<&str>) -> Channel {
        Channel {
            id,
            channel_type: ChannelType::AutomationClip,
            name: name.map(str::to_owned),
            generator_event: GeneratorEvent::Name(String::new()),
            sample: None,
            automation_curve: crate::automation_counts::Curve::Verified(1),
        }
    }

    #[test]
    fn unsafe_clip_label_only_withholds_its_own_label() {
        for value in [
            "Line\nBreak",
            "R\u{202e}eplace",
            "Left\u{2066}Right",
            "Soft\u{00ad}Hyphen",
            "Tag\u{e0041}Label",
            "Invisible\u{2065}Plus",
        ] {
            let result = summary(
                true,
                &[
                    automation_channel(1, Some("Mélodie")),
                    automation_channel(2, Some(value)),
                    automation_channel(3, Some("Sampler - Channel volume")),
                ],
                true,
                false,
            );
            assert_eq!(
                result["status"], "extracted",
                "unsafe clip label blanked the whole section: {value:?}"
            );
            let items = result["value"].as_array().expect("extracted items");
            assert_eq!(items.len(), 3, "{value:?}");
            assert_eq!(
                items[0]["clipLabel"],
                json!({"status": "extracted", "value": "Mélodie"}),
                "{value:?}"
            );
            assert_eq!(items[1]["clipIndex"], 1, "{value:?}");
            assert_eq!(
                items[1]["clipLabel"],
                json!({"status": "unsupported", "reason": "AUTOMATION_TARGET_LABEL_UNSAFE"}),
                "unsafe clip label was accepted: {value:?}"
            );
            assert!(items[1]["clipLabel"].get("value").is_none(), "{value:?}");
            assert_eq!(
                items[1]["curve"],
                json!({"status": "extracted", "value": {"pointCount": 1}}),
                "{value:?}"
            );
            assert_eq!(
                items[2]["clipLabel"],
                json!({"status": "extracted", "value": "Sampler - Channel volume"}),
                "{value:?}"
            );
        }
    }

    #[test]
    fn ordinary_clip_labels_remain_extracted() {
        let result = summary(
            true,
            &[
                automation_channel(1, Some("Mélodie")),
                automation_channel(2, Some("Sampler - Channel volume #2")),
                automation_channel(3, None),
            ],
            true,
            false,
        );
        assert_eq!(result["status"], "extracted");
        assert_eq!(
            result["value"][0]["clipLabel"],
            json!({"status": "extracted", "value": "Mélodie"})
        );
        assert_eq!(
            result["value"][1]["clipLabel"],
            json!({"status": "extracted", "value": "Sampler - Channel volume #2"})
        );
        assert_eq!(
            result["value"][2]["clipLabel"],
            json!({"status": "unavailable", "reason": "AUTOMATION_TARGET_NOT_STORED"})
        );
    }

    #[test]
    fn malformed_clip_drops_only_its_item_and_keeps_original_indices() {
        let mut malformed = automation_channel(2, Some("malformed"));
        malformed.automation_curve = crate::automation_counts::Curve::Unverified;
        let result = summary(
            true,
            &[
                automation_channel(1, Some("first")),
                malformed,
                automation_channel(3, Some("third")),
            ],
            true,
            false,
        );
        assert_eq!(result["status"], "extracted");
        assert_eq!(result["value"].as_array().unwrap().len(), 2);
        assert_eq!(result["value"][0]["clipIndex"], 0);
        assert_eq!(result["value"][0]["clipLabel"]["value"], "first");
        assert_eq!(result["value"][1]["clipIndex"], 2);
        assert_eq!(result["value"][1]["clipLabel"]["value"], "third");
    }

    #[test]
    fn malformed_first_clip_does_not_hide_later_verified_clip() {
        let mut malformed = automation_channel(1, Some("malformed"));
        malformed.automation_curve = crate::automation_counts::Curve::Unverified;
        let result = summary(
            true,
            &[malformed, automation_channel(2, Some("later"))],
            true,
            false,
        );

        assert_eq!(result["status"], "extracted");
        assert_eq!(result["value"].as_array().unwrap().len(), 1);
        assert_eq!(result["value"][0]["clipIndex"], 1);
        assert_eq!(result["value"][0]["clipLabel"]["value"], "later");
    }
}
