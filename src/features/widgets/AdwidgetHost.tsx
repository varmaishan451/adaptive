import { useEffect, useRef, useState } from "react";
import { getAdwidgetEntry, getWidgetConfig } from "../../services/adaptiveApi";
import { WidgetFrame } from "./WidgetFrame";

interface AdwidgetHostProps {
  workspaceWidgetId: number;
  widgetId: number;
  workspaceSlug: string;
}

export function AdwidgetHost({
  workspaceWidgetId,
  widgetId,
  workspaceSlug,
}: AdwidgetHostProps) {
  const [srcDoc, setSrcDoc] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [configJson, setConfigJson] = useState<string>("{}");
  const iframeRef = useRef<HTMLIFrameElement | null>(null);

  useEffect(() => {
    let mounted = true;
    Promise.all([
      getAdwidgetEntry(widgetId),
      workspaceWidgetId > 0 ? getWidgetConfig(workspaceWidgetId) : Promise.resolve("{}"),
    ])
      .then(([html, cfg]) => {
        if (!mounted) return;
        const guardScript =
          "<script>window.addEventListener('contextmenu',function(e){if(!e.target||!e.target.closest||!e.target.closest('input,textarea'))e.preventDefault();});</script>";
        setSrcDoc(`${guardScript}${html}`);
        setConfigJson(cfg);
      })
      .catch((err) => {
        if (!mounted) return;
        setError(err instanceof Error ? err.message : String(err));
      });

    return () => {
      mounted = false;
    };
  }, [widgetId, workspaceWidgetId]);

  const handleIframeLoad = () => {
    iframeRef.current?.contentWindow?.postMessage(
      {
        type: "adaptive:context",
        workspace: workspaceSlug,
        workspaceWidgetId,
        config: (() => {
          try {
            return JSON.parse(configJson) as unknown;
          } catch {
            return {};
          }
        })(),
      },
      "*",
    );
  };

  return (
    <WidgetFrame workspaceWidgetId={workspaceWidgetId} title="Widget">
      {error ? (
        <div className="widget-empty">{error}</div>
      ) : srcDoc === null ? (
        <div className="widget-empty">Loading widget...</div>
      ) : (
        <iframe
          ref={iframeRef}
          title={`adwidget-${widgetId}`}
          className="adwidget-iframe"
          sandbox="allow-scripts"
          srcDoc={srcDoc}
          onLoad={handleIframeLoad}
        />
      )}
    </WidgetFrame>
  );
}
