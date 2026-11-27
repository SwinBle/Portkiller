use crate::icons::Icon;
use crate::state::use_app;
use crate::ui::{Badge, BadgeVariant, Button, Size, Svg, Variant, CARD, CARD_CONTENT, CARD_HEADER};
use killerport_shared::health::to_fixed_1;
use killerport_shared::health::{self, HealthStatus, Severity};
use killerport_shared::{known_ports, DangerLevel, PortInfo};
use leptos::prelude::*;
use std::time::Duration;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    // web-sys is built without the Clipboard feature; this is the one call needed.
    #[wasm_bindgen(js_namespace = ["navigator", "clipboard"], js_name = writeText)]
    fn clipboard_write_text(text: &str) -> js_sys::Promise;
}

// The shadcn classes merged by tailwind-merge: the size/text/gap utilities a caller
// passed replaced the defaults, so the defaults are left out here.
const BTN_CORE: &str = "inline-flex items-center justify-center whitespace-nowrap rounded-md font-medium ring-offset-background transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0";
const CARD_TITLE_SM: &str =
    "leading-none tracking-tight text-sm font-medium flex items-center gap-2";
const CARD_BORDERLESS: &str = "rounded-lg text-card-foreground shadow-sm";

fn danger_icon(level: DangerLevel) -> Icon {
    match level {
        DangerLevel::Critical => Icon::ShieldX,
        DangerLevel::Warning => Icon::ShieldAlert,
        DangerLevel::Caution => Icon::Shield,
        DangerLevel::Safe => Icon::ShieldCheck,
    }
}

/// JS truthiness: `null`, `undefined` and `""` all hide the row.
fn present(v: &Option<String>) -> Option<String> {
    v.clone().filter(|s| !s.is_empty())
}

fn row(label: &'static str, value: impl IntoView, class: &'static str) -> impl IntoView {
    view! {
        <div class="flex justify-between">
            <span class="text-muted-foreground">{label}</span>
            <span class=class>{value}</span>
        </div>
    }
}

fn card_title(icon: Icon, title: impl IntoView) -> impl IntoView {
    view! {
        <div class=format!("{CARD_HEADER} pb-2")>
            <h3 class=CARD_TITLE_SM>
                <Svg icon size=14 />
                {title}
            </h3>
        </div>
    }
}

fn copy_block(
    text: String,
    field: &'static str,
    code_class: &'static str,
    copied: RwSignal<Option<&'static str>>,
) -> impl IntoView {
    let copy_text = text.clone();
    let copy = move |_| {
        let _ = clipboard_write_text(&copy_text);
        copied.set(Some(field));
        set_timeout(
            move || {
                let _ = copied.try_set(None);
            },
            Duration::from_secs(2),
        );
    };
    view! {
        <div class=CARD_CONTENT>
            <div class="flex items-start gap-2">
                <code class=code_class>{text}</code>
                <button
                    type="button"
                    class=format!("{BTN_CORE} gap-2 text-sm hover:bg-accent hover:text-accent-foreground h-7 w-7 shrink-0")
                    on:click=copy
                >
                    {move || {
                        let icon = if copied.get() == Some(field) { Icon::Check } else { Icon::Copy };
                        view! { <Svg icon size=12 /> }
                    }}
                </button>
            </div>
        </div>
    }
}

fn panel_content(port: PortInfo) -> impl IntoView {
    let app = use_app();
    let copied = RwSignal::new(None::<&'static str>);
    let report = health::analyze(&port);
    let knowledge = known_ports::lookup(port.port);
    let (pid, name) = (port.pid, port.process_name.clone());
    // Component children are closures; give them owned copies, not fields of `port`.
    let (protocol, kind) = (port.protocol.clone(), port.process_type.clone());

    let health_card = (report.status != HealthStatus::Healthy).then(|| {
        let critical = report.status == HealthStatus::Critical;
        let issues = report
            .issues
            .iter()
            .map(|issue| {
                let badge = match issue.severity {
                    Severity::Critical => "px-1.5 py-0.5 rounded uppercase font-bold text-[10px] bg-destructive text-destructive-foreground",
                    Severity::High => "px-1.5 py-0.5 rounded uppercase font-bold text-[10px] bg-orange-500 text-white",
                    Severity::Medium => "px-1.5 py-0.5 rounded uppercase font-bold text-[10px] bg-warning text-warning-foreground",
                    Severity::Low => "px-1.5 py-0.5 rounded uppercase font-bold text-[10px] bg-muted text-foreground",
                };
                view! {
                    <div class="flex items-start gap-2 text-xs">
                        <span class=badge>{issue.severity.as_str()}</span>
                        <span class="opacity-90">{issue.message.clone()}</span>
                    </div>
                }
            })
            .collect_view();
        view! {
            <div class=format!(
                "{CARD_BORDERLESS} border {}",
                if critical { "border-destructive/60 bg-destructive/10" } else { "border-warning/60 bg-warning/10" }
            )>
                <div class=format!("{CARD_HEADER} pb-2")>
                    <h3 class=CARD_TITLE_SM>
                        <Svg icon=Icon::Activity size=14 class=if critical { "text-destructive" } else { "text-warning" } />
                        <span>{format!("Anomaly Check: {}% Health", report.score)}</span>
                    </h3>
                </div>
                <div class=format!("{CARD_CONTENT} space-y-2")>{issues}</div>
            </div>
        }
    });

    let knowledge_card = knowledge.map(|k| {
        view! {
            <div class=format!("{CARD_BORDERLESS} border border-indigo-500/30 bg-indigo-500/5")>
                <div class=format!("{CARD_HEADER} pb-2")>
                    <h3 class=format!("{CARD_TITLE_SM} text-indigo-400")>
                        <Svg icon=Icon::BrainCircuit size=14 />
                        "Smart Analysis"
                    </h3>
                </div>
                <div class=format!("{CARD_CONTENT} space-y-1 text-sm")>
                    <div class="flex justify-between font-medium">
                        <span>{k.service}</span>
                    </div>
                    <p class="text-muted-foreground text-xs leading-relaxed">{k.description}</p>
                </div>
            </div>
        }
    });

    let risk_card = (port.danger_level > DangerLevel::Safe).then(|| {
        let tint = match port.danger_level {
            DangerLevel::Critical => format!("{CARD_BORDERLESS} border border-destructive/50 bg-destructive/5"),
            DangerLevel::Warning => format!("{CARD_BORDERLESS} border border-warning/50 bg-warning/5"),
            _ => format!("{CARD} border"),
        };
        let text = present(&port.danger_description)
            .or_else(|| present(&port.security_recommendation))
            .unwrap_or_else(|| "Consider reviewing this port.".into());
        view! {
            <div class=tint>
                {card_title(danger_icon(port.danger_level), format!("Risk: {}", port.danger_level.label()))}
                <div class=CARD_CONTENT>
                    <p class="text-sm text-muted-foreground">{text}</p>
                </div>
            </div>
        }
    });

    let path_card = present(&port.process_path).map(|path| {
        view! {
            <div class=CARD>
                {card_title(Icon::Folder, "Executable")}
                {copy_block(path, "path", "flex-1 text-xs bg-muted p-2 rounded break-all", copied)}
            </div>
        }
    });

    let cmd_card = present(&port.command_line).map(|cmd| view! {
        <div class=CARD>
            {card_title(Icon::Terminal, "Command Line")}
            {copy_block(cmd, "cmd", "flex-1 text-xs bg-muted p-2 rounded break-all whitespace-pre-wrap", copied)}
        </div>
    });

    let footer = if port.is_protected {
        view! {
            <div class="flex items-center justify-center gap-2 py-2 text-muted-foreground">
                <Svg icon=Icon::Shield size=14 />
                <span class="text-sm">"Protected System Process"</span>
            </div>
        }
        .into_any()
    } else {
        view! {
            <Button variant=Variant::Destructive class="w-full" on_click=move || app.request_kill(pid, name.clone())>
                <Svg icon=Icon::Skull size=16 class="mr-2" />
                "Kill Process"
            </Button>
        }
        .into_any()
    };

    view! {
        <div class="flex items-center justify-between p-4 border-b border-border">
            <div class="flex items-center gap-3">
                <span class="text-2xl font-mono font-bold text-foreground">{port.port}</span>
                <Badge variant=BadgeVariant::Outline class="uppercase text-xs">{protocol}</Badge>
            </div>
            <Button variant=Variant::Ghost size=Size::Icon on_click=move || app.selected.set(None)>
                <Svg icon=Icon::X size=16 />
            </Button>
        </div>

        <div class="flex-1 overflow-y-auto p-4 space-y-4">
            <AiAnalyzer port=port.clone() />

            <div class=CARD>
                {card_title(Icon::Terminal, "Process")}
                <div class=format!("{CARD_CONTENT} space-y-2 text-sm")>
                    {row("Name", port.process_name.clone(), "font-medium")}
                    {row("PID", port.pid, "font-mono")}
                    {row("User", port.user.clone(), "")}
                    {present(&port.start_time).map(|t| row("Started", t, ""))}
                    {port.cpu_usage.map(|c| row(
                        "CPU",
                        format!("{}%", to_fixed_1(c)),
                        if c > 10.0 { "text-warning" } else { "" },
                    ))}
                    {present(&port.memory_usage).map(|m| row("Memory", m, ""))}
                </div>
            </div>

            {health_card}
            {knowledge_card}

            <div class=CARD>
                {card_title(Icon::Globe, "Connection")}
                <div class=format!("{CARD_CONTENT} space-y-2 text-sm")>
                    {row("Address", port.address.clone(), "font-mono")}
                    {row("State", port.state.clone(), "")}
                    <div class="flex justify-between">
                        <span class="text-muted-foreground">"Type"</span>
                        <Badge variant=BadgeVariant::Secondary class="capitalize">{kind}</Badge>
                    </div>
                </div>
            </div>

            {risk_card}
            {path_card}
            {cmd_card}
        </div>

        <div class="p-4 border-t border-border">{footer}</div>
    }
}

#[component]
pub fn PortDetailPanel() -> impl IntoView {
    let app = use_app();
    // The aside stays mounted while the selection changes, so the slide-in plays once
    // per opening, as the single framer-motion instance did.
    view! {
        <aside class="w-[380px] h-full border-l border-border bg-card flex flex-col animate-slide-in-right">
            {move || app.selected.get().map(panel_content)}
        </aside>
    }
}

#[component]
fn AiAnalyzer(port: PortInfo) -> impl IntoView {
    let analyzing = RwSignal::new(false);
    let insight = RwSignal::new(None::<String>);
    let is_dangerous = port.is_dangerous;

    let analyze = move |_| {
        analyzing.set(true);
        insight.set(None);
        let port = port.clone();
        // Mock AI delay, as in the React build. try_set: the panel may be gone by then.
        set_timeout(
            move || {
                let _ = analyzing.try_set(false);
                let _ = insight.try_set(Some(mock_insight(&port)));
            },
            Duration::from_millis(1500),
        );
    };

    view! {
        <div class="mt-4 p-4 rounded-lg border border-border bg-card/50">
            <div class="flex items-center justify-between mb-3">
                <h3 class="text-sm font-medium flex items-center gap-2">
                    <Svg icon=Icon::Bot size=16 class="text-purple-500" />
                    "AI Diagnostics"
                </h3>
                <Show when=move || insight.with(Option::is_none) && !analyzing.get()>
                    <button
                        type="button"
                        class=format!("{BTN_CORE} bg-secondary text-secondary-foreground hover:bg-secondary/80 px-3 h-7 text-xs gap-1.5")
                        on:click=analyze.clone()
                    >
                        <Svg icon=Icon::Sparkles size=12 />
                        " Analyze"
                    </button>
                </Show>
            </div>

            <Show when=move || analyzing.get()>
                <div class="flex items-center gap-3 text-sm text-muted-foreground animate-pulse">
                    <div class="w-4 h-4 border-2 border-purple-500 border-t-transparent rounded-full animate-spin"></div>
                    "Analyzing process behavior..."
                </div>
            </Show>

            {move || insight.get().map(|text| view! {
                <div class="space-y-3 animate-fade-in">
                    <div class="text-sm bg-purple-500/10 border border-purple-500/20 p-3 rounded-md text-foreground/90 leading-relaxed">
                        {text}
                    </div>
                    <div class="flex gap-2">
                        {if is_dangerous {
                            view! {
                                <div class="flex items-center gap-1.5 text-xs text-destructive bg-destructive/10 px-2 py-1 rounded">
                                    <Svg icon=Icon::AlertTriangle size=12 />
                                    " High Risk"
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div class="flex items-center gap-1.5 text-xs text-green-500 bg-green-500/10 px-2 py-1 rounded">
                                    <Svg icon=Icon::CheckCircle2 size=12 />
                                    " Safe"
                                </div>
                            }.into_any()
                        }}
                        <button
                            type="button"
                            class=format!("{BTN_CORE} gap-2 hover:bg-accent hover:text-accent-foreground px-3 h-6 text-[10px] ml-auto")
                            on:click=move |_| insight.set(None)
                        >
                            "Clear"
                        </button>
                    </div>
                </div>
            })}
        </div>
    }
}

fn mock_insight(port: &PortInfo) -> String {
    let cmd = port.command_line.as_deref().unwrap_or("").to_lowercase();
    let name = port.process_name.to_lowercase();
    let has = |s: &str| cmd.contains(s);

    let fixed = if has("vite") {
        "This is a **Vite** development server. Fast, lightweight, and likely hosting a React or Vue frontend."
    } else if has("next") && has("start") {
        "This is a **Next.js** production server."
    } else if has("next") && has("dev") {
        "This is a **Next.js** development environment. It supports hot-reloading."
    } else if has("create-react-app") || has("react-scripts") {
        "This is a standard **Create React App** dev server."
    } else if has("manage.py") && has("runserver") {
        "This is a **Django** development server. Ensure your database is also running."
    } else if has("uvicorn") || has("gunicorn") {
        "This is a modern **Python ASGI Server** (FastAPI/Django). Likely an API backend."
    } else if has("flask") {
        "This is a **Flask** micro-web framework server."
    } else if has("spring") || (has("java") && has("boot")) {
        "This is a **Spring Boot** application. Heavy-duty Java backend."
    } else if has("tomcat") {
        "This is an **Apache Tomcat** server."
    } else if name.contains("postgres") || has("postgres") {
        "This is your **PostgreSQL** database primary process. 🛑 Do not kill unless you want to stop the DB service."
    } else if name.contains("mysqld") || has("mysql") {
        "This is a **MySQL/MariaDB** database server."
    } else if name.contains("redis") {
        "This is a **Redis** in-memory cache server."
    } else if name.contains("docker-proxy") {
        let id = port
            .container_id
            .as_deref()
            .filter(|s| !s.is_empty())
            .map_or_else(|| "Unknown".to_string(), |s| s.chars().take(12).collect());
        return format!(
            "This is a **Docker Container** mapping. The actual process is inside a container. \n\nContainer ID: {id}"
        );
    } else if name.contains("chrome") || name.contains("msedge") {
        "This is a web browser process. Killing it will close active tabs."
    } else if port.port == 80 || port.port == 443 {
        "This process is listening on a standard HTTP/HTTPS port. It might be a system web server (IIS, Apache, Nginx)."
    } else if port.cpu_usage.is_some_and(|c| c > 10.0) {
        "⚠️ High CPU Usage detected (>10%). This process might be stuck in an infinite loop or performing heavy calculations."
    } else if port.is_protected {
        "🛡️ This is a shielded **System Process**. KillerPort prevents you from modifying it to protect OS stability."
    } else if !cmd.is_empty() {
        let head: String = cmd.chars().take(50).collect();
        return format!(
            "This appears to be a custom process running: `{head}...`.\n\nIt is serving traffic on port {}.",
            port.port
        );
    } else {
        return format!(
            "Process **{}** appears to be a standard user application running on port {}. No specific anomalies detected.",
            port.process_name, port.port
        );
    };
    fixed.to_string()
}
