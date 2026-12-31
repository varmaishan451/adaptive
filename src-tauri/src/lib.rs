pub mod commands;
pub mod db;
pub mod models;
pub mod platform;

use std::sync::Mutex;

use rusqlite::Connection;
use tauri::Manager;

pub struct AppState {
    pub db: Mutex<Connection>,
    pub db_path: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data directory");
            let db_file = app_data_dir.join("adaptive.db");
            let conn = db::init_database(&db_file).expect("failed to initialize SQLite database");

            app.manage(AppState {
                db: Mutex::new(conn),
                db_path: db_file.to_string_lossy().to_string(),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_workspaces,
            commands::get_active_workspace,
            commands::set_active_workspace,
            commands::get_settings,
            commands::update_setting,
            commands::get_app_status,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Adaptive");
}
