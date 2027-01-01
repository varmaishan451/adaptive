import { useCallback, useEffect, useState } from "react";
import { getWidgetConfig, updateWidgetConfig } from "../../services/adaptiveApi";

export function useWidgetConfig<T extends object>(
  workspaceWidgetId: number,
  fallback: T,
  onLoaded?: (loadedConfig: T) => void,
) {
  const [config, setConfig] = useState<T>(fallback);
  const [loaded, setLoaded] = useState<boolean>(workspaceWidgetId <= 0);

  useEffect(() => {
    if (workspaceWidgetId <= 0) {
      return;
    }

    let mounted = true;
    getWidgetConfig(workspaceWidgetId)
      .then((raw) => {
        if (!mounted) return;
        try {
          const parsed = JSON.parse(raw) as Partial<T>;
          const merged = { ...fallback, ...parsed };
          setConfig(merged);
          onLoaded?.(merged);
        } catch {
          setConfig(fallback);
          onLoaded?.(fallback);
        }
      })
      .catch(() => {
        if (mounted) {
          setConfig(fallback);
          onLoaded?.(fallback);
        }
      })
      .finally(() => {
        if (mounted) setLoaded(true);
      });

    return () => {
      mounted = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [workspaceWidgetId]);

  const saveConfig = useCallback(
    (updater: T | ((prev: T) => T)) => {
      setConfig((prev) => {
        const next = typeof updater === "function" ? updater(prev) : updater;
        if (workspaceWidgetId > 0) {
          void updateWidgetConfig(workspaceWidgetId, JSON.stringify(next));
        }
        return next;
      });
    },
    [workspaceWidgetId],
  );

  return { config, loaded, saveConfig };
}
