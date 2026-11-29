// In-place automated filesystem remediation engine

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

pub fn sanitize_maintainer_script(script_path: &Path) -> Option<String> {
    if !script_path.is_file() { return None; }
    let content = fs::read_to_string(script_path).ok()?;
    let mut cleaned_lines = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed == "set -e" || trimmed == "exit 0" {
            continue;
        }
        if trimmed.starts_with("#DEBHELPER#")
            || trimmed.contains("which update-desktop-database")
            || trimmed.contains("which ldconfig")
            || trimmed.contains("which gtk-update-icon-cache")
        {
            continue;
        }
        cleaned_lines.push(line);
    }
    if cleaned_lines.is_empty() { None } else { Some(cleaned_lines.join("\n")) }
}

fn move_dir_contents(src: &Path, dst: &Path) {
    if !src.is_dir() { return; }
    let _ = fs::create_dir_all(dst);
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let _ = fs::rename(entry.path(), dst.join(entry.file_name()));
        }
    }
    let _ = fs::remove_dir_all(src);
}

pub fn apply_filesystem_remediations(
    pkgdir: &Path,
    pkgname: &str,
    app_dir: &str,
    launcher_file: Option<&Path>,
    license_file_rel: Option<&str>,
    conflicting_libs: &[String],
    sandbox_binaries: &[PathBuf],
) {
    for sb in sandbox_binaries {
        let _ = fs::set_permissions(sb, fs::Permissions::from_mode(0o4755));
    }

    move_dir_contents(&pkgdir.join("usr/local"), &pkgdir.join("opt"));

    let usr_lib = pkgdir.join("usr/lib");
    if let Ok(entries) = fs::read_dir(&usr_lib) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() && entry.file_name().to_string_lossy().contains("-linux-gnu") {
                move_dir_contents(&p, &usr_lib);
            }
        }
    }

    for d in &["sbin", "usr/sbin", "games", "usr/games"] {
        move_dir_contents(&pkgdir.join(d), &pkgdir.join("usr/bin"));
    }
    for d in &["lib", "lib64", "usr/lib64"] {
        move_dir_contents(&pkgdir.join(d), &pkgdir.join("usr/lib"));
    }
    move_dir_contents(&pkgdir.join("lib/systemd/system"), &pkgdir.join("usr/lib/systemd/system"));
    let _ = fs::remove_dir_all(pkgdir.join("lib/systemd"));
    move_dir_contents(&pkgdir.join("lib/udev/rules.d"), &pkgdir.join("usr/lib/udev/rules.d"));
    let _ = fs::remove_dir_all(pkgdir.join("lib/udev"));

    let opt_app = pkgdir.join("opt").join(app_dir);
    if opt_app.is_dir() {
        if let Ok(entries) = fs::read_dir(&opt_app) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if conflicting_libs.iter().any(|bad| name.starts_with(bad)) {
                    let _ = fs::remove_file(entry.path());
                }
            }
        }
    }

    if let Some(src_launcher) = launcher_file {
        let target_bin = pkgdir.join("usr/bin").join(pkgname);
        let _ = fs::create_dir_all(pkgdir.join("usr/bin"));
        let _ = fs::remove_file(&target_bin);
        let _ = fs::copy(src_launcher, &target_bin);
        let _ = fs::set_permissions(&target_bin, fs::Permissions::from_mode(0o755));

        if pkgname != app_dir && !app_dir.is_empty() {
            let symlink_bin = pkgdir.join("usr/bin").join(app_dir);
            let _ = fs::remove_file(&symlink_bin);
            let _ = std::os::unix::fs::symlink(pkgname, &symlink_bin);
        }

        let app_dir_path = pkgdir.join("usr/share/applications");
        if let Ok(entries) = fs::read_dir(&app_dir_path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().map(|e| e == "desktop").unwrap_or(false) {
                    if let Ok(content) = fs::read_to_string(&p) {
                        let mut new_lines = Vec::new();
                        for line in content.lines() {
                            if line.starts_with("Exec=") {
                                let rest = &line[5..];
                                let parts: Vec<&str> = rest.split_whitespace().collect();
                                if let Some(&first) = parts.first() {
                                    let bname = Path::new(first).file_name().and_then(|n| n.to_str()).unwrap_or(pkgname);
                                    let new_exec = if first.starts_with("/usr/local/") || first.starts_with("/opt/") {
                                        format!("Exec={pkgname} {}", parts[1..].join(" "))
                                    } else if first.starts_with("/bin/") || first.starts_with("/usr/sbin/") {
                                        format!("Exec=/usr/bin/{bname} {}", parts[1..].join(" "))
                                    } else {
                                        line.to_string()
                                    };
                                    new_lines.push(new_exec.trim_end().to_string());
                                    continue;
                                }
                            }
                            new_lines.push(line.to_string());
                        }
                        let _ = fs::write(&p, new_lines.join("\n") + "\n");
                    }
                }
            }
        }
    }

    if let Some(lic_rel) = license_file_rel {
        let src_lic = pkgdir.join(lic_rel);
        if src_lic.is_file() {
            let lic_dir = pkgdir.join("usr/share/licenses").join(pkgname);
            let _ = fs::create_dir_all(&lic_dir);
            let _ = fs::copy(&src_lic, lic_dir.join("LICENSE"));
        }
    }
}
