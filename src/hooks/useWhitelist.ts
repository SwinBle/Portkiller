import { useState, useEffect, useRef } from "react";

const WHITELIST_KEY = "killerport-whitelist";

export function useWhitelist() {
  const [whitelist, setWhitelist] = useState<number[]>([]);
  const isInitializedRef = useRef(false);

  // Load from localStorage on mount
  useEffect(() => {
    const stored = localStorage.getItem(WHITELIST_KEY);
    if (stored) {
      try {
        setWhitelist(JSON.parse(stored));
      } catch (e) {
        console.error("Failed to parse whitelist:", e);
      }
    }
    isInitializedRef.current = true;
  }, []);

  // Save to localStorage
  useEffect(() => {
    if (!isInitializedRef.current) return;
    localStorage.setItem(WHITELIST_KEY, JSON.stringify(whitelist));
  }, [whitelist]);

  const toggleWhitelist = (port: number) => {
    setWhitelist((prev) =>
      prev.includes(port) ? prev.filter((p) => p !== port) : [...prev, port]
    );
  };

  const isWhitelisted = (port: number) => whitelist.includes(port);

  return {
    whitelist,
    toggleWhitelist,
    isWhitelisted,
  };
}
