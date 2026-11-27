use crate::i18n::Key;
use crate::icons::Icon;
use crate::state::use_app;
use crate::ui::Svg;
use killerport_shared::health::to_fixed_1;
use killerport_shared::{Category, DangerLevel, PortInfo, ProcessKind, SortBy, SortDir};
use leptos::prelude::*;

fn type_icon(kind: ProcessKind) -> Icon {
    match kind {
        ProcessKind::Development => Icon::Code,
        ProcessKind::System => Icon::Monitor,
        ProcessKind::Database => Icon::Database,
        ProcessKind::WebServer => Icon::Globe,
        ProcessKind::Container => Icon::Box,
        ProcessKind::Other => Icon::Server,
    }
}

#[component]
fn HeaderCell(column: SortBy, label: Key, #[prop(optional)] class: &'static str) -> impl IntoView {
    let app = use_app();
    view! {
        <th
            class=format!("px-6 py-4 text-left text-xs font-bold text-muted-foreground uppercase tracking-widest cursor-pointer hover:text-primary transition-colors select-none {class}")
            on:click=move |_| app.sort(column)
        >
            <div class="flex items-center gap-2">
                {move || app.t(label)}
                {move || (app.sort_by.get() == column).then(|| {
                    let icon = if app.sort_dir.get() == SortDir::Asc { Icon::ChevronUp } else { Icon::ChevronDown };
                    view! { <Svg icon size=12 /> }
                })}
            </div>
        </th>
    }
}

fn row(port: PortInfo) -> impl IntoView {
    let app = use_app();
    let n = port.port;
    let is_selected = move || {
        app.selected
            .with(|s| s.as_ref().is_some_and(|s| s.port == n))
    };
    let is_favorite = move || app.favorites.with(|f| f.contains(&n));
    let is_watched = move || app.watched.with(|w| w.contains(&n));
    let builtin_protected = port.is_protected;
    let is_protected = move || builtin_protected || app.is_whitelisted(n);
    let danger = port.danger_level;
    let (pid, name) = (port.pid, port.process_name.clone());
    let selected_port = port.clone();
    let kind = ProcessKind::parse(&port.process_type);

    let cpu = port.cpu_usage.map(|c| {
        view! {
            <span class={if c > 10.0 { "text-warning" } else { "opacity-70" }}>{format!("{}% CPU", to_fixed_1(c))}</span>
        }
    });
    let memory = port
        .memory_usage
        .filter(|m| !m.is_empty())
        .map(|m| view! { <span class="opacity-50 text-[10px]">{m}</span> });

    view! {
        <tr
            on:click=move |_| app.selected.set(Some(selected_port.clone()))
            class=move || if is_selected() {
                "group cursor-pointer transition-all duration-150 bg-primary text-primary-foreground border-primary"
            } else {
                "group cursor-pointer transition-all duration-150 hover:bg-muted hover:text-foreground"
            }
        >
            <td class="px-6 py-4">
                <div class=move || match (danger, is_selected()) {
                    (DangerLevel::Critical, _) => "w-3 h-3 border-2 transition-colors bg-destructive border-destructive",
                    (DangerLevel::Warning, _) => "w-3 h-3 border-2 transition-colors bg-warning border-warning",
                    (DangerLevel::Safe, true) => "w-3 h-3 border-2 transition-colors bg-primary-foreground border-primary-foreground",
                    (DangerLevel::Caution, true) => "w-3 h-3 border-2 transition-colors bg-white border-white",
                    (_, false) => "w-3 h-3 border-2 transition-colors bg-transparent border-muted-foreground",
                }></div>
            </td>
            <td class="px-6 py-4">
                <div class="flex items-center gap-2">
                    <span class="font-bold">{n}</span>
                    {move || is_protected().then(|| view! {
                        <Svg icon=Icon::ShieldCheck size=12 class=if is_selected() { "text-primary-foreground" } else { "text-success" } />
                    })}
                </div>
            </td>
            <td class="px-6 py-4">
                <div class="flex items-center gap-3">
                    {move || view! {
                        <Svg
                            icon=type_icon(kind)
                            size=14
                            class=if is_selected() { "opacity-70 text-primary-foreground" } else { "opacity-70" }
                        />
                    }}
                    <span class="font-medium">{port.process_name.clone()}</span>
                </div>
            </td>
            <td class="px-6 py-4 text-xs opacity-80">{pid}</td>
            <td class="px-6 py-4">
                <span class=move || if is_selected() {
                    "text-[10px] uppercase border px-1.5 py-0.5 font-bold tracking-wider border-primary-foreground text-primary-foreground"
                } else {
                    "text-[10px] uppercase border px-1.5 py-0.5 font-bold tracking-wider border-border text-muted-foreground"
                }>{port.process_type.clone()}</span>
            </td>
            <td class="px-6 py-4 text-xs font-mono">
                <div class="flex flex-col gap-0.5">{cpu}{memory}</div>
            </td>
            <td class="px-6 py-4 text-xs opacity-70">{port.address}</td>
            <td class="px-6 py-4">
                <div class="flex items-center justify-end gap-2 opacity-0 group-hover:opacity-100 transition-opacity">
                    <button
                        title="Favorite"
                        class=move || format!(
                            "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-current {} {}",
                            if is_favorite() { "text-yellow-500" } else { "" },
                            if is_selected() { "hover:bg-white/20" } else { "" },
                        )
                        on:click=move |e| { e.stop_propagation(); app.toggle_favorite(n); }
                    >
                        {move || view! { <Svg icon=Icon::Star size=14 class=if is_favorite() { "fill-current" } else { "" } /> }}
                    </button>
                    <button
                        title="Watch"
                        class=move || format!(
                            "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-current {} {}",
                            if is_watched() { "text-info" } else { "" },
                            if is_selected() { "hover:bg-white/20" } else { "" },
                        )
                        on:click=move |e| { e.stop_propagation(); app.toggle_watched(n); }
                    >
                        <Svg icon=Icon::Eye size=14 />
                    </button>
                    {move || (!is_protected()).then(|| {
                        let name = name.clone();
                        view! {
                            <button
                                title="Kill Process"
                                // tailwind-merge let the selected hover colours replace the plain ones.
                                class=if is_selected() {
                                    "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-destructive hover:bg-white hover:text-destructive"
                                } else {
                                    "w-8 h-8 flex items-center justify-center transition-colors border border-transparent hover:border-destructive hover:bg-destructive hover:text-white"
                                }
                                on:click=move |e| { e.stop_propagation(); app.request_kill(pid, name.clone()); }
                            >
                                <Svg icon=Icon::Skull size=14 />
                            </button>
                        }
                    })}
                </div>
            </td>
        </tr>
    }
}

#[component]
pub fn PortTable() -> impl IntoView {
    let app = use_app();

    let empty_hint = move || {
        if !app.search.with(String::is_empty) {
            "ADJUST_SEARCH_QUERY"
        } else if app.category.get() == Category::Dangerous {
            "SYSTEM_SECURE"
        } else {
            "NO_ACTIVE_LISTENERS"
        }
    };

    let table = move || {
        view! {
            <div class="flex-1 overflow-auto bg-background">
                <table class="w-full border-collapse">
                    <thead class="sticky top-0 bg-background border-b-2 border-border z-10">
                        <tr>
                            <HeaderCell column=SortBy::Danger label=Key::TableStatus class="w-20" />
                            <HeaderCell column=SortBy::Port label=Key::TablePort class="w-28" />
                            <HeaderCell column=SortBy::Process label=Key::TableProcess />
                            <HeaderCell column=SortBy::Pid label=Key::TablePid class="w-24" />
                            <HeaderCell column=SortBy::Type label=Key::TableType class="w-32" />
                            <th class="px-6 py-4 text-left text-xs font-bold text-muted-foreground uppercase tracking-widest w-24">"Resources"</th>
                            <th class="px-6 py-4 text-left text-xs font-bold text-muted-foreground uppercase tracking-widest">"Address"</th>
                            <th class="px-6 py-4 text-right text-xs font-bold text-muted-foreground uppercase tracking-widest w-40">"CMD"</th>
                        </tr>
                    </thead>
                    <tbody class="divide-y divide-border font-mono text-sm">
                        <For
                            each=move || app.visible_ports.get()
                            // Keyed on every field, so a refresh rebuilds only rows whose data changed
                            // and leaves the hovered row's DOM (and its action buttons) in place.
                            key=|p| format!("{p:?}")
                            children=row
                        />
                    </tbody>
                </table>
            </div>
        }
    };

    view! {
        <Show
            when=move || !app.loading.get()
            fallback=|| view! {
                <div class="flex-1 flex items-center justify-center">
                    <div class="flex flex-col items-center gap-4">
                        <div class="w-12 h-12 border-4 border-muted border-t-primary animate-spin"></div>
                        <span class="text-primary font-bold tracking-widest text-sm">"SCANNING_system..."</span>
                    </div>
                </div>
            }
        >
            <Show
                when=move || app.visible_ports.with(|p| !p.is_empty())
                fallback=move || view! {
                    <div class="flex-1 flex flex-col items-center justify-center text-muted-foreground font-mono">
                        <div class="text-6xl mb-6 opacity-20 font-bold">"404"</div>
                        <h3 class="text-xl font-bold text-foreground mb-2">"NO_PORTS_FOUND"</h3>
                        <p class="text-sm">{empty_hint}</p>
                    </div>
                }
            >
                {table}
            </Show>
        </Show>
    }
}
