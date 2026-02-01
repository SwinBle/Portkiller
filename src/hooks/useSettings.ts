import { useState, useEffect, useRef } from "react";

export interface AppSettings {
  autoRefresh: boolean;
  refreshInterval: number;
  showNotifications: boolean;
  soundEnabled: boolean;
  darkMode: boolean;
  dangerousPortAlerts: boolean;
  confirmBeforeKill: boolean;
}

const DEFAULT_SETTINGS: AppSettings = {
  autoRefresh: true,
  refreshInterval: 5,
  showNotifications: true,
  soundEnabled: false,
  darkMode: true,
  dangerousPortAlerts: true,
  confirmBeforeKill: true,
};

const STORAGE_KEY = "killerport-settings";

export function useSettings() {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const isInitializedRef = useRef(false);

  // Load settings from localStorage on mount
  useEffect(() => {
    const savedSettings = localStorage.getItem(STORAGE_KEY);
    if (savedSettings) {
      try {
        setSettings({ ...DEFAULT_SETTINGS, ...JSON.parse(savedSettings) });
      } catch (e) {
        console.error("Failed to parse settings:", e);
      }
    }
    // Mark as initialized after first load
    isInitializedRef.current = true;
  }, []);

  // Save settings to localStorage whenever they change (but only after initialization)
  useEffect(() => {
    if (!isInitializedRef.current) return;
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  }, [settings]);

  const updateSetting = <K extends keyof AppSettings>(
    key: K,
    value: AppSettings[K]
  ) => {
    setSettings((prev) => ({ ...prev, [key]: value }));
  };

  const resetSettings = () => {
    setSettings(DEFAULT_SETTINGS);
    localStorage.removeItem(STORAGE_KEY);
  };

  return { settings, updateSetting, resetSettings };
}
