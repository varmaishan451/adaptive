import { useCallback, useEffect, useState } from "react";
import {
  getActiveWorkspace,
  getAppStatus,
  getWorkspaces,
  setActiveWorkspace,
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
      setStatus((prev) =>
        prev ? { ...prev, activeWorkspaceSlug: updated.slug } : prev,
      );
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
  };
}
