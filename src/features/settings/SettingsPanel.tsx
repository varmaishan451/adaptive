import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import {
  createWorkspace,
  deleteWorkspace,
  getAutostartEnabled,
  getSettings,
  quitApp,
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
    <section aria-label="Settings" className="utility-view">
      <div className="utility-header">
        <h1 className="utility-title">Settings</h1>
        <button
          type="button"
          className="hairline-btn hairline-btn-danger"
          onClick={() => void quitApp()}
        >
          Quit Adaptive
        </button>
      </div>

      {error && <div className="error-banner">{error}</div>}

      <div className="utility-section">
        <h2 className="section-label">System &amp; Desktop</h2>
        <div className="divider-list">
          <div className="divider-row">
            <div className="row-info">
              <h3>Launch Adaptive on Windows startup</h3>
              <p>HKCU\Software\Microsoft\Windows\CurrentVersion\Run</p>
            </div>
            <button
              type="button"
              aria-label="Toggle Windows startup"
              className={`switch-btn${autostartEnabled ? " is-on" : ""}`}
              onClick={() =>
                void toggleSetting("autostart_on_login", autostartEnabled ? "true" : "false")
              }
            />
          </div>

          <div className="divider-row">
            <div className="row-info">
              <h3>Show desktop widgets</h3>
              <p>Render active workspace widgets on the Windows desktop layer.</p>
            </div>
            <button
              type="button"
              aria-label="Toggle desktop widgets"
              className={`switch-btn${desktopWidgets === "true" ? " is-on" : ""}`}
              onClick={() => void toggleSetting("show_desktop_widgets", desktopWidgets)}
            />
          </div>

          <div className="divider-row">
            <div className="row-info">
              <h3>Show Adaptive desktop launcher icon</h3>
              <p>Keep a draggable Adaptive icon on the desktop.</p>
            </div>
            <button
              type="button"
              aria-label="Toggle desktop launcher icon"
              className={`switch-btn${desktopSwitcher === "true" ? " is-on" : ""}`}
              onClick={() => void toggleSetting("show_desktop_switcher", desktopSwitcher)}
            />
          </div>
        </div>
      </div>

      <div className="utility-columns">
        <form className="utility-section" onSubmit={(e) => void handleSaveWorkspace(e)}>
          <h2 className="section-label">
            {editingId !== null ? "Edit Workspace" : "New Workspace"}
          </h2>
          <div className="inline-form">
            <input
              className="inline-input"
              placeholder="Workspace name"
              value={formName}
              onChange={(e) => setFormName(e.target.value)}
            />
            <div className="inline-form-row">
              <select
                aria-label="Workspace icon"
                className="inline-select"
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
                className="inline-select"
                value={formAccent}
                onChange={(e) => setFormAccent(e.target.value)}
              >
                {ACCENT_OPTIONS.map((col) => (
                  <option key={col} value={col}>
                    Dot: {col}
                  </option>
                ))}
              </select>
            </div>
            <div className="inline-form-row">
              <span className="muted-meta">
                {formWallpaper ? formWallpaper.split(/[\\/]/).pop() : "No wallpaper"}
              </span>
              <div className="row-actions">
                <button
                  type="button"
                  className="hairline-btn"
                  onClick={() => void handleBrowseWallpaper()}
                >
                  Pick Wallpaper
                </button>
                {formWallpaper && (
                  <button
                    type="button"
                    className="hairline-btn"
                    onClick={() => setFormWallpaper(null)}
                  >
                    Clear
                  </button>
                )}
              </div>
            </div>
            <div className="row-actions">
              <button type="submit" className="hairline-btn hairline-btn-primary">
                {editingId !== null ? "Save Changes" : "Create Workspace"}
              </button>
              {editingId !== null && (
                <button type="button" className="hairline-btn" onClick={resetForm}>
                  Cancel
                </button>
              )}
            </div>
          </div>
        </form>

        <div className="utility-section">
          <h2 className="section-label">Workspaces ({workspaces.length})</h2>
          <div className="divider-list">
            {workspaces.map((ws) => (
              <div key={ws.id} className="divider-row">
                <div className="row-info">
                  <h3>
                    {ws.name}{" "}
                    <span className="muted-meta">{ws.isDefault ? "default" : "custom"}</span>
                  </h3>
                  <p>
                    {ws.wallpaperPath ? ws.wallpaperPath.split(/[\\/]/).pop() : "No wallpaper"}
                  </p>
                </div>
                <div className="row-actions">
                  <button type="button" className="hairline-btn" onClick={() => startEdit(ws)}>
                    Edit
                  </button>
                  {confirmDeleteId === ws.id ? (
                    <>
                      <button
                        type="button"
                        className="hairline-btn hairline-btn-danger"
                        onClick={() => void handleDeleteWorkspace(ws.id)}
                      >
                        Confirm
                      </button>
                      <button
                        type="button"
                        className="hairline-btn"
                        onClick={() => setConfirmDeleteId(null)}
                      >
                        Cancel
                      </button>
                    </>
                  ) : (
                    <button
                      type="button"
                      className="hairline-btn hairline-btn-danger"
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
      </div>
    </section>
  );
}
