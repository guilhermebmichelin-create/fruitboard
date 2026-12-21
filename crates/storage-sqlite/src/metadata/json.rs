use super::{MAX_METADATA_JSON_BYTES, Result, StorageError};
use serde::de::{Deserialize, Deserializer, Error, MapAccess, SeqAccess, Visitor};
use serde_json::Value;

/// Decode stored facts before profile selection. A normal Value decoder silently
/// overwrites duplicate keys, potentially discarding evidence of a restricted build.
pub fn decode_metadata_payload(payload: &str) -> Result<Value> {
    if payload.len() > MAX_METADATA_JSON_BYTES {
        return Err(StorageError::InvalidSchema);
    }
    reject_out_of_range_integers(payload)?;
    serde_json::from_str::<UniqueValue>(payload)
        .map(|decoded| decoded.0)
        .map_err(|_| StorageError::InvalidSchema)
}

/// serde_json's default `Value` decoder converts integer tokens that do not fit
/// `u64`/`i64` into lossy `f64` values. Stored metadata keeps integer facts
/// exact or fails closed, so reject those tokens before decoding.
fn reject_out_of_range_integers(payload: &str) -> Result<()> {
    let bytes = payload.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => index = skip_string(bytes, index + 1),
            b'-' | b'0'..=b'9' => {
                let start = index;
                index += 1;
                while index < bytes.len()
                    && matches!(bytes[index], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    index += 1;
                }
                let token = &payload[start..index];
                if !token.bytes().any(|byte| matches!(byte, b'.' | b'e' | b'E'))
                    && integer_out_of_range(token)
                {
                    return Err(StorageError::InvalidSchema);
                }
            }
            _ => index += 1,
        }
    }
    Ok(())
}

fn skip_string(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'"' => return index + 1,
            _ => index += 1,
        }
    }
    bytes.len()
}

fn integer_out_of_range(token: &str) -> bool {
    match token.strip_prefix('-') {
        Some(magnitude) => match magnitude.parse::<u128>() {
            Ok(value) => value > (1_u128 << 63),
            Err(_) => true,
        },
        None => match token.parse::<u128>() {
            Ok(value) => value > u128::from(u64::MAX),
            Err(_) => true,
        },
    }
}

struct UniqueValue(Value);

impl<'de> Deserialize<'de> for UniqueValue {
    fn deserialize<D: Deserializer<'de>>(decoder: D) -> std::result::Result<Self, D::Error> {
        decoder.deserialize_any(UniqueVisitor).map(Self)
    }
}

struct UniqueVisitor;

impl<'de> Visitor<'de> for UniqueVisitor {
    type Value = Value;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("JSON with unique object keys")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> std::result::Result<Value, M::Error> {
        let mut object = serde_json::Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if object.contains_key(&key) {
                return Err(M::Error::custom("duplicate metadata key"));
            }
            object.insert(key, map.next_value::<UniqueValue>()?.0);
        }
        Ok(Value::Object(object))
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> std::result::Result<Value, S::Error> {
        let mut items = Vec::new();
        while let Some(UniqueValue(item)) = seq.next_element()? {
            items.push(item);
        }
        Ok(Value::Array(items))
    }

    fn visit_unit<E>(self) -> std::result::Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_bool<E>(self, value: bool) -> std::result::Result<Value, E> {
        Ok(value.into())
    }

    fn visit_str<E>(self, value: &str) -> std::result::Result<Value, E> {
        Ok(value.into())
    }

    fn visit_i64<E>(self, value: i64) -> std::result::Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> std::result::Result<Value, E> {
        Ok(value.into())
    }

    fn visit_f64<E>(self, value: f64) -> std::result::Result<Value, E> {
        Ok(value.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_out_of_range_integer_tokens_instead_of_coercing_them_to_floats() {
        for payload in [
            r#"{"value":18446744073709551616}"#,
            r#"{"nested":[0,18446744073709551616]}"#,
            r#"{"value":-9223372036854775809}"#,
            r#"{"value":-18446744073709551615}"#,
        ] {
            assert_eq!(
                decode_metadata_payload(payload),
                Err(StorageError::InvalidSchema),
                "{payload}"
            );
        }
    }

    #[test]
    fn integer_range_scan_preserves_exact_boundaries_floats_and_string_contents() {
        let exact = decode_metadata_payload(
            r#"{"max":18446744073709551615,"min":-9223372036854775808,"float":1.5,"exp":1e20}"#,
        )
        .expect("boundary integers and floats remain valid");
        assert_eq!(exact["max"].as_u64(), Some(u64::MAX));
        assert_eq!(exact["min"].as_i64(), Some(i64::MIN));
        assert_eq!(exact["float"].as_f64(), Some(1.5));
        assert_eq!(exact["exp"].as_f64(), Some(1e20));

        for payload in [
            r#"{"text":"18446744073709551616 -9223372036854775809"}"#,
            r#"{"text":"escaped quote \" 18446744073709551616","n":1}"#,
            r#"{"text":"trailing backslash \\","n":18446744073709551615}"#,
        ] {
            assert!(decode_metadata_payload(payload).is_ok(), "{payload}");
        }
        assert_eq!(
            decode_metadata_payload(r#"{"a":1,"a":2}"#),
            Err(StorageError::InvalidSchema)
        );
    }
}
