# ClearWave apps

Build a receiver app for the 128 × 64 display on a Quansheng UV-K5(8) V3.
Start with [Signal Meter](radio-apps/signal-meter/src/main.rs) for tuning and drawing,
[AIS RX](radio-apps/ais/src/decoder.rs) for packet decoding, or
[SSTV RX](radio-apps/sstv/src/decoder.rs) for line-by-line images.
[Lab scripts](radio-apps/script/src/engine.rs) run the same instructions on the device and in WebAssembly.

[Try Radio Lab](https://i12bp8.github.io/clearwave-site/lab/#create) · [App guide](https://i12bp8.github.io/clearwave-site/docs.html#doc-apps) · [Firmware](https://github.com/i12bp8/clearwave-firmware)

## Build locally

From the repository or SDK archive root, install Rust through rustup,
Python 3.11 or newer, and GNU Arm Embedded binutils on PATH.
On Ubuntu the binutils package is `binutils-arm-none-eabi`.

```sh
rustup toolchain install 1.92.0 --profile minimal --target thumbv6m-none-eabi
bash tools/build_apps.sh
```

Open `simulator/web/apps/catalog.json` for names, versions, package sizes and checksums.
Builds are offline once Rust is installed. No programming cable is needed.

## Add an app

1. Copy `radio-apps/signal-meter` to a new directory. Update the package name,
   binary name, description and display title. The package and directory names must match.
2. Add the directory to `radio-apps/Cargo.toml`. Run `cargo generate-lockfile --offline`
   from `radio-apps`, then build from the root.
3. Keep the display title stable. It identifies an app during updates. Test EXIT,
   include a screen capture and report the code size in your pull request.
   Submit sources and required assets. The catalog is generated after review.

Native code runs with device privileges. The SDK offers receive operations only.
Review hardware access and provenance before trusting an app. The 4,092-byte code
limit excludes up to 4,000 bytes of read-only assets. Leave room on the shared stack.
The examples have been exercised in software. Radio reception still needs field testing.

## Development disclosure

Agentic AI assisted with development of the firmware, SDK, apps and tests.
