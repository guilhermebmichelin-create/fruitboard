//! Fixed inventory vocabulary and bounded observation models.
//!
//! All enum string values are closed lower-case tokens. Persisted inventory
//! records and renderer read models in later slices must stay within these
//! exact value sets.

use crate::normalize::{BoundedText, CanonicalClassUid};
use crate::ports::FileIdentity;
use crate::traversal::RootPath;
use std::fmt;

/// Current inventory policy/model version.
pub const INVENTORY_VERSION: u32 = 1;

/// Current display-normalization rule version.
pub const NORMALIZATION_VERSION: u32 = 1;

/// Preferred VST3 sidecar path relative to a `.vst3` bundle directory.
pub const PREFERRED_MODULEINFO_RELATIVE_PATH: &str = r"Contents\Resources\moduleinfo.json";

/// Legacy VST3 sidecar path, accepted only when the preferred path is absent.
pub const LEGACY_MODULEINFO_RELATIVE_PATH: &str = r"Contents\moduleinfo.json";

/// Marker for an unrecognized fixed-value string.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidFixedValue;

impl fmt::Display for InvalidFixedValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("unrecognized fixed inventory value")
    }
}

impl std::error::Error for InvalidFixedValue {}

macro_rules! fixed_value_enum {
    (
        $(#[$meta:meta])*
        pub enum $name:ident {
            $($variant:ident => $value:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
        pub enum $name {
            $($variant),+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $value),+
                }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value {
                    $($value => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }

        impl TryFrom<&str> for $name {
            type Error = InvalidFixedValue;

            fn try_from(value: &str) -> Result<Self, Self::Error> {
                Self::parse(value).ok_or(InvalidFixedValue)
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

fixed_value_enum! {
    /// Installed plugin format. `Native` FL Studio built-ins are out of scope.
    pub enum PluginFormat {
        Vst2 => "vst2",
        Vst3 => "vst3",
        Clap => "clap",
    }
}

fixed_value_enum! {
    /// Configured or discovered root source category.
    pub enum RootSourceKind {
        Vst3Standard => "vst3-standard",
        Vst2Standard => "vst2-standard",
        Vst2Registry => "vst2-registry",
        ClapStandard => "clap-standard",
        ClapPathEnv => "clap-path-env",
        FlStudioRegistry => "fl-studio-registry",
        UserFolder => "user-folder",
    }
}

impl RootSourceKind {
    /// Missing optional standard folders and absent hints are normal absence.
    /// A missing user-added folder is not optional.
    pub const fn is_optional_root(self) -> bool {
        !matches!(self, Self::UserFolder)
    }
}

fixed_value_enum! {
    /// Refresh outcome. Only `complete` is authoritative and committable.
    pub enum RefreshOutcome {
        Complete => "complete",
        Partial => "partial",
        Limited => "limited",
        Cancelled => "cancelled",
        Failed => "failed",
    }
}

impl RefreshOutcome {
    pub const fn is_authoritative(self) -> bool {
        matches!(self, Self::Complete)
    }
}

fixed_value_enum! {
    /// Fixed safe refresh reason code. No paths or raw OS errors are carried.
    pub enum ReasonCode {
        AccessDenied => "access_denied",
        OfflineOrRecall => "offline_or_recall",
        ReparsePoint => "reparse_point",
        CycleDetected => "cycle_detected",
        Unreadable => "unreadable",
        Replaced => "replaced",
        MissingRoot => "missing_root",
        InvalidRootPath => "invalid_root_path",
        InvalidEntryName => "invalid_entry_name",
        RootLimit => "root_limit",
        DepthLimit => "depth_limit",
        EntryLimit => "entry_limit",
        ArtifactLimit => "artifact_limit",
        PathLimit => "path_limit",
        TimeLimit => "time_limit",
        Cancelled => "cancelled",
        InvalidBudget => "invalid_budget",
    }
}

fixed_value_enum! {
    /// Fixed artifact metadata status. Only `valid` carries class declarations.
    pub enum MetadataStatus {
        NotApplicable => "not_applicable",
        Valid => "valid",
        Absent => "absent",
        Malformed => "malformed",
        Oversized => "oversized",
        Changed => "changed",
        Unreadable => "unreadable",
    }
}

fixed_value_enum! {
    /// Whether declared metadata backs an artifact or only a filename was
    /// observed. Neither state claims that a plugin loads or works.
    pub enum Verification {
        MetadataBacked => "metadata_backed",
        FilenameOnly => "filename_only",
    }
}

fixed_value_enum! {
    /// Presence of an artifact at its last observed location.
    pub enum Presence {
        Present => "present",
        Missing => "missing",
    }
}

fixed_value_enum! {
    /// File-versus-bundle shape of a candidate artifact.
    pub enum ArtifactKind {
        File => "file",
        Bundle => "bundle",
    }
}

fixed_value_enum! {
    /// Allowlisted VST3 kind derived only from explicit `Sub Categories`.
    pub enum PluginKind {
        Instrument => "instrument",
        Effect => "effect",
        Unknown => "unknown",
    }
}

/// Fixed allowlisted VST3 sidecar locations relative to a bundle directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum ModuleInfoLocation {
    Resources,
    Legacy,
}

impl ModuleInfoLocation {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Resources => "resources",
            Self::Legacy => "legacy",
        }
    }

    pub const fn relative_path(self) -> &'static str {
        match self {
            Self::Resources => PREFERRED_MODULEINFO_RELATIVE_PATH,
            Self::Legacy => LEGACY_MODULEINFO_RELATIVE_PATH,
        }
    }
}

/// Bounded metadata extracted from one valid VST3 `moduleinfo.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleInfo {
    pub location: ModuleInfoLocation,
    pub name: Option<BoundedText>,
    pub version: Option<BoundedText>,
    pub factory_vendor: Option<BoundedText>,
    pub classes: Vec<DeclaredClass>,
}

/// One explicitly declared VST3 `Audio Module Class`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredClass {
    pub cid: CanonicalClassUid,
    pub name: Option<BoundedText>,
    pub vendor: Option<BoundedText>,
    pub version: Option<BoundedText>,
    pub category: BoundedText,
    pub sub_categories: Vec<BoundedText>,
    pub kind: PluginKind,
}

/// One observed candidate artifact. Device-local path and identity stay in the
/// native policy/storage boundary; they are never renderer display fields.
#[derive(Clone, Eq, PartialEq)]
pub struct ArtifactObservation {
    pub(crate) root_index: usize,
    pub(crate) source_kind: RootSourceKind,
    pub(crate) format: PluginFormat,
    pub(crate) artifact_kind: ArtifactKind,
    pub(crate) display_label: BoundedText,
    pub(crate) relative_path: String,
    pub(crate) file_identity: FileIdentity,
    pub(crate) byte_size: u64,
    pub(crate) modified_at_ns: i64,
    pub(crate) presence: Presence,
    pub(crate) verification: Verification,
    pub(crate) metadata_status: MetadataStatus,
    pub(crate) module_info: Option<ModuleInfo>,
}

impl ArtifactObservation {
    pub fn root_index(&self) -> usize {
        self.root_index
    }

    pub fn source_kind(&self) -> RootSourceKind {
        self.source_kind
    }

    pub fn format(&self) -> PluginFormat {
        self.format
    }

    pub fn artifact_kind(&self) -> ArtifactKind {
        self.artifact_kind
    }

    pub fn display_label(&self) -> &BoundedText {
        &self.display_label
    }

    /// Relative path inside the observed root using canonical backslash
    /// separators. Device-local; never include in renderer payloads or logs.
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    pub fn file_identity(&self) -> FileIdentity {
        self.file_identity
    }

    pub fn byte_size(&self) -> u64 {
        self.byte_size
    }

    pub fn modified_at_ns(&self) -> i64 {
        self.modified_at_ns
    }

    pub fn presence(&self) -> Presence {
        self.presence
    }

    pub fn verification(&self) -> Verification {
        self.verification
    }

    pub fn metadata_status(&self) -> MetadataStatus {
        self.metadata_status
    }

    pub fn module_info(&self) -> Option<&ModuleInfo> {
        self.module_info.as_ref()
    }

    pub fn declared_classes(&self) -> &[DeclaredClass] {
        self.module_info
            .as_ref()
            .map(|info| info.classes.as_slice())
            .unwrap_or(&[])
    }
}

impl fmt::Debug for ArtifactObservation {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ArtifactObservation")
            .field("root_index", &self.root_index)
            .field("source_kind", &self.source_kind)
            .field("format", &self.format)
            .field("artifact_kind", &self.artifact_kind)
            .field("presence", &self.presence)
            .field("verification", &self.verification)
            .field("metadata_status", &self.metadata_status)
            .field("class_count", &self.declared_classes().len())
            .finish_non_exhaustive()
    }
}

/// Root outcome recorded in a complete report. It contains no path.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RootStatus {
    Scanned,
    Missing,
    Deduplicated { first_index: usize },
}

#[derive(Clone, Eq, PartialEq)]
pub struct RootOutcome {
    pub index: usize,
    pub source_kind: RootSourceKind,
    pub status: RootStatus,
    path: RootPath,
    /// Opened directory identity for scanned or deduplicated roots; `None`
    /// for a missing optional root. Native/storage only: never serialized,
    /// logged, or returned to the renderer.
    directory_identity: Option<FileIdentity>,
}

impl RootOutcome {
    pub(crate) fn new(
        index: usize,
        source_kind: RootSourceKind,
        status: RootStatus,
        path: RootPath,
        directory_identity: Option<FileIdentity>,
    ) -> Self {
        Self {
            index,
            source_kind,
            status,
            path,
            directory_identity,
        }
    }

    pub fn directory_identity(&self) -> Option<FileIdentity> {
        self.directory_identity
    }

    /// Device-local root path for native storage commits. `Debug` redacts it.
    pub fn path(&self) -> &RootPath {
        &self.path
    }
}

impl fmt::Debug for RootOutcome {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RootOutcome")
            .field("index", &self.index)
            .field("source_kind", &self.source_kind)
            .field("status", &self.status)
            .field("path", &"<redacted>")
            .finish_non_exhaustive()
    }
}

/// Counts collected during one refresh attempt. Present on authoritative and
/// non-authoritative reports; non-authoritative reports expose no artifacts or
/// root outcomes.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RefreshCounts {
    pub roots_seen: usize,
    pub roots_scanned: usize,
    pub roots_missing: usize,
    pub roots_deduplicated: usize,
    pub visited_entries: usize,
    pub candidate_artifacts: usize,
    pub declared_classes: usize,
    pub total_path_utf16: usize,
    pub elapsed_ms: u64,
}

/// Result of one bounded inventory refresh.
///
/// A non-authoritative outcome (anything other than `complete`) always exposes
/// no artifacts and no root outcomes, so partial observations cannot be
/// mistaken for committed inventory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefreshReport {
    outcome: RefreshOutcome,
    reason: Option<ReasonCode>,
    inventory_version: u32,
    normalization_version: u32,
    counts: RefreshCounts,
    artifacts: Vec<ArtifactObservation>,
    roots: Vec<RootOutcome>,
}

impl RefreshReport {
    pub(crate) fn complete(
        counts: RefreshCounts,
        artifacts: Vec<ArtifactObservation>,
        roots: Vec<RootOutcome>,
    ) -> Self {
        // A zero file ID means the filesystem did not provide usable identity
        // evidence. Such IDs cannot safely deduplicate roots/directories or
        // back stored candidate identity, so this refresh is not authoritative.
        if artifacts
            .iter()
            .any(|artifact| artifact.file_identity().file() == 0)
            || roots
                .iter()
                .any(|root| root.directory_identity().is_some_and(|id| id.file() == 0))
        {
            return Self::non_authoritative(RefreshOutcome::Failed, ReasonCode::Unreadable, counts);
        }
        Self {
            outcome: RefreshOutcome::Complete,
            reason: None,
            inventory_version: INVENTORY_VERSION,
            normalization_version: NORMALIZATION_VERSION,
            counts,
            artifacts,
            roots,
        }
    }

    pub(crate) fn non_authoritative(
        outcome: RefreshOutcome,
        reason: ReasonCode,
        counts: RefreshCounts,
    ) -> Self {
        Self {
            outcome,
            reason: Some(reason),
            inventory_version: INVENTORY_VERSION,
            normalization_version: NORMALIZATION_VERSION,
            counts,
            artifacts: Vec::new(),
            roots: Vec::new(),
        }
    }

    pub fn outcome(&self) -> RefreshOutcome {
        self.outcome
    }

    pub fn reason(&self) -> Option<ReasonCode> {
        self.reason
    }

    pub fn is_authoritative(&self) -> bool {
        self.outcome.is_authoritative()
    }

    pub fn inventory_version(&self) -> u32 {
        self.inventory_version
    }

    pub fn normalization_version(&self) -> u32 {
        self.normalization_version
    }

    pub fn counts(&self) -> &RefreshCounts {
        &self.counts
    }

    pub fn artifacts(&self) -> &[ArtifactObservation] {
        &self.artifacts
    }

    pub fn roots(&self) -> &[RootOutcome] {
        &self.roots
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ports::FileIdentity;
    use crate::traversal::RootPath;

    #[test]
    fn complete_report_rejects_root_with_zero_file_identity() {
        let root = RootOutcome::new(
            0,
            RootSourceKind::Vst3Standard,
            RootStatus::Scanned,
            RootPath::parse(r"C:\Plugins").unwrap(),
            Some(FileIdentity::new(7, 0)),
        );

        let report = RefreshReport::complete(RefreshCounts::default(), Vec::new(), vec![root]);

        assert_eq!(report.outcome(), RefreshOutcome::Failed);
        assert_eq!(report.reason(), Some(ReasonCode::Unreadable));
        assert!(report.artifacts().is_empty());
        assert!(report.roots().is_empty());
    }

    #[test]
    fn complete_report_rejects_artifact_with_zero_file_identity() {
        let artifact = ArtifactObservation {
            root_index: 0,
            source_kind: RootSourceKind::Vst2Standard,
            format: PluginFormat::Vst2,
            artifact_kind: ArtifactKind::File,
            display_label: crate::normalize::normalize_display_text("plugin.dll"),
            relative_path: "plugin.dll".to_owned(),
            file_identity: FileIdentity::new(7, 0),
            byte_size: 0,
            modified_at_ns: 0,
            presence: Presence::Present,
            verification: Verification::FilenameOnly,
            metadata_status: MetadataStatus::NotApplicable,
            module_info: None,
        };

        let report = RefreshReport::complete(RefreshCounts::default(), vec![artifact], Vec::new());

        assert_eq!(report.outcome(), RefreshOutcome::Failed);
        assert_eq!(report.reason(), Some(ReasonCode::Unreadable));
        assert!(report.artifacts().is_empty());
        assert!(report.roots().is_empty());
    }
}
