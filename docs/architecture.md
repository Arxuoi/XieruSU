# Architecture

## Design goals

XieruSU 0.1.0-dev prioritizes a small attack surface, explicit trust boundaries, fixed-size kernel ABI, deterministic policy behavior, and host-testable userspace code. It does not attempt root hiding or compatibility bypasses.

## Components

### Manager

The Android app (`dev.xierusu.manager`) uses Kotlin, Jetpack Compose, Material 3, Navigation Compose, MVVM, a repository boundary, coroutines, and `StateFlow`.

The Manager is an unprivileged client. It:

- enumerates installed applications locally through `PackageManager`;
- creates a random 32-byte IPC token in its mode-0600 private files directory;
- sends versioned JSON requests over `/dev/socket/xierusu`;
- never opens the kernel device;
- renders daemon status, policies, modules metadata, logs, and settings.

### `xierusd`

The Rust daemon runs as root under init. It owns policy persistence and is the only control-plane process allowed to open `/dev/xierusu`.

Its modules are intentionally separated:

| Module | Responsibility |
| --- | --- |
| `config.rs` | validated paths, UID/rate limits, private atomic JSON writes |
| `protocol.rs` | IPC request/response v1 and size/shape validation |
| `ipc.rs` | Unix socket, `SO_PEERCRED`, token auth, rate limit |
| `commands.rs` | command routing, transactions, rollback, audit events |
| `policy.rs` | ordered in-memory records and atomic persistence |
| `kernel.rs` | real ioctl backend and host mock backend |
| `logging.rs` | structured tracing and JSONL audit storage |

### Kernel core

The kernel component registers `/dev/xierusu` as a misc character device with mode `0600`. Each open file gets a small authentication context. The caller must be root with `CAP_SYS_ADMIN`, complete `XIERUSU_CMD_HANDSHAKE`, and use ABI v1.

Policies are stored in an `xarray`, protected by an external mutex so the entry and allow/deny counters change atomically. The table stores integer values rather than allocated per-UID objects, limiting allocation complexity. UID values are validated against both the supported Android range and `init_user_ns`.

The kernel core currently stores policy only. It does not hook exec, credentials, syscalls, LSM operations, or package identity.

## Command lifecycle

1. Manager connects to the Unix-domain socket.
2. Daemon reads `SO_PEERCRED` and rejects an unexpected UID.
3. Daemon applies a per-UID request/minute limit.
4. Daemon reads at most 16 KiB and validates JSON/protocol shape.
5. Daemon checks the app-private token using constant-time comparison.
6. A mutation is sent to the kernel through the fixed-size ioctl exchange.
7. The policy store is updated and atomically renamed into place.
8. If persistence fails, daemon restores both userspace and kernel state.
9. An audit event is appended and a versioned response is returned.

## Concurrency

- IPC connections run on bounded-lifetime OS threads; each connection handles one request.
- Kernel calls and userspace policy changes use separate `Mutex` values with one lock order: kernel, then policy.
- Kernel policy operations use `xierusu_policy_lock` around xarray state and counters.
- Audit writes are serialized independently.
- No lock is held while accepting a new socket connection.

## Extensibility rules

- Add IPC fields as optional fields; never reinterpret an existing field.
- Add a new command string for new behavior.
- Increment IPC major version for incompatible JSON changes.
- Append kernel commands without renumbering existing enum values.
- Use reserved kernel fields only in a new ABI version.
- Do not change the 64-byte request/response size within ABI v1.

