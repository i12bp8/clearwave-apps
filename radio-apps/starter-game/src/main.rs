// SPDX-License-Identifier: Apache-2.0
//! Keypad game starter: hit the lit square before it goes out.
//!
//! The digits 1–9 form a 3 × 3 grid, just like on the radio's keypad:
//!
//! ```text
//!   1 2 3
//!   4 5 6
//!   7 8 9
//! ```
//!
//! What it shows
//! - A game loop: read input, update with the clock, draw, repeat.
//! - Timing from `now_ms()` so the speed is the same however long drawing
//!   takes.
//! - Random numbers without a library: a 32-bit xorshift seeded from the
//!   clock and the receiver noise (`rssi`).
//! - Keeping a high score in the 32-byte store: `load` once at start,
//!   `save` once at exit and only when it changed (each save is a flash
//!   write, so never save inside the loop).
#![no_std]
#![no_main]

use clearwave_app::{Font, Key, Radio, STORE_BYTES, panel::*};

clearwave_app::entry!(main);

const LIVES: u8 = 3;

/// xorshift32: tiny, fast and good enough for games. Never seed it with 0.
fn random(seed: &mut u32) -> u32 {
    let mut x = *seed;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *seed = x;
    x
}

fn main(r: Radio) {
    // The store reads as all 0xFF before the app's first save. Byte 0 marks
    // our own layout; bytes 1..=2 hold the high score (little endian).
    let store = r.load();
    let mut best = if store[0] == b'G' {
        u16::from_le_bytes([store[1], store[2]])
    } else {
        0
    };
    let saved_best = best;

    let mut seed = (r.now_ms() ^ (u32::from(r.rssi()) << 16)) | 1;
    let mut score = 0u16;
    let mut lives = LIVES;
    let mut target = (random(&mut seed) % 9) as u8; // 0..=8, the lit cell
    let mut shown_at = r.now_ms();
    let mut flash = 0u32; // time of the last miss, to blink the screen

    loop {
        let now = r.now_ms();
        // The time allowed shrinks as the score grows: 1.5 s down to 0.4 s.
        let allowed = 1500u32.saturating_sub(u32::from(score) * 25).max(400);
        let playing = lives > 0;

        // Input.
        let mut hit = None;
        match r.key() {
            Some(Key::Exit) => break,
            Some(Key::Digit(d @ 1..=9)) if playing => hit = Some(d - 1),
            Some(Key::Menu) if !playing => {
                score = 0;
                lives = LIVES;
                shown_at = now;
            }
            _ => {}
        }

        // Update.
        if playing {
            let timed_out = now.wrapping_sub(shown_at) > allowed;
            if hit == Some(target) {
                score += 1;
            } else if hit.is_some() || timed_out {
                lives -= 1;
                flash = now;
            }
            if hit.is_some() || timed_out {
                // Pick a new cell, never the same one twice in a row.
                target = (target + 1 + (random(&mut seed) % 8) as u8) % 9;
                shown_at = now;
            }
            best = best.max(score);
        }

        // Draw. The grid sits on the left, the score on the right.
        begin(r, b"KEYPAD GAME", if playing { b"PLAY" } else { b"GAME OVER" });
        for cell in 0..9u8 {
            let x = 4 + (cell % 3) * 15;
            let y = 12 + (cell / 3) * 14;
            if playing && cell == target {
                r.fill(x, y, 13, 12, true);
                // A shrinking bar shows how much time is left.
                let left = allowed.saturating_sub(now.wrapping_sub(shown_at));
                r.fill(x + 1, y + 10, (left * 11 / allowed) as u8, 1, false);
            } else {
                // Outline: four thin rectangles.
                r.fill(x, y, 13, 1, true);
                r.fill(x, y + 11, 13, 1, true);
                r.fill(x, y, 1, 12, true);
                r.fill(x + 12, y, 1, 12, true);
            }
        }
        tiny(r, 60, 13, b"SCORE");
        number(r, 60, 20, Font::Big, i32::from(score));
        tiny(r, 60, 38, b"BEST");
        number(r, 80, 38, Font::Tiny, i32::from(best));
        tiny(r, 60, 46, b"LIVES");
        for i in 0..lives {
            r.fill(84 + i * 5, 46, 3, 5, true);
        }
        if now.wrapping_sub(flash) < 120 {
            r.fill(56, 12, 2, 41, true); // a quick blink on a miss
        }
        hint(r, if playing { b"1-9 HIT" } else { b"M PLAY AGAIN" });
        r.delay_ms(10);
    }

    // Save once, on the way out, and only if the record improved.
    if best != saved_best {
        let mut store = [0xFF; STORE_BYTES];
        store[0] = b'G';
        store[1..3].copy_from_slice(&best.to_le_bytes());
        r.save(&store);
    }
}
