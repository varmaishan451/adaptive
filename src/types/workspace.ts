export interface Workspace {
  id: number;
  name: string;
  slug: string;
  icon: string;
  wallpaperPath: string | null;
  accentColor: string;
  isDefault: boolean;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
}

export interface WorkspaceView extends Workspace {
  description: string;
  plannedWidgets: string[];
  widgetCount: number;
}

export interface Setting {
  key: string;
  value: string;
}

export interface AppStatus {
  appVersion: string;
  activeWorkspaceSlug: string;
  activeWidgetCount: number;
  dbPath: string;
  platform: string;
}

export interface SteamGame {
  appId: string;
  name: string;
  launchUri: string;
}

export interface ControllerStatus {
  index: number;
  connected: boolean;
  packetNumber: number;
}

export interface SteamAchievementGame {
  appId: number;
  name: string;
  unlocked: number;
  total: number;
}

export interface SteamAchievementSummary {
  playerName: string;
  totalUnlocked: number;
  totalAchievements: number;
  recentGames: SteamAchievementGame[];
}

export interface WidgetCatalogItem {
  id: number;
  manifestId: string;
  name: string;
  version: string;
  isBuiltin: boolean;
  packagePath: string | null;
  permissionsJson: string;
  enabled: boolean;
  installedAt: string;
}

export interface WorkspaceWidgetDetail {
  workspaceWidgetId: number;
  workspaceId: number;
  widgetId: number;
  manifestId: string;
  name: string;
  version: string;
  isBuiltin: boolean;
  posX: number;
  posY: number;
  width: number;
  height: number;
  visible: boolean;
  configJson: string;
}
