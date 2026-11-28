// Terminal styling and formatted logging module

pub const RED: &str = "\x1b[0;31m";
pub const GREEN: &str = "\x1b[0;32m";
pub const BLUE: &str = "\x1b[0;34m";
pub const CYAN: &str = "\x1b[0;36m";
pub const YELLOW: &str = "\x1b[1;33m";
pub const BOLD: &str = "\x1b[1m";
pub const DIM: &str = "\x1b[2m";
pub const NC: &str = "\x1b[0m";

pub fn print_info(msg: &str) {
    println!("{BLUE}==>{NC} {BOLD}{msg}{NC}");
}

pub fn print_step(msg: &str) {
    println!("{CYAN}  ->{NC} {msg}");
}

pub fn print_remedy(msg: &str) {
    println!("{GREEN}  ✓ [Remediation]{NC} {msg}");
}

pub fn print_verify(msg: &str) {
    println!("{CYAN}  ✓ [Verification]{NC} {msg}");
}

pub fn print_warn(msg: &str) {
    println!("{YELLOW}  ! [Warning]{NC} {msg}");
}

pub fn print_success(msg: &str) {
    println!("{GREEN}==>{BOLD} {msg}{NC}");
}

pub fn print_error(msg: &str) {
    eprintln!("{RED}{BOLD}Error:{NC} {msg}");
}
