//! App-wide state, provided once through context so components read it
//! directly instead of threading a dozen props through every layer.

use crate::{ipc, storage};
use killerport_shared::{
    filter_ports, sort_ports, Category, DangerCounts, KillResult, PortFilter, PortInfo, SortBy,
    SortDir,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub auto_refresh: bool,
    pub refresh_interval: u32,
    pub show_notifications: bool,
    pub sound_enabled: bool,
    pub dark_mode: bool,
    pub dangerous_port_alerts: bool,
    pub confirm_before_kill: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_refresh: true,
            refresh_interval: 5,
            show_notifications: true,
            sound_enabled: false,
            dark_mode: true,
            dangerous_port_alerts: true,
            confirm_before_kill: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ToastKind {
    Success,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Toast {
    pub id: u64,
    pub kind: ToastKind,
    pub title: String,
    pub message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tab {
    #[default]
    Scanner,
    Dashboard,
    History,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Th,
}

/// At most one dialog is open at a time; the variant carries what it needs.
#[derive(Clone, Debug, PartialEq)]
pub enum Modal {
    Settings,
    CommandPalette,
    RemoteAccess,
    Workspaces,
    ConfirmKill {
        pid: u32,
        name: String,
    },
    /// The port is whitelisted; the user must override protection first.
    BlockedKill {
        pid: u32,
        name: String,
        port: u16,
    },
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub ports: RwSignal<Vec<PortInfo>>,
    pub loading: RwSignal<bool>,
    pub refreshing: RwSignal<bool>,
    pub settings: RwSignal<Settings>,
    pub favorites: RwSignal<Vec<u16>>,
    pub watched: RwSignal<Vec<u16>>,
    pub whitelist: RwSignal<Vec<u16>>,
    pub toasts: RwSignal<Vec<Toast>>,
    pub lang: RwSignal<Lang>,

    pub tab: RwSignal<Tab>,
    pub search: RwSignal<String>,
    pub selected: RwSignal<Option<PortInfo>>,
    pub category: RwSignal<Category>,
    pub sort_by: RwSignal<SortBy>,
    pub sort_dir: RwSignal<SortDir>,
    pub modal: RwSignal<Option<Modal>>,

    pub danger_counts: Memo<DangerCounts>,
    /// What the port table shows: search, category, then sort applied.
    pub visible_ports: Memo<Vec<PortInfo>>,
}

pub fn use_app() -> AppState {
    expect_context::<AppState>()
}

fn persisted<T>(key: &'static str) -> RwSignal<T>
where
    T: Default + Serialize + for<'de> Deserialize<'de> + Send + Sync + Clone + 'static,
{
    let sig = RwSignal::new(storage::load::<T>(key).unwrap_or_default());
    Effect::new(move |_| sig.with(|v| storage::save(key, v)));
    sig
}

fn toggle(list: RwSignal<Vec<u16>>, port: u16) {
    list.update(|v| match v.iter().position(|p| *p == port) {
        Some(i) => {
            v.remove(i);
        }
        None => v.push(port),
    });
}

impl AppState {
    pub fn provide() -> Self {
        let ports = RwSignal::new(Vec::<PortInfo>::new());
        let favorites = persisted::<Vec<u16>>(storage::FAVORITES);
        let watched = persisted::<Vec<u16>>(storage::WATCHED);
        let search = RwSignal::new(String::new());
        let category = RwSignal::new(Category::All);
        let sort_by = RwSignal::new(SortBy::Port);
        let sort_dir = RwSignal::new(SortDir::Asc);

        // The React build stored the language as a bare string, not JSON.
        let lang = RwSignal::new(match storage::load_raw(storage::LANGUAGE).as_deref() {
            Some("th") => Lang::Th,
            _ => Lang::En,
        });
        Effect::new(move |_| {
            storage::save_raw(
                storage::LANGUAGE,
                if lang.get() == Lang::Th { "th" } else { "en" },
            )
        });

        let visible_ports = Memo::new(move |_| {
            let (favs, watch, q) = (favorites.get(), watched.get(), search.get());
            let filter = PortFilter {
                search: &q,
                category: category.get(),
                favorites: &favs,
                watched: &watch,
                ..Default::default()
            };
            ports.with(|p| sort_ports(&filter_ports(p, &filter), sort_by.get(), sort_dir.get()))
        });

        let state = Self {
            ports,
            loading: RwSignal::new(true),
            refreshing: RwSignal::new(false),
            settings: persisted(storage::SETTINGS),
            favorites,
            watched,
            whitelist: RwSignal::new(Vec::new()),
            toasts: RwSignal::new(Vec::new()),
            lang,
            tab: RwSignal::new(Tab::Scanner),
            search,
            selected: RwSignal::new(None),
            category,
            sort_by,
            sort_dir,
            modal: RwSignal::new(None),
            danger_counts: Memo::new(move |_| ports.with(|p| DangerCounts::of(p))),
            visible_ports,
        };
        provide_context(state);
        state.start();
        state
    }

    fn start(self) {
        spawn_local(async move {
            self.fetch_ports().await;
            self.loading.set(false);
        });
        spawn_local(async move {
            match ipc::invoke0::<Vec<u16>>("get_whitelist").await {
                Ok(w) => self.whitelist.set(w),
                Err(e) => leptos::logging::warn!("get_whitelist: {e}"),
            }
        });

        // Re-arm the timer whenever auto-refresh or its interval changes.
        Effect::new(move |prev: Option<Option<IntervalHandle>>| {
            if let Some(Some(h)) = prev {
                h.clear();
            }
            let s = self.settings.get();
            s.auto_refresh
                .then(|| {
                    set_interval_with_handle(
                        move || spawn_local(self.fetch_ports()),
                        Duration::from_secs(u64::from(s.refresh_interval.max(1))),
                    )
                    .ok()
                })
                .flatten()
        });

        ipc::listen_forever("refresh-ports", move || spawn_local(self.refresh()));

        // Ctrl/Cmd+K opens the command palette from anywhere.
        let handle = window_event_listener(leptos::ev::keydown, move |e| {
            if e.key() == "k" && (e.ctrl_key() || e.meta_key()) {
                e.prevent_default();
                self.modal.update(|m| {
                    *m = match m {
                        Some(Modal::CommandPalette) => None,
                        _ => Some(Modal::CommandPalette),
                    }
                });
            }
        });
        std::mem::forget(handle);
    }

    pub fn toast(self, kind: ToastKind, title: impl Into<String>, message: impl Into<String>) {
        let id = storage::now_ms() as u64 ^ (self.toasts.with_untracked(|t| t.len()) as u64);
        self.toasts.update(|t| {
            t.push(Toast {
                id,
                kind,
                title: title.into(),
                message: message.into(),
            })
        });
        set_timeout(move || self.dismiss_toast(id), Duration::from_secs(5));
    }

    pub fn dismiss_toast(self, id: u64) {
        self.toasts.update(|t| t.retain(|x| x.id != id));
    }

    pub async fn fetch_ports(self) {
        match ipc::invoke0::<Vec<PortInfo>>("get_ports").await {
            Ok(p) => self.ports.set(p),
            Err(e) => {
                leptos::logging::error!("get_ports: {e}");
                self.toast(
                    ToastKind::Error,
                    "Connection Error",
                    "Failed to scan ports. Please check if the application has proper permissions.",
                );
            }
        }
    }

    /// Manual refresh: shows the spinner and confirms with a toast.
    pub async fn refresh(self) {
        self.refreshing.set(true);
        self.fetch_ports().await;
        self.refreshing.set(false);
        self.toast(ToastKind::Success, "Refreshed", "Port scan completed");
    }

    /// Kills without any confirmation step. Returns whether it worked.
    pub async fn kill_process(self, pid: u32, name: String) -> bool {
        #[derive(Serialize)]
        struct Args {
            pid: u32,
        }
        match ipc::invoke::<KillResult>("kill_process", Args { pid }).await {
            Ok(r) if r.success => {
                self.toast(
                    ToastKind::Success,
                    "Process Terminated",
                    format!("{name} (PID: {pid}) has been successfully killed."),
                );
                self.fetch_ports().await;
                true
            }
            Ok(r) => {
                let msg = if r.message.contains("Access denied") {
                    "Insufficient permissions. Try running KillerPort as Administrator.".to_string()
                } else if r.message.contains("not found") {
                    "The process has already terminated or doesn't exist.".to_string()
                } else {
                    r.message
                };
                self.toast(ToastKind::Error, "Failed to Kill Process", msg);
                false
            }
            Err(e) => {
                self.toast(
                    ToastKind::Error,
                    "Failed to Kill Process",
                    format!("An unexpected error occurred: {e}"),
                );
                false
            }
        }
    }

    /// The user clicked "kill": route through the whitelist guard and the
    /// confirmation dialog before anything is terminated.
    pub fn request_kill(self, pid: u32, name: String) {
        let port = self
            .ports
            .with_untracked(|ps| ps.iter().find(|p| p.pid == pid).map(|p| p.port));
        if let Some(port) = port.filter(|p| self.whitelist.with_untracked(|w| w.contains(p))) {
            self.modal.set(Some(Modal::BlockedKill { pid, name, port }));
            return;
        }
        let confirming = matches!(self.modal.get_untracked(), Some(Modal::ConfirmKill { .. }));
        if self.settings.get_untracked().confirm_before_kill && !confirming {
            self.modal.set(Some(Modal::ConfirmKill { pid, name }));
            return;
        }
        self.modal.set(None);
        spawn_local(async move {
            if self.kill_process(pid, name.clone()).await {
                self.selected.set(None);
            }
        });
    }

    /// From the blocked-kill dialog: drop protection, then kill without asking again.
    pub fn override_and_kill(self) {
        let Some(Modal::BlockedKill { pid, name, port }) = self.modal.get_untracked() else {
            return;
        };
        spawn_local(async move {
            self.set_whitelisted(port).await;
            self.modal.set(None);
            if self.kill_process(pid, name.clone()).await {
                self.selected.set(None);
            }
        });
    }

    async fn set_whitelisted(self, port: u16) {
        #[derive(Serialize)]
        struct Args {
            port: u16,
        }
        toggle(self.whitelist, port);
        if let Err(e) = ipc::invoke::<bool>("toggle_whitelist", Args { port }).await {
            leptos::logging::error!("toggle_whitelist: {e}");
            if let Ok(w) = ipc::invoke0::<Vec<u16>>("get_whitelist").await {
                self.whitelist.set(w);
            }
        }
    }

    pub fn toggle_favorite(self, port: u16) {
        toggle(self.favorites, port);
    }

    pub fn toggle_watched(self, port: u16) {
        toggle(self.watched, port);
    }

    pub fn is_whitelisted(self, port: u16) -> bool {
        self.whitelist.with(|w| w.contains(&port))
    }

    pub fn sort(self, column: SortBy) {
        if self.sort_by.get_untracked() == column {
            self.sort_dir.update(|d| *d = d.flip());
        } else {
            self.sort_by.set(column);
            self.sort_dir.set(SortDir::Asc);
        }
    }

    /// A workspace profile names the ports to keep; everything else is killed.
    pub fn run_profile(self, keep: Vec<u16>) {
        let targets: Vec<(u32, String)> = self.ports.with_untracked(|ps| {
            ps.iter()
                .filter(|p| !keep.contains(&p.port))
                .map(|p| (p.pid, p.process_name.clone()))
                .collect()
        });
        if targets.is_empty() {
            self.toast(
                ToastKind::Success,
                "Clean Environment",
                "No irrelevant processes found.",
            );
            return;
        }
        spawn_local(async move {
            let mut killed = 0;
            for (pid, name) in targets {
                killed += self.kill_process(pid, name).await as usize;
            }
            if killed > 0 {
                self.toast(
                    ToastKind::Success,
                    "Workspace Ready",
                    format!("Cleaned up {killed} processes."),
                );
                self.fetch_ports().await;
            } else {
                self.toast(
                    ToastKind::Error,
                    "Cleanup Failed",
                    "Could not kill target processes.",
                );
            }
        });
    }

    pub fn close_modal(self) {
        self.modal.set(None);
    }

    pub fn open(self, m: Modal) {
        self.modal.set(Some(m));
    }

    pub fn t(self, key: crate::i18n::Key) -> &'static str {
        crate::i18n::t(self.lang.get(), key)
    }
}
