#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
CHECK_DIR="${ROOT_DIR}/out/checks"

require_command() {
    if ! command -v "$1" >/dev/null 2>&1; then
        echo "Required command not found: $1" >&2
        exit 127
    fi
}

require_command cargo
require_command cc

cargo fmt --manifest-path "${ROOT_DIR}/daemon/Cargo.toml" -- --check
cargo clippy --manifest-path "${ROOT_DIR}/daemon/Cargo.toml" --all-targets -- -D warnings
cargo test --manifest-path "${ROOT_DIR}/daemon/Cargo.toml"

mkdir -p "${CHECK_DIR}"
cc -std=c11 -Wall -Wextra -Werror \
    -I"${ROOT_DIR}/kernel/include" \
    "${ROOT_DIR}/tools/abi_check.c" \
    -o "${CHECK_DIR}/abi_check"
"${CHECK_DIR}/abi_check"

while IFS= read -r script; do
    bash -n "${script}"
done < <(find "${ROOT_DIR}/scripts" -type f -name '*.sh' -print | sort)
bash -n "${ROOT_DIR}/manager/gradlew"

