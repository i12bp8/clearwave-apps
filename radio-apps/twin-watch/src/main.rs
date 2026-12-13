// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    let a = r.frequency();
    let mut b = if a <= 129_998_750 { a + 1250 } else { a - 1250 };
    let mut peak = [0; 2];
    let mut raw = [0; 2];
    let mut i = 0;
    loop {
        match r.key() {
            Some(Key::Exit) => break,
            Some(Key::Star) => peak.fill(0),
            Some(k @ (Key::Up | Key::Down)) => {
                b = if k == Key::Up {
                    (b + 1250).min(130_000_000)
                } else {
                    (b - 1250).max(1_800_000)
                };
                peak[1] = 0;
                i = 1;
            }
            _ => {}
        }
        raw[i] = read(r, [a, b][i]);
        peak[i] = peak[i].max(raw[i]);
        begin(r, b"TWIN WATCH", b"FM / DBM");
        for (j, f) in [a, b].into_iter().enumerate() {
            let y = 12 + j as u8 * 22;
            r.fill(2, y, 10, 9, i == j);
            r.text(5, y + 2, Font::Tiny, &[b'A' + j as u8], i != j);
            frequency(r, 18, y, f);
            number(r, 98, y, Font::Normal, dbm(raw[j]));
            r.fill(3, y + 13, level(raw[j]), 3, true);
            r.fill(3 + level(peak[j]), y + 11, 1, 7, true);
        }
        hint(r, b"UP/DN B   * RESET");
        i ^= 1;
        r.delay_ms(65);
    }
}
