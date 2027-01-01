use std::path::{Path, PathBuf};
use std::process::Command;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::db;
use crate::models::{
    AdwidgetManifest, AppStatus, ControllerStatus, Setting, SteamAchievementSummary, SteamGame,
    Widget, Workspace, WorkspaceView, WorkspaceWidgetDetail,
};
use crate::platform::{adwidget, window_host, windows_platform};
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
pub async fn set_active_workspace(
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

    windows_platform::apply_workspace_wallpaper_async(&workspace);
    window_host::schedule_widget_sync(app, workspace.slug.clone(), widgets, show_widgets);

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
        windows_platform::apply_workspace_wallpaper_async(&workspace);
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
pub async fn update_setting(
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
            window_host::schedule_widget_sync(app, slug, widgets, value == "true");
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
            window_host::ensure_launcher_window(&app, value == "true", lx, ly).await?;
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
pub async fn show_main_window(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
        if let Ok(hwnd) = win.hwnd() {
            windows_platform::bring_window_to_front(hwnd.0 as isize);
        }
    }
    Ok(())
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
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

#[tauri::command]
pub fn create_workspace(
    state: State<'_, AppState>,
    name: String,
    icon: String,
    accent_color: String,
    wallpaper_path: Option<String>,
) -> Result<WorkspaceView, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::create_workspace(&conn, &name, &icon, &accent_color, wallpaper_path)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_workspace(
    state: State<'_, AppState>,
    id: i64,
    name: String,
    icon: String,
    accent_color: String,
    wallpaper_path: Option<String>,
) -> Result<Workspace, String> {
    let (workspace, wallpaper_changed, active_slug) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let (ws, changed) =
            db::update_workspace(&conn, id, &name, &icon, &accent_color, wallpaper_path)
                .map_err(|e| e.to_string())?;
        let active = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
        (ws, changed, active)
    };

    if workspace.slug == active_slug && wallpaper_changed {
        windows_platform::apply_workspace_wallpaper_async(&workspace);
    }

    Ok(workspace)
}

#[tauri::command]
pub async fn delete_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
) -> Result<Option<String>, String> {
    let (switched_to, new_active_ws, new_widgets, show_widgets) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let switched_to = db::delete_workspace(&conn, id).map_err(|e| e.to_string())?;
        if let Some(ref next_slug) = switched_to {
            let ws = db::get_workspace_by_slug(&conn, next_slug).map_err(|e| e.to_string())?;
            let widgets = db::get_enabled_workspace_widgets(&conn, next_slug)
                .map_err(|e| e.to_string())?;
            let show = db::get_setting_value(&conn, "show_desktop_widgets", "true")
                .map_err(|e| e.to_string())?
                == "true";
            (switched_to, Some(ws), Some(widgets), show)
        } else {
            (None, None, None, false)
        }
    };

    if let (Some(slug), Some(ws), Some(widgets)) = (&switched_to, new_active_ws, new_widgets) {
        windows_platform::apply_workspace_wallpaper_async(&ws);
        window_host::schedule_widget_sync(app, slug.clone(), widgets, show_widgets);
    }

    Ok(switched_to)
}

#[tauri::command]
pub fn get_widgets_catalog(state: State<'_, AppState>) -> Result<Vec<Widget>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_widgets_catalog(&conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_workspace_widgets(
    state: State<'_, AppState>,
    workspace_id: i64,
) -> Result<Vec<WorkspaceWidgetDetail>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::get_workspace_widgets_detail(&conn, workspace_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn add_widget_to_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_id: i64,
    widget_id: i64,
) -> Result<WorkspaceWidgetDetail, String> {
    let (detail, instance, ws_slug, active_slug, show_widgets, package_path) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let widget = db::get_widget_by_id(&conn, widget_id).map_err(|e| e.to_string())?;

        // Read manifest default dimensions if third-party .adwidget
        let (def_w, def_h) = if !widget.is_builtin
            && let Some(ref pkg_dir) = widget.package_path
            && let Ok(raw_manifest) =
                adwidget::read_adwidget_asset(Path::new(pkg_dir), "manifest.json")
            && let Ok(parsed) = serde_json::from_str::<AdwidgetManifest>(&raw_manifest)
        {
            (parsed.default_width, parsed.default_height)
        } else {
            (None, None)
        };

        let (detail, instance, ws_slug) =
            db::add_widget_to_workspace(&conn, workspace_id, widget_id, def_w, def_h)
                .map_err(|e| e.to_string())?;
        let active_slug = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
        let show_widgets =
            db::get_setting_value(&conn, "show_desktop_widgets", "true").map_err(|e| e.to_string())?
                == "true";
        (
            detail,
            instance,
            ws_slug,
            active_slug,
            show_widgets,
            widget.package_path,
        )
    };
    let _ = package_path;

    if ws_slug == active_slug && show_widgets {
        let _guard = state.window_sync_lock.lock().await;
        window_host::spawn_single_widget_window(&app, &ws_slug, &instance).await?;
    }

    Ok(detail)
}

#[tauri::command]
pub fn remove_widget_from_workspace(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_widget_id: i64,
) -> Result<(), String> {
    {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::remove_widget_from_workspace(&conn, workspace_widget_id).map_err(|e| e.to_string())?;
    }
    window_host::close_widget_window(&app, workspace_widget_id);
    Ok(())
}

#[tauri::command]
pub async fn toggle_widget_visibility(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_widget_id: i64,
    visible: bool,
) -> Result<(), String> {
    let (instance, ws_slug, active_slug, show_widgets) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let (instance, ws_slug) =
            db::toggle_widget_visibility(&conn, workspace_widget_id, visible)
                .map_err(|e| e.to_string())?;
        let active_slug = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
        let show_widgets =
            db::get_setting_value(&conn, "show_desktop_widgets", "true").map_err(|e| e.to_string())?
                == "true";
        (instance, ws_slug, active_slug, show_widgets)
    };

    if ws_slug == active_slug {
        let _guard = state.window_sync_lock.lock().await;
        if visible && show_widgets {
            window_host::spawn_single_widget_window(&app, &ws_slug, &instance).await?;
        } else {
            window_host::close_widget_window(&app, workspace_widget_id);
        }
    }

    Ok(())
}

#[tauri::command]
pub fn reset_workspace_layout(
    app: AppHandle,
    state: State<'_, AppState>,
    workspace_id: i64,
) -> Result<(), String> {
    let (ws_slug, positions, active_slug) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let (slug, pos) = db::reset_workspace_layout(&conn, workspace_id).map_err(|e| e.to_string())?;
        let active = db::get_active_workspace_slug(&conn).map_err(|e| e.to_string())?;
        (slug, pos, active)
    };

    if ws_slug == active_slug {
        for (ww_id, x, y) in positions {
            window_host::reposition_widget_window(&app, ww_id, x, y);
        }
    }

    Ok(())
}

#[tauri::command]
pub fn install_adwidget_package(
    app: AppHandle,
    state: State<'_, AppState>,
    package_path: String,
) -> Result<Widget, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data directory: {e}"))?;

    let extracted = adwidget::install_adwidget(&app_data_dir, Path::new(&package_path))?;
    let pkg_dir_str = extracted.extract_dir.to_string_lossy().to_string();

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    db::upsert_adwidget(
        &conn,
        extracted.manifest.id.trim(),
        extracted.manifest.name.trim(),
        extracted.manifest.version.trim(),
        &pkg_dir_str,
        &extracted.permissions_json,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn uninstall_adwidget_package(
    app: AppHandle,
    state: State<'_, AppState>,
    widget_id: i64,
) -> Result<(), String> {
    let (package_path, affected_ww_ids) = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        db::delete_adwidget(&conn, widget_id).map_err(|e| e.to_string())?
    };

    for ww_id in affected_ww_ids {
        window_host::close_widget_window(&app, ww_id);
    }

    if let Some(pkg_dir) = package_path {
        let p = PathBuf::from(pkg_dir);
        if p.exists() {
            std::fs::remove_dir_all(&p)
                .map_err(|e| format!("Failed to remove widget directory: {e}"))?;
        }
    }

    Ok(())
}

#[tauri::command]
pub fn read_adwidget_asset(
    state: State<'_, AppState>,
    widget_id: i64,
    relative_path: String,
) -> Result<String, String> {
    let package_path = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let widget = db::get_widget_by_id(&conn, widget_id).map_err(|e| e.to_string())?;
        if widget.is_builtin {
            return Err("Built-in widgets do not have external package assets.".to_string());
        }
        widget
            .package_path
            .ok_or_else(|| "Widget package path is missing.".to_string())?
    };

    adwidget::read_adwidget_asset(Path::new(&package_path), &relative_path)
}

#[tauri::command]
pub fn get_adwidget_entry(
    state: State<'_, AppState>,
    widget_id: i64,
) -> Result<String, String> {
    let package_path = {
        let conn = state.db.lock().map_err(|e| e.to_string())?;
        let widget = db::get_widget_by_id(&conn, widget_id).map_err(|e| e.to_string())?;
        if widget.is_builtin {
            return Err("Built-in widgets do not have external package assets.".to_string());
        }
        widget
            .package_path
            .ok_or_else(|| "Widget package path is missing.".to_string())?
    };

    let pkg_dir = Path::new(&package_path);
    let raw_manifest = adwidget::read_adwidget_asset(pkg_dir, "manifest.json")?;
    let manifest: AdwidgetManifest =
        serde_json::from_str(&raw_manifest).map_err(|e| format!("Invalid manifest.json: {e}"))?;

    adwidget::read_adwidget_asset(pkg_dir, &manifest.entry)
}
