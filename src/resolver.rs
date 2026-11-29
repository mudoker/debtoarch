// Native Arch dependency resolution and ELF header inspection

use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use crate::archetype::AppArchetype;

pub fn map_debian_dep_to_arch(deb: &str) -> Option<&'static str> {
    match deb {
        "libc6" => Some("glibc"),
        "libstdc++6" | "libgcc-s1" | "libgcc1" => Some("gcc-libs"),
        "libgtk-3-0" | "libgtk-3-bin" => Some("gtk3"),
        "libgtk-4-1" | "libgtk-4-bin" => Some("gtk4"),
        "libasound2" => Some("alsa-lib"),
        "libx11-6" | "libx11-xcb1" => Some("libx11"),
        "libxext6" => Some("libxext"),
        "libxcomposite1" => Some("libxcomposite"),
        "libxdamage1" => Some("libxdamage"),
        "libxfixes3" => Some("libxfixes"),
        "libxrandr2" => Some("libxrandr"),
        "libxrender1" => Some("libxrender"),
        "libxtst6" => Some("libxtst"),
        "libxi6" => Some("libxi"),
        "libxcursor1" => Some("libxcursor"),
        "libxcb1" => Some("libxcb"),
        "libxkbcommon0" => Some("libxkbcommon"),
        "libglib2.0-0" => Some("glib2"),
        "libcairo2" => Some("cairo"),
        "libpango-1.0-0" | "libpangocairo-1.0-0" => Some("pango"),
        "libnss3" => Some("nss"),
        "libnspr4" => Some("nspr"),
        "libcurl4" => Some("curl"),
        "libcurl3-gnutls" | "libcurl4-gnutls-dev" => Some("libcurl-gnutls"),
        "zlib1g" => Some("zlib"),
        "libssl3" | "libssl1.1" => Some("openssl"),
        "libdbus-1-3" => Some("dbus"),
        "libexpat1" => Some("expat"),
        "libdrm2" => Some("libdrm"),
        "libgbm1" => Some("mesa"),
        "libsecret-1-0" => Some("libsecret"),
        "libnotify4" => Some("libnotify"),
        "libsystemd0" | "libudev1" => Some("systemd-libs"),
        _ => None,
    }
}

pub fn map_soname_to_arch_package(so: &str) -> Option<&'static str> {
    match so {
        "libc.so.6" | "libm.so.6" | "libpthread.so.0" | "libdl.so.2" | "librt.so.1" => Some("glibc"),
        "libstdc++.so.6" | "libgcc_s.so.1" => Some("gcc-libs"),
        "libgtk-3.so.0" | "libgdk-3.so.0" => Some("gtk3"),
        "libgtk-4.so.1" | "libgdk-4.so.1" => Some("gtk4"),
        "libasound.so.2" => Some("alsa-lib"),
        "libX11.so.6" | "libX11-xcb.so.1" => Some("libx11"),
        "libXext.so.6" => Some("libxext"),
        "libXcomposite.so.1" => Some("libxcomposite"),
        "libXdamage.so.1" => Some("libxdamage"),
        "libXfixes.so.3" => Some("libxfixes"),
        "libXrandr.so.2" => Some("libxrandr"),
        "libXrender.so.1" => Some("libxrender"),
        "libXtst.so.6" => Some("libxtst"),
        "libXi.so.6" => Some("libxi"),
        "libXcursor.so.1" => Some("libxcursor"),
        "libxcb.so.1" => Some("libxcb"),
        "libxkbcommon.so.0" => Some("libxkbcommon"),
        "libglib-2.0.so.0" | "libgobject-2.0.so.0" | "libgio-2.0.so.0" => Some("glib2"),
        "libcairo.so.2" => Some("cairo"),
        "libpango-1.0.so.0" | "libpangocairo-1.0.so.0" => Some("pango"),
        "libnss3.so" | "libnssutil3.so" | "libsmime3.so" => Some("nss"),
        "libnspr4.so" | "libplc4.so" | "libplds4.so" => Some("nspr"),
        "libcurl.so.4" => Some("curl"),
        "libcurl-gnutls.so.4" => Some("libcurl-gnutls"),
        "libz.so.1" => Some("zlib"),
        "libssl.so.3" | "libcrypto.so.3" | "libssl.so.1.1" => Some("openssl"),
        "libdbus-1.so.3" => Some("dbus"),
        "libexpat.so.1" => Some("expat"),
        "libdrm.so.2" => Some("libdrm"),
        "libgbm.so.1" => Some("mesa"),
        "libsecret-1.so.0" => Some("libsecret"),
        "libnotify.so.4" => Some("libnotify"),
        "libGL.so.1" | "libEGL.so.1" => Some("libglvnd"),
        "libsystemd.so.0" | "libudev.so.1" => Some("systemd-libs"),
        _ => None,
    }
}

pub fn resolve_dependencies(
    debian_depends: &[String],
    candidate_binaries: &[PathBuf],
    bundled_sonames: &HashSet<String>,
    has_icons: bool,
    archetype: AppArchetype,
) -> Vec<String> {
    let mut arch_deps = HashSet::with_capacity(32);

    for deb_dep in debian_depends {
        if let Some(arch_pkg) = map_debian_dep_to_arch(deb_dep) {
            arch_deps.insert(arch_pkg.to_string());
        }
    }

    for dep in archetype.archetypal_dependencies() {
        arch_deps.insert(dep.to_string());
    }

    for candidate_path in candidate_binaries {
        if candidate_path.is_file() {
            if let Ok(out) = Command::new("readelf").arg("-d").arg(candidate_path).output() {
                if out.status.success() {
                    let stdout = String::from_utf8_lossy(&out.stdout);
                    for line in stdout.lines() {
                        if line.contains("NEEDED") {
                            if let Some(start) = line.find('[') {
                                if let Some(end) = line.find(']') {
                                    let so = &line[start + 1..end];
                                    if !bundled_sonames.contains(so) {
                                        if let Some(pkg) = map_soname_to_arch_package(so) {
                                            arch_deps.insert(pkg.to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if has_icons {
        arch_deps.insert("hicolor-icon-theme".to_string());
    }
    if arch_deps.is_empty() {
        arch_deps.insert("glibc".to_string());
    }

    let mut deps_list: Vec<String> = arch_deps.into_iter().collect();
    deps_list.sort();
    deps_list
}
