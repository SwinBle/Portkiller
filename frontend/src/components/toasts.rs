use crate::icons::Icon;
use crate::state::{use_app, ToastKind};
use crate::ui::Svg;
use leptos::prelude::*;

#[component]
pub fn ToastContainer() -> impl IntoView {
    let app = use_app();
    view! {
        <div class="toast-container">
            <For each=move || app.toasts.get() key=|t| t.id let:toast>
                {
                    let (kind, icon) = match toast.kind {
                        ToastKind::Success => ("success", Icon::CheckCircle),
                        ToastKind::Error => ("error", Icon::XCircle),
                    };
                    let id = toast.id;
                    view! {
                        <div class=format!("toast {kind}")>
                            <Svg icon class=format!("toast-icon {kind}") size=24 />
                            <div class="toast-content">
                                <div class="toast-title">{toast.title}</div>
                                <div class="toast-message">{toast.message}</div>
                            </div>
                            <button class="toast-close" on:click=move |_| app.dismiss_toast(id)>
                                <Svg icon=Icon::X size=14 />
                            </button>
                        </div>
                    }
                }
            </For>
        </div>
    }
}
