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
