// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
mod decoder;
use clearwave_app::{Font, Key, Modulation, Radio, Sampler};
use decoder::{Decoder, Position};

clearwave_app::entry!(main);

fn digits(mut n: u32, out: &mut [u8]) {
    for ch in out.iter_mut().rev() {
        if *ch != b'.' {
            *ch = b'0' + (n % 10) as u8;
            n /= 10;
        }
    }
}

fn draw(r: Radio, second: bool, pos: Option<Position>, hold: bool) {
    r.clear();
    r.text(
        0,
        0,
        Font::Tiny,
        if second {
            b"AIS 2   162.025"
        } else {
            b"AIS 1   161.975"
        },
        true,
    );
    r.text(104, 0, Font::Tiny, if hold { b"HOLD" } else { b"RX" }, true);
    r.fill(0, 7, 128, 1, true);
    if let Some(p) = pos {
        let mut id = *b"MMSI 000000000";
        digits(p.mmsi, &mut id[5..]);
        r.text(1, 11, Font::Normal, &id, true);
        for (i, v, dirs) in [(0, p.lat, b"NS"), (1, p.lon, b"EW")] {
            let mut s = *b"000.0000 N";
            digits(v.unsigned_abs() / 60, &mut s[..8]);
            s[9] = dirs[usize::from(v < 0)];
            r.text(1, 23 + i * 10, Font::Normal, &s, true);
        }
        let mut line = *b"SOG ---.- KT    COG ---.-";
        if p.speed < 1022 {
            digits(p.speed, &mut line[4..9]);
        } else if p.speed == 1022 {
            line[4..12].copy_from_slice(b"102.2+KT");
        }
        if p.course < 3600 {
            digits(p.course, &mut line[20..25]);
        }
        r.text(1, 46, Font::Tiny, &line, true);
    } else {
        r.text(1, 18, Font::Normal, b"Listening...", true);
        r.text(1, 34, Font::Tiny, b"WAITING FOR A POSITION", true);
    }
    r.text(
        1,
        58,
        Font::Tiny,
        if hold {
            b"M RESUME    * CHANNEL   EXIT"
        } else {
            b"M HOLD      * CHANNEL   EXIT"
        },
        true,
    );
    r.present();
}

fn main(r: Radio) {
    let mut second = r.frequency() == 16_202_500;
    loop {
        if !r.decoder_input(
            if second { 16_202_500 } else { 16_197_500 },
            Modulation::Discriminator,
        ) {
            return;
        }
        let mut pos = None;
        let mut hold = false;
        draw(r, second, pos, hold);
        r.audio_open();
        loop {
            let mut d = Decoder::default();
            let mut clock = Sampler::<1250>::start();
            // Avoid a matrix scan in the middle of a packet. Bound even
            // repeated flags so EXIT always gets a turn.
            for i in 0..3840 {
                if let Some(report) = d.sample(clock.sample(r)) {
                    if !hold {
                        pos = Some(report);
                        draw(r, second, pos, hold);
                    }
                    break;
                }
                if i >= 1535 && !d.collecting {
                    break;
                }
            }
            match r.key() {
                Some(Key::Exit) => {
                    r.audio_close();
                    return;
                }
                Some(Key::Star) => {
                    r.audio_close();
                    second = !second;
                    break;
                }
                Some(Key::Menu) if pos.is_some() => {
                    hold = !hold;
                    draw(r, second, pos, hold);
                }
                _ => {}
            }
        }
    }
}
