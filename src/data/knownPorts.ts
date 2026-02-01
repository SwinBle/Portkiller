export const KNOWN_PORTS: Record<number, { service: string; description: string }> = {
  21: { service: "FTP", description: "File Transfer Protocol - Used for transferring files." },
  22: { service: "SSH", description: "Secure Shell - standard for secure remote logins." },
  23: { service: "Telnet", description: "Unencrypted text communications." },
  25: { service: "SMTP", description: "Simple Mail Transfer Protocol - email routing." },
  53: { service: "DNS", description: "Domain Name System - resolves domain names to IPs." },
  80: { service: "HTTP", description: "HyperText Transfer Protocol - unencrypted web traffic." },
  443: { service: "HTTPS", description: "Secure HTTP - encrypted web traffic." },
  3000: { service: "React/Node", description: "Common default port for React, Next.js, and Node apps." },
  3001: { service: "React/Node (Alt)", description: "Alternative port for Node.js development servers." },
  3306: { service: "MySQL/MariaDB", description: "Default port for MySQL and MariaDB databases." },
  4000: { service: "Elixir/Phoenix", description: "Common port for Elixir/Phoenix or Hexo." },
  5000: { service: "Flask/ASP.NET", description: "Python Flask or ASP.NET Core default port." },
  5173: { service: "Vite", description: "Default port for Vite development server." },
  5432: { service: "PostgreSQL", description: "Default port for PostgreSQL database." },
  6379: { service: "Redis", description: "Default port for Redis key-value store." },
  8000: { service: "Python/Django", description: "Common port for Django or SimpleHTTPServer." },
  8080: { service: "HTTP (Alt)", description: "Common alternative for HTTP, used by Jenkins, Tomcat, etc." },
  8888: { service: "Jupyter", description: "Jupyter Notebook default port." },
  27017: { service: "MongoDB", description: "Default port for MongoDB." },
};

export function getPortKnowledge(port: number) {
  return KNOWN_PORTS[port] || null;
}
