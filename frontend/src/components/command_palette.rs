use crate::icons::Icon;
use crate::state::{use_app, AppState, Modal, Tab};
use crate::ui::{Dialog, Svg};
use leptos::prelude::*;

#[derive(Clone, Copy)]
enum Action {
    Navigate(Tab),
    Remote,
    HackerMode,
    Settings,
}

struct Command {
    group: &'static str,
    label: &'static str,
    icon: Icon,
    shortcut: Option<&'static str>,
    action: Action,
}

const GROUPS: [&str; 2] = ["Navigation", "System"];

const COMMANDS: [Command; 6] = [
    Command {
        group: "Navigation",
        label: "Scanner",
        icon: Icon::AppWindow,
        shortcut: Some("S"),
        action: Action::Navigate(Tab::Scanner),
    },
    Command {
        group: "Navigation",
        label: "Dashboard",
        icon: Icon::LayoutDashboard,
        shortcut: Some("D"),
        action: Action::Navigate(Tab::Dashboard),
    },
    Command {
        group: "Navigation",
        label: "History",
        icon: Icon::History,
        shortcut: Some("H"),
        action: Action::Navigate(Tab::History),
    },
    Command {
        group: "System",
        label: "Remote Control",
        icon: Icon::Smartphone,
        shortcut: None,
        action: Action::Remote,
    },
    Command {
        group: "System",
        label: "Toggle Hacker Mode",
        icon: Icon::Laptop,
        shortcut: None,
        action: Action::HackerMode,
    },
    Command {
        group: "System",
        label: "Settings",
        icon: Icon::Settings,
        shortcut: Some("⌘S"),
        action: Action::Settings,
    },
];

fn run(app: AppState, action: Action) {
    match action {
        Action::Navigate(tab) => {
            app.tab.set(tab);
            app.close_modal();
        }
        Action::Remote => app.open(Modal::RemoteAccess),
        Action::Settings => app.open(Modal::Settings),
        Action::HackerMode => {
            app.close_modal();
            if let Some(body) = document().body() {
                let _ = body.class_list().toggle("hacker");
            }
        }
    }
}

/// Indices into `COMMANDS` whose label matches, in display order (grouped).
fn matching(query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    GROUPS
        .iter()
        .flat_map(|g| {
            COMMANDS
                .iter()
                .enumerate()
                .filter(move |(_, c)| c.group == *g)
        })
        .filter(|(_, c)| c.label.to_lowercase().contains(&q))
        .map(|(i, _)| i)
        .collect()
}

#[component]
pub fn CommandPalette() -> impl IntoView {
    let app = use_app();
    let query = RwSignal::new(String::new());
    let selected = RwSignal::new(0usize);
    let visible = Memo::new(move |_| query.with(|q| matching(q)));
    let input = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if let Some(el) = input.get() {
            let _ = el.focus();
        }
    });

    let on_keydown = move |e: leptos::ev::KeyboardEvent| {
        let n = visible.with(Vec::len);
        if n == 0 {
            return;
        }
        match e.key().as_str() {
            "ArrowDown" => {
                e.prevent_default();
                selected.update(|s| *s = (*s + 1) % n);
            }
            "ArrowUp" => {
                e.prevent_default();
                selected.update(|s| *s = (*s + n - 1) % n);
            }
            "Enter" => {
                e.prevent_default();
                let i = visible.with(|v| v[selected.get_untracked().min(n - 1)]);
                run(app, COMMANDS[i].action);
            }
            _ => {}
        }
    };

    let list = move || {
        let v = visible.get();
        if v.is_empty() {
            return view! { <div class="py-6 text-center text-sm">"No results found."</div> }
                .into_any();
        }
        let groups: Vec<_> = GROUPS
            .iter()
            .filter(|g| v.iter().any(|&i| COMMANDS[i].group == **g))
            .enumerate()
            .map(|(gi, g)| {
                let items = v
                    .iter()
                    .enumerate()
                    .filter(|(_, &i)| COMMANDS[i].group == *g)
                    .map(|(pos, &i)| {
                        let c = &COMMANDS[i];
                        let action = c.action;
                        view! {
                            <div
                                role="option"
                                aria-selected=move || (selected.get() == pos).to_string()
                                class=move || format!(
                                    "relative flex cursor-default select-none items-center rounded-sm px-2 py-3 text-sm outline-none {}",
                                    if selected.get() == pos { "bg-accent text-accent-foreground" } else { "" }
                                )
                                on:mousemove=move |_| if selected.get_untracked() != pos { selected.set(pos) }
                                on:click=move |_| run(app, action)
                            >
                                <Svg icon=c.icon class="mr-2 h-5 w-5" />
                                <span>{c.label}</span>
                                {c.shortcut.map(|s| view! {
                                    <span class="ml-auto text-xs tracking-widest text-muted-foreground">{s}</span>
                                })}
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    {(gi > 0).then(|| view! { <div class="-mx-1 h-px bg-border"></div> })}
                    <div class=format!("overflow-hidden p-1 px-2 text-foreground {}", if gi > 0 { "pt-0" } else { "" })>
                        <div class="px-2 py-1.5 text-xs font-medium text-muted-foreground">{*g}</div>
                        {items}
                    </div>
                }
            })
            .collect();
        groups.into_any()
    };

    view! {
        <Dialog on_close=move || app.close_modal() class="overflow-hidden p-0 shadow-lg animate-scale-in">
            <div class="flex h-full w-full flex-col overflow-hidden rounded-md bg-popover text-popover-foreground">
                <div class="flex items-center border-b px-3">
                    <Svg icon=Icon::Search class="mr-2 h-5 w-5 shrink-0 opacity-50" />
                    <input
                        node_ref=input
                        class="flex h-12 w-full rounded-md bg-transparent py-3 text-sm outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed disabled:opacity-50"
                        placeholder="Type a command or search..."
                        prop:value=move || query.get()
                        on:input=move |ev| {
                            query.set(event_target_value(&ev));
                            selected.set(0);
                        }
                        on:keydown=on_keydown
                    />
                </div>
                <div class="max-h-[300px] overflow-y-auto overflow-x-hidden">{list}</div>
            </div>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_case_insensitively_and_keeps_group_order() {
        assert_eq!(matching(""), vec![0, 1, 2, 3, 4, 5]);
        assert_eq!(matching("  hiSt "), vec![2]);
        assert_eq!(matching("o"), vec![1, 2, 3, 4]);
        assert!(matching("zzz").is_empty());
    }
}
