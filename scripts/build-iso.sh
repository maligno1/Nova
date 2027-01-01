#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE_DIR="${ROOT_DIR}/profiles/nova"
WORK_DIR="${NOVA_WORK_DIR:-${ROOT_DIR}/work}"
OUT_DIR="${NOVA_OUT_DIR:-${ROOT_DIR}/out}"
BIN_DIR="${PROFILE_DIR}/airootfs/usr/local/bin"
DOCTOR_BIN="${BIN_DIR}/nova-doctor"
COMPOSITOR_BIN="${BIN_DIR}/nova-compositor"
SESSION_BIN="${BIN_DIR}/nova-session"
INSTALLER_BIN="${BIN_DIR}/nova-installer"

if [[ "${EUID}" -ne 0 ]]; then
    echo "Run this script as root (for example: sudo bash $0)." >&2
    exit 1
fi
if ! command -v mkarchiso >/dev/null 2>&1; then
    echo "mkarchiso not found. Install the archiso package on Arch Linux." >&2
    exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
    echo "cargo not found. Install the rust package before building NOVA." >&2
    exit 1
fi
cleanup() {
    rm -f "${DOCTOR_BIN}" "${COMPOSITOR_BIN}" "${SESSION_BIN}" "${INSTALLER_BIN}"
}
trap cleanup EXIT

# Refresh the workspace lockfile after dependency changes before the reproducible build.
cargo generate-lockfile --manifest-path "${ROOT_DIR}/Cargo.toml"
cargo build --locked --release --manifest-path "${ROOT_DIR}/Cargo.toml" \
    -p nova-doctor -p nova-compositor -p nova-session -p nova-installer
install -Dm755 "${ROOT_DIR}/target/release/nova-doctor" "${DOCTOR_BIN}"
install -Dm755 "${ROOT_DIR}/target/release/nova-compositor" "${COMPOSITOR_BIN}"
install -Dm755 "${ROOT_DIR}/target/release/nova-session" "${SESSION_BIN}"
install -Dm755 "${ROOT_DIR}/target/release/nova-installer" "${INSTALLER_BIN}"
for binary in "${DOCTOR_BIN}" "${COMPOSITOR_BIN}" "${SESSION_BIN}" "${INSTALLER_BIN}"; do
    test -x "${binary}" || { echo "Missing NOVA binary in ISO profile: ${binary}" >&2; exit 1; }
done
mkdir -p "${WORK_DIR}" "${OUT_DIR}"
mkarchiso -v -w "${WORK_DIR}" -o "${OUT_DIR}" "${PROFILE_DIR}"
sha256sum "${OUT_DIR}"/*.iso | tee "${OUT_DIR}/SHA256SUMS"
echo "NOVA engineering ISO build completed. Inspect ${OUT_DIR} before distributing it."
