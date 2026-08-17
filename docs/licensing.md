# Licensing

XieruSU separates kernel and userspace licensing to respect the Linux kernel's GPL-2.0-only licensing while keeping application and daemon code broadly reusable.

| Path | License |
| --- | --- |
| `kernel/core`, `kernel/include` except UAPI | GPL-2.0-only |
| `kernel/include/uapi/xierusu.h` | GPL-2.0-only WITH Linux-syscall-note |
| `daemon`, `manager`, `scripts`, `tools`, docs | Apache-2.0 unless a file says otherwise |
| `docs/assets/logo-placeholder.svg` | CC0-1.0 |

Every source file carries an SPDX identifier. Contributions must preserve the license boundary; do not move Apache-only code into the linked kernel component without relicensing permission.

The Rust dependencies selected for the MVP use permissive MIT and/or Apache-style licenses. AndroidX, Jetpack Compose, Kotlin, and kotlinx.coroutines are Apache-2.0. Dependency authors retain their copyright and license terms. A production release process should generate an SBOM and bundled third-party notices from the resolved lockfiles.

XieruSU is independent. The repository does not incorporate KernelSU or ReSukiSU source code. Inspiration or API comparison does not grant permission to copy code with incompatible terms.

