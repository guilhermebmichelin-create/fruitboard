//! Inert top-level saved plugin references. No plugin state or path is retained.
use crate::{field, le_u32, utf16_text};
use serde_json::{Value, json};

pub(crate) const MAX_PLUGIN_REFERENCES: usize = 1024;

#[derive(Default)]
pub(crate) struct PluginReferences {
    // An empty class may be a Sampler only if its completed channel remains
    // unambiguous; a later type record can invalidate the provisional inference.
    references: Vec<(Value, Option<usize>)>,
    current: Option<(Value, Option<usize>)>,
    wrapper_data_seen: bool,
}

impl PluginReferences {
    pub fn boundary(&mut self) -> Result<(), &'static str> {
        if let Some(reference) = self.current.take() {
            if self.references.len() == MAX_PLUGIN_REFERENCES {
                return Err("PLUGIN_REFERENCE_LIMIT");
            }
            self.references.push(reference);
        }
        self.wrapper_data_seen = false;
        Ok(())
    }

    pub fn name(
        &mut self,
        data: &[u8],
        sampler_channel: Option<usize>,
    ) -> Result<(), &'static str> {
        self.boundary()?;
        let absent = || field("unavailable", Value::Null, Some("PLUGIN_NAME_NOT_STORED"));
        let (class, name, sampler_channel) = match utf16_text(data) {
            Ok(class) if !class.is_empty() && !class.chars().any(unsafe_display_character) => {
                let name = if class == "Fruity Wrapper" {
                    field("unsupported", Value::Null, Some("VST_METADATA_UNSUPPORTED"))
                } else {
                    field("extracted", json!(class), None)
                };
                (field("extracted", json!(class), None), name, None)
            }
            // A class label carrying control/format characters is dropped for
            // this reference only; neighbouring references stay extracted.
            Ok(class) if !class.is_empty() => {
                let invalid = field(
                    "unsupported",
                    Value::Null,
                    Some("PLUGIN_NAME_ENCODING_UNSUPPORTED"),
                );
                (invalid.clone(), invalid, None)
            }
            Ok(_) if sampler_channel.is_some() => (
                absent(),
                json!({"status":"inferred","value":"Sampler","method":"sampler-default-for-known-build","confidence":"high"}),
                sampler_channel,
            ),
            Ok(_) => return Ok(()), // An empty slot is not a used plugin.
            Err(_) => {
                let invalid = field(
                    "unsupported",
                    Value::Null,
                    Some("PLUGIN_NAME_ENCODING_UNSUPPORTED"),
                );
                (invalid.clone(), invalid, None)
            }
        };
        self.current = Some((
            json!({
                "className":class,"name":name,
                "vendor":field("unavailable",Value::Null,Some("PLUGIN_VENDOR_NOT_STORED"))
            }),
            sampler_channel,
        ));
        Ok(())
    }

    pub fn data(&mut self, data: &[u8]) -> Option<&str> {
        let (reference, _) = self.current.as_mut()?;
        if reference["className"]["value"] != "Fruity Wrapper" {
            return None;
        }
        let parsed = if self.wrapper_data_seen {
            Err("MULTIPLE_VST_METADATA_RECORDS")
        } else {
            wrapper_metadata(data)
        };
        self.wrapper_data_seen = true;
        match parsed {
            Ok((name, vendor)) => {
                reference["name"] = name.map_or_else(
                    || field("unavailable", Value::Null, Some("PLUGIN_NAME_NOT_STORED")),
                    |name| field("extracted", json!(name), None),
                );
                reference["vendor"] = vendor.map_or_else(
                    || field("unavailable", Value::Null, Some("PLUGIN_VENDOR_NOT_STORED")),
                    |vendor| field("extracted", json!(vendor), None),
                );
            }
            Err(reason) => {
                reference["name"] = field("unsupported", Value::Null, Some(reason));
                reference["vendor"] = field("unsupported", Value::Null, Some(reason));
            }
        }
        reference["name"]["value"].as_str()
    }

    pub fn into_field(
        mut self,
        valid_sampler_channel: impl Fn(usize) -> bool,
    ) -> Result<Value, &'static str> {
        self.boundary()?;
        let references = self
            .references
            .into_iter()
            .filter_map(|(reference, channel)| {
                channel
                    .is_none_or(&valid_sampler_channel)
                    .then_some(reference)
            })
            .collect::<Vec<_>>();
        Ok(json!({"status":"extracted","value":references,"coverage":"top-level-saved-references"}))
    }
}

// Only name/vendor subrecords are interpreted; state, paths and IDs are skipped
// by checked lengths and are never copied, loaded, logged or included in JSON.
fn wrapper_metadata(data: &[u8]) -> Result<(Option<String>, Option<String>), &'static str> {
    let invalid = "VST_METADATA_UNSUPPORTED";
    if data.len() < 4 || !matches!(le_u32(&data[..4]), 8 | 10 | 12) {
        return Err(invalid);
    }
    let mut cursor = 4_usize;
    let mut records = 0;
    let mut name = None;
    let mut vendor = None;
    while cursor < data.len() {
        records += 1;
        if records > 1024 || data.len() - cursor < 12 {
            return Err(invalid);
        }
        let id = le_u32(&data[cursor..cursor + 4]);
        let length = u64::from_le_bytes(
            data[cursor + 4..cursor + 12]
                .try_into()
                .expect("checked length"),
        );
        cursor += 12;
        let length = usize::try_from(length).map_err(|_| invalid)?;
        let end = cursor
            .checked_add(length)
            .filter(|end| *end <= data.len())
            .ok_or(invalid)?;
        if matches!(id, 54 | 56) {
            let slot = if id == 54 { &mut name } else { &mut vendor };
            if slot.is_some() || length == 0 || length > 4095 * 3 {
                return Err(invalid);
            }
            let value = std::str::from_utf8(&data[cursor..end]).map_err(|_| invalid)?;
            if value.contains('\0')
                || value.encode_utf16().count() > 4095
                || value.chars().any(unsafe_display_character)
            {
                return Err(invalid);
            }
            *slot = Some(value.to_owned());
        }
        cursor = end;
    }
    Ok((name, vendor))
}

// Reject Unicode Cc (control) and Cf (format) characters, plus U+2028/U+2029
// line and paragraph separators. The Cf ranges cover every assigned format
// character in Unicode 17.0.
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

#[cfg(test)]
mod tests {
    use super::PluginReferences;
    use serde_json::json;

    fn utf16z(value: &str) -> Vec<u8> {
        value
            .encode_utf16()
            .chain(std::iter::once(0_u16))
            .flat_map(u16::to_le_bytes)
            .collect()
    }

    const UNICODE_FORMAT_RANGES: &[(u32, u32)] = &[
        (0x00ad, 0x00ad),
        (0x0600, 0x0605),
        (0x061c, 0x061c),
        (0x06dd, 0x06dd),
        (0x070f, 0x070f),
        (0x0890, 0x0891),
        (0x08e2, 0x08e2),
        (0x180e, 0x180e),
        (0x200b, 0x200f),
        (0x202a, 0x202e),
        (0x2060, 0x2064),
        (0x2066, 0x206f),
        (0xfeff, 0xfeff),
        (0xfff9, 0xfffb),
        (0x110bd, 0x110bd),
        (0x110cd, 0x110cd),
        (0x13430, 0x1343f),
        (0x1bca0, 0x1bca3),
        (0x1d173, 0x1d17a),
        (0xe0001, 0xe0001),
        (0xe0020, 0xe007f),
    ];

    fn wrapper_text_records(records: &[(u32, &str)]) -> Vec<u8> {
        let mut data = 8_u32.to_le_bytes().to_vec();
        for (id, value) in records {
            data.extend_from_slice(&id.to_le_bytes());
            data.extend_from_slice(&(value.len() as u64).to_le_bytes());
            data.extend_from_slice(value.as_bytes());
        }
        data
    }

    fn wrapper_text_record(id: u32, value: &str) -> Vec<u8> {
        wrapper_text_records(&[(id, value)])
    }

    fn wrapper_projection(data: &[u8]) -> serde_json::Value {
        let mut references = PluginReferences::default();
        references
            .name(&utf16z("Fruity Wrapper"), None)
            .expect("valid wrapper class");
        references.data(data);
        references
            .into_field(|_| true)
            .expect("single plugin reference")
    }

    #[test]
    fn wrapper_metadata_rejects_display_controls_and_bidi_format_characters() {
        for value in [
            "Plugin\nName",
            "Plugin\u{202e}Name",
            "Plugin\u{2066}Name",
            "Plugin\u{2028}Name",
        ] {
            for (id, field) in [(54, "name"), (56, "vendor")] {
                let mut references = PluginReferences::default();
                references
                    .name(&utf16z("Fruity Wrapper"), None)
                    .expect("valid wrapper class");
                references.data(&wrapper_text_record(id, value));
                let projection = references
                    .into_field(|_| true)
                    .expect("single plugin reference");
                assert_eq!(
                    projection["value"][0][field]["status"], "unsupported",
                    "unsafe {field} value was accepted: {value:?}"
                );
                assert_eq!(
                    projection["value"][0][field]["reason"],
                    "VST_METADATA_UNSUPPORTED"
                );
            }
        }
    }

    #[test]
    fn wrapper_metadata_rejects_soft_hyphen_in_both_fields() {
        for (id, field) in [(54, "name"), (56, "vendor")] {
            let projection = wrapper_projection(&wrapper_text_record(id, "Plugin\u{00ad}Name"));
            assert_eq!(
                projection["value"][0][field]["status"], "unsupported",
                "soft hyphen was accepted in {field}"
            );
            assert_eq!(
                projection["value"][0][field]["reason"],
                "VST_METADATA_UNSUPPORTED"
            );
        }
    }

    #[test]
    fn wrapper_metadata_rejects_every_unicode_format_character_in_both_fields() {
        for &(start, end) in UNICODE_FORMAT_RANGES {
            for code in start..=end {
                let character = char::from_u32(code).expect("valid Unicode scalar value");
                let value = format!("Plugin{character}Name");
                for (id, field) in [(54, "name"), (56, "vendor")] {
                    let projection = wrapper_projection(&wrapper_text_record(id, &value));
                    assert_eq!(
                        projection["value"][0][field]["status"], "unsupported",
                        "U+{code:04X} was accepted in {field}"
                    );
                    assert_eq!(
                        projection["value"][0][field]["reason"],
                        "VST_METADATA_UNSUPPORTED"
                    );
                }
            }
        }
    }

    #[test]
    fn class_names_with_display_controls_are_dropped_per_reference() {
        for value in [
            "Bad\nSynth",
            "Bad\u{202e}Synth",
            "Soft\u{00ad}Hyphen",
            "Tag\u{e0041}Synth",
        ] {
            let mut references = PluginReferences::default();
            references
                .name(&utf16z(value), None)
                .expect("decodable unsafe class");
            references
                .name(&utf16z("Serum 2 — Café"), None)
                .expect("clean class after the unsafe one");
            let projection = references
                .into_field(|_| true)
                .expect("both references retained");
            assert_eq!(
                projection["value"][0]["className"],
                json!({"status":"unsupported","reason":"PLUGIN_NAME_ENCODING_UNSUPPORTED"}),
                "unsafe class was accepted: {value:?}"
            );
            assert_eq!(
                projection["value"][0]["name"],
                json!({"status":"unsupported","reason":"PLUGIN_NAME_ENCODING_UNSUPPORTED"})
            );
            assert_eq!(
                projection["value"][1]["className"],
                json!({"status":"extracted","value":"Serum 2 — Café"}),
                "a neighbouring clean reference must survive an unsafe one"
            );
        }
    }

    #[test]
    fn wrapper_metadata_accepts_clean_wrapper_labels() {
        let name = "Serum 2 — Café";
        let vendor = "Xfer Records / 音";
        let projection = wrapper_projection(&wrapper_text_records(&[(54, name), (56, vendor)]));
        assert_eq!(projection["value"][0]["name"]["status"], "extracted");
        assert_eq!(projection["value"][0]["name"]["value"], name);
        assert_eq!(projection["value"][0]["vendor"]["status"], "extracted");
        assert_eq!(projection["value"][0]["vendor"]["value"], vendor);
    }
}
