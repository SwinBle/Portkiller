# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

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
