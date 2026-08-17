# Validation record

This file records checks run against the source snapshot delivered as
XieruSU 0.1.0-dev. It distinguishes completed checks from checks that require
a toolchain or device which was not present in the validation environment.

## Completed on 2026-08-16

| Check | Result |
| --- | --- |
| Bash syntax for every script and `manager/gradlew` | Passed |
| Android resource/manifest XML parsing | Passed |
| Repository JSON parsing | Passed |
| C UAPI build with `-std=c11 -Wall -Wextra -Werror` | Passed |
| UAPI layout | Request 64 bytes, response 64 bytes, exchange 128 bytes |
| Generated ioctl number on the Linux host | `0xc080e101` |

## Not run in that environment

The validation container had JDK 17, GNU Make, and a C compiler, but did not
contain Cargo/Rust, Gradle, Android SDK/NDK, Clang, an Android device, or a
compatible kernel tree. Consequently these checks remain delegated to the
included CI or a provisioned Linux workstation:

- `cargo fmt`, `cargo clippy`, and Rust unit tests;
- Android lint, JVM unit tests, and debug APK assembly;
- Android ARM64 daemon linking;
- kernel module compilation against Linux 5.10+;
- SELinux policy compilation and Manager/daemon/kernel integration on-device.

Running `./scripts/build.sh` in that container stopped safely with exit code
127 and `Required command not found: cargo`; no binary or APK was fabricated.

## Required release gate

Before tagging 0.1.0, run `./scripts/build.sh` in the pinned environment from
`docs/build.md`, run the daemon mock-backend tests, compile the component in at
least one supported 5.10+ ARM64 kernel tree, and complete the device checklist
in `docs/development.md`.
