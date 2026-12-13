// SPDX-License-Identifier: Apache-2.0
//! Receive monochrome previews at 12 kHz. Each sync pulse starts a new
//! luminance sweep, so clock error does not accumulate across the picture.

pub struct Mode {
    pub name: &'static [u8],
    pub periods: u16,
    pub scan: u16,
    pub porch: u16,
    pub sync_ms: u8,
    pub line_ms: u16,
}

// Robot lines or PD pairs. For PD, sample the first luminance sweep
// of a pair and leave both colour sweeps and the second line unused.
pub const MODES: [Mode; 4] = [
    Mode {
        name: b"Robot 36",
        periods: 240,
        scan: 1056,
        porch: 36,
        sync_ms: 9,
        line_ms: 150,
    },
    Mode {
        name: b"Robot 72",
        periods: 240,
        scan: 1656,
        porch: 36,
        sync_ms: 9,
        line_ms: 300,
    },
    Mode {
        name: b"PD120",
        periods: 248,
        scan: 1459,
        porch: 25,
        sync_ms: 20,
        line_ms: 508,
    },
    Mode {
        name: b"PD180",
        periods: 248,
        scan: 2196,
        porch: 25,
        sync_ms: 20,
        line_ms: 754,
    },
];

#[derive(Default)]
struct Tone {
    a: i32,
    b: i32,
    power: i32,
    cross: i32,
}

impl Tone {
    fn push(&mut self, sample: i32) {
        // For a sinusoid, a + sample = 2 * cos(omega) * b.
        self.cross += (self.a + sample) * self.b;
        self.power += self.b * self.b;
        self.a = self.b;
        self.b = sample;
    }

    fn read(&mut self) -> i32 {
        // Scale cos(omega) by 256. Shift both sums down before scaling
        // to keep a full-scale 18-sample window inside signed 32 bits.
        let energy = self.power >> 4;
        let result = if energy > 16 {
            ((self.cross >> 4) * 128) / energy
        } else {
            0
        };
        self.power = 0;
        self.cross = 0;
        result
    }
}

#[derive(Default)]
pub struct Decoder {
    dc: i32,
    tone: Tone,
    window: u16,
    pulse: u8,
    porch: u16,
    sweep: u16,
    pub line: u16,
    pub row: u8,
    pub pixels: [u8; 16],
}

impl Decoder {
    pub fn busy(&self) -> bool {
        self.pulse != 0 || self.porch != 0 || self.sweep != 0
    }

    /// True once per LCD row. Never buffer a second framebuffer on the stack.
    pub fn sample(&mut self, mode: &Mode, sample: i16) -> bool {
        let v = i32::from(sample) - (self.dc >> 6);
        self.dc += v;
        self.tone.push(v);
        if self.porch > 0 {
            self.porch -= 1;
            if self.porch == 0 {
                self.tone.read();
                self.sweep = 1;
            }
            return false;
        }
        if self.sweep > 0 {
            self.window += 128;
            if self.window >= mode.scan {
                self.window -= mode.scan;
                let x = self.sweep - 1;
                // 1500 Hz black = 181, 2300 Hz white = 92.
                let dither = [[0, 2], [3, 1]][self.row as usize & 1][x as usize & 1];
                if self.tone.read() >= 103 + 22 * dither {
                    self.pixels[x as usize / 8] |= 1 << (x % 8);
                }
                if self.sweep == 128 {
                    self.sweep = 0;
                    self.window = 0;
                    return true;
                }
                self.sweep += 1;
            }
            return false;
        }
        self.window += 1;
        if self.window < 12 {
            return false;
        }
        self.window = 0;
        // A 1200 Hz line sync measures 207. The first can follow a
        // contiguous 30 ms VIS stop bit.
        if (197..=216).contains(&self.tone.read()) {
            self.pulse = self.pulse.saturating_add(1);
            return false;
        }
        let width = core::mem::take(&mut self.pulse);
        if width.abs_diff(mode.sync_ms) > 2
            && !(self.line == 0 && width.abs_diff(mode.sync_ms + 30) <= 2)
        {
            return false;
        }
        if self.line >= mode.periods {
            return false;
        }
        let y = self.line * 64 / mode.periods;
        self.line += 1;
        if self.line == 1 || y != u16::from(self.row) {
            self.row = y as u8;
            self.pixels = [0; 16];
            // One non-sync window has already elapsed.
            self.porch = mode.porch - 12;
        }
        false
    }
}
