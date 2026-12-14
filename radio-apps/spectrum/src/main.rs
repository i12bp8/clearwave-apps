// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{
    Event,
    Font::{Big, Normal, Tiny},
    Key, Modulation, Radio, panel,
};
clearwave_app::entry!(main);

const STEPS: [u32; 4] = [625, 1250, 2500, 5000];
const SPANS: [&[u8]; 4] = [b"800 KHZ", b"1.6 MHZ", b"3.2 MHZ", b"6.4 MHZ"];
const LOW: u32 = 1_800_000;
const HIGH: u32 = 130_000_000;

struct Trace {
    raw: [u16; 128],
    peaks: [u8; 128],
    water: [u16; 128],
    floor: u16,
    phase: usize,
    best: usize,
}
impl Trace {
    const EMPTY: Self = Self {
        raw: [0; 128],
        peaks: [0; 128],
        water: [0; 128],
        floor: 0,
        phase: 0,
        best: 64,
    };
    fn update(&mut self, data: &[u16; 128]) {
        self.raw = *data;
        // Lower quartile of eight-channel blocks resists isolated carriers.
        let mut blocks = [0u16; 16];
        for (out, chunk) in blocks.iter_mut().zip(data.chunks_exact(8)) {
            *out = chunk.iter().sum::<u16>() / 8;
        }
        for i in 0..4 {
            for j in i + 1..16 {
                if blocks[j] < blocks[i] {
                    blocks.swap(i, j);
                }
            }
        }
        self.floor = blocks[3];
        self.phase = self.phase.wrapping_add(1);
        for (x, &v) in data.iter().enumerate() {
            if v > data[self.best] {
                self.best = x;
            }
            let delta = v.saturating_sub(self.floor).min(255) as u8;
            self.peaks[x] = delta.max(self.peaks[x].saturating_sub(2));
            // One packed time column per frequency. Dither across sweeps.
            let threshold = [3, 32, 56, 12][(x & 1) * 2 + (self.phase & 1)];
            self.water[x] = (self.water[x] << 1) | u16::from(delta > threshold);
        }
    }

    fn draw(&self, r: Radio, pos: usize, freq: u32, zoom: usize, tall: bool, hold: bool, rx: bool) {
        // Single-threaded app mode. Stage the plot outside the stack so
        // the display can keep showing the previous sweep during rendering.
        static mut PLOT: [u8; 1024] = [0; 1024];
        let f = unsafe { &mut *core::ptr::addr_of_mut!(PLOT) };
        f.fill(0);
        let bottom = if tall { 51 } else { 39 };
        for x in 0..128 {
            let delta = self.raw[x].saturating_sub(self.floor);
            let scale = |v: u16| {
                (v.min(8) * 2 + v.saturating_sub(8).min(84)) as usize * (bottom - 25) / 100
            };
            let h = scale(delta);
            let peak = scale(self.peaks[x].into());
            for y in 0..=bottom - 25 {
                let row = bottom - y;
                if y <= h || (y == peak && peak > h + 2) || (x == pos && y % 3 == 0) {
                    f[row / 8 * 128 + x] |= 1 << (row % 8);
                }
            }
            if !tall {
                f[640 + x] = self.water[x] as u8;
                f[768 + x] = (self.water[x] >> 8) as u8 & 15;
            }
            let d = x.abs_diff(pos);
            if d <= 3 {
                f[256 + x] |= ((1 << (4 - d)) - 1) << 5;
            }
            if d > 3 && x % 16 == 0 {
                f[256 + x] |= if x % 32 == 0 { 0x60 } else { 0x20 };
            }
            if d == 0 {
                f[384 + x] |= 1;
            }
        }
        let Some(screen) = r.frame() else { return };
        screen.copy_from_slice(f);
        let mut digits = *b"0000.00000";
        let mut n = freq;
        for i in (0..10).rev() {
            if i != 4 {
                digits[i] = b'0' + (n % 10) as u8;
                n /= 10;
            }
        }
        let first = if digits[0] != b'0' {
            0
        } else if digits[1] != b'0' {
            1
        } else {
            2
        };
        let end = r.text(0, 0, Big, &digits[first..8], true);
        if digits[8..] != *b"00" {
            r.text(end, 6, Normal, &digits[8..], true);
        }
        let raw = if rx { r.rssi() } else { self.raw[pos] };
        let end = panel::number(r, 98, 12, Tiny, panel::dbm(raw));
        r.text(end + 1, 12, Tiny, b"DBM", true);
        r.text(
            100,
            2,
            Normal,
            if rx {
                b"FM"
            } else if hold {
                b"HOLD"
            } else {
                b"LIVE"
            },
            true,
        );
        if tall {
            r.text(if pos < 40 { 98 } else { 0 }, 24, Tiny, SPANS[zoom], true);
        }
        r.fill(0, 54, 128, 10, true);
        r.text(
            3,
            56,
            Normal,
            if rx {
                b"M  Stop listening"
            } else {
                b"UP/DN Tune    M Menu"
            },
            false,
        );
        r.present();
    }
}

// The event API debounces inside the firmware. Drain releases so a
// queued press (direct transition between keys) is handled immediately.
fn input(r: Radio, wait: u32) -> Option<Key> {
    let mut timeout = wait;
    loop {
        match r.event(timeout)? {
            Event::Press(k) => return Some(k),
            _ => timeout = 0,
        }
    }
}

fn menu(r: Radio, zoom: usize, tall: bool, hold: bool) -> Option<Key> {
    let mut row = 0usize;
    loop {
        r.clear();
        let labels: [&[u8]; 5] = [
            b"Listen in FM",
            b"Strongest signal",
            b"Span",
            if tall {
                b"Show waterfall"
            } else {
                b"Hide waterfall"
            },
            if hold {
                b"Resume sweep"
            } else {
                b"Freeze sweep"
            },
        ];
        for (i, label) in labels.iter().enumerate() {
            let y = i as u8 * 11;
            r.text(4, y + 2, Normal, label, true);
            if i == 2 {
                r.text(68, y + 2, Normal, SPANS[zoom], true);
            }
            if row == i {
                r.invert(0, y, 128, 10);
            }
        }
        r.text(2, 57, Tiny, b"UP/DN MOVE   M OK   EXIT BACK", true);
        r.present();
        loop {
            match input(r, 40) {
                Some(Key::Exit | Key::F) => return None,
                Some(Key::Menu) => {
                    return Some(
                        [
                            Key::Menu,
                            Key::Digit(3),
                            Key::Digit(1),
                            Key::Digit(2),
                            Key::Star,
                        ][row],
                    );
                }
                Some(Key::Up) => row = (row + 4) % 5,
                Some(Key::Down) => row = (row + 1) % 5,
                _ => continue,
            }
            break;
        }
    }
}

fn main(r: Radio) {
    let mut trace = Trace::EMPTY;
    let mut data = [0u16; 128];
    let mut zoom = 1;
    let mut freq = r.frequency().clamp(LOW, HIGH);
    let mut start = freq
        .saturating_sub(64 * STEPS[zoom])
        .clamp(LOW, HIGH - 127 * STEPS[zoom]);
    let (mut tall, mut hold, mut rx) = (true, false, false);
    r.speaker(false);
    if !r.tune(freq, Modulation::Fm) {
        return;
    }
    loop {
        let step = STEPS[zoom];
        let pos = ((freq - start) / step) as usize;
        freq = start + pos as u32 * step;
        let mut next = input(r, 0);
        if !rx && !hold && next.is_none() {
            // Observe presses during acquisition, including when sweep
            // returns early because the physical keypad changed.
            let mut complete = true;
            for (i, chunk) in data.chunks_mut(16).enumerate() {
                let n = r.sweep(start + i as u32 * 16 * step, step, chunk, 500);
                next = input(r, 0);
                if n != chunk.len() || next.is_some() {
                    complete = false;
                    break;
                }
            }
            if complete {
                trace.update(&data);
            }
        }
        if next.is_none() {
            trace.draw(r, pos, freq, zoom, tall, hold, rx);
            next = input(r, if rx { 80 } else { 10 });
            while hold && !rx && next.is_none() {
                next = input(r, 40);
            }
        }
        let Some(key) = next else { continue };
        if rx && matches!(key, Key::Exit | Key::Menu) {
            r.speaker(false);
            rx = false;
            continue;
        }
        let key = if key == Key::Menu {
            let Some(action) = menu(r, zoom, tall, hold) else {
                continue;
            };
            action
        } else {
            key
        };
        if matches!(key, Key::Exit | Key::F) {
            r.speaker(false);
            return;
        }
        if key == Key::Digit(2) {
            tall = !tall;
            continue;
        }
        if rx {
            r.speaker(false);
            rx = false;
        }
        let old = (start, zoom);
        match key {
            Key::Menu => {
                rx = r.tune(freq, Modulation::Fm);
                r.speaker(rx);
            }
            Key::Star => hold = !hold,
            Key::Digit(3) => freq = start + trace.best as u32 * step,
            Key::Digit(1) => {
                zoom = (zoom + 1) % STEPS.len();
                let s = STEPS[zoom];
                start = freq.saturating_sub(64 * s).clamp(LOW, HIGH - 127 * s);
            }
            Key::Up if freq + step <= HIGH => {
                freq += step;
                if pos == 127 {
                    start = (start + 16 * step).min(HIGH - 127 * step);
                }
            }
            Key::Down if freq >= LOW + step => {
                freq -= step;
                if pos == 0 {
                    start = start.saturating_sub(16 * step).max(LOW);
                }
            }
            _ => {}
        }
        if old != (start, zoom) {
            trace = Trace::EMPTY;
            hold = false;
        }
    }
}
