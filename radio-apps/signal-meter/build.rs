// SPDX-License-Identifier: Apache-2.0
fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sdk");
    println!("cargo:rustc-link-search={}", dir.canonicalize().unwrap().display());
    println!("cargo:rustc-link-arg=-Tapp.x");
    println!("cargo:rerun-if-changed=../sdk/app.x");
}
