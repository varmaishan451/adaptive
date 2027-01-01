//! Windows-only native platform services using Win32 APIs.
//!
//! Provides:
//! - Desktop wallpaper switching via `SystemParametersInfoW` (`SPI_SETDESKWALLPAPER`)
//! - Current-user startup registration via `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! - Desktop widget window layering (`WS_EX_TOOLWINDOW`, `WS_EX_NOACTIVATE`, `HWND_BOTTOM`)

use std::collections::{BTreeSet, HashMap};
use std::ffi::OsStr;
use std::fs;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, HWND};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY, HKEY_CURRENT_USER, KEY_READ, REG_SZ,
};
use windows_sys::Win32::UI::Input::XboxController::{XInputGetState, XINPUT_STATE};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    SystemParametersInfoW, GWL_EXSTYLE, HWND_BOTTOM, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
    SPI_SETDESKWALLPAPER, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SW_RESTORE,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

use crate::models::{
    ControllerStatus, SteamAchievementGame, SteamAchievementSummary, SteamGame, Workspace,
};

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

/// Applies the workspace wallpaper on a background OS thread so synchronous
/// `WM_SETTINGCHANGE` broadcasts never stall the UI or WebView2 event loop.
pub fn apply_workspace_wallpaper_async(workspace: &Workspace) {
    let Some(ref raw_path) = workspace.wallpaper_path else {
        return;
    };
    let trimmed = raw_path.trim().to_string();
    if trimmed.is_empty() || !Path::new(&trimmed).is_file() {
        return;
    }

    let ws_clone = workspace.clone();
    std::thread::spawn(move || {
        let _ = apply_workspace_wallpaper(&ws_clone);
    });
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

/// Restores and brings the main Adaptive window to the foreground cleanly.
pub fn bring_window_to_front(hwnd_raw: isize) {
    let hwnd = hwnd_raw as HWND;
    if hwnd.is_null() {
        return;
    }

    unsafe {
        ShowWindow(hwnd, SW_RESTORE);
        SetForegroundWindow(hwnd);
    }
}

/// Polls XInput slots 0..4 for connected Xbox/XInput-compatible controllers.
pub fn get_connected_controllers() -> Vec<ControllerStatus> {
    (0..4u32)
        .map(|index| {
            let mut state = unsafe { std::mem::zeroed::<XINPUT_STATE>() };
            let status = unsafe { XInputGetState(index, &mut state) };
            ControllerStatus {
                index,
                connected: status == ERROR_SUCCESS,
                packet_number: if status == ERROR_SUCCESS {
                    state.dwPacketNumber
                } else {
                    0
                },
            }
        })
        .collect()
}

fn extract_vdf_quoted_value(line: &str, key: &str) -> Option<String> {
    let trimmed = line.trim();
    let needle = format!("\"{key}\"");
    let rest = trimmed.strip_prefix(&needle)?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn read_steam_registry_path() -> Option<PathBuf> {
    let subkey = to_wide_null("Software\\Valve\\Steam");
    let value_name = to_wide_null("SteamPath");
    let mut hkey: HKEY = std::ptr::null_mut();

    let open_status =
        unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) };
    if open_status != ERROR_SUCCESS {
        return None;
    }

    let mut buf = vec![0u16; 512];
    let mut data_len = (buf.len() * std::mem::size_of::<u16>()) as u32;
    let mut data_type = 0u32;
    let query_status = unsafe {
        RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            std::ptr::null_mut(),
            &mut data_type,
            buf.as_mut_ptr() as *mut u8,
            &mut data_len,
        )
    };
    unsafe { RegCloseKey(hkey) };

    if query_status != ERROR_SUCCESS || data_len < 2 {
        return None;
    }

    let u16_len = (data_len as usize / 2).saturating_sub(1);
    let path_str = String::from_utf16_lossy(&buf[..u16_len]).replace('/', "\\");
    if path_str.is_empty() {
        None
    } else {
        Some(PathBuf::from(path_str))
    }
}

/// Scans local Windows Steam library folders (read-only) for installed games.
pub fn scan_steam_games() -> Result<Vec<SteamGame>, String> {
    let mut steam_roots = BTreeSet::new();
    if let Some(reg_path) = read_steam_registry_path() {
        steam_roots.insert(reg_path);
    }
    steam_roots.insert(PathBuf::from(r"C:\Program Files (x86)\Steam"));
    steam_roots.insert(PathBuf::from(r"C:\Program Files\Steam"));

    let mut library_dirs = BTreeSet::new();
    for root in steam_roots {
        if !root.is_dir() {
            continue;
        }
        library_dirs.insert(root.clone());

        let vdf_path = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(content) = fs::read_to_string(&vdf_path) {
            for line in content.lines() {
                if let Some(path_val) = extract_vdf_quoted_value(line, "path") {
                    let normalized = path_val.replace("\\\\", "\\");
                    let pb = PathBuf::from(normalized);
                    if pb.is_dir() {
                        library_dirs.insert(pb);
                    }
                }
            }
        }
    }

    let mut games_by_id: HashMap<String, SteamGame> = HashMap::new();
    for lib in library_dirs {
        let steamapps = lib.join("steamapps");
        let Ok(entries) = fs::read_dir(&steamapps) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let Some(file_name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !file_name.starts_with("appmanifest_") || !file_name.ends_with(".acf") {
                continue;
            }
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };

            let mut app_id: Option<String> = None;
            let mut name: Option<String> = None;
            for line in content.lines() {
                if app_id.is_none() {
                    app_id = extract_vdf_quoted_value(line, "appid");
                }
                if name.is_none() {
                    name = extract_vdf_quoted_value(line, "name");
                }
            }

            if let (Some(id), Some(game_name)) = (app_id, name) {
                if game_name == "Steamworks Common Redistributables" {
                    continue;
                }
                games_by_id.entry(id.clone()).or_insert_with(|| SteamGame {
                    launch_uri: format!("steam://rungameid/{id}"),
                    app_id: id,
                    name: game_name,
                });
            }
        }
    }

    let mut games: Vec<SteamGame> = games_by_id.into_values().collect();
    games.sort_by_key(|a| a.name.to_lowercase());
    Ok(games)
}

#[derive(Deserialize)]
struct SteamSummaryResponse {
    response: SteamPlayersWrapper,
}
#[derive(Deserialize)]
struct SteamPlayersWrapper {
    players: Vec<SteamPlayer>,
}
#[derive(Deserialize)]
struct SteamPlayer {
    personaname: String,
}
#[derive(Deserialize)]
struct SteamRecentResponse {
    response: SteamRecentWrapper,
}
#[derive(Deserialize)]
struct SteamRecentWrapper {
    games: Option<Vec<SteamRecentGame>>,
}
#[derive(Deserialize)]
struct SteamRecentGame {
    appid: u64,
    name: String,
}
#[derive(Deserialize)]
struct SteamAchievementsResponse {
    playerstats: Option<SteamPlayerStats>,
}
#[derive(Deserialize)]
struct SteamPlayerStats {
    success: bool,
    achievements: Option<Vec<SteamAchievementEntry>>,
}
#[derive(Deserialize)]
struct SteamAchievementEntry {
    achieved: u8,
}

/// Fetches Steam achievement summary for recently played games using Steam Web API.
pub async fn fetch_steam_achievements(
    api_key: &str,
    steam_id: &str,
) -> Result<SteamAchievementSummary, String> {
    let key = api_key.trim();
    let id = steam_id.trim();
    if key.is_empty() || id.is_empty() {
        return Err("Steam API key and SteamID64 are required.".to_string());
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let summary_url = format!(
        "https://api.steampowered.com/ISteamUser/GetPlayerSummaries/v2/?key={key}&steamids={id}"
    );
    let summary_res: SteamSummaryResponse = client
        .get(&summary_url)
        .send()
        .await
        .map_err(|e| format!("Failed to reach Steam Web API: {e}"))?
        .json()
        .await
        .map_err(|e| format!("Invalid Steam profile response: {e}"))?;

    let player_name = summary_res
        .response
        .players
        .first()
        .map(|p| p.personaname.clone())
        .ok_or_else(|| "Steam profile not found for the provided SteamID64.".to_string())?;

    let recent_url = format!(
        "https://api.steampowered.com/IPlayerService/GetRecentlyPlayedGames/v1/?key={key}&steamid={id}&count=4"
    );
    let recent_res: SteamRecentResponse = client
        .get(&recent_url)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch recent games: {e}"))?
        .json()
        .await
        .map_err(|e| format!("Invalid recent games response: {e}"))?;

    let games = recent_res.response.games.unwrap_or_default();
    let mut recent_games = Vec::new();
    let mut total_unlocked = 0usize;
    let mut total_achievements = 0usize;

    for g in games {
        let ach_url = format!(
            "https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v1/?appid={}&key={key}&steamid={id}",
            g.appid
        );
        if let Ok(resp) = client.get(&ach_url).send().await
            && let Ok(parsed) = resp.json::<SteamAchievementsResponse>().await
            && let Some(stats) = parsed.playerstats
            && stats.success
        {
            let list = stats.achievements.unwrap_or_default();
            let total = list.len();
            let unlocked = list.iter().filter(|a| a.achieved == 1).count();
            if total > 0 {
                total_unlocked += unlocked;
                total_achievements += total;
                recent_games.push(SteamAchievementGame {
                    app_id: g.appid,
                    name: g.name,
                    unlocked,
                    total,
                });
            }
        }
    }

    Ok(SteamAchievementSummary {
        player_name,
        total_unlocked,
        total_achievements,
        recent_games,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_wallpaper_handles_missing_and_empty_gracefully() {
        let mut ws = Workspace {
            id: 1,
            name: "Test".into(),
            slug: "test".into(),
            icon: "briefcase".into(),
            wallpaper_path: None,
            accent_color: "#3b82f6".into(),
            is_default: false,
            sort_order: 1,
            created_at: "".into(),
            updated_at: "".into(),
        };
        assert!(apply_workspace_wallpaper(&ws).is_ok());
        ws.wallpaper_path = Some("   ".into());
        assert!(apply_workspace_wallpaper(&ws).is_ok());
        ws.wallpaper_path = Some("C:\\nonexistent\\adaptive_qa_missing_wallpaper.jpg".into());
        assert!(apply_workspace_wallpaper(&ws).is_ok());
    }

    #[test]
    fn test_steam_scan_and_xinput_controllers_do_not_panic() {
        let steam = scan_steam_games();
        assert!(steam.is_ok());
        let controllers = get_connected_controllers();
        assert_eq!(controllers.len(), 4);
    }
}
