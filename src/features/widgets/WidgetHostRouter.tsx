import { ClockWidget } from "./ClockWidget";
import { GreetingsWidget } from "./GreetingsWidget";
import { LauncherWidget } from "./LauncherWidget";

interface WidgetRouteProps {
  hash: string;
}

export function WidgetHostRouter({ hash }: WidgetRouteProps) {
  if (hash === "#launcher") {
    return <LauncherWidget />;
  }

  const [pathPart, queryPart = ""] = hash.slice(1).split("?");
  const params = new URLSearchParams(queryPart);
  const workspaceWidgetId = Number(params.get("workspaceWidgetId") ?? "0");
  const workspaceSlug = params.get("workspace") ?? "productivity";

  if (pathPart === "widget/clock") {
    return <ClockWidget workspaceWidgetId={workspaceWidgetId} />;
  }

  if (pathPart === "widget/greetings") {
    return (
      <GreetingsWidget
        workspaceWidgetId={workspaceWidgetId}
        workspaceSlug={workspaceSlug}
      />
    );
  }

  return null;
}
