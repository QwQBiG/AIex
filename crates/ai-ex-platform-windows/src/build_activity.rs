//! Windows-only observations and handle operations for Cargo cache maintenance.
#![cfg(windows)]

use std::fs::{File, OpenOptions};
use std::io;
use std::mem::size_of;
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::Path;

use windows_sys::Win32::Foundation::{ERROR_NO_MORE_FILES, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    DELETE, FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE,
    FileDispositionInfo, SetFileInformationByHandle,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};

/// Count process names only. No command lines, process handles or PIDs leave this query.
pub fn active_build_count() -> io::Result<usize> {
    // SAFETY: process enumeration needs no target process or caller-owned buffers.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if raw == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the successful snapshot call returned a new, owned handle.
    let snapshot = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut item = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: the snapshot remains live and item has the expected writable layout.
    if unsafe { Process32FirstW(snapshot.as_raw_handle(), &mut item) } == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut count = 0;
    loop {
        let name = item.szExeFile.split(|&c| c == 0).next().unwrap_or_default();
        let name = String::from_utf16_lossy(name);
        if ["cargo.exe", "rustc.exe", "clippy-driver.exe"]
            .iter()
            .any(|tool| name.eq_ignore_ascii_case(tool))
        {
            count += 1;
        }
        // SAFETY: same live snapshot and initialized item as Process32FirstW.
        if unsafe { Process32NextW(snapshot.as_raw_handle(), &mut item) } == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                return Ok(count);
            }
            return Err(error);
        }
    }
}

/// Open without following a junction or symlink. A pinned directory cannot be
/// renamed, and a file in use by a compiler cannot be opened exclusively.
pub fn pin_cache_entry(path: &Path, directory: bool, removable: bool) -> io::Result<File> {
    let file = OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES | if removable { DELETE } else { 0 })
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .share_mode(if directory {
            FILE_SHARE_READ | FILE_SHARE_WRITE
        } else {
            0
        })
        .open(path)?;
    let metadata = file.metadata()?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
        || metadata.is_dir() != directory
        || (!directory
            && (!metadata.is_file()
                || metadata.permissions().readonly()
                || crate::file_link_count(&file)? != 1))
    {
        return Err(io::Error::other("unexpected or linked cache entry"));
    }
    Ok(file)
}

/// Remove only the object pinned during preflight. Nonempty directories fail.
pub fn remove_pinned_entry(file: File) -> io::Result<()> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    // SAFETY: the caller supplies a live owned handle; the input struct has the
    // documented layout and lives through the synchronous call.
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle(),
            FileDispositionInfo,
            std::ptr::from_ref(&info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
