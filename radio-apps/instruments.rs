// SPDX-License-Identifier: Apache-2.0
//! Receive instruments. Audio blocks are 20 ms of signed 9.6 kHz PCM.
#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // Each package selects one decoder.
pub enum Mode {
    Cw,
    Aprs,
    Dtmf,
}

pub(super) struct Instruments {
    pub text: [u8; 60],
    pub len: usize,
    pub wpm: u8,
    mark: bool,
    ticks: u16,
    code: usize,
    last: u8,
    held: u8,
    packet: Packet,
}
impl Instruments {
    pub const fn new() -> Self {
        Self {
            text: [0; 60],
            len: 0,
            wpm: 15,
            mark: false,
            ticks: 0,
            code: 1,
            last: 0,
            held: 0,
            packet: Packet::new(),
        }
    }
    pub fn reset(&mut self) {
        *self = Self::new();
    }
    fn push(&mut self, c: u8) {
        if self.len == self.text.len() {
            self.text.copy_within(20.., 0);
            self.len -= 20;
        }
        self.text[self.len] = c;
        self.len += 1;
    }
    fn morse(&mut self, on: bool) -> bool {
        // Binary Morse tree, root 1, dit goes left and dah right.
        const TREE: &[u8] = b"  ETIANMSURWDKGOHVF L PJBXCYZQ  54 3   2       16       7   8 90";
        let unit = (60 + u16::from(self.wpm) / 2) / u16::from(self.wpm);
        if self.mark != on {
            if self.mark && self.ticks >= (unit / 2).max(1) {
                self.code = (self.code * 2 + usize::from(self.ticks >= unit * 2)).min(64);
            }
            self.mark = on;
            self.ticks = 0;
        }
        self.ticks = self.ticks.saturating_add(1);
        if !on && self.ticks == 2 * unit && self.code > 1 {
            let c = TREE.get(self.code).copied().unwrap_or(b'?');
            self.push(if c == b' ' { b'?' } else { c });
            self.code = 1;
            return true;
        }
        if !on && self.ticks == 6 * unit && self.len > 0 && self.text[self.len - 1] != b' ' {
            self.push(b' ');
            return true;
        }
        false
    }
}

#[cfg(test)]
#[path = "sdk/src/dtmf.rs"]
mod dtmf;
#[cfg(not(test))]
use clearwave_app::dtmf;
pub(crate) use dtmf::digit;
use dtmf::power;

impl Instruments {
    /// Demodulate between conversions so a block of DSP never stalls sampling.
    pub fn packet_sample(&mut self, sample: i16) -> bool {
        let d = self;
        if d.packet.sample(sample) {
            d.len = d.packet.render(&mut d.text);
            return true;
        }
        false
    }
    #[inline(always)]
    pub fn audio_block(&mut self, mode: Mode, s: &[i16; 192]) -> bool {
        let d = self;
        match mode {
            Mode::Cw => d.morse(power(s, 14694) > 350),
            Mode::Aprs => false,
            Mode::Dtmf => {
                let c = digit(s);
                if c != d.last {
                    d.last = c;
                    d.held = 0;
                }
                d.held = d.held.saturating_add(1);
                if c != 0 && d.held == 2 {
                    d.push(c);
                    return true;
                }
                false
            }
        }
    }
}

// Bell 202: two one-symbol quadrature correlators, NRZI clock correction
// on each transition, then HDLC flag detection and bit unstuffing.
struct Packet {
    window: [i16; 8],
    previous: bool,
    level: bool,
    phase: u8,
    shift: u8,
    active: bool,
    ones: u8,
    bits: usize,
    bytes: [u8; 330],
    end: usize,
}
impl Packet {
    const fn new() -> Self {
        Self {
            window: [0; 8],
            previous: false,
            level: false,
            phase: 0,
            shift: 0,
            active: false,
            ones: 0,
            bits: 0,
            bytes: [0; 330],
            end: 0,
        }
    }
    fn sample(&mut self, v: i16) -> bool {
        self.window.copy_within(1.., 0);
        self.window[7] = v >> 3;
        let energy = |cos: [i16; 8], sin: [i16; 8]| {
            let dot = |coeff: [i16; 8]| {
                let mut n = 0i32;
                for (i, c) in coeff.iter().enumerate() {
                    n += i32::from(*c) * i32::from(self.window[i]);
                }
                n >> 5
            };
            let (x, y) = (dot(cos), dot(sin));
            x * x + y * y
        };
        let level = energy(
            [64, 45, 0, -45, -64, -45, 0, 45],
            [0, 45, 64, 45, 0, -45, -64, -45],
        ) > energy(
            [64, 8, -62, -24, 55, 39, -45, -51],
            [0, 63, 17, -59, -32, 51, 45, -39],
        );
        if level != self.level {
            self.level = level;
            self.phase = if self.phase < 4 {
                self.phase.saturating_sub(1)
            } else {
                (self.phase + 1) % 8
            };
        }
        self.phase = (self.phase + 1) % 8;
        if self.phase != 4 {
            return false;
        }
        let bit = level == self.previous;
        self.shift = (self.shift >> 1) | (u8::from(bit) << 7);
        self.previous = level;
        if self.shift == 0x7e {
            let n = self.bits.saturating_sub(7) / 8;
            let good = self.active && self.bits % 8 == 7 && n >= 18 && self.valid(n);
            self.active = true;
            self.bits = 0;
            self.ones = 0;
            if good {
                self.end = n;
                self.active = false;
            }
            return good;
        }
        if !self.active {
            return false;
        }
        if bit {
            self.ones += 1;
        } else {
            let stuffed = self.ones == 5;
            self.ones = 0;
            if stuffed {
                return false;
            }
        }
        if self.ones >= 7 || self.bits >= self.bytes.len() * 8 {
            self.active = false;
            return false;
        }
        let i = self.bits / 8;
        if self.bits % 8 == 0 {
            self.bytes[i] = 0;
        }
        self.bytes[i] |= u8::from(bit) << (self.bits % 8);
        self.bits += 1;
        false
    }
    fn valid(&self, n: usize) -> bool {
        let mut crc = 0xffffu16;
        for &v in &self.bytes[..n] {
            crc ^= u16::from(v);
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    (crc >> 1) ^ 0x8408
                } else {
                    crc >> 1
                };
            }
        }
        crc == 0xf0b8 && self.info(n).is_some()
    }
    fn info(&self, n: usize) -> Option<usize> {
        let mut pos = 14;
        while pos + 4 <= n && self.bytes[pos - 1] & 1 == 0 {
            pos += 7;
        }
        (pos + 4 <= n && self.bytes[pos..pos + 2] == [3, 0xf0]).then_some(pos + 2)
    }
    fn render(&self, out: &mut [u8; 60]) -> usize {
        let n = self.end;
        let Some(start) = self.info(n) else { return 0 };
        let mut len = 0;
        for c in &self.bytes[7..13] {
            let v = c >> 1;
            if v != 32 {
                out[len] = v;
                len += 1;
            }
        }
        let ssid = (self.bytes[13] >> 1) & 15;
        if ssid > 0 {
            out[len] = b'-';
            len += 1;
            if ssid >= 10 {
                out[len] = b'1';
                len += 1;
            }
            out[len] = b'0' + ssid % 10;
            len += 1;
        }
        out[len] = b' ';
        len += 1;
        for &v in &self.bytes[start..n - 2] {
            if len == out.len() {
                break;
            }
            out[len] = if (32..=126).contains(&v) { v } else { b'.' };
            len += 1;
        }
        len
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use core::f64::consts::TAU;
    use std::vec::Vec;

    #[test]
    fn dtmf_pairs_and_single_tone_rejection() {
        for (r, lo) in [697, 770, 852, 941].iter().enumerate() {
            for (c, hi) in [1209, 1336, 1477, 1633].iter().enumerate() {
                let tone = |i: usize, hz: i32| {
                    (500.0 * (i as f64 * TAU * (hz as f64) / 9600.).sin()) as i16
                };
                assert_eq!(
                    digit(&core::array::from_fn(|i| tone(i, *lo) + tone(i, *hi))),
                    b"123A456B789C*0#D"[4 * r + c]
                );
                assert_eq!(digit(&core::array::from_fn(|i| tone(i, *hi))), 0);
            }
        }
        assert_eq!(digit(&[0; 192]), 0);
    }
    #[test]
    fn cw_audio_sos() {
        let mut ui = Instruments::new();
        let tone = core::array::from_fn(|i| (350.0 * (i as f64 * TAU * 700. / 9600.).sin()) as i16);
        for duration in [4, 12, 4] {
            for _ in 0..3 {
                for _ in 0..duration {
                    ui.audio_block(Mode::Cw, &tone);
                }
                for _ in 0..4 {
                    ui.audio_block(Mode::Cw, &[0; 192]);
                }
            }
            for _ in 0..8 {
                ui.audio_block(Mode::Cw, &[0; 192]);
            }
        }
        assert_eq!(&ui.text[..3], b"SOS");
    }

    #[test]
    fn bell202_audio_framing_stuffing_and_crc() {
        let mut frame = Vec::new();
        for (call, ssid) in [(b"APRS  ", 0x60), (b"N0CALL", 0x63)] {
            frame.extend(call.iter().map(|b| b << 1));
            frame.push(ssid);
        }
        frame.extend_from_slice(b"\x03\xf0>Test~~~");
        let mut fcs = 0xffffu16;
        for b in &frame {
            fcs ^= *b as u16;
            for _ in 0..8 {
                fcs = (fcs >> 1) ^ if fcs & 1 != 0 { 0x8408 } else { 0 };
            }
        }
        frame.extend_from_slice(&(!fcs).to_le_bytes());
        for corrupt in [false, true] {
            frame[17] ^= u8::from(corrupt);
            let mut bits = Vec::new();
            let flag = [0, 1, 1, 1, 1, 1, 1, 0];
            for _ in 0..20 {
                bits.extend(flag);
            }
            let mut ones = 0;
            for b in &frame {
                for i in 0..8 {
                    let bit = (b >> i) & 1;
                    bits.push(bit);
                    ones = if bit == 1 { ones + 1 } else { 0 };
                    if ones == 5 {
                        bits.push(0);
                        ones = 0;
                    }
                }
            }
            bits.extend(flag);
            bits.extend(flag);
            let mut packet = Packet::new();
            let mut phase = 0.0f64;
            let mut mark = false;
            let mut got = false;
            for bit in bits {
                if bit == 0 {
                    mark = !mark;
                }
                for _ in 0..8 {
                    let sample = (phase.sin() * 350.) as i16;
                    phase += TAU * if mark { 1200. } else { 2200. } / 9600.;
                    if packet.sample(sample) {
                        let mut out = [0; 60];
                        let len = packet.render(&mut out);
                        assert_eq!(&out[..len], b"N0CALL-1 >Test~~~");
                        got = true;
                    }
                }
            }
            assert_eq!(got, !corrupt);
        }
    }
}

#[cfg(not(test))]
#[inline(always)]
pub fn run(r: clearwave_app::Radio, title: &[u8], mode: Mode) {
    use clearwave_app::{Font, Key, Modulation, Sampler, panel::*};
    if !r.decoder_input(r.frequency(), Modulation::FmAudio) {
        return;
    }
    r.audio_open();
    let mut d = Instruments::new();
    let mut clock = Sampler::<5000>::start();
    let mut hold = false;
    let mut dirty = true;
    loop {
        if let Some(key) = r.key() {
            match key {
                Key::Exit | Key::F => break,
                Key::Menu => hold = !hold,
                Key::Star => d.reset(),
                Key::Up if mode == Mode::Cw => d.wpm = (d.wpm + 1).min(30),
                Key::Down if mode == Mode::Cw => d.wpm = (d.wpm - 1).max(6),
                _ => {}
            }
            dirty = true;
        }
        if dirty {
            begin(r, title, if hold { b"HOLD" } else { b"RX" });
            for (i, line) in d.text[..d.len].chunks(20).enumerate() {
                r.text(3, 12 + i as u8 * 10, Font::Normal, line, true);
            }
            if mode == Mode::Cw {
                number(r, 4, 44, Font::Tiny, d.wpm.into());
                tiny(r, 16, 44, b"WPM   UP DOWN");
            }
            hint(r, b"M HOLD   * RESET");
            dirty = false;
        }
        if hold {
            r.delay_ms(10);
        } else if mode == Mode::Aprs {
            // Demodulate between conversions. Never repaint mid-packet.
            for _ in 0..192 {
                if d.packet_sample(clock.sample(r)) {
                    dirty = true;
                    break;
                }
            }
        } else {
            let mut samples = [0; 192];
            for v in &mut samples {
                *v = clock.sample(r);
            }
            dirty = d.audio_block(mode, &samples);
        }
    }
    r.audio_close();
}
