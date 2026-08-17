# Development guide

## Change discipline

Prefer one behavior change per commit. Keep ABI, daemon protocol, persistence, and UI changes independently reviewable. A kernel command addition should normally include:

1. a UAPI enum append and ABI test update;
2. a kernel validation/dispatch implementation;
3. a Rust backend method and mock behavior;
4. an IPC command with authorization and audit coverage;
5. Manager repository/UI support if user-facing;
6. documentation and negative tests.

Do not renumber existing UAPI commands or reuse error codes.

## Formatting and checks

```bash
cargo fmt --manifest-path daemon/Cargo.toml
cargo clippy --manifest-path daemon/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path daemon/Cargo.toml
gradle -p manager :app:lintDebug :app:testDebugUnitTest
./scripts/static-checks.sh
```

Kernel code follows Linux style: tabs for indentation, short functions, explicit error paths, no userspace pointer dereference, and negative errno values.

## Device integration checklist

The following cannot be proven by host tests and must be recorded for each device/kernel commit:

- boot succeeds twice with a known-good recovery path available;
- `/dev/xierusu` has the expected label, owner, and mode 0600;
- an unprivileged shell cannot open or invoke the device;
- daemon handshake/version/status succeeds;
- malformed ABI, non-zero reserved fields, invalid commands, zero nonce, and invalid UIDs are rejected;
- concurrent allow/deny/revoke operations do not corrupt counters;
- policy survives daemon restart and reconciles to the kernel;
- an unexpected app UID cannot connect to the daemon socket;
- a wrong/oversized/world-readable/wrong-owner token is rejected;
- rate limiting returns code 1006;
- Manager lists icons/packages/UIDs and changes policy through daemon only;
- audit clear/copy/export behave as expected;
- SELinux remains enforcing with no broad `untrusted_app` allow rule;
- kernel panic, daemon crash, ANR, and boot-loop logs are retained for review.

## Debugging

Enable `CONFIG_XIERUSU_DEBUG=y` only on a development kernel. The read-only status file appears at `/sys/kernel/debug/xierusu/status` when debugfs is mounted. It reports only version, ABI, counters, and session count—not the UID list or secrets.

Set `RUST_LOG=xierusd=debug` for userspace diagnostics. Audit records remain separate from diagnostic logs.

## Manager previews and fakes

Production code always uses `SocketDaemonClient`. Unit tests should inject a fake `DaemonClient` or `XieruRepository`; the Android app must not silently fall back to mock state when the privileged service fails.

## Module boundary

`ModuleInfo` and the Modules screen are intentionally present so the data/UI contract can evolve. Install/enable/disable/remove currently return an explicit infrastructure-only message. Do not implement a ZIP installer before a manifest format, signature policy, path traversal defense, atomic staging design, and recovery plan are reviewed.

