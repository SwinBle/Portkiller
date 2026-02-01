import { useState, useEffect, useCallback } from "react";
import { listen } from "@tauri-apps/api/event";
import { AnimatePresence } from "framer-motion";
import "./App.css";

// Hooks
import {
  useToast,
  useSettings,
  useFavorites,
  usePorts,
  useContainers,
  useHistory,
  useWhitelist
} from "./hooks";

// Components
import { Header, StatusBar } from "./components/Layout";
import { PortTable, PortDetailPanel } from "./components/Ports";
import { Dashboard } from "./components/Dashboard/Dashboard";
import { SettingsModal } from "./components/Settings";
import { ToastContainer, ConfirmKillModal, CommandPalette } from "./components/common";
import { SafetyOverrideModal } from "./components/common/SafetyOverrideModal";
import { RemoteAccessModal } from "./components/Layout/RemoteAccessModal";
import { WorkspaceManager } from "./components/Scanner/WorkspaceManager"; // New import
import HistoryPage from "./pages/HistoryPage";
import { Briefcase } from "lucide-react"; // New icon

// Utils & Types
import { filterPorts, sortPorts } from "./utils";
import type { PortInfo, Category } from "./types";
import { useTranslation } from "./i18n/LanguageContext";

function App() {
  // Custom Hooks
  const { t } = useTranslation();
  const { toasts, showToast, removeToast } = useToast();
  const { settings, updateSetting } = useSettings();
  const { favorites, watched, toggleFavorite, toggleWatched } = useFavorites();
  const { addHistoryItem } = useHistory();
  const { whitelist, toggleWhitelist, isWhitelisted } = useWhitelist();

  // Ports hook
  const {
    ports,
    loading: portsLoading,
    refreshing,
    refresh: refreshPorts,
    killProcess,
    dangerCounts,
  } = usePorts({
    autoRefresh: settings.autoRefresh,
    refreshInterval: settings.refreshInterval,
    onError: (error) => showToast("error", "Connection Error", error),
    onKillSuccess: (message) => showToast("success", "Process Terminated", message),
    onKillError: (message) => showToast("error", "Failed to Kill Process", message),
  });

  // Containers hook (keep for future use)
  useContainers({
    autoRefresh: settings.autoRefresh,
    refreshInterval: settings.refreshInterval,
    onSuccess: (message) => showToast("success", "Container Action", message),
    onError: (message) => showToast("error", "Container Error", message),
  });

  // Local State
  const [activeTab, setActiveTab] = useState<"scanner" | "history" | "dashboard">("scanner");
  const [search, setSearch] = useState("");
  const [selectedPort, setSelectedPort] = useState<PortInfo | null>(null);
  const [category, setCategory] = useState<Category>("all");
  const [sortBy, setSortBy] = useState<"port" | "process" | "pid" | "type" | "danger">("port");
  const [sortDir, setSortDir] = useState<"asc" | "desc">("asc");
  const [showSettings, setShowSettings] = useState(false);
  const [showCommandPalette, setShowCommandPalette] = useState(false);
  const [showRemoteAccess, setShowRemoteAccess] = useState(false);
  const [showWorkspaceManager, setShowWorkspaceManager] = useState(false); // New State
  const [confirmKill, setConfirmKill] = useState<{ pid: number; name: string } | null>(null);
  const [blockedKill, setBlockedKill] = useState<{ pid: number; name: string; port: number } | null>(null);

  // Handle running a workspace profile
  const handleRunProfile = async (profileWhitelist: number[]) => {
      // 1. Identify targets
      const targets = ports.filter(p => !profileWhitelist.includes(p.port));

      if (targets.length === 0) {
          showToast("success", "Clean Environment", "No irrelevant processes found.");
          return;
      }

      // 2. Concurrent Kill (Faster)
      const killPromises = targets.map(target => killProcess(target.pid, target.process_name));
      const results = await Promise.all(killPromises);

      const killedCount = results.filter(Boolean).length;

      // 3. Feedback
      if (killedCount > 0) {
        showToast("success", "Workspace Ready", `Cleaned up ${killedCount} processes.`);
        refreshPorts();
      } else {
        showToast("error", "Cleanup Failed", "Could not kill target processes.");
      }
  };

  // Manual refresh
  const handleRefresh = useCallback(async () => {
    await refreshPorts();
    showToast("success", "Refreshed", "Port scan completed");
  }, [refreshPorts, showToast]);

  // Listen for refresh event from tray
  useEffect(() => {
    const unlisten = listen("refresh-ports", () => {
      handleRefresh();
    });
    return () => {
      unlisten.then((fn) => fn());
    };
  }, [handleRefresh]);

  // Handle whitelist toggle
  const handleToggleWhitelist = useCallback((port: number) => {
    toggleWhitelist(port);
    const isProtected = !whitelist.includes(port);
    addHistoryItem({
      action: "whitelist",
      target: `Port ${port}`,
      port: port,
      status: "success"
    });
    showToast("success", isProtected ? "Port Protected" : "Port Unprotected", `Port ${port}`);
  }, [toggleWhitelist, whitelist, addHistoryItem, showToast]);

  // Handle kill process
  const handleKillProcess = useCallback(
    async (pid: number, processName: string) => {
      const portInfo = ports.find(p => p.pid === pid);
      if (portInfo && isWhitelisted(portInfo.port)) {
        setBlockedKill({ pid, name: processName, port: portInfo.port });
        return;
      }

      if (settings.confirmBeforeKill && !confirmKill) {
        setConfirmKill({ pid, name: processName });
        return;
      }

      setConfirmKill(null);
      setBlockedKill(null);

      const success = await killProcess(pid, processName);
      if (success) {
        addHistoryItem({
          action: "kill",
          target: processName,
          pid: pid,
          port: portInfo?.port,
          status: "success"
        });
        setSelectedPort(null);
      }
    },
    [settings.confirmBeforeKill, confirmKill, killProcess, addHistoryItem, ports, isWhitelisted, showToast]
  );

  const handleOverrideKill = async () => {
    if (blockedKill) {
        await toggleWhitelist(blockedKill.port);
        setBlockedKill(null);
        handleKillProcess(blockedKill.pid, blockedKill.name);
    }
  };

  // Handle sort
  const handleSort = (column: typeof sortBy) => {
    if (sortBy === column) {
      setSortDir((prev) => (prev === "asc" ? "desc" : "asc"));
    } else {
      setSortBy(column);
      setSortDir("asc");
    }
  };

  // Filter and sort ports
  const filteredPorts = sortPorts(
    filterPorts(ports, {
      search,
      category,
      processTypeFilter: null,
      portRangeMin: null,
      portRangeMax: null,
      favorites,
      watched,
    }),
    sortBy,
    sortDir
  );

  return (
    <div className="flex flex-col h-screen w-screen overflow-hidden bg-background text-foreground">
      {/* Header */}
      <Header
        search={search}
        refreshing={refreshing}
        category={category}
        portsCount={ports.length}
        favoritesCount={favorites.length}
        watchedCount={watched.length}
        dangerCount={dangerCounts.total}
        onSearchChange={setSearch}
        onRefresh={handleRefresh}
        onCategoryChange={setCategory}
        onRemoteClick={() => setShowRemoteAccess(true)}
      />

      {/* Main Content */}
      <main className="flex-1 overflow-hidden flex flex-col relative">
        {/* Navigation Tabs */}
        <div className="flex items-center px-6 py-2 border-b border-border/40 bg-card/30 backdrop-blur-sm space-x-4 shrink-0">
          <button
            onClick={() => setActiveTab("scanner")}
            className={`px-3 py-1.5 text-sm font-medium rounded-md transition-colors ${
              activeTab === "scanner"
                ? "bg-primary/10 text-primary"
                : "text-muted-foreground hover:text-foreground"
            }`}
          >
            Scanner
          </button>
           <button
            onClick={() => setActiveTab("dashboard")}
            className={`px-3 py-1.5 text-sm font-medium rounded-md transition-colors ${
              activeTab === "dashboard"
                ? "bg-primary/10 text-primary"
                : "text-muted-foreground hover:text-foreground"
            }`}
          >
            Dashboard
          </button>
          <button
            onClick={() => setActiveTab("history")}
            className={`px-3 py-1.5 text-sm font-medium rounded-md transition-colors ${
              activeTab === "history"
                ? "bg-primary/10 text-primary"
                : "text-muted-foreground hover:text-foreground"
            }`}
          >
            History & Stats
          </button>

          <div className="w-px h-6 bg-border mx-2" />

          <button
            onClick={() => setShowWorkspaceManager(true)}
            className="flex items-center gap-2 px-3 py-1.5 text-sm font-medium text-muted-foreground hover:text-primary transition-colors"
          >
             <Briefcase size={16} />
             <span>Workspaces</span>
          </button>
        </div>

        <div className="flex-1 overflow-hidden relative flex">
          {activeTab === "scanner" ? (
            <PortTable
              ports={filteredPorts}
              loading={portsLoading}
              selectedPort={selectedPort}
              sortBy={sortBy}
              sortDir={sortDir}
              favorites={favorites}
              watched={watched}
              whitelist={whitelist}
              search={search}
              category={category}
              onPortSelect={setSelectedPort}
              onSort={handleSort}
              onToggleFavorite={toggleFavorite}
              onToggleWatched={toggleWatched}
              onToggleWhitelist={handleToggleWhitelist}
              onKillProcess={handleKillProcess}
            />
          ) : activeTab === "dashboard" ? (
             <Dashboard ports={ports} />
          ) : (
            <div className="flex-1 overflow-y-auto p-6">
              <HistoryPage />
            </div>
          )}
        </div>

        {/* Detail Panel */}
        <AnimatePresence>
          {selectedPort && (
            <PortDetailPanel
              key="detail-panel"
              port={selectedPort}
              onClose={() => setSelectedPort(null)}
              onKillProcess={handleKillProcess}
            />
          )}
        </AnimatePresence>
      </main>

      {/* Status Bar */}
      <StatusBar
        dangerCounts={dangerCounts}
        autoRefresh={settings.autoRefresh}
        refreshInterval={settings.refreshInterval}
      />

      {/* Settings Modal */}
      {showSettings && (
        <SettingsModal
          settings={settings}
          onUpdateSetting={updateSetting}
          onClose={() => setShowSettings(false)}
        />
      )}

      {/* Kill Confirmation Modal */}
      {confirmKill && (
        <ConfirmKillModal
          processName={confirmKill.name}
          pid={confirmKill.pid}
          onConfirm={() => handleKillProcess(confirmKill.pid, confirmKill.name)}
          onCancel={() => setConfirmKill(null)}
        />
      )}

      {/* Safety Override Modal */}
      <AnimatePresence>
        {blockedKill && (
            <SafetyOverrideModal
                processName={blockedKill.name}
                port={blockedKill.port}
                onOverride={handleOverrideKill}
                onCancel={() => setBlockedKill(null)}
            />
        )}
      </AnimatePresence>

      {/* Toast Notifications */}
      <ToastContainer toasts={toasts} onRemove={removeToast} />

      {/* Command Palette */}
      <CommandPalette
        open={showCommandPalette}
        onOpenChange={setShowCommandPalette}
        onNavigate={setActiveTab}
        onOpenRemote={() => setShowRemoteAccess(true)}
      />

      {/* Remote Access Modal */}
      <AnimatePresence>
        {showRemoteAccess && (
          <RemoteAccessModal
            isOpen={showRemoteAccess}
            onClose={() => setShowRemoteAccess(false)}
          />
        )}
      </AnimatePresence>

      <WorkspaceManager
        open={showWorkspaceManager}
        onOpenChange={setShowWorkspaceManager}
        onRunProfile={handleRunProfile}
        currentWhitelist={whitelist}
      />
    </div>
  );
}

export default App;
