//! Concrete Windows filesystem port and the non-Windows unavailable adapter.
//!
//! Traversal is handle-relative: roots are opened with validated drive paths,
//! children are opened relative to the parent's opened handle, directory
//! batches come from the opened directory handle, and sidecar reads use only
//! the two allowlisted paths beneath an opened `.vst3` bundle handle. Candidate
//! files are never opened for content, links are refused without following,
//! and recall/offline entries are never hydrated.
#![cfg_attr(windows, allow(unsafe_code))]

use crate::model::ModuleInfoLocation;
use crate::ports::{
    DirectoryHandle, DirectoryOpen, InventoryPort, NextEntry, PortError, SidecarRead,
};
use crate::traversal::RootPath;

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use crate::budgets::MAX_MODULEINFO_BYTES;
    use crate::ports::{DirectoryEntry, EntryKind, FileIdentity};
    use std::collections::{HashMap, VecDeque};
    use std::ffi::c_void;
    use std::mem::{MaybeUninit, size_of};
    use std::ptr::{null, null_mut, read_unaligned};
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_CLOUD_FILE_NETWORK_UNAVAILABLE,
        ERROR_CLOUD_FILE_NOT_IN_SYNC, ERROR_CLOUD_FILE_PROVIDER_NOT_RUNNING,
        ERROR_CLOUD_FILE_PROVIDER_TERMINATED, ERROR_DIRECTORY, ERROR_FILE_NOT_FOUND,
        ERROR_FILE_OFFLINE, ERROR_INSUFFICIENT_BUFFER, ERROR_INVALID_NAME, ERROR_INVALID_PARAMETER,
        ERROR_LOCK_VIOLATION, ERROR_NO_MORE_FILES, ERROR_NOT_SUPPORTED, ERROR_PATH_NOT_FOUND,
        ERROR_PRIVILEGE_NOT_HELD, ERROR_SHARING_VIOLATION, GetLastError, HANDLE,
        INVALID_HANDLE_VALUE,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_DEVICE, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_OFFLINE,
        FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_RECALL_ON_OPEN,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_BASIC_INFO, FILE_FLAG_BACKUP_SEMANTICS,
        FILE_FLAG_OPEN_NO_RECALL, FILE_FLAG_OPEN_REPARSE_POINT, FILE_ID_INFO, FILE_LIST_DIRECTORY,
        FILE_READ_ATTRIBUTES, FILE_READ_DATA, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE,
        FILE_STANDARD_INFO, FileBasicInfo, FileIdBothDirectoryInfo, FileIdInfo, FileStandardInfo,
        GetFileInformationByHandleEx, OPEN_EXISTING, ReadFile, SYNCHRONIZE,
    };

    const OBJ_CASE_INSENSITIVE: u32 = 0x40;
    const OBJ_DONT_REPARSE: u32 = 0x1000;
    const FILE_OPEN_DISPOSITION: u32 = 1;
    const FILE_DIRECTORY_FILE: u32 = 0x0000_0001;
    const FILE_NON_DIRECTORY_FILE: u32 = 0x0000_0040;
    const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0000_0020;
    const FILE_OPEN_REPARSE_POINT_OPTION: u32 = 0x0020_0000;
    const FILE_OPEN_NO_RECALL_OPTION: u32 = 0x0040_0000;
    const DIRECTORY_BUFFER_BYTES: usize = 64 * 1024;
    const MAX_ENTRY_NAME_UTF16: usize = 255;
    const DIRECTORY_HEADER_BYTES: usize = 104;

    const NT_STATUS_REPARSE: u32 = 0x0000_0104;
    const NT_STATUS_OBJECT_NAME_NOT_FOUND: u32 = 0xC000_0034;
    const NT_STATUS_OBJECT_PATH_NOT_FOUND: u32 = 0xC000_003A;
    const NT_STATUS_OBJECT_NAME_INVALID: u32 = 0xC000_0033;
    const NT_STATUS_ACCESS_DENIED: u32 = 0xC000_0022;
    const NT_STATUS_SHARING_VIOLATION: u32 = 0xC000_0043;
    const NT_STATUS_NOT_A_DIRECTORY: u32 = 0xC000_0103;
    const NT_STATUS_FILE_IS_A_DIRECTORY: u32 = 0xC000_00BA;
    const NT_STATUS_FILE_IS_OFFLINE: u32 = 0xC000_0267;
    const NT_STATUS_IO_REPARSE_TAG_NOT_HANDLED: u32 = 0xC000_0279;
    const NT_STATUS_REPARSE_POINT_NOT_RESOLVED: u32 = 0xC000_0280;
    const NT_STATUS_REPARSE_POINT_ENCOUNTERED: u32 = 0xC000_050B;
    // Values from Windows SDK 10.0.26100 ntstatus.h.
    const NT_STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING: u32 = 0xC000_CF01;
    const NT_STATUS_CLOUD_FILE_NOT_IN_SYNC: u32 = 0xC000_CF08;
    const NT_STATUS_CLOUD_FILE_NETWORK_UNAVAILABLE: u32 = 0xC000_CF11;
    const NT_STATUS_CLOUD_FILE_PROVIDER_TERMINATED: u32 = 0xC000_CF1D;
    const NT_STATUS_CLOUD_FILE_REQUEST_TIMEOUT: u32 = 0xC000_CF1F;

    const WINDOWS_EPOCH_OFFSET_100NS: i128 = 116_444_736_000_000_000;

    const RESOURCES_SIDECAR_COMPONENTS: &[&str] = &["Contents", "Resources", "moduleinfo.json"];
    const LEGACY_SIDECAR_COMPONENTS: &[&str] = &["Contents", "moduleinfo.json"];

    #[repr(C)]
    struct NtUnicodeString {
        length: u16,
        maximum_length: u16,
        buffer: *mut u16,
    }

    #[repr(C)]
    struct NtObjectAttributes {
        length: u32,
        root_directory: HANDLE,
        object_name: *mut NtUnicodeString,
        attributes: u32,
        security_descriptor: *mut c_void,
        security_quality_of_service: *mut c_void,
    }

    #[repr(C)]
    struct NtIoStatusBlock {
        status: i32,
        information: usize,
    }

    #[repr(C)]
    struct DirectoryInfoHeader {
        next_entry_offset: u32,
        file_index: u32,
        creation_time: i64,
        last_access_time: i64,
        last_write_time: i64,
        change_time: i64,
        end_of_file: i64,
        allocation_size: i64,
        file_attributes: u32,
        file_name_length: u32,
        ea_size: u32,
        short_name_length: i8,
        short_name: [u16; 12],
        file_id: i64,
    }

    // NtCreateFile is used only with FILE_OPEN and read-only access for
    // handle-relative child/directory opens; the lowered directory/wrapper
    // structs are not re-exported by the selected windows-sys features.
    #[link(name = "ntdll")]
    unsafe extern "system" {
        fn NtCreateFile(
            file_handle: *mut HANDLE,
            desired_access: u32,
            object_attributes: *mut NtObjectAttributes,
            io_status_block: *mut NtIoStatusBlock,
            allocation_size: *mut i64,
            file_attributes: u32,
            share_access: u32,
            create_disposition: u32,
            create_options: u32,
            ea_buffer: *mut c_void,
            ea_length: u32,
        ) -> i32;
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Failure {
        Missing,
        AccessDenied,
        Offline,
        Recall,
        ReparsePoint,
        Replaced,
        Unreadable,
    }

    impl Failure {
        fn into_port(self) -> PortError {
            match self {
                Self::AccessDenied => PortError::AccessDenied,
                Self::Offline => PortError::Offline,
                Self::Recall => PortError::Recall,
                Self::ReparsePoint => PortError::ReparsePoint,
                Self::Replaced => PortError::Replaced,
                Self::Missing | Self::Unreadable => PortError::Unreadable,
            }
        }
    }

    struct WinHandle(HANDLE);

    impl WinHandle {
        fn raw(&self) -> HANDLE {
            self.0
        }
    }

    impl Drop for WinHandle {
        fn drop(&mut self) {
            if !self.0.is_null() && self.0 != INVALID_HANDLE_VALUE {
                // SAFETY: this wrapper owns the handle returned by CreateFileW
                // or NtCreateFile and closes it exactly once.
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
    }

    #[derive(Clone, Copy)]
    struct HandleMetadata {
        identity: FileIdentity,
        kind: EntryKind,
        byte_size: u64,
        reparse_point: bool,
        offline: bool,
        recall: bool,
    }

    struct OpenDirectory {
        handle: WinHandle,
        volume_serial: u64,
        entries: VecDeque<DirectoryEntry>,
        enumeration_finished: bool,
        buffer: Vec<u64>,
    }

    /// Concrete handle-relative Windows inventory port.
    pub struct WindowsInventoryPort {
        next_handle: u64,
        directories: HashMap<u64, OpenDirectory>,
    }

    impl Default for WindowsInventoryPort {
        fn default() -> Self {
            Self::new()
        }
    }

    impl WindowsInventoryPort {
        pub fn new() -> Self {
            Self {
                next_handle: 1,
                directories: HashMap::new(),
            }
        }

        fn allocate_handle(&mut self) -> Result<u64, PortError> {
            let id = self.next_handle;
            let next = id.checked_add(1).ok_or(PortError::Unreadable)?;
            self.next_handle = next;
            Ok(id)
        }
    }

    fn last_error() -> u32 {
        // SAFETY: GetLastError has no preconditions.
        unsafe { GetLastError() }
    }

    fn map_win_error(error: u32) -> Failure {
        match error {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Failure::Missing,
            ERROR_ACCESS_DENIED
            | ERROR_SHARING_VIOLATION
            | ERROR_LOCK_VIOLATION
            | ERROR_PRIVILEGE_NOT_HELD => Failure::AccessDenied,
            ERROR_FILE_OFFLINE
            | ERROR_CLOUD_FILE_NOT_IN_SYNC
            | ERROR_CLOUD_FILE_PROVIDER_NOT_RUNNING
            | ERROR_CLOUD_FILE_PROVIDER_TERMINATED
            | ERROR_CLOUD_FILE_NETWORK_UNAVAILABLE => Failure::Offline,
            ERROR_DIRECTORY => Failure::Replaced,
            ERROR_INVALID_NAME
            | ERROR_INVALID_PARAMETER
            | ERROR_NOT_SUPPORTED
            | ERROR_INSUFFICIENT_BUFFER => Failure::Unreadable,
            _ => Failure::Unreadable,
        }
    }

    fn map_nt_status(status: i32) -> Failure {
        match status as u32 {
            0 => Failure::Unreadable,
            NT_STATUS_OBJECT_NAME_NOT_FOUND | NT_STATUS_OBJECT_PATH_NOT_FOUND => Failure::Missing,
            NT_STATUS_ACCESS_DENIED | NT_STATUS_SHARING_VIOLATION => Failure::AccessDenied,
            NT_STATUS_OBJECT_NAME_INVALID => Failure::Unreadable,
            NT_STATUS_NOT_A_DIRECTORY | NT_STATUS_FILE_IS_A_DIRECTORY => Failure::Replaced,
            NT_STATUS_FILE_IS_OFFLINE
            | NT_STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING
            | NT_STATUS_CLOUD_FILE_NOT_IN_SYNC
            | NT_STATUS_CLOUD_FILE_NETWORK_UNAVAILABLE
            | NT_STATUS_CLOUD_FILE_PROVIDER_TERMINATED
            | NT_STATUS_CLOUD_FILE_REQUEST_TIMEOUT => Failure::Offline,
            NT_STATUS_REPARSE
            | NT_STATUS_REPARSE_POINT_ENCOUNTERED
            | NT_STATUS_IO_REPARSE_TAG_NOT_HANDLED
            | NT_STATUS_REPARSE_POINT_NOT_RESOLVED => Failure::ReparsePoint,
            _ => Failure::Unreadable,
        }
    }

    fn filetime_to_unix_ns(ticks: i64) -> Option<i64> {
        let since_epoch = i128::from(ticks) - WINDOWS_EPOCH_OFFSET_100NS;
        let nanoseconds = since_epoch.checked_mul(100)?;
        i64::try_from(nanoseconds).ok()
    }

    fn query_handle_info<T: Copy + Default>(
        handle: HANDLE,
        information_class: i32,
    ) -> Result<T, PortError> {
        let mut value = MaybeUninit::<T>::zeroed();
        // SAFETY: the buffer has T's size and the handle is owned and open.
        let succeeded = unsafe {
            GetFileInformationByHandleEx(
                handle,
                information_class,
                value.as_mut_ptr().cast::<c_void>(),
                size_of::<T>() as u32,
            )
        } != 0;
        if !succeeded {
            return Err(map_win_error(last_error()).into_port());
        }
        // SAFETY: the OS initialized the full fixed-size POD value.
        Ok(unsafe { value.assume_init() })
    }

    fn read_handle_metadata(handle: HANDLE) -> Result<HandleMetadata, PortError> {
        let basic: FILE_BASIC_INFO = query_handle_info(handle, FileBasicInfo)?;
        let standard: FILE_STANDARD_INFO = query_handle_info(handle, FileStandardInfo)?;
        let id: FILE_ID_INFO = query_handle_info(handle, FileIdInfo)?;
        if standard.EndOfFile < 0 {
            return Err(PortError::Unreadable);
        }
        let attributes = basic.FileAttributes;
        let reparse_point = attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0;
        let offline = attributes & FILE_ATTRIBUTE_OFFLINE != 0;
        let recall = attributes
            & (FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
            != 0;
        let kind = if standard.Directory != 0 || attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
            EntryKind::Directory
        } else if attributes & FILE_ATTRIBUTE_DEVICE == 0 {
            EntryKind::File
        } else {
            EntryKind::Other
        };
        let mut file_id_bytes = [0u8; 8];
        file_id_bytes.copy_from_slice(&id.FileId.Identifier[..8]);
        let identity = FileIdentity::new(id.VolumeSerialNumber, u64::from_le_bytes(file_id_bytes));
        Ok(HandleMetadata {
            identity,
            kind,
            byte_size: standard.EndOfFile as u64,
            reparse_point,
            offline,
            recall,
        })
    }

    fn reject_flagged(metadata: &HandleMetadata) -> Result<(), PortError> {
        if metadata.reparse_point {
            return Err(PortError::ReparsePoint);
        }
        if metadata.recall {
            return Err(PortError::Recall);
        }
        if metadata.offline {
            return Err(PortError::Offline);
        }
        Ok(())
    }

    fn extended_root_wide(path: &RootPath) -> Vec<u16> {
        let mut text = String::with_capacity(path.as_str().len() + 4);
        text.push_str(r"\\?\");
        text.push_str(path.as_str());
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn valid_child_name(name: &str) -> bool {
        if name.is_empty() || name == "." || name == ".." {
            return false;
        }
        if name.encode_utf16().count() > MAX_ENTRY_NAME_UTF16 {
            return false;
        }
        if name
            .chars()
            .any(|character| character.is_control() || matches!(character, '\\' | '/' | ':'))
        {
            return false;
        }
        true
    }

    fn open_root_handle(path: &RootPath) -> Result<WinHandle, Failure> {
        let wide = extended_root_wide(path);
        // SAFETY: validated drive path, read-only directory access, and the
        // returned handle is wrapped immediately.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS
                    | FILE_FLAG_OPEN_REPARSE_POINT
                    | FILE_FLAG_OPEN_NO_RECALL,
                null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            return Err(map_win_error(last_error()));
        }
        Ok(WinHandle(handle))
    }

    fn open_relative(
        parent: HANDLE,
        name: &str,
        desired_access: u32,
        create_options: u32,
    ) -> Result<WinHandle, Failure> {
        if !valid_child_name(name) {
            return Err(Failure::Unreadable);
        }
        let mut wide: Vec<u16> = name.encode_utf16().collect();
        let byte_length = wide
            .len()
            .checked_mul(size_of::<u16>())
            .and_then(|length| u16::try_from(length).ok())
            .ok_or(Failure::Unreadable)?;
        let mut unicode_name = NtUnicodeString {
            length: byte_length,
            maximum_length: byte_length,
            buffer: wide.as_mut_ptr(),
        };
        let mut attributes = NtObjectAttributes {
            length: size_of::<NtObjectAttributes>() as u32,
            root_directory: parent,
            object_name: &mut unicode_name,
            attributes: OBJ_CASE_INSENSITIVE | OBJ_DONT_REPARSE,
            security_descriptor: null_mut(),
            security_quality_of_service: null_mut(),
        };
        let mut io_status = NtIoStatusBlock {
            status: 0,
            information: 0,
        };
        let mut raw: HANDLE = null_mut();
        let mut options =
            create_options | FILE_OPEN_REPARSE_POINT_OPTION | FILE_SYNCHRONOUS_IO_NONALERT;
        if create_options & FILE_NON_DIRECTORY_FILE != 0 {
            // FILE_OPEN_NO_RECALL is valid for file opens and prevents cloud
            // hydration; directory opens already refuse reparse/recall entries.
            options |= FILE_OPEN_NO_RECALL_OPTION;
        }
        // SAFETY: object attributes reference a live parent handle and a
        // stack-owned name buffer for the duration of the call; no creation,
        // overwrite, write, or fallback access is requested.
        let status = unsafe {
            NtCreateFile(
                &mut raw,
                desired_access,
                &mut attributes,
                &mut io_status,
                null_mut(),
                0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                FILE_OPEN_DISPOSITION,
                options,
                null_mut(),
                0,
            )
        };
        if status != 0 {
            if !raw.is_null() && raw != INVALID_HANDLE_VALUE {
                // SAFETY: NtCreateFile returned a handle even on failure; close
                // it through the same ownership wrapper.
                drop(WinHandle(raw));
            }
            // Include positive informational statuses such as STATUS_REPARSE
            // (0x0000_0104) so they map to their fixed failure code instead of
            // being mistaken for a successful open.
            return Err(map_nt_status(status));
        }
        if raw.is_null() || raw == INVALID_HANDLE_VALUE {
            return Err(Failure::Unreadable);
        }
        Ok(WinHandle(raw))
    }

    fn open_directory_child(parent: HANDLE, name: &str) -> Result<Option<WinHandle>, Failure> {
        let handle = match open_relative(
            parent,
            name,
            FILE_LIST_DIRECTORY | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_DIRECTORY_FILE,
        ) {
            Ok(handle) => handle,
            Err(Failure::Missing) => return Ok(None),
            Err(error) => return Err(error),
        };
        let metadata = read_handle_metadata(handle.raw()).map_err(failure_for_port)?;
        reject_flagged(&metadata).map_err(failure_for_port)?;
        if metadata.kind != EntryKind::Directory {
            return Err(Failure::Replaced);
        }
        Ok(Some(handle))
    }

    fn failure_for_port(error: PortError) -> Failure {
        match error {
            PortError::AccessDenied => Failure::AccessDenied,
            PortError::Offline => Failure::Offline,
            PortError::Recall => Failure::Recall,
            PortError::ReparsePoint => Failure::ReparsePoint,
            PortError::Replaced => Failure::Replaced,
            PortError::Unreadable => Failure::Unreadable,
        }
    }

    fn parse_directory_batch(
        bytes: &[u8],
        volume_serial: u64,
    ) -> Result<(usize, Vec<DirectoryEntry>), PortError> {
        let mut raw_entries = 0usize;
        let mut entries = Vec::new();
        let mut offset = 0usize;
        loop {
            let header_end = offset
                .checked_add(DIRECTORY_HEADER_BYTES)
                .ok_or(PortError::Unreadable)?;
            if header_end > bytes.len() {
                return Err(PortError::Unreadable);
            }
            // SAFETY: bounds checked above; read_unaligned avoids alignment
            // requirements on the byte buffer.
            let header =
                unsafe { read_unaligned(bytes.as_ptr().add(offset).cast::<DirectoryInfoHeader>()) };
            let next_offset = header.next_entry_offset as usize;
            let name_length = header.file_name_length as usize;
            if name_length == 0
                || !name_length.is_multiple_of(2)
                || name_length > MAX_ENTRY_NAME_UTF16 * size_of::<u16>()
            {
                return Err(PortError::Unreadable);
            }
            let name_start = header_end;
            let name_end = name_start
                .checked_add(name_length)
                .ok_or(PortError::Unreadable)?;
            if name_end > bytes.len() {
                return Err(PortError::Unreadable);
            }
            raw_entries += 1;
            let units: Vec<u16> = bytes[name_start..name_end]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|chunk| u16::from_ne_bytes(*chunk))
                .collect();
            let name = String::from_utf16(&units).map_err(|_| PortError::Unreadable)?;
            if name != "." && name != ".." {
                if header.end_of_file < 0 {
                    return Err(PortError::Unreadable);
                }
                let modified_at_ns =
                    filetime_to_unix_ns(header.last_write_time).ok_or(PortError::Unreadable)?;
                let attributes = header.file_attributes;
                let kind = if attributes & FILE_ATTRIBUTE_DIRECTORY != 0 {
                    EntryKind::Directory
                } else if attributes & FILE_ATTRIBUTE_DEVICE == 0 {
                    EntryKind::File
                } else {
                    EntryKind::Other
                };
                entries.push(DirectoryEntry {
                    name,
                    kind,
                    identity: FileIdentity::new(volume_serial, header.file_id as u64),
                    byte_size: header.end_of_file as u64,
                    modified_at_ns,
                    reparse_point: attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0,
                    offline: attributes & FILE_ATTRIBUTE_OFFLINE != 0,
                    recall: attributes
                        & (FILE_ATTRIBUTE_RECALL_ON_OPEN | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
                        != 0,
                });
            }
            if next_offset == 0 {
                break;
            }
            // The next record must start after this record's header and name;
            // an overlapping or backward offset would reinterpret fixed header
            // bytes as another entry instead of failing closed.
            if !next_offset.is_multiple_of(4) || next_offset < DIRECTORY_HEADER_BYTES + name_length
            {
                return Err(PortError::Unreadable);
            }
            offset = offset
                .checked_add(next_offset)
                .ok_or(PortError::Unreadable)?;
            if offset >= bytes.len() {
                return Err(PortError::Unreadable);
            }
        }
        Ok((raw_entries, entries))
    }

    fn read_sidecar_from_bundle(
        bundle: HANDLE,
        location: ModuleInfoLocation,
        max_bytes: usize,
    ) -> Result<SidecarRead, PortError> {
        let components = match location {
            ModuleInfoLocation::Resources => RESOURCES_SIDECAR_COMPONENTS,
            ModuleInfoLocation::Legacy => LEGACY_SIDECAR_COMPONENTS,
        };
        let Some((file_name, directory_components)) = components.split_last() else {
            return Err(PortError::Unreadable);
        };
        let mut current = match open_directory_child(bundle, directory_components[0]) {
            Ok(Some(handle)) => handle,
            Ok(None) => return Ok(SidecarRead::Missing),
            Err(error) => return Err(error.into_port()),
        };
        for component in &directory_components[1..] {
            let next = match open_directory_child(current.raw(), component) {
                Ok(Some(handle)) => handle,
                Ok(None) => return Ok(SidecarRead::Missing),
                Err(error) => return Err(error.into_port()),
            };
            current = next;
        }

        let metadata_handle = match open_relative(
            current.raw(),
            file_name,
            FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_NON_DIRECTORY_FILE,
        ) {
            Ok(handle) => handle,
            Err(Failure::Missing) => return Ok(SidecarRead::Missing),
            Err(error) => return Err(error.into_port()),
        };
        let precheck = read_handle_metadata(metadata_handle.raw())?;
        reject_flagged(&precheck)?;
        if precheck.kind != EntryKind::File {
            return Err(PortError::Unreadable);
        }
        let maximum = max_bytes.min(MAX_MODULEINFO_BYTES);
        if precheck.byte_size > maximum as u64 {
            return Ok(SidecarRead::TooLarge {
                identity: precheck.identity,
                byte_size: precheck.byte_size,
            });
        }

        let content_handle = match open_relative(
            current.raw(),
            file_name,
            FILE_READ_DATA | FILE_READ_ATTRIBUTES | SYNCHRONIZE,
            FILE_NON_DIRECTORY_FILE,
        ) {
            Ok(handle) => handle,
            Err(Failure::Missing) => return Err(PortError::Replaced),
            Err(error) => return Err(error.into_port()),
        };
        let opened = read_handle_metadata(content_handle.raw())?;
        reject_flagged(&opened)?;
        if opened.kind != EntryKind::File
            || opened.identity != precheck.identity
            || opened.byte_size != precheck.byte_size
        {
            return Err(PortError::Replaced);
        }

        let expected = usize::try_from(opened.byte_size).map_err(|_| PortError::Unreadable)?;
        if expected > maximum {
            return Err(PortError::Replaced);
        }
        let mut bytes = vec![0u8; expected];
        let mut filled = 0usize;
        while filled < expected {
            let remaining = (expected - filled).min(u32::MAX as usize) as u32;
            let mut read = 0u32;
            // SAFETY: the destination slice has `remaining` writable bytes and
            // the synchronous handle is open read-only.
            let succeeded = unsafe {
                ReadFile(
                    content_handle.raw(),
                    bytes.as_mut_ptr().add(filled),
                    remaining,
                    &mut read,
                    null_mut(),
                )
            } != 0;
            if !succeeded {
                return Err(map_win_error(last_error()).into_port());
            }
            if read == 0 || read as usize > expected - filled {
                return Err(PortError::Replaced);
            }
            filled += read as usize;
        }
        let final_metadata = read_handle_metadata(content_handle.raw())?;
        reject_flagged(&final_metadata)?;
        if final_metadata.kind != EntryKind::File {
            return Err(PortError::Replaced);
        }
        Ok(SidecarRead::Read {
            bytes,
            initial_identity: precheck.identity,
            initial_size: precheck.byte_size,
            final_identity: final_metadata.identity,
            final_size: final_metadata.byte_size,
        })
    }

    impl InventoryPort for WindowsInventoryPort {
        fn open_root(&mut self, path: &RootPath) -> Result<DirectoryOpen, PortError> {
            let handle = match open_root_handle(path) {
                Ok(handle) => handle,
                Err(Failure::Missing) => return Ok(DirectoryOpen::Missing),
                Err(error) => return Err(error.into_port()),
            };
            let metadata = read_handle_metadata(handle.raw())?;
            reject_flagged(&metadata)?;
            if metadata.kind != EntryKind::Directory {
                return Err(PortError::Unreadable);
            }
            let id = self.allocate_handle()?;
            let volume_serial = metadata.identity.volume();
            self.directories.insert(
                id,
                OpenDirectory {
                    handle,
                    volume_serial,
                    entries: VecDeque::new(),
                    enumeration_finished: false,
                    buffer: vec![0u64; DIRECTORY_BUFFER_BYTES / size_of::<u64>()],
                },
            );
            Ok(DirectoryOpen::Opened(crate::ports::OpenedDirectory::new(
                DirectoryHandle::new(id),
                metadata.identity,
            )))
        }

        fn next_entry(&mut self, directory: DirectoryHandle) -> Result<NextEntry, PortError> {
            let state = self
                .directories
                .get_mut(&directory.get())
                .ok_or(PortError::Unreadable)?;
            if state.enumeration_finished {
                return Ok(NextEntry::End);
            }
            loop {
                if let Some(entry) = state.entries.pop_front() {
                    return Ok(NextEntry::Entry(entry));
                }
                let buffer_bytes = state.buffer.len() * size_of::<u64>();
                // SAFETY: the handle is an open directory handle and the
                // buffer is bounded and writable.
                let succeeded = unsafe {
                    GetFileInformationByHandleEx(
                        state.handle.raw(),
                        FileIdBothDirectoryInfo,
                        state.buffer.as_mut_ptr().cast::<c_void>(),
                        buffer_bytes as u32,
                    )
                } != 0;
                if !succeeded {
                    let error = last_error();
                    if error == ERROR_NO_MORE_FILES {
                        state.enumeration_finished = true;
                        return Ok(NextEntry::End);
                    }
                    return Err(map_win_error(error).into_port());
                }
                // SAFETY: the OS wrote at most `buffer_bytes` bytes into the
                // aligned buffer. The slice lives while parsing the batch.
                let bytes = unsafe {
                    std::slice::from_raw_parts(state.buffer.as_ptr().cast::<u8>(), buffer_bytes)
                };
                let (raw_entries, parsed) = parse_directory_batch(bytes, state.volume_serial)?;
                if raw_entries == 0 {
                    state.enumeration_finished = true;
                    return Ok(NextEntry::End);
                }
                state.entries.extend(parsed);
            }
        }

        fn open_child_directory(
            &mut self,
            parent: DirectoryHandle,
            name: &str,
        ) -> Result<DirectoryOpen, PortError> {
            let parent_raw = self
                .directories
                .get(&parent.get())
                .map(|state| state.handle.raw())
                .ok_or(PortError::Unreadable)?;
            let handle = match open_directory_child(parent_raw, name) {
                Ok(Some(handle)) => handle,
                Ok(None) => return Ok(DirectoryOpen::Missing),
                Err(error) => return Err(error.into_port()),
            };
            let metadata = read_handle_metadata(handle.raw())?;
            reject_flagged(&metadata)?;
            if metadata.kind != EntryKind::Directory {
                return Err(PortError::Replaced);
            }
            let id = self.allocate_handle()?;
            let volume_serial = metadata.identity.volume();
            self.directories.insert(
                id,
                OpenDirectory {
                    handle,
                    volume_serial,
                    entries: VecDeque::new(),
                    enumeration_finished: false,
                    buffer: vec![0u64; DIRECTORY_BUFFER_BYTES / size_of::<u64>()],
                },
            );
            Ok(DirectoryOpen::Opened(crate::ports::OpenedDirectory::new(
                DirectoryHandle::new(id),
                metadata.identity,
            )))
        }

        fn close_directory(&mut self, directory: DirectoryHandle) {
            let _ = self.directories.remove(&directory.get());
        }

        fn read_sidecar(
            &mut self,
            bundle: DirectoryHandle,
            location: ModuleInfoLocation,
            max_bytes: usize,
        ) -> Result<SidecarRead, PortError> {
            let bundle_raw = self
                .directories
                .get(&bundle.get())
                .map(|state| state.handle.raw())
                .ok_or(PortError::Unreadable)?;
            read_sidecar_from_bundle(bundle_raw, location, max_bytes)
        }
    }

    // Compile-time layout guard for the directory information header before
    // FileName. The OS struct uses the same C field order and padding.
    const _: () = {
        assert!(size_of::<DirectoryInfoHeader>() == DIRECTORY_HEADER_BYTES);
        assert!(size_of::<DirectoryInfoHeader>() <= DIRECTORY_BUFFER_BYTES);
    };

    #[cfg(test)]
    mod tests {
        use super::*;

        const EPOCH_100NS: i64 = 116_444_736_000_000_000;

        fn write_u16(buffer: &mut [u8], offset: usize, value: u16) {
            buffer[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
        }

        fn write_u32(buffer: &mut [u8], offset: usize, value: u32) {
            buffer[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }

        fn write_i64(buffer: &mut [u8], offset: usize, value: i64) {
            buffer[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
        }

        fn wide_name(name: &str) -> Vec<u16> {
            name.encode_utf16().collect()
        }

        fn entry_bytes(
            name: &[u16],
            file_id: i64,
            attributes: u32,
            end_of_file: i64,
            last_write_time: i64,
            next_offset: u32,
        ) -> Vec<u8> {
            let name_bytes = name.len() * 2;
            let mut buffer = vec![0u8; DIRECTORY_HEADER_BYTES + name_bytes];
            write_u32(&mut buffer, 0, next_offset);
            write_i64(&mut buffer, 24, last_write_time);
            write_i64(&mut buffer, 40, end_of_file);
            write_u32(&mut buffer, 56, attributes);
            write_u32(&mut buffer, 60, name_bytes as u32);
            write_i64(&mut buffer, 96, file_id);
            for (index, unit) in name.iter().enumerate() {
                write_u16(&mut buffer, DIRECTORY_HEADER_BYTES + index * 2, *unit);
            }
            buffer
        }

        fn simple_entry(name: &str) -> Vec<u8> {
            entry_bytes(
                &wide_name(name),
                42,
                FILE_ATTRIBUTE_DIRECTORY,
                0,
                EPOCH_100NS + 5,
                0,
            )
        }

        #[test]
        fn directory_batch_parses_identity_flags_and_ordered_entries() {
            let first_name = wide_name("First");
            let second_name = wide_name("Second");
            let first_len = DIRECTORY_HEADER_BYTES + first_name.len() * 2;
            let next_offset = (first_len + 3) & !3;
            let mut first = entry_bytes(
                &first_name,
                7,
                FILE_ATTRIBUTE_DIRECTORY
                    | FILE_ATTRIBUTE_REPARSE_POINT
                    | FILE_ATTRIBUTE_OFFLINE
                    | FILE_ATTRIBUTE_RECALL_ON_OPEN,
                0,
                EPOCH_100NS + 12_345,
                next_offset as u32,
            );
            first.resize(next_offset, 0);
            let second = entry_bytes(&second_name, 8, 0, 42, EPOCH_100NS + 1, 0);
            first.extend_from_slice(&second);
            let (raw, entries) = parse_directory_batch(&first, 0x1234).expect("valid batch");
            assert_eq!(raw, 2);
            assert_eq!(entries.len(), 2);
            assert_eq!(entries[0].name, "First");
            assert_eq!(entries[0].kind, EntryKind::Directory);
            assert_eq!(entries[0].identity, FileIdentity::new(0x1234, 7));
            assert!(entries[0].reparse_point);
            assert!(entries[0].offline);
            assert!(entries[0].recall);
            assert_eq!(entries[0].modified_at_ns, 1_234_500);
            assert_eq!(entries[1].name, "Second");
            assert_eq!(entries[1].kind, EntryKind::File);
            assert_eq!(entries[1].identity, FileIdentity::new(0x1234, 8));
            assert_eq!(entries[1].byte_size, 42);
            assert_eq!(entries[1].modified_at_ns, 100);
            assert!(!entries[1].reparse_point);
            assert!(!entries[1].offline);
            assert!(!entries[1].recall);
        }

        #[test]
        fn directory_batch_skips_dot_entries_without_dropping_later_entries() {
            let dot_name = wide_name(".");
            let dot_len = (DIRECTORY_HEADER_BYTES + dot_name.len() * 2 + 3) & !3;
            let mut buffer = entry_bytes(
                &dot_name,
                1,
                FILE_ATTRIBUTE_DIRECTORY,
                -1,
                i64::MIN,
                dot_len as u32,
            );
            buffer.resize(dot_len, 0);
            buffer.extend_from_slice(&simple_entry("Entry"));
            let (raw, entries) = parse_directory_batch(&buffer, 9).expect("dot entries skipped");
            assert_eq!(raw, 2);
            assert_eq!(entries.len(), 1);
            assert_eq!(entries[0].name, "Entry");
            assert_eq!(entries[0].identity, FileIdentity::new(9, 42));
        }

        #[test]
        fn directory_batch_rejects_malformed_headers_names_and_offsets() {
            assert_eq!(parse_directory_batch(&[], 1), Err(PortError::Unreadable));
            assert_eq!(
                parse_directory_batch(&[0u8; DIRECTORY_HEADER_BYTES - 1], 1),
                Err(PortError::Unreadable)
            );

            let base = simple_entry("Entry");
            for (offset, value) in [(60usize, 0u32), (60, 3), (60, 512), (60, 1024)] {
                let mut malformed = base.clone();
                write_u32(&mut malformed, offset, value);
                assert_eq!(
                    parse_directory_batch(&malformed, 1),
                    Err(PortError::Unreadable),
                    "name length {value}"
                );
            }

            let mut truncated_name = base.clone();
            write_u32(
                &mut truncated_name,
                60,
                (base.len() - DIRECTORY_HEADER_BYTES + 2) as u32,
            );
            assert_eq!(
                parse_directory_batch(&truncated_name, 1),
                Err(PortError::Unreadable)
            );

            let surrogate = entry_bytes(&[0xd800], 4, 0, 0, EPOCH_100NS, 0);
            assert_eq!(
                parse_directory_batch(&surrogate, 1),
                Err(PortError::Unreadable)
            );

            let negative_size = entry_bytes(&wide_name("Entry"), 4, 0, -1, EPOCH_100NS, 0);
            assert_eq!(
                parse_directory_batch(&negative_size, 1),
                Err(PortError::Unreadable)
            );

            let extreme_timestamp = entry_bytes(&wide_name("Entry"), 4, 0, 0, i64::MIN, 0);
            assert_eq!(
                parse_directory_batch(&extreme_timestamp, 1),
                Err(PortError::Unreadable)
            );

            for next_offset in [2u32, 3, 106, 4096] {
                let mut bad_next = base.clone();
                write_u32(&mut bad_next, 0, next_offset);
                assert_eq!(
                    parse_directory_batch(&bad_next, 1),
                    Err(PortError::Unreadable),
                    "next offset {next_offset}"
                );
            }

            let mut trailing_header = base.clone();
            let aligned_len = (base.len() + 3) & !3;
            trailing_header.resize(aligned_len, 0);
            write_u32(&mut trailing_header, 0, aligned_len as u32);
            assert_eq!(
                parse_directory_batch(&trailing_header, 1),
                Err(PortError::Unreadable)
            );
        }

        #[test]
        fn directory_batch_rejects_next_entry_offsets_that_overlap_the_current_record() {
            // Construct a batch where the first record's NextEntryOffset points
            // 4 bytes into its own header. Every field read by the second
            // parse is made valid, including both LastWriteTime windows, so
            // only the record-size invariant rejects it.
            let mut overlapping = vec![0u8; DIRECTORY_HEADER_BYTES + 10];
            write_u32(&mut overlapping, 0, 4);
            let first_time = EPOCH_100NS;
            write_i64(&mut overlapping, 24, first_time);
            write_u32(&mut overlapping, 32, (first_time >> 32) as u32);
            write_u32(&mut overlapping, 60, 6);
            write_u32(&mut overlapping, 64, 2);
            write_i64(&mut overlapping, 96, 7);
            for (index, unit) in [0x0041u16, 0x0042, 0x0043].into_iter().enumerate() {
                write_u16(&mut overlapping, DIRECTORY_HEADER_BYTES + index * 2, unit);
            }
            assert_eq!(
                parse_directory_batch(&overlapping, 1),
                Err(PortError::Unreadable)
            );
        }

        #[test]
        fn nt_status_mapping_separates_reparse_points_from_cloud_offline_statuses() {
            assert_eq!(map_nt_status(0), Failure::Unreadable);
            assert_eq!(
                map_nt_status(NT_STATUS_OBJECT_NAME_NOT_FOUND as i32),
                Failure::Missing
            );
            assert_eq!(
                map_nt_status(NT_STATUS_OBJECT_PATH_NOT_FOUND as i32),
                Failure::Missing
            );
            assert_eq!(
                map_nt_status(NT_STATUS_ACCESS_DENIED as i32),
                Failure::AccessDenied
            );
            assert_eq!(
                map_nt_status(NT_STATUS_SHARING_VIOLATION as i32),
                Failure::AccessDenied
            );
            assert_eq!(NT_STATUS_IO_REPARSE_TAG_NOT_HANDLED, 0xC000_0279);
            assert_eq!(NT_STATUS_REPARSE_POINT_NOT_RESOLVED, 0xC000_0280);
            assert_eq!(NT_STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING, 0xC000_CF01);
            assert_eq!(NT_STATUS_CLOUD_FILE_NOT_IN_SYNC, 0xC000_CF08);
            assert_eq!(NT_STATUS_CLOUD_FILE_NETWORK_UNAVAILABLE, 0xC000_CF11);
            assert_eq!(NT_STATUS_CLOUD_FILE_PROVIDER_TERMINATED, 0xC000_CF1D);
            assert_eq!(NT_STATUS_CLOUD_FILE_REQUEST_TIMEOUT, 0xC000_CF1F);
            for status in [
                NT_STATUS_REPARSE,
                NT_STATUS_REPARSE_POINT_ENCOUNTERED,
                NT_STATUS_IO_REPARSE_TAG_NOT_HANDLED,
                NT_STATUS_REPARSE_POINT_NOT_RESOLVED,
            ] {
                assert_eq!(map_nt_status(status as i32), Failure::ReparsePoint);
            }
            for status in [
                NT_STATUS_FILE_IS_OFFLINE,
                NT_STATUS_CLOUD_FILE_PROVIDER_NOT_RUNNING,
                NT_STATUS_CLOUD_FILE_NOT_IN_SYNC,
                NT_STATUS_CLOUD_FILE_NETWORK_UNAVAILABLE,
                NT_STATUS_CLOUD_FILE_PROVIDER_TERMINATED,
                NT_STATUS_CLOUD_FILE_REQUEST_TIMEOUT,
            ] {
                assert_eq!(map_nt_status(status as i32), Failure::Offline);
            }
            // Real open-path reparse refusal is exercised by the synthetic
            // junction/sidecar tests in tests/windows_sources.rs; this direct
            // mapping check covers the positive STATUS_REPARSE informational
            // status that NtCreateFile can return outside OPEN_REPARSE_POINT.
        }
    }
}

#[cfg(windows)]
pub use windows_impl::WindowsInventoryPort;

#[cfg(not(windows))]
mod unavailable_impl {
    use super::*;

    /// Fixed unavailable adapter for non-Windows builds.
    #[derive(Clone, Copy, Debug, Default)]
    pub struct UnavailableInventoryPort;

    impl UnavailableInventoryPort {
        pub const fn new() -> Self {
            Self
        }
    }

    impl InventoryPort for UnavailableInventoryPort {
        fn open_root(&mut self, _path: &RootPath) -> Result<DirectoryOpen, PortError> {
            Err(PortError::Unreadable)
        }

        fn next_entry(&mut self, _directory: DirectoryHandle) -> Result<NextEntry, PortError> {
            Err(PortError::Unreadable)
        }

        fn open_child_directory(
            &mut self,
            _parent: DirectoryHandle,
            _name: &str,
        ) -> Result<DirectoryOpen, PortError> {
            Err(PortError::Unreadable)
        }

        fn close_directory(&mut self, _directory: DirectoryHandle) {}

        fn read_sidecar(
            &mut self,
            _bundle: DirectoryHandle,
            _location: ModuleInfoLocation,
            _max_bytes: usize,
        ) -> Result<SidecarRead, PortError> {
            Err(PortError::Unreadable)
        }
    }
}

#[cfg(not(windows))]
pub use unavailable_impl::UnavailableInventoryPort;
