import { useCallback, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showMainWindow, updateLauncherPosition } from "../../services/adaptiveApi";
import { usePersistWindowPosition } from "./usePersistWindowPosition";

export function LauncherWidget() {
  const dragStartPos = useRef<{ x: number; y: number } | null>(null);

  const savePosition = useCallback(async (x: number, y: number) => {
    await updateLauncherPosition(x, y);
  }, []);

  usePersistWindowPosition(savePosition, true);

  const handleMouseDown = (e: React.MouseEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return;
    dragStartPos.current = { x: e.screenX, y: e.screenY };
    void getCurrentWindow().startDragging();
  };

  const handleClick = (e: React.MouseEvent<HTMLButtonElement>) => {
    const start = dragStartPos.current;
    dragStartPos.current = null;
    if (start) {
      const moved = Math.hypot(e.screenX - start.x, e.screenY - start.y);
      if (moved > 4) return;
    }
    void showMainWindow();
  };

  return (
    <div className="desktop-widget-root launcher-root">
      <button
        type="button"
        className="launcher-pill"
        title="Open Adaptive Workspace Selector (drag to move)"
        onMouseDown={handleMouseDown}
        onClick={handleClick}
      >
        <span className="launcher-letter">A</span>
      </button>
    </div>
  );
}
