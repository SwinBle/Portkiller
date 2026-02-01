import { useState, useEffect, useCallback } from "react";

export interface HistoryItem {
  id: string;
  action: "kill" | "whitelist" | "watch";
  target: string; // e.g., process name or port
  port?: number;
  pid?: number;
  timestamp: number;
  status: "success" | "failure";
}

const MAX_HISTORY = 50;
const STORAGE_KEY = "killerport_history";

export function useHistory() {
  const [history, setHistory] = useState<HistoryItem[]>([]);

  // Load from local storage on mount
  useEffect(() => {
    try {
      const stored = localStorage.getItem(STORAGE_KEY);
      if (stored) {
        setHistory(JSON.parse(stored));
      }
    } catch (e) {
      console.error("Failed to load history", e);
    }
  }, []);

  // Save to local storage whenever history changes
  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(history));
  }, [history]);

  const addHistoryItem = useCallback((item: Omit<HistoryItem, "id" | "timestamp">) => {
    const newItem: HistoryItem = {
      ...item,
      id: crypto.randomUUID(),
      timestamp: Date.now(),
    };

    setHistory((prev) => {
      const newHistory = [newItem, ...prev];
      return newHistory.slice(0, MAX_HISTORY);
    });
  }, []);

  const clearHistory = useCallback(() => {
    setHistory([]);
  }, []);

  return {
    history,
    addHistoryItem,
    clearHistory,
  };
}
