// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
mod decoder;
use clearwave_app::{Font, Key, Modulation, Radio, Sampler, panel::*};
clearwave_app::entry!(main);
core::arch::global_asm!(include_str!("memory.s"), options(raw));

const CHANNELS: [u32; 6] = [13172500, 13152500, 13182500, 13155000, 13002500, 12912500];

// API 2 tunes AM but mutes its audio output. Select AM demodulation on
// the V3 three-wire bus, with the speaker amplifier left off. This single
// fixed register write follows Fusion v7 BK4819_SetAF(APP_AF_AM).
fn am_audio() {
    fn pin(addr: usize, mask: u32) {
        // SAFETY: V3 PB8/9 and PF9 atomic GPIO set/reset registers only.
        unsafe { core::ptr::write_volatile(addr as *mut u32, mask) }
        for _ in 0..12 {
            // SAFETY: delay without accessing memory.
            unsafe { core::arch::asm!("nop", options(nomem, nostack, preserves_flags)) }
        }
    }
    const B: usize = 0x50000400;
    const PORT_F: usize = 0x50001400;
    pin(B + 40, 256);
    pin(PORT_F + 40, 512);
    for bit in (0..24).rev() {
        pin(B + if 0x476742 & (1 << bit) != 0 { 24 } else { 40 }, 512);
        pin(B + 24, 256);
        pin(B + 40, 256);
    }
    pin(PORT_F + 24, 512);
    pin(B + 24, 768);
}

#[derive(Clone, Copy)]
struct Card {
    frequency: u32,
    address: [u8; 7],
    flight: [u8; 6],
    label: [u8; 2],
    text: [u8; 60],
}
impl Card {
    const EMPTY: Self = Self {
        frequency: 0,
        address: [b' '; 7],
        flight: *b"------",
        label: *b"  ",
        text: [b' '; 60],
    };
    fn read(b: &[u8; 240], len: usize, f: u32) -> Self {
        let mut c = Self::EMPTY;
        c.frequency = f;
        let address = &b[if b[1] == b'.' { 2 } else { 1 }..8];
        c.address[..address.len()].copy_from_slice(address);
        c.label.copy_from_slice(&b[9..11]);
        let mut start = 13;
        if b[11].is_ascii_digit() && len >= 23 && b[12] == 2 {
            c.flight.copy_from_slice(&b[17..23]);
            start = 23;
        }
        if start == len {
            c.text[..9].copy_from_slice(b"NO TEXT  ");
        }
        for (out, &v) in c.text.iter_mut().zip(&b[start..len]) {
            if v.is_ascii_graphic() {
                *out = v;
            }
        }
        c
    }
}
fn draw(r: Radio, f: u32, c: &Card, count: u8, index: u8, scan: bool) {
    begin(r, if scan { b"SCANNING" } else { b"FLIGHT CARDS" }, b"");
    let mut line = *b"000.000";
    let mut n = f / 100;
    for ch in line.iter_mut().rev() {
        if *ch != b'.' {
            *ch += (n % 10) as u8;
            n /= 10;
        }
    }
    r.text(96, 2, Font::Tiny, &line, false);
    if count == 0 || scan {
        // Top view of a jet with swept wings and tail.
        for i in 0..12u8 {
            for x in [16 - i, 16 + i] {
                r.fill(x, 24 + i / 2, 1, 6 - i / 3, true);
            }
        }
        r.fill(15, 17, 3, 25, true);
        r.fill(16, 15, 1, 29, true);
        r.fill(11, 39, 11, 2, true);
        r.text(
            35,
            15,
            Font::Normal,
            if scan { b"Searching" } else { b"Listening" },
            true,
        );
        tiny(r, 35, 30, b"ACARS  /  AM");
        tiny(
            r,
            35,
            39,
            if scan {
                b"12 SEC PER CHANNEL"
            } else {
                b"SIDE 1 TO SCAN"
            },
        );
    } else {
        tiny(r, 3, 12, b"FLIGHT");
        tiny(r, 59, 12, b"AIRCRAFT");
        r.text(3, 19, Font::Normal, &c.flight, true);
        r.text(59, 19, Font::Normal, &c.address, true);
        r.fill(1, 31, 126, 1, true);
        tiny(r, 3, 36, &c.text[..30]);
        tiny(r, 3, 44, &c.text[30..]);
        r.text(56, 2, Font::Tiny, &[49 + index, b'/', 48 + count], false);
        r.text(76, 2, Font::Tiny, &c.label, false);
    }
    hint(
        r,
        if scan {
            b"SIDE 1 STOP     * NEXT"
        } else if count > 0 && c.frequency != f {
            b"PAST CARD    * NEXT FREQ"
        } else if count > 1 {
            b"UP DN CARDS    * FREQ"
        } else {
            b"* FREQUENCY   S1 SCAN"
        },
    );
}
fn main(r: Radio) {
    let mut channels = CHANNELS;
    let home = r.frequency();
    if (11800000..=13697500).contains(&home) && !channels.contains(&home) {
        channels[5] = home;
    }
    let mut scan = false;
    let mut channel = 0;
    let mut cards = [Card::EMPTY; 4];
    let mut count = 0u8;
    let mut index = 0u8;
    let mut block = [0; 240];
    loop {
        let f = channels[channel];
        if !r.tune(f, Modulation::Am) {
            return;
        }
        am_audio();
        r.audio_open();
        let mut d = decoder::Decoder::default();
        let mut clock = Sampler::<2500>::start();
        let mut since = r.now_ms();
        let mut dirty = true;
        loop {
            if dirty {
                draw(r, f, &cards[index as usize], count, index, scan);
                dirty = false;
            }
            let mut n = 0;
            loop {
                if let Some(len) = d.sample(clock.sample(r), &mut block) {
                    cards.rotate_right(1);
                    cards[0] = Card::read(&block, len, f);
                    scan = false;
                    count = (count + 1).min(4);
                    index = 0;
                    dirty = true;
                    break;
                }
                n += 1;
                if n >= 192 && !d.active || n > 16000 {
                    break;
                }
            }
            let key = r.key();
            if scan && key.is_none() && !d.active && r.now_ms().wrapping_sub(since) >= 12000 {
                r.audio_close();
                channel = (channel + 1) % channels.len();
                break;
            }
            match key {
                Some(Key::Side1) => {
                    scan = !scan;
                    since = r.now_ms();
                    dirty = true;
                }
                Some(Key::Exit) => {
                    r.audio_close();
                    return;
                }
                Some(Key::Star) => {
                    r.audio_close();
                    channel = (channel + 1) % channels.len();
                    break;
                }
                Some(Key::Up) if !scan && index > 0 => {
                    index -= 1;
                    dirty = true;
                }
                Some(Key::Down) if !scan && index + 1 < count => {
                    index += 1;
                    dirty = true;
                }
                Some(Key::Menu) => {
                    scan = false;
                    index = 0;
                    dirty = true;
                }
                _ => {}
            }
        }
    }
}
