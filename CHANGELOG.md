# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure
- CLI with scan, uninstall, orphans, list commands
- Interactive TUI with three tabs (Scan, Orphans, Settings)
- AppScanner for apt/dpkg, Flatpak, Snap, AppImage, Cargo, Go, pipx, npm, /opt, ~/Applications
- ArtifactFinder for system and user artifacts
- OrphanFinder for empty dirs, broken symlinks, duplicates, orphaned app dirs
- Safety layer with dry-run, trash, backup, protected paths
- Uninstaller with category-ordered removal
- GitHub Actions CI/CD for multi-arch builds
- Debian, RPM, AppImage, Arch packaging
- Comprehensive documentation (DESIGN, USAGE, PACKAGING)

## [0.1.0] - 2024-01-15

### Added
- Initial release
- Complete application uninstallation for multiple package sources
- Orphan cleaning (empty dirs, broken symlinks, duplicates)
- Interactive TUI
- Safety features (dry-run, trash, confirmations)
- Multi-format packaging
- MIT License

---

## Release Types

### Major (X.0.0)
- Breaking changes to CLI interface
- Removal of features
- Major architecture changes

### Minor (0.X.0)
- New features (new package sources, artifact types, commands)
- New TUI features
- New packaging formats

### Patch (0.0.X)
- Bug fixes
- Documentation updates
- Minor improvements
- Dependency updates