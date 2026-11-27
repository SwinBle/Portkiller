# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Changed

- The UI is now written in Rust with Leptos 0.8 and built by Trunk. React, TypeScript, Vite and npm are gone.
- A Cargo workspace (`shared/`, `frontend/`, `src-tauri/`) shares one definition of `PortInfo` and the other IPC types between the UI and the backend.
- `danger_level` is a `DangerLevel` enum in Rust and still a number on the wire.

### Fixed

- Settings were unreachable. A gear button in the header and the command palette now open them.
- The AI analyzer no longer shows the previous port's result after another port is selected.
- The port detail panel opens beside the table instead of squeezing the table to zero height.
- Modals, toasts and danger colours have colour again: `app.css` used 27 CSS variables that nothing defined.

### Added

- Initial release preparation
- Comprehensive README documentation
- Contributing guidelines
- Security policy
- GitHub Actions CI/CD workflows
- Unit tests for hooks and utilities

### Changed

- Refactored App.tsx into modular components
- Created custom hooks for state management

## [0.1.0] - 2024-XX-XX

### Added

- 🔍 **Port Scanning**: Real-time TCP port scanning using native Windows netstat
- 💀 **Process Management**: Kill processes by port or PID
- 🛡️ **Security Assessment**:
  - Danger level classification (Critical, Warning, Caution, Safe)
  - Security score calculation
  - Security recommendations for vulnerable ports
- 🐳 **Container Support**: Podman container management
  - List containers
  - Start/Stop/Restart containers
  - View container ports
- ⭐ **Favorites & Watch List**: Mark important ports for quick access
- 🔧 **Settings**:
  - Auto-refresh with configurable interval
  - Confirmation before killing processes
  - Toast notifications
- 📌 **System Tray**: Minimize to tray with quick actions
- 🌙 **Dark Mode**: Beautiful dark theme by default

### Security

- Protected processes (PID 0, 4) cannot be killed
- Clear warnings for dangerous ports
- Admin mode detection for elevated permissions
