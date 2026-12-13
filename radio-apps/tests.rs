// SPDX-License-Identifier: Apache-2.0
#[path = "ais/src/decoder.rs"]
mod ais;
#[allow(dead_code)]
mod instruments;
#[path = "script/src/engine.rs"]
mod engine;
#[path = "sstv/src/decoder.rs"]
mod sstv;

fn burst(bytes: &[u8], damaged: bool) -> Vec<i16> {
    let mut crc = 0xffffu16;
    for b in bytes {
        crc ^= u16::from(*b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ if crc & 1 == 1 { 0x8408 } else { 0 };
        }
    }
    let mut bits: Vec<u8> = (0..24).map(|i| i & 1).collect();
    let flag = [0, 1, 1, 1, 1, 1, 1, 0];
    bits.extend(flag);
    let mut ones = 0;
    for b in bytes
        .iter()
        .copied()
        .chain((!crc ^ u16::from(damaged)).to_le_bytes())
    {
        for i in 0..8 {
            let bit = (b >> i) & 1;
            bits.push(bit);
            ones = if bit == 0 { 0 } else { ones + 1 };
            if ones == 5 {
                bits.push(0);
                ones = 0;
            }
        }
    }
    bits.extend(flag);
    bits.extend([0; 8]);
    let mut level = 300;
    let mut samples = vec![];
    for bit in bits {
        if bit == 0 {
            level = -level;
        }
        samples.extend([level; 4]);
    }
    samples
}

#[test]
fn ais_report_and_crc() {
    // GPSD AIVDM example, 477553000 near Seattle.
    let mut raw = vec![];
    let mut acc = 0u32;
    let mut n = 0;
    for ch in b"177KQJ5000G?tO`K>RA1wUbN0TKH" {
        acc = (acc << 6) | u32::from(ch - if *ch >= 96 { 56 } else { 48 });
        n += 6;
        if n >= 8 {
            n -= 8;
            raw.push((acc >> n) as u8);
        }
    }
    for sign in [-1, 1] {
        for damaged in [true, false] {
            let mut d = ais::Decoder::default();
            let found = burst(&raw, damaged)
                .into_iter()
                .find_map(|s| d.sample(sign * s + 34));
            if damaged {
                assert_eq!(found, None);
                continue;
            }
            let p = found.unwrap();
            assert_eq!((p.mmsi, p.course, p.speed), (477553000, 510, 0));
            assert_eq!((p.lat, p.lon), (28549700, -73407500));
        }
    }
}

#[test]
fn sstv_all_rows() {
    for (mode, ms) in sstv::MODES.iter().zip([88., 138., 121.6, 183.04]) {
        let mut d = sstv::Decoder::default();
        let mut phase = 0.0_f64;
        let mut rows = 0;
        for _ in 0..mode.periods {
            let mut tone = |hz: f64, n: usize| {
                for _ in 0..n {
                    phase += std::f64::consts::TAU * hz / 12000.;
                    if d.sample(mode, (phase.sin() * 440.) as i16 + 24) {
                        assert_eq!(d.row, rows);
                        assert_eq!(d.pixels[2], 255, "{:?}", mode.name);
                        assert_eq!(d.pixels[13], 0);
                        rows += 1;
                    }
                }
            };
            tone(1200., if mode.periods == 240 { 108 } else { 240 });
            tone(1500., if mode.periods == 240 { 36 } else { 25 });
            tone(1500., (ms * 6.) as usize);
            tone(2300., (ms * 6.) as usize);
            tone(1900., mode.line_ms as usize);
        }
        assert_eq!(rows, 64);
    }
}

#[test]
fn no_sync_on_silence_or_noise() {
    let mut d = sstv::Decoder::default();
    let mut a = ais::Decoder::default();
    let mut seed = 12_u32;
    for n in 0..120000 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let sample = if n < 12000 {
            0
        } else {
            (seed >> 20) as i16 - 2048
        };
        assert_eq!(a.sample(sample), None);
        assert!(!d.sample(&sstv::MODES[0], sample));
    }
    assert!(!d.busy());
}

struct Screen([[u8; 32]; 3]);
impl engine::Device for Screen {
    fn fetch(&self, offset: u16, line: &mut [u8; 32]) -> bool {
        let Some(src) = self.0.get(offset as usize / 32) else {
            return false;
        };
        *line = *src;
        true
    }
    fn clear(&mut self) {}
    fn text(&mut self, _: u8, _: u8, _: &[u8]) {}
    fn tiny(&mut self, _: u8, _: u8, _: &[u8]) {}
    fn rect(&mut self, _: u8, _: u8, _: u8, _: u8) {}
    fn tune(&mut self, _: u32) -> bool {
        true
    }
    fn strength(&self) -> u32 {
        0
    }
    fn sound(&mut self, _: bool) {}
}
#[test]
fn scripts_stop_on_bad_instruction_loop_or_tuning() {
    for bytes in [
        [3, 0, 0, 0, 0],
        [9, 0, 0, 0, 0],
        [13, 0, 0, 0, 25],
        [1, 8, 0, 0, 0],
        [17, 0, 127, 0, 2],
        [20, 0, 0, 49, 0],
        [21, 0, 0, 0, 1],
        [22, 0, 0, 0, 1],
        [255, 0, 0, 0, 0],
    ] {
        let mut device = Screen([[0; 32]; 3]);
        device.0[0][..5].copy_from_slice(&bytes);
        device.0[1][0] = 16;
        assert_eq!(engine::Machine::new(0).run(&mut device, 0), 0);
    }
}

#[path = "sdk/src/dsp.rs"]
mod dsp;
#[path = "tone-pad/src/detect.rs"]
mod keypad;
#[path = "morse-lens/src/detect.rs"]
mod morse;
#[path = "tone-tuner/src/note.rs"]
mod note;

fn tones<const N: usize>(hz: &[f64]) -> [i16; N] {
    std::array::from_fn(|i| {
        hz.iter()
            .map(|f| 430.0 * (std::f64::consts::TAU * f * i as f64 / 9600.0).sin())
            .sum::<f64>() as i16
    })
}

#[test]
fn tone_pad_requires_both_groups_and_recognizes_every_digit() {
    for (row, low) in [697., 770., 852., 941.].iter().enumerate() {
        assert_eq!(keypad::pair(&tones(&[*low])), None);
        for (col, high) in [1209., 1336., 1477., 1633.].iter().enumerate() {
            let i = keypad::pair(&tones(&[*low, *high])).unwrap();
            assert_eq!(keypad::KEYS[i], b"123A456B789C*0#D"[row * 4 + col]);
        }
    }
    assert_eq!(keypad::pair(&[0; 192]), None);
}
#[test]
fn musical_pitch_silence_and_full_scale() {
    assert_eq!(dsp::pitch(&[0; 480]), None);
    for f in [110, 220, 440, 880, 1760] {
        let hz = dsp::pitch(&tones(&[f as f64])).unwrap();
        assert!(hz.abs_diff(f) < 5);
        assert_eq!(note::nearest(hz), (&b"A "[..], f as i32));
    }
    for coeff in [8174, 0, -7094] {
        for input in [
            [2047; 192],
            [-2048; 192],
            std::array::from_fn(|i| if i % 96 < 48 { 2047 } else { -2048 }),
        ] {
            dsp::power(&input, coeff);
        }
    }
}
#[test]
fn morse_filters_audio_and_times_letters_across_clock_wrap() {
    assert!(morse::tone(&tones(&[700.])));
    assert!(!morse::tone(&tones(&[500.])));
    assert!(!morse::tone(&[0; 96]));
    let mut rx = morse::Reader::default();
    let mut now = u32::MAX - 150;
    let mut decoded = Vec::new();
    for letter in ["...", "---", "...", ".----", "-----"] {
        for dot in letter.bytes() {
            rx.tick(now, true, 100);
            now = now.wrapping_add(if dot == b'.' { 100 } else { 300 });
            rx.tick(now, false, 100);
            now = now.wrapping_add(100);
        }
        assert!(rx.symbols().ends_with(letter.as_bytes()));
        now = now.wrapping_add(200);
        decoded.push(rx.tick(now, false, 100).unwrap());
    }
    assert_eq!(decoded, b"SOS10");
    assert_eq!(rx.tick(now + 300, false, 100), Some(b' '));
    assert_eq!(rx.tick(now + 400, false, 100), None);
}

#[path = "signals.rs"]
mod signals;
