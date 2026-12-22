use super::{MAX_TEXT_BYTES, ValidationError};
use crate::automation_counts::MAX_POINTS_PER_OBJECT;
use crate::automation_details::{
    BUILD, COVERAGE, PLACEMENT_GRAMMAR_UNVERIFIED, TARGET_BINDING_UNVERIFIED, TARGET_LABEL_UNSAFE,
    TARGET_NOT_STORED, UNVERIFIED_BUILD, UNVERIFIED_LAYOUT,
};
use serde_json::Value;

/// Stored clip label kept verbatim. Never parsed into a channel or
/// parameter reference, and never inferred when no label was stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SavedAutomationTarget {
    Extracted(String),
    Unavailable,
    /// Stored label contains display-spoofing characters and is withheld.
    Unsupported,
}

/// One qualified saved Automation Clip declaration, in saved order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedAutomationDetail {
    clip_index: u64,
    target: SavedAutomationTarget,
    point_count: u64,
}

impl SavedAutomationDetail {
    pub fn clip_index(&self) -> u64 {
        self.clip_index
    }
    pub fn target(&self) -> &SavedAutomationTarget {
        &self.target
    }
    /// Editable main-curve point count; interiors stay opaque.
    pub fn point_count(&self) -> u64 {
        self.point_count
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SavedAutomationDetails {
    NotAdvertised,
    UnverifiedBuild,
    UnverifiedLayout,
    Extracted(Vec<SavedAutomationDetail>),
}

fn shape(value: &Value, keys: &[&str]) -> Result<(), ValidationError> {
    let object = value.as_object().ok_or(ValidationError::InvalidReply)?;
    if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

pub(super) fn terminal(value: &Value, status: &str, reason: &str) -> Result<(), ValidationError> {
    shape(value, &["status", "reason"])?;
    if value["status"] != status || value["reason"] != reason {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

fn unavailable(value: &Value, reason: &str) -> Result<(), ValidationError> {
    shape(value, &["status", "reason", "coverage"])?;
    if value["status"] != "unavailable"
        || value["reason"] != reason
        || value["coverage"] != COVERAGE
    {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

pub(super) fn validate(
    value: &Value,
    advertised: bool,
    version: &str,
    channel_count: u16,
) -> Result<SavedAutomationDetails, ValidationError> {
    if channel_count > crate::MAX_CHANNELS {
        return Err(ValidationError::InvalidReply);
    }
    if !advertised {
        return Ok(SavedAutomationDetails::NotAdvertised);
    }
    let invalid = ValidationError::InvalidReply;
    if version != BUILD {
        unavailable(value, UNVERIFIED_BUILD)?;
        return Ok(SavedAutomationDetails::UnverifiedBuild);
    }
    if value["status"] == "unavailable" {
        unavailable(value, UNVERIFIED_LAYOUT)?;
        return Ok(SavedAutomationDetails::UnverifiedLayout);
    }
    shape(value, &["status", "coverage", "value"])?;
    if value["status"] != "extracted" || value["coverage"] != COVERAGE {
        return Err(invalid);
    }
    let items = value["value"].as_array().ok_or(invalid)?;
    if items.len() > usize::from(channel_count) || (items.is_empty() && channel_count != 1) {
        return Err(invalid);
    }
    let mut details = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        shape(
            item,
            &[
                "clipIndex",
                "target",
                "targetBinding",
                "curve",
                "placements",
            ],
        )?;
        if item["clipIndex"].as_u64() != Some(index as u64) {
            return Err(invalid);
        }
        let target = &item["target"];
        let target = match target["status"].as_str() {
            Some("extracted") => {
                shape(target, &["status", "value"])?;
                let label = target["value"].as_str().ok_or(invalid)?;
                if label.len() > MAX_TEXT_BYTES
                    || label.encode_utf16().count() > 4095
                    || label.contains('\0')
                {
                    return Err(invalid);
                }
                SavedAutomationTarget::Extracted(label.to_owned())
            }
            Some("unavailable") => {
                shape(target, &["status", "reason"])?;
                if target["reason"] != TARGET_NOT_STORED {
                    return Err(invalid);
                }
                SavedAutomationTarget::Unavailable
            }
            Some("unsupported") => {
                shape(target, &["status", "reason"])?;
                if target["reason"] != TARGET_LABEL_UNSAFE {
                    return Err(invalid);
                }
                SavedAutomationTarget::Unsupported
            }
            _ => return Err(invalid),
        };
        terminal(
            &item["targetBinding"],
            "unsupported",
            TARGET_BINDING_UNVERIFIED,
        )?;
        let curve = &item["curve"];
        shape(curve, &["status", "value"])?;
        if curve["status"] != "extracted" {
            return Err(invalid);
        }
        shape(&curve["value"], &["pointCount"])?;
        let point_count = curve["value"]["pointCount"].as_u64().ok_or(invalid)?;
        // A present clip never carries a qualified zero-length point list.
        if !(1..=MAX_POINTS_PER_OBJECT).contains(&point_count) {
            return Err(invalid);
        }
        // Placements stay unqualified in this slice: the exact unsupported
        // shape is the only accepted form, never a numeric count.
        terminal(
            &item["placements"],
            "unsupported",
            PLACEMENT_GRAMMAR_UNVERIFIED,
        )?;
        details.push(SavedAutomationDetail {
            clip_index: index as u64,
            target,
            point_count,
        });
    }
    Ok(SavedAutomationDetails::Extracted(details))
}

/// Read the optional additive field in an immutable metadata projection.
pub fn validate_stored_automation_details(
    value: Option<&Value>,
    version: &str,
    channel_count: u16,
) -> Result<SavedAutomationDetails, ValidationError> {
    match value {
        Some(value) => validate(value, true, version, channel_count),
        None => Ok(SavedAutomationDetails::NotAdvertised),
    }
}
