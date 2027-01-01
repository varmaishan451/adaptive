use std::path::Path;
use std::process::Command;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::db;
use crate::models::{
    AppStatus, ControllerStatus, Setting, SteamAchievementSummary, SteamGame, Workspace,
};
use crate::platform::{window_host, windows_platform};
use crate::AppState;

#[tauri::command]
pub fn get_workspaces(state: State<'_, AppState>) -> Result<Vec<crate::models::WorkspaceView>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_workspaces(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_active_workspace(state: State<'_, AppState>) -> Result<Workspace, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let slug = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
    db::get_workspace_by_slug(&conn, &slug).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_active_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    slug: String,
) -> Result<Workspace, String> {
    let (workspace, widgets, show_widgets) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let workspace = db::set_active_workspace_slug(&conn, &slug).map_err(|e| e.to_string())?;
        let widgets =
            db::get_enabled_workspace_widgets(&conn, &workspace.slug).map_err(|e| e.to_string())?;
        let show_widgets =
            db::get_setting_value(&conn, "show_desktop_widgets", "true").map_err(|e| e.to_string())?
                == "true";
        (workspace, widgets, show_widgets)
    };

    windows_platform::apply_workspace_wallpaper(&workspace)?;
    window_host::sync_workspace_widgets(&app, &workspace.slug, &widgets, show_widgets)?;

    Ok(workspace)
}

#[tauri::command]
pub fn set_workspace_wallpaper(
    state: State<'_, AppState>,
    workspace_id: i64,
    wallpaper_path: Option<String>,
) -> Result<Workspace, String> {
    let (workspace, active_slug) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let workspace = db::set_workspace_wallpaper(&conn, workspace_id, wallpaper_path)
            .map_err(|e| e.to_string())?;
        let active_slug = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
        (workspace, active_slug)
    };

    if workspace.slug == active_slug {
        windows_platform::apply_workspace_wallpaper(&workspace)?;
    }

    Ok(workspace)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Vec<Setting>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_settings(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_autostart_enabled(state: State<'_, AppState>) -> Result<bool, String> {
    let enabled = windows_platform::get_windows_autostart_enabled()?;
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let _ = db::upsert_setting(
        &conn,
        "autostart_on_login",
        if enabled { "true" } else { "false" },
    );
    Ok(enabled)
}

#[tauri::command]
pub fn update_setting(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<Setting, String> {
    let setting = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::upsert_setting(&conn, &key, &value).map_err(|e| e.to_string())?
    };

    match key.as_str() {
        "autostart_on_login" => {
            windows_platform::set_windows_autostart(value == "true")?;
        }
        "show_desktop_widgets" => {
            let (slug, widgets) = {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let slug = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
                let widgets =
                    db::get_enabled_workspace_widgets(&conn, &slug).map_err(|e| e.to_string())?;
                (slug, widgets)
            };
            window_host::sync_workspace_widgets(&app, &slug, &widgets, value == "true")?;
        }
        "show_desktop_switcher" => {
            let (lx, ly) = {
                let conn = state.db.lock().map_err(|e| e.to_string())?;
                let x = db::get_setting_value(&conn, "launcher_x", "28")
                    .map_err(|e| e.to_string())?
                    .parse::<i32>()
                    .unwrap_or(28);
                let y = db::get_setting_value(&conn, "launcher_y", "28")
                    .map_err(|e| e.to_string())?
                    .parse::<i32>()
                    .unwrap_or(28);
                (x, y)
            };
            window_host::ensure_launcher_window(&app, value == "true", lx, ly)?;
        }
        _ => {}
    }

    Ok(setting)
}

#[tauri::command]
pub fn update_widget_position(
    state: State<'_, AppState>,
    workspace_widget_id: i64,
    pos_x: i64,
    pos_y: i64,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_widget_position(&conn, workspace_widget_id, pos_x, pos_y).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_launcher_position(
    state: State<'_, AppState>,
    pos_x: i64,
    pos_y: i64,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::upsert_setting(&conn, "launcher_x", &pos_x.to_string()).map_err(|e| e.to_string())?;
    db::upsert_setting(&conn, "launcher_y", &pos_y.to_string()).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
    Ok(())
}

#[tauri::command]
pub fn get_app_status(app: AppHandle, state: State<'_, AppState>) -> Result<AppStatus, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let active_workspace_slug =
        db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;

    Ok(AppStatus {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        active_workspace_slug,
        active_widget_count: window_host::count_active_widget_windows(&app),
        db_path: state.db_path.clone(),
        platform: "windows".to_string(),
    })
}

#[tauri::command]
pub fn get_widget_config(
    state: State<'_, AppState>,
    workspace_widget_id: i64,
) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_workspace_widget_config(&conn, workspace_widget_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_widget_config(
    state: State<'_, AppState>,
    workspace_widget_id: i64,
    config_json: String,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::update_widget_config(&conn, workspace_widget_id, &config_json).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn launch_target(app: AppHandle, target: String) -> Result<(), String> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err("Target path or URL is empty.".to_string());
    }

    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("steam://")
    {
        return app
            .opener()
            .open_url(trimmed, None::<&str>)
            .map_err(|e| format!("Failed to open URL '{trimmed}': {e}"));
    }

    if Path::new(trimmed).exists() {
        return app
            .opener()
            .open_path(trimmed, None::<&str>)
            .map_err(|e| format!("Failed to open '{trimmed}': {e}"));
    }

    Command::new(trimmed)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch '{trimmed}': {e}"))
}

#[tauri::command]
pub fn scan_steam_games() -> Result<Vec<SteamGame>, String> {
    windows_platform::scan_steam_games()
}

#[tauri::command]
pub fn get_connected_controllers() -> Vec<ControllerStatus> {
    windows_platform::get_connected_controllers()
}

#[tauri::command]
pub async fn fetch_steam_achievements(
    api_key: String,
    steam_id: String,
) -> Result<SteamAchievementSummary, String> {
    windows_platform::fetch_steam_achievements(&api_key, &steam_id).await
}
