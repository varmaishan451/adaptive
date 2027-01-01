import { useCallback, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { showMainWindow, updateLauncherPosition } from "../../services/adaptiveApi";
import { usePersistWindowPosition } from "./usePersistWindowPosition";

export function LauncherWidget() {
  const dragStartPos = useRef<{ x: number; y: number } | null>(null);
  const draggingStarted = useRef<boolean>(false);

  const savePosition = useCallback(async (x: number, y: number) => {
    await updateLauncherPosition(x, y);
  }, []);

  usePersistWindowPosition(savePosition, true);

  const handleMouseDown = (e: React.MouseEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return;
    dragStartPos.current = { x: e.screenX, y: e.screenY };
    draggingStarted.current = false;
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLButtonElement>) => {
    if (!dragStartPos.current || draggingStarted.current) return;
    const dist = Math.hypot(
      e.screenX - dragStartPos.current.x,
      e.screenY - dragStartPos.current.y,
    );
    if (dist > 4) {
      draggingStarted.current = true;
      dragStartPos.current = null;
      void getCurrentWindow().startDragging();
    }
  };

  const handleMouseUp = (e: React.MouseEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return;
    const wasDragging = draggingStarted.current;
    dragStartPos.current = null;
    draggingStarted.current = false;
    if (!wasDragging) {
      void showMainWindow();
    }
  };

  return (
    <div className="desktop-widget-root launcher-root">
      <button
        type="button"
        className="launcher-pill"
        title="Open Adaptive Workspace Selector (drag to move)"
        onMouseDown={handleMouseDown}
        onMouseMove={handleMouseMove}
        onMouseUp={handleMouseUp}
      >
        <span className="launcher-letter">A</span>
      </button>
    </div>
  );
}
