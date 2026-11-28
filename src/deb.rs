// Debian .deb archive inspection and streaming utilities

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::Command;
use crate::terminal::*;

pub struct DebMembers {
    pub control_member: String,
    #[allow(dead_code)]
    pub control_offset: u64,
    #[allow(dead_code)]
    pub control_size: u64,
    pub data_member: String,
    #[allow(dead_code)]
    pub data_offset: u64,
    #[allow(dead_code)]
    pub data_size: u64,
}

pub fn inspect_deb_members(deb_path: &Path) -> DebMembers {
    let mut f = match File::open(deb_path) {
        Ok(file) => file,
        Err(_) => {
            print_error(&format!("Cannot open file: {}", deb_path.display()));
            std::process::exit(1);
        }
    };

    let mut magic = [0u8; 8];
    if f.read_exact(&mut magic).is_err() || &magic != b"!<arch>\n" {
        print_error("Invalid .deb archive (missing !<arch> signature)");
        std::process::exit(1);
    }

    let mut control = None;
    let mut data = None;

    let mut hdr = [0u8; 60];
    while f.read_exact(&mut hdr).is_ok() {
        let name_raw = std::str::from_utf8(&hdr[0..16]).unwrap_or("").trim().trim_end_matches('/');
        let size_str = std::str::from_utf8(&hdr[48..58]).unwrap_or("0").trim();
        let size: u64 = size_str.parse().unwrap_or(0);
        let offset = f.stream_position().unwrap_or(0);

        if name_raw.starts_with("control.tar.") {
            control = Some((name_raw.to_string(), offset, size));
        } else if name_raw.starts_with("data.tar.") {
            data = Some((name_raw.to_string(), offset, size));
        }

        let pad = size % 2;
        if f.seek(SeekFrom::Current((size + pad) as i64)).is_err() {
            break;
        }
    }

    match (control, data) {
        (Some((c_name, c_off, c_sz)), Some((d_name, d_off, d_sz))) => DebMembers {
            control_member: c_name,
            control_offset: c_off,
            control_size: c_sz,
            data_member: d_name,
            data_offset: d_off,
            data_size: d_sz,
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
