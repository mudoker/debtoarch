use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

const VERSION: &str = "2.2.0";

// Terminal styling
const RED: &str = "\x1b[0;31m";
const GREEN: &str = "\x1b[0;32m";
const BLUE: &str = "\x1b[0;34m";
const CYAN: &str = "\x1b[0;36m";
const YELLOW: &str = "\x1b[1;33m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const NC: &str = "\x1b[0m";

fn print_info(msg: &str) {
    println!("{BLUE}==>{NC} {BOLD}{msg}{NC}");
}

fn print_step(msg: &str) {
    println!("{CYAN}  ->{NC} {msg}");
}

fn print_remedy(msg: &str) {
    println!("{GREEN}  ✓ [Remediation]{NC} {msg}");
}

fn print_success(msg: &str) {
    println!("{GREEN}==>{BOLD} {msg}{NC}");
}

fn print_error(msg: &str) {
    eprintln!("{RED}{BOLD}Error:{NC} {msg}");
}

#[derive(Debug, PartialEq)]
enum InstallMode {
    Prompt,
    Yes,
    No,
}

struct CliConfig {
    input_deb: PathBuf,
    dest_dir: PathBuf,
    install_mode: InstallMode,
}

fn show_help() {
    println!(
        "{BOLD}debtoarch{NC} v{VERSION} — Modern Debian to Arch Linux Package Converter

{BOLD}Usage:{NC}
  debtoarch [options] <deb-file-path> [destination-directory]

{BOLD}Options:{NC}
  -i, --install      Automatically install the built package via paru (or yay)
  -n, --no-install   Build package only; do not prompt to install
  -f, --force        Force rebuild and overwrite existing package
  -h, --help         Show this help message
  -v, --version      Display debtoarch version

{BOLD}Arguments:{NC}
  <deb-file-path>          Path to the .deb package to convert
  [destination-directory]  Optional destination folder for the built package
                           (Defaults to the directory containing the .deb file)

{BOLD}Built-in Auto-Remediations:{NC}
  • {BOLD}Multiarch Flattening:{NC} Relocates Debian *-linux-gnu paths to standard /usr/lib
  • {BOLD}Conffiles Protection:{NC} Maps Debian conffiles to Arch backup=() array
  • {BOLD}Maintainer Scripts:{NC} Translates postinst/preinst to native Arch .install hooks
  • {BOLD}Systemd & Udev Fixes:{NC} Moves /lib/systemd & /lib/udev to /usr/lib/
  • {BOLD}Library Sanitization:{NC} Quarantines bundled gnutls/nghttp2 to prevent symbol crashes
  • {BOLD}Soname & Bundled Exclusions:{NC} Dynamically scans DT_NEEDED, excludes bundled .so files
  • {BOLD}Electron SUID Sandbox:{NC} Applies mode 4755 to chrome-sandbox to prevent startup crashes
  • {BOLD}Wayland / XWayland Tuning:{NC} Ozone flags for Electron and XCB fallback for Qt 5
  • {BOLD}Filesystem Normalization:{NC} Relocates /usr/local to /opt, merges sbin/games to /usr/bin"
    );
}

fn parse_cli_args() -> Result<CliConfig, String> {
    let args: Vec<String> = env::args().collect();
    let mut install_mode = InstallMode::Prompt;
    let mut positional = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-i" | "--install" => install_mode = InstallMode::Yes,
            "-n" | "--no-install" => install_mode = InstallMode::No,
            "-f" | "--force" => {}
            "-h" | "--help" => {
                show_help();
                std::process::exit(0);
            }
            "-v" | "--version" => {
                println!("debtoarch v{VERSION}");
                std::process::exit(0);
            }
            arg => {
                if arg.starts_with('-') {
                    return Err(format!("Unknown option: {arg}"));
                }
                positional.push(arg.to_string());
            }
        }
        i += 1;
    }

    if positional.is_empty() {
        show_help();
        std::process::exit(1);
    }

    let input_path = PathBuf::from(&positional[0]);
    let input_deb = fs::canonicalize(&input_path)
        .map_err(|_| format!("File not found: {}", input_path.display()))?;

    let dest_dir = if positional.len() >= 2 {
        let p = PathBuf::from(&positional[1]);
        if p.is_relative() {
            env::current_dir().unwrap_or_else(|_| PathBuf::from(".")).join(p)
        } else {
            p
        }
    } else {
        input_deb.parent().unwrap_or_else(|| Path::new(".")).to_path_buf()
    };

    Ok(CliConfig {
        input_deb,
        dest_dir,
        install_mode,
    })
}

fn detect_aur_helper() -> &'static str {
    if Command::new("which").arg("paru").output().map(|o| o.status.success()).unwrap_or(false) {
        "paru"
    } else if Command::new("which").arg("yay").output().map(|o| o.status.success()).unwrap_or(false) {
        "yay"
    } else {
        "sudo pacman"
    }
}

fn sanitize_pkgname(raw: &str) -> String {
    let lower = raw.trim().to_lowercase();
    let sanitized: String = lower
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '@' || c == '.' || c == '_' || c == '+' || c == '-' {
            c
        } else {
            '-'
        })
        .collect();
    sanitized.trim_matches(|c| c == '.' || c == '-').to_string()
}

fn sanitize_version(raw: &str) -> (String, String) {
    let clean = if let Some(idx) = raw.find(':') {
        &raw[idx + 1..]
    } else {
        raw
    };

    let parts: Vec<&str> = clean.splitn(2, '-').collect();
    let mut ver = parts[0].replace('-', ".").chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '+' { c } else { '.' })
        .collect::<String>();
    if ver.is_empty() {
        ver = "1.0.0".to_string();
    }

    let rel = if parts.len() > 1 {
        let r: String = parts[1].chars().filter(|c| c.is_ascii_digit() || *c == '.').collect();
        if r.is_empty() { "1".to_string() } else { r }
    } else {
        "1".to_string()
    };

    (ver, rel)
}

fn parse_control_file(control_content: &str) -> (String, String, String, String, Vec<String>, Vec<String>, Vec<String>) {
    let mut raw_pkgname = String::new();
    let mut raw_version = String::new();
    let mut raw_arch = String::new();
    let mut raw_desc = String::new();
    let mut provides = Vec::new();
    let mut conflicts = Vec::new();
    let mut replaces = Vec::new();

    for line in control_content.lines() {
        let line = line.trim();
        let lower = line.to_lowercase();
        if lower.starts_with("package:") {
            raw_pkgname = line["package:".len()..].trim().to_string();
        } else if lower.starts_with("version:") {
            raw_version = line["version:".len()..].trim().to_string();
        } else if lower.starts_with("architecture:") {
            raw_arch = line["architecture:".len()..].trim().to_string();
        } else if lower.starts_with("description:") {
            raw_desc = line["description:".len()..].trim().replace('"', "\\\"");
        } else if lower.starts_with("provides:") {
            for item in line["provides:".len()..].split(',') {
                let p = item.split_whitespace().next().unwrap_or("").trim();
                if !p.is_empty() { provides.push(p.to_string()); }
            }
        } else if lower.starts_with("conflicts:") {
            for item in line["conflicts:".len()..].split(',') {
                let p = item.split_whitespace().next().unwrap_or("").trim();
                if !p.is_empty() { conflicts.push(p.to_string()); }
            }
        } else if lower.starts_with("replaces:") {
            for item in line["replaces:".len()..].split(',') {
                let p = item.split_whitespace().next().unwrap_or("").trim();
                if !p.is_empty() { replaces.push(p.to_string()); }
            }
        }
    }

    (raw_pkgname, raw_version, raw_arch, raw_desc, provides, conflicts, replaces)
}

fn map_arch(raw: &str) -> &str {
    match raw {
        "amd64" => "x86_64",
        "arm64" => "aarch64",
        "armhf" | "armel" => "armv7h",
        "i386" => "i686",
        "all" => "any",
        other => other,
    }
}

fn map_soname_to_arch_package(so: &str) -> Option<&'static str> {
    if so.starts_with("libc.so") || so.starts_with("libm.so") || so.starts_with("libpthread.so")
        || so.starts_with("librt.so") || so.starts_with("libdl.so") || so.starts_with("libresolv.so")
        || so.starts_with("libutil.so") {
        return Some("glibc");
    }
    if so.starts_with("libstdc++.so") || so.starts_with("libgcc_s.so") {
        return Some("gcc-libs");
    }
    if so.starts_with("libasound.so") { return Some("alsa-lib"); }
    if so.starts_with("libX11.so") || so.starts_with("libX11-xcb.so") { return Some("libx11"); }
    if so.starts_with("libXext.so") { return Some("libxext"); }
    if so.starts_with("libXcomposite.so") { return Some("libxcomposite"); }
    if so.starts_with("libXdamage.so") { return Some("libxdamage"); }
    if so.starts_with("libXfixes.so") { return Some("libxfixes"); }
    if so.starts_with("libXrandr.so") { return Some("libxrandr"); }
    if so.starts_with("libXrender.so") { return Some("libxrender"); }
    if so.starts_with("libXtst.so") { return Some("libxtst"); }
    if so.starts_with("libXi.so") { return Some("libxi"); }
    if so.starts_with("libXcursor.so") { return Some("libxcursor"); }
    if so.starts_with("libxcb") { return Some("libxcb"); }
    if so.starts_with("libxkbcommon") { return Some("libxkbcommon"); }
    if so.starts_with("libgtk-3.so") || so.starts_with("libgdk-3.so") { return Some("gtk3"); }
    if so.starts_with("libgtk-4.so") || so.starts_with("libgdk-4.so") { return Some("gtk4"); }
    if so.starts_with("libglib-2.0.so") || so.starts_with("libgio-2.0.so")
        || so.starts_with("libgobject-2.0.so") || so.starts_with("libgmodule-2.0.so") {
        return Some("glib2");
    }
    if so.starts_with("libcairo") { return Some("cairo"); }
    if so.starts_with("libpango") { return Some("pango"); }
    if so.starts_with("libnss3.so") || so.starts_with("libnssutil3.so")
        || so.starts_with("libsmime3.so") || so.starts_with("libssl3.so") {
        return Some("nss");
    }
    if so.starts_with("libnspr4.so") || so.starts_with("libplc4.so") || so.starts_with("libplds4.so") {
        return Some("nspr");
    }
    if so.starts_with("libcurl-gnutls.so") { return Some("libcurl-gnutls"); }
    if so.starts_with("libcurl.so") { return Some("curl"); }
    if so.starts_with("libdbus-1.so") { return Some("dbus"); }
    if so.starts_with("libexpat.so") { return Some("expat"); }
    if so.starts_with("libfontconfig.so") { return Some("fontconfig"); }
    if so.starts_with("libfreetype.so") { return Some("freetype2"); }
    if so.starts_with("libdrm.so") { return Some("libdrm"); }
    if so.starts_with("libgbm.so") { return Some("mesa"); }
    if so.starts_with("libGL.so") || so.starts_with("libEGL.so") || so.starts_with("libOpenGL.so") {
        return Some("libglvnd");
    }
    if so.starts_with("libsecret-1.so") { return Some("libsecret"); }
    if so.starts_with("libsystemd.so") || so.starts_with("libudev.so") { return Some("systemd-libs"); }
    if so.starts_with("libz.so") { return Some("zlib"); }
    if so.starts_with("libcrypto.so.1.1") || so.starts_with("libssl.so.1.1") { return Some("openssl-1.1"); }
    if so.starts_with("libcrypto.so") || so.starts_with("libssl.so") { return Some("openssl"); }
    if so.starts_with("libnotify.so") { return Some("libnotify"); }
    None
}

fn sanitize_maintainer_script(script_path: &Path) -> Option<String> {
    if !script_path.is_file() {
        return None;
    }
    let content = fs::read_to_string(script_path).ok()?;
    let mut sanitized_lines = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();
        // Discard boilerplate lines from debhelper / apt / lintian
        if trimmed.starts_with("#!") || trimmed.starts_with("set -e")
            || trimmed.contains("debhelper") || trimmed.contains("DEBHELPER")
            || trimmed.contains("debian-policy") || trimmed.contains("apt-get")
            || trimmed.contains("update-menus") || trimmed.contains("lintian")
            || trimmed.contains("update-app-install") || trimmed.contains("update-software-center")
            || trimmed == "exit 0" || trimmed == "exit" || trimmed == ";;" {
            continue;
        }
        sanitized_lines.push(line);
    }

    if sanitized_lines.is_empty() {
        None
    } else {
        Some(sanitized_lines.join("\n"))
    }
}

fn walk_dir_recursive(dir: &Path, file_cb: &mut dyn FnMut(&Path)) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk_dir_recursive(&path, file_cb);
            } else {
                file_cb(&path);
            }
        }
    }
}

fn main() {
    let config = match parse_cli_args() {
        Ok(c) => c,
        Err(e) => {
            print_error(&e);
            std::process::exit(1);
        }
    };

    fs::create_dir_all(&config.dest_dir).unwrap_or_default();
    let aur_helper = detect_aur_helper();

    print_info(&format!(
        "Processing Debian package: {BOLD}{}{NC}",
        config.input_deb.file_name().unwrap_or_default().to_string_lossy()
    ));

    // 1. Create temporary working directory on physical disk to avoid tmpfs RAM limits
    let base_cache = if let Ok(home) = std::env::var("HOME") {
        PathBuf::from(home).join(".cache/debtoarch")
    } else {
        std::env::temp_dir()
    };
    let temp_dir = base_cache.join(format!("build-{}", std::process::id()));
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).expect("Failed to create temporary working directory");

    struct CleanupGuard<'a>(&'a Path);
    impl<'a> Drop for CleanupGuard<'a> {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(self.0);
        }
    }
    let _guard = CleanupGuard(&temp_dir);

    // 2. Unpack .deb archive using bsdtar
    print_step("Extracting Debian package metadata and files...");
    let extract_status = Command::new("bsdtar")
        .arg("-xf")
        .arg(&config.input_deb)
        .arg("-C")
        .arg(&temp_dir)
        .status();

    if !extract_status.map(|s| s.success()).unwrap_or(false) {
        print_error("Failed to unpack .deb archive with bsdtar.");
        std::process::exit(1);
    }

    // Locate control and data archives
    let mut control_tar = None;
    let mut data_tar = None;
    if let Ok(entries) = fs::read_dir(&temp_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("control.tar.") {
                control_tar = Some(entry.path());
            } else if name.starts_with("data.tar.") {
                data_tar = Some(entry.path());
            }
        }
    }

    let (control_tar, data_tar) = match (control_tar, data_tar) {
        (Some(c), Some(d)) => (c, d),
        _ => {
            print_error("Malformed .deb archive (missing control.tar or data.tar).");
            std::process::exit(1);
        }
    };

    let control_dir = temp_dir.join("control_meta");
    let data_dir = temp_dir.join("data_inspect");
    fs::create_dir_all(&control_dir).unwrap();
    fs::create_dir_all(&data_dir).unwrap();

    let _ = Command::new("bsdtar").arg("-xf").arg(&control_tar).arg("-C").arg(&control_dir).status();
    let _ = Command::new("bsdtar").arg("-xf").arg(&data_tar).arg("-C").arg(&data_dir).status();

    let control_file = control_dir.join("control");
    if !control_file.is_file() {
        print_error("Debian control file not found in package metadata.");
        std::process::exit(1);
    }

    let control_text = fs::read_to_string(&control_file).unwrap_or_default();
    let (raw_pkgname, raw_version, raw_arch, raw_desc, provides, conflicts, replaces) =
        parse_control_file(&control_text);

    let pkgname = if raw_pkgname.is_empty() {
        sanitize_pkgname(&config.input_deb.file_stem().unwrap().to_string_lossy())
    } else {
        sanitize_pkgname(&raw_pkgname)
    };
    let (pkgver, pkgrel) = sanitize_version(&raw_version);
    let pkgarch = if raw_arch.is_empty() { "x86_64" } else { map_arch(&raw_arch) };
    let pkgdesc = if raw_desc.is_empty() {
        format!("Package converted from Debian package {}", config.input_deb.file_name().unwrap().to_string_lossy())
    } else {
        raw_desc
    };

    // Parse conffiles
    let mut backup = Vec::new();
    let conffiles_path = control_dir.join("conffiles");
    if conffiles_path.is_file() {
        if let Ok(c) = fs::read_to_string(&conffiles_path) {
            for line in c.lines() {
                let p = line.trim().trim_start_matches('/');
                if !p.is_empty() {
                    backup.push(p.to_string());
                }
            }
        }
    }

    println!("  {DIM}• Name:         {BOLD}{pkgname}{NC}");
    println!("  {DIM}• Version:      {BOLD}{pkgver}-{pkgrel}{NC}");
    println!("  {DIM}• Architecture: {BOLD}{pkgarch}{NC}");
    println!("  {DIM}• Description:  {pkgdesc}{NC}");

    // 3. AUTO-REMEDIATION CHECKS
    print_step("Running comprehensive auto-remediation checks...");

    let mut has_multiarch = false;
    let mut has_usr_local = false;
    let mut has_systemd = false;
    let mut has_udev = false;
    let mut is_electron = false;
    let mut has_sandbox = false;
    let mut is_qt = false;
    let mut bundled_sonames = HashSet::new();
    let mut needed_external_libs = HashSet::new();
    let mut conflicting_libs = Vec::new();
    let mut license_file_rel = None;

    if data_dir.join("usr/local").is_dir() {
        has_usr_local = true;
        print_remedy("Detected /usr/local layout; will relocate to /opt");
    }

    let mut app_dir = String::new();
    if has_usr_local {
        if let Ok(entries) = fs::read_dir(data_dir.join("usr/local")) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    app_dir = entry.file_name().to_string_lossy().to_string();
                    break;
                }
            }
        }
    } else if data_dir.join("opt").is_dir() {
        if let Ok(entries) = fs::read_dir(data_dir.join("opt")) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    app_dir = entry.file_name().to_string_lossy().to_string();
                    break;
                }
            }
        }
    }

    walk_dir_recursive(&data_dir, &mut |p: &Path| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let path_str = p.to_string_lossy();

        if path_str.contains("-linux-gnu") {
            has_multiarch = true;
        }
        if path_str.contains("/systemd/system") {
            has_systemd = true;
        }
        if path_str.contains("/udev/rules.d") {
            has_udev = true;
        }
        if name.ends_with(".asar") || name == "resources" {
            is_electron = true;
        }
        if name.ends_with("sandbox") {
            has_sandbox = true;
        }
        if name.starts_with("libQt") || name == "QtWebEngineProcess" {
            is_qt = true;
        }

        // Bundled .so indexing
        if name.contains(".so") {
            bundled_sonames.insert(name.to_string());
        }

        // License search
        if license_file_rel.is_none() {
            let lower = name.to_lowercase();
            if lower.contains("copyright") || lower.contains("license") || lower.contains("eula") {
                if let Ok(rel) = p.strip_prefix(&data_dir) {
                    license_file_rel = Some(rel.to_path_buf());
                }
            }
        }

        // Conflicting libraries check
        for bad in &["libgnutls.so", "libnghttp2.so", "libbrotlidec.so", "libbrotlicommon.so"] {
            if name.starts_with(bad) && !conflicting_libs.contains(&bad.to_string()) {
                conflicting_libs.push(bad.to_string());
            }
        }

        // Dynamic ELF header inspection (DT_NEEDED)
        if let Ok(out) = Command::new("readelf").arg("-d").arg(p).output() {
            if out.status.success() {
                let stdout = String::from_utf8_lossy(&out.stdout);
                for line in stdout.lines() {
                    if line.contains("NEEDED") {
                        if let Some(start) = line.find('[') {
                            if let Some(end) = line.find(']') {
                                let so = &line[start + 1..end];
                                needed_external_libs.insert(so.to_string());
                            }
                        }
                    }
                }
            }
        }
    });

    if has_multiarch {
        print_remedy("Detected Debian multiarch paths; will normalize to /usr/lib");
    }
    if !backup.is_empty() {
        print_remedy(&format!("Protected {} configuration files in backup=() array", backup.len()));
    }
    if has_systemd {
        print_remedy("Normalizing systemd service units to /usr/lib/systemd/system");
    }
    if has_udev {
        print_remedy("Normalizing udev rules to /usr/lib/udev/rules.d");
    }
    if is_electron {
        print_remedy("Configuring native Ozone Wayland window flags for Electron");
    }
    if has_sandbox {
        print_remedy("Enforcing mode 4755 on Chromium/Electron SUID sandbox");
    }
    if is_qt {
        print_remedy("Configuring automatic Wayland XCB fallback for Qt");
    }
    for bad in &conflicting_libs {
        print_remedy(&format!("Quarantining conflicting bundled library: {bad}"));
    }
    if let Some(ref lic) = license_file_rel {
        print_remedy(&format!("Discovered package license/copyright: {}", lic.display()));
    }

    // Resolve native Arch dependencies while filtering out bundled libraries
    let mut arch_deps = HashSet::new();
    for so in &needed_external_libs {
        if !bundled_sonames.contains(so) {
            if let Some(pkg) = map_soname_to_arch_package(so) {
                arch_deps.insert(pkg);
            }
        }
    }
    if data_dir.join("usr/share/icons").is_dir() {
        arch_deps.insert("hicolor-icon-theme");
    }
    if arch_deps.is_empty() {
        arch_deps.insert("glibc");
    }

    let mut deps_list: Vec<&str> = arch_deps.into_iter().collect();
    deps_list.sort();
    let deps_str = deps_list.iter().map(|d| format!("'{d}'")).collect::<Vec<_>>().join(" ");
    println!("  {DIM}• Resolved native dependencies:{NC} {deps_str}");

    // Check maintainer scripts for .install generation
    let mut install_script_content = String::new();
    let preinst = sanitize_maintainer_script(&control_dir.join("preinst"));
    let postinst = sanitize_maintainer_script(&control_dir.join("postinst"));
    let prerm = sanitize_maintainer_script(&control_dir.join("prerm"));
    let postrm = sanitize_maintainer_script(&control_dir.join("postrm"));

    if preinst.is_some() || postinst.is_some() || prerm.is_some() || postrm.is_some() {
        print_remedy("Translating Debian maintainer scripts to native Arch .install hooks");
        if let Some(code) = preinst {
            install_script_content.push_str(&format!("pre_install() {{\n{code}\n}}\n\n"));
        }
        if let Some(code) = postinst {
            install_script_content.push_str(&format!("post_install() {{\n{code}\n}}\n\n"));
        }
        if let Some(code) = prerm {
            install_script_content.push_str(&format!("pre_remove() {{\n{code}\n}}\n\n"));
        }
        if let Some(code) = postrm {
            install_script_content.push_str(&format!("post_remove() {{\n{code}\n}}\n\n"));
        }
    }

    // 4. SETUP BUILD DIRECTORY & GENERATE PKGBUILD
    let build_dir = temp_dir.join("build");
    fs::create_dir_all(&build_dir).unwrap();

    let deb_filename = config.input_deb.file_name().unwrap().to_string_lossy().to_string();
    let _ = fs::copy(&config.input_deb, build_dir.join(&deb_filename));

    let has_bundled = !bundled_sonames.is_empty() && !app_dir.is_empty();
    let launcher_script = if has_bundled || is_electron || is_qt {
        let name = format!("{pkgname}-launcher.sh");
        let path = build_dir.join(&name);
        let mut f = File::create(&path).unwrap();
        writeln!(f, "#!/usr/bin/env bash").unwrap();
        writeln!(f, "# Runtime launcher wrapper generated by debtoarch").unwrap();
        writeln!(f, "TARGET_DIR=\"/opt/{app_dir}\"").unwrap();
        writeln!(f, "[ ! -d \"$TARGET_DIR\" ] && TARGET_DIR=\"/usr/lib/{pkgname}\"").unwrap();
        writeln!(f, "export LD_LIBRARY_PATH=\"${{TARGET_DIR}}:${{TARGET_DIR}}/lib${{LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}}\"").unwrap();
        writeln!(f, "EXTRA_FLAGS=()").unwrap();
        writeln!(f, "if [ -n \"$WAYLAND_DISPLAY\" ] || [ \"$XDG_SESSION_TYPE\" = \"wayland\" ]; then").unwrap();
        if is_qt {
            writeln!(f, "    if [ -f \"${{TARGET_DIR}}/QtWebEngineProcess\" ] || [ -d \"${{TARGET_DIR}}/plugins/platforms\" ]; then").unwrap();
            writeln!(f, "        if [ ! -f \"${{TARGET_DIR}}/plugins/platforms/libqwayland-generic.so\" ] && [ ! -f \"${{TARGET_DIR}}/plugins/platforms/libqwayland-egl.so\" ]; then").unwrap();
            writeln!(f, "            export QT_QPA_PLATFORM=xcb").unwrap();
            writeln!(f, "        fi").unwrap();
            writeln!(f, "    fi").unwrap();
        }
        if is_electron {
            writeln!(f, "    EXTRA_FLAGS+=(\"--ozone-platform-hint=auto\" \"--enable-features=WaylandWindowDecorations\")").unwrap();
        }
        writeln!(f, "fi").unwrap();
        writeln!(f, "EXEC_NAME=\"\"").unwrap();
        writeln!(f, "if [ -x \"${{TARGET_DIR}}/{app_dir}\" ]; then").unwrap();
        writeln!(f, "    EXEC_NAME=\"${{TARGET_DIR}}/{app_dir}\"").unwrap();
        writeln!(f, "elif [ -x \"${{TARGET_DIR}}/{pkgname}\" ]; then").unwrap();
        writeln!(f, "    EXEC_NAME=\"${{TARGET_DIR}}/{pkgname}\"").unwrap();
        writeln!(f, "else").unwrap();
        writeln!(f, "    EXEC_NAME=\"$(find \"$TARGET_DIR\" -maxdepth 1 -type f -executable | head -n 1)\"").unwrap();
        writeln!(f, "fi").unwrap();
        writeln!(f, "if [ -n \"$EXEC_NAME\" ] && [ -x \"$EXEC_NAME\" ]; then").unwrap();
        writeln!(f, "    exec \"$EXEC_NAME\" \"${{EXTRA_FLAGS[@]}}\" \"$@\"").unwrap();
        writeln!(f, "else").unwrap();
        writeln!(f, "    echo \"Executable not found in $TARGET_DIR\" >&2").unwrap();
        writeln!(f, "    exit 1").unwrap();
        writeln!(f, "fi").unwrap();

        let _ = Command::new("chmod").arg("+x").arg(&path).status();
        Some(name)
    } else {
        None
    };

    let has_install_file = !install_script_content.is_empty();
    if has_install_file {
        fs::write(build_dir.join(format!("{pkgname}.install")), &install_script_content).unwrap();
    }

    print_step("Generating self-remediating Arch PKGBUILD...");
    let pkgbuild_path = build_dir.join("PKGBUILD");
    let mut pf = File::create(&pkgbuild_path).unwrap();
    writeln!(pf, "# Generated by debtoarch v{VERSION} (Rust Edition)").unwrap();
    writeln!(pf, "pkgname={pkgname}").unwrap();
    writeln!(pf, "pkgver={pkgver}").unwrap();
    writeln!(pf, "pkgrel={pkgrel}").unwrap();
    writeln!(pf, "pkgdesc=\"{pkgdesc}\"").unwrap();
    writeln!(pf, "arch=('{}')", pkgarch).unwrap();
    writeln!(pf, "url=\"https://archlinux.org\"").unwrap();
    writeln!(pf, "license=('custom')").unwrap();
    writeln!(pf, "options=('!strip' '!debug')").unwrap();
    writeln!(pf, "depends=({deps_str})").unwrap();

    if !provides.is_empty() {
        let p_str = provides.iter().map(|p| format!("'{p}'")).collect::<Vec<_>>().join(" ");
        writeln!(pf, "provides=({p_str})").unwrap();
    }
    if !conflicts.is_empty() {
        let c_str = conflicts.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(" ");
        writeln!(pf, "conflicts=({c_str})").unwrap();
    }
    if !replaces.is_empty() {
        let r_str = replaces.iter().map(|r| format!("'{r}'")).collect::<Vec<_>>().join(" ");
        writeln!(pf, "replaces=({r_str})").unwrap();
    }
    if !backup.is_empty() {
        let b_str = backup.iter().map(|b| format!("'{b}'")).collect::<Vec<_>>().join(" ");
        writeln!(pf, "backup=({b_str})").unwrap();
    }
    if has_install_file {
        writeln!(pf, "install={pkgname}.install").unwrap();
    }

    if let Some(ref l_script) = launcher_script {
        writeln!(pf, "source=(\"{deb_filename}\"\n        \"{l_script}\")").unwrap();
        writeln!(pf, "sha512sums=('SKIP'\n            'SKIP')").unwrap();
    } else {
        writeln!(pf, "source=(\"{deb_filename}\")").unwrap();
        writeln!(pf, "sha512sums=('SKIP')").unwrap();
    }

    writeln!(pf, "\npackage() {{").unwrap();
    writeln!(pf, "  DATA_TAR=$(find \"${{srcdir}}\" -maxdepth 1 -name \"data.tar.*\" | head -n 1)").unwrap();
    writeln!(pf, "  if [ -z \"$DATA_TAR\" ]; then").unwrap();
    writeln!(pf, "    bsdtar -xf \"${{srcdir}}\"/*.deb -C \"${{srcdir}}\"").unwrap();
    writeln!(pf, "    DATA_TAR=$(find \"${{srcdir}}\" -maxdepth 1 -name \"data.tar.*\" | head -n 1)").unwrap();
    writeln!(pf, "  fi\n").unwrap();
    writeln!(pf, "  bsdtar --no-same-owner -xf \"$DATA_TAR\" -C \"${{pkgdir}}\"\n").unwrap();

    if has_multiarch {
        writeln!(pf, "  # Multiarch normalization").unwrap();
        writeln!(pf, "  install -dm755 \"${{pkgdir}}/usr/lib\"").unwrap();
        writeln!(pf, "  for mad in $(find \"${{pkgdir}}\" -type d -name \"*-linux-gnu*\"); do").unwrap();
        writeln!(pf, "    if [ -d \"$mad\" ]; then").unwrap();
        writeln!(pf, "      cp -a \"$mad/.\" \"${{pkgdir}}/usr/lib/\" 2>/dev/null || true").unwrap();
        writeln!(pf, "      rm -rf \"$mad\"").unwrap();
        writeln!(pf, "    fi").unwrap();
        writeln!(pf, "  done\n").unwrap();
    }

    if has_usr_local {
        writeln!(pf, "  # Relocate /usr/local to /opt").unwrap();
        writeln!(pf, "  if [ -d \"${{pkgdir}}/usr/local\" ]; then").unwrap();
        writeln!(pf, "    install -dm755 \"${{pkgdir}}/opt\"").unwrap();
        writeln!(pf, "    mv \"${{pkgdir}}/usr/local/\"* \"${{pkgdir}}/opt/\" 2>/dev/null || mv \"${{pkgdir}}/usr/local\" \"${{pkgdir}}/opt\"").unwrap();
        writeln!(pf, "    rm -rf \"${{pkgdir}}/usr/local\"").unwrap();
        writeln!(pf, "  fi\n").unwrap();
    }

    writeln!(pf, "  # System paths normalization").unwrap();
    writeln!(pf, "  for dir in sbin usr/sbin games usr/games; do").unwrap();
    writeln!(pf, "    if [ -d \"${{pkgdir}}/$dir\" ]; then").unwrap();
    writeln!(pf, "      install -dm755 \"${{pkgdir}}/usr/bin\"").unwrap();
    writeln!(pf, "      cp -a \"${{pkgdir}}/$dir/.\" \"${{pkgdir}}/usr/bin/\" 2>/dev/null || true").unwrap();
    writeln!(pf, "      rm -rf \"${{pkgdir}}/$dir\"").unwrap();
    writeln!(pf, "    fi").unwrap();
    writeln!(pf, "  done\n").unwrap();

    writeln!(pf, "  for dir in lib lib64 usr/lib64; do").unwrap();
    writeln!(pf, "    if [ -d \"${{pkgdir}}/$dir\" ]; then").unwrap();
    writeln!(pf, "      install -dm755 \"${{pkgdir}}/usr/lib\"").unwrap();
    writeln!(pf, "      cp -a \"${{pkgdir}}/$dir/.\" \"${{pkgdir}}/usr/lib/\" 2>/dev/null || true").unwrap();
    writeln!(pf, "      rm -rf \"${{pkgdir}}/$dir\"").unwrap();
    writeln!(pf, "    fi").unwrap();
    writeln!(pf, "  done\n").unwrap();

    if has_systemd {
        writeln!(pf, "  # Systemd units normalization").unwrap();
        writeln!(pf, "  if [ -d \"${{pkgdir}}/lib/systemd/system\" ]; then").unwrap();
        writeln!(pf, "    install -dm755 \"${{pkgdir}}/usr/lib/systemd/system\"").unwrap();
        writeln!(pf, "    cp -a \"${{pkgdir}}/lib/systemd/system/.\" \"${{pkgdir}}/usr/lib/systemd/system/\" 2>/dev/null || true").unwrap();
        writeln!(pf, "    rm -rf \"${{pkgdir}}/lib/systemd/system\"").unwrap();
        writeln!(pf, "  fi\n").unwrap();
    }

    if has_udev {
        writeln!(pf, "  # Udev rules normalization").unwrap();
        writeln!(pf, "  if [ -d \"${{pkgdir}}/lib/udev/rules.d\" ]; then").unwrap();
        writeln!(pf, "    install -dm755 \"${{pkgdir}}/usr/lib/udev/rules.d\"").unwrap();
        writeln!(pf, "    cp -a \"${{pkgdir}}/lib/udev/rules.d/.\" \"${{pkgdir}}/usr/lib/udev/rules.d/\" 2>/dev/null || true").unwrap();
        writeln!(pf, "    rm -rf \"${{pkgdir}}/lib/udev/rules.d\"").unwrap();
        writeln!(pf, "  fi\n").unwrap();
    }

    if has_sandbox {
        writeln!(pf, "  # SUID sandbox permission").unwrap();
        writeln!(pf, "  for sb in $(find \"${{pkgdir}}\" -name \"*sandbox\" -type f); do").unwrap();
        writeln!(pf, "    chmod 4755 \"$sb\" 2>/dev/null || true").unwrap();
        writeln!(pf, "  done\n").unwrap();
    }

    if !conflicting_libs.is_empty() {
        writeln!(pf, "  # Quarantining conflicting libraries").unwrap();
        for bad in &conflicting_libs {
            writeln!(pf, "  rm -f \"${{pkgdir}}/opt/{app_dir}/{bad}\"* 2>/dev/null || true").unwrap();
        }
        writeln!(pf).unwrap();
    }

    if let Some(ref l_script) = launcher_script {
        writeln!(pf, "  # Launcher wrapper & desktop entry").unwrap();
        writeln!(pf, "  install -dm755 \"${{pkgdir}}/usr/bin\"").unwrap();
        writeln!(pf, "  install -Dm755 \"${{srcdir}}/{l_script}\" \"${{pkgdir}}/usr/bin/{pkgname}\"").unwrap();
        if pkgname != app_dir && !app_dir.is_empty() {
            writeln!(pf, "  ln -sf \"{pkgname}\" \"${{pkgdir}}/usr/bin/{app_dir}\" 2>/dev/null || true").unwrap();
        }
        writeln!(pf, "  if [ -d \"${{pkgdir}}/usr/share/applications\" ]; then").unwrap();
        writeln!(pf, "    for df in \"${{pkgdir}}/usr/share/applications/\"*.desktop; do").unwrap();
        writeln!(pf, "      if [ -f \"$df\" ]; then").unwrap();
        writeln!(pf, "        sed -i -E 's|^Exec=/usr/local/[^ ]+|Exec={pkgname}|g; s|^Exec=/opt/[^/]+/[^ ]+|Exec={pkgname}|g; s|^Exec=/bin/|Exec=/usr/bin/|g; s|^Exec=/usr/sbin/|Exec=/usr/bin/|g' \"$df\"").unwrap();
        writeln!(pf, "      fi").unwrap();
        writeln!(pf, "    done").unwrap();
        writeln!(pf, "  fi\n").unwrap();
    }

    if let Some(ref lic_rel) = license_file_rel {
        writeln!(pf, "  # License installation").unwrap();
        writeln!(pf, "  if [ -f \"${{pkgdir}}/{}\" ]; then", lic_rel.display()).unwrap();
        writeln!(pf, "    install -Dm644 \"${{pkgdir}}/{}\" \"${{pkgdir}}/usr/share/licenses/{pkgname}/LICENSE\"", lic_rel.display()).unwrap();
        writeln!(pf, "  fi\n").unwrap();
    }

    writeln!(pf, "  # Permissions sanitation").unwrap();
    writeln!(pf, "  find \"${{pkgdir}}\" -type d -exec chmod 755 {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "  find \"${{pkgdir}}\" -type f -exec chmod u+rw,go+r {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "  find \"${{pkgdir}}/usr/bin\" -type f -exec chmod 755 {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "  [ -d \"${{pkgdir}}/opt\" ] && find \"${{pkgdir}}/opt\" -type f -executable -exec chmod 755 {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "}}").unwrap();

    // 5. RUN MAKEPKG
    print_info("Building native Arch package with makepkg...");
    let makepkg_status = Command::new("makepkg")
        .arg("-f")
        .arg("--nodeps")
        .current_dir(&build_dir)
        .status();

    if !makepkg_status.map(|s| s.success()).unwrap_or(false) {
        print_error("makepkg failed to produce package.");
        std::process::exit(1);
    }

    // Find resulting .pkg.tar.zst
    let mut built_pkg = None;
    if let Ok(entries) = fs::read_dir(&build_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".pkg.tar.zst") {
                built_pkg = Some(entry.path());
                break;
            }
        }
    }

    let built_pkg = match built_pkg {
        Some(p) => p,
        None => {
            print_error("Package artifact (.pkg.tar.zst) not found.");
            std::process::exit(1);
        }
    };

    let final_pkg = config.dest_dir.join(built_pkg.file_name().unwrap());
    let final_pkgbuild = config.dest_dir.join(format!("PKGBUILD.{pkgname}"));

    let _ = fs::copy(&built_pkg, &final_pkg);
    let _ = fs::copy(&pkgbuild_path, &final_pkgbuild);

    print_success("Build complete!");
    println!("  {BOLD}Package:{NC}  {}", final_pkg.display());
    println!("  {BOLD}PKGBUILD:{NC} {}", final_pkgbuild.display());
    println!();

    // 6. INSTALL STEP
    let mut do_install = false;
    match config.install_mode {
        InstallMode::Yes => do_install = true,
        InstallMode::No => do_install = false,
        InstallMode::Prompt => {
            // Check if stdin is a terminal
            let is_tty = Command::new("test").arg("-t").arg("0").status().map(|s| s.success()).unwrap_or(false);
            if is_tty {
                print!("Install package with {aur_helper}? [Y/n] ");
                io::stdout().flush().unwrap();
                let mut answer = String::new();
                if io::stdin().read_line(&mut answer).is_ok() {
                    let ans = answer.trim().to_lowercase();
                    if ans.is_empty() || ans == "y" || ans == "yes" {
                        do_install = true;
                    }
                }
            } else {
                do_install = false;
            }
        }
    }

    if do_install {
        print_info(&format!("Executing installation via {BOLD}{aur_helper}{NC}..."));
        let status = if aur_helper.starts_with("sudo ") {
            Command::new("sudo").arg("pacman").arg("-U").arg(&final_pkg).status()
        } else {
            Command::new(aur_helper).arg("-U").arg(&final_pkg).status()
        };
        if let Ok(s) = status {
            if s.success() {
                print_success("Package installed successfully!");
            }
        }
    } else {
        println!("{BOLD}To install this package, run:{NC}");
        println!("  {YELLOW}{aur_helper} -U \"{}\"{NC}", final_pkg.display());
    }
}
