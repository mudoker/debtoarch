# debtoarch 📦⚡ — High-Performance Debian (`.deb`) to Arch Linux (`.pkg.tar.zst`) Converter

[![AUR package](https://img.shields.io/badge/AUR-debtoarch-blue.svg?logo=arch-linux)](https://aur.archlinux.org/packages/debtoarch)
[![Rust](https://img.shields.io/badge/Built%20With-Rust-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-Compatible-1793d1.svg?logo=arch-linux)](https://archlinux.org)
[![Speed](https://img.shields.io/badge/Speed-Zero--Copy%20Stream-brightgreen.svg)]()

> **The modern, blazing-fast Rust alternative to `debtap`.**  
> Convert Debian (`.deb`) and Ubuntu packages into native Arch Linux (`.pkg.tar.zst`) packages in sub-seconds with zero-disk-copy stream processing, automated Wayland/Ozone desktop remediation, and 1-click `paru` / `yay` installation.

---

## 🔍 Why `debtoarch`? (deb to Arch Linux made effortless)

If you are running **Arch Linux**, **Manjaro**, or **EndeavourOS** and need to install proprietary or Debian-exclusive software (such as Webull Desktop, Claude Desktop, Google Chrome, Discord, or Steam wrappers) directly without dealing with Ubuntu chroots, Docker containers, or sluggish conversion scripts:

- **Lightning Fast**: Converts small-to-medium packages in **0.1s – 0.4s** (up to **20x–50x faster than debtap**).
- **Zero-Copy Stream Engine**: Streams payloads directly through multi-core decompressors (`xz -T0`, `zstd -T0`, `pigz`) without writing redundant intermediate `.tar` files to disk.
- **Automated Desktop Remediation**: Fixes multiarch library paths, missing Wayland Ozone flags, Qt XCB crashes, SUID sandbox permissions (`chmod 4755`), and outdated bundled libraries (`libgnutls`/`libnghttp2`).
- **Zero-Configuration**: No massive 100MB database syncing (`debtap -u` not needed). Fully deterministic ELF `readelf` header inspections and mapped dependencies.
- **Native AUR Helper Integration**: Directly triggers `paru -U` or `yay -U` upon build completion.

---

## ⚡ Real-World Benchmarks vs. `debtap`

*Threshold benchmark methodology: `debtoarch` sets the completion threshold; if `debtap` exceeds $5\times$ to $20\times$ this duration, `debtoarch` decisively wins without unnecessary waiting.*

| Target Package | Payload Size | `debtoarch` (Rust) | `debtap` (Bash) | Speed Advantage | Result |
| :--- | :---: | :---: | :---: | :---: | :---: |
| **twintaillauncher** | ~23 MB | **0.39s** | 8.11s | **~21x faster** | ⚡ Instantaneous |
| **claude-desktop** | ~650 MB | **15.79s** | 76.95s (1m 17s) | **~5x faster** | 🚀 5x Acceleration |
| **webull-desktop** | ~1.47 GB | **5.61s** | *Timed out (>3m)* | **>30x faster** | 🏆 Decisive Victory |

---

## 🏗️ Architecture & Zero-Copy Pipeline

```mermaid
flowchart TD
    A["📦 Debian Package (.deb)"] --> B["⚡ debtoarch Native Rust Engine"]
    
    subgraph P1 ["Phase 1: In-Memory Metadata & Inspection"]
        B --> C1["Stream ar header: Extract control.tar only"]
        C1 --> C2["Parse control metadata, conffiles, descriptions"]
        C1 --> C3["readelf -d inspects primary ELF DT_NEEDED headers"]
    end
    
    subgraph P2 ["Phase 2: Automated Self-Remediation Engine"]
        C2 & C3 --> R1["🌐 Multiarch: Flatten *-linux-gnu -> /usr/lib"]
        C2 & C3 --> R2["🛡️ Conffiles: Map Debian configs -> backup=() array"]
        C2 & C3 --> R3["📜 Maintainers: Clean postinst/preinst -> .install hooks"]
        C2 & C3 --> R4["🔍 Bundled Libs: Dynamic internal .so exclusion"]
        C2 & C3 --> R5["🚫 Conflict Sanitizer: Quarantine bad gnutls/nghttp2"]
        C2 & C3 --> R6["🔒 SUID Sandbox: Auto chmod 4755 on chrome-sandbox"]
        C2 & C3 --> R7["🖥️ Wayland Tuning: Auto Ozone flags & Qt XCB fallback"]
        C2 & C3 --> R8["📂 Filesystem: Normalize /usr/local -> /opt, sbin -> bin"]
    end
    
    subgraph P3 ["Phase 3: Zero-Copy Assembly & Fast Packaging"]
        R1 & R2 & R3 & R4 & R5 & R6 & R7 & R8 --> S1["Direct Stream Extraction via Multi-Core xz/zstd"]
        S1 --> S2["Generate Arch .PKGINFO + .INSTALL + PKGBUILD"]
        S2 --> S3["Parallel multi-threaded zstd level-1 compression"]
        S3 --> OUT["📦 Native Arch Package (.pkg.tar.zst)"]
    end
    
    OUT --> INST["🚀 1-Click paru -U / yay -U Installation"]
```

---

## 🚀 Installation & Quick Start

### Option 1: Install from AUR (Recommended)

```bash
paru -S debtoarch
# or
yay -S debtoarch
```

### Option 2: 1-Click Source Setup

```bash
git clone https://github.com/mudoker/debtoarch.git
cd debtoarch
./setup.sh
```

---

## 💻 CLI Usage Guide

Convert any Debian package to Arch Linux with a single command:

```bash
# Convert deb package and prompt to install with paru/yay:
debtoarch application.deb

# Convert and automatically install without prompting (-i):
debtoarch -i application.deb

# Convert package only without installing (-n):
debtoarch -n application.deb

# Specify custom destination directory for the generated .pkg.tar.zst:
debtoarch -n ~/Downloads/app.deb ~/packages/
```

### Command-Line Arguments Reference

| Option | Flag | Description |
| :--- | :--- | :--- |
| `--install` | `-i` | Automatically run `paru -U` (or `yay -U`) upon successful build |
| `--no-install` | `-n` | Build Arch package only; bypass installation prompt |
| `--force` | `-f` | Force overwrite of pre-existing output package files |
| `--makepkg` | | Run traditional `makepkg` build mode instead of direct stream engine |
| `--help` | `-h` | Display usage instructions and options |
| `--version` | `-v` | Display `debtoarch` version |

---

## 🛡️ Built-in Auto-Remediations

| Remediation Feature | Issue Prevented | Technical Action |
| :--- | :--- | :--- |
| **Multiarch Normalization** | Shared libraries missing on Arch | Flattens `usr/lib/x86_64-linux-gnu/` directly to `/usr/lib/` |
| **Conffiles Protection** | Pacman overwriting custom configurations | Translates Debian `conffiles` list to Arch `backup=(...)` array |
| **Maintainer Script Translation** | Broken system user/group creation | Sanitizes `postinst`/`preinst` and binds to `.install` lifecycle hooks |
| **Wayland & Ozone Flags** | Blurry or invisible Electron windows | Wraps launcher with `--ozone-platform-hint=auto` |
| **Qt 5 / 6 XCB Fallback** | `qt.qpa.plugin: Could not find the Qt platform plugin "wayland"` | Automatically injects `QT_QPA_PLATFORM=xcb` fallback |
| **SUID Sandbox Enforcer** | Chromium/Electron `The SUID sandbox will not run` crash | Sets `chmod 4755` on all internal `chrome-sandbox` binaries |
| **Library Conflict Quarantine** | Outdated Debian `libgnutls`/`libnghttp2` crashing `curl` | Quarantines bundled network libraries in favor of system packages |
| **FHS Filesystem Normalization** | Arch `/usr/bin` collision and missing symlinks | Moves `/usr/local` trees to `/opt` and aligns `sbin`/`games` to `/usr/bin` |

---

## 📦 System Dependencies

The `./setup.sh` script verifies and installs all requirements automatically:

- `base-devel` (`makepkg`, `fakeroot`, `gcc`, `make`, `patch`)
- `binutils` (`readelf`, `ar`)
- `tar` (`bsdtar`)
- `file`
- `rust` & `cargo`

---

## 🏷️ SEO & Search Keywords

`deb to arch`, `convert deb to arch linux`, `convert debian package to arch pacman`, `debtap alternative`, `fast debtap replacement`, `install deb on arch linux`, `convert deb to pkg.tar.zst`, `modern debtap rust`, `paru deb`, `yay deb`, `deb2arch`, `dpkg to pacman`, `debian to arch package converter`.

---

## 📄 License

MIT License © [mudoker](https://github.com/mudoker)
