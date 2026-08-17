# Unsafe Rust inventory

XieruSU keeps unsafe Rust inside two small FFI boundaries:

1. `kernel.rs` calls Linux `ioctl(2)` with a `#[repr(C)]` exchange structure.
   The file descriptor is owned by `File`, every field is initialized, the ABI
   size is checked at compile time, and the response ABI/nonce are validated.
2. `ipc.rs` calls `getsockopt(SO_PEERCRED)` and `chown(2)`. Buffers and lengths
   match the Linux C ABI and return values are checked before data is used.

No other module is allowed to use unsafe code without updating this inventory
and adding focused tests or ABI assertions.

