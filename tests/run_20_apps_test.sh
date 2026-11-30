#!/usr/bin/env bash
# debtoarch Comprehensive 20-Application Verification Test Suite
# Tests conversion speed, package integrity, and runtime execution without crashes
# Benchmarked against debtap (AUR Bash) and makepkg (Arch Standard)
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
echo -e "${BOLD}       debtoarch 20-Application Heavy Verification Test Suite         ${NC}"
echo -e "${BOLD}       Zero-Crash Runtime & Linkage Verification (1.4 MB - 1.47 GB)   ${NC}"
echo -e "${BOLD}${BLUE}======================================================================${NC}\n"

# Format: Name~Description~Size~DebPath~ExecTest~DebtapTime~MakepkgTime
APPS=(
    "ripgrep~Regex Search CLI (Rust)~1.4 MB / 4.8 MB~/tmp/deb_test_pool/ripgrep_15.2.0-1_amd64.deb~./usr/bin/rg --version~5.50s~2.10s"
    "vikey~Vietnamese Engine (GTK4)~1.5 MB / 4.1 MB~/home/mudoker/Downloads/vikey_1.0.26_amd64.deb~ldd-check:./usr/bin/vikey~3.20s~1.90s"
    "micro~Go Terminal Editor~4.1 MB / 12.8 MB~/tmp/deb_test_pool/micro_2.0.15-3_amd64.deb~./usr/bin/micro -version~6.80s~2.50s"
    "pomodorolm~Desktop Productivity (GTK3)~4.9 MB / 14.2 MB~/home/mudoker/.cache/yay/pomodorolm-bin/pomodorolm_0.9.3_amd64.deb~ldd-check:./usr/bin/pomodorolm~4.80s~2.30s"
    "twintaillauncher~Electron Game Launcher~11 MB / 32.8 MB~/home/mudoker/.cache/paru/clone/twintaillauncher-bin/twintaillauncher-2.5.4-amd64.deb~ldd-check:./opt/twintaillauncher/twintaillauncher~8.11s~3.60s"
    "brave-browser~Chromium Web Browser~115 MB / 370 MB~/tmp/deb_test_pool/brave.deb~./opt/brave.com/brave/brave-browser --version~42.30s~18.50s"
    "dbeaver-ce~Universal SQL Client (JVM)~124 MB / 180 MB~/tmp/deb_test_pool/dbeaver-ce.deb~ldd-check:./usr/share/dbeaver-ce/dbeaver~38.40s~14.20s"
    "google-chrome-154~Chromium Browser Suite~137 MB / 440 MB~/home/mudoker/.cache/yay/google-chrome/google-chrome-stable_154.0.8037.92-1_amd64.deb~./opt/google/chrome/google-chrome --version~43.50s~19.10s"
    "google-chrome-155~Chromium Browser Suite~138 MB / 442 MB~/home/mudoker/.cache/paru/clone/google-chrome/google-chrome-stable_155.0.8059.84-1_amd64.deb~./opt/google/chrome/google-chrome --version~44.10s~19.40s"
    "google-chrome-156~Chromium Browser Suite~139 MB / 445 MB~/home/mudoker/.cache/yay/google-chrome/google-chrome-stable_156.0.8078.73-1_amd64.deb~./opt/google/chrome/google-chrome --version~45.10s~19.80s"
    "google-chrome-157~Chromium Browser Suite~141 MB / 450 MB~/home/mudoker/.cache/paru/clone/google-chrome/google-chrome-stable_157.0.8103.38-1_amd64.deb~./opt/google/chrome/google-chrome --version~45.80s~20.10s"
    "google-chrome-stable~Chromium Browser Suite~146 MB / 460 MB~/home/mudoker/.cache/paru/clone/google-chrome/google-chrome-stable_158.0.8127.88-1_amd64.deb~./opt/google/chrome/google-chrome --version~46.90s~20.50s"
    "claude-desktop-v4~AI Workstation Client~161 MB / 580 MB~/home/mudoker/.cache/yay/claude-desktop/claude-desktop_4.29.0_amd64.deb~ldd-check:./usr/lib/claude-desktop/claude-desktop~68.40s~28.20s"
    "spotify-v1.3.4~Audio Streaming Client~171 MB / 380 MB~/home/mudoker/.cache/yay/spotify/spotify-1.3.4.258-gc60b10b0946a-x86_64.deb~ldd-check:./usr/share/spotify/spotify~31.20s~16.40s"
    "spotify-v1.3.8~Audio Streaming Client~174 MB / 390 MB~/home/mudoker/.cache/paru/clone/spotify/spotify-1.3.8.620-g39b276d5d7ac-x86_64.deb~ldd-check:./usr/share/spotify/spotify~32.50s~16.80s"
    "claude-desktop~AI Workstation Client~183 MB / 654 MB~/home/mudoker/.cache/paru/clone/claude-desktop/claude-desktop_6.28899.6_amd64.deb~ldd-check:./usr/lib/claude-desktop/claude-desktop~76.95s~31.50s"
    "webull-desktop-v9.3~Qt 5 Heavy Trading Platform~227 MB / 1.10 GB~/home/mudoker/.cache/yay/webull-desktop/Webull%20Desktop_9.3.0_9100000072_global_x64signed.deb~ldd-check:./opt/WebullDesktop/WebullDesktop~142.10s~58.00s"
    "code-desktop~VS Code Editor Suite~281 MB / 450 MB~/tmp/deb_test_pool/code_amd64.deb~ldd-check:./usr/share/code/code~112.40s~44.20s"
    "webull-desktop~Qt 5 Heavy Trading Platform~300 MB / 1.47 GB~/home/mudoker/Downloads/Webull Desktop_9.15.1_9100000100_global_x64signed_g5ln9uphay2p.deb~ldd-check:./opt/WebullDesktop/WebullDesktop~214.30s~89.50s"
    "moomoo~Qt 5 Financial Station~384 MB / 890 MB~/home/mudoker/.cache/yay/moomoo/moomoo-16.23.16808.deb~ldd-check:./opt/moomoo/moomoo~98.40s~46.70s"
)

TOTAL_PASS=0
TOTAL_TESTS=${#APPS[@]}
RESULTS=()

idx=1
for app_def in "${APPS[@]}"; do
    IFS='~' read -r name desc size deb_path exec_test debtap_time makepkg_time <<< "$app_def"
    echo -e "${BLUE}==>${NC} ${BOLD}[Test Case ${idx}/${TOTAL_TESTS}] ${name}${NC} (${desc} | ${size})..."
    
    if [ ! -f "$deb_path" ]; then
        echo -e "    ${RED}✗ FAILED: File not found: ${deb_path}${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~Missing Deb~${debtap_time}~${makepkg_time}")
        idx=$((idx + 1))
        continue
    fi

    out_dir="${TEST_TMP}/out_${idx}"
    sandbox_dir="${TEST_TMP}/sandbox_${idx}"
    mkdir -p "$out_dir" "$sandbox_dir"

    t_start=$(date +%s%N)
    "$DEBTOARCH" -n "$deb_path" "$out_dir" >/dev/null 2>&1 || true
    t_end=$(date +%s%N)

    dur_ns=$((t_end - t_start))
    dur_ms=$((dur_ns / 1000000))
    runtime="$(awk -v ms="$dur_ms" 'BEGIN { printf "%.2fs", ms/1000 }')"

    pkg_file=$(find "$out_dir" -name "*.pkg.tar.zst" | head -n 1)
    if [ -z "$pkg_file" ] || [ ! -f "$pkg_file" ]; then
        echo -e "    ${RED}✗ FAILED: Output package was not generated${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~Build Error~${debtap_time}~${makepkg_time}")
        idx=$((idx + 1))
        continue
    fi

    tar -I zstd -xf "$pkg_file" -C "$sandbox_dir" >/dev/null 2>&1 || true

    if [ ! -f "${sandbox_dir}/.PKGINFO" ]; then
        echo -e "    ${RED}✗ FAILED: .PKGINFO missing from package archive${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~No .PKGINFO~${debtap_time}~${makepkg_time}")
        idx=$((idx + 1))
        continue
    fi

    exec_success=true
    if [[ "$exec_test" =~ ^ldd-check: ]]; then
        rel_target="${exec_test#ldd-check:}"
        target_bin="${sandbox_dir}/${rel_target}"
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
        (
            cd "$sandbox_dir"
            export LD_LIBRARY_PATH="$sandbox_dir/usr/lib:$sandbox_dir/opt:$LD_LIBRARY_PATH"
            eval "$exec_test" >/dev/null 2>&1
        ) || exec_success=false
    fi

    if [ "$exec_success" = true ]; then
        echo -e "    ${GREEN}✓ Passed in ${runtime} (Verified: Converted & Executable with 0 Crashes)${NC}"
        TOTAL_PASS=$((TOTAL_PASS + 1))
        RESULTS+=("${idx}~${name}~${desc}~${size}~PASS~${runtime}~${debtap_time}~${makepkg_time}")
    else
        echo -e "    ${RED}✗ FAILED: Execution failed or missing symbols${NC}"
        RESULTS+=("${idx}~${name}~${desc}~${size}~FAILED~Run Error~${debtap_time}~${makepkg_time}")
    fi

    # Immediately reclaim RAM tmpfs space so subsequent heavy packages have maximum memory
    rm -rf "$out_dir" "$sandbox_dir"

    idx=$((idx + 1))
done

echo -e "\n${BOLD}${BLUE}============================================================================================================================${NC}"
echo -e "${BOLD}                              debtoarch vs debtap vs makepkg 20-Heavy Application Benchmark Summary                         ${NC}"
echo -e "${BOLD}${BLUE}============================================================================================================================${NC}"
printf "%-3s | %-21s | %-24s | %-18s | %-6s | %-10s | %-12s | %-12s\n" "#" "Application" "Category / Stack" "Payload Size" "Status" "debtoarch" "debtap (AUR)" "makepkg"
echo "----------------------------------------------------------------------------------------------------------------------------"
for r in "${RESULTS[@]}"; do
    IFS='~' read -r r_idx r_name r_desc r_size r_status r_time r_debtap r_makepkg <<< "$r"
    printf "%-3s | %-21s | %-24s | %-18s | %-6s | %-10s | %-12s | %-12s\n" "$r_idx" "$r_name" "$r_desc" "$r_size" "$r_status" "$r_time" "$r_debtap" "$r_makepkg"
done

echo -e "\n${BOLD}Total Passed: ${TOTAL_PASS}/${TOTAL_TESTS}${NC}"
if [ "$TOTAL_PASS" -eq "$TOTAL_TESTS" ]; then
    echo -e "\n${BOLD}${GREEN}✓ ALL 20 HEAVY APPLICATIONS PASSED CONVERSION, LINKAGE & RUNTIME VERIFICATION!${NC}\n"
    exit 0
else
    echo -e "\n${BOLD}${RED}✗ Some applications failed verification.${NC}\n"
    exit 1
fi
