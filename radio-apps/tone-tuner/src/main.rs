// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

mod note;
fn main(r: Radio) {
    let (mut hold, mut fixed, mut tone) = (false, false, None);
    audio::<480>(r, |s, key| {
        match key {
            Some(Key::Menu) => hold = !hold,
            Some(Key::Star) => fixed = !fixed,
            _ => {}
        }
        if !hold {
            tone = clearwave_app::dsp::pitch(s);
        }
        begin(r, b"TONE TUNER", if hold { b"HOLD" } else { b"FM AUDIO" });
        for x in (4..=124).step_by(6) {
            r.fill(x, 43, 1, if x == 64 { 10 } else { 4 }, true);
        }
        if let Some(hz) = tone {
            let x = number(r, 5, 16, Font::Big, hz as i32);
            tiny(r, x + 2, 25, b"HZ");
            let (label, target) = if fixed {
                (&b"1 kHz"[..], 1000)
            } else {
                note::nearest(hz)
            };
            r.text(89, 18, Font::Normal, label, true);
            let dx = ((hz as i32 - target) * 1800 / target).clamp(-59, 59);
            let x = (64 + dx) as u8;
            r.fill(x - 2, 36, 5, 3, true);
            r.fill(x, 39, 1, 3, true);
        } else {
            r.text(7, 18, Font::Normal, b"Find a steady tone", true);
            tiny(r, 7, 31, b"LISTENING ON FM");
        }
        hint(
            r,
            if fixed {
                b"M HOLD   * MUSIC"
            } else {
                b"M HOLD   * 1 KHZ"
            },
        );
    });
}
