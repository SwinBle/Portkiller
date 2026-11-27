use crate::icons::Icon;
use crate::state::{use_app, Settings};
use crate::ui::Svg;
use leptos::prelude::*;

/// One labelled on/off row; `get`/`set` pick the field of `Settings` it edits.
fn toggle_row(
    icon: impl Fn() -> Icon + Send + Sync + 'static,
    label: &'static str,
    description: &'static str,
    get: fn(&Settings) -> bool,
    set: fn(&mut Settings, bool),
) -> impl IntoView {
    let app = use_app();
    view! {
        <div class="setting-row">
            <div class="setting-info">
                {move || view! { <Svg icon=icon() size=18 /> }}
                <div>
                    <div class="setting-label">{label}</div>
                    <div class="setting-description">{description}</div>
                </div>
            </div>
            <label class="toggle">
                <input
                    type="checkbox"
                    prop:checked=move || app.settings.with(get)
                    on:change=move |e| {
                        let on = event_target_checked(&e);
                        app.settings.update(|s| set(s, on));
                    }
                />
                <span class="toggle-slider"></span>
            </label>
        </div>
    }
}

#[component]
pub fn SettingsModal() -> impl IntoView {
    let app = use_app();
    let close = move |_| app.close_modal();

    view! {
        <div class="modal-overlay" on:click=close>
            <div class="modal settings-modal" on:click=|e| e.stop_propagation()>
                <div class="modal-header">
                    <h2 class="modal-title">
                        <Svg icon=Icon::Settings size=20 />
                        "Settings"
                    </h2>
                    <button class="icon-btn" on:click=close>
                        <Svg icon=Icon::X size=18 />
                    </button>
                </div>
                <div class="modal-content">
                    <div class="settings-section">
                        <div class="settings-section-title">"Auto Refresh"</div>
                        {toggle_row(
                            || Icon::RefreshCw,
                            "Enable Auto Refresh",
                            "Automatically scan for port changes",
                            |s| s.auto_refresh,
                            |s, v| s.auto_refresh = v,
                        )}
                        <Show when=move || app.settings.get().auto_refresh>
                            <div class="setting-row">
                                <div class="setting-info">
                                    <Svg icon=Icon::Clock size=18 />
                                    <div>
                                        <div class="setting-label">"Refresh Interval"</div>
                                        <div class="setting-description">"How often to scan (in seconds)"</div>
                                    </div>
                                </div>
                                <select
                                    class="setting-select"
                                    prop:value=move || app.settings.get().refresh_interval.to_string()
                                    on:change=move |e| {
                                        if let Ok(n) = event_target_value(&e).parse() {
                                            app.settings.update(|s| s.refresh_interval = n);
                                        }
                                    }
                                >
                                    <option value="3">"3 seconds"</option>
                                    <option value="5">"5 seconds"</option>
                                    <option value="10">"10 seconds"</option>
                                    <option value="30">"30 seconds"</option>
                                    <option value="60">"1 minute"</option>
                                </select>
                            </div>
                        </Show>
                    </div>

                    <div class="settings-section">
                        <div class="settings-section-title">"Security"</div>
                        {toggle_row(
                            || Icon::ShieldAlert,
                            "Dangerous Port Alerts",
                            "Highlight potentially dangerous ports",
                            |s| s.dangerous_port_alerts,
                            |s, v| s.dangerous_port_alerts = v,
                        )}
                        {toggle_row(
                            || Icon::AlertTriangle,
                            "Confirm Before Kill",
                            "Show confirmation dialog before killing a process",
                            |s| s.confirm_before_kill,
                            |s, v| s.confirm_before_kill = v,
                        )}
                    </div>

                    <div class="settings-section">
                        <div class="settings-section-title">"Notifications"</div>
                        {toggle_row(
                            move || if app.settings.get().show_notifications { Icon::Bell } else { Icon::BellOff },
                            "Show Notifications",
                            "Display toast notifications for actions",
                            |s| s.show_notifications,
                            |s, v| s.show_notifications = v,
                        )}
                    </div>

                    <div class="settings-section">
                        <div class="settings-section-title">"About"</div>
                        <div class="about-info">
                            <div class="about-logo">
                                <Svg icon=Icon::Zap size=32 />
                                <span>"KillerPort"</span>
                            </div>
                            <div class="about-version">"Version 0.1.0"</div>
                            <div class="about-description">
                                "A powerful Windows port manager with Podman container support. Built with Rust + Tauri + React."
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn ConfirmKillModal(pid: u32, name: String) -> impl IntoView {
    let app = use_app();
    let cancel = move |_| app.close_modal();
    let shown = name.clone();

    view! {
        <div class="modal-overlay" on:click=cancel>
            <div class="modal confirm-modal" on:click=|e| e.stop_propagation()>
                <div class="modal-header">
                    <h2 class="modal-title">
                        <Svg icon=Icon::AlertTriangle size=20 class="text-[var(--accent-red)]" />
                        "Confirm Kill Process"
                    </h2>
                </div>
                <div class="modal-content">
                    <p>"Are you sure you want to kill this process?"</p>
                    <div class="confirm-details">
                        <div><strong>"Process:"</strong> " " {shown}</div>
                        <div><strong>"PID:"</strong> " " {pid}</div>
                    </div>
                    <p class="confirm-warning">
                        "This action cannot be undone. The process will be forcefully terminated."
                    </p>
                </div>
                <div class="modal-actions">
                    <button class="btn-secondary" on:click=cancel>"Cancel"</button>
                    <button class="btn-danger" on:click=move |_| app.request_kill(pid, name.clone())>
                        <Svg icon=Icon::Skull size=16 />
                        "Kill Process"
                    </button>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn SafetyOverrideModal(name: String, port: u16) -> impl IntoView {
    let app = use_app();

    view! {
        <div class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50 backdrop-blur-sm">
            <div class="relative w-full max-w-md p-6 bg-card border border-destructive/50 rounded-lg shadow-xl animate-scale-in">
                <div class="flex flex-col items-center text-center space-y-4">
                    <div class="p-3 bg-destructive/10 rounded-full text-destructive">
                        <Svg icon=Icon::ShieldAlert size=32 />
                    </div>

                    <h3 class="text-xl font-bold text-foreground">"Action Blocked"</h3>

                    <div class="text-muted-foreground">
                        <p>
                            "You are trying to kill " <strong class="text-foreground">{name}</strong>
                            " on Port " <code class="bg-muted px-1 rounded">{port}</code> "."
                        </p>
                        <p class="mt-2 text-sm text-destructive font-medium bg-destructive/5 p-2 rounded">
                            "Reason: This port is on the whitelist."
                        </p>
                    </div>

                    <div class="p-4 w-full bg-secondary/50 rounded-md text-left text-xs text-muted-foreground">
                        <div class="flex items-start gap-2">
                            <Svg icon=Icon::AlertCircle size=14 class="mt-0.5" />
                            <span>
                                "Killing this process might cause system instability or data loss if it is critical."
                            </span>
                        </div>
                    </div>

                    <div class="flex gap-3 w-full mt-4">
                        <button
                            on:click=move |_| app.close_modal()
                            class="flex-1 px-4 py-2 text-sm font-medium bg-secondary hover:bg-secondary/80 rounded-md transition-colors"
                        >
                            "Cancel"
                        </button>
                        <button
                            on:click=move |_| app.override_and_kill()
                            class="flex-1 px-4 py-2 text-sm font-medium bg-destructive hover:bg-destructive/90 text-destructive-foreground rounded-md transition-colors"
                        >
                            "Unprotect & Kill"
                        </button>
                    </div>
                </div>
            </div>
        </div>
    }
}
