use crate::components::{
    command_palette::CommandPalette,
    dashboard::Dashboard,
    header::Header,
    history::HistoryPage,
    modals::{ConfirmKillModal, SafetyOverrideModal, SettingsModal},
    port_detail::PortDetailPanel,
    port_table::PortTable,
    remote_access::RemoteAccessModal,
    status_bar::StatusBar,
    toasts::ToastContainer,
    workspaces::WorkspaceManager,
};
use crate::i18n::Key;
use crate::icons::Icon;
use crate::state::{AppState, Modal, Tab};
use crate::ui::Svg;
use leptos::prelude::*;

#[component]
pub fn App() -> impl IntoView {
    let app = AppState::provide();

    let tab_button = move |tab: Tab, key: Key| {
        view! {
            <button
                on:click=move |_| app.tab.set(tab)
                class=move || format!(
                    "px-3 py-1.5 text-sm font-medium rounded-md transition-colors {}",
                    if app.tab.get() == tab { "bg-primary/10 text-primary" } else { "text-muted-foreground hover:text-foreground" }
                )
            >
                {move || app.t(key)}
            </button>
        }
    };

    view! {
        <div class="flex flex-col h-screen w-screen overflow-hidden bg-background text-foreground">
            <Header />
            <main class="flex-1 overflow-hidden flex flex-col relative">
                <div class="flex items-center px-6 py-2 border-b border-border/40 bg-card/30 backdrop-blur-sm space-x-4 shrink-0">
                    {tab_button(Tab::Scanner, Key::NavScanner)}
                    {tab_button(Tab::Dashboard, Key::NavDashboard)}
                    {tab_button(Tab::History, Key::NavHistory)}
                    <div class="w-px h-6 bg-border mx-2"></div>
                    <button
                        on:click=move |_| app.open(Modal::Workspaces)
                        class="flex items-center gap-2 px-3 py-1.5 text-sm font-medium text-muted-foreground hover:text-primary transition-colors"
                    >
                        <Svg icon=Icon::Briefcase />
                        <span>{move || app.t(Key::NavWorkspaces)}</span>
                    </button>
                </div>
                <div class="flex-1 overflow-hidden relative flex">
                    {move || match app.tab.get() {
                        Tab::Scanner => view! { <PortTable /> }.into_any(),
                        Tab::Dashboard => view! { <Dashboard /> }.into_any(),
                        Tab::History => view! {
                            <div class="flex-1 overflow-y-auto p-6"><HistoryPage /></div>
                        }.into_any(),
                    }}
                    // Inside the row, not after it: as a child of the flex-col <main>,
                    // the React build's h-full panel squeezed the table to zero height.
                    <Show when=move || app.selected.with(Option::is_some)>
                        <PortDetailPanel />
                    </Show>
                </div>
            </main>
            <StatusBar />
            {move || app.modal.get().map(|m| match m {
                Modal::Settings => view! { <SettingsModal /> }.into_any(),
                Modal::CommandPalette => view! { <CommandPalette /> }.into_any(),
                Modal::RemoteAccess => view! { <RemoteAccessModal /> }.into_any(),
                Modal::Workspaces => view! { <WorkspaceManager /> }.into_any(),
                Modal::ConfirmKill { pid, name } => view! { <ConfirmKillModal pid name /> }.into_any(),
                Modal::BlockedKill { name, port, .. } => view! { <SafetyOverrideModal name port /> }.into_any(),
            })}
            <ToastContainer />
        </div>
    }
}
