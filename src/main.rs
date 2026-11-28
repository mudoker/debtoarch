use std::collections::HashSet;
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const VERSION: &str = "2.3.1";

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
    force_makepkg: bool,
}

fn show_help() {
    println!(
        "{BOLD}debtoarch{NC} v{VERSION} — High-Speed Debian to Arch Linux Package Converter

{BOLD}Usage:{NC}
  debtoarch [options] <deb-file-path> [destination-directory]

{BOLD}Options:{NC}
  -i, --install      Automatically install the built package via paru (or yay)
  -n, --no-install   Build package only; do not prompt to install
  -f, --force        Force rebuild and overwrite existing package
  --makepkg          Force legacy makepkg build mode instead of direct stream engine
  -h, --help         Show this help message
  -v, --version      Display debtoarch version

{BOLD}Arguments:{NC}
  <deb-file-path>          Path to the .deb package to convert
  [destination-directory]  Optional destination folder for the built package
                           (Defaults to the directory containing the .deb file)"
    );
}

fn parse_cli_args() -> Result<CliConfig, String> {
    let args: Vec<String> = env::args().collect();
    let mut install_mode = InstallMode::Prompt;
    let mut force_makepkg = false;
    let mut positional = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-i" | "--install" => install_mode = InstallMode::Yes,
            "-n" | "--no-install" => install_mode = InstallMode::No,
            "-f" | "--force" => {}
            "--makepkg" => force_makepkg = true,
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
        force_makepkg,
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

struct ParsedControl {
    raw_pkgname: String,
    raw_version: String,
    raw_arch: String,
    raw_desc: String,
    depends: Vec<String>,
    provides: Vec<String>,
    conflicts: Vec<String>,
    replaces: Vec<String>,
}

fn parse_control_file(control_content: &str) -> ParsedControl {
    let mut raw_pkgname = String::new();
    let mut raw_version = String::new();
    let mut raw_arch = String::new();
    let mut raw_desc = String::new();
    let mut depends = Vec::new();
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
        } else if lower.starts_with("depends:") {
            for item in line["depends:".len()..].split(',') {
                let p = item.split_whitespace().next().unwrap_or("").trim();
                let clean_p = p.split(|c: char| c == '(' || c == '|' || c == '>').next().unwrap_or("").trim();
                if !clean_p.is_empty() { depends.push(clean_p.to_string()); }
            }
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

    ParsedControl {
        raw_pkgname,
        raw_version,
        raw_arch,
        raw_desc,
        depends,
        provides,
        conflicts,
        replaces,
    }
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

fn map_debian_dep_to_arch(deb: &str) -> Option<&'static str> {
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
        "libdbus-1-3" => Some("dbus"),
        "libexpat1" => Some("expat"),
        "libfontconfig1" => Some("fontconfig"),
        "libfreetype6" => Some("freetype2"),
        "libdrm2" => Some("libdrm"),
        "libgbm1" => Some("mesa"),
        "libgl1" | "libegl1" => Some("libglvnd"),
        "libsecret-1-0" => Some("libsecret"),
        "libsystemd0" | "libudev1" => Some("systemd-libs"),
        "zlib1g" => Some("zlib"),
        "libssl3" => Some("openssl"),
        "libssl1.1" => Some("openssl-1.1"),
        "libnotify4" => Some("libnotify"),
        _ => None,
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

struct ScanResult {
    file_list: Vec<String>,
    total_size: u64,
    has_multiarch: bool,
    has_usr_local: bool,
    has_systemd: bool,
    has_udev: bool,
    is_electron: bool,
    has_sandbox: bool,
    is_qt: bool,
    bundled_sonames: HashSet<String>,
    conflicting_libs: Vec<String>,
    app_dir: String,
    license_file_rel: Option<String>,
    candidate_binaries: Vec<PathBuf>,
}

fn scan_pkgdir(base: &Path, dir: &Path, res: &mut ScanResult) {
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
                        if name.ends_with("sandbox") { res.has_sandbox = true; }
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
                            if name.starts_with(bad) && !res.conflicting_libs.contains(&bad.to_string()) {
                                res.conflicting_libs.push(bad.to_string());
                            }
                        }

                        if (path_str.starts_with("usr/bin/") || path_str.starts_with("opt/") || path_str.starts_with("usr/local/"))
                            && !name.contains('.') && !name.is_empty() && res.candidate_binaries.len() < 3 {
                            use std::os::unix::fs::PermissionsExt;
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

fn main() {
    let start_total = Instant::now();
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

    // 1. Setup temporary workspace on disk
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

    // 2. Zero-disk-copy member inspection & control extraction
    print_step("Inspecting .deb archive structure & streaming control metadata...");
    let ar_output = Command::new("ar")
        .arg("t")
        .arg(&config.input_deb)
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

    let (control_member, data_member) = match (control_member, data_member) {
        (Some(c), Some(d)) => (c, d),
        _ => {
            print_error("Malformed .deb archive: missing control.tar.* or data.tar.*");
            std::process::exit(1);
        }
    };

    let control_dir = temp_dir.join("control_meta");
    fs::create_dir_all(&control_dir).unwrap();
    let extract_ctrl_cmd = format!(
        "ar p \"{}\" \"{}\" | bsdtar -xf - -C \"{}\"",
        config.input_deb.display(),
        control_member,
        control_dir.display()
    );
    let _ = Command::new("sh").arg("-c").arg(&extract_ctrl_cmd).status();

    let control_file = control_dir.join("control");
    if !control_file.is_file() {
        print_error("Debian control file not found in package metadata.");
        std::process::exit(1);
    }

    let control_text = fs::read_to_string(&control_file).unwrap_or_default();
    let parsed_ctrl = parse_control_file(&control_text);

    let pkgname = if parsed_ctrl.raw_pkgname.is_empty() {
        sanitize_pkgname(&config.input_deb.file_stem().unwrap().to_string_lossy())
    } else {
        sanitize_pkgname(&parsed_ctrl.raw_pkgname)
    };
    let (pkgver, pkgrel) = sanitize_version(&parsed_ctrl.raw_version);
    let pkgarch = if parsed_ctrl.raw_arch.is_empty() { "x86_64" } else { map_arch(&parsed_ctrl.raw_arch) };
    let pkgdesc = if parsed_ctrl.raw_desc.is_empty() {
        format!("Package converted from Debian package {}", config.input_deb.file_name().unwrap().to_string_lossy())
    } else {
        parsed_ctrl.raw_desc
    };

    // Conffiles parsing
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

    // 3. ZERO-COPY SINGLE-PASS PIPELINE:
    // Extract payload ONCE directly into pkgdir using multi-threaded stream decompression
    print_info("Streaming package payload (zero-disk-copy multi-core engine)...");
    let pkgdir = temp_dir.join("pkgdir");
    fs::create_dir_all(&pkgdir).unwrap();

    let decompress_pipe = if data_member.ends_with(".xz") {
        format!("ar p \"{}\" \"{}\" | xz -d -T0 | bsdtar -xf - -C \"{}\"", config.input_deb.display(), data_member, pkgdir.display())
    } else if data_member.ends_with(".zst") {
        format!("ar p \"{}\" \"{}\" | zstd -d -c -T0 | bsdtar -xf - -C \"{}\"", config.input_deb.display(), data_member, pkgdir.display())
    } else if data_member.ends_with(".gz") {
        format!("ar p \"{}\" \"{}\" | gzip -d | bsdtar -xf - -C \"{}\"", config.input_deb.display(), data_member, pkgdir.display())
    } else {
        format!("ar p \"{}\" \"{}\" | bsdtar -xf - -C \"{}\"", config.input_deb.display(), data_member, pkgdir.display())
    };
    let status = Command::new("sh").arg("-c").arg(&decompress_pipe).status();
    if !status.map(|s| s.success()).unwrap_or(false) {
        print_error("Failed to stream decompress package data.");
        std::process::exit(1);
    }

    print_step("Running rapid auto-remediation analysis in memory...");
    let mut scan_res = ScanResult {
        file_list: Vec::new(),
        total_size: 0,
        has_multiarch: false,
        has_usr_local: false,
        has_systemd: false,
        has_udev: false,
        is_electron: false,
        has_sandbox: false,
        is_qt: false,
        bundled_sonames: HashSet::new(),
        conflicting_libs: Vec::new(),
        app_dir: String::new(),
        license_file_rel: None,
        candidate_binaries: Vec::new(),
    };
    scan_pkgdir(&pkgdir, &pkgdir, &mut scan_res);

    let has_usr_local = scan_res.has_usr_local;
    let has_multiarch = scan_res.has_multiarch;
    let has_systemd = scan_res.has_systemd;
    let has_udev = scan_res.has_udev;
    let is_electron = scan_res.is_electron;
    let has_sandbox = scan_res.has_sandbox;
    let is_qt = scan_res.is_qt;
    let app_dir = scan_res.app_dir;
    let license_file_rel = scan_res.license_file_rel;
    let conflicting_libs = scan_res.conflicting_libs;
    let bundled_sonames = scan_res.bundled_sonames;

    if has_usr_local { print_remedy("Detected /usr/local layout; will relocate to /opt"); }
    if has_multiarch { print_remedy("Detected Debian multiarch paths; will normalize to /usr/lib"); }
    if !backup.is_empty() { print_remedy(&format!("Protected {} configuration files in backup=() array", backup.len())); }
    if has_systemd { print_remedy("Normalizing systemd service units to /usr/lib/systemd/system"); }
    if has_udev { print_remedy("Normalizing udev rules to /usr/lib/udev/rules.d"); }
    if is_electron { print_remedy("Configuring native Ozone Wayland window flags for Electron"); }
    if has_sandbox { print_remedy("Enforcing mode 4755 on Chromium/Electron SUID sandbox"); }
    if is_qt { print_remedy("Configuring automatic Wayland XCB fallback for Qt"); }
    for bad in &conflicting_libs { print_remedy(&format!("Quarantining conflicting bundled library: {bad}")); }
    if let Some(ref lic) = license_file_rel { print_remedy(&format!("Discovered package license/copyright: {lic}")); }

    // Fast dependency resolution: Map Debian Depends + Direct ELF DT_NEEDED inspection
    let mut arch_deps = HashSet::new();
    for deb_dep in &parsed_ctrl.depends {
        if let Some(arch_pkg) = map_debian_dep_to_arch(deb_dep) {
            arch_deps.insert(arch_pkg);
        }
    }

    for candidate_path in &scan_res.candidate_binaries {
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
                                            arch_deps.insert(pkg);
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

    if scan_res.file_list.iter().any(|f| f.contains("usr/share/icons")) { arch_deps.insert("hicolor-icon-theme"); }
    if arch_deps.is_empty() { arch_deps.insert("glibc"); }

    let mut deps_list: Vec<&str> = arch_deps.into_iter().collect();
    deps_list.sort();
    let deps_str = deps_list.iter().map(|d| format!("'{d}'")).collect::<Vec<_>>().join(" ");
    println!("  {DIM}• Resolved native dependencies:{NC} {deps_str}");

    // Maintainer script translation
    let mut install_script_content = String::new();
    let preinst = sanitize_maintainer_script(&control_dir.join("preinst"));
    let postinst = sanitize_maintainer_script(&control_dir.join("postinst"));
    let prerm = sanitize_maintainer_script(&control_dir.join("prerm"));
    let postrm = sanitize_maintainer_script(&control_dir.join("postrm"));

    if preinst.is_some() || postinst.is_some() || prerm.is_some() || postrm.is_some() {
        print_remedy("Translating Debian maintainer scripts to native Arch .install hooks");
        if let Some(code) = preinst { install_script_content.push_str(&format!("pre_install() {{\n{code}\n}}\n\n")); }
        if let Some(code) = postinst { install_script_content.push_str(&format!("post_install() {{\n{code}\n}}\n\n")); }
        if let Some(code) = prerm { install_script_content.push_str(&format!("pre_remove() {{\n{code}\n}}\n\n")); }
        if let Some(code) = postrm { install_script_content.push_str(&format!("post_remove() {{\n{code}\n}}\n\n")); }
    }

    // 4. PKGBUILD GENERATION WITH FAST MULTI-THREADED COMPRESSION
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

    print_step("Generating optimized PKGBUILD...");
    let pkgbuild_path = build_dir.join("PKGBUILD");
    let mut pf = File::create(&pkgbuild_path).unwrap();
    writeln!(pf, "# Generated by debtoarch v{VERSION} (High-Speed Rust Engine)").unwrap();
    writeln!(pf, "pkgname={pkgname}").unwrap();
    writeln!(pf, "pkgver={pkgver}").unwrap();
    writeln!(pf, "pkgrel={pkgrel}").unwrap();
    writeln!(pf, "pkgdesc=\"{pkgdesc}\"").unwrap();
    writeln!(pf, "arch=('{}')", pkgarch).unwrap();
    writeln!(pf, "url=\"https://archlinux.org\"").unwrap();
    writeln!(pf, "license=('custom')").unwrap();
    writeln!(pf, "options=('!strip' '!debug')").unwrap();
    writeln!(pf, "depends=({deps_str})").unwrap();

    if !parsed_ctrl.provides.is_empty() {
        let p_str = parsed_ctrl.provides.iter().map(|p| format!("'{p}'")).collect::<Vec<_>>().join(" ");
        writeln!(pf, "provides=({p_str})").unwrap();
    }
    if !parsed_ctrl.conflicts.is_empty() {
        let c_str = parsed_ctrl.conflicts.iter().map(|c| format!("'{c}'")).collect::<Vec<_>>().join(" ");
        writeln!(pf, "conflicts=({c_str})").unwrap();
    }
    if !parsed_ctrl.replaces.is_empty() {
        let r_str = parsed_ctrl.replaces.iter().map(|r| format!("'{r}'")).collect::<Vec<_>>().join(" ");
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
        writeln!(pf, "  if [ -f \"${{pkgdir}}/{lic_rel}\" ]; then").unwrap();
        writeln!(pf, "    install -Dm644 \"${{pkgdir}}/{lic_rel}\" \"${{pkgdir}}/usr/share/licenses/{pkgname}/LICENSE\"").unwrap();
        writeln!(pf, "  fi\n").unwrap();
    }

    writeln!(pf, "  # Permissions sanitation").unwrap();
    writeln!(pf, "  find \"${{pkgdir}}\" -type d -exec chmod 755 {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "  find \"${{pkgdir}}\" -type f -exec chmod u+rw,go+r {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "  find \"${{pkgdir}}/usr/bin\" -type f -exec chmod 755 {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "  [ -d \"${{pkgdir}}/opt\" ] && find \"${{pkgdir}}/opt\" -type f -executable -exec chmod 755 {{}} + 2>/dev/null || true").unwrap();
    writeln!(pf, "}}").unwrap();

    // 5. PACKAGE BUILD (DIRECT ZERO-COPY ENGINE OR LEGACY MAKEPKG)
    let built_pkg = if config.force_makepkg {
        print_info("Building native Arch package with makepkg (legacy mode)...");
        let makepkg_status = Command::new("makepkg")
            .arg("-f")
            .arg("--nodeps")
            .env("COMPRESSZST", "zstd -c -z -q -1 -T0 -")
            .current_dir(&build_dir)
            .status();

        if !makepkg_status.map(|s| s.success()).unwrap_or(false) {
            print_error("makepkg failed to produce package.");
            std::process::exit(1);
        }

        let mut pkg_file = None;
        if let Ok(entries) = fs::read_dir(&build_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".pkg.tar.zst") {
                    pkg_file = Some(entry.path());
                    break;
                }
            }
        }
        match pkg_file {
            Some(p) => p,
            None => {
                print_error("Package artifact (.pkg.tar.zst) not found.");
                std::process::exit(1);
            }
        }
    } else {
        print_step("Applying in-place auto-remediations to package filesystem...");
        // Apply in-place remediations
        let remediation_cmd = format!(
            r#"
            pkgdir="{}"
            if [ -d "${{pkgdir}}/usr/local" ]; then
                mkdir -p "${{pkgdir}}/opt"
                mv "${{pkgdir}}/usr/local/"* "${{pkgdir}}/opt/" 2>/dev/null || true
                rm -rf "${{pkgdir}}/usr/local"
            fi
            find "${{pkgdir}}/usr/lib" -maxdepth 2 -type d -name "*-linux-gnu*" 2>/dev/null -exec sh -c 'mv "$0"/* "$0"/.. 2>/dev/null; rmdir "$0" 2>/dev/null' {{}} \; || true
            for dir in sbin usr/sbin games usr/games; do
                if [ -d "${{pkgdir}}/$dir" ]; then
                    mkdir -p "${{pkgdir}}/usr/bin"
                    cp -a "${{pkgdir}}/$dir/." "${{pkgdir}}/usr/bin/" 2>/dev/null || true
                    rm -rf "${{pkgdir}}/$dir"
                fi
            done
            for dir in lib lib64 usr/lib64; do
                if [ -d "${{pkgdir}}/$dir" ]; then
                    mkdir -p "${{pkgdir}}/usr/lib"
                    cp -a "${{pkgdir}}/$dir/." "${{pkgdir}}/usr/lib/" 2>/dev/null || true
                    rm -rf "${{pkgdir}}/$dir"
                fi
            done
            if [ -d "${{pkgdir}}/lib/systemd/system" ]; then
                mkdir -p "${{pkgdir}}/usr/lib/systemd/system"
                cp -a "${{pkgdir}}/lib/systemd/system/." "${{pkgdir}}/usr/lib/systemd/system/" 2>/dev/null || true
                rm -rf "${{pkgdir}}/lib/systemd/system"
            fi
            if [ -d "${{pkgdir}}/lib/udev/rules.d" ]; then
                mkdir -p "${{pkgdir}}/usr/lib/udev/rules.d"
                cp -a "${{pkgdir}}/lib/udev/rules.d/." "${{pkgdir}}/usr/lib/udev/rules.d/" 2>/dev/null || true
                rm -rf "${{pkgdir}}/lib/udev/rules.d"
            fi
            find "${{pkgdir}}" -name "*sandbox" -type f ! -type l -exec chmod 4755 {{}} + 2>/dev/null || true
            find "${{pkgdir}}" -type d -exec chmod 755 {{}} + 2>/dev/null || true
            find "${{pkgdir}}" -type f ! -type l -exec chmod u+rw,go+r {{}} + 2>/dev/null || true
            [ -d "${{pkgdir}}/usr/bin" ] && find "${{pkgdir}}/usr/bin" -type f ! -type l -exec chmod 755 {{}} + 2>/dev/null || true
            [ -d "${{pkgdir}}/opt" ] && find "${{pkgdir}}/opt" -type f ! -type l -executable -exec chmod 755 {{}} + 2>/dev/null || true
            "#,
            pkgdir.display()
        );
        let _ = Command::new("sh").arg("-c").arg(&remediation_cmd).status();

        for bad in &conflicting_libs {
            let _ = Command::new("sh").arg("-c").arg(format!("rm -f \"{}/opt/{}/{bad}\"* 2>/dev/null", pkgdir.display(), app_dir)).status();
        }

        if let Some(ref l_script) = launcher_script {
            let src_script = build_dir.join(l_script);
            let target_bin = pkgdir.join("usr/bin").join(&pkgname);
            let _ = fs::create_dir_all(pkgdir.join("usr/bin"));
            let _ = fs::remove_file(&target_bin);
            let _ = fs::copy(&src_script, &target_bin);
            let _ = Command::new("chmod").arg("755").arg(&target_bin).status();
            if pkgname != app_dir && !app_dir.is_empty() {
                let symlink_bin = pkgdir.join("usr/bin").join(&app_dir);
                let _ = std::os::unix::fs::symlink(&pkgname, &symlink_bin);
            }
            let df_fix = format!(
                r#"
                if [ -d "{}/usr/share/applications" ]; then
                    sed -i -E 's|^Exec=/usr/local/[^ ]+|Exec={pkgname}|g; s|^Exec=/opt/[^/]+/[^ ]+|Exec={pkgname}|g; s|^Exec=/bin/|Exec=/usr/bin/|g; s|^Exec=/usr/sbin/|Exec=/usr/bin/|g' "{}/usr/share/applications/"*.desktop 2>/dev/null || true
                fi
                "#,
                pkgdir.display(),
                pkgdir.display()
            );
            let _ = Command::new("sh").arg("-c").arg(&df_fix).status();
        }

        if let Some(ref lic_rel) = license_file_rel {
            let src_lic = pkgdir.join(lic_rel);
            if src_lic.is_file() {
                let lic_dir = pkgdir.join("usr/share/licenses").join(&pkgname);
                let _ = fs::create_dir_all(&lic_dir);
                let _ = fs::copy(&src_lic, lic_dir.join("LICENSE"));
            }
        }

        let installed_size = scan_res.total_size;
        let build_epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mut pkginfo = format!(
            "# Generated by debtoarch v{VERSION} (Zero-Copy Native Stream Engine)\n\
            pkgname = {pkgname}\n\
            pkgbase = {pkgname}\n\
            xdata = pkgtype=pkg\n\
            pkgver = {pkgver}-{pkgrel}\n\
            pkgdesc = {pkgdesc}\n\
            url = https://archlinux.org\n\
            builddate = {build_epoch}\n\
            packager = debtoarch <debtoarch@archlinux.org>\n\
            size = {installed_size}\n\
            arch = {pkgarch}\n\
            license = custom\n"
        );
        for d in &deps_list {
            pkginfo.push_str(&format!("depend = {d}\n"));
        }
        for p in &parsed_ctrl.provides {
            pkginfo.push_str(&format!("provides = {p}\n"));
        }
        for c in &parsed_ctrl.conflicts {
            pkginfo.push_str(&format!("conflicts = {c}\n"));
        }
        for r in &parsed_ctrl.replaces {
            pkginfo.push_str(&format!("replaces = {r}\n"));
        }
        for b in &backup {
            pkginfo.push_str(&format!("backup = {b}\n"));
        }
        fs::write(pkgdir.join(".PKGINFO"), &pkginfo).unwrap();

        let mut archive_entries = vec![".PKGINFO".to_string()];
        if has_install_file {
            fs::write(pkgdir.join(".INSTALL"), &install_script_content).unwrap();
            archive_entries.push(".INSTALL".to_string());
        }

        if let Ok(entries) = fs::read_dir(&pkgdir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with('.') {
                    archive_entries.push(name);
                }
            }
        }
        archive_entries.sort();

        let out_pkg_name = format!("{pkgname}-{pkgver}-{pkgrel}-{pkgarch}.pkg.tar.zst");
        let direct_pkg = build_dir.join(&out_pkg_name);
        let entries_arg = archive_entries.join(" ");

        print_info("Compressing Arch package with multi-core zstd...");
        let pack_cmd = format!(
            "tar --sort=name --owner=0 --group=0 --numeric-owner -C \"{}\" -cf - {} | zstd -f -1 -T0 -o \"{}\"",
            pkgdir.display(),
            entries_arg,
            direct_pkg.display()
        );
        let pack_status = Command::new("sh").arg("-c").arg(&pack_cmd).status();
        if !pack_status.map(|s| s.success()).unwrap_or(false) {
            print_error("Failed to create final .pkg.tar.zst package.");
            std::process::exit(1);
        }

        direct_pkg
    };

    let final_pkg = config.dest_dir.join(built_pkg.file_name().unwrap());
    let final_pkgbuild = config.dest_dir.join(format!("PKGBUILD.{pkgname}"));

    let _ = fs::copy(&built_pkg, &final_pkg);
    let _ = fs::copy(&pkgbuild_path, &final_pkgbuild);

    let elapsed = start_total.elapsed();
    print_success(&format!("Build complete in {BOLD}{:.2}s{NC}!", elapsed.as_secs_f64()));
    println!("  {BOLD}Package:{NC}  {}", final_pkg.display());
    println!("  {BOLD}PKGBUILD:{NC} {}", final_pkgbuild.display());
    println!();

    // 6. INSTALL STEP
    let mut do_install = false;
    match config.install_mode {
        InstallMode::Yes => do_install = true,
        InstallMode::No => do_install = false,
        InstallMode::Prompt => {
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
