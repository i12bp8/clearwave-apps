// SPDX-License-Identifier: Apache-2.0
//! Morse starter: listen to received audio and turn a tone into letters.
//!
//! What it shows
//! - Audio input: `panel::audio` opens the ADC (asking before it uses the
//!   speaker route), samples 9.6 kHz audio in fixed blocks with
//!   `Sampler`, and closes the ADC again on EXIT.
//! - DSP: `dsp::power` is a fixed-point Goertzel filter. It measures how
//!   much of one frequency is in a block: a cheap single-bin FFT.
//! - Timing: durations come from `now_ms()`, not from counting blocks,
//!   because drawing between blocks takes time too.
//! - A Morse decoder small enough to read in one sitting.
//!
//! Tune the radio to a CW or MCW signal before opening the app; it listens
//! on the frequency the radio was on.
#![no_std]
#![no_main]

use clearwave_app::{Font, Key, Radio, dsp, panel::*};

clearwave_app::entry!(main);

/// Pitches the detector can listen for, and their Goertzel coefficients,
/// round(8192 × cos(2π f / 9600)). Computed offline so the app needs no
/// floating point (which would cost several hundred bytes of code).
const PITCH_HZ: [u16; 6] = [500, 600, 700, 800, 900, 1000];
const COEFF: [i32; 6] = [7757, 7568, 7347, 7094, 6811, 6499];

/// Binary Morse tree: start at 1, a dit goes to 2n and a dah to 2n + 1.
/// The letter for a finished code is TREE[n]; spaces mark unused codes.
const TREE: &[u8; 64] = b"  ETIANMSURWDKGOHVF L PJBXCYZQ  54 3   2       16       7   8 90";

fn main(r: Radio) {
    let mut pitch = 2; // 700 Hz, a common CW sidetone
    let mut text = [b' '; 30]; // the last 30 decoded characters
    let mut floor = 0u32; // slow average of the noise power
    let mut peak = 1u32; // slow average of the tone power
    let mut power = 0u32;
    let mut on = false; // is the key down right now?
    let mut since = r.now_ms(); // when `on` last changed
    let mut dit = 80u32; // estimated dit length in ms (80 ms ≈ 15 WPM)
    let mut code = 1usize; // position in TREE while a letter is keyed
    let mut spaced = true; // a word space was already written

    // 192 samples at 9.6 kHz = 20 ms per block. The closure runs once per
    // block with the samples and the key pressed meanwhile (if any).
    audio::<192>(r, |samples, key| {
        match key {
            Some(Key::Up) => pitch = (pitch + 1).min(PITCH_HZ.len() - 1),
            Some(Key::Down) => pitch = pitch.saturating_sub(1),
            Some(Key::Menu) => text = [b' '; 30],
            _ => {}
        }

        // Detect: compare the tone's power with running estimates of the
        // noise floor and the tone level, and switch half way between them.
        power = dsp::power(samples, COEFF[pitch]);
        if power < floor || floor == 0 {
            floor = power; // follow the floor down at once
        } else {
            floor += (power - floor) / 64; // and creep up slowly
        }
        if power > peak {
            peak = power;
        } else {
            peak -= (peak - floor) / 128; // let an old peak fade
        }
        let threshold = floor + (peak - floor) / 2;
        let now_on = power > threshold && peak / 4 > floor; // ignore pure noise

        // Decode: measure how long each mark and gap lasted.
        let now = r.now_ms();
        let held = now.wrapping_sub(since);
        if now_on != on {
            if on {
                // A mark just ended: shorter than 2 dits is a dit.
                let is_dah = held > 2 * dit;
                if !is_dah {
                    dit = (3 * dit + held.clamp(20, 300)) / 4; // track the speed
                }
                code = (code * 2 + is_dah as usize).min(63);
            }
            on = now_on;
            since = now;
        } else if !on && code > 1 && held > 2 * dit {
            // A gap of about 3 dits ends the letter.
            let c = TREE[code];
            push(&mut text, if c == b' ' { b'?' } else { c }); // ? = unknown code
            code = 1;
            spaced = false;
        } else if !on && !spaced && held > 6 * dit {
            // A gap of about 7 dits ends the word.
            push(&mut text, b' ');
            spaced = true;
        }

        // Draw.
        begin(r, b"MORSE", if on { b"KEY DOWN" } else { b"" });
        let x = number(r, 2, 11, Font::Normal, i32::from(PITCH_HZ[pitch]));
        tiny(r, x + 2, 13, b"HZ");
        let x = number(r, 70, 11, Font::Normal, (1200 / dit.max(1)) as i32);
        tiny(r, x + 2, 13, b"WPM");
        // Level meter: the bar is the tone, the tick is the threshold.
        // Divide first so large powers cannot overflow 32 bits.
        let scale = |p: u32| (p.min(peak) / (peak / 120 + 1)) as u8;
        r.fill(2, 22, scale(power).max(1), 5, true);
        r.fill(2 + scale(threshold), 21, 1, 7, true);
        // Two lines of 15 characters.
        r.text(2, 32, Font::Normal, &text[..15], true);
        r.text(2, 43, Font::Normal, &text[15..], true);
        hint(r, b"UP/DN PITCH M CLEAR");
    });
}

/// Scroll the text left and append one character.
fn push(text: &mut [u8; 30], c: u8) {
    text.copy_within(1.., 0);
    text[29] = c;
}
