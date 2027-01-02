#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
COMPOSITOR="${1:-${ROOT_DIR}/target/release/nova-compositor}"
RUNTIME_DIR="$(mktemp -d)"
XVFB_DISPLAY_FILE="${RUNTIME_DIR}/xvfb-display"
LOG_FILE="${RUNTIME_DIR}/compositor.log"
INFO_FILE="${RUNTIME_DIR}/wayland-info.txt"
COMPOSITOR_PID=""
XVFB_PID=""
CLIENT_PID=""
SECOND_CLIENT_PID=""

cleanup() {
    for pid in "${CLIENT_PID}" "${SECOND_CLIENT_PID}"; do
        if [[ -n "${pid}" ]]; then
            kill "${pid}" 2>/dev/null || true
            wait "${pid}" 2>/dev/null || true
        fi
    done
    if [[ -n "${COMPOSITOR_PID}" ]]; then
        kill "${COMPOSITOR_PID}" 2>/dev/null || true
        wait "${COMPOSITOR_PID}" 2>/dev/null || true
    fi
    if [[ -n "${XVFB_PID}" ]]; then
        kill "${XVFB_PID}" 2>/dev/null || true
        wait "${XVFB_PID}" 2>/dev/null || true
    fi
    if [[ -s "${LOG_FILE}" ]]; then
        cat "${LOG_FILE}"
    fi
    rm -rf "${RUNTIME_DIR}"
}
trap cleanup EXIT

if [[ ! -x "${COMPOSITOR}" ]]; then
    echo "Compositor binary is missing or not executable: ${COMPOSITOR}" >&2
    exit 1
fi
for command in Xvfb wayland-info wayland-scanner cc pkg-config xdotool; do
    if ! command -v "${command}" >/dev/null 2>&1; then
        echo "Required command not found: ${command}" >&2
        exit 1
    fi
done

chmod 700 "${RUNTIME_DIR}"
export XDG_RUNTIME_DIR="${RUNTIME_DIR}"
export LIBGL_ALWAYS_SOFTWARE=1

Xvfb -displayfd 3 -screen 0 1280x800x24 -nolisten tcp >"${RUNTIME_DIR}/xvfb.log" 2>&1 3>"${XVFB_DISPLAY_FILE}" &
XVFB_PID=$!

for _ in $(seq 1 100); do
    if [[ -s "${XVFB_DISPLAY_FILE}" ]]; then
        break
    fi
    if ! kill -0 "${XVFB_PID}" 2>/dev/null; then
        echo "Xvfb exited before publishing its display number." >&2
        cat "${RUNTIME_DIR}/xvfb.log" >&2
        exit 1
    fi
    sleep 0.1
done
if [[ ! -s "${XVFB_DISPLAY_FILE}" ]]; then
    echo "Xvfb did not become ready in time." >&2
    cat "${RUNTIME_DIR}/xvfb.log" >&2
    exit 1
fi
XVFB_DISPLAY="$(cat "${XVFB_DISPLAY_FILE}")"
export DISPLAY=":${XVFB_DISPLAY}"

export NOVA_WAYLAND_SOCKET="wayland-nova"
NOVA_TEST_SKIP_SWAP=1 "${COMPOSITOR}" >"${LOG_FILE}" 2>&1 &
COMPOSITOR_PID=$!

for _ in $(seq 1 300); do
    if grep -q "NOVA nested compositor started" "${LOG_FILE}" && grep -q "NOVA: first frame rendered" "${LOG_FILE}"; then
        break
    fi
    if ! kill -0 "${COMPOSITOR_PID}" 2>/dev/null; then
        echo "Compositor exited before creating its Wayland socket." >&2
        exit 1
    fi
    sleep 0.1
done

if ! kill -0 "${COMPOSITOR_PID}" 2>/dev/null || ! grep -q "NOVA nested compositor started" "${LOG_FILE}" || ! grep -q "NOVA: first frame rendered" "${LOG_FILE}"; then
    echo "Compositor did not finish initialization and render its first frame in time." >&2
    exit 1
fi

if ! WAYLAND_DISPLAY="${NOVA_WAYLAND_SOCKET}" timeout 30s wayland-info >"${INFO_FILE}"; then
    echo "Wayland client could not connect. Runtime directory contents:" >&2
    ls -la "${XDG_RUNTIME_DIR}" >&2
    echo "Xvfb log:" >&2
    cat "${RUNTIME_DIR}/xvfb.log" >&2
    echo "Compositor log:" >&2
    cat "${LOG_FILE}" >&2
    exit 1
fi
for interface in wl_compositor wl_shm wl_seat wl_output xdg_wm_base zwlr_layer_shell_v1; do
    if ! grep -q "interface: .${interface}." "${INFO_FILE}"; then
        echo "Required Wayland global was not advertised: ${interface}" >&2
        cat "${INFO_FILE}" >&2
        exit 1
    fi
done
PROTO_DIR="/usr/share/wayland-protocols/stable/xdg-shell"
wayland-scanner client-header "${PROTO_DIR}/xdg-shell.xml" "${RUNTIME_DIR}/xdg-shell-client-protocol.h"
wayland-scanner private-code "${PROTO_DIR}/xdg-shell.xml" "${RUNTIME_DIR}/xdg-shell-protocol.c"
cc -std=c11 -Wall -Wextra -Werror -I"${RUNTIME_DIR}" \
    "${ROOT_DIR}/scripts/wayland-test-client.c" \
    "${RUNTIME_DIR}/xdg-shell-protocol.c" \
    -o "${RUNTIME_DIR}/nova-wayland-test-client" \
    $(pkg-config --cflags --libs wayland-client)

# Start clients sequentially so their initial Space offsets are deterministic.
WAYLAND_DISPLAY="${NOVA_WAYLAND_SOCKET}" timeout 15s \
    "${RUNTIME_DIR}/nova-wayland-test-client" >"${RUNTIME_DIR}/client-one.log" 2>&1 &
CLIENT_PID=$!
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_CLIENT_CONFIGURED" "${RUNTIME_DIR}/client-one.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_CLIENT_CONFIGURED" "${RUNTIME_DIR}/client-one.log"; then
    echo "First Wayland test client did not receive xdg configure." >&2
    cat "${RUNTIME_DIR}/client-one.log" >&2
    exit 1
fi
NOVA_TEST_WAIT_CLOSE=1 WAYLAND_DISPLAY="${NOVA_WAYLAND_SOCKET}" timeout 15s \
    "${RUNTIME_DIR}/nova-wayland-test-client" >"${RUNTIME_DIR}/client-two.log" 2>&1 &
SECOND_CLIENT_PID=$!
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_CLIENT_CONFIGURED" "${RUNTIME_DIR}/client-two.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_CLIENT_CONFIGURED" "${RUNTIME_DIR}/client-two.log"; then
    echo "Second Wayland test client did not receive xdg configure." >&2
    cat "${RUNTIME_DIR}/client-two.log" >&2
    exit 1
fi
for _ in $(seq 1 50); do
    focused="$(grep -c "NOVA: new Wayland toplevel focused" "${LOG_FILE}" || true)"
    if [[ "${focused}" -ge 2 ]]; then break; fi
    sleep 0.1
done
focused="$(grep -c "NOVA: new Wayland toplevel focused" "${LOG_FILE}" || true)"
if [[ "${focused}" -lt 2 ]]; then
    echo "The compositor did not map and focus two independent toplevels." >&2
    cat "${LOG_FILE}" >&2
    exit 1
fi
WINDOW_ID="$(xdotool search --onlyvisible --name Smithay | head -n 1)"
if [[ -z "${WINDOW_ID}" ]]; then
    echo "Could not locate the nested NOVA host window for pointer injection." >&2
    exit 1
fi
xdotool windowfocus --sync "${WINDOW_ID}"
# The first toplevel starts at (0,0); the second is staggered by 48 logical px.
# Click each non-overlapping exposed area to verify independent focus/input.
xdotool mousemove --window "${WINDOW_ID}" 20 20 click 1
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_POINTER_BUTTON" "${RUNTIME_DIR}/client-one.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_POINTER_BUTTON" "${RUNTIME_DIR}/client-one.log"; then
    echo "First Wayland toplevel did not receive its pointer click." >&2
    cat "${RUNTIME_DIR}/client-one.log" "${RUNTIME_DIR}/client-two.log" >&2; cat "${LOG_FILE}" >&2; exit 1
fi
xdotool key a
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_KEYBOARD_KEY" "${RUNTIME_DIR}/client-one.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_KEYBOARD_KEY" "${RUNTIME_DIR}/client-one.log"; then
    echo "First Wayland toplevel did not receive keyboard focus." >&2
    cat "${RUNTIME_DIR}/client-one.log" "${RUNTIME_DIR}/client-two.log" >&2; cat "${LOG_FILE}" >&2; exit 1
fi
xdotool mousemove --window "${WINDOW_ID}" 100 100 click 1
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_POINTER_BUTTON" "${RUNTIME_DIR}/client-two.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_POINTER_BUTTON" "${RUNTIME_DIR}/client-two.log"; then
    echo "Second Wayland toplevel did not receive its pointer click." >&2
    cat "${RUNTIME_DIR}/client-one.log" "${RUNTIME_DIR}/client-two.log" >&2; cat "${LOG_FILE}" >&2; exit 1
fi
xdotool key b
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_KEYBOARD_KEY" "${RUNTIME_DIR}/client-two.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_KEYBOARD_KEY" "${RUNTIME_DIR}/client-two.log"; then
    echo "Second Wayland toplevel did not receive keyboard focus after click-to-raise." >&2
    cat "${RUNTIME_DIR}/client-one.log" "${RUNTIME_DIR}/client-two.log" >&2; cat "${LOG_FILE}" >&2; exit 1
fi
# Alt+left-drag moves the focused toplevel without losing pointer delivery.
xdotool mousemove --window "${WINDOW_ID}" 100 100 keydown alt mousedown 1
xdotool mousemove --window "${WINDOW_ID}" 150 150 mouseup 1 keyup alt
for _ in $(seq 1 50); do
    if grep -q "NOVA: moved window with Alt+left drag" "${LOG_FILE}"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA: moved window with Alt+left drag" "${LOG_FILE}"; then
    echo "Alt+left-drag did not relocate the focused window." >&2
    cat "${RUNTIME_DIR}/client-one.log" "${RUNTIME_DIR}/client-two.log" >&2; cat "${LOG_FILE}" >&2; exit 1
fi
# Alt+F4 is handled by NOVA and must be translated to xdg_toplevel.close.
xdotool key alt+F4
for _ in $(seq 1 50); do
    if grep -q "NOVA_TEST_TOPLEVEL_CLOSE" "${RUNTIME_DIR}/client-two.log"; then break; fi
    sleep 0.1
done
if ! grep -q "NOVA_TEST_TOPLEVEL_CLOSE" "${RUNTIME_DIR}/client-two.log"; then
    echo "Alt+F4 did not produce an xdg_toplevel close request for the focused window." >&2
    cat "${RUNTIME_DIR}/client-one.log" "${RUNTIME_DIR}/client-two.log" >&2; cat "${LOG_FILE}" >&2; exit 1
fi
for pid in "${CLIENT_PID}" "${SECOND_CLIENT_PID}"; do
    kill "${pid}" 2>/dev/null || true
    wait "${pid}" 2>/dev/null || true
done
CLIENT_PID=""
SECOND_CLIENT_PID=""
grep -q "NOVA: new Wayland toplevel focused" "${LOG_FILE}"
grep -q "NOVA: Wayland surface committed" "${LOG_FILE}"
for _ in $(seq 1 50); do
    disconnected="$(grep -c "NOVA: Wayland client disconnected" "${LOG_FILE}" || true)"
    unmapped="$(grep -c "NOVA: Wayland toplevel unmapped" "${LOG_FILE}" || true)"
    if [[ "${disconnected}" -ge 3 ]] && [[ "${unmapped}" -ge 2 ]]; then
        break
    fi
    sleep 0.1
done
disconnected="$(grep -c "NOVA: Wayland client disconnected" "${LOG_FILE}" || true)"
unmapped="$(grep -c "NOVA: Wayland toplevel unmapped" "${LOG_FILE}" || true)"
if [[ "${disconnected}" -lt 3 ]] || [[ "${unmapped}" -lt 2 ]]; then
    echo "Both Wayland clients did not disconnect and unmap their toplevels." >&2
    cat "${LOG_FILE}" >&2
    exit 1
fi
echo "NOVA nested compositor integration test passed: two independent xdg toplevels mapped, each received pointer and keyboard input after focus changes, Alt+F4 emitted xdg_toplevel.close, and both toplevels/clients torn down."
