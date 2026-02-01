import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { HistoryEntry } from "../types";
import { Card } from "../components/ui/card";
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  Cell
} from "recharts";
import { format } from "date-fns";

const HistoryPage = () => {
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [loading, setLoading] = useState(true);

  // Fetch history from backend
  const fetchHistory = async () => {
    try {
      const data = await invoke<HistoryEntry[]>("get_history", { limit: 100 });
      setHistory(data);
    } catch (error) {
      console.error("Failed to fetch history:", error);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    fetchHistory();
    // Auto-refresh every 5 seconds to keep stats live
    const interval = setInterval(fetchHistory, 5000);
    return () => clearInterval(interval);
  }, []);

  // Process data for charts
  const processStats = () => {
    const portCounts: Record<number, number> = {};
    history.forEach((entry) => {
      portCounts[entry.port] = (portCounts[entry.port] || 0) + 1;
    });

    return Object.entries(portCounts)
      .map(([port, count]) => ({ port: `Port ${port}`, count, rawPort: parseInt(port) }))
      .sort((a, b) => b.count - a.count)
      .slice(0, 5); // Top 5
  };

  const topPorts = processStats();
  const totalKilled = history.length;
  const mostActive = topPorts.length > 0 ? topPorts[0].rawPort : "-";

  if (loading && history.length === 0) {
    return (
        <div className="flex items-center justify-center h-full text-muted-foreground animate-pulse">
            Loading history...
        </div>
    );
  }

  return (
    <div className="space-y-6 animate-in fade-in duration-500">
      <div className="flex items-center justify-between">
        <h2 className="text-2xl font-bold tracking-tight text-foreground">
          Port Usage History
        </h2>
        <span className="text-xs text-muted-foreground">
          Auto-updating every 5s
        </span>
      </div>

      {/* Stats Cards */}
      <div className="grid gap-4 md:grid-cols-3">
        <Card className="p-6 bg-card/50 backdrop-blur border-border/50">
          <div className="text-sm font-medium text-muted-foreground">
            Total Processes Killed
          </div>
          <div className="mt-2 text-3xl font-bold text-primary">
            {totalKilled}
          </div>
        </Card>
        <Card className="p-6 bg-card/50 backdrop-blur border-border/50">
          <div className="text-sm font-medium text-muted-foreground">
            Most Active Port
          </div>
          <div className="mt-2 text-3xl font-bold text-destructive">
            {mostActive}
          </div>
        </Card>
        <Card className="p-6 bg-card/50 backdrop-blur border-border/50">
          <div className="text-sm font-medium text-muted-foreground">
            Recent Activity
          </div>
          <div className="mt-2 text-3xl font-bold text-blue-400">
            {history.length > 0 ? format(new Date(history[0].timestamp), "HH:mm") : "-"}
          </div>
        </Card>
      </div>

      <div className="grid gap-6 md:grid-cols-2">
        {/* Chart */}
        <Card className="p-6 bg-card/50 backdrop-blur border-border/50">
          <h3 className="mb-4 text-lg font-semibold">Top 5 Killed Ports</h3>
          <div className="h-[250px] w-full">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={topPorts}>
                <CartesianGrid strokeDasharray="3 3" stroke="rgba(255,255,255,0.1)" />
                <XAxis
                    dataKey="port"
                    stroke="var(--muted-foreground)"
                    fontSize={12}
                    tickLine={false}
                    axisLine={false}
                />
                <YAxis
                    stroke="var(--muted-foreground)"
                    fontSize={12}
                    tickLine={false}
                    axisLine={false}
                />
                <Tooltip
                    contentStyle={{ backgroundColor: 'var(--card)', borderColor: 'var(--border)' }}
                    itemStyle={{ color: 'var(--foreground)' }}
                    cursor={{fill: 'rgba(255,255,255,0.05)'}}
                />
                <Bar dataKey="count" radius={[4, 4, 0, 0]}>
                  {topPorts.map((_, index) => (
                    <Cell key={`cell-${index}`} fill={index === 0 ? "var(--destructive)" : "var(--primary)"} />
                  ))}
                </Bar>
              </BarChart>
            </ResponsiveContainer>
          </div>
        </Card>

        {/* Recent History Table */}
        <Card className="p-6 bg-card/50 backdrop-blur border-border/50 overflow-hidden">
          <h3 className="mb-4 text-lg font-semibold">Recent Kills</h3>
          <div className="relative overflow-x-auto">
            <table className="w-full text-sm text-left">
              <thead className="text-xs text-muted-foreground uppercase bg-secondary/50">
                <tr>
                  <th className="px-4 py-3 rounded-tl-lg">Time</th>
                  <th className="px-4 py-3">Process</th>
                  <th className="px-4 py-3">Port</th>
                  <th className="px-4 py-3 rounded-tr-lg">PID</th>
                </tr>
              </thead>
              <tbody>
                {history.slice(0, 7).map((entry) => (
                  <tr key={entry.id} className="border-b border-border/40 hover:bg-muted/50 transition-colors">
                    <td className="px-4 py-3 font-mono text-xs">
                        {format(new Date(entry.timestamp), "HH:mm:ss")}
                    </td>
                    <td className="px-4 py-3 font-medium text-foreground">
                        {entry.process_name}
                    </td>
                    <td className="px-4 py-3 text-destructive font-mono">
                        {entry.port}
                    </td>
                    <td className="px-4 py-3 text-muted-foreground font-mono">
                        {entry.pid}
                    </td>
                  </tr>
                ))}
                {history.length === 0 && (
                    <tr>
                        <td colSpan={4} className="px-4 py-8 text-center text-muted-foreground">
                            No history recorded yet
                        </td>
                    </tr>
                )}
              </tbody>
            </table>
          </div>
        </Card>
      </div>
    </div>
  );
};

export default HistoryPage;
