//! Windows-only native platform services using Win32 APIs.
//!
//! Provides:
//! - Desktop wallpaper switching via `SystemParametersInfoW` (`SPI_SETDESKWALLPAPER`)
//! - Current-user startup registration via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! - Desktop widget window layering (`WS_EX_TOOLWINDOW`, `WS_EX_NOACTIVATE`, `HWND_BOTTOM`)

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HWND};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, SystemParametersInfoW, GWL_EXSTYLE,
    HWND_BOTTOM, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SPI_SETDESKWALLPAPER, SWP_FRAMECHANGED,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::models::Workspace;

const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const AUTOSTART_VALUE_NAME: &str = "Adaptive";

fn to_wide_null(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
}

/// Applies the workspace's configured Windows desktop wallpaper.
///
/// If no wallpaper is configured or the file does not exist on disk, leaves
/// the current Windows wallpaper untouched without returning an error.
pub fn apply_workspace_wallpaper(workspace: &Workspace) -> Result<(), String> {
    let Some(ref raw_path) = workspace.wallpaper_path else {
        return Ok(());
    };

    let trimmed = raw_path.trim();
    if trimmed.is_empty() || !Path::new(trimmed).is_file() {
        return Ok(());
    }

    let wide_path = to_wide_null(trimmed);
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_SETDESKWALLPAPER,
            0,
            wide_path.as_ptr() as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        )
    };

    if ok == 0 {
        return Err(format!(
            "SystemParametersInfoW failed to set wallpaper: {trimmed}"
        ));
    }

    Ok(())
}

/// Reads whether `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Adaptive` is set.
pub fn get_windows_autostart_enabled() -> Result<bool, String> {
    let subkey = to_wide_null(RUN_SUBKEY);
    let value_name = to_wide_null(AUTOSTART_VALUE_NAME);
    let mut hkey: HKEY = std::ptr::null_mut();

    let open_status = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if open_status == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if open_status != ERROR_SUCCESS {
        return Err(format!("RegOpenKeyExW failed with code {open_status}"));
    }

    let mut data_type: u32 = 0;
    let mut data_len: u32 = 0;
    let query_status = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut data_type,
            std::ptr::null_mut(),
            &mut data_len,
        )
    };
    unsafe { RegCloseKey(hkey) };

    if query_status == ERROR_FILE_NOT_FOUND {
        return Ok(false);
    }
    if query_status != ERROR_SUCCESS {
        return Err(format!("RegQueryValueExW failed with code {query_status}"));
    }

    Ok(data_len > 2)
}

/// Enables or disables launching Adaptive on Windows user login via HKCU Run key.
pub fn set_windows_autostart(enabled: bool) -> Result<(), String> {
    let subkey = to_wide_null(RUN_SUBKEY);
    let value_name = to_wide_null(AUTOSTART_VALUE_NAME);
    let mut hkey: HKEY = std::ptr::null_mut();

    let create_status = unsafe { RegCreateKeyW(HKEY_CURRENT_USER, subkey.as_ptr(), &mut hkey) };

    if create_status != ERROR_SUCCESS {
        return Err(format!("RegCreateKeyW failed with code {create_status}"));
    }

    let result = if enabled {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("Failed to resolve current executable path: {e}"))?;
        let quoted = format!("\"{}\"", exe_path.to_string_lossy());
        let wide_val = to_wide_null(&quoted);
        let byte_len = (wide_val.len() * std::mem::size_of::<u16>()) as u32;

        let set_status = unsafe {
            RegSetValueExW(
                hkey,
                value_name.as_ptr(),
                0,
                REG_SZ,
                wide_val.as_ptr() as *const u8,
                byte_len,
            )
        };
        if set_status != ERROR_SUCCESS {
            Err(format!("RegSetValueExW failed with code {set_status}"))
        } else {
            Ok(())
        }
    } else {
        let del_status = unsafe { RegDeleteValueW(hkey, value_name.as_ptr()) };
        if del_status != ERROR_SUCCESS && del_status != ERROR_FILE_NOT_FOUND {
            Err(format!("RegDeleteValueW failed with code {del_status}"))
        } else {
            Ok(())
        }
    };

    unsafe { RegCloseKey(hkey) };
    result
}

/// Configures a desktop widget HWND to stay off Alt+Tab/taskbar and sit at the bottom Z-order.
pub fn configure_desktop_widget_hwnd(hwnd_raw: isize) -> Result<(), String> {
    let hwnd = hwnd_raw as HWND;
    if hwnd.is_null() {
        return Err("Invalid null HWND for desktop widget".to_string());
    }

    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next_style = (ex_style | (WS_EX_TOOLWINDOW as isize) | (WS_EX_NOACTIVATE as isize))
            & !(WS_EX_APPWINDOW as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_style);

        SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }

    Ok(())
}

/// Configures the persistent Adaptive launcher icon HWND to stay off Alt+Tab/taskbar.
pub fn configure_launcher_hwnd(hwnd_raw: isize) -> Result<(), String> {
    let hwnd = hwnd_raw as HWND;
    if hwnd.is_null() {
        return Err("Invalid null HWND for launcher".to_string());
    }

    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let next_style = (ex_style | (WS_EX_TOOLWINDOW as isize)) & !(WS_EX_APPWINDOW as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next_style);

        SetWindowPos(
            hwnd,
            HWND_BOTTOM,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }

    Ok(())
}
