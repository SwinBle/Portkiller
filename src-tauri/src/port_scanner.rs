use crate::PortInfo;
use regex::Regex;
use std::collections::HashMap;
use std::process::Command;

/// List of dangerous/security-sensitive ports
/// These ports are commonly targeted by attackers or are critical system services
const DANGEROUS_PORTS: &[u16] = &[
    // Remote Access - High Risk
    22,    // SSH - Brute force attacks
    23,    // Telnet - Unencrypted, very dangerous
    3389,  // RDP - Remote Desktop, high-value target
    5900,  // VNC - Remote desktop
    5901,  // VNC
    5902,  // VNC

    // Database Ports - Data breach risk
    3306,  // MySQL
    5432,  // PostgreSQL
    1433,  // MSSQL
    1521,  // Oracle
    27017, // MongoDB - Often misconfigured
    6379,  // Redis - Often exposed without auth
    9200,  // Elasticsearch
    9300,  // Elasticsearch
    5984,  // CouchDB

    // Mail Servers - Spam/Phishing
    25,    // SMTP
    110,   // POP3
    143,   // IMAP
    465,   // SMTPS
    587,   // SMTP submission
    993,   // IMAPS
    995,   // POP3S

    // File Sharing - Data exfiltration
    20,    // FTP data
    21,    // FTP control - Unencrypted
    69,    // TFTP
    445,   // SMB - WannaCry, EternalBlue
    139,   // NetBIOS
    137,   // NetBIOS
    138,   // NetBIOS
    2049,  // NFS

    // Network Services - Infrastructure attacks
    53,    // DNS - DNS amplification attacks
    161,   // SNMP - Information disclosure
    162,   // SNMP trap
    389,   // LDAP
    636,   // LDAPS
    88,    // Kerberos

    // Proxy/VPN - Bypass security
    1080,  // SOCKS proxy
    3128,  // Squid proxy
    8080,  // HTTP proxy (if not dev)
    1194,  // OpenVPN

    // Management Interfaces
    10000, // Webmin
    8443,  // HTTPS alt (management)
    9090,  // Cockpit/Management

    // Container/Orchestration - Infrastructure risk
    2375,  // Docker API (unencrypted!)
    2376,  // Docker API TLS
    2377,  // Docker Swarm
    6443,  // Kubernetes API
    10250, // Kubelet API
    10255, // Kubelet read-only

    // Messaging/Queue
    5672,  // RabbitMQ
    15672, // RabbitMQ management
    9092,  // Kafka
    2181,  // ZooKeeper

    // Other high-risk
    11211, // Memcached - DDoS amplification
    6666,  // IRC (often malware C2)
    6667,  // IRC
    4444,  // Metasploit default
    31337, // "Elite" - Often backdoors
];

/// Get danger level for a port (0 = safe, 1 = caution, 2 = warning, 3 = critical)
pub fn get_port_danger_level(port: u16) -> u8 {
    // Critical - Extremely dangerous if exposed
    let critical_ports = [
        23,    // Telnet
        21,    // FTP
        445,   // SMB
        2375,  // Docker unencrypted
        6379,  // Redis (often no auth)
        27017, // MongoDB (often no auth)
        11211, // Memcached
        4444,  // Metasploit
        31337, // Backdoor
    ];

    // Warning - High risk services
    let warning_ports = [
        22,    // SSH
        3389,  // RDP
        3306,  // MySQL
        5432,  // PostgreSQL
        1433,  // MSSQL
        5900,  // VNC
        6443,  // K8s API
        10250, // Kubelet
        2376,  // Docker TLS
    ];

    // Caution - Monitor these
    let caution_ports = [
        25,    // SMTP
        53,    // DNS
        80,    // HTTP
        443,   // HTTPS
        8080,  // HTTP alt
        161,   // SNMP
        389,   // LDAP
    ];

    if critical_ports.contains(&port) {
        return 3;
    }
    if warning_ports.contains(&port) {
        return 2;
    }
    if caution_ports.contains(&port) {
        return 1;
    }

    0
}

/// Get danger description for a port
pub fn get_port_danger_description(port: u16) -> Option<String> {
    match port {
        21 => Some("FTP - Unencrypted file transfer, credentials exposed".to_string()),
        22 => Some("SSH - Secure but frequently targeted for brute force".to_string()),
        23 => Some("Telnet - CRITICAL: Completely unencrypted, never expose!".to_string()),
        25 => Some("SMTP - Mail server, can be used for spam if misconfigured".to_string()),
        53 => Some("DNS - Can be used for amplification attacks".to_string()),
        80 => Some("HTTP - Unencrypted web traffic".to_string()),
        110 => Some("POP3 - Unencrypted email retrieval".to_string()),
        139 => Some("NetBIOS - Legacy Windows networking, security risk".to_string()),
        143 => Some("IMAP - Unencrypted email access".to_string()),
        161 => Some("SNMP - Network management, often exposes sensitive info".to_string()),
        389 => Some("LDAP - Directory service, can leak user information".to_string()),
        443 => Some("HTTPS - Encrypted web traffic, generally safe".to_string()),
        445 => Some("SMB - CRITICAL: WannaCry, EternalBlue exploits target this!".to_string()),
        1433 => Some("MSSQL - Database, ensure strong authentication".to_string()),
        1521 => Some("Oracle DB - Database, ensure proper access control".to_string()),
        2375 => Some("Docker API - CRITICAL: Unencrypted, full system access!".to_string()),
        2376 => Some("Docker API TLS - Encrypted but still sensitive".to_string()),
        3306 => Some("MySQL - Database, ensure strong password".to_string()),
        3389 => Some("RDP - Remote Desktop, high-value target for attackers".to_string()),
        5432 => Some("PostgreSQL - Database, verify authentication settings".to_string()),
        5900 => Some("VNC - Remote desktop, verify it's password protected".to_string()),
        6379 => Some("Redis - CRITICAL: Often runs without authentication!".to_string()),
        6443 => Some("K8s API - Kubernetes control plane, very sensitive".to_string()),
        8080 => Some("HTTP Proxy - Common dev port, verify if intentional".to_string()),
        9200 => Some("Elasticsearch - Often exposed without authentication".to_string()),
        10250 => Some("Kubelet - Kubernetes node API, should not be public".to_string()),
        11211 => Some("Memcached - Can be used for massive DDoS amplification".to_string()),
        27017 => Some("MongoDB - CRITICAL: Often runs without authentication!".to_string()),
        31337 => Some("Elite port - Commonly used by malware backdoors".to_string()),
        4444 => Some("Metasploit default - Possible security tool or malware".to_string()),
        _ => None,
    }
}

/// Get security recommendation for a port
pub fn get_security_recommendation(port: u16) -> Option<String> {
    match port {
        // Remote Access
        21 => Some("🔒 Switch to SFTP/SCP for encrypted transfers. If FTP is required, use FTPS with TLS.".to_string()),
        22 => Some("🔑 Use key-based authentication instead of passwords. Change default port. Use fail2ban to block brute force.".to_string()),
        23 => Some("🚫 DISABLE IMMEDIATELY! Replace with SSH. Telnet sends passwords in plaintext.".to_string()),
        3389 => Some("🛡️ Enable Network Level Authentication (NLA). Use VPN for remote access. Limit IP ranges in firewall.".to_string()),
        5900 | 5901 | 5902 => Some("🔐 Set strong VNC password. Use SSH tunnel for access. Consider RDP or TeamViewer instead.".to_string()),

        // Databases
        3306 => Some("🗄️ Bind to localhost only (bind-address=127.0.0.1). Use strong passwords. Enable SSL connections.".to_string()),
        5432 => Some("🐘 Edit pg_hba.conf to restrict access. Use SSL. Set strong passwords for all users.".to_string()),
        1433 => Some("📊 Enable SQL Server Authentication with strong passwords. Use Windows Firewall to restrict access.".to_string()),
        1521 => Some("🏛️ Use Oracle Net encryption. Configure listener with password. Limit TNS access.".to_string()),
        27017 => Some("🍃 ENABLE AUTHENTICATION! Add admin user. Bind to localhost. Use TLS for connections.".to_string()),
        6379 => Some("⚡ Set 'requirepass' in redis.conf. Bind to localhost. Rename dangerous commands.".to_string()),
        9200 | 9300 => Some("🔍 Enable X-Pack security. Use HTTPS. Set up authentication. Bind to localhost if possible.".to_string()),

        // Mail
        25 => Some("📧 Configure SMTP authentication. Use TLS (STARTTLS). Set up SPF/DKIM/DMARC records.".to_string()),
        110 => Some("📬 Switch to POP3S (port 995) for encrypted connections. Or migrate to IMAP.".to_string()),
        143 => Some("📨 Switch to IMAPS (port 993) for encrypted connections.".to_string()),

        // File Sharing
        139 | 445 => Some("📁 Disable SMBv1. Use SMBv3 with encryption. Block at firewall if not needed. Apply all security patches.".to_string()),
        2049 => Some("💾 Use NFSv4 with Kerberos. Configure /etc/exports carefully. Use firewall rules.".to_string()),

        // Web
        80 => Some("🌐 Redirect to HTTPS (443). Use HSTS headers. Keep web server updated.".to_string()),
        443 => Some("✅ Good! Ensure TLS 1.2+ only. Use strong cipher suites. Enable HSTS.".to_string()),
        8080 => Some("🔧 If development: OK. If production: use reverse proxy with HTTPS. Check if intentionally exposed.".to_string()),

        // Container/Orchestration
        2375 => Some("🐳 CRITICAL! Switch to TLS (2376). Never expose Docker API without authentication!".to_string()),
        2376 => Some("🐳 Verify TLS certificates are properly configured. Use Docker client certs.".to_string()),
        6443 => Some("☸️ Use RBAC. Rotate certificates. Enable audit logging. Use network policies.".to_string()),
        10250 | 10255 => Some("☸️ Enable Kubelet authentication. Disable anonymous access. Use network policies.".to_string()),

        // Network Services
        53 => Some("🌍 Enable Response Rate Limiting (RRL). Use DNSSEC. Restrict zone transfers.".to_string()),
        161 | 162 => Some("📡 Use SNMPv3 with authentication and encryption. Change default community strings.".to_string()),
        389 => Some("📋 Switch to LDAPS (636). Configure access controls. Enable audit logging.".to_string()),

        // Caching
        11211 => Some("💨 Bind to localhost. Use SASL authentication. Never expose to internet!".to_string()),

        // Suspicious
        4444 => Some("⚠️ Investigate! Common Metasploit/malware port. Scan system for threats.".to_string()),
        31337 => Some("🚨 HIGH ALERT! Known backdoor port. Run full malware scan immediately!".to_string()),
        6666 | 6667 => Some("⚠️ IRC port - Check if legitimate. Often used for botnet C2 communication.".to_string()),

        // Default: general advice
        _ => None,
    }
}

/// Check if a port is in the dangerous list
pub fn is_dangerous_port(port: u16) -> bool {
    DANGEROUS_PORTS.contains(&port)
}

/// Classify process type based on process name and port
fn classify_process(process_name: &str, port: u16) -> String {
    let name_lower = process_name.to_lowercase();

    // Development tools
    if name_lower.contains("node")
        || name_lower.contains("npm")
        || name_lower.contains("vite")
        || name_lower.contains("webpack")
        || name_lower.contains("cargo")
        || name_lower.contains("rustc")
        || name_lower.contains("python")
        || name_lower.contains("ruby")
        || name_lower.contains("php")
        || name_lower.contains("java")
        || name_lower.contains("dotnet")
        || name_lower.contains("go")
        || [3000, 3001, 5173, 5174, 8080, 4200, 8000, 8888].contains(&port)
    {
        return "Development".to_string();
    }

    // Web servers
    if name_lower.contains("nginx")
        || name_lower.contains("apache")
        || name_lower.contains("httpd")
        || name_lower.contains("iis")
        || name_lower.contains("caddy")
        || [80, 443, 8443].contains(&port)
    {
        return "Web Server".to_string();
    }

    // Databases
    if name_lower.contains("mysql")
        || name_lower.contains("postgres")
        || name_lower.contains("mongo")
        || name_lower.contains("redis")
        || name_lower.contains("sql")
        || name_lower.contains("oracle")
        || name_lower.contains("mariadb")
        || [3306, 5432, 27017, 6379, 1433, 1521].contains(&port)
    {
        return "Database".to_string();
    }

    // System services
    if name_lower.contains("svchost")
        || name_lower.contains("system")
        || name_lower.contains("lsass")
        || name_lower.contains("services")
        || name_lower.contains("wininit")
        || name_lower.contains("csrss")
        || port < 1024
    {
        return "System".to_string();
    }

    // Containers
    if name_lower.contains("podman")
        || name_lower.contains("docker")
        || name_lower.contains("containerd")
    {
        return "Container".to_string();
    }

    "Other".to_string()
}

/// Extended process information
pub struct ProcessExtendedInfo {
    pub name: String,
    pub user: String,
    pub path: Option<String>,
    pub command_line: Option<String>,
    pub start_time: Option<String>,
    pub memory_usage: Option<String>,
    pub parent_pid: Option<u32>,
}

/// Get extended process info from PID using WMIC
fn get_process_info(pid: u32) -> ProcessExtendedInfo {
    // Get basic info from tasklist
    let tasklist_output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {}", pid), "/FO", "CSV", "/NH", "/V"])
        .output();

    let (name, user, memory) = match tasklist_output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let line = stdout.trim();
            if !line.is_empty() && !line.contains("No tasks") {
                // Parse CSV with verbose: "name","pid","session","session#","mem","status","user","cpu_time","title"
                let parts: Vec<&str> = line.split(',').map(|s| s.trim_matches('"')).collect();
                if parts.len() >= 7 {
                    let proc_name = parts[0].to_string();
                    let mem = parts.get(4).map(|s| s.to_string());
                    let proc_user = parts.get(6).map(|s| s.to_string()).unwrap_or("Unknown".to_string());
                    (proc_name, proc_user, mem)
                } else if !parts.is_empty() {
                    (parts[0].to_string(), "Unknown".to_string(), None)
                } else {
                    ("Unknown".to_string(), "Unknown".to_string(), None)
                }
            } else {
                ("Unknown".to_string(), "Unknown".to_string(), None)
            }
        }
        Err(_) => ("Unknown".to_string(), "Unknown".to_string(), None),
    };

    // Get extended info from WMIC
    let wmic_output = Command::new("wmic")
        .args(["process", "where", &format!("ProcessId={}", pid), "get",
               "ExecutablePath,CommandLine,CreationDate,ParentProcessId", "/format:csv"])
        .output();

    let (path, command_line, start_time, parent_pid) = match wmic_output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let lines: Vec<&str> = stdout.lines().filter(|s| !s.trim().is_empty()).collect();

            // Find the data line (skip header)
            if lines.len() >= 2 {
                let data_line = lines.last().unwrap_or(&"");
                let parts: Vec<&str> = data_line.split(',').collect();

                // CSV format: Node,CommandLine,CreationDate,ExecutablePath,ParentProcessId
                if parts.len() >= 5 {
                    let cmd = if parts[1].is_empty() { None } else { Some(parts[1].to_string()) };

                    // Parse creation date (YYYYMMDDHHMMSS.ffffff+ZZZ format)
                    let creation = if !parts[2].is_empty() && parts[2].len() >= 14 {
                        let date_str = &parts[2][..14];
                        if let (Ok(year), Ok(month), Ok(day), Ok(hour), Ok(min)) = (
                            date_str[0..4].parse::<u32>(),
                            date_str[4..6].parse::<u32>(),
                            date_str[6..8].parse::<u32>(),
                            date_str[8..10].parse::<u32>(),
                            date_str[10..12].parse::<u32>(),
                        ) {
                            Some(format!("{:04}-{:02}-{:02} {:02}:{:02}", year, month, day, hour, min))
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    let exe_path = if parts[3].is_empty() { None } else { Some(parts[3].to_string()) };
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
        memory_usage: memory,
        parent_pid,
    }
}

/// Get parent process name from PID
fn get_parent_process_name(parent_pid: Option<u32>) -> Option<String> {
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

/// Get common port description
fn get_common_port_description(port: u16) -> Option<String> {
    match port {
        20 => Some("FTP Data Transfer".to_string()),
        21 => Some("FTP Control".to_string()),
        22 => Some("SSH (Secure Shell)".to_string()),
        23 => Some("Telnet".to_string()),
        25 => Some("SMTP (Email)".to_string()),
        53 => Some("DNS (Domain Name System)".to_string()),
        80 => Some("HTTP (Web)".to_string()),
        110 => Some("POP3 (Email)".to_string()),
        143 => Some("IMAP (Email)".to_string()),
        443 => Some("HTTPS (Secure Web)".to_string()),
        445 => Some("SMB (Windows File Sharing)".to_string()),
        993 => Some("IMAPS (Secure Email)".to_string()),
        995 => Some("POP3S (Secure Email)".to_string()),
        1433 => Some("Microsoft SQL Server".to_string()),
        1521 => Some("Oracle Database".to_string()),
        3000 => Some("Common Dev Server (Node.js, Rails)".to_string()),
        3001 => Some("Development Server Alternate".to_string()),
        3306 => Some("MySQL Database".to_string()),
        3389 => Some("RDP (Remote Desktop)".to_string()),
        4200 => Some("Angular Dev Server".to_string()),
        5000 => Some("Flask / ASP.NET Dev Server".to_string()),
        5173 | 5174 => Some("Vite Dev Server".to_string()),
        5432 => Some("PostgreSQL Database".to_string()),
        5500 => Some("Live Server (VS Code)".to_string()),
        5672 => Some("RabbitMQ".to_string()),
        5900 => Some("VNC Remote Desktop".to_string()),
        6379 => Some("Redis Database".to_string()),
        6443 => Some("Kubernetes API".to_string()),
        8000 => Some("Python Dev Server / Django".to_string()),
        8080 => Some("HTTP Proxy / Tomcat / Dev Server".to_string()),
        8443 => Some("HTTPS Alternate".to_string()),
        8888 => Some("Jupyter Notebook".to_string()),
        9000 => Some("SonarQube / PHP-FPM".to_string()),
        9090 => Some("Prometheus / Cockpit".to_string()),
        9200 => Some("Elasticsearch HTTP".to_string()),
        9300 => Some("Elasticsearch Transport".to_string()),
        10250 => Some("Kubernetes Kubelet".to_string()),
        27017 => Some("MongoDB".to_string()),
        _ => None,
    }
}

/// Scan all listening ports using netstat
pub async fn scan_ports() -> Result<Vec<PortInfo>, String> {
    let output = Command::new("netstat")
        .args(["-ano", "-p", "TCP"])
        .output()
        .map_err(|e| format!("Failed to run netstat: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut ports: Vec<PortInfo> = Vec::new();
    let mut seen_ports: HashMap<u16, bool> = HashMap::new();

    // Parse netstat output
    // Format: Proto  Local Address          Foreign Address        State           PID
    let re = Regex::new(r"TCP\s+(\S+):(\d+)\s+\S+\s+LISTENING\s+(\d+)")
        .map_err(|e| format!("Regex error: {}", e))?;

    for line in stdout.lines() {
        if let Some(caps) = re.captures(line) {
            let address = caps.get(1).map(|m| m.as_str()).unwrap_or("0.0.0.0");
            let port: u16 = caps.get(2)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(0);
            let pid: u32 = caps.get(3)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(0);

            // Skip duplicates
            if seen_ports.contains_key(&port) {
                continue;
            }
            seen_ports.insert(port, true);

            // Get extended process info
            let proc_info = get_process_info(pid);
            let process_type = classify_process(&proc_info.name, port);
            let is_dangerous = is_dangerous_port(port);
            let danger_level = get_port_danger_level(port);
            let danger_description = get_port_danger_description(port);
            let is_protected = pid == 0 || pid == 4; // System processes
            let security_recommendation = get_security_recommendation(port);
            let parent_name = get_parent_process_name(proc_info.parent_pid);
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
                // New extended fields
                process_path: proc_info.path,
                command_line: proc_info.command_line,
                start_time: proc_info.start_time,
                memory_usage: proc_info.memory_usage,
                cpu_usage: None, // CPU usage requires continuous monitoring, skip for now
                parent_pid: proc_info.parent_pid,
                parent_name,
                common_port_description,
            });
        }
    }

    // Sort by port number
    ports.sort_by(|a, b| a.port.cmp(&b.port));

    Ok(ports)
}
