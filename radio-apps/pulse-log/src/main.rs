// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);
fn main(r: Radio) {
    let mut data = [0; 6];
    let mut valid = r.take(0x5055, &mut data) == 6;
    let mounted = r.mount("Pulse.Scope");
    let mut status: &[u8] = if valid { b"INBOX" } else { b"NO NOTE" };
    let mut peak = 0;
    r.tune(r.frequency(), clearwave_app::Modulation::FmAudio);
    r.watch(90);
    r.timer(250);
    loop {
        begin(r, b"PULSE LOG", status);
        if valid {
            let hz = u16::from_le_bytes([data[0], data[1]]);
            let power = u32::from_le_bytes([data[2], data[3], data[4], data[5]]);
            number(r, 2, 13, Font::Normal, hz.into());
            tiny(r, 34, 14, b"HZ");
            number(r, 63, 13, Font::Normal, power as i32);
            let mut coefficient = [0; 2];
            if mounted > 0
                && (500..=2000).contains(&hz)
                && r.read_mount(u32::from(hz - 500) * 2, &mut coefficient) == 2
            {
                tiny(r, 2, 26, b"Q13");
                number(
                    r,
                    21,
                    26,
                    Font::Tiny,
                    i16::from_le_bytes(coefficient).into(),
                );
            }
        } else {
            tiny(r, 3, 17, b"1 READ SAVED RECORD");
        }
        tiny(r, 60, 26, b"RSSI");
        number(r, 84, 26, Font::Tiny, peak);
        tiny(r, 2, 42, b"M SAVE   1 READ   * ERASE");
        hint(r, b"2 BACK TO SCOPE");
        let e = r.wait_ready(0, 250);
        peak = peak.max(e.peak.into());
        match e.key {
            Some(Key::Exit) => break,
            Some(Key::Menu) if valid => {
                status = if r.save_named("last", &data) {
                    b"SAVED"
                } else {
                    b"NOT SAVED"
                }
            }
            Some(Key::Digit(1)) => {
                valid = r.load_named("last", &mut data) == Some(6);
                status = if valid { b"FROM FLASH" } else { b"NO RECORD" };
            }
            Some(Key::Star) => {
                status = if r.delete_named("last") {
                    b"ERASED"
                } else {
                    b"FAILED"
                }
            }
            Some(Key::Digit(2)) => {
                if r.next_module("Pulse.Scope") {
                    break;
                }
                status = b"NO SCOPE";
            }
            _ => {}
        }
    }
    r.timer(0);
    r.watch(0);
}
