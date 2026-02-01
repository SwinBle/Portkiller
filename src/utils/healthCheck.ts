import { PortInfo } from "../types";

export interface HealthIssue {
  severity: "low" | "medium" | "high" | "critical";
  message: string;
  code: string;
}

export interface HealthReport {
  score: number; // 0-100, 100 is perfect
  issues: HealthIssue[];
  status: "healthy" | "warning" | "critical";
}

export function analyzePortHealth(port: PortInfo): HealthReport {
  const issues: HealthIssue[] = [];
  let score = 100;

  // 1. CPU Usage Check
  if (port.cpu_usage && port.cpu_usage > 80) {
    issues.push({
      severity: "critical",
      message: `Extremely High CPU Usage (${port.cpu_usage.toFixed(1)}%)`,
      code: "CPU_CRITICAL"
    });
    score -= 40;
  } else if (port.cpu_usage && port.cpu_usage > 50) {
    issues.push({
      severity: "medium",
      message: `High CPU Usage (${port.cpu_usage.toFixed(1)}%)`,
      code: "CPU_HIGH"
    });
    score -= 20;
  }

  // 2. Memory Usage Check (Heuristic string parsing "150 MB" -> number)
  // This is a naive check, can be improved if backend sends raw bytes
  if (port.memory_usage) {
      const memStr = port.memory_usage.toLowerCase();
      if (memStr.includes("gb")) {
           // Basic heuristic: > 1GB might be heavy for simple services
           issues.push({
               severity: "low",
               message: "High Memory Consumption (>1GB)",
               code: "MEM_HIGH"
           });
           score -= 10;
      }
  }

  // 3. Danger Level Integration
  if (port.danger_level === 3) {
      issues.push({
          severity: "critical",
          message: "Known Dangerous Port/Service",
          code: "DANGER_CRITICAL"
      });
      score -= 50;
  } else if (port.danger_level === 2) {
      issues.push({
          severity: "high",
          message: "Potential Security Risk",
          code: "DANGER_HIGH"
      });
      score -= 30;
  }

  // 4. Suspicious Process Names (Basic)
  const suspiciousNames = ["cmd.exe", "powershell.exe", "netcat", "nc", "ncat"];
  // If a common shell is listening on a public port, it's suspicious
  if (suspiciousNames.includes(port.process_name.toLowerCase())) {
       // Only if not localhost (simplified assumption for now)
       if (port.address !== "127.0.0.1" && port.address !== "::1") {
           issues.push({
               severity: "high",
               message: "Shell Process Listening on Network",
               code: "SHELL_LISTENER"
           });
           score -= 40;
       }
  }

  // Normalize Score
  score = Math.max(0, score);

  let status: HealthReport["status"] = "healthy";
  if (score < 50) status = "critical";
  else if (score < 80) status = "warning";

  return { score, issues, status };
}
