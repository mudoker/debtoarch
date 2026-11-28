# debtoarch 📦⚡

> High-performance Debian (`.deb`) to native Arch Linux (`.pkg.tar.zst`) converter & auto-remediation engine, written in Rust.

---

## 🏗️ Architecture & Pipeline

```mermaid
flowchart TD
    A["📦 Input .deb Package"] --> B["⚡ debtoarch Engine (Rust)"]
    
    subgraph S1 ["1. Inspection & Extraction"]
        B --> C1["bsdtar unpacks control & data archives"]
        C1 --> C2["Parse control metadata & conffiles"]
        C1 --> C3["readelf -d inspects ELF DT_NEEDED headers"]
    end
    
    subgraph S2 ["2. Automated Remediation Engine"]
        C2 & C3 --> R1["🌐 Multiarch: *-linux-gnu -> /usr/lib"]
        C2 & C3 --> R2["🛡️ Conffiles: Deb configs -> backup=() array"]
        C2 & C3 --> R3["📜 Maintainers: postinst/preinst -> .install hooks"]
        C2 & C3 --> R4["🔍 Bundled Libs: Exclude internal .so files"]
        C2 & C3 --> R5["🚫 Conflict Sanitizer: Quarantine bad gnutls/nghttp2"]
        C2 & C3 --> R6["🔒 SUID Fix: chmod 4755 chrome-sandbox"]
        C2 & C3 --> R7["🖥️ Wayland: Ozone flags & Qt 5 XCB fallback"]
        C2 & C3 --> R8["📂 Paths: /usr/local -> /opt, sbin -> bin"]
    end

    subgraph S3 ["3. Packaging & Installation"]
        R1 & R2 & R3 & R4 & R5 & R6 & R7 & R8 --> P1["Generate PKGBUILD & Smart Launcher"]
        P1 --> P2["makepkg compiles .pkg.tar.zst"]
        P2 --> P3["🚀 paru -U / yay -U direct installation"]
    end
```

---

## ⚡ 1-Minute Quick Start

Run the automated setup script to install prerequisites and compile the native Rust binary:

```bash
git clone https://github.com/mudoker/debtoarch.git
cd debtoarch
./setup.sh
```

---

## 📊 Feature Comparison: `debtoarch` vs. `debtap`

| Capability | `debtap` (AUR) | `debtoarch` (Rust) |
| :--- | :---: | :---: |
| **Engine** | 3,500 lines Bash | **Compiled Native Rust** ⚡ |
| **External Database** | 50–100MB sync (`debtap -u`) | **Zero setup required** ✅ |
| **Execution Time** | 30s – 2min (slow forks) | **< 2 seconds** 🚀 |
| **Interactive Prompts** | Multiple questions | **Non-interactive / 1-click** 🤖 |
| **Bundled Library Isolation** | ❌ False missing dependencies | ✅ **Isolates & excludes internal `.so`** |
| **Config Protection (`backup=`)**| ⚠️ Partial | ✅ **Full `conffiles` translation** |
| **Maintainer Scripts** | ⚠️ Fragile sed replacements | ✅ **Cleans debhelper $\to$ Arch `.install`** |
| **Wayland / XWayland Tuning** | ❌ None | ✅ **Ozone flags & Qt XCB fallback** |
| **SUID Sandbox Permission** | ❌ None (`4755` crashes) | ✅ **Auto `chmod 4755` on sandbox** |
| **Direct Helper Integration** | ❌ Manual `pacman -U` only | ✅ **Direct `paru` / `yay` support** |

---

## 🛠️ Auto-Remediation Matrix

| Remediation | Problem Solved |
| :--- | :--- |
| **Multiarch Flattening** | Resolves `usr/lib/x86_64-linux-gnu/` into Arch `/usr/lib/`. |
| **Conffiles Protection** | Maps Debian config files to Arch `backup=(...)` to prevent overwriting user config. |
| **Library Conflict Removal** | Quarantines outdated bundled `libgnutls` and `libnghttp2` to avoid `curl` symbol crashes. |
| **Wayland Optimization** | Configures `--ozone-platform-hint=auto` for Electron; forces `xcb` for Qt apps missing Wayland plugins. |
| **Sandbox Fix** | Restores `chmod 4755` on `chrome-sandbox` binaries to avoid startup aborts. |
| **Filesystem Alignment** | Relocates `/usr/local/` bundles to `/opt/` and legacy `/sbin` / `/usr/games` to `/usr/bin/`. |

---

## 💻 CLI Usage & Examples

```bash
# Convert and prompt to install with paru:
debtoarch package.deb

# Convert and immediately install (-i):
debtoarch -i package.deb

# Build package only, save to custom destination directory:
debtoarch -n ~/Downloads/package.deb ~/packages
```

### Options Reference

| Flag | Long Flag | Description |
| :--- | :--- | :--- |
| `-i` | `--install` | Automatically install the built package via `paru` (or `yay`) |
| `-n` | `--no-install` | Build package only; do not prompt to install |
| `-f` | `--force` | Force rebuild and overwrite existing package |
| `-v` | `--version` | Display version information |
| `-h` | `--help` | Display usage and help message |

---

## 📦 Required System Packages

The `setup.sh` script installs these automatically:

| Package | Purpose |
| :--- | :--- |
| `base-devel` | Core packaging toolchain (`makepkg`, `fakeroot`, `gcc`, `make`, `patch`) |
| `binutils` | Binary inspection utilities (`readelf`, `objdump`, `ar`) |
| `tar` | Archive manipulation (`bsdtar`, `tar`) |
| `file` | MIME & ELF file format detection |
| `rust` & `cargo` | Compiler for building `debtoarch` native binary |

---

## 📄 License

MIT © [mudoker](https://github.com/mudoker)
