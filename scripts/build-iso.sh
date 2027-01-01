#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE_DIR="${ROOT_DIR}/profiles/nova"
WORK_DIR="${NOVA_WORK_DIR:-${ROOT_DIR}/work}"
OUT_DIR="${NOVA_OUT_DIR:-${ROOT_DIR}/out}"
STAGE_DIR=""

cleanup() {
    if [[ -n "${STAGE_DIR}" ]]; then
        rm -rf -- "${STAGE_DIR}"
    fi
}
trap cleanup EXIT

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
STAGE_DIR="$(mktemp -d "${TMPDIR:-/tmp}/nova-iso-profile.XXXXXX")"
STAGED_PROFILE_DIR="${STAGE_DIR}/profile"
BIN_DIR="${STAGED_PROFILE_DIR}/airootfs/usr/local/bin"

# Build strictly from the committed lockfile; never resolve fresh dependencies here.
cargo build --locked --release --manifest-path "${ROOT_DIR}/Cargo.toml" \
    -p nova-doctor -p nova-compositor -p nova-session -p nova-installer

# Stage a private copy so generated binaries never overwrite or delete source files.
cp -a -- "${PROFILE_DIR}" "${STAGED_PROFILE_DIR}"
install -Dm755 "${ROOT_DIR}/target/release/nova-doctor" "${BIN_DIR}/nova-doctor"
install -Dm755 "${ROOT_DIR}/target/release/nova-compositor" "${BIN_DIR}/nova-compositor"
install -Dm755 "${ROOT_DIR}/target/release/nova-session" "${BIN_DIR}/nova-session"
install -Dm755 "${ROOT_DIR}/target/release/nova-installer" "${BIN_DIR}/nova-installer"
for binary in nova-doctor nova-compositor nova-session nova-installer; do
    test -x "${BIN_DIR}/${binary}" || {
        echo "Missing NOVA binary in staged ISO profile: ${BIN_DIR}/${binary}" >&2
        exit 1
    }
done

mkdir -p "${WORK_DIR}" "${OUT_DIR}"
mkarchiso -v -w "${WORK_DIR}" -o "${OUT_DIR}" "${STAGED_PROFILE_DIR}"
sha256sum "${OUT_DIR}"/*.iso | tee "${OUT_DIR}/SHA256SUMS"
echo "NOVA engineering ISO build completed. Inspect ${OUT_DIR} before distributing it."
