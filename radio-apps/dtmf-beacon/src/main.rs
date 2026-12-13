// SPDX-License-Identifier: Apache-2.0
//! DTMF Beacon: sends a DTMF ID on the radio's frequency at a fixed interval,
//! unattended. It shows the level 3 transmit API: the radio asks the owner
//! once, applies the band profile, power cap, battery check and time limit,
//! and `Transmission` unkeys when it goes out of scope.
#![no_std]
#![no_main]
use clearwave_app::{Event, Font, Key, Power, Radio, TxError, panel};

clearwave_app::entry!(main);

const MAX_DIGITS: usize = 12;
const INTERVALS_S: [u16; 6] = [10, 30, 60, 120, 300, 600];

/// Settings in the 32-byte store: tag, interval index, length, digits.
struct Settings {
    interval: usize,
    len: usize,
    digits: [u8; MAX_DIGITS],
}

impl Settings {
    fn load(r: Radio) -> Self {
        let b = r.load();
        let ok = b[0] == 0xD7 && usize::from(b[2]) <= MAX_DIGITS && usize::from(b[1]) < INTERVALS_S.len();
        let mut digits = *b"123456789012";
        let len = if ok {
            digits.copy_from_slice(&b[3..3 + MAX_DIGITS]);
            usize::from(b[2])
        } else {
            4
        };
        Settings { interval: if ok { usize::from(b[1]) } else { 2 }, len, digits }
    }

    fn save(&self, r: Radio) {
        let mut b = [0xFF; 32];
        b[0] = 0xD7;
        b[1] = self.interval as u8;
        b[2] = self.len as u8;
        b[3..3 + MAX_DIGITS].copy_from_slice(&self.digits);
        if b != r.load() {
            r.save(&b);
        }
    }
}

fn main(r: Radio) {
    let mut s = Settings::load(r);
    let frequency = r.frequency();
    let mut running = false;
    let mut next = r.now_ms();
    let mut sent = 0u16;
    let mut status: &[u8] = b"READY";
    loop {
        let now = r.now_ms();
        if running && now.wrapping_sub(next) < u32::MAX / 2 {
            status = match send(r, frequency, &s.digits[..s.len]) {
                Ok(true) => {
                    sent = sent.wrapping_add(1);
                    b"SENT"
                }
                Ok(false) => b"CUT BY TIME LIMIT",
                Err(TxError::Denied) => {
                    running = false;
                    b"NOT ALLOWED"
                }
                Err(TxError::Unavailable) => {
                    running = false;
                    b"RECEIVE-ONLY RADIO"
                }
                Err(_) => {
                    running = false;
                    b"BAND OR POWER REFUSED"
                }
            };
            next = r.now_ms().wrapping_add(u32::from(INTERVALS_S[s.interval]) * 1000);
        }
        draw(r, &s, frequency, running, next.wrapping_sub(r.now_ms()), sent, status);
        match r.event(100) {
            Some(Event::Press(Key::Exit)) => break,
            Some(Event::Press(Key::Menu)) if s.len > 0 => {
                running = !running;
                next = r.now_ms();
                status = if running { b"STARTING" } else { b"STOPPED" };
            }
            Some(Event::Press(Key::Up)) if !running => s.interval = (s.interval + 1).min(INTERVALS_S.len() - 1),
            Some(Event::Press(Key::Down)) if !running => s.interval = s.interval.saturating_sub(1),
            Some(Event::Press(Key::Digit(d))) if !running && s.len < MAX_DIGITS => {
                s.digits[s.len] = b'0' + d;
                s.len += 1;
            }
            Some(Event::Press(Key::Star)) if !running => s.len = s.len.saturating_sub(1),
            _ => {}
        }
    }
    s.save(r);
}

/// One transmission: key up, a short lead-in, the digits, then unkey.
/// Returns false when the owner's time limit ended it early.
fn send(r: Radio, frequency: u32, digits: &[u8]) -> Result<bool, TxError> {
    let tx = r.transmit(frequency, Power::Owner)?;
    r.delay_ms(300);
    for &d in digits {
        tx.dtmf(Some(d));
        r.delay_ms(100);
        tx.dtmf(None);
        r.delay_ms(80);
        if !tx.on_air() {
            return Ok(false);
        }
    }
    r.delay_ms(150);
    Ok(tx.end())
}

fn draw(r: Radio, s: &Settings, frequency: u32, running: bool, left_ms: u32, sent: u16, status: &[u8]) {
    panel::begin(r, b"DTMF BEACON", if running { b"ON" } else { b"OFF" });
    panel::frequency(r, 2, 13, frequency);
    let x = r.text(2, 27, Font::Tiny, b"ID ", true);
    r.text(x, 27, Font::Tiny, &s.digits[..s.len], true);
    let x = r.text(2, 36, Font::Tiny, b"EVERY ", true);
    let x = panel::number(r, x, 36, Font::Tiny, INTERVALS_S[s.interval].into());
    let x = r.text(x, 36, Font::Tiny, b"S", true);
    if running {
        let x = r.text(x + 8, 36, Font::Tiny, b"NEXT ", true);
        panel::number(r, x, 36, Font::Tiny, (left_ms.min(600_000) / 1000) as i32);
    }
    let x = r.text(2, 45, Font::Tiny, status, true);
    if sent > 0 {
        panel::number(r, x + 6, 45, Font::Tiny, sent.into());
    }
    panel::hint(r, if running { b"M STOP" } else { b"M START 0-9 ID UP DN TIME" });
}
