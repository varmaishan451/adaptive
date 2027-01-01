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
