// SPDX-License-Identifier: Apache-2.0
#[path = "sdk/src/acars.rs"]
mod acars;
#[path = "sdk/src/pocsag.rs"]
mod pager;
#[path = "sdk/src/air_note.rs"]
mod wire;
use std::f64::consts::TAU;

fn codeword(data: u32) -> u32 {
    let mut reg = 0;
    for i in (0..21).rev() {
        let feedback = (reg >> 9) ^ (data >> i & 1);
        reg = (reg << 1) & 1023;
        if feedback != 0 {
            reg ^= 0x369;
        }
    }
    let bits = data << 10 | reg;
    (bits << 1) | (bits.count_ones() & 1)
}
#[test]
fn paging_both_polarities_frame_address_and_bad_parity() {
    assert_eq!(codeword(0x7a89c197 >> 11), 0x7a89c197);
    let mut words = vec![0x7cd215d8, 0x7a89c197, 0x7a89c197, codeword(12345 << 2)];
    let mut payload = 0u64;
    for (i, &c) in b"HELLO".iter().enumerate() {
        payload |= u64::from(c) << (7 * i);
    }
    for _ in 0..2 {
        words.push(codeword(1 << 20 | (payload as u32).reverse_bits() >> 12));
        payload >>= 20;
    }
    words.push(0x7a89c197);
    for sign in [1, -1] {
        for damage in [false, true] {
            let mut d = pager::Decoder::default();
            let mut buf = [0; 256];
            let mut got = None;
            for (j, &word) in words.iter().enumerate() {
                let w = word ^ u32::from(damage && j == 4);
                for i in (0..32).rev() {
                    for noise in [0, -5, 3, 7] {
                        let x = if w >> i & 1 == 1 { 350 } else { -350 };
                        got = got.or(d.sample(x * sign + noise, &mut buf));
                    }
                }
            }
            if damage {
                assert!(got.is_none())
            } else {
                assert_eq!(got, Some((12345 * 8 + 1, 5)));
                assert_eq!(&buf[..5], b"HELLO");
            }
        }
    }
}

#[test]
fn acars_msk_parity_and_bad_bcs() {
    let contents = b"2.N123AB!H10\x02CLEARWAVE\x03";
    let parity = |b: u8| b | (((b.count_ones() as u8 & 1) ^ 1) << 7);
    for damage in [false, true] {
        let mut bytes = vec![0xff; 16];
        bytes.extend([0x16, 0x16, 1]);
        let mut crc = 0u16;
        for &c in contents {
            let b = parity(c);
            bytes.push(b);
            for i in 0..8 {
                let mix = (crc ^ u16::from(b >> i)) & 1;
                crc >>= 1;
                if mix != 0 {
                    crc ^= 0x8408;
                }
            }
        }
        bytes.extend((crc ^ u16::from(damage)).to_le_bytes());
        bytes.push(127);
        for phase in [0.0, 0.3, 1.3, 2.1] {
            let mut d = acars::Decoder::default();
            let mut buf = [0; 256];
            let mut last = 1;
            let mut angle: f64 = phase;
            let mut got = None;
            for &b in &bytes {
                for i in 0..8 {
                    let bit = b >> i & 1;
                    let delta = if bit == last { TAU / 4.0 } else { TAU / 8.0 };
                    last = bit;
                    for _ in 0..4 {
                        got = got.or(d.sample((angle.sin() * 500.) as i16, &mut buf));
                        angle += delta;
                    }
                }
            }
            if damage {
                assert!(got.is_none())
            } else {
                assert_eq!(got, Some((0, contents.len() - 1)), "phase {phase}");
                assert_eq!(&buf[..contents.len() - 1], b"2.N123AB!H10 CLEARWAVE");
            }
        }
    }
}

#[test]
fn public_note_audio_round_trip_and_corruption() {
    for msg in [b"HELLO 73".as_slice(), b"0123456789ABCDEF", b"?"] {
        for damaged in [false, true] {
            let (mut data, n) = wire::encode(msg).unwrap();
            if damaged {
                data[3] = if data[3] == b'0' { b'1' } else { b'0' };
            }
            let mut rx = wire::Receiver::new();
            let mut got = None;
            for c in std::iter::once(b'C').chain(data[..n].iter().flat_map(|&b| [b'D', b])) {
                let pos = b"123A456B789C*0#D".iter().position(|&b| b == c).unwrap();
                let lo = [697, 770, 852, 941][pos / 4];
                let hi = [1209, 1336, 1477, 1633][pos % 4];
                for block in 0..5 {
                    let samples = core::array::from_fn(|i| {
                        let a = TAU * (i + 192 * block) as f64 / 9600.;
                        (380. * (a * lo as f64).sin() + 440. * (a * hi as f64).sin()) as i16
                    });
                    got = got.or(rx.sample(super::instruments::digit(&samples)));
                }
            }
            if damaged {
                assert!(got.is_none())
            } else {
                let (buf, len) = got.unwrap();
                assert_eq!(&buf[..len], msg);
            }
        }
    }
    assert!(wire::encode(b"").is_none());
    assert!(wire::encode(b"NOT A VALID CHAR!").is_none());
}
