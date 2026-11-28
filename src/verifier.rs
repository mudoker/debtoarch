// Post-conversion application compatibility & runtime verification

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use crate::terminal::*;

pub struct VerificationReport {
    #[allow(dead_code)]
    pub is_valid: bool,
    pub executable_count: usize,
    pub missing_libraries: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn verify_converted_package(pkgdir: &Path, pkgname: &str, app_dir: &str) -> VerificationReport {
    let mut executable_count = 0;
    let mut missing_libraries = Vec::new();
    let mut warnings = Vec::new();

    let bin_dir = pkgdir.join("usr/bin");
    if bin_dir.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&bin_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if let Ok(meta) = p.symlink_metadata() {
                    if meta.permissions().mode() & 0o111 != 0 {
                        executable_count += 1;
                    }
                }
            }
        }
    }

    if executable_count == 0 {
        warnings.push("No executable entry point found in /usr/bin.".to_string());
    }

    // Inspect dynamic library linkage for primary binaries
    let target_app_dir = pkgdir.join("opt").join(app_dir);
    let check_binary = if target_app_dir.join(app_dir).is_file() {
        Some(target_app_dir.join(app_dir))
    } else if target_app_dir.join(pkgname).is_file() {
        Some(target_app_dir.join(pkgname))
    } else if bin_dir.join(pkgname).is_file() {
        Some(bin_dir.join(pkgname))
    } else {
        None
    };

    if let Some(bin_path) = check_binary {
        let ld_path = format!(
            "{}:{}/lib",
            target_app_dir.display(),
            target_app_dir.display()
        );

        let out = Command::new("ldd")
            .arg(&bin_path)
            .env("LD_LIBRARY_PATH", &ld_path)
            .output();

        if let Ok(output) = out {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                if line.contains("not found") {
                    let missing = line.split("=>").next().unwrap_or(line).trim();
                    if !missing.is_empty() && !missing_libraries.contains(&missing.to_string()) {
                        missing_libraries.push(missing.to_string());
                    }
                }
            }
        }
    }

    // Verify SUID sandbox permission
    let check_sandbox_script = format!(
        "find \"{}\" -name \"*sandbox\" -type f ! -perm -4000 2>/dev/null",
        pkgdir.display()
    );
    if let Ok(out) = Command::new("sh").arg("-c").arg(&check_sandbox_script).output() {
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                warnings.push(format!("Sandbox binary missing SUID bit (4755): {trimmed}"));
            }
        }
    }

    let is_valid = missing_libraries.is_empty();

    VerificationReport {
        is_valid,
        executable_count,
        missing_libraries,
        warnings,
    }
}

pub fn print_verification_summary(report: &VerificationReport) {
    if report.executable_count > 0 {
        print_verify(&format!("Verified {} executable binary/launcher entry point(s)", report.executable_count));
    }

    if report.missing_libraries.is_empty() {
        print_verify("Dynamic library linkage verified: 0 missing symbols");
    } else {
        print_warn(&format!("Missing library dependencies detected: {}", report.missing_libraries.join(", ")));
        println!("  {DIM}• Tip: Install corresponding Arch packages if runtime dynamic loading fails.{NC}");
    }

    for warn in &report.warnings {
        print_warn(warn);
    }
}
