// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);

const BANDS: [i32; 31] = [
    8174, 8122, 8035, 7913, 7757, 7568, 7347, 7094, 6811, 6499, 6159, 5793, 5401, 4987, 4551, 4096,
    3623, 3135, 2633, 2120, 1598, 1069, 536, 0, -536, -1069, -1598, -2120, -2633, -3135, -3623,
];
fn main(r: Radio) {
    let mut rows = [[0u8; 31]; 16];
    let (mut hold, mut gain) = (false, 2u8);
    let mut peak = 0;
    audio::<96>(r, |samples, key| {
        match key {
            Some(Key::Menu) => hold = !hold,
            Some(Key::Up) => gain = (gain + 1).min(6),
            Some(Key::Down) => gain = gain.saturating_sub(1),
            _ => {}
        }
        if !hold {
            rows.copy_within(..15, 1);
            let mut max = 8;
            peak = 0;
            for (i, c) in BANDS.iter().enumerate() {
                let p = clearwave_app::dsp::power(samples, *c);
                if p > max {
                    peak = (i as i32 + 1) * 100;
                    max = p;
                }
                rows[0][i] = (p >> (6 - gain)).min(5) as u8;
            }
        }
        begin(r, b"SOUND FALLS", if hold { b"HOLD" } else { b"FM AUDIO" });
        tiny(r, 2, 12, b"100");
        tiny(r, 113, 12, b"3K1");
        if peak != 0 {
            let x = number(r, 49, 12, Font::Tiny, peak);
            tiny(r, x + 2, 12, b"HZ");
        }
        waterfall(r, &rows);
        number(r, 94, 58, Font::Tiny, 1 + gain as i32);
        hint(
            r,
            if hold {
                b"M LIVE   UP/DN GAIN"
            } else {
                b"M HOLD   UP/DN GAIN"
            },
        );
        r.delay_ms(35);
    });
}
