#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/out"
TARGET="${XIERUSU_DAEMON_TARGET:-aarch64-linux-android}"
ANDROID_API="${XIERUSU_ANDROID_API:-26}"

if ! command -v cargo >/dev/null 2>&1; then
    echo "Cargo/Rust 1.85+ is required to build xierusd." >&2
    exit 127
fi

if [[ "${XIERUSU_SKIP_HOST_CHECKS:-0}" != "1" ]]; then
    cargo fmt --manifest-path "${ROOT_DIR}/daemon/Cargo.toml" -- --check
    cargo clippy --manifest-path "${ROOT_DIR}/daemon/Cargo.toml" --all-targets -- -D warnings
    cargo test --manifest-path "${ROOT_DIR}/daemon/Cargo.toml"
fi

if [[ "${TARGET}" == "aarch64-linux-android" ]]; then
    NDK_ROOT="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
    if [[ -z "${NDK_ROOT}" ]]; then
        echo "Set ANDROID_NDK_HOME to Android NDK r27+ for ARM64 daemon builds." >&2
        exit 2
    fi
    LINKER="${NDK_ROOT}/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android${ANDROID_API}-clang"
    if [[ ! -x "${LINKER}" ]]; then
        echo "Android ARM64 linker not found: ${LINKER}" >&2
        exit 2
    fi
    if ! rustup target list --installed 2>/dev/null | grep -qx "${TARGET}"; then
        echo "Rust target ${TARGET} is missing. Run: rustup target add ${TARGET}" >&2
        exit 2
    fi
    export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="${LINKER}"
fi

cargo build \
    --manifest-path "${ROOT_DIR}/daemon/Cargo.toml" \
    --release \
    --target "${TARGET}"

SOURCE_BINARY="${ROOT_DIR}/daemon/target/${TARGET}/release/xierusd"
if [[ ! -x "${SOURCE_BINARY}" ]]; then
    echo "Expected daemon binary was not produced: ${SOURCE_BINARY}" >&2
    exit 1
fi
mkdir -p "${OUT_DIR}"
install -m 0755 "${SOURCE_BINARY}" "${OUT_DIR}/xierusd"
