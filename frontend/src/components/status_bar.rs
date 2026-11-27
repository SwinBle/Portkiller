use crate::icons::Icon;
use crate::state::use_app;
use crate::ui::Svg;
use leptos::prelude::*;
use std::time::Duration;

fn clock() -> String {
    String::from(js_sys::Date::new_0().to_locale_time_string("default"))
}

#[component]
pub fn StatusBar() -> impl IntoView {
    let app = use_app();
    // The React footer only re-rendered with its parent; a 1 s tick keeps the clock honest.
    let now = RwSignal::new(clock());
    let tick = set_interval_with_handle(move || now.set(clock()), Duration::from_secs(1)).ok();
    on_cleanup(move || {
        if let Some(t) = tick {
            t.clear();
        }
    });
    let risks = move || app.danger_counts.get().total;

    view! {
        <footer class="h-8 flex items-center justify-between px-4 border-t border-border bg-card text-xs text-muted-foreground">
            <div class="flex items-center gap-4">
                <Show when=move || { risks() > 0 }>
                    <div class="flex items-center gap-1.5">
                        <Svg icon=Icon::AlertTriangle size=12 class="text-warning" />
                        <span>{move || format!("{} risk{}", risks(), if risks() == 1 { "" } else { "s" })}</span>
                    </div>
                </Show>
            </div>
            <div class="flex items-center gap-4">
                <Show when=move || app.settings.get().auto_refresh>
                    <div class="flex items-center gap-1.5">
                        <Svg icon=Icon::RefreshCw size=10 class="text-success" />
                        <span>{move || format!("Auto-refresh: {}s", app.settings.get().refresh_interval)}</span>
                    </div>
                </Show>
                <div class="flex items-center gap-1.5">
                    <Svg icon=Icon::Clock size=10 />
                    <span>{move || now.get()}</span>
                </div>
            </div>
        </footer>
    }
}
