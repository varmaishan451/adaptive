import { useEffect, useState } from "react";
import { getSettings, updateSetting } from "../../services/adaptiveApi";
import type { Setting } from "../../types/workspace";

export function SettingsPanel() {
  const [settings, setSettings] = useState<Setting[]>([]);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    void getSettings()
      .then(setSettings)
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
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  };

  const autostart = getValue("autostart_on_login", "false");
  const desktopSwitcher = getValue("show_desktop_switcher", "true");

  return (
    <section aria-label="Settings">
      <div className="section-heading">
        <h2>Settings</h2>
        <span className="keyboard-hint">Persisted locally in SQLite</span>
      </div>

      {error && <div className="error-banner">{error}</div>}

      <div className="settings-panel">
        <div className="setting-row">
          <div className="setting-info">
            <h3>Start Adaptive on Windows login</h3>
            <p>Launches workspace selector automatically when signing into Windows (Phase 2 hook).</p>
          </div>
          <button
            type="button"
            className={`toggle-btn${autostart === "true" ? " is-on" : ""}`}
            onClick={() => void toggleSetting("autostart_on_login", autostart)}
          >
            {autostart === "true" ? "Enabled" : "Disabled"}
          </button>
        </div>

        <div className="setting-row">
          <div className="setting-info">
            <h3>Show Adaptive desktop switcher widget</h3>
            <p>Keeps a persistent Adaptive icon on the desktop to switch workspaces anytime.</p>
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
