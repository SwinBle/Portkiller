# Contributing to KillerPort

First off, thank you for considering contributing to KillerPort! 🎉

This document provides guidelines and steps for contributing.

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [Getting Started](#getting-started)
- [Development Setup](#development-setup)
- [Making Changes](#making-changes)
- [Commit Guidelines](#commit-guidelines)
- [Pull Request Process](#pull-request-process)
- [Code Style](#code-style)
- [Testing](#testing)

## Code of Conduct

This project and everyone participating in it is governed by our commitment to creating a welcoming and inclusive environment. Please be respectful and constructive in all interactions.

## Getting Started

1. **Fork the repository** on GitHub
2. **Clone your fork** locally:
   ```bash
   git clone https://github.com/YOUR_USERNAME/killerport.git
   cd killerport
   ```
3. **Add the upstream remote**:
   ```bash
   git remote add upstream https://github.com/ORIGINAL_OWNER/killerport.git
   ```

## Development Setup

### Prerequisites

- **Rust** 1.90 or higher ([Install](https://rustup.rs/)) with the `wasm32-unknown-unknown` target
- **Trunk** and the **Tauri CLI**: `cargo install trunk tauri-cli --locked`

### Installation

```bash
cd killerport

rustup target add wasm32-unknown-unknown

# Run in development mode
cargo tauri dev
```

### Project Structure

```
killerport/
├── shared/                # Types and pure logic shared by UI and backend
├── frontend/              # Leptos UI (WebAssembly, built by Trunk)
│   └── src/components/    # One file per screen region
├── src-tauri/             # Tauri backend
└── Cargo.toml             # Cargo workspace
```

## Making Changes

1. **Create a feature branch** from `main`:

   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make your changes** following our code style guidelines

3. **Test your changes**:

   ```bash
   cargo fmt --all --check
   cargo test --workspace
   cargo clippy --workspace --all-targets -- -D warnings
   cargo clippy -p killerport-ui --target wasm32-unknown-unknown -- -D warnings
   ```

4. **Commit your changes** following our commit guidelines

## Commit Guidelines

We follow [Conventional Commits](https://www.conventionalcommits.org/) specification:

```
<type>(<scope>): <description>

[optional body]

[optional footer]
```

### Types

| Type       | Description                                             |
| ---------- | ------------------------------------------------------- |
| `feat`     | A new feature                                           |
| `fix`      | A bug fix                                               |
| `docs`     | Documentation only changes                              |
| `style`    | Code style changes (formatting, etc.)                   |
| `refactor` | Code change that neither fixes a bug nor adds a feature |
| `perf`     | Performance improvement                                 |
| `test`     | Adding missing tests                                    |
| `chore`    | Changes to build process or auxiliary tools             |

### Examples

```bash
feat(ports): add port range filtering
fix(ui): correct sidebar overflow on small screens
docs: update installation instructions
test(shared): cover port range filtering
```

## Pull Request Process

1. **Update documentation** if you're changing functionality

2. **Ensure all tests pass**:

   ```bash
   cargo fmt --all --check
   cargo test --workspace
   cargo clippy --workspace --all-targets -- -D warnings
   cargo clippy -p killerport-ui --target wasm32-unknown-unknown -- -D warnings
   ```

3. **Push your branch** to your fork:

   ```bash
   git push origin feature/your-feature-name
   ```

4. **Create a Pull Request** with:

   - A clear title following commit conventions
   - A description of what changes you made and why
   - Screenshots for UI changes
   - Reference to related issues (if any)

5. **Respond to review feedback** promptly

### PR Checklist

- [ ] Code follows the project's style guidelines
- [ ] Tests added for new functionality
- [ ] All tests pass
- [ ] Documentation updated (if needed)
- [ ] No leftover debug logging
- [ ] No new Clippy warnings

## Code Style

### Rust

- Follow **rustfmt** conventions
- Use `cargo clippy` to catch common mistakes
- Document public functions and modules
- Put logic that does not touch the DOM in `shared/` so it gets a plain `cargo test`
- In `frontend/`, read app state with `use_app()` instead of passing it down as props

```rust
/// Scans all listening TCP ports on the system.
///
/// Returns a vector of PortInfo structs or an error message.
pub async fn scan_ports() -> Result<Vec<PortInfo>, String> {
    // ...
}
```

## Testing

Unit tests live next to the code (`#[cfg(test)]`). Pure logic in `shared/` is the cheapest to test:

```bash
cargo test --workspace
```

## Questions?

If you have questions, feel free to:

- Open an issue for discussion
- Reach out to maintainers

Thank you for contributing! 🙏
