import { useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { launchTarget } from "../../services/adaptiveApi";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface AppShortcut {
  id: string;
  name: string;
  target: string;
}

interface AppsConfig {
  shortcuts: AppShortcut[];
}

const DEFAULT_CONFIG: AppsConfig = {
  shortcuts: [],
};

export function AppsWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const { config, saveConfig } = useWidgetConfig<AppsConfig>(workspaceWidgetId, DEFAULT_CONFIG);
  const [adding, setAdding] = useState(false);
  const [name, setName] = useState("");
  const [target, setTarget] = useState("");
  const [error, setError] = useState<string | null>(null);

  const handleLaunch = async (shortcut: AppShortcut) => {
    try {
      setError(null);
      await launchTarget(shortcut.target);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleBrowseExe = async () => {
    const selected = await open({
      multiple: false,
      title: "Select application or file",
    });
    if (typeof selected === "string" && selected.length > 0) {
      setTarget(selected);
      if (!name.trim()) {
        const fileName = selected.split(/[\\/]/).pop() ?? "App";
        setName(fileName.replace(/\.exe$/i, ""));
      }
    }
  };

  const handleAdd = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !target.trim()) return;
    const next: AppShortcut = {
      id: `${Date.now()}`,
      name: name.trim(),
      target: target.trim(),
    };
    saveConfig((prev) => ({ shortcuts: [...prev.shortcuts, next] }));
    setName("");
    setTarget("");
    setAdding(false);
  };

  const handleRemove = (id: string) => {
    saveConfig((prev) => ({
      shortcuts: prev.shortcuts.filter((s) => s.id !== id),
    }));
  };

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title="Apps"
      headerRight={
        <button
          type="button"
          className="widget-icon-btn"
          title={adding ? "Cancel" : "Add shortcut"}
          onClick={() => setAdding((v) => !v)}
        >
          {adding ? "×" : "+"}
        </button>
      }
    >
      {error && <div className="widget-error">{error}</div>}

      {adding ? (
        <form className="widget-form" onSubmit={handleAdd}>
          <input
            className="widget-input"
            placeholder="Label (e.g. VS Code)"
            value={name}
            onChange={(e) => setName(e.target.value)}
          />
          <div className="widget-input-row">
            <input
              className="widget-input"
              placeholder="Path or https://..."
              value={target}
              onChange={(e) => setTarget(e.target.value)}
            />
            <button type="button" className="widget-btn" onClick={() => void handleBrowseExe()}>
              Browse
            </button>
          </div>
          <button type="submit" className="widget-btn widget-btn-primary">
            Save Shortcut
          </button>
        </form>
      ) : config.shortcuts.length === 0 ? (
        <div className="widget-empty">No shortcuts yet. Click + to add an app or URL.</div>
      ) : (
        <div className="apps-grid">
          {config.shortcuts.map((s) => (
            <div key={s.id} className="app-tile">
              <button
                type="button"
                className="app-tile-launch"
                title={s.target}
                onClick={() => void handleLaunch(s)}
              >
                <span className="app-tile-badge">{s.name.slice(0, 2).toUpperCase()}</span>
                <span className="app-tile-name">{s.name}</span>
              </button>
              <button
                type="button"
                className="app-tile-remove"
                title="Remove"
                onClick={() => handleRemove(s.id)}
              >
                ×
              </button>
            </div>
          ))}
        </div>
      )}
    </WidgetFrame>
  );
}
