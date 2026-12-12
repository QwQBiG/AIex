//! Console commands need redirected standard streams and the caller's console.
//! Bind the job at creation so even a fast-launching proxy cannot escape it.

use std::io;
use std::mem::{size_of, size_of_val};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr;

use windows_sys::Win32::Foundation::{
    DUPLICATE_SAME_ACCESS, DuplicateHandle, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Threading::*;

use super::{OwnedJobProcess, encoding, last_error, raw, spawn};
use crate::ProcessLaunch;

fn inheritable(handle: HANDLE) -> io::Result<Option<OwnedHandle>> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Ok(None);
    }
    let mut duplicate = ptr::null_mut();
    // SAFETY: duplicate a borrowed standard handle into this process. The OS
    // fills a distinct, owned handle on success. No flags of the original change.
    unsafe {
        let current = GetCurrentProcess();
        if DuplicateHandle(
            current,
            handle,
            current,
            &mut duplicate,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        ) == 0
        {
            return Err(last_error("DuplicateHandle for standard stream"));
        }
        Ok(Some(OwnedHandle::from_raw_handle(duplicate)))
    }
}

impl OwnedJobProcess {
    /// Spawn an explicitly configured command under a new job, forwarding
    /// only standard handles. Requires Windows 10 or Windows Server 2016+.
    pub fn spawn_with_stdio(launch: ProcessLaunch) -> io::Result<Self> {
        if !launch.executable.is_absolute() || !launch.directory.is_absolute() {
            return Err(encoding::invalid(
                "absolute executable and directory required",
            ));
        }
        let job = spawn::new_job()?;
        let executable = encoding::wide(launch.executable.as_os_str())?;
        let directory = encoding::wide(launch.directory.as_os_str())?;
        let mut command = encoding::command(&launch)?;
        let environment = encoding::console_environment(&launch)?;
        let streams = [
            inheritable(io::stdin().as_raw_handle())?,
            inheritable(io::stdout().as_raw_handle())?,
            inheritable(io::stderr().as_raw_handle())?,
        ];
        let handles: Vec<_> = streams.iter().flatten().map(raw).collect();
        let [stdin, stdout, stderr] = streams
            .each_ref()
            .map(|s| s.as_ref().map_or(ptr::null_mut(), raw));
        let jobs = [raw(&job)];
        let count = 1 + u32::from(!handles.is_empty());
        let mut size = 0;
        // SAFETY: the initial null probe only queries the storage size.
        unsafe { InitializeProcThreadAttributeList(ptr::null_mut(), count, 0, &mut size) };
        if size == 0 {
            return Err(last_error("InitializeProcThreadAttributeList size"));
        }
        let mut storage = vec![0usize; size.div_ceil(size_of::<usize>())];
        let list = storage.as_mut_ptr().cast();
        // SAFETY: storage is pointer-aligned and holds at least size bytes.
        if unsafe { InitializeProcThreadAttributeList(list, count, 0, &mut size) } == 0 {
            return Err(last_error("InitializeProcThreadAttributeList"));
        }
        let mut info = PROCESS_INFORMATION::default();
        let startup = STARTUPINFOEXW {
            StartupInfo: STARTUPINFOW {
                cb: size_of::<STARTUPINFOEXW>() as u32,
                dwFlags: STARTF_USESTDHANDLES,
                hStdInput: stdin,
                hStdOutput: stdout,
                hStdError: stderr,
                ..Default::default()
            },
            lpAttributeList: list,
        };
        // SAFETY: both handle arrays and storage outlive the attribute list.
        // Only the standard streams can be inherited. All UTF-16 buffers and
        // the STARTUPINFOEXW remain live through CreateProcessW.
        let result = unsafe {
            'create: {
                for (key, values) in [
                    (PROC_THREAD_ATTRIBUTE_JOB_LIST, jobs.as_slice()),
                    (PROC_THREAD_ATTRIBUTE_HANDLE_LIST, handles.as_slice()),
                ] {
                    if !values.is_empty()
                        && UpdateProcThreadAttribute(
                            list,
                            0,
                            key as usize,
                            values.as_ptr().cast(),
                            size_of_val(values),
                            ptr::null_mut(),
                            ptr::null(),
                        ) == 0
                    {
                        break 'create Err(last_error("UpdateProcThreadAttribute"));
                    }
                }
                if CreateProcessW(
                    executable.as_ptr(),
                    command.as_mut_ptr(),
                    ptr::null(),
                    ptr::null(),
                    i32::from(!handles.is_empty()),
                    EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                    environment.as_ptr().cast(),
                    directory.as_ptr(),
                    ptr::from_ref(&startup).cast(),
                    &mut info,
                ) == 0
                {
                    break 'create Err(last_error("CreateProcessW for console command"));
                }
                Ok(())
            }
        };
        // SAFETY: list was successfully initialized and is no longer in use.
        unsafe { DeleteProcThreadAttributeList(list) };
        result?;
        // SAFETY: CreateProcessW transferred two independently owned handles.
        unsafe {
            drop(OwnedHandle::from_raw_handle(info.hThread));
            Ok(Self {
                job,
                process: OwnedHandle::from_raw_handle(info.hProcess),
                id: info.dwProcessId,
            })
        }
    }
}
