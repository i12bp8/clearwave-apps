# FM Radio 0.3.0

Try [FM Radio in the simulator](https://i12bp8.github.io/clearwave-site/?demo=fm-radio) or open [Apps in Radio Lab](https://i12bp8.github.io/clearwave-site/lab/#apps). Press M then 5 on your radio to open Apps.

**Press M on No station to find a station.** Side 1 seeks the next station at any time during playback. You can also enter a known frequency directly. For a map, press Side 2. A sweep visits 441 positions across 64.0–108.0 MHz, starting just above the current station and wrapping once. Allow roughly 75–90 seconds without music. M tries the current frequency and EXIT cancels back to the original. A completed sweep tunes the strongest station that passed the tuner’s lock check. No station found returns to the original frequency.

The dial shows a 4 MHz window around the pointer. Heights come from the FM tuner. A cap marks a lock. During playback only the tuned position updates. Neighboring measurements stay in memory until rescanned or the app closes. After moving to another area, scan again.

| Key | Action |
| --- | --- |
| Up / Down | Jump between peaks after a scan or move 100 kHz in fine mode |
| F | Switch between peaks and fine tuning when stations are available |
| M | Find a station when quiet. During playback, add or remove a favorite. With all 15 slots occupied, remove a favorite first |
| ✱ | Next favorite, or backspace during entry |
| Digits, M | Enter tenths of MHz. For example, 995 then M tunes 99.5 MHz |
| EXIT | Cancel an entry or scan, otherwise save favorites and the last frequency and return to the radio |

## Implementation and tests

API 2 handles startup. The app selects the VHF receive input using the BK4829 bus on PB8, PB9 and PF9, following Fusion v7.0.0 App/app/fm.c and ClearWave receive.rs. It uses ClearWave's own V3 BK1080 bus routines on PF5/PF6 and PA8 for speaker control. The band offsets follow Fusion App/driver/bk1080.c. The [BK1080 v3.2 data sheet](https://offer-product.oss-cn-beijing.aliyuncs.com/product/offer/attachment/2855107120/file/subPdf_700942_316572_20231104-152355990.pdf) describes the mono setting, output level and tune-complete handshake. The app selects mono and reduces full-scale output by 6 dB. It waits for two good readings before opening audio and tolerates a single missed reading. A lock indicates acceptable tuner measurements. It cannot confirm intelligible audio. The firmware remains responsible for shutdown. The compact memory helpers match firmware/native/src/memory.s.

Run bash tools/build_apps.sh from the combined repository. Run tools/test_fm.py with the ARM bench Python, then repeat with --transmit for the other virtual image. The test uses synthetic stations and saves target/fm-peaks.pbm. The preview is a capture of this test. Physical reception, scan time and sound quality are unverified. Local stations outside the tuning range or between steps may be missed.
