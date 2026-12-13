# API 5 development guide

Declare `api = 5` under `[package.metadata.clearwave]`. An older image rejects these packages. All modules are trusted native code with hardware access. CRCs detect damage and provide no isolation or authentication.

## Larger programs

Give each screen or processing stage a separate big package with `big = true`. Use titles such as `Pulse.Scope` and `Pulse.Log` with the same prefix before the first dot. Each needs its own 8 KiB slot. Each big module still has at most 8,093 bytes of code plus assets under the packager's conservative alignment rule and a 9 KiB RAM image including zeroed data. The loader also requires 2 KiB of stack headroom. It copies one module into RAM at a time. This is most useful for switching modes. Keep time-critical processing together.

Drop capture, call `r.next_module("Pulse.Log")` and return from main on success. The firmware releases peripherals and checks the next image before running it. Pointers, stack frames and transmit permission do not carry over. A prefix is a naming convention. Use `mount(title)` and `read_mount(offset, out)` for a checked read-only asset bank without launching that package. A mount returns its size or zero.

For a small handoff, `post(channel, bytes)` accepts 1–24 bytes when the single shared mailbox is empty. `take(channel, out)` consumes the message only on a matching channel with enough space. Handle a false return from post. Coordinate channel numbers with other authors. Any app can read a known channel. Never store secrets. A hardware reset, including entry into or exit from big app mode, clears volatile services. Module switches inside app mode preserve them.

## Capture and events

Tune an audio profile first. Keep the handle from `r.stream(8000)` alive and read into `[i16; 32]`. Supported sample rates in Hz are 8000, 9600, 12000, 16000, 19200, 24000 and 38400. The timer drives ADC DMA into two 32-sample halves. At 8 kHz service each half within 4 ms. A failed read can mean a missed block. Discard partial decoder state on overruns. Drop the handle before storage, module changes or transmission. Battery measurements may be stale during capture. Hardware timing and audio quality still need bench verification.

`tone_power(&mut pcm, coefficient)` measures a single frequency in 1–192 centered 12-bit samples. Use rounded 16384 × cos(2πf / sample_rate), limited to ±16000. Values outside this range return zero. The result is relative power, with fixed-point scaling.

`timer(ms)` sets one periodic timer up to a day. `watch(raw)` latches the highest observed receiver reading at or above the threshold up to 511. Zero disables each. These are shared firmware services. Disable them when finished. `wait_ready(channel, timeout_ms)` returns key, message, timer, audio and peak information. Zero timeout polls once. Missed timer ticks coalesce. The SDK checks at 1 ms intervals during waits. Receiver sampling is opportunistic during normal receive and cooperative calls. No app runs concurrently or survives a reset.

## Files and profiling

`file_count()` reports 0–31 files depending on free header-sector space. Choose indexed files of up to 120 bytes or a flat directory with `save_named`, `load_named` and `delete_named`. Names take 1–16 UTF-8 bytes without NUL and leave 104 bytes for data. Avoid mixing formats. Save only on explicit request. Each change stages a sector rewrite, so avoid logs written on every sample. Stop after a failed write. Updates and removal erase these files. Keep the existing 32-byte settings store for preferences that need to survive updates.

`profile()` samples elapsed cycles, context accesses, minimum free stack sampled at firmware calls, capture overruns and requested delay cycles. Compare two samples less than 89 seconds apart with `active_percent` to estimate time outside explicit delays. It cannot measure power, true idle time or deepest stack use. The simulator uses modeled cycles and generated audio. Its file data lasts only in the current session.
