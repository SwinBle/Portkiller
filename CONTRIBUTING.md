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

- **Rust** 1.70 or higher ([Install](https://rustup.rs/))
- **Node.js** 18 or higher ([Install](https://nodejs.org/))
- **pnpm** or **npm** (latest version)

### Installation

```bash
cd killerport

# Install Node.js dependencies
npm install

# Run in development mode
npm run tauri dev
```

### Project Structure

```
killerport/
├── src/                    # React frontend
│   ├── components/        # React components
│   ├── hooks/             # Custom React hooks
│   ├── utils/             # Utility functions
│   ├── types/             # TypeScript types
│   └── test/              # Test setup
├── src-tauri/             # Rust backend
│   ├── src/               # Rust source code
│   └── Cargo.toml         # Rust dependencies
├── package.json           # Node.js dependencies
└── vite.config.ts         # Vite configuration
```

## Making Changes

1. **Create a feature branch** from `main`:

   ```bash
   git checkout -b feature/your-feature-name
   ```

2. **Make your changes** following our code style guidelines

3. **Test your changes**:

   ```bash
   # Run frontend tests
   npm run test:run

   # Run Rust tests
   cd src-tauri && cargo test

   # Build to verify
   npm run build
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
test(hooks): add tests for useToast hook
```

## Pull Request Process

1. **Update documentation** if you're changing functionality

2. **Ensure all tests pass**:

   ```bash
   npm run test:run
   npm run build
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
- [ ] No unnecessary console.log or debug statements
- [ ] No new TypeScript errors or warnings

## Code Style

### TypeScript/React

- Use **TypeScript** for all new code
- Use **functional components** with hooks
- Use **named exports** (not default exports for components)
- Keep components focused and single-purpose
- Extract reusable logic into custom hooks

```typescript
// ✅ Good
export function PortTable({ ports }: PortTableProps) {
  // ...
}

// ❌ Avoid
export default function PortTable(props: any) {
  // ...
}
```

### Rust

- Follow **rustfmt** conventions
- Use `cargo clippy` to catch common mistakes
- Document public functions and modules

```rust
/// Scans all listening TCP ports on the system.
///
/// Returns a vector of PortInfo structs or an error message.
pub async fn scan_ports() -> Result<Vec<PortInfo>, String> {
    // ...
}
```

### Formatting

We use:

- **2 spaces** for indentation
- **No trailing semicolons** in JavaScript/TypeScript (optional)
- **Single quotes** for strings in TypeScript

## Testing

### Frontend Tests

We use [Vitest](https://vitest.dev/) for testing:

```bash
# Run all tests
npm run test:run

# Run tests in watch mode
npm run test

# Run with coverage
npm run test:coverage
```

### Writing Tests

```typescript
import { describe, it, expect } from "vitest";

describe("myFunction", () => {
  it("should do something", () => {
    expect(myFunction()).toBe(expectedValue);
  });
});
```

### Backend Tests

```bash
cd src-tauri
cargo test
```

## Questions?

If you have questions, feel free to:

- Open an issue for discussion
- Reach out to maintainers

Thank you for contributing! 🙏
