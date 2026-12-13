// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

use clearwave_app::Modulation;

fn main(r: Radio) {
    let home = r.frequency();
    let mut best = [(0u16, 0u32); 3];
    let mut bin = 0u32;
    let mut selected = 0usize;
    let mut listen = false;
    loop {
        match r.key() {
            Some(Key::Exit) => {
                r.speaker(false);
                break;
            }
            Some(Key::Star) => {
                r.speaker(false);
                best.fill((0, 0));
                bin = 0;
                selected = 0;
                listen = false;
            }
            Some(Key::Up) if !listen => selected = (selected + 2) % 3,
            Some(Key::Down) if !listen => selected = (selected + 1) % 3,
            Some(Key::Menu) if best[selected].1 != 0 => {
                listen = !listen;
                if listen {
                    r.tune(best[selected].1, Modulation::Fm);
                }
                r.speaker(listen);
            }
            _ => {}
        }
        if bin < 31 && !listen {
            let f = home + bin * 1250 - 15 * 1250;
            let mut item = (read(r, f), f);
            for slot in &mut best {
                if item.0 > slot.0 {
                    core::mem::swap(slot, &mut item);
                }
            }
            bin += 1;
        } else {
            r.delay_ms(45);
        }
        begin(
            r,
            b"PEAK SCOUT",
            if listen {
                b"LISTEN"
            } else if bin == 31 {
                b"TOP 3"
            } else {
                b"SWEEP"
            },
        );
        for (i, &(raw, f)) in best.iter().enumerate() {
            let y = 12 + i as u8 * 13;
            if selected == i {
                r.fill(1, y, 3, 9, true);
            }
            if f == 0 {
                tiny(r, 8, y + 2, b"---");
                continue;
            }
            frequency(r, 8, y, f);
            let d = if selected == i && listen {
                r.rssi()
            } else {
                raw
            };
            number(r, 78, y + 2, Font::Tiny, dbm(d));
            r.fill(98, y + 3, level(d) / 4, 3, true);
        }
        r.fill(2, 52, bin as u8 * 4, 1, true);
        hint(
            r,
            if listen {
                b"M MUTE    * RESCAN"
            } else {
                b"M LISTEN  * RESCAN"
            },
        );
    }
}
