# Ocean Cleaner Design Document

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                        CLI / TUI                            │
└─────────────────────────┬───────────────────────────────────┘
                          │
        ┌─────────────────┼─────────────────┐
        ▼                 ▼                 ▼
┌───────────────┐ ┌───────────────┐ ┌───────────────┐
│ AppScanner    │ │ArtifactFinder │ │ OrphanFinder  │
└───────┬───────┘ └───────┬───────┘ └───────┬───────┘
        │                 │                 │
        └─────────────────┼─────────────────┘
                          ▼
                ┌───────────────────┐
                │   Safety Layer    │
                │  (Dry-run, Trash, │
                │   Confirmations)  │
                └─────────┬─────────┘
                          ▼
                ┌───────────────────┐
                │   Uninstaller     │
                │  (Execution)      │
                └───────────────────┘
```

## Core Components

### 1. AppScanner
Discovers installed applications from multiple sources:
- **Package Managers**: dpkg (apt), flatpak, snap
- **Language Managers**: cargo, go, pipx, npm
- **Manual Installations**: /opt, ~/Applications, AppImages
- **Binary Detection**: Executable files in PATH

Each source returns a `ScanResult` with:
- Application name and version
- Installation path
- Executables, desktop entries, systemd units
- Config/data/cache directory hints

### 2. ArtifactFinder
Given a `ScanResult`, finds all filesystem artifacts belonging to that app:
- **System artifacts**: From package manager databases (dpkg -L)
- **User artifacts**: XDG directories (`~/.config`, `~/.local/share`, `~/.cache`, `~/.local/state`)
- **System-wide artifacts**: `/usr/share`, `/etc`, `/var/lib`, `/var/cache`, `/var/log`
- **Install path artifacts**: Deep scan of the installation directory

Each artifact is categorized and marked as system or user data.

### 3. OrphanFinder
Finds filesystem debris not associated with any installed app:
- **Empty directories**: Recursively finds and lists empty dirs
- **Broken symlinks**: Symlinks pointing to non-existent targets
- **Duplicate files**: Content-hash based deduplication (SHA-256)
- **Orphaned app dirs**: Config/data/cache dirs for apps no longer installed

### 4. Safety Layer
All destructive operations go through the Safety layer:
- **Dry-run mode**: Logs what would be done without executing
- **Trash mode**: Moves to `~/.local/share/ocean/trash` with timestamp
- **Backup mode**: Copies to `~/.local/share/ocean/backups` before deletion
- **Protected paths**: Hardcoded list of system-critical paths never touched
- **Confirmations**: Interactive prompts unless `--force`
- **Audit log**: JSON log of all operations for recovery

### 5. Uninstaller
Orchestrates the actual removal:
- Groups artifacts by category
- Removes in dependency order (systemd units → binaries → configs)
- Handles package-manager uninstalls (apt remove --purge)
- Delegates file operations to Safety layer

## Data Flow

```
User Command
     │
     ▼
┌─────────────┐
│   Parser    │ (clap)
└──────┬──────┘
       │
       ▼
┌─────────────────────────────────────┐
│         AppScanner.scan_all()       │
│  Returns: Vec<ScanResult>           │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│     ArtifactFinder.find_artifacts() │
│  Returns: Vec<Artifact>             │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│      Safety.filter_protected()      │
│  Removes protected paths            │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│    Uninstaller.execute(artifacts)   │
│  - Groups by category               │
│  - Orders by dependency             │
│  - Calls Safety.remove()            │
└─────────────────────────────────────┘
```

## Safety Model

### Protected Paths (Never Removed)
```
/bin, /sbin, /usr/bin, /usr/sbin
/lib, /lib64, /usr/lib, /usr/lib64
/etc, /boot, /sys, /proc, /dev, /run
/var/lib/dpkg, /var/lib/rpm, /var/lib/flatpak, /var/snap
```

### Operation Modes

| Mode | Behavior |
|------|----------|
| Dry-run | Log only, no filesystem changes |
| Trash | Move to `~/.local/share/ocean/trash/{timestamp}_{name}` |
| Backup | Copy to `~/.local/share/ocean/backups/{timestamp}_{name}`, then delete |
| Force | Skip confirmations, use trash/backup per config |

### Recovery
- Trash contents persist until manually cleared
- Backup log at `~/.local/share/ocean/backups.json` tracks all operations
- `ocean restore <index>` restores from backup (planned)

## TUI Architecture

State machine with three tabs:
1. **Scan** — App list + artifact detail pane
2. **Orphans** — List of orphaned items
3. **Settings** — Toggle dry-run, trash, view shortcuts

Event loop:
```
while running:
    draw UI
    read event
    update state
    if action: execute with Safety
```

## Extensibility

### Adding New Package Sources
1. Add method to `AppScanner` (e.g., `scan_homebrew()`)
2. Return `ScanResult` with appropriate `PackageSource`
3. Register in `scan_all()`

### Adding New Artifact Types
1. Add variant to `ArtifactCategory`
2. Update `ArtifactFinder::categorize_file()`
3. Add search paths in `find_system_artifacts()`

### Adding New Orphan Types
1. Add variant to `OrphanKind`
2. Implement detection in `OrphanFinder`
3. Register in `find()`

## Performance Considerations

- **Parallel scanning**: Uses `rayon` for directory walks
- **Incremental hashing**: Only hashes files < 100MB for duplicates
- **Caching**: Package manager queries cached per session
- **Lazy loading**: TUI loads artifacts on-demand

## Future Enhancements

1. **Plugin system** for custom package sources
2. **Configuration file** for custom protected paths, exclusions
3. **Daemon mode** for scheduled orphan cleaning
4. **GUI frontend** (GTK/Qt)
5. **Cloud sync** for backup log across machines
6. **Machine learning** for orphan detection confidence scoring