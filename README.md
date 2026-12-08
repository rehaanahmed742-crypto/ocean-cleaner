# Ocean Cleaner

**A thorough Linux application uninstaller and system cleaner**

[![Build Status](https://github.com/rehaanahmed/ocean-cleaner/workflows/Build%20and%20Release/badge.svg)](https://github.com/rehaanahmed/ocean-cleaner/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Crates.io](https://img.shields.io/crates/v/ocean-cleaner.svg)](https://crates.io/crates/ocean-cleaner)
[![Downloads](https://img.shields.io/github/downloads/rehaanahmed/ocean-cleaner/total.svg)](https://github.com/rehaanahmed/ocean-cleaner/releases)

Ocean Cleaner completely removes applications from Linux systems — not just the package, but all associated configuration files, caches, data directories, desktop entries, icons, systemd units, and orphaned files.

## Features

- **Complete Uninstallation** — Removes binaries, configs, caches, data, desktop entries, icons, systemd units, completions, man pages
- **Multi-Source Support** — apt/dpkg, Flatpak, Snap, AppImage, Cargo, Go, pipx, npm, /opt, ~/Applications
- **Orphan Cleaner** — Finds empty directories, broken symlinks, duplicate files, leftover configs from uninstalled apps
- **Interactive TUI** — Visual interface for safe, discoverable cleaning
- **Safety First** — Dry-run mode, trash/backup before delete, protected system paths
- **Single Binary** — No dependencies, easy to deploy

## Installation

### Pre-built Binaries (Recommended)

Download from [GitHub Releases](https://github.com/rehaanahmed/ocean-cleaner/releases):

```bash
# Linux x86_64
wget https://github.com/rehaanahmed/ocean-cleaner/releases/latest/download/ocean-x86_64-unknown-linux-gnu.tar.gz
tar xzf ocean-x86_64-unknown-linux-gnu.tar.gz
sudo mv ocean /usr/local/bin/

# Linux ARM64
wget https://github.com/rehaanahmed/ocean-cleaner/releases/latest/download/ocean-aarch64-unknown-linux-gnu.tar.gz
tar xzf ocean-aarch64-unknown-linux-gnu.tar.gz
sudo mv ocean /usr/local/bin/
```

### Package Managers

```bash
# Debian/Ubuntu
sudo dpkg -i ocean-cleaner_0.1.0_amd64.deb

# Fedora/RHEL
sudo rpm -i ocean-cleaner-0.1.0-1.x86_64.rpm

# Arch Linux (AUR)
yay -S ocean-cleaner

# AppImage
wget https://github.com/rehaanahmed/ocean-cleaner/releases/latest/download/ocean-x86_64-unknown-linux-gnu.AppImage
chmod +x ocean-x86_64-unknown-linux-gnu.AppImage
./ocean-x86_64-unknown-linux-gnu.AppImage
```

### From Source

```bash
git clone https://github.com/rehaanahmed/ocean-cleaner
cd ocean-cleaner
cargo build --release
sudo cp target/release/ocean /usr/local/bin/
```

## Usage

### CLI

```bash
# Scan all installed applications
ocean scan

# Scan specific application
ocean scan vscode

# List all detected applications
ocean list

# Uninstall an application (system files only)
ocean uninstall vscode

# Uninstall with user data purge (configs, caches, data)
ocean uninstall vscode --purge

# Find and clean orphans
ocean orphans --empty-dirs --broken-links

# Dry-run mode (safe preview)
ocean scan --dry-run
ocean uninstall vscode --dry-run

# Force without confirmation
ocean uninstall vscode --force

# Verbose output
ocean scan --verbose
```

### TUI (Interactive Mode)

```bash
ocean tui
```

Keyboard shortcuts:
- `Tab` / `Shift+Tab` — Switch tabs
- `↑` / `↓` — Navigate
- `→` — Select app / view artifacts
- `←` — Back to app list
- `s` — Scan apps (Scan tab)
- `o` — Scan orphans (Orphans tab)
- `d` — Toggle dry-run
- `t` — Toggle trash mode
- `u` — Uninstall selected
- `q` — Quit

## Supported Package Sources

| Source | Detection | Uninstall |
|--------|-----------|-----------|
| apt/dpkg | ✅ | ✅ (via apt) |
| Flatpak | ✅ | ✅ (via flatpak) |
| Snap | ✅ | ✅ (via snap) |
| AppImage | ✅ | ✅ (file removal) |
| Cargo | ✅ | ✅ (file removal) |
| Go | ✅ | ✅ (file removal) |
| pipx | ✅ | ✅ (file removal) |
| npm global | ✅ | ✅ (file removal) |
| /opt | ✅ | ✅ (file removal) |
| ~/Applications | ✅ | ✅ (file removal) |

## Artifact Categories Cleaned

- **Binaries** — Executables in PATH
- **Desktop Entries** — `.desktop` files in applications menus
- **Systemd Units** — Service, socket, timer files
- **Config** — `~/.config/app`, `/etc/app`, XDG config dirs
- **Data** — `~/.local/share/app`, `/var/lib/app`, XDG data dirs
- **Cache** — `~/.cache/app`, `/var/cache/app`, XDG cache dirs
- **Logs** — `~/.local/state/app`, `/var/log/app`
- **Icons** — `/usr/share/icons`, `/usr/share/pixmaps`
- **Documentation** — `/usr/share/doc/app`
- **Man Pages** — `/usr/share/man`
- **Shell Completions** — bash, zsh, fish
- **Libraries** — Shared libraries in `/usr/lib`, `/usr/local/lib`

## Safety

- **Protected Paths** — Never touches `/bin`, `/sbin`, `/usr/bin`, `/etc`, `/boot`, `/sys`, `/proc`, `/dev`, `/run`, package manager databases
- **Dry-Run** — Preview all changes with `--dry-run` (default in TUI)
- **Trash Mode** — Moves to `~/.local/share/ocean/trash` instead of permanent delete
- **Backup Log** — All operations logged to `~/.local/share/ocean/backups.json` for recovery
- **Confirmation** — Interactive prompts before destructive actions (unless `--force`)

## Configuration

No configuration file needed. All options via CLI flags.

Environment variables:
- `OCEAN_DRY_RUN=1` — Enable dry-run by default
- `OCEAN_TRASH=1` — Enable trash by default
- `OCEAN_VERBOSE=1` — Enable verbose output

## Building from Source

### Requirements

- Rust 1.70+
- Cargo
- `libssl-dev`, `pkg-config` (for building)

### Build

```bash
cargo build --release
```

### Cross-compilation

```bash
# Install cross
cargo install cross --git https://github.com/cross-rs/cross

# Build for ARM64
cross build --release --target aarch64-unknown-linux-gnu

# Build static binary (musl)
cross build --release --target x86_64-unknown-linux-musl
```

### Packaging

```bash
# Debian package
cargo install cargo-deb
cargo deb

# RPM package
cargo install cargo-rpm
cargo rpm build

# AppImage (requires appimagetool)
# See .github/workflows/build.yml for full recipe
```

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests: `cargo test`
5. Submit a pull request

## License

MIT License — see [LICENSE](LICENSE) for details.

## Author

**Rehaan Ahmed** — <rehaanahmed.742@gmail.com>

## Acknowledgments

- Inspired by `stow`, `bleachbit`, `appcleaner` (macOS)
- Built with Rust, `clap`, `ratatui`, `trash`