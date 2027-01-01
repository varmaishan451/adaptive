import type { CSSProperties, MouseEvent } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import type { WorkspaceView } from "../types/workspace";

interface WorkspaceCardProps {
  workspace: WorkspaceView;
  isActive: boolean;
  isFocused: boolean;
  onSelect: (slug: string) => void;
  onUpdateWallpaper: (workspaceId: number, path: string | null) => void;
  onFocusIndex: () => void;
}

function WorkspaceIcon({ icon }: { icon: string }) {
  switch (icon) {
    case "briefcase":
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
          <rect x="2" y="7" width="20" height="14" rx="2" />
          <path d="M16 7V5a2 2 0 0 0-2-2h-4a2 2 0 0 0-2 2v2" />
        </svg>
      );
    case "code":
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
          <polyline points="16 18 22 12 16 6" />
          <polyline points="8 6 2 12 8 18" />
        </svg>
      );
    case "book":
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
          <path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20" />
          <path d="M6.5 2H20v20H6.5A2.5 2.5 0 0 1 4 19.5v-15A2.5 2.5 0 0 1 6.5 2z" />
        </svg>
      );
    case "gamepad":
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
          <line x1="6" y1="12" x2="10" y2="12" />
          <line x1="8" y1="10" x2="8" y2="14" />
          <line x1="15" y1="13" x2="15.01" y2="13" />
          <line x1="18" y1="11" x2="18.01" y2="11" />
          <rect x="2" y="6" width="20" height="12" rx="4" />
        </svg>
      );
    default:
      return (
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round">
          <circle cx="12" cy="12" r="9" />
        </svg>
      );
  }
}

export function WorkspaceCard({
  workspace,
  isActive,
  isFocused,
  onSelect,
  onUpdateWallpaper,
  onFocusIndex,
}: WorkspaceCardProps) {
  const style = {
    "--card-accent": workspace.accentColor,
  } as CSSProperties;

  const wallpaperName = workspace.wallpaperPath
    ? workspace.wallpaperPath.split(/[\\/]/).pop() ?? workspace.wallpaperPath
    : null;

  const handlePickWallpaper = async (e: MouseEvent<HTMLButtonElement>) => {
    e.stopPropagation();
    const selected = await open({
      multiple: false,
      title: `Choose wallpaper for ${workspace.name}`,
      filters: [
        {
          name: "Images",
          extensions: ["jpg", "jpeg", "png", "bmp"],
        },
      ],
    });

    if (typeof selected === "string" && selected.length > 0) {
      onUpdateWallpaper(workspace.id, selected);
    }
  };

  const handleClearWallpaper = (e: MouseEvent<HTMLButtonElement>) => {
    e.stopPropagation();
    onUpdateWallpaper(workspace.id, null);
  };

  return (
    <div
      role="button"
      tabIndex={0}
      className={`workspace-card${isActive ? " is-active" : ""}`}
      style={style}
      aria-pressed={isActive}
      data-focused={isFocused ? "true" : "false"}
      onClick={() => onSelect(workspace.slug)}
      onKeyDown={(e) => {
        if (e.key === " " || e.key === "Enter") {
          e.preventDefault();
          onSelect(workspace.slug);
        }
      }}
      onFocus={onFocusIndex}
    >
      <div className="card-top">
        <div className="card-icon">
          <WorkspaceIcon icon={workspace.icon} />
        </div>
        {isActive && (
          <span className="active-badge">
            <span className="active-dot" />
            Active
          </span>
        )}
      </div>

      <h3 className="card-title">{workspace.name}</h3>
      <p className="card-description">{workspace.description}</p>

      <div className="wallpaper-row">
        <span className="wallpaper-status" title={workspace.wallpaperPath ?? undefined}>
          {wallpaperName ? `Wallpaper: ${wallpaperName}` : "No wallpaper set"}
        </span>
        <div className="wallpaper-actions">
          <button
            type="button"
            className="mini-btn"
            onClick={(e) => void handlePickWallpaper(e)}
          >
            Set Wallpaper
          </button>
          {workspace.wallpaperPath && (
            <button
              type="button"
              className="mini-btn mini-btn-ghost"
              onClick={handleClearWallpaper}
            >
              Clear
            </button>
          )}
        </div>
      </div>

      <div className="card-widgets">
        <span className="widgets-label">{workspace.widgetCount} Planned Widgets</span>
        <div className="widget-chips">
          {workspace.plannedWidgets.map((widget) => (
            <span key={widget} className="widget-chip">
              {widget}
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}
