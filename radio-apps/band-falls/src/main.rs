// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Key, Radio, panel::*};
clearwave_app::entry!(main);

fn main(r: Radio) {
    let mut center = r.frequency();
    let mut rows = [[0u8; 31]; 16];
    let (mut spacing, mut hold, mut bin) = (1250, false, 0usize);
    loop {
        let key = r.key();
        match key {
            Some(Key::Exit) => break,
            Some(Key::Menu) => hold = !hold,
            Some(Key::Up | Key::Down | Key::Star) => {
                if key == Some(Key::Star) {
                    spacing = if spacing == 1250 { 2500 } else { 1250 };
                } else if key == Some(Key::Up) {
                    center = (center + spacing).min(130_000_000);
                } else {
                    center = center.saturating_sub(spacing).max(1_800_000);
                }
                rows.fill([0; 31]);
                bin = 0;
                hold = false;
            }
            _ => {}
        }
        if !hold {
            if bin == 0 {
                rows.copy_within(..15, 1);
                rows[0].fill(0);
            }
            let raw = read(r, center + bin as u32 * spacing - 15 * spacing);
            rows[0][bin] = (raw.saturating_sub(60) / 18).min(5) as u8;
            bin = (bin + 1) % 31;
        } else {
            r.delay_ms(25);
        }
        if key.is_some() || bin % 4 == 1 || bin == 0 {
            begin(
                r,
                b"BAND FALLS",
                if hold {
                    b"HOLD"
                } else if spacing == 1250 {
                    b"12.5 KHZ"
                } else {
                    b"25 KHZ"
                },
            );
            frequency(r, 2, 10, center);
            tiny(r, 85, 12, b"* STEP");
            waterfall(r, &rows);
            r.fill(62, 52, 4, 2, true);
            if !hold {
                r.fill(2 + bin as u8 * 4, 18, 4, 1, true);
            }
            hint(
                r,
                if hold {
                    b"M LIVE   UP/DN TUNE"
                } else {
                    b"M HOLD   UP/DN TUNE"
                },
            );
        }
    }
}
