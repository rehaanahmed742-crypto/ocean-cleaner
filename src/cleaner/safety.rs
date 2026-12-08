use anyhow::Result;
use std::path::PathBuf;
use std::fs;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupRecord {
    pub original_path: PathBuf,
    pub backup_path: PathBuf,
    pub timestamp: DateTime<Utc>,
    pub size: u64,
}

#[derive(Clone)]
pub struct Safety {
    pub dry_run: bool,
    pub use_trash: bool,
    pub force: bool,
    pub verbose: bool,
    pub trash_dir: PathBuf,
    pub backup_log: PathBuf,
    pub backups: Vec<BackupRecord>,
}

impl Safety {
    pub fn new(dry_run: bool, use_trash: bool, force: bool, verbose: bool) -> Self {
        let home = dirs::home_dir().unwrap_or_default();
        let trash_dir = home.join(".local/share/ocean/trash");
        let backup_log = home.join(".local/share/ocean/backups.json");
        
        // Load existing backup log
        let backups = Self::load_backup_log(&backup_log).unwrap_or_default();

        Self {
            dry_run,
            use_trash,
            force,
            verbose,
            trash_dir,
            backup_log,
            backups,
        }
    }

    fn load_backup_log(path: &PathBuf) -> Result<Vec<BackupRecord>> {
        if path.exists() {
            let content = fs::read_to_string(path)?;
            Ok(serde_json::from_str(&content)?)
        } else {
            Ok(Vec::new())
        }
    }

    fn save_backup_log(&self) -> Result<()> {
        if let Some(parent) = self.backup_log.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = serde_json::to_string_pretty(&self.backups)?;
        fs::write(&self.backup_log, content)?;
        Ok(())
    }

    pub fn remove(&mut self, path: &PathBuf) -> Result<()> {
        if self.dry_run {
            if self.verbose {
                println!("[DRY-RUN] Would remove: {}", path.display());
            }
            return Ok(());
        }

        if !path.exists() {
            return Ok(());
        }

        // Check if protected
        if self.is_protected(path) {
            anyhow::bail!("Refusing to remove protected path: {}", path.display());
        }

        if self.use_trash {
            self.move_to_trash(path)?;
        } else {
            self.backup_then_delete(path)?;
        }

        if self.verbose {
            println!("Removed: {}", path.display());
        }

        Ok(())
    }

    fn move_to_trash(&mut self, path: &PathBuf) -> Result<()> {
        fs::create_dir_all(&self.trash_dir)?;
        
        let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
        let file_name = path.file_name().unwrap().to_string_lossy();
        let trash_name = format!("{}_{}", timestamp, file_name);
        let trash_path = self.trash_dir.join(trash_name);

        // Move to trash
        fs::rename(path, &trash_path)?;

        // Record backup
        let size = fs::metadata(&trash_path)?.len();
        self.backups.push(BackupRecord {
            original_path: path.clone(),
            backup_path: trash_path,
            timestamp: Utc::now(),
            size,
        });
        self.save_backup_log()?;

        Ok(())
    }

    fn backup_then_delete(&mut self, path: &PathBuf) -> Result<()> {
        // Create a backup in case we need to restore
        let backup_root = dirs::home_dir().unwrap_or_default().join(".local/share/ocean/backups");
        fs::create_dir_all(&backup_root)?;
        
        let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
        let file_name = path.file_name().unwrap().to_string_lossy();
        let backup_name = format!("{}_{}", timestamp, file_name);
        let backup_path = backup_root.join(backup_name);

        // Copy to backup
        fs::copy(path, &backup_path)?;

        // Record backup
        let size = fs::metadata(path)?.len();
        self.backups.push(BackupRecord {
            original_path: path.clone(),
            backup_path,
            timestamp: Utc::now(),
            size,
        });
        self.save_backup_log()?;

        // Delete original
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }

        Ok(())
    }

    pub fn remove_dir(&mut self, path: &PathBuf) -> Result<()> {
        if self.dry_run {
            if self.verbose {
                println!("[DRY-RUN] Would remove directory: {}", path.display());
            }
            return Ok(());
        }

        if !path.exists() {
            return Ok(());
        }

        if self.is_protected(path) {
            anyhow::bail!("Refusing to remove protected directory: {}", path.display());
        }

        // Remove all contents first
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let entry_path = entry.path();
            if entry_path.is_dir() {
                self.remove_dir(&entry_path)?;
            } else {
                self.remove(&entry_path)?;
            }
        }

        // Remove the directory itself
        if self.use_trash {
            self.move_to_trash(path)?;
        } else {
            fs::remove_dir(path)?;
        }

        if self.verbose {
            println!("Removed directory: {}", path.display());
        }

        Ok(())
    }

    pub fn clean_orphans(&mut self, orphans: &[crate::cleaner::Orphan]) -> Result<()> {
        for orphan in orphans {
            if orphan.path.is_dir() {
                self.remove_dir(&orphan.path)?;
            } else {
                self.remove(&orphan.path)?;
            }
        }
        Ok(())
    }

    fn is_protected(&self, path: &PathBuf) -> bool {
        let protected = [
            "/bin", "/sbin", "/usr/bin", "/usr/sbin",
            "/lib", "/lib64", "/usr/lib", "/usr/lib64",
            "/etc", "/boot", "/sys", "/proc", "/dev", "/run",
            "/var/lib/dpkg", "/var/lib/rpm", "/var/lib/flatpak", "/var/snap",
        ];

        for p in protected {
            if path.starts_with(p) {
                return true;
            }
        }
        false
    }

    pub fn list_backups(&self) -> &[BackupRecord] {
        &self.backups
    }

    pub fn restore(&mut self, backup_index: usize) -> Result<()> {
        if backup_index >= self.backups.len() {
            anyhow::bail!("Invalid backup index");
        }

        let record = &self.backups[backup_index];
        
        if self.dry_run {
            println!("[DRY-RUN] Would restore {} to {}", record.backup_path.display(), record.original_path.display());
            return Ok(());
        }

        if record.backup_path.exists() {
            if let Some(parent) = record.original_path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(&record.backup_path, &record.original_path)?;
            println!("Restored: {}", record.original_path.display());
        } else {
            anyhow::bail!("Backup file not found: {}", record.backup_path.display());
        }

        Ok(())
    }
}

impl Drop for Safety {
    fn drop(&mut self) {
        let _ = self.save_backup_log();
    }
}