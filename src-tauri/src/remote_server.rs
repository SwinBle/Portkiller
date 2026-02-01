use crate::scanner;
use std::sync::{Arc, Mutex};
use sysinfo::System;
use tauri::{AppHandle, Emitter, Manager};
use warp::Filter;

// HTML Content for the mobile controller
const HTML_CONTENT: &str = r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0, maximum-scale=1.0, user-scalable=no">
    <title>KillerPort Remote</title>
    <style>
        :root { --bg: #09090b; --card: #18181b; --text: #fafafa; --danger: #ef4444; --accent: #22c55e; }
        body { background: var(--bg); color: var(--text); font-family: -apple-system, sans-serif; margin: 0; padding: 20px; }
        h1 { font-size: 1.5rem; margin-bottom: 20px; letter-spacing: -1px; }
        .card { background: var(--card); border-radius: 12px; padding: 16px; margin-bottom: 12px; display: flex; justify-content: space-between; align-items: center; border: 1px solid #27272a; }
        .info { overflow: hidden; }
        .pid { font-size: 0.75rem; color: #a1a1aa; font-family: monospace; }
        .name { font-weight: 600; font-size: 1rem; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
        .port { color: var(--accent); font-family: monospace; font-size: 0.9rem; }
        .btn { background: var(--danger); color: white; border: none; padding: 8px 16px; border-radius: 8px; font-weight: 600; cursor: pointer; }
        .refresh { position: fixed; bottom: 20px; right: 20px; background: var(--text); color: var(--bg); padding: 12px 24px; border-radius: 50px; border: none; font-weight: bold; box-shadow: 0 4px 12px rgba(0,0,0,0.5); }
    </style>
</head>
<body>
    <h1>KillerPort Remote 📱</h1>
    <div id="list">Loading...</div>
    <button class="refresh" onclick="loadPorts()">Refresh</button>

    <script>
        async function loadPorts() {
            try {
                const res = await fetch('/api/ports');
                const ports = await res.json();
                const list = document.getElementById('list');
                list.innerHTML = ports.map(p => `
                    <div class="card">
                        <div class="info">
                            <div class="name">${p.process_name}</div>
                            <div class="pid">PID: ${p.pid}</div>
                        </div>
                        <div style="text-align: right">
                            <div class="port">:${p.port}</div>
                            <button class="btn" onclick="kill(${p.pid})">KILL</button>
                        </div>
                    </div>
                `).join('');
            } catch (e) {
                document.getElementById('list').innerText = "Error connecting: " + e;
            }
        }

        async function kill(pid) {
            if(!confirm('Kill process ' + pid + '?')) return;
            await fetch('/api/kill/' + pid, { method: 'POST' });
            loadPorts();
        }

        loadPorts();
    </script>
</body>
</html>
"#;

pub fn start(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        // GET / -> Serve HTML
        let index = warp::path::end().map(|| warp::reply::html(HTML_CONTENT));

        // GET /api/ports -> List ports
        let ports_app = app_handle.clone();
        let api_ports = warp::path!("api" / "ports").map(move || {
            let state_sys = ports_app.state::<Arc<Mutex<System>>>();
            let scanner = scanner::get_scanner(state_sys.inner().clone());
            match scanner.scan_ports() {
                Ok(ports) => warp::reply::json(&ports),
                Err(_) => warp::reply::json(&Vec::<crate::PortInfo>::new()),
            }
        });

        // POST /api/kill/:pid -> Kill process
        let kill_app = app_handle.clone();
        let api_kill = warp::path!("api" / "kill" / u32)
            .and(warp::post())
            .map(move |pid: u32| {
                let state_sys = kill_app.state::<Arc<Mutex<System>>>();
                let scanner = scanner::get_scanner(state_sys.inner().clone());

                // Security Check: Protected PIDs
                if crate::is_protected_pid(pid) {
                    let reason =
                        crate::get_protection_reason(pid).unwrap_or("Protected system process");
                    return warp::reply::json(&format!("Refused: {}", reason));
                }

                match scanner.kill_process(pid) {
                    Ok(_) => {
                        let _ = kill_app.emit("refresh-ports", ()); // Notify desktop to refresh
                        warp::reply::json(&"Killed")
                    }
                    Err(e) => warp::reply::json(&format!("Error: {}", e)),
                }
            });

        let routes = index.or(api_ports).or(api_kill);

        // Bind to all interfaces to be accessible from LAN
        warp::serve(routes).run(([0, 0, 0, 0], 3030)).await;
    });
}

pub fn get_local_ip() -> Option<String> {
    local_ip_address::local_ip().ok().map(|ip| ip.to_string())
}
