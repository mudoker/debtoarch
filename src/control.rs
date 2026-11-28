// Debian control file parser and metadata sanitization

use std::fs;
use std::path::Path;

pub struct ParsedControl {
    pub raw_pkgname: String,
    pub raw_version: String,
    pub raw_arch: String,
    pub raw_desc: String,
    pub depends: Vec<String>,
    pub provides: Vec<String>,
    pub conflicts: Vec<String>,
    pub replaces: Vec<String>,
}

pub fn sanitize_pkgname(raw: &str) -> String {
    let lower = raw.to_lowercase();
    let cleaned: String = lower
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '@' || c == '.' || c == '_' || c == '+' || c == '-' { c } else { '-' })
        .collect();
    let trimmed = cleaned.trim_matches('-');
    if trimmed.is_empty() { "pkg-converted".to_string() } else { trimmed.to_string() }
}

pub fn sanitize_version(raw: &str) -> (String, String) {
    let no_epoch = if let Some(idx) = raw.find(':') { &raw[idx + 1..] } else { raw };
    let (ver, rel) = if let Some(idx) = no_epoch.rfind('-') {
        (&no_epoch[..idx], &no_epoch[idx + 1..])
    } else {
        (no_epoch, "1")
    };

    let clean_ver: String = ver.chars().map(|c| if c.is_alphanumeric() || c == '.' || c == '_' || c == '+' { c } else { '.' }).collect();
    let clean_ver = clean_ver.trim_matches('.').to_string();
    let clean_ver = if clean_ver.is_empty() { "1.0.0".to_string() } else { clean_ver };

    let clean_rel: String = rel.chars().filter(|c| c.is_alphanumeric()).collect();
    let clean_rel = if clean_rel.is_empty() { "1".to_string() } else { clean_rel };

    (clean_ver, clean_rel)
}

pub fn map_arch(raw: &str) -> &str {
    match raw.trim() {
        "amd64" | "x86_64" => "x86_64",
        "arm64" | "aarch64" => "aarch64",
        "armhf" => "armv7h",
        "i386" => "i686",
        "all" => "any",
        other => other,
    }
}

pub fn parse_control_file(content: &str) -> ParsedControl {
    let mut raw_pkgname = String::new();
    let mut raw_version = String::new();
    let mut raw_arch = String::new();
    let mut raw_desc = String::new();
    let mut depends = Vec::new();
    let mut provides = Vec::new();
    let mut conflicts = Vec::new();
    let mut replaces = Vec::new();

    for line in content.lines() {
        let lower = line.to_lowercase();
        if lower.starts_with("package:") {
            raw_pkgname = line["package:".len()..].trim().to_string();
        } else if lower.starts_with("version:") {
            raw_version = line["version:".len()..].trim().to_string();
        } else if lower.starts_with("architecture:") {
            raw_arch = line["architecture:".len()..].trim().to_string();
        } else if lower.starts_with("description:") && raw_desc.is_empty() {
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

pub fn parse_conffiles(path: &Path) -> Vec<String> {
    let mut backup = Vec::new();
    if path.is_file() {
        if let Ok(c) = fs::read_to_string(path) {
            for line in c.lines() {
                let p = line.trim().trim_start_matches('/');
                if !p.is_empty() { backup.push(p.to_string()); }
            }
        }
    }
    backup
}
