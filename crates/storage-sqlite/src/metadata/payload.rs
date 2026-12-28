//! Explicit private projection for local persistence; no automatic metadata
//! Debug/Serialize and no raw parser extensions or diagnostics are retained.
use super::MAX_METADATA_JSON_BYTES;
use crate::{Result, StorageError};
use fruitboard_flp_parser::promotion;
use fruitboard_flp_parser::validation::*;
use serde::Serialize;
use serde_json::{Value, json};
use std::io::{self, Write};

struct BoundedJson(Vec<u8>);
impl Write for BoundedJson {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.0.len().saturating_add(bytes.len()) > MAX_METADATA_JSON_BYTES {
            return Err(io::Error::other("metadata projection limit"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub(super) fn check_reply_size(value: &Value) -> Result<()> {
    serde_json::to_writer(BoundedJson(Vec::new()), value).map_err(|_| StorageError::InvalidSchema)
}

fn missing(reason: MissingReason) -> &'static str {
    match reason {
        MissingReason::BaseTempoAbsent => "BASE_TEMPO_ABSENT",
        MissingReason::ChannelNameNotStored => "CHANNEL_NAME_NOT_STORED",
        MissingReason::SampleReferenceNotStored => "SAMPLE_REFERENCE_NOT_STORED",
    }
}
fn inference(method: NameInference) -> &'static str {
    match method {
        NameInference::SamplerLabelForKnownBuild => "sampler-label-for-known-build",
        NameInference::MixedExtractedAndSamplerLabel => "mixed-extracted-and-sampler-label",
    }
}
fn confidence(value: Confidence) -> &'static str {
    match value {
        Confidence::High => "high",
        Confidence::Medium => "medium",
    }
}
fn project_reason(reason: ProjectReason) -> &'static str {
    match reason {
        ProjectReason::FieldNotInProfile => "FIELD_NOT_IN_PROFILE",
        ProjectReason::ProjectInfoNotStored => "PROJECT_INFO_NOT_STORED",
        ProjectReason::ProjectInfoLayoutUnsupported => "PROJECT_INFO_LAYOUT_UNSUPPORTED",
        ProjectReason::MultipleProjectInfoRecords => "MULTIPLE_PROJECT_INFO_RECORDS",
        ProjectReason::ProjectCreationDateInvalid => "PROJECT_CREATION_DATE_INVALID",
        ProjectReason::ProjectTimeSpentInvalid => "PROJECT_TIME_SPENT_INVALID",
        ProjectReason::FilesystemCreationTimeUnavailable => "FILESYSTEM_CREATION_TIME_UNAVAILABLE",
        ProjectReason::PluginNameNotStored => "PLUGIN_NAME_NOT_STORED",
        ProjectReason::PluginVendorNotStored => "PLUGIN_VENDOR_NOT_STORED",
        ProjectReason::PluginNameEncodingUnsupported => "PLUGIN_NAME_ENCODING_UNSUPPORTED",
        ProjectReason::VstMetadataUnsupported => "VST_METADATA_UNSUPPORTED",
        ProjectReason::MultipleVstMetadataRecords => "MULTIPLE_VST_METADATA_RECORDS",
        ProjectReason::PlaylistClipsUnverifiedBuild => "PLAYLIST_CLIPS_UNVERIFIED_BUILD",
        ProjectReason::MultipleArrangementsUnverified => "MULTIPLE_ARRANGEMENTS_UNVERIFIED",
        ProjectReason::PlaylistDataNotStored => "PLAYLIST_DATA_NOT_STORED",
        ProjectReason::PlaylistClipLayoutUnverified => "PLAYLIST_CLIP_LAYOUT_UNVERIFIED",
        ProjectReason::PlaylistClipLimit => "PLAYLIST_CLIP_LIMIT",
        ProjectReason::PlaylistClipKindUnverified => "PLAYLIST_CLIP_KIND_UNVERIFIED",
        ProjectReason::PlaylistPatternReferenceUnverified => {
            "PLAYLIST_PATTERN_REFERENCE_UNVERIFIED"
        }
        ProjectReason::ZeroLengthPlaylistClipUnverified => "ZERO_LENGTH_PLAYLIST_CLIP_UNVERIFIED",
        ProjectReason::PlaylistPositionOverflow => "PLAYLIST_POSITION_OVERFLOW",
        ProjectReason::NoPlaylistPatternClips => "NO_PLAYLIST_PATTERN_CLIPS",
        ProjectReason::PpqUnverified => "PPQ_UNVERIFIED",
        ProjectReason::MeterUnverified => "METER_UNVERIFIED",
        ProjectReason::BaseTempoAbsent => "BASE_TEMPO_ABSENT",
        ProjectReason::GenreNotStored => "GENRE_NOT_STORED",
        ProjectReason::GenreEncodingUnverified => "GENRE_ENCODING_UNVERIFIED",
        ProjectReason::GenreEncodingUnsupported => "GENRE_ENCODING_UNSUPPORTED",
        ProjectReason::MultipleGenreRecords => "MULTIPLE_GENRE_RECORDS",
    }
}
fn field<T: Serialize>(field: &Field<T>) -> Value {
    match field {
        Field::Extracted(value) => json!({"status":"extracted","value":value}),
        Field::Unavailable(reason) => json!({"status":"unavailable","reason":missing(*reason)}),
    }
}
fn text(field: &TextField) -> Value {
    match field {
        TextField::Extracted(value) => json!({"status":"extracted","value":value}),
        TextField::Inferred {
            value,
            method,
            confidence: level,
        } => {
            json!({"status":"inferred","value":value,"method":inference(*method),"confidence":confidence(*level)})
        }
        TextField::Unavailable(reason) => json!({"status":"unavailable","reason":missing(*reason)}),
    }
}
fn list(list: &TextList) -> Value {
    let mut value = match list.status() {
        ListStatus::Extracted => json!({"status":"extracted"}),
        ListStatus::Inferred {
            method,
            confidence: level,
        } => json!({"status":"inferred","method":inference(method),"confidence":confidence(level)}),
        ListStatus::Unavailable(reason) => json!({"status":"unavailable","reason":missing(reason)}),
    };
    value["items"] = Value::Array(list.entries().iter().map(text).collect());
    value
}
fn project<T: Serialize>(field: &ProjectField<T>) -> Value {
    match field {
        ProjectField::Extracted(value) => json!({"status":"extracted","value":value}),
        ProjectField::Unavailable(reason) => {
            json!({"status":"unavailable","reason":project_reason(*reason)})
        }
        ProjectField::Unsupported(reason) => {
            json!({"status":"unsupported","reason":project_reason(*reason)})
        }
        ProjectField::Inferred { value, method } => {
            let (method, confidence, assumptions) = match method {
                ProjectInference::SamplerDefault => {
                    ("sampler-default-for-known-build", "high", None)
                }
                ProjectInference::ConstantBaseTempo => (
                    "constant-base-tempo-over-pattern-clips",
                    "low",
                    Some([
                        "tempo remains at base BPM",
                        "only verified pattern clips define span",
                    ]),
                ),
                ProjectInference::VerifiedMeter => {
                    ("pattern-clip-span-at-verified-meter", "low", None)
                }
            };
            let mut result =
                json!({"status":"inferred","value":value,"method":method,"confidence":confidence});
            if let Some(assumptions) = assumptions {
                result["assumptions"] = json!(assumptions);
            }
            result
        }
    }
}

pub(super) fn encode(metadata: &ValidatedProjectMetadata) -> Result<String> {
    let initial = metadata.initial();
    let plugins: Vec<Value> = metadata.plugins().iter().map(|plugin| json!({
        "className":project(plugin.class_name()), "name":project(plugin.name()), "vendor":project(plugin.vendor()),
    })).collect();
    let diagnostics: Vec<&str> = initial
        .diagnostics()
        .iter()
        .map(|diagnostic| match diagnostic {
            Diagnostic::UnsupportedEvent255 => "UNSUPPORTED_EVENT_255",
        })
        .collect();
    let mut value = json!({
        "projectionVersion":1,
        "contentSha256":initial.content_sha256(),
        "savedVersion":initial.saved_version(),
        "baseTempoBpm":field(initial.base_tempo_bpm()),
        "channelCount":initial.channel_count(),
        "channelNames":list(initial.channel_names()),
        "channelGeneratorNames":generators(metadata.channel_generators()),
        "patterns":patterns(metadata.patterns()),
        "patternNoteCounts":pattern_notes(metadata.pattern_note_counts()),
        "mixerInserts":mixer_inserts(metadata.mixer_inserts()),
        "sampleReferences":list(initial.sample_references()),
        "genre":project(metadata.genre()),
        "projectCreatedLocal":project(metadata.project_created_local()),
        "flStudioTimeSpentMs":project(metadata.fl_studio_time_spent_ms()),
        "filesystemCreatedAtMs":project(metadata.filesystem_created_at_ms()),
        "pluginReferences":{"coverage":"top-level-saved-references","items":plugins},
        "playlistPatternEndTick":project(metadata.arrangement_end_tick()),
        "playlistPatternSpanBars":project(metadata.arrangement_span_bars()),
        "playlistPatternNominalSeconds":project(metadata.arrangement_estimated_seconds()),
        "diagnostics":diagnostics,
    });
    // Provenance travels only with promoted snapshots. Verified snapshots
    // keep byte-identical payloads: the key is absent, never "verified".
    match initial.provenance() {
        SnapshotProvenance::Verified => {}
        SnapshotProvenance::UnverifiedPartial { era } => {
            value["provenance"] = json!({
                "state":"unverified-partial",
                "savedEra":era.name(),
                "warning":era.warning(),
                "profileBuild":era.profile_build(),
            });
        }
        SnapshotProvenance::PromotedProfile(profile) => {
            let build = (*profile)
                .admitted_build(initial.saved_version())
                .ok_or(StorageError::InvalidSchema)?;
            value["provenance"] = json!({
                "state":"promoted-profile",
                "contract":profile.contract(),
                "profileId":profile.id(),
                "profileVersion":profile.version(),
                "savedEra":profile.era(),
                "profileBuild":build,
            });
        }
    }
    // Descriptor absence is an older/not-selected result, never an empty
    // sequence. Only full-validation accessors can supply retained records.
    if let Some(sequences) = note_sequences(metadata.pattern_note_sequences()) {
        value["patternNoteSequences"] = sequences;
    }
    if let Some(counts) = automation_counts(metadata.automation_counts()) {
        value["automationCounts"] = counts;
    }
    if let Some(details) = automation_details(metadata.automation_details()) {
        value["automationDetails"] = details;
    }
    let mut writer = BoundedJson(Vec::new());
    serde_json::to_writer(&mut writer, &value).map_err(|_| StorageError::InvalidSchema)?;
    String::from_utf8(writer.0).map_err(|_| StorageError::InvalidSchema)
}

fn automation_counts(value: SavedAutomationCounts) -> Option<Value> {
    Some(match value {
        SavedAutomationCounts::NotAdvertised => return None,
        SavedAutomationCounts::UnverifiedBuild => {
            json!({"status":"unavailable","reason":"AUTOMATION_COUNTS_UNVERIFIED_BUILD"})
        }
        SavedAutomationCounts::UnverifiedLayout => {
            json!({"status":"unavailable","reason":"AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"})
        }
        SavedAutomationCounts::Extracted {
            object_count,
            point_count,
        } => {
            json!({"status":"extracted","value":{"objectCount":object_count,"pointCount":point_count}})
        }
    })
}

fn automation_details(value: &SavedAutomationDetails) -> Option<Value> {
    let coverage = "stored-native-automation-clips";
    Some(match value {
        SavedAutomationDetails::NotAdvertised => return None,
        SavedAutomationDetails::UnverifiedBuild => {
            json!({"status":"unavailable","reason":"AUTOMATION_DETAILS_UNVERIFIED_BUILD","coverage":coverage})
        }
        SavedAutomationDetails::UnverifiedLayout => {
            json!({"status":"unavailable","reason":"AUTOMATION_DETAILS_UNVERIFIED_LAYOUT","coverage":coverage})
        }
        SavedAutomationDetails::Extracted(items) => {
            let items: Vec<Value> = items
                .iter()
                .map(|item| {
                    json!({
                        "clipIndex": item.clip_index(),
                        "clipLabel": match item.clip_label() {
                            SavedAutomationClipLabel::Extracted(name) => {
                                json!({"status":"extracted","value":name})
                            }
                            SavedAutomationClipLabel::Unavailable => {
                                json!({"status":"unavailable","reason":"AUTOMATION_TARGET_NOT_STORED"})
                            }
                            SavedAutomationClipLabel::Unsupported => {
                                json!({"status":"unsupported","reason":"AUTOMATION_TARGET_LABEL_UNSAFE"})
                            }
                        },
                        "targetBinding": {"status":"unsupported","reason":"AUTOMATION_TARGET_BINDING_UNVERIFIED"},
                        "curve": {"status":"extracted","value":{"pointCount":item.point_count()}},
                        "placements": {"status":"unsupported","reason":"AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED"},
                    })
                })
                .collect();
            json!({"status":"extracted","coverage":coverage,"value":items})
        }
    })
}

pub(super) fn validate_automation_details(value: &Value, parser_schema_version: u64) -> Result<()> {
    let Some(details) = value.get("automationDetails") else {
        return Ok(());
    };
    // The automationDetails contract is tied to one exact saved build. The
    // provenance profileBuild is only an era representative and cannot
    // authorize extracted details for a different savedVersion.
    let build = value["savedVersion"]
        .as_str()
        .ok_or(StorageError::InvalidSchema)?;
    let channels = value["channelCount"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .ok_or(StorageError::InvalidSchema)?;
    validate_stored_automation_details_for_schema(
        Some(details),
        build,
        channels,
        parser_schema_version,
    )
    .map_err(|_| StorageError::InvalidSchema)?;
    Ok(())
}

pub(super) fn validate_automation_counts(value: &Value) -> Result<()> {
    let Some(counts) = value.get("automationCounts") else {
        return Ok(());
    };
    let build = effective_build(value)?;
    let channels = value["channelCount"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .ok_or(StorageError::InvalidSchema)?;
    validate_stored_automation_counts(Some(counts), build, channels)
        .map_err(|_| StorageError::InvalidSchema)?;
    Ok(())
}

pub(super) fn validate_automation_totals(value: &Value) -> Result<()> {
    let (Some(counts), Some(details)) = (
        value.get("automationCounts"),
        value.get("automationDetails"),
    ) else {
        return Ok(());
    };
    if counts["status"] != "extracted" || details["status"] != "extracted" {
        return Ok(());
    }

    let count_value = &counts["value"];
    let object_count = count_value["objectCount"]
        .as_u64()
        .ok_or(StorageError::InvalidSchema)?;
    let point_count = count_value["pointCount"]
        .as_u64()
        .ok_or(StorageError::InvalidSchema)?;
    let items = details["value"]
        .as_array()
        .ok_or(StorageError::InvalidSchema)?;
    let detail_object_count =
        u64::try_from(items.len()).map_err(|_| StorageError::InvalidSchema)?;
    let detail_point_count = items
        .iter()
        .try_fold(0_u64, |sum, detail| {
            sum.checked_add(detail["curve"]["value"]["pointCount"].as_u64()?)
        })
        .ok_or(StorageError::InvalidSchema)?;
    if object_count != detail_object_count || point_count != detail_point_count {
        return Err(StorageError::InvalidSchema);
    }
    Ok(())
}

/// Representative profile build for a promoted snapshot, if any. Verified
/// snapshots predate the key and keep the actual saved version. The shape
/// mirrors the display projection; a malformed signal is never a verified
/// build in disguise.
pub(super) fn promotion_profile(value: &Value) -> Result<Option<&'static str>> {
    let invalid = || StorageError::InvalidSchema;
    let Some(provenance) = value.get("provenance") else {
        return if value["savedVersion"] == promotion::FL21_BUILD {
            Err(invalid())
        } else {
            Ok(None)
        };
    };
    let object = provenance.as_object().ok_or_else(invalid)?;
    let version = value["savedVersion"].as_str().ok_or_else(invalid)?;
    match provenance["state"].as_str() {
        Some("unverified-partial") => {
            if object.len() != 4
                || !object.contains_key("savedEra")
                || !object.contains_key("warning")
                || !object.contains_key("profileBuild")
                || provenance["warning"] != "UNVERIFIED_SAVED_BUILD"
            {
                return Err(invalid());
            }
            let era = provenance["savedEra"].as_str().ok_or_else(invalid)?;
            let profile = provenance["profileBuild"].as_str().ok_or_else(invalid)?;
            let expected = match era {
                "FL2024_TO_2025" => "25.1.3.4922",
                "FL2026" => "26.1.0.5530",
                _ => return Err(invalid()),
            };
            if profile != expected {
                return Err(invalid());
            }
            // The era must match the saved version; the warning alone is not proof.
            if fruitboard_flp_parser::era::Era::from_version(version).name() != era {
                return Err(invalid());
            }
            Ok(Some(expected))
        }
        Some("promoted-profile") => {
            if object.len() != 6
                || !object.contains_key("contract")
                || !object.contains_key("profileId")
                || !object.contains_key("profileVersion")
                || !object.contains_key("savedEra")
                || !object.contains_key("profileBuild")
                || provenance["contract"] != promotion::CONTRACT_VERSION
            {
                return Err(invalid());
            }
            let id = provenance["profileId"].as_str().ok_or_else(invalid)?;
            let profile_version = provenance["profileVersion"].as_u64().ok_or_else(invalid)?;
            let era = provenance["savedEra"].as_str().ok_or_else(invalid)?;
            let build = provenance["profileBuild"].as_str().ok_or_else(invalid)?;
            let profile = promotion::profile(id, profile_version, build).ok_or_else(invalid)?;
            if profile.era() != era
                || build != version
                || fruitboard_flp_parser::era::Era::from_version(version).name() != profile.era()
            {
                return Err(invalid());
            }
            Ok(Some(profile.admitted_build(version).ok_or_else(invalid)?))
        }
        _ => Err(invalid()),
    }
}

const PROJECTION_FIELDS: &[&str] = &[
    "projectionVersion",
    "contentSha256",
    "savedVersion",
    "baseTempoBpm",
    "channelCount",
    "channelNames",
    "channelGeneratorNames",
    "patterns",
    "patternNoteCounts",
    "mixerInserts",
    "sampleReferences",
    "genre",
    "projectCreatedLocal",
    "flStudioTimeSpentMs",
    "filesystemCreatedAtMs",
    "pluginReferences",
    "playlistPatternEndTick",
    "playlistPatternSpanBars",
    "playlistPatternNominalSeconds",
    "diagnostics",
    "provenance",
    "patternNoteSequences",
    "automationCounts",
    "automationDetails",
];

/// Persisted projections are a closed local vocabulary. Unknown top-level
/// fields could carry parser extensions that the writer never approved.
pub(super) fn validate_provenance(value: &Value) -> Result<()> {
    let object = value.as_object().ok_or(StorageError::InvalidSchema)?;
    if object
        .keys()
        .any(|key| !PROJECTION_FIELDS.contains(&key.as_str()))
    {
        return Err(StorageError::InvalidSchema);
    }
    promotion_profile(value).map(|_| ())
}

/// Stored FL21 projections must retain the same five-field scope as parser
/// validation. The writer records unsupported placeholders for other known
/// fields, but a corrupted row may never turn one of those fields into saved
/// data or add an unrecognized payload extension.
pub(super) fn validate_promoted_profile_scope(value: &Value) -> Result<()> {
    let invalid = || StorageError::InvalidSchema;
    if value["provenance"]["state"] != "promoted-profile" {
        return Ok(());
    }

    let build = promotion_profile(value)?.ok_or_else(invalid)?;
    let provenance = &value["provenance"];
    let profile_id = provenance["profileId"].as_str().ok_or_else(invalid)?;
    let profile_version = provenance["profileVersion"].as_u64().ok_or_else(invalid)?;
    let profile = promotion::profile(profile_id, profile_version, build).ok_or_else(invalid)?;
    let shared_keys = ["projectionVersion", "contentSha256", "provenance"];
    let known_unqualified_keys = [
        "genre",
        "channelGeneratorNames",
        "patterns",
        "patternNoteCounts",
        "patternNoteSequences",
        "mixerInserts",
        "projectCreatedLocal",
        "flStudioTimeSpentMs",
        "filesystemCreatedAtMs",
        "playlistPatternEndTick",
        "playlistPatternSpanBars",
        "playlistPatternNominalSeconds",
        "automationCounts",
        "automationDetails",
        "pluginReferences",
        "diagnostics",
    ];

    for (key, field) in value.as_object().ok_or_else(invalid)? {
        if profile.fields().contains(&key.as_str()) || shared_keys.contains(&key.as_str()) {
            continue;
        }
        if !known_unqualified_keys.contains(&key.as_str()) {
            return Err(invalid());
        }
        let valueless = match key.as_str() {
            "pluginReferences" => field.as_object().is_some_and(|object| {
                object.len() == 2
                    && field["coverage"] == "top-level-saved-references"
                    && field["items"].as_array().is_some_and(Vec::is_empty)
            }),
            "diagnostics" => field.as_array().is_some_and(|codes| {
                codes.len() <= 1024 && codes.iter().all(|code| code == "UNSUPPORTED_EVENT_255")
            }),
            "mixerInserts" if field.get("count").is_some() => {
                field.as_object().is_some_and(|object| object.len() == 2)
                    && valueless_status(&field["count"])
                    && valueless_status(&field["names"])
            }
            _ => valueless_status(field),
        };
        if !valueless {
            return Err(invalid());
        }
    }
    Ok(())
}

fn valueless_status(value: &Value) -> bool {
    value.as_object().is_some_and(|object| {
        matches!(
            value["status"].as_str(),
            Some("unsupported" | "unavailable")
        ) && value["reason"].as_str().is_some()
            && object.iter().all(|(key, field)| match key.as_str() {
                "status" | "reason" => true,
                "coverage" => matches!(
                    field.as_str(),
                    Some(
                        "explicit-saved-mixer-insert-records"
                            | "stored-pattern-note-records"
                            | "stored-native-automation-clips"
                    )
                ),
                _ => false,
            })
    })
}

fn effective_build(value: &Value) -> Result<&str> {
    if let Some(profile) = promotion_profile(value)? {
        return Ok(profile);
    }
    value["savedVersion"]
        .as_str()
        .ok_or(StorageError::InvalidSchema)
}

fn note_sequences(value: &PatternNoteSequences) -> Option<Value> {
    let coverage = "stored-pattern-note-records";
    Some(match value {
        PatternNoteSequences::NotAdvertised => return None,
        PatternNoteSequences::Unavailable(reason) => {
            json!({"status":"unavailable","reason":reason.as_str(),"coverage":coverage})
        }
        PatternNoteSequences::Unsupported(reason) => {
            json!({"status":"unsupported","reason":reason.as_str(),"coverage":coverage})
        }
        PatternNoteSequences::Entries(items) => {
            let patterns: Vec<Value> = items.iter().map(|item| match item.sequence() {
                NoteSequence::Extracted(records) => {
                    let records: Vec<Value> = records.iter().map(|note| json!({
                        "ordinal":note.ordinal(), "channelIndex":note.channel_index(),
                        "savedKey":note.saved_key(), "startTick":note.start_tick(),
                        "durationTick":note.duration_tick(),
                        "storedVelocityByte":note.stored_velocity_byte(),
                    })).collect();
                    let mut pattern = json!({"patternId":item.id(),"status":"extracted","records":records});
                    if let Some(count) = item.omitted_count() {
                        pattern["omittedCount"] = json!(count);
                    }
                    pattern
                }
                NoteSequence::Unavailable => {
                    json!({"patternId":item.id(),"status":"unavailable","reason":"PATTERN_NOTES_NOT_STORED"})
                }
                NoteSequence::Unsupported(reason) => {
                    json!({"patternId":item.id(),"status":"unsupported","reason":reason.as_str()})
                }
            }).collect();
            json!({"coverage":coverage,"coordinateSystem":"pattern-local-ticks","ppq":96,"patterns":patterns})
        }
    })
}

/// Old projections can omit the extension. A present malformed extension must
/// fail both historical and current reads, never masquerade as an older result.
pub(super) fn validate_sequences(value: &Value) -> Result<()> {
    let Some(sequences) = value.get("patternNoteSequences") else {
        return Ok(());
    };
    let invalid = || StorageError::InvalidSchema;
    let build = effective_build(value)?;
    let channels = value["channelCount"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(invalid)?;
    let patterns = validate_stored_patterns(&value["patterns"], build).map_err(|_| invalid())?;
    let counts = validate_stored_pattern_note_counts(&value["patternNoteCounts"], build, &patterns)
        .map_err(|_| invalid())?;
    validate_stored_pattern_note_sequences(sequences, build, &patterns, &counts, channels)
        .map_err(|_| invalid())?;
    Ok(())
}

fn mixer_inserts(value: &SavedMixerInserts) -> Value {
    let coverage = "explicit-saved-mixer-insert-records";
    match value {
        SavedMixerInserts::NotAdvertised => {
            json!({"status":"unsupported","reason":"MIXER_INSERTS_NOT_ADVERTISED"})
        }
        SavedMixerInserts::Unavailable(reason) | SavedMixerInserts::Unsupported(reason) => {
            let status = if matches!(value, SavedMixerInserts::Unavailable(_)) {
                "unavailable"
            } else {
                "unsupported"
            };
            let field = json!({"status":status,"reason":reason.as_str(),"coverage":coverage});
            json!({"count":field,"names":field})
        }
        SavedMixerInserts::Entries(items) => {
            let mut missing = false;
            let entries: Vec<Value> = items
                .iter()
                .map(|item| {
                    let name = match item.name() {
                        MixerInsertName::Extracted(name) => {
                            json!({"status":"extracted","value":name})
                        }
                        MixerInsertName::Unavailable => {
                            missing = true;
                            json!({"status":"unavailable","reason":"MIXER_INSERT_NAME_NOT_STORED"})
                        }
                    };
                    json!({"savedInsertId":item.id(),"name":name})
                })
                .collect();
            let names = if missing {
                json!({"status":"unavailable","reason":"MIXER_INSERT_NAMES_INCOMPLETE","coverage":coverage,"items":entries})
            } else {
                json!({"status":"extracted","coverage":coverage,"value":entries})
            };
            json!({"count":{"status":"extracted","coverage":coverage,"value":items.len()},"names":names})
        }
    }
}

fn pattern_notes(value: &PatternNoteCounts) -> Value {
    let coverage = "stored-pattern-note-records";
    match value {
        PatternNoteCounts::NotAdvertised => {
            json!({"status":"unsupported","reason":"PATTERN_NOTES_NOT_ADVERTISED","coverage":coverage})
        }
        PatternNoteCounts::Unavailable(reason) => {
            json!({"status":"unavailable","reason":reason.as_str(),"coverage":coverage})
        }
        PatternNoteCounts::Unsupported(reason) => {
            json!({"status":"unsupported","reason":reason.as_str(),"coverage":coverage})
        }
        PatternNoteCounts::Entries(items) => {
            let mut missing = false;
            let mut unsupported = false;
            let entries: Vec<Value> = items
                .iter()
                .map(|item| {
                    let count = match item.count() {
                        NoteRecordCount::Extracted(count) => {
                            json!({"status":"extracted","value":count})
                        }
                        NoteRecordCount::Unavailable => {
                            missing = true;
                            json!({"status":"unavailable","reason":"PATTERN_NOTES_NOT_STORED"})
                        }
                        NoteRecordCount::Unsupported(reason) => {
                            unsupported = true;
                            json!({"status":"unsupported","reason":reason.as_str()})
                        }
                    };
                    json!({"patternId":item.id(),"noteCount":count})
                })
                .collect();
            if unsupported || missing {
                json!({"status":if unsupported {"unsupported"} else {"unavailable"},"reason":"PATTERN_NOTE_COUNTS_INCOMPLETE","coverage":coverage,"items":entries})
            } else {
                json!({"status":"extracted","coverage":coverage,"value":entries})
            }
        }
    }
}

fn generators(value: &ChannelGenerators) -> Value {
    match value {
        ChannelGenerators::Unsupported(reason) => {
            json!({"status":"unsupported","reason":reason.as_str()})
        }
        ChannelGenerators::Items(items) => json!({"items":items.iter().map(|item| match item {
            ChannelGenerator::Extracted(name) => json!({"status":"extracted","value":name}),
            ChannelGenerator::InferredSampler => json!({"status":"inferred","value":"Sampler","method":"sampler-generator-default-for-known-build","confidence":"high"}),
            ChannelGenerator::Unsupported(reason) => json!({"status":"unsupported","reason":reason.as_str()}),
        }).collect::<Vec<_>>()}),
    }
}

fn patterns(value: &SavedPatterns) -> Value {
    match value {
        SavedPatterns::Unsupported(reason) => {
            json!({"status":"unsupported","reason":reason.as_str()})
        }
        SavedPatterns::Unavailable => {
            json!({"status":"unavailable","reason":"PATTERN_DATA_NOT_STORED"})
        }
        SavedPatterns::Entries(items) => {
            json!({"status":"extracted","count":items.len(),"items":items.iter().map(|item| json!({
            "patternId":item.id(), "name":match item.name() {
                Some(name) => json!({"status":"extracted","value":name}),
                None => json!({"status":"unavailable","reason":"PATTERN_NAME_NOT_STORED"}),
            },
        })).collect::<Vec<_>>()})
        }
    }
}

#[cfg(test)]
mod provenance_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn promoted_profile_provenance_requires_exact_registered_shape() {
        let mut value = json!({
            "savedVersion":"21.2.2.3914",
            "provenance":{
                "state":"promoted-profile",
                "contract":"era-profile-promotion-v1",
                "profileId":"FL21",
                "profileVersion":1,
                "savedEra":"FL21_TO_23",
                "profileBuild":"21.2.2.3914"
            }
        });
        assert_eq!(promotion_profile(&value).unwrap(), Some("21.2.2.3914"));
        for (pointer, replacement) in [
            ("/provenance/contract", json!("era-profile-promotion-v2")),
            ("/provenance/profileId", json!("FL20")),
            ("/provenance/profileVersion", json!(2)),
            ("/provenance/savedEra", json!("FL20")),
            ("/provenance/profileBuild", json!("21.2.3.4004")),
            ("/savedVersion", json!("21.2.3.4004")),
        ] {
            let mut bad = value.clone();
            *bad.pointer_mut(pointer).unwrap() = replacement;
            assert!(promotion_profile(&bad).is_err(), "{pointer}");
        }
        let mut extra = value.clone();
        extra["provenance"]["extra"] = json!(true);
        assert!(promotion_profile(&extra).is_err());
        let mut wrong_len = value.clone();
        wrong_len["provenance"]
            .as_object_mut()
            .unwrap()
            .remove("contract");
        assert!(promotion_profile(&wrong_len).is_err());
        value.as_object_mut().unwrap().remove("provenance");
        assert!(promotion_profile(&value).is_err());
        value["savedVersion"] = json!("26.1.0.5530");
        assert_eq!(promotion_profile(&value).unwrap(), None);
    }

    #[test]
    fn playlist_position_overflow_reason_round_trips_to_its_stored_code() {
        // The parser's fail-soft overflow reason must survive validated
        // projection into stored payloads instead of being unmapped.
        assert_eq!(
            project_reason(ProjectReason::PlaylistPositionOverflow),
            "PLAYLIST_POSITION_OVERFLOW"
        );
        // encode() projects the three arrangement fields through this exact
        // helper, so the stored shape must carry the same code.
        assert_eq!(
            project(&ProjectField::<u32>::Unsupported(
                ProjectReason::PlaylistPositionOverflow,
            )),
            json!({"status":"unsupported","reason":"PLAYLIST_POSITION_OVERFLOW"})
        );
    }

    #[test]
    fn automation_details_projection_validates_and_stays_valueless_when_unqualified() {
        let detail = json!({
            "clipIndex": 0,
            "clipLabel": {"status": "extracted", "value": "Sampler - Channel volume"},
            "targetBinding": {
                "status": "unsupported",
                "reason": "AUTOMATION_TARGET_BINDING_UNVERIFIED"
            },
            "curve": {"status": "extracted", "value": {"pointCount": 3}},
            "placements": {
                "status": "unsupported",
                "reason": "AUTOMATION_PLACEMENT_GRAMMAR_UNVERIFIED"
            },
        });
        let mut value = json!({
            "savedVersion": "26.1.0.5530",
            "channelCount": 2,
            "automationDetails": {
                "status": "extracted",
                "coverage": "stored-native-automation-clips",
                "value": [detail],
            },
        });
        validate_automation_details(&value, fruitboard_flp_parser::SCHEMA_VERSION).unwrap();
        value["automationDetails"]["value"][0]["placements"] =
            json!({"status": "extracted", "value": 1});
        assert!(
            validate_automation_details(&value, fruitboard_flp_parser::SCHEMA_VERSION).is_err()
        );

        // A promoted FL21 row may carry only the valueless placeholder for
        // this unqualified field, never saved detail data.
        let promoted = json!({
            "savedVersion": "21.2.2.3914",
            "provenance": {
                "state": "promoted-profile",
                "contract": "era-profile-promotion-v1",
                "profileId": "FL21",
                "profileVersion": 1,
                "savedEra": "FL21_TO_23",
                "profileBuild": "21.2.2.3914"
            },
            "automationDetails": {
                "status": "unsupported",
                "reason": "FIELD_NOT_IN_PROFILE",
                "coverage": "stored-native-automation-clips",
            },
        });
        validate_promoted_profile_scope(&promoted).unwrap();
        let mut forged = promoted.clone();
        forged["automationDetails"] = json!({
            "status": "extracted",
            "coverage": "stored-native-automation-clips",
            "value": [],
        });
        assert!(validate_promoted_profile_scope(&forged).is_err());
    }
}
