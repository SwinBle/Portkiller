mod app;
mod components;
mod i18n;
mod icons;
mod ipc;
mod state;
mod storage;
mod ui;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
