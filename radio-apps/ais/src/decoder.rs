// SPDX-License-Identifier: Apache-2.0
//! AIS position reports. Air bytes arrive LSB first. Fields inside the
//! reconstructed bytes are numbered MSB first (ITU-R M.1371).

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub mmsi: u32,
    pub lat: i32,
    pub lon: i32,
    pub speed: u32,
    pub course: u32,
}

fn position(data: &[u8]) -> Option<Position> {
    let offset = match (data.first()? >> 2, data.len()) {
        (1..=3, 21) => 50,
        (18, 21) | (19, 39) => 46,
        _ => return None,
    };
    let field = |start: usize, bits: usize| {
        let mut v = 0u32;
        for i in start..start + bits {
            v = (v << 1) | u32::from(data[i / 8] >> (7 - i % 8) & 1);
        }
        v
    };
    let mmsi = field(8, 30);
    let lon = (field(offset + 11, 28) << 4) as i32 >> 4;
    let lat = (field(offset + 39, 27) << 5) as i32 >> 5;
    if !(1..=999_999_999).contains(&mmsi) || lon.abs() > 180 * 600_000 || lat.abs() > 90 * 600_000 {
        return None;
    }
    Some(Position {
        mmsi,
        lat,
        lon,
        speed: field(offset, 10),
        course: field(offset + 66, 12),
    })
}

#[derive(Default)]
pub struct Decoder {
    dc: i32,
    delay: [i32; 4],
    peak: i32,
    high: bool,
    phase: i32,
    last: bool,
    shift: u8,
    ones: u8,
    pub collecting: bool,
    bits: usize,
    // Two chunks keep Default derivable on no_std. Type 19 plus its FCS is 41 bytes.
    payload: [[u8; 21]; 2],
    crc: u16,
    byte: u8,
}

impl Decoder {
    /// Four discriminator samples per symbol. Emphasise short pulses,
    /// then use hysteresis so a drooping plateau keeps its polarity.
    pub fn sample(&mut self, raw: i16) -> Option<Position> {
        let x = i32::from(raw) - (self.dc >> 7);
        self.dc += x;
        let signal = 4 * self.delay[2] - x - self.delay[0];
        self.delay[0] = self.delay[1];
        self.delay[1] = self.delay[2];
        self.delay[2] = self.delay[3];
        self.delay[3] = x;
        self.peak = signal.abs().max(self.peak - (self.peak >> 7) - 1);
        if signal.abs() > (self.peak / 4).max(5) && (signal > 0) != self.high {
            self.high = !self.high;
            // Phase 0 is the eye centre, 128 the ideal edge.
            self.phase += (128 - self.phase) / 3;
        }
        self.phase += 64;
        if self.phase < 256 {
            return None;
        }
        self.phase -= 256;
        let bit = self.last == self.high;
        self.last = self.high;
        self.bit(u8::from(bit))
    }

    fn bit(&mut self, bit: u8) -> Option<Position> {
        self.shift = (self.shift << 1) | bit;
        if self.shift == 0x7e {
            // The first seven flag bits are in the partial byte. Only
            // complete bytes have been folded into the X.25 residue.
            let n = self.bits / 8;
            let good = self.collecting && self.bits % 8 == 7 && n >= 2 && self.crc == 0xf0b8;
            self.bits = 0;
            self.crc = 0xffff;
            self.ones = 0;
            self.collecting = true;
            return if good {
                position(&self.payload.as_flattened()[..n - 2])
            } else {
                None
            };
        }
        if !self.collecting {
            return None;
        }
        if bit == 0 {
            let stuffed = self.ones == 5;
            self.ones = 0;
            if stuffed {
                return None;
            }
        } else {
            self.ones += 1;
            if self.ones > 6 {
                self.collecting = false;
                return None;
            }
        }
        self.byte = (self.byte >> 1) | (bit << 7);
        self.bits += 1;
        if self.bits % 8 == 0 {
            let n = self.bits / 8;
            let Some(dest) = self.payload.as_flattened_mut().get_mut(n - 1) else {
                self.collecting = false;
                return None;
            };
            *dest = self.byte;
            self.crc ^= u16::from(self.byte);
            for _ in 0..8 {
                self.crc = (self.crc >> 1) ^ if self.crc & 1 != 0 { 0x8408 } else { 0 };
            }
        }
        None
    }
}
