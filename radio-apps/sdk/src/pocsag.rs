// SPDX-License-Identifier: Apache-2.0
//! ITU-R M.584, code 1. Four discriminator samples per bit.
const SYNC: u32 = 0x7cd215d8;
const IDLE: u32 = 0x7a89c197;

fn valid(word: u32) -> bool {
    let mut r = word >> 1;
    for i in (0..21).rev() {
        if r & (1 << (10 + i)) != 0 {
            r ^= 0x769 << i;
        }
    }
    r == 0 && word.count_ones() & 1 == 0
}

#[derive(Default)]
pub struct Decoder {
    phase: u8,
    level: bool,
    shift: u32,
    invert: bool,
    bits: u8,
    index: u8,
    pub locked: bool,
    address: Option<u32>,
    pending: u32,
    left: u8,
    len: usize,
}
impl Decoder {
    /// Feed one signed 12-bit sample centered at zero. Keep the same
    /// output buffer until a result arrives. Copy the completed prefix
    /// before the next packet. Returns (address, length) for a page.
    pub fn sample(&mut self, x: i16, text: &mut [u8]) -> Option<(u32, usize)> {
        if x.abs() > 16 && (x > 0) != self.level {
            self.phase = 0;
            self.level = x > 0;
        }
        self.phase = (self.phase + 1) & 3;
        if self.phase != 2 {
            return None;
        }
        self.shift = self.shift << 1 | self.level as u32;
        if !self.locked {
            if self.shift == SYNC || self.shift == !SYNC {
                self.invert = self.shift != SYNC;
                self.locked = true;
                self.bits = 0;
                self.index = 0;
            }
            return None;
        }
        self.bits += 1;
        if self.bits != 32 {
            return None;
        }
        self.bits = 0;
        let w = if self.invert { !self.shift } else { self.shift };
        if self.index == 16 {
            if w != SYNC {
                *self = Self::default();
            } else {
                self.index = 0;
            }
            return None;
        }
        let frame = self.index / 2;
        self.index += 1;
        if !valid(w) {
            self.address = None;
            return None;
        }
        if w >> 31 == 0 {
            let previous = self
                .address
                .take()
                .zip(Some(self.len))
                .filter(|&(_, n)| n > 0);
            if w != IDLE {
                self.address = Some((w >> 13) << 3 | u32::from(frame));
            }
            self.pending = 0;
            self.left = 0;
            self.len = 0;
            return previous;
        }
        self.address?;
        self.pending |= ((w & 0x7ffff800).reverse_bits() >> 1) << self.left;
        self.left += 20;
        while self.left >= 7 {
            let ch = (self.pending & 127) as u8;
            self.pending >>= 7;
            self.left -= 7;
            if ch >= 32 && ch <= 126 && self.len < text.len() {
                text[self.len] = ch;
                self.len += 1;
            }
        }
        None
    }
}
