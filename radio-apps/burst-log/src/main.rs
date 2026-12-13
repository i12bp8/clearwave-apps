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
    let mut gate = -100;
    let mut rows = [(0u32, 0u32, 0u16); 3];
    let mut active = false;
    let mut count = 0i32;
    loop {
        match r.key() {
            Some(Key::Exit) => break,
            Some(Key::Up) => gate = (gate + 2).min(-30),
            Some(Key::Down) => gate = (gate - 2).max(-140),
            Some(Key::Star) => {
                count = 0;
                active = false;
                rows.fill((0, 0, 0));
            }
            _ => {}
        }
        let now = r.now_ms();
        let raw = r.rssi();
        if active && now.wrapping_sub(rows[0].1) > 300 {
            active = false;
        }
        if dbm(raw) >= gate {
            if !active {
                rows.rotate_right(1);
                rows[0] = (now, now, raw);
                active = true;
                count += 1;
            }
            rows[0].1 = now;
            rows[0].2 = rows[0].2.max(raw);
        }
        begin(r, b"BURST LOG", if active { b"ACTIVE" } else { b"WAITING" });
        tiny(r, 3, 12, b"GATE");
        number(r, 24, 12, Font::Tiny, gate);
        tiny(r, 47, 12, b"DBM");
        tiny(r, 73, 12, b"HITS");
        number(r, 96, 12, Font::Tiny, count);
        tiny(r, 3, 22, b"AGO S     LEN MS    PEAK DBM");
        if count == 0 {
            r.text(4, 36, Font::Normal, b"No bursts yet", true);
        }
        for (i, &(start, end, peak)) in rows.iter().enumerate().take(count.min(3) as usize) {
            let y = 30 + 8 * i as u8;
            number(r, 3, y, Font::Tiny, (now.wrapping_sub(end) / 1000) as i32);
            number(r, 43, y, Font::Tiny, end.wrapping_sub(start) as i32);
            number(r, 84, y, Font::Tiny, dbm(peak));
            r.fill(103, y + 1, level(peak) / 5, 3, true);
        }
        hint(r, b"UP/DN GATE   * CLEAR");
        r.delay_ms(60);
    }
}
