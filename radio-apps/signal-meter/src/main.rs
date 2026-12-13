// SPDX-License-Identifier: Apache-2.0
//! Signal meter: the level on the radio's frequency in dBm and S-units, a
//! peak hold and the last 100 readings. Up and Down tune in 12.5 kHz steps,
//! M turns the speaker on or off, * clears the peak, EXIT goes back.
#![no_std]
#![no_main]

use clearwave_app::{Font, Key, Modulation, Radio};

clearwave_app::entry!(main);

const STEP_10HZ: u32 = 1_250;
const GRAPH: usize = 100;

/// Raw BK4829 RSSI to dBm, as the stock firmware estimates it.
fn dbm(raw: u16) -> i16 {
    (raw / 2) as i16 - 160
}

/// S-units on VHF/UHF: S9 = -93 dBm, 6 dB per unit.
fn s_unit(dbm: i16) -> u8 {
    ((dbm + 147).max(0) / 6).min(9) as u8
}

fn number(mut value: u32, out: &mut [u8]) -> usize {
    let mut tmp = [0u8; 10];
    let mut n = 0;
    loop {
        tmp[n] = b'0' + (value % 10) as u8;
        n += 1;
        value /= 10;
        if value == 0 {
            break;
        }
    }
    for i in 0..n {
        out[i] = tmp[n - 1 - i];
    }
    n
}

/// "145.50000" from 10 Hz units.
fn mhz(f: u32, out: &mut [u8; 12]) -> usize {
    let mut n = number(f / 100_000, out);
    out[n] = b'.';
    n += 1;
    let frac = f % 100_000;
    let mut d = 10_000;
    while d > 0 {
        out[n] = b'0' + (frac / d % 10) as u8;
        n += 1;
        d /= 10;
    }
    n
}

fn main(radio: Radio) {
    let mut frequency = radio.frequency();
    if !radio.tune(frequency, Modulation::Fm) {
        frequency = 14_550_000;
        radio.tune(frequency, Modulation::Fm);
    }
    let mut speaker = false;
    let mut peak = 0u16;
    // A ring: `head` is the oldest reading.
    let mut history = [0u8; GRAPH];
    let mut head = 0usize;
    let mut sampled = radio.now_ms();
    loop {
        match radio.key() {
            Some(Key::Exit) => break,
            Some(k @ (Key::Up | Key::Down)) => {
                let next = if k == Key::Up {
                    frequency + STEP_10HZ
                } else {
                    frequency - STEP_10HZ
                };
                if radio.tune(next, Modulation::Fm) {
                    frequency = next;
                    radio.speaker(speaker);
                    peak = 0;
                }
            }
            Some(Key::Menu) => {
                speaker = !speaker;
                radio.speaker(speaker);
            }
            Some(Key::Star) => peak = 0,
            _ => {}
        }
        let raw = radio.rssi();
        peak = peak.max(raw);
        let now = radio.now_ms();
        if now.wrapping_sub(sampled) >= 250 {
            sampled = now;
            history[head] = (raw.saturating_sub(60) / 8).min(17) as u8;
            head = (head + 1) % GRAPH;
        }

        let mut buf = [0u8; 12];
        let n = mhz(frequency, &mut buf);
        clearwave_app::panel::begin(radio, b"SIGNAL METER", &buf[..n]);
        // Level in dBm, big.
        let level = dbm(raw);
        // The big font has digits only: draw the minus sign.
        let mut x = 0;
        if level < 0 {
            radio.fill(1, 19, 5, 2, true);
            x = 7;
        }
        let n = number(level.unsigned_abs().into(), &mut buf);
        x = radio.text(x, 12, Font::Big, &buf[..n], true);
        radio.text(x + 2, 20, Font::Tiny, b"DBM", true);
        let s = s_unit(level);
        let su = [b'S', b'0' + s];
        radio.text(104, 14, Font::Normal, &su, true);
        if level > -93 {
            radio.text(116, 14, Font::Tiny, b"+", true);
        }
        // Bar with a peak tick: 128 px for 60–315 raw.
        let bar = |r: u16| (r.saturating_sub(60) / 2).min(127) as u8;
        radio.fill(0, 30, bar(raw), 3, true);
        radio.fill(bar(peak), 29, 1, 5, true);
        // History graph.
        for i in 0..GRAPH {
            let h = history[(head + i) % GRAPH];
            if h > 0 {
                radio.fill(14 + i as u8, 52 - h, 1, h, true);
            }
        }
        radio.fill(14, 52, GRAPH as u8, 1, true);
        clearwave_app::panel::hint(
            radio,
            if speaker {
                b"M MUTE   * RESET PEAK"
            } else {
                b"M LISTEN   * RESET PEAK"
            },
        );
        radio.delay_ms(20);
    }
    radio.speaker(false);
}
