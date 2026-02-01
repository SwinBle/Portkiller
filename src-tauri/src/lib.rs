use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager,
};

mod db;

mod podman;

mod remote_server;
mod scanner;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PortInfo {
    pub port: u16,
    pub pid: u32,
    pub process_name: String,
    pub process_type: String,
    pub address: String,
    pub user: String,
    pub protocol: String,
    pub state: String,
    pub is_container: bool,
    pub container_id: Option<String>,
    pub container_name: Option<String>,
    pub is_dangerous: bool,
    pub danger_level: u8,
    pub danger_description: Option<String>,
    pub is_protected: bool,
    pub security_recommendation: Option<String>,
    // New extended fields
    pub process_path: Option<String>,
    pub command_line: Option<String>,
    pub start_time: Option<String>,
    pub memory_usage: Option<String>,
    pub cpu_usage: Option<f32>,
    pub parent_pid: Option<u32>,
    pub parent_name: Option<String>,
    pub common_port_description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct KillResult {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub ports: Vec<String>,
}

use std::sync::{Arc, Mutex};
use sysinfo::System;

// Get list of all listening ports
#[tauri::command]
async fn get_ports(
    state_sys: tauri::State<'_, Arc<Mutex<System>>>,
) -> Result<Vec<PortInfo>, String> {
    let scanner = scanner::get_scanner(state_sys.inner().clone());
    scanner.scan_ports().map_err(|e| e.to_string())
}

// Protected system PIDs that should never be killed
const PROTECTED_PIDS: &[u32] = &[
    0, // System Idle Process
    4, // System (Windows Kernel)
];

// Check if a PID is protected
pub fn is_protected_pid(pid: u32) -> bool {
    PROTECTED_PIDS.contains(&pid)
}

// Get protection reason for a PID
pub fn get_protection_reason(pid: u32) -> Option<&'static str> {
    match pid {
        0 => Some("System Idle Process - This is the Windows idle process"),
        4 => Some("Windows System Kernel - Killing this would crash your system"),
        _ => None,
    }
}

// Kill a process by PID
#[tauri::command]
async fn kill_process(
    state: tauri::State<'_, std::sync::Mutex<db::Database>>,
    state_sys: tauri::State<'_, Arc<Mutex<System>>>,
    pid: u32,
) -> Result<KillResult, String> {
    // Check if process is protected
    if is_protected_pid(pid) {
        let reason = get_protection_reason(pid).unwrap_or("Protected system process");
        return Ok(KillResult {
            success: false,
            message: format!("Cannot kill PID {}: {}", pid, reason),
        });
    }

    let scanner = scanner::get_scanner(state_sys.inner().clone());

    // Check if any port associated with this PID is whitelisted
    if let Ok(db) = state.lock() {
        if let Ok(whitelist) = db.get_whitelist() {
            if let Ok(ports) = scanner.scan_ports() {
                let process_ports: Vec<u16> = ports
                    .iter()
                    .filter(|p| p.pid == pid)
                    .map(|p| p.port)
                    .collect();

                for port in process_ports {
                    if whitelist.contains(&port) {
                        return Ok(KillResult {
                            success: false,
                            message: format!("Blocked: Port {} is whitelisted", port),
                        });
                    }
                }
            }
        }
    }

    let process_name = scanner
        .get_process_name(pid)
        .unwrap_or_else(|| "Unknown".to_string());

    match scanner.kill_process(pid) {
        Ok(msg) => {
            // Log to database
            if let Ok(db) = state.lock() {
                let _ = db.log_kill(pid, &process_name, 0); // Port 0 if unknown (killed by PID)
            }
            Ok(KillResult {
                success: true,
                message: msg,
            })
        }
        Err(e) => Ok(KillResult {
            success: false,
            message: format!("Failed to kill process: {}", e),
        }),
    }
}

// Kill process by port number
#[tauri::command]
async fn kill_port(
    state: tauri::State<'_, std::sync::Mutex<db::Database>>,
    state_sys: tauri::State<'_, Arc<Mutex<System>>>,
    port: u16,
) -> Result<KillResult, String> {
    let scanner = scanner::get_scanner(state_sys.inner().clone());
    let ports = scanner.scan_ports().map_err(|e| e.to_string())?;

    if let Some(port_info) = ports.iter().find(|p| p.port == port) {
        kill_process(state, state_sys, port_info.pid).await
    } else {
        Ok(KillResult {
            success: false,
            message: format!("No process found on port {}", port),
        })
    }
}

// Get Podman containers
#[tauri::command]
async fn get_containers() -> Result<Vec<ContainerInfo>, String> {
    podman::list_containers().await
}

// Stop a Podman container
#[tauri::command]
async fn stop_container(container_id: String) -> Result<KillResult, String> {
    podman::stop_container(&container_id).await
}

// Start a Podman container
#[tauri::command]
async fn start_container(container_id: String) -> Result<KillResult, String> {
    podman::start_container(&container_id).await
}

// Restart a Podman container
#[tauri::command]
async fn restart_container(container_id: String) -> Result<KillResult, String> {
    podman::restart_container(&container_id).await
}

// Check if Podman is installed
#[tauri::command]
async fn check_podman() -> Result<bool, String> {
    podman::is_podman_installed().await
}

// Refresh all data
#[tauri::command]
async fn refresh_all(
    state_sys: tauri::State<'_, Arc<Mutex<System>>>,
) -> Result<(Vec<PortInfo>, Vec<ContainerInfo>), String> {
    let scanner = scanner::get_scanner(state_sys.inner().clone());
    let ports = scanner.scan_ports().map_err(|e| e.to_string())?;
    let containers = podman::list_containers().await.unwrap_or_default();
    Ok((ports, containers))
}

#[tauri::command]
async fn get_history(
    state: tauri::State<'_, std::sync::Mutex<db::Database>>,
    limit: u32,
) -> Result<Vec<db::HistoryEntry>, String> {
    let db = state.lock().map_err(|e| e.to_string())?;
    db.get_history(limit).map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_whitelist(
    state: tauri::State<'_, std::sync::Mutex<db::Database>>,
) -> Result<Vec<u16>, String> {
    let db = state.lock().map_err(|e| e.to_string())?;
    db.get_whitelist().map_err(|e| e.to_string())
}

#[tauri::command]
async fn toggle_whitelist(
    state: tauri::State<'_, std::sync::Mutex<db::Database>>,
    port: u16,
) -> Result<bool, String> {
    let db = state.lock().map_err(|e| e.to_string())?;
    let whitelist = db.get_whitelist().map_err(|e| e.to_string())?;

    if whitelist.contains(&port) {
        db.remove_whitelist(port).map_err(|e| e.to_string())?;
        Ok(false) // Removed
    } else {
        db.add_whitelist(port).map_err(|e| e.to_string())?;
        Ok(true) // Added
    }
}

// Get Local IP for Remote Access
#[tauri::command]
async fn get_local_ip() -> Result<String, String> {
    remote_server::get_local_ip().ok_or_else(|| "Could not determine local IP".to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Initialize Database
            let _app_handle = app.handle();
            let app_data_dir = app.path().app_data_dir().unwrap();
            std::fs::create_dir_all(&app_data_dir).unwrap();
            let db_path = app_data_dir.join("killerport.db");
            let db = db::Database::new(db_path).map_err(|e| e.to_string())?;
            app.manage(std::sync::Mutex::new(db));

            // Initialize System Info
            let mut sys = System::new_all();
            sys.refresh_all();
            // Initialize System Info
            let mut sys = System::new_all();
            sys.refresh_all();
            app.manage(Arc::new(Mutex::new(sys)));

            // Start Remote Server
            remote_server::start(app.handle().clone());

            // Create system tray
            let quit = MenuItem::with_id(app, "quit", "Quit KillerPort", true, None::<&str>)?;
            let refresh = MenuItem::with_id(app, "refresh", "Refresh Ports", true, None::<&str>)?;
            let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[&show, &refresh, &quit])?;

            let _tray = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("KillerPort - Port Manager")
                .icon(app.default_window_icon().unwrap().clone())
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "quit" => {
                        app.exit(0);
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "refresh" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.emit("refresh-ports", ());
                        }
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_ports,
            kill_process,
            kill_port,
            get_containers,
            stop_container,
            start_container,
            restart_container,
            check_podman,
            refresh_all,
            get_history,
            get_whitelist,
            get_whitelist,
            toggle_whitelist,
            get_local_ip,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
