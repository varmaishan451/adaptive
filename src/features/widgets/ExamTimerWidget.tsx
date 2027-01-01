import { useEffect, useState } from "react";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface ExamTimerConfig {
  durationMinutes: number;
}

const DEFAULT_CONFIG: ExamTimerConfig = {
  durationMinutes: 60,
};

export function ExamTimerWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const [running, setRunning] = useState(false);
  const [secondsLeft, setSecondsLeft] = useState(60 * 60);
  const [timeUp, setTimeUp] = useState(false);

  const { config, saveConfig } = useWidgetConfig<ExamTimerConfig>(
    workspaceWidgetId,
    DEFAULT_CONFIG,
    (loadedCfg) => {
      setSecondsLeft(loadedCfg.durationMinutes * 60);
    },
  );

  useEffect(() => {
    if (!running) return;
    const id = window.setInterval(() => {
      setSecondsLeft((prev) => {
        if (prev <= 1) {
          setRunning(false);
          setTimeUp(true);
          return 0;
        }
        return prev - 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [running]);

  const applyMinutes = (mins: number) => {
    const safe = Math.max(1, Math.min(360, mins));
    saveConfig({ durationMinutes: safe });
    setRunning(false);
    setTimeUp(false);
    setSecondsLeft(safe * 60);
  };

  const hours = Math.floor(secondsLeft / 3600);
  const mins = Math.floor((secondsLeft % 3600) / 60)
    .toString()
    .padStart(2, "0");
  const secs = (secondsLeft % 60).toString().padStart(2, "0");
  const formatted = hours > 0 ? `${hours}:${mins}:${secs}` : `${mins}:${secs}`;

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title="Exam Timer"
      headerRight={
        <div className="preset-row">
          {[30, 60, 180].map((m) => (
            <button
              key={m}
              type="button"
              className={`preset-btn${config.durationMinutes === m ? " is-active" : ""}`}
              onClick={() => applyMinutes(m)}
            >
              {m}m
            </button>
          ))}
        </div>
      }
    >
      <div className={`timer-layout${timeUp ? " is-alert" : ""}`}>
        <div className="timer-display">{timeUp ? "TIME UP" : formatted}</div>
        <div className="widget-actions">
          <button
            type="button"
            className="widget-btn widget-btn-primary"
            onClick={() => {
              if (timeUp) {
                applyMinutes(config.durationMinutes);
              } else {
                setRunning((r) => !r);
              }
            }}
          >
            {timeUp ? "Restart" : running ? "Pause" : "Start"}
          </button>
          <button
            type="button"
            className="widget-btn"
            onClick={() => applyMinutes(config.durationMinutes)}
          >
            Reset
          </button>
        </div>
      </div>
    </WidgetFrame>
  );
}
