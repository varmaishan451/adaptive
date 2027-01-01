import { useEffect, useState } from "react";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface PomodoroConfig {
  workMinutes: number;
  breakMinutes: number;
  completedSessions: number;
}

const DEFAULT_CONFIG: PomodoroConfig = {
  workMinutes: 25,
  breakMinutes: 5,
  completedSessions: 0,
};

function playChime() {
  try {
    const ctx = new AudioContext();
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine";
    osc.frequency.setValueAtTime(660, ctx.currentTime);
    gain.gain.setValueAtTime(0.08, ctx.currentTime);
    gain.gain.exponentialRampToValueAtTime(0.001, ctx.currentTime + 0.45);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start();
    osc.stop(ctx.currentTime + 0.45);
  } catch {
    // Ignore audio context restrictions
  }
}

export function PomodoroWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const [phase, setPhase] = useState<"work" | "break">("work");
  const [running, setRunning] = useState(false);
  const [secondsLeft, setSecondsLeft] = useState(25 * 60);
  const [editing, setEditing] = useState(false);

  const { config, saveConfig } = useWidgetConfig<PomodoroConfig>(
    workspaceWidgetId,
    DEFAULT_CONFIG,
    (loadedCfg) => {
      setSecondsLeft(loadedCfg.workMinutes * 60);
    },
  );

  useEffect(() => {
    if (!running) return;
    const id = window.setInterval(() => {
      setSecondsLeft((prev) => {
        if (prev <= 1) {
          playChime();
          if (phase === "work") {
            saveConfig((c) => ({ ...c, completedSessions: c.completedSessions + 1 }));
            setPhase("break");
            return config.breakMinutes * 60;
          } else {
            setPhase("work");
            return config.workMinutes * 60;
          }
        }
        return prev - 1;
      });
    }, 1000);
    return () => window.clearInterval(id);
  }, [running, phase, config.breakMinutes, config.workMinutes, saveConfig]);

  const mins = Math.floor(secondsLeft / 60)
    .toString()
    .padStart(2, "0");
  const secs = (secondsLeft % 60).toString().padStart(2, "0");

  const resetTimer = (nextPhase: "work" | "break" = phase) => {
    setRunning(false);
    setPhase(nextPhase);
    setSecondsLeft((nextPhase === "work" ? config.workMinutes : config.breakMinutes) * 60);
  };

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title={`Pomodoro · ${phase === "work" ? "Focus" : "Break"}`}
      headerRight={
        <button
          type="button"
          className="widget-icon-btn"
          title="Configure durations"
          aria-label="Configure durations"
          onClick={() => setEditing((v) => !v)}
        >
          <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round">
            <circle cx="12" cy="12" r="3" />
            <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z" />
          </svg>
        </button>
      }
    >
      {editing ? (
        <div className="widget-form">
          <label className="widget-label">
            Work (min)
            <input
              type="number"
              min={1}
              max={120}
              className="widget-input"
              value={config.workMinutes}
              onChange={(e) => {
                const val = Math.max(1, Number(e.target.value) || 25);
                saveConfig((c) => ({ ...c, workMinutes: val }));
                if (phase === "work" && !running) setSecondsLeft(val * 60);
              }}
            />
          </label>
          <label className="widget-label">
            Break (min)
            <input
              type="number"
              min={1}
              max={60}
              className="widget-input"
              value={config.breakMinutes}
              onChange={(e) => {
                const val = Math.max(1, Number(e.target.value) || 5);
                saveConfig((c) => ({ ...c, breakMinutes: val }));
                if (phase === "break" && !running) setSecondsLeft(val * 60);
              }}
            />
          </label>
        </div>
      ) : (
        <div className="timer-layout">
          <div className="timer-display">
            {mins}:{secs}
          </div>
          <div className="timer-meta">Sessions completed: {config.completedSessions}</div>
          <div className="widget-actions">
            <button
              type="button"
              className="widget-btn widget-btn-primary"
              onClick={() => setRunning((r) => !r)}
            >
              {running ? "Pause" : "Start"}
            </button>
            <button type="button" className="widget-btn" onClick={() => resetTimer("work")}>
              Reset
            </button>
          </div>
        </div>
      )}
    </WidgetFrame>
  );
}
