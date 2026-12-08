use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::collections::HashSet;
use walkdir::WalkDir;
use dirs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artifact {
    pub path: PathBuf,
    pub category: ArtifactCategory,
    pub size: u64,
    pub is_user_data: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ArtifactCategory {
    Binary,
    DesktopEntry,
    SystemdUnit,
    Config,
    Data,
    Cache,
    Log,
    Documentation,
    Icon,
    Library,
    ManPage,
    BashCompletion,
    ZshCompletion,
    FishCompletion,
    Other(String),
}

impl std::fmt::Display for ArtifactCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArtifactCategory::Other(s) => write!(f, "{}", s),
            _ => write!(f, "{:?}", self),
        }
    }
}

pub struct ArtifactFinder {
    protected_paths: HashSet<PathBuf>,
}

impl ArtifactFinder {
    pub fn new() -> Self {
        let mut protected = HashSet::new();
        // System-critical paths that should never be removed
        protected.insert(PathBuf::from("/bin"));
        protected.insert(PathBuf::from("/sbin"));
        protected.insert(PathBuf::from("/usr/bin"));
        protected.insert(PathBuf::from("/usr/sbin"));
        protected.insert(PathBuf::from("/lib"));
        protected.insert(PathBuf::from("/lib64"));
        protected.insert(PathBuf::from("/usr/lib"));
        protected.insert(PathBuf::from("/usr/lib64"));
        protected.insert(PathBuf::from("/etc"));
        protected.insert(PathBuf::from("/boot"));
        protected.insert(PathBuf::from("/sys"));
        protected.insert(PathBuf::from("/proc"));
        protected.insert(PathBuf::from("/dev"));
        protected.insert(PathBuf::from("/run"));
        
        Self { protected_paths: protected }
    }

    pub fn find_artifacts(&self, scan_result: &crate::cleaner::ScanResult) -> Result<Vec<Artifact>> {
        let mut artifacts = Vec::new();

        // Add scanned items
        for exe in &scan_result.executables {
            artifacts.push(Artifact {
                path: exe.clone(),
                category: ArtifactCategory::Binary,
                size: self.get_size(exe),
                is_user_data: false,
            });
        }

        for desktop in &scan_result.desktop_entries {
            artifacts.push(Artifact {
                path: desktop.clone(),
                category: ArtifactCategory::DesktopEntry,
                size: self.get_size(desktop),
                is_user_data: false,
            });
        }

        for unit in &scan_result.systemd_units {
            artifacts.push(Artifact {
                path: unit.clone(),
                category: ArtifactCategory::SystemdUnit,
                size: self.get_size(unit),
                is_user_data: false,
            });
        }

        // Find user config/data/cache directories based on app name
        let app_name = &scan_result.name.to_lowercase();
        artifacts.extend(self.find_user_dirs(app_name)?);

        // Find system-wide artifacts for this app
        artifacts.extend(self.find_system_artifacts(app_name, &scan_result.install_path)?);

        // Deduplicate
        artifacts.sort_by(|a, b| a.path.cmp(&b.path));
        artifacts.dedup_by(|a, b| a.path == b.path);

        Ok(artifacts)
    }

    fn find_user_dirs(&self, app_name: &str) -> Result<Vec<Artifact>> {
        let mut artifacts = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        
        let config_base = home.join(".config");
        let data_base = home.join(".local/share");
        let cache_base = home.join(".cache");
        let state_base = home.join(".local/state");

        // Common patterns for app directories
        let patterns = [
            app_name.to_string(),
            app_name.replace('-', ""),
            app_name.replace('_', ""),
            app_name.replace('.', ""),
        ];

        for pattern in &patterns {
            // Config directories
            let config_dir = config_base.join(pattern);
            if config_dir.exists() {
                artifacts.extend(self.scan_dir(&config_dir, ArtifactCategory::Config, true)?);
            }

            // Data directories
            let data_dir = data_base.join(pattern);
            if data_dir.exists() {
                artifacts.extend(self.scan_dir(&data_dir, ArtifactCategory::Data, true)?);
            }

            // Cache directories
            let cache_dir = cache_base.join(pattern);
            if cache_dir.exists() {
                artifacts.extend(self.scan_dir(&cache_dir, ArtifactCategory::Cache, true)?);
            }

            // State directories
            let state_dir = state_base.join(pattern);
            if state_dir.exists() {
                artifacts.extend(self.scan_dir(&state_dir, ArtifactCategory::Data, true)?);
            }
        }

        Ok(artifacts)
    }

    fn find_system_artifacts(&self, app_name: &str, install_path: &Path) -> Result<Vec<Artifact>> {
        let mut artifacts = Vec::new();
        let patterns = [
            app_name.to_string(),
            app_name.replace('-', ""),
            app_name.replace('_', ""),
        ];

        // Search common system locations
        let search_dirs = [
            ("/usr/share/applications", ArtifactCategory::DesktopEntry),
            ("/usr/share/icons", ArtifactCategory::Icon),
            ("/usr/share/pixmaps", ArtifactCategory::Icon),
            ("/usr/share/doc", ArtifactCategory::Documentation),
            ("/usr/share/man", ArtifactCategory::ManPage),
            ("/usr/share/bash-completion/completions", ArtifactCategory::BashCompletion),
            ("/usr/share/zsh/site-functions", ArtifactCategory::ZshCompletion),
            ("/usr/share/fish/completions", ArtifactCategory::FishCompletion),
            ("/etc", ArtifactCategory::Config),
            ("/var/lib", ArtifactCategory::Data),
            ("/var/cache", ArtifactCategory::Cache),
            ("/var/log", ArtifactCategory::Log),
            ("/usr/lib/systemd/system", ArtifactCategory::SystemdUnit),
            ("/etc/systemd/system", ArtifactCategory::SystemdUnit),
        ];

        for (dir, category) in &search_dirs {
            let path = Path::new(dir);
            if path.exists() {
                for entry in WalkDir::new(path).max_depth(3).into_iter().filter_map(|e| e.ok()) {
                    let p = entry.path();
                    if p.is_file() {
                        let name = p.file_name().unwrap().to_string_lossy().to_lowercase();
                        for pattern in &patterns {
                            if name.contains(pattern) || name.starts_with(pattern) {
                                if !self.is_protected(p) {
                                    artifacts.push(Artifact {
                                        path: p.to_path_buf(),
                                        category: category.clone(),
                                        size: self.get_size(p),
                                        is_user_data: false,
                                    });
                                }
                                break;
                            }
                        }
                    }
                }
            }
        }

        // Also scan the install path itself for additional artifacts
        if install_path.exists() && install_path != Path::new("/") {
            artifacts.extend(self.scan_install_path(install_path)?);
        }

        Ok(artifacts)
    }

    fn scan_install_path(&self, path: &Path) -> Result<Vec<Artifact>> {
        let mut artifacts = Vec::new();
        for entry in WalkDir::new(path).max_depth(4).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file() && !self.is_protected(p) {
                let category = Self::categorize_file(p);
                artifacts.push(Artifact {
                    path: p.to_path_buf(),
                    category,
                    size: self.get_size(p),
                    is_user_data: false,
                });
            }
        }
        Ok(artifacts)
    }

    fn categorize_file(path: &Path) -> ArtifactCategory {
        let name = path.file_name().unwrap().to_string_lossy().to_lowercase();
        let parent = path.parent().unwrap_or(Path::new("")).to_string_lossy().to_lowercase();

        if name.ends_with(".desktop") { return ArtifactCategory::DesktopEntry; }
        if name.ends_with(".service") || name.ends_with(".socket") || name.ends_with(".timer") { return ArtifactCategory::SystemdUnit; }
        if parent.contains("icon") || parent.contains("pixmap") || name.ends_with(".png") || name.ends_with(".svg") || name.ends_with(".xpm") { return ArtifactCategory::Icon; }
        if parent.contains("doc") { return ArtifactCategory::Documentation; }
        if parent.contains("man") { return ArtifactCategory::ManPage; }
        if parent.contains("bash-completion") || name.ends_with(".bash") { return ArtifactCategory::BashCompletion; }
        if parent.contains("zsh") && name.starts_with("_") { return ArtifactCategory::ZshCompletion; }
        if parent.contains("fish") && name.ends_with(".fish") { return ArtifactCategory::FishCompletion; }
        if name.ends_with(".so") || name.ends_with(".a") { return ArtifactCategory::Library; }
        if parent.contains("lib") { return ArtifactCategory::Library; }
        if Self::is_executable(path) { return ArtifactCategory::Binary; }
        
        ArtifactCategory::Other("file".to_string())
    }

    fn is_executable(path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            path.metadata().map(|m| m.mode() & 0o111 != 0).unwrap_or(false)
        }
        #[cfg(not(unix))]
        {
            false
        }
    }

    fn scan_dir(&self, dir: &Path, category: ArtifactCategory, is_user_data: bool) -> Result<Vec<Artifact>> {
        let mut artifacts = Vec::new();
        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            let p = entry.path();
            if p.is_file() && !self.is_protected(p) {
                artifacts.push(Artifact {
                    path: p.to_path_buf(),
                    category: category.clone(),
                    size: self.get_size(p),
                    is_user_data,
                });
            }
        }
        Ok(artifacts)
    }

    fn is_protected(&self, path: &Path) -> bool {
        for protected in &self.protected_paths {
            if path.starts_with(protected) {
                return true;
            }
        }
        false
    }

    fn get_size(&self, path: &Path) -> u64 {
        path.metadata().map(|m| m.len()).unwrap_or(0)
    }
}