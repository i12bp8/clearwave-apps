// SPDX-License-Identifier: Apache-2.0
use crate::decoder::Decoder;
use clearwave_app::{Font, Key, Modulation, Radio, Sampler, panel};

fn capture<const PERIOD: u32>(r: Radio, d: &mut Decoder, buf: &mut [u8]) -> Option<(u32, usize)> {
    let mut clock = Sampler::<PERIOD>::start();
    // Check keys between short blocks. Avoid the matrix during a locked
    // packet but always return control within a bounded time.
    for i in 0..(48_000_000 / PERIOD) {
        if let Some(msg) = d.sample(clock.sample(r), buf) {
            return Some(msg);
        }
        if i >= 1_920_000 / PERIOD && !d.locked {
            break;
        }
    }
    None
}

pub fn run(r: Radio, pager: bool) {
    if pager {
        if !r.decoder_input(r.frequency(), Modulation::Discriminator) {
            return;
        }
    } else if !r.tune(r.frequency(), Modulation::Am) || !r.bk_write(0x47, 0x6142) {
        return;
    }
    let mut d = Decoder::default();
    let mut buf = [0; 256];
    let mut saved = [0; 256];
    let mut len = 0;
    let mut address = 0;
    let mut offset = 0usize;
    let mut hold = false;
    let mut rate = 0;
    let mut dirty = true;
    r.audio_open();
    loop {
        if dirty {
            let name: &[u8] = if pager {
                [b"POCSAG 1200", b"POCSAG 2400", b"POCSAG  512"][rate]
            } else {
                b"ACARS RX"
            };
            panel::begin(r, name, if hold { b"HOLD" } else { b"LIVE" });
            if len == 0 {
                panel::frequency(r, 3, 14, r.frequency());
                panel::tiny(r, 3, 34, b"WAITING FOR VALID DATA");
            } else {
                if pager {
                    panel::tiny(r, 3, 11, b"ID");
                    panel::number(r, 16, 11, Font::Tiny, address as i32);
                } else {
                    panel::tiny(r, 3, 11, b"BCS OK");
                }
                panel::number(r, 101, 11, Font::Tiny, (offset / 60 + 1) as i32);
                for (i, line) in saved[offset..len].chunks(20).take(3).enumerate() {
                    r.text(3, 21 + i as u8 * 11, Font::Normal, line, true);
                }
            }
            panel::hint(
                r,
                if pager {
                    b"1 RATE M HOLD UP/DN"
                } else {
                    b"M HOLD  UP/DN PAGE"
                },
            );
            dirty = false;
        }
        if !hold {
            let result = if !pager || rate == 1 {
                capture::<5000>(r, &mut d, &mut buf)
            } else if rate == 0 {
                capture::<10000>(r, &mut d, &mut buf)
            } else {
                capture::<23438>(r, &mut d, &mut buf)
            };
            if let Some((id, n)) = result {
                saved[..n].copy_from_slice(&buf[..n]);
                len = n;
                address = id;
                offset = 0;
                dirty = true;
            }
        } else {
            r.delay_ms(20);
        }
        if let Some(k) = r.key() {
            match k {
                Key::Exit => break,
                Key::Menu => hold = !hold,
                Key::Digit(1) if pager => {
                    rate = (rate + 1) % 3;
                    len = 0;
                    offset = 0;
                }
                Key::Up => offset = offset.saturating_sub(60),
                Key::Down if offset + 60 < len => offset += 60,
                _ => continue,
            }
            d = Decoder::default();
            dirty = true;
        }
    }
    r.audio_close();
}
