use super::dashboard::nice_ticks;
use crate::ipc;
use killerport_shared::HistoryEntry;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde::Serialize;
use std::collections::BTreeMap;
use std::time::Duration;

const STAT_CARD: &str = "rounded-lg border text-card-foreground shadow-sm p-6 bg-card/50 backdrop-blur border-border/50";

/// `HH:mm` or `HH:mm:ss` in local time from the backend's RFC 3339 string.
fn clock(ts: &str, seconds: bool) -> String {
    let d = js_sys::Date::new(&ts.into());
    let hm = format!("{:02}:{:02}", d.get_hours(), d.get_minutes());
    if seconds {
        format!("{hm}:{:02}", d.get_seconds())
    } else {
        hm
    }
}

/// Top five ports by kill count; ties keep ascending port order, as JS object keys did.
fn top_ports(history: &[HistoryEntry]) -> Vec<(u16, usize)> {
    let mut counts = BTreeMap::new();
    for e in history {
        *counts.entry(e.port).or_insert(0usize) += 1;
    }
    let mut out: Vec<_> = counts.into_iter().collect();
    out.sort_by_key(|p| std::cmp::Reverse(p.1));
    out.truncate(5);
    out
}

#[component]
pub fn HistoryPage() -> impl IntoView {
    let history = RwSignal::new(Vec::<HistoryEntry>::new());
    let loading = RwSignal::new(true);

    let fetch = move || {
        spawn_local(async move {
            #[derive(Serialize)]
            struct Args {
                limit: u32,
            }
            match ipc::invoke::<Vec<HistoryEntry>>("get_history", Args { limit: 100 }).await {
                Ok(h) => history.set(h),
                Err(e) => leptos::logging::error!("Failed to fetch history: {e}"),
            }
            loading.set(false);
        })
    };
    fetch();
    let tick = set_interval_with_handle(fetch, Duration::from_secs(5)).ok();
    on_cleanup(move || {
        if let Some(t) = tick {
            t.clear();
        }
    });

    let top = Memo::new(move |_| history.with(|h| top_ports(h)));

    view! {
        <Show
            when=move || !(loading.get() && history.with(Vec::is_empty))
            fallback=|| view! {
                <div class="flex items-center justify-center h-full text-muted-foreground animate-pulse">
                    "Loading history..."
                </div>
            }
        >
            <div class="space-y-6 animate-fade-in">
                <div class="flex items-center justify-between">
                    <h2 class="text-2xl font-bold tracking-tight text-foreground">"Port Usage History"</h2>
                    <span class="text-xs text-muted-foreground">"Auto-updating every 5s"</span>
                </div>

                <div class="grid gap-4 md:grid-cols-3">
                    <div class=STAT_CARD>
                        <div class="text-sm font-medium text-muted-foreground">"Total Processes Killed"</div>
                        <div class="mt-2 text-3xl font-bold text-primary">{move || history.with(Vec::len)}</div>
                    </div>
                    <div class=STAT_CARD>
                        <div class="text-sm font-medium text-muted-foreground">"Most Active Port"</div>
                        <div class="mt-2 text-3xl font-bold text-destructive">
                            {move || top.with(|t| t.first().map_or("-".to_string(), |p| p.0.to_string()))}
                        </div>
                    </div>
                    <div class=STAT_CARD>
                        <div class="text-sm font-medium text-muted-foreground">"Recent Activity"</div>
                        <div class="mt-2 text-3xl font-bold text-blue-400">
                            {move || history.with(|h| h.first().map_or("-".to_string(), |e| clock(&e.timestamp, false)))}
                        </div>
                    </div>
                </div>

                <div class="grid gap-6 md:grid-cols-2">
                    <div class=STAT_CARD>
                        <h3 class="mb-4 text-lg font-semibold">"Top 5 Killed Ports"</h3>
                        <div class="h-[250px] w-full">{move || top.with(|t| kills_chart(t))}</div>
                    </div>

                    <div class=format!("{STAT_CARD} overflow-hidden")>
                        <h3 class="mb-4 text-lg font-semibold">"Recent Kills"</h3>
                        <div class="relative overflow-x-auto">
                            <table class="w-full text-sm text-left">
                                <thead class="text-xs text-muted-foreground uppercase bg-secondary/50">
                                    <tr>
                                        <th class="px-4 py-3 rounded-tl-lg">"Time"</th>
                                        <th class="px-4 py-3">"Process"</th>
                                        <th class="px-4 py-3">"Port"</th>
                                        <th class="px-4 py-3 rounded-tr-lg">"PID"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {move || history.with(|h| h.iter().take(7).map(|e| view! {
                                        <tr class="border-b border-border/40 hover:bg-muted/50 transition-colors">
                                            <td class="px-4 py-3 font-mono text-xs">{clock(&e.timestamp, true)}</td>
                                            <td class="px-4 py-3 font-medium text-foreground">{e.process_name.clone()}</td>
                                            <td class="px-4 py-3 text-destructive font-mono">{e.port}</td>
                                            <td class="px-4 py-3 text-muted-foreground font-mono">{e.pid}</td>
                                        </tr>
                                    }).collect_view())}
                                    <Show when=move || history.with(Vec::is_empty)>
                                        <tr>
                                            <td colspan="4" class="px-4 py-8 text-center text-muted-foreground">
                                                "No history recorded yet"
                                            </td>
                                        </tr>
                                    </Show>
                                </tbody>
                            </table>
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}

/// The recharts bar chart: Y ticks on the left, "Port N" along the bottom, the leader in red.
fn kills_chart(data: &[(u16, usize)]) -> impl IntoView {
    let n = data.len();
    let ticks = nice_ticks(data.iter().map(|d| d.1 as f64).fold(0.0, f64::max));
    let top = ticks[4];
    let pct = |v: f64| 100.0 - v / top * 100.0;
    let bands = data
        .iter()
        .enumerate()
        .map(|(i, (port, count))| {
            let (w, x) = (100.0 / n as f64, i as f64 * 100.0 / n as f64);
            let h = *count as f64 / top * 100.0;
            let fill = if i == 0 { "var(--color-destructive)" } else { "var(--color-primary)" };
            view! {
                <g class="group">
                    // Hover band stands in for recharts' tooltip cursor.
                    <rect x=format!("{x}%") y="0" width=format!("{w}%") height="100%" fill="transparent" class="group-hover:fill-white/5" />
                    <rect
                        x=format!("{}%", x + w * 0.1)
                        y=format!("{}%", 100.0 - h)
                        width=format!("{}%", w * 0.8)
                        height=format!("{h}%")
                        rx="4"
                        fill=fill
                    />
                    <title>{format!("Port {port}\ncount : {count}")}</title>
                </g>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col h-full text-[12px] text-muted-foreground">
            <div class="flex flex-1 min-h-0 pt-[5px] pr-[5px]">
                <svg width="60" class="h-full shrink-0" overflow="visible">
                    {ticks.iter().map(|t| view! {
                        <text x="52" y=format!("{}%", pct(*t)) text-anchor="end" dominant-baseline="middle" fill="currentColor">
                            {t.to_string()}
                        </text>
                    }).collect_view()}
                </svg>
                <svg class="flex-1 h-full">
                    <g stroke="rgba(255,255,255,0.1)" stroke-dasharray="3 3">
                        {ticks.iter().map(|t| view! { <line x1="0" x2="100%" y1=format!("{}%", pct(*t)) y2=format!("{}%", pct(*t)) /> }).collect_view()}
                        {(0..n).map(|i| {
                            let c = format!("{}%", (i as f64 + 0.5) / n as f64 * 100.0);
                            view! { <line x1=c.clone() x2=c y1="0" y2="100%" /> }
                        }).collect_view()}
                    </g>
                    {bands}
                </svg>
            </div>
            <div class="flex h-[30px] pl-[60px] pr-[5px] pt-2">
                {data.iter().map(|(port, _)| view! { <div class="flex-1 text-center truncate">{format!("Port {port}")}</div> }).collect_view()}
            </div>
        </div>
    }
}
