#!/usr/bin/env bash
# SPDX-License-Identifier: Apache-2.0
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -x .reference/cargo-home/bin/cargo ]]; then
    export CARGO_HOME="$PWD/.reference/cargo-home" RUSTUP_HOME="$PWD/.reference/rustup-home"
    export PATH="$CARGO_HOME/bin:$PATH"
fi
mkdir -p target
rustc --edition 2024 --test radio-apps/widgets/src/lib.rs -o target/widget-tests
target/widget-tests
rustc --edition 2024 --test radio-apps/tests.rs -o target/app-tests
target/app-tests
