#!/usr/bin/env bash
set -Eeuo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
PROFILE_DIR="${ROOT_DIR}/profiles/nova"
WORK_DIR="${NOVA_WORK_DIR:-${ROOT_DIR}/work}"
OUT_DIR="${NOVA_OUT_DIR:-${ROOT_DIR}/out}"

if [[ "${EUID}" -ne 0 ]]; then
    echo "Run this script as root (for example: sudo $0)." >&2
    exit 1
fi
if ! command -v mkarchiso >/dev/null 2>&1; then
    echo "mkarchiso not found. Install the archiso package on Arch Linux." >&2
    exit 1
fi
mkdir -p "${WORK_DIR}" "${OUT_DIR}"
mkarchiso -v -w "${WORK_DIR}" -o "${OUT_DIR}" "${PROFILE_DIR}"
echo "NOVA engineering ISO build completed. Inspect ${OUT_DIR} before distributing it."
