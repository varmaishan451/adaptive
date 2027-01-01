import { useEffect, useState } from "react";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface StopwatchConfig {
  laps: string[];
}

const DEFAULT_CONFIG: StopwatchConfig = {
  laps: [],
};

function formatElapsed(totalSeconds: number): string {
  const hrs = Math.floor(totalSeconds / 3600)
    .toString()
    .padStart(2, "0");
  const mins = Math.floor((totalSeconds % 3600) / 60)
    .toString()
    .padStart(2, "0");
  const secs = (totalSeconds % 60).toString().padStart(2, "0");
  return `${hrs}:${mins}:${secs}`;
}

export function StopwatchWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const { config, saveConfig } = useWidgetConfig<StopwatchConfig>(
    workspaceWidgetId,
    DEFAULT_CONFIG,
  );
  const [running, setRunning] = useState(false);
  const [elapsed, setElapsed] = useState(0);

  useEffect(() => {
    if (!running) return;
    const id = window.setInterval(() => {
      setElapsed((s) => s + 1);
    }, 1000);
    return () => window.clearInterval(id);
  }, [running]);

  const recordLap = () => {
    const stamp = formatElapsed(elapsed);
    saveConfig((prev) => ({
      laps: [stamp, ...prev.laps].slice(0, 6),
    }));
  };

  const reset = () => {
    setRunning(false);
    setElapsed(0);
  };

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title="Stopwatch"
      headerRight={
        config.laps.length > 0 ? (
          <button
            type="button"
            className="widget-icon-btn"
            title="Clear laps"
            onClick={() => saveConfig({ laps: [] })}
          >
            Clear
          </button>
        ) : undefined
      }
    >
      <div className="timer-layout">
        <div className="timer-display">{formatElapsed(elapsed)}</div>
        <div className="widget-actions">
          <button
            type="button"
            className="widget-btn widget-btn-primary"
            onClick={() => setRunning((r) => !r)}
          >
            {running ? "Pause" : "Start"}
          </button>
          <button type="button" className="widget-btn" onClick={recordLap}>
            Lap
          </button>
          <button type="button" className="widget-btn" onClick={reset}>
            Reset
          </button>
        </div>
        {config.laps.length > 0 && (
          <div className="lap-list">
            {config.laps.map((lap, idx) => (
              <span key={`${lap}-${idx}`} className="lap-pill">
                #{config.laps.length - idx} {lap}
              </span>
            ))}
          </div>
        )}
      </div>
    </WidgetFrame>
  );
}
