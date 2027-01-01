//! Multi-window host for the persistent Adaptive desktop launcher and
//! per-workspace desktop widget windows.
//!
//! Window creation and teardown run on async background tasks (never inside
//! synchronous IPC handlers) and are serialized with a generation guard so
//! rapid workspace switching never deadlocks Windows WebView2 or leaks windows.

use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, Position, WebviewUrl, WebviewWindowBuilder};

use crate::models::DesktopWidgetInstance;
use crate::platform::windows_platform;
use crate::AppState;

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
/// Must be called from an async context / background task (not a sync command).
pub async fn ensure_launcher_window(
    app: &AppHandle,
    show: bool,
    x: i32,
    y: i32,
) -> Result<(), String> {
    if !show {
        if let Some(existing) = app.get_webview_window(LAUNCHER_LABEL) {
            let _ = existing.destroy();
        }
        return Ok(());
    }

    if let Some(existing) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = existing.show();
        if let Ok(hwnd) = existing.hwnd() {
            let _ = windows_platform::configure_launcher_hwnd(hwnd.0 as isize);
        }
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
    .zoom_hotkeys_enabled(false)
    .disable_drag_drop_handler()
    .build()
    .map_err(|e| format!("Failed to create launcher window: {e}"))?;

    if let Ok(hwnd) = win.hwnd() {
        let _ = windows_platform::configure_launcher_hwnd(hwnd.0 as isize);
    }

    Ok(())
}

/// Spawns or shows a single desktop widget window safely.
pub async fn spawn_single_widget_window(
    app: &AppHandle,
    workspace_slug: &str,
    widget: &DesktopWidgetInstance,
) -> Result<bool, String> {
    let Some(route_key) = widget_route_for_manifest(&widget.manifest_id, widget.is_builtin) else {
        return Ok(false);
    };

    let label = format!("{WIDGET_LABEL_PREFIX}{}", widget.workspace_widget_id);
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.set_position(Position::Physical(PhysicalPosition::new(
            widget.pos_x as i32,
            widget.pos_y as i32,
        )));
        let _ = existing.show();
        if let Ok(hwnd) = existing.hwnd() {
            let _ = windows_platform::configure_desktop_widget_hwnd(hwnd.0 as isize);
        }
        return Ok(true);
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
        .zoom_hotkeys_enabled(false)
        .disable_drag_drop_handler()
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
        let _ = win.destroy();
    }
}

/// Repositions an already-open desktop widget window.
pub fn reposition_widget_window(app: &AppHandle, workspace_widget_id: i64, x: i64, y: i64) {
    let label = format!("{WIDGET_LABEL_PREFIX}{workspace_widget_id}");
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.set_position(Position::Physical(PhysicalPosition::new(x as i32, y as i32)));
    }
}

async fn async_sleep(ms: u64) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(ms));
    })
    .await;
}

/// Synchronizes desktop widget windows sequentially without blocking the UI thread.
/// Superseded switches abort early via `generation` check.
pub async fn sync_workspace_widgets(
    app: &AppHandle,
    workspace_slug: &str,
    widgets: &[DesktopWidgetInstance],
    show_widgets: bool,
    generation_counter: &AtomicU64,
    my_generation: u64,
) -> Result<usize, String> {
    let target_labels: HashSet<String> = if show_widgets {
        widgets
            .iter()
            .filter(|w| widget_route_for_manifest(&w.manifest_id, w.is_builtin).is_some())
            .map(|w| format!("{WIDGET_LABEL_PREFIX}{}", w.workspace_widget_id))
            .collect()
    } else {
        HashSet::new()
    };

    let to_close: Vec<String> = app
        .webview_windows()
        .keys()
        .filter(|label| label.starts_with(WIDGET_LABEL_PREFIX) && !target_labels.contains(*label))
        .cloned()
        .collect();

    let closed_any = !to_close.is_empty();
    for label in to_close {
        if let Some(win) = app.get_webview_window(&label) {
            let _ = win.destroy();
        }
    }

    if closed_any {
        async_sleep(25).await;
    }

    if generation_counter.load(Ordering::SeqCst) != my_generation {
        return Ok(0);
    }

    if !show_widgets {
        let _ = app.emit("adaptive://widgets-synced", 0usize);
        return Ok(0);
    }

    let mut spawned = 0usize;
    for widget in widgets {
        if generation_counter.load(Ordering::SeqCst) != my_generation {
            return Ok(spawned);
        }
        if spawn_single_widget_window(app, workspace_slug, widget).await? {
            spawned += 1;
        }
        // Stagger WebView2 creation slightly to keep dual-core CPUs and message loop fluid.
        async_sleep(20).await;
    }

    let _ = app.emit("adaptive://widgets-synced", count_active_widget_windows(app));
    Ok(spawned)
}

/// Schedules an async, serialized widget sync in the background so IPC returns immediately.
pub fn schedule_widget_sync(
    app: AppHandle,
    workspace_slug: String,
    widgets: Vec<DesktopWidgetInstance>,
    show_widgets: bool,
) {
    let state = app.state::<AppState>();
    let my_gen = state.switch_generation.fetch_add(1, Ordering::SeqCst) + 1;

    tauri::async_runtime::spawn(async move {
        let state = app.state::<AppState>();
        let _guard = state.window_sync_lock.lock().await;

        if state.switch_generation.load(Ordering::SeqCst) != my_gen {
            return;
        }

        let _ = sync_workspace_widgets(
            &app,
            &workspace_slug,
            &widgets,
            show_widgets,
            &state.switch_generation,
            my_gen,
        )
        .await;
    });
}

/// Returns the number of currently open desktop widget windows.
pub fn count_active_widget_windows(app: &AppHandle) -> usize {
    app.webview_windows()
        .keys()
        .filter(|label| label.starts_with(WIDGET_LABEL_PREFIX))
        .count()
}
