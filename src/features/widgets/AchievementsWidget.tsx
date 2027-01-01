import { useEffect, useState } from "react";
import { fetchSteamAchievements } from "../../services/adaptiveApi";
import type { SteamAchievementSummary } from "../../types/workspace";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface AchievementsConfig {
  apiKey: string;
  steamId: string;
}

const DEFAULT_CONFIG: AchievementsConfig = {
  apiKey: "",
  steamId: "",
};

export function AchievementsWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const { config, saveConfig } = useWidgetConfig<AchievementsConfig>(
    workspaceWidgetId,
    DEFAULT_CONFIG,
  );
  const [editing, setEditing] = useState(false);
  const [apiKeyInput, setApiKeyInput] = useState("");
  const [steamIdInput, setSteamIdInput] = useState("");
  const [summary, setSummary] = useState<SteamAchievementSummary | null>(null);
  const [error, setError] = useState<string | null>(null);

  const isConfigured = config.apiKey.trim().length > 0 && config.steamId.trim().length > 0;

  useEffect(() => {
    if (!isConfigured) {
      return;
    }

    let mounted = true;
    fetchSteamAchievements(config.apiKey, config.steamId)
      .then((res) => {
        if (!mounted) return;
        setError(null);
        setSummary(res);
      })
      .catch((err) => {
        if (!mounted) return;
        setError(err instanceof Error ? err.message : String(err));
      });

    return () => {
      mounted = false;
    };
  }, [isConfigured, config.apiKey, config.steamId]);

  const handleSave = (e: React.FormEvent) => {
    e.preventDefault();
    saveConfig({
      apiKey: apiKeyInput.trim(),
      steamId: steamIdInput.trim(),
    });
    setEditing(false);
  };

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title="Achievements"
      headerRight={
        <button
          type="button"
          className="widget-icon-btn"
          title="Configure Steam Web API"
          aria-label="Configure Steam Web API"
          onClick={() => {
            setApiKeyInput(config.apiKey);
            setSteamIdInput(config.steamId);
            setEditing((v) => !v);
          }}
        >
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
          </svg>
        </button>
      }
    >
      {editing ? (
        <form className="widget-form" onSubmit={handleSave}>
          <input
            type="password"
            className="widget-input"
            placeholder="Steam Web API Key"
            value={apiKeyInput}
            onChange={(e) => setApiKeyInput(e.target.value)}
          />
          <input
            className="widget-input"
            placeholder="SteamID64 (e.g. 7656119...)"
            value={steamIdInput}
            onChange={(e) => setSteamIdInput(e.target.value)}
          />
          <button type="submit" className="widget-btn widget-btn-primary">
            Save Steam Config
          </button>
        </form>
      ) : !isConfigured ? (
        <div className="widget-empty">
          Steam Web API not configured. Click ⚙ to add your API key &amp; SteamID64.
        </div>
      ) : error ? (
        <div className="widget-empty">{error}</div>
      ) : !summary ? (
        <div className="widget-empty">Loading Steam achievements...</div>
      ) : (
        <div className="ach-summary">
          <div className="ach-header">
            <strong>{summary.playerName}</strong>
            <span className="steam-tag">
              {summary.totalUnlocked}/{summary.totalAchievements}
            </span>
          </div>
          <div className="doc-list">
            {summary.recentGames.map((g) => (
              <div key={g.appId} className="doc-row">
                <span className="doc-open-btn">{g.name}</span>
                <span className="steam-tag">
                  {g.unlocked}/{g.total}
                </span>
              </div>
            ))}
          </div>
        </div>
      )}
    </WidgetFrame>
  );
}
