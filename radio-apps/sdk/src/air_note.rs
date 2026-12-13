// SPDX-License-Identifier: Apache-2.0
//! C starts a note, D separates symbols. Two decimal digits per character.
pub const ALPHABET: &[u8] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.?";
pub const MAX: usize = 16;
const CAP: usize = 2 * MAX + 5;
fn crc(bytes: &[u8]) -> u8 {
    let mut c = 0u8;
    for &b in bytes {
        c ^= b;
        for _ in 0..8 {
            c = (c << 1) ^ if c & 128 != 0 { 7 } else { 0 };
        }
    }
    c
}
pub fn encode(text: &[u8]) -> Option<([u8; CAP], usize)> {
    if text.is_empty() || text.len() > MAX {
        return None;
    }
    let mut out = [b'0'; CAP];
    out[0] += text.len() as u8 / 10;
    out[1] += text.len() as u8 % 10;
    for (i, c) in text.iter().enumerate() {
        let n = ALPHABET.iter().position(|v| v == c)? as u8;
        out[2 + i * 2] += n / 10;
        out[3 + i * 2] += n % 10;
    }
    let at = 2 + text.len() * 2;
    let check = crc(&out[..at]);
    out[at] += check / 100;
    out[at + 1] += check / 10 % 10;
    out[at + 2] += check % 10;
    Some((out, at + 3))
}
pub struct Receiver {
    data: [u8; CAP],
    n: usize,
    active: bool,
    sep: bool,
    last: u8,
    stable: u8,
}
impl Receiver {
    pub fn new() -> Self {
        Self {
            data: [0; CAP],
            n: 0,
            active: false,
            sep: false,
            last: 0,
            stable: 0,
        }
    }
    pub fn sample(&mut self, c: u8) -> Option<([u8; MAX], usize)> {
        if c != self.last {
            self.last = c;
            self.stable = 1;
            return None;
        }
        self.stable = self.stable.saturating_add(1);
        if self.stable != 2 {
            return None;
        }
        if c == b'C' {
            self.active = true;
            self.n = 0;
            self.sep = false;
            return None;
        }
        if !self.active {
            return None;
        }
        if c == b'D' {
            self.sep = true;
            return None;
        }
        if !self.sep || !c.is_ascii_digit() {
            return None;
        }
        self.sep = false;
        self.data[self.n] = c;
        self.n += 1;
        if self.n < 2 {
            return None;
        }
        let pair = |a: u8, b: u8| usize::from(a - b'0') * 10 + usize::from(b - b'0');
        let len = pair(self.data[0], self.data[1]);
        if !(1..=MAX).contains(&len) {
            self.active = false;
            return None;
        }
        let end = 2 + len * 2;
        if self.n < end + 3 {
            return None;
        }
        self.active = false;
        if usize::from(crc(&self.data[..end]))
            != 100 * usize::from(self.data[end] - b'0')
                + pair(self.data[end + 1], self.data[end + 2])
        {
            return None;
        }
        let mut msg = [b' '; MAX];
        for (i, p) in self.data[2..end].chunks_exact(2).enumerate() {
            msg[i] = *ALPHABET.get(pair(p[0], p[1]))?;
        }
        Some((msg, len))
    }
}
