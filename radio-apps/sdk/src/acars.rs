// SPDX-License-Identifier: Apache-2.0
//! VHF ACARS. 9,600 Hz AM audio. Search all four symbol offsets and both NRZI polarities.
#[derive(Default)]
pub struct Decoder {
    samples: [i16; 4],
    phase: usize,
    sync: [u32; 4],
    selected: usize,
    pub locked: bool,
    bits: u8,
    byte: u8,
    crc: u16,
    suffix: u8,
    len: usize,
}
impl Decoder {
    /// Feed one signed 12-bit sample centered at zero. Keep the same
    /// output buffer until a result arrives. Copy the completed prefix
    /// before the next packet. Returns (0, length) after checking the BCS.
    pub fn sample(&mut self, x: i16, text: &mut [u8]) -> Option<(u32, usize)> {
        let p = self.phase;
        self.samples[p] = x;
        self.phase = (p + 1) & 3;
        let a = |i: usize| i32::from(self.samples[(p + i) & 3]);
        // A 2400 Hz cycle in four samples has opposite half-cycles.
        // At 1200 Hz the half-cycle correlation averages zero.
        let energy = a(0) * a(0) + a(1) * a(1) + a(2) * a(2) + a(3) * a(3);
        let same = 5 * (a(0) * a(2) + a(1) * a(3)) < -2 * energy;
        if !self.locked {
            let s = &mut self.sync[p];
            *s = (*s >> 1) | (((*s >> 31) ^ (!same as u32)) << 31);
            if *s >> 8 == 0x011616 || (!*s) >> 8 == 0x011616 {
                self.locked = true;
                self.selected = p;
                self.byte = 1;
            }
            return None;
        }
        if p != self.selected {
            return None;
        }
        self.byte = (self.byte >> 1) | (((self.byte >> 7) ^ (!same as u8)) << 7);
        self.bits += 1;
        if self.bits < 8 {
            return None;
        }
        self.bits = 0;
        self.crc ^= u16::from(self.byte);
        for _ in 0..8 {
            self.crc = (self.crc >> 1) ^ if self.crc & 1 != 0 { 0x8408 } else { 0 };
        }
        if self.suffix != 0 {
            self.suffix += 1;
            if self.suffix == 3 {
                let result = (self.crc == 0 && self.len >= 12).then_some((0, self.len));
                *self = Self::default();
                return result;
            }
        } else if self.byte.count_ones() & 1 == 0 || self.len == text.len() {
            *self = Self::default();
        } else {
            let ch = self.byte & 127;
            if ch == 3 || ch == 23 {
                self.suffix = 1;
            } else {
                text[self.len] = if (32..127).contains(&ch) { ch } else { b' ' };
                self.len += 1;
            }
        }
        None
    }
}
