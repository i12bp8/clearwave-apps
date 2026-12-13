// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

use clearwave_app::dsp;
mod detect;
use detect::KEYS;
fn main(r: Radio) {
    let mut history = [b' '; 16];
    let (mut prev, mut active, mut hold) = (None, None, false);
    audio::<192>(r, |s, key| {
        match key {
            Some(Key::Menu) => hold = !hold,
            Some(Key::Star) => history.fill(b' '),
            _ => {}
        }
        if !hold {
            let pair = detect::pair(s);
            if pair == prev && active != pair {
                if let Some(i) = pair {
                    history.rotate_left(1);
                    history[15] = KEYS[i];
                }
                active = pair;
            }
            prev = pair;
        }
        begin(r, b"TONE PAD", if hold { b"HOLD" } else { b"DTMF RX" });
        for (i, k) in KEYS.iter().enumerate() {
            let (x, y) = (2 + i as u8 % 4 * 14, 12 + i as u8 / 4 * 10);
            let on = active == Some(i);
            if on {
                r.fill(x, y - 1, 12, 9, true);
            }
            r.text(x + 4, y, Font::Normal, &[*k], !on);
        }
        r.fill(59, 12, 1, 40, true);
        tiny(r, 64, 15, b"LAST 16");
        tiny(r, 64, 26, &history[..8]);
        r.text(64, 36, Font::Normal, &history[8..], true);
        hint(
            r,
            if hold {
                b"M LIVE   * CLEAR"
            } else {
                b"M HOLD   * CLEAR"
            },
        );
    });
}
