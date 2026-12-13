// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::{Font, Key, Modulation, Power, Radio, Sampler, panel};
use clearwave_app::{air_note as wire, dtmf};
use wire::{MAX, Receiver};
clearwave_app::entry!(main);

fn send(r: Radio, msg: &[u8]) -> &'static [u8] {
    let Some((data, n)) = wire::encode(msg) else {
        return b"INVALID";
    };
    let Ok(tx) = r.transmit(r.frequency(), Power::Owner) else {
        return b"TX REFUSED";
    };
    // Keep a tone selected throughout, including the separator. The
    // SDK's None would switch back to microphone audio.
    tx.dtmf(Some(b'C'));
    r.delay_ms(400);
    for &digit in &data[..n] {
        for c in [b'D', digit] {
            if !tx.on_air() {
                return b"TIME LIMIT";
            }
            tx.dtmf(Some(c));
            r.delay_ms(100);
            if r.key() == Some(Key::Exit) {
                return b"CANCELLED";
            }
        }
    }
    if tx.end() { b"TX DONE" } else { b"TIME LIMIT" }
}
fn main(r: Radio) {
    let keys: [&[u8]; 10] = [
        b" 0", b".?1", b"ABC2", b"DEF3", b"GHI4", b"JKL5", b"MNO6", b"PQRS7", b"TUV8", b"WXYZ9",
    ];
    let mut draft = [b' '; MAX];
    let mut inbox = [b' '; MAX];
    let mut n = 0usize;
    let mut last = 10;
    let mut when = 0;
    let mut index = 0;
    let mut rx = Receiver::new();
    let mut review = false;
    let mut status: &[u8] = b"PUBLIC";
    let mut dirty = true;
    let mut clock = Sampler::<5000>::start();
    let freq = r.frequency();
    if !r.decoder_input(freq, Modulation::FmAudio) {
        return;
    }
    r.audio_open();
    loop {
        if dirty {
            panel::begin(r, b"AIR NOTE", if review { b"PUBLIC TX?" } else { status });
            panel::tiny(r, 3, 11, b"LAST RECEIVED");
            r.text(3, 19, Font::Normal, &inbox, true);
            panel::tiny(r, 3, 31, b"YOUR NOTE");
            r.text(3, 40, Font::Normal, &draft[..n], true);
            if !review && n < MAX {
                r.fill(3 + n as u8 * 6, 49, 5, 1, true);
            }
            panel::hint(
                r,
                if review {
                    b"M SEND  EXIT CANCEL"
                } else {
                    b"0-9 TYPE * DEL M CHECK"
                },
            );
            dirty = false;
        }
        let mut samples = [0i16; 192];
        for s in &mut samples {
            *s = clock.sample(r);
        }
        if let Some((text, _)) = rx.sample(dtmf::digit(&samples)) {
            inbox = text;
            status = b"RECEIVED";
            dirty = true;
        }
        let Some(k) = r.key() else { continue };
        dirty = true;
        match k {
            Key::Exit if review => review = false,
            Key::Exit => break,
            Key::Menu if review => {
                review = false;
                r.audio_close();
                status = send(r, &draft[..n]);
                if !r.decoder_input(freq, Modulation::FmAudio) {
                    return;
                }
                r.audio_open();
                rx = Receiver::new();
            }
            _ if review => continue,
            Key::Menu if n > 0 => review = true,
            Key::Star => n = n.saturating_sub(1),
            Key::Digit(d) if d < 10 => {
                let now = r.now_ms();
                let group = keys[usize::from(d)];
                if d == last && now.wrapping_sub(when) < 750 {
                    index = (index + 1) % group.len();
                } else if n < MAX {
                    n += 1;
                    index = 0;
                } else {
                    continue;
                }
                draft[n - 1] = group[index];
                last = d;
                when = now;
                status = b"PUBLIC";
                continue;
            }
            _ => {}
        }
        last = 10;
    }
    r.audio_close();
}
