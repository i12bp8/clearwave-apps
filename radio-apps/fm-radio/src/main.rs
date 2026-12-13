// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Radio, panel::*};
clearwave_app::entry!(main);
mod tuner;
// Same compact EABI helpers as ClearWave native, inside the app RAM window.
core::arch::global_asm!(include_str!("memory.s"), options(raw));
const LOW: u16 = 640;
const N: u16 = 441;
const LOCK: u8 = 128;
fn step(f: u16, up: bool) -> u16 {
    if up {
        if f == 1080 { LOW } else { f + 1 }
    } else if f == LOW {
        1080
    } else {
        f - 1
    }
}
struct Dial {
    f: u16,
    entry: u16,
    marks: [u16; 16],
    // The top bit records a qualified station, the lower seven store RSSI.
    map: [u8; N as usize],
    left: u16,
    seek: bool,
    peaks: bool,
    origin: u16,
    best: u16,
    empty: bool,
}
impl Dial {
    fn sample(&self, f: u16) -> u8 {
        self.map[(f - LOW) as usize]
    }
    fn draw(&self, r: Radio, playing: bool, settling: bool) {
        r.clear();
        let f = self.f;
        let scanning = self.left != 0;
        let saved = self.marks[1..].contains(&f);
        let v = if self.entry > 0 { self.entry } else { f };
        let mut rem = v;
        let mut digits = *b"000";
        for (i, place) in [1000, 100, 10].into_iter().enumerate() {
            while rem >= place {
                rem -= place;
                digits[i] += 1;
            }
        }
        // FM badge, centred dial and live reception meter.
        r.fill(3, 6, 16, 11, true);
        r.text(7, 9, Font::Tiny, b"FM", false);
        let short = usize::from(v < 1000);
        let x = r.text(32 + short as u8 * 6, 3, Font::Big, &digits[short..], true);
        r.fill(x, 15, 3, 3, true);
        let x = r.text(x + 5, 3, Font::Big, &[b'0' + rem as u8], true);
        tiny(r, x + 1, 13, b"MHZ");
        let s = self.sample(f) & 127;
        for i in 0..5 {
            let h = if s > i * 10 { 3 + i * 2 } else { 1 };
            r.fill(106 + 4 * i, 17 - h, 3, h, true);
        }
        let label: &[u8] = if self.entry != 0 {
            b"ENTER FREQUENCY"
        } else if scanning {
            if self.seek {
                b"FINDING STATION"
            } else {
                b"SCANNING"
            }
        } else if settling {
            b"TUNING"
        } else if self.empty {
            b"NO STATIONS FOUND"
        } else if !playing {
            b"NO STATION"
        } else if saved {
            b"FAVORITE"
        } else if !self.marks[1..].contains(&0) {
            b"FAVORITES FULL"
        } else {
            b"STATION LOCKED"
        };
        tiny(r, 64 - 2 * label.len() as u8, 24, label);
        // Tuning ruler with 100 kHz ticks and a 4 MHz measured window.
        for i in 0..41u8 {
            let pos = f - 20 + i as u16;
            if !(LOW..=1080).contains(&pos) {
                continue;
            }
            let x = 3 * i + 3;
            let sample = self.sample(pos);
            let h = ((sample & 127) >> 2)
                .min(15)
                .max(if i & 3 == 0 { 4 } else { 1 });
            r.fill(
                x,
                48 - h,
                if sample >= LOCK {
                    3
                } else if h > 4 {
                    2
                } else {
                    1
                },
                h,
                true,
            );
            if sample >= LOCK {
                r.fill(x - 1, 46 - h, 4, 1, true);
            }
        }
        r.fill(61, 30, 5, 1, true);
        r.fill(62, 31, 3, 1, true);
        r.fill(63, 32, 1, 18, true);
        if scanning {
            r.fill(0, 51, (((N - self.left) * 74) >> 8) as u8, 2, true);
        }
        let keys: &[u8] = if scanning {
            b"M LISTEN    EXIT CANCEL"
        } else if self.entry > 0 {
            b"M TUNE    * BACK"
        } else if !playing {
            b"M FIND STATION    S2 SCAN"
        } else if self.peaks && !saved {
            b"UP DN NEXT   M SAVE   F FINE"
        } else if saved {
            b"M UNSAVE    * FAVORITES"
        } else {
            b"M SAVE    S1 NEXT    S2 SCAN"
        };
        r.fill(0, 55, 128, 9, true);
        r.text(64 - 2 * keys.len() as u8, 57, Font::Tiny, keys, false);
        r.present();
    }
}
fn main(r: Radio) {
    let old = r.load();
    let mut d = Dial {
        f: 1000,
        entry: 0,
        marks: [0; 16],
        map: [0; N as usize],
        left: 0,
        seek: false,
        peaks: false,
        origin: 0,
        best: 0,
        empty: false,
    };
    // SAFETY: both arrays are 32 bytes and all bit patterns are valid.
    let saved: [u16; 16] = unsafe { core::mem::transmute(old) };
    if saved[0] & 0x8000 != 0 && (LOW..=1080).contains(&((saved[0] & 0x7fff) >> 1)) {
        d.f = (saved[0] & 0x7fff) >> 1;
        d.marks = saved;
    }
    tuner::init(r, d.f);
    let mut channel = 0;
    let mut playing = false;
    let mut previous = false;
    let mut tune = true;
    let mut wait = 160;
    let mut start = 0;
    loop {
        if tune {
            channel = tuner::tune(r, d.f);
            playing = false;
            previous = false;
            start = r.now_ms();
            wait = 160;
            tune = false;
        }
        d.draw(r, playing, wait == 160 || (!playing && previous));
        let k = loop {
            if let Some(k) = r.key() {
                break Some(k);
            }
            if r.now_ms().wrapping_sub(start) >= wait {
                break None;
            }
            r.delay_ms(8);
        };
        if k.is_none() {
            start = r.now_ms();
            let value = tuner::sample(channel, wait == 160);
            if value == 255 && d.left == 0 {
                // Incomplete tune. Never open on stale readings from the old channel.
                d.map[(d.f - LOW) as usize] = 0;
                wait = u32::MAX;
                continue;
            }
            let value = if value == 255 { 0 } else { value };
            d.map[(d.f - LOW) as usize] = value;
            if d.left == 0 {
                let good = value >= LOCK;
                // Require consecutive readings to open or close, avoiding chatter.
                if good == previous && playing != good {
                    playing = good;
                    tuner::speaker(good);
                }
                previous = good;
                wait = if playing { 350 } else { 100 };
                continue;
            }
            if value >= LOCK && (d.best == 0 || value > d.sample(d.best)) {
                d.best = d.f;
            }
            d.left -= 1;
            if d.seek && d.best != 0 {
                d.left = 0;
            }
            if d.left == 0 {
                d.f = if d.best != 0 { d.best } else { d.origin };
                d.empty = d.best == 0;
                d.peaks = !d.seek && !d.empty;
            } else {
                d.f = step(d.f, true);
            }
        } else if d.left != 0 {
            if k != Some(Key::Menu) {
                d.f = d.origin;
            }
            d.left = 0;
            d.peaks = false;
        } else {
            d.empty = false;
            match k.unwrap() {
                Key::Exit if d.entry != 0 => {
                    d.entry = 0;
                    continue;
                }
                Key::Exit => break,
                Key::Digit(n) => {
                    if d.entry < 1000 {
                        d.entry = d.entry * 10 + n as u16;
                    }
                    continue;
                }
                Key::Star if d.entry != 0 => {
                    // Exact division by ten for u16 without the ARM division helper.
                    d.entry = ((u32::from(d.entry) * 52429) >> 19) as u16;
                    continue;
                }
                Key::Menu if d.entry != 0 => {
                    if !(LOW..=1080).contains(&d.entry) {
                        continue;
                    }
                    d.f = d.entry;
                    d.peaks = false;
                }
                Key::Menu if playing => {
                    if let Some(m) = d.marks[1..].iter_mut().find(|m| **m == d.f) {
                        *m = 0;
                    } else if let Some(m) = d.marks[1..].iter_mut().find(|m| **m == 0) {
                        *m = d.f;
                    }
                    continue;
                }
                Key::Up | Key::Down | Key::Star => {
                    for _ in 0..N {
                        d.f = step(d.f, k != Some(Key::Down));
                        let stop = if k == Some(Key::Star) {
                            d.marks[1..].contains(&d.f)
                        } else {
                            !d.peaks
                                || (d.sample(d.f) >= LOCK
                                    && d.sample(d.f) >= d.sample(step(d.f, false))
                                    && d.sample(d.f) > d.sample(step(d.f, true)))
                        };
                        if stop {
                            break;
                        }
                    }
                }
                Key::Side1 | Key::Side2 | Key::Menu => {
                    d.seek = k != Some(Key::Side2);
                    d.origin = d.f;
                    d.left = N;
                    d.best = 0;
                    d.f = step(d.f, true);
                }
                Key::F => {
                    d.peaks = !d.peaks && d.map.iter().any(|v| *v >= LOCK);
                    continue;
                }
            }
        }
        d.entry = 0;
        tune = true;
    }
    // Reserve the low bit to keep the legacy byte tag 1 unambiguous.
    d.marks[0] = (d.f << 1) | 0x8000;
    // SAFETY: packed little-endian V3 slots, as above.
    let data: [u8; 32] = unsafe { core::mem::transmute(d.marks) };
    if data != old {
        r.save(&data);
    }
}
