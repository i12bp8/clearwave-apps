// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    let (mut gain, mut hold) = (2u8, false);
    let mut wave = [0i16; 128];
    audio::<192>(r, |samples, key| {
        match key {
            Some(Key::Menu) => hold = !hold,
            Some(Key::Up) => gain = (gain + 1).min(5),
            Some(Key::Down) => gain = gain.saturating_sub(1),
            _ => {}
        }
        if !hold {
            let at = samples[..65]
                .windows(2)
                .position(|w| w[0] < 0 && w[1] >= 0)
                .unwrap_or(0);
            wave.copy_from_slice(&samples[at..at + 128]);
        }
        begin(r, b"AUDIO SCOPE", if hold { b"HOLD" } else { b"13.3 MS" });
        for x in (0..128).step_by(4) {
            r.fill(x, 33, 1, 1, true);
        }
        for x in (16..128).step_by(16) {
            for y in [17, 25, 41, 49] {
                r.fill(x, y, 1, 1, true);
            }
        }
        let mut last = 33;
        for (x, &v) in wave.iter().enumerate() {
            let y = (33 - (v >> (7 - gain))).clamp(15, 52) as u8;
            trace(r, x as u8, if x == 0 { y } else { last }, y);
            last = y;
        }
        tiny(r, 2, 58, if hold { b"M LIVE" } else { b"M HOLD" });
        tiny(r, 39, 58, b"UP/DN GAIN");
        let x = number(r, 84, 58, Font::Tiny, 1 << gain);
        tiny(r, x, 58, b"X");
        hint(r, b"");
    });
}
