use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX: u32 = 0x0022_0448;
const HIDUSBF_DRIVER_PATH: &str = r"C:\Windows\System32\drivers\hidusbf.sys";
const HIDUSBF_TOKEN: &str = "hidusbf";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsbEndpointProbe {
    pub usb_speed: u8,
    pub speed_label: String,
    pub ep_in_binterval: Option<u8>,
    pub ep_out_binterval: Option<u8>,
    pub live_hz: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbPollingDevice {
    pub instance_id: String,
    pub hardware_label: String,
    pub attached: bool,
    pub service: String,
    pub driver_key: Option<String>,
    pub location_info: Option<String>,
    pub port_number: Option<u32>,
    pub filter_on: bool,
    pub lower_filters: Vec<String>,
    pub registry_binterval: Option<u32>,
    pub configured_hz: Option<u32>,
    pub usb_speed: u8,
    pub speed_label: String,
    pub live_ep_binterval: Option<u8>,
    pub live_hz: Option<u32>,
    pub child_hid_filtered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbPollingStatus {
    pub driver_file_exists: bool,
    pub service_installed: bool,
    pub service_start_type: Option<u32>,
    pub service_running: bool,
    pub process_elevated: bool,
    pub patch_usb_port: Option<u32>,
    pub patch_usb_xhci: Option<u32>,
    pub supported_rates_hz: Vec<u32>,
    pub devices: Vec<UsbPollingDevice>,
    pub active_instance_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbPollingApplyResult {
    pub ok: bool,
    pub restarted: bool,
    pub replug_recommended: bool,
    pub used_elevation: bool,
    pub message: String,
    pub status: UsbPollingStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ElevatedCliReport {
    ok: bool,
    restarted: bool,
    replug_recommended: bool,
    message: String,
}

pub fn speed_label(usb_speed: u8) -> &'static str {
    match usb_speed {
        0 => "Low-Speed (1.5 Mbps)",
        1 => "Full-Speed (12 Mbps)",
        2 => "High-Speed (480 Mbps)",
        3 => "SuperSpeed (5+ Gbps)",
        _ => "Unknown (DualSense HS)",
    }
}

/// DualSense (`VID_054C&PID_0CE6` / `0DF2`) runs USB 2.0 High-Speed (`125 us` microframes),
/// where USB interrupt polling follows `8000 >> (bInterval - 1)` Hz (matching SweetLow Setup.exe).
pub fn binterval_to_hz(usb_speed: u8, binterval: u32) -> Option<u32> {
    if binterval == 0 {
        return None;
    }
    if usb_speed == 1 || usb_speed == 0 {
        // Low/Full-Speed uses 1 ms frames unless patched (`16`/`32` = 62/31 Hz stock).
        match binterval {
            1 => Some(1000),
            2 => Some(500),
            4 => Some(250),
            8 => Some(125),
            16 => Some(62),
            32 => Some(31),
            n if n < 128 => Some(1000 / n),
            _ => None,
        }
    } else if (1..=8).contains(&binterval) {
        Some(8000 >> (binterval - 1))
    } else {
        None
    }
}

/// Maps requested polling Hz (`0` = Default/native descriptor) to `hidusbf` `bInterval` DWORD.
pub fn hz_to_binterval(usb_speed: u8, target_hz: u32) -> Result<Option<u32>, String> {
    if target_hz == 0 {
        return Ok(None);
    }
    if usb_speed == 1 || usb_speed == 0 {
        match target_hz {
            1000 => Ok(Some(1)),
            500 => Ok(Some(2)),
            250 => Ok(Some(4)),
            125 => Ok(Some(8)),
            62 => Ok(Some(16)),
            31 => Ok(Some(32)),
            2000 | 4000 | 8000 => Err(format!(
                "{target_hz} Hz requires a USB 2.0/3.x High-Speed link (this port negotiated Full/Low Speed)."
            )),
            _ => Err(format!("Unsupported Full-Speed polling rate: {target_hz} Hz")),
        }
    } else {
        match target_hz {
            8000 => Ok(Some(1)),
            4000 => Ok(Some(2)),
            2000 => Ok(Some(3)),
            1000 => Ok(Some(4)),
            500 => Ok(Some(5)),
            250 => Ok(Some(6)),
            125 => Ok(Some(7)),
            _ => Err(format!(
                "Unsupported High-Speed DualSense polling rate: {target_hz} Hz"
            )),
        }
    }
}

pub fn update_filter_list(existing: &[String], enable_hidusbf: bool) -> Vec<String> {
    let mut out: Vec<String> = existing
        .iter()
        .filter(|s| !s.trim().is_empty() && !s.eq_ignore_ascii_case(HIDUSBF_TOKEN))
        .cloned()
        .collect();
    if enable_hidusbf {
        out.push(HIDUSBF_TOKEN.to_string());
    }
    out
}

pub fn parse_usb_port(location_info: &str) -> Option<u32> {
    let idx = location_info.find("Port_#")?;
    let digits: String = location_info[idx + 6..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u32>().ok().filter(|&p| p > 0)
}

/// Parses packed `USB_NODE_CONNECTION_INFORMATION_EX` (`pack(1)` layout verified against usbioctl.h).
pub fn parse_usb_connection_info(buf: &[u8]) -> Option<UsbEndpointProbe> {
    if buf.len() < 35 {
        return None;
    }
    let connection_status = u32::from_le_bytes([buf[31], buf[32], buf[33], buf[34]]);
    if connection_status != 1 {
        return None;
    }
    let usb_speed = buf[23];
    let num_pipes = u32::from_le_bytes([buf[27], buf[28], buf[29], buf[30]]) as usize;
    let mut ep_in_binterval = None;
    let mut ep_out_binterval = None;

    for i in 0..num_pipes.min(16) {
        let base = 35 + i * 11;
        if base + 11 > buf.len() {
            break;
        }
        let ep_addr = buf[base + 2];
        let bm_attr = buf[base + 3] & 0x03;
        let binterval = buf[base + 6];
        if bm_attr == 0x03 {
            if (ep_addr & 0x80) != 0 {
                if ep_in_binterval.is_none() {
                    ep_in_binterval = Some(binterval);
                }
            } else if ep_out_binterval.is_none() {
                ep_out_binterval = Some(binterval);
            }
        }
    }

    let live_hz = ep_in_binterval.and_then(|b| binterval_to_hz(usb_speed, b as u32));
    Some(UsbEndpointProbe {
        usb_speed,
        speed_label: speed_label(usb_speed).to_string(),
        ep_in_binterval,
        ep_out_binterval,
        live_hz,
    })
}

pub fn is_valid_dualsense_usb_instance(instance_id: &str) -> bool {
    let trimmed = instance_id.trim();
    if trimmed.is_empty() || trimmed.len() > 128 {
        return false;
    }
    if trimmed.chars().any(|c| c.is_control() || c.is_ascii_whitespace()) {
        return false;
    }
    let upper = trimmed.to_ascii_uppercase();
    if upper.contains("..") || upper.contains('/') || upper.contains("&MI_") {
        return false;
    }
    let rest = if let Some(s) = upper.strip_prefix(r"USB\VID_054C&PID_0CE6\") {
        s
    } else if let Some(s) = upper.strip_prefix(r"USB\VID_054C&PID_0DF2\") {
        s
    } else {
        return false;
    };
    !rest.is_empty()
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '&' | '-'))
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

fn from_wide_slice(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    std::ffi::OsString::from_wide(&buf[..end])
        .to_string_lossy()
        .into_owned()
}

fn parse_multi_sz(words: &[u16]) -> Vec<String> {
    words
        .split(|&w| w == 0)
        .filter(|part| !part.is_empty())
        .map(|part| std::ffi::OsString::from_wide(part).to_string_lossy().into_owned())
        .collect()
}

fn encode_multi_sz(items: &[String]) -> Vec<u8> {
    let mut wide: Vec<u16> = Vec::new();
    for item in items {
        if !item.is_empty() {
            wide.extend(OsStr::new(item).encode_wide());
            wide.push(0);
        }
    }
    wide.push(0);
    let mut bytes = Vec::with_capacity(wide.len() * 2);
    for w in wide {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    bytes
}

#[cfg(target_os = "windows")]
mod win_impl {
    use super::*;
    use std::ptr::{null, null_mut};
    use winapi::um::cfgmgr32::{
        CM_Get_Device_IDW, CM_Get_Device_Interface_ListW, CM_Get_Device_Interface_List_SizeW,
        CM_Get_Parent, CM_Locate_DevNodeW, CM_LOCATE_DEVNODE_NORMAL, CR_SUCCESS, DEVINST,
    };
    use winapi::shared::guiddef::GUID;
    use winapi::shared::minwindef::{BOOL, DWORD, FALSE, HKEY, LPBYTE};
    use winapi::shared::winerror::{ERROR_CANCELLED, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS};
    use winapi::um::errhandlingapi::GetLastError;
    use winapi::um::fileapi::{
        CreateFileW, GetFileInformationByHandle, GetFileType, BY_HANDLE_FILE_INFORMATION,
        OPEN_EXISTING,
    };
    use winapi::um::handleapi::{CloseHandle, INVALID_HANDLE_VALUE};
    use winapi::um::ioapiset::DeviceIoControl;
    use winapi::um::libloaderapi::{FreeLibrary, GetProcAddress, LoadLibraryExA};
    use winapi::um::processthreadsapi::{GetCurrentProcess, GetExitCodeProcess, OpenProcessToken};
    use winapi::um::securitybaseapi::GetTokenInformation;
    use winapi::um::shellapi::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use winapi::um::synchapi::WaitForSingleObject;
    use winapi::um::winbase::{FILE_FLAG_OPEN_REPARSE_POINT, FILE_TYPE_DISK, INFINITE};
    use winapi::um::winnt::{
        TokenElevation, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL,
        FILE_ATTRIBUTE_REPARSE_POINT, FILE_SHARE_READ, FILE_SHARE_WRITE, GENERIC_READ,
        GENERIC_WRITE, KEY_READ, KEY_WRITE, REG_DWORD, REG_MULTI_SZ, REG_SZ, TOKEN_ELEVATION,
        TOKEN_QUERY,
    };

    #[link(name = "kernel32")]
    extern "system" {
        fn GetSystemDirectoryW(lpBuffer: *mut u16, uSize: u32) -> u32;
    }

    pub fn system32_dir() -> PathBuf {
        let mut buf = [0u16; 260];
        let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) };
        if len > 0 && (len as usize) < buf.len() {
            PathBuf::from(OsString::from_wide(&buf[..len as usize]))
        } else {
            PathBuf::from(r"C:\Windows\System32")
        }
    }

    pub fn generate_report_nonce_hex() -> String {
        use std::ffi::c_void;
        const LOAD_LIBRARY_SEARCH_SYSTEM32: DWORD = 0x0000_0800;
        const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
        let mut raw = [0u8; 16];
        let mut rng_ok = false;
        unsafe {
            let h = LoadLibraryExA(
                b"bcrypt.dll\0".as_ptr() as *const i8,
                null_mut(),
                LOAD_LIBRARY_SEARCH_SYSTEM32,
            );
            if !h.is_null() {
                type BCryptGenRandomFn =
                    unsafe extern "system" fn(*mut c_void, *mut u8, u32, u32) -> i32;
                let p = GetProcAddress(h, b"BCryptGenRandom\0".as_ptr() as *const i8);
                if !p.is_null() {
                    let f: BCryptGenRandomFn = std::mem::transmute(p);
                    rng_ok = f(
                        null_mut(),
                        raw.as_mut_ptr(),
                        raw.len() as u32,
                        BCRYPT_USE_SYSTEM_PREFERRED_RNG,
                    ) == 0;
                }
                FreeLibrary(h);
            }
        }
        if !rng_ok {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            raw = (nanos ^ ((std::process::id() as u128) << 64)).to_le_bytes();
        }
        let mut out = String::with_capacity(32);
        for b in raw {
            out.push_str(&format!("{b:02x}"));
        }
        out
    }

    /// Writes elevated CLI JSON strictly into an existing non-reparse, single-link temp report file.
    pub fn write_elevated_report_safely(path: &Path, json: &str) -> Result<(), String> {
        use std::os::windows::io::FromRawHandle;
        if !is_valid_elevated_report_path(path) {
            return Err("Rejected unsafe elevated report path.".to_string());
        }
        let wpath = to_wide(&path.to_string_lossy());
        let h = unsafe {
            CreateFileW(
                wpath.as_ptr(),
                GENERIC_WRITE,
                0,
                null_mut(),
                OPEN_EXISTING,
                FILE_FLAG_OPEN_REPARSE_POINT | FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return Err("Report target missing or locked.".to_string());
        }
        let ftype = unsafe { GetFileType(h) };
        let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
        let info_ok = unsafe { GetFileInformationByHandle(h, &mut info) } != 0;
        let bad_attrs = (info.dwFileAttributes
            & (FILE_ATTRIBUTE_REPARSE_POINT | FILE_ATTRIBUTE_DIRECTORY))
            != 0;
        if ftype != FILE_TYPE_DISK || !info_ok || bad_attrs || info.nNumberOfLinks != 1 {
            unsafe {
                CloseHandle(h);
            }
            return Err("Rejected reparse point, directory, or hardlinked report target.".to_string());
        }
        let mut file = unsafe { std::fs::File::from_raw_handle(h as _) };
        file.set_len(0).map_err(|e| format!("truncate failed: {e}"))?;
        file.write_all(json.as_bytes())
            .map_err(|e| format!("write failed: {e}"))?;
        file.flush().map_err(|e| format!("flush failed: {e}"))
    }
    use winapi::um::winreg::{
        RegCloseKey, RegDeleteValueW, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW,
        RegSetValueExW, HKEY_LOCAL_MACHINE,
    };
    use winapi::um::winsvc::{
        CloseServiceHandle, OpenSCManagerW, OpenServiceW, QueryServiceStatus, SC_MANAGER_CONNECT,
        SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_STATUS,
    };
    use winapi::um::winuser::SW_HIDE;

    struct RegKeyGuard(HKEY);
    impl Drop for RegKeyGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    RegCloseKey(self.0);
                }
            }
        }
    }

    fn open_hklm(subkey: &str, access: u32) -> Option<RegKeyGuard> {
        let wide = to_wide(subkey);
        let mut hkey: HKEY = null_mut();
        let rc = unsafe { RegOpenKeyExW(HKEY_LOCAL_MACHINE, wide.as_ptr(), 0, access, &mut hkey) };
        if rc == ERROR_SUCCESS as i32 && !hkey.is_null() {
            Some(RegKeyGuard(hkey))
        } else {
            None
        }
    }

    fn reg_read_sz(key: HKEY, name: &str) -> Option<String> {
        let wname = to_wide(name);
        let mut ty: DWORD = 0;
        let mut len: DWORD = 0;
        let rc = unsafe {
            RegQueryValueExW(key, wname.as_ptr(), null_mut(), &mut ty, null_mut(), &mut len)
        };
        if rc != ERROR_SUCCESS as i32 || ty != REG_SZ || len < 2 {
            return None;
        }
        let mut buf = vec![0u16; (len as usize + 1) / 2];
        let rc = unsafe {
            RegQueryValueExW(
                key,
                wname.as_ptr(),
                null_mut(),
                &mut ty,
                buf.as_mut_ptr() as LPBYTE,
                &mut len,
            )
        };
        if rc != ERROR_SUCCESS as i32 {
            return None;
        }
        Some(from_wide_slice(&buf))
    }

    fn reg_read_dword(key: HKEY, name: &str) -> Option<u32> {
        let wname = to_wide(name);
        let mut ty: DWORD = 0;
        let mut val: DWORD = 0;
        let mut len: DWORD = 4;
        let rc = unsafe {
            RegQueryValueExW(
                key,
                wname.as_ptr(),
                null_mut(),
                &mut ty,
                (&mut val as *mut DWORD) as LPBYTE,
                &mut len,
            )
        };
        if rc == ERROR_SUCCESS as i32 && ty == REG_DWORD && len == 4 {
            Some(val)
        } else {
            None
        }
    }

    fn reg_read_multi_sz(key: HKEY, name: &str) -> Vec<String> {
        let wname = to_wide(name);
        let mut ty: DWORD = 0;
        let mut len: DWORD = 0;
        let rc = unsafe {
            RegQueryValueExW(key, wname.as_ptr(), null_mut(), &mut ty, null_mut(), &mut len)
        };
        if rc != ERROR_SUCCESS as i32 || ty != REG_MULTI_SZ || len < 2 {
            return Vec::new();
        }
        let mut buf = vec![0u16; (len as usize + 1) / 2];
        let rc = unsafe {
            RegQueryValueExW(
                key,
                wname.as_ptr(),
                null_mut(),
                &mut ty,
                buf.as_mut_ptr() as LPBYTE,
                &mut len,
            )
        };
        if rc != ERROR_SUCCESS as i32 {
            return Vec::new();
        }
        parse_multi_sz(&buf)
    }

    fn reg_enum_subkeys(key: HKEY) -> Vec<String> {
        let mut out = Vec::new();
        let mut idx: DWORD = 0;
        let mut buf = [0u16; 260];
        loop {
            let mut len: DWORD = buf.len() as DWORD;
            let rc = unsafe {
                RegEnumKeyExW(
                    key,
                    idx,
                    buf.as_mut_ptr(),
                    &mut len,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };
            if rc == ERROR_NO_MORE_ITEMS as i32 {
                break;
            }
            if rc == ERROR_SUCCESS as i32 {
                out.push(from_wide_slice(&buf[..len as usize]));
            } else {
                break;
            }
            idx += 1;
        }
        out
    }

    fn reg_write_dword(key: HKEY, name: &str, value: u32) -> Result<(), String> {
        let wname = to_wide(name);
        let rc = unsafe {
            RegSetValueExW(
                key,
                wname.as_ptr(),
                0,
                REG_DWORD,
                (&value as *const u32) as *const u8,
                4,
            )
        };
        if rc == ERROR_SUCCESS as i32 {
            Ok(())
        } else {
            Err(format!("RegSetValueExW({name}) failed: Win32 {rc}"))
        }
    }

    fn reg_delete_value(key: HKEY, name: &str) -> Result<(), String> {
        let wname = to_wide(name);
        let rc = unsafe { RegDeleteValueW(key, wname.as_ptr()) };
        if rc == ERROR_SUCCESS as i32 || rc == 2 {
            Ok(())
        } else {
            Err(format!("RegDeleteValueW({name}) failed: Win32 {rc}"))
        }
    }

    fn reg_write_multi_sz(key: HKEY, name: &str, items: &[String]) -> Result<(), String> {
        if items.is_empty() {
            return reg_delete_value(key, name);
        }
        let wname = to_wide(name);
        let bytes = encode_multi_sz(items);
        let rc = unsafe {
            RegSetValueExW(
                key,
                wname.as_ptr(),
                0,
                REG_MULTI_SZ,
                bytes.as_ptr(),
                bytes.len() as DWORD,
            )
        };
        if rc == ERROR_SUCCESS as i32 {
            Ok(())
        } else {
            Err(format!("RegSetValueExW({name}) failed: Win32 {rc}"))
        }
    }

    pub fn is_process_elevated() -> bool {
        unsafe {
            let mut token = null_mut();
            if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
                return false;
            }
            let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
            let mut ret_len: DWORD = 0;
            let ok = GetTokenInformation(
                token,
                TokenElevation,
                &mut elev as *mut _ as *mut _,
                std::mem::size_of::<TOKEN_ELEVATION>() as DWORD,
                &mut ret_len,
            );
            CloseHandle(token);
            ok != 0 && elev.TokenIsElevated != 0
        }
    }

    fn query_hidusbf_service() -> (bool, Option<u32>, bool) {
        let reg_key = open_hklm(r"SYSTEM\CurrentControlSet\Services\HIDUSBF", KEY_READ);
        let start_type = reg_key
            .as_ref()
            .and_then(|k| reg_read_dword(k.0, "Start"));

        let mut running = false;
        let mut installed = reg_key.is_some();
        unsafe {
            let scm = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
            if !scm.is_null() {
                let name = to_wide("HIDUSBF");
                let svc = OpenServiceW(scm, name.as_ptr(), SERVICE_QUERY_STATUS);
                if !svc.is_null() {
                    installed = true;
                    let mut st: SERVICE_STATUS = std::mem::zeroed();
                    if QueryServiceStatus(svc, &mut st) != 0 {
                        running = st.dwCurrentState == SERVICE_RUNNING;
                    }
                    CloseServiceHandle(svc);
                }
                CloseServiceHandle(scm);
            }
        }
        (installed, start_type, running)
    }

    fn probe_live_usb_endpoint(instance_id: &str, port_hint: Option<u32>) -> Option<UsbEndpointProbe> {
        let mut w_inst = to_wide(instance_id);
        let mut devinst: DEVINST = 0;
        let cr = unsafe {
            CM_Locate_DevNodeW(&mut devinst, w_inst.as_mut_ptr(), CM_LOCATE_DEVNODE_NORMAL)
        };
        if cr != CR_SUCCESS || devinst == 0 {
            return None;
        }
        let port = port_hint?;
        let mut parent_devinst: DEVINST = 0;
        if unsafe { CM_Get_Parent(&mut parent_devinst, devinst, 0) } != CR_SUCCESS {
            return None;
        }
        let mut parent_buf = [0u16; 260];
        if unsafe { CM_Get_Device_IDW(parent_devinst, parent_buf.as_mut_ptr(), 260, 0) } != CR_SUCCESS
        {
            return None;
        }

        // GUID_DEVINTERFACE_USB_HUB = {f18a0e88-c30c-11d0-8815-00a0c906bed8}
        let hub_guid = GUID {
            Data1: 0xf18a_0e88,
            Data2: 0xc30c,
            Data3: 0x11d0,
            Data4: [0x88, 0x15, 0x00, 0xa0, 0xc9, 0x06, 0xbe, 0xd8],
        };
        let mut list_len: u32 = 0;
        let cr_sz = unsafe {
            CM_Get_Device_Interface_List_SizeW(
                &mut list_len,
                &hub_guid as *const GUID as *mut GUID,
                parent_buf.as_mut_ptr(),
                0,
            )
        };
        if cr_sz != CR_SUCCESS || list_len <= 1 {
            return None;
        }
        let mut iface_buf = vec![0u16; list_len as usize];
        let cr_list = unsafe {
            CM_Get_Device_Interface_ListW(
                &hub_guid as *const GUID as *mut GUID,
                parent_buf.as_mut_ptr(),
                iface_buf.as_mut_ptr(),
                list_len,
                0,
            )
        };
        if cr_list != CR_SUCCESS {
            return None;
        }
        let paths = parse_multi_sz(&iface_buf);
        let hub_path = paths.into_iter().next()?;
        let w_hub = to_wide(&hub_path);
        let h = unsafe {
            CreateFileW(
                w_hub.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                null_mut(),
                OPEN_EXISTING,
                0,
                null_mut(),
            )
        };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return None;
        }

        let mut io_buf = vec![0u8; 512];
        io_buf[0..4].copy_from_slice(&port.to_le_bytes());
        let mut returned: DWORD = 0;
        let ok = unsafe {
            DeviceIoControl(
                h,
                IOCTL_USB_GET_NODE_CONNECTION_INFORMATION_EX,
                io_buf.as_mut_ptr() as *mut _,
                io_buf.len() as DWORD,
                io_buf.as_mut_ptr() as *mut _,
                io_buf.len() as DWORD,
                &mut returned,
                null_mut(),
            )
        };
        unsafe {
            CloseHandle(h);
        }
        if ok == 0 || returned < 35 {
            return None;
        }
        parse_usb_connection_info(&io_buf[..returned as usize])
    }

    fn is_attached(instance_id: &str) -> bool {
        let mut w_inst = to_wide(instance_id);
        let mut devinst: DEVINST = 0;
        unsafe {
            CM_Locate_DevNodeW(&mut devinst, w_inst.as_mut_ptr(), CM_LOCATE_DEVNODE_NORMAL)
                == CR_SUCCESS
        }
    }

    fn check_child_hid_filtered(parent_prefix: Option<&str>) -> bool {
        let Some(prefix) = parent_prefix else {
            return false;
        };
        let Some(usb_root) = open_hklm(r"SYSTEM\CurrentControlSet\Enum\USB", KEY_READ) else {
            return false;
        };
        for hw in reg_enum_subkeys(usb_root.0) {
            let up = hw.to_ascii_uppercase();
            if !(up.starts_with("VID_054C&PID_0CE6&MI_") || up.starts_with("VID_054C&PID_0DF2&MI_"))
            {
                continue;
            }
            if let Some(hw_key) = open_hklm(&format!(r"SYSTEM\CurrentControlSet\Enum\USB\{hw}"), KEY_READ) {
                for inst in reg_enum_subkeys(hw_key.0) {
                    if !inst.eq_ignore_ascii_case(prefix) && !inst.starts_with(prefix) {
                        continue;
                    }
                    if let Some(ik) = open_hklm(&format!(r"SYSTEM\CurrentControlSet\Enum\USB\{hw}\{inst}"), KEY_READ) {
                        let lf = reg_read_multi_sz(ik.0, "LowerFilters");
                        if lf.iter().any(|s| s.eq_ignore_ascii_case(HIDUSBF_TOKEN)) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    pub fn read_status() -> UsbPollingStatus {
        let driver_file_exists = Path::new(HIDUSBF_DRIVER_PATH).exists();
        let (service_installed, service_start_type, service_running) = query_hidusbf_service();

        let params_key = open_hklm(r"SYSTEM\CurrentControlSet\Services\HIDUSBF\Parameters", KEY_READ)
            .or_else(|| open_hklm(r"SYSTEM\CurrentControlSet\Control\HIDUSBF", KEY_READ));
        let patch_usb_port = params_key.as_ref().and_then(|k| reg_read_dword(k.0, "PatchUSBPort"));
        let patch_usb_xhci = params_key.as_ref().and_then(|k| reg_read_dword(k.0, "PatchUSBXHCI"));

        let mut devices = Vec::new();
        for hw in ["VID_054C&PID_0CE6", "VID_054C&PID_0DF2"] {
            let label = if hw.ends_with("0DF2") {
                "DualSense Edge (VID_054C&PID_0DF2)"
            } else {
                "DualSense Wireless Controller (VID_054C&PID_0CE6)"
            };
            let Some(hw_key) = open_hklm(&format!(r"SYSTEM\CurrentControlSet\Enum\USB\{hw}"), KEY_READ) else {
                continue;
            };
            for inst in reg_enum_subkeys(hw_key.0) {
                let instance_id = format!(r"USB\{hw}\{inst}");
                let Some(inst_key) =
                    open_hklm(&format!(r"SYSTEM\CurrentControlSet\Enum\USB\{hw}\{inst}"), KEY_READ)
                else {
                    continue;
                };
                let service = reg_read_sz(inst_key.0, "Service").unwrap_or_default();
                let driver_key = reg_read_sz(inst_key.0, "Driver");
                let location_info = reg_read_sz(inst_key.0, "LocationInformation");
                let port_number = location_info
                    .as_deref()
                    .and_then(parse_usb_port)
                    .or_else(|| reg_read_dword(inst_key.0, "Address").filter(|&a| a > 0));
                let lower_filters = reg_read_multi_sz(inst_key.0, "LowerFilters");
                let filter_on = lower_filters
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(HIDUSBF_TOKEN));
                let parent_prefix = reg_read_sz(inst_key.0, "ParentIdPrefix");
                let child_hid_filtered = check_child_hid_filtered(parent_prefix.as_deref());

                let registry_binterval = driver_key.as_deref().and_then(|dk| {
                    open_hklm(&format!(r"SYSTEM\CurrentControlSet\Control\Class\{dk}"), KEY_READ)
                        .and_then(|ck| reg_read_dword(ck.0, "bInterval"))
                });

                let attached = is_attached(&instance_id);
                let live = if attached {
                    probe_live_usb_endpoint(&instance_id, port_number)
                } else {
                    None
                };

                // DualSense hardware is natively USB 2.0 High-Speed (`2`) when disconnected/unknown.
                let usb_speed = live.as_ref().map(|l| l.usb_speed).unwrap_or(2);
                let configured_hz = registry_binterval.and_then(|b| binterval_to_hz(usb_speed, b));

                devices.push(UsbPollingDevice {
                    instance_id,
                    hardware_label: label.to_string(),
                    attached,
                    service,
                    driver_key,
                    location_info,
                    port_number,
                    filter_on,
                    lower_filters,
                    registry_binterval,
                    configured_hz,
                    usb_speed,
                    speed_label: live
                        .as_ref()
                        .map(|l| l.speed_label.clone())
                        .unwrap_or_else(|| speed_label(usb_speed).to_string()),
                    live_ep_binterval: live.as_ref().and_then(|l| l.ep_in_binterval),
                    live_hz: live.as_ref().and_then(|l| l.live_hz),
                    child_hid_filtered,
                });
            }
        }

        // Put currently attached device first, and pick recommended supported rates for its bus speed.
        devices.sort_by_key(|d| (!d.attached, !d.filter_on));
        let active_instance_id = devices.iter().find(|d| d.attached).or(devices.first()).map(|d| d.instance_id.clone());
        let active_speed = devices.first().map(|d| d.usb_speed).unwrap_or(2);
        let supported_rates_hz = if active_speed == 1 || active_speed == 0 {
            vec![0, 125, 250, 500, 1000]
        } else {
            vec![0, 250, 500, 1000, 2000, 4000, 8000]
        };

        UsbPollingStatus {
            driver_file_exists,
            service_installed,
            service_start_type,
            service_running,
            process_elevated: is_process_elevated(),
            patch_usb_port,
            patch_usb_xhci,
            supported_rates_hz,
            devices,
            active_instance_id,
        }
    }

    pub fn apply_direct(
        instance_id: &str,
        target_hz: u32,
        filter_on: bool,
        restart_device: bool,
    ) -> ElevatedCliReport {
        if !is_valid_dualsense_usb_instance(instance_id) {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: format!("Invalid DualSense USB instance ID: {instance_id}"),
            };
        }
        if !Path::new(HIDUSBF_DRIVER_PATH).exists() {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: format!(
                    "Driver {HIDUSBF_DRIVER_PATH} is not installed yet. Install HIDUSBF_AS.INF / Setup.exe [Install Service] once first."
                ),
            };
        }

        let enum_subkey = format!(r"SYSTEM\CurrentControlSet\Enum\{instance_id}");
        let Some(inst_key) = open_hklm(&enum_subkey, KEY_READ | KEY_WRITE) else {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: format!(
                    "Cannot open {enum_subkey} for writing (run as Administrator or accept UAC prompt)."
                ),
            };
        };

        let driver_rel = reg_read_sz(inst_key.0, "Driver");
        let port_hint = reg_read_sz(inst_key.0, "LocationInformation")
            .as_deref()
            .and_then(parse_usb_port)
            .or_else(|| reg_read_dword(inst_key.0, "Address").filter(|&a| a > 0));
        let usb_speed = probe_live_usb_endpoint(instance_id, port_hint)
            .map(|p| p.usb_speed)
            .unwrap_or(2);

        let binterval_opt = match hz_to_binterval(usb_speed, target_hz) {
            Ok(v) => v,
            Err(e) => {
                return ElevatedCliReport {
                    ok: false,
                    restarted: false,
                    replug_recommended: false,
                    message: e,
                };
            }
        };

        let existing_filters = reg_read_multi_sz(inst_key.0, "LowerFilters");
        let new_filters = update_filter_list(&existing_filters, filter_on);
        if let Err(e) = reg_write_multi_sz(inst_key.0, "LowerFilters", &new_filters) {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: e,
            };
        }

        let Some(driver_rel) = driver_rel else {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: "USB device registry entry has no Driver class key assigned.".to_string(),
            };
        };
        let class_subkey = format!(r"SYSTEM\CurrentControlSet\Control\Class\{driver_rel}");
        let Some(class_key) = open_hklm(&class_subkey, KEY_READ | KEY_WRITE) else {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: format!("Cannot open {class_subkey} for writing."),
            };
        };

        let reg_res = match binterval_opt {
            Some(val) => reg_write_dword(class_key.0, "bInterval", val),
            None => reg_delete_value(class_key.0, "bInterval"),
        };
        if let Err(e) = reg_res {
            return ElevatedCliReport {
                ok: false,
                restarted: false,
                replug_recommended: false,
                message: e,
            };
        }

        drop(class_key);
        drop(inst_key);

        if !restart_device {
            return ElevatedCliReport {
                ok: true,
                restarted: false,
                replug_recommended: true,
                message: "Saved USB polling registry settings. Unplug and replug DualSense USB to apply."
                    .to_string(),
            };
        }

        if !is_attached(instance_id) {
            return ElevatedCliReport {
                ok: true,
                restarted: false,
                replug_recommended: true,
                message: "Saved registry settings for this USB port. Plug DualSense USB in to activate."
                    .to_string(),
            };
        }

        let pnputil_exe = system32_dir().join("pnputil.exe");
        let out = Command::new(&pnputil_exe)
            .args(["/restart-device", instance_id])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        match out {
            Ok(o) if o.status.success() => {
                std::thread::sleep(std::time::Duration::from_millis(450));
                let live_after = probe_live_usb_endpoint(instance_id, port_hint);
                let live_hz = live_after.as_ref().and_then(|p| p.live_hz);
                let live_bi = live_after.as_ref().and_then(|p| p.ep_in_binterval);
                let matched = match (filter_on, binterval_opt, live_bi) {
                    (true, Some(want), Some(got)) => want as u8 == got,
                    (false, _, _) | (true, None, _) => true,
                    _ => false,
                };
                if matched {
                    let rate_desc = match (filter_on, live_hz, target_hz) {
                        (false, Some(h), _) => format!("HIDUSBF filter OFF — native {h} Hz active"),
                        (true, Some(h), _) => format!(
                            "Applied & restarted USB device cleanly — live endpoint polling at {h} Hz (bInterval={}).",
                            live_bi.unwrap_or(0)
                        ),
                        _ => "Applied & restarted DualSense USB device.".to_string(),
                    };
                    ElevatedCliReport {
                        ok: true,
                        restarted: true,
                        replug_recommended: false,
                        message: rate_desc,
                    }
                } else {
                    ElevatedCliReport {
                        ok: true,
                        restarted: true,
                        replug_recommended: true,
                        message: format!(
                            "Registry updated, but live USB descriptor still reports {:?} Hz. Unplug and replug DualSense USB cable once (2s) so Windows USB audio/HID re-enumerates cleanly.",
                            live_hz
                        ),
                    }
                }
            }
            Ok(o) => {
                let code = o.status.code().unwrap_or(-1);
                let stdout = String::from_utf8_lossy(&o.stdout).trim().to_string();
                ElevatedCliReport {
                    ok: true,
                    restarted: false,
                    replug_recommended: true,
                    message: format!(
                        "Registry saved, but Windows PnP restart returned code {code} (often USB audio/Mic or a game holding a handle: {stdout}). Unplug & replug the USB cable once to activate."
                    ),
                }
            }
            Err(e) => ElevatedCliReport {
                ok: true,
                restarted: false,
                replug_recommended: true,
                message: format!(
                    "Registry saved, but failed to run pnputil ({e}). Unplug & replug the DualSense USB cable once to activate."
                ),
            },
        }
    }

    pub fn run_elevated_worker(
        instance_id: &str,
        target_hz: u32,
        filter_on: bool,
        restart_device: bool,
    ) -> Result<ElevatedCliReport, String> {
        if !is_valid_dualsense_usb_instance(instance_id) {
            return Err(format!("Invalid DualSense USB instance ID: {instance_id}"));
        }
        let exe = std::env::current_exe().map_err(|e| format!("current_exe failed: {e}"))?;
        let nonce = generate_report_nonce_hex();
        let result_path = std::env::temp_dir().join(format!("ds5_usb_apply_{nonce}.json"));
        // Atomically pre-create the report file before UAC launch so elevated helper uses OPEN_EXISTING.
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&result_path)
            .map_err(|e| format!("Failed to prepare UAC report file: {e}"))?;

        let args = format!(
            "--apply-usb-polling \"{}\" {} {} {} \"{}\"",
            instance_id.replace('"', ""),
            target_hz,
            if filter_on { 1 } else { 0 },
            if restart_device { 1 } else { 0 },
            result_path.to_string_lossy().replace('"', "")
        );

        let w_verb = to_wide("runas");
        let w_exe = to_wide(&exe.to_string_lossy());
        let w_args = to_wide(&args);

        let mut sei: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        sei.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as DWORD;
        sei.fMask = SEE_MASK_NOCLOSEPROCESS;
        sei.lpVerb = w_verb.as_ptr();
        sei.lpFile = w_exe.as_ptr();
        sei.lpParameters = w_args.as_ptr();
        sei.nShow = SW_HIDE;

        let started: BOOL = unsafe { ShellExecuteExW(&mut sei) };
        if started == FALSE {
            let err = unsafe { GetLastError() };
            let _ = std::fs::remove_file(&result_path);
            if err == ERROR_CANCELLED {
                return Err("Administrator UAC permission was cancelled by user.".to_string());
            }
            return Err(format!("UAC elevation launch failed (Win32 error {err})."));
        }

        if !sei.hProcess.is_null() {
            unsafe {
                WaitForSingleObject(sei.hProcess, INFINITE);
                let mut exit_code: DWORD = 0;
                GetExitCodeProcess(sei.hProcess, &mut exit_code);
                CloseHandle(sei.hProcess);
                let _ = exit_code;
            }
        }

        let report = std::fs::read_to_string(&result_path)
            .ok()
            .and_then(|s| serde_json::from_str::<ElevatedCliReport>(&s).ok());
        let _ = std::fs::remove_file(&result_path);

        report.ok_or_else(|| {
            "Elevated helper exited without returning a status report.".to_string()
        })
    }
}

#[cfg(target_os = "windows")]
pub fn get_usb_polling_status() -> UsbPollingStatus {
    win_impl::read_status()
}

#[cfg(not(target_os = "windows"))]
pub fn get_usb_polling_status() -> UsbPollingStatus {
    UsbPollingStatus {
        driver_file_exists: false,
        service_installed: false,
        service_start_type: None,
        service_running: false,
        process_elevated: false,
        patch_usb_port: None,
        patch_usb_xhci: None,
        supported_rates_hz: vec![0, 250, 500, 1000, 2000, 4000, 8000],
        devices: Vec::new(),
        active_instance_id: None,
    }
}

#[cfg(target_os = "windows")]
pub fn apply_usb_polling_with_elevation(
    instance_id: &str,
    target_hz: u32,
    filter_on: bool,
    restart_device: bool,
) -> UsbPollingApplyResult {
    let elevated_now = win_impl::is_process_elevated();
    let (report, used_elevation) = if elevated_now {
        (
            win_impl::apply_direct(instance_id, target_hz, filter_on, restart_device),
            false,
        )
    } else {
        match win_impl::run_elevated_worker(instance_id, target_hz, filter_on, restart_device) {
            Ok(r) => (r, true),
            Err(err_msg) => {
                return UsbPollingApplyResult {
                    ok: false,
                    restarted: false,
                    replug_recommended: false,
                    used_elevation: true,
                    message: err_msg,
                    status: win_impl::read_status(),
                };
            }
        }
    };

    UsbPollingApplyResult {
        ok: report.ok,
        restarted: report.restarted,
        replug_recommended: report.replug_recommended,
        used_elevation,
        message: report.message,
        status: win_impl::read_status(),
    }
}

/// Checks if launched as `--apply-usb-polling <instance> <hz> <filter 0|1> <restart 0|1> <result_json>`
/// under UAC elevation and performs the hardware registry/PnP update cleanly without starting Tauri GUI.
#[cfg(target_os = "windows")]
pub fn maybe_run_elevated_cli() -> Option<i32> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) != Some("--apply-usb-polling") {
        return None;
    }
    let report = if args.len() < 7 {
        ElevatedCliReport {
            ok: false,
            restarted: false,
            replug_recommended: false,
            message: "Malformed --apply-usb-polling arguments.".to_string(),
        }
    } else {
        let instance_id = &args[2];
        let target_hz = args[3].parse::<u32>().unwrap_or(1000);
        let filter_on = args[4] != "0";
        let restart_device = args[5] != "0";
        win_impl::apply_direct(instance_id, target_hz, filter_on, restart_device)
    };
    if let Some(result_path) = args.get(6) {
        if let Ok(json) = serde_json::to_string(&report) {
            let _ = win_impl::write_elevated_report_safely(Path::new(result_path), &json);
        }
    }
    Some(if report.ok { 0 } else { 1 })
}

/// Validates elevated UAC report file paths to block arbitrary overwrite, traversal, and ADS tricks.
pub fn is_valid_elevated_report_path(path: &Path) -> bool {
    if !path.is_absolute() {
        return false;
    }
    let raw = path.to_string_lossy();
    if raw.starts_with(r"\\") || raw.contains("..") || raw.contains('/') {
        return false;
    }
    // Disallow alternate data streams (any colon outside drive prefix "C:")
    if raw.get(2..).is_some_and(|rest| rest.contains(':')) {
        return false;
    }
    let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    let Some(hex_part) = fname
        .strip_prefix("ds5_usb_apply_")
        .and_then(|s| s.strip_suffix(".json"))
    else {
        return false;
    };
    if hex_part.len() != 32 || !hex_part.bytes().all(|b| b.is_ascii_hexdigit()) {
        return false;
    }
    let lower_dir = path
        .parent()
        .map(|p| p.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if lower_dir.is_empty()
        || lower_dir.contains(r"\windows")
        || lower_dir.contains(r"\system32")
        || lower_dir.contains(r"\syswow64")
        || lower_dir.contains(r"\program files")
        || lower_dir.contains(r"\programdata")
    {
        return false;
    }
    path.parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case("Temp"))
}

#[cfg(not(target_os = "windows"))]
pub fn maybe_run_elevated_cli() -> Option<i32> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_high_speed_dualsense_rates_accurately() {
        assert_eq!(hz_to_binterval(2, 0).unwrap(), None);
        assert_eq!(hz_to_binterval(2, 8000).unwrap(), Some(1));
        assert_eq!(hz_to_binterval(2, 4000).unwrap(), Some(2));
        assert_eq!(hz_to_binterval(2, 2000).unwrap(), Some(3));
        assert_eq!(hz_to_binterval(2, 1000).unwrap(), Some(4));
        assert_eq!(hz_to_binterval(2, 500).unwrap(), Some(5));
        assert_eq!(hz_to_binterval(2, 250).unwrap(), Some(6));
        assert_eq!(hz_to_binterval(2, 125).unwrap(), Some(7));

        for (bi, hz) in [(1, 8000), (2, 4000), (3, 2000), (4, 1000), (5, 500), (6, 250)] {
            assert_eq!(binterval_to_hz(2, bi), Some(hz));
        }
    }

    #[test]
    fn maps_full_speed_and_rejects_invalid_rates() {
        assert_eq!(hz_to_binterval(1, 1000).unwrap(), Some(1));
        assert_eq!(hz_to_binterval(1, 250).unwrap(), Some(4));
        assert_eq!(binterval_to_hz(1, 4), Some(250));
        assert!(hz_to_binterval(1, 4000).is_err());
        assert!(hz_to_binterval(2, 777).is_err());
    }

    #[test]
    fn preserves_other_lower_filters_when_toggling_hidusbf() {
        let initial = vec!["SomeOtherFilter".to_string(), "HIDUSBF".to_string()];
        let enabled = update_filter_list(&initial, true);
        assert_eq!(enabled, vec!["SomeOtherFilter", "hidusbf"]);

        let disabled = update_filter_list(&enabled, false);
        assert_eq!(disabled, vec!["SomeOtherFilter"]);

        let empty_off = update_filter_list(&["hidusbf".to_string()], false);
        assert!(empty_off.is_empty());
    }

    #[test]
    fn validates_dualsense_usb_instance_and_port_parser() {
        assert!(is_valid_dualsense_usb_instance(
            r"USB\VID_054C&PID_0CE6\5&30741cdd&0&10"
        ));
        assert!(is_valid_dualsense_usb_instance(
            r"USB\VID_054C&PID_0DF2\5&1234abcd&0&2"
        ));
        assert!(!is_valid_dualsense_usb_instance(
            r"USB\VID_054C&PID_0CE6&MI_03\6&dcb9a4&0&0003"
        ));
        assert!(!is_valid_dualsense_usb_instance(
            r"USB\VID_046D&PID_C539\1234"
        ));
        assert_eq!(parse_usb_port("Port_#0010.Hub_#0001"), Some(10));
        assert_eq!(parse_usb_port("NoPortHere"), None);
    }

    #[test]
    fn parses_real_dualsense_usb_connection_descriptor_payload() {
        // Exact 57-byte payload captured from USB\ROOT_HUB30 port 10 DualSense High-Speed (bInterval=4)
        let payload: [u8; 57] = [
            0x0A, 0x00, 0x00, 0x00, // port 10
            0x12, 0x01, 0x00, 0x02, 0x00, 0x00, 0x00, 0x40, 0x4C, 0x05, 0xE6, 0x0C, 0x00, 0x01,
            0x01, 0x02, 0x00, 0x01, // dev descriptor (VID 054C, PID 0CE6)
            0x01, // CurrentConfigurationValue
            0x02, // Speed = UsbHighSpeed (2)
            0x00, // DeviceIsHub
            0x03, 0x00, // DeviceAddress
            0x02, 0x00, 0x00, 0x00, // NumberOfOpenPipes = 2
            0x01, 0x00, 0x00, 0x00, // ConnectionStatus = Connected
            0x07, 0x05, 0x84, 0x03, 0x40, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, // EP 0x84 IN, bInterval=4
            0x07, 0x05, 0x03, 0x03, 0x40, 0x00, 0x04, 0x00, 0x00, 0x00, 0x00, // EP 0x03 OUT, bInterval=4
        ];
        let parsed = parse_usb_connection_info(&payload).expect("valid payload");
        assert_eq!(parsed.usb_speed, 2);
        assert_eq!(parsed.ep_in_binterval, Some(4));
        assert_eq!(parsed.ep_out_binterval, Some(4));
        assert_eq!(parsed.live_hz, Some(1000));
    }

    #[test]
    fn validates_elevated_report_paths_and_usb_instances_strictly() {
        assert!(is_valid_elevated_report_path(Path::new(
            r"C:\Users\runner\AppData\Local\Temp\ds5_usb_apply_0123456789abcdef0123456789abcdef.json"
        )));
        assert!(!is_valid_elevated_report_path(Path::new(
            r"C:\Windows\Temp\ds5_usb_apply_0123456789abcdef0123456789abcdef.json"
        )));
        assert!(!is_valid_elevated_report_path(Path::new(
            r"C:\Windows\System32\Temp\ds5_usb_apply_0123456789abcdef0123456789abcdef.json"
        )));
        assert!(!is_valid_elevated_report_path(Path::new(
            r"C:\Users\runner\AppData\Local\Temp\..\evil.json"
        )));
        assert!(!is_valid_elevated_report_path(Path::new(
            r"C:\Users\runner\AppData\Local\Temp\ds5_usb_apply_0123456789abcdef0123456789abcdef.json:ads"
        )));
        assert!(!is_valid_elevated_report_path(Path::new(
            r"\\attacker\Temp\ds5_usb_apply_0123456789abcdef0123456789abcdef.json"
        )));
        assert!(!is_valid_elevated_report_path(Path::new(
            r"C:\Users\runner\AppData\Local\Temp\short.json"
        )));

        assert!(is_valid_dualsense_usb_instance(r"USB\VID_054C&PID_0CE6\6&1A2B3C4D&0&0002"));
        assert!(is_valid_dualsense_usb_instance(r"USB\VID_054C&PID_0DF2\SN-1234_5"));
        assert!(!is_valid_dualsense_usb_instance(r"USB\VID_054C&PID_0CE6\bad space"));
        assert!(!is_valid_dualsense_usb_instance(r"USB\VID_054C&PID_0CE6\bad;cmd"));
        assert!(!is_valid_dualsense_usb_instance(&format!(
            r"USB\VID_054C&PID_0CE6\{}",
            "A".repeat(120)
        )));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn safe_report_writer_requires_precreated_regular_file() {
        let nonce = win_impl::generate_report_nonce_hex();
        let path = std::env::temp_dir().join(format!("ds5_usb_apply_{nonce}.json"));
        let _ = std::fs::remove_file(&path);
        assert!(win_impl::write_elevated_report_safely(&path, "{}").is_err());

        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        win_impl::write_elevated_report_safely(&path, r#"{"ok":true}"#).expect("safe write");
        let saved = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(saved, r#"{"ok":true}"#);
    }

    #[test]
    #[ignore = "Requires Windows host with attached DualSense controller"]
    fn live_probe_usb_polling_status() {
        let st = get_usb_polling_status();
        println!("{}", serde_json::to_string_pretty(&st).unwrap());
        assert!(st.driver_file_exists);
        assert!(st.service_installed);
    }
}
