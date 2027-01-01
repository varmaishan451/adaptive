import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  createWorkspace,
  deleteWorkspace,
  getAutostartEnabled,
  getSettings,
  updateSetting,
  updateWorkspace,
} from "../../services/adaptiveApi";
import type { Setting, WorkspaceView } from "../../types/workspace";

interface SettingsPanelProps {
  workspaces: WorkspaceView[];
  onStatusChanged?: () => void;
  onWorkspacesChanged?: () => void;
}

const ICON_OPTIONS = ["briefcase", "code", "book", "gamepad"];
const ACCENT_OPTIONS = ["#3b82f6", "#10b981", "#8b5cf6", "#f59e0b", "#ec4899", "#06b6d4"];

export function SettingsPanel({
  workspaces,
  onStatusChanged,
  onWorkspacesChanged,
}: SettingsPanelProps) {
  const [settings, setSettings] = useState<Setting[]>([]);
  const [autostartEnabled, setAutostartEnabled] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

  const [editingId, setEditingId] = useState<number | null>(null);
  const [formName, setFormName] = useState("");
  const [formIcon, setFormIcon] = useState("briefcase");
  const [formAccent, setFormAccent] = useState("#3b82f6");
  const [formWallpaper, setFormWallpaper] = useState<string | null>(null);
  const [confirmDeleteId, setConfirmDeleteId] = useState<number | null>(null);

  useEffect(() => {
    void Promise.all([getSettings(), getAutostartEnabled()])
      .then(([list, regAutostart]) => {
        setSettings(list);
        setAutostartEnabled(regAutostart);
      })
      .catch((err) => setError(err instanceof Error ? err.message : String(err)));
  }, []);

  const getValue = (key: string, fallback: string) =>
    settings.find((s) => s.key === key)?.value ?? fallback;

  const toggleSetting = async (key: string, currentValue: string) => {
    const nextValue = currentValue === "true" ? "false" : "true";
    try {
      setError(null);
      const updated = await updateSetting(key, nextValue);
      setSettings((prev) => {
        const exists = prev.some((s) => s.key === key);
        if (exists) {
          return prev.map((s) => (s.key === key ? updated : s));
        }
        return [...prev, updated];
      });
      if (key === "autostart_on_login") {
        setAutostartEnabled(nextValue === "true");
      }
      onStatusChanged?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const resetForm = () => {
    setEditingId(null);
    setFormName("");
    setFormIcon("briefcase");
    setFormAccent("#3b82f6");
    setFormWallpaper(null);
  };

  const startEdit = (ws: WorkspaceView) => {
    setEditingId(ws.id);
    setFormName(ws.name);
    setFormIcon(ws.icon);
    setFormAccent(ws.accentColor);
    setFormWallpaper(ws.wallpaperPath);
  };

  const handleBrowseWallpaper = async () => {
    const selected = await open({
      multiple: false,
      title: "Select workspace wallpaper",
      filters: [{ name: "Images", extensions: ["jpg", "jpeg", "png", "bmp"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      setFormWallpaper(selected);
    }
  };

  const handleSaveWorkspace = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!formName.trim()) return;
    try {
      setError(null);
      if (editingId !== null) {
        await updateWorkspace({
          id: editingId,
          name: formName.trim(),
          icon: formIcon,
          accentColor: formAccent,
          wallpaperPath: formWallpaper,
        });
      } else {
        await createWorkspace({
          name: formName.trim(),
          icon: formIcon,
          accentColor: formAccent,
          wallpaperPath: formWallpaper,
        });
      }
      resetForm();
      onWorkspacesChanged?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const handleDeleteWorkspace = async (id: number) => {
    try {
      setError(null);
      await deleteWorkspace(id);
      setConfirmDeleteId(null);
      if (editingId === id) resetForm();
      onWorkspacesChanged?.();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const desktopWidgets = getValue("show_desktop_widgets", "true");
  const desktopSwitcher = getValue("show_desktop_switcher", "true");

  return (
    <section aria-label="Settings" className="manager-stack">
      <div className="section-heading">
        <h2>Settings</h2>
        <span className="keyboard-hint">Persisted locally in SQLite &amp; Windows Registry</span>
      </div>

      {error && <div className="error-banner">{error}</div>}

      <div className="settings-panel">
        <div className="setting-row">
          <div className="setting-info">
            <h3>Launch Adaptive on Windows startup</h3>
            <p>Registers Adaptive under HKCU\Software\Microsoft\Windows\CurrentVersion\Run.</p>
          </div>
          <button
            type="button"
            className={`toggle-btn${autostartEnabled ? " is-on" : ""}`}
            onClick={() =>
              void toggleSetting("autostart_on_login", autostartEnabled ? "true" : "false")
            }
          >
            {autostartEnabled ? "Enabled" : "Disabled"}
          </button>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <h3>Show desktop widgets</h3>
            <p>Spawns active workspace widgets directly on the Windows desktop layer.</p>
          </div>
          <button
            type="button"
            className={`toggle-btn${desktopWidgets === "true" ? " is-on" : ""}`}
            onClick={() => void toggleSetting("show_desktop_widgets", desktopWidgets)}
          >
            {desktopWidgets === "true" ? "Enabled" : "Disabled"}
          </button>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <h3>Show Adaptive desktop launcher icon</h3>
            <p>Keeps a floating draggable Adaptive icon on the desktop to open this selector.</p>
          </div>
          <button
            type="button"
            className={`toggle-btn${desktopSwitcher === "true" ? " is-on" : ""}`}
            onClick={() => void toggleSetting("show_desktop_switcher", desktopSwitcher)}
          >
            {desktopSwitcher === "true" ? "Enabled" : "Disabled"}
          </button>
        </div>
      </div>

      <div className="section-heading">
        <h2>Manage Workspaces</h2>
        <span className="keyboard-hint">Create, customize, or remove workspaces</span>
      </div>

      <div className="manager-columns">
        <form className="settings-panel" onSubmit={(e) => void handleSaveWorkspace(e)}>
          <h3 className="panel-subtitle">
            {editingId !== null ? "Edit Workspace" : "Create New Workspace"}
          </h3>
          <input
            className="manager-input"
            placeholder="Workspace name (e.g. Music Production)"
            value={formName}
            onChange={(e) => setFormName(e.target.value)}
          />
          <div className="manager-form-row">
            <select
              aria-label="Workspace icon"
              className="manager-select"
              value={formIcon}
              onChange={(e) => setFormIcon(e.target.value)}
            >
              {ICON_OPTIONS.map((ic) => (
                <option key={ic} value={ic}>
                  Icon: {ic}
                </option>
              ))}
            </select>
            <select
              aria-label="Workspace accent color"
              className="manager-select"
              value={formAccent}
              onChange={(e) => setFormAccent(e.target.value)}
            >
              {ACCENT_OPTIONS.map((col) => (
                <option key={col} value={col}>
                  Color: {col}
                </option>
              ))}
            </select>
          </div>
          <div className="manager-form-row">
            <span className="wallpaper-status">
              {formWallpaper ? formWallpaper.split(/[\\/]/).pop() : "No wallpaper selected"}
            </span>
            <div className="wallpaper-actions">
              <button
                type="button"
                className="mini-btn"
                onClick={() => void handleBrowseWallpaper()}
              >
                Pick Wallpaper
              </button>
              {formWallpaper && (
                <button
                  type="button"
                  className="mini-btn mini-btn-ghost"
                  onClick={() => setFormWallpaper(null)}
                >
                  Clear
                </button>
              )}
            </div>
          </div>
          <div className="wallpaper-actions">
            <button type="submit" className="mini-btn mini-btn-accent">
              {editingId !== null ? "Save Changes" : "Create Workspace"}
            </button>
            {editingId !== null && (
              <button type="button" className="mini-btn mini-btn-ghost" onClick={resetForm}>
                Cancel
              </button>
            )}
          </div>
        </form>

        <div className="settings-panel">
          <h3 className="panel-subtitle">All Workspaces ({workspaces.length})</h3>
          {workspaces.map((ws) => (
            <div key={ws.id} className="setting-row">
              <div className="setting-info">
                <h3>
                  {ws.name}{" "}
                  <span className="status-mono">
                    {ws.isDefault ? "default" : "custom"}
                  </span>
                </h3>
                <p>
                  {ws.widgetCount} widgets ·{" "}
                  {ws.wallpaperPath ? ws.wallpaperPath.split(/[\\/]/).pop() : "No wallpaper"}
                </p>
              </div>
              <div className="wallpaper-actions">
                <button type="button" className="mini-btn" onClick={() => startEdit(ws)}>
                  Edit
                </button>
                {confirmDeleteId === ws.id ? (
                  <>
                    <button
                      type="button"
                      className="mini-btn mini-btn-danger"
                      onClick={() => void handleDeleteWorkspace(ws.id)}
                    >
                      Confirm
                    </button>
                    <button
                      type="button"
                      className="mini-btn mini-btn-ghost"
                      onClick={() => setConfirmDeleteId(null)}
                    >
                      Cancel
                    </button>
                  </>
                ) : (
                  <button
                    type="button"
                    className="mini-btn mini-btn-danger"
                    disabled={workspaces.length <= 1}
                    onClick={() => setConfirmDeleteId(ws.id)}
                  >
                    Delete
                  </button>
                )}
              </div>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
