// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

use clearwave_app::Modulation;
fn main(r: Radio) {
    if !r.tune(r.frequency(), Modulation::Fm) {
        return;
    }
    let mut bins = [0u16; 30];
    let mut hold = false;
    loop {
        match r.key() {
            Some(Key::Exit) => break,
            Some(Key::Menu) => hold = !hold,
            Some(Key::Star) => {
                bins.fill(0);
                hold = false;
            }
            _ => {}
        }
        if !hold {
            let i = (r.rssi().saturating_sub(40) / 8).min(29) as usize;
            bins[i] += 1;
            if bins[i] >= 4096 {
                for n in &mut bins {
                    *n /= 2;
                }
            }
        }
        let max = *bins.iter().max().unwrap() as u32;
        let mut p10 = bins.iter().map(|&v| v as u32).sum::<u32>().div_ceil(10);
        begin(r, b"NOISE LAB", if hold { b"HOLD" } else { b"FM / DBM" });
        tiny(r, 2, 12, b"FLOOR");
        tiny(r, 72, 12, b"PEAK BIN");
        for (i, &n) in bins.iter().enumerate() {
            let x = 4 + i as u8 * 4;
            if p10 != 0 && n as u32 >= p10 {
                number(r, 29, 12, Font::Tiny, i as i32 * 4 - 138);
                r.fill(x, 19, 3, 2, true);
            }
            p10 = p10.saturating_sub(n as u32);
            let h = (n as u32 * 22 / max.max(1)) as u8;
            if h != 0 {
                r.fill(x, 44 - h, 3, h, true);
            }
        }
        let mode = bins.iter().position(|&n| n as u32 == max).unwrap_or(0);
        number(r, 106, 12, Font::Tiny, mode as i32 * 4 - 138);
        r.fill(3, 44, 121, 1, true);
        tiny(r, 2, 48, b"-140");
        tiny(r, 59, 48, b"-80");
        tiny(r, 111, 48, b"-20");
        hint(
            r,
            if hold {
                b"M LIVE   * RESET"
            } else {
                b"M HOLD   * RESET"
            },
        );
        r.delay_ms(65);
    }
}
