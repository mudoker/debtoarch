// Pipeline orchestrator coordinating inspection, extraction, remediation, verification, and packaging

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use crate::config::CliConfig;
use crate::control;
use crate::deb;
use crate::extractor;
use crate::installer;
use crate::packager::{self, PackageMetadata};
use crate::remediator;
use crate::resolver;
use crate::scanner::{self, ScanResult};
use crate::terminal::*;
use crate::verifier;

pub struct ConversionOrchestrator {
    pub config: CliConfig,
}

impl ConversionOrchestrator {
    pub fn new(config: CliConfig) -> Self {
        Self { config }
    }

    pub fn run(&self) {
        let start_total = Instant::now();
        let deb_name = self.config.input_deb.file_name().unwrap_or_default().to_string_lossy();
        print_info(&format!("Processing Debian package: {deb_name}"));

        // Setup high-speed RAM-backed scratch workspace
        let temp_base = if Path::new("/dev/shm").is_dir() {
            PathBuf::from("/dev/shm")
        } else {
            std::env::temp_dir()
        };
        let temp_dir = temp_base.join(format!("debtoarch-{}", std::process::id()));
        let _ = fs::remove_dir_all(&temp_dir);
        fs::create_dir_all(&temp_dir).expect("Failed to create temporary working directory");

        struct CleanupGuard<'a>(&'a Path);
        impl<'a> Drop for CleanupGuard<'a> {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(self.0);
            }
        }
        let _guard = CleanupGuard(&temp_dir);

        // 1. Inspect archive & parallel stream extraction
        print_step("Inspecting .deb archive structure & streaming control metadata...");
        let members = deb::inspect_deb_members(&self.config.input_deb);
        let pkgdir = temp_dir.join("pkgdir");
        fs::create_dir_all(&pkgdir).unwrap();

        let deb_path_clone = self.config.input_deb.clone();
        let data_member = members.data_member.clone();
        let pkgdir_clone = pkgdir.clone();

        print_info("Streaming package payload (zero-disk-copy multi-core engine)...");
        let data_handle = std::thread::spawn(move || {
            extractor::stream_decompress_payload(&deb_path_clone, &data_member, &pkgdir_clone);
        });

        let control_dir = temp_dir.join("control_meta");
        fs::create_dir_all(&control_dir).unwrap();
        deb::extract_control_meta(&self.config.input_deb, &members.control_member, &control_dir);

        let control_text = fs::read_to_string(control_dir.join("control")).unwrap_or_default();
        let parsed_ctrl = control::parse_control_file(&control_text);

        let pkgname = if parsed_ctrl.raw_pkgname.is_empty() {
            control::sanitize_pkgname(&self.config.input_deb.file_stem().unwrap().to_string_lossy())
        } else {
            control::sanitize_pkgname(&parsed_ctrl.raw_pkgname)
        };
        let (pkgver, pkgrel) = control::sanitize_version(&parsed_ctrl.raw_version);
        let pkgarch = if parsed_ctrl.raw_arch.is_empty() { "x86_64" } else { control::map_arch(&parsed_ctrl.raw_arch) };
        let pkgdesc = if parsed_ctrl.raw_desc.is_empty() {
            format!("Package converted from Debian package {deb_name}")
        } else {
            parsed_ctrl.raw_desc.clone()
        };
        let conffiles = control::parse_conffiles(&control_dir.join("conffiles"));

        println!("  {DIM}• Name:         {BOLD}{pkgname}{NC}");
        println!("  {DIM}• Version:      {BOLD}{pkgver}-{pkgrel}{NC}");
        println!("  {DIM}• Architecture: {BOLD}{pkgarch}{NC}");
        println!("  {DIM}• Description:  {pkgdesc}{NC}");

        // Await payload stream decompression
        data_handle.join().expect("Payload stream decompression failed");

        // 3. Rapid in-memory analysis
        print_step("Running rapid auto-remediation analysis in memory...");
        let mut scan = ScanResult::new();
        scanner::scan_pkgdir(&pkgdir, &pkgdir, &mut scan);

        if scan.has_usr_local { print_remedy("Detected /usr/local layout; will relocate to /opt"); }
        if scan.has_multiarch { print_remedy("Detected Debian multiarch paths; will normalize to /usr/lib"); }
        if !conffiles.is_empty() { print_remedy(&format!("Protected {} configuration files in backup=() array", conffiles.len())); }
        if scan.has_systemd { print_remedy("Normalizing systemd service units to /usr/lib/systemd/system"); }
        if scan.has_udev { print_remedy("Normalizing udev rules to /usr/lib/udev/rules.d"); }
        if scan.is_electron { print_remedy("Configuring native Ozone Wayland window flags for Electron"); }
        if scan.has_sandbox { print_remedy("Enforcing mode 4755 on Chromium/Electron SUID sandbox"); }
        if scan.is_qt { print_remedy("Configuring automatic Wayland XCB fallback for Qt"); }
        for bad in &scan.conflicting_libs { print_remedy(&format!("Quarantining conflicting bundled library: {bad}")); }
        if let Some(ref lic) = scan.license_file_rel { print_remedy(&format!("Discovered package license/copyright: {lic}")); }

        // 4. Dependency resolution
        let dependencies = resolver::resolve_dependencies(
            &parsed_ctrl.depends,
            &scan.candidate_binaries,
            &scan.bundled_sonames,
            &scan.file_list,
        );
        let deps_str = dependencies.iter().map(|d| format!("'{d}'")).collect::<Vec<_>>().join(" ");
        println!("  {DIM}• Resolved native dependencies:{NC} {deps_str}");

        // 5. Maintainer scripts & launcher wrapper
        let mut install_script_content = String::new();
        let preinst = remediator::sanitize_maintainer_script(&control_dir.join("preinst"));
        let postinst = remediator::sanitize_maintainer_script(&control_dir.join("postinst"));
        let prerm = remediator::sanitize_maintainer_script(&control_dir.join("prerm"));
        let postrm = remediator::sanitize_maintainer_script(&control_dir.join("postrm"));

        if preinst.is_some() || postinst.is_some() || prerm.is_some() || postrm.is_some() {
            print_remedy("Translating Debian maintainer scripts to native Arch .install hooks");
            if let Some(code) = preinst { install_script_content.push_str(&format!("pre_install() {{\n{code}\n}}\n\n")); }
            if let Some(code) = postinst { install_script_content.push_str(&format!("post_install() {{\n{code}\n}}\n\n")); }
            if let Some(code) = prerm { install_script_content.push_str(&format!("pre_remove() {{\n{code}\n}}\n\n")); }
            if let Some(code) = postrm { install_script_content.push_str(&format!("post_remove() {{\n{code}\n}}\n\n")); }
        }

        let build_dir = temp_dir.join("build");
        fs::create_dir_all(&build_dir).unwrap();

        let launcher_file = if !scan.bundled_sonames.is_empty() || scan.is_electron || scan.is_qt {
            Some(remediator::create_launcher_script(&build_dir, &pkgname, &scan.app_dir, scan.is_electron, scan.is_qt))
        } else {
            None
        };

        // 6. Apply in-place filesystem remediations
        print_step("Applying in-place auto-remediations to package filesystem...");
        remediator::apply_filesystem_remediations(
            &pkgdir,
            &pkgname,
            &scan.app_dir,
            launcher_file.as_ref().map(|f| build_dir.join(f)).as_deref(),
            scan.license_file_rel.as_deref(),
            &scan.conflicting_libs,
            &scan.sandbox_binaries,
        );

        // 7. Post-conversion runtime compatibility verification
        if !self.config.skip_verify {
            print_step("Verifying converted application runtime compatibility...");
            let report = verifier::verify_converted_package(&pkgdir, &pkgname, &scan.app_dir, &scan.sandbox_binaries);
            verifier::print_verification_summary(&report);
        }

        // 8. Package assembly
        let meta = PackageMetadata {
            pkgname: &pkgname,
            pkgver: &pkgver,
            pkgrel: &pkgrel,
            pkgarch,
            pkgdesc: &pkgdesc,
            installed_size: scan.total_size,
            dependencies: &dependencies,
            control: &parsed_ctrl,
            conffiles: &conffiles,
            install_script: if install_script_content.is_empty() { None } else { Some(&install_script_content) },
        };

        let _ = fs::create_dir_all(&self.config.dest_dir);
        let final_pkgbuild = self.config.dest_dir.join(format!("PKGBUILD.{pkgname}"));
        packager::write_reproducible_pkgbuild(&final_pkgbuild, &meta, &deb_name, launcher_file.as_deref());

        let out_pkg_name = format!("{}-{}-{}-{}.pkg.tar.zst", pkgname, pkgver, pkgrel, pkgarch);
        let final_pkg = self.config.dest_dir.join(out_pkg_name);
        packager::assemble_direct_package(&pkgdir, &final_pkg, &meta);

        let elapsed = start_total.elapsed();
        print_success(&format!("Build complete in {BOLD}{:.2}s{NC}!", elapsed.as_secs_f64()));
        println!("  {BOLD}Package:{NC}  {}", final_pkg.display());
        println!("  {BOLD}PKGBUILD:{NC} {}", final_pkgbuild.display());
        println!();

        // 9. Installation handler
        installer::handle_package_installation(&self.config.install_mode, &final_pkg);
    }
}
