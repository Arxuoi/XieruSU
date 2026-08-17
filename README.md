<p align="center">
  <img src="docs/assets/logo-placeholder.svg" width="128" alt="XieruSU logo placeholder">
</p>

<h1 align="center">XieruSU</h1>

<p align="center">
  An experimental, auditable kernel-based root policy framework for Android ARM64/GKI devices.
</p>

> [!WARNING]
> XieruSU is an experimental kernel-based Android root management project. Improper kernel modifications may cause boot loops, kernel panics, or data loss. Always test on a secondary device or emulator and keep a known-good boot image available.

## Project status

XieruSU `0.1.0-dev` is a development MVP and an independent implementation. It is inspired by the separation of responsibilities used by projects such as KernelSU/ReSukiSU, but it contains no copied implementation and does not claim compatibility with their private APIs or modules.

| Component | Status |
| --- | --- |
| Versioned 128-byte kernel UAPI | Implemented; host ABI check included |
| Root-only kernel policy device | Implemented; device/kernel-tree testing required |
| UID Allow / Ask / Deny policy | Implemented in kernel and daemon |
| `xierusd` CLI, persistence, audit log | Implemented; mock backend included |
| Manager Compose UI and IPC client | Implemented; Android/device testing required |
| SELinux/init integration templates | Included; must be adapted per ROM/device tree |
| Process credential elevation | **Not implemented in 0.1.0-dev** |
| Module installation/lifecycle | Infrastructure and UI only |
| Boot image installer | Not included |

The words **grant** and **allow** in the MVP mean “record an allow policy for a UID.” The kernel component intentionally does not modify process credentials yet. This keeps the first ABI testable without adding an unreviewed kernel hook.

## Supported targets

- Android ARM64 (`aarch64-linux-android`)
- GKI 2.0 integration target
- Linux kernel 5.10 and newer
- Linux build host
- Android API 26+ for Manager and daemon target

Support is an integration target, not a guarantee that an arbitrary vendor kernel will boot. Vendor Kconfig, symbol exports, LSM/SELinux policy, module support, and boot packaging differ between devices.

## Architecture

```mermaid
flowchart TD
    M["XieruSU Manager\nKotlin + Compose"] -->|"IPC v1\npeer UID + token"| D["xierusd\nRust service"]
    D -->|"ioctl ABI v1\nroot + CAP_SYS_ADMIN"| K["XieruSU kernel core\nC / Linux 5.10+"]
    D --> P["Private policy JSON\n+ audit JSONL"]
    K --> X["Bounded UID policy\nxarray + mutex"]
```

The Manager never opens `/dev/xierusu`. `xierusd` validates the Unix-socket peer UID, a 256-bit token owned by the Manager UID, request size, protocol version, command, UID range, and rate limit before dispatch. The kernel device is mode `0600`, checks root plus `CAP_SYS_ADMIN`, and requires a per-file handshake before commands.

See [architecture.md](docs/architecture.md), [IPC.md](docs/ipc.md),
[security.md](docs/security.md), and the honest [validation record](docs/validation.md).

## Features

- Stable-size, versioned kernel request/response structures
- Daemon handshake and kernel version/status query
- UID Allow, Ask/revoke, Deny, and query operations
- Atomic JSON policy persistence with rollback on write failure
- JSON-lines audit log with clear/copy/export support
- Line-delimited, extensible IPC protocol v1
- Manager Home, Superuser, Modules, Logs, and Settings screens
- Installed application enumeration with package, UID, icon, search, and filters
- Host mock kernel backend for daemon development
- Debug-only kernel `debugfs` status file behind `CONFIG_XIERUSU_DEBUG`
- CI for Rust format/clippy/tests, C ABI validation, Android lint/tests/APK

XieruSU deliberately has no stealth, root hiding, banking-app bypass, anti-detection, or security-bypass feature.

## Repository layout

```text
XieruSU/
├── kernel/        # GPL-2.0-only kernel policy core and UAPI
├── daemon/        # Apache-2.0 Rust daemon and Android integration templates
├── manager/       # Apache-2.0 Kotlin/Jetpack Compose Manager
├── scripts/       # Reproducible host, Android, and kernel helpers
├── tools/         # Host ABI validation tool
├── docs/          # Architecture, build, protocol, security, development
└── out/           # Generated artifacts (ignored by Git)
```

## Build

Prerequisites include JDK 17, Android SDK 36, Gradle 8.13, Rust 1.85.1 with the Android ARM64 target, Android NDK r27+, `cc`, and `make`.

```bash
export ANDROID_NDK_HOME=/path/to/android-ndk
rustup target add aarch64-linux-android
./scripts/build.sh
```

Successful output:

```text
out/
├── xierusd
├── XieruSU-Manager-debug.apk
└── build-info.txt
```

The kernel is built separately because every device/kernel tree is different:

```bash
KERNEL_TREE=/path/to/kernel \
KERNEL_OUT=/path/to/kernel-out \
./scripts/build-kernel.sh
```

Full instructions and host-only mock workflow are in [build.md](docs/build.md).

## Installation overview

There is no universal flasher in this development release. A device integrator must:

1. integrate `kernel/` into a matching GKI/vendor kernel tree and enable `CONFIG_XIERUSU`;
2. rebuild and package the device boot image using that device's documented process;
3. install `xierusd`, its init service, and a least-privilege SELinux policy;
4. configure the exact installed Manager UID and Manager token path;
5. install the debug Manager APK and execute the device test checklist.

Do not use a primary device for early integration. The included SELinux files are templates, not a request to disable enforcing mode.

## CLI

```text
xierusd status
xierusd version
xierusd list
xierusd check 10234
xierusd allow 10234
xierusd deny 10234
xierusd revoke 10234
xierusd logs --limit 100
```

For host development, run `xierusd serve --mock-kernel` with paths under a temporary directory; see [build.md](docs/build.md).

## Roadmap

### 0.1.0

- kernel interface
- `xierusd`
- Manager
- root status
- UID allow/deny
- logs

### 0.2.0

- improved policy system
- module infrastructure
- persistent permission database
- reviewed boot integration

### 0.3.0

- module lifecycle
- module installer
- compatibility framework
- recovery tools

### 1.0.0

- stable kernel API
- stable daemon protocol
- production-ready Manager
- complete documentation

Credential elevation, if added, requires a separate threat model, review, test matrix, and explicit ABI extension. It will not be silently added to an existing policy command.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [development.md](docs/development.md). Keep changes small, add tests for protocol/ABI behavior, and never mix stealth or bypass functionality into a pull request.

## License

- `kernel/`: GPL-2.0-only; UAPI header uses `GPL-2.0-only WITH Linux-syscall-note`.
- `daemon/`, `manager/`, `scripts/`, `tools/`, and documentation unless noted: Apache-2.0.
- Logo placeholder: CC0-1.0.

See [LICENSE](LICENSE), [kernel/LICENSE](kernel/LICENSE), and [licensing.md](docs/licensing.md). Dependency licenses remain with their respective authors.
