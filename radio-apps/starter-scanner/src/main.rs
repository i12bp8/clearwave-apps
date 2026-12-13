// SPDX-License-Identifier: Apache-2.0
//! Scanner starter: a small spectrum sweep you can copy and grow.
//!
//! What it shows
//! - Batch eight measurements with sweep, or tune one at a time on older radios.
//! - Drawing: one bar per step with `fill`, plus the SDK `panel` layout.
//! - Input: read keys without blocking so the sweep keeps running.
//! - Audio: `speaker(true)` to listen at the cursor, and off again.
//!
//! The sweep is centred on the frequency the radio was on when the app
//! started (`frequency()`), so open it from a channel you care about.
//!
//! Rules every app follows (see `sdk/src/lib.rs`):
//! - No `static` or global state: everything lives on the stack in `main`.
//! - All code must fit the 4,092-byte RAM window, so keep it simple.
//! - Return from `main` to go back to the Apps menu. The radio restores its
//!   own tuning afterwards, but turn the speaker off yourself.
#![no_std]
#![no_main]

use clearwave_app::{Key, Modulation, Radio, panel::*};

clearwave_app::entry!(main);

/// Bars across the screen: 32 bars of 4 pixels fill all 128 columns.
const BARS: usize = 32;

fn main(r: Radio) {
    // Channel spacings in 10 Hz units (the SDK's frequency unit):
    // 12.5 kHz, 25 kHz and 100 kHz. Span = spacing × 32 bars.
    let spacings = [1250u32, 2500, 10000];
    let mut spacing = 0;

    let mut bars = [0u16; BARS]; // last raw RSSI per bar, 0..511
    let mut next = 0; // the bar the sweep measures next
    let mut cursor = BARS / 2; // selected bar
    let mut listening = false;
    let mut audio_at = None;
    let center = r.frequency();
    let batch = r.level() >= 3 && r.tune(center, Modulation::Fm);

    loop {
        // 1. Work out the band. Clamp so the whole sweep stays inside the
        //    receiver's range (18–1300 MHz); `tune` refuses anything else.
        let step = spacings[spacing];
        let start = center
            .saturating_sub(step * BARS as u32 / 2)
            .clamp(1_800_000, 130_000_000 - step * BARS as u32);
        let at = |bar: usize| start + bar as u32 * step;

        // 2. Handle one key. `key()` returns None straight away when
        //    nothing was pressed, so the loop never stalls here.
        match r.key() {
            Some(Key::Exit) => {
                r.speaker(false);
                return;
            }
            Some(Key::Up) => cursor = (cursor + 1).min(BARS - 1),
            Some(Key::Down) => cursor = cursor.saturating_sub(1),
            Some(Key::Star) => {
                // Index of the strongest bar.
                cursor = (0..BARS).max_by_key(|&i| bars[i]).unwrap_or(cursor);
            }
            Some(Key::Digit(1)) => {
                spacing = (spacing + 1) % spacings.len();
                bars = [0; BARS]; // the old bars belong to another band
                next = 0;
            }
            Some(Key::Menu) => {
                listening = !listening;
                if !listening {
                    r.speaker(false);
                    audio_at = None;
                }
            }
            _ => {}
        }

        // 3. Retuning mutes the receiver. Open audio after a successful
        //    tune and keep it uninterrupted while the cursor stays put.
        if listening {
            let f = at(cursor);
            if audio_at != Some(f) {
                r.speaker(false);
                if r.tune(f, Modulation::Fm) {
                    r.speaker(true);
                    audio_at = Some(f);
                } else {
                    audio_at = None;
                    listening = false;
                }
            }
            r.delay_ms(20);
            if listening {
                bars[cursor] = r.rssi();
            }
        } else {
            // Level 3 can return early for a key. Resume at the first unread
            // bar. Fall back to the original single reading if unavailable.
            let end = (next + 8).min(BARS);
            let count = if batch {
                r.sweep(at(next), step, &mut bars[next..end], 1000)
            } else {
                0
            };
            if count == 0 {
                bars[next] = read(r, at(next));
            }
            next = (next + count.max(1)) % BARS;
        }

        // 4. Draw the whole frame, then `present` (inside `hint`).
        begin(r, b"SCANNER", if listening { b"LISTEN" } else { b"SWEEP" });
        let x = frequency(r, 2, 11, at(cursor));
        tiny(r, x + 4, 13, b"MHZ");
        // Signal strength at the cursor in dBm (about half-dB steps).
        number(r, 100, 11, clearwave_app::Font::Normal, dbm(bars[cursor]));

        for (i, &raw) in bars.iter().enumerate() {
            // `level` maps raw RSSI to 0..120; divide to fit rows 22..52.
            let h = (level(raw) / 4).clamp(1, 30);
            let x = i as u8 * 4;
            r.fill(x, 52 - h, 3, h, true);
        }
        // A small caret under the selected bar, and a sweep marker.
        r.fill(cursor as u8 * 4, 53, 3, 2, true);
        if !listening {
            r.fill(next as u8 * 4 + 1, 21, 1, 1, true);
        }
        hint(r, b"UP/DN M LISTEN 1 STEP *");
    }
}
