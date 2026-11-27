use killerport_shared::DangerLevel;

/// List of dangerous/security-sensitive ports
pub const DANGEROUS_PORTS: &[u16] = &[
    // Remote Access - High Risk
    22,   // SSH
    23,   // Telnet
    3389, // RDP
    5900, 5901, 5902, // VNC
    // Database Ports
    3306, 5432, 1433, 1521, 27017, 6379, 9200, 9300, 5984, // Mail
    25, 110, 143, 465, 587, 993, 995, // File Sharing
    20, 21, 69, 445, 139, 137, 138, 2049, // Network Services
    53, 161, 162, 389, 636, 88, // Proxy/VPN
    1080, 3128, 8080, 1194, // Management
    10000, 8443, 9090, // Container
    2375, 2376, 2377, 6443, 10250, 10255, // Messaging
    5672, 15672, 9092, 2181, // Other
    11211, 6666, 6667, 4444, 31337,
];

pub fn get_port_danger_level(port: u16) -> DangerLevel {
    let critical_ports = [23, 21, 445, 2375, 6379, 27017, 11211, 4444, 31337];
    let warning_ports = [22, 3389, 3306, 5432, 1433, 5900, 6443, 10250, 2376];
    let caution_ports = [25, 53, 80, 443, 8080, 161, 389];

    if critical_ports.contains(&port) {
        return DangerLevel::Critical;
    }
    if warning_ports.contains(&port) {
        return DangerLevel::Warning;
    }
    if caution_ports.contains(&port) {
        return DangerLevel::Caution;
    }
    DangerLevel::Safe
}

pub fn get_port_danger_description(port: u16) -> Option<String> {
    match port {
        21 => Some("FTP - Unencrypted file transfer, credentials exposed".to_string()),
        22 => Some("SSH - Secure but frequently targeted for brute force".to_string()),
        23 => Some("Telnet - CRITICAL: Completely unencrypted, never expose!".to_string()),
        25 => Some("SMTP - Mail server, can be used for spam if misconfigured".to_string()),
        53 => Some("DNS - Can be used for amplification attacks".to_string()),
        80 => Some("HTTP - Unencrypted web traffic".to_string()),
        443 => Some("HTTPS - Encrypted web traffic, generally safe".to_string()),
        445 => Some("SMB - CRITICAL: WannaCry, EternalBlue exploits target this!".to_string()),
        3306 => Some("MySQL - Database, ensure strong password".to_string()),
        3389 => Some("RDP - Remote Desktop, high-value target for attackers".to_string()),
        5432 => Some("PostgreSQL - Database, verify authentication settings".to_string()),
        6379 => Some("Redis - CRITICAL: Often runs without authentication!".to_string()),
        8080 => Some("HTTP Proxy - Common dev port, verify if intentional".to_string()),
        _ => None,
    }
}

pub fn get_security_recommendation(port: u16) -> Option<String> {
    match port {
        21 => Some("🔒 Switch to SFTP/SCP for encrypted transfers.".to_string()),
        22 => Some("🔑 Use key-based authentication. Use fail2ban.".to_string()),
        23 => Some("🚫 DISABLE IMMEDIATELY! Replace with SSH.".to_string()),
        3389 => Some("🛡️ Enable NLA. Use VPN. Limit IP ranges.".to_string()),
        3306 => Some("🗄️ Bind to localhost only (127.0.0.1).".to_string()),
        _ => None,
    }
}

pub fn get_common_port_description(port: u16) -> Option<String> {
    match port {
        22 => Some("SSH".to_string()),
        80 => Some("HTTP".to_string()),
        443 => Some("HTTPS".to_string()),
        3000 | 3001 | 5173 | 8080 => Some("Development Server".to_string()),
        3306 => Some("MySQL".to_string()),
        5432 => Some("PostgreSQL".to_string()),
        _ => None,
    }
}

pub fn is_dangerous_port(port: u16) -> bool {
    DANGEROUS_PORTS.contains(&port)
}

pub fn classify_process(process_name: &str, port: u16) -> String {
    let name_lower = process_name.to_lowercase();

    if name_lower.contains("node")
        || name_lower.contains("npm")
        || name_lower.contains("vite")
        || name_lower.contains("cargo")
        || name_lower.contains("python")
        || name_lower.contains("go")
        || [3000, 3001, 5173, 5174, 8080, 4200, 8000].contains(&port)
    {
        return "Development".to_string();
    }

    if name_lower.contains("nginx") || name_lower.contains("apache") || [80, 443].contains(&port) {
        return "Web Server".to_string();
    }

    if name_lower.contains("sql") || name_lower.contains("mongo") || name_lower.contains("redis") {
        return "Database".to_string();
    }

    if name_lower.contains("svchost") || name_lower.contains("system") || port < 1024 {
        return "System".to_string();
    }

    if name_lower.contains("docker") || name_lower.contains("podman") {
        return "Container".to_string();
    }

    "Other".to_string()
}
