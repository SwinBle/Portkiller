import { Box, Play, Square, RotateCcw } from "lucide-react";
import type { ContainerInfo } from "../../types";
import { cn } from "../../lib/utils";

interface ContainerTableProps {
  containers: ContainerInfo[];
  hasPodman: boolean;
  onStart: (containerId: string) => void;
  onStop: (containerId: string) => void;
  onRestart: (containerId: string) => void;
}

export function ContainerTable({
  containers,
  hasPodman,
  onStart,
  onStop,
  onRestart,
}: ContainerTableProps) {
  if (!hasPodman) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center text-muted-foreground p-8">
        <div className="w-24 h-24 bg-white/5 rounded-full flex items-center justify-center mb-6">
          <Box size={48} className="opacity-50" />
        </div>
        <h3 className="text-xl font-medium text-white mb-2">Podman Not Found</h3>
        <p className="text-sm">Install Podman to manage containers</p>
      </div>
    );
  }

  if (containers.length === 0) {
    return (
      <div className="flex-1 flex flex-col items-center justify-center text-muted-foreground p-8">
        <div className="w-24 h-24 bg-white/5 rounded-full flex items-center justify-center mb-6">
          <Box size={48} className="opacity-50" />
        </div>
        <h3 className="text-xl font-medium text-white mb-2">No Containers</h3>
        <p className="text-sm">No Podman containers found</p>
      </div>
    );
  }

  return (
    <div className="flex-1 overflow-auto relative scrollbar-thin scrollbar-thumb-white/10">
      <table className="w-full border-collapse">
        <thead>
          <tr>
            <th className="px-4 py-3 text-left text-xs font-medium text-muted-foreground uppercase tracking-wider sticky top-0 bg-background/95 backdrop-blur-md z-10 border-b border-white/10">Name</th>
            <th className="px-4 py-3 text-left text-xs font-medium text-muted-foreground uppercase tracking-wider sticky top-0 bg-background/95 backdrop-blur-md z-10 border-b border-white/10">Image</th>
            <th className="px-4 py-3 text-left text-xs font-medium text-muted-foreground uppercase tracking-wider sticky top-0 bg-background/95 backdrop-blur-md z-10 border-b border-white/10">Status</th>
            <th className="px-4 py-3 text-left text-xs font-medium text-muted-foreground uppercase tracking-wider sticky top-0 bg-background/95 backdrop-blur-md z-10 border-b border-white/10">Ports</th>
            <th className="px-4 py-3 text-right sticky top-0 bg-background/95 backdrop-blur-md z-10 border-b border-white/10 w-32">Actions</th>
          </tr>
        </thead>
        <tbody>
          {containers.map((container) => {
            const isRunning = container.status.toLowerCase().includes("up");

            return (
              <tr key={container.id} className="group border-b border-white/5 hover:bg-white/5 transition-colors">
                <td className="px-4 py-3">
                  <div className="flex items-center gap-3">
                    <div className="p-2 rounded-lg bg-white/5 text-muted-foreground group-hover:text-white group-hover:bg-white/10 transition-colors">
                      <Box size={16} />
                    </div>
                    <span className="font-medium text-sm text-white/90">{container.name}</span>
                  </div>
                </td>
                <td className="px-4 py-3 text-xs font-mono text-muted-foreground">{container.image}</td>
                <td className="px-4 py-3">
                  <span className={cn(
                    "px-2 py-1 rounded text-xs font-medium border",
                    isRunning
                      ? "bg-emerald-500/10 text-emerald-500 border-emerald-500/20"
                      : "bg-slate-500/10 text-slate-400 border-slate-500/20"
                  )}>
                    {container.status}
                  </span>
                </td>
                <td className="px-4 py-3 text-xs font-mono text-muted-foreground">
                  {container.ports.join(", ") || "-"}
                </td>
                <td className="px-4 py-3 text-right">
                  <div className="flex items-center justify-end gap-1 opacity-0 group-hover:opacity-100 transition-all translate-x-4 group-hover:translate-x-0">
                    {isRunning ? (
                      <>
                        <button
                          className="p-2 rounded-lg hover:bg-white/10 transition-colors text-muted-foreground hover:text-white"
                          onClick={() => onRestart(container.id)}
                          title="Restart container"
                        >
                          <RotateCcw size={16} />
                        </button>
                        <button
                          className="p-2 rounded-lg hover:bg-rose-500/20 transition-colors text-muted-foreground hover:text-rose-500"
                          onClick={() => onStop(container.id)}
                          title="Stop container"
                        >
                          <Square size={16} />
                        </button>
                      </>
                    ) : (
                      <button
                        className="p-2 rounded-lg hover:bg-emerald-500/20 transition-colors text-muted-foreground hover:text-emerald-500"
                        onClick={() => onStart(container.id)}
                        title="Start container"
                      >
                        <Play size={16} />
                      </button>
                    )}
                  </div>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}
