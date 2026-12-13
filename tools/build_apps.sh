#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
# Build the installable apps in radio-apps/, package them, and write the
# private candidate list (target/app-candidates/).
set -euo pipefail
root=$(cd -- "$(dirname -- "$0")/.." && pwd -P)
if [[ -x "$root/.reference/cargo-home/bin/cargo" ]]; then
    export CARGO_HOME="$root/.reference/cargo-home" RUSTUP_HOME="$root/.reference/rustup-home"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
# Keep build paths out of public images and panic locations.
# Each app's build script picks its linker script (app.x, or app-big.x for big apps).
export RUSTFLAGS="-Ctarget-cpu=cortex-m0plus -Crelocation-model=static --remap-path-prefix=$root=/clearwave"
export SOURCE_DATE_EPOCH=0
(cd "$root/radio-apps" && cargo build --locked --offline --release)
out="$root/target/app-candidates"
mkdir -p "$out"
python3 "$root/tools/app_catalog.py" "$root/radio-apps" "$out"
