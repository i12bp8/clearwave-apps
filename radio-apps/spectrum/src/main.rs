// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    let steps = [1250, 500, 2500, 10000];
    let mut scale = 0;
    let mut pos = 15usize;
    let mut bin = 0;
    let mut bins = [0u16; 31];
    let (mut frozen, mut peaks, mut listen) = (false, false, false);
    loop {
        let step = steps[scale];
        let base = r
            .frequency()
            .saturating_sub(15 * step)
            .clamp(1_800_000, 130_000_000 - 30 * step);
        let key = r.key();
        if listen && key.is_some() && key != Some(Key::Menu) {
            r.speaker(false);
            listen = false;
        }
        match key {
            Some(Key::Exit | Key::F) => return,
            Some(Key::Digit(1)) => {
                scale = (scale + 1) % steps.len();
                bins.fill(0);
                bin = 0;
                frozen = false;
            }
            Some(Key::Digit(2)) => peaks = !peaks,
            Some(Key::Star) => {
                frozen = !frozen;
                pos = (0..31).max_by_key(|&i| bins[i]).unwrap_or(15);
            }
            Some(Key::Up) => {
                pos = (pos + 1) % 31;
                frozen = true;
            }
            Some(Key::Down) => {
                pos = (pos + 30) % 31;
                frozen = true;
            }
            Some(Key::Menu) => {
                frozen = true;
                listen = !listen;
                if listen {
                    r.tune(base + pos as u32 * step, clearwave_app::Modulation::Fm);
                }
                r.speaker(listen);
            }
            _ => {
                if frozen {
                    r.delay_ms(10);
                    continue;
                }
                let raw = read(r, base + bin as u32 * step);
                bins[bin] = if peaks { bins[bin].max(raw) } else { raw };
                bin = (bin + 1) % 31;
            }
        }

        begin(
            r,
            b"SPECTRUM",
            if listen {
                b"LISTEN"
            } else if frozen {
                b"HOLD"
            } else if peaks {
                b"PEAK"
            } else {
                b"LIVE"
            },
        );
        frequency(r, 3, 11, base + pos as u32 * step);
        for (i, v) in bins.iter().enumerate() {
            let h = (level(*v) / 4).max(1);
            let x = 2 + i as u8 * 4;
            r.fill(x, 51 - h, 3, h, true);
            if i == pos {
                r.fill(x, 52, 3, 2, true);
            }
        }
        hint(r, b"* HOLD 1 STEP 2 PEAK M RX");
    }
}
