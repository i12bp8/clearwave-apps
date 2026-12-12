<a href="https://i12bp8.github.io/clearwave-site/lab/#create"><img width="100%" alt="ClearWave apps for the Quansheng UV-K5(8) V3" src="cover.svg"></a>

<p align="center">
  <strong>Open-source receiver apps and a Rust SDK for ClearWave</strong>
</p>

<p align="center">
  <a href="https://github.com/i12bp8/clearwave-apps/actions/workflows/check.yml"><img alt="Build status" src="https://github.com/i12bp8/clearwave-apps/actions/workflows/check.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/i12bp8/clearwave-firmware/releases"><img alt="Experimental beta" src="https://img.shields.io/badge/firmware-experimental%20beta-ff893f?labelColor=203434"></a>
  <a href="LICENSE"><img alt="Apache 2.0 license" src="https://img.shields.io/badge/license-Apache%202.0-88c7b5?labelColor=203434"></a>
</p>

<p align="center">
  <strong><a href="https://i12bp8.github.io/clearwave-site/lab/#create">Open the script editor →</a></strong><br>
  <sub><a href="https://i12bp8.github.io/clearwave-site/lab/#apps">Catalog</a> &nbsp; · &nbsp; <a href="https://i12bp8.github.io/clearwave-site/docs.html#doc-apps">App guide</a> &nbsp; · &nbsp; <a href="https://github.com/i12bp8/clearwave-firmware">Firmware</a> &nbsp; · &nbsp; <a href="https://github.com/i12bp8/clearwave-apps/blob/main/CONTRIBUTING.md">Contribute</a></sub>
</p>

> [!CAUTION]
> **Only transmit where your licence allows it.** These apps only receive, but the
> radio they run on can transmit. You alone are responsible for any transmission:
> use only the frequencies, power levels and modes that your amateur radio licence,
> or a licence-free service such as PMR446, permits in your country. Unlicensed
> transmission can interfere with emergency, aviation and maritime services and can
> lead to fines or confiscation of equipment. See the
> [transmit guide](https://github.com/i12bp8/clearwave-firmware/blob/main/docs/transmit.md).

## Pick a starting point

Try **Channel Scout** in Radio Lab. Press ↑ and change the signal slider to
test your screen with no cable. Save an editable `.cw` file or download a
compiled `.cwa` package. The browser and the radio share the
[script engine](radio-apps/script/src/engine.rs).

| Example | What it does | Where to start |
| --- | --- | --- |
| Signal Meter | Displays signal history and peak hold | [Keypad and drawing](radio-apps/signal-meter/src/main.rs) |
| AIS RX | Reads selected vessel position reports on one AIS channel at a time | [Frame decoder](radio-apps/ais/src/decoder.rs) |
| SSTV RX | Draws monochrome Robot and PD pictures line by line | [Image decoder](radio-apps/sstv/src/decoder.rs) |

> [!IMPORTANT]
> The receivers have software tests only. Never use AIS RX for navigation.
> Native apps run with full device access. Review code before installing.

**64 slots** at most, **4,092 bytes** of code and **4,000 bytes** of assets per
app. At capacity, a matching title can still be updated. Protected slots stay
untouched. The SDK provides receive operations only.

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

See [submission guidelines](https://github.com/i12bp8/clearwave-apps/blob/main/CONTRIBUTING.md)
for test fixtures and review criteria.

---

**Development disclosure** · Agentic AI helped develop the firmware, SDK, apps and tests.
