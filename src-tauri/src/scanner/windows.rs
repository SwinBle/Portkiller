use super::common::*;
use super::PortScanner;
use crate::PortInfo;
use regex::Regex;
use std::collections::HashMap;
use std::error::Error;
use std::process::Command;
use std::sync::{Arc, Mutex};
use sysinfo::{Pid, RefreshKind, System};

pub struct WindowsScanner {
    system: Arc<Mutex<System>>,
}

impl WindowsScanner {
    pub fn new(system: Arc<Mutex<System>>) -> Self {
        Self { system }
    }

    fn get_process_info(&self, pid: u32) -> ProcessExtendedInfo {
        let mut cpu_usage = None;
        let mut memory_usage_str = None;

        if let Ok(mut sys) = self.system.lock() {
            sys.refresh_specifics(RefreshKind::everything());
            // Note: sys.refresh_processes() is needed to update the list if PIDs changed,
            // but for stats of existing PID, refresh_memory/cpu might be enough IF the process is tracked.
            // If sysinfo doesn't have the PID, we won't find it.
            // We can try sys.refresh_processes() if we suspect it's missing, but let's stick to lightweight.

            if let Some(process) = sys.process(Pid::from(pid as usize)) {
                let mem_bytes = process.memory();
                let mem_mb_val = mem_bytes as f32 / 1024.0 / 1024.0;

                memory_usage_str = Some(format!("{:.1} MB", mem_mb_val));
                cpu_usage = Some(process.cpu_usage());
            }
        }

        // Get basic info from tasklist
        let tasklist_output = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH", "/V"])
            .output();

        let (name, user, _memory_legacy) = match tasklist_output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let line = stdout.trim();
                if !line.is_empty() && !line.contains("No tasks") {
                    let parts: Vec<&str> = line.split(',').map(|s| s.trim_matches('"')).collect();
                    if parts.len() >= 7 {
                        let proc_name = parts[0].to_string();
                        let proc_user = parts
                            .get(6)
                            .map(|s| s.to_string())
                            .unwrap_or("Unknown".to_string());
                        (proc_name, proc_user, None::<String>)
                    } else if !parts.is_empty() {
                        (parts[0].to_string(), "Unknown".to_string(), None::<String>)
                    } else {
                        ("Unknown".to_string(), "Unknown".to_string(), None::<String>)
                    }
                } else {
                    ("Unknown".to_string(), "Unknown".to_string(), None::<String>)
                }
            }
            Err(_) => ("Unknown".to_string(), "Unknown".to_string(), None::<String>),
        };

        // Get extended info from WMIC
        let wmic_output = Command::new("wmic")
            .args([
                "process",
                "where",
                &format!("ProcessId={}", pid),
                "get",
                "ExecutablePath,CommandLine,CreationDate,ParentProcessId",
                "/format:csv",
            ])
            .output();

        let (path, command_line, start_time, parent_pid) = match wmic_output {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let lines: Vec<&str> = stdout.lines().filter(|s| !s.trim().is_empty()).collect();

                if lines.len() >= 2 {
                    let data_line = lines.last().unwrap_or(&"");
                    let parts: Vec<&str> = data_line.split(',').collect();

                    if parts.len() >= 5 {
                        let cmd = if parts[1].is_empty() {
                            None
                        } else {
                            Some(parts[1].to_string())
                        };

                        let creation = if !parts[2].is_empty() && parts[2].len() >= 14 {
                            let date_str = &parts[2][..14];
                            if let (Ok(year), Ok(month), Ok(day), Ok(hour), Ok(min)) = (
                                date_str[0..4].parse::<u32>(),
                                date_str[4..6].parse::<u32>(),
                                date_str[6..8].parse::<u32>(),
                                date_str[8..10].parse::<u32>(),
                                date_str[10..12].parse::<u32>(),
                            ) {
                                Some(format!(
                                    "{:04}-{:02}-{:02} {:02}:{:02}",
                                    year, month, day, hour, min
                                ))
                            } else {
                                None
                            }
                        } else {
                            None
                        };

                        let exe_path = if parts[3].is_empty() {
                            None
                        } else {
                            Some(parts[3].to_string())
                        };
                        let ppid = parts[4].trim().parse::<u32>().ok();

                        (exe_path, cmd, creation, ppid)
                    } else {
                        (None, None, None, None)
                    }
                } else {
                    (None, None, None, None)
                }
            }
            Err(_) => (None, None, None, None),
        };

        ProcessExtendedInfo {
            name,
            user,
            path,
            command_line,
            start_time,
            memory_usage: memory_usage_str, // Prefer sysinfo
            parent_pid,
            cpu_usage,
        }
    }

    fn get_parent_process_name(&self, parent_pid: Option<u32>) -> Option<String> {
        let pid = parent_pid?;
        let output = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH"])
            .output()
            .ok()?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let line = stdout.trim();
        if !line.is_empty() && !line.contains("No tasks") {
            let parts: Vec<&str> = line.split(',').collect();
            if !parts.is_empty() {
                return Some(parts[0].trim_matches('"').to_string());
            }
        }
        None
    }
}

pub struct ProcessExtendedInfo {
    pub name: String,
    pub user: String,
    pub path: Option<String>,
    pub command_line: Option<String>,
    pub start_time: Option<String>,
    pub memory_usage: Option<String>,
    pub parent_pid: Option<u32>,
    pub cpu_usage: Option<f32>,
}

impl PortScanner for WindowsScanner {
    fn scan_ports(&self) -> Result<Vec<PortInfo>, Box<dyn Error>> {
        let output = Command::new("netstat")
            .args(["-ano", "-p", "TCP"])
            .output()?;
        //.map_err(|e| format!("Failed to run netstat: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let mut ports: Vec<PortInfo> = Vec::new();
        let mut seen_ports: HashMap<u16, bool> = HashMap::new();

        let re = Regex::new(r"TCP\s+(\S+):(\d+)\s+\S+\s+LISTENING\s+(\d+)")?;
        //.map_err(|e| format!("Regex error: {}", e))?;

        for line in stdout.lines() {
            if let Some(caps) = re.captures(line) {
                let address = caps.get(1).map(|m| m.as_str()).unwrap_or("0.0.0.0");
                let port: u16 = caps
                    .get(2)
                    .and_then(|m| m.as_str().parse().ok())
                    .unwrap_or(0);
                let pid: u32 = caps
                    .get(3)
                    .and_then(|m| m.as_str().parse().ok())
                    .unwrap_or(0);

                if seen_ports.contains_key(&port) {
                    continue;
                }
                seen_ports.insert(port, true);

                let proc_info = self.get_process_info(pid);
                let process_type = classify_process(&proc_info.name, port);
                let is_dangerous = is_dangerous_port(port);
                let danger_level = get_port_danger_level(port);
                let danger_description = get_port_danger_description(port);
                let is_protected = pid == 0 || pid == 4;
                let security_recommendation = get_security_recommendation(port);
                let parent_name = self.get_parent_process_name(proc_info.parent_pid);
                let common_port_description = get_common_port_description(port);

                ports.push(PortInfo {
                    port,
                    pid,
                    process_name: proc_info.name,
                    process_type,
                    address: address.to_string(),
                    user: proc_info.user,
                    protocol: "TCP".to_string(),
                    state: "LISTENING".to_string(),
                    is_container: false,
                    container_id: None,
                    container_name: None,
                    is_dangerous,
                    danger_level,
                    danger_description,
                    is_protected,
                    security_recommendation,
                    process_path: proc_info.path,
                    command_line: proc_info.command_line,
                    start_time: proc_info.start_time,
                    memory_usage: proc_info.memory_usage,
                    cpu_usage: proc_info.cpu_usage,
                    parent_pid: proc_info.parent_pid,
                    parent_name,
                    common_port_description,
                });
            }
        }
        ports.sort_by(|a, b| a.port.cmp(&b.port));
        Ok(ports)
    }

    fn kill_process(&self, pid: u32) -> Result<String, Box<dyn Error>> {
        let output = Command::new("taskkill")
            .args(["/F", "/PID", &pid.to_string()])
            .output()?;

        if output.status.success() {
            Ok(format!("Process {} terminated", pid))
        } else {
            let error = String::from_utf8_lossy(&output.stderr);
            Err(error.to_string().into())
        }
    }

    fn get_process_name(&self, pid: u32) -> Option<String> {
        let info = self.get_process_info(pid);
        if info.name == "Unknown" {
            None
        } else {
            Some(info.name)
        }
    }
}
