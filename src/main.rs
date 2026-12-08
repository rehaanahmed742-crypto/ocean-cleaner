use clap::{Parser, Subcommand};
use anyhow::Result;
use std::path::PathBuf;

mod cleaner;
mod tui;

use cleaner::{AppScanner, ArtifactFinder, OrphanFinder, Safety, Uninstaller, ScanResult, CleanPlan};
use tui::run_tui;

#[derive(Parser)]
#[command(name = "ocean", version, about = "Ocean Cleaner - Thorough Linux application uninstaller and system cleaner", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Dry-run mode: show what would be done without making changes
    #[arg(short, long, global = true)]
    dry_run: bool,

    /// Move deleted items to trash instead of permanent deletion
    #[arg(short, long, global = true)]
    trash: bool,

    /// Force operation without confirmation prompts
    #[arg(short, long, global = true)]
    force: bool,

    /// Verbose output
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan for installed applications and their artifacts
    Scan {
        /// Specific application name to scan (scans all if omitted)
        #[arg(value_name = "APP")]
        app: Option<String>,

        /// Output format
        #[arg(short, long, value_enum, default_value = "table")]
        format: OutputFormat,
    },

    /// Uninstall an application and clean its artifacts
    Uninstall {
        /// Application name to uninstall
        #[arg(value_name = "APP")]
        app: String,

        /// Also remove user data (configs, caches, data)
        #[arg(long)]
        purge: bool,
    },

    /// Find and clean orphaned files and directories
    Orphans {
        /// Clean empty directories
        #[arg(long)]
        empty_dirs: bool,

        /// Clean broken symlinks
        #[arg(long)]
        broken_links: bool,

        /// Clean duplicate files (by content hash)
        #[arg(long)]
        duplicates: bool,
    },

    /// List all detected installed applications
    List {
        /// Output format
        #[arg(short, long, value_enum, default_value = "table")]
        format: OutputFormat,
    },

    /// Launch interactive TUI
    Tui,
}

#[derive(clap::ValueEnum, Clone, Debug)]
enum OutputFormat {
    Table,
    Json,
    Yaml,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize safety system
    let safety = Safety::new(cli.dry_run, cli.trash, cli.force, cli.verbose);

    match cli.command {
        Commands::Scan { app, format } => {
            let scanner = AppScanner::new();
            let finder = ArtifactFinder::new();
            let results = if let Some(app_name) = app {
                vec![scanner.scan_app(&app_name)?]
            } else {
                scanner.scan_all()?
            };

            for result in &results {
                let artifacts = finder.find_artifacts(result)?;

                match format {
                    OutputFormat::Table => print_scan_table(result, &artifacts),
                    OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&(result, artifacts))?),
                    OutputFormat::Yaml => println!("{}", serde_json::to_string(&(result, artifacts))?),
                }
            }
        }

        Commands::Uninstall { app, purge } => {
            let scanner = AppScanner::new();
            let finder = ArtifactFinder::new();
            let result = scanner.scan_app(&app)?;
            let artifacts = finder.find_artifacts(&result)?;

            if !purge {
                // Filter to only system-level artifacts (binaries, desktop entries, etc.)
                let system_artifacts: Vec<_> = artifacts.into_iter()
                    .filter(|a| !a.is_user_data)
                    .collect();
                print_uninstall_plan(&app, &system_artifacts);
                if !safety.dry_run && !safety.force {
                    confirm("Proceed with uninstall?")?;
                }
                Uninstaller::new(safety).execute(&system_artifacts)?;
            } else {
                print_uninstall_plan(&app, &artifacts);
                if !safety.dry_run && !safety.force {
                    confirm("Proceed with PURGE (including user data)? This cannot be undone.")?;
                }
                Uninstaller::new(safety).execute(&artifacts)?;
            }
        }

        Commands::Orphans { empty_dirs, broken_links, duplicates } => {
            let finder = OrphanFinder::new();
            let orphans = finder.find(empty_dirs, broken_links, duplicates)?;
            print_orphans(&orphans);

            if !orphans.is_empty() && !safety.dry_run && !safety.force {
                confirm("Clean these orphans?")?;
            }
            Uninstaller::new(safety).clean_orphans(&orphans)?;
        }

        Commands::List { format } => {
            let scanner = AppScanner::new();
            let apps = scanner.list_all()?;
            match format {
                OutputFormat::Table => print_app_list(&apps),
                OutputFormat::Json => println!("{}", serde_json::to_string_pretty(&apps)?),
                OutputFormat::Yaml => println!("{}", serde_json::to_string(&apps)?),
            }
        }

        Commands::Tui => {
            run_tui()?;
        }
    }

    Ok(())
}

fn print_scan_table(result: &ScanResult, artifacts: &[cleaner::Artifact]) {
    use colored::*;
    println!("\n{}", "═══ Scan Results ═══".bold().cyan());
    println!("Application: {}", result.name.bold());
    println!("Source: {}", result.source);
    println!("Install Path: {}", result.install_path.display());
    println!("\n{}", "Artifacts to clean:".bold().yellow());

    let mut system_count = 0;
    let mut user_count = 0;
    for artifact in artifacts {
        let icon = if artifact.is_user_data { "👤" } else { "⚙️" };
        let color = if artifact.is_user_data { "yellow" } else { "red" };
        let path_str = artifact.path.display().to_string();
        let size_str = format_size(artifact.size);
        println!("  {} {} {} ({})", icon, path_str.color(color), size_str.dimmed(), artifact.category);
        if artifact.is_user_data { user_count += 1; } else { system_count += 1; }
    }
    println!("\n{} system, {} user artifacts", system_count, user_count);
}

fn print_uninstall_plan(app: &str, artifacts: &[cleaner::Artifact]) {
    use colored::*;
    println!("\n{}", format!("═══ Uninstall Plan: {} ═══", app).bold().cyan());
    let total_size: u64 = artifacts.iter().map(|a| a.size).sum();
    for artifact in artifacts {
        let icon = if artifact.is_user_data { "👤" } else { "⚙️" };
        println!("  {} {} ({})", icon, artifact.path.display(), format_size(artifact.size));
    }
    println!("\nTotal: {} artifacts, {}", artifacts.len(), format_size(total_size));
}

fn print_orphans(orphans: &[cleaner::Orphan]) {
    use colored::*;
    println!("\n{}", "═══ Orphaned Items ═══".bold().cyan());
    for orphan in orphans {
        println!("  🗑️  {} ({}) - {}", orphan.path.display(), orphan.kind, format_size(orphan.size));
    }
    let total: u64 = orphans.iter().map(|o| o.size).sum();
    println!("\nTotal: {} items, {}", orphans.len(), format_size(total));
}

fn print_app_list(apps: &[cleaner::AppInfo]) {
    use colored::*;
    println!("\n{}", "═══ Installed Applications ═══".bold().cyan());
    for app in apps {
        println!("  📦 {} [{}] - {}", app.name.bold(), app.source, app.install_path.display());
    }
    println!("\nTotal: {} applications", apps.len());
}

fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{:.1} {}", size, UNITS[unit])
    }
}

fn confirm(msg: &str) -> Result<bool> {
    use std::io::{self, Write};
    print!("{} [y/N]: ", msg);
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().eq_ignore_ascii_case("y"))
}