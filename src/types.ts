// Type definitions for KillerPort

export interface PortInfo {
  port: number;
  pid: number;
  process_name: string;
  process_type: string;
  address: string;
  user: string;
  protocol: string;
  state: string;
  is_container: boolean;
  container_id?: string;
  container_name?: string;
  is_dangerous: boolean;
  danger_level: number; // 0 = safe, 1 = caution, 2 = warning, 3 = critical
  danger_description?: string;
  is_protected: boolean;
  security_recommendation?: string;
  // Extended fields
  process_path?: string;
  command_line?: string;
  start_time?: string;
  memory_usage?: string;
  cpu_usage?: number;
  parent_pid?: number;
  parent_name?: string;
  common_port_description?: string;
}

export interface ContainerInfo {
  id: string;
  name: string;
  image: string;
  status: string;
  ports: string[];
}

export interface KillResult {
  success: boolean;
  message: string;
}

export interface HistoryEntry {
  id: number;
  pid: number;
  process_name: string;
  port: number;
  action: string;
  timestamp: string;
}

export type ProcessType =
  | "Development"
  | "System"
  | "Database"
  | "Web Server"
  | "Container"
  | "Other";

export type Category =
  | "all"
  | "favorites"
  | "watched"
  | "dangerous";

export type Tab = "ports" | "containers" | "dashboard";

export type DangerLevel = 0 | 1 | 2 | 3;

export const DANGER_LEVEL_LABELS: Record<DangerLevel, string> = {
  0: "Safe",
  1: "Caution",
  2: "Warning",
  3: "Critical",
};

export const DANGER_LEVEL_COLORS: Record<DangerLevel, string> = {
  0: "var(--accent-green)",
  1: "var(--accent-yellow)",
  2: "var(--accent-orange)",
  3: "var(--accent-red)",
};
