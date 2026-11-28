# debtoarch 📦⚡

> A modern, zero-database Debian (`.deb`) to Arch Linux (`.pkg.tar.zst`) package converter and auto-remediator.

`debtoarch` takes the best concepts from `debtap` (ELF soname dependency inspection, permission fixes, licensing discovery) and modernizes them with **zero database setup**, **automatic remediation of Debian/Arch mismatches**, **Wayland/XWayland display fixes**, and **direct integration with `paru` / `yay`**.

---

## ✨ Features

- **⚡ Zero Setup**: Unlike `debtap` which requires syncing 50–100MB databases (`debtap -u`), `debtoarch` works out of the box using native C tools (`bsdtar`, `readelf`, `makepkg`).
- **🔍 Deep ELF Soname Inspection**: Reads `DT_NEEDED` records in binaries to dynamically detect real Arch package dependencies (`glibc`, `nss`, `alsa-lib`, `libglvnd`, etc.).
- **🛡️ Bundled Library Isolation**: Detects libraries bundled inside the `.deb` and excludes them from the required system dependencies, preventing false-positive dependency failures (e.g. unmaintained AUR packages).
- **🛠️ Automated Remediation**:
  - **Multiarch Flattening**: Normalizes Debian `*-linux-gnu*` directory structures directly into standard Arch `/usr/lib/`.
  - **Filesystem Normalization**: Moves non-standard `/usr/local/` bundles to `/opt/` and legacy `sbin`/`games` paths to `/usr/bin/`.
  - **Library Conflict Sanitization**: Automatically quarantines bundled conflicting networking libraries (`libgnutls`, `libnghttp2`, `libbrotli`) to avoid ABI crashes with system `curl` and `glibc`.
  - **Electron SUID Fix**: Automatically detects Chromium/Electron sandboxes and applies `chmod 4755` to prevent startup crashes.
  - **Wayland / XWayland Auto-Tuning**: Auto-configures Ozone Wayland flags for Electron apps, and applies `QT_QPA_PLATFORM=xcb` fallback for Qt 5 apps missing Wayland plugins.
  - **Desktop Integration**: Rewrites `.desktop` `Exec=` lines to point to the normalized `/usr/bin/` wrapper and registers icons.
- **🚀 One-Step Installation**: Auto-detects `paru` (or `yay`) to install built packages immediately with one command.

---

## 📥 Installation

Clone the repository and place the `debtoarch` binary in your `$PATH`:

```bash
git clone https://github.com/mudoker/debtoarch.git
cd debtoarch
chmod +x debtoarch
mkdir -p ~/.local/bin
cp debtoarch ~/.local/bin/
```

Make sure `~/.local/bin` is in your `$PATH` (usually present by default on Arch Linux).

### Dependencies
Ensure the following base tools are installed on your Arch system:
```bash
sudo pacman -S --needed base-devel binutils tar
```
*(Optional: `paru` or `yay` for automatic AUR package installation)*

---

## 🚀 Usage

### 1. Convert and prompt to install
```bash
debtoarch package.deb
```
Unpacks the package, runs auto-remediations, compiles the `.pkg.tar.zst`, and asks if you would like to install it with `paru` / `yay`.

### 2. Convert and immediately install (`-i`)
```bash
debtoarch -i package.deb
```

### 3. Convert only (no install prompt, custom output directory)
```bash
debtoarch -n ~/Downloads/package.deb ~/packages
```

---

## ⚙️ Command-Line Options

```text
Usage:
  debtoarch [options] <deb-file-path> [destination-directory]

Options:
  -i, --install      Automatically install the built package via paru (or yay)
  -n, --no-install   Build package only; do not prompt to install
  -f, --force        Force rebuild and overwrite existing package
  -h, --help         Show this help message
  -v, --version      Display debtoarch version
```

---

## ⚖️ Comparison: `debtoarch` vs. `debtap`

| Feature | `debtoarch` | `debtap` |
| :--- | :--- | :--- |
| **Database Sync** | ⚡ **None** (Instant, uses OS binaries) | ⏳ Requires `debtap -u` (50–100MB sync) |
| **Workflow** | 🤖 **Non-interactive / 1-Command** | ❓ Prompts multiple interactive questions |
| **Bundled Library Isolation** | ✅ **Yes** (Avoids fake dependency errors) | ❌ No |
| **Multiarch Flattening** | ✅ **Automatic** | ⚠️ Partial |
| **Wayland / XWayland Fixes** | ✅ **Automatic** | ❌ No |
| **Electron Sandbox Fix** | ✅ **Automatic (`chmod 4755`)** | ❌ Manual |
| **AUR Helper Integration** | ✅ **Direct `paru` / `yay` support** | ❌ Manual `pacman -U` only |

---

## 📄 License

[MIT](LICENSE) © [mudoker](https://github.com/mudoker)
