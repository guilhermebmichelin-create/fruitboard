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
