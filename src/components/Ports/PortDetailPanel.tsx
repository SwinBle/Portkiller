import {
  X,
  Skull,
  Shield,
  Folder,
  Terminal,
  Copy,
  Check,
  Globe,
  BrainCircuit
} from "lucide-react";
import { useState } from "react";
import { motion } from "framer-motion";
import type { PortInfo } from "../../types";
import { getDangerLabel, getDangerIcon } from "../../utils/portUtils";
import { cn } from "../../lib/utils";
import { Button } from "../ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "../ui/card";
import { getPortKnowledge } from "../../data/knownPorts";
import { Badge } from "../ui/badge";
import { analyzePortHealth } from "../../utils/healthCheck";
import { Activity } from "lucide-react"; // Import Activity icon
import { AIAnalyzer } from "../Scanner/AIAnalyzer";

interface PortDetailPanelProps {
  port: PortInfo;
  onClose: () => void;
  onKillProcess: (pid: number, processName: string) => void;
}

export function PortDetailPanel({
  port,
  onClose,
  onKillProcess,
}: PortDetailPanelProps) {
  const DangerIcon = getDangerIcon(port.danger_level);
  const [copied, setCopied] = useState<string | null>(null);
  const portKnowledge = getPortKnowledge(port.port);

  const copyToClipboard = (text: string, field: string) => {
    navigator.clipboard.writeText(text);
    setCopied(field);
    setTimeout(() => setCopied(null), 2000);
  };

  return (
    <motion.aside
      initial={{ x: "100%", opacity: 0 }}
      animate={{ x: 0, opacity: 1 }}
      exit={{ x: "100%", opacity: 0 }}
      transition={{ type: "spring", stiffness: 300, damping: 30 }}
      className="w-[380px] h-full border-l border-border bg-card flex flex-col"
    >
      {/* Header */}
      <div className="flex items-center justify-between p-4 border-b border-border">
        <div className="flex items-center gap-3">
          <span className="text-2xl font-mono font-bold text-foreground">{port.port}</span>
          <Badge variant="outline" className="uppercase text-xs">{port.protocol}</Badge>
        </div>
        <Button variant="ghost" size="icon" onClick={onClose}>
          <X size={16} />
        </Button>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        {/* AI Analysis */}
        <AIAnalyzer port={port} />

        {/* Process Info */}
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium flex items-center gap-2">
              <Terminal size={14} />
              Process
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-2 text-sm">
            <div className="flex justify-between">
              <span className="text-muted-foreground">Name</span>
              <span className="font-medium">{port.process_name}</span>
            </div>
            <div className="flex justify-between">
              <span className="text-muted-foreground">PID</span>
              <span className="font-mono">{port.pid}</span>
            </div>
            <div className="flex justify-between">
              <span className="text-muted-foreground">User</span>
              <span>{port.user}</span>
            </div>
            {port.start_time && (
              <div className="flex justify-between">
                <span className="text-muted-foreground">Started</span>
                <span>{port.start_time}</span>
              </div>
            )}
            {port.cpu_usage !== undefined && port.cpu_usage !== null && (
              <div className="flex justify-between">
                <span className="text-muted-foreground">CPU</span>
                <span className={cn(port.cpu_usage > 10 && "text-warning")}>
                  {port.cpu_usage.toFixed(1)}%
                </span>
              </div>
            )}
            {port.memory_usage && (
              <div className="flex justify-between">
                <span className="text-muted-foreground">Memory</span>
                <span>{port.memory_usage}</span>
              </div>
            )}
          </CardContent>
        </Card>

        {/* Process Info */}
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium flex items-center gap-2">
              <Terminal size={14} />
              Process
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-2 text-sm">
             {/* ... existing content ... */}
             {/* I need to view the file to preserve content accurately, actually I should have viewed it first locally or been careful.
                 Since I am replacing lines 65-107 roughly (Process Info Card), I must keep its content.
                 Wait, I should insert the NEW card separately to avoid mistakes.
                 Let's insert AFTER the Process Info card.
             */}
          </CardContent>
        </Card>

        {/* Health Analysis (New Feature) */}
        {(() => {
            const health = analyzePortHealth(port);
            if (health.status === 'healthy') return null; // Only show if interesting/warning

            return (
              <Card className={cn(
                  "border",
                  health.status === 'critical' ? "border-destructive/60 bg-destructive/10" : "border-warning/60 bg-warning/10"
              )}>
                <CardHeader className="pb-2">
                   <CardTitle className="text-sm font-medium flex items-center gap-2">
                      <Activity size={14} className={health.status === 'critical' ? "text-destructive" : "text-warning"} />
                      <span>Anomaly Check: {health.score}% Health</span>
                   </CardTitle>
                </CardHeader>
                <CardContent className="space-y-2">
                   {health.issues.map((issue, idx) => (
                       <div key={idx} className="flex items-start gap-2 text-xs">
                          <span className={cn(
                              "px-1.5 py-0.5 rounded uppercase font-bold text-[10px]",
                              issue.severity === 'critical' ? "bg-destructive text-destructive-foreground" :
                              issue.severity === 'high' ? "bg-orange-500 text-white" :
                              issue.severity === 'medium' ? "bg-warning text-warning-foreground" : "bg-muted text-foreground"
                          )}>
                              {issue.severity}
                          </span>
                          <span className="opacity-90">{issue.message}</span>
                       </div>
                   ))}
                </CardContent>
              </Card>
            );
        })()}

        {/* Smart Context (AI Analysis) */}
        {portKnowledge && (
          <Card className="border-indigo-500/30 bg-indigo-500/5">
             <CardHeader className="pb-2">
              <CardTitle className="text-sm font-medium flex items-center gap-2 text-indigo-400">
                <BrainCircuit size={14} />
                Smart Analysis
              </CardTitle>
            </CardHeader>
            <CardContent className="space-y-1 text-sm">
               <div className="flex justify-between font-medium">
                  <span>{portKnowledge.service}</span>
               </div>
               <p className="text-muted-foreground text-xs leading-relaxed">
                 {portKnowledge.description}
               </p>
            </CardContent>
          </Card>
        )}

        {/* Connection Info */}
        <Card>
          <CardHeader className="pb-2">
            <CardTitle className="text-sm font-medium flex items-center gap-2">
              <Globe size={14} />
              Connection
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-2 text-sm">
            <div className="flex justify-between">
              <span className="text-muted-foreground">Address</span>
              <span className="font-mono">{port.address}</span>
            </div>
            <div className="flex justify-between">
              <span className="text-muted-foreground">State</span>
              <span>{port.state}</span>
            </div>
            <div className="flex justify-between">
              <span className="text-muted-foreground">Type</span>
              <Badge variant="secondary" className="capitalize">{port.process_type}</Badge>
            </div>
          </CardContent>
        </Card>

        {/* Risk Level */}
        {port.danger_level > 0 && (
          <Card className={cn(
            "border",
            port.danger_level === 3 ? "border-destructive/50 bg-destructive/5" :
            port.danger_level === 2 ? "border-warning/50 bg-warning/5" : ""
          )}>
            <CardHeader className="pb-2">
              <CardTitle className="text-sm font-medium flex items-center gap-2">
                <DangerIcon size={14} />
                Risk: {getDangerLabel(port.danger_level)}
              </CardTitle>
            </CardHeader>
            <CardContent>
              <p className="text-sm text-muted-foreground">
                {port.danger_description || port.security_recommendation || "Consider reviewing this port."}
              </p>
            </CardContent>
          </Card>
        )}

        {/* Path Info */}
        {port.process_path && (
          <Card>
            <CardHeader className="pb-2">
              <CardTitle className="text-sm font-medium flex items-center gap-2">
                <Folder size={14} />
                Executable
              </CardTitle>
            </CardHeader>
            <CardContent>
              <div className="flex items-start gap-2">
                <code className="flex-1 text-xs bg-muted p-2 rounded break-all">
                  {port.process_path}
                </code>
                <Button
                  variant="ghost"
                  size="icon"
                  className="h-7 w-7 shrink-0"
                  onClick={() => copyToClipboard(port.process_path!, 'path')}
                >
                  {copied === 'path' ? <Check size={12} /> : <Copy size={12} />}
                </Button>
              </div>
            </CardContent>
          </Card>
        )}

        {/* Command Line */}
        {port.command_line && (
          <Card>
            <CardHeader className="pb-2">
              <CardTitle className="text-sm font-medium flex items-center gap-2">
                <Terminal size={14} />
                Command Line
              </CardTitle>
            </CardHeader>
            <CardContent>
              <div className="flex items-start gap-2">
                <code className="flex-1 text-xs bg-muted p-2 rounded break-all whitespace-pre-wrap">
                  {port.command_line}
                </code>
                <Button
                  variant="ghost"
                  size="icon"
                  className="h-7 w-7 shrink-0"
                  onClick={() => copyToClipboard(port.command_line!, 'cmd')}
                >
                  {copied === 'cmd' ? <Check size={12} /> : <Copy size={12} />}
                </Button>
              </div>
            </CardContent>
          </Card>
        )}
      </div>

      {/* Footer Actions */}
      <div className="p-4 border-t border-border">
        {port.is_protected ? (
          <div className="flex items-center justify-center gap-2 py-2 text-muted-foreground">
            <Shield size={14} />
            <span className="text-sm">Protected System Process</span>
          </div>
        ) : (
          <Button
            variant="destructive"
            className="w-full"
            onClick={() => onKillProcess(port.pid, port.process_name)}
          >
            <Skull size={16} className="mr-2" />
            Kill Process
          </Button>
        )}
      </div>
    </motion.aside>
  );
}
