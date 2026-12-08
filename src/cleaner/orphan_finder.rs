use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::collections::HashMap;
use walkdir::WalkDir;
use dirs;
use sha2::{Sha256, Digest};
use std::fs::File;
use std::io::{BufReader, Read};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Orphan {
    pub path: PathBuf,
    pub kind: OrphanKind,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum OrphanKind {
    EmptyDir,
    BrokenSymlink,
    DuplicateFile,
    OrphanConfig,
    OrphanCache,
    OrphanLog,
    OrphanData,
}

impl std::fmt::Display for OrphanKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub struct OrphanFinder {
    protected_paths: Vec<PathBuf>,
}

impl OrphanFinder {
    pub fn new() -> Self {
        let mut protected = Vec::new();
        protected.push(PathBuf::from("/bin"));
        protected.push(PathBuf::from("/sbin"));
        protected.push(PathBuf::from("/usr/bin"));
        protected.push(PathBuf::from("/usr/sbin"));
        protected.push(PathBuf::from("/lib"));
        protected.push(PathBuf::from("/lib64"));
        protected.push(PathBuf::from("/usr/lib"));
        protected.push(PathBuf::from("/usr/lib64"));
        protected.push(PathBuf::from("/etc"));
        protected.push(PathBuf::from("/boot"));
        protected.push(PathBuf::from("/sys"));
        protected.push(PathBuf::from("/proc"));
        protected.push(PathBuf::from("/dev"));
        protected.push(PathBuf::from("/run"));
        protected.push(PathBuf::from("/var/lib/dpkg"));
        protected.push(PathBuf::from("/var/lib/rpm"));
        protected.push(PathBuf::from("/var/lib/flatpak"));
        protected.push(PathBuf::from("/var/snap"));
        
        Self { protected_paths: protected }
    }

    pub fn find(&self, empty_dirs: bool, broken_links: bool, duplicates: bool) -> Result<Vec<Orphan>> {
        let mut orphans = Vec::new();

        if empty_dirs {
            orphans.extend(self.find_empty_dirs()?);
        }

        if broken_links {
            orphans.extend(self.find_broken_symlinks()?);
        }

        if duplicates {
            orphans.extend(self.find_duplicates()?);
        }

        // Also find orphaned config/cache dirs for uninstalled apps
        orphans.extend(self.find_orphaned_app_dirs()?);

        Ok(orphans)
    }

    fn find_empty_dirs(&self) -> Result<Vec<Orphan>> {
        let mut orphans = Vec::new();
        let search_dirs = self.get_search_dirs();

        for dir in search_dirs {
            if dir.exists() {
                for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_dir() && !self.is_protected(path) {
                        if Self::is_empty_dir(path) {
                            orphans.push(Orphan {
                                path: path.to_path_buf(),
                                kind: OrphanKind::EmptyDir,
                                size: 0,
                            });
                        }
                    }
                }
            }
        }

        Ok(orphans)
    }

    fn is_empty_dir(path: &Path) -> bool {
        path.read_dir().map(|mut d| d.next().is_none()).unwrap_or(false)
    }

    fn find_broken_symlinks(&self) -> Result<Vec<Orphan>> {
        let mut orphans = Vec::new();
        let search_dirs = self.get_search_dirs();

        for dir in search_dirs {
            if dir.exists() {
                for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_symlink() && !self.is_protected(path) {
                        if path.read_link().map(|target| !target.exists()).unwrap_or(true) {
                            let size = path.metadata().map(|m| m.len()).unwrap_or(0);
                            orphans.push(Orphan {
                                path: path.to_path_buf(),
                                kind: OrphanKind::BrokenSymlink,
                                size,
                            });
                        }
                    }
                }
            }
        }

        Ok(orphans)
    }

    fn find_duplicates(&self) -> Result<Vec<Orphan>> {
        let mut orphans = Vec::new();
        let search_dirs = self.get_search_dirs();
        let mut file_hashes: HashMap<String, Vec<PathBuf>> = HashMap::new();

        // Collect file hashes
        for dir in search_dirs {
            if dir.exists() {
                for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() && !self.is_protected(path) {
                        // Skip very large files (>100MB) for performance
                        if let Ok(meta) = path.metadata() {
                            if meta.len() > 100_000_000 {
                                continue;
                            }
                        }
                        if let Ok(hash) = self.hash_file(path) {
                            file_hashes.entry(hash).or_default().push(path.to_path_buf());
                        }
                    }
                }
            }
        }

        // Find duplicates (keep first, mark rest as orphans)
        for (_, paths) in file_hashes {
            if paths.len() > 1 {
                for path in paths.iter().skip(1) {
                    if !self.is_protected(path) {
                        let size = path.metadata().map(|m| m.len()).unwrap_or(0);
                        orphans.push(Orphan {
                            path: path.clone(),
                            kind: OrphanKind::DuplicateFile,
                            size,
                        });
                    }
                }
            }
        }

        Ok(orphans)
    }

    fn hash_file(&self, path: &Path) -> Result<String> {
        let mut file = BufReader::new(File::open(path)?);
        let mut hasher = Sha256::new();
        let mut buffer = [0; 8192];
        loop {
            let n = file.read(&mut buffer)?;
            if n == 0 { break; }
            hasher.update(&buffer[..n]);
        }
        Ok(format!("{:x}", hasher.finalize()))
    }

    fn find_orphaned_app_dirs(&self) -> Result<Vec<Orphan>> {
        let mut orphans = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        
        let config_base = home.join(".config");
        let data_base = home.join(".local/share");
        let cache_base = home.join(".cache");
        let state_base = home.join(".local/state");

        let known_apps = self.get_known_installed_apps()?;

        for base in [&config_base, &data_base, &cache_base, &state_base] {
            if base.exists() {
                for entry in WalkDir::new(base).max_depth(1).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_dir() && path != base && !self.is_protected(path) {
                        let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
                        let is_known = known_apps.iter().any(|app| {
                            let app_lower = app.to_lowercase();
                            name.contains(&app_lower) || app_lower.contains(&name)
                        });
                        
                        if !is_known {
                            let kind = if base.ends_with("cache") { OrphanKind::OrphanCache }
                                else if base.ends_with("config") { OrphanKind::OrphanConfig }
                                else { OrphanKind::OrphanData };
                            
                            let size = Self::dir_size(path);
                            orphans.push(Orphan {
                                path: path.to_path_buf(),
                                kind,
                                size,
                            });
                        }
                    }
                }
            }
        }

        Ok(orphans)
    }

    fn get_known_installed_apps(&self) -> Result<Vec<String>> {
        let mut apps = Vec::new();
        
        // From dpkg
        if which::which("dpkg-query").is_ok() {
            if let Ok(output) = std::process::Command::new("dpkg-query")
                .args(["-W", "-f=${Package}\n"])
                .output() {
                apps.extend(String::from_utf8_lossy(&output.stdout).lines().map(String::from));
            }
        }

        // From flatpak
        if which::which("flatpak").is_ok() {
            if let Ok(output) = std::process::Command::new("flatpak")
                .args(["list", "--app", "--columns=application"])
                .output() {
                apps.extend(String::from_utf8_lossy(&output.stdout).lines().skip(1).map(String::from));
            }
        }

        // From snap
        if which::which("snap").is_ok() {
            if let Ok(output) = std::process::Command::new("snap")
                .args(["list"])
                .output() {
                apps.extend(String::from_utf8_lossy(&output.stdout).lines().skip(1)
                    .filter_map(|l| l.split_whitespace().next().map(String::from)));
            }
        }

        Ok(apps)
    }

    fn get_search_dirs(&self) -> Vec<PathBuf> {
        let home = dirs::home_dir().unwrap_or_default();
        vec![
            home.join(".config"),
            home.join(".local/share"),
            home.join(".cache"),
            home.join(".local/state"),
            home.join("Applications"),
            PathBuf::from("/opt"),
            PathBuf::from("/usr/share/applications"),
            PathBuf::from("/usr/share/icons"),
        ]
    }

    fn is_protected(&self, path: &Path) -> bool {
        for protected in &self.protected_paths {
            if path.starts_with(protected) {
                return true;
            }
        }
        false
    }

    fn dir_size(path: &Path) -> u64 {
        WalkDir::new(path)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.path().metadata().ok())
            .map(|m| m.len())
            .sum()
    }
}