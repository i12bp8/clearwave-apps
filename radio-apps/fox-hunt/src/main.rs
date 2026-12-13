// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    r.tune(r.frequency(), clearwave_app::Modulation::Fm);
    let mut samples = [0u8; 60];
    let mut peak = 0;
    let mut paused = false;
    loop {
        match r.key() {
            Some(Key::Exit | Key::F) => return,
            Some(Key::Menu) => paused = !paused,
            Some(Key::Star) => {
                samples.fill(0);
                peak = 0;
            }
            _ => {}
        }
        let raw = r.rssi();
        if !paused {
            samples.rotate_left(1);
            samples[59] = level(raw) / 4;
            peak = peak.max(raw);
        }
        begin(r, b"FOX HUNT", if paused { b"HOLD" } else { b"LIVE" });
        number(r, 4, 11, Font::Normal, dbm(raw));
        tiny(r, 39, 13, b"dBm  PEAK");
        number(r, 88, 11, Font::Normal, dbm(peak));
        for (i, h) in samples.iter().enumerate() {
            r.fill(4 + i as u8 * 2, 53 - *h, 1, *h, true);
        }
        hint(r, b"M HOLD   * RESET");
        r.delay_ms(50);
    }
}
