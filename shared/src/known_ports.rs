pub struct KnownPort {
    pub service: &'static str,
    pub description: &'static str,
}

const KNOWN: &[(u16, &str, &str)] = &[
    (
        21,
        "FTP",
        "File Transfer Protocol - Used for transferring files.",
    ),
    (
        22,
        "SSH",
        "Secure Shell - standard for secure remote logins.",
    ),
    (23, "Telnet", "Unencrypted text communications."),
    (25, "SMTP", "Simple Mail Transfer Protocol - email routing."),
    (
        53,
        "DNS",
        "Domain Name System - resolves domain names to IPs.",
    ),
    (
        80,
        "HTTP",
        "HyperText Transfer Protocol - unencrypted web traffic.",
    ),
    (443, "HTTPS", "Secure HTTP - encrypted web traffic."),
    (
        3000,
        "React/Node",
        "Common default port for React, Next.js, and Node apps.",
    ),
    (
        3001,
        "React/Node (Alt)",
        "Alternative port for Node.js development servers.",
    ),
    (
        3306,
        "MySQL/MariaDB",
        "Default port for MySQL and MariaDB databases.",
    ),
    (
        4000,
        "Elixir/Phoenix",
        "Common port for Elixir/Phoenix or Hexo.",
    ),
    (
        5000,
        "Flask/ASP.NET",
        "Python Flask or ASP.NET Core default port.",
    ),
    (5173, "Vite", "Default port for Vite development server."),
    (5432, "PostgreSQL", "Default port for PostgreSQL database."),
    (6379, "Redis", "Default port for Redis key-value store."),
    (
        8000,
        "Python/Django",
        "Common port for Django or SimpleHTTPServer.",
    ),
    (
        8080,
        "HTTP (Alt)",
        "Common alternative for HTTP, used by Jenkins, Tomcat, etc.",
    ),
    (8888, "Jupyter", "Jupyter Notebook default port."),
    (27017, "MongoDB", "Default port for MongoDB."),
];

pub fn lookup(port: u16) -> Option<KnownPort> {
    KNOWN
        .iter()
        .find(|(p, ..)| *p == port)
        .map(|&(_, service, description)| KnownPort {
            service,
            description,
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn known_and_unknown() {
        assert_eq!(super::lookup(5173).unwrap().service, "Vite");
        assert!(super::lookup(1).is_none());
    }
}
