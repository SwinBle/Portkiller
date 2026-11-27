use crate::i18n::Key;
use crate::icons::Icon;
use crate::ipc::{window, WindowAction};
use crate::state::{use_app, Lang, Modal};
use crate::ui::{button_class, Button, Size, Svg, Variant};
use killerport_shared::Category;
use leptos::prelude::*;
use leptos::task::spawn_local;

const ICON_BUTTON: &str =
    "rounded-none border-border hover:border-primary hover:text-primary transition-colors";

#[component]
pub fn Header() -> impl IntoView {
    let app = use_app();

    let filter_tab = move |key: Category, label: &'static str, count: Signal<usize>| {
        let active = move || app.category.get() == key;
        view! {
            <button
                on:click=move |_| app.category.set(key)
                class=move || format!(
                    "relative h-full flex items-center justify-center gap-2 px-4 transition-all duration-200 border-b-2 {}",
                    if active() {
                        "border-primary text-primary font-bold bg-primary/5"
                    } else {
                        "border-transparent text-muted-foreground hover:text-foreground hover:bg-muted font-medium"
                    }
                )
            >
                <span>{label}</span>
                <Show when=move || { count.get() > 0 }>
                    <span class=move || format!(
                        "text-[10px] leading-none px-1 py-0.5 {}",
                        if active() { "text-primary" } else { "text-muted-foreground" }
                    )>
                        {move || count.get()}
                    </span>
                </Show>
            </button>
        }
    };

    view! {
        <header class="h-16 flex items-center px-6 border-b border-border bg-background select-none">
            <div data-tauri-drag-region="" class="flex items-center gap-6 h-full mr-8">
                <span class="text-xl font-bold tracking-tighter text-foreground">"KILLERPORT"</span>
            </div>

            <div class="flex items-center gap-1 h-full">
                {filter_tab(Category::All, "ALL", Signal::derive(move || app.ports.with(Vec::len)))}
                {filter_tab(Category::Favorites, "FAV", Signal::derive(move || app.favorites.with(Vec::len)))}
                {filter_tab(Category::Watched, "WATCH", Signal::derive(move || app.watched.with(Vec::len)))}
                {filter_tab(Category::Dangerous, "RISK", Signal::derive(move || app.danger_counts.get().total))}
            </div>

            <div data-tauri-drag-region="" class="flex-1 h-full"></div>

            <div class="flex items-center gap-4">
                <div class="relative group">
                    <Svg
                        icon=Icon::Search
                        size=14
                        class="absolute left-3 top-1/2 -translate-y-1/2 text-muted-foreground group-focus-within:text-primary transition-colors"
                    />
                    <input
                        type="text"
                        class="w-48 bg-muted border border-transparent rounded-none py-2 pl-9 pr-8 text-sm text-foreground focus:outline-none focus:border-primary focus:bg-background transition-all placeholder:text-muted-foreground/50 font-mono"
                        placeholder="SEARCH_PID..."
                        prop:value=move || app.search.get()
                        on:input=move |ev| app.search.set(event_target_value(&ev))
                    />
                    <Show when=move || app.search.with(|s| !s.is_empty())>
                        <button
                            on:click=move |_| app.search.set(String::new())
                            class="absolute right-2 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
                        >
                            <Svg icon=Icon::X size=12 />
                        </button>
                    </Show>
                </div>

                // Not the shared Button: its class prop is static and this one spins while refreshing.
                <button
                    type="button"
                    on:click=move |_| spawn_local(app.refresh())
                    class=move || format!(
                        "{} {ICON_BUTTON} {}",
                        button_class(Variant::Outline, Size::Icon),
                        if app.refreshing.get() { "animate-spin text-primary border-primary" } else { "" }
                    )
                >
                    <Svg icon=Icon::RefreshCw size=14 />
                </button>

                <Button variant=Variant::Outline size=Size::Icon class=ICON_BUTTON on_click=move || app.open(Modal::RemoteAccess)>
                    <Svg icon=Icon::Smartphone size=14 />
                    <span class="sr-only">"Remote Control"</span>
                </Button>

                <Button variant=Variant::Outline size=Size::Icon class=ICON_BUTTON on_click=move || app.open(Modal::Settings)>
                    <Svg icon=Icon::Settings size=14 />
                    <span class="sr-only">"Settings"</span>
                </Button>

                <Button
                    variant=Variant::Outline
                    size=Size::Icon
                    class=ICON_BUTTON
                    on_click=move || app.lang.update(|l| *l = if *l == Lang::En { Lang::Th } else { Lang::En })
                >
                    <Svg icon=Icon::Languages size=14 />
                    <span class="sr-only">{move || app.t(Key::SettingsLanguage)}</span>
                </Button>

                <div class="flex items-center gap-1 pl-4 border-l border-border h-8">
                    <button
                        class="p-2 text-muted-foreground hover:text-foreground transition-colors"
                        on:click=move |_| window(WindowAction::Minimize)
                    >
                        <Svg icon=Icon::Minus size=14 />
                    </button>
                    <button
                        class="p-2 text-muted-foreground hover:text-foreground transition-colors"
                        on:click=move |_| window(WindowAction::ToggleMaximize)
                    >
                        <Svg icon=Icon::Square size=12 />
                    </button>
                    <button
                        class="p-2 text-muted-foreground hover:text-destructive transition-colors"
                        on:click=move |_| window(WindowAction::Hide)
                        title="Close to Tray"
                    >
                        <Svg icon=Icon::X size=14 />
                    </button>
                </div>
            </div>
        </header>
    }
}
