// SPDX-License-Identifier: Apache-2.0

use std::path::Path;

fn main() {
    let header = Path::new("../kernel/include/uapi/xierusu.h");
    if !header.exists() {
        panic!("shared kernel ABI header is missing: {}", header.display());
    }

    println!("cargo:rerun-if-changed={}", header.display());
    println!(
        "cargo:rustc-env=XIERUSU_BUILD_VERSION={}",
        env!("CARGO_PKG_VERSION")
    );
}
