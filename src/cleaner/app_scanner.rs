use anyhow::{Result, Context};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;
use which::which;
use regex::Regex;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub name: String,
    pub source: PackageSource,
    pub install_path: PathBuf,
    pub version: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PackageSource {
    Apt,
    Dpkg,
    Flatpak,
    Snap,
    AppImage,
    Opt,
    HomeApplications,
    Cargo,
    Go,
    Pipx,
    Npm,
    Manual,
}

impl std::fmt::Display for PackageSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub name: String,
    pub source: PackageSource,
    pub install_path: PathBuf,
    pub version: Option<String>,
    pub executables: Vec<PathBuf>,
    pub desktop_entries: Vec<PathBuf>,
    pub systemd_units: Vec<PathBuf>,
    pub config_dirs: Vec<PathBuf>,
    pub data_dirs: Vec<PathBuf>,
    pub cache_dirs: Vec<PathBuf>,
}

pub struct AppScanner {
    known_apps: HashMap<String, AppInfo>,
}

impl AppScanner {
    pub fn new() -> Self {
        Self { known_apps: HashMap::new() }
    }

    pub fn scan_all(&mut self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();

        // Scan package managers
        results.extend(self.scan_apt()?);
        results.extend(self.scan_flatpak()?);
        results.extend(self.scan_snap()?);
        
        // Scan common installation directories
        results.extend(self.scan_opt()?);
        results.extend(self.scan_home_applications()?);
        results.extend(self.scan_appimages()?);
        results.extend(self.scan_cargo()?);
        results.extend(self.scan_go()?);
        results.extend(self.scan_pipx()?);
        results.extend(self.scan_npm_global()?);

        Ok(results)
    }

    pub fn scan_app(&mut self, name: &str) -> Result<ScanResult> {
        let all = self.scan_all()?;
        all.into_iter()
            .find(|r| r.name.eq_ignore_ascii_case(name))
            .ok_or_else(|| anyhow::anyhow!("Application '{}' not found", name))
    }

    pub fn list_all(&mut self) -> Result<Vec<AppInfo>> {
        let results = self.scan_all()?;
        Ok(results.into_iter().map(|r| AppInfo {
            name: r.name,
            source: r.source,
            install_path: r.install_path,
            version: r.version,
            description: None,
        }).collect())
    }

    fn scan_apt(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        if which("dpkg-query").is_ok() {
            let output = Command::new("dpkg-query")
                .args(["-W", "-f=${Package}\t${Version}\t${Description}\n"])
                .output()?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                let parts: Vec<&str> = line.split('\t').collect();
                if parts.len() >= 2 {
                    let name = parts[0].to_string();
                    let version = parts[1].to_string();
                    let _description = parts.get(2).map(|s| s.to_string());
                    
                    // Get installed files
                    let files_output = Command::new("dpkg-query")
                        .args(["-L", &name])
                        .output()?;
                    let files: Vec<PathBuf> = String::from_utf8_lossy(&files_output.stdout)
                        .lines()
                        .map(PathBuf::from)
                        .collect();

                    let install_path = files.iter()
                        .find(|p| p.starts_with("/usr/bin") || p.starts_with("/bin"))
                        .map(|p| p.parent().unwrap_or(Path::new("/")).to_path_buf())
                        .unwrap_or_else(|| PathBuf::from("/"));

                    results.push(ScanResult {
                        name,
                        source: PackageSource::Apt,
                        install_path,
                        version: Some(version),
                        executables: files.iter().filter(|p| p.starts_with("/usr/bin") || p.starts_with("/bin")).cloned().collect(),
                        desktop_entries: files.iter().filter(|p| p.ends_with(".desktop")).cloned().collect(),
                        systemd_units: files.iter().filter(|p| p.to_string_lossy().contains("systemd")).cloned().collect(),
                        config_dirs: vec![],
                        data_dirs: vec![],
                        cache_dirs: vec![],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_flatpak(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        if which("flatpak").is_ok() {
            let output = Command::new("flatpak")
                .args(["list", "--app", "--columns=application,version,origin"])
                .output()?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines().skip(1) {
                let parts: Vec<&str> = line.split('\t').collect();
                if parts.len() >= 2 {
                    let app_id = parts[0].to_string();
                    let version = parts[1].to_string();
                    let name = app_id.split('.').last().unwrap_or(&app_id).to_string();
                    
                    let install_path = PathBuf::from(format!("/var/lib/flatpak/app/{}/current/active/files", app_id));
                    
                    results.push(ScanResult {
                        name,
                        source: PackageSource::Flatpak,
                        install_path,
                        version: Some(version),
                        executables: vec![],
                        desktop_entries: vec![],
                        systemd_units: vec![],
                        config_dirs: vec![PathBuf::from(format!("~/.var/app/{}/config", app_id))],
                        data_dirs: vec![PathBuf::from(format!("~/.var/app/{}/data", app_id))],
                        cache_dirs: vec![PathBuf::from(format!("~/.var/app/{}/cache", app_id))],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_snap(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        if which("snap").is_ok() {
            let output = Command::new("snap")
                .args(["list", "--all"])
                .output()?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 3 {
                    let name = parts[0].to_string();
                    let version = parts[1].to_string();
                    
                    let install_path = PathBuf::from(format!("/snap/{}/current", name));
                    
                    results.push(ScanResult {
                        name: name.clone(),
                        source: PackageSource::Snap,
                        install_path,
                        version: Some(version),
                        executables: vec![],
                        desktop_entries: vec![],
                        systemd_units: vec![],
                        config_dirs: vec![PathBuf::from(format!("~/snap/{}/current/.config", name))],
                        data_dirs: vec![PathBuf::from(format!("~/snap/{}/current/.local/share", name))],
                        cache_dirs: vec![PathBuf::from(format!("~/snap/{}/current/.cache", name))],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_opt(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let opt = Path::new("/opt");
        if opt.exists() {
            for entry in WalkDir::new(opt).max_depth(2).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() && path != opt {
                    let name = path.file_name().unwrap().to_string_lossy().to_string();
                    results.push(ScanResult {
                        name: name.clone(),
                        source: PackageSource::Opt,
                        install_path: path.to_path_buf(),
                        version: None,
                        executables: Self::find_executables(path),
                        desktop_entries: Self::find_desktop_entries(path),
                        systemd_units: vec![],
                        config_dirs: vec![],
                        data_dirs: vec![],
                        cache_dirs: vec![],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_home_applications(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        let apps_dir = home.join("Applications");
        if apps_dir.exists() {
            for entry in WalkDir::new(&apps_dir).max_depth(2).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() && path != apps_dir {
                    let name = path.file_name().unwrap().to_string_lossy().to_string();
                    results.push(ScanResult {
                        name: name.clone(),
                        source: PackageSource::HomeApplications,
                        install_path: path.to_path_buf(),
                        version: None,
                        executables: Self::find_executables(path),
                        desktop_entries: Self::find_desktop_entries(path),
                        systemd_units: vec![],
                        config_dirs: vec![],
                        data_dirs: vec![],
                        cache_dirs: vec![],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_appimages(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        let search_dirs = [
            home.join("Applications"),
            home.join(".local/bin"),
            home.join("bin"),
            PathBuf::from("/opt"),
        ];

        for dir in search_dirs {
            if dir.exists() {
                for entry in WalkDir::new(dir).max_depth(3).into_iter().filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() && path.extension().map_or(false, |ext| ext == "AppImage") {
                        let name = path.file_stem().unwrap().to_string_lossy().to_string();
                        results.push(ScanResult {
                            name: name.clone(),
                            source: PackageSource::AppImage,
                            install_path: path.to_path_buf(),
                            version: None,
                            executables: vec![path.to_path_buf()],
                            desktop_entries: vec![],
                            systemd_units: vec![],
                            config_dirs: vec![],
                            data_dirs: vec![],
                            cache_dirs: vec![],
                        });
                    }
                }
            }
        }
        Ok(results)
    }

    fn scan_cargo(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        let cargo_bin = home.join(".cargo/bin");
        if cargo_bin.exists() {
            for entry in WalkDir::new(cargo_bin).max_depth(1).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() && Self::is_executable(path) {
                    let name = path.file_name().unwrap().to_string_lossy().to_string();
                    results.push(ScanResult {
                        name: name.clone(),
                        source: PackageSource::Cargo,
                        install_path: path.to_path_buf(),
                        version: None,
                        executables: vec![path.to_path_buf()],
                        desktop_entries: vec![],
                        systemd_units: vec![],
                        config_dirs: vec![],
                        data_dirs: vec![],
                        cache_dirs: vec![],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_go(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        let go_bin = home.join("go/bin");
        if go_bin.exists() {
            for entry in WalkDir::new(go_bin).max_depth(1).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() && Self::is_executable(path) {
                    let name = path.file_name().unwrap().to_string_lossy().to_string();
                    results.push(ScanResult {
                        name: name.clone(),
                        source: PackageSource::Go,
                        install_path: path.to_path_buf(),
                        version: None,
                        executables: vec![path.to_path_buf()],
                        desktop_entries: vec![],
                        systemd_units: vec![],
                        config_dirs: vec![],
                        data_dirs: vec![],
                        cache_dirs: vec![],
                    });
                }
            }
        }
        Ok(results)
    }

    fn scan_pipx(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        let pipx_bin = home.join(".local/pipx/venvs");
        if pipx_bin.exists() {
            for entry in WalkDir::new(pipx_bin).max_depth(2).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() {
                    let bin_dir = path.join("bin");
                    if bin_dir.exists() {
                        for bin_entry in WalkDir::new(bin_dir).max_depth(1).into_iter().filter_map(|e| e.ok()) {
                            let bin_path = bin_entry.path();
                            if bin_path.is_file() && Self::is_executable(bin_path) {
                                let name = path.file_name().unwrap().to_string_lossy().to_string();
                                results.push(ScanResult {
                                    name: name.clone(),
                                    source: PackageSource::Pipx,
                                    install_path: path.to_path_buf(),
                                    version: None,
                                    executables: vec![bin_path.to_path_buf()],
                                    desktop_entries: vec![],
                                    systemd_units: vec![],
                                    config_dirs: vec![],
                                    data_dirs: vec![],
                                    cache_dirs: vec![],
                                });
                            }
                        }
                    }
                }
            }
        }
        Ok(results)
    }

    fn scan_npm_global(&self) -> Result<Vec<ScanResult>> {
        let mut results = Vec::new();
        let home = dirs::home_dir().unwrap_or_default();
        let npm_bin = home.join(".npm-global/bin");
        if !npm_bin.exists() {
            // Try default npm global
            if let Ok(output) = Command::new("npm").args(["root", "-g"]).output() {
                let npm_root = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
                let bin_dir = npm_root.parent().unwrap_or(&npm_root).join("bin");
                if bin_dir.exists() {
                    for entry in WalkDir::new(bin_dir).max_depth(1).into_iter().filter_map(|e| e.ok()) {
                        let path = entry.path();
                        if path.is_file() {
                            let name = path.file_name().unwrap().to_string_lossy().to_string();
                            results.push(ScanResult {
                                name: name.clone(),
                                source: PackageSource::Npm,
                                install_path: path.to_path_buf(),
                                version: None,
                                executables: vec![path.to_path_buf()],
                                desktop_entries: vec![],
                                systemd_units: vec![],
                                config_dirs: vec![],
                                data_dirs: vec![],
                                cache_dirs: vec![],
                            });
                        }
                    }
                }
            }
        }
        Ok(results)
    }

    fn find_executables(dir: &Path) -> Vec<PathBuf> {
        WalkDir::new(dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file() && Self::is_executable(e.path()))
            .map(|e| e.path().to_path_buf())
            .collect()
    }

    fn find_desktop_entries(dir: &Path) -> Vec<PathBuf> {
        WalkDir::new(dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_file() && e.path().extension().map_or(false, |ext| ext == "desktop"))
            .map(|e| e.path().to_path_buf())
            .collect()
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
}