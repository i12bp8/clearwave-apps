// SPDX-License-Identifier: Apache-2.0
//! Link an app with the SDK's script: `app.x` for a classic app, or
//! `app-big.x` when its manifest sets `big = true` under
//! `[package.metadata.clearwave]` (API level 4, app mode).
fn main() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../sdk");
    println!("cargo:rustc-link-search={}", dir.canonicalize().unwrap().display());
    let manifest = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let big = manifest.lines().any(|l| l.split('#').next().unwrap_or("").replace(' ', "") == "big=true");
    println!("cargo:rustc-link-arg=-T{}", if big { "app-big.x" } else { "app.x" });
    println!("cargo:rerun-if-changed=../sdk/app.x");
    println!("cargo:rerun-if-changed=../sdk/app-big.x");
    println!("cargo:rerun-if-changed=Cargo.toml");
}
