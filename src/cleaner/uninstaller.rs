use anyhow::Result;
use std::path::PathBuf;
use std::process::Command;
use crate::cleaner::{Artifact, Safety};

pub struct Uninstaller {
    safety: Safety,
}

impl Uninstaller {
    pub fn new(safety: Safety) -> Self {
        Self { safety }
    }

    pub fn execute(&mut self, artifacts: &[Artifact]) -> Result<()> {
        // Group by category for proper uninstall order
        let mut by_category: std::collections::HashMap<String, Vec<&Artifact>> = std::collections::HashMap::new();
        
        for artifact in artifacts {
            by_category.entry(artifact.category.to_string()).or_default().push(artifact);
        }

        // Order: systemd units first, then binaries, then desktop entries, then configs/data
        let order = [
            "SystemdUnit",
            "Binary",
            "DesktopEntry",
            "Icon",
            "Library",
            "ManPage",
            "BashCompletion",
            "ZshCompletion",
            "FishCompletion",
            "Documentation",
            "Config",
            "Data",
            "Cache",
            "Log",
        ];

        for category in order {
            if let Some(items) = by_category.get(category) {
                for artifact in items {
                    self.remove_artifact(artifact)?;
                }
            }
        }

        // Handle remaining categories
        for (cat, items) in by_category {
            if !order.contains(&cat.as_str()) {
                for artifact in items {
                    self.remove_artifact(artifact)?;
                }
            }
        }

        Ok(())
    }

    fn remove_artifact(&mut self, artifact: &Artifact) -> Result<()> {
        // Special handling for package manager installed apps
        if artifact.category.to_string() == "Binary" && self.is_package_managed(&artifact.path) {
            self.uninstall_via_package_manager(&artifact.path)?;
        } else {
            self.safety.remove(&artifact.path)?;
        }
        Ok(())
    }

    fn is_package_managed(&self, path: &PathBuf) -> bool {
        // Check if file belongs to a package
        if let Ok(output) = Command::new("dpkg-query")
            .args(["-S", &path.to_string_lossy()])
            .output() {
            return output.status.success();
        }
        false
    }

    fn uninstall_via_package_manager(&self, path: &PathBuf) -> Result<()> {
        // Get package name
        let output = Command::new("dpkg-query")
            .args(["-S", &path.to_string_lossy()])
            .output()?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        if let Some(line) = stdout.lines().next() {
            if let Some(pkg) = line.split(':').next() {
                println!("Uninstalling package: {}", pkg);
                if !self.safety.dry_run {
                    Command::new("apt")
                        .args(["remove", "--purge", "-y", pkg])
                        .status()?;
                }
            }
        }
        Ok(())
    }

    pub fn clean_orphans(&mut self, orphans: &[crate::cleaner::Orphan]) -> Result<()> {
        self.safety.clean_orphans(orphans)
    }
}