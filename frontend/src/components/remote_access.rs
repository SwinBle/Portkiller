use crate::icons::Icon;
use crate::ipc;
use crate::state::use_app;
use crate::ui::{Dialog, Svg};
use leptos::prelude::*;
use leptos::task::spawn_local;
use qrcodegen::{QrCode, QrCodeEcc};
use std::fmt::Write;

/// One `M x,y h1v1h-1z` square per dark module, in module units; the SVG's
/// viewBox scales it, so the QR renders crisp at any pixel size.
fn qr_path(text: &str) -> Option<(i32, String)> {
    let qr = QrCode::encode_text(text, QrCodeEcc::Medium).ok()?;
    let n = qr.size();
    let mut d = String::new();
    for y in 0..n {
        for x in 0..n {
            if qr.get_module(x, y) {
                let _ = write!(d, "M{x},{y}h1v1h-1z");
            }
        }
    }
    Some((n, d))
}

#[component]
pub fn RemoteAccessModal() -> impl IntoView {
    let app = use_app();
    // None while loading; Some(None) when the backend could not find an address.
    let ip = RwSignal::new(None::<Option<String>>);
    spawn_local(async move {
        let found = ipc::invoke0::<String>("get_local_ip").await.ok();
        // The dialog may have closed before the call returned.
        let _ = ip.try_set(Some(found.map(|ip| format!("{ip}:3030"))));
    });
    let local_ip = move || match ip.get() {
        None => "Loading...".to_string(),
        Some(None) => "IP Not Found".to_string(),
        Some(Some(addr)) => addr,
    };

    view! {
        <Dialog on_close=move || app.close_modal() class="sm:max-w-md bg-card border-border animate-scale-in">
            <div class="flex flex-col space-y-1.5 text-center sm:text-left">
                <h2 class="text-lg font-semibold leading-none tracking-tight flex items-center gap-2 text-xl">
                    <Svg icon=Icon::Smartphone class="w-5 h-5 text-primary" />
                    "Remote Control"
                </h2>
            </div>

            <div class="flex flex-col items-center justify-center p-6 space-y-6">
                <div class="relative group">
                    <div class="absolute -inset-1 bg-gradient-to-r from-blue-600 to-indigo-600 rounded-lg blur opacity-40 group-hover:opacity-75 transition duration-1000 group-hover:duration-200"></div>
                    <div class="relative bg-white p-4 rounded-lg">
                        {move || match ip.get().flatten().and_then(|addr| qr_path(&format!("http://{addr}"))) {
                            Some((n, d)) => view! {
                                <svg
                                    xmlns="http://www.w3.org/2000/svg"
                                    width="180"
                                    height="180"
                                    viewBox=format!("0 0 {n} {n}")
                                    shape-rendering="crispEdges"
                                >
                                    <rect width="100%" height="100%" fill="#ffffff"></rect>
                                    <path d=d fill="#000000"></path>
                                </svg>
                            }.into_any(),
                            None => view! {
                                <div class="w-[180px] h-[180px] flex items-center justify-center text-muted-foreground">
                                    {local_ip}
                                </div>
                            }.into_any(),
                        }}
                    </div>
                </div>

                <div class="text-center space-y-2">
                    <h3 class="text-sm font-medium text-muted-foreground uppercase tracking-wider">"Connect via WiFi"</h3>
                    <code class="block bg-muted p-2 rounded text-sm font-mono text-foreground border border-border">
                        "http://" {local_ip}
                    </code>
                    <p class="text-xs text-muted-foreground max-w-[260px] mx-auto opacity-75">
                        "Scan with your phone to manage ports from your couch."
                    </p>
                </div>

                <div class="flex items-center gap-2 text-xs text-amber-500 bg-amber-500/10 px-3 py-1 rounded-full border border-amber-500/20">
                    <Svg icon=Icon::Wifi size=12 />
                    <span>"Ensure devices are on the same network"</span>
                </div>
            </div>
        </Dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::qr_path;

    #[test]
    fn qr_path_draws_finder_corner() {
        let (n, d) = qr_path("http://192.168.1.10:3030").unwrap();
        assert!(n >= 21);
        // Every QR has a finder pattern whose top-left module is dark.
        assert!(d.starts_with("M0,0h1v1h-1z"));
    }
}
