import { useCallback, useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  addWidgetToWorkspace,
  getWidgetsCatalog,
  getWorkspaceWidgets,
  installAdwidgetPackage,
  removeWidgetFromWorkspace,
  resetWorkspaceLayout,
  toggleWidgetVisibility,
  uninstallAdwidgetPackage,
} from "../../services/adaptiveApi";
import type {
  WidgetCatalogItem,
  WorkspaceView,
  WorkspaceWidgetDetail,
} from "../../types/workspace";

interface WidgetsManagerPanelProps {
  workspaces: WorkspaceView[];
  activeSlug: string;
  onWorkspacesChanged: () => void;
}

function parsePermissions(raw: string): string[] {
  try {
    const parsed = JSON.parse(raw) as unknown;
    return Array.isArray(parsed) ? parsed.map(String) : [];
  } catch {
    return [];
  }
}

export function WidgetsManagerPanel({
  workspaces,
  activeSlug,
  onWorkspacesChanged,
}: WidgetsManagerPanelProps) {
  const activeWs = workspaces.find((w) => w.slug === activeSlug) ?? workspaces[0];
  const [selectedWorkspaceId, setSelectedWorkspaceId] = useState<number>(activeWs?.id ?? 1);
  const [assigned, setAssigned] = useState<WorkspaceWidgetDetail[]>([]);
  const [catalog, setCatalog] = useState<WidgetCatalogItem[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);

  const effectiveWorkspaceId = workspaces.some((w) => w.id === selectedWorkspaceId)
    ? selectedWorkspaceId
    : (activeWs?.id ?? 0);

  const loadData = useCallback(async (wsId: number) => {
    try {
      setError(null);
      const [cat, list] = await Promise.all([
        getWidgetsCatalog(),
        wsId > 0 ? getWorkspaceWidgets(wsId) : Promise.resolve([]),
      ]);
      setCatalog(cat);
      setAssigned(list);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  useEffect(() => {
    let mounted = true;
    Promise.all([
      getWidgetsCatalog(),
      effectiveWorkspaceId > 0 ? getWorkspaceWidgets(effectiveWorkspaceId) : Promise.resolve([]),
    ])
      .then(([cat, list]) => {
        if (!mounted) return;
        setCatalog(cat);
        setAssigned(list);
      })
      .catch((err) => {
        if (!mounted) return;
        setError(err instanceof Error ? err.message : String(err));
      });
    return () => {
      mounted = false;
    };
  }, [effectiveWorkspaceId]);

  const handleInstallAdwidget = async () => {
    const selected = await open({
      multiple: false,
      title: "Install .adwidget package",
      filters: [{ name: "Adaptive Widget Package", extensions: ["adwidget", "zip"] }],
    });
    if (typeof selected !== "string" || !selected) return;

    try {
      setError(null);
      const installed = await installAdwidgetPackage(selected);
      setInfo(`Installed "${installed.name}" (v${installed.version}).`);
      await loadData(effectiveWorkspaceId);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleUninstall = async (widget: WidgetCatalogItem) => {
    try {
      setError(null);
      await uninstallAdwidgetPackage(widget.id);
      setInfo(`Uninstalled "${widget.name}".`);
      await loadData(effectiveWorkspaceId);
      onWorkspacesChanged();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleAdd = async (widgetId: number) => {
    if (effectiveWorkspaceId <= 0) return;
    try {
      setError(null);
      await addWidgetToWorkspace(effectiveWorkspaceId, widgetId);
      await loadData(effectiveWorkspaceId);
      onWorkspacesChanged();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleRemove = async (workspaceWidgetId: number) => {
    try {
      setError(null);
      await removeWidgetFromWorkspace(workspaceWidgetId);
      await loadData(effectiveWorkspaceId);
      onWorkspacesChanged();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleToggleVisible = async (item: WorkspaceWidgetDetail) => {
    try {
      setError(null);
      await toggleWidgetVisibility(item.workspaceWidgetId, !item.visible);
      await loadData(effectiveWorkspaceId);
      onWorkspacesChanged();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleResetLayout = async () => {
    if (effectiveWorkspaceId <= 0) return;
    try {
      setError(null);
      await resetWorkspaceLayout(effectiveWorkspaceId);
      setInfo("Reset widget positions to default grid.");
      await loadData(effectiveWorkspaceId);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const assignedWidgetIds = new Set(assigned.map((a) => a.widgetId));

  return (
    <section aria-label="Widgets Manager" className="utility-view">
      <div className="utility-header">
        <h1 className="utility-title">Widgets</h1>
        <div className="row-actions">
          <select
            aria-label="Target workspace"
            className="inline-select"
            value={effectiveWorkspaceId}
            onChange={(e) => setSelectedWorkspaceId(Number(e.target.value))}
          >
            {workspaces.map((ws) => (
              <option key={ws.id} value={ws.id}>
                {ws.name}
              </option>
            ))}
          </select>
          <button type="button" className="hairline-btn" onClick={() => void handleResetLayout()}>
            Reset Layout
          </button>
          <button
            type="button"
            className="hairline-btn hairline-btn-primary"
            onClick={() => void handleInstallAdwidget()}
          >
            Install .adwidget
          </button>
        </div>
      </div>

      {error && <div className="error-banner">{error}</div>}
      {info && <div className="info-banner">{info}</div>}

      <div className="utility-columns">
        <div className="utility-section">
          <h2 className="section-label">Assigned ({assigned.length})</h2>
          <div className="divider-list">
            {assigned.length === 0 ? (
              <div className="divider-row">
                <div className="row-info">
                  <p>No widgets assigned yet. Add one from the catalog.</p>
                </div>
              </div>
            ) : (
              assigned.map((item) => (
                <div key={item.workspaceWidgetId} className="divider-row">
                  <div className="row-info">
                    <h3>
                      {item.name}{" "}
                      <span className="muted-meta">
                        {item.isBuiltin ? "built-in" : `v${item.version}`}
                      </span>
                    </h3>
                    <p>
                      ({item.posX}, {item.posY}) · {item.width}×{item.height}
                    </p>
                  </div>
                  <div className="row-actions">
                    <button
                      type="button"
                      aria-label={`Toggle ${item.name} visibility`}
                      className={`switch-btn${item.visible ? " is-on" : ""}`}
                      onClick={() => void handleToggleVisible(item)}
                    />
                    <button
                      type="button"
                      className="hairline-btn hairline-btn-danger"
                      onClick={() => void handleRemove(item.workspaceWidgetId)}
                    >
                      Remove
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>
        </div>

        <div className="utility-section">
          <h2 className="section-label">Catalog ({catalog.length})</h2>
          <div className="divider-list">
            {catalog.map((widget) => {
              const isAssigned = assignedWidgetIds.has(widget.id);
              const perms = parsePermissions(widget.permissionsJson);
              return (
                <div key={widget.id} className="divider-row">
                  <div className="row-info">
                    <h3>
                      {widget.name}{" "}
                      <span className="muted-meta">
                        {widget.isBuiltin ? "built-in" : `v${widget.version}`}
                      </span>
                    </h3>
                    <p>
                      {widget.manifestId}
                      {perms.length > 0 ? ` · ${perms.join(", ")}` : ""}
                    </p>
                  </div>
                  <div className="row-actions">
                    <button
                      type="button"
                      className="hairline-btn"
                      disabled={isAssigned}
                      onClick={() => void handleAdd(widget.id)}
                    >
                      {isAssigned ? "Added" : "Add"}
                    </button>
                    {!widget.isBuiltin && (
                      <button
                        type="button"
                        className="hairline-btn hairline-btn-danger"
                        onClick={() => void handleUninstall(widget)}
                      >
                        Uninstall
                      </button>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </div>
    </section>
  );
}
