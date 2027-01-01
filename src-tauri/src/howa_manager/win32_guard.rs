use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SacProbeResult {
    Passed,
    BlockedBySac { code: u32, message: String },
    OtherError { code: u32, message: String },
}

#[cfg(windows)]
pub fn is_game_process_running() -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        let mut found = false;
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let len = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
                if name.eq_ignore_ascii_case("UmamusumePrettyDerby.exe") {
                    found = true;
                    break;
                }
                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }

        CloseHandle(snapshot);
        found
    }
}

#[cfg(not(windows))]
pub fn is_game_process_running() -> bool {
    false
}

/// Runs a non-executing Windows Code Integrity / Smart App Control probe on `staged_dll`.
/// Uses `DONT_RESOLVE_DLL_REFERENCES` so `DllMain` is NEVER executed.
#[cfg(windows)]
pub fn run_sac_preflight_probe(staged_dll: &Path) -> SacProbeResult {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError};
    use windows_sys::Win32::System::LibraryLoader::{DONT_RESOLVE_DLL_REFERENCES, LoadLibraryExW};

    const ERROR_SYSTEM_INTEGRITY_POLICY_VIOLATION: u32 = 4551;

    let wide: Vec<u16> = staged_dll
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let hmod = LoadLibraryExW(
            wide.as_ptr(),
            std::ptr::null_mut(),
            DONT_RESOLVE_DLL_REFERENCES,
        );
        if !hmod.is_null() {
            FreeLibrary(hmod);
            return SacProbeResult::Passed;
        }

        let err = GetLastError();
        if err == ERROR_SYSTEM_INTEGRITY_POLICY_VIOLATION {
            SacProbeResult::BlockedBySac {
                code: err,
                message: "Windows Smart App Control blocked loading version.dll (error 4551)."
                    .to_string(),
            }
        } else {
            SacProbeResult::OtherError {
                code: err,
                message: format!("Pre-flight DLL probe failed with Win32 error {err}."),
            }
        }
    }
}

#[cfg(not(windows))]
pub fn run_sac_preflight_probe(_staged_dll: &Path) -> SacProbeResult {
    SacProbeResult::Passed
}
