import { invoke } from "@tauri-apps/api/core";
import type { AppStatus, Setting, Workspace, WorkspaceView } from "../types/workspace";

export async function getWorkspaces(): Promise<WorkspaceView[]> {
  return invoke<WorkspaceView[]>("get_workspaces");
}

export async function getActiveWorkspace(): Promise<Workspace> {
  return invoke<Workspace>("get_active_workspace");
}

export async function setActiveWorkspace(slug: string): Promise<Workspace> {
  return invoke<Workspace>("set_active_workspace", { slug });
}

export async function setWorkspaceWallpaper(
  workspaceId: number,
  wallpaperPath: string | null,
): Promise<Workspace> {
  return invoke<Workspace>("set_workspace_wallpaper", {
    workspaceId,
    wallpaperPath,
  });
}

export async function getSettings(): Promise<Setting[]> {
  return invoke<Setting[]>("get_settings");
}

export async function getAutostartEnabled(): Promise<boolean> {
  return invoke<boolean>("get_autostart_enabled");
}

export async function updateSetting(key: string, value: string): Promise<Setting> {
  return invoke<Setting>("update_setting", { key, value });
}

export async function updateWidgetPosition(
  workspaceWidgetId: number,
  posX: number,
  posY: number,
): Promise<void> {
  return invoke<void>("update_widget_position", {
    workspaceWidgetId,
    posX,
    posY,
  });
}

export async function updateLauncherPosition(posX: number, posY: number): Promise<void> {
  return invoke<void>("update_launcher_position", { posX, posY });
}

export async function showMainWindow(): Promise<void> {
  return invoke<void>("show_main_window");
}

export async function getAppStatus(): Promise<AppStatus> {
  return invoke<AppStatus>("get_app_status");
}
