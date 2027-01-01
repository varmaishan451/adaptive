use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use thiserror::Error;

use crate::models::{
    DesktopWidgetInstance, Setting, Widget, Workspace, WorkspaceView, WorkspaceWidgetDetail,
};

#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Workspace not found: {0}")]
    WorkspaceNotFound(String),
    #[error("Widget not found: {0}")]
    WidgetNotFound(String),
    #[error("{0}")]
    Validation(String),
}

struct DefaultWorkspaceSeed {
    name: &'static str,
    slug: &'static str,
    icon: &'static str,
    accent_color: &'static str,
    sort_order: i64,
    widgets: &'static [(&'static str, &'static str)],
}

const DEFAULT_WORKSPACES: &[DefaultWorkspaceSeed] = &[
    DefaultWorkspaceSeed {
        name: "Productivity",
        slug: "productivity",
        icon: "briefcase",
        accent_color: "#3b82f6",
        sort_order: 1,
        widgets: &[
            ("adaptive.builtin.apps", "Apps"),
            ("adaptive.builtin.time", "Time"),
            ("adaptive.builtin.pomodoro", "Pomodoro"),
            ("adaptive.builtin.greetings", "Greetings"),
        ],
    },
    DefaultWorkspaceSeed {
        name: "Development",
        slug: "development",
        icon: "code",
        accent_color: "#10b981",
        sort_order: 2,
        widgets: &[
            ("adaptive.builtin.apps", "Apps"),
            ("adaptive.builtin.time", "Time"),
            ("adaptive.builtin.eye-reminder", "Eye Reminder"),
            ("adaptive.builtin.greetings", "Greetings"),
        ],
    },
    DefaultWorkspaceSeed {
        name: "Study",
        slug: "study",
        icon: "book",
        accent_color: "#8b5cf6",
        sort_order: 3,
        widgets: &[
            ("adaptive.builtin.apps", "Apps"),
            ("adaptive.builtin.exam-timer", "Exam Timer"),
            ("adaptive.builtin.stopwatch", "Stopwatch"),
            ("adaptive.builtin.recent-docs", "Recent Docs"),
        ],
    },
    DefaultWorkspaceSeed {
        name: "Gaming",
        slug: "gaming",
        icon: "gamepad",
        accent_color: "#f59e0b",
        sort_order: 4,
        widgets: &[
            ("adaptive.builtin.games", "Games"),
            ("adaptive.builtin.achievements", "Achievements"),
            ("adaptive.builtin.controllers", "Controllers"),
        ],
    },
];

fn workspace_description(slug: &str) -> &'static str {
    match slug {
        "productivity" => "Focused daily execution with quick app access, clock, and Pomodoro.",
        "development" => "Coding environment with dev tools, clock, and eye-strain reminders.",
        "study" => "Distraction-free learning space with exam timer, stopwatch, and recent docs.",
        "gaming" => "Launchpad for installed games, achievement tracking, and controller status.",
        _ => "Custom workspace environment.",
    }
}

/// Opens (or creates) the SQLite database, applies the schema, and seeds defaults.
pub fn init_database(db_path: &Path) -> Result<Connection, DbError> {
    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent).ok();
    }

    let conn = Connection::open(db_path)?;
    conn.execute_batch(
        "
        PRAGMA foreign_keys = ON;
        PRAGMA journal_mode = WAL;

        CREATE TABLE IF NOT EXISTS workspaces (
            id              INTEGER PRIMARY KEY AUTOINCREMENT,
            name            TEXT NOT NULL,
            slug            TEXT NOT NULL UNIQUE,
            icon            TEXT NOT NULL,
            wallpaper_path  TEXT,
            accent_color    TEXT NOT NULL,
            is_default      INTEGER NOT NULL DEFAULT 0,
            sort_order      INTEGER NOT NULL DEFAULT 0,
            created_at      TEXT NOT NULL,
            updated_at      TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS widgets (
            id               INTEGER PRIMARY KEY AUTOINCREMENT,
            manifest_id      TEXT NOT NULL UNIQUE,
            name             TEXT NOT NULL,
            version          TEXT NOT NULL,
            is_builtin       INTEGER NOT NULL DEFAULT 1,
            package_path     TEXT,
            permissions_json TEXT NOT NULL DEFAULT '[]',
            enabled          INTEGER NOT NULL DEFAULT 1,
            installed_at     TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS workspace_widgets (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            workspace_id INTEGER NOT NULL,
            widget_id    INTEGER NOT NULL,
            pos_x        INTEGER NOT NULL DEFAULT 0,
            pos_y        INTEGER NOT NULL DEFAULT 0,
            width        INTEGER NOT NULL DEFAULT 280,
            height       INTEGER NOT NULL DEFAULT 180,
            visible      INTEGER NOT NULL DEFAULT 1,
            config_json  TEXT NOT NULL DEFAULT '{}',
            FOREIGN KEY (workspace_id) REFERENCES workspaces(id) ON DELETE CASCADE,
            FOREIGN KEY (widget_id) REFERENCES widgets(id) ON DELETE CASCADE,
            UNIQUE (workspace_id, widget_id)
        );

        CREATE TABLE IF NOT EXISTS settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        ",
    )?;

    seed_defaults(&conn)?;
    Ok(conn)
}

fn seed_defaults(conn: &Connection) -> Result<(), DbError> {
    let existing_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM workspaces", [], |row| row.get(0))?;

    if existing_count == 0 {
        let now = Utc::now().to_rfc3339();

        for ws in DEFAULT_WORKSPACES {
            conn.execute(
                "INSERT INTO workspaces (name, slug, icon, wallpaper_path, accent_color, is_default, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, NULL, ?4, 1, ?5, ?6, ?6)",
                params![ws.name, ws.slug, ws.icon, ws.accent_color, ws.sort_order, now],
            )?;
            let workspace_id = conn.last_insert_rowid();

            for (idx, (manifest_id, widget_name)) in ws.widgets.iter().enumerate() {
                conn.execute(
                    "INSERT OR IGNORE INTO widgets (manifest_id, name, version, is_builtin, package_path, permissions_json, enabled, installed_at)
                     VALUES (?1, ?2, '0.1.0', 1, NULL, '[]', 1, ?3)",
                    params![manifest_id, widget_name, now],
                )?;

                let widget_id: i64 = conn.query_row(
                    "SELECT id FROM widgets WHERE manifest_id = ?1",
                    params![manifest_id],
                    |row| row.get(0),
                )?;

                let col = (idx as i64) % 2;
                let row = (idx as i64) / 2;
                let pos_x = 112 + col * 356;
                let pos_y = 36 + row * 252;

                conn.execute(
                    "INSERT OR IGNORE INTO workspace_widgets (workspace_id, widget_id, pos_x, pos_y, width, height, visible, config_json)
                     VALUES (?1, ?2, ?3, ?4, 332, 228, 1, '{}')",
                    params![workspace_id, widget_id, pos_x, pos_y],
                )?;
            }
        }
    }

    // Idempotent Phase 3 migration: enable all built-in widgets and seed default
    // per-workspace configs & non-overlapping desktop layout once.
    conn.execute(
        "UPDATE widgets SET enabled = 1 WHERE is_builtin = 1",
        [],
    )?;

    let phase3_migrated: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'phase3_migrated'",
            [],
            |row| row.get(0),
        )
        .optional()?;

    if phase3_migrated.as_deref() != Some("true") {
        let mut ws_stmt = conn.prepare("SELECT id, slug FROM workspaces")?;
        let ws_rows = ws_stmt
            .query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;

        for (ws_id, slug) in ws_rows {
            let mut ww_stmt = conn.prepare(
                "SELECT ww.id, w.manifest_id, ww.config_json
                 FROM workspace_widgets ww
                 INNER JOIN widgets w ON w.id = ww.widget_id
                 WHERE ww.workspace_id = ?1
                 ORDER BY ww.id ASC",
            )?;
            let ww_rows = ww_stmt
                .query_map(params![ws_id], |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                    ))
                })?
                .collect::<Result<Vec<_>, _>>()?;

            for (idx, (ww_id, manifest_id, existing_cfg)) in ww_rows.into_iter().enumerate() {
                let col = (idx as i64) % 2;
                let row = (idx as i64) / 2;
                let pos_x = 112 + col * 356;
                let pos_y = 36 + row * 252;

                conn.execute(
                    "UPDATE workspace_widgets
                     SET pos_x = ?1, pos_y = ?2, width = 332, height = 228
                     WHERE id = ?3",
                    params![pos_x, pos_y, ww_id],
                )?;

                if existing_cfg.trim() == "{}" || existing_cfg.trim().is_empty() {
                    let default_cfg = default_widget_config(&slug, &manifest_id);
                    conn.execute(
                        "UPDATE workspace_widgets SET config_json = ?1 WHERE id = ?2",
                        params![default_cfg, ww_id],
                    )?;
                }
            }
        }

        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('phase3_migrated', 'true')
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [],
        )?;
    }

    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('active_workspace', 'productivity')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('autostart_on_login', 'false')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('show_desktop_switcher', 'true')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('show_desktop_widgets', 'true')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('launcher_x', '28')",
        [],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO settings (key, value) VALUES ('launcher_y', '28')",
        [],
    )?;

    Ok(())
}

pub fn list_workspaces(conn: &Connection) -> Result<Vec<WorkspaceView>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, name, slug, icon, wallpaper_path, accent_color, is_default, sort_order, created_at, updated_at
         FROM workspaces
         ORDER BY sort_order ASC, id ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Workspace {
            id: row.get(0)?,
            name: row.get(1)?,
            slug: row.get(2)?,
            icon: row.get(3)?,
            wallpaper_path: row.get(4)?,
            accent_color: row.get(5)?,
            is_default: row.get::<_, i64>(6)? != 0,
            sort_order: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
        })
    })?;

    let mut result = Vec::new();
    let mut widget_stmt = conn.prepare(
        "SELECT w.name
         FROM workspace_widgets ww
         INNER JOIN widgets w ON w.id = ww.widget_id
         WHERE ww.workspace_id = ?1 AND ww.visible = 1
         ORDER BY ww.id ASC",
    )?;

    for ws_res in rows {
        let workspace = ws_res?;
        let planned_widgets = widget_stmt
            .query_map(params![workspace.id], |r| r.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        let widget_count = planned_widgets.len();
        let description = workspace_description(&workspace.slug).to_string();

        result.push(WorkspaceView {
            workspace,
            description,
            planned_widgets,
            widget_count,
        });
    }

    Ok(result)
}

pub fn get_workspace_by_slug(conn: &Connection, slug: &str) -> Result<Workspace, DbError> {
    conn.query_row(
        "SELECT id, name, slug, icon, wallpaper_path, accent_color, is_default, sort_order, created_at, updated_at
         FROM workspaces WHERE slug = ?1",
        params![slug],
        |row| {
            Ok(Workspace {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                icon: row.get(3)?,
                wallpaper_path: row.get(4)?,
                accent_color: row.get(5)?,
                is_default: row.get::<_, i64>(6)? != 0,
                sort_order: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| DbError::WorkspaceNotFound(slug.to_string()))
}

pub fn get_active_workspace_slug(conn: &Connection) -> Result<String, DbError> {
    let slug: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = 'active_workspace'",
            [],
            |row| row.get(0),
        )
        .optional()?;

    Ok(slug.unwrap_or_else(|| "productivity".to_string()))
}

pub fn set_active_workspace_slug(conn: &Connection, slug: &str) -> Result<Workspace, DbError> {
    let workspace = get_workspace_by_slug(conn, slug)?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES ('active_workspace', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![workspace.slug],
    )?;
    Ok(workspace)
}

pub fn list_settings(conn: &Connection) -> Result<Vec<Setting>, DbError> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings ORDER BY key ASC")?;
    let rows = stmt.query_map([], |row| {
        Ok(Setting {
            key: row.get(0)?,
            value: row.get(1)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn upsert_setting(conn: &Connection, key: &str, value: &str) -> Result<Setting, DbError> {
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(Setting {
        key: key.to_string(),
        value: value.to_string(),
    })
}

pub fn get_setting_value(conn: &Connection, key: &str, default: &str) -> Result<String, DbError> {
    let val: Option<String> = conn
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?;
    Ok(val.unwrap_or_else(|| default.to_string()))
}

pub fn set_workspace_wallpaper(
    conn: &Connection,
    workspace_id: i64,
    wallpaper_path: Option<String>,
) -> Result<Workspace, DbError> {
    let now = Utc::now().to_rfc3339();
    let updated = conn.execute(
        "UPDATE workspaces SET wallpaper_path = ?1, updated_at = ?2 WHERE id = ?3",
        params![wallpaper_path, now, workspace_id],
    )?;
    if updated == 0 {
        return Err(DbError::WorkspaceNotFound(workspace_id.to_string()));
    }

    conn.query_row(
        "SELECT id, name, slug, icon, wallpaper_path, accent_color, is_default, sort_order, created_at, updated_at
         FROM workspaces WHERE id = ?1",
        params![workspace_id],
        |row| {
            Ok(Workspace {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                icon: row.get(3)?,
                wallpaper_path: row.get(4)?,
                accent_color: row.get(5)?,
                is_default: row.get::<_, i64>(6)? != 0,
                sort_order: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| DbError::WorkspaceNotFound(workspace_id.to_string()))
}

pub fn get_enabled_workspace_widgets(
    conn: &Connection,
    workspace_slug: &str,
) -> Result<Vec<DesktopWidgetInstance>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT ww.id, ww.workspace_id, ww.widget_id, w.manifest_id, w.name, w.is_builtin, ww.pos_x, ww.pos_y, ww.width, ww.height, ww.config_json
         FROM workspace_widgets ww
         INNER JOIN workspaces ws ON ws.id = ww.workspace_id
         INNER JOIN widgets w ON w.id = ww.widget_id
         WHERE ws.slug = ?1 AND ww.visible = 1 AND w.enabled = 1
         ORDER BY ww.id ASC",
    )?;

    let rows = stmt.query_map(params![workspace_slug], |row| {
        Ok(DesktopWidgetInstance {
            workspace_widget_id: row.get(0)?,
            workspace_id: row.get(1)?,
            widget_id: row.get(2)?,
            manifest_id: row.get(3)?,
            name: row.get(4)?,
            is_builtin: row.get::<_, i64>(5)? != 0,
            pos_x: row.get(6)?,
            pos_y: row.get(7)?,
            width: row.get(8)?,
            height: row.get(9)?,
            config_json: row.get(10)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn update_widget_position(
    conn: &Connection,
    workspace_widget_id: i64,
    pos_x: i64,
    pos_y: i64,
) -> Result<(), DbError> {
    conn.execute(
        "UPDATE workspace_widgets SET pos_x = ?1, pos_y = ?2 WHERE id = ?3",
        params![pos_x, pos_y, workspace_widget_id],
    )?;
    Ok(())
}

pub fn get_workspace_widget_config(
    conn: &Connection,
    workspace_widget_id: i64,
) -> Result<String, DbError> {
    let cfg: Option<String> = conn
        .query_row(
            "SELECT config_json FROM workspace_widgets WHERE id = ?1",
            params![workspace_widget_id],
            |row| row.get(0),
        )
        .optional()?;
    Ok(cfg.unwrap_or_else(|| "{}".to_string()))
}

pub fn update_widget_config(
    conn: &Connection,
    workspace_widget_id: i64,
    config_json: &str,
) -> Result<(), DbError> {
    let updated = conn.execute(
        "UPDATE workspace_widgets SET config_json = ?1 WHERE id = ?2",
        params![config_json, workspace_widget_id],
    )?;
    if updated == 0 {
        return Err(DbError::WidgetNotFound(workspace_widget_id.to_string()));
    }
    Ok(())
}

fn default_widget_config(workspace_slug: &str, manifest_id: &str) -> &'static str {
    match (workspace_slug, manifest_id) {
        ("productivity", "adaptive.builtin.apps") => {
            r#"{"shortcuts":[{"id":"outlook","name":"Outlook Web","target":"https://outlook.office.com"},{"id":"calendar","name":"Calendar","target":"https://calendar.google.com"},{"id":"notes","name":"Notepad","target":"notepad.exe"}]}"#
        }
        ("development", "adaptive.builtin.apps") => {
            r#"{"shortcuts":[{"id":"vscode","name":"VS Code","target":"code"},{"id":"idea","name":"IntelliJ IDEA","target":"idea64.exe"},{"id":"antigravity","name":"Antigravity","target":"antigravity"}]}"#
        }
        ("study", "adaptive.builtin.apps") => {
            r#"{"shortcuts":[{"id":"browser","name":"Browser","target":"https://scholar.google.com"},{"id":"pdf","name":"Edge PDF","target":"msedge.exe"}]}"#
        }
        (_, "adaptive.builtin.pomodoro") => {
            r#"{"workMinutes":25,"breakMinutes":5,"completedSessions":0}"#
        }
        (_, "adaptive.builtin.eye-reminder") => r#"{"intervalMinutes":20}"#,
        (_, "adaptive.builtin.exam-timer") => r#"{"durationMinutes":60}"#,
        (_, "adaptive.builtin.stopwatch") => r#"{"laps":[]}"#,
        (_, "adaptive.builtin.recent-docs") => r#"{"docs":[]}"#,
        (_, "adaptive.builtin.games") => r#"{"customGames":[]}"#,
        (_, "adaptive.builtin.achievements") => r#"{"apiKey":"","steamId":""}"#,
        _ => "{}",
    }
}

fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    let trimmed = slug.trim_end_matches('-').to_string();
    if trimmed.is_empty() {
        "workspace".to_string()
    } else {
        trimmed
    }
}

fn generate_unique_slug(conn: &Connection, name: &str) -> Result<String, DbError> {
    let base = slugify(name);
    let mut candidate = base.clone();
    let mut suffix = 2usize;

    loop {
        let exists: i64 = conn.query_row(
            "SELECT COUNT(*) FROM workspaces WHERE slug = ?1",
            params![candidate],
            |row| row.get(0),
        )?;
        if exists == 0 {
            return Ok(candidate);
        }
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
}

pub fn get_workspace_by_id(conn: &Connection, id: i64) -> Result<Workspace, DbError> {
    conn.query_row(
        "SELECT id, name, slug, icon, wallpaper_path, accent_color, is_default, sort_order, created_at, updated_at
         FROM workspaces WHERE id = ?1",
        params![id],
        |row| {
            Ok(Workspace {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                icon: row.get(3)?,
                wallpaper_path: row.get(4)?,
                accent_color: row.get(5)?,
                is_default: row.get::<_, i64>(6)? != 0,
                sort_order: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| DbError::WorkspaceNotFound(id.to_string()))
}

pub fn create_workspace(
    conn: &Connection,
    name: &str,
    icon: &str,
    accent_color: &str,
    wallpaper_path: Option<String>,
) -> Result<WorkspaceView, DbError> {
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err(DbError::Validation("Workspace name cannot be empty.".to_string()));
    }

    let slug = generate_unique_slug(conn, trimmed_name)?;
    let max_order: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), 0) FROM workspaces",
            [],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "INSERT INTO workspaces (name, slug, icon, wallpaper_path, accent_color, is_default, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6, ?7, ?7)",
        params![
            trimmed_name,
            slug,
            icon.trim(),
            wallpaper_path,
            accent_color.trim(),
            max_order + 1,
            now
        ],
    )?;

    let id = conn.last_insert_rowid();
    let workspace = get_workspace_by_id(conn, id)?;
    Ok(WorkspaceView {
        description: workspace_description(&workspace.slug).to_string(),
        workspace,
        planned_widgets: vec![],
        widget_count: 0,
    })
}

pub fn update_workspace(
    conn: &Connection,
    id: i64,
    name: &str,
    icon: &str,
    accent_color: &str,
    wallpaper_path: Option<String>,
) -> Result<(Workspace, bool), DbError> {
    let existing = get_workspace_by_id(conn, id)?;
    let trimmed_name = name.trim();
    if trimmed_name.is_empty() {
        return Err(DbError::Validation("Workspace name cannot be empty.".to_string()));
    }

    let wallpaper_changed = existing.wallpaper_path != wallpaper_path;
    let now = Utc::now().to_rfc3339();

    conn.execute(
        "UPDATE workspaces
         SET name = ?1, icon = ?2, accent_color = ?3, wallpaper_path = ?4, updated_at = ?5
         WHERE id = ?6",
        params![
            trimmed_name,
            icon.trim(),
            accent_color.trim(),
            wallpaper_path,
            now,
            id
        ],
    )?;

    Ok((get_workspace_by_id(conn, id)?, wallpaper_changed))
}

/// Deletes a workspace; returns `Some(new_active_slug)` if the active workspace had to switch.
pub fn delete_workspace(conn: &Connection, id: i64) -> Result<Option<String>, DbError> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM workspaces", [], |row| row.get(0))?;
    if count <= 1 {
        return Err(DbError::Validation(
            "Cannot delete the only remaining workspace.".to_string(),
        ));
    }

    let target = get_workspace_by_id(conn, id)?;
    let active_slug = get_active_workspace_slug(conn)?;
    let mut switched_to: Option<String> = None;

    if target.slug == active_slug {
        let fallback_slug: String = conn.query_row(
            "SELECT slug FROM workspaces WHERE id != ?1 ORDER BY sort_order ASC, id ASC LIMIT 1",
            params![id],
            |row| row.get(0),
        )?;
        set_active_workspace_slug(conn, &fallback_slug)?;
        switched_to = Some(fallback_slug);
    }

    conn.execute("DELETE FROM workspaces WHERE id = ?1", params![id])?;
    Ok(switched_to)
}

pub fn get_widgets_catalog(conn: &Connection) -> Result<Vec<Widget>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, manifest_id, name, version, is_builtin, package_path, permissions_json, enabled, installed_at
         FROM widgets
         ORDER BY is_builtin DESC, name ASC",
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(Widget {
            id: row.get(0)?,
            manifest_id: row.get(1)?,
            name: row.get(2)?,
            version: row.get(3)?,
            is_builtin: row.get::<_, i64>(4)? != 0,
            package_path: row.get(5)?,
            permissions_json: row.get(6)?,
            enabled: row.get::<_, i64>(7)? != 0,
            installed_at: row.get(8)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn get_widget_by_id(conn: &Connection, widget_id: i64) -> Result<Widget, DbError> {
    conn.query_row(
        "SELECT id, manifest_id, name, version, is_builtin, package_path, permissions_json, enabled, installed_at
         FROM widgets WHERE id = ?1",
        params![widget_id],
        |row| {
            Ok(Widget {
                id: row.get(0)?,
                manifest_id: row.get(1)?,
                name: row.get(2)?,
                version: row.get(3)?,
                is_builtin: row.get::<_, i64>(4)? != 0,
                package_path: row.get(5)?,
                permissions_json: row.get(6)?,
                enabled: row.get::<_, i64>(7)? != 0,
                installed_at: row.get(8)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| DbError::WidgetNotFound(widget_id.to_string()))
}

pub fn get_workspace_widgets_detail(
    conn: &Connection,
    workspace_id: i64,
) -> Result<Vec<WorkspaceWidgetDetail>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT ww.id, ww.workspace_id, ww.widget_id, w.manifest_id, w.name, w.version, w.is_builtin,
                ww.pos_x, ww.pos_y, ww.width, ww.height, ww.visible, ww.config_json
         FROM workspace_widgets ww
         INNER JOIN widgets w ON w.id = ww.widget_id
         WHERE ww.workspace_id = ?1
         ORDER BY ww.id ASC",
    )?;

    let rows = stmt.query_map(params![workspace_id], |row| {
        Ok(WorkspaceWidgetDetail {
            workspace_widget_id: row.get(0)?,
            workspace_id: row.get(1)?,
            widget_id: row.get(2)?,
            manifest_id: row.get(3)?,
            name: row.get(4)?,
            version: row.get(5)?,
            is_builtin: row.get::<_, i64>(6)? != 0,
            pos_x: row.get(7)?,
            pos_y: row.get(8)?,
            width: row.get(9)?,
            height: row.get(10)?,
            visible: row.get::<_, i64>(11)? != 0,
            config_json: row.get(12)?,
        })
    })?;

    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn add_widget_to_workspace(
    conn: &Connection,
    workspace_id: i64,
    widget_id: i64,
    default_width: Option<i64>,
    default_height: Option<i64>,
) -> Result<(WorkspaceWidgetDetail, DesktopWidgetInstance, String), DbError> {
    let ws = get_workspace_by_id(conn, workspace_id)?;
    let widget = get_widget_by_id(conn, widget_id)?;

    let already_assigned: i64 = conn.query_row(
        "SELECT COUNT(*) FROM workspace_widgets WHERE workspace_id = ?1 AND widget_id = ?2",
        params![workspace_id, widget_id],
        |row| row.get(0),
    )?;
    if already_assigned > 0 {
        return Err(DbError::Validation(format!(
            "'{}' is already added to '{}'.",
            widget.name, ws.name
        )));
    }

    let existing_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM workspace_widgets WHERE workspace_id = ?1",
        params![workspace_id],
        |row| row.get(0),
    )?;

    let col = existing_count % 2;
    let row = existing_count / 2;
    let pos_x = 112 + col * 356;
    let pos_y = 36 + row * 252;
    let width = default_width.unwrap_or(332).clamp(200, 700);
    let height = default_height.unwrap_or(228).clamp(120, 600);
    let cfg = default_widget_config(&ws.slug, &widget.manifest_id);

    conn.execute(
        "INSERT INTO workspace_widgets (workspace_id, widget_id, pos_x, pos_y, width, height, visible, config_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
        params![workspace_id, widget_id, pos_x, pos_y, width, height, cfg],
    )?;
    let ww_id = conn.last_insert_rowid();

    let detail = WorkspaceWidgetDetail {
        workspace_widget_id: ww_id,
        workspace_id,
        widget_id,
        manifest_id: widget.manifest_id.clone(),
        name: widget.name.clone(),
        version: widget.version,
        is_builtin: widget.is_builtin,
        pos_x,
        pos_y,
        width,
        height,
        visible: true,
        config_json: cfg.to_string(),
    };

    let instance = DesktopWidgetInstance {
        workspace_widget_id: ww_id,
        workspace_id,
        widget_id,
        manifest_id: widget.manifest_id,
        name: widget.name,
        is_builtin: widget.is_builtin,
        pos_x,
        pos_y,
        width,
        height,
        config_json: cfg.to_string(),
    };

    Ok((detail, instance, ws.slug))
}

pub fn remove_widget_from_workspace(
    conn: &Connection,
    workspace_widget_id: i64,
) -> Result<(), DbError> {
    conn.execute(
        "DELETE FROM workspace_widgets WHERE id = ?1",
        params![workspace_widget_id],
    )?;
    Ok(())
}

pub fn toggle_widget_visibility(
    conn: &Connection,
    workspace_widget_id: i64,
    visible: bool,
) -> Result<(DesktopWidgetInstance, String), DbError> {
    let vis_int: i64 = if visible { 1 } else { 0 };
    conn.execute(
        "UPDATE workspace_widgets SET visible = ?1 WHERE id = ?2",
        params![vis_int, workspace_widget_id],
    )?;

    conn.query_row(
        "SELECT ww.id, ww.workspace_id, ww.widget_id, w.manifest_id, w.name, w.is_builtin,
                ww.pos_x, ww.pos_y, ww.width, ww.height, ww.config_json, ws.slug
         FROM workspace_widgets ww
         INNER JOIN widgets w ON w.id = ww.widget_id
         INNER JOIN workspaces ws ON ws.id = ww.workspace_id
         WHERE ww.id = ?1",
        params![workspace_widget_id],
        |row| {
            Ok((
                DesktopWidgetInstance {
                    workspace_widget_id: row.get(0)?,
                    workspace_id: row.get(1)?,
                    widget_id: row.get(2)?,
                    manifest_id: row.get(3)?,
                    name: row.get(4)?,
                    is_builtin: row.get::<_, i64>(5)? != 0,
                    pos_x: row.get(6)?,
                    pos_y: row.get(7)?,
                    width: row.get(8)?,
                    height: row.get(9)?,
                    config_json: row.get(10)?,
                },
                row.get::<_, String>(11)?,
            ))
        },
    )
    .optional()?
    .ok_or_else(|| DbError::WidgetNotFound(workspace_widget_id.to_string()))
}

pub type WidgetPositionUpdate = (i64, i64, i64);

pub fn reset_workspace_layout(
    conn: &Connection,
    workspace_id: i64,
) -> Result<(String, Vec<WidgetPositionUpdate>), DbError> {
    let ws = get_workspace_by_id(conn, workspace_id)?;
    let mut stmt = conn.prepare(
        "SELECT id FROM workspace_widgets WHERE workspace_id = ?1 ORDER BY id ASC",
    )?;
    let ids = stmt
        .query_map(params![workspace_id], |r| r.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;

    let mut positions = Vec::with_capacity(ids.len());
    for (idx, ww_id) in ids.into_iter().enumerate() {
        let col = (idx as i64) % 2;
        let row = (idx as i64) / 2;
        let pos_x = 112 + col * 356;
        let pos_y = 36 + row * 252;
        conn.execute(
            "UPDATE workspace_widgets SET pos_x = ?1, pos_y = ?2 WHERE id = ?3",
            params![pos_x, pos_y, ww_id],
        )?;
        positions.push((ww_id, pos_x, pos_y));
    }

    Ok((ws.slug, positions))
}

pub fn upsert_adwidget(
    conn: &Connection,
    manifest_id: &str,
    name: &str,
    version: &str,
    package_path: &str,
    permissions_json: &str,
) -> Result<Widget, DbError> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO widgets (manifest_id, name, version, is_builtin, package_path, permissions_json, enabled, installed_at)
         VALUES (?1, ?2, ?3, 0, ?4, ?5, 1, ?6)
         ON CONFLICT(manifest_id) DO UPDATE SET
            name = excluded.name,
            version = excluded.version,
            package_path = excluded.package_path,
            permissions_json = excluded.permissions_json,
            enabled = 1",
        params![manifest_id, name, version, package_path, permissions_json, now],
    )?;

    let widget_id: i64 = conn.query_row(
        "SELECT id FROM widgets WHERE manifest_id = ?1",
        params![manifest_id],
        |row| row.get(0),
    )?;
    get_widget_by_id(conn, widget_id)
}

pub fn delete_adwidget(
    conn: &Connection,
    widget_id: i64,
) -> Result<(Option<String>, Vec<i64>), DbError> {
    let widget = get_widget_by_id(conn, widget_id)?;
    if widget.is_builtin {
        return Err(DbError::Validation(
            "Built-in widgets cannot be uninstalled.".to_string(),
        ));
    }

    let mut stmt =
        conn.prepare("SELECT id FROM workspace_widgets WHERE widget_id = ?1")?;
    let affected_ww_ids = stmt
        .query_map(params![widget_id], |r| r.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;

    conn.execute(
        "DELETE FROM workspace_widgets WHERE widget_id = ?1",
        params![widget_id],
    )?;
    conn.execute("DELETE FROM widgets WHERE id = ?1", params![widget_id])?;

    Ok((widget.package_path, affected_ww_ids))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_db_path(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("adaptive-qa");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        path
    }

    #[test]
    fn test_fresh_init_and_idempotency() {
        let db_path = temp_db_path("test_init_idem.db");
        {
            let conn = init_database(&db_path).unwrap();
            let workspaces = list_workspaces(&conn).unwrap();
            assert_eq!(workspaces.len(), 4);
            assert_eq!(workspaces[0].workspace.slug, "productivity");
            assert_eq!(workspaces[1].workspace.slug, "development");
            assert_eq!(workspaces[2].workspace.slug, "study");
            assert_eq!(workspaces[3].workspace.slug, "gaming");

            let catalog = get_widgets_catalog(&conn).unwrap();
            assert_eq!(catalog.len(), 11);

            set_active_workspace_slug(&conn, "study").unwrap();
            set_workspace_wallpaper(&conn, workspaces[2].workspace.id, Some("C:\\wall.png".into()))
                .unwrap();
        }

        // Re-running init_database must preserve user changes
        let conn2 = init_database(&db_path).unwrap();
        assert_eq!(get_active_workspace_slug(&conn2).unwrap(), "study");
        let study = get_workspace_by_slug(&conn2, "study").unwrap();
        assert_eq!(study.wallpaper_path.as_deref(), Some("C:\\wall.png"));

        drop(conn2);
        let _ = std::fs::remove_file(&db_path);
    }

    #[test]
    fn test_workspace_crud_cascade_and_last_workspace_guardrail() {
        let db_path = temp_db_path("test_crud.db");
        let conn = init_database(&db_path).unwrap();

        let created = create_workspace(&conn, "Music Prod", "code", "#ec4899", None).unwrap();
        assert_eq!(created.workspace.slug, "music-prod");
        assert!(!created.workspace.is_default);

        // Unique slug collision handling
        let created2 = create_workspace(&conn, "Music Prod", "code", "#ec4899", None).unwrap();
        assert_eq!(created2.workspace.slug, "music-prod-2");

        // Switch to custom workspace then delete it -> should auto-fallback
        set_active_workspace_slug(&conn, "music-prod").unwrap();
        let switched = delete_workspace(&conn, created.workspace.id).unwrap();
        assert!(switched.is_some());
        assert_ne!(get_active_workspace_slug(&conn).unwrap(), "music-prod");

        // Delete until only 1 remains -> deleting the last one must fail
        let all = list_workspaces(&conn).unwrap();
        for ws in all.iter().skip(1) {
            delete_workspace(&conn, ws.workspace.id).unwrap();
        }
        let last_err = delete_workspace(&conn, all[0].workspace.id);
        assert!(last_err.is_err());

        drop(conn);
        let _ = std::fs::remove_file(&db_path);
    }

    #[test]
    fn test_widget_config_and_builtin_uninstall_guardrail() {
        let db_path = temp_db_path("test_widgets.db");
        let conn = init_database(&db_path).unwrap();

        let catalog = get_widgets_catalog(&conn).unwrap();
        let builtin = catalog.iter().find(|w| w.is_builtin).unwrap();
        assert!(delete_adwidget(&conn, builtin.id).is_err());

        let prod = get_workspace_by_slug(&conn, "productivity").unwrap();
        let details = get_workspace_widgets_detail(&conn, prod.id).unwrap();
        let first_ww = details[0].workspace_widget_id;

        update_widget_config(&conn, first_ww, r#"{"test":123}"#).unwrap();
        assert_eq!(
            get_workspace_widget_config(&conn, first_ww).unwrap(),
            r#"{"test":123}"#
        );

        // Invalid workspace_widget_id must return an error
        assert!(update_widget_config(&conn, 999_999, "{}").is_err());

        drop(conn);
        let _ = std::fs::remove_file(&db_path);
    }
}
