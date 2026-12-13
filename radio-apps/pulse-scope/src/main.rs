// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{
    Font, Key, Modulation, Radio,
    panel::*,
    services::{BLOCK, Profile},
};
clearwave_app::entry!(main);

fn main(r: Radio) {
    if !r.tune(r.frequency(), Modulation::FmAudio) {
        return;
    }
    let mut hz = 1000u16;
    let mut stats = false;
    let mut peak = 0u32;
    let mut blocks = 0;
    let mut samples = [0i16; BLOCK];
    let mut last = r.profile();
    let mut previous = 0u32;
    let mut missing = false;
    loop {
        let Some(mut stream) = r.stream(8000) else {
            begin(r, b"PULSE", b"ADC BUSY");
            hint(r, b"TRY AGAIN");
            r.delay_ms(900);
            return;
        };
        r.timer(150);
        let mut coeff = [0; 2];
        let mut dirty = true;
        loop {
            let evt = r.wait_ready(0, 10);
            match evt.key {
                Some(Key::Exit) => {
                    r.timer(0);
                    return;
                }
                Some(Key::Up) => hz = (hz + 25).min(2000),
                Some(Key::Down) => hz = hz.saturating_sub(25).max(500),
                Some(Key::Digit(1)) => stats = !stats,
                Some(Key::Digit(2)) => hz = (hz + 1).min(2000),
                Some(Key::Digit(3)) => hz = hz.saturating_sub(1).max(500),
                Some(Key::Menu) => {
                    drop(stream);
                    r.timer(0);
                    if r.next_module("Pulse.Log") {
                        let mut b = [0; 6];
                        b[..2].copy_from_slice(&hz.to_le_bytes());
                        b[2..].copy_from_slice(&previous.to_le_bytes());
                        r.post(0x5055, &b);
                        return;
                    }
                    missing = true;
                    break;
                }
                _ => {}
            }
            if dirty || evt.key.is_some() {
                if r.asset_read(2 * (hz - 500), &mut coeff) != 2 {
                    return;
                }
                peak = 0;
                dirty = false;
            }
            if evt.audio && stream.read(&mut samples) {
                blocks += 1;
                peak = peak.max(r.tone_power(&mut samples, i16::from_le_bytes(coeff).into()));
            }
            if evt.timer {
                previous = peak;
                let profile = r.profile();
                if stats {
                    draw_stats(r, profile, last);
                } else {
                    begin(
                        r,
                        b"PULSE",
                        if missing {
                            b"NEED PULSE.LOG"
                        } else if blocks == 0 {
                            b"NO AUDIO"
                        } else {
                            b"8 KHZ"
                        },
                    );
                    let x = number(r, 3, 14, Font::Big, i32::from(hz));
                    tiny(r, x + 3, 22, b"HZ");
                    number(r, 78, 17, Font::Normal, peak as i32);
                    r.fill(3, 37, 122, 1, true);
                    r.fill(3, 34, ((peak.max(1).ilog2() * 6).min(122)) as u8, 7, true);
                    tiny(r, 3, 46, b"UP/DN 25 HZ    2/3 1 HZ");
                    hint(r, b"1 STATS  M LOG");
                }
                last = profile;
                peak = 0;
                blocks = 0;
            }
        }
    }
}

fn draw_stats(r: Radio, p: Profile, prev: Profile) {
    begin(r, b"PULSE", b"PROFILE");
    for (i, (label, value)) in [
        (b"ACTIVE %".as_slice(), p.active_percent(prev)),
        (b"STACK FREE", p.min_stack_free),
        (b"OVERRUNS", p.overruns),
        (b"CALLS", p.calls),
    ]
    .iter()
    .enumerate()
    {
        let y = 13 + i as u8 * 10;
        tiny(r, 3, y, label);
        number(r, 71, y, Font::Tiny, *value as i32);
    }
    hint(r, b"1 METER   M LOG");
}
