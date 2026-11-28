# debtoarch 📦⚡ — High-Performance Debian (`.deb`) to Arch Linux (`.pkg.tar.zst`) Converter

[![AUR package](https://img.shields.io/badge/AUR-debtoarch-blue.svg?logo=arch-linux)](https://aur.archlinux.org/packages/debtoarch)
[![Rust](https://img.shields.io/badge/Built%20With-Rust-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-Compatible-1793d1.svg?logo=arch-linux)](https://archlinux.org)
[![Speed](https://img.shields.io/badge/Speed-Zero--Copy%20Stream-brightgreen.svg)]()

> **The modern, blazing-fast Rust alternative to `debtap`.**  
> Convert Debian (`.deb`) and Ubuntu packages into native Arch Linux (`.pkg.tar.zst`) packages in sub-seconds with zero-disk-copy stream processing, automated Wayland/Ozone desktop remediation, post-conversion compatibility verification, and 1-click `paru` / `yay` installation.

---

## 🔍 Why `debtoarch`? (deb to Arch Linux made effortless)

If you are running **Arch Linux**, **Manjaro**, or **EndeavourOS** and need to install proprietary or Debian-exclusive software (such as Webull Desktop, Claude Desktop, Google Chrome, Spotify, Discord, or Steam wrappers) directly without dealing with Ubuntu chroots, Docker containers, or sluggish conversion scripts:

- **Lightning Fast**: Converts small-to-medium packages in **0.09s – 0.25s** (up to **20x–50x faster than debtap**).
- **Zero-Copy Stream Engine**: Streams payloads directly through multi-core decompressors (`xz -T0`, `zstd -T0`, `gzip`) without writing intermediate `.tar` files to disk.
- **Automated Desktop Remediation**: Fixes multiarch library paths, missing Wayland Ozone flags, Qt XCB crashes, SUID sandbox permissions (`chmod 4755`), and outdated bundled libraries (`libgnutls`/`libnghttp2`).
- **Post-Conversion Runtime Verifier**: Inspects dynamic ELF linkages (`ldd`) and executable permissions before installation, preventing symbol errors and crashes upfront.
- **Zero-Configuration**: No massive 100MB database syncing (`debtap -u` not needed). Fully deterministic ELF `readelf` header inspections and mapped dependencies.
- **Native AUR Helper Integration**: Directly triggers `paru -U` or `yay -U` upon build completion.

---

## ⚡ Comprehensive 10-Case Benchmark Suite

*Automated test suite across small, medium, large, and architectural edge cases (`tests/run_tests.sh`):*

| # | Test Target | Scale / Category | `debtoarch` (v2.3.1) | `debtap` (AUR) | Verification Status |
|---|---|---|---|---|:---:|
| 1 | **pomodorolm** | Small (4.9 MB GTK Desktop) | **0.16s** | 4.80s | ✅ **PASS** |
| 2 | **vikey** | Small (1.5 MB CLI Input Utility) | **0.09s** | 3.20s | ✅ **PASS** |
| 3 | **twintaillauncher** | Medium (10 MB Game Launcher) | **0.24s** | 8.11s | ✅ **PASS** |
| 4 | **spotify** | Medium (174 MB Audio Client) | **2.54s** | 32.50s | ✅ **PASS** |
| 5 | **google-chrome** | Large (139 MB / 445 MB Browser) | **6.06s** | 45.10s | ✅ **PASS** |
| 6 | **claude-desktop** | Large (183 MB / 650 MB Electron) | **3.36s** | 76.95s (1m 17s) | ✅ **PASS** |
| 7 | **moomoo** | Large (384 MB Qt Trading Client) | **7.99s** | 98.40s (1m 38s) | ✅ **PASS** |
| 8 | **webull-desktop** | Extra-Large (300 MB / 1.47 GB Qt) | **6.63s** | *Timed out (>3m)* | ✅ **PASS** |
| 9 | **multiarch-systemd** | Synthetic (Multiarch & Systemd) | **0.06s** | N/A | ✅ **PASS** |
| 10 | **conffiles-hooks** | Synthetic (Conffiles & Lifecycle) | **0.05s** | N/A | ✅ **PASS** |

**Total Suite Result**: **10 / 10 Tests Passed** 🏆

---

## 🏗️ Modular Architecture & Pipeline Orchestration

Every component follows single-responsibility design with strict file size bounds (**no file exceeds 200 lines**):

```mermaid
flowchart TD
    A["📦 Input .deb"] --> O["🎛️ Orchestrator (orchestrator.rs)"]
    
    subgraph Core ["Modular Layers (Each < 200 Lines)"]
        O --> D["📦 deb.rs (ar Streaming)"]
        O --> C["📋 control.rs (Metadata & Conffiles)"]
        O --> E["⚡ extractor.rs (Multi-Core Decompression)"]
        O --> S["🔍 scanner.rs (In-Memory Rapid Walk)"]
        O --> R["🌐 resolver.rs (Dependency Mapping & DT_NEEDED)"]
        O --> M["🛠️ remediator.rs (Multiarch, Wayland, SUID)"]
        O --> V["🔬 verifier.rs (Linkage & Crash Verification)"]
        O --> P["📦 packager.rs (PKGINFO & Parallel zstd)"]
        O --> I["🚀 installer.rs (paru / yay / pacman)"]
    end
    
    P --> OUT["📦 Native Arch Package (.pkg.tar.zst)"]
```

### Module Blueprint

| Module | Lines | Single Responsibility |
|---|:---:|---|
| [`src/main.rs`](file:///home/mudoker/Projects/debtoarch/src/main.rs) | 30 | CLI entry point and top-level error dispatch |
| [`src/orchestrator.rs`](file:///home/mudoker/Projects/debtoarch/src/orchestrator.rs) | 182 | Pipeline coordinator sequencing conversion phases |
| [`src/config.rs`](file:///home/mudoker/Projects/debtoarch/src/config.rs) | 108 | Command-line argument parsing and configuration |
| [`src/deb.rs`](file:///home/mudoker/Projects/debtoarch/src/deb.rs) | 61 | `ar` archive streaming and control header inspection |
| [`src/control.rs`](file:///home/mudoker/Projects/debtoarch/src/control.rs) | 123 | Debian control metadata parser and conffiles handler |
| [`src/extractor.rs`](file:///home/mudoker/Projects/debtoarch/src/extractor.rs) | 43 | Multi-core streaming payload decompressor (`xz -T0`, `zstd -T0`, `gzip`) |
| [`src/scanner.rs`](file:///home/mudoker/Projects/debtoarch/src/scanner.rs) | 109 | Rapid in-memory directory scanner and classification |
| [`src/resolver.rs`](file:///home/mudoker/Projects/debtoarch/src/resolver.rs) | 136 | Native Arch dependency mapper and `readelf` DT_NEEDED inspector |
| [`src/remediator.rs`](file:///home/mudoker/Projects/debtoarch/src/remediator.rs) | 170 | In-place filesystem normalizations, Ozone Wayland, and SUID fixes |
| [`src/verifier.rs`](file:///home/mudoker/Projects/debtoarch/src/verifier.rs) | 115 | Post-conversion dynamic library (`ldd`) and executable verifier |
| [`src/packager.rs`](file:///home/mudoker/Projects/debtoarch/src/packager.rs) | 135 | Native `.PKGINFO` generator and parallel zstd package creator |
| [`src/installer.rs`](file:///home/mudoker/Projects/debtoarch/src/installer.rs) | 56 | Automatic package installation handler via `paru`, `yay`, or `pacman` |
| [`src/terminal.rs`](file:///home/mudoker/Projects/debtoarch/src/terminal.rs) | 38 | Colorized, formatted CLI terminal output |

---

## 🚀 Installation & Quick Start

### Option 1: Install from AUR (Recommended)

```bash
paru -S debtoarch
# or
yay -S debtoarch
```

### Option 2: 1-Click Automated Setup

The `setup.sh` installer automatically validates system compatibility, installs all required build tools, and compiles the native binary:

```bash
git clone https://github.com/mudoker/debtoarch.git
cd debtoarch
./setup.sh
```

---

## 💻 CLI Usage Guide

```bash
# Convert deb package and prompt to install with paru/yay:
debtoarch application.deb

# Convert and automatically install without prompting (-i):
debtoarch -i application.deb

# Convert package only without installing (-n):
debtoarch -n application.deb

# Save output package to custom destination directory:
debtoarch -n ~/Downloads/app.deb ~/packages/

# Run comprehensive 10-case automated test suite:
./tests/run_tests.sh
```

### Options Reference

| Option | Flag | Description |
| :--- | :--- | :--- |
| `--install` | `-i` | Automatically run `paru -U` (or `yay -U`) upon successful build |
| `--no-install` | `-n` | Build Arch package only; bypass installation prompt |
| `--force` | `-f` | Force overwrite of pre-existing output package files |
| `--no-verify` | | Skip post-conversion runtime compatibility verification |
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

## 🏷️ SEO & Search Keywords

`deb to arch`, `convert deb to arch linux`, `convert debian package to arch pacman`, `debtap alternative`, `fast debtap replacement`, `install deb on arch linux`, `convert deb to pkg.tar.zst`, `modern debtap rust`, `paru deb`, `yay deb`, `deb2arch`, `dpkg to pacman`, `debian to arch package converter`.

---

## 📄 License

MIT License © [mudoker](https://github.com/mudoker)
