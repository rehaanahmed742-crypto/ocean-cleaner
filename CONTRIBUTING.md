# Contributing to Ocean Cleaner

Thank you for your interest in contributing! This document outlines the process for contributing to Ocean Cleaner.

## Code of Conduct

This project follows the [Contributor Covenant](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). By participating, you agree to uphold this code.

## Getting Started

### Prerequisites

- Rust 1.70+ (install via [rustup](https://rustup.rs/))
- Git
- Linux environment (for testing)

### Development Setup

```bash
# Fork and clone
git clone https://github.com/YOUR_USERNAME/ocean-cleaner
cd ocean-cleaner

# Build
cargo build

# Run tests
cargo test

# Run locally
cargo run -- scan

# Run TUI
cargo run -- tui
```

## How to Contribute

### Reporting Bugs

1. Check [existing issues](https://github.com/rehaanahmed/ocean-cleaner/issues) first
2. Create a new issue with:
   - Clear title and description
   - Steps to reproduce
   - Expected vs actual behavior
   - System info: `uname -a`, `ocean --version`, package manager
   - Logs (run with `--verbose`)

### Suggesting Features

1. Check existing issues and discussions
2. Open a feature request with:
   - Clear use case
   - Proposed solution
   - Alternatives considered
   - Impact on existing functionality

### Pull Requests

1. **Fork** the repository
2. **Create a branch**: `git checkout -b feature/amazing-feature`
3. **Make changes** following the guidelines below
4. **Test thoroughly**: `cargo test && cargo clippy`
5. **Commit** with conventional commits: `git commit -m "feat: add amazing feature"`
6. **Push**: `git push origin feature/amazing-feature`
7. **Open PR** against `main`

## Development Guidelines

### Code Style

- Follow Rust standard style (`rustfmt`)
- Run `cargo fmt` before committing
- Run `cargo clippy` and fix all warnings
- Document public APIs with `///` comments

### Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>[optional scope]: <description>

[optional body]

[optional footer(s)]
```

Types:
- `feat` — New feature
- `fix` — Bug fix
- `docs` — Documentation only
- `style` — Formatting, no code change
- `refactor` — Code restructuring
- `test` — Adding tests
- `chore` — Maintenance

Examples:
```
feat(scanner): add support for nix packages
fix(tui): handle empty artifact list gracefully
docs: update usage guide for orphans command
refactor(safety): simplify backup logic
```

### Testing

```bash
# Unit tests
cargo test

# Integration tests
cargo test --test integration

# All tests with output
cargo test -- --nocapture

# Specific test
cargo test test_scan_apt
```

### Adding New Package Sources

1. Add detection method to `AppScanner` in `src/cleaner/app_scanner.rs`
2. Return `ScanResult` with appropriate `PackageSource`
3. Add to `scan_all()` method
4. Add tests in `tests/app_scanner_tests.rs`
5. Update documentation

### Adding New Artifact Types

1. Add variant to `ArtifactCategory` in `src/cleaner/artifact_finder.rs`
2. Update `categorize_file()` function
3. Add search paths in `find_system_artifacts()`
4. Add tests
5. Update documentation

## Project Structure

```
src/
├── main.rs              # CLI entry point
├── cleaner/
│   ├── mod.rs           # Module exports
│   ├── app_scanner.rs   # Application discovery
│   ├── artifact_finder.rs  # Artifact location
│   ├── orphan_finder.rs    # Orphan detection
│   ├── safety.rs        # Safety layer
│   ├── uninstaller.rs   # Removal execution
│   └── utils.rs         # Shared utilities
└── tui/
    └── mod.rs           # Terminal UI

packaging/
├── deb/                 # Debian packaging
├── rpm/                 # RPM packaging
├── arch/                # Arch PKGBUILD
└── appimage/            # AppImage recipe

.github/workflows/
└── build.yml            # CI/CD pipeline

docs/
├── DESIGN.md            # Architecture docs
├── USAGE.md             # User guide
└── PACKAGING.md         # Packaging guide
```

## Review Process

1. **Automated checks** must pass (CI)
2. **Maintainer review** for code quality and design
3. **Testing** on multiple distributions if possible
4. **Merge** after approval

## Release Process

Maintainers only:

1. Update version in `Cargo.toml` and packaging files
2. Update `CHANGELOG.md`
3. Create release PR
4. After merge, tag: `git tag v0.x.y && git push origin v0.x.y`
5. GitHub Actions builds and publishes release

## Getting Help

- Open a [discussion](https://github.com/rehaanahmed/ocean-cleaner/discussions)
- Check [documentation](docs/)
- Review [design docs](docs/DESIGN.md)

## License

By contributing, you agree that your contributions will be licensed under the MIT License.