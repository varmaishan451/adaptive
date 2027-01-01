interface StatusBarProps {
  activeWorkspaceName: string;
}

export function StatusBar({ activeWorkspaceName }: StatusBarProps) {
  return (
    <footer className="status-bar">
      <span>↑↓ navigate · ↵ switch · 1–9 quick select</span>
      <span className="status-active-name">{activeWorkspaceName}</span>
    </footer>
  );
}
