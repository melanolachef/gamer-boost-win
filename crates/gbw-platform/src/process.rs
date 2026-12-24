//! Process enumeration and inspection.

use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf};

use gbw_domain::{ProcessDetails, ProcessEntry, ProcessIdentity};
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_NO_MORE_FILES, FILETIME, HANDLE},
        System::{
            Diagnostics::ToolHelp::{
                CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                TH32CS_SNAPPROCESS,
            },
            Threading::{
                GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
            },
        },
    },
    core::PWSTR,
};

use crate::{Result, error::Context, text::from_wide_nul};

/// Longest path Windows supports, in UTF-16 units.
const MAX_LONG_PATH: usize = 32_768;

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: the handle is owned by this value and closed exactly once.
        // Failure to close cannot be acted upon.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Lists running processes without opening any of them.
pub fn list() -> Result<Vec<ProcessEntry>> {
    // SAFETY: no pointers are involved.
    let snapshot = OwnedHandle(
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
            .context("CreateToolhelp32Snapshot")?,
    );
    let mut row = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut entries = Vec::new();

    // SAFETY: the snapshot is open and `row.dwSize` is initialized.
    let mut next = unsafe { Process32FirstW(snapshot.0, &mut row) };
    while next.is_ok() {
        entries.push(ProcessEntry {
            pid: row.th32ProcessID,
            parent_pid: row.th32ParentProcessID,
            name: from_wide_nul(&row.szExeFile),
        });
        // SAFETY: as above.
        next = unsafe { Process32NextW(snapshot.0, &mut row) };
    }
    match next {
        Err(error) if error.code() != ERROR_NO_MORE_FILES.to_hresult() => {
            Err(error).context("Process32NextW")
        }
        _ => Ok(entries),
    }
}

/// Reads the identity and path of a process.
///
/// Uses only `PROCESS_QUERY_LIMITED_INFORMATION`, the least intrusive access
/// right. It fails for some protected processes, which callers must expect.
pub fn inspect(pid: u32) -> Result<ProcessDetails> {
    // SAFETY: no pointers are involved.
    let process = OwnedHandle(
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
            .context("OpenProcess")?,
    );

    let mut created = FILETIME::default();
    let (mut exited, mut kernel, mut user) = Default::default();
    // SAFETY: the handle is open and all four out pointers are valid.
    unsafe { GetProcessTimes(process.0, &mut created, &mut exited, &mut kernel, &mut user) }
        .context("GetProcessTimes")?;

    let mut buffer = vec![0_u16; MAX_LONG_PATH];
    let mut length = buffer.len() as u32;
    // SAFETY: `buffer` is writable for `length` UTF-16 units.
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    }
    .context("QueryFullProcessImageNameW")?;

    Ok(ProcessDetails {
        identity: ProcessIdentity {
            pid,
            created_at: u64::from(created.dwHighDateTime) << 32 | u64::from(created.dwLowDateTime),
        },
        path: PathBuf::from(OsString::from_wide(&buffer[..length as usize])),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_contains_the_current_process() {
        let pid = std::process::id();
        assert!(list().unwrap().iter().any(|entry| entry.pid == pid));
    }

    #[test]
    fn inspect_reports_the_current_executable() {
        let details = inspect(std::process::id()).unwrap();
        assert_eq!(details.path, std::env::current_exe().unwrap());
        assert!(details.identity.created_at > 0);
    }

    #[test]
    fn inspecting_the_idle_process_is_an_error() {
        assert!(inspect(0).is_err());
    }
}
