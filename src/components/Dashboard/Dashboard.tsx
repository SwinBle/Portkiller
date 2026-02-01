import { useMemo } from "react";
import {
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  ResponsiveContainer,
  PieChart,
  Pie,
  Cell
} from "recharts";
import type { PortInfo } from "../../types";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";
import { Activity, Cpu, Database, Shield } from "lucide-react";
import { NetworkGraph } from "./NetworkGraph";

interface DashboardProps {
  ports: PortInfo[];
}

const COLORS = {
  system: "#3b82f6", // blue-500
  web: "#10b981",    // emerald-500
  db: "#f59e0b",     // amber-500
  dev: "#8b5cf6",    // violet-500
  other: "#9ca3af",  // gray-400
};

export function Dashboard({ ports }: DashboardProps) {
  // Stats Calculation
  const stats = useMemo(() => {
    const totalPorts = ports.length;

    // Sort by CPU
    const topCpu = [...ports]
      .filter(p => p.cpu_usage !== undefined)
      .sort((a, b) => (b.cpu_usage || 0) - (a.cpu_usage || 0))
      .slice(0, 5)
      .map(p => ({
        name: p.process_name,
        value: p.cpu_usage || 0,
        pid: p.pid
      }));

    // Sort by Memory (Simple parse for now: "123 MB")
    const topMem = [...ports]
      .filter(p => p.memory_usage)
      .map(p => {
        const memStr = p.memory_usage || "0 MB";
        const val = parseFloat(memStr.split(" ")[0]);
        return {
          name: p.process_name,
          value: val,
          display: memStr,
          pid: p.pid
        };
      })
      .sort((a, b) => b.value - a.value)
      .slice(0, 5);

    // Process Types
    const typeCount = ports.reduce((acc, p) => {
      const type = p.process_type || "Other";
      acc[type] = (acc[type] || 0) + 1;
      return acc;
    }, {} as Record<string, number>);

    const typeData = Object.entries(typeCount).map(([name, value]) => ({
      name,
      value
    }));

    return { totalPorts, topCpu, topMem, typeData };
  }, [ports]);

  return (
    <div className="flex-1 overflow-y-auto p-6 space-y-6">
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
        <StatsCard title="Active Ports" value={stats.totalPorts} icon={Activity} />
        <StatsCard title="Top CPU Process" value={stats.topCpu[0]?.name || "N/A"} subValue={`${stats.topCpu[0]?.value.toFixed(1)}%`} icon={Cpu} />
        <StatsCard title="Top Mem Process" value={stats.topMem[0]?.name || "N/A"} subValue={stats.topMem[0]?.display} icon={Database} />
        <StatsCard title="System Health" value="Good" icon={Shield} className="text-green-500" />
      </div>

      {/* Network Graph */}
      <div className="h-[400px] mb-6">
         <Card className="h-full flex flex-col overflow-hidden bg-background/50 border-primary/20">
             <CardHeader className="py-3 px-4 border-b border-border/50 bg-muted/20">
                <CardTitle className="text-sm font-medium flex items-center gap-2">
                    <Activity size={14} className="text-primary" />
                    Network Visualizer
                </CardTitle>
             </CardHeader>
             <CardContent className="flex-1 p-0 relative">
                 <NetworkGraph ports={ports} />
             </CardContent>
         </Card>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6 h-[400px]">
        {/* CPU Chart */}
        <Card className="flex flex-col">
          <CardHeader>
            <CardTitle className="text-sm font-medium">Top CPU Consumers</CardTitle>
          </CardHeader>
          <CardContent className="flex-1 min-h-0">
            <ResponsiveContainer width="100%" height="100%">
              <BarChart data={stats.topCpu} layout="vertical" margin={{ left: 20 }}>
                <CartesianGrid strokeDasharray="3 3" opacity={0.1} />
                <XAxis type="number" hide />
                <YAxis dataKey="name" type="category" width={100} tick={{ fontSize: 12 }} />
                <Tooltip
                  contentStyle={{ backgroundColor: "#1f2937", borderColor: "#374151" }}
                  formatter={(val: any) => [`${Number(val).toFixed(1)}%`, "CPU"]}
                />
                <Bar dataKey="value" fill="#ef4444" radius={[0, 4, 4, 0]} barSize={20} />
              </BarChart>
            </ResponsiveContainer>
          </CardContent>
        </Card>

        {/* Process Types */}
        <Card className="flex flex-col">
          <CardHeader>
            <CardTitle className="text-sm font-medium">Process Distribution</CardTitle>
          </CardHeader>
          <CardContent className="flex-1 min-h-0">
             <ResponsiveContainer width="100%" height="100%">
              <PieChart>
                <Pie
                  data={stats.typeData}
                  cx="50%"
                  cy="50%"
                  innerRadius={60}
                  outerRadius={80}
                  paddingAngle={5}
                  dataKey="value"
                >
                  {stats.typeData.map((_entry, index) => (
                    <Cell key={`cell-${index}`} fill={Object.values(COLORS)[index % Object.keys(COLORS).length]} />
                  ))}
                </Pie>
                <Tooltip contentStyle={{ backgroundColor: "#1f2937", borderColor: "#374151" }} />
              </PieChart>
            </ResponsiveContainer>
          </CardContent>
        </Card>
      </div>

       <div className="grid grid-cols-1 gap-6 h-[300px]">
        {/* Memory Chart */}
        <Card className="flex flex-col">
          <CardHeader>
            <CardTitle className="text-sm font-medium">Top Memory Consumers</CardTitle>
          </CardHeader>
          <CardContent className="flex-1 min-h-0">
             <ResponsiveContainer width="100%" height="100%">
              <BarChart data={stats.topMem}>
                <CartesianGrid strokeDasharray="3 3" opacity={0.1} />
                <XAxis dataKey="name" tick={{ fontSize: 12 }} />
                <YAxis hide />
                <Tooltip
                   contentStyle={{ backgroundColor: "#1f2937", borderColor: "#374151" }}
                   formatter={(_val: any, _name: any, props: any) => [props.payload.display, "Memory"]}
                />
                <Bar dataKey="value" fill="#3b82f6" radius={[4, 4, 0, 0]} barSize={30} />
              </BarChart>
            </ResponsiveContainer>
          </CardContent>
        </Card>
       </div>
    </div>
  );
}

function StatsCard({ title, value, subValue, icon: Icon, className }: any) {
  return (
    <Card>
      <CardContent className="p-6 flex items-center justify-between space-y-0">
        <div className="space-y-1">
          <p className="text-xs font-medium text-muted-foreground">{title}</p>
          <div className="flex items-baseline gap-2">
             <h2 className={`text-2xl font-bold ${className}`}>{value}</h2>
             {subValue && <span className="text-xs text-muted-foreground">{subValue}</span>}
          </div>
        </div>
        <div className="p-2 bg-muted rounded-full opacity-70">
          <Icon size={20} />
        </div>
      </CardContent>
    </Card>
  )
}
