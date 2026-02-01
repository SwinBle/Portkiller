import { AlertTriangle, RefreshCw, Clock } from "lucide-react";

interface DangerCounts {
  total: number;
  critical: number;
  warning: number;
  caution: number;
}

interface StatusBarProps {
  dangerCounts: DangerCounts;
  autoRefresh: boolean;
  refreshInterval: number;
}

export function StatusBar({ dangerCounts, autoRefresh, refreshInterval }: StatusBarProps) {
  return (
    <footer className="h-8 flex items-center justify-between px-4 border-t border-border bg-card text-xs text-muted-foreground">
      <div className="flex items-center gap-4">
        {dangerCounts.total > 0 && (
          <div className="flex items-center gap-1.5">
            <AlertTriangle size={12} className="text-warning" />
            <span>{dangerCounts.total} risk{dangerCounts.total !== 1 ? 's' : ''}</span>
          </div>
        )}
      </div>

      <div className="flex items-center gap-4">
        {autoRefresh && (
          <div className="flex items-center gap-1.5">
            <RefreshCw size={10} className="text-success" />
            <span>Auto-refresh: {refreshInterval}s</span>
          </div>
        )}
        <div className="flex items-center gap-1.5">
          <Clock size={10} />
          <span>{new Date().toLocaleTimeString()}</span>
        </div>
      </div>
    </footer>
  );
}
