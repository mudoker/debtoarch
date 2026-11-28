#!/usr/bin/env bash
# debtoarch Comprehensive 10-Case Test Suite
# Tests small, medium, large, and architectural edge cases across formats.
set -eo pipefail

BOLD='\033[1m'
GREEN='\033[0;32m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
DIM='\033[2m'
NC='\033[0m'

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
DEBTOARCH="${PROJECT_ROOT}/target/release/debtoarch"

if [ ! -x "$DEBTOARCH" ]; then
    echo -e "${YELLOW}Building debtoarch release binary before running test suite...${NC}"
    (cd "$PROJECT_ROOT" && cargo build --release)
fi

TEST_TMP="/tmp/debtoarch-test-suite-$$"
mkdir -p "$TEST_TMP"
trap 'rm -rf "$TEST_TMP"' EXIT

echo -e "\n${BOLD}${BLUE}======================================================================${NC}"
echo -e "${BOLD}       debtoarch Comprehensive 10-Case Automated Test Suite           ${NC}"
echo -e "${BOLD}${BLUE}======================================================================${NC}\n"

RESULTS=()

run_test() {
    local case_num="$1"
    local name="$2"
    local scale="$3"
    local deb_path="$4"
    local extra_checks="$5" # optional validation bash snippet

    local out_dir="${TEST_TMP}/case_${case_num}"
    mkdir -p "$out_dir"

    echo -e "${BLUE}==>${NC} ${BOLD}[Test Case ${case_num}/10]${NC} ${name} (${scale})..."
    
    local start_time
    start_time=$(date +%s%N)

    local status="FAIL"
    local duration="0.00s"
    local pkg_file=""

    if "$DEBTOARCH" -n "$deb_path" "$out_dir" > "${out_dir}/build.log" 2>&1; then
        local end_time
        end_time=$(date +%s%N)
        local elapsed_ms=$(( (end_time - start_time) / 1000000 ))
        duration=$(awk "BEGIN {printf \"%.2fs\", ${elapsed_ms}/1000}")

        pkg_file=$(find "$out_dir" -name "*.pkg.tar.zst" | head -n 1)
        if [ -n "$pkg_file" ] && [ -f "$pkg_file" ]; then
            if pacman -Qip "$pkg_file" > "${out_dir}/pacman_info.log" 2>&1; then
                status="PASS"
                if [ -n "$extra_checks" ]; then
                    if ! eval "$extra_checks" > "${out_dir}/check.log" 2>&1; then
                        status="FAIL (Verification)"
                    fi
                fi
            else
                status="FAIL (Corrupt pacman package)"
            fi
        else
            status="FAIL (No .pkg.tar.zst generated)"
        fi
    else
        status="FAIL (debtoarch error)"
    fi

    if [[ "$status" == "PASS" ]]; then
        echo -e "    ${GREEN}✓ Passed in ${duration}${NC}"
    else
        echo -e "    ${RED}✗ ${status}${NC} (See ${out_dir}/build.log)"
    fi

    RESULTS+=("${case_num}|${name}|${scale}|${status}|${duration}")
}

# -------------------------------------------------------------
# Case 1: pomodorolm (Small, 4.9MB, GTK/C++ Desktop)
# -------------------------------------------------------------
POMO_DEB="/home/mudoker/.cache/yay/pomodorolm-bin/pomodorolm_0.9.3_amd64.deb"
run_test "1" "pomodorolm" "Small (4.9 MB)" "$POMO_DEB"

# -------------------------------------------------------------
# Case 2: vikey (Small, 1.5MB, CLI Utility with Man Page)
# -------------------------------------------------------------
VIKEY_DEB="/home/mudoker/Downloads/vikey_1.0.26_amd64.deb"
run_test "2" "vikey" "Small (1.5 MB)" "$VIKEY_DEB"

# -------------------------------------------------------------
# Case 3: twintaillauncher (Medium, 10MB, Electron Game Launcher)
# -------------------------------------------------------------
TWIN_DEB="/home/mudoker/.cache/yay/twintaillauncher-bin/twintaillauncher-2.5.1-amd64.deb"
run_test "3" "twintaillauncher" "Medium (10 MB)" "$TWIN_DEB"

# -------------------------------------------------------------
# Case 4: spotify (Medium, 174MB, Audio Streaming Desktop Client)
# -------------------------------------------------------------
SPOTIFY_DEB="/home/mudoker/.cache/paru/clone/spotify/spotify-1.3.8.620-g39b276d5d7ac-x86_64.deb"
run_test "4" "spotify" "Medium (174 MB)" "$SPOTIFY_DEB"

# -------------------------------------------------------------
# Case 5: google-chrome-stable (Large, 139MB / 445MB uncompressed)
# -------------------------------------------------------------
CHROME_DEB="/home/mudoker/.cache/yay/google-chrome/google-chrome-stable_156.0.8078.73-1_amd64.deb"
CHROME_CHECK='tar -tf "$pkg_file" | grep -a "chrome-sandbox" >/dev/null'
run_test "5" "google-chrome" "Large (139 MB)" "$CHROME_DEB" "$CHROME_CHECK"

# -------------------------------------------------------------
# Case 6: claude-desktop (Large, 183MB / 650MB uncompressed)
# -------------------------------------------------------------
CLAUDE_DEB="/home/mudoker/.cache/paru/clone/claude-desktop/claude-desktop_6.28899.6_amd64.deb"
CLAUDE_CHECK='tar -tf "$pkg_file" | grep -a "claude-desktop" >/dev/null'
run_test "6" "claude-desktop" "Large (183 MB)" "$CLAUDE_DEB" "$CLAUDE_CHECK"

# -------------------------------------------------------------
# Case 7: moomoo (Large, 384MB, Qt Desktop Application)
# -------------------------------------------------------------
MOOMOO_DEB="/home/mudoker/.cache/yay/moomoo/moomoo-16.23.16808.deb"
run_test "7" "moomoo" "Large (384 MB)" "$MOOMOO_DEB"

# -------------------------------------------------------------
# Case 8: webull-desktop (Extra-Large, 300MB / 1.47GB uncompressed)
# -------------------------------------------------------------
WEBULL_DEB="/home/mudoker/Downloads/Webull Desktop_9.15.1_9100000100_global_x64signed_g5ln9uphay2p.deb"
run_test "8" "webull-desktop" "Extra-Large (1.47 GB)" "$WEBULL_DEB"

# -------------------------------------------------------------
# Case 9: Synthetic Multiarch & Systemd / Udev Normalization
# -------------------------------------------------------------
SYNTH_DIR_9="${TEST_TMP}/synth_multiarch"
mkdir -p "${SYNTH_DIR_9}/build/usr/lib/x86_64-linux-gnu"
mkdir -p "${SYNTH_DIR_9}/build/lib/systemd/system"
mkdir -p "${SYNTH_DIR_9}/build/lib/udev/rules.d"
mkdir -p "${SYNTH_DIR_9}/control"

echo '#!/bin/sh' > "${SYNTH_DIR_9}/build/usr/lib/x86_64-linux-gnu/libmultiarch_sample.so"
echo '[Unit]' > "${SYNTH_DIR_9}/build/lib/systemd/system/test-service.service"
echo 'SUBSYSTEM=="usb"' > "${SYNTH_DIR_9}/build/lib/udev/rules.d/99-test.rules"

cat << 'EOF' > "${SYNTH_DIR_9}/control/control"
Package: multiarch-systemd-test
Version: 1.0.0
Architecture: amd64
Maintainer: test <test@example.com>
Description: Synthetic test for multiarch and systemd/udev normalization
EOF

echo "2.0" > "${SYNTH_DIR_9}/debian-binary"
(cd "${SYNTH_DIR_9}/control" && tar -czf ../control.tar.gz *)
(cd "${SYNTH_DIR_9}/build" && tar -czf ../data.tar.gz *)
SYNTH_DEB_9="${TEST_TMP}/multiarch-systemd-test_1.0.0_amd64.deb"
(cd "${SYNTH_DIR_9}" && ar rcs "$SYNTH_DEB_9" debian-binary control.tar.gz data.tar.gz)

CHECK_9='tar -tf "$pkg_file" | grep -a "usr/lib/libmultiarch_sample.so" >/dev/null && \
         tar -tf "$pkg_file" | grep -a "usr/lib/systemd/system/test-service.service" >/dev/null && \
         tar -tf "$pkg_file" | grep -a "usr/lib/udev/rules.d/99-test.rules" >/dev/null'
run_test "9" "multiarch-systemd-test" "Synthetic (Edge Case)" "$SYNTH_DEB_9" "$CHECK_9"

# -------------------------------------------------------------
# Case 10: Synthetic Conffiles & Maintainer Hooks Translation
# -------------------------------------------------------------
SYNTH_DIR_10="${TEST_TMP}/synth_conffiles"
mkdir -p "${SYNTH_DIR_10}/build/etc/sample-app"
mkdir -p "${SYNTH_DIR_10}/build/usr/bin"
mkdir -p "${SYNTH_DIR_10}/control"

echo 'server_port=8080' > "${SYNTH_DIR_10}/build/etc/sample-app/config.ini"
echo '#!/bin/sh' > "${SYNTH_DIR_10}/build/usr/bin/sample-app"
chmod 755 "${SYNTH_DIR_10}/build/usr/bin/sample-app"

cat << 'EOF' > "${SYNTH_DIR_10}/control/control"
Package: conffiles-hooks-test
Version: 2.1.0
Architecture: amd64
Maintainer: test <test@example.com>
Description: Synthetic test for conffiles protection and maintainer script hooks
EOF

echo "/etc/sample-app/config.ini" > "${SYNTH_DIR_10}/control/conffiles"

cat << 'EOF' > "${SYNTH_DIR_10}/control/postinst"
#!/bin/sh
echo "Sample app postinst executed"
EOF

cat << 'EOF' > "${SYNTH_DIR_10}/control/prerm"
#!/bin/sh
echo "Sample app prerm executed"
EOF

echo "2.0" > "${SYNTH_DIR_10}/debian-binary"
(cd "${SYNTH_DIR_10}/control" && tar -czf ../control.tar.gz *)
(cd "${SYNTH_DIR_10}/build" && tar -czf ../data.tar.gz *)
SYNTH_DEB_10="${TEST_TMP}/conffiles-hooks-test_2.1.0_amd64.deb"
(cd "${SYNTH_DIR_10}" && ar rcs "$SYNTH_DEB_10" debian-binary control.tar.gz data.tar.gz)

CHECK_10='tar -xOf "$pkg_file" .PKGINFO | grep -a "backup = etc/sample-app/config.ini" >/dev/null && \
          tar -tf "$pkg_file" | grep -a "\.INSTALL" >/dev/null'
run_test "10" "conffiles-hooks-test" "Synthetic (Edge Case)" "$SYNTH_DEB_10" "$CHECK_10"

# -------------------------------------------------------------
# Final Summary Table
# -------------------------------------------------------------
echo -e "\n${BOLD}${BLUE}======================================================================${NC}"
echo -e "${BOLD}                       Test Suite Results Summary                     ${NC}"
echo -e "${BOLD}${BLUE}======================================================================${NC}"
printf "%-4s | %-26s | %-22s | %-12s | %-8s\n" "#" "Test Case" "Scale / Category" "Result" "Runtime"
echo "----------------------------------------------------------------------"

TOTAL_PASS=0
for res in "${RESULTS[@]}"; do
    IFS="|" read -r c_num c_name c_scale c_status c_dur <<< "$res"
    if [[ "$c_status" == "PASS" ]]; then
        TOTAL_PASS=$((TOTAL_PASS + 1))
        printf "%-4s | %-26s | %-22s | ${GREEN}%-12s${NC} | %-8s\n" "$c_num" "$c_name" "$c_scale" "$c_status" "$c_dur"
    else
        printf "%-4s | %-26s | %-22s | ${RED}%-12s${NC} | %-8s\n" "$c_num" "$c_name" "$c_scale" "$c_status" "$c_dur"
    fi
done

echo -e "\n${BOLD}Total Passed: ${TOTAL_PASS}/10${NC}\n"

if [ "$TOTAL_PASS" -eq 10 ]; then
    echo -e "${GREEN}${BOLD}✓ ALL 10 TESTS PASSED SUCCESSFULLY!${NC}\n"
    exit 0
else
    echo -e "${RED}${BOLD}✗ SOME TESTS FAILED.${NC}\n"
    exit 1
fi
