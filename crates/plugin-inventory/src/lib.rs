//! Platform-independent installed-plugin inventory policy (PP-4 Slice 2).
//!
//! This crate owns the fixed inventory vocabulary, budgets, injected ports,
//! bounded metadata-only traversal, and bounded JSON5 `moduleinfo.json`
//! parsing. It has no OS, filesystem, registry, environment, storage, IPC,
//! command, network, process, or UI activation.
//!
//! Security boundary:
//! - Candidate `.vst3`, `.dll`, and `.clap` files/bundles are never opened for
//!   content or executed. The only content reads in the contract are the two
//!   allowlisted VST3 sidecar paths through [`InventoryPort::read_sidecar`].
//! - Traversal returns authoritative artifacts only for a complete refresh.
//!   Any reparse/offline/recall refusal, changed entry, missing required root,
//!   denied/unreadable root, activation cancellation, 60-second cooperative
//!   deadline, or budget breach returns a fixed non-authoritative outcome with
//!   no partial artifacts.
//! - Metadata and paths are untrusted and device-local. Renderer payloads and
//!   diagnostics in later slices must stay path-free and use fixed codes.
#![forbid(unsafe_code)]

mod budgets;
mod model;
mod moduleinfo;
mod normalize;
mod ports;
mod traversal;

pub use budgets::{
    DISCOVERY_DEADLINE_MS, InventoryBudgets, JSON5_MAX_DEPTH, JSON5_MAX_EXPONENT,
    JSON5_MAX_NUMBER_CHARS, JSON5_MAX_STRING_BYTES, JSON5_MAX_TOKENS, MAX_ACTIVE_ROOTS,
    MAX_CANDIDATE_ARTIFACTS, MAX_CLAP_PATH_HINT_UTF16, MAX_DECLARED_CLASSES_PER_MODULE,
    MAX_DIRECTORY_DEPTH, MAX_DISPLAY_TEXT_BYTES, MAX_DISPLAY_TEXT_UTF16, MAX_MODULEINFO_BYTES,
    MAX_ROOT_PATH_UTF16, MAX_SUB_CATEGORIES_PER_CLASS, MAX_TOTAL_PATH_UTF16, MAX_VISITED_ENTRIES,
    RENDERER_PAGE_SIZE,
};
pub use model::{
    ArtifactKind, ArtifactObservation, DeclaredClass, INVENTORY_VERSION, InvalidFixedValue,
    LEGACY_MODULEINFO_RELATIVE_PATH, MetadataStatus, ModuleInfo, ModuleInfoLocation,
    NORMALIZATION_VERSION, PREFERRED_MODULEINFO_RELATIVE_PATH, PluginFormat, PluginKind, Presence,
    ReasonCode, RefreshCounts, RefreshOutcome, RefreshReport, RootOutcome, RootSourceKind,
    RootStatus, Verification,
};
pub use moduleinfo::{ModuleInfoError, parse_moduleinfo};
pub use normalize::{
    BoundedText, CanonicalClassUid, ClassUidError, derive_plugin_kind, escape_inert_text,
    normalize_display_text, normalize_display_text_with_budgets,
};
pub use ports::{
    CancellationPort, DirectoryEntry, DirectoryHandle, DirectoryOpen, EntryKind, FileIdentity,
    InventoryPort, MonotonicClock, NextEntry, OpenedDirectory, PortError, SidecarRead,
};
pub use traversal::{
    PathListError, PathRejection, RootPath, RootSpec, discover, parse_clap_path_hint,
};

#[cfg(test)]
mod tests;
