#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/out"

mkdir -p "${OUT_DIR}"

"${ROOT_DIR}/scripts/static-checks.sh"
XIERUSU_SKIP_HOST_CHECKS=1 "${ROOT_DIR}/scripts/build-daemon.sh"
"${ROOT_DIR}/scripts/build-manager.sh"

if [[ -n "${SOURCE_DATE_EPOCH:-}" ]]; then
    BUILD_TIME="$(date -u -d "@${SOURCE_DATE_EPOCH}" '+%Y-%m-%dT%H:%M:%SZ')"
else
    BUILD_TIME="$(date -u '+%Y-%m-%dT%H:%M:%SZ')"
fi
GIT_COMMIT="$(git -C "${ROOT_DIR}" rev-parse --short HEAD 2>/dev/null || echo unknown)"

{
    echo "project=XieruSU"
    echo "version=0.1.0-dev"
    echo "built_at=${BUILD_TIME}"
    echo "git_commit=${GIT_COMMIT}"
    echo "daemon_target=${XIERUSU_DAEMON_TARGET:-aarch64-linux-android}"
    echo "kernel_abi=1"
    echo "ipc_protocol=1"
    echo "static_checks=passed"
    echo "daemon_build=passed"
    echo "manager_lint=passed"
    echo "manager_unit_tests=passed"
    echo "manager_debug_build=passed"
} > "${OUT_DIR}/build-info.txt"

echo "Build completed:"
echo "  ${OUT_DIR}/xierusd"
echo "  ${OUT_DIR}/XieruSU-Manager-debug.apk"
echo "  ${OUT_DIR}/build-info.txt"

