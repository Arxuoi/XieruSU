#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
KERNEL_TREE="${KERNEL_TREE:-${1:-}}"
KERNEL_OUT="${KERNEL_OUT:-${2:-}}"

if [[ -z "${KERNEL_TREE}" || -z "${KERNEL_OUT}" ]]; then
    echo "Usage: KERNEL_TREE=/path/to/kernel KERNEL_OUT=/path/to/out $0" >&2
    exit 2
fi
if [[ ! -f "${KERNEL_TREE}/Makefile" ]]; then
    echo "Invalid kernel tree: ${KERNEL_TREE}" >&2
    exit 2
fi
if [[ ! -f "${KERNEL_OUT}/.config" ]]; then
    echo "Kernel output must contain a configured .config: ${KERNEL_OUT}" >&2
    exit 2
fi

make -C "${KERNEL_TREE}" \
    O="${KERNEL_OUT}" \
    ARCH=arm64 \
    LLVM="${LLVM:-1}" \
    M="${ROOT_DIR}/kernel" \
    CONFIG_XIERUSU=m \
    CONFIG_XIERUSU_DEBUG="${CONFIG_XIERUSU_DEBUG:-n}" \
    modules

echo "Kernel module helper completed. See ${ROOT_DIR}/kernel/xierusu.ko"

