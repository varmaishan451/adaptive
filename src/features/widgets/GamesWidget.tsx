import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { launchTarget, scanSteamGames } from "../../services/adaptiveApi";
import type { SteamGame } from "../../types/workspace";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface CustomGame {
  id: string;
  name: string;
  target: string;
}

interface GamesConfig {
  customGames: CustomGame[];
}

const DEFAULT_CONFIG: GamesConfig = {
  customGames: [],
};

export function GamesWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const { config, saveConfig } = useWidgetConfig<GamesConfig>(workspaceWidgetId, DEFAULT_CONFIG);
  const [steamGames, setSteamGames] = useState<SteamGame[]>([]);

  useEffect(() => {
    let mounted = true;
    scanSteamGames()
      .then((games) => {
        if (mounted) setSteamGames(games);
      })
      .catch(() => {
        if (mounted) setSteamGames([]);
      });
    return () => {
      mounted = false;
    };
  }, []);

  const handleAddGame = async () => {
    const selected = await open({
      multiple: false,
      title: "Add game executable or shortcut",
      filters: [{ name: "Executables", extensions: ["exe", "lnk", "url"] }],
    });
    if (typeof selected === "string" && selected.length > 0) {
      const name = (selected.split(/[\\/]/).pop() ?? "Game").replace(/\.(exe|lnk|url)$/i, "");
      saveConfig((prev) => ({
        customGames: [...prev.customGames, { id: `${Date.now()}`, name, target: selected }],
      }));
    }
  };

  const handleRemoveCustom = (id: string) => {
    saveConfig((prev) => ({
      customGames: prev.customGames.filter((g) => g.id !== id),
    }));
  };

  const hasAny = config.customGames.length > 0 || steamGames.length > 0;

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title={`Games${steamGames.length > 0 ? ` · ${steamGames.length} Steam` : ""}`}
      headerRight={
        <button
          type="button"
          className="widget-icon-btn"
          title="Add game executable"
          onClick={() => void handleAddGame()}
        >
          +
        </button>
      }
    >
      {!hasAny ? (
        <div className="widget-empty">
          No Steam games detected. Click + to add a game executable.
        </div>
      ) : (
        <div className="doc-list">
          {config.customGames.map((g) => (
            <div key={g.id} className="doc-row">
              <button
                type="button"
                className="doc-open-btn"
                title={g.target}
                onClick={() => void launchTarget(g.target)}
              >
                {g.name}
              </button>
              <button
                type="button"
                className="app-tile-remove"
                title="Remove"
                onClick={() => handleRemoveCustom(g.id)}
              >
                ×
              </button>
            </div>
          ))}
          {steamGames.map((g) => (
            <div key={g.appId} className="doc-row">
              <button
                type="button"
                className="doc-open-btn"
                title={g.launchUri}
                onClick={() => void launchTarget(g.launchUri)}
              >
                {g.name}
              </button>
              <span className="steam-tag">Steam</span>
            </div>
          ))}
        </div>
      )}
    </WidgetFrame>
  );
}
