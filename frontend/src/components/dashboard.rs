use crate::icons::Icon;
use crate::state::use_app;
use crate::ui::{Svg, CARD};
use killerport_shared::health::to_fixed_1;
use killerport_shared::{count_by_type, PortInfo, SecurityLevel};
use leptos::prelude::*;
use std::f64::consts::PI;

/// Pie slice colours in the React `COLORS` object's order: system, web, db, dev, other.
const PIE_COLORS: [&str; 5] = ["#3b82f6", "#10b981", "#f59e0b", "#8b5cf6", "#9ca3af"];
/// recharts' default tick colour.
const TICK: &str = "#666";

#[derive(Clone, PartialEq)]
struct Stats {
    top_cpu: Vec<(String, f64)>,
    /// Name, parsed MB value, and the raw string the tooltip shows.
    top_mem: Vec<(String, f64, String)>,
    types: Vec<(String, usize)>,
}

fn stats(ports: &[PortInfo]) -> Stats {
    let mut top_cpu: Vec<(String, f64)> = ports
        .iter()
        .filter_map(|p| p.cpu_usage.map(|c| (p.process_name.clone(), f64::from(c))))
        .collect();
    top_cpu.sort_by(|a, b| b.1.total_cmp(&a.1));
    top_cpu.truncate(5);

    let mut top_mem: Vec<(String, f64, String)> = ports
        .iter()
        .filter_map(|p| {
            p.memory_usage
                .as_ref()
                .filter(|m| !m.is_empty())
                .map(|m| (p, m))
        })
        .map(|(p, m)| {
            let val = m
                .split(' ')
                .next()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            (p.process_name.clone(), val, m.clone())
        })
        .collect();
    top_mem.sort_by(|a, b| b.1.total_cmp(&a.1));
    top_mem.truncate(5);

    let types = count_by_type(ports)
        .into_iter()
        .map(|(t, n)| (if t.is_empty() { "Other".to_string() } else { t }, n))
        .collect();
    Stats {
        top_cpu,
        top_mem,
        types,
    }
}

/// Five evenly spaced "nice" ticks from 0, the way recharts picks an auto domain.
pub(super) fn nice_ticks(max: f64) -> Vec<f64> {
    let raw = if max > 0.0 { max / 4.0 } else { 0.25 };
    let mag = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0]
        .iter()
        .map(|m| m * mag)
        .find(|s| *s >= raw)
        .unwrap_or(10.0 * mag);
    (0..5)
        .map(|i| ((i as f64 * step) * 1e6).round() / 1e6)
        .collect()
}

/// Centre of band `i` of `n`, as a percentage of the plot.
fn band(i: usize, n: usize) -> f64 {
    (i as f64 + 0.5) / n as f64 * 100.0
}

#[component]
pub fn Dashboard() -> impl IntoView {
    let app = use_app();
    let stats = Memo::new(move |_| app.ports.with(|p| stats(p)));
    let health = move || match SecurityLevel::of_score(app.danger_counts.get().security_score()) {
        SecurityLevel::Good => ("Good", "text-green-500"),
        SecurityLevel::Moderate => ("Moderate", "text-yellow-500"),
        SecurityLevel::Poor => ("Poor", "text-red-500"),
    };

    view! {
        <div class="flex-1 overflow-y-auto p-6 space-y-6">
            <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
                <StatsCard
                    title="Active Ports"
                    value=Signal::derive(move || app.ports.with(Vec::len).to_string())
                    icon=Icon::Activity
                />
                <StatsCard
                    title="Top CPU Process"
                    value=Signal::derive(move || stats.with(|s| s.top_cpu.first().map_or("N/A".into(), |c| c.0.clone())))
                    sub_value=Signal::derive(move || stats.with(|s| s.top_cpu.first().map(|c| format!("{}%", to_fixed_1(c.1 as f32)))))
                    icon=Icon::Cpu
                />
                <StatsCard
                    title="Top Mem Process"
                    value=Signal::derive(move || stats.with(|s| s.top_mem.first().map_or("N/A".into(), |m| m.0.clone())))
                    sub_value=Signal::derive(move || stats.with(|s| s.top_mem.first().map(|m| m.2.clone())))
                    icon=Icon::Database
                />
                <StatsCard
                    title="System Health"
                    value=Signal::derive(move || health().0.to_string())
                    icon=Icon::Shield
                    class=Signal::derive(move || health().1.to_string())
                />
            </div>

            <div class="h-[400px] mb-6">
                <div class="rounded-lg border text-card-foreground shadow-sm h-full flex flex-col overflow-hidden bg-background/50 border-primary/20">
                    <div class="flex flex-col space-y-1.5 py-3 px-4 border-b border-border/50 bg-muted/20">
                        <h3 class="leading-none tracking-tight text-sm font-medium flex items-center gap-2">
                            <Svg icon=Icon::Activity size=14 class="text-primary" />
                            "Network Visualizer"
                        </h3>
                    </div>
                    <div class="flex-1 p-0 relative">
                        <NetworkGraph />
                    </div>
                </div>
            </div>

            <div class="grid grid-cols-1 lg:grid-cols-2 gap-6 h-[400px]">
                <div class=format!("{CARD} flex flex-col")>
                    <div class="flex flex-col space-y-1.5 p-6">
                        <h3 class="leading-none tracking-tight text-sm font-medium">"Top CPU Consumers"</h3>
                    </div>
                    <div class="p-6 pt-0 flex-1 min-h-0">
                        {move || stats.with(|s| cpu_chart(&s.top_cpu))}
                    </div>
                </div>

                <div class=format!("{CARD} flex flex-col")>
                    <div class="flex flex-col space-y-1.5 p-6">
                        <h3 class="leading-none tracking-tight text-sm font-medium">"Process Distribution"</h3>
                    </div>
                    <div class="p-6 pt-0 flex-1 min-h-0">
                        {move || stats.with(|s| pie_chart(&s.types))}
                    </div>
                </div>
            </div>

            <div class="grid grid-cols-1 gap-6 h-[300px]">
                <div class=format!("{CARD} flex flex-col")>
                    <div class="flex flex-col space-y-1.5 p-6">
                        <h3 class="leading-none tracking-tight text-sm font-medium">"Top Memory Consumers"</h3>
                    </div>
                    <div class="p-6 pt-0 flex-1 min-h-0">
                        {move || stats.with(|s| mem_chart(&s.top_mem))}
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
fn StatsCard(
    title: &'static str,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] sub_value: Signal<Option<String>>,
    icon: Icon,
    #[prop(optional, into)] class: Signal<String>,
) -> impl IntoView {
    view! {
        <div class=CARD>
            <div class="p-6 flex items-center justify-between space-y-0">
                <div class="space-y-1">
                    <p class="text-xs font-medium text-muted-foreground">{title}</p>
                    <div class="flex items-baseline gap-2">
                        <h2 class=move || format!("text-2xl font-bold {}", class.get())>{move || value.get()}</h2>
                        {move || sub_value.get().map(|s| view! { <span class="text-xs text-muted-foreground">{s}</span> })}
                    </div>
                </div>
                <div class="p-2 bg-muted rounded-full opacity-70">
                    <Svg icon=icon size=20 />
                </div>
            </div>
        </div>
    }
}

/// Horizontal bars (recharts `layout="vertical"`), category axis on the left.
fn cpu_chart(data: &[(String, f64)]) -> impl IntoView {
    let n = data.len();
    let top = nice_ticks(data.iter().map(|d| d.1).fold(0.0, f64::max))[4];
    let labels = data
        .iter()
        .map(|(name, _)| {
            view! {
                <div class="flex-1 flex items-center justify-end pr-2 text-[12px] truncate" style=format!("color: {TICK}")>
                    {name.clone()}
                </div>
            }
        })
        .collect_view();
    let bars = data
        .iter()
        .enumerate()
        .map(|(i, (name, v))| {
            let tip = format!("{name}\nCPU : {}%", to_fixed_1(*v as f32));
            view! {
                <rect
                    x="0"
                    y=format!("{}%", band(i, n))
                    width=format!("{}%", v / top * 100.0)
                    height="20"
                    rx="4"
                    transform="translate(0,-10)"
                    fill="#ef4444"
                >
                    <title>{tip}</title>
                </rect>
            }
        })
        .collect_view();
    view! {
        <div class="flex h-full py-[5px] pl-[20px] pr-[5px]">
            <div class="w-[100px] shrink-0 flex flex-col border-r" style=format!("border-color: {TICK}")>{labels}</div>
            <svg class="flex-1 h-full">
                <g stroke="#ccc" stroke-dasharray="3 3" opacity="0.1">
                    {(0..5).map(|t| view! { <line x1=format!("{}%", t * 25) x2=format!("{}%", t * 25) y1="0" y2="100%" /> }).collect_view()}
                    {(0..n).map(|i| view! { <line x1="0" x2="100%" y1=format!("{}%", band(i, n)) y2=format!("{}%", band(i, n)) /> }).collect_view()}
                </g>
                {bars}
            </svg>
        </div>
    }
}

/// Vertical bars, names along the bottom, value axis hidden.
fn mem_chart(data: &[(String, f64, String)]) -> impl IntoView {
    let n = data.len();
    let top = nice_ticks(data.iter().map(|d| d.1).fold(0.0, f64::max))[4];
    let bars = data
        .iter()
        .enumerate()
        .map(|(i, (name, v, display))| {
            let h = v / top * 100.0;
            let tip = format!("{name}\nMemory : {display}");
            view! {
                <rect
                    x=format!("{}%", band(i, n))
                    y=format!("{}%", 100.0 - h)
                    width="30"
                    height=format!("{h}%")
                    rx="4"
                    transform="translate(-15,0)"
                    fill="#3b82f6"
                >
                    <title>{tip}</title>
                </rect>
            }
        })
        .collect_view();
    view! {
        <div class="flex flex-col h-full pt-[5px] px-[5px]">
            <svg class="flex-1 min-h-0 w-full">
                <g stroke="#ccc" stroke-dasharray="3 3" opacity="0.1">
                    {(0..5).map(|t| view! { <line x1="0" x2="100%" y1=format!("{}%", 100 - t * 25) y2=format!("{}%", 100 - t * 25) /> }).collect_view()}
                    {(0..n).map(|i| view! { <line x1=format!("{}%", band(i, n)) x2=format!("{}%", band(i, n)) y1="0" y2="100%" /> }).collect_view()}
                </g>
                {bars}
            </svg>
            <div class="flex h-[30px] border-t pt-1" style=format!("border-color: {TICK}")>
                {data.iter().map(|(name, _, _)| view! {
                    <div class="flex-1 text-center text-[12px] truncate" style=format!("color: {TICK}")>{name.clone()}</div>
                }).collect_view()}
            </div>
        </div>
    }
}

/// One annulus slice; angles in degrees, counter-clockwise from 3 o'clock like recharts.
fn sector(inner: f64, outer: f64, start: f64, end: f64) -> String {
    let pt = |r: f64, a: f64| (r * (-a * PI / 180.0).cos(), r * (-a * PI / 180.0).sin());
    let large = u8::from(end - start > 180.0);
    let (os, oe, ie, is) = (
        pt(outer, start),
        pt(outer, end),
        pt(inner, end),
        pt(inner, start),
    );
    format!(
        "M {} {} A {outer} {outer} 0 {large} 0 {} {} L {} {} A {inner} {inner} 0 {large} 1 {} {} Z",
        os.0, os.1, oe.0, oe.1, ie.0, ie.1, is.0, is.1
    )
}

fn pie_chart(data: &[(String, usize)]) -> impl IntoView {
    const PAD: f64 = 5.0;
    let total: usize = data.iter().map(|d| d.1).sum();
    let span = 360.0 - PAD * data.len() as f64;
    let mut start = 0.0;
    let slices = data
        .iter()
        .enumerate()
        .map(|(i, (name, n))| {
            let end = start + span * *n as f64 / total as f64;
            let d = sector(60.0, 80.0, start, end);
            start = end + PAD;
            view! {
                <path d=d fill=PIE_COLORS[i % PIE_COLORS.len()] stroke="#fff">
                    <title>{format!("{name} : {n}")}</title>
                </path>
            }
        })
        .collect_view();
    view! {
        <svg class="w-full h-full">
            <svg x="50%" y="50%" overflow="visible">{slices}</svg>
        </svg>
    }
}

#[derive(Clone, PartialEq)]
struct Node {
    pid: u32,
    port: u16,
    parent: Option<u32>,
    name: String,
    dangerous: bool,
    x: f64,
    y: f64,
}

/// The React "V2 mock layout": roots on an inner ring, children on an outer
/// ring, each jittered at random by up to 20 px.
fn layout(ports: &[PortInfo]) -> Vec<Node> {
    let (cx, cy) = (400.0, 250.0);
    // A JS Map keyed by pid: a repeated pid keeps its first slot but takes the last value.
    let mut nodes: Vec<&PortInfo> = Vec::new();
    for p in ports {
        match nodes.iter().position(|n| n.pid == p.pid) {
            Some(i) => nodes[i] = p,
            None => nodes.push(p),
        }
    }
    let has = |pid: u32| nodes.iter().any(|n| n.pid == pid);
    nodes
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let parent = p.parent_pid.filter(|pp| *pp != 0 && has(*pp));
            let radius = if parent.is_some() { 180.0 } else { 80.0 };
            let angle = i as f64 / ports.len() as f64 * 2.0 * PI;
            let jitter = || js_sys::Math::random() * 40.0 - 20.0;
            Node {
                pid: p.pid,
                port: p.port,
                parent,
                name: p.process_name.clone(),
                dangerous: p.is_dangerous,
                x: cx + angle.cos() * radius + jitter(),
                y: cy + angle.sin() * radius + jitter(),
            }
        })
        .collect()
}

#[component]
fn NetworkGraph() -> impl IntoView {
    let app = use_app();
    let nodes = Memo::new(move |_| app.ports.with(|p| layout(p)));
    let node = move |pid: u32| nodes.with(|ns| ns.iter().find(|n| n.pid == pid).cloned());

    let links = move || {
        nodes.with(|ns| {
            ns.iter()
                .filter_map(|n| {
                    let parent = ns.iter().find(|p| Some(p.pid) == n.parent)?;
                    Some(view! {
                        <line
                            x1=parent.x
                            y1=parent.y
                            x2=n.x
                            y2=n.y
                            stroke="rgba(100, 116, 139, 0.4)"
                            stroke-width="2"
                            stroke-dasharray="4"
                        />
                    })
                })
                .collect_view()
        })
    };

    view! {
        <div class="w-full h-[500px] bg-black/20 rounded-xl border border-border/50 relative overflow-hidden group">
            <div class="absolute inset-0 flex items-center justify-center pointer-events-none opacity-20">
                <div class="w-[300px] h-[300px] border border-primary/20 rounded-full animate-spin-slow"></div>
                <div class="absolute w-[500px] h-[500px] border border-primary/10 rounded-full animate-reverse-spin"></div>
            </div>

            <svg class="w-full h-full">
                {links}
                // Keyed by pid so a refresh moves existing nodes instead of re-playing their entry animation.
                <For each=move || nodes.with(|ns| ns.iter().map(|n| n.pid).collect::<Vec<_>>()) key=|pid| *pid let(pid)>
                    <g>
                        <foreignObject
                            x=move || node(pid).map_or(0.0, |n| n.x - 20.0)
                            y=move || node(pid).map_or(0.0, |n| n.y - 20.0)
                            width="40"
                            height="40"
                        >
                            <div
                                class=move || format!(
                                    "w-10 h-10 rounded-full flex items-center justify-center text-[10px] font-bold border-2 shadow-lg cursor-pointer transition-colors animate-scale-in hover:scale-150 {}",
                                    if node(pid).is_some_and(|n| n.dangerous) {
                                        "bg-destructive/20 border-destructive text-destructive shadow-destructive/20"
                                    } else {
                                        "bg-primary/20 border-primary text-primary shadow-primary/20"
                                    }
                                )
                                title=move || node(pid).map(|n| format!("{} (PID: {})", n.name, n.pid))
                            >
                                {move || node(pid).map(|n| n.port)}
                            </div>
                        </foreignObject>
                    </g>
                </For>
            </svg>

            <div class="absolute bottom-4 right-4 bg-background/80 backdrop-blur p-2 rounded border border-border text-xs">
                {move || format!("Visualizing {} Active Processes", app.ports.with(Vec::len))}
            </div>
        </div>
    }
}
