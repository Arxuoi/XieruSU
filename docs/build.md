# Build guide

## Supported host

The maintained build host is 64-bit Linux. Version pins used by CI:

- JDK 17
- Android SDK platform 36 and Build Tools 35.0.0+
- Gradle 8.13
- Android Gradle Plugin 8.13.2
- Kotlin 2.3.20
- Rust 1.85.1 with `rustfmt` and `clippy`
- Android NDK r27 or newer
- `aarch64-linux-android` Rust target
- C compiler and GNU Make

The repository includes `manager/gradle/wrapper/gradle-wrapper.properties`, but does not commit a generated wrapper JAR. `manager/gradlew` is a small audited launcher for an installed Gradle 8.13. CI provisions Gradle explicitly.

## Complete build

```bash
rustup toolchain install 1.85.1 --profile minimal --component rustfmt,clippy
rustup target add aarch64-linux-android --toolchain 1.85.1
export ANDROID_NDK_HOME=/opt/android-ndk-r27
./scripts/build.sh
```

The command runs:

1. Rust format check;
2. Rust clippy with warnings denied;
3. Rust unit tests on the Linux host;
4. shared C UAPI size/offset compilation;
5. shell syntax validation;
6. Android ARM64 release daemon build;
7. Android lint;
8. Android JVM unit tests;
9. Manager debug APK build.

Artifacts are copied only after their respective build succeeds.

## Daemon only

Android ARM64:

```bash
export ANDROID_NDK_HOME=/opt/android-ndk-r27
./scripts/build-daemon.sh
```

Host development binary:

```bash
XIERUSU_DAEMON_TARGET=x86_64-unknown-linux-gnu ./scripts/build-daemon.sh
```

`--release` uses a thin LTO, one codegen unit, abort-on-panic profile. The two documented unsafe FFI boundaries are in `daemon/UNSAFE.md`.

## Host mock daemon

Create a temporary, absolute-path config. Set `manager_uid` to `null` and run the CLI as the same root/container user, or set it to the current UID and provide a secure token owned by that UID.

```json
{
  "socket_path": "/tmp/xierusu-dev/xierusu.sock",
  "kernel_device": "/dev/xierusu",
  "policy_path": "/tmp/xierusu-dev/policy.json",
  "audit_log_path": "/tmp/xierusu-dev/audit.jsonl",
  "manager_token_path": "/tmp/xierusu-dev/ipc-token",
  "manager_uid": null,
  "allow_root_cli": true,
  "max_requests_per_minute": 120
}
```

```bash
sudo out/xierusd --config /tmp/xierusu-dev/config.json serve --mock-kernel
sudo out/xierusd --config /tmp/xierusu-dev/config.json status
sudo out/xierusd --config /tmp/xierusu-dev/config.json allow 10234
sudo out/xierusd --config /tmp/xierusu-dev/config.json list
```

The mock backend is never selected implicitly.

## Device daemon configuration

Copy `daemon/config.example.json` to `/data/adb/xierusu/config.json`, replace
`manager_uid` with the UID assigned to the installed
`dev.xierusu.manager` package, and keep the file owned by root with mode 0600.
The UID can differ after reinstalling or between Android users, so an
integration installer must derive it instead of hard-coding the example value.

The files under `daemon/android/sepolicy/` are device-policy templates. The
Manager domain mapping requires a device-owned `seinfo` entry bound to the
expected signing certificate. Do not map the generic `untrusted_app` domain or
disable SELinux enforcement to make the socket work.

## Manager only

```bash
./scripts/build-manager.sh
```

The debug package remains `dev.xierusu.manager` so its configured daemon identity does not change between debug and release builds. The APK is debug-signed by the Android toolchain and is not a production release artifact.

## Kernel helper

For a module-capable ARM64 kernel tree with an existing output `.config`:

```bash
KERNEL_TREE=/src/android-kernel \
KERNEL_OUT=/src/android-kernel-out \
CONFIG_XIERUSU_DEBUG=n \
./scripts/build-kernel.sh
```

Many GKI devices require built-in integration rather than an independently loadable module. For built-in integration:

1. add `source "path/to/XieruSU/kernel/Kconfig"` to an appropriate Kconfig;
2. add `obj-y += path/to/XieruSU/kernel/` to an appropriate Makefile;
3. enable `CONFIG_XIERUSU=y` in the device defconfig;
4. keep `CONFIG_XIERUSU_DEBUG=n` outside development builds;
5. rebuild using the device tree's documented LLVM and boot-image workflow.

No universal boot image patcher is included.

## Clean

```bash
./scripts/clean.sh
```

It removes only repository-owned build output directories listed in the script.
