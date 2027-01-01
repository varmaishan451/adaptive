import { useEffect, useState } from "react";
import { getAutostartEnabled, getSettings, updateSetting } from "../../services/adaptiveApi";
import type { Setting } from "../../types/workspace";

interface SettingsPanelProps {
  onStatusChanged?: () => void;
}

export function SettingsPanel({ onStatusChanged }: SettingsPanelProps) {
  const [settings, setSettings] = useState<Setting[]>([]);
  const [autostartEnabled, setAutostartEnabled] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);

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

  const desktopWidgets = getValue("show_desktop_widgets", "true");
  const desktopSwitcher = getValue("show_desktop_switcher", "true");

  return (
    <section aria-label="Settings">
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
    </section>
  );
}
