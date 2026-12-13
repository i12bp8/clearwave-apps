// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

use clearwave_app::dsp;
mod detect;

fn main(r: Radio) {
    let mut wpm = 12;
    let mut reader = detect::Reader::default();
    let mut line = [b' '; 16];
    let mut history = [false; 62];
    let mut last = r.now_ms();
    audio::<96>(r, |s, key| {
        match key {
            Some(Key::Up) => wpm = (wpm + 1).min(30),
            Some(Key::Down) => wpm = (wpm - 1).max(5),
            Some(Key::Star) => {
                line.fill(b' ');
                history.fill(false);
                reader = Default::default();
            }
            _ => {}
        }
        let now = r.now_ms();
        let high = detect::tone(s);
        if let Some(ch) = reader.tick(now, high, 1200 / wpm) {
            line.rotate_left(1);
            line[15] = ch;
        }
        if now.wrapping_sub(last) < 30 && key.is_none() {
            return;
        }
        last = now;
        begin(r, b"MORSE LENS", b"FM 700 HZ");
        let x = number(r, 3, 14, Font::Normal, wpm as i32);
        tiny(r, x + 3, 16, b"WPM");
        r.text(78, 14, Font::Normal, &reader.symbols(), true);
        history.rotate_left(1);
        history[61] = high;
        for (i, &on) in history.iter().enumerate() {
            r.fill(
                2 + i as u8 * 2,
                if on { 28 } else { 34 },
                2,
                if on { 7 } else { 1 },
                true,
            );
        }
        if line.iter().all(|v| *v == b' ') {
            tiny(r, 3, 44, b"WAITING FOR MORSE");
        } else {
            r.text(3, 42, Font::Normal, &line, true);
        }
        hint(r, b"UP/DN SPEED   * CLEAR");
    });
}
