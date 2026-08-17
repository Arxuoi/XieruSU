# Contributing to XieruSU

Thank you for improving XieruSU. This repository accepts focused, auditable contributions to kernel policy management, daemon reliability, Manager UX, testing, documentation, and device compatibility.

## Before opening a pull request

- Discuss ABI or security-model changes in an issue first.
- Add or update tests for observable behavior.
- Run `./scripts/static-checks.sh` and the relevant Android/kernel build.
- Update documentation and the device-test status honestly.
- Keep generated artifacts, keys, device images, tokens, and personal logs out of Git.
- Sign off commits if the project enables a Developer Certificate of Origin workflow.

Pull requests adding stealth, root hiding, banking bypass, anti-detection, exploit delivery, or global SELinux weakening will be closed.

## Commit style

Use a short imperative subject with an optional component prefix, for example:

```text
daemon: reject non-regular token files
kernel: keep policy counters transactional
manager: add package UID search
```

## Review expectations

Kernel changes need locking, allocation, lifetime, userspace-copy, compatibility, and negative-error review. IPC changes need malformed input, authorization, versioning, size, rate, and audit review. UI changes need unavailable-service and large-app-list behavior.

