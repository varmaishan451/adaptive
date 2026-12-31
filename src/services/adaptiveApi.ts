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

export async function getSettings(): Promise<Setting[]> {
  return invoke<Setting[]>("get_settings");
}

export async function updateSetting(key: string, value: string): Promise<Setting> {
  return invoke<Setting>("update_setting", { key, value });
}

export async function getAppStatus(): Promise<AppStatus> {
  return invoke<AppStatus>("get_app_status");
}
