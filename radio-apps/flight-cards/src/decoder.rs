// SPDX-License-Identifier: Apache-2.0
//! ACARS receive path, 19200 samples/s. No heap and no frame repairs.
//! A 1200 Hz interval toggles the data bit, 2400 Hz preserves it.
#[derive(Default)]
pub struct Decoder {
    dc: i32,
    x: [i32; 4],
    history: [i32; 5],
    phase: u8,
    low: bool,
    shift: u32,
    byte: u8,
    bits: u8,
    inverted: bool,
    pub active: bool,
    crc: u16,
    count: usize,
    tail: u8,
}

impl Decoder {
    pub fn sample(&mut self, input: i16, frame: &mut [u8; 240]) -> Option<usize> {
        // For each sinusoid, x[t-2]+x[t+2] = 2*cos(2*w)*x[t].
        // The two coefficients straddle 0.707. Average the signed
        // discrimination energy over five samples before slicing it.
        let x = i32::from(input) - (self.dc >> 7);
        self.dc += x;
        let mid = self.x[1];
        let energy = (mid * ((x + self.x[3]) * 32 - 23 * mid)) >> 7;
        self.x = [x, self.x[0], mid, self.x[2]];
        let h = self.history;
        self.history = [energy, h[0], h[1], h[2], h[3]];
        let low = energy + h[0] + h[1] + h[2] + h[3] > 0;
        // Move at most one sample toward an observed symbol boundary.
        if low != self.low {
            self.low = low;
            match self.phase {
                1..=3 => self.phase -= 1,
                5..=7 => self.phase += 1,
                _ => {}
            }
        }
        let decide = self.phase == 4;
        self.phase = (self.phase + 1) & 7;
        if !decide {
            return None;
        }
        let bit = ((self.shift >> 23) ^ u32::from(low)) & 1;
        self.shift = (self.shift >> 1) | (bit << 23);
        if !self.active {
            if self.shift == 0x011616 || self.shift == 0xfee9e9 {
                self.active = true;
                self.inverted = self.shift == 0xfee9e9;
                self.crc = 0;
                self.count = 0;
                self.bits = 0;
                self.tail = 0;
            }
            return None;
        }
        self.byte = (self.byte >> 1) | (((bit as u8) ^ u8::from(self.inverted)) << 7);
        self.bits += 1;
        if self.bits != 8 {
            return None;
        }
        self.bits = 0;
        let b = self.byte;
        self.crc ^= u16::from(b);
        for _ in 0..8 {
            self.crc = (self.crc >> 1) ^ if self.crc & 1 != 0 { 0x8408 } else { 0 };
        }
        if self.tail != 0 {
            self.tail -= 1;
            if self.tail == 0 {
                self.active = false;
                if self.crc == 0 && self.count >= 13 {
                    return Some(self.count);
                }
            }
        } else if b.count_ones() & 1 == 0 || self.count >= frame.len() {
            self.active = false;
        } else if b == 0x83 || b == 0x97 {
            self.tail = 2;
        } else {
            frame[self.count] = b & 127;
            self.count += 1;
        }
        None
    }
}
