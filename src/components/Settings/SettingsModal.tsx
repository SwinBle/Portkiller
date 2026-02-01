import {
  X,
  Settings,
  RefreshCw,
  Clock,
  ShieldAlert,
  AlertTriangle,
  Bell,
  BellOff,
  Zap,
} from "lucide-react";
import type { AppSettings } from "../../hooks/useSettings";

interface SettingsModalProps {
  settings: AppSettings;
  onUpdateSetting: <K extends keyof AppSettings>(
    key: K,
    value: AppSettings[K]
  ) => void;
  onClose: () => void;
}

export function SettingsModal({
  settings,
  onUpdateSetting,
  onClose,
}: SettingsModalProps) {
  return (
    <div className="modal-overlay" onClick={onClose}>
      <div className="modal settings-modal" onClick={(e) => e.stopPropagation()}>
        <div className="modal-header">
          <h2 className="modal-title">
            <Settings size={20} />
            Settings
          </h2>
          <button className="icon-btn" onClick={onClose}>
            <X size={18} />
          </button>
        </div>
        <div className="modal-content">
          {/* Refresh Settings */}
          <div className="settings-section">
            <div className="settings-section-title">Auto Refresh</div>
            <div className="setting-row">
              <div className="setting-info">
                <RefreshCw size={18} />
                <div>
                  <div className="setting-label">Enable Auto Refresh</div>
                  <div className="setting-description">
                    Automatically scan for port changes
                  </div>
                </div>
              </div>
              <label className="toggle">
                <input
                  type="checkbox"
                  checked={settings.autoRefresh}
                  onChange={(e) =>
                    onUpdateSetting("autoRefresh", e.target.checked)
                  }
                />
                <span className="toggle-slider"></span>
              </label>
            </div>
            {settings.autoRefresh && (
              <div className="setting-row">
                <div className="setting-info">
                  <Clock size={18} />
                  <div>
                    <div className="setting-label">Refresh Interval</div>
                    <div className="setting-description">
                      How often to scan (in seconds)
                    </div>
                  </div>
                </div>
                <select
                  className="setting-select"
                  value={settings.refreshInterval}
                  onChange={(e) =>
                    onUpdateSetting("refreshInterval", parseInt(e.target.value))
                  }
                >
                  <option value={3}>3 seconds</option>
                  <option value={5}>5 seconds</option>
                  <option value={10}>10 seconds</option>
                  <option value={30}>30 seconds</option>
                  <option value={60}>1 minute</option>
                </select>
              </div>
            )}
          </div>

          {/* Security Settings */}
          <div className="settings-section">
            <div className="settings-section-title">Security</div>
            <div className="setting-row">
              <div className="setting-info">
                <ShieldAlert size={18} />
                <div>
                  <div className="setting-label">Dangerous Port Alerts</div>
                  <div className="setting-description">
                    Highlight potentially dangerous ports
                  </div>
                </div>
              </div>
              <label className="toggle">
                <input
                  type="checkbox"
                  checked={settings.dangerousPortAlerts}
                  onChange={(e) =>
                    onUpdateSetting("dangerousPortAlerts", e.target.checked)
                  }
                />
                <span className="toggle-slider"></span>
              </label>
            </div>
            <div className="setting-row">
              <div className="setting-info">
                <AlertTriangle size={18} />
                <div>
                  <div className="setting-label">Confirm Before Kill</div>
                  <div className="setting-description">
                    Show confirmation dialog before killing a process
                  </div>
                </div>
              </div>
              <label className="toggle">
                <input
                  type="checkbox"
                  checked={settings.confirmBeforeKill}
                  onChange={(e) =>
                    onUpdateSetting("confirmBeforeKill", e.target.checked)
                  }
                />
                <span className="toggle-slider"></span>
              </label>
            </div>
          </div>

          {/* Notifications */}
          <div className="settings-section">
            <div className="settings-section-title">Notifications</div>
            <div className="setting-row">
              <div className="setting-info">
                {settings.showNotifications ? (
                  <Bell size={18} />
                ) : (
                  <BellOff size={18} />
                )}
                <div>
                  <div className="setting-label">Show Notifications</div>
                  <div className="setting-description">
                    Display toast notifications for actions
                  </div>
                </div>
              </div>
              <label className="toggle">
                <input
                  type="checkbox"
                  checked={settings.showNotifications}
                  onChange={(e) =>
                    onUpdateSetting("showNotifications", e.target.checked)
                  }
                />
                <span className="toggle-slider"></span>
              </label>
            </div>
          </div>

          {/* About */}
          <div className="settings-section">
            <div className="settings-section-title">About</div>
            <div className="about-info">
              <div className="about-logo">
                <Zap size={32} />
                <span>KillerPort</span>
              </div>
              <div className="about-version">Version 0.1.0</div>
              <div className="about-description">
                A powerful Windows port manager with Podman container support.
                Built with Rust + Tauri + React.
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
