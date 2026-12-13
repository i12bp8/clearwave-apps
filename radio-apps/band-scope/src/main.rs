// SPDX-License-Identifier: Apache-2.0
//! Band Scope: a live spectrum with a peak-hold trace and a four-level
//! waterfall. A big app (API level 4): it runs in app mode, where the radio
//! gives it most of its RAM, so it keeps the waterfall's history and the peak
//! hold in static memory and redraws them every frame. The firmware sweeps
//! 128 channels per frame (`Radio::sweep`) and the picture is written straight
//! into the display pages (`Radio::frame`).
#![no_std]
#![no_main]
use clearwave_app::{Event, Font, Ink, Key, Modulation, Radio, panel};

clearwave_app::entry!(main);

/// Column widths in 10 Hz units: 6.25, 12.5, 25 and 100 kHz per pixel.
const STEPS: [u32; 4] = [625, 1250, 2500, 10_000];
const COLUMNS: usize = 128;
/// Spectrum bars sit on y 9..31; the waterfall uses pages 4-6 (y 32..55).
const BAR_TOP: u8 = 10;
const BAR_HEIGHT: u16 = 21;
const ROWS: usize = 24;

/// Signal above the noise floor per column, newest row first: the waterfall.
static mut HISTORY: [[u8; COLUMNS]; ROWS] = [[0; COLUMNS]; ROWS];
/// The strongest recent level per column, decaying slowly.
static mut PEAK: [u16; COLUMNS] = [0; COLUMNS];

fn history() -> &'static mut [[u8; COLUMNS]; ROWS] {
    // SAFETY: the app is single-threaded and only this module touches it.
    unsafe { &mut *core::ptr::addr_of_mut!(HISTORY) }
}

fn peaks() -> &'static mut [u16; COLUMNS] {
    // SAFETY: as above.
    unsafe { &mut *core::ptr::addr_of_mut!(PEAK) }
}

fn main(r: Radio) {
    let mut center = r.frequency();
    let mut zoom = 1;
    let mut listening = false;
    let mut alerted = false;
    let mut levels = [0u16; COLUMNS];
    r.tune(center, Modulation::Fm);
    loop {
        let step = STEPS[zoom];
        let start = center.wrapping_sub(step * COLUMNS as u32 / 2);
        if !listening {
            let n = r.sweep(start, step, &mut levels, 350);
            levels[n..].fill(0);
        }
        // The quietest eighth of the band is the noise floor.
        let floor = noise_floor(&levels);
        let (peak, strongest) = levels
            .iter()
            .enumerate()
            .max_by_key(|(_, v)| **v)
            .map_or((64, 0), |(i, v)| (i, *v));
        draw(r, &levels, floor, peak, center, step, listening);
        // A short local beep when a strong signal first appears.
        let strong = strongest > floor + 60;
        if strong && !alerted && !listening {
            r.beep(1400, 25);
        }
        alerted = strong;
        match r.event(if listening { 50 } else { 0 }) {
            Some(Event::Press(Key::Exit)) => {
                r.speaker(false);
                return;
            }
            Some(Event::Press(Key::Up)) => center += step * 16,
            Some(Event::Press(Key::Down)) => center -= step * 16,
            Some(Event::Press(Key::Side1)) => zoom = (zoom + 1) % STEPS.len(),
            Some(Event::Press(Key::Side2)) => zoom = (zoom + STEPS.len() - 1) % STEPS.len(),
            Some(Event::Press(Key::Menu)) => {
                listening = !listening;
                if listening {
                    // Centre on the peak and listen to it.
                    center = start + step * peak as u32;
                }
                r.tune(center, Modulation::Fm);
                r.speaker(listening);
            }
            // Hold *: centre on the peak without listening.
            Some(Event::Long(Key::Star)) => center = start + step * peak as u32,
            _ => {}
        }
    }
}

fn noise_floor(levels: &[u16; COLUMNS]) -> u16 {
    // The 16th smallest reading, without sorting: count below a rising bar.
    let mut floor = 0;
    while floor < 511 && levels.iter().filter(|&&v| v <= floor).count() < 16 {
        floor += 4;
    }
    floor
}

fn draw(r: Radio, levels: &[u16; COLUMNS], floor: u16, peak: usize, center: u32, step: u32, listening: bool) {
    let Some(frame) = r.frame() else {
        return;
    };
    // Shift the history and add this sweep, clamped to 0-63 above the floor.
    let rows = history();
    rows.copy_within(..ROWS - 1, 1);
    for (cell, &v) in rows[0].iter_mut().zip(levels) {
        *cell = v.saturating_sub(floor).min(63) as u8;
    }
    // Four shades from a 2x2 ordered dither: quiet, weak, medium, strong.
    frame.fill(0);
    for x in 0..COLUMNS {
        let mut column = 0u32;
        for (y, row) in rows.iter().enumerate() {
            let shade = match row[x] {
                0..=7 => 0,
                8..=19 => 1,
                20..=35 => 2,
                _ => 3,
            };
            let lit = match shade {
                0 => false,
                1 => (x + y) % 4 == 0,
                2 => (x + y) % 2 == 0,
                _ => true,
            };
            column |= u32::from(lit) << y;
        }
        frame[512 + x] = column as u8;
        frame[640 + x] = (column >> 8) as u8;
        frame[768 + x] = (column >> 16) as u8;
    }
    // Peak hold: rises at once, falls one unit per frame.
    let hold = peaks();
    for (p, &v) in hold.iter_mut().zip(levels) {
        *p = if v > *p { v } else { p.saturating_sub(1) };
    }
    for (x, &v) in levels.iter().enumerate() {
        let h = (v.saturating_sub(floor).min(BAR_HEIGHT * 4) / 4) as u8;
        if h > 0 {
            r.line(x as u8, BAR_TOP + BAR_HEIGHT as u8, x as u8, BAR_TOP + BAR_HEIGHT as u8 - h, Ink::Set);
        }
    }
    for (x, &p) in hold.iter().enumerate() {
        let h = (p.saturating_sub(floor).min(BAR_HEIGHT * 4) / 4) as u8;
        if h > 0 {
            r.pixel(x as u8, BAR_TOP + BAR_HEIGHT as u8 - h, Ink::Set);
        }
    }
    // Centre marker and peak marker.
    r.line(64, BAR_TOP, 64, BAR_TOP + 2, Ink::Set);
    r.pixel(peak as u8, BAR_TOP - 1, Ink::Set);
    // Title bar drawn directly: panel::begin would clear the waterfall.
    r.fill(0, 0, 128, 9, true);
    r.text(3, 2, Font::Tiny, b"BAND SCOPE", false);
    if listening {
        r.text(100, 2, Font::Tiny, b"LISTEN", false);
    }
    let x = panel::frequency(r, 2, 57, center);
    let span = step * COLUMNS as u32 / 100; // kHz
    let x = r.text(x + 4, 57, Font::Tiny, b"SPAN", true);
    panel::number(r, x + 2, 57, Font::Tiny, span as i32);
    if let Some(b) = r.battery() {
        let x = panel::number(r, 104, 57, Font::Tiny, b.percent.into());
        r.text(x, 57, Font::Tiny, b"%", true);
    }
    r.present();
}
