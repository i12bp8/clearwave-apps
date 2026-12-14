<a href="https://i12bp8.github.io/clearwave-site/lab/#create"><img width="100%" alt="ClearWave apps for the Quansheng UV-K5(8) V3" src="cover.svg"></a>

<p align="center">
  <strong>Open-source radio apps and a Rust SDK for ClearWave</strong>
</p>

<p align="center">
  <a href="https://github.com/i12bp8/clearwave-apps/actions/workflows/check.yml"><img alt="Build status" src="https://github.com/i12bp8/clearwave-apps/actions/workflows/check.yml/badge.svg?branch=main"></a>
  <a href="https://github.com/i12bp8/clearwave-firmware/releases"><img alt="Experimental beta" src="https://img.shields.io/badge/firmware-experimental%20beta-ff893f?labelColor=203434"></a>
  <a href="LICENSE"><img alt="Apache 2.0 license" src="https://img.shields.io/badge/license-Apache%202.0-88c7b5?labelColor=203434"></a>
</p>

<p align="center">
  <strong><a href="https://i12bp8.github.io/clearwave-site/lab/#create">Get the Rust SDK →</a></strong><br>
  <sub><a href="https://i12bp8.github.io/clearwave-site/lab/#apps">Catalog</a> &nbsp; · &nbsp; <a href="https://i12bp8.github.io/clearwave-site/docs.html#doc-build">App guide</a> &nbsp; · &nbsp; <a href="https://github.com/i12bp8/clearwave-firmware">Firmware</a> &nbsp; · &nbsp; <a href="https://github.com/i12bp8/clearwave-apps/blob/main/CONTRIBUTING.md">Contribute</a></sub>
</p>

> [!CAUTION]
> **Only transmit where your licence allows it.** The default build is receive-only. You alone are responsible for any transmission:
> use only the frequencies, power levels and modes that your amateur radio licence,
> or a licence-free service such as PMR446, permits in your country. Unlicensed
> transmission can interfere with emergency, aviation and maritime services and can
> lead to fines or confiscation of equipment. See the
> [transmit guide](https://github.com/i12bp8/clearwave-firmware/blob/main/docs/transmit.md).

## Try the apps

[Try FM Radio](https://i12bp8.github.io/clearwave-site/?demo=fm-radio) or see the [SDK runtime guide](radio-apps/sdk/RUNTIME.md). The simulator and Radio Lab use one catalog built from this repository. Only packages with an owner-reviewed digest carry the Tested label.

### FM Radio

Open [Apps in Lab](https://i12bp8.github.io/clearwave-site/lab/#apps) to add FM Radio. Press M then 5 on your radio. The button guide shows how to seek a station, scan the band and save favorites.

[FM Radio source](radio-apps/fm-radio/src/main.rs) · [Button metadata](radio-apps/fm-radio/Cargo.toml)

### Spectrum

[Try Spectrum](https://i12bp8.github.io/clearwave-site/?demo=spectrum) or [view the source](radio-apps/spectrum/). Use Up and Down to tune. Press M for FM listening, peak selection, span, waterfall and freeze. EXIT goes back.

Native apps have full access to the radio. Only install software you trust.

Classic apps have 4,092 bytes of code and 4,000 bytes of assets. Big apps restart into app mode and share 8,093 bytes between code and assets. The RAM image can reach 9 KiB including zero-initialized data. API 5 lets multiple installed modules share a single RAM window.

## Build locally

From the repository or SDK archive root, install Rust through rustup,
Python 3.11 or newer, and GNU Arm Embedded binutils on PATH.
On Ubuntu the binutils package is `binutils-arm-none-eabi`.

```sh
rustup toolchain install 1.92.0 --profile minimal --target thumbv6m-none-eabi
bash tools/build_apps.sh
```

Builds go to `target/app-candidates/`. Each merged app is included in both the simulator and Lab on the next successful site build. Open **Apps → Test a local app** in Lab and choose one trusted package to see its SHA-256. Test the exact package before pushing or requesting a listing. Each changed binary needs a new version and hardware review. FM Radio uses a pinned build, so rebuilding from main can produce a different digest.
Builds are offline once Rust is installed. No programming cable is needed.

## Add an app

1. Run `python3 tools/clearapp.py new Laps --github YOUR_LOGIN`. Update the package name,
   binary name, description and display title. The package and directory names must match.
   Set `github = "your-username"` under `[package.metadata.clearwave]` in the
   app’s `Cargo.toml`. Use the author’s GitHub login without the @ sign.
   Radio Lab links it to the author’s profile. Set `category` to Audio, Decode,
   Explore or Measure and describe keys in `controls` (up to 160 characters).
   Replace or remove the sample’s `preview.pbm`. Use a binary P4 capture with
   a 128 × 64 bitmap. The capture is for Lab and does not use radio flash.
2. Run `cargo generate-lockfile --offline`
   from `radio-apps`, then build from the root.
3. Keep the display title stable and increase the package version for each release.
   Use a semantic version that fits in eight ASCII bytes, such as `1.2.0`.
   Radio Lab offers Update only for a newer version. Test EXIT,
   include a screen capture and report the code size in your pull request.
   Submit sources and required assets. New builds are experimental until their exact digest has been reviewed.

See [submission guidelines](https://github.com/i12bp8/clearwave-apps/blob/main/CONTRIBUTING.md)
for test fixtures and review criteria.

---

**Development disclosure** · Agentic AI helped develop the firmware, SDK, apps and tests.

## Button guides

In the app manifest under `[package.metadata.clearwave]`, add one row per action. Lab shows the keycaps in the Apps tab. Multiple keys are alternatives unless `sequence = true`. For a key with several uses, describe when each applies.

```toml
buttons = [
    { keys = ["UP", "DOWN"], action = "Browse stations." },
    { keys = ["0–9", "M"], sequence = true, action = "Enter a frequency and confirm." },
]
```

The catalog stores these rows separately from the executable. Older entries can use the plain `controls` summary.
