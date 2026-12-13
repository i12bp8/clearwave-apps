// SPDX-License-Identifier: Apache-2.0
//! Settings starter: a small menu whose choices survive a power cycle.
//!
//! What it shows
//! - `load` / `save`: every app owns a 32-byte store in flash. It reads as
//!   all 0xFF until the first save, so check a version byte and a checksum
//!   and fall back to defaults when they do not match.
//! - Saving sparingly: a save is a flash write. Save once, on exit, and
//!   only when something changed.
//! - `asset_read`: read-only data packaged next to the code (up to 4,000
//!   bytes, see `assets.bin`). Assets do not count against the 4 KiB code
//!   limit, so keep text, tables and pictures there.
//!
//! `assets.bin` holds fixed 20-byte records of text, padded with zero
//! bytes. Change the file, rebuild, and the menu picks the new texts up;
//! the app counts the records itself (up to 9). Regenerate it with e.g.
//! `python3 -c "open('assets.bin','wb').write(b''.join(t.ljust(20, b'\0') for t in [b'Hi', b'73']))"`.
#![no_std]
#![no_main]

use clearwave_app::{Font, Key, Radio, STORE_BYTES, panel::*};

clearwave_app::entry!(main);

/// Each text record in `assets.bin` is this many bytes.
const RECORD: usize = 20;

/// Store layout (all other bytes stay 0xFF, free for your own settings):
/// - 0: layout version, so a future version can convert old settings
/// - 1: message number
/// - 2: bit 0 = big font, bit 1 = inverted preview
/// - 3..=4: how many times the settings were saved (little endian)
/// - 31: checksum, the low byte of the sum of bytes 0..31
const VERSION: u8 = 1;

/// The settings the app works with, unpacked from the store.
#[derive(Clone, Copy, PartialEq)]
struct Settings {
    message: u8,
    big: bool,
    inverted: bool,
    saves: u16,
}

impl Settings {
    const DEFAULT: Self = Self { message: 0, big: true, inverted: false, saves: 0 };

    fn unpack(b: &[u8; STORE_BYTES]) -> Self {
        if b[0] != VERSION || b[31] != checksum(b) {
            return Self::DEFAULT; // never saved, or from another layout
        }
        Self {
            message: b[1],
            big: b[2] & 1 != 0,
            inverted: b[2] & 2 != 0,
            saves: u16::from_le_bytes([b[3], b[4]]),
        }
    }

    fn pack(&self) -> [u8; STORE_BYTES] {
        let mut b = [0xFF; STORE_BYTES];
        b[0] = VERSION;
        b[1] = self.message;
        b[2] = self.big as u8 | (self.inverted as u8) << 1;
        b[3..5].copy_from_slice(&self.saves.to_le_bytes());
        b[31] = checksum(&b);
        b
    }
}

fn checksum(b: &[u8; STORE_BYTES]) -> u8 {
    b[..31].iter().fold(0u8, |sum, &x| sum.wrapping_add(x))
}

/// Read text record `n` into `buf`; returns its length without padding,
/// or 0 when there is no such record.
fn message(r: Radio, n: u8, buf: &mut [u8; RECORD]) -> usize {
    let got = r.asset_read(n as u16 * RECORD as u16, buf);
    if got < RECORD {
        return 0;
    }
    buf.iter().position(|&c| c == 0).unwrap_or(RECORD)
}

fn main(r: Radio) {
    // Count the records once: read until `asset_read` runs out.
    let mut buf = [0u8; RECORD];
    let mut count = 0u8;
    while count < 9 && message(r, count, &mut buf) > 0 {
        count += 1;
    }

    let saved = Settings::unpack(&r.load());
    let mut s = saved;
    if s.message >= count {
        s.message = 0; // the assets changed since the last save
    }
    let mut row = 0u8; // selected menu row, 0..=2

    loop {
        match r.key() {
            Some(Key::Exit) => break,
            Some(Key::Up) => row = row.saturating_sub(1),
            Some(Key::Down) => row = (row + 1).min(2),
            Some(Key::Menu) => match row {
                0 => s.message = (s.message + 1) % count.max(1),
                1 => s.big = !s.big,
                _ => s.inverted = !s.inverted,
            },
            _ => {}
        }

        begin(r, b"SETTINGS", if s == saved { b"SAVED" } else { b"CHANGED" });

        // The menu: label on the left, value on the right, the selected row
        // drawn in inverse.
        for i in 0..3u8 {
            let y = 11 + i * 8;
            let ink = i != row;
            if !ink {
                r.fill(0, y - 1, 128, 8, true);
            }
            // "2 OF 5": single digits keep this simple, so up to 9 texts.
            let of = [b'1' + s.message, b' ', b'O', b'F', b' ', b'0' + count];
            let (label, value): (&[u8], &[u8]) = match i {
                0 => (b"MESSAGE", &of),
                1 => (b"FONT", if s.big { b"NORMAL" } else { b"TINY" }),
                _ => (b"PREVIEW", if s.inverted { b"INVERTED" } else { b"PLAIN" }),
            };
            r.text(3, y, Font::Tiny, label, ink);
            r.text(60, y, Font::Tiny, value, ink);
        }

        // The preview box shows the chosen message with the chosen style.
        let len = message(r, s.message, &mut buf);
        r.fill(2, 37, 124, 15, s.inverted);
        let font = if s.big { Font::Normal } else { Font::Tiny };
        if !s.big {
            buf.make_ascii_uppercase(); // the tiny font has capitals only
        }
        r.text(5, if s.big { 41 } else { 42 }, font, &buf[..len], !s.inverted);

        let x = tiny(r, 2, 58, b"SAVES ");
        number(r, x, 58, Font::Tiny, i32::from(s.saves));
        hint(r, b"");
    }

    // Save on the way out, and only when a setting really changed.
    if s != saved {
        s.saves = s.saves.wrapping_add(1);
        r.save(&s.pack());
    }
}
