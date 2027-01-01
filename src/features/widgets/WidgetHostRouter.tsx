import { AchievementsWidget } from "./AchievementsWidget";
import { AdwidgetHost } from "./AdwidgetHost";
import { AppsWidget } from "./AppsWidget";
import { ClockWidget } from "./ClockWidget";
import { ControllersWidget } from "./ControllersWidget";
import { ExamTimerWidget } from "./ExamTimerWidget";
import { EyeReminderWidget } from "./EyeReminderWidget";
import { GamesWidget } from "./GamesWidget";
import { GreetingsWidget } from "./GreetingsWidget";
import { LauncherWidget } from "./LauncherWidget";
import { PomodoroWidget } from "./PomodoroWidget";
import { RecentDocsWidget } from "./RecentDocsWidget";
import { StopwatchWidget } from "./StopwatchWidget";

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
  const widgetId = Number(params.get("widgetId") ?? "0");
  const workspaceSlug = params.get("workspace") ?? "productivity";

  switch (pathPart) {
    case "widget/clock":
      return <ClockWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/greetings":
      return (
        <GreetingsWidget
          workspaceWidgetId={workspaceWidgetId}
          workspaceSlug={workspaceSlug}
        />
      );
    case "widget/apps":
      return <AppsWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/pomodoro":
      return <PomodoroWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/eye_reminder":
      return <EyeReminderWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/exam_timer":
      return <ExamTimerWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/stopwatch":
      return <StopwatchWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/recent_docs":
      return <RecentDocsWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/games":
      return <GamesWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/achievements":
      return <AchievementsWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/controllers":
      return <ControllersWidget workspaceWidgetId={workspaceWidgetId} />;
    case "widget/adwidget":
      return (
        <AdwidgetHost
          workspaceWidgetId={workspaceWidgetId}
          widgetId={widgetId}
          workspaceSlug={workspaceSlug}
        />
      );
    default:
      return null;
  }
}
