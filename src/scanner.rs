// Rapid in-memory directory scanner and archetype classification

use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use crate::archetype::AppArchetype;

pub struct ScanResult {
    pub file_list: Vec<String>,
    pub total_size: u64,
    pub has_multiarch: bool,
    pub has_usr_local: bool,
    pub has_systemd: bool,
    pub has_udev: bool,
    pub has_icons: bool,
    pub is_electron: bool,
    pub has_sandbox: bool,
    pub sandbox_binaries: Vec<PathBuf>,
    pub is_qt: bool,
    pub bundled_sonames: HashSet<String>,
    pub conflicting_libs: Vec<String>,
    pub app_dir: String,
    pub license_file_rel: Option<String>,
    pub candidate_binaries: Vec<PathBuf>,
    pub archetype: AppArchetype,
}

impl ScanResult {
    pub fn new() -> Self {
        Self {
            file_list: Vec::with_capacity(1024),
            total_size: 0,
            has_multiarch: false,
            has_usr_local: false,
            has_systemd: false,
            has_udev: false,
            has_icons: false,
            is_electron: false,
            has_sandbox: false,
            sandbox_binaries: Vec::with_capacity(4),
            is_qt: false,
            bundled_sonames: HashSet::with_capacity(128),
            conflicting_libs: Vec::with_capacity(4),
            app_dir: String::new(),
            license_file_rel: None,
            candidate_binaries: Vec::with_capacity(8),
            archetype: AppArchetype::StandardCli,
        }
    }

    pub fn finalize_archetype(&mut self) {
        if self.is_electron || self.has_sandbox {
            self.archetype = AppArchetype::Electron;
        } else if self.is_qt {
            self.archetype = AppArchetype::QtPlatform;
        } else if self.has_multiarch || self.bundled_sonames.iter().any(|s| s.contains("libgtk")) {
            self.archetype = AppArchetype::GtkDesktop;
        } else {
            self.archetype = AppArchetype::StandardCli;
        }
    }
}

pub fn scan_pkgdir(base: &Path, dir: &Path, res: &mut ScanResult) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Ok(meta) = path.symlink_metadata() {
                if meta.is_dir() {
                    scan_pkgdir(base, &path, res);
                } else {
                    if !meta.file_type().is_symlink() {
                        res.total_size += meta.len();
                    }
                    if let Ok(rel) = path.strip_prefix(base) {
                        let path_str = rel.to_string_lossy().to_string();
                        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

                        if path_str.contains("-linux-gnu") { res.has_multiarch = true; }
                        if path_str.contains("usr/share/icons") { res.has_icons = true; }
                        if path_str.starts_with("usr/local/") {
                            res.has_usr_local = true;
                            if res.app_dir.is_empty() {
                                let parts: Vec<&str> = path_str.split('/').collect();
                                if parts.len() > 2 { res.app_dir = parts[2].to_string(); }
                            }
                        } else if path_str.starts_with("opt/") && res.app_dir.is_empty() {
                            let parts: Vec<&str> = path_str.split('/').collect();
                            if parts.len() > 1 { res.app_dir = parts[1].to_string(); }
                        }

                        if path_str.contains("systemd/system") { res.has_systemd = true; }
                        if path_str.contains("udev/rules.d") { res.has_udev = true; }
                        if name.ends_with(".asar") || name == "resources" { res.is_electron = true; }
                        if name.ends_with("sandbox") {
                            res.has_sandbox = true;
                            res.sandbox_binaries.push(path.clone());
                        }
                        if name.starts_with("libQt") || name == "QtWebEngineProcess" { res.is_qt = true; }

                        if name.contains(".so") {
                            res.bundled_sonames.insert(name.to_string());
                        }

                        if res.license_file_rel.is_none() {
                            let lower = name.to_lowercase();
                            if lower.contains("copyright") || lower.contains("license") || lower.contains("eula") {
                                res.license_file_rel = Some(path_str.clone());
                            }
                        }

                        for bad in &["libgnutls.so", "libnghttp2.so", "libbrotlidec.so", "libbrotlicommon.so"] {
                            if name.starts_with(bad) && !res.conflicting_libs.iter().any(|c| c == bad) {
                                res.conflicting_libs.push(bad.to_string());
                            }
                        }

                        if (path_str.starts_with("usr/bin/") || path_str.starts_with("opt/") || path_str.starts_with("usr/local/"))
                            && !name.contains('.') && !name.is_empty() && res.candidate_binaries.len() < 3 {
                            if meta.permissions().mode() & 0o111 != 0 {
                                res.candidate_binaries.push(path);
                            }
                        }

                        res.file_list.push(path_str);
                    }
                }
            }
        }
    }
}
