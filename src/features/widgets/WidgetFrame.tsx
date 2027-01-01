import { useCallback, type ReactNode } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { updateWidgetPosition } from "../../services/adaptiveApi";
import { usePersistWindowPosition } from "./usePersistWindowPosition";

interface WidgetFrameProps {
  workspaceWidgetId: number;
  title: string;
  headerRight?: ReactNode;
  children: ReactNode;
}

export function WidgetFrame({
  workspaceWidgetId,
  title,
  headerRight,
  children,
}: WidgetFrameProps) {
  const savePosition = useCallback(
    async (x: number, y: number) => {
      if (workspaceWidgetId > 0) {
        await updateWidgetPosition(workspaceWidgetId, x, y);
      }
    },
    [workspaceWidgetId],
  );

  usePersistWindowPosition(savePosition, workspaceWidgetId > 0);

  const handleDragMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (
      e.button === 0 &&
      !(e.target as HTMLElement).closest("button, input, select, textarea, a")
    ) {
      void getCurrentWindow().startDragging();
    }
  };

  return (
    <div className="desktop-widget-root interactive-widget-root">
      <div className="desktop-widget-card interactive-widget-card">
        <div
          className="widget-drag-handle"
          data-tauri-drag-region
          title="Drag to move widget"
          onMouseDown={handleDragMouseDown}
        >
          <span className="widget-kicker">{title}</span>
          {headerRight && <div className="widget-header-actions">{headerRight}</div>}
        </div>
        <div className="widget-body">{children}</div>
      </div>
    </div>
  );
}
