//! F24–F38's qualified ordinary subset only. Raw saved values are not MIDI values.
use crate::{Channel, ChannelType, MAX_DETAILED_NOTES_PER_PATTERN, MAX_NOTE_SEQUENCE_BYTES};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub(crate) const COVERAGE: &str = "stored-pattern-note-records";
pub(crate) const UNVERIFIED_BUILD: &str = "PATTERN_NOTE_SEQUENCES_UNVERIFIED_BUILD";
pub(crate) const DETAIL_LIMIT: &str = "PATTERN_NOTE_SEQUENCE_LIMIT_EXCEEDED";
pub(crate) const PPQ_UNVERIFIED: &str = "PATTERN_NOTE_SEQUENCE_PPQ_UNVERIFIED";
pub(crate) const CHANNELS_UNVERIFIED: &str = "PATTERN_NOTE_SEQUENCE_CHANNELS_UNVERIFIED";
pub(crate) const RECORD_UNQUALIFIED: &str = "PATTERN_NOTE_RECORD_UNQUALIFIED";

pub(crate) fn absent(status: &str, reason: &str) -> Value {
    json!({"status":status,"reason":reason,"coverage":COVERAGE})
}

fn exact_object(value: &Value, keys: &[&str]) -> bool {
    value.as_object().is_some_and(|object| {
        object.len() == keys.len() && keys.iter().all(|key| object.contains_key(*key))
    })
}

fn terminal_reason_allowed(status: &str, reason: &str) -> bool {
    matches!(
        (status, reason),
        ("unavailable", "PATTERN_DATA_NOT_STORED")
            | ("unsupported", "PATTERN_NOTE_BINDING_UNVERIFIED")
    )
}

fn count_reason_allowed(status: &str, reason: &str) -> bool {
    matches!(
        (status, reason),
        ("unavailable", "PATTERN_NOTES_NOT_STORED")
            | (
                "unsupported",
                "MULTIPLE_PATTERN_NOTE_PAYLOADS" | "PATTERN_NOTE_LAYOUT_UNVERIFIED"
            )
    )
}

/// Until further genuine-save qualification, accept only the observed raw
/// values. This deliberately does not infer a general key/velocity conversion
/// or support arbitrary timing, articulation or channel layouts.
pub(crate) fn qualified_values(key: u64, start: u64, duration: u64, velocity: u64) -> bool {
    matches!(key, 60 | 62 | 64 | 67)
        && matches!(start, 0 | 24 | 48 | 96)
        && matches!(duration, 24 | 48 | 96)
        && matches!(velocity, 74 | 89 | 128)
}

fn record(data: &[u8], ordinal: usize, channels: &[Channel]) -> Option<Value> {
    let saved_channel = u16::from_le_bytes(data[6..8].try_into().ok()?);
    // Resolve declarations within this save; never use the raw word as an index.
    let index = channels
        .iter()
        .position(|channel| channel.id == saved_channel)?;
    if channels[index].channel_type != ChannelType::Sampler
        || data[4..6] != [0, 64]
        || data[14..21] != [0, 0, 120, 0, 64, 0, 64]
        || data[22..24] != [128, 128]
    {
        return None;
    }
    let start = u32::from_le_bytes(data[0..4].try_into().ok()?);
    let duration = u32::from_le_bytes(data[8..12].try_into().ok()?);
    let key = u16::from_le_bytes(data[12..14].try_into().ok()?);
    let velocity = data[21];
    if !qualified_values(key.into(), start.into(), duration.into(), velocity.into()) {
        return None;
    }
    start.checked_add(duration)?;
    Some(
        json!({"ordinal":ordinal,"channelIndex":index,"savedKey":key,
        "startTick":start,"durationTick":duration,"storedVelocityByte":velocity}),
    )
}

pub(super) fn summary(
    layout_qualified: bool,
    ppq: u16,
    counts: &Value,
    payloads: &BTreeMap<u16, &[u8]>,
    channels: &[Channel],
    detail_limit: bool,
) -> Value {
    if !layout_qualified {
        return absent("unsupported", UNVERIFIED_BUILD);
    }
    if detail_limit {
        return absent("unsupported", DETAIL_LIMIT);
    }
    let items = if exact_object(counts, &["status", "coverage", "value"])
        && counts["status"] == "extracted"
        && counts["coverage"] == COVERAGE
    {
        counts["value"].as_array()
    } else if exact_object(counts, &["status", "reason", "coverage", "items"])
        && matches!(
            counts["status"].as_str(),
            Some("unavailable" | "unsupported")
        )
        && counts["reason"] == "PATTERN_NOTE_COUNTS_INCOMPLETE"
        && counts["coverage"] == COVERAGE
    {
        counts["items"].as_array()
    } else if exact_object(counts, &["status", "reason", "coverage"])
        && counts["coverage"] == COVERAGE
    {
        match (counts["status"].as_str(), counts["reason"].as_str()) {
            (Some(status), Some(reason)) if terminal_reason_allowed(status, reason) => {
                return absent(status, reason);
            }
            _ => return absent("unsupported", DETAIL_LIMIT),
        }
    } else {
        return absent("unsupported", DETAIL_LIMIT);
    };
    let Some(items) = items else {
        return absent("unsupported", DETAIL_LIMIT);
    };
    if ppq != 96 {
        return absent("unsupported", PPQ_UNVERIFIED);
    }
    // Sparse/deleted IDs and more than two channels are not independently
    // qualified. Check the set, while still mapping each declaration explicitly.
    let ids = channels
        .iter()
        .map(|channel| channel.id)
        .collect::<BTreeSet<_>>();
    if !(1..=2).contains(&channels.len()) || ids != (0..channels.len() as u16).collect() {
        return absent("unsupported", CHANNELS_UNVERIFIED);
    }
    if items.is_empty() || items.len() > crate::MAX_PATTERNS {
        return absent("unsupported", DETAIL_LIMIT);
    }
    let mut seen = BTreeSet::new();
    let mut extracted_ids = BTreeSet::new();
    let mut remaining = crate::MAX_DETAILED_NOTES_TOTAL;
    let mut patterns = Vec::with_capacity(items.len());
    for item in items {
        if !exact_object(item, &["patternId", "noteCount"]) {
            return absent("unsupported", DETAIL_LIMIT);
        }
        let Some(id) = item["patternId"]
            .as_u64()
            .and_then(|value| u16::try_from(value).ok())
            .filter(|id| (1..=u16::MAX).contains(id))
        else {
            return absent("unsupported", DETAIL_LIMIT);
        };
        if !seen.insert(id) {
            return absent("unsupported", DETAIL_LIMIT);
        }
        let count = &item["noteCount"];
        let Some(status) = count["status"].as_str() else {
            return absent("unsupported", DETAIL_LIMIT);
        };
        match status {
            "extracted" => {
                if !exact_object(count, &["status", "value"]) {
                    return absent("unsupported", DETAIL_LIMIT);
                }
                let Some(number) = count["value"].as_u64() else {
                    return absent("unsupported", DETAIL_LIMIT);
                };
                extracted_ids.insert(id);
                let shown = number.min(MAX_DETAILED_NOTES_PER_PATTERN as u64) as usize;
                if shown > remaining {
                    patterns.push(json!({
                        "patternId": id,
                        "status": "unsupported",
                        "reason": DETAIL_LIMIT,
                    }));
                    continue;
                }
                if number == 0 {
                    patterns.push(json!({
                        "patternId": id,
                        "status": "unsupported",
                        "reason": RECORD_UNQUALIFIED,
                    }));
                    continue;
                }
                let records = payloads.get(&id).and_then(|payload| {
                    if payload.is_empty() || !payload.len().is_multiple_of(24) {
                        return None;
                    }
                    let chunks = payload.as_chunks::<24>().0;
                    if chunks.len() as u64 != number {
                        return None;
                    }
                    let qualified = chunks[..shown]
                        .iter()
                        .enumerate()
                        .filter_map(|(ordinal, bytes)| record(bytes, ordinal, channels))
                        .collect::<Vec<_>>();
                    (!qualified.is_empty()).then_some(qualified)
                });
                match records {
                    Some(records) => {
                        remaining -= records.len();
                        let mut pattern =
                            json!({"patternId":id,"status":"extracted","records":records});
                        if records.len() < shown {
                            pattern["omittedCount"] = json!(shown - records.len());
                        }
                        patterns.push(pattern);
                    }
                    None => patterns.push(json!({
                        "patternId": id,
                        "status": "unsupported",
                        "reason": RECORD_UNQUALIFIED,
                    })),
                }
            }
            "unavailable" | "unsupported" => {
                if !exact_object(count, &["status", "reason"]) {
                    return absent("unsupported", DETAIL_LIMIT);
                }
                let Some(reason) = count["reason"].as_str() else {
                    return absent("unsupported", DETAIL_LIMIT);
                };
                if !count_reason_allowed(status, reason) {
                    return absent("unsupported", DETAIL_LIMIT);
                }
                patterns.push(json!({
                    "patternId": id,
                    "status": status,
                    "reason": reason,
                }));
            }
            _ => return absent("unsupported", DETAIL_LIMIT),
        }
    }
    if payloads.keys().any(|id| !extracted_ids.contains(id)) {
        return absent("unsupported", DETAIL_LIMIT);
    }
    let mut result = json!({"coverage":COVERAGE,"coordinateSystem":"pattern-local-ticks", "ppq":96,"patterns":patterns});
    if let Ok(bytes) = serde_json::to_vec(&result) {
        reduce_sequence_bytes(
            &mut result,
            bytes.len().saturating_sub(MAX_NOTE_SEQUENCE_BYTES),
        );
    }
    result
}

/// Drop the largest sequences first so smaller patterns survive byte pressure.
pub fn reduce_sequence_bytes(summary: &mut Value, mut excess: usize) {
    if excess == 0 {
        return;
    }
    if let Some(items) = summary.get_mut("patterns").and_then(Value::as_array_mut) {
        let mut candidates: Vec<_> = items
            .iter_mut()
            .filter(|item| item["records"].is_array())
            .collect();
        candidates.sort_by_key(|item| std::cmp::Reverse(item["records"].as_array().unwrap().len()));
        for item in candidates {
            let refused =
                json!({"patternId":item["patternId"],"status":"unsupported","reason":DETAIL_LIMIT});
            let saved = item
                .to_string()
                .len()
                .saturating_sub(refused.to_string().len());
            *item = refused;
            excess = excess.saturating_sub(saved);
            if excess == 0 {
                return;
            }
        }
    }
    *summary = absent("unsupported", DETAIL_LIMIT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GeneratorEvent;
    use crate::automation_counts::Curve;
    use serde_json::json;
    use std::collections::BTreeMap;

    const RECORD: [u8; 24] = [
        0, 0, 0, 0, 0, 64, 0, 0, 48, 0, 0, 0, 60, 0, 0, 0, 120, 0, 64, 0, 64, 89, 128, 128,
    ];

    fn sampler(id: u16) -> Channel {
        Channel {
            id,
            channel_type: ChannelType::Sampler,
            name: None,
            generator_event: GeneratorEvent::Missing,
            sample: None,
            automation_curve: Curve::Missing,
        }
    }

    fn extracted_counts(patterns: Vec<Value>) -> Value {
        json!({"status": "extracted", "coverage": COVERAGE, "value": patterns})
    }

    fn item(id: Value, count: Value) -> Value {
        json!({"patternId": id, "noteCount": count})
    }

    fn extracted_count(value: u64) -> Value {
        json!({"status": "extracted", "value": value})
    }

    fn patterns_result(patterns: Value) -> Value {
        json!({
            "coverage": COVERAGE,
            "coordinateSystem": "pattern-local-ticks",
            "ppq": 96,
            "patterns": patterns,
        })
    }

    #[test]
    fn out_of_range_pattern_id_is_not_truncated() {
        let channels = [sampler(0)];
        let payloads = BTreeMap::from([(0u16, RECORD.as_slice())]);
        let truncated = extracted_counts(vec![item(json!(65_536), extracted_count(1))]);
        assert_eq!(
            summary(true, 96, &truncated, &payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
    }

    #[test]
    fn zero_pattern_id_is_rejected_with_payload_zero() {
        let channels = [sampler(0)];
        let payloads = BTreeMap::from([(0u16, RECORD.as_slice())]);
        let zero = extracted_counts(vec![item(json!(0), extracted_count(1))]);
        assert_eq!(
            summary(true, 96, &zero, &payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
    }

    #[test]
    fn missing_pattern_id_fails_closed_without_panicking() {
        let channels = [sampler(0)];
        let payloads = BTreeMap::from([(0u16, RECORD.as_slice())]);
        let missing = extracted_counts(vec![json!({"noteCount": extracted_count(1)})]);
        assert_eq!(
            summary(true, 96, &missing, &payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
    }

    #[test]
    fn duplicate_empty_and_oversized_pattern_lists_fail_closed() {
        let channels = [sampler(0)];
        let payloads = BTreeMap::from([(1u16, RECORD.as_slice())]);
        let duplicate = extracted_counts(vec![
            item(json!(1), extracted_count(1)),
            item(json!(1), extracted_count(1)),
        ]);
        assert_eq!(
            summary(true, 96, &duplicate, &payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
        let empty = extracted_counts(vec![]);
        assert_eq!(
            summary(true, 96, &empty, &payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
        let oversized = extracted_counts(
            (1..=crate::MAX_PATTERNS + 1)
                .map(|id| {
                    item(
                        json!(id),
                        json!({"status": "unavailable", "reason": "PATTERN_NOTES_NOT_STORED"}),
                    )
                })
                .collect(),
        );
        assert_eq!(
            summary(true, 96, &oversized, &payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
    }

    #[test]
    fn count_payload_mismatch_zero_count_and_misaligned_payload_fail_closed() {
        let channels = [sampler(0)];
        let counts = |value| extracted_counts(vec![item(json!(1), extracted_count(value))]);
        let unsupported = patterns_result(json!([{
            "patternId": 1,
            "status": "unsupported",
            "reason": RECORD_UNQUALIFIED,
        }]));

        let single = BTreeMap::from([(1u16, RECORD.as_slice())]);
        assert_eq!(
            summary(true, 96, &counts(2), &single, &channels, false),
            unsupported
        );

        let two_records = [RECORD, RECORD].concat();
        let two_payloads = BTreeMap::from([(1u16, two_records.as_slice())]);
        assert_eq!(
            summary(true, 96, &counts(1), &two_payloads, &channels, false),
            unsupported
        );

        let mut misaligned = RECORD.to_vec();
        misaligned.push(0);
        let misaligned_payloads = BTreeMap::from([(1u16, misaligned.as_slice())]);
        assert_eq!(
            summary(true, 96, &counts(1), &misaligned_payloads, &channels, false),
            unsupported
        );

        let empty: &[u8] = &[];
        let empty_payloads = BTreeMap::from([(1u16, empty)]);
        assert_eq!(
            summary(true, 96, &counts(0), &empty_payloads, &channels, false),
            unsupported
        );

        let missing_payloads = BTreeMap::new();
        assert_eq!(
            summary(true, 96, &counts(1), &missing_payloads, &channels, false),
            unsupported
        );
    }

    #[test]
    fn malformed_note_count_shapes_and_extra_payloads_fail_closed() {
        let channels = [sampler(0)];
        let payloads = BTreeMap::from([(1u16, RECORD.as_slice())]);
        for malformed in [
            json!({"patternId": 1}),
            item(json!(1), Value::Null),
            item(json!(1), json!({"status": "extracted", "value": "1"})),
            item(json!(1), json!({"status": "extracted"})),
            item(json!(1), json!({"status": "bogus", "reason": "X"})),
            item(json!(1), json!({"status": "unavailable"})),
            item(
                json!(1),
                json!({"status": "extracted", "value": 1, "extra": true}),
            ),
            json!({"patternId": 1, "noteCount": extracted_count(1), "extra": true}),
        ] {
            let counts = extracted_counts(vec![malformed.clone()]);
            assert_eq!(
                summary(true, 96, &counts, &payloads, &channels, false),
                absent("unsupported", DETAIL_LIMIT),
                "{malformed}"
            );
        }
        for malformed_counts in [
            json!({"status": "extracted", "coverage": COVERAGE}),
            json!({"status": "bogus", "reason": "X", "coverage": COVERAGE}),
            json!({"status": "extracted", "coverage": COVERAGE, "value": "not-an-array"}),
            json!({
                "status": "unavailable",
                "reason": "PATTERN_NOTE_COUNTS_INCOMPLETE",
                "coverage": COVERAGE,
                "items": "not-an-array",
            }),
            json!({"status": "extracted", "coverage": "wrong", "value": []}),
        ] {
            assert_eq!(
                summary(true, 96, &malformed_counts, &payloads, &channels, false),
                absent("unsupported", DETAIL_LIMIT),
                "{malformed_counts}"
            );
        }
        let extra_payloads = BTreeMap::from([(1u16, RECORD.as_slice()), (2u16, RECORD.as_slice())]);
        let counts = extracted_counts(vec![item(json!(1), extracted_count(1))]);
        assert_eq!(
            summary(true, 96, &counts, &extra_payloads, &channels, false),
            absent("unsupported", DETAIL_LIMIT)
        );
    }

    #[test]
    fn empty_unknown_and_mismatched_reasons_fail_closed() {
        let channels = [sampler(0)];
        let no_payloads = BTreeMap::new();
        for note_count in [
            json!({"status": "unavailable", "reason": ""}),
            json!({"status": "unavailable", "reason": "UNKNOWN_REASON"}),
            json!({"status": "unavailable", "reason": "PATTERN_NOTE_LAYOUT_UNVERIFIED"}),
            json!({"status": "unsupported", "reason": ""}),
            json!({"status": "unsupported", "reason": "UNKNOWN_REASON"}),
            json!({"status": "unsupported", "reason": "PATTERN_NOTES_NOT_STORED"}),
        ] {
            let counts = extracted_counts(vec![item(json!(1), note_count.clone())]);
            assert_eq!(
                summary(true, 96, &counts, &no_payloads, &channels, false),
                absent("unsupported", DETAIL_LIMIT),
                "{note_count}"
            );
        }
        for terminal in [
            json!({"status": "unavailable", "reason": "", "coverage": COVERAGE}),
            json!({"status": "unavailable", "reason": "UNKNOWN_REASON", "coverage": COVERAGE}),
            json!({
                "status": "unavailable",
                "reason": "PATTERN_NOTE_BINDING_UNVERIFIED",
                "coverage": COVERAGE,
            }),
            json!({"status": "unsupported", "reason": "", "coverage": COVERAGE}),
            json!({"status": "unsupported", "reason": "UNKNOWN_REASON", "coverage": COVERAGE}),
            json!({
                "status": "unsupported",
                "reason": "PATTERN_DATA_NOT_STORED",
                "coverage": COVERAGE,
            }),
        ] {
            assert_eq!(
                summary(true, 96, &terminal, &no_payloads, &channels, false),
                absent("unsupported", DETAIL_LIMIT),
                "{terminal}"
            );
        }
    }

    #[test]
    fn valid_extracted_and_terminal_counts_preserve_existing_shapes() {
        let channels = [sampler(0)];
        let payloads = BTreeMap::from([(1u16, RECORD.as_slice())]);
        let extracted = extracted_counts(vec![item(json!(1), extracted_count(1))]);
        assert_eq!(
            summary(true, 96, &extracted, &payloads, &channels, false),
            patterns_result(json!([{
                "patternId": 1,
                "status": "extracted",
                "records": [{
                    "ordinal": 0,
                    "channelIndex": 0,
                    "savedKey": 60,
                    "startTick": 0,
                    "durationTick": 48,
                    "storedVelocityByte": 89,
                }],
            }]))
        );

        let no_payloads = BTreeMap::new();
        let unavailable = json!({
            "status": "unavailable",
            "reason": "PATTERN_NOTE_COUNTS_INCOMPLETE",
            "coverage": COVERAGE,
            "items": [item(
                json!(1),
                json!({"status": "unavailable", "reason": "PATTERN_NOTES_NOT_STORED"})
            )],
        });
        assert_eq!(
            summary(true, 96, &unavailable, &no_payloads, &channels, false),
            patterns_result(json!([{
                "patternId": 1,
                "status": "unavailable",
                "reason": "PATTERN_NOTES_NOT_STORED",
            }]))
        );

        let unsupported = json!({
            "status": "unsupported",
            "reason": "PATTERN_NOTE_BINDING_UNVERIFIED",
            "coverage": COVERAGE,
        });
        assert_eq!(
            summary(true, 96, &unsupported, &no_payloads, &channels, false),
            absent("unsupported", "PATTERN_NOTE_BINDING_UNVERIFIED")
        );
    }
}
