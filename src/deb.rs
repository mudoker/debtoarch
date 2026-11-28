// Debian .deb archive inspection and streaming utilities

use std::path::Path;
use std::process::Command;
use crate::terminal::*;

pub struct DebMembers {
    pub control_member: String,
    pub data_member: String,
}

pub fn inspect_deb_members(deb_path: &Path) -> DebMembers {
    let ar_output = Command::new("ar")
        .arg("t")
        .arg(deb_path)
        .output()
        .expect("Failed to list members of .deb archive");

    if !ar_output.status.success() {
        print_error("Failed to inspect .deb archive with ar.");
        std::process::exit(1);
    }

    let ar_members_str = String::from_utf8_lossy(&ar_output.stdout);
    let mut control_member = None;
    let mut data_member = None;

    for line in ar_members_str.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("control.tar.") {
            control_member = Some(trimmed.to_string());
        } else if trimmed.starts_with("data.tar.") {
            data_member = Some(trimmed.to_string());
        }
    }

    match (control_member, data_member) {
        (Some(c), Some(d)) => DebMembers {
            control_member: c,
            data_member: d,
        },
        _ => {
            print_error("Malformed .deb archive: missing control.tar.* or data.tar.*");
            std::process::exit(1);
        }
    }
}

pub fn extract_control_meta(deb_path: &Path, control_member: &str, dest_dir: &Path) {
    let extract_cmd = format!(
        "ar p \"{}\" \"{}\" | bsdtar -xf - -C \"{}\"",
        deb_path.display(),
        control_member,
        dest_dir.display()
    );
    let status = Command::new("sh").arg("-c").arg(&extract_cmd).status();
    if !status.map(|s| s.success()).unwrap_or(false) {
        print_error("Failed to extract Debian control metadata.");
        std::process::exit(1);
    }
}
