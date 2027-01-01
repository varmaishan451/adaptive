import { invoke } from "@tauri-apps/api/core";
import type {
  AppStatus,
  ControllerStatus,
  Setting,
  SteamAchievementSummary,
  SteamGame,
  Workspace,
  WorkspaceView,
} from "../types/workspace";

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

export async function getWidgetConfig(workspaceWidgetId: number): Promise<string> {
  return invoke<string>("get_widget_config", { workspaceWidgetId });
}

export async function updateWidgetConfig(
  workspaceWidgetId: number,
  configJson: string,
): Promise<void> {
  return invoke<void>("update_widget_config", {
    workspaceWidgetId,
    configJson,
  });
}

export async function launchTarget(target: string): Promise<void> {
  return invoke<void>("launch_target", { target });
}

export async function scanSteamGames(): Promise<SteamGame[]> {
  return invoke<SteamGame[]>("scan_steam_games");
}

export async function getConnectedControllers(): Promise<ControllerStatus[]> {
  return invoke<ControllerStatus[]>("get_connected_controllers");
}

export async function fetchSteamAchievements(
  apiKey: string,
  steamId: string,
): Promise<SteamAchievementSummary> {
  return invoke<SteamAchievementSummary>("fetch_steam_achievements", {
    apiKey,
    steamId,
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
