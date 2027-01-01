//! Multi-window host for the persistent Adaptive desktop launcher and
//! per-workspace desktop widget windows.

use tauri::{AppHandle, Manager, Position, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

use crate::models::DesktopWidgetInstance;
use crate::platform::windows_platform;

pub const LAUNCHER_LABEL: &str = "launcher";
pub const WIDGET_LABEL_PREFIX: &str = "widget-";

fn widget_route_for_manifest(manifest_id: &str, is_builtin: bool) -> Option<&'static str> {
    if !is_builtin {
        return Some("adwidget");
    }

    match manifest_id {
        "adaptive.builtin.time" => Some("clock"),
        "adaptive.builtin.greetings" => Some("greetings"),
        "adaptive.builtin.apps" => Some("apps"),
        "adaptive.builtin.pomodoro" => Some("pomodoro"),
        "adaptive.builtin.eye-reminder" => Some("eye_reminder"),
        "adaptive.builtin.exam-timer" => Some("exam_timer"),
        "adaptive.builtin.stopwatch" => Some("stopwatch"),
        "adaptive.builtin.recent-docs" => Some("recent_docs"),
        "adaptive.builtin.games" => Some("games"),
        "adaptive.builtin.achievements" => Some("achievements"),
        "adaptive.builtin.controllers" => Some("controllers"),
        _ => None,
    }
}

/// Ensures the floating Adaptive launcher icon window matches `show` state.
pub fn ensure_launcher_window(app: &AppHandle, show: bool, x: i32, y: i32) -> Result<(), String> {
    if !show {
        if let Some(existing) = app.get_webview_window(LAUNCHER_LABEL) {
            let _ = existing.close();
        }
        return Ok(());
    }

    if let Some(existing) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = existing.show();
        return Ok(());
    }

    let win = WebviewWindowBuilder::new(
        app,
        LAUNCHER_LABEL,
        WebviewUrl::App("index.html#launcher".into()),
    )
    .title("Adaptive Launcher")
    .inner_size(60.0, 60.0)
    .position(x as f64, y as f64)
    .decorations(false)
    .transparent(true)
    .resizable(false)
    .skip_taskbar(true)
    .shadow(false)
    .focused(false)
    .build()
    .map_err(|e| format!("Failed to create launcher window: {e}"))?;

    if let Ok(hwnd) = win.hwnd() {
        let _ = windows_platform::configure_launcher_hwnd(hwnd.0 as isize);
    }

    Ok(())
}

/// Spawns a single desktop widget window (closing any stale duplicate first).
pub fn spawn_single_widget_window(
    app: &AppHandle,
    workspace_slug: &str,
    widget: &DesktopWidgetInstance,
) -> Result<bool, String> {
    let Some(route_key) = widget_route_for_manifest(&widget.manifest_id, widget.is_builtin) else {
        return Ok(false);
    };

    let label = format!("{WIDGET_LABEL_PREFIX}{}", widget.workspace_widget_id);
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.close();
    }

    let url = format!(
        "index.html#widget/{route_key}?workspaceWidgetId={}&widgetId={}&workspace={workspace_slug}",
        widget.workspace_widget_id, widget.widget_id
    );

    let win = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(url.into()))
        .title(&widget.name)
        .inner_size(widget.width.max(180) as f64, widget.height.max(100) as f64)
        .position(widget.pos_x as f64, widget.pos_y as f64)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .skip_taskbar(true)
        .shadow(false)
        .focused(false)
        .build()
        .map_err(|e| format!("Failed to create widget window '{label}': {e}"))?;

    if let Ok(hwnd) = win.hwnd() {
        let _ = windows_platform::configure_desktop_widget_hwnd(hwnd.0 as isize);
    }

    Ok(true)
}

/// Closes a single desktop widget window if open.
pub fn close_widget_window(app: &AppHandle, workspace_widget_id: i64) {
    let label = format!("{WIDGET_LABEL_PREFIX}{workspace_widget_id}");
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.close();
    }
}

/// Repositions an already-open desktop widget window.
pub fn reposition_widget_window(app: &AppHandle, workspace_widget_id: i64, x: i64, y: i64) {
    let label = format!("{WIDGET_LABEL_PREFIX}{workspace_widget_id}");
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.set_position(Position::Physical(PhysicalPosition::new(x as i32, y as i32)));
    }
}

/// Closes existing widget windows and spawns enabled widgets for the active workspace.
pub fn sync_workspace_widgets(
    app: &AppHandle,
    workspace_slug: &str,
    widgets: &[DesktopWidgetInstance],
    show_widgets: bool,
) -> Result<usize, String> {
    let existing_labels: Vec<String> = app
        .webview_windows()
        .keys()
        .filter(|label| label.starts_with(WIDGET_LABEL_PREFIX))
        .cloned()
        .collect();

    for label in existing_labels {
        if let Some(win) = app.get_webview_window(&label) {
            let _ = win.close();
        }
    }

    if !show_widgets {
        return Ok(0);
    }

    let mut spawned = 0usize;
    for widget in widgets {
        if spawn_single_widget_window(app, workspace_slug, widget)? {
            spawned += 1;
        }
    }

    Ok(spawned)
}

/// Returns the number of currently open desktop widget windows.
pub fn count_active_widget_windows(app: &AppHandle) -> usize {
    app.webview_windows()
        .keys()
        .filter(|label| label.starts_with(WIDGET_LABEL_PREFIX))
        .count()
}
