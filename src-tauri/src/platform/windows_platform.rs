//! Windows-only platform service stubs for Phase 1.
//!
//! Phase 2+ will implement Win32 wallpaper switching (`IDesktopWallpaper` /
//! `SystemParametersInfoW`), Windows autostart registry/task integration, and
//! desktop widget window management.

use crate::models::Workspace;

/// Applies the workspace's configured Windows desktop wallpaper (Phase 2 stub).
pub fn apply_workspace_wallpaper(workspace: &Workspace) -> Result<(), String> {
    let _ = workspace;
    // TODO(Phase 2): Call IDesktopWallpaper::SetWallpaper or SystemParametersInfoW.
    Ok(())
}

/// Enables or disables launching Adaptive on Windows user login (Phase 2 stub).
pub fn set_windows_autostart(enabled: bool) -> Result<(), String> {
    let _ = enabled;
    // TODO(Phase 2): Configure HKCU\Software\Microsoft\Windows\CurrentVersion\Run.
    Ok(())
}

/// Synchronizes desktop widget windows for the active workspace (Phase 2 stub).
pub fn sync_desktop_widgets(workspace_slug: &str) -> Result<(), String> {
    let _ = workspace_slug;
    // TODO(Phase 2): Create/show/hide per-widget desktop overlay windows.
    Ok(())
}
