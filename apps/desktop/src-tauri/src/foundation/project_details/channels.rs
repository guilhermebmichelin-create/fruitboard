//! Treat immutable saved projections as untrusted local display data.
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
pub(super) struct Channel {
    position: usize,
    name: Detail,
    instrument: Detail,
}
#[derive(Serialize)]
struct Detail {
    status: &'static str,
    value: Option<String>,
    explanation: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance: Option<&'static str>,
}
fn detail(status: &'static str, value: Option<&str>, explanation: Option<&'static str>) -> Detail {
    Detail {
        status,
        value: value.map(str::to_owned),
        explanation,
        provenance: None,
    }
}
/// Mark a promoted detail with its trust level. Verified projections never
/// carry markers; promoted values are partial and absent ones unverified.
fn mark(mut detail: Detail, promoted: bool) -> Detail {
    if promoted {
        detail.provenance = Some(if detail.value.is_some() {
            "partial"
        } else {
            "unverified"
        });
    }
    detail
}
fn has_value(field: &Value, status: &str) -> Result<(), ()> {
    if field["status"] != status
        || field.get("reason").is_some()
        || field.get("items").is_some()
        || field.get("assumptions").is_some()
        || (status == "extracted"
            && (field.get("method").is_some() || field.get("confidence").is_some()))
    {
        return Err(());
    }
    Ok(())
}
fn absent(field: &Value) -> Result<(), ()> {
    if field.get("value").is_some()
        || field.get("method").is_some()
        || field.get("confidence").is_some()
        || field.get("assumptions").is_some()
    {
        return Err(());
    }
    Ok(())
}
pub(super) fn project(
    value: &Value,
    build: &str,
    count: usize,
    promoted: bool,
) -> Result<Vec<Channel>, ()> {
    if count > 256 {
        return Err(());
    }
    let plugin_names: std::collections::BTreeSet<_> = value["pluginReferences"]["items"]
        .as_array()
        .filter(|items| items.len() <= 1024)
        .into_iter()
        .flatten()
        .filter(|plugin| plugin["name"]["status"] == "extracted")
        .filter_map(|plugin| plugin["name"]["value"].as_str())
        .collect();
    let names = &value["channelNames"];
    if names.get("assumptions").is_some() {
        return Err(());
    }
    let items = names["items"]
        .as_array()
        .filter(|v| v.len() == count)
        .ok_or(())?;
    let (mut extracted, mut inferred, mut missing) = (0, 0, 0);
    let mut legacy_inference = None;
    let mut result = Vec::with_capacity(count);
    for (index, field) in items.iter().enumerate() {
        let name = match field["status"].as_str() {
            Some("extracted") => {
                has_value(field, "extracted")?;
                let text = field["value"]
                    .as_str()
                    .filter(|text| {
                        text.len() <= 12285
                            && text.encode_utf16().count() <= 4095
                            && !text.contains('\0')
                    })
                    .ok_or(())?;
                extracted += 1;
                detail("extracted", Some(text), None)
            }
            Some("inferred") if !promoted && matches!(build, "25.1.3.4922" | "26.1.0.5530") => {
                has_value(field, "inferred")?;
                inferred += 1;
                let legacy = match field["method"].as_str() {
                    Some("sampler-label-for-known-build") => false,
                    Some("sampler-default-for-known-build") => true,
                    _ => return Err(()),
                };
                if legacy_inference.is_some_and(|previous| previous != legacy) {
                    return Err(());
                }
                legacy_inference = Some(legacy);
                let expected = if legacy && inferred > 1 {
                    format!("Sampler {inferred}")
                } else {
                    "Sampler".to_owned()
                };
                if field["value"] != expected
                    || field["confidence"] != if inferred == 1 { "high" } else { "medium" }
                {
                    return Err(());
                }
                detail(
                    "inferred",
                    Some(&expected),
                    Some(if inferred == 1 {
                        "High confidence. FL Studio's default Sampler label for this verified build; no channel label was stored."
                    } else if legacy {
                        "Earlier Fruitboard inferred a numbered Sampler label. Analyze this project again to check it with the corrected naming rule."
                    } else {
                        "Medium confidence. Default Sampler label inferred without inventing a numbered name; no channel label was stored."
                    }),
                )
            }
            Some("unavailable") => {
                absent(field)?;
                if field["reason"] != "CHANNEL_NAME_NOT_STORED" || field.get("items").is_some() {
                    return Err(());
                }
                missing += 1;
                detail("unavailable", None, Some("No channel label was stored."))
            }
            _ => return Err(()),
        };
        result.push(Channel {
            position: index + 1,
            name: mark(name, promoted),
            instrument: mark(
                instrument(
                    value.get("channelGeneratorNames"),
                    build,
                    count,
                    index,
                    &plugin_names,
                    promoted,
                )?,
                promoted,
            ),
        });
    }
    match names["status"].as_str() {
        Some("extracted") if inferred == 0 && missing == 0 => {
            if names.get("reason").is_some()
                || names.get("method").is_some()
                || names.get("confidence").is_some()
            {
                return Err(());
            }
        }
        Some("unavailable") if missing > 0 => {
            absent(names)?;
            if names["reason"] != "CHANNEL_NAME_NOT_STORED" {
                return Err(());
            }
        }
        Some("inferred") if inferred > 0 && missing == 0 => {
            let method = match (extracted > 0, legacy_inference) {
                (true, Some(true)) => "mixed-extracted-and-sampler-default",
                (false, Some(true)) => "sampler-default-for-known-build",
                (true, Some(false)) => "mixed-extracted-and-sampler-label",
                (false, Some(false)) => "sampler-label-for-known-build",
                (_, None) => return Err(()),
            };
            let confidence = if extracted > 0 || inferred > 1 {
                "medium"
            } else {
                "high"
            };
            if names["method"] != method
                || names["confidence"] != confidence
                || names.get("reason").is_some()
            {
                return Err(());
            }
        }
        _ => return Err(()),
    }
    // A zero-channel result still validates the optional instrument container.
    if count == 0 {
        mark(
            instrument(
                value.get("channelGeneratorNames"),
                build,
                count,
                0,
                &plugin_names,
                promoted,
            )?,
            promoted,
        );
    }
    Ok(result)
}
fn instrument(
    field: Option<&Value>,
    build: &str,
    count: usize,
    index: usize,
    plugin_names: &std::collections::BTreeSet<&str>,
    promoted: bool,
) -> Result<Detail, ()> {
    let Some(field) = field else {
        return Ok(detail(
            "unsupported",
            None,
            Some("Instrument details were not saved with this result. A new analysis is needed."),
        ));
    };
    if field.get("assumptions").is_some() {
        return Err(());
    }
    if field["status"] == "unsupported" {
        absent(field)?;
        if field.get("items").is_some() {
            return Err(());
        }
        let explanation = match field["reason"].as_str() {
            Some("GENERATOR_NAMES_NOT_ADVERTISED") => {
                "The parser did not advertise instrument details for this result."
            }
            Some("GENERATOR_NAMES_UNVERIFIED_BUILD") if build != "26.1.0.5530" => {
                "Instrument names are not verified for this saved FL Studio build."
            }
            Some("ZERO_CHANNEL_PROJECT_UNVERIFIED") if build == "26.1.0.5530" && count == 0 => {
                "Instrument names are not verified for a project with no channels."
            }
            _ => return Err(()),
        };
        return Ok(detail("unsupported", None, Some(explanation)));
    }
    if build != "26.1.0.5530"
        || count == 0
        || field.get("status").is_some()
        || field.get("value").is_some()
        || field.get("reason").is_some()
    {
        return Err(());
    }
    let items = field["items"]
        .as_array()
        .filter(|v| v.len() == count)
        .ok_or(())?;
    let item = &items[index];
    match item["status"].as_str() {
        Some("extracted") => {
            has_value(item, "extracted")?;
            let name = item["value"]
                .as_str()
                .filter(|name| {
                    !name.is_empty()
                        && name.len() <= 12285
                        && name.encode_utf16().count() <= 4095
                        && !name.contains('\0')
                        && (*name == "3x Osc" || plugin_names.contains(name))
                })
                .ok_or(())?;
            Ok(detail("extracted", Some(name), None))
        }
        Some("inferred") if !promoted => {
            has_value(item, "inferred")?;
            if item["value"] != "Sampler"
                || item["method"] != "sampler-generator-default-for-known-build"
                || item["confidence"] != "high"
            {
                return Err(());
            }
            Ok(detail(
                "inferred",
                Some("Sampler"),
                Some(
                    "High confidence. Built-in Sampler inferred from the verified saved channel type and empty generator class.",
                ),
            ))
        }
        Some("unsupported") => {
            absent(item)?;
            if item.get("items").is_some() {
                return Err(());
            }
            let explanation = match item["reason"].as_str() {
                Some("GENERATOR_NAMES_UNVERIFIED_BUILD") if promoted => {
                    "Instrument names are not verified for this saved FL Studio build."
                }
                Some("GENERATOR_CLASS_UNVERIFIED") => {
                    "This instrument class is not verified. The channel label does not identify its plugin."
                }
                Some("GENERATOR_NAME_ENCODING_UNVERIFIED") => {
                    "The saved instrument name encoding is not verified."
                }
                Some("MULTIPLE_GENERATOR_EVENTS_UNVERIFIED") => {
                    "Multiple saved instrument records prevent a verified instrument name."
                }
                _ => return Err(()),
            };
            Ok(detail("unsupported", None, Some(explanation)))
        }
        _ => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn saved() -> Value {
        json!({
            "channelNames": {
                "status": "extracted",
                "items": [{"status": "extracted", "value": "Kick"}]
            },
            "channelGeneratorNames": {
                "items": [{"status": "extracted", "value": "3x Osc"}]
            }
        })
    }

    fn assert_assumptions_rejected(mut raw: Value, pointer: &str) {
        let (parent, key) = pointer.rsplit_once('/').unwrap();
        raw.pointer_mut(parent).unwrap()[key] = json!(["contradictory"]);
        assert!(
            project(&raw, "26.1.0.5530", 1, false).is_err(),
            "contradictory assumptions were accepted at {pointer}"
        );
    }

    #[test]
    fn rejects_contradictory_assumptions_on_channel_fields_and_items() {
        let saved = saved();
        assert!(project(&saved, "26.1.0.5530", 1, false).is_ok());
        for pointer in [
            "/channelNames/assumptions",
            "/channelNames/items/0/assumptions",
            "/channelGeneratorNames/assumptions",
            "/channelGeneratorNames/items/0/assumptions",
        ] {
            assert_assumptions_rejected(saved.clone(), pointer);
        }

        let missing = json!({
            "channelNames": {
                "status": "unavailable",
                "reason": "CHANNEL_NAME_NOT_STORED",
                "items": [{"status": "unavailable", "reason": "CHANNEL_NAME_NOT_STORED"}]
            },
            "channelGeneratorNames": {
                "items": [{"status": "unsupported", "reason": "GENERATOR_CLASS_UNVERIFIED"}]
            }
        });
        assert!(project(&missing, "26.1.0.5530", 1, false).is_ok());
        for pointer in [
            "/channelNames/assumptions",
            "/channelNames/items/0/assumptions",
            "/channelGeneratorNames/assumptions",
            "/channelGeneratorNames/items/0/assumptions",
        ] {
            assert_assumptions_rejected(missing.clone(), pointer);
        }
    }
}
