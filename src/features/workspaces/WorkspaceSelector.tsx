import { useEffect, useRef, useState } from "react";
import { WorkspaceCard } from "../../components/WorkspaceCard";
import type { WorkspaceView } from "../../types/workspace";

interface WorkspaceSelectorProps {
  workspaces: WorkspaceView[];
  activeSlug: string;
  loading: boolean;
  onSelect: (slug: string) => void;
}

export function WorkspaceSelector({
  workspaces,
  activeSlug,
  loading,
  onSelect,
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

      if (event.key >= "1" && event.key <= "9") {
        const idx = Number(event.key) - 1;
        const target = workspaces[idx];
        if (target) {
          event.preventDefault();
          setFocusedIndex(idx);
          onSelect(target.slug);
        }
        return;
      }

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
        const buttons = gridRef.current?.querySelectorAll<HTMLButtonElement>(".workspace-tile");
        buttons?.[nextIndex]?.focus();
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [workspaces, effectiveFocusedIndex, onSelect]);

  if (loading) {
    return (
      <div className="switcher-stage">
        <div className="switcher-container">
          <p className="wordmark">Loading workspaces...</p>
        </div>
      </div>
    );
  }

  return (
    <section aria-label="Workspace Selector" className="switcher-stage">
      <div className="switcher-container">
        <h1 className="switcher-title">Select workspace</h1>
        <div ref={gridRef} className="workspace-grid">
          {workspaces.map((ws, index) => (
            <WorkspaceCard
              key={ws.id}
              workspace={ws}
              index={index}
              isActive={ws.slug === activeSlug}
              isFocused={index === effectiveFocusedIndex}
              onSelect={onSelect}
              onFocusIndex={() => setFocusedIndex(index)}
            />
          ))}
        </div>
      </div>
    </section>
  );
}
