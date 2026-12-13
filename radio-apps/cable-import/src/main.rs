// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    begin(r, b"CABLE IMPORT", b"CHIRP");
    r.text(5, 16, Font::Normal, b"Import channels", true);
    tiny(r, 5, 34, b"ACTIVE BANK ONLY");
    hint(r, b"M REVIEW");
    loop {
        match r.key() {
            Some(Key::Menu) => {
                r.review_import();
                return;
            }
            Some(Key::Exit | Key::F) => return,
            _ => r.delay_ms(10),
        }
    }
}
