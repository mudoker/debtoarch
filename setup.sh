#!/usr/bin/env bash
set -eo pipefail

# debtoarch installer & environment setup script

BOLD='\033[1m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

echo -e "${BOLD}${BLUE}==========================================${NC}"
echo -e "${BOLD}       debtoarch Setup & Installer        ${NC}"
echo -e "${BOLD}${BLUE}==========================================${NC}\n"

# 1. Detect AUR Helper / Package Manager
if command -v paru &>/dev/null; then
    PKG_MGR="paru"
elif command -v yay &>/dev/null; then
    PKG_MGR="yay"
else
    PKG_MGR="sudo pacman"
fi

echo -e "${BLUE}==>${NC} ${BOLD}Detected package manager: ${PKG_MGR}${NC}"

# 2. Required & Helpful System Packages
REQUIRED_PACKAGES=(
    "base-devel"  # Provides makepkg, fakeroot, gcc, patch, make
    "binutils"    # Provides readelf, objdump, ar
    "tar"         # GNU tar & bsdtar
    "file"        # ELF and file format detection
    "rust"        # Rust compiler
    "cargo"       # Rust package manager
)

MISSING_PACKAGES=()
for pkg in "${REQUIRED_PACKAGES[@]}"; do
    if ! pacman -Qi "$pkg" &>/dev/null; then
        MISSING_PACKAGES+=("$pkg")
    fi
done

if [ ${#MISSING_PACKAGES[@]} -gt 0 ]; then
    echo -e "${YELLOW}==>${NC} ${BOLD}Installing prerequisite packages: ${MISSING_PACKAGES[*]}${NC}"
    $PKG_MGR -S --needed --noconfirm "${MISSING_PACKAGES[@]}"
else
    echo -e "${GREEN}==>${NC} All prerequisite system packages are already installed."
fi

# 3. Build debtoarch release binary
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
echo -e "${BLUE}==>${NC} ${BOLD}Building optimized release binary with cargo...${NC}"
cd "$SCRIPT_DIR"
cargo build --release

# 4. Install binary to ~/.local/bin
INSTALL_DIR="$HOME/.local/bin"
mkdir -p "$INSTALL_DIR"
echo -e "${BLUE}==>${NC} ${BOLD}Installing binary to ${INSTALL_DIR}/debtoarch...${NC}"
cp -f "$SCRIPT_DIR/target/release/debtoarch" "$INSTALL_DIR/debtoarch"
chmod +x "$INSTALL_DIR/debtoarch"

# 5. Verify installation
echo -e "\n${GREEN}==========================================${NC}"
echo -e "${GREEN}==>${BOLD} debtoarch successfully installed!${NC}"
echo -e "${GREEN}==========================================${NC}\n"

"$INSTALL_DIR/debtoarch" --version
echo -e "Location: ${INSTALL_DIR}/debtoarch"
echo -e "\nRun ${BOLD}debtoarch --help${NC} to view usage instructions."
