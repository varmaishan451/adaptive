use serde::{Deserialize, Serialize};

/// Core workspace record stored in the `workspaces` table.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub icon: String,
    pub wallpaper_path: Option<String>,
    pub accent_color: String,
    pub is_default: bool,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// Workspace enriched with its planned/assigned widget names for the selector UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceView {
    #[serde(flatten)]
    pub workspace: Workspace,
    pub description: String,
    pub planned_widgets: Vec<String>,
    pub widget_count: usize,
}

/// Registered widget (built-in or future `.adwidget` package).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Widget {
    pub id: i64,
    pub manifest_id: String,
    pub name: String,
    pub version: String,
    pub is_builtin: bool,
    pub package_path: Option<String>,
    pub permissions_json: String,
    pub enabled: bool,
    pub installed_at: String,
}

/// Placement & configuration of a widget inside a specific workspace.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceWidget {
    pub id: i64,
    pub workspace_id: i64,
    pub widget_id: i64,
    pub pos_x: i64,
    pub pos_y: i64,
    pub width: i64,
    pub height: i64,
    pub visible: bool,
    pub config_json: String,
}

/// Resolved desktop widget instance ready to spawn as a Tauri window.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopWidgetInstance {
    pub workspace_widget_id: i64,
    pub workspace_id: i64,
    pub manifest_id: String,
    pub name: String,
    pub pos_x: i64,
    pub pos_y: i64,
    pub width: i64,
    pub height: i64,
    pub config_json: String,
}

/// Key-value application setting.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    pub key: String,
    pub value: String,
}

/// Summary status returned for the UI status bar.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub app_version: String,
    pub active_workspace_slug: String,
    pub active_widget_count: usize,
    pub db_path: String,
    pub platform: String,
}
