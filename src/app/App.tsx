import { useEffect, useState } from "react";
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
    loading,
    error,
    selectWorkspace,
    refreshStatus,
    refreshAll,
  } = useWorkspaces();

  const activeWorkspace = workspaces.find((w) => w.slug === activeSlug);

  useEffect(() => {
    if (tab === "workspaces") return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setTab("workspaces");
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [tab]);

  return (
    <div className="app-shell">
      <header className="app-header">
        {tab === "workspaces" ? (
          <span className="wordmark">Adaptive</span>
        ) : (
          <button type="button" className="back-link" onClick={() => setTab("workspaces")}>
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
              <polyline points="15 18 9 12 15 6" />
            </svg>
            Back
          </button>
        )}

        <nav className="header-actions" aria-label="Primary">
          <button
            type="button"
            className="icon-nav-btn"
            title="Widgets"
            aria-label="Widgets"
            aria-pressed={tab === "widgets"}
            onClick={() => setTab((t) => (t === "widgets" ? "workspaces" : "widgets"))}
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
              <rect x="3" y="3" width="7" height="7" rx="1.5" />
              <rect x="14" y="3" width="7" height="7" rx="1.5" />
              <rect x="3" y="14" width="7" height="7" rx="1.5" />
              <rect x="14" y="14" width="7" height="7" rx="1.5" />
            </svg>
          </button>
          <button
            type="button"
            className="icon-nav-btn"
            title="Settings"
            aria-label="Settings"
            aria-pressed={tab === "settings"}
            onClick={() => setTab((t) => (t === "settings" ? "workspaces" : "settings"))}
          >
            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
              <circle cx="12" cy="12" r="3" />
              <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
            </svg>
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

      <StatusBar activeWorkspaceName={activeWorkspace?.name ?? activeSlug} />
    </div>
  );
}
