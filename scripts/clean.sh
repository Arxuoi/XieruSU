#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

rm -rf -- \
    "${ROOT_DIR}/out" \
    "${ROOT_DIR}/daemon/target" \
    "${ROOT_DIR}/manager/.gradle" \
    "${ROOT_DIR}/manager/app/build"

echo "Removed XieruSU build outputs."

