use crate::{ContainerInfo, KillResult};
use std::process::Command;

/// Check if Podman is installed and available
pub async fn is_podman_installed() -> Result<bool, String> {
    let output = Command::new("podman").args(["--version"]).output();

    match output {
        Ok(out) => Ok(out.status.success()),
        Err(_) => Ok(false),
    }
}

/// List all Podman containers (running and stopped)
pub async fn list_containers() -> Result<Vec<ContainerInfo>, String> {
    // Check if podman is installed first
    if !is_podman_installed().await? {
        return Ok(Vec::new());
    }

    let output = Command::new("podman")
        .args([
            "ps",
            "-a",
            "--format",
            "{{.ID}}|{{.Names}}|{{.Image}}|{{.Status}}|{{.Ports}}",
        ])
        .output()
        .map_err(|e| format!("Failed to run podman: {}", e))?;

    if !output.status.success() {
        return Ok(Vec::new());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut containers: Vec<ContainerInfo> = Vec::new();

    for line in stdout.lines() {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() >= 4 {
            let ports: Vec<String> = if parts.len() > 4 && !parts[4].is_empty() {
                parts[4].split(',').map(|s| s.trim().to_string()).collect()
            } else {
                Vec::new()
            };

            containers.push(ContainerInfo {
                id: parts[0].to_string(),
                name: parts[1].to_string(),
                image: parts[2].to_string(),
                status: parts[3].to_string(),
                ports,
            });
        }
    }

    Ok(containers)
}

/// Stop a running container
pub async fn stop_container(container_id: &str) -> Result<KillResult, String> {
    let output = Command::new("podman")
        .args(["stop", container_id])
        .output()
        .map_err(|e| format!("Failed to stop container: {}", e))?;

    if output.status.success() {
        Ok(KillResult {
            success: true,
            message: format!("Container {} stopped successfully", container_id),
        })
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        Ok(KillResult {
            success: false,
            message: format!("Failed to stop container: {}", error),
        })
    }
}

/// Start a stopped container
pub async fn start_container(container_id: &str) -> Result<KillResult, String> {
    let output = Command::new("podman")
        .args(["start", container_id])
        .output()
        .map_err(|e| format!("Failed to start container: {}", e))?;

    if output.status.success() {
        Ok(KillResult {
            success: true,
            message: format!("Container {} started successfully", container_id),
        })
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        Ok(KillResult {
            success: false,
            message: format!("Failed to start container: {}", error),
        })
    }
}

/// Restart a container
pub async fn restart_container(container_id: &str) -> Result<KillResult, String> {
    let output = Command::new("podman")
        .args(["restart", container_id])
        .output()
        .map_err(|e| format!("Failed to restart container: {}", e))?;

    if output.status.success() {
        Ok(KillResult {
            success: true,
            message: format!("Container {} restarted successfully", container_id),
        })
    } else {
        let error = String::from_utf8_lossy(&output.stderr);
        Ok(KillResult {
            success: false,
            message: format!("Failed to restart container: {}", error),
        })
    }
}
