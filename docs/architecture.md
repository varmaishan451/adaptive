# Adaptive Architecture (Windows-Only)

Adaptive is a Windows-only desktop customization and contextual workspace companion built with **Tauri 2**, **React + TypeScript**, and **Rust + SQLite**.

## Layers

1. **Presentation (`src/`)**
   - Strictly handles UI rendering and user interaction.
   - Communicates with the Rust backend exclusively through typed `invoke` wrappers in `src/services/adaptiveApi.ts`.
   - Styled with Vanilla CSS and design tokens (`src/styles/tokens.css`, `src/styles/global.css`).

2. **Tauri Command Bridge (`src-tauri/src/commands/`)**
   - Exposes `get_workspaces`, `get_active_workspace`, `set_active_workspace`, `get_settings`, `update_setting`, and `get_app_status`.
   - Coordinates SQLite state updates and Windows platform hooks.

3. **Persistence (`src-tauri/src/db/`)**
   - Uses `rusqlite` (`bundled`) with WAL mode and foreign keys enabled.
   - Database stored in `%APPDATA%\com.adaptive.desktop\adaptive.db`.
   - Tables: `workspaces`, `widgets`, `workspace_widgets`, `settings`.
   - Seeds 4 default workspaces on first launch: **Productivity**, **Development**, **Study**, and **Gaming**.

4. **Windows Platform Services (`src-tauri/src/platform/windows_platform.rs`)**
   - Phase 1 provides clean stubs for:
     - `apply_workspace_wallpaper` (Phase 2: Win32 `IDesktopWallpaper` / `SystemParametersInfoW`)
     - `set_windows_autostart` (Phase 2: Windows login startup registration)
     - `sync_desktop_widgets` (Phase 2: per-widget desktop overlay windows & persistent Adaptive switcher icon)

## Future Widget Contract (`.adwidget`)

Third-party widgets will be packaged as `.adwidget` archives containing a `manifest.json` declaring:
- `id`, `name`, `version`, `entry`
- Requested permissions (e.g., `notifications`, `clock`, `fs.read`, `apps.launch`)
- Default dimensions and configuration schema
