//! Read-only local display projection. Saved JSON is never parser authority.
use super::{AppError, CommandEnvelope, CommandRuntime};
#[cfg(feature = "saved-project-details")]
use crate::storage_failed;
use crate::{decode_request, invalid_request};
#[cfg(feature = "saved-project-details")]
use fruitboard_flp_parser::promotion::{self, PromotedProfile};
#[cfg(feature = "saved-project-details")]
use fruitboard_flp_parser::validation::{SavedAutomationCounts, validate_stored_automation_counts};
use fruitboard_storage::Database;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::{Arc, Mutex};
#[cfg(feature = "analysis-jobs")]
mod analysis;
#[cfg(feature = "saved-project-details")]
mod channels;
#[cfg(feature = "saved-project-details")]
mod mixer_inserts;
#[cfg(all(test, feature = "saved-project-details"))]
mod mixer_tests;
#[cfg(feature = "saved-project-details")]
mod note_sequences;
#[cfg(all(test, feature = "saved-project-details"))]
mod note_tests;
#[cfg(feature = "saved-project-details")]
mod pattern_notes;
#[cfg(all(test, feature = "saved-project-details"))]
mod pattern_tests;
#[cfg(feature = "saved-project-details")]
mod patterns;
#[cfg(feature = "saved-project-details")]
mod plugins;
#[cfg(feature = "saved-project-details")]
mod samples;
#[cfg(all(test, feature = "saved-project-details"))]
mod sequence_tests;

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Request {
    schema_version: u64,
    root_id: String,
    location_id: String,
    expected_byte_size: String,
    expected_modified_at: String,
}

// No Debug: project values belong only in the explicitly authorized local view.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ProjectDetails {
    root_id: String,
    location_id: String,
    #[serde(flatten)]
    content: Content,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Content {
    #[cfg(not(feature = "saved-project-details"))]
    Disabled,
    #[cfg(feature = "saved-project-details")]
    #[serde(rename_all = "camelCase")]
    NoCurrent {
        #[cfg(feature = "analysis-jobs")]
        analysis: analysis::Summary,
        #[cfg(feature = "analysis-jobs")]
        analysis_request: super::project_analysis::RequestInfo,
    },
    #[cfg(feature = "saved-project-details")]
    Available(Box<AvailableContent>),
}

#[cfg(feature = "saved-project-details")]
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AvailableContent {
    snapshot_id: String,
    outcome: &'static str,
    facts: Vec<Fact>,
    channels: Vec<channels::Channel>,
    patterns: Box<patterns::Summary>,
    pattern_note_counts: Box<pattern_notes::Summary>,
    pattern_note_sequences: Box<note_sequences::Summary>,
    mixer_inserts: Box<mixer_inserts::Summary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    automation_counts: Option<AutomationCounts>,
    #[cfg(feature = "analysis-jobs")]
    analysis: Box<analysis::Summary>,
    warnings: Vec<&'static str>,
    #[cfg(feature = "analysis-jobs")]
    analysis_request: super::project_analysis::RequestInfo,
    #[serde(skip_serializing_if = "Option::is_none")]
    sample_references: Option<Vec<samples::SampleReference>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    plugin_references: Option<Box<plugins::PluginReferences>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance: Box<Option<Provenance>>,
}

/// Promotion signal for a snapshot validated from an unverified build
/// (experimental) or from an explicitly registered era profile. Verified
/// snapshots predate the key; its absence keeps their projection
/// byte-identical.
#[cfg(feature = "saved-project-details")]
#[derive(Serialize)]
#[serde(untagged)]
enum Provenance {
    UnverifiedPartial {
        state: &'static str,
        #[serde(rename = "savedEra")]
        saved_era: &'static str,
        warning: &'static str,
        #[serde(rename = "profileBuild")]
        profile_build: &'static str,
    },
    PromotedProfile {
        state: &'static str,
        contract: &'static str,
        #[serde(rename = "profileId")]
        profile_id: &'static str,
        #[serde(rename = "profileVersion")]
        profile_version: u64,
        #[serde(rename = "savedEra")]
        saved_era: &'static str,
        #[serde(rename = "profileBuild")]
        profile_build: &'static str,
    },
}

#[cfg(feature = "saved-project-details")]
#[derive(Clone, Copy)]
enum StoredPromotion {
    UnverifiedPartial {
        saved_era: &'static str,
        profile_build: &'static str,
    },
    PromotedProfile(PromotedProfile),
}

#[cfg(feature = "saved-project-details")]
#[derive(Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum AutomationCounts {
    #[serde(rename_all = "camelCase")]
    Available {
        object_count: u64,
        point_count: u64,
    },
    UnverifiedBuild,
    UnverifiedLayout,
}

#[cfg(feature = "saved-project-details")]
#[derive(Serialize)]
struct Fact {
    key: &'static str,
    status: &'static str,
    value: Option<String>,
    explanation: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    provenance: Option<&'static str>,
}

/// Root and location IDs are opaque identifiers minted by storage
/// (hyphenated UUIDs), never paths or display text.
fn valid_opaque_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

pub(crate) fn handle_get_project_details(
    commands: &CommandRuntime,
    database: &Arc<Mutex<Database>>,
    request: Option<Value>,
    runtime_available: bool,
) -> CommandEnvelope<ProjectDetails> {
    commands.execute("get_project_details", || {
        let request: Request = decode_request(request)?;
        if request.schema_version != super::COMMAND_SCHEMA_VERSION
            || !valid_opaque_id(&request.root_id)
            || !valid_opaque_id(&request.location_id)
            || request
                .expected_byte_size
                .parse::<u64>()
                .ok()
                .is_none_or(|v| v.to_string() != request.expected_byte_size)
            || request.expected_modified_at.len() > 40
            || request.expected_modified_at.is_empty()
        {
            return Err(invalid_request());
        }
        read(database, request, runtime_available)
    })
}

fn read(
    database: &Arc<Mutex<Database>>,
    request: Request,
    runtime_available: bool,
) -> Result<ProjectDetails, AppError> {
    #[cfg(not(feature = "saved-project-details"))]
    let content = {
        let _ = (database, runtime_available);
        Content::Disabled
    };
    #[cfg(feature = "saved-project-details")]
    let content = {
        let db = database.lock().map_err(|_| storage_failed())?;
        current(&db, &request, runtime_available).map_err(|_| storage_failed())?
    };
    Ok(ProjectDetails {
        root_id: request.root_id,
        location_id: request.location_id,
        content,
    })
}

#[cfg(feature = "saved-project-details")]
fn current(db: &Database, request: &Request, runtime_available: bool) -> Result<Content, ()> {
    #[cfg(not(feature = "analysis-jobs"))]
    let _ = runtime_available;
    // Resolve opaque IDs together, checking enabled local root and present
    // location under the shared database guard. No renderer path/file I/O.
    let input = match db.capture_metadata_input(&request.root_id, &request.location_id) {
        Ok(input) => input,
        Err(fruitboard_storage::StorageError::NotFound) => {
            return Ok(Content::NoCurrent {
                #[cfg(feature = "analysis-jobs")]
                analysis: analysis::Summary::not_current(),
                #[cfg(feature = "analysis-jobs")]
                analysis_request: super::project_analysis::RequestInfo::blocked("source_changed"),
            });
        }
        Err(_) => return Err(()),
    };
    if input.byte_size().to_string() != request.expected_byte_size
        || super::scan_console::unix_ns_to_rfc3339(input.modified_at_ns())
            != request.expected_modified_at
    {
        return Ok(Content::NoCurrent {
            #[cfg(feature = "analysis-jobs")]
            analysis: analysis::Summary::not_current(),
            #[cfg(feature = "analysis-jobs")]
            analysis_request: super::project_analysis::RequestInfo::blocked("source_changed"),
        });
    }
    #[cfg(feature = "analysis-jobs")]
    let analysis = analysis::read(db, &input)?;
    #[cfg(feature = "analysis-jobs")]
    let analysis_request = super::project_analysis::info(db, &input, runtime_available)?;
    let Some(snapshot) = db
        .current_metadata_snapshot(input.project_file_id())
        .map_err(|_| ())?
    else {
        return Ok(Content::NoCurrent {
            #[cfg(feature = "analysis-jobs")]
            analysis,
            #[cfg(feature = "analysis-jobs")]
            analysis_request,
        });
    };
    let header = snapshot.header();
    // Also fence against the displayed Library row. A later result must never
    // be attached to an older row while its list refresh is still outstanding.
    if header.input_byte_size.to_string() != request.expected_byte_size
        || super::scan_console::unix_ns_to_rfc3339(header.input_modified_at_ns)
            != request.expected_modified_at
    {
        return Ok(Content::NoCurrent {
            #[cfg(feature = "analysis-jobs")]
            analysis: analysis::Summary::not_current(),
            #[cfg(feature = "analysis-jobs")]
            analysis_request: super::project_analysis::RequestInfo::blocked("source_changed"),
        });
    }
    if header.projection_version != 1 {
        return Err(());
    }
    let (
        facts,
        channels,
        warnings,
        sample_references,
        plugin_references,
        patterns,
        pattern_note_counts,
        mixer_inserts,
        pattern_note_sequences,
        automation_counts,
        provenance,
    ) = project(snapshot.payload_json().ok_or(())?)?;
    Ok(Content::Available(Box::new(AvailableContent {
        snapshot_id: header.id.clone(),
        outcome: header.outcome.as_str(),
        facts,
        channels,
        patterns: Box::new(patterns),
        pattern_note_counts: Box::new(pattern_note_counts),
        pattern_note_sequences: Box::new(pattern_note_sequences),
        mixer_inserts: Box::new(mixer_inserts),
        automation_counts,
        #[cfg(feature = "analysis-jobs")]
        analysis: Box::new(analysis),
        warnings,
        #[cfg(feature = "analysis-jobs")]
        analysis_request,
        sample_references,
        plugin_references: plugin_references.map(Box::new),
        provenance: Box::new(provenance),
    })))
}

#[cfg(feature = "saved-project-details")]
type DisplayProjection = (
    Vec<Fact>,
    Vec<channels::Channel>,
    Vec<&'static str>,
    Option<Vec<samples::SampleReference>>,
    Option<plugins::PluginReferences>,
    patterns::Summary,
    pattern_notes::Summary,
    mixer_inserts::Summary,
    note_sequences::Summary,
    Option<AutomationCounts>,
    Option<Provenance>,
);

/// Promotion signal carried only by snapshots validated from an unverified
/// build (experimental) or an explicitly registered era profile. Returns the
/// representative/exact profile build driving structural gates. Verified
/// snapshots predate the key and keep their projection byte-identical.
#[cfg(feature = "saved-project-details")]
fn promotion(value: &Value, version: &str) -> Result<Option<StoredPromotion>, ()> {
    let Some(provenance) = value.get("provenance") else {
        return Ok(None);
    };
    let object = provenance.as_object().ok_or(())?;
    let expected_era = fruitboard_flp_parser::era::Era::from_version(version).name();
    match provenance["state"].as_str() {
        Some("unverified-partial") => {
            if object.len() != 4
                || !object.contains_key("savedEra")
                || !object.contains_key("warning")
                || !object.contains_key("profileBuild")
                || provenance["warning"] != "UNVERIFIED_SAVED_BUILD"
            {
                return Err(());
            }
            let era = provenance["savedEra"].as_str().ok_or(())?;
            let profile = provenance["profileBuild"].as_str().ok_or(())?;
            // The profile is a fixed representative per era: restate it as
            // literals so the projection carries no payload-borrowed text.
            let pair = match (era, profile) {
                ("FL2024_TO_2025", "25.1.3.4922") => ("FL2024_TO_2025", "25.1.3.4922"),
                ("FL2026", "26.1.0.5530") => ("FL2026", "26.1.0.5530"),
                _ => return Err(()),
            };
            // The era must match the saved version; the warning alone is not proof.
            if expected_era != pair.0 {
                return Err(());
            }
            // Exact qualified builds are always verified; a stored signal can
            // never downgrade them to experimental partial provenance.
            if matches!(version, "24.1.0.4225" | "25.1.3.4922" | "26.1.0.5530") {
                return Err(());
            }
            Ok(Some(StoredPromotion::UnverifiedPartial {
                saved_era: pair.0,
                profile_build: pair.1,
            }))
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
                return Err(());
            }
            let id = provenance["profileId"].as_str().ok_or(())?;
            let profile_version = provenance["profileVersion"].as_u64().ok_or(())?;
            let era = provenance["savedEra"].as_str().ok_or(())?;
            let build = provenance["profileBuild"].as_str().ok_or(())?;
            let profile = promotion::profile(id, profile_version, build).ok_or(())?;
            if build != version || profile.era() != era || expected_era != profile.era() {
                return Err(());
            }
            Ok(Some(StoredPromotion::PromotedProfile(profile)))
        }
        _ => Err(()),
    }
}

#[cfg(feature = "saved-project-details")]
fn project(payload: &str) -> Result<DisplayProjection, ()> {
    let mut value = fruitboard_storage::decode_metadata_payload(payload).map_err(|_| ())?;
    if value["projectionVersion"] != 1 {
        return Err(());
    }
    let version = value["savedVersion"]
        .as_str()
        .filter(|s| {
            s.len() <= 64
                && s.split('.').count() == 4
                && s.split('.')
                    .all(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        })
        .ok_or(())?
        .to_owned();
    let version = version.as_str();
    // A promoted snapshot is displayed through its representative/exact
    // profile build; only the experimental path adds the visible blanket
    // warning and per-field partial/unverified markers.
    let promoted = promotion(&value, version)?;
    let promoted_profile = match promoted {
        Some(StoredPromotion::PromotedProfile(profile)) => Some(profile),
        _ => None,
    };
    if version == promotion::FL21_BUILD && promoted_profile.is_none() {
        return Err(());
    }
    let experimental = matches!(promoted, Some(StoredPromotion::UnverifiedPartial { .. }));
    let build = match promoted {
        Some(StoredPromotion::UnverifiedPartial { profile_build, .. }) => profile_build,
        Some(StoredPromotion::PromotedProfile(profile)) => {
            profile.admitted_build(version).ok_or(())?
        }
        None => version,
    };
    if let Some(profile) = promoted_profile {
        let fields = profile.fields();
        value.as_object_mut().ok_or(())?.retain(|key, _| {
            matches!(
                key.as_str(),
                "projectionVersion" | "contentSha256" | "provenance"
            ) || fields.contains(&key.as_str())
        });
    }
    let channels = value["channelCount"]
        .as_u64()
        .filter(|v| *v <= 256)
        .ok_or(())?;
    let mut facts = vec![
        Fact {
            key: "savedVersion",
            status: "extracted",
            value: Some(version.into()),
            explanation: None,
            provenance: None,
        },
        scalar("baseTempoBpm", &value["baseTempoBpm"])?,
        Fact {
            key: "channelCount",
            status: "extracted",
            value: Some(channels.to_string()),
            explanation: None,
            provenance: None,
        },
    ];
    for key in [
        "projectCreatedLocal",
        "filesystemCreatedAtMs",
        "flStudioTimeSpentMs",
        "playlistPatternEndTick",
        "playlistPatternSpanBars",
        "playlistPatternNominalSeconds",
    ] {
        if promoted_profile.is_some_and(|profile| !profile.fields().contains(&key)) {
            facts.push(Fact {
                key,
                status: "unsupported",
                value: None,
                explanation: Some("This field is outside the promoted profile's qualified scope."),
                provenance: None,
            });
        } else {
            facts.push(scalar(key, &value[key])?);
        }
    }
    if experimental {
        // Experimental promoted snapshots never carry verified markers:
        // present values are partial, absent ones stay unverified, never
        // invented. Explicit profiles use their normal per-field states.
        for fact in facts.iter_mut() {
            fact.provenance = Some(if fact.value.is_some() {
                "partial"
            } else {
                "unverified"
            });
        }
    }
    let sample_references = samples::project(
        value.get("sampleReferences"),
        channels as usize,
        experimental,
    )?;
    let plugin_references = if promoted_profile
        .is_some_and(|profile| !profile.fields().contains(&"pluginReferences"))
    {
        None
    } else {
        plugins::project(value.get("pluginReferences"), build)?
    };
    let patterns = patterns::project(value.get("patterns"), build)?;
    let pattern_note_counts = pattern_notes::project(&value, build)?;
    let mixer_inserts = mixer_inserts::project(value.get("mixerInserts"), build)?;
    let pattern_note_sequences = note_sequences::project(&value, build, channels as usize)?;
    let automation_counts = match validate_stored_automation_counts(
        value.get("automationCounts"),
        build,
        channels as u16,
    )
    .map_err(|_| ())?
    {
        SavedAutomationCounts::NotAdvertised => None,
        SavedAutomationCounts::UnverifiedBuild => Some(AutomationCounts::UnverifiedBuild),
        SavedAutomationCounts::UnverifiedLayout => Some(AutomationCounts::UnverifiedLayout),
        SavedAutomationCounts::Extracted {
            object_count,
            point_count,
        } => Some(AutomationCounts::Available {
            object_count,
            point_count,
        }),
    };
    let channels = channels::project(&value, build, channels as usize, experimental)?;
    let mut warnings = match value.get("diagnostics") {
        None => Vec::new(),
        Some(value) => {
            let codes = value.as_array().filter(|v| v.len() <= 1024).ok_or(())?;
            if codes.iter().any(|v| v != "UNSUPPORTED_EVENT_255") {
                return Err(());
            }
            if codes.is_empty() {
                Vec::new()
            } else {
                vec!["unverified_events"]
            }
        }
    };
    let provenance = match promoted {
        Some(StoredPromotion::UnverifiedPartial {
            saved_era,
            profile_build,
        }) => Some(Provenance::UnverifiedPartial {
            state: "unverified-partial",
            saved_era,
            warning: "UNVERIFIED_SAVED_BUILD",
            profile_build,
        }),
        Some(StoredPromotion::PromotedProfile(profile)) => Some(Provenance::PromotedProfile {
            state: "promoted-profile",
            contract: profile.contract(),
            profile_id: profile.id(),
            profile_version: profile.version(),
            saved_era: profile.era(),
            profile_build: profile.admitted_build(version).ok_or(())?,
        }),
        None => None,
    };
    if experimental {
        warnings.push("unverified_build");
    }
    Ok((
        facts,
        channels,
        warnings,
        sample_references,
        plugin_references,
        patterns,
        pattern_note_counts,
        mixer_inserts,
        pattern_note_sequences,
        automation_counts,
        provenance,
    ))
}

/// Reuse the complete allowlisted display validation; raw saved JSON is never
/// passed to Explorer. Only the validated plugin projection leaves this seam.
#[cfg(feature = "analysis-jobs")]
pub(super) fn explorer_plugins(payload: &str) -> Result<Option<Value>, ()> {
    let (_, _, _, _, plugins, ..) = project(payload)?;
    plugins
        .map(serde_json::to_value)
        .transpose()
        .map_err(|_| ())
}

/// Only the complete validated saved projection can supply a check's strings.
#[cfg(feature = "analysis-jobs")]
pub(super) fn saved_sample_values(payload: &str) -> Result<Option<Vec<Option<String>>>, ()> {
    let (_, _, _, samples, ..) = project(payload)?;
    Ok(samples.map(|items| items.into_iter().map(|item| item.value).collect()))
}

#[cfg(feature = "saved-project-details")]
fn scalar(key: &'static str, field: &Value) -> Result<Fact, ()> {
    let status = field["status"].as_str().ok_or(())?;
    let (status, value, explanation) = match status {
        "extracted" | "inferred" => {
            if field.get("reason").is_some() || field.get("items").is_some() {
                return Err(());
            }
            let explanation = if status == "inferred" {
                match (key, field["method"].as_str(), field["confidence"].as_str()) {
                    (
                        "playlistPatternSpanBars",
                        Some("pattern-clip-span-at-verified-meter"),
                        Some("low"),
                    ) if field.get("assumptions").is_none() => Some(
                        "Low confidence. Pattern clip span calculated using the verified meter; excludes unverified clip kinds.",
                    ),
                    (
                        "playlistPatternNominalSeconds",
                        Some("constant-base-tempo-over-pattern-clips"),
                        Some("low"),
                    ) if field["assumptions"]
                        == serde_json::json!([
                            "tempo remains at base BPM",
                            "only verified pattern clips define span"
                        ]) =>
                    {
                        Some(
                            "Low confidence. Assumes tempo remains at base BPM and only verified pattern clips define span; excludes tempo automation and unverified clip kinds.",
                        )
                    }
                    _ => return Err(()),
                }
            } else {
                if field.get("method").is_some()
                    || field.get("confidence").is_some()
                    || field.get("assumptions").is_some()
                {
                    return Err(());
                }
                None
            };
            if (status == "inferred")
                != matches!(
                    key,
                    "playlistPatternSpanBars" | "playlistPatternNominalSeconds"
                )
            {
                return Err(());
            }
            let text = match key {
                "projectCreatedLocal" => {
                    let date = field["value"]
                        .as_str()
                        .filter(|v| local_date(v))
                        .ok_or(())?;
                    date.to_owned()
                }
                "filesystemCreatedAtMs" | "flStudioTimeSpentMs" | "playlistPatternEndTick" => {
                    let number = field["value"].as_u64().ok_or(())?;
                    let max = match key {
                        "flStudioTimeSpentMs" => 255_611_462_399_999,
                        "playlistPatternEndTick" => u32::MAX as u64,
                        _ => u64::MAX,
                    };
                    if number > max {
                        return Err(());
                    }
                    number.to_string()
                }
                _ => {
                    let number = field["value"]
                        .as_f64()
                        .filter(|v| v.is_finite() && *v >= 0.0)
                        .ok_or(())?;
                    let max = match key {
                        "baseTempoBpm" => 999.0,
                        "playlistPatternSpanBars" => u32::MAX as f64,
                        "playlistPatternNominalSeconds" => u32::MAX as f64 * 60.0,
                        _ => return Err(()),
                    };
                    if number > max || (key == "baseTempoBpm" && number < 1.0) {
                        return Err(());
                    }
                    if number == 0.0 {
                        "0".to_owned()
                    } else {
                        let text = number.to_string();
                        if text.len() > 64 {
                            return Err(());
                        }
                        text
                    }
                }
            };
            (
                if status == "extracted" {
                    "extracted"
                } else {
                    "inferred"
                },
                Some(text),
                explanation,
            )
        }
        "unavailable" | "unsupported" => {
            if field.get("value").is_some()
                || field.get("method").is_some()
                || field.get("confidence").is_some()
                || field.get("items").is_some()
                || field.get("assumptions").is_some()
            {
                return Err(());
            }
            let reason = field["reason"].as_str().ok_or(())?;
            let explanation = reason_copy(key, status, reason).ok_or(())?;
            (
                if status == "unavailable" {
                    "unavailable"
                } else {
                    "unsupported"
                },
                None,
                Some(explanation),
            )
        }
        _ => return Err(()),
    };
    Ok(Fact {
        key,
        status,
        value,
        explanation,
        provenance: None,
    })
}

#[cfg(feature = "saved-project-details")]
fn reason_copy(key: &str, status: &str, reason: &str) -> Option<&'static str> {
    match (key, status, reason) {
        ("baseTempoBpm" | "playlistPatternNominalSeconds", "unavailable", "BASE_TEMPO_ABSENT") => {
            Some("The project does not store a base tempo.")
        }
        (
            "projectCreatedLocal" | "flStudioTimeSpentMs",
            "unavailable",
            "PROJECT_INFO_NOT_STORED",
        ) => Some("The project does not store this project information."),
        (
            "projectCreatedLocal" | "flStudioTimeSpentMs",
            "unsupported",
            "PROJECT_INFO_LAYOUT_UNSUPPORTED" | "MULTIPLE_PROJECT_INFO_RECORDS",
        ) => Some("The saved project information layout is not verified."),
        ("projectCreatedLocal", "unsupported", "PROJECT_CREATION_DATE_INVALID") => {
            Some("The saved project creation date is invalid.")
        }
        ("flStudioTimeSpentMs", "unsupported", "PROJECT_TIME_SPENT_INVALID") => {
            Some("The saved FL Studio time counter is invalid.")
        }
        ("filesystemCreatedAtMs", "unavailable", "FILESYSTEM_CREATION_TIME_UNAVAILABLE") => {
            Some("The filesystem creation time could not be read.")
        }
        (
            "playlistPatternEndTick" | "playlistPatternSpanBars" | "playlistPatternNominalSeconds",
            "unavailable",
            "PLAYLIST_DATA_NOT_STORED" | "NO_PLAYLIST_PATTERN_CLIPS",
        ) => Some("No verified playlist pattern clips are stored."),
        (
            "playlistPatternSpanBars" | "playlistPatternNominalSeconds",
            "unsupported",
            "PPQ_UNVERIFIED" | "METER_UNVERIFIED",
        ) => Some("The saved timing resolution or meter is not verified."),
        (
            "playlistPatternEndTick" | "playlistPatternSpanBars" | "playlistPatternNominalSeconds",
            "unsupported",
            "PLAYLIST_CLIP_LIMIT",
        ) => Some("This arrangement exceeds the supported pattern clip count."),
        (
            "playlistPatternEndTick" | "playlistPatternSpanBars" | "playlistPatternNominalSeconds",
            "unsupported",
            "PLAYLIST_POSITION_OVERFLOW",
        ) => Some("A playlist pattern position exceeds the supported range."),
        (
            "playlistPatternEndTick" | "playlistPatternSpanBars" | "playlistPatternNominalSeconds",
            "unsupported",
            "PLAYLIST_CLIPS_UNVERIFIED_BUILD"
            | "MULTIPLE_ARRANGEMENTS_UNVERIFIED"
            | "PLAYLIST_CLIP_LAYOUT_UNVERIFIED"
            | "PLAYLIST_CLIP_KIND_UNVERIFIED"
            | "PLAYLIST_PATTERN_REFERENCE_UNVERIFIED"
            | "ZERO_LENGTH_PLAYLIST_CLIP_UNVERIFIED",
        ) => Some("Playlist pattern clips are not verified for this saved layout or build."),
        _ => None,
    }
}

#[cfg(feature = "saved-project-details")]
fn local_date(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() != 23
        || [4, 7, 10, 13, 16, 19]
            .iter()
            .zip(*b"--T::.")
            .any(|(i, v)| b[*i] != v)
        || b.iter()
            .enumerate()
            .any(|(i, v)| ![4, 7, 10, 13, 16, 19].contains(&i) && !v.is_ascii_digit())
    {
        return false;
    }
    let n = |a, z| value[a..z].parse::<u32>().unwrap_or(u32::MAX);
    let year = n(0, 4);
    let month = n(5, 7);
    let day = n(8, 10);
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let days = match month {
        2 => {
            if leap {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    };
    (1900..=9999).contains(&year)
        && day > 0
        && day <= days
        && n(11, 13) < 24
        && n(14, 16) < 60
        && n(17, 19) < 60
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::test_support::{FakeClock, FakeIdGenerator, RecordingLogSink};
    use serde_json::json;

    #[test]
    fn command_rejects_paths_unknown_fields_and_invalid_fingerprints() {
        let directory =
            std::env::temp_dir().join(format!("fruitboard-details-{}", uuid::Uuid::now_v7()));
        let db = Arc::new(Mutex::new(Database::open(&directory).unwrap()));
        let logs = Arc::new(RecordingLogSink::default());
        let runtime = CommandRuntime::new(
            Arc::new(FakeClock::new(100)),
            Arc::new(FakeIdGenerator::new(1)),
            logs.clone(),
        );
        let valid = json!({"schemaVersion":1,"rootId":"unknown","locationId":"unknown","expectedByteSize":"1024","expectedModifiedAt":"2026-01-02T00:00:00Z"});
        let result = serde_json::to_value(handle_get_project_details(
            &runtime,
            &db,
            Some(valid.clone()),
            true,
        ))
        .unwrap();
        assert_eq!(result["status"], "ok");
        #[cfg(not(feature = "saved-project-details"))]
        assert_eq!(result["data"]["state"], "disabled");
        #[cfg(feature = "saved-project-details")]
        assert_eq!(result["data"]["state"], "no_current");
        // Legitimate storage-minted IDs are hyphenated UUIDs.
        let mut uuid_ids = valid.clone();
        uuid_ids["rootId"] = json!("0192a1b2-1234-7abc-8def-0123456789ab");
        uuid_ids["locationId"] = json!("0192a1b2-1234-7abc-8def-0123456789ab");
        let result = serde_json::to_value(handle_get_project_details(
            &runtime,
            &db,
            Some(uuid_ids),
            true,
        ))
        .unwrap();
        assert_eq!(result["status"], "ok");
        for (key, value) in [
            ("path", json!("C:\\Private\\project.flp")),
            ("parser", json!("other.exe")),
            ("schemaVersion", json!(2)),
            ("expectedByteSize", json!("01")),
            ("locationId", json!("")),
            ("rootId", json!("C:\\Private\\project.flp")),
            ("locationId", json!("root/path")),
            ("rootId", json!("root id")),
            ("locationId", json!("root\nid")),
            ("rootId", json!("root\u{0}id")),
            ("locationId", json!("project\u{202e}flp")),
            ("rootId", json!("x".repeat(129))),
        ] {
            let mut request = valid.clone();
            request[key] = value;
            let result = serde_json::to_value(handle_get_project_details(
                &runtime,
                &db,
                Some(request),
                true,
            ))
            .unwrap();
            assert_eq!(result["error"]["code"], "invalid_request");
            assert!(!result.to_string().contains("Private"));
        }
        assert!(!format!("{:?}", logs.events()).contains("Private"));
        drop(db);
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(feature = "saved-project-details")]
    pub(super) fn payload() -> Value {
        json!({"projectionVersion":1,"savedVersion":"26.1.0.5530","channelCount":3,
            "baseTempoBpm":{"status":"extracted","value":120},
            "projectCreatedLocal":{"status":"extracted","value":"2026-01-02T03:04:05.123"},
            "filesystemCreatedAtMs":{"status":"extracted","value":u64::MAX},
            "flStudioTimeSpentMs":{"status":"extracted","value":3661000},
            "playlistPatternEndTick":{"status":"extracted","value":768},
            "playlistPatternSpanBars":{"status":"inferred","value":2.0,"method":"pattern-clip-span-at-verified-meter","confidence":"low"},
            "playlistPatternNominalSeconds":{"status":"inferred","value":4.0,"method":"constant-base-tempo-over-pattern-clips","confidence":"low","assumptions":["tempo remains at base BPM","only verified pattern clips define span"]},
            "channelNames":{"status":"extracted","items":[{"status":"extracted","value":"Kick"},{"status":"extracted","value":"Bass"},{"status":"extracted","value":"Lead"}]},
            "untrustedExtension":"must not escape"})
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn projection_preserves_status_assumptions_and_exact_integers_without_raw_extensions() {
        let projection = project(&payload().to_string()).unwrap();
        let facts = &projection.0;
        let serialized = serde_json::to_value(facts).unwrap();
        assert_eq!(serialized.as_array().unwrap().len(), 9);
        assert_eq!(serialized[4]["value"], u64::MAX.to_string());
        assert_eq!(serialized[7]["status"], "inferred");
        assert!(
            serialized[8]["explanation"]
                .as_str()
                .unwrap()
                .contains("excludes tempo automation")
        );
        assert!(!serialized.to_string().contains("Private"));
        assert!(!serialized.to_string().contains("untrustedExtension"));
        assert_eq!(
            serde_json::to_value(&projection.5).unwrap(),
            json!({"state":"unsupported","reason":"not_saved"})
        );
        assert_eq!(
            serde_json::to_value(&projection.7).unwrap(),
            json!({"state":"unsupported","reason":"not_saved"})
        );
        let mut value = payload();
        value["projectCreatedLocal"] =
            json!({"status":"unavailable","reason":"PROJECT_INFO_NOT_STORED"});
        value["playlistPatternSpanBars"] =
            json!({"status":"unsupported","reason":"METER_UNVERIFIED"});
        let facts = serde_json::to_value(project(&value.to_string()).unwrap().0).unwrap();
        assert_eq!(facts[3]["status"], "unavailable");
        assert!(facts[3]["value"].is_null());
        assert_eq!(facts[7]["status"], "unsupported");
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn playlist_position_overflow_projects_as_unsupported_with_explanation() {
        // A damaged unverified build can now store a partial snapshot whose
        // arrangement fields are unsupported for this reason; the display
        // projection must accept it instead of failing the whole details call.
        let mut raw = payload();
        for key in [
            "playlistPatternEndTick",
            "playlistPatternSpanBars",
            "playlistPatternNominalSeconds",
        ] {
            raw[key] = json!({"status":"unsupported","reason":"PLAYLIST_POSITION_OVERFLOW"});
        }
        let facts = serde_json::to_value(project(&raw.to_string()).unwrap().0).unwrap();
        for index in [6, 7, 8] {
            assert_eq!(facts[index]["status"], "unsupported", "{index}");
            assert!(facts[index]["value"].is_null(), "{index}");
            assert!(
                facts[index]["explanation"]
                    .as_str()
                    .unwrap()
                    .contains("exceeds the supported range"),
                "{index}"
            );
        }
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn diagnostic_projection_collapses_known_warnings_and_contains_unknown_text() {
        let mut raw = payload();
        assert!(project(&raw.to_string()).unwrap().2.is_empty());
        raw["diagnostics"] = json!(["UNSUPPORTED_EVENT_255", "UNSUPPORTED_EVENT_255"]);
        assert_eq!(project(&raw.to_string()).unwrap().2, ["unverified_events"]);
        for invalid in [
            json!(["C:\\Private\\project.flp"]),
            json!([{"code":"UNSUPPORTED_EVENT_255"}]),
            json!([null]),
            json!("UNSUPPORTED_EVENT_255"),
            json!(vec!["UNSUPPORTED_EVENT_255"; 1025]),
        ] {
            raw["diagnostics"] = invalid;
            assert!(project(&raw.to_string()).is_err());
        }
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn corrected_sampler_labels_and_legacy_numbered_snapshots_are_read_without_rewriting() {
        let mut raw = payload();
        raw["channelNames"] = json!({"status":"inferred","method":"sampler-label-for-known-build","confidence":"medium","items":[
            {"status":"inferred","value":"Sampler","method":"sampler-label-for-known-build","confidence":"high"},
            {"status":"inferred","value":"Sampler","method":"sampler-label-for-known-build","confidence":"medium"},
            {"status":"inferred","value":"Sampler","method":"sampler-label-for-known-build","confidence":"medium"}
        ]});
        let before = raw.to_string();
        let channels = serde_json::to_value(project(&before).unwrap().1).unwrap();
        for index in 0..3 {
            assert_eq!(channels[index]["name"]["value"], "Sampler");
        }
        assert_eq!(raw.to_string(), before);
        assert!(
            channels[2]["name"]["explanation"]
                .as_str()
                .unwrap()
                .contains("without inventing")
        );
        for (pointer, bad) in [
            ("/channelNames/items/1/value", json!("Sampler 2")),
            (
                "/channelNames/items/2/method",
                json!("sampler-default-for-known-build"),
            ),
            (
                "/channelNames/method",
                json!("sampler-default-for-known-build"),
            ),
        ] {
            let mut invalid = raw.clone();
            *invalid.pointer_mut(pointer).unwrap() = bad;
            assert!(project(&invalid.to_string()).is_err(), "{pointer}");
        }
        raw["channelNames"]["method"] = json!("sampler-default-for-known-build");
        for index in 0..3 {
            raw["channelNames"]["items"][index]["method"] =
                json!("sampler-default-for-known-build");
            if index > 0 {
                raw["channelNames"]["items"][index]["value"] =
                    json!(format!("Sampler {}", index + 1));
            }
        }
        let legacy_before = raw.to_string();
        let channels = serde_json::to_value(project(&legacy_before).unwrap().1).unwrap();
        assert_eq!(channels[1]["name"]["value"], "Sampler 2");
        assert!(
            channels[1]["name"]["explanation"]
                .as_str()
                .unwrap()
                .contains("Earlier Fruitboard")
        );
        assert_eq!(raw.to_string(), legacy_before);
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn channel_projection_reads_old_snapshots_and_rejects_invalid_names_or_instrument_claims() {
        let raw = payload();
        let (_, channels, ..) = project(&raw.to_string()).unwrap();
        let channels = serde_json::to_value(channels).unwrap();
        assert_eq!(channels[0]["name"]["value"], "Kick");
        assert_eq!(channels[0]["instrument"]["status"], "unsupported");
        assert!(
            channels[0]["instrument"]["explanation"]
                .as_str()
                .unwrap()
                .contains("not saved")
        );
        assert!(!channels.to_string().contains("Private"));
        let mut raw = payload();
        raw["channelGeneratorNames"] = json!({"items":[{"status":"extracted","value":"3x Osc"},{"status":"inferred","value":"Sampler","method":"sampler-generator-default-for-known-build","confidence":"high"},{"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED"}]});
        let channels = serde_json::to_value(project(&raw.to_string()).unwrap().1).unwrap();
        assert_eq!(channels[0]["instrument"]["value"], "3x Osc");
        assert_eq!(channels[1]["instrument"]["status"], "inferred");
        assert_eq!(channels[2]["instrument"]["status"], "unsupported");
        let mut hosted = raw.clone();
        hosted["channelGeneratorNames"]["items"][0]["value"] = json!("Fixture Synth");
        hosted["pluginReferences"] = json!({
            "coverage":"top-level-saved-references","items":[{
                "className":{"status":"extracted","value":"Fruity Wrapper"},
                "name":{"status":"extracted","value":"Fixture Synth"},
                "vendor":{"status":"unavailable","reason":"PLUGIN_VENDOR_NOT_STORED"}
            }]
        });
        let channels = serde_json::to_value(project(&hosted.to_string()).unwrap().1).unwrap();
        assert_eq!(channels[0]["instrument"]["value"], "Fixture Synth");
        assert_eq!(channels[0]["name"]["value"], "Kick");
        for (pointer, bad) in [
            ("/channelNames/items/0/value", json!("bad\u{0000}")),
            (
                "/channelGeneratorNames/items/0/value",
                json!("Private Plugin"),
            ),
            ("/channelGeneratorNames/items/1/confidence", json!("medium")),
            ("/channelGeneratorNames/items", json!([])),
            ("/channelNames/items", json!([])),
        ] {
            let mut bad_raw = raw.clone();
            *bad_raw.pointer_mut(pointer).unwrap() = bad;
            assert!(project(&bad_raw.to_string()).is_err(), "{pointer}");
        }
        raw["channelNames"]["status"] = json!("unavailable");
        raw["channelNames"]["reason"] = json!("CHANNEL_NAME_NOT_STORED");
        raw["channelNames"]["items"][1] =
            json!({"status":"unavailable","reason":"CHANNEL_NAME_NOT_STORED"});
        let channels = serde_json::to_value(project(&raw.to_string()).unwrap().1).unwrap();
        assert_eq!(channels[0]["name"]["value"], "Kick");
        assert_eq!(channels[1]["name"]["status"], "unavailable");
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn projection_rejects_unknown_schema_invalid_dates_reasons_and_inferences() {
        for (key, value) in [
            ("projectionVersion", json!(2)),
            ("savedVersion", json!("C:\\Private\\version")),
            ("channelCount", json!(257)),
            ("baseTempoBpm", json!({"status":"extracted","value":0})),
            (
                "projectCreatedLocal",
                json!({"status":"extracted","value":"2026-02-30T00:00:00.000"}),
            ),
            (
                "flStudioTimeSpentMs",
                json!({"status":"unavailable","reason":"C:\\Private"}),
            ),
            (
                "playlistPatternSpanBars",
                json!({"status":"extracted","value":2}),
            ),
            (
                "playlistPatternNominalSeconds",
                json!({"status":"inferred","value":4,"method":"constant-base-tempo-over-pattern-clips","confidence":"low","assumptions":["wrong"]}),
            ),
        ] {
            let mut raw = payload();
            raw[key] = value;
            assert!(project(&raw.to_string()).is_err(), "{key}");
        }
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    #[ignore = "requires an explicit independent copy of retained installed smoke data"]
    fn copied_installed_snapshot_projects_through_the_real_command() {
        let directory = std::path::PathBuf::from(
            std::env::var_os("FRUITBOARD_REVIEW_METADATA_COPY")
                .expect("explicit independent copy directory required"),
        );
        assert!(
            directory.join("storage/fruitboard.db").is_file(),
            "existing copied database required"
        );
        let db = Arc::new(Mutex::new(Database::open(&directory).unwrap()));
        let (request, expected_snapshot) = {
            let database = db.lock().unwrap();
            let roots = database.list_scan_roots().unwrap();
            let page = roots
                .iter()
                .find_map(|root| {
                    let page = database
                        .query_library(&fruitboard_storage::LibraryQuery {
                            scan_root_id: root.id.clone(),
                            page_size: 10,
                            cursor: None,
                            snapshot: None,
                        })
                        .ok()?;
                    page.locations
                        .first()
                        .map(|location| (root.id.clone(), location.clone()))
                })
                .expect("retained fixture location required");
            let snapshot = database
                .current_metadata_snapshot(&page.1.project_file_id)
                .unwrap()
                .unwrap();
            (
                json!({"schemaVersion":1,"rootId":page.0,"locationId":page.1.id,"expectedByteSize":page.1.byte_size.to_string(),"expectedModifiedAt":super::super::scan_console::unix_ns_to_rfc3339(page.1.modified_at_ns)}),
                snapshot.header().id.clone(),
            )
        };
        let runtime = CommandRuntime::new(
            Arc::new(FakeClock::new(100)),
            Arc::new(FakeIdGenerator::new(1)),
            Arc::new(RecordingLogSink::default()),
        );
        let result = serde_json::to_value(handle_get_project_details(
            &runtime,
            &db,
            Some(request),
            false,
        ))
        .unwrap();
        assert_eq!(result["status"], "ok");
        let details = &result["data"];
        assert_eq!(details["state"], "available");
        assert_eq!(details["snapshotId"], expected_snapshot);
        assert_eq!(details["facts"].as_array().unwrap().len(), 9);
        assert_eq!(details["facts"][0]["value"], "26.1.0.5530");
        assert_eq!(details["facts"][3]["status"], "extracted");
        assert_eq!(details["facts"][3]["value"].as_str().unwrap().len(), 23);
        assert_eq!(
            details["channels"].as_array().unwrap().len(),
            details["facts"][2]["value"]
                .as_str()
                .unwrap()
                .parse::<usize>()
                .unwrap()
        );
        assert_eq!(
            details["channels"][0]["instrument"]["status"],
            "unsupported"
        );
        assert!(
            details["channels"][0]["instrument"]["explanation"]
                .as_str()
                .unwrap()
                .contains("not saved")
        );
        assert!(details.get("payloadJson").is_none());
        assert!(!details.to_string().contains("Analysis Fixture"));
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn ambiguous_saved_facts_are_rejected_before_profile_selection() {
        let valid = payload().to_string();
        assert!(project(&valid).is_ok());
        for raw in [
            format!(r#"{{"savedVersion":"21.2.2.3914",{}"#, &valid[1..]),
            format!(
                r#"{},"savedVersion":"21.2.2.3914"}}"#,
                &valid[..valid.len() - 1]
            ),
            format!(
                r#"{{"provenance":{{"profileId":"FL21"}},"provenance":null,{}"#,
                &valid[1..]
            ),
            format!(
                r#"{{"provenance":{{"profileId":"FL21","profileId":"FL2026"}},{}"#,
                &valid[1..]
            ),
        ] {
            assert!(project(&raw).is_err());
            #[cfg(feature = "analysis-jobs")]
            assert!(explorer_plugins(&raw).is_err());
            #[cfg(feature = "analysis-jobs")]
            assert!(saved_sample_values(&raw).is_err());
        }
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn promoted_fl21_profile_snapshot_has_normal_fields_without_experimental_badges() {
        let raw = json!({
            "projectionVersion":1,
            "contentSha256":"a".repeat(64),
            "savedVersion":"21.2.2.3914",
            "baseTempoBpm":{"status":"extracted","value":130.0},
            "channelCount":2,
            "channelNames":{"status":"unavailable","reason":"CHANNEL_NAME_NOT_STORED","items":[
                {"status":"extracted","value":"FIXCH01"},
                {"status":"unavailable","reason":"CHANNEL_NAME_NOT_STORED"}]},
            "channelGeneratorNames":{"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"},
            "sampleReferences":{"status":"unavailable","reason":"SAMPLE_REFERENCE_NOT_STORED","items":[
                {"status":"extracted","value":"C:\\Users\\Public\\Documents\\FruitboardFixtures\\FL21\\sample.wav"},
                {"status":"unavailable","reason":"SAMPLE_REFERENCE_NOT_STORED"}]},
            "projectCreatedLocal":{"status":"extracted","value":"2026-01-02T03:04:05.000"},
            "flStudioTimeSpentMs":{"status":"extracted","value":3600000},
            "filesystemCreatedAtMs":{"status":"extracted","value":1000},
            "pluginReferences":{"coverage":"top-level-saved-references","items":[
                {"className":{"status":"extracted","value":"3x Osc"},
                    "name":{"status":"extracted","value":"3x Osc"},
                    "vendor":{"status":"unavailable","reason":"PLUGIN_VENDOR_NOT_STORED"}}]},
            "playlistPatternClips":{"status":"unsupported","reason":"PLAYLIST_CLIPS_UNVERIFIED_BUILD"},
            "playlistPatternEndTick":{"status":"unsupported","reason":"PLAYLIST_CLIPS_UNVERIFIED_BUILD"},
            "playlistPatternSpanBars":{"status":"unsupported","reason":"PLAYLIST_CLIPS_UNVERIFIED_BUILD"},
            "playlistPatternNominalSeconds":{"status":"unsupported","reason":"PLAYLIST_CLIPS_UNVERIFIED_BUILD"},
            "patterns":{"status":"unsupported","reason":"PATTERN_DETAILS_UNVERIFIED_BUILD"},
            "patternNoteCounts":{"status":"unsupported","reason":"PATTERN_NOTES_UNVERIFIED_BUILD","coverage":"stored-pattern-note-records"},
            "patternNoteSequences":{"status":"unsupported","reason":"PATTERN_NOTE_SEQUENCES_UNVERIFIED_BUILD","coverage":"stored-pattern-note-records"},
            "mixerInserts":{"count":{"status":"unsupported","reason":"MIXER_INSERT_UNVERIFIED_BUILD","coverage":"explicit-saved-mixer-insert-records"},
                "names":{"status":"unsupported","reason":"MIXER_INSERT_UNVERIFIED_BUILD","coverage":"explicit-saved-mixer-insert-records"}},
            "automationCounts":{"status":"unavailable","reason":"AUTOMATION_COUNTS_UNVERIFIED_BUILD"},
            "diagnostics":[],
            "provenance":{"state":"promoted-profile","contract":"era-profile-promotion-v1",
                "profileId":"FL21","profileVersion":1,"savedEra":"FL21_TO_23",
                "profileBuild":"21.2.2.3914"}
        });
        let (
            facts,
            channels,
            warnings,
            samples,
            plugins,
            patterns,
            notes,
            mixer,
            sequences,
            automation,
            provenance,
        ) = project(&raw.to_string()).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(
            serde_json::to_value(provenance).unwrap(),
            json!({"state":"promoted-profile","contract":"era-profile-promotion-v1",
                "profileId":"FL21","profileVersion":1,"savedEra":"FL21_TO_23",
                "profileBuild":"21.2.2.3914"})
        );
        let facts = serde_json::to_value(facts).unwrap();
        assert_eq!(facts[0]["value"], "21.2.2.3914");
        assert_eq!(facts[1]["value"], "130");
        assert_eq!(facts[2]["value"], "2");
        for key in [
            "projectCreatedLocal",
            "filesystemCreatedAtMs",
            "flStudioTimeSpentMs",
            "playlistPatternEndTick",
            "playlistPatternSpanBars",
            "playlistPatternNominalSeconds",
        ] {
            let fact = facts
                .as_array()
                .unwrap()
                .iter()
                .find(|fact| fact["key"] == key)
                .unwrap();
            assert_eq!(fact["status"], "unsupported", "{key}");
            assert!(fact["value"].is_null(), "{key}");
        }
        assert!(
            facts
                .as_array()
                .unwrap()
                .iter()
                .all(|fact| fact.get("provenance").is_none())
        );
        let channels = serde_json::to_value(channels).unwrap();
        assert_eq!(channels[0]["name"]["value"], "FIXCH01");
        assert!(channels[0]["name"].get("provenance").is_none());
        assert_eq!(channels[1]["name"]["status"], "unavailable");
        assert!(channels[0]["instrument"].get("provenance").is_none());
        let samples = serde_json::to_value(samples).unwrap();
        assert_eq!(samples[0]["status"], "extracted");
        assert_eq!(samples[1]["status"], "unavailable");
        assert!(
            samples
                .as_array()
                .unwrap()
                .iter()
                .all(|item| item.get("provenance").is_none())
        );
        assert!(plugins.is_none());
        assert_eq!(
            serde_json::to_value(patterns).unwrap(),
            json!({"state":"unsupported","reason":"not_saved"})
        );
        assert_eq!(
            serde_json::to_value(notes).unwrap(),
            json!({"state":"unsupported","reason":"not_saved"})
        );
        assert_eq!(
            serde_json::to_value(mixer).unwrap(),
            json!({"state":"unsupported","reason":"not_saved"})
        );
        assert_eq!(
            serde_json::to_value(sequences).unwrap(),
            json!({"state":"unsupported","reason":"not_saved"})
        );
        assert!(automation.is_none());

        for (pointer, replacement) in [
            ("/provenance/contract", json!("era-profile-promotion-v2")),
            ("/provenance/profileId", json!("FL20")),
            ("/provenance/profileVersion", json!(2)),
            ("/provenance/savedEra", json!("FL20")),
            ("/provenance/profileBuild", json!("21.2.3.4004")),
            ("/savedVersion", json!("21.2.3.4004")),
        ] {
            let mut bad = raw.clone();
            *bad.pointer_mut(pointer).unwrap() = replacement;
            assert!(project(&bad.to_string()).is_err(), "{pointer}");
        }
        let mut markerless = raw.clone();
        markerless.as_object_mut().unwrap().remove("provenance");
        assert!(project(&markerless.to_string()).is_err());

        let mut extra = raw.clone();
        extra["provenance"]["warning"] = json!("UNVERIFIED_SAVED_BUILD");
        assert!(project(&extra.to_string()).is_err());
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn promoted_snapshot_marks_partial_facts_and_warns_without_hiding_values() {
        // Constructed CB26-B stored shape (no genuine save): the payload the
        // storage layer persists for a promoted 26.1.1.5547 partial, with the
        // experimental provenance signal.
        let mut raw = json!({"projectionVersion":1,
            "contentSha256":"a".repeat(64),
            "savedVersion":"26.1.1.5547",
            "baseTempoBpm":{"status":"extracted","value":130.0},
            "channelCount":1,
            "channelNames":{"status":"extracted","items":[
                {"status":"extracted","value":"Compatibility Sampler"}]},
            "channelGeneratorNames":{"items":[
                {"status":"unsupported","reason":"GENERATOR_CLASS_UNVERIFIED"}]},
            "sampleReferences":{"status":"unavailable","reason":"SAMPLE_REFERENCE_NOT_STORED","items":[
                {"status":"unavailable","reason":"SAMPLE_REFERENCE_NOT_STORED"}]},
            "projectCreatedLocal":{"status":"unavailable","reason":"PROJECT_INFO_NOT_STORED"},
            "flStudioTimeSpentMs":{"status":"unavailable","reason":"PROJECT_INFO_NOT_STORED"},
            "filesystemCreatedAtMs":{"status":"extracted","value":1000},
            "pluginReferences":{"coverage":"top-level-saved-references","items":[]},
            "playlistPatternClips":{"status":"unavailable","reason":"PLAYLIST_DATA_NOT_STORED"},
            "playlistPatternEndTick":{"status":"unavailable","reason":"PLAYLIST_DATA_NOT_STORED"},
            "playlistPatternSpanBars":{"status":"unavailable","reason":"PLAYLIST_DATA_NOT_STORED"},
            "playlistPatternNominalSeconds":{"status":"unavailable","reason":"PLAYLIST_DATA_NOT_STORED"},
            "patterns":{"status":"unavailable","reason":"PATTERN_DATA_NOT_STORED"},
            "patternNoteCounts":{"status":"unavailable","reason":"PATTERN_DATA_NOT_STORED","coverage":"stored-pattern-note-records"},
            "patternNoteSequences":{"status":"unavailable","reason":"PATTERN_DATA_NOT_STORED","coverage":"stored-pattern-note-records"},
            "mixerInserts":{"count":{"status":"unavailable","reason":"MIXER_INSERT_DATA_NOT_STORED","coverage":"explicit-saved-mixer-insert-records"},
                "names":{"status":"unavailable","reason":"MIXER_INSERT_DATA_NOT_STORED","coverage":"explicit-saved-mixer-insert-records"}},
            "automationCounts":{"status":"unavailable","reason":"AUTOMATION_COUNTS_UNVERIFIED_LAYOUT"},
            "diagnostics":[],
            "provenance":{"state":"unverified-partial","savedEra":"FL2026",
                "warning":"UNVERIFIED_SAVED_BUILD","profileBuild":"26.1.0.5530"}});
        let (facts, channels, warnings, samples, ..) = project(&raw.to_string()).unwrap();
        let facts = serde_json::to_value(facts).unwrap();
        assert_eq!(facts[0]["value"], "26.1.1.5547");
        assert_eq!(facts[0]["provenance"], "partial");
        assert_eq!(facts[1]["provenance"], "partial");
        assert_eq!(facts[2]["provenance"], "partial");
        assert_eq!(facts[3]["provenance"], "unverified");
        assert_eq!(warnings, ["unverified_build"]);
        let channels = serde_json::to_value(channels).unwrap();
        assert_eq!(channels[0]["name"]["value"], "Compatibility Sampler");
        assert_eq!(channels[0]["name"]["provenance"], "partial");
        assert_eq!(channels[0]["instrument"]["status"], "unsupported");
        assert_eq!(channels[0]["instrument"]["provenance"], "unverified");
        let samples = serde_json::to_value(samples).unwrap();
        assert_eq!(samples[0]["provenance"], "unverified");
        // The same shapes under a verified version and without the signal
        // project exactly like a verified result: no markers, no warning.
        raw["savedVersion"] = json!("26.1.0.5530");
        raw.as_object_mut().unwrap().remove("provenance");
        let (facts, channels, warnings, ..) = project(&raw.to_string()).unwrap();
        let facts = serde_json::to_value(facts).unwrap();
        assert!(
            facts
                .as_array()
                .unwrap()
                .iter()
                .all(|fact| fact.get("provenance").is_none())
        );
        assert!(warnings.is_empty());
        let channels = serde_json::to_value(channels).unwrap();
        assert!(channels[0]["name"].get("provenance").is_none());
        // A tampered signal is rejected, never displayed as verified.
        let mut raw = raw.clone();
        raw["provenance"] = json!({"state":"unverified-partial","savedEra":"FL2024_TO_2025",
            "warning":"UNVERIFIED_SAVED_BUILD","profileBuild":"26.1.0.5530"});
        assert!(project(&raw.to_string()).is_err());
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn unverified_partial_provenance_cannot_downgrade_qualified_builds() {
        for (version, saved_era, profile_build) in [
            ("24.1.0.4225", "FL2024_TO_2025", "25.1.3.4922"),
            ("25.1.3.4922", "FL2024_TO_2025", "25.1.3.4922"),
            ("26.1.0.5530", "FL2026", "26.1.0.5530"),
        ] {
            let mut raw = payload();
            raw["savedVersion"] = json!(version);
            raw["provenance"] = json!({
                "state":"unverified-partial",
                "savedEra":saved_era,
                "warning":"UNVERIFIED_SAVED_BUILD",
                "profileBuild":profile_build
            });
            assert!(
                project(&raw.to_string()).is_err(),
                "qualified build accepted as unverified partial: {version}"
            );
        }

        let mut unverified = payload();
        unverified["savedVersion"] = json!("26.1.1.5547");
        unverified["provenance"] = json!({
            "state":"unverified-partial",
            "savedEra":"FL2026",
            "warning":"UNVERIFIED_SAVED_BUILD",
            "profileBuild":"26.1.0.5530"
        });
        assert!(project(&unverified.to_string()).is_ok());
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn promoted_experimental_snapshot_accepts_demoted_generators_but_rejects_inferred_claims() {
        let mut raw = payload();
        raw["savedVersion"] = json!("26.1.1.5547");
        raw["provenance"] = json!({
            "state":"unverified-partial",
            "savedEra":"FL2026",
            "warning":"UNVERIFIED_SAVED_BUILD",
            "profileBuild":"26.1.0.5530"
        });
        raw["channelGeneratorNames"] = json!({"items":[
            {"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"},
            {"status":"extracted","value":"3x Osc"},
            {"status":"unsupported","reason":"GENERATOR_NAMES_UNVERIFIED_BUILD"}
        ]});
        let (_, channels, warnings, ..) = project(&raw.to_string()).unwrap();
        assert_eq!(warnings, ["unverified_build"]);
        let channels = serde_json::to_value(channels).unwrap();
        assert_eq!(channels[0]["instrument"]["status"], "unsupported");
        assert_eq!(channels[0]["instrument"]["provenance"], "unverified");
        assert_eq!(channels[1]["instrument"]["status"], "extracted");
        assert_eq!(channels[1]["instrument"]["value"], "3x Osc");
        assert_eq!(channels[1]["instrument"]["provenance"], "partial");
        assert_eq!(channels[2]["instrument"]["status"], "unsupported");

        let mut forged_generator = raw.clone();
        forged_generator["channelGeneratorNames"]["items"][0] = json!({
            "status":"inferred","value":"Sampler",
            "method":"sampler-generator-default-for-known-build","confidence":"high"
        });
        assert!(project(&forged_generator.to_string()).is_err());

        let mut forged_name = raw.clone();
        forged_name["channelNames"]["items"][0] = json!({
            "status":"inferred","value":"Sampler",
            "method":"sampler-label-for-known-build","confidence":"high"
        });
        assert!(project(&forged_name.to_string()).is_err());
    }

    #[test]
    #[cfg(feature = "saved-project-details")]
    fn scalar_facts_reject_contradictory_metadata_and_bound_float_display_text() {
        for (fact, extra) in [
            ("baseTempoBpm", "confidence"),
            ("baseTempoBpm", "method"),
            ("baseTempoBpm", "items"),
            ("baseTempoBpm", "assumptions"),
            ("flStudioTimeSpentMs", "confidence"),
            ("flStudioTimeSpentMs", "items"),
            ("playlistPatternEndTick", "assumptions"),
            ("playlistPatternSpanBars", "assumptions"),
        ] {
            let mut raw = payload();
            raw[fact][extra] = json!("contradictory");
            assert!(project(&raw.to_string()).is_err(), "{fact}/{extra}");
        }

        let mut raw = payload();
        raw["playlistPatternSpanBars"]["value"] = json!(-0.0);
        let facts = serde_json::to_value(project(&raw.to_string()).unwrap().0).unwrap();
        assert_eq!(facts[7]["value"], "0");

        let mut raw = payload();
        raw["playlistPatternSpanBars"]["value"] = json!(f64::from_bits(1));
        assert!(project(&raw.to_string()).is_err());
    }
}
