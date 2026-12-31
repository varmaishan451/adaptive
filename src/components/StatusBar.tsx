import type { AppStatus } from "../types/workspace";

interface StatusBarProps {
  activeWorkspaceName: string;
  status: AppStatus | null;
}

export function StatusBar({ activeWorkspaceName, status }: StatusBarProps) {
  return (
    <footer className="status-bar">
      <div className="status-left">
        <span>
          Active workspace: <strong>{activeWorkspaceName}</strong>
        </span>
      </div>
      <div className="status-right">
        <span className="status-mono">Windows</span>
        <span className="status-mono">v{status?.appVersion ?? "0.1.0"}</span>
      </div>
    </footer>
  );
}
