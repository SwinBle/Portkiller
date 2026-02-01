import {
  Code,
  Monitor,
  Database,
  Globe,
  Box,
  Server,
  ShieldX,
  ShieldAlert,
  Shield,
  ShieldCheck,
} from "lucide-react";
import type { PortInfo } from "../types";

/**
 * Get CSS class for process type styling
 */
export function getTypeClass(type: string): string {
  switch (type.toLowerCase()) {
    case "development":
      return "development";
    case "system":
      return "system";
    case "database":
      return "database";
    case "web server":
      return "webserver";
    case "container":
      return "container";
    default:
      return "other";
  }
}

/**
 * Get icon component for process type
 */
export function getTypeIcon(type: string) {
  switch (type.toLowerCase()) {
    case "development":
      return Code;
    case "system":
      return Monitor;
    case "database":
      return Database;
    case "web server":
      return Globe;
    case "container":
      return Box;
    default:
      return Server;
  }
}

/**
 * Get CSS class for danger level styling
 */
export function getDangerClass(level: number): string {
  switch (level) {
    case 3:
      return "critical";
    case 2:
      return "warning";
    case 1:
      return "caution";
    default:
      return "safe";
  }
}

/**
 * Get label for danger level
 */
export function getDangerLabel(level: number): string {
  switch (level) {
    case 3:
      return "Critical";
    case 2:
      return "Warning";
    case 1:
      return "Caution";
    default:
      return "Safe";
  }
}

/**
 * Get icon component for danger level
 */
export function getDangerIcon(level: number) {
  switch (level) {
    case 3:
      return ShieldX;
    case 2:
      return ShieldAlert;
    case 1:
      return Shield;
    default:
      return ShieldCheck;
  }
}

/**
 * Get row CSS classes based on port properties
 */
export function getRowClass(port: PortInfo, isSelected: boolean): string {
  const classes: string[] = [];
  if (isSelected) classes.push("selected");
  if (port.danger_level === 3) classes.push("dangerous");
  else if (port.danger_level === 2) classes.push("warning-level");
  return classes.join(" ");
}

/**
 * Count ports by process type
 */
export function countByType(ports: PortInfo[]): Record<string, number> {
  return ports.reduce((acc, port) => {
    const type = port.process_type;
    acc[type] = (acc[type] || 0) + 1;
    return acc;
  }, {} as Record<string, number>);
}

/**
 * Sort ports by specified column and direction
 */
export function sortPorts(
  ports: PortInfo[],
  sortBy: "port" | "process" | "pid" | "type" | "danger",
  sortDir: "asc" | "desc"
): PortInfo[] {
  return [...ports].sort((a, b) => {
    let comparison = 0;
    switch (sortBy) {
      case "port":
        comparison = a.port - b.port;
        break;
      case "process":
        comparison = a.process_name.localeCompare(b.process_name);
        break;
      case "pid":
        comparison = a.pid - b.pid;
        break;
      case "type":
        comparison = a.process_type.localeCompare(b.process_type);
        break;
      case "danger":
        comparison = b.danger_level - a.danger_level;
        break;
    }
    return sortDir === "asc" ? comparison : -comparison;
  });
}

/**
 * Filter ports based on search criteria
 */
export interface PortFilterOptions {
  search?: string;
  category?: "all" | "favorites" | "watched" | "dangerous";
  processTypeFilter?: string | null;
  portRangeMin?: number | null;
  portRangeMax?: number | null;
  favorites?: number[];
  watched?: number[];
}

export function filterPorts(
  ports: PortInfo[],
  options: PortFilterOptions
): PortInfo[] {
  return ports.filter((port) => {
    // Search filter
    if (options.search) {
      const searchLower = options.search.toLowerCase();
      if (
        !port.port.toString().includes(options.search) &&
        !port.process_name.toLowerCase().includes(searchLower) &&
        !port.pid.toString().includes(options.search)
      ) {
        return false;
      }
    }

    // Category filter
    if (options.category === "favorites" && !options.favorites?.includes(port.port)) {
      return false;
    }
    if (options.category === "watched" && !options.watched?.includes(port.port)) {
      return false;
    }
    if (options.category === "dangerous" && !port.is_dangerous) {
      return false;
    }

    // Process type filter
    if (options.processTypeFilter && port.process_type !== options.processTypeFilter) {
      return false;
    }

    // Port range filter
    if (options.portRangeMin && port.port < options.portRangeMin) {
      return false;
    }
    if (options.portRangeMax && port.port > options.portRangeMax) {
      return false;
    }

    return true;
  });
}
