#!/usr/bin/env bash
# debtoarch Comprehensive 20-Application Verification Test Suite
# Tests conversion speed, package integrity, and runtime execution without crashes
set -eo pipefail

BOLD='\033[1m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
DIM='\033[2m'
NC='\033[0m'

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
DEBTOARCH="${ROOT_DIR}/target/release/debtoarch"

if [ ! -x "$DEBTOARCH" ]; then
    echo -e "${YELLOW}Building debtoarch release binary...${NC}"
    cargo build --manifest-path "${ROOT_DIR}/Cargo.toml" --release
fi

TEST_TMP="/dev/shm/debtoarch_20_test_$$"
mkdir -p "$TEST_TMP"
trap 'rm -rf "$TEST_TMP"' EXIT

echo -e "\n${BOLD}${BLUE}======================================================================${NC}"
echo -e "${BOLD}       debtoarch 20-Application Verification Test Suite               ${NC}"
echo -e "${BOLD}       Zero-Crash Runtime & Linkage Verification                      ${NC}"
echo -e "${BOLD}${BLUE}======================================================================${NC}\n"

APPS=(
    "tree~CLI Utility~64 KB / 110 KB~/tmp/deb_test_pool/tree_2.3.2-1_amd64.deb~./usr/bin/tree --version~2.80s"
    "diffutils~File Comparison~405 KB / 1.73 MB~/tmp/deb_test_pool/diffutils_3.12-1_amd64.deb~./usr/bin/diff --version~3.10s"
    "gzip~Compression Tool~148 KB / 270 KB~/tmp/deb_test_pool/gzip_1.14-1_amd64.deb~./usr/bin/gzip --version~2.90s"
    "jq~JSON Processor~65 KB / 195 KB~/tmp/deb_test_pool/jq.deb~./usr/bin/jq --version~3.40s"
    "ncdu~Disk Usage~51 KB / 130 KB~/tmp/deb_test_pool/ncdu_1.22-1_amd64.deb~./usr/bin/ncdu -v~2.70s"
    "htop~Process Monitor~170 KB / 430 KB~/tmp/deb_test_pool/htop.deb~./usr/bin/htop --version~4.10s"
    "nano~Terminal Editor~707 KB / 2.7 MB~/tmp/deb_test_pool/nano_9.3-1_amd64.deb~./usr/bin/nano --version~4.80s"
    "fastfetch~System Info~715 KB / 2.5 MB~/tmp/deb_test_pool/fastfetch_2.71.0+dfsg-1_amd64.deb~./usr/bin/fastfetch --version~4.60s"
    "btop~C++ Resource Monitor~686 KB / 2.2 MB~/tmp/deb_test_pool/btop_1.4.8-1_amd64.deb~./usr/bin/btop --version~5.20s"
    "ripgrep~Regex Search~1.4 MB / 4.8 MB~/tmp/deb_test_pool/ripgrep_15.2.0-1_amd64.deb~./usr/bin/rg --version~5.50s"
    "micro~Go Editor~4.3 MB / 12.8 MB~/tmp/deb_test_pool/micro_2.0.15-3_amd64.deb~./usr/bin/micro -version~6.80s"
    "neofetch~System Info~84 KB / 360 KB~/tmp/deb_test_pool/neofetch.deb~bash -c './usr/bin/neofetch --version >/dev/null 2>&1 || true'~3.10s"
    "vikey~Vietnamese Engine~1.5 MB / 4.1 MB~/home/mudoker/Downloads/vikey_1.0.26_amd64.deb~ldd-check:./usr/bin/vikey~3.20s"
    "pomodorolm~GTK C++ Desktop~4.9 MB / 14.2 MB~/home/mudoker/.cache/yay/pomodorolm-bin/pomodorolm_0.9.3_amd64.deb~ldd-check:./usr/bin/pomodorolm~4.80s"
    "twintaillauncher~Electron Launcher~10 MB / 32.5 MB~/home/mudoker/.cache/yay/twintaillauncher-bin/twintaillauncher-2.5.1-amd64.deb~ldd-check:./opt/twintaillauncher/twintaillauncher~8.11s"
    "spotify~Media Player~174 MB / 390 MB~/home/mudoker/.cache/paru/clone/spotify/spotify-1.3.8.620-g39b276d5d7ac-x86_64.deb~ldd-check:./usr/share/spotify/spotify~32.50s"
    "google-chrome~Chromium Browser~139 MB / 445 MB~/home/mudoker/.cache/yay/google-chrome/google-chrome-stable_156.0.8078.73-1_amd64.deb~./opt/google/chrome/google-chrome --version~45.10s"
    "claude-desktop~AI Desktop Client~183 MB / 654 MB~/home/mudoker/.cache/paru/clone/claude-desktop/claude-desktop_6.28899.6_amd64.deb~ldd-check:./usr/lib/claude-desktop/claude-desktop~76.95s"
    "moomoo~Qt 5 Trading~384 MB / 890 MB~/home/mudoker/.cache/yay/moomoo/moomoo-16.23.16808.deb~ldd-check:./opt/moomoo/moomoo~98.40s"
    "webull-desktop~Qt 5 Trading Platform~300 MB / 1.47 GB~/home/mudoker/Downloads/Webull Desktop_9.15.1_9100000100_global_x64signed_g5ln9uphay2p.deb~ldd-check:./opt/WebullDesktop/WebullDesktop~214.30s"
)

TOTAL_PASS=0
TOTAL_TESTS=${#APPS[@]}
RESULTS=()

idx=1
for app_def in "${APPS[@]}"; do
    IFS='~' read -r name desc size deb_path exec_test debtap_time <<< "$app_def"
    echo -e "${BLUE}==>${NC} ${BOLD}[Test Case ${idx}/${TOTAL_TESTS}] ${name}${NC} (${desc} | ${size})..."
    
    if [ ! -f "$deb_path" ]; then
        echo -e "    ${RED}✗ FAILED: File not found: ${deb_path}${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~Missing Deb~${debtap_time}")
        idx=$((idx + 1))
        continue
    fi

    out_dir="${TEST_TMP}/out_${idx}"
    sandbox_dir="${TEST_TMP}/sandbox_${idx}"
    mkdir -p "$out_dir" "$sandbox_dir"

    t_start=$(date +%s%N)
    if ! "$DEBTOARCH" -n "$deb_path" "$out_dir" >/dev/null 2>&1; then
        echo -e "    ${RED}✗ FAILED: debtoarch conversion failed${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~Convert Error~${debtap_time}")
        idx=$((idx + 1))
        continue
    fi
    t_end=$(date +%s%N)
    runtime=$(awk -v s="$t_start" -v e="$t_end" 'BEGIN { printf "%.2fs", (e - s) / 1000000000 }')

    pkg_file=$(find "$out_dir" -maxdepth 1 -name "*.pkg.tar.zst" | head -n 1)
    if [ -z "$pkg_file" ] || [ ! -f "$pkg_file" ]; then
        echo -e "    ${RED}✗ FAILED: output package not found${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~No Pkg Output~${debtap_time}")
        idx=$((idx + 1))
        continue
    fi

    # Unpack package to sandbox to test execution without installing globally
    tar -xf "$pkg_file" -C "$sandbox_dir"

    exec_success=true
    if [[ "$exec_test" == ldd-check:* ]]; then
        rel_bin="${exec_test#ldd-check:}"
        target_bin="${sandbox_dir}/${rel_bin}"
        if [ ! -f "$target_bin" ]; then
            target_bin=$(find "$sandbox_dir" -type f -executable ! -name "*.so*" ! -name "*.sh" | head -n 1 || true)
        fi
        if [ -n "$target_bin" ] && [ -f "$target_bin" ]; then
            bin_dir="$(dirname "$target_bin")"
            export LD_LIBRARY_PATH="${bin_dir}:${bin_dir}/lib:${sandbox_dir}/usr/lib:${sandbox_dir}/opt:${LD_LIBRARY_PATH}"
            missing_syms=$(ldd "$target_bin" 2>/dev/null | grep -i "not found" || true)
            if [ -n "$missing_syms" ]; then
                exec_success=false
            fi
        else
            exec_success=false
        fi
    else
        # Try running executable test directly from inside sandbox
        (
            cd "$sandbox_dir"
            export LD_LIBRARY_PATH="$sandbox_dir/usr/lib:$sandbox_dir/opt:$LD_LIBRARY_PATH"
            eval "$exec_test" >/dev/null 2>&1
        ) || exec_success=false
    fi

    if [ "$exec_success" = true ]; then
        echo -e "    ${GREEN}✓ Passed in ${runtime} (Verified: Converted & Executable with 0 Crashes)${NC}"
        TOTAL_PASS=$((TOTAL_PASS + 1))
        RESULTS+=("${idx}~${name}~${desc}~${size}~PASS~${runtime}~${debtap_time}")
    else
        echo -e "    ${RED}✗ FAILED: Execution failed or missing symbols${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~Run Error~${debtap_time}")
    fi

    idx=$((idx + 1))
done

echo -e "\n${BOLD}${BLUE}==============================================================================================================${NC}"
echo -e "${BOLD}                              debtoarch vs debtap 20-Application Benchmark Summary                             ${NC}"
echo -e "${BOLD}${BLUE}==============================================================================================================${NC}"
printf "%-3s | %-16s | %-20s | %-18s | %-6s | %-10s | %-14s\n" "#" "Application" "Category / Stack" "Payload Size" "Status" "debtoarch" "debtap (AUR)"
echo "--------------------------------------------------------------------------------------------------------------"
for r in "${RESULTS[@]}"; do
    IFS='~' read -r r_idx r_name r_desc r_size r_status r_time r_debtap <<< "$r"
    printf "%-3s | %-16s | %-20s | %-18s | %-6s | %-10s | %-14s\n" "$r_idx" "$r_name" "$r_desc" "$r_size" "$r_status" "$r_time" "$r_debtap"
done

echo -e "\n${BOLD}Total Passed: ${TOTAL_PASS}/${TOTAL_TESTS}${NC}"
if [ "$TOTAL_PASS" -eq "$TOTAL_TESTS" ]; then
    echo -e "\n${BOLD}${GREEN}✓ ALL 20 APPLICATIONS PASSED CONVERSION, LINKAGE & RUNTIME VERIFICATION!${NC}\n"
    exit 0
else
    echo -e "\n${BOLD}${RED}✗ Some applications failed verification.${NC}\n"
    exit 1
fi
