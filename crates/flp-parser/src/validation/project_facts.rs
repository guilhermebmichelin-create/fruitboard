//! Extended projection for the owner's project-facts request (#232).
use super::*;

pub(super) const FIELDS: [&str; 9] = [
    "genre",
    "projectCreatedLocal",
    "flStudioTimeSpentMs",
    "filesystemCreatedAtMs",
    "pluginReferences",
    "playlistPatternClips",
    "playlistPatternEndTick",
    "playlistPatternNominalSeconds",
    "playlistPatternSpanBars",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectReason {
    FieldNotInProfile,
    ProjectInfoNotStored,
    ProjectInfoLayoutUnsupported,
    MultipleProjectInfoRecords,
    ProjectCreationDateInvalid,
    ProjectTimeSpentInvalid,
    FilesystemCreationTimeUnavailable,
    PluginNameNotStored,
    PluginVendorNotStored,
    PluginNameEncodingUnsupported,
    VstMetadataUnsupported,
    MultipleVstMetadataRecords,
    PlaylistClipsUnverifiedBuild,
    MultipleArrangementsUnverified,
    PlaylistDataNotStored,
    PlaylistClipLayoutUnverified,
    PlaylistClipKindUnverified,
    PlaylistClipLimit,
    PlaylistPatternReferenceUnverified,
    ZeroLengthPlaylistClipUnverified,
    PlaylistPositionOverflow,
    NoPlaylistPatternClips,
    PpqUnverified,
    MeterUnverified,
    BaseTempoAbsent,
    GenreNotStored,
    GenreEncodingUnverified,
    GenreEncodingUnsupported,
    MultipleGenreRecords,
}

fn reason(value: &Value) -> Result<ProjectReason, ValidationError> {
    Ok(match value.as_str().ok_or(ValidationError::InvalidReply)? {
        "FIELD_NOT_IN_PROFILE" => ProjectReason::FieldNotInProfile,
        "PROJECT_INFO_NOT_STORED" => ProjectReason::ProjectInfoNotStored,
        "PROJECT_INFO_LAYOUT_UNSUPPORTED" => ProjectReason::ProjectInfoLayoutUnsupported,
        "MULTIPLE_PROJECT_INFO_RECORDS" => ProjectReason::MultipleProjectInfoRecords,
        "PROJECT_CREATION_DATE_INVALID" => ProjectReason::ProjectCreationDateInvalid,
        "PROJECT_TIME_SPENT_INVALID" => ProjectReason::ProjectTimeSpentInvalid,
        "FILESYSTEM_CREATION_TIME_UNAVAILABLE" => ProjectReason::FilesystemCreationTimeUnavailable,
        "PLUGIN_NAME_NOT_STORED" => ProjectReason::PluginNameNotStored,
        "PLUGIN_VENDOR_NOT_STORED" => ProjectReason::PluginVendorNotStored,
        "PLUGIN_NAME_ENCODING_UNSUPPORTED" => ProjectReason::PluginNameEncodingUnsupported,
        "VST_METADATA_UNSUPPORTED" => ProjectReason::VstMetadataUnsupported,
        "MULTIPLE_VST_METADATA_RECORDS" => ProjectReason::MultipleVstMetadataRecords,
        "PLAYLIST_CLIPS_UNVERIFIED_BUILD" => ProjectReason::PlaylistClipsUnverifiedBuild,
        "MULTIPLE_ARRANGEMENTS_UNVERIFIED" => ProjectReason::MultipleArrangementsUnverified,
        "PLAYLIST_DATA_NOT_STORED" => ProjectReason::PlaylistDataNotStored,
        "PLAYLIST_CLIP_LAYOUT_UNVERIFIED" => ProjectReason::PlaylistClipLayoutUnverified,
        "PLAYLIST_CLIP_LIMIT" => ProjectReason::PlaylistClipLimit,
        "PLAYLIST_CLIP_KIND_UNVERIFIED" => ProjectReason::PlaylistClipKindUnverified,
        "PLAYLIST_PATTERN_REFERENCE_UNVERIFIED" => {
            ProjectReason::PlaylistPatternReferenceUnverified
        }
        "ZERO_LENGTH_PLAYLIST_CLIP_UNVERIFIED" => ProjectReason::ZeroLengthPlaylistClipUnverified,
        "PLAYLIST_POSITION_OVERFLOW" => ProjectReason::PlaylistPositionOverflow,
        "NO_PLAYLIST_PATTERN_CLIPS" => ProjectReason::NoPlaylistPatternClips,
        "PPQ_UNVERIFIED" => ProjectReason::PpqUnverified,
        "METER_UNVERIFIED" => ProjectReason::MeterUnverified,
        "BASE_TEMPO_ABSENT" => ProjectReason::BaseTempoAbsent,
        "GENRE_NOT_STORED" => ProjectReason::GenreNotStored,
        "GENRE_ENCODING_UNVERIFIED" => ProjectReason::GenreEncodingUnverified,
        "GENRE_ENCODING_UNSUPPORTED" => ProjectReason::GenreEncodingUnsupported,
        "MULTIPLE_GENRE_RECORDS" => ProjectReason::MultipleGenreRecords,
        _ => return Err(ValidationError::InvalidReply),
    })
}

fn exact_shape(value: &Value, fields: &[&str]) -> Result<(), ValidationError> {
    let object = value.as_object().ok_or(ValidationError::InvalidReply)?;
    if object.len() != fields.len() || fields.iter().any(|field| !object.contains_key(*field)) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectInference {
    SamplerDefault,
    ConstantBaseTempo,
    VerifiedMeter,
}

pub enum ProjectField<T> {
    Extracted(T),
    Inferred { value: T, method: ProjectInference },
    Unavailable(ProjectReason),
    Unsupported(ProjectReason),
}

impl<T> ProjectField<T> {
    pub fn value(&self) -> Option<&T> {
        match self {
            Self::Extracted(value) | Self::Inferred { value, .. } => Some(value),
            _ => None,
        }
    }
}

pub struct PluginReference {
    class_name: ProjectField<String>,
    name: ProjectField<String>,
    vendor: ProjectField<String>,
}
impl PluginReference {
    pub fn class_name(&self) -> &ProjectField<String> {
        &self.class_name
    }
    pub fn name(&self) -> &ProjectField<String> {
        &self.name
    }
    pub fn vendor(&self) -> &ProjectField<String> {
        &self.vendor
    }
}

/// All private text is accessible explicitly; no automatic Debug/Serialize.
pub struct ValidatedProjectMetadata {
    initial: ValidatedMetadata,
    file_size_bytes: u64,
    file_modified_at_ms: u64,
    filesystem_created_at_ms: ProjectField<u64>,
    project_created_local: ProjectField<String>,
    fl_studio_time_spent_ms: ProjectField<u64>,
    plugins: Vec<PluginReference>,
    channel_generators: ChannelGenerators,
    patterns: SavedPatterns,
    pattern_note_counts: PatternNoteCounts,
    pattern_note_sequences: PatternNoteSequences,
    mixer_inserts: SavedMixerInserts,
    automation_counts: SavedAutomationCounts,
    automation_details: SavedAutomationDetails,
    arrangement_end_tick: ProjectField<u32>,
    arrangement_span_bars: ProjectField<f64>,
    arrangement_estimated_seconds: ProjectField<f64>,
    genre: ProjectField<String>,
}
impl ValidatedProjectMetadata {
    pub fn initial(&self) -> &ValidatedMetadata {
        &self.initial
    }
    /// Provenance of this snapshot, shared with the initial projection:
    /// verified snapshots are unchanged, promoted ones carry the era.
    pub fn provenance(&self) -> SnapshotProvenance {
        self.initial.provenance()
    }
    pub fn file_size_bytes(&self) -> u64 {
        self.file_size_bytes
    }
    pub fn file_modified_at_ms(&self) -> u64 {
        self.file_modified_at_ms
    }
    pub fn filesystem_created_at_ms(&self) -> &ProjectField<u64> {
        &self.filesystem_created_at_ms
    }
    /// Saved local wall time, with no invented UTC offset.
    pub fn project_created_local(&self) -> &ProjectField<String> {
        &self.project_created_local
    }
    /// FL Studio's saved counter, not independently tracked work.
    pub fn fl_studio_time_spent_ms(&self) -> &ProjectField<u64> {
        &self.fl_studio_time_spent_ms
    }
    /// Top-level saved references; not an exhaustive nested/installed inventory.
    pub fn plugins(&self) -> &[PluginReference] {
        &self.plugins
    }
    pub fn channel_generators(&self) -> &ChannelGenerators {
        &self.channel_generators
    }
    pub fn patterns(&self) -> &SavedPatterns {
        &self.patterns
    }
    pub fn pattern_note_counts(&self) -> &PatternNoteCounts {
        &self.pattern_note_counts
    }
    pub fn automation_counts(&self) -> SavedAutomationCounts {
        self.automation_counts
    }
    pub fn automation_details(&self) -> &SavedAutomationDetails {
        &self.automation_details
    }
    pub fn pattern_note_sequences(&self) -> &PatternNoteSequences {
        &self.pattern_note_sequences
    }
    pub fn mixer_inserts(&self) -> &SavedMixerInserts {
        &self.mixer_inserts
    }
    pub fn arrangement_end_tick(&self) -> &ProjectField<u32> {
        &self.arrangement_end_tick
    }
    pub fn arrangement_span_bars(&self) -> &ProjectField<f64> {
        &self.arrangement_span_bars
    }
    pub fn arrangement_estimated_seconds(&self) -> &ProjectField<f64> {
        &self.arrangement_estimated_seconds
    }
    /// The saved Genre text; an extracted empty string is a confirmed
    /// empty field, distinct from unavailable or unsupported analysis.
    pub fn genre(&self) -> &ProjectField<String> {
        &self.genre
    }
}

pub enum ValidatedProjectReply {
    Metadata(Box<ValidatedProjectMetadata>),
    Failed(ParserCode),
    UnsupportedSavedVersion(String),
    Rejected(ParserCode),
}

fn absent<T>(
    value: &Value,
    unavailable: &[ProjectReason],
    unsupported: &[ProjectReason],
) -> Result<ProjectField<T>, ValidationError> {
    let status = value["status"]
        .as_str()
        .ok_or(ValidationError::InvalidReply)?;
    field_shape(value, status)?;
    if value.get("items").is_some() {
        return Err(ValidationError::InvalidReply);
    }
    let code = reason(&value["reason"])?;
    match status {
        "unavailable" if unavailable.contains(&code) => Ok(ProjectField::Unavailable(code)),
        "unsupported" if unsupported.contains(&code) => Ok(ProjectField::Unsupported(code)),
        _ => Err(ValidationError::InvalidReply),
    }
}

fn integer(
    value: &Value,
    maximum: u64,
    unavailable: &[ProjectReason],
    unsupported: &[ProjectReason],
) -> Result<ProjectField<u64>, ValidationError> {
    if value["status"] != "extracted" {
        return absent(value, unavailable, unsupported);
    }
    let number = scalar(value)?
        .as_u64()
        .filter(|value| *value <= maximum)
        .ok_or(ValidationError::InvalidReply)?;
    Ok(ProjectField::Extracted(number))
}

fn local_date_shape(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 23
        || !bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'.',
            _ => byte.is_ascii_digit(),
        })
    {
        return false;
    }
    let number = |start, end| value[start..end].parse::<u32>().unwrap_or(u32::MAX);
    let year = number(0, 4);
    let month = number(5, 7);
    let day = number(8, 10);
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let limit = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    (1900..=9999).contains(&year)
        && day > 0
        && day <= limit
        && number(11, 13) < 24
        && number(14, 16) < 60
        && number(17, 19) < 60
}

fn project_created(value: &Value) -> Result<ProjectField<String>, ValidationError> {
    if value["status"] != "extracted" {
        return absent(
            value,
            &[ProjectReason::ProjectInfoNotStored],
            &[
                ProjectReason::ProjectInfoLayoutUnsupported,
                ProjectReason::MultipleProjectInfoRecords,
                ProjectReason::ProjectCreationDateInvalid,
            ],
        );
    }
    let date = scalar(value)?
        .as_str()
        .filter(|value| local_date_shape(value))
        .ok_or(ValidationError::InvalidReply)?;
    if value["timezone"] != "unspecified-local" {
        return Err(ValidationError::InvalidReply);
    }
    Ok(ProjectField::Extracted(date.to_owned()))
}

fn genre(value: &Value) -> Result<ProjectField<String>, ValidationError> {
    if value["status"] != "extracted" {
        return absent(
            value,
            &[ProjectReason::GenreNotStored],
            &[
                ProjectReason::GenreEncodingUnverified,
                ProjectReason::GenreEncodingUnsupported,
                ProjectReason::MultipleGenreRecords,
            ],
        );
    }
    let text = text(scalar(value)?, false)?;
    if crate::display_text::is_unsafe_display_text(&text, crate::display_text::U2065Policy::Allow) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(ProjectField::Extracted(text))
}

fn plugin_text(
    value: &Value,
    vendor: bool,
    build: &str,
) -> Result<ProjectField<String>, ValidationError> {
    if value["status"] == "extracted" {
        return Ok(ProjectField::Extracted(text(scalar(value)?, true)?));
    }
    if !vendor && value["status"] == "inferred" {
        field_shape(value, "inferred")?;
        if !matches!(build, "25.1.3.4922" | "26.1.0.5530")
            || value["value"] != "Sampler"
            || value["method"] != "sampler-default-for-known-build"
            || value["confidence"] != "high"
            || value.get("items").is_some()
        {
            return Err(ValidationError::InvalidReply);
        }
        return Ok(ProjectField::Inferred {
            value: "Sampler".into(),
            method: ProjectInference::SamplerDefault,
        });
    }
    absent(
        value,
        &[if vendor {
            ProjectReason::PluginVendorNotStored
        } else {
            ProjectReason::PluginNameNotStored
        }],
        &[
            ProjectReason::PluginNameEncodingUnsupported,
            ProjectReason::VstMetadataUnsupported,
            ProjectReason::MultipleVstMetadataRecords,
        ],
    )
}

fn plugins(
    value: &Value,
    build: &str,
    event_count: u64,
) -> Result<Vec<PluginReference>, ValidationError> {
    let values = scalar(value)?
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if value["coverage"] != "top-level-saved-references" {
        return Err(ValidationError::InvalidReply);
    }
    if values.len() > crate::plugin_references::MAX_PLUGIN_REFERENCES
        || values.len() as u64 > event_count
    {
        return Err(ValidationError::LimitExceeded);
    }
    values
        .iter()
        .map(|value| {
            exact_shape(value, &["className", "name", "vendor"])?;
            let class_name = plugin_text(&value["className"], false, build)?;
            if matches!(class_name, ProjectField::Inferred { .. }) {
                return Err(ValidationError::InvalidReply);
            }
            let name = plugin_text(&value["name"], false, build)?;
            let vendor = plugin_text(&value["vendor"], true, build)?;
            let vendor_absent = matches!(
                vendor,
                ProjectField::Unavailable(ProjectReason::PluginVendorNotStored)
            );
            let consistent = match &class_name {
                ProjectField::Extracted(class) if class == "Fruity Wrapper" => {
                    match (&name, &vendor) {
                        (ProjectField::Extracted(_), ProjectField::Extracted(_))
                        | (ProjectField::Extracted(_), ProjectField::Unavailable(_))
                        | (ProjectField::Unavailable(_), ProjectField::Extracted(_))
                        | (ProjectField::Unavailable(_), ProjectField::Unavailable(_)) => true,
                        (
                            ProjectField::Unsupported(ProjectReason::VstMetadataUnsupported),
                            ProjectField::Unavailable(_),
                        ) => true, // Wrapper name with no saved metadata record.
                        (ProjectField::Unsupported(left), ProjectField::Unsupported(right)) => {
                            left == right
                                && matches!(
                                    left,
                                    ProjectReason::VstMetadataUnsupported
                                        | ProjectReason::MultipleVstMetadataRecords
                                )
                        }
                        _ => false,
                    }
                }
                ProjectField::Extracted(class) => {
                    matches!(&name, ProjectField::Extracted(name) if name == class) && vendor_absent
                }
                ProjectField::Unavailable(ProjectReason::PluginNameNotStored) => {
                    matches!(name, ProjectField::Inferred { .. }) && vendor_absent
                }
                ProjectField::Unsupported(ProjectReason::PluginNameEncodingUnsupported) => {
                    matches!(
                        name,
                        ProjectField::Unsupported(ProjectReason::PluginNameEncodingUnsupported)
                    ) && vendor_absent
                }
                _ => false,
            };
            if !consistent {
                return Err(ValidationError::InvalidReply);
            }
            Ok(PluginReference {
                class_name,
                name,
                vendor,
            })
        })
        .collect()
}

const PLAYLIST_UNSUPPORTED: [ProjectReason; 9] = [
    ProjectReason::PlaylistClipsUnverifiedBuild,
    ProjectReason::MultipleArrangementsUnverified,
    ProjectReason::PlaylistClipLayoutUnverified,
    ProjectReason::PlaylistClipKindUnverified,
    ProjectReason::PlaylistClipLimit,
    ProjectReason::PlaylistPatternReferenceUnverified,
    ProjectReason::ZeroLengthPlaylistClipUnverified,
    ProjectReason::PlaylistPositionOverflow,
    ProjectReason::MeterUnverified,
];

fn arrangement_end(value: &Value, maximum: usize) -> Result<ProjectField<u32>, ValidationError> {
    let clips = &value["playlistPatternClips"];
    if clips["status"] != "extracted" {
        let state: ProjectField<u32> = absent(
            clips,
            &[ProjectReason::PlaylistDataNotStored],
            &PLAYLIST_UNSUPPORTED,
        )?;
        let end: ProjectField<u32> = absent(
            &value["playlistPatternEndTick"],
            &[ProjectReason::PlaylistDataNotStored],
            &PLAYLIST_UNSUPPORTED,
        )?;
        if std::mem::discriminant(&state) != std::mem::discriminant(&end)
            || clips["reason"] != value["playlistPatternEndTick"]["reason"]
        {
            return Err(ValidationError::InvalidReply);
        }
        return Ok(end);
    }
    let clips = scalar(clips)?
        .as_array()
        .ok_or(ValidationError::InvalidReply)?;
    if clips.len() > maximum {
        return Err(ValidationError::LimitExceeded);
    }
    let mut end = None;
    for clip in clips {
        exact_shape(
            clip,
            &["patternId", "startTick", "lengthTick", "trackToken"],
        )?;
        let integer = |name| {
            clip[name]
                .as_u64()
                .and_then(|number| u32::try_from(number).ok())
                .ok_or(ValidationError::InvalidReply)
        };
        let id = integer("patternId")?;
        let start = integer("startTick")?;
        let length = integer("lengthTick")?;
        integer("trackToken")?;
        if id == 0 || id > u16::MAX as u32 || length == 0 {
            return Err(ValidationError::InvalidReply);
        }
        let position = start
            .checked_add(length)
            .ok_or(ValidationError::InvalidReply)?;
        end = Some(end.map_or(position, |previous: u32| previous.max(position)));
    }
    match end {
        Some(end) if scalar(&value["playlistPatternEndTick"])?.as_u64() == Some(u64::from(end)) => {
            Ok(ProjectField::Extracted(end))
        }
        Some(_) => Err(ValidationError::InvalidReply),
        None => absent(
            &value["playlistPatternEndTick"],
            &[ProjectReason::NoPlaylistPatternClips],
            &[],
        ),
    }
}

fn estimate(
    value: &Value,
    end: &ProjectField<u32>,
    tempo: &Field<f64>,
    bars: bool,
) -> Result<ProjectField<f64>, ValidationError> {
    if value["status"] == "inferred" {
        field_shape(value, "inferred")?;
        let end = *end.value().ok_or(ValidationError::InvalidReply)?;
        let expected = if bars {
            f64::from(end) / 384.0
        } else {
            let Field::Extracted(bpm) = tempo else {
                return Err(ValidationError::InvalidReply);
            };
            f64::from(end) / 96.0 * 60.0 / bpm
        };
        let number = value["value"]
            .as_f64()
            .filter(|n| n.is_finite() && (*n - expected).abs() <= expected.abs().max(1.0) * 1e-12)
            .ok_or(ValidationError::InvalidReply)?;
        let method = if bars {
            "pattern-clip-span-at-verified-meter"
        } else {
            "constant-base-tempo-over-pattern-clips"
        };
        if value["method"] != method || value["confidence"] != "low" || value.get("items").is_some()
        {
            return Err(ValidationError::InvalidReply);
        }
        if !bars
            && value["assumptions"]
                != serde_json::json!([
                    "tempo remains at base BPM",
                    "only verified pattern clips define span"
                ])
        {
            return Err(ValidationError::InvalidReply);
        }
        return Ok(ProjectField::Inferred {
            value: number,
            method: if bars {
                ProjectInference::VerifiedMeter
            } else {
                ProjectInference::ConstantBaseTempo
            },
        });
    }
    let field = absent(
        value,
        &[
            ProjectReason::PlaylistDataNotStored,
            ProjectReason::NoPlaylistPatternClips,
            ProjectReason::BaseTempoAbsent,
        ],
        &[
            ProjectReason::PlaylistClipsUnverifiedBuild,
            ProjectReason::MultipleArrangementsUnverified,
            ProjectReason::PlaylistClipLayoutUnverified,
            ProjectReason::PlaylistClipKindUnverified,
            ProjectReason::PlaylistClipLimit,
            ProjectReason::PlaylistPatternReferenceUnverified,
            ProjectReason::ZeroLengthPlaylistClipUnverified,
            ProjectReason::PlaylistPositionOverflow,
            ProjectReason::PpqUnverified,
            ProjectReason::MeterUnverified,
        ],
    )?;
    match (&field, end) {
        (ProjectField::Unavailable(left), ProjectField::Unavailable(right))
        | (ProjectField::Unsupported(left), ProjectField::Unsupported(right))
            if left == right => {}
        (
            ProjectField::Unsupported(
                ProjectReason::PpqUnverified | ProjectReason::MeterUnverified,
            ),
            ProjectField::Extracted(_),
        ) => {}
        (ProjectField::Unavailable(ProjectReason::BaseTempoAbsent), ProjectField::Extracted(_))
            if !bars && matches!(tempo, Field::Unavailable(MissingReason::BaseTempoAbsent)) => {}
        _ => return Err(ValidationError::InvalidReply),
    }
    Ok(field)
}

/// The full projection requires a descriptor advertising every project field.
/// Initial-only callers can continue using validate_reply unchanged.
pub fn validate_project_reply(
    reply: ProtocolReply,
    capabilities: &ParserCapabilities,
    captured: &ParseContext,
    current: &ParseContext,
) -> Result<ValidatedProjectReply, ValidationError> {
    validate_project_reply_with_policy(
        reply,
        capabilities,
        captured,
        current,
        UnverifiedBuildPolicy::Discard,
    )
}

/// Policy-aware full projection. With
/// [`UnverifiedBuildPolicy::PromotePartial`], fail-soft replies from a
/// promotable era are validated against the representative profile grammar
/// and returned with partial provenance; verified builds take the identical
/// path as [`validate_project_reply`].
pub fn validate_project_reply_with_policy(
    reply: ProtocolReply,
    capabilities: &ParserCapabilities,
    captured: &ParseContext,
    current: &ParseContext,
    policy: UnverifiedBuildPolicy,
) -> Result<ValidatedProjectReply, ValidationError> {
    if !capabilities.project_facts {
        return Err(ValidationError::InvalidCapabilities);
    }
    // Keep the original JSON only within this call; neither returned type carries it.
    let raw = match &reply {
        ProtocolReply::Result(value) => Some(value.clone()),
        _ => None,
    };
    let initial = match validate_reply_with_policy(reply, capabilities, captured, current, policy)?
    {
        ValidatedReply::Metadata(value) => value,
        ValidatedReply::Failed(code) => {
            if capabilities.automation_counts {
                automation_counts::terminal(
                    &raw.as_ref().ok_or(ValidationError::InvalidReply)?["automationCounts"],
                    "failed",
                    code.as_str(),
                )?;
            }
            if capabilities.automation_details {
                automation_details::terminal(
                    &raw.as_ref().ok_or(ValidationError::InvalidReply)?["automationDetails"],
                    "failed",
                    code.as_str(),
                )?;
            }
            if capabilities.mixer_limits.is_some() {
                let raw = raw.as_ref().ok_or(ValidationError::InvalidReply)?;
                mixer_inserts::validate_failed(
                    &raw["mixerInsertCount"],
                    &raw["mixerInsertNames"],
                    code.as_str(),
                )?;
            }
            if capabilities.sequence_limits.is_some() {
                note_sequences::terminal(
                    &raw.as_ref().ok_or(ValidationError::InvalidReply)?["patternNoteSequences"],
                    "failed",
                    code.as_str(),
                )?;
            }
            return Ok(ValidatedProjectReply::Failed(code));
        }
        ValidatedReply::UnsupportedSavedVersion(value) => {
            // Generic fail-soft replies (outcome complete/partial) carry
            // untrusted extension fields that validation discards wholesale;
            // only the legacy hard-refusal shape (outcome unsupported) gets
            // the terminal extension checks below.
            let generic = raw
                .as_ref()
                .is_some_and(|value| value["outcome"] != "unsupported");
            if generic {
                return Ok(ValidatedProjectReply::UnsupportedSavedVersion(value));
            }
            if capabilities.automation_counts {
                automation_counts::terminal(
                    &raw.as_ref().ok_or(ValidationError::InvalidReply)?["automationCounts"],
                    "unsupported",
                    "UNSUPPORTED_SAVED_VERSION",
                )?;
            }
            if capabilities.automation_details {
                automation_details::terminal(
                    &raw.as_ref().ok_or(ValidationError::InvalidReply)?["automationDetails"],
                    "unsupported",
                    "UNSUPPORTED_SAVED_VERSION",
                )?;
            }
            if capabilities.sequence_limits.is_some() {
                note_sequences::terminal(
                    &raw.as_ref().ok_or(ValidationError::InvalidReply)?["patternNoteSequences"],
                    "unsupported",
                    "UNSUPPORTED_SAVED_VERSION",
                )?;
            }
            if capabilities.mixer_limits.is_some() {
                let raw = raw.as_ref().ok_or(ValidationError::InvalidReply)?;
                mixer_inserts::validate(
                    &raw["mixerInsertCount"],
                    &raw["mixerInsertNames"],
                    capabilities.mixer_limits,
                    &value,
                )?;
            }
            return Ok(ValidatedProjectReply::UnsupportedSavedVersion(value));
        }
        ValidatedReply::Rejected(code) => return Ok(ValidatedProjectReply::Rejected(code)),
    };
    let profile = match initial.provenance() {
        SnapshotProvenance::PromotedProfile(profile) => Some(profile),
        SnapshotProvenance::Verified | SnapshotProvenance::UnverifiedPartial { .. } => None,
    };
    // A promoted profile grants authority only for its registered field list.
    // Other builds retain their existing capability and era validation.
    let profile_allows =
        |field: &str| profile.is_none_or(|profile| profile.fields().contains(&field));
    let raw = raw.ok_or(ValidationError::InvalidReply)?;
    // Structural gates mirror the qualified grammar of an experimental
    // representative or of the explicitly admitted exact build; inference-
    // gated text keeps the actual version so a spoofed default can never be
    // accepted.
    let saved_version = initial.saved_version().to_owned();
    let (grammar_build, unverified_experimental): (&str, bool) = match initial.provenance() {
        SnapshotProvenance::Verified => (&saved_version, false),
        SnapshotProvenance::UnverifiedPartial { era } => (era.profile_build(), true),
        SnapshotProvenance::PromotedProfile(profile) => (
            (*profile)
                .admitted_build(&saved_version)
                .ok_or(ValidationError::InvalidReply)?,
            false,
        ),
    };
    let automation_counts = automation_counts::validate(
        &raw["automationCounts"],
        capabilities.automation_counts && profile_allows("automationCounts"),
        grammar_build,
        initial.channel_count(),
    )?;
    let automation_details = automation_details::validate(
        &raw["automationDetails"],
        capabilities.automation_details && profile_allows("automationDetails"),
        // Unlike the structural grammar gates above, automationDetails is
        // qualified only for the exact saved build. An era/profile
        // representative must never authorize extraction for another build.
        &saved_version,
        initial.channel_count(),
        crate::SCHEMA_VERSION,
    )?;
    if let (
        SavedAutomationCounts::Extracted {
            object_count,
            point_count,
        },
        SavedAutomationDetails::Extracted(details),
    ) = (&automation_counts, &automation_details)
    {
        let detail_object_count =
            u64::try_from(details.len()).map_err(|_| ValidationError::InvalidReply)?;
        let detail_point_count = details
            .iter()
            .try_fold(0_u64, |sum, detail| sum.checked_add(detail.point_count()))
            .ok_or(ValidationError::InvalidReply)?;
        if *object_count != detail_object_count || *point_count != detail_point_count {
            return Err(ValidationError::InvalidReply);
        }
    }
    let plugins = if profile_allows("pluginReferences") {
        plugins(
            &raw["pluginReferences"],
            initial.saved_version(),
            raw["eventCount"]
                .as_u64()
                .ok_or(ValidationError::InvalidReply)?,
        )?
    } else {
        Vec::new()
    };
    let plugin_names = plugins
        .iter()
        .filter_map(|plugin| match plugin.name() {
            ProjectField::Extracted(name) => Some(name.as_str()),
            _ => None,
        })
        .collect();
    let channel_generators = channel_generators::validate(
        &raw["channelGeneratorNames"],
        capabilities.channel_generators && profile_allows("channelGeneratorNames"),
        grammar_build,
        initial.channel_count() as usize,
        &plugin_names,
    )?;
    // An empty generator slot on an unverified experimental build must not
    // inherit the qualified-build Sampler default: demote the inference to
    // absent. Only names actually stored in the file keep partial provenance.
    let channel_generators = match (unverified_experimental, channel_generators) {
        (true, ChannelGenerators::Items(items)) => ChannelGenerators::Items(
            items
                .into_iter()
                .map(|entry| match entry {
                    ChannelGenerator::InferredSampler => ChannelGenerator::Unsupported(
                        channel_generators::GeneratorReason::UnverifiedBuild,
                    ),
                    kept => kept,
                })
                .collect(),
        ),
        (_, generators) => generators,
    };
    let genre = if profile_allows("genre") {
        genre(&raw["genre"])?
    } else {
        ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
    };
    let project_created_local = if profile_allows("projectCreatedLocal") {
        project_created(&raw["projectCreatedLocal"])?
    } else {
        ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
    };
    let patterns = patterns::validate(
        &raw["patternCount"],
        &raw["patternNames"],
        capabilities.patterns && profile_allows("patternCount") && profile_allows("patternNames"),
        grammar_build,
        capabilities.max_patterns,
    )?;
    let pattern_note_counts = pattern_notes::validate(
        &raw["patternNoteCounts"],
        capabilities
            .note_limits
            .filter(|_| profile_allows("patternNoteCounts")),
        grammar_build,
        &patterns,
    )?;
    let sequence_limits = capabilities
        .sequence_limits
        .filter(|_| profile_allows("patternNoteSequences"));
    if sequence_limits.is_some()
        && serde_json::to_vec(&raw)
            .map_err(|_| ValidationError::InvalidReply)?
            .len()
            > 256 * 1024
    {
        return Err(ValidationError::LimitExceeded);
    }
    let pattern_note_sequences = note_sequences::validate(
        &raw["patternNoteSequences"],
        sequence_limits,
        grammar_build,
        &patterns,
        &pattern_note_counts,
        initial.channel_count() as usize,
    )?;
    let fl_studio_time_spent_ms = if profile_allows("flStudioTimeSpentMs") {
        integer(
            &raw["flStudioTimeSpentMs"],
            255_611_462_399_999,
            &[ProjectReason::ProjectInfoNotStored],
            &[
                ProjectReason::ProjectInfoLayoutUnsupported,
                ProjectReason::MultipleProjectInfoRecords,
                ProjectReason::ProjectTimeSpentInvalid,
            ],
        )?
    } else {
        ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
    };
    let mixer_inserts = mixer_inserts::validate(
        &raw["mixerInsertCount"],
        &raw["mixerInsertNames"],
        capabilities
            .mixer_limits
            .filter(|_| profile_allows("mixerInsertCount") && profile_allows("mixerInsertNames")),
        grammar_build,
    )?;
    for code in [
        ProjectReason::ProjectInfoNotStored,
        ProjectReason::ProjectInfoLayoutUnsupported,
        ProjectReason::MultipleProjectInfoRecords,
    ] {
        let created = matches!(&project_created_local,ProjectField::Unavailable(value)|ProjectField::Unsupported(value) if *value==code);
        let spent = matches!(&fl_studio_time_spent_ms,ProjectField::Unavailable(value)|ProjectField::Unsupported(value) if *value==code);
        if created != spent {
            return Err(ValidationError::InvalidReply);
        }
    }
    let filesystem_created_at_ms = if profile_allows("filesystemCreatedAtMs") {
        integer(
            &raw["filesystemCreatedAtMs"],
            u64::MAX,
            &[ProjectReason::FilesystemCreationTimeUnavailable],
            &[],
        )?
    } else {
        ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
    };
    let arrangement_in_profile =
        profile_allows("playlistPatternClips") && profile_allows("playlistPatternEndTick");
    let arrangement_end_tick = if arrangement_in_profile {
        arrangement_end(&raw, capabilities.max_playlist_clips)?
    } else {
        ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
    };
    if capabilities.patterns
        && profile_allows("playlistPatternClips")
        && profile_allows("playlistPatternEndTick")
        && raw["playlistPatternClips"]["status"] == "extracted"
    {
        let clips = raw["playlistPatternClips"]["value"]
            .as_array()
            .ok_or(ValidationError::InvalidReply)?;
        for clip in clips {
            let SavedPatterns::Entries(items) = &patterns else {
                return Err(ValidationError::InvalidReply);
            };
            let id = clip["patternId"]
                .as_u64()
                .ok_or(ValidationError::InvalidReply)?;
            if !items.iter().any(|pattern| u64::from(pattern.id()) == id) {
                return Err(ValidationError::InvalidReply);
            }
        }
    }
    if grammar_build != "26.1.0.5530"
        && !matches!(
            arrangement_end_tick,
            ProjectField::Unsupported(
                ProjectReason::PlaylistClipsUnverifiedBuild | ProjectReason::FieldNotInProfile
            )
        )
    {
        return Err(ValidationError::InvalidReply);
    }
    let arrangement_span_bars =
        if arrangement_in_profile && profile_allows("playlistPatternSpanBars") {
            estimate(
                &raw["playlistPatternSpanBars"],
                &arrangement_end_tick,
                initial.base_tempo_bpm(),
                true,
            )?
        } else {
            ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
        };
    let arrangement_estimated_seconds =
        if arrangement_in_profile && profile_allows("playlistPatternNominalSeconds") {
            estimate(
                &raw["playlistPatternNominalSeconds"],
                &arrangement_end_tick,
                initial.base_tempo_bpm(),
                false,
            )?
        } else {
            ProjectField::Unsupported(ProjectReason::FieldNotInProfile)
        };
    if let ProjectField::Unsupported(
        ProjectReason::PpqUnverified | ProjectReason::MeterUnverified,
    ) = &arrangement_span_bars
    {
        if raw["playlistPatternSpanBars"]["reason"]
            != raw["playlistPatternNominalSeconds"]["reason"]
        {
            return Err(ValidationError::InvalidReply);
        }
    } else if matches!(
        arrangement_estimated_seconds,
        ProjectField::Unsupported(ProjectReason::PpqUnverified | ProjectReason::MeterUnverified)
    ) {
        return Err(ValidationError::InvalidReply);
    }
    Ok(ValidatedProjectReply::Metadata(Box::new(
        ValidatedProjectMetadata {
            initial,
            file_size_bytes: captured.expected.size,
            file_modified_at_ms: captured.expected.modified_at_ms,
            filesystem_created_at_ms,
            project_created_local,
            fl_studio_time_spent_ms,
            plugins,
            channel_generators,
            patterns,
            pattern_note_counts,
            pattern_note_sequences,
            mixer_inserts,
            automation_counts,
            automation_details,
            arrangement_end_tick,
            arrangement_span_bars,
            arrangement_estimated_seconds,
            genre,
        },
    )))
}
