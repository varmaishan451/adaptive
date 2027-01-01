import { open } from "@tauri-apps/plugin-dialog";
import { launchTarget } from "../../services/adaptiveApi";
import { WidgetFrame } from "./WidgetFrame";
import { useWidgetConfig } from "./useWidgetConfig";

interface DocEntry {
  id: string;
  name: string;
  path: string;
}

interface RecentDocsConfig {
  docs: DocEntry[];
}

const DEFAULT_CONFIG: RecentDocsConfig = {
  docs: [],
};

export function RecentDocsWidget({ workspaceWidgetId }: { workspaceWidgetId: number }) {
  const { config, saveConfig } = useWidgetConfig<RecentDocsConfig>(
    workspaceWidgetId,
    DEFAULT_CONFIG,
  );

  const handlePinDoc = async () => {
    const selected = await open({
      multiple: false,
      title: "Pin study document or note",
    });
    if (typeof selected === "string" && selected.length > 0) {
      const name = selected.split(/[\\/]/).pop() ?? selected;
      saveConfig((prev) => ({
        docs: [{ id: `${Date.now()}`, name, path: selected }, ...prev.docs],
      }));
    }
  };

  const handleRemove = (id: string) => {
    saveConfig((prev) => ({
      docs: prev.docs.filter((d) => d.id !== id),
    }));
  };

  return (
    <WidgetFrame
      workspaceWidgetId={workspaceWidgetId}
      title="Recent Docs"
      headerRight={
        <button
          type="button"
          className="widget-icon-btn"
          title="Pin document"
          onClick={() => void handlePinDoc()}
        >
          +
        </button>
      }
    >
      {config.docs.length === 0 ? (
        <div className="widget-empty">No pinned docs. Click + to pin a PDF, note, or file.</div>
      ) : (
        <div className="doc-list">
          {config.docs.map((doc) => (
            <div key={doc.id} className="doc-row">
              <button
                type="button"
                className="doc-open-btn"
                title={doc.path}
                onClick={() => void launchTarget(doc.path)}
              >
                {doc.name}
              </button>
              <button
                type="button"
                className="app-tile-remove"
                title="Unpin"
                onClick={() => handleRemove(doc.id)}
              >
                ×
              </button>
            </div>
          ))}
        </div>
      )}
    </WidgetFrame>
  );
}
