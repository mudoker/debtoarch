// Installation handling via paru, yay, or pacman

use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use crate::config::InstallMode;
use crate::terminal::*;

pub fn handle_package_installation(install_mode: &InstallMode, final_pkg: &Path) {
    let aur_helper = if Command::new("which").arg("paru").output().map(|o| o.status.success()).unwrap_or(false) {
        "paru"
    } else if Command::new("which").arg("yay").output().map(|o| o.status.success()).unwrap_or(false) {
        "yay"
    } else {
        "sudo pacman"
    };

    let do_install = match install_mode {
        InstallMode::Yes => true,
        InstallMode::No => false,
        InstallMode::Prompt => {
            let is_tty = Command::new("test").arg("-t").arg("0").status().map(|s| s.success()).unwrap_or(false);
            if is_tty {
                print!("Install package with {aur_helper}? [Y/n] ");
                io::stdout().flush().unwrap();
                let mut answer = String::new();
                if io::stdin().read_line(&mut answer).is_ok() {
                    let ans = answer.trim().to_lowercase();
                    ans.is_empty() || ans == "y" || ans == "yes"
                } else {
                    false
                }
            } else {
                false
            }
        }
    };

    if do_install {
        print_info(&format!("Installing package with {aur_helper}..."));
        let install_status = if aur_helper == "sudo pacman" {
            Command::new("sudo").arg("pacman").arg("-U").arg(final_pkg).status()
        } else {
            Command::new(aur_helper).arg("-U").arg(final_pkg).status()
        };

        if install_status.map(|s| s.success()).unwrap_or(false) {
            print_success("Package installed successfully!");
        } else {
            print_error("Package installation failed.");
        }
    } else {
        println!("To install this package, run:");
        println!("  {aur_helper} -U \"{}\"\n", final_pkg.display());
    }
}
