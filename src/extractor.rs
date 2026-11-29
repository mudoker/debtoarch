// Multi-threaded zero-disk-copy streaming payload decompression

use std::path::Path;
use std::process::Command;
use crate::terminal::*;

pub fn stream_decompress_payload(deb_path: &Path, data_member: &str, dest_pkgdir: &Path) {
    let decompress_pipe = if data_member.ends_with(".xz") {
        format!(
            "ar p \"{}\" \"{}\" | xz -d -T0 | bsdtar -xf - -C \"{}\"",
            deb_path.display(),
            data_member,
            dest_pkgdir.display()
        )
    } else if data_member.ends_with(".zst") {
        format!(
            "ar p \"{}\" \"{}\" | zstd -q -d -c -T0 | bsdtar -xf - -C \"{}\"",
            deb_path.display(),
            data_member,
            dest_pkgdir.display()
        )
    } else if data_member.ends_with(".gz") {
        format!(
            "ar p \"{}\" \"{}\" | gzip -d | bsdtar -xf - -C \"{}\"",
            deb_path.display(),
            data_member,
            dest_pkgdir.display()
        )
    } else {
        format!(
            "ar p \"{}\" \"{}\" | bsdtar -xf - -C \"{}\"",
            deb_path.display(),
            data_member,
            dest_pkgdir.display()
        )
    };

    let status = Command::new("sh").arg("-c").arg(&decompress_pipe).status();
    if !status.map(|s| s.success()).unwrap_or(false) {
        print_error("Failed to stream decompress package payload.");
        std::process::exit(1);
    }
}
