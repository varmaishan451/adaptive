import { useEffect, useState } from "react";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface EyeReminderConfig {
  intervalMinutes: number;
}

const DEFAULT_CONFIG: EyeReminderConfig = {
  intervalMinutes: 20,
};

export function EyeReminderWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const [secondsLeft, setSecondsLeft] = useState(20 * 60);
  const [due, setDue] = useState(false);

  const { config, saveConfig } = useWidgetConfig<EyeReminderConfig>(
    workspaceWidgetId,
    DEFAULT_CONFIG,
    (loadedCfg) => {
      setSecondsLeft(loadedCfg.intervalMinutes * 60);
    },
  );

  useEffect(() => {
    const id = window.setInterval(() => {
      setSecondsLeft((prev) => {
        if (prev <= 1) {
          setDue(true);
          return 0;
        }
        return prev - 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, []);

  const reset = (minutes = config.intervalMinutes) => {
    setDue(false);
    setSecondsLeft(minutes * 60);
  };

  const mins = Math.floor(secondsLeft / 60)
    .toString()
    .padStart(2, "0");
  const secs = (secondsLeft % 60).toString().padStart(2, "0");

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title="20-20-20 Eye Care"
      headerRight={
        <select
          aria-label="Interval minutes"
          className="widget-select"
          value={config.intervalMinutes}
          onChange={(e) => {
            const val = Number(e.target.value) || 20;
            saveConfig({ intervalMinutes: val });
            reset(val);
          }}
        >
          <option value={15}>15m</option>
          <option value={20}>20m</option>
          <option value={30}>30m</option>
        </select>
      }
    >
      <div className={`timer-layout${due ? " is-alert" : ""}`}>
        {due ? (
          <>
            <div className="eye-alert-title">Look 20 ft away for 20s</div>
            <div className="timer-meta">Give your eyes a quick rest.</div>
            <div className="widget-actions">
              <button
                type="button"
                className="widget-btn widget-btn-primary"
                onClick={() => reset()}
              >
                Done
              </button>
              <button type="button" className="widget-btn" onClick={() => reset(5)}>
                Snooze 5m
              </button>
            </div>
          </>
        ) : (
          <>
            <div className="timer-display">
              {mins}:{secs}
            </div>
            <div className="timer-meta">Next eye break in {mins}m</div>
            <div className="widget-actions">
              <button type="button" className="widget-btn" onClick={() => reset(5)}>
                Snooze +5m
              </button>
              <button type="button" className="widget-btn" onClick={() => reset()}>
                Reset
              </button>
            </div>
          </>
        )}
      </div>
    </WidgetFrame>
  );
}
