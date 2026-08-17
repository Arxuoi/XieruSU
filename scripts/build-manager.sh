#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/out"
GRADLE_RUNNER="${GRADLE:-${ROOT_DIR}/manager/gradlew}"

if [[ ! -x "${GRADLE_RUNNER}" ]] && ! command -v "${GRADLE_RUNNER}" >/dev/null 2>&1; then
    echo "Gradle 8.13 is required to build XieruSU Manager." >&2
    exit 127
fi

"${GRADLE_RUNNER}" -p "${ROOT_DIR}/manager" --no-daemon \
    :app:lintDebug \
    :app:testDebugUnitTest \
    :app:assembleDebug

SOURCE_APK="${ROOT_DIR}/manager/app/build/outputs/apk/debug/app-debug.apk"
if [[ ! -f "${SOURCE_APK}" ]]; then
    echo "Expected Manager APK was not produced: ${SOURCE_APK}" >&2
    exit 1
fi
mkdir -p "${OUT_DIR}"
install -m 0644 "${SOURCE_APK}" "${OUT_DIR}/XieruSU-Manager-debug.apk"

