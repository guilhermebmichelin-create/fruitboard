//! Optional, explicitly selected note data. No automatic logging/serialization.
use super::{
    NoteRecordCount, PatternNoteCounts, PatternNoteReason, SavedPatterns, ValidationError,
};
use crate::pattern_note_sequences as grammar;
use serde_json::Value;
use std::io::{self, Write};

#[derive(Clone, Copy)]
pub(super) struct NoteSequenceLimits {
    pub per_pattern: usize,
    pub total: usize,
    pub bytes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteSequenceReason {
    Counts(PatternNoteReason),
    UnverifiedBuild,
    LimitExceeded,
    PpqUnverified,
    ChannelsUnverified,
    RecordUnqualified,
}
impl NoteSequenceReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Counts(reason) => reason.as_str(),
            Self::UnverifiedBuild => grammar::UNVERIFIED_BUILD,
            Self::LimitExceeded => grammar::DETAIL_LIMIT,
            Self::PpqUnverified => grammar::PPQ_UNVERIFIED,
            Self::ChannelsUnverified => grammar::CHANNELS_UNVERIFIED,
            Self::RecordUnqualified => grammar::RECORD_UNQUALIFIED,
        }
    }
}

/// Numeric saved fields only. Neither saved_key nor stored_velocity_byte is
/// advertised as MIDI, and no seconds, pitch names or velocity % are inferred.
pub struct SavedNoteRecord {
    ordinal: u16,
    channel_index: u16,
    saved_key: u16,
    start_tick: u32,
    duration_tick: u32,
    stored_velocity_byte: u8,
}
impl SavedNoteRecord {
    pub fn ordinal(&self) -> u16 {
        self.ordinal
    }
    pub fn channel_index(&self) -> u16 {
        self.channel_index
    }
    pub fn saved_key(&self) -> u16 {
        self.saved_key
    }
    pub fn start_tick(&self) -> u32 {
        self.start_tick
    }
    pub fn duration_tick(&self) -> u32 {
        self.duration_tick
    }
    pub fn stored_velocity_byte(&self) -> u8 {
        self.stored_velocity_byte
    }
}
pub enum NoteSequence {
    Extracted(Vec<SavedNoteRecord>),
    Unavailable,
    Unsupported(NoteSequenceReason),
}
pub struct SavedPatternNoteSequence {
    id: u16,
    sequence: NoteSequence,
    omitted_count: Option<u16>,
}
impl SavedPatternNoteSequence {
    pub fn id(&self) -> u16 {
        self.id
    }
    pub fn omitted_count(&self) -> Option<u16> {
        self.omitted_count
    }
    pub fn sequence(&self) -> &NoteSequence {
        &self.sequence
    }
}
pub enum PatternNoteSequences {
    NotAdvertised,
    Unavailable(NoteSequenceReason),
    Unsupported(NoteSequenceReason),
    /// Pattern-local ticks at the independently qualified 96 PPQ only.
    Entries(Vec<SavedPatternNoteSequence>),
}

/// Revalidate an explicitly selected immutable projection at the current fixed
/// ceilings. An absent field is handled by the caller as an older result. This
/// grants no parser, source, filesystem or display authority.
pub fn validate_stored_pattern_note_sequences(
    value: &Value,
    build: &str,
    patterns: &SavedPatterns,
    counts: &PatternNoteCounts,
    channels: usize,
) -> Result<PatternNoteSequences, ValidationError> {
    if channels > usize::from(crate::MAX_CHANNELS) {
        return Err(ValidationError::InvalidReply);
    }
    validate(
        value,
        Some(NoteSequenceLimits {
            per_pattern: crate::MAX_DETAILED_NOTES_PER_PATTERN,
            total: crate::MAX_DETAILED_NOTES_TOTAL,
            bytes: crate::MAX_NOTE_SEQUENCE_BYTES,
        }),
        build,
        patterns,
        counts,
        channels,
    )
}

fn shape(value: &Value, keys: &[&str]) -> Result<(), ValidationError> {
    let object = value.as_object().ok_or(ValidationError::InvalidReply)?;
    if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

/// Count serialized bytes without mirroring an untrusted value in a temporary
/// buffer. A value over the advertised ceiling stops at the first write that
/// would exceed it.
struct OutputBudget {
    written: usize,
    limit: usize,
    exceeded: bool,
}

impl Write for OutputBudget {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let Some(next) = self.written.checked_add(bytes.len()) else {
            self.exceeded = true;
            return Err(io::Error::other("note sequence output limit"));
        };
        if next > self.limit {
            self.exceeded = true;
            return Err(io::Error::other("note sequence output limit"));
        }
        self.written = next;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn terminal(value: &Value, status: &str, reason: &str) -> Result<(), ValidationError> {
    shape(value, &["status", "reason"])?;
    if value["status"] != status || value["reason"] != reason {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

pub(super) fn validate(
    value: &Value,
    limits: Option<NoteSequenceLimits>,
    build: &str,
    patterns: &SavedPatterns,
    counts: &PatternNoteCounts,
    channels: usize,
) -> Result<PatternNoteSequences, ValidationError> {
    let Some(limits) = limits else {
        return Ok(PatternNoteSequences::NotAdvertised);
    };
    let invalid = ValidationError::InvalidReply;
    let mut budget = OutputBudget {
        written: 0,
        limit: limits.bytes,
        exceeded: false,
    };
    if serde_json::to_writer(&mut budget, value).is_err() {
        return Err(if budget.exceeded {
            ValidationError::LimitExceeded
        } else {
            invalid
        });
    }
    if value["coverage"] != grammar::COVERAGE {
        return Err(invalid);
    }
    if value.get("patterns").is_none() {
        shape(value, &["status", "reason", "coverage"])?;
        let status = value["status"].as_str().ok_or(invalid)?;
        let reason = value["reason"].as_str().ok_or(invalid)?;
        if build != "26.1.0.5530" {
            return if status == "unsupported" && reason == grammar::UNVERIFIED_BUILD {
                Ok(PatternNoteSequences::Unsupported(
                    NoteSequenceReason::UnverifiedBuild,
                ))
            } else {
                Err(invalid)
            };
        }
        let reason = match (status, reason) {
            ("unavailable", "PATTERN_DATA_NOT_STORED")
                if matches!(patterns, SavedPatterns::Unavailable)
                    && matches!(
                        counts,
                        PatternNoteCounts::Unavailable(PatternNoteReason::DataNotStored)
                    ) =>
            {
                return Ok(PatternNoteSequences::Unavailable(
                    NoteSequenceReason::Counts(PatternNoteReason::DataNotStored),
                ));
            }
            ("unsupported", "PATTERN_NOTE_BINDING_UNVERIFIED")
                if matches!(
                    counts,
                    PatternNoteCounts::Unsupported(PatternNoteReason::BindingUnverified)
                ) =>
            {
                NoteSequenceReason::Counts(PatternNoteReason::BindingUnverified)
            }
            ("unsupported", grammar::DETAIL_LIMIT) => NoteSequenceReason::LimitExceeded,
            ("unsupported", grammar::PPQ_UNVERIFIED)
                if matches!(counts, PatternNoteCounts::Entries(_)) =>
            {
                NoteSequenceReason::PpqUnverified
            }
            ("unsupported", grammar::CHANNELS_UNVERIFIED)
                if matches!(counts, PatternNoteCounts::Entries(_)) =>
            {
                NoteSequenceReason::ChannelsUnverified
            }
            _ => return Err(invalid),
        };
        return Ok(PatternNoteSequences::Unsupported(reason));
    }
    shape(value, &["coverage", "coordinateSystem", "ppq", "patterns"])?;
    if build != "26.1.0.5530"
        || value["coordinateSystem"] != "pattern-local-ticks"
        || value["ppq"].as_u64() != Some(96)
        || !(1..=2).contains(&channels)
    {
        return Err(invalid);
    }
    let SavedPatterns::Entries(patterns) = patterns else {
        return Err(invalid);
    };
    let PatternNoteCounts::Entries(counts) = counts else {
        return Err(invalid);
    };
    let items = value["patterns"].as_array().ok_or(invalid)?;
    if items.is_empty() || items.len() != patterns.len() || items.len() != counts.len() {
        return Err(invalid);
    }
    let mut total = 0usize;
    let mut selected = Vec::with_capacity(items.len());
    for ((item, pattern), count) in items.iter().zip(patterns).zip(counts) {
        if item["patternId"].as_u64() != Some(u64::from(pattern.id())) || pattern.id() != count.id()
        {
            return Err(invalid);
        }
        let mut omitted_count = None;
        let sequence = match count.count() {
            NoteRecordCount::Unavailable => {
                shape(item, &["patternId", "status", "reason"])?;
                if item["status"] != "unavailable" || item["reason"] != "PATTERN_NOTES_NOT_STORED" {
                    return Err(invalid);
                }
                NoteSequence::Unavailable
            }
            NoteRecordCount::Unsupported(reason) => {
                shape(item, &["patternId", "status", "reason"])?;
                if item["status"] != "unsupported" || item["reason"] != reason.as_str() {
                    return Err(invalid);
                }
                NoteSequence::Unsupported(NoteSequenceReason::Counts(*reason))
            }
            NoteRecordCount::Extracted(number) => {
                if item["status"] == "unsupported" {
                    shape(item, &["patternId", "status", "reason"])?;
                    let reason = if item["reason"] == grammar::DETAIL_LIMIT {
                        NoteSequenceReason::LimitExceeded
                    } else {
                        NoteSequenceReason::RecordUnqualified
                    };
                    if item["reason"] != reason.as_str() {
                        return Err(invalid);
                    }
                    NoteSequence::Unsupported(reason)
                } else {
                    if let Some(value) = item.get("omittedCount") {
                        shape(item, &["patternId", "status", "records", "omittedCount"])?;
                        omitted_count = Some(
                            value
                                .as_u64()
                                .and_then(|n| u16::try_from(n).ok())
                                .filter(|n| *n > 0)
                                .ok_or(invalid)?,
                        );
                    } else {
                        shape(item, &["patternId", "status", "records"])?;
                    }
                    if item["status"] != "extracted" {
                        return Err(invalid);
                    }
                    let records = item["records"].as_array().ok_or(invalid)?;
                    total += records.len();
                    if total > limits.total {
                        return Err(ValidationError::LimitExceeded);
                    }
                    let preview = (*number as usize).min(limits.per_pattern);
                    if records.is_empty()
                        || records.len() + usize::from(omitted_count.unwrap_or(0)) != preview
                    {
                        return Err(invalid);
                    }
                    let mut previous = None;
                    let records = records
                        .iter()
                        .map(|note| {
                            shape(
                                note,
                                &[
                                    "ordinal",
                                    "channelIndex",
                                    "savedKey",
                                    "startTick",
                                    "durationTick",
                                    "storedVelocityByte",
                                ],
                            )?;
                            let integer = |key: &str| note[key].as_u64().ok_or(invalid);
                            let channel = integer("channelIndex")?;
                            let key = integer("savedKey")?;
                            let start = integer("startTick")?;
                            let duration = integer("durationTick")?;
                            let velocity = integer("storedVelocityByte")?;
                            let ordinal = integer("ordinal")?;
                            if ordinal >= preview as u64
                                || previous
                                    .replace(ordinal)
                                    .is_some_and(|last| last >= ordinal)
                                || channel >= channels as u64
                                || !grammar::qualified_values(key, start, duration, velocity)
                                || start
                                    .checked_add(duration)
                                    .is_none_or(|end| end > u32::MAX.into())
                            {
                                return Err(invalid);
                            }
                            Ok(SavedNoteRecord {
                                ordinal: ordinal as u16,
                                channel_index: channel as u16,
                                saved_key: key as u16,
                                start_tick: start as u32,
                                duration_tick: duration as u32,
                                stored_velocity_byte: velocity as u8,
                            })
                        })
                        .collect::<Result<Vec<_>, ValidationError>>()?;
                    NoteSequence::Extracted(records)
                }
            }
        };
        selected.push(SavedPatternNoteSequence {
            id: pattern.id(),
            omitted_count,
            sequence,
        });
    }
    Ok(PatternNoteSequences::Entries(selected))
}
