import { useEffect, useRef, useState } from "react";
import { WorkspaceCard } from "../../components/WorkspaceCard";
import type { WorkspaceView } from "../../types/workspace";

interface WorkspaceSelectorProps {
  workspaces: WorkspaceView[];
  activeSlug: string;
  loading: boolean;
  onSelect: (slug: string) => void;
  onUpdateWallpaper: (workspaceId: number, path: string | null) => void;
}

export function WorkspaceSelector({
  workspaces,
  activeSlug,
  loading,
  onSelect,
  onUpdateWallpaper,
}: WorkspaceSelectorProps) {
  const [focusedIndex, setFocusedIndex] = useState<number | null>(null);
  const gridRef = useRef<HTMLDivElement | null>(null);

  const activeIndex = Math.max(
    0,
    workspaces.findIndex((w) => w.slug === activeSlug),
  );
  const effectiveFocusedIndex = focusedIndex ?? activeIndex;

  useEffect(() => {
    const handleKeyDown = (event: KeyboardEvent) => {
      if (workspaces.length === 0) return;

      let nextIndex: number | null = null;
      if (event.key === "ArrowRight" || event.key === "ArrowDown") {
        nextIndex = (effectiveFocusedIndex + 1) % workspaces.length;
      } else if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
        nextIndex = (effectiveFocusedIndex - 1 + workspaces.length) % workspaces.length;
      } else if (event.key === "Enter") {
        const target = workspaces[effectiveFocusedIndex];
        if (target && document.activeElement?.closest(".workspace-grid")) {
          event.preventDefault();
          onSelect(target.slug);
        }
        return;
      }

      if (nextIndex !== null) {
        event.preventDefault();
        setFocusedIndex(nextIndex);
        const buttons = gridRef.current?.querySelectorAll<HTMLButtonElement>(".workspace-card");
        buttons?.[nextIndex]?.focus();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [workspaces, effectiveFocusedIndex, onSelect]);

  if (loading) {
    return <p className="card-description">Loading workspaces...</p>;
  }

  return (
    <section aria-label="Workspace Selector">
      <div className="section-heading">
        <h2>Choose your workspace</h2>
        <span className="keyboard-hint">Arrow keys to navigate · Enter or click to activate</span>
      </div>

      <div ref={gridRef} className="workspace-grid">
        {workspaces.map((ws, index) => (
          <WorkspaceCard
            key={ws.id}
            workspace={ws}
            isActive={ws.slug === activeSlug}
            isFocused={index === effectiveFocusedIndex}
            onSelect={onSelect}
            onUpdateWallpaper={onUpdateWallpaper}
            onFocusIndex={() => setFocusedIndex(index)}
          />
        ))}
      </div>
    </section>
  );
}
