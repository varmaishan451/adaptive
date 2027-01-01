import { useState } from "react";
import { StatusBar } from "../components/StatusBar";
import { SettingsPanel } from "../features/settings/SettingsPanel";
import { WidgetsManagerPanel } from "../features/widgets/WidgetsManagerPanel";
import { useWorkspaces } from "../features/workspaces/useWorkspaces";
import { WorkspaceSelector } from "../features/workspaces/WorkspaceSelector";

type ActiveTab = "workspaces" | "widgets" | "settings";

export function App() {
  const [tab, setTab] = useState<ActiveTab>("workspaces");
  const {
    workspaces,
    activeSlug,
    status,
    loading,
    error,
    selectWorkspace,
    updateWallpaper,
    refreshStatus,
    refreshAll,
  } = useWorkspaces();

  const activeWorkspace = workspaces.find((w) => w.slug === activeSlug);

  return (
    <div className="app-shell">
      <header className="app-header">
        <div className="brand-group">
          <div className="brand-mark">A</div>
          <div>
            <h1 className="brand-title">Adaptive</h1>
            <p className="brand-subtitle">Contextual Windows Workspace Companion</p>
          </div>
        </div>

        <nav className="header-actions" aria-label="Primary">
          <button
            type="button"
            className="nav-pill"
            aria-pressed={tab === "workspaces"}
            onClick={() => setTab("workspaces")}
          >
            Workspaces
          </button>
          <button
            type="button"
            className="nav-pill"
            aria-pressed={tab === "widgets"}
            onClick={() => setTab("widgets")}
          >
            Widgets
          </button>
          <button
            type="button"
            className="nav-pill"
            aria-pressed={tab === "settings"}
            onClick={() => setTab("settings")}
          >
            Settings
          </button>
        </nav>
      </header>

      <main className="main-content">
        {error && <div className="error-banner">{error}</div>}

        {tab === "workspaces" ? (
          <WorkspaceSelector
            workspaces={workspaces}
            activeSlug={activeSlug}
            loading={loading}
            onSelect={(slug) => void selectWorkspace(slug)}
            onUpdateWallpaper={(id, path) => void updateWallpaper(id, path)}
          />
        ) : tab === "widgets" ? (
          <WidgetsManagerPanel
            workspaces={workspaces}
            activeSlug={activeSlug}
            onWorkspacesChanged={() => void refreshAll()}
          />
        ) : (
          <SettingsPanel
            workspaces={workspaces}
            onStatusChanged={() => void refreshStatus()}
            onWorkspacesChanged={() => void refreshAll()}
          />
        )}
      </main>

      <StatusBar
        activeWorkspaceName={activeWorkspace?.name ?? activeSlug}
        status={status}
      />
    </div>
  );
}
