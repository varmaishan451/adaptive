import { useEffect, useState } from "react";
import { getConnectedControllers } from "../../services/adaptiveApi";
import type { ControllerStatus } from "../../types/workspace";
import { WidgetFrame } from "./WidgetFrame";

export function ControllersWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const [slots, setSlots] = useState<ControllerStatus[]>([
    { index: 0, connected: false, packetNumber: 0 },
    { index: 1, connected: false, packetNumber: 0 },
    { index: 2, connected: false, packetNumber: 0 },
    { index: 3, connected: false, packetNumber: 0 },
  ]);

  useEffect(() => {
    let mounted = true;

    const poll = () => {
      getConnectedControllers()
        .then((res) => {
          if (mounted) setSlots(res);
        })
        .catch(() => {
          // Ignore transient polling errors
        });
    };

    poll();
    const id = window.setInterval(poll, 2500);
    return () => {
      mounted = false;
      window.clearInterval(id);
    };
  }, []);

  const connectedCount = slots.filter((s) => s.connected).length;

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title={`Controllers · ${connectedCount} Connected`}
    >
      <div className="controller-grid">
        {slots.map((slot) => (
          <div
            key={slot.index}
            className={`controller-slot${slot.connected ? " is-connected" : ""}`}
          >
            <span className="controller-dot" />
            <span className="controller-label">Player {slot.index + 1}</span>
            <span className="controller-state">
              {slot.connected ? "Connected" : "Offline"}
            </span>
          </div>
        ))}
      </div>
    </WidgetFrame>
  );
}
