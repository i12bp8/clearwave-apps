// SPDX-License-Identifier: Apache-2.0
//! A small 128×64 layout. Rows 11..53 belong to the instrument.
use crate::{Font, Key, Modulation, Radio};

pub fn begin(r: Radio, title: &[u8], status: &[u8]) {
    r.clear();
    r.fill(0, 0, 128, 9, true);
    r.text(3, 2, Font::Tiny, title, false);
    r.text(
        125 - 4 * status.len().min(30) as u8,
        2,
        Font::Tiny,
        status,
        false,
    );
}
pub fn hint(r: Radio, keys: &[u8]) {
    r.fill(0, 55, 128, 1, true);
    tiny(r, 2, 58, keys);
    tiny(r, 110, 58, b"EXIT");
    r.present();
}
pub fn tiny(r: Radio, x: u8, y: u8, s: &[u8]) -> u8 {
    r.text(x, y, Font::Tiny, s, true)
}

pub fn number(r: Radio, x: u8, y: u8, font: Font, n: i32) -> u8 {
    let mut buf = [0; 11];
    let mut i = buf.len();
    let mut v = n.unsigned_abs();
    loop {
        i -= 1;
        buf[i] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    if n < 0 {
        i -= 1;
        buf[i] = b'-';
    }
    r.text(x, y, font, &buf[i..], true)
}
pub fn frequency(r: Radio, x: u8, y: u8, f: u32) -> u8 {
    let mut s = *b".00000";
    let mut n = f;
    for i in (1..=5).rev() {
        s[i] = b'0' + (n % 10) as u8;
        n /= 10;
    }
    let x = number(r, x, y, Font::Normal, n as i32);
    r.text(x, y, Font::Normal, &s, true)
}
pub fn dbm(raw: u16) -> i32 {
    i32::from(raw) / 2 - 160
}
pub fn level(raw: u16) -> u8 {
    (raw.saturating_sub(40) / 2).min(120) as u8
}
pub fn read(r: Radio, f: u32) -> u16 {
    if !r.tune(f, Modulation::Fm) {
        return 0;
    }
    r.delay_ms(18);
    r.rssi()
}
/// Connect consecutive vertical samples, including one pixel for flat lines.
pub fn trace(r: Radio, x: u8, from: u8, to: u8) {
    r.fill(x, from.min(to), 1, from.abs_diff(to) + 1, true)
}
/// Newest row first. Each 4×2 cell encodes intensity by density.
pub fn waterfall(r: Radio, rows: &[[u8; 31]; 16]) {
    for (y, row) in rows.iter().enumerate() {
        for (x, &v) in row.iter().enumerate() {
            if v != 0 {
                r.fill(
                    2 + x as u8 * 4,
                    20 + y as u8 * 2,
                    v.min(4),
                    if v > 4 { 2 } else { 1 },
                    true,
                );
            }
        }
    }
}
/// Acquire a contiguous block, then process and draw between blocks.
/// Apps that measure durations should use the clock, not count callbacks.
pub fn audio<const N: usize>(r: Radio, mut frame: impl FnMut(&[i16; N], Option<Key>)) {
    if !r.decoder_input(r.frequency(), Modulation::FmAudio) {
        return;
    }
    r.audio_open();
    let mut buffer = [0; N];
    let mut clock = crate::Sampler::<5000>::start();
    loop {
        let key = r.key();
        if key == Some(Key::Exit) {
            break;
        }
        for v in &mut buffer {
            *v = clock.sample(r);
        }
        frame(&buffer, key);
    }
    r.audio_close();
}
