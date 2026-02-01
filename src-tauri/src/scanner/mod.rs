use crate::PortInfo;
use std::error::Error;

pub mod common;
pub mod windows;

use std::sync::{Arc, Mutex};
use sysinfo::System;

pub trait PortScanner: Send + Sync {
    fn scan_ports(&self) -> Result<Vec<PortInfo>, Box<dyn Error>>;
    fn kill_process(&self, pid: u32) -> Result<String, Box<dyn Error>>;
    fn get_process_name(&self, pid: u32) -> Option<String>;
}

pub fn get_scanner(system: Arc<Mutex<System>>) -> Box<dyn PortScanner> {
    #[cfg(target_os = "windows")]
    return Box::new(windows::WindowsScanner::new(system));

    #[cfg(not(target_os = "windows"))]
    panic!("Unsupported OS");
}
