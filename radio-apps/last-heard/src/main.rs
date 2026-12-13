// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    let mut pos = 0;
    let mut listen = false;
    loop {
        let f = r.activity(pos);
        begin(
            r,
            b"LAST HEARD",
            if listen { b"LISTEN" } else { b"HISTORY" },
        );
        if f == 0 {
            r.text(5, 25, Font::Normal, b"No calls yet", true);
        } else {
            number(r, 4, 15, Font::Tiny, 1 + pos as i32);
            frequency(r, 15, 29, f);
        }
        hint(r, b"UP DOWN   M LISTEN");
        loop {
            match r.key() {
                Some(Key::Exit | Key::F) => return,
                Some(Key::Up) if pos > 0 => pos -= 1,
                Some(Key::Down) if r.activity(pos + 1) != 0 => pos += 1,
                Some(Key::Menu) if f != 0 => {
                    listen = !listen;
                    if listen {
                        r.tune(f, clearwave_app::Modulation::Fm);
                    }
                    r.speaker(listen);
                    break;
                }
                _ => {
                    r.delay_ms(10);
                    continue;
                }
            }
            r.speaker(false);
            listen = false;
            break;
        }
    }
}
