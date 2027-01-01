import { useEffect } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

/**
 * Subscribes to native Tauri window `onMoved` events and persists position
 * changes with a short debounce so dragging widgets stays smooth.
 */
export function usePersistWindowPosition(
  onSave: (x: number, y: number) => Promise<void>,
  enabled: boolean,
) {
  useEffect(() => {
    if (!enabled) return;

    const appWindow = getCurrentWindow();
    let timer: number | undefined;
    let unlisten: (() => void) | undefined;

    void appWindow
      .onMoved(({ payload }) => {
        if (timer !== undefined) {
          window.clearTimeout(timer);
        }
        timer = window.setTimeout(() => {
          void onSave(payload.x, payload.y);
        }, 250);
      })
      .then((fn) => {
        unlisten = fn;
      });

    return () => {
      if (timer !== undefined) {
        window.clearTimeout(timer);
      }
      unlisten?.();
    };
  }, [onSave, enabled]);
}
