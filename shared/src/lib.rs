//! One definition of every value that crosses the Tauri IPC boundary, so the
//! backend and the UI cannot drift apart the way two hand-written copies did.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub mod health;
pub mod known_ports;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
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
    pub danger_level: DangerLevel,
    pub danger_description: Option<String>,
    pub is_protected: bool,
    pub security_recommendation: Option<String>,
    pub process_path: Option<String>,
    pub command_line: Option<String>,
    pub start_time: Option<String>,
    pub memory_usage: Option<String>,
    pub cpu_usage: Option<f32>,
    pub parent_pid: Option<u32>,
    pub parent_name: Option<String>,
    pub common_port_description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KillResult {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContainerInfo {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
    pub ports: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub pid: u32,
    pub process_name: String,
    pub port: u16,
    pub action: String,
    pub timestamp: String,
}

/// Stays a bare number on the wire (`danger_level: 3`), but only four values exist.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(from = "u8", into = "u8")]
pub enum DangerLevel {
    #[default]
    Safe,
    Caution,
    Warning,
    Critical,
}

impl From<u8> for DangerLevel {
    fn from(v: u8) -> Self {
        match v {
            0 => Self::Safe,
            1 => Self::Caution,
            2 => Self::Warning,
            _ => Self::Critical,
        }
    }
}

impl From<DangerLevel> for u8 {
    fn from(d: DangerLevel) -> u8 {
        d as u8
    }
}

impl DangerLevel {
    pub const ALL: [DangerLevel; 4] = [Self::Safe, Self::Caution, Self::Warning, Self::Critical];

    pub fn label(self) -> &'static str {
        match self {
            Self::Safe => "Safe",
            Self::Caution => "Caution",
            Self::Warning => "Warning",
            Self::Critical => "Critical",
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Safe => "safe",
            Self::Caution => "caution",
            Self::Warning => "warning",
            Self::Critical => "critical",
        }
    }

    pub fn color_var(self) -> &'static str {
        match self {
            Self::Safe => "var(--accent-green)",
            Self::Caution => "var(--accent-yellow)",
            Self::Warning => "var(--accent-orange)",
            Self::Critical => "var(--accent-red)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProcessKind {
    Development,
    System,
    Database,
    WebServer,
    Container,
    Other,
}

impl ProcessKind {
    /// The backend sends free text; anything unrecognised is `Other`.
    pub fn parse(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "development" => Self::Development,
            "system" => Self::System,
            "database" => Self::Database,
            "web server" => Self::WebServer,
            "container" => Self::Container,
            _ => Self::Other,
        }
    }

    pub fn css_class(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::System => "system",
            Self::Database => "database",
            Self::WebServer => "webserver",
            Self::Container => "container",
            Self::Other => "other",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Category {
    #[default]
    All,
    Favorites,
    Watched,
    Dangerous,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortBy {
    #[default]
    Port,
    Process,
    Pid,
    Type,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDir {
    #[default]
    Asc,
    Desc,
}

impl SortDir {
    pub fn flip(self) -> Self {
        match self {
            Self::Asc => Self::Desc,
            Self::Desc => Self::Asc,
        }
    }
}

pub fn row_class(port: &PortInfo, is_selected: bool) -> String {
    let mut classes = Vec::new();
    if is_selected {
        classes.push("selected");
    }
    match port.danger_level {
        DangerLevel::Critical => classes.push("dangerous"),
        DangerLevel::Warning => classes.push("warning-level"),
        _ => {}
    }
    classes.join(" ")
}

pub fn count_by_type(ports: &[PortInfo]) -> BTreeMap<String, usize> {
    let mut acc = BTreeMap::new();
    for p in ports {
        *acc.entry(p.process_type.clone()).or_insert(0) += 1;
    }
    acc
}

/// JS `localeCompare` ignores case first; plain byte order would put "Zebra" before "apple".
fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| a.cmp(b))
}

pub fn sort_ports(ports: &[PortInfo], by: SortBy, dir: SortDir) -> Vec<PortInfo> {
    let mut out = ports.to_vec();
    out.sort_by(|a, b| {
        let ord = match by {
            SortBy::Port => a.port.cmp(&b.port),
            SortBy::Process => locale_cmp(&a.process_name, &b.process_name),
            SortBy::Pid => a.pid.cmp(&b.pid),
            SortBy::Type => locale_cmp(&a.process_type, &b.process_type),
            SortBy::Danger => b.danger_level.cmp(&a.danger_level),
        };
        match dir {
            SortDir::Asc => ord,
            SortDir::Desc => ord.reverse(),
        }
    });
    out
}

#[derive(Debug, Clone, Default)]
pub struct PortFilter<'a> {
    pub search: &'a str,
    pub category: Category,
    pub process_type: Option<&'a str>,
    pub port_min: Option<u16>,
    pub port_max: Option<u16>,
    pub favorites: &'a [u16],
    pub watched: &'a [u16],
}

impl PortFilter<'_> {
    pub fn matches(&self, p: &PortInfo) -> bool {
        if !self.search.is_empty() {
            let needle = self.search.to_lowercase();
            let hit = p.port.to_string().contains(self.search)
                || p.process_name.to_lowercase().contains(&needle)
                || p.pid.to_string().contains(self.search);
            if !hit {
                return false;
            }
        }
        let in_category = match self.category {
            Category::All => true,
            Category::Favorites => self.favorites.contains(&p.port),
            Category::Watched => self.watched.contains(&p.port),
            Category::Dangerous => p.is_dangerous,
        };
        in_category
            && self.process_type.is_none_or(|t| p.process_type == t)
            && self.port_min.is_none_or(|m| p.port >= m)
            && self.port_max.is_none_or(|m| p.port <= m)
    }
}

pub fn filter_ports(ports: &[PortInfo], f: &PortFilter) -> Vec<PortInfo> {
    ports.iter().filter(|p| f.matches(p)).cloned().collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DangerCounts {
    pub critical: usize,
    pub warning: usize,
    pub caution: usize,
    pub safe: usize,
    pub total: usize,
    pub protected: usize,
}

impl DangerCounts {
    pub fn of(ports: &[PortInfo]) -> Self {
        let mut c = Self::default();
        for p in ports {
            match p.danger_level {
                DangerLevel::Critical => c.critical += 1,
                DangerLevel::Warning => c.warning += 1,
                DangerLevel::Caution => c.caution += 1,
                DangerLevel::Safe => c.safe += 1,
            }
            c.total += p.is_dangerous as usize;
            c.protected += p.is_protected as usize;
        }
        c
    }

    /// 100 minus a weighted penalty; an empty scan counts as perfect.
    pub fn security_score(&self) -> u32 {
        let penalty = self.critical * 30 + self.warning * 15 + self.caution * 5;
        100usize.saturating_sub(penalty) as u32
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecurityLevel {
    Good,
    Moderate,
    Poor,
}

impl SecurityLevel {
    pub fn of_score(score: u32) -> Self {
        match score {
            80.. => Self::Good,
            50.. => Self::Moderate,
            _ => Self::Poor,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(n: u16, name: &str, kind: &str) -> PortInfo {
        PortInfo {
            port: n,
            pid: 1234,
            process_name: name.into(),
            process_type: kind.into(),
            address: "127.0.0.1".into(),
            user: "USER".into(),
            protocol: "TCP".into(),
            state: "LISTENING".into(),
            ..Default::default()
        }
    }

    fn dangerous(mut p: PortInfo, level: u8) -> PortInfo {
        p.is_dangerous = true;
        p.danger_level = level.into();
        p
    }

    #[test]
    fn type_class_matches_known_types_case_insensitively() {
        let cases = [
            ("Development", "development"),
            ("development", "development"),
            ("System", "system"),
            ("Database", "database"),
            ("Web Server", "webserver"),
            ("Container", "container"),
            ("Unknown", "other"),
            ("", "other"),
        ];
        for (input, want) in cases {
            assert_eq!(ProcessKind::parse(input).css_class(), want, "{input}");
        }
    }

    #[test]
    fn danger_level_class_and_label() {
        let want = [
            ("safe", "Safe"),
            ("caution", "Caution"),
            ("warning", "Warning"),
            ("critical", "Critical"),
        ];
        for (lvl, (class, label)) in DangerLevel::ALL.into_iter().zip(want) {
            assert_eq!(lvl.css_class(), class);
            assert_eq!(lvl.label(), label);
        }
    }

    #[test]
    fn danger_level_is_a_bare_number_on_the_wire() {
        let p = dangerous(port(22, "sshd.exe", "System"), 2);
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("\"danger_level\":2"), "{json}");
        let back: PortInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back.danger_level, DangerLevel::Warning);
    }

    fn sample() -> Vec<PortInfo> {
        vec![
            port(3000, "node.exe", "Development"),
            dangerous(port(22, "sshd.exe", "System"), 2),
            dangerous(port(3306, "mysqld.exe", "Database"), 2),
        ]
    }

    #[test]
    fn filter_with_no_criteria_keeps_everything() {
        assert_eq!(filter_ports(&sample(), &PortFilter::default()).len(), 3);
    }

    #[test]
    fn filter_by_port_number_and_process_name() {
        let r = filter_ports(
            &sample(),
            &PortFilter {
                search: "3000",
                ..Default::default()
            },
        );
        assert_eq!(r.iter().map(|p| p.port).collect::<Vec<_>>(), [3000]);
        let r = filter_ports(
            &sample(),
            &PortFilter {
                search: "NODE",
                ..Default::default()
            },
        );
        assert_eq!(r[0].process_name, "node.exe");
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn filter_by_category_and_type() {
        let r = filter_ports(
            &sample(),
            &PortFilter {
                category: Category::Dangerous,
                ..Default::default()
            },
        );
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|p| p.is_dangerous));

        let r = filter_ports(
            &sample(),
            &PortFilter {
                process_type: Some("Database"),
                ..Default::default()
            },
        );
        assert_eq!(r.iter().map(|p| p.port).collect::<Vec<_>>(), [3306]);

        let favs = [3000];
        let r = filter_ports(
            &sample(),
            &PortFilter {
                category: Category::Favorites,
                favorites: &favs,
                ..Default::default()
            },
        );
        assert_eq!(r.iter().map(|p| p.port).collect::<Vec<_>>(), [3000]);
    }

    #[test]
    fn filter_by_port_range() {
        let r = filter_ports(
            &sample(),
            &PortFilter {
                port_min: Some(1000),
                port_max: Some(3200),
                ..Default::default()
            },
        );
        assert_eq!(r.iter().map(|p| p.port).collect::<Vec<_>>(), [3000]);
    }

    #[test]
    fn sort_by_port_and_name() {
        let ports = |v: Vec<PortInfo>| v.iter().map(|p| p.port).collect::<Vec<_>>();
        assert_eq!(
            ports(sort_ports(&sample(), SortBy::Port, SortDir::Asc)),
            [22, 3000, 3306]
        );
        assert_eq!(
            ports(sort_ports(&sample(), SortBy::Port, SortDir::Desc)),
            [3306, 3000, 22]
        );
        let names: Vec<_> = sort_ports(&sample(), SortBy::Process, SortDir::Asc)
            .into_iter()
            .map(|p| p.process_name)
            .collect();
        assert_eq!(names, ["mysqld.exe", "node.exe", "sshd.exe"]);
    }

    #[test]
    fn sort_by_danger_puts_most_dangerous_first_when_ascending() {
        let r = sort_ports(&sample(), SortBy::Danger, SortDir::Asc);
        assert_eq!(r[2].port, 3000);
    }

    #[test]
    fn count_by_type_groups_and_handles_empty() {
        let ports = vec![
            port(1, "a", "Development"),
            port(2, "b", "Development"),
            port(3, "c", "Database"),
        ];
        let c = count_by_type(&ports);
        assert_eq!(c["Development"], 2);
        assert_eq!(c["Database"], 1);
        assert!(count_by_type(&[]).is_empty());
    }

    #[test]
    fn row_class_marks_selection_and_danger() {
        assert_eq!(
            row_class(&dangerous(port(23, "t", "System"), 3), true),
            "selected dangerous"
        );
        assert_eq!(
            row_class(&dangerous(port(22, "s", "System"), 2), false),
            "warning-level"
        );
        assert_eq!(row_class(&port(80, "h", "Web Server"), false), "");
    }

    #[test]
    fn security_score_weights_and_floors_at_zero() {
        let c = DangerCounts::of(&sample());
        assert_eq!((c.warning, c.total, c.safe), (2, 2, 1));
        assert_eq!(c.security_score(), 70);
        assert_eq!(SecurityLevel::of_score(70), SecurityLevel::Moderate);
        let many: Vec<_> = (0..5)
            .map(|i| dangerous(port(i, "x", "System"), 3))
            .collect();
        assert_eq!(DangerCounts::of(&many).security_score(), 0);
        assert_eq!(DangerCounts::of(&[]).security_score(), 100);
    }
}
