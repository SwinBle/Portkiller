# ⚡ KillerPort

<div align="center">

![KillerPort Logo](https://img.shields.io/badge/KillerPort-v0.1.0-blue?style=for-the-badge&logo=rust)

**A powerful port killer and container manager for Windows**

[![Made with Tauri](https://img.shields.io/badge/Made%20with-Tauri%202-FFC131?style=flat-square&logo=tauri)](https://tauri.app/)
[![React](https://img.shields.io/badge/React-19-61DAFB?style=flat-square&logo=react)](https://react.dev/)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.8-3178C6?style=flat-square&logo=typescript)](https://www.typescriptlang.org/)
[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)

[Features](#-features) •
[Installation](#-installation) •
[Usage](#-usage) •
[Development](#-development) •
[Contributing](#-contributing)

</div>

---

## 🎯 What is KillerPort?

KillerPort is a modern desktop application that helps developers and system administrators manage listening ports on their Windows machine. Built with Tauri 2, React 19, and Rust, it provides a beautiful and intuitive interface to:

- **View** all listening ports in real-time
- **Kill** processes occupying specific ports with one click
- **Identify** security risks from dangerous port exposures
- **Manage** Podman containers directly from the app

---

## ✨ Features

### 🔍 Real-time Port Scanning

- Scans all TCP listening ports using native Windows `netstat`
- Auto-refresh with configurable intervals
- Instant manual refresh with system tray support

### 🛡️ Security Risk Assessment

| Level       | Badge             | Description                                |
| ----------- | ----------------- | ------------------------------------------ |
| 🔴 Critical | `danger_level: 3` | Telnet, FTP, SMB, Docker API (unencrypted) |
| 🟠 Warning  | `danger_level: 2` | SSH, RDP, MySQL, PostgreSQL, VNC           |
| 🟡 Caution  | `danger_level: 1` | SMTP, DNS, HTTP, LDAP                      |
| 🟢 Safe     | `danger_level: 0` | Normal ports                               |

- **Security Score**: Overall health score (0-100) based on exposed ports
- **Security Recommendations**: Actionable advice for each dangerous port
- **Protected Process Detection**: Prevents killing critical system processes (PID 0, 4)

### 💀 Process Management

- Kill any process with one click
- Confirmation dialogs for safety
- Admin mode detection for elevated permissions
- Error handling with helpful messages

### 🐳 Podman Container Management

- List all containers (running, stopped, created)
- Start, stop, restart containers
- View container port mappings
- Auto-detect Podman installation

### ⭐ Advanced Features

- **Favorites**: Mark frequently used ports
- **Watch List**: Monitor specific ports
- **Process Type Classification**: Development, Web Server, Database, System, Container
- **Port Range Filtering**: Filter by port number range
- **Sorting**: Sort by port, process name, PID, type, or danger level
- **System Tray**: Minimize to tray with quick actions
- **Dark Mode**: Beautiful dark theme by default

---

## 📸 Screenshots

> 📷 _Screenshots coming soon - Run the app to see the beautiful UI!_

---

## 🚀 Installation

### Prerequisites

Ensure you have the following installed:

| Tool                            | Version | Required    |
| ------------------------------- | ------- | ----------- |
| [Rust](https://rustup.rs/)      | 1.70+   | ✅ Yes      |
| [Node.js](https://nodejs.org/)  | 18+     | ✅ Yes      |
| [pnpm](https://pnpm.io/) or npm | Latest  | ✅ Yes      |
| [Podman](https://podman.io/)    | Latest  | ❌ Optional |

### Quick Start

```bash
# Clone the repository
git clone https://github.com/YOUR_USERNAME/killerport.git
cd killerport

# Install dependencies
npm install

# Run in development mode
npm run tauri dev
```

### Build for Production

```bash
# Build the application
npm run tauri build

# The installer will be in:
# src-tauri/target/release/bundle/msi/killerport_0.1.0_x64.msi
```

---

## 💻 Usage

### Basic Usage

1. **Launch** the application
2. **View** all listening ports in the main table
3. **Click** on any row to see detailed information
4. **Kill** a process by clicking the skull icon (💀)
5. **Star** favorite ports for quick access

### Keyboard Shortcuts

| Shortcut   | Action          |
| ---------- | --------------- |
| `F5`       | Refresh ports   |
| `Ctrl + F` | Focus search    |
| `Escape`   | Clear selection |

### System Tray

Right-click the tray icon to:

- Show/Hide window
- Refresh ports
- Quit application

---

## 🏗️ Development

### Project Structure

```
killerport/
├── src/                    # React frontend
│   ├── App.tsx            # Main application component
│   ├── App.css            # Styles
│   ├── types.ts           # TypeScript type definitions
│   └── components/        # UI components
├── src-tauri/             # Rust backend
│   ├── src/
│   │   ├── lib.rs         # Main entry point & Tauri commands
│   │   ├── port_scanner.rs # Port scanning logic
│   │   └── podman.rs      # Podman container management
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── package.json           # Node.js dependencies
└── README.md
```

### Tech Stack

| Layer             | Technology                                                                         |
| ----------------- | ---------------------------------------------------------------------------------- |
| **Framework**     | [Tauri 2](https://tauri.app/)                                                      |
| **Frontend**      | [React 19](https://react.dev/) + [TypeScript 5.8](https://www.typescriptlang.org/) |
| **Backend**       | [Rust 2021](https://www.rust-lang.org/)                                            |
| **Styling**       | [Tailwind CSS 4](https://tailwindcss.com/)                                         |
| **UI Components** | [Radix UI](https://www.radix-ui.com/) + [Lucide Icons](https://lucide.dev/)        |
| **Build Tool**    | [Vite 7](https://vitejs.dev/)                                                      |

### Available Scripts

```bash
# Development
npm run dev          # Start Vite dev server only
npm run tauri dev    # Start full Tauri app in dev mode

# Building
npm run build        # Build frontend only
npm run tauri build  # Build complete application

# Preview
npm run preview      # Preview production build
```

---

## 🔧 Configuration

### Settings (In-App)

Access settings from the sidebar:

| Setting               | Description                     | Default |
| --------------------- | ------------------------------- | ------- |
| Auto Refresh          | Automatically refresh port list | ✅ On   |
| Refresh Interval      | Seconds between refreshes       | 5       |
| Show Notifications    | Display toast notifications     | ✅ On   |
| Dangerous Port Alerts | Highlight risky ports           | ✅ On   |
| Confirm Before Kill   | Show confirmation dialog        | ✅ On   |
| Dark Mode             | Use dark theme                  | ✅ On   |

### Local Storage

Settings and favorites are persisted in browser localStorage:

- `killerport-settings` - App settings
- `killerport-favorites` - Favorite ports
- `killerport-watched` - Watched ports

---

## 🔒 Security

### Dangerous Ports Detection

KillerPort monitors and alerts on 85+ known dangerous ports including:

- **Remote Access**: SSH (22), Telnet (23), RDP (3389), VNC (5900)
- **Databases**: MySQL (3306), PostgreSQL (5432), MongoDB (27017), Redis (6379)
- **File Sharing**: FTP (21), SMB (445), NFS (2049)
- **Container**: Docker API (2375/2376), Kubernetes (6443)
- **Malware Indicators**: Metasploit (4444), Elite (31337)

### Protected Processes

The following PIDs are protected and cannot be killed:

- `PID 0` - System Idle Process
- `PID 4` - Windows System Kernel

### Permissions

Some processes require Administrator privileges to terminate. If you encounter "Access Denied" errors, run KillerPort as Administrator.

---

## 🤝 Contributing

Contributions are welcome! Please read our [Contributing Guidelines](CONTRIBUTING.md) before submitting a PR.

### How to Contribute

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

### Code Style

- **Rust**: Follow `rustfmt` conventions
- **TypeScript/React**: Follow ESLint + Prettier conventions
- **Commits**: Use [Conventional Commits](https://conventionalcommits.org/)

---

## 📋 Roadmap

- [ ] Linux and macOS support
- [ ] UDP port scanning
- [ ] Port usage history/statistics
- [ ] Export to CSV/JSON
- [ ] Docker support (in addition to Podman)
- [ ] Custom port danger rules
- [ ] i18n (internationalization)
- [ ] Plugin system

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- [Tauri](https://tauri.app/) - For the amazing framework
- [Lucide](https://lucide.dev/) - For beautiful icons
- [Radix UI](https://www.radix-ui.com/) - For accessible components

---

<div align="center">

**⭐ If you find this project useful, please give it a star! ⭐**

Made with ❤️ by the KillerPort Team

</div>
