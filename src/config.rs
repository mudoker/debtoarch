// Command-line configuration and argument parsing

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use crate::terminal::*;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, PartialEq, Clone)]
pub enum InstallMode {
    Prompt,
    Yes,
    No,
}

pub struct CliConfig {
    pub input_deb: PathBuf,
    pub dest_dir: PathBuf,
    pub install_mode: InstallMode,
    #[allow(dead_code)]
    pub force_makepkg: bool,
    pub skip_verify: bool,
}

pub fn show_help() {
    println!(
        "{BOLD}debtoarch{NC} v{VERSION} — High-Speed Debian to Arch Linux Package Converter

{BOLD}Usage:{NC}
  debtoarch [options] <deb-file-path> [destination-directory]

{BOLD}Options:{NC}
  -i, --install      Automatically install the built package via paru (or yay)
  -n, --no-install   Build package only; do not prompt to install
  -f, --force        Force rebuild and overwrite existing package
  --makepkg          Force legacy makepkg build mode instead of direct stream engine
  --no-verify        Skip post-conversion compatibility verification
  -h, --help         Show this help message
  -v, --version      Display debtoarch version

{BOLD}Arguments:{NC}
  <deb-file-path>          Path to the .deb package to convert
  [destination-directory]  Optional destination folder for the built package
                           (Defaults to the directory containing the .deb file)"
    );
}

pub fn parse_cli_args() -> Result<CliConfig, String> {
    let args: Vec<String> = env::args().collect();
    let mut install_mode = InstallMode::Prompt;
    let mut force_makepkg = false;
    let mut skip_verify = false;
    let mut positional = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-i" | "--install" => install_mode = InstallMode::Yes,
            "-n" | "--no-install" => install_mode = InstallMode::No,
            "-f" | "--force" => {}
            "--makepkg" => force_makepkg = true,
            "--no-verify" => skip_verify = true,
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
        skip_verify,
    })
}
