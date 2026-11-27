use crate::{DangerLevel, PortInfo};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HealthIssue {
    pub severity: Severity,
    pub message: String,
    pub code: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Warning,
    Critical,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HealthReport {
    /// 0-100, 100 is perfect.
    pub score: u32,
    pub issues: Vec<HealthIssue>,
    pub status: HealthStatus,
}

/// Rust's `{:.1}` rounds half to even (91.25 -> 91.2); the UI always showed JS `toFixed` (91.3).
pub fn to_fixed_1(v: f32) -> String {
    format!("{:.1}", (f64::from(v) * 10.0).round() / 10.0)
}

const SHELLS: &[&str] = &["cmd.exe", "powershell.exe", "netcat", "nc", "ncat"];

pub fn analyze(port: &PortInfo) -> HealthReport {
    let mut issues = Vec::new();
    let mut penalty = 0u32;
    let mut push = |severity, message: String, code, cost| {
        issues.push(HealthIssue {
            severity,
            message,
            code,
        });
        penalty += cost;
    };

    match port.cpu_usage {
        Some(cpu) if cpu > 80.0 => push(
            Severity::Critical,
            format!("Extremely High CPU Usage ({}%)", to_fixed_1(cpu)),
            "CPU_CRITICAL",
            40,
        ),
        Some(cpu) if cpu > 50.0 => push(
            Severity::Medium,
            format!("High CPU Usage ({}%)", to_fixed_1(cpu)),
            "CPU_HIGH",
            20,
        ),
        _ => {}
    }

    // The backend sends memory as display text ("1.2 GB"), so the unit is the only signal.
    if port
        .memory_usage
        .as_deref()
        .is_some_and(|m| m.to_lowercase().contains("gb"))
    {
        push(
            Severity::Low,
            "High Memory Consumption (>1GB)".into(),
            "MEM_HIGH",
            10,
        );
    }

    match port.danger_level {
        DangerLevel::Critical => push(
            Severity::Critical,
            "Known Dangerous Port/Service".into(),
            "DANGER_CRITICAL",
            50,
        ),
        DangerLevel::Warning => push(
            Severity::High,
            "Potential Security Risk".into(),
            "DANGER_HIGH",
            30,
        ),
        _ => {}
    }

    let is_shell = SHELLS.contains(&port.process_name.to_lowercase().as_str());
    let is_loopback = port.address == "127.0.0.1" || port.address == "::1";
    if is_shell && !is_loopback {
        push(
            Severity::High,
            "Shell Process Listening on Network".into(),
            "SHELL_LISTENER",
            40,
        );
    }

    let score = 100u32.saturating_sub(penalty);
    let status = match score {
        0..50 => HealthStatus::Critical,
        50..80 => HealthStatus::Warning,
        _ => HealthStatus::Healthy,
    };
    HealthReport {
        score,
        issues,
        status,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_port_is_healthy() {
        let r = analyze(&PortInfo::default());
        assert_eq!((r.score, r.status), (100, HealthStatus::Healthy));
        assert!(r.issues.is_empty());
    }

    #[test]
    fn network_shell_with_high_cpu_is_critical() {
        let p = PortInfo {
            process_name: "PowerShell.exe".into(),
            address: "0.0.0.0".into(),
            cpu_usage: Some(91.25),
            ..Default::default()
        };
        let r = analyze(&p);
        assert_eq!(r.score, 20);
        assert_eq!(r.status, HealthStatus::Critical);
        assert_eq!(r.issues[0].message, "Extremely High CPU Usage (91.3%)");
        assert_eq!(r.issues[1].code, "SHELL_LISTENER");
    }

    #[test]
    fn loopback_shell_is_not_flagged() {
        let p = PortInfo {
            process_name: "cmd.exe".into(),
            address: "127.0.0.1".into(),
            ..Default::default()
        };
        assert!(analyze(&p).issues.is_empty());
    }

    #[test]
    fn score_floors_at_zero() {
        let p = PortInfo {
            process_name: "nc".into(),
            address: "0.0.0.0".into(),
            cpu_usage: Some(99.0),
            memory_usage: Some("2.1 GB".into()),
            danger_level: DangerLevel::Critical,
            ..Default::default()
        };
        assert_eq!(analyze(&p).score, 0);
    }
}
