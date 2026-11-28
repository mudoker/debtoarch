#!/usr/bin/env bash
# debtoarch automated cross-machine setup & environment installer
set -eo pipefail

BOLD='\033[1m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
DIM='\033[2m'
NC='\033[0m'

echo -e "${BOLD}${BLUE}====================================================${NC}"
echo -e "${BOLD}         debtoarch System Setup & Installer         ${NC}"
echo -e "${BOLD}${BLUE}====================================================${NC}\n"

# 1. Environment & Architecture Verification
echo -e "${BLUE}==>${NC} ${BOLD}Checking system compatibility...${NC}"
OS_TYPE="$(uname -s)"
ARCH_TYPE="$(uname -m)"

if [[ "$OS_TYPE" != "Linux" ]]; then
    echo -e "${RED}Error: debtoarch only supports Linux. Detected: ${OS_TYPE}${NC}" >&2
    exit 1
fi

if [[ "$ARCH_TYPE" != "x86_64" ]]; then
    echo -e "${YELLOW}Warning: debtoarch is optimized for x86_64 architecture. Detected: ${ARCH_TYPE}${NC}"
fi

# Detect Arch-based distribution
IS_ARCH=false
if [ -f /etc/arch-release ]; then
    IS_ARCH=true
elif [ -f /etc/os-release ]; then
    if grep -qE 'ID(_LIKE)?=.*(arch|manjaro|endeavouros|garuda|cachyos|artix|steamos)' /etc/os-release; then
        IS_ARCH=true
    fi
fi

if [ "$IS_ARCH" = true ]; then
    echo -e "  ${GREEN}✓${NC} Detected Arch Linux / Arch-based environment (${ARCH_TYPE})"
else
    echo -e "  ${YELLOW}!${NC} Notice: System does not appear to be Arch-based. debtoarch targets .pkg.tar.zst packages."
fi

# 2. Package Manager & Toolchain Detection
echo -e "\n${BLUE}==>${NC} ${BOLD}Checking package manager & prerequisites...${NC}"
if command -v paru &>/dev/null; then
    PKG_MGR="paru"
elif command -v yay &>/dev/null; then
    PKG_MGR="yay"
elif command -v pacman &>/dev/null; then
    if [ "$EUID" -eq 0 ]; then
        PKG_MGR="pacman"
    else
        PKG_MGR="sudo pacman"
    fi
else
    PKG_MGR=""
fi

# Detect existing Rust toolchain (handles rustup or package manager)
HAS_RUST=false
if command -v rustc &>/dev/null && command -v cargo &>/dev/null; then
    HAS_RUST=true
fi

REQUIRED_PACKAGES=(
    "base-devel"  # Core build toolchain: makepkg, fakeroot, patch, make, gcc
    "binutils"    # Binary inspection: readelf, ar, objdump
    "tar"         # Standard tar & bsdtar
    "file"        # File MIME and ELF classification
    "xz"          # Multi-core xz decompressor (xz -T0)
    "zstd"        # Fast multi-core zstandard compression
)

if [ "$HAS_RUST" = false ]; then
    REQUIRED_PACKAGES+=("rust" "cargo")
fi

MISSING_PACKAGES=()
if [ -n "$PKG_MGR" ]; then
    for pkg in "${REQUIRED_PACKAGES[@]}"; do
        if ! pacman -Qi "$pkg" &>/dev/null && ! pacman -Qg "$pkg" &>/dev/null; then
            MISSING_PACKAGES+=("$pkg")
        fi
    done

    if [ ${#MISSING_PACKAGES[@]} -gt 0 ]; then
        echo -e "${YELLOW}==>${NC} ${BOLD}Installing missing system prerequisites: ${MISSING_PACKAGES[*]}${NC}"
        $PKG_MGR -S --needed --noconfirm "${MISSING_PACKAGES[@]}"
    else
        echo -e "  ${GREEN}✓${NC} All system prerequisites are satisfied (${REQUIRED_PACKAGES[*]})"
    fi
else
    echo -e "${YELLOW}Notice: pacman not found. Please ensure the following utilities are installed:${NC}"
    echo -e "  ${REQUIRED_PACKAGES[*]}"
fi

# Verify cargo and rustc
if ! command -v cargo &>/dev/null; then
    echo -e "${RED}Error: cargo was not found. Please install the Rust toolchain.${NC}" >&2
    exit 1
fi
echo -e "  ${GREEN}✓${NC} Rust toolchain active: $(rustc --version) / $(cargo --version)"

# 3. Compile Optimized Release Binary
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
echo -e "\n${BLUE}==>${NC} ${BOLD}Compiling debtoarch native release binary...${NC}"
cd "$SCRIPT_DIR"
cargo build --release

# 4. Target Installation Path
TARGET_BIN=""
if [[ "$*" == *"--global"* ]] || [ "$EUID" -eq 0 ]; then
    TARGET_DIR="/usr/local/bin"
    if [ "$EUID" -ne 0 ]; then
        SUDO_PREFIX="sudo"
    else
        SUDO_PREFIX=""
    fi
    TARGET_BIN="${TARGET_DIR}/debtoarch"
    echo -e "${BLUE}==>${NC} ${BOLD}Installing globally to ${TARGET_BIN}...${NC}"
    $SUDO_PREFIX mkdir -p "$TARGET_DIR"
    $SUDO_PREFIX cp -f "$SCRIPT_DIR/target/release/debtoarch" "$TARGET_BIN"
    $SUDO_PREFIX chmod 755 "$TARGET_BIN"
else
    TARGET_DIR="$HOME/.local/bin"
    TARGET_BIN="${TARGET_DIR}/debtoarch"
    echo -e "${BLUE}==>${NC} ${BOLD}Installing user binary to ${TARGET_BIN}...${NC}"
    mkdir -p "$TARGET_DIR"
    cp -f "$SCRIPT_DIR/target/release/debtoarch" "$TARGET_BIN"
    chmod 755 "$TARGET_BIN"

    # Verify and configure PATH
    if [[ ":$PATH:" != *":$TARGET_DIR:"* ]]; then
        if [ -f "$HOME/.bashrc" ] && ! grep -q '\.local/bin' "$HOME/.bashrc"; then
            echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.bashrc"
            echo -e "  ${GREEN}✓${NC} Automatically configured ~/.bashrc with ${TARGET_DIR}"
        fi
        if [ -f "$HOME/.zshrc" ] && ! grep -q '\.local/bin' "$HOME/.zshrc"; then
            echo 'export PATH="$HOME/.local/bin:$PATH"' >> "$HOME/.zshrc"
            echo -e "  ${GREEN}✓${NC} Automatically configured ~/.zshrc with ${TARGET_DIR}"
        fi
        export PATH="$TARGET_DIR:$PATH"
    fi
fi

# 5. Scratch Cache Directory
CACHE_DIR="${HOME}/.cache/debtoarch"
mkdir -p "$CACHE_DIR"

# 6. Self-Verification Smoke Test
echo -e "${BLUE}==>${NC} ${BOLD}Performing verification smoke test...${NC}"
"$TARGET_BIN" --version
echo -e "  ${GREEN}✓${NC} Binary is executable and responsive."

echo -e "\n${GREEN}====================================================${NC}"
echo -e "${GREEN}==>${BOLD} debtoarch is ready for high-speed conversion!${NC}"
echo -e "${GREEN}====================================================${NC}\n"
echo -e "Binary Path: ${BOLD}${TARGET_BIN}${NC}"
echo -e "Try it now:  ${CYAN}debtoarch <package.deb>${NC}"
echo -e "Help menu:   ${CYAN}debtoarch --help${NC}\n"
