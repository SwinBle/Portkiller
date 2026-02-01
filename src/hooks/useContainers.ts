import { useState, useEffect, useCallback, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { ContainerInfo, KillResult } from "../types";

interface UseContainersOptions {
  autoRefresh?: boolean;
  refreshInterval?: number;
  onSuccess?: (message: string) => void;
  onError?: (message: string) => void;
}

export function useContainers(options: UseContainersOptions = {}) {
  const { autoRefresh = true, refreshInterval = 5, onSuccess, onError } = options;

  const [containers, setContainers] = useState<ContainerInfo[]>([]);
  const [hasPodman, setHasPodman] = useState(false);
  const [loading, setLoading] = useState(true);

  // Use refs to store callbacks to avoid dependency changes
  const callbacksRef = useRef({ onSuccess, onError });
  callbacksRef.current = { onSuccess, onError };

  // Check if Podman is installed
  const checkPodman = useCallback(async () => {
    try {
      const result = await invoke<boolean>("check_podman");
      setHasPodman(result);
      return result;
    } catch {
      setHasPodman(false);
      return false;
    }
  }, []);

  // Fetch containers from backend
  const fetchContainers = useCallback(async () => {
    try {
      const result = await invoke<ContainerInfo[]>("get_containers");
      setContainers(result);
    } catch (error) {
      console.error("Failed to fetch containers:", error);
    }
  }, []);

  // Initial load
  useEffect(() => {
    const load = async () => {
      setLoading(true);
      const podmanInstalled = await checkPodman();
      if (podmanInstalled) {
        await fetchContainers();
      }
      setLoading(false);
    };
    load();
  }, [checkPodman, fetchContainers]);

  // Auto-refresh
  useEffect(() => {
    if (!autoRefresh || !hasPodman) return;

    const interval = setInterval(() => {
      fetchContainers();
    }, refreshInterval * 1000);

    return () => clearInterval(interval);
  }, [fetchContainers, autoRefresh, refreshInterval, hasPodman]);

  // Container actions
  const startContainer = useCallback(
    async (containerId: string) => {
      try {
        const result = await invoke<KillResult>("start_container", { containerId });
        if (result.success) {
          callbacksRef.current.onSuccess?.(`Container started: ${result.message}`);
          await fetchContainers();
        } else {
          callbacksRef.current.onError?.(`Failed to start container: ${result.message}`);
        }
      } catch (error) {
        callbacksRef.current.onError?.(`Failed to start container: ${error}`);
      }
    },
    [fetchContainers]
  );

  const stopContainer = useCallback(
    async (containerId: string) => {
      try {
        const result = await invoke<KillResult>("stop_container", { containerId });
        if (result.success) {
          callbacksRef.current.onSuccess?.(`Container stopped: ${result.message}`);
          await fetchContainers();
        } else {
          callbacksRef.current.onError?.(`Failed to stop container: ${result.message}`);
        }
      } catch (error) {
        callbacksRef.current.onError?.(`Failed to stop container: ${error}`);
      }
    },
    [fetchContainers]
  );

  const restartContainer = useCallback(
    async (containerId: string) => {
      try {
        const result = await invoke<KillResult>("restart_container", { containerId });
        if (result.success) {
          callbacksRef.current.onSuccess?.(`Container restarted: ${result.message}`);
          await fetchContainers();
        } else {
          callbacksRef.current.onError?.(`Failed to restart container: ${result.message}`);
        }
      } catch (error) {
        callbacksRef.current.onError?.(`Failed to restart container: ${error}`);
      }
    },
    [fetchContainers]
  );

  return {
    containers,
    hasPodman,
    loading,
    fetchContainers,
    startContainer,
    stopContainer,
    restartContainer,
  };
}
