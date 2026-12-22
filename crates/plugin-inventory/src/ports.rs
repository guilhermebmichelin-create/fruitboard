//! Injected authority and observation ports.
//!
//! This crate provides no concrete filesystem, registry, environment, or clock
//! implementation. A later Windows adapter supplies an `InventoryPort` that
//! opens only validated roots and handle-relative child directories, reads
//! directory metadata, and reads the two allowlisted `moduleinfo.json` paths
//! beneath a VST3 bundle handle. Candidate plugin binaries are never opened.
//!
//! Every opened directory handle must be closed by the traversal, including on
//! cancellation, deadline, budget, and error exits.

use crate::model::ModuleInfoLocation;
use crate::traversal::RootPath;
use std::fmt;

/// Device-local volume/file identity of an opened directory or observed file.
/// This type is never exposed in renderer payloads or diagnostics.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct FileIdentity {
    volume: u64,
    file: u64,
}

impl FileIdentity {
    pub const fn new(volume: u64, file: u64) -> Self {
        Self { volume, file }
    }

    pub const fn volume(&self) -> u64 {
        self.volume
    }

    pub const fn file(&self) -> u64 {
        self.file
    }
}

impl fmt::Debug for FileIdentity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("FileIdentity(<redacted>)")
    }
}

/// Opaque port-owned directory handle. It grants no authority outside the
/// injected port and is not a path. `Debug` redacts the opaque value so it
/// cannot leak into logs or diagnostics.
#[derive(Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct DirectoryHandle(u64);

impl fmt::Debug for DirectoryHandle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("DirectoryHandle(<redacted>)")
    }
}

impl DirectoryHandle {
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Result of opening a root or child directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DirectoryOpen {
    Missing,
    Opened(OpenedDirectory),
}

/// An opened directory handle and its opened filesystem identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OpenedDirectory {
    handle: DirectoryHandle,
    identity: FileIdentity,
}

impl OpenedDirectory {
    pub const fn new(handle: DirectoryHandle, identity: FileIdentity) -> Self {
        Self { handle, identity }
    }

    pub const fn handle(&self) -> DirectoryHandle {
        self.handle
    }

    pub const fn identity(&self) -> FileIdentity {
        self.identity
    }
}

/// Metadata-level kind of a directory entry. No content is implied.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum EntryKind {
    File,
    Directory,
    Other,
}

/// Bounded directory entry metadata returned by an injected port.
///
/// `reparse_point`, `offline`, and `recall` flags are refusal signals. The
/// traversal refuses any flagged entry instead of following or hydrating it.
#[derive(Clone, Eq, PartialEq)]
pub struct DirectoryEntry {
    pub name: String,
    pub kind: EntryKind,
    pub identity: FileIdentity,
    pub byte_size: u64,
    pub modified_at_ns: i64,
    pub reparse_point: bool,
    pub offline: bool,
    pub recall: bool,
}

impl DirectoryEntry {
    pub fn new(
        name: impl Into<String>,
        kind: EntryKind,
        identity: FileIdentity,
        byte_size: u64,
        modified_at_ns: i64,
    ) -> Self {
        Self {
            name: name.into(),
            kind,
            identity,
            byte_size,
            modified_at_ns,
            reparse_point: false,
            offline: false,
            recall: false,
        }
    }
}

impl fmt::Debug for DirectoryEntry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DirectoryEntry")
            .field("name", &"<redacted>")
            .field("kind", &self.kind)
            .field("reparse_point", &self.reparse_point)
            .field("offline", &self.offline)
            .field("recall", &self.recall)
            .finish_non_exhaustive()
    }
}

/// One step from a directory enumeration.
#[derive(Clone, Eq, PartialEq)]
pub enum NextEntry {
    Entry(DirectoryEntry),
    End,
}

/// Result of an allowlisted VST3 sidecar read.
///
/// `Read` carries identity and size before and after the bounded read so the
/// policy can reject replacement or truncation races. An adapter must never
/// return more than the supplied `max_bytes` from `Read`; policy rechecks the
/// byte length regardless.
#[derive(Clone, Eq, PartialEq)]
pub enum SidecarRead {
    Missing,
    TooLarge {
        identity: FileIdentity,
        byte_size: u64,
    },
    Read {
        bytes: Vec<u8>,
        initial_identity: FileIdentity,
        initial_size: u64,
        final_identity: FileIdentity,
        final_size: u64,
    },
}

impl SidecarRead {
    /// Construct a stable, unchanged sidecar read for a fixed synthetic
    /// fixture.
    pub fn unchanged(bytes: Vec<u8>, identity: FileIdentity) -> Self {
        let size = bytes.len() as u64;
        Self::Read {
            bytes,
            initial_identity: identity,
            initial_size: size,
            final_identity: identity,
            final_size: size,
        }
    }
}

/// Fixed, path-free port failure vocabulary.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum PortError {
    AccessDenied,
    Offline,
    Recall,
    ReparsePoint,
    Unreadable,
    Replaced,
}

/// Injected observation port.
///
/// Implementations must:
/// - resolve only validated `RootPath` values and handle-relative child names;
/// - report opened directory identity from the opened handle;
/// - refuse reparse/offline/recall inputs without following or hydrating them;
/// - expose only the two fixed `ModuleInfoLocation` sidecar paths beneath a VST3
///   bundle handle and never open candidate `.dll`, `.clap`, or `.vst3` files;
/// - bound sidecar reads and report before/after identity and size; and
/// - close every opened directory handle exactly once.
pub trait InventoryPort {
    fn open_root(&mut self, path: &RootPath) -> Result<DirectoryOpen, PortError>;

    fn next_entry(&mut self, directory: DirectoryHandle) -> Result<NextEntry, PortError>;

    fn open_child_directory(
        &mut self,
        parent: DirectoryHandle,
        name: &str,
    ) -> Result<DirectoryOpen, PortError>;

    fn close_directory(&mut self, directory: DirectoryHandle);

    fn read_sidecar(
        &mut self,
        bundle: DirectoryHandle,
        location: ModuleInfoLocation,
        max_bytes: usize,
    ) -> Result<SidecarRead, PortError>;
}

/// Cooperative cancellation signal injected by the caller.
pub trait CancellationPort {
    fn is_cancelled(&self) -> bool;
}

/// Monotonic millisecond clock injected by the caller.
pub trait MonotonicClock {
    fn now_ms(&self) -> u64;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_handle_debug_redacts_the_opaque_port_value() {
        let handle = DirectoryHandle::new(0xDEAD_BEEF);
        let debug = format!("{handle:?}");
        assert_eq!(debug, "DirectoryHandle(<redacted>)");
        assert!(!debug.contains("3735928559"), "{debug}");
        assert!(!debug.contains("DEADBEEF"), "{debug}");

        let opened = OpenedDirectory::new(handle, FileIdentity::new(111_222, 333_444));
        let debug = format!("{opened:?}");
        assert!(debug.contains("DirectoryHandle(<redacted>)"), "{debug}");
        assert!(!debug.contains("3735928559"), "{debug}");
        assert!(!debug.contains("111222"), "{debug}");
        assert!(!debug.contains("333444"), "{debug}");
    }

    #[test]
    fn legitimate_handle_and_opened_directory_values_remain_usable() {
        for value in [0, 1, u64::MAX] {
            let handle = DirectoryHandle::new(value);
            assert_eq!(handle.get(), value);
            assert_eq!(handle, DirectoryHandle::new(value));
            let identity = FileIdentity::new(7, 42);
            let opened = OpenedDirectory::new(handle, identity);
            assert_eq!(opened.handle(), handle);
            assert_eq!(opened.identity(), identity);
            assert_eq!(identity.volume(), 7);
            assert_eq!(identity.file(), 42);
            assert_eq!(format!("{identity:?}"), "FileIdentity(<redacted>)");
        }
    }
}
