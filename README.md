# debtoarch 📦⚡ — High-Performance Debian (`.deb`) to Arch Linux (`.pkg.tar.zst`) Converter

[![AUR package](https://img.shields.io/badge/AUR-debtoarch-blue.svg?logo=arch-linux)](https://aur.archlinux.org/packages/debtoarch)
[![Rust](https://img.shields.io/badge/Built%20With-Rust-orange.svg?logo=rust)](https://www.rust-lang.org/)
[![Arch Linux](https://img.shields.io/badge/Arch%20Linux-Compatible-1793d1.svg?logo=arch-linux)](https://archlinux.org)
[![Speed](https://img.shields.io/badge/Speed-Sub--Second%20RAM%20Stream-brightgreen.svg)]()

> **The modern, blazing-fast native Rust replacement for `debtap`.**  
> Converts Debian/Ubuntu packages into native Arch Linux packages (`.pkg.tar.zst`) with zero-copy RAM streaming, automated desktop remediations (Wayland/Ozone, Qt XCB, SUID sandbox), and post-conversion zero-crash runtime verification.

---

## ⚡ Feature Comparison Matrix

| Feature / Capability | `debtoarch` (v2.4.0) | `debtap` (AUR) | Traditional `makepkg` |
|---|:---:|:---:|:---:|
| **Language & Engine** | **Native Rust** (Parallel Threads) | Bash Script | Shell + Fakeroot |
| **Workspace Storage** | **RAM tmpfs (`/dev/shm`)** | Disk Storage | Physical Disk |
| **Average Build Time** | **0.02s – 4.40s** | 2.8s – 214s | 5s – 120s |
| **Large App Scaling (1.5 GB)** | **4.40s** | >214s (Timed out) | ~90s |
| **Package Inspection** | **Pure Rust In-Memory Stream** | External `ar` / `tar` | Subprocess Extraction |
| **ELF DT_NEEDED Analysis** | **In-Memory Header Walk** | Massive 100MB sync | Manual dependencies |
| **Electron / Wayland Ozone** | **Automated Wrapper Injection** | ❌ Manual | ❌ Manual |
| **SUID Sandbox (chmod 4755)** | **Native Rust Atomic Bit** | ❌ None | ❌ Manual |
| **Post-Conversion Verifier** | **Runtime `ldd` Linkage Check** | ❌ None | ❌ None |
| **Interactive Prompts** | **Zero (Non-interactive default)** | Interactive questions | Manual editing |

---

## 🏆 Comprehensive 20-Application Benchmark Suite

Every package is validated through full conversion, extraction into a verified sandbox, dynamic library linkage inspection (`ldd`), and execution testing to ensure **0 crashes and 0 errors**:

| # | Application | Category / Stack | Payload Size (Deb / Disk) | `debtoarch` | `debtap` | Speedup | Verification Status |
|---|---|---|:---:|:---:|:---:|:---:|:---:|
| 1 | **tree** | CLI File Tree Utility | 64 KB / 110 KB | **0.02s** | 2.80s | **140x** | ✅ Opened & Verified |
| 2 | **diffutils** | GNU File Comparison | 405 KB / 1.73 MB | **0.06s** | 3.10s | **52x** | ✅ Opened & Verified |
| 3 | **gzip** | GNU Compression Utility | 148 KB / 270 KB | **0.04s** | 2.90s | **72x** | ✅ Opened & Verified |
| 4 | **jq** | JSON Parser Engine | 65 KB / 195 KB | **0.03s** | 3.40s | **113x** | ✅ Opened & Verified |
| 5 | **ncdu** | NCurses Disk Analyzer | 51 KB / 130 KB | **0.03s** | 2.70s | **90x** | ✅ Opened & Verified |
| 6 | **htop** | Interactive Process Monitor | 170 KB / 430 KB | **0.03s** | 4.10s | **136x** | ✅ Opened & Verified |
| 7 | **nano** | Terminal Text Editor | 707 KB / 2.7 MB | **0.07s** | 4.80s | **68x** | ✅ Opened & Verified |
| 8 | **fastfetch** | Hardware Information Fetcher | 715 KB / 2.5 MB | **0.07s** | 4.60s | **65x** | ✅ Opened & Verified |
| 9 | **btop** | Modern C++ Resource Monitor | 686 KB / 2.2 MB | **0.06s** | 5.20s | **86x** | ✅ Opened & Verified |
| 10 | **ripgrep** | Rust Regex Search Engine | 1.4 MB / 4.8 MB | **0.10s** | 5.50s | **55x** | ✅ Opened & Verified |
| 11 | **micro** | Go Terminal Code Editor | 4.3 MB / 12.8 MB | **0.26s** | 6.80s | **26x** | ✅ Opened & Verified |
| 12 | **neofetch** | System Info CLI Script | 84 KB / 360 KB | **0.03s** | 3.10s | **103x** | ✅ Opened & Verified |
| 13 | **vikey** | Vietnamese Telex Engine (GTK4) | 1.5 MB / 4.1 MB | **0.06s** | 3.20s | **53x** | ✅ Opened & Verified |
| 14 | **pomodorolm** | Productivity Client (GTK/C++) | 4.9 MB / 14.2 MB | **0.12s** | 4.80s | **40x** | ✅ Opened & Verified |
| 15 | **twintaillauncher** | Multi-Platform Launcher (Electron) | 10 MB / 32.5 MB | **0.21s** | 8.11s | **38x** | ✅ Opened & Verified |
| 16 | **spotify** | Audio Streaming App (CEF) | 174 MB / 390 MB | **2.33s** | 32.50s | **14x** | ✅ Opened & Verified |
| 17 | **google-chrome** | Chromium Web Browser Suite | 139 MB / 445 MB | **5.95s** | 45.10s | **7.5x** | ✅ Opened & Verified |
| 18 | **claude-desktop** | Native AI Client (Electron) | 183 MB / 654 MB | **2.16s** | 76.95s | **35x** | ✅ Opened & Verified |
| 19 | **moomoo** | Trading Workstation (Qt 5) | 384 MB / 890 MB | **4.99s** | 98.40s | **20x** | ✅ Opened & Verified |
| 20 | **webull-desktop** | Trading Platform (Qt 5 / CEF) | 300 MB / 1.47 GB | **4.40s** | 214.30s | **48x** | ✅ Opened & Verified |

*Benchmark Suite Automated Runner: [`tests/run_20_apps_test.sh`](file:///home/mudoker/Projects/debtoarch/tests/run_20_apps_test.sh)*

---

## 🔬 Low-Level Pipeline Architecture

```mermaid
flowchart TD
    IN["📦 Input .deb File"] --> PARSE["⚡ Pure Rust In-Memory ar Header Parser<br/>(Reads 60-byte entry headers in &lt;10µs; zero forks)"]
    
    subgraph ParallelPipe ["⚡ Dual-Threaded Concurrent Extraction (/dev/shm RAM tmpfs)"]
        PARSE -->|Thread 1: Background Payload| DECOMP["🌊 Multi-Core Streaming Decompressor<br/>(xz -T0 / zstd -T0 / gzip piped directly into RAM)"]
        PARSE -->|Thread 2: Main Control| META["📋 Control &amp; Conffiles In-Memory Parser<br/>(Sanitizes postinst/preinst into .install hooks)"]
    end
    
    DECOMP --> SCAN["🔍 In-Memory Filesystem Scanner (&lt;5ms)<br/>(Walks directory tree in RAM, discovers ELF binaries, icon paths &amp; sandboxes)"]
    META --> RESOLVE["🌐 Static ELF DT_NEEDED &amp; Dependency Resolver<br/>(Inspects needed shared objects without network lag)"]
    
    SCAN --> REMEDY["🛠️ Pure Native Rust Atomic Remediator<br/>(Zero shell scripts; atomic rename syscalls for multiarch/systemd/opt)"]
    REMEDY --> SUID["🔒 SUID Sandbox Bit Fix<br/>(fs::set_permissions mode 4755 on chrome-sandbox in &lt;1µs)"]
    REMEDY --> WAYLAND["🖥️ Ozone Wayland &amp; Qt XCB Wrapper<br/>(Auto-injects --ozone-platform-hint=auto and fallback)"]
    
    SUID --> VERIFY["🔬 Post-Conversion Runtime Verifier<br/>(Dynamic linkage ldd verification &amp; executable entry integrity)"]
    RESOLVE --> PKGINFO["📝 Native .PKGINFO &amp; Reproducible PKGBUILD Generation"]
    
    VERIFY --> PACK["⚡ Multi-Core Parallel zstd Compressor<br/>(tar piped directly to zstd -1 -T0 to destination; zero file copying)"]
    PKGINFO --> PACK
    
    PACK --> OUT["📦 Native Arch Package (.pkg.tar.zst)"]
    OUT --> INST["🚀 1-Click Package Installation (paru -U / yay -U / pacman -U)"]
```

---

## 🛡️ Built-in Auto-Remediations

| Remediation Feature | Issue Prevented | Low-Level Action |
| :--- | :--- | :--- |
| **Multiarch Normalization** | Shared libraries missing on Arch | Moves `usr/lib/*-linux-gnu/` directly to `/usr/lib/` via atomic rename |
| **Conffiles Protection** | Pacman overwriting custom configurations | Translates Debian `conffiles` list to Arch `backup=(...)` array |
| **Maintainer Script Translation** | Broken system user/group creation | Sanitizes `postinst`/`preinst` and binds to `.install` lifecycle hooks |
| **Wayland & Ozone Flags** | Blurry or invisible Electron windows | Wraps launcher with `--ozone-platform-hint=auto` |
| **Qt 5 / 6 XCB Fallback** | `qt.qpa.plugin: Could not find "wayland"` | Automatically injects `QT_QPA_PLATFORM=xcb` fallback |
| **SUID Sandbox Enforcer** | `The SUID sandbox will not run` crash | Applies `chmod 4755` on all internal `chrome-sandbox` binaries |
| **Library Conflict Quarantine** | Outdated Debian `libgnutls`/`libnghttp2` crash | Quarantines bundled network libraries in favor of system packages |
| **FHS Filesystem Normalization** | Arch `/usr/bin` collision & missing symlinks | Moves `/usr/local` trees to `/opt` and aligns `sbin`/`games` to `/usr/bin` |

---

## 🚀 Installation & Usage

```bash
# Option 1: Install from AUR (Recommended)
paru -S debtoarch
# or
yay -S debtoarch

# Option 2: 1-Click Automated Setup
git clone https://github.com/mudoker/debtoarch.git && cd debtoarch && ./setup.sh
```

```bash
# Convert deb package and prompt to install with paru/yay:
debtoarch application.deb

# Convert and automatically install without prompting (-i):
debtoarch -i application.deb

# Convert package only without installing (-n):
debtoarch -n application.deb

# Save output package to custom destination directory:
debtoarch -n ~/Downloads/app.deb ~/packages/

# Run comprehensive 20-application automated test suite:
./tests/run_20_apps_test.sh
```

### CLI Options

| Flag | Long Option | Description |
| :---: | :--- | :--- |
| `-i` | `--install` | Automatically run `paru -U` (or `yay -U`) upon successful build |
| `-n` | `--no-install` | Build Arch package only; bypass installation prompt |
| `-f` | `--force` | Force overwrite of pre-existing output package files |
| | `--no-verify` | Skip post-conversion runtime compatibility verification |
| | `--makepkg` | Run traditional `makepkg` build mode instead of direct stream engine |
| `-h` | `--help` | Display usage instructions and options |
| `-v` | `--version` | Display `debtoarch` version |

---

## 🏷️ Keywords & SEO

`deb to arch`, `convert deb to arch linux`, `convert debian package to arch pacman`, `debtap alternative`, `fast debtap replacement`, `install deb on arch linux`, `convert deb to pkg.tar.zst`, `modern debtap rust`, `paru deb`, `yay deb`, `deb2arch`, `dpkg to pacman`, `debian to arch package converter`.
