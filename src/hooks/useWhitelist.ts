import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";

export function useWhitelist() {
  const [whitelist, setWhitelist] = useState<number[]>([]);

  // Load from backend on mount
  useEffect(() => {
    fetchWhitelist();
  }, []);

  const fetchWhitelist = async () => {
    try {
      const data = await invoke<number[]>("get_whitelist");
      setWhitelist(data);
    } catch (error) {
      console.error("Failed to fetch whitelist:", error);
    }
  };

  const toggleWhitelist = useCallback(async (port: number) => {
    try {
      // Optimistic update
      setWhitelist((prev) => {
        if (prev.includes(port)) return prev.filter(p => p !== port);
        return [...prev, port];
      });

      await invoke("toggle_whitelist", { port });
      // Re-fetch to ensure sync (optional)
      // fetchWhitelist();
    } catch (error) {
      console.error("Failed to toggle whitelist:", error);
      // Revert if failed
      fetchWhitelist();
    }
  }, []);

  const isWhitelisted = useCallback((port: number) => whitelist.includes(port), [whitelist]);

  return {
    whitelist,
    toggleWhitelist,
    isWhitelisted,
  };
}
