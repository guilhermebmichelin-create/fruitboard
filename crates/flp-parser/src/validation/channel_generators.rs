//! Channel-scoped instrument names must also occur in validated plugin metadata.
use super::{ValidationError, field_shape};
use serde_json::Value;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GeneratorReason {
    NotAdvertised,
    UnverifiedBuild,
    ZeroChannels,
    UnverifiedClass,
    UnverifiedEncoding,
    MultipleEvents,
}
impl GeneratorReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAdvertised => "GENERATOR_NAMES_NOT_ADVERTISED",
            Self::UnverifiedBuild => "GENERATOR_NAMES_UNVERIFIED_BUILD",
            Self::ZeroChannels => "ZERO_CHANNEL_PROJECT_UNVERIFIED",
            Self::UnverifiedClass => "GENERATOR_CLASS_UNVERIFIED",
            Self::UnverifiedEncoding => "GENERATOR_NAME_ENCODING_UNVERIFIED",
            Self::MultipleEvents => "MULTIPLE_GENERATOR_EVENTS_UNVERIFIED",
        }
    }
}
pub enum ChannelGenerator {
    Extracted(String),
    InferredSampler,
    Unsupported(GeneratorReason),
}
pub enum ChannelGenerators {
    Unsupported(GeneratorReason),
    /// Dense parser order, not FL Studio's saved channel ID.
    Items(Vec<ChannelGenerator>),
}

fn unsupported(value: &Value, reason: GeneratorReason) -> Result<(), ValidationError> {
    field_shape(value, "unsupported")?;
    if value["reason"] != reason.as_str() {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

/// Validate a persisted `channelGeneratorNames` projection on read. Raw
/// parser replies carry indexed items and are validated before encoding;
/// storage writes the ordered status container below, so a corrupted row
/// must not pass `validate_payload` merely because this field was skipped.
///
/// Compatibility entry point for a verified snapshot with no stored plugin
/// names to consult (only the built-in `3x Osc` literal remains allowed).
pub fn validate_stored_channel_generators(
    value: &Value,
    build: &str,
    count: usize,
) -> Result<(), ValidationError> {
    let plugin_names = std::collections::BTreeSet::new();
    validate_stored_channel_generators_with_context(
        value,
        build,
        count,
        StoredGeneratorProvenance::Verified,
        &plugin_names,
    )
}

/// Provenance of a persisted metadata snapshot, which decides whether an
/// inferred Sampler default or an unverified-build sentinel could have been
/// produced by the parser for that snapshot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoredGeneratorProvenance {
    Verified,
    UnverifiedPartial,
    PromotedProfile,
}

/// Validate a persisted generator projection with the snapshot's provenance
/// and stored plugin metadata. Extracted names must match a stored plugin name
/// or the built-in `3x Osc`; unverified experimental snapshots never invent
/// an inferred Sampler default and are the only ones allowed to retain the
/// demoted per-item `GENERATOR_NAMES_UNVERIFIED_BUILD` marker.
pub fn validate_stored_channel_generators_with_context(
    value: &Value,
    build: &str,
    count: usize,
    provenance: StoredGeneratorProvenance,
    plugin_names: &std::collections::BTreeSet<&str>,
) -> Result<(), ValidationError> {
    let invalid = ValidationError::InvalidReply;
    if count > crate::MAX_CHANNELS as usize {
        return Err(ValidationError::LimitExceeded);
    }
    let exact_shape = |value: &Value, keys: &[&str]| {
        let object = value.as_object().ok_or(invalid)?;
        if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
            return Err(invalid);
        }
        Ok(())
    };
    if value.get("status").is_some() {
        exact_shape(value, &["status", "reason"])?;
        if value["status"] != "unsupported" {
            return Err(invalid);
        }
        let reason = value["reason"].as_str().ok_or(invalid)?;
        let valid = match provenance {
            StoredGeneratorProvenance::PromotedProfile => {
                reason == "GENERATOR_NAMES_NOT_ADVERTISED"
            }
            StoredGeneratorProvenance::Verified | StoredGeneratorProvenance::UnverifiedPartial => {
                match reason {
                    "GENERATOR_NAMES_NOT_ADVERTISED" => true,
                    "GENERATOR_NAMES_UNVERIFIED_BUILD" => build != "26.1.0.5530",
                    "ZERO_CHANNEL_PROJECT_UNVERIFIED" => build == "26.1.0.5530" && count == 0,
                    _ => false,
                }
            }
        };
        return if valid { Ok(()) } else { Err(invalid) };
    }
    exact_shape(value, &["items"])?;
    if provenance == StoredGeneratorProvenance::PromotedProfile
        || build != "26.1.0.5530"
        || count == 0
    {
        return Err(invalid);
    }
    let items = value["items"].as_array().ok_or(invalid)?;
    if items.len() != count {
        return Err(invalid);
    }
    for item in items {
        match item["status"].as_str().ok_or(invalid)? {
            "extracted" => {
                exact_shape(item, &["status", "value"])?;
                let name = super::text(&item["value"], true)?;
                if name != "3x Osc" && !plugin_names.contains(name.as_str()) {
                    return Err(invalid);
                }
            }
            "inferred" => {
                if provenance == StoredGeneratorProvenance::UnverifiedPartial {
                    return Err(invalid);
                }
                exact_shape(item, &["status", "value", "method", "confidence"])?;
                if item["value"] != "Sampler"
                    || item["method"] != "sampler-generator-default-for-known-build"
                    || item["confidence"] != "high"
                {
                    return Err(invalid);
                }
            }
            "unsupported" => {
                exact_shape(item, &["status", "reason"])?;
                let reason = item["reason"].as_str().ok_or(invalid)?;
                let valid = match reason {
                    "GENERATOR_NAMES_UNVERIFIED_BUILD" => {
                        provenance == StoredGeneratorProvenance::UnverifiedPartial
                    }
                    "GENERATOR_CLASS_UNVERIFIED"
                    | "GENERATOR_NAME_ENCODING_UNVERIFIED"
                    | "MULTIPLE_GENERATOR_EVENTS_UNVERIFIED" => true,
                    _ => false,
                };
                if !valid {
                    return Err(invalid);
                }
            }
            _ => return Err(invalid),
        }
    }
    Ok(())
}

pub(super) fn validate(
    value: &Value,
    advertised: bool,
    build: &str,
    count: usize,
    plugin_names: &std::collections::BTreeSet<&str>,
) -> Result<ChannelGenerators, ValidationError> {
    // A descriptor without this extension grants no authority to retain it.
    if !advertised {
        return Ok(ChannelGenerators::Unsupported(
            GeneratorReason::NotAdvertised,
        ));
    }
    if build != "26.1.0.5530" || count == 0 {
        let reason = if build != "26.1.0.5530" {
            GeneratorReason::UnverifiedBuild
        } else {
            GeneratorReason::ZeroChannels
        };
        unsupported(value, reason)?;
        if value.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        return Ok(ChannelGenerators::Unsupported(reason));
    }
    let status = value["status"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    field_shape(value, status)?;
    let extracted = |value: &Value| {
        value
            .as_str()
            .filter(|name| plugin_names.contains(name))
            .map(|name| ChannelGenerator::Extracted(name.to_owned()))
            .ok_or(ValidationError::InvalidReply)
    };
    if status == "extracted" {
        let names = value["value"]
            .as_array()
            .ok_or(ValidationError::InvalidReply)?;
        if names.len() != count || value.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        return Ok(ChannelGenerators::Items(
            names.iter().map(extracted).collect::<Result<_, _>>()?,
        ));
    }
    if !matches!(status, "inferred" | "unsupported") {
        return Err(ValidationError::InvalidReply);
    }
    let items = value["items"]
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if items.len() != count {
        return Err(ValidationError::InvalidReply);
    }
    let mut entries = Vec::with_capacity(count);
    let mut names = Vec::with_capacity(count);
    let (mut extracted_count, mut inferred, mut unknown) = (0, 0, 0);
    for (index, item) in items.iter().enumerate() {
        if item["channelIndex"].as_u64() != Some(index as u64) {
            return Err(ValidationError::InvalidReply);
        }
        let name = &item["name"];
        if name.get("items").is_some() {
            return Err(ValidationError::InvalidReply);
        }
        let entry = match name["status"].as_str() {
            Some("extracted") => {
                field_shape(name, "extracted")?;
                let entry = extracted(&name["value"])?;
                extracted_count += 1;
                names.push(name["value"].clone());
                entry
            }
            Some("inferred") => {
                field_shape(name, "inferred")?;
                if name["value"] != "Sampler"
                    || name["method"] != "sampler-generator-default-for-known-build"
                    || name["confidence"] != "high"
                {
                    return Err(ValidationError::InvalidReply);
                }
                inferred += 1;
                names.push(Value::from("Sampler"));
                ChannelGenerator::InferredSampler
            }
            Some("unsupported") => {
                let reason = match name["reason"].as_str() {
                    Some("GENERATOR_CLASS_UNVERIFIED") => GeneratorReason::UnverifiedClass,
                    Some("GENERATOR_NAME_ENCODING_UNVERIFIED") => {
                        GeneratorReason::UnverifiedEncoding
                    }
                    Some("MULTIPLE_GENERATOR_EVENTS_UNVERIFIED") => GeneratorReason::MultipleEvents,
                    _ => return Err(ValidationError::InvalidReply),
                };
                unsupported(name, reason)?;
                unknown += 1;
                ChannelGenerator::Unsupported(reason)
            }
            _ => return Err(ValidationError::InvalidReply),
        };
        entries.push(entry);
    }
    if status == "unsupported" {
        unsupported(value, GeneratorReason::UnverifiedClass)?;
        if unknown == 0 {
            return Err(ValidationError::InvalidReply);
        }
    } else {
        let method = if extracted_count > 0 {
            "mixed-extracted-and-sampler-generator-default"
        } else {
            "sampler-generator-default-for-known-build"
        };
        let confidence = if extracted_count > 0 {
            "medium"
        } else {
            "high"
        };
        if unknown > 0
            || inferred == 0
            || value["value"] != Value::Array(names)
            || value["method"] != method
            || value["confidence"] != confidence
        {
            return Err(ValidationError::InvalidReply);
        }
    }
    Ok(ChannelGenerators::Items(entries))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn validate(
        value: &Value,
        advertised: bool,
        build: &str,
        count: usize,
    ) -> Result<ChannelGenerators, ValidationError> {
        super::validate(
            value,
            advertised,
            build,
            count,
            &["3x Osc"].into_iter().collect(),
        )
    }
    fn saved() -> Value {
        let bytes = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../fixtures/parser-corpus/FIX-FL2026-3XOSC.flp"),
        )
        .unwrap();
        crate::parse_bytes(&bytes)["channelGeneratorNames"].clone()
    }
    #[test]
    fn verified_fixture_distinguishes_default_sampler_and_saved_osc_class() {
        let ChannelGenerators::Items(items) = validate(&saved(), true, "26.1.0.5530", 2).unwrap()
        else {
            panic!("verified items")
        };
        assert!(matches!(items[0], ChannelGenerator::InferredSampler));
        assert!(matches!(&items[1], ChannelGenerator::Extracted(name) if name == "3x Osc"));
        assert!(matches!(
            validate(&Value::Null, false, "26.1.0.5530", 2).unwrap(),
            ChannelGenerators::Unsupported(GeneratorReason::NotAdvertised)
        ));
        for (build, count, reason) in [
            ("25.1.3.4922", 2, GeneratorReason::UnverifiedBuild),
            ("26.1.0.5530", 0, GeneratorReason::ZeroChannels),
        ] {
            assert!(
                validate(
                    &json!({"status":"unsupported","reason":reason.as_str()}),
                    true,
                    build,
                    count
                )
                .is_ok()
            );
            assert!(validate(&saved(), true, build, count).is_err());
        }
    }
    #[test]
    fn rejects_wrong_order_counts_claims_inferences_and_aggregate_values() {
        for (pointer, value) in [
            ("/items/0/channelIndex", json!(1)),
            ("/items/1/channelIndex", json!(0)),
            ("/items/0/name/value", json!("3x Osc")),
            ("/items/1/name/value", json!("Private Plugin")),
            ("/items/0/name/confidence", json!("medium")),
            ("/items/0/name/method", json!("guess")),
            ("/value/1", json!("Wrong")),
            ("/confidence", json!("high")),
            (
                "/method",
                json!("sampler-generator-default-for-known-build"),
            ),
        ] {
            let mut raw = saved();
            *raw.pointer_mut(pointer).unwrap() = value;
            assert!(validate(&raw, true, "26.1.0.5530", 2).is_err(), "{pointer}");
        }
        assert!(validate(&saved(), true, "26.1.0.5530", 1).is_err());
        assert!(
            validate(
                &json!({"status":"extracted","value":["Sampler"]}),
                true,
                "26.1.0.5530",
                1
            )
            .is_err()
        );
        assert!(
            validate(
                &json!({"status":"extracted","value":["3x Osc"]}),
                true,
                "26.1.0.5530",
                1
            )
            .is_ok()
        );
    }
    #[test]
    fn partial_unknown_class_retains_verified_sibling_without_claiming_unknown_name() {
        let mut raw = saved();
        raw["status"] = json!("unsupported");
        raw["reason"] = json!("GENERATOR_CLASS_UNVERIFIED");
        for key in ["value", "method", "confidence"] {
            raw.as_object_mut().unwrap().remove(key);
        }
        raw["items"][1]["name"] = json!({"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED","privateExtension":"must not escape"});
        let ChannelGenerators::Items(items) = validate(&raw, true, "26.1.0.5530", 2).unwrap()
        else {
            panic!("partial items")
        };
        assert!(matches!(items[0], ChannelGenerator::InferredSampler));
        assert!(matches!(
            items[1],
            ChannelGenerator::Unsupported(GeneratorReason::UnverifiedClass)
        ));
        raw["items"][1]["name"] = json!({"status":"extracted","value":"3x Osc"});
        assert!(validate(&raw, true, "26.1.0.5530", 2).is_err());
    }
    #[test]
    fn stored_projection_requires_exact_shapes_consistent_with_build_and_count() {
        let valid = json!({"items":[{
            "status":"inferred",
            "value":"Sampler",
            "method":"sampler-generator-default-for-known-build",
            "confidence":"high"
        }]});
        assert!(validate_stored_channel_generators(&valid, "26.1.0.5530", 1).is_ok());
        assert!(validate_stored_channel_generators(&valid, "25.1.3.4922", 1).is_err());
        assert!(validate_stored_channel_generators(&valid, "26.1.0.5530", 2).is_err());
        let mut extra = valid.clone();
        extra["items"][0]["private"] = json!("must reject");
        assert!(validate_stored_channel_generators(&extra, "26.1.0.5530", 1).is_err());
        assert!(
            validate_stored_channel_generators(
                &json!({"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}),
                "25.1.3.4922",
                0
            )
            .is_ok()
        );
        assert!(
            validate_stored_channel_generators(
                &json!({"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}),
                "26.1.0.5530",
                1
            )
            .is_err()
        );
        assert!(
            validate_stored_channel_generators(
                &json!({"status":"unsupported","reason":"ZERO_CHANNEL_PROJECT_UNVERIFIED"}),
                "26.1.0.5530",
                0
            )
            .is_ok()
        );
        assert!(
            validate_stored_channel_generators(
                &json!({"status":"unsupported","reason":"GENERATOR_NAMES_NOT_ADVERTISED"}),
                "21.2.2.3914",
                1
            )
            .is_ok()
        );
        assert!(
            validate_stored_channel_generators(
                &json!({"items":[{"status":"extracted","value":"3x Osc"}]}),
                "26.1.0.5530",
                1
            )
            .is_ok()
        );
        assert!(
            validate_stored_channel_generators(
                &json!({"items":[{"status":"extracted","value":"Private Plugin"}]}),
                "26.1.0.5530",
                1
            )
            .is_err()
        );
        assert!(
            validate_stored_channel_generators(
                &json!({"items":[{"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}]}),
                "26.1.0.5530",
                1
            )
            .is_err(),
            "verified snapshots never carry the unverified-build sentinel"
        );
    }
    #[test]
    fn stored_projection_threads_provenance_and_plugin_metadata() {
        let plugin_names = ["Fixture Synth"].into_iter().collect();
        let inferred = json!({"items":[{
            "status":"inferred",
            "value":"Sampler",
            "method":"sampler-generator-default-for-known-build",
            "confidence":"high"
        }]});
        let demoted =
            json!({"items":[{"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}]});
        let extracted = json!({"items":[{"status":"extracted","value":"Fixture Synth"}]});
        let arbitrary = json!({"items":[{"status":"extracted","value":"Private Plugin"}]});
        use StoredGeneratorProvenance::{PromotedProfile, UnverifiedPartial, Verified};
        let validate = |value: &Value,
                        build: &str,
                        count: usize,
                        provenance: StoredGeneratorProvenance,
                        names: &std::collections::BTreeSet<&str>| {
            validate_stored_channel_generators_with_context(value, build, count, provenance, names)
        };
        // Verified FL2026 keeps proven inferences and stored plugin names,
        // but never the unverified-build sentinel.
        assert!(validate(&inferred, "26.1.0.5530", 1, Verified, &plugin_names).is_ok());
        assert!(validate(&extracted, "26.1.0.5530", 1, Verified, &plugin_names).is_ok());
        assert!(validate(&arbitrary, "26.1.0.5530", 1, Verified, &plugin_names).is_err());
        assert!(validate(&demoted, "26.1.0.5530", 1, Verified, &plugin_names).is_err());
        // Unverified experimental FL2026 has demoted inferences and may carry
        // the per-item unverified-build sentinel, but never invented Sampler.
        assert!(
            validate(
                &inferred,
                "26.1.0.5530",
                1,
                UnverifiedPartial,
                &plugin_names
            )
            .is_err()
        );
        assert!(validate(&demoted, "26.1.0.5530", 1, UnverifiedPartial, &plugin_names).is_ok());
        assert!(
            validate(
                &extracted,
                "26.1.0.5530",
                1,
                UnverifiedPartial,
                &plugin_names
            )
            .is_ok()
        );
        assert!(
            validate(
                &arbitrary,
                "26.1.0.5530",
                1,
                UnverifiedPartial,
                &plugin_names
            )
            .is_err()
        );
        // Promoted FL21 only records that its profile did not advertise the
        // field; tampered sentinel reasons and item containers fail closed.
        let promoted = json!({"status":"unsupported","reason":"GENERATOR_NAMES_NOT_ADVERTISED"});
        assert!(validate(&promoted, "21.2.2.3914", 10, PromotedProfile, &plugin_names).is_ok());
        assert!(
            validate(
                &json!({"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}),
                "21.2.2.3914",
                10,
                PromotedProfile,
                &plugin_names,
            )
            .is_err()
        );
        assert!(validate(&demoted, "21.2.2.3914", 10, PromotedProfile, &plugin_names).is_err());
        // Older verified builds and zero-channel FL2026 keep their unsupported
        // top-level shapes.
        assert!(
            validate(
                &json!({"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}),
                "25.1.3.4922",
                1,
                Verified,
                &plugin_names,
            )
            .is_ok()
        );
        assert!(
            validate(
                &json!({"status":"unsupported","reason":"ZERO_CHANNEL_PROJECT_UNVERIFIED"}),
                "26.1.0.5530",
                0,
                Verified,
                &plugin_names,
            )
            .is_ok()
        );
    }
}
