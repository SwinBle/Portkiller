use crate::icons::Icon;
use crate::state::use_app;
use crate::storage;
use crate::ui::{button_class, Button, Dialog, Size, Svg, Variant, INPUT};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};

/// Same JSON shape the React build wrote, so saved profiles still load.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorkspaceProfile {
    id: String,
    name: String,
    whitelisted_ports: Vec<u16>,
}

fn default_profiles() -> Vec<WorkspaceProfile> {
    vec![WorkspaceProfile {
        id: "1".into(),
        name: "Default Cleanup".into(),
        whitelisted_ports: vec![80, 443, 8080],
    }]
}

fn keeps_summary(ports: &[u16]) -> String {
    let head: Vec<String> = ports.iter().take(5).map(u16::to_string).collect();
    format!(
        "Keeps: {}{}",
        head.join(", "),
        if ports.len() > 5 { "..." } else { "" }
    )
}

#[component]
pub fn WorkspaceManager() -> impl IntoView {
    let app = use_app();
    let profiles = RwSignal::new(
        storage::load::<Vec<WorkspaceProfile>>(storage::PROFILES).unwrap_or_else(default_profiles),
    );
    Effect::new(move |_| profiles.with(|p| storage::save(storage::PROFILES, p)));

    let new_name = RwSignal::new(String::new());
    let creating = RwSignal::new(false);
    let input_ref = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if let Some(el) = input_ref.get() {
            let _ = el.focus();
        }
    });

    let create = move || {
        let name = new_name.get_untracked();
        if name.trim().is_empty() {
            return;
        }
        let profile = WorkspaceProfile {
            id: storage::random_id(),
            name,
            whitelisted_ports: app.whitelist.get_untracked(),
        };
        profiles.update(|p| p.push(profile));
        new_name.set(String::new());
        creating.set(false);
    };

    // The React classes relied on tailwind-merge to drop the conflicting defaults.
    let delete_class = format!(
        "{} text-muted-foreground hover:text-destructive",
        button_class(Variant::Ghost, Size::Sm).replace(" hover:text-accent-foreground", "")
    );
    let input_class = format!("{} h-9", INPUT.replace("h-10 ", ""));

    view! {
        <Dialog on_close=move || app.close_modal() class="sm:max-w-[500px] animate-scale-in">
            <div class="flex flex-col space-y-1.5 text-center sm:text-left">
                <h2 class="text-lg font-semibold leading-none tracking-tight">"Workspace Profiles"</h2>
                <p class="text-sm text-muted-foreground">
                    "Define profiles to quickly clean up your environment. Running a profile keeps whitelisted ports and kills everything else."
                </p>
            </div>

            <div class="space-y-4 py-4">
                <For each=move || profiles.get() key=|p| p.id.clone() let(profile)>
                    {
                        let id = profile.id.clone();
                        let keep = profile.whitelisted_ports.clone();
                        view! {
                            <div class="flex items-center justify-between p-3 border rounded-lg bg-card/50 hover:bg-card transition-colors group">
                                <div class="flex-1 min-w-0">
                                    <h4 class="font-medium truncate flex items-center gap-2">
                                        {profile.name.clone()}
                                        <div class="inline-flex items-center rounded-full border px-2.5 py-0.5 transition-colors focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 border-transparent bg-secondary text-secondary-foreground hover:bg-secondary/80 text-xs font-normal">
                                            {format!("{} protected", profile.whitelisted_ports.len())}
                                        </div>
                                    </h4>
                                    <p class="text-xs text-muted-foreground truncate">
                                        {keeps_summary(&profile.whitelisted_ports)}
                                    </p>
                                </div>
                                <div class="flex items-center gap-2">
                                    <Button
                                        size=Size::Sm
                                        variant=Variant::Default
                                        class="gap-2"
                                        on_click=move || {
                                            app.run_profile(keep.clone());
                                            app.close_modal();
                                        }
                                    >
                                        <Svg icon=Icon::Play size=14 />
                                        " Run"
                                    </Button>
                                    <button
                                        type="button"
                                        class=delete_class.clone()
                                        on:click=move |_| profiles.update(|p| p.retain(|x| x.id != id))
                                    >
                                        <Svg icon=Icon::Trash2 size=14 />
                                    </button>
                                </div>
                            </div>
                        }
                    }
                </For>

                <Show
                    when=move || creating.get()
                    fallback=move || view! {
                        <Button variant=Variant::Outline class="w-full border-dashed" on_click=move || creating.set(true)>
                            <Svg icon=Icon::Plus size=14 class="mr-2" />
                            "Create New Profile from Current Whitelist"
                        </Button>
                    }
                >
                    <div class="flex items-center gap-2 p-2 border border-dashed rounded-lg animate-scale-in">
                        <input
                            node_ref=input_ref
                            class=input_class.clone()
                            placeholder="Profile Name (e.g. Frontend Dev)"
                            prop:value=move || new_name.get()
                            on:input=move |e| new_name.set(event_target_value(&e))
                            on:keydown=move |e| {
                                if e.key() == "Enter" {
                                    create();
                                }
                            }
                        />
                        <Button size=Size::Sm on_click=create>"Save"</Button>
                        <Button size=Size::Sm variant=Variant::Ghost on_click=move || creating.set(false)>"Cancel"</Button>
                    </div>
                </Show>
            </div>
        </Dialog>
    }
}
