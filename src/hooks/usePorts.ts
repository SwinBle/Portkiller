import { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { PortInfo, KillResult } from "../types";

interface UsePortsOptions {
  autoRefresh?: boolean;
  refreshInterval?: number;
  onError?: (error: string) => void;
  onKillSuccess?: (message: string) => void;
  onKillError?: (message: string) => void;
}

export function usePorts(options: UsePortsOptions = {}) {
  const {
    autoRefresh = true,
    refreshInterval = 5,
    onError,
    onKillSuccess,
    onKillError,
  } = options;

  const [ports, setPorts] = useState<PortInfo[]>([]);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);

  // Use refs to store callbacks to avoid dependency changes
  const callbacksRef = useRef({ onError, onKillSuccess, onKillError });
  callbacksRef.current = { onError, onKillSuccess, onKillError };

  // Fetch ports from backend - stable reference, no dependencies on callbacks
  const fetchPorts = useCallback(async () => {
    try {
      const result = await invoke<PortInfo[]>("get_ports");
      setPorts(result);
    } catch (error) {
      console.error("Failed to fetch ports:", error);
      callbacksRef.current.onError?.("Failed to scan ports. Please check if the application has proper permissions.");
    }
  }, []);

  // Initial load
  useEffect(() => {
    const load = async () => {
      setLoading(true);
      await fetchPorts();
      setLoading(false);
    };
    load();
  }, [fetchPorts]);

  // Auto-refresh
  useEffect(() => {
    if (!autoRefresh) return;

    const interval = setInterval(() => {
      fetchPorts();
    }, refreshInterval * 1000);

    return () => clearInterval(interval);
  }, [fetchPorts, autoRefresh, refreshInterval]);

  // Manual refresh
  const refresh = useCallback(async () => {
    setRefreshing(true);
    await fetchPorts();
    setRefreshing(false);
  }, [fetchPorts]);

  // Kill process
  const killProcess = useCallback(
    async (pid: number, processName: string) => {
      try {
        const result = await invoke<KillResult>("kill_process", { pid });
        if (result.success) {
          callbacksRef.current.onKillSuccess?.(`${processName} (PID: ${pid}) has been successfully killed.`);
          await fetchPorts();
          return true;
        } else {
          // Parse and show better error messages
          let errorMsg = result.message;
          if (result.message.includes("Access denied")) {
            errorMsg = "Insufficient permissions. Try running KillerPort as Administrator.";
          } else if (result.message.includes("not found")) {
            errorMsg = "The process has already terminated or doesn't exist.";
          }
          callbacksRef.current.onKillError?.(errorMsg);
          return false;
        }
      } catch (error) {
        callbacksRef.current.onKillError?.(`An unexpected error occurred: ${error}`);
        return false;
      }
    },
    [fetchPorts]
  );

  // Calculate danger counts
  const dangerCounts = {
    critical: ports.filter((p) => p.danger_level === 3).length,
    warning: ports.filter((p) => p.danger_level === 2).length,
    caution: ports.filter((p) => p.danger_level === 1).length,
    safe: ports.filter((p) => p.danger_level === 0).length,
    total: ports.filter((p) => p.is_dangerous).length,
    protected: ports.filter((p) => p.is_protected).length,
  };

  // Calculate security score
  const securityScore = (() => {
    if (ports.length === 0) return 100;
    const dangerousWeight =
      dangerCounts.critical * 30 +
      dangerCounts.warning * 15 +
      dangerCounts.caution * 5;
    return Math.max(0, 100 - dangerousWeight);
  })();

  const securityLevel: "good" | "moderate" | "poor" =
    securityScore >= 80 ? "good" : securityScore >= 50 ? "moderate" : "poor";

  return {
    ports,
    loading,
    refreshing,
    refresh,
    fetchPorts,
    killProcess,
    dangerCounts,
    securityScore,
    securityLevel,
  };
}
