# Security model

## Trust boundaries

- The kernel trusts only root callers with `CAP_SYS_ADMIN` on the mode-0600 device.
- The daemon trusts only UID 0 when explicitly enabled for CLI, or the configured Manager UID.
- The Manager UID must also present a 256-bit random token from its private, mode-0600 regular file.
- SELinux must permit only the dedicated daemon and Manager domains. Never grant the socket to all `untrusted_app` domains.

## Implemented controls

- fixed-size C ABI and compile-time size/offset assertions;
- ABI, struct-size, command, flag, reserved-field, nonce, and UID validation;
- per-open kernel handshake;
- bounded JSON input and single-request connections;
- Unix `SO_PEERCRED` caller identity;
- regular-file, ownership, permission, size, format, and token checks;
- constant-time token comparison;
- request-per-minute rate limiting;
- mode-0600 atomic configuration/policy writes;
- rollback if persistent policy storage fails;
- structured audit event for every dispatched request;
- refusal to replace a non-socket IPC path;
- debug interface disabled unless explicitly configured.

## Known limitations

- The token path currently targets Android user 0; multi-user discovery belongs in 0.2.0.
- Package signature verification is delegated to a dedicated SELinux domain and configured UID. A future installer should derive both UID and certificate digest transactionally.
- JSON policy storage is sufficient for MVP but not a durable transactional database.
- The thread-per-connection server relies on peer/rate controls; a bounded worker pool is planned.
- SELinux snippets are templates and have not been compiled against every vendor policy.
- `seapp_contexts.example` depends on a device-owned signing-certificate mapping; the example must not be copied without that binding.
- No credential elevation exists, so the MVP is a policy/control-plane foundation rather than a complete root execution path.

## Explicit non-goals

No stealth, root hiding, banking bypass, anti-detection, exploit delivery, SELinux disabling, or security-control evasion is accepted in the 0.x roadmap.

Report vulnerabilities privately as described in [SECURITY.md](../SECURITY.md). Do not include live device secrets, signing keys, or private boot images in a public issue.
