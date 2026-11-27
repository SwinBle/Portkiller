//! Leptos versions of the shadcn primitives the React build used. Class strings
//! are copied from `src/components/ui/*.tsx` so Tailwind renders the same look.

use crate::icons::Icon;
use leptos::prelude::*;

#[component]
pub fn Svg(
    icon: Icon,
    #[prop(optional, into)] class: String,
    #[prop(default = 16)] size: u32,
) -> impl IntoView {
    view! {
        <svg
            xmlns="http://www.w3.org/2000/svg"
            width=size
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
            class=format!("lucide {class}")
            inner_html=icon.svg_body()
        ></svg>
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Variant {
    #[default]
    Default,
    Destructive,
    Outline,
    Ghost,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Size {
    #[default]
    Default,
    Sm,
    Icon,
}

const BUTTON_BASE: &str = "inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-md text-sm font-medium ring-offset-background transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0";

pub fn button_class(variant: Variant, size: Size) -> String {
    let v = match variant {
        Variant::Default => "bg-primary text-primary-foreground hover:bg-primary/90",
        Variant::Destructive => {
            "bg-destructive text-destructive-foreground hover:bg-destructive/90"
        }
        Variant::Outline => {
            "border border-input bg-background hover:bg-accent hover:text-accent-foreground"
        }
        Variant::Ghost => "hover:bg-accent hover:text-accent-foreground",
    };
    let s = match size {
        Size::Default => "h-10 px-4 py-2",
        Size::Sm => "h-9 rounded-md px-3",
        Size::Icon => "h-10 w-10",
    };
    format!("{BUTTON_BASE} {v} {s}")
}

#[component]
pub fn Button(
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional, into)] title: Option<String>,
    on_click: impl Fn() + 'static,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=format!("{} {class}", button_class(variant, size))
            disabled=disabled
            title=title
            on:click=move |_| on_click()
        >
            {children()}
        </button>
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum BadgeVariant {
    #[default]
    Default,
    Secondary,
    Outline,
}

#[component]
pub fn Badge(
    #[prop(optional)] variant: BadgeVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let v = match variant {
        BadgeVariant::Default => {
            "border-transparent bg-primary text-primary-foreground hover:bg-primary/80"
        }
        BadgeVariant::Secondary => {
            "border-transparent bg-secondary text-secondary-foreground hover:bg-secondary/80"
        }
        BadgeVariant::Outline => "text-foreground",
    };
    view! {
        <div class=format!("inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-semibold transition-colors focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2 {v} {class}")>
            {children()}
        </div>
    }
}

pub const CARD: &str = "rounded-lg border border-border bg-card text-card-foreground shadow-sm";
pub const CARD_HEADER: &str = "flex flex-col space-y-1.5 p-6";
pub const CARD_CONTENT: &str = "p-6 pt-0";
pub const INPUT: &str = "flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-base ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50 md:text-sm";

/// Overlay plus centred panel. Clicking the backdrop or the X, or pressing
/// Escape, calls `on_close`. Render it only while the dialog is open.
#[component]
pub fn Dialog(
    on_close: impl Fn() + Copy + Send + Sync + 'static,
    #[prop(optional, into)] class: String,
    #[prop(default = true)] show_close: bool,
    children: Children,
) -> impl IntoView {
    let esc = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() == "Escape" {
            on_close();
        }
    });
    on_cleanup(move || esc.remove());
    view! {
        <div class="fixed inset-0 z-50 bg-black/80 animate-fade-in" on:click=move |_| on_close()></div>
        <div
            role="dialog"
            aria-modal="true"
            class=format!("fixed left-[50%] top-[50%] z-50 grid w-full max-w-lg translate-x-[-50%] translate-y-[-50%] gap-4 border bg-background p-6 shadow-lg duration-200 sm:rounded-lg {class}")
        >
            {children()}
            {show_close.then(|| view! {
                <button
                    type="button"
                    class="absolute right-4 top-4 rounded-sm opacity-70 ring-offset-background transition-opacity hover:opacity-100 focus:outline-none focus:ring-2 focus:ring-ring focus:ring-offset-2"
                    on:click=move |_| on_close()
                >
                    <Svg icon=Icon::X class="h-4 w-4" />
                    <span class="sr-only">"Close"</span>
                </button>
            })}
        </div>
    }
}
