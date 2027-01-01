pub mod commands;
pub mod db;
pub mod models;
pub mod platform;

use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

use rusqlite::Connection;
use tauri::async_runtime::Mutex as AsyncMutex;
use tauri::{Manager, WindowEvent};

use crate::platform::{window_host, windows_platform};

pub struct AppState {
    pub db: Mutex<Connection>,
    pub db_path: String,
    pub switch_generation: AtomicU64,
    pub window_sync_lock: AsyncMutex<()>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data directory");
            let db_file = app_data_dir.join("adaptive.db");
            let conn = db::init_database(&db_file).expect("failed to initialize SQLite database");

            // Sync persisted autostart setting with real Windows HKCU Run registry state
            if let Ok(reg_autostart) = windows_platform::get_windows_autostart_enabled() {
                let _ = db::upsert_setting(
                    &conn,
                    "autostart_on_login",
                    if reg_autostart { "true" } else { "false" },
                );
            }

            let active_slug = db::get_active_workspace_slug(&conn)
                .unwrap_or_else(|_| "productivity".to_string());
            let active_ws = db::get_workspace_by_slug(&conn, &active_slug).ok();
            let active_widgets =
                db::get_enabled_workspace_widgets(&conn, &active_slug).unwrap_or_default();
            let show_widgets =
                db::get_setting_value(&conn, "show_desktop_widgets", "true").unwrap_or_default()
                    == "true";
            let show_launcher =
                db::get_setting_value(&conn, "show_desktop_switcher", "true").unwrap_or_default()
                    == "true";
            let launcher_x = db::get_setting_value(&conn, "launcher_x", "28")
                .unwrap_or_default()
                .parse::<i32>()
                .unwrap_or(28);
            let launcher_y = db::get_setting_value(&conn, "launcher_y", "28")
                .unwrap_or_default()
                .parse::<i32>()
                .unwrap_or(28);

            app.manage(AppState {
                db: Mutex::new(conn),
                db_path: db_file.to_string_lossy().to_string(),
                switch_generation: AtomicU64::new(0),
                window_sync_lock: AsyncMutex::new(()),
            });

            if let Some(ws) = active_ws {
                windows_platform::apply_workspace_wallpaper_async(&ws);
            }

            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let _ = window_host::ensure_launcher_window(
                    &app_handle,
                    show_launcher,
                    launcher_x,
                    launcher_y,
                )
                .await;
                window_host::schedule_widget_sync(
                    app_handle,
                    active_slug,
                    active_widgets,
                    show_widgets,
                );
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main"
                && let WindowEvent::CloseRequested { api, .. } = event
            {
                let app = window.app_handle();
                if app.get_webview_window(window_host::LAUNCHER_LABEL).is_some() {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    app.exit(0);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_workspaces,
            commands::get_active_workspace,
            commands::set_active_workspace,
            commands::set_workspace_wallpaper,
            commands::get_settings,
            commands::get_autostart_enabled,
            commands::update_setting,
            commands::update_widget_position,
            commands::update_launcher_position,
            commands::show_main_window,
            commands::quit_app,
            commands::get_app_status,
            commands::get_widget_config,
            commands::update_widget_config,
            commands::launch_target,
            commands::scan_steam_games,
            commands::get_connected_controllers,
            commands::fetch_steam_achievements,
            commands::create_workspace,
            commands::update_workspace,
            commands::delete_workspace,
            commands::get_widgets_catalog,
            commands::get_workspace_widgets,
            commands::add_widget_to_workspace,
            commands::remove_widget_from_workspace,
            commands::toggle_widget_visibility,
            commands::reset_workspace_layout,
            commands::install_adwidget_package,
            commands::uninstall_adwidget_package,
            commands::read_adwidget_asset,
            commands::get_adwidget_entry,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Adaptive");
}
