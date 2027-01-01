import { useCallback, useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { updateWidgetPosition } from "../../services/adaptiveApi";
import { usePersistWindowPosition } from "./usePersistWindowPosition";

interface GreetingsWidgetProps {
  workspaceWidgetId: number;
  workspaceSlug: string;
}

function getGreeting(hour: number): string {
  if (hour < 12) return "Good morning";
  if (hour < 17) return "Good afternoon";
  return "Good evening";
}

function getSubtext(workspaceSlug: string): string {
  if (workspaceSlug === "development") {
    return "Clean builds, sharp focus. Ship something great today.";
  }
  if (workspaceSlug === "productivity") {
    return "Stay intentional — one priority at a time.";
  }
  return "Your adaptive workspace is ready.";
}

export function GreetingsWidget({
  workspaceWidgetId,
  workspaceSlug,
}: GreetingsWidgetProps) {
  const [hour, setHour] = useState<number>(() => new Date().getHours());

  useEffect(() => {
    const id = window.setInterval(() => {
      setHour(new Date().getHours());
    }, 60_000);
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
      <div className="desktop-widget-card greetings-widget">
        <span className="widget-kicker">
          {workspaceSlug === "development" ? "Dev Mode" : "Adaptive"}
        </span>
        <div className="greeting-headline">{getGreeting(hour)}</div>
        <p className="greeting-subtext">{getSubtext(workspaceSlug)}</p>
      </div>
    </div>
  );
}
