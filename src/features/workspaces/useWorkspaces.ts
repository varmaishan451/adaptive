import { useCallback, useEffect, useState } from "react";
import {
  getActiveWorkspace,
  getAppStatus,
  getWorkspaces,
  setActiveWorkspace,
  setWorkspaceWallpaper,
} from "../../services/adaptiveApi";
import type { AppStatus, WorkspaceView } from "../../types/workspace";

export function useWorkspaces() {
  const [workspaces, setWorkspaces] = useState<WorkspaceView[]>([]);
  const [activeSlug, setActiveSlug] = useState<string>("productivity");
  const [status, setStatus] = useState<AppStatus | null>(null);
  const [loading, setLoading] = useState<boolean>(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let mounted = true;

    Promise.all([getWorkspaces(), getActiveWorkspace(), getAppStatus()])
      .then(([list, active, appStatus]) => {
        if (!mounted) return;
        setError(null);
        setWorkspaces(list);
        setActiveSlug(active.slug);
        setStatus(appStatus);
      })
      .catch((err) => {
        if (!mounted) return;
        setError(err instanceof Error ? err.message : String(err));
      })
      .finally(() => {
        if (mounted) {
          setLoading(false);
        }
      });

    return () => {
      mounted = false;
    };
  }, []);

  const selectWorkspace = useCallback(async (slug: string) => {
    try {
      setError(null);
      const updated = await setActiveWorkspace(slug);
      setActiveSlug(updated.slug);
      const appStatus = await getAppStatus();
      setStatus(appStatus);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  const updateWallpaper = useCallback(
    async (workspaceId: number, wallpaperPath: string | null) => {
      try {
        setError(null);
        const updated = await setWorkspaceWallpaper(workspaceId, wallpaperPath);
        setWorkspaces((prev) =>
          prev.map((ws) =>
            ws.id === updated.id
              ? { ...ws, wallpaperPath: updated.wallpaperPath, updatedAt: updated.updatedAt }
              : ws,
          ),
        );
      } catch (err) {
        setError(err instanceof Error ? err.message : String(err));
      }
    },
    [],
  );

  const refreshStatus = useCallback(async () => {
    try {
      const appStatus = await getAppStatus();
      setStatus(appStatus);
    } catch {
      // Ignore transient status refresh errors
    }
  }, []);

  const refreshAll = useCallback(async () => {
    try {
      setError(null);
      const [list, active, appStatus] = await Promise.all([
        getWorkspaces(),
        getActiveWorkspace(),
        getAppStatus(),
      ]);
      setWorkspaces(list);
      setActiveSlug(active.slug);
      setStatus(appStatus);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }, []);

  return {
    workspaces,
    activeSlug,
    status,
    loading,
    error,
    selectWorkspace,
    updateWallpaper,
    refreshStatus,
    refreshAll,
  };
}
