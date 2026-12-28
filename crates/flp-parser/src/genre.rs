//! Bounded interpretation of the saved Genre text record (event 206).
//! The value is display text only; nothing is inferred from other fields.
use crate::display_text::{U2065Policy, is_unsafe_display_text};
use crate::{decoded_text, field};
use serde_json::{Value, json};

#[derive(Default)]
pub(crate) struct Genre {
    record: Option<Value>,
}

impl Genre {
    pub fn observe(&mut self, data: &[u8], utf16: bool) {
        let result = if self.record.is_some() {
            field("unsupported", Value::Null, Some("MULTIPLE_GENRE_RECORDS"))
        } else {
            match decoded_text(data, utf16) {
                Err("TEXT_ENCODING_UNVERIFIED") => field(
                    "unsupported",
                    Value::Null,
                    Some("GENRE_ENCODING_UNVERIFIED"),
                ),
                Err(_) => field(
                    "unsupported",
                    Value::Null,
                    Some("GENRE_ENCODING_UNSUPPORTED"),
                ),
                Ok(text) if is_unsafe_display_text(&text, U2065Policy::Allow) => field(
                    "unsupported",
                    Value::Null,
                    Some("GENRE_ENCODING_UNSUPPORTED"),
                ),
                // A present but blank record is a confirmed empty field,
                // distinct from an absent record or an unknown analysis.
                Ok(text) if text.trim().is_empty() => field("extracted", json!(""), None),
                Ok(text) => field("extracted", json!(text), None),
            }
        };
        self.record = Some(result);
    }

    pub fn into_field(self) -> Value {
        self.record
            .unwrap_or_else(|| field("unavailable", Value::Null, Some("GENRE_NOT_STORED")))
    }
}

#[cfg(test)]
mod tests {
    use super::Genre;

    fn utf16le(text: &str) -> Vec<u8> {
        let mut bytes = text.encode_utf16().collect::<Vec<_>>();
        bytes.push(0);
        bytes.iter().flat_map(|unit| unit.to_le_bytes()).collect()
    }

    #[test]
    fn genre_observer_distinguishes_present_blank_absent_and_invalid() {
        let mut present = Genre::default();
        present.observe(&utf16le("Deep House"), true);
        assert_eq!(present.into_field()["value"], "Deep House");

        let mut blank = Genre::default();
        blank.observe(&utf16le("  "), true);
        let blank = blank.into_field();
        assert_eq!(blank["status"], "extracted");
        assert_eq!(blank["value"], "");

        let absent = Genre::default().into_field();
        assert_eq!(absent["status"], "unavailable");
        assert_eq!(absent["reason"], "GENRE_NOT_STORED");

        let mut unverified = Genre::default();
        unverified.observe(&utf16le("House"), false);
        assert_eq!(
            unverified.into_field()["reason"],
            "GENRE_ENCODING_UNVERIFIED"
        );

        let mut malformed = Genre::default();
        malformed.observe(&[1, 2, 3], true);
        assert_eq!(
            malformed.into_field()["reason"],
            "GENRE_ENCODING_UNSUPPORTED"
        );

        let mut duplicate = Genre::default();
        duplicate.observe(&utf16le("House"), true);
        duplicate.observe(&utf16le("House"), true);
        assert_eq!(duplicate.into_field()["reason"], "MULTIPLE_GENRE_RECORDS");
    }
}
