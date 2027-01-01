import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { updateWidgetPosition } from "../../services/adaptiveApi";
import { usePersistWindowPosition } from "./usePersistWindowPosition";

interface ClockWidgetProps {
  workspaceWidgetId: number;
}

export function ClockWidget({ workspaceWidgetId }: ClockWidgetProps) {
  const [now, setNow] = useState<Date>(() => new Date());

  useEffect(() => {
    const id = window.setInterval(() => {
      setNow(new Date());
    }, 1000);
    return () => window.clearInterval(id);
  }, []);

  const savePosition = useCallback(
    async (x: number, y: number) => {
      if (workspaceWidgetId > 0) {
        await updateWidgetPosition(workspaceWidgetId, x, y);
      }
    },
    [workspaceWidgetId],
  );

  usePersistWindowPosition(savePosition, workspaceWidgetId > 0);

  const timeStr = now.toLocaleTimeString([], {
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
  const dateStr = now.toLocaleDateString([], {
    weekday: "long",
    month: "short",
    day: "numeric",
  });

  const handleMouseDown = (e: React.MouseEvent<HTMLDivElement>) => {
    if (e.button === 0) {
      void getCurrentWindow().startDragging();
    }
  };

  return (
    <div
      className="desktop-widget-root"
      data-tauri-drag-region
      onMouseDown={handleMouseDown}
    >
      <div className="desktop-widget-card clock-widget">
        <span className="widget-kicker">Time</span>
        <div className="clock-time">{timeStr}</div>
        <div className="clock-date">{dateStr}</div>
      </div>
    </div>
  );
}
