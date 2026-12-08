# Ocean Cleaner Usage Guide

## Quick Start

```bash
# First, scan to see what's installed
ocean scan

# Then uninstall something
ocean uninstall firefox

# Or use the interactive TUI
ocean tui
```

## Command Reference

### `ocean scan`

Scan for installed applications and their artifacts.

```bash
# Scan all applications
ocean scan

# Scan specific application
ocean scan vscode

# Output as JSON
ocean scan --format json

# Output as YAML
ocean scan --format yaml

# Dry-run (default in TUI)
ocean scan --dry-run
```

**Output Columns:**
- **Application** — Name and source (apt, flatpak, snap, etc.)
- **Install Path** — Where the app is installed
- **Artifacts** — Files/directories that would be cleaned
- **Category** — Type of artifact (Binary, Config, Cache, etc.)
- **User/System** — 👤 = user data (configs, caches), ⚙️ = system files

### `ocean uninstall`

Uninstall an application and optionally purge user data.

```bash
# Uninstall (system files only)
ocean uninstall vscode

# Purge everything including user configs/caches/data
ocean uninstall vscode --purge

# Dry-run to preview
ocean uninstall vscode --dry-run

# Force without confirmation
ocean uninstall vscode --force

# Verbose output
ocean uninstall vscode --verbose
```

**Uninstall Order:**
1. Systemd units (services, sockets, timers)
2. Binaries (executables)
3. Desktop entries (menu items)
4. Icons
5. Libraries
6. Documentation, man pages, completions
7. Config files
8. Data files
9. Cache files
10. Logs

### `ocean orphans`

Find and clean orphaned files and directories.

```bash
# Find all orphans
ocean orphans

# Clean empty directories only
ocean orphans --empty-dirs

# Clean broken symlinks only
ocean orphans --broken-links

# Clean duplicates (by content hash)
ocean orphans --duplicates

# Combine flags
ocean orphans --empty-dirs --broken-links --duplicates
```

**Orphan Types:**
- **EmptyDir** — Directories with no contents
- **BrokenSymlink** — Symlinks pointing to non-existent targets
- **DuplicateFile** — Files with identical content (SHA-256)
- **OrphanConfig** — Config dirs for uninstalled apps
- **OrphanCache** — Cache dirs for uninstalled apps
- **OrphanData** — Data dirs for uninstalled apps

### `ocean list`

List all detected installed applications.

```bash
# Table format (default)
ocean list

# JSON output
ocean list --format json

# YAML output
ocean list --format yaml
```

### `ocean tui`

Launch the interactive terminal UI.

```bash
ocean tui
```

**Tabs:**
1. **Scan** — Browse applications and their artifacts
2. **Orphans** — Browse orphaned items
3. **Settings** — Toggle dry-run, trash, view help

**Keys:**
| Key | Action |
|-----|--------|
| `Tab` / `Shift+Tab` | Switch tabs |
| `↑` / `↓` | Navigate lists |
| `→` | Select app / view artifacts |
| `←` | Back to app list |
| `s` | Scan apps (Scan tab) |
| `o` | Scan orphans (Orphans tab) |
| `d` | Toggle dry-run |
| `t` | Toggle trash mode |
| `u` | Uninstall selected |
| `Enter` | Confirm action |
| `q` | Quit |

## Global Flags

| Flag | Short | Description |
|------|-------|-------------|
| `--dry-run` | `-n` | Preview changes without executing |
| `--trash` | `-t` | Move to trash instead of permanent delete |
| `--force` | `-f` | Skip confirmation prompts |
| `--verbose` | `-v` | Verbose output |

## Safety Features

### Protected Paths
These paths are **never** modified:
```
/bin, /sbin, /usr/bin, /usr/sbin
/lib, /lib64, /usr/lib, /usr/lib64
/etc, /boot, /sys, /proc, /dev, /run
/var/lib/dpkg, /var/lib/rpm, /var/lib/flatpak, /var/snap
```

### Trash
When `--trash` is enabled (default in TUI):
- Items moved to `~/.local/share/ocean/trash/{timestamp}_{filename}`
- Original path preserved in backup log
- Recover with `ocean restore` (planned) or manually from trash dir

### Backup Log
All operations logged to `~/.local/share/ocean/backups.json`:
```json
[
  {
    "original_path": "/home/user/.config/vscode",
    "backup_path": "/home/user/.local/share/ocean/backups/20240115-143022_vscode",
    "timestamp": "2024-01-15T14:30:22Z",
    "size": 1048576
  }
]
```

### Dry-Run Mode
Default in TUI. Shows exactly what would be removed:
```
[DRY-RUN] Would remove: /home/user/.config/vscode
[DRY-RUN] Would remove: /usr/bin/code
```

## Examples

### Remove VS Code Completely
```bash
# Preview what would be removed
ocean scan vscode

# Uninstall with user data purge
ocean uninstall vscode --purge
```

### Clean Up After Uninstalled Apps
```bash
# Find orphaned configs/caches from previously uninstalled apps
ocean orphans --empty-dirs --broken-links

# Review and clean
ocean orphans --empty-dirs --broken-links --duplicates
```

### Automated Cleanup Script
```bash
#!/bin/bash
# weekly-cleanup.sh
ocean orphans --empty-dirs --broken-links --force --trash
```

Add to crontab:
```
0 3 * * 0 /path/to/weekly-cleanup.sh >> /var/log/ocean-cleanup.log 2>&1
```

### Package Manager Integration
```bash
# After apt remove, clean leftovers
sudo apt remove firefox
ocean scan firefox --dry-run
ocean uninstall firefox --purge

# After flatpak uninstall
flatpak uninstall org.mozilla.firefox
ocean orphans --empty-dirs
```

## Configuration

### Environment Variables
```bash
export OCEAN_DRY_RUN=1      # Enable dry-run by default
export OCEAN_TRASH=1        # Enable trash by default
export OCEAN_VERBOSE=1      # Enable verbose output
```

### Shell Aliases
```bash
# Add to ~/.bashrc or ~/.zshrc
alias ocean-scan='ocean scan --dry-run'
alias ocean-clean='ocean orphans --empty-dirs --broken-links --trash'
alias ocean-purge='ocean uninstall --purge --trash'
```

## Troubleshooting

### "Application not found"
```bash
# List all detected apps
ocean list

# Try case-insensitive search
ocean scan "Visual Studio Code"
```

### "Permission denied"
```bash
# System files need sudo
sudo ocean uninstall vscode --purge

# Or run scan as user, uninstall with sudo
ocean scan vscode
sudo ocean uninstall vscode --purge
```

### "Protected path" error
```bash
# Check if path is in protected list
ocean scan vscode --verbose

# Some system files cannot be removed by design
# Use package manager for those: sudo apt remove vscode
```

### TUI not displaying correctly
```bash
# Ensure terminal supports true color
export TERM=xterm-256color
ocean tui

# Or try with basic colors
TERM=vt100 ocean tui
```

## File Locations

| Purpose | Path |
|---------|------|
| Trash | `~/.local/share/ocean/trash/` |
| Backup Log | `~/.local/share/ocean/backups.json` |
| Config (future) | `~/.config/ocean/config.toml` |

## Uninstalling Ocean Cleaner

```bash
# If installed via package manager
sudo dpkg -r ocean-cleaner  # Debian/Ubuntu
sudo rpm -e ocean-cleaner   # Fedora/RHEL

# If installed via binary
sudo rm /usr/local/bin/ocean
rm -rf ~/.local/share/ocean
```