use tauri::State;

use crate::db;
use crate::models::{AppStatus, Setting, Workspace, WorkspaceView};
use crate::platform::windows_platform;
use crate::AppState;

#[tauri::command]
pub fn get_workspaces(state: State<'_, AppState>) -> Result<Vec<WorkspaceView>, String> {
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
    state: State<'_, AppState>,
    slug: String,
) -> Result<Workspace, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let workspace = db::set_active_workspace_slug(&conn, &slug).map_err(|e| e.to_string())?;

    // Phase 2 hooks (currently no-op stubs)
    windows_platform::apply_workspace_wallpaper(&workspace)?;
    windows_platform::sync_desktop_widgets(&workspace.slug)?;

    Ok(workspace)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Vec<Setting>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::list_settings(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_setting(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> Result<Setting, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let setting = db::upsert_setting(&conn, &key, &value).map_err(|e| e.to_string())?;

    if key == "autostart_on_login" {
        let enabled = value == "true";
        windows_platform::set_windows_autostart(enabled)?;
    }

    Ok(setting)
}

#[tauri::command]
pub fn get_app_status(state: State<'_, AppState>) -> Result<AppStatus, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let active_workspace_slug =
        db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;

    Ok(AppStatus {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        active_workspace_slug,
        db_path: state.db_path.clone(),
        platform: "windows".to_string(),
    })
}
