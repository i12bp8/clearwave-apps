# ClearWave apps

Build a receiver app for the 128 × 64 display on a Quansheng UV-K5(8) V3.
Start with [Signal Meter](signal-meter/src/main.rs) for tuning and drawing,
[AIS RX](ais/src/decoder.rs) for packet decoding, or
[SSTV RX](sstv/src/decoder.rs) for line-by-line images.
[Lab scripts](script/src/engine.rs) run the same instructions on the device and in WebAssembly.

[Try Radio Lab](https://i12bp8.github.io/clearwave-site/lab/#create) · [App guide](https://i12bp8.github.io/clearwave-site/docs.html#doc-apps) · [Firmware](https://github.com/i12bp8/clearwave-firmware)

Use [panel](sdk/src/panel.rs) for title, status and key hints. [DSP](sdk/src/dsp.rs)
has fixed-point tone measurements. [Audio Scope](audio-scope/src/main.rs)
shows how to acquire a block and return the ADC on exit. Scripts using the
browser’s Morse and chat prototypes are source-only. Native apps on API level 3 or later can request transmission on a transmit build. The default firmware is receive only.

## Build locally

From the repository or SDK archive root, install Rust through rustup,
Python 3.11 or newer, and GNU Arm Embedded binutils on PATH.
On Ubuntu the binutils package is `binutils-arm-none-eabi`.

```sh
rustup toolchain install 1.92.0 --profile minimal --target thumbv6m-none-eabi
bash tools/build_apps.sh
```

Builds go to `target/app-candidates/`. The candidate catalog and packages stay outside the site. Open **Apps → Test a local app** in Lab and choose one trusted package to see its SHA-256. Test the exact package before pushing or requesting a listing. A changed binary needs a new review.
Builds are offline once Rust is installed. No programming cable is needed.

## After owner testing

In the combined project, only after the owner has tested and approved a package, run `python3 tools/app_release.py --tested APP_ID SHA256` using the exact hash shown by Lab. Review the catalog diff separately. The command changes only the local allowlist. It does not push, deploy or write to a radio. Remove an entry to withdraw it. An empty list stages zero packages.

The 11 former tools are private candidates. They run in the foreground. Timers end on exit, Spectrum listens inside the app, Last heard browses recent frequencies, FM presets save in the app slot on exit, and Cable import still requires the separate local M prompt.

## Add an app

1. Copy `radio-apps/signal-meter` to a new directory. Update the package name,
   binary name, description and display title. The package and directory names must match.
   Set `github = "your-username"` under `[package.metadata.clearwave]` in the
   app’s `Cargo.toml`. Use the author’s GitHub login without the @ sign.
   Radio Lab links it to the author’s profile. Set `category` to Audio, Decode,
   Explore or Measure and describe keys in `controls` (up to 160 characters).
   Replace or remove the sample’s `preview.pbm`. Use a binary P4 capture with
   a 128 × 64 bitmap. The capture is for Lab and does not use radio flash.
2. Add the directory to `radio-apps/Cargo.toml`. Run `cargo generate-lockfile --offline`
   from `radio-apps`, then build from the root.
3. Keep the display title stable and increase the package version for each release.
   Use a semantic version that fits in eight ASCII bytes, such as `1.2.0`.
   Radio Lab offers Update only for a newer version. Test EXIT,
   include a screen capture and report the code size in your pull request.
   Submit sources and required assets. The site maintainer lists each tested digest separately.

## Choosing an app size

Native code runs with device privileges. Review hardware access and provenance
before trusting an app. Both layouts occupy one 8 KiB slot and have a
32-byte settings store.

- Classic apps have 4,092 bytes of code and up to 4,000 bytes of separate
  assets. They open without restarting. Use this for small instruments.
- Set `api = 4` and `big = true` under `[package.metadata.clearwave]` to use
  app mode. The radio restarts into the app and restarts back to Home on exit.
  Code and assets share 8,093 bytes. Code, initialized data and zeroed static
  buffers share a maximum 9 KiB RAM image. The loader can reject a smaller
  image if the stack reserve would be too small. Measure peak usage on the
  actual code paths. The loader cannot predict app stack depth.
- Process streams incrementally. For example, a 9,600 Hz 16-bit audio stream
  would consume 19,200 bytes per second. Feed the decoder as samples arrive
  and keep only the current message. App mode still needs room for firmware
  services, the screen and the stack.

## Experimental signal apps

The decoder modules ship as SDK source. They use caller-owned buffers and
do not need a new firmware ABI. Use only signals you are authorized to
receive. No live reception or physical transmission has been verified.

| App | SDK module | Input and limits |
| --- | --- | --- |
| POCSAG RX | `pocsag` | Four discriminator samples per bit. Key 1 cycles 1200, 2400 and 512 baud. Alphanumeric only. Checks BCH and parity, drops damaged pages without correction. |
| ACARS RX | `acars` | 9,600 Hz AM audio on the selected frequency. Experimental 2,400 bit/s MSK, odd parity and block check. Displays individual blocks without reassembly. |
| Air Note | `air_note`, `dtmf` | Up to 16 public characters on the same tuned frequency. The app keeps the latest received message in RAM. |
| AIS RX | Existing [position decoder](ais/src/decoder.rs) | Selected position reports only. Never rely on this for navigation. |

For the receive apps, M pauses and resumes, UP and DOWN change pages,
and EXIT closes. With Air Note, multi-tap the keypad and wait 750 ms
between letters on the same key. Star erases. M reviews the draft and
a second M requests a send. EXIT cancels review. A transmit build still
requires its own keypad approval and checks the owner's band, power,
battery and time limit. There is no automatic send, retry or reply.
Tones are audible, unauthenticated and unencrypted. CRC-8 detects some
errors. TX DONE means local completion only. Do not send sensitive data.

Protocol references include [ITU-R M.584-2](https://www.itu.int/dms_pubrec/itu-r/rec/m/r-rec-m.584-2-199711-i%21%21pdf-e.pdf)
for paging, [Stanford's ACARS lab](https://web.stanford.edu/~pauly/ee179/Lab8.html)
for MSK and [the ACARS framing summary](https://gophertrunk.org/acars.html)
for block checks. The code and synthetic test signals are original.

From the combined repository, run `tools/test_apps.sh` for generated signal
tests. After building matching development image and ELF pairs and running
`tools/build_apps.sh`, run the following in the bench environment.

```sh
python tools/check_signal_apps.py target/clearwave-native-dev.bin target/clearwave-native-dev.elf --sender target/clearwave-native-tx-dev
```

This runs two emulated radios. The test compares the sender's tone pairs
with a known note and synthesizes ideal audio at the specified durations
for the receiver. It also checks the receive-only image cannot key up.
Real audio filtering, clock drift, packet loss and range remain untested.

## Development disclosure

Agentic AI assisted with development of the firmware, SDK, apps and tests.

## Button guides

In the app manifest under `[package.metadata.clearwave]`, add one row per action. Lab shows the keycaps in the Apps tab. Multiple keys are alternatives unless `sequence = true`. For a key with several uses, describe when each applies.

```toml
buttons = [
    { keys = ["UP", "DOWN"], action = "Browse stations." },
    { keys = ["0–9", "M"], sequence = true, action = "Enter a frequency and confirm." },
]
```

The catalog stores these rows separately from the executable. Older entries can use the plain `controls` summary.

## API 5 development builds

See the [runtime guide](sdk/RUNTIME.md) for multi-slot apps, capture, shared DSP, messaging, file storage, events and profiling. These builds require matching firmware or simulator sources.

Run `bash tools/build_apps.sh`, then open the simulator with `?local=1`. Under Keyboard & simulator controls select both `target/app-candidates/pulse-scope.cwa` and `pulse-log.cwa`. Open Menu → 5 and choose Pulse.Scope. Use 1 for live statistics and M to pass the reading to Pulse.Log. In the log use M to save, 1 to reload, * to delete and 2 to return. The simulator generates a test tone when tuned to its 145.525 MHz station with signal above zero. Simulated files disappear on page reload.

The headless runner accepts companion packages with `add_package`. Run `cargo test --manifest-path simulator/runner/Cargo.toml` after building the candidates. The optional Chromium test uses `CW_TEST_PULSE=1 node simulator/browser.test.mjs --preview` after building the preview.
