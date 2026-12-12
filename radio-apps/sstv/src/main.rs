// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
mod decoder;
use clearwave_app::{Font, Key, Modulation, Radio, Sampler};
use decoder::{Decoder, MODES};

clearwave_app::entry!(main);

fn main(r: Radio) {
    if !r.decoder_input(r.frequency(), Modulation::FmAudio) {
        return;
    }
    let mut index = 0;
    'listen: loop {
        let mode = &MODES[index];
        r.clear();
        r.text(0, 0, Font::Tiny, b"SSTV RX", true);
        r.text(85, 0, Font::Tiny, b"FM", true);
        r.fill(0, 8, 128, 1, true);
        r.text(2, 17, Font::Normal, mode.name, true);
        r.text(2, 32, Font::Tiny, b"WAITING FOR LINE SYNC", true);
        r.text(1, 56, Font::Tiny, b"* MODE    M RESET    EXIT", true);
        r.present();
        r.audio_open();
        let mut d = Decoder::default();
        let mut clock = Sampler::<4000>::start();
        let mut last = r.now_ms();
        let mut line = 0;
        loop {
            if d.line < mode.periods {
                for i in 0..3000 {
                    if d.sample(mode, clock.sample(r)) {
                        if d.row == 0 {
                            r.clear();
                        }
                        for x in 0..128 {
                            if d.pixels[x / 8] & (1 << (x % 8)) != 0 {
                                r.fill(x as u8, d.row, 1, 1, true);
                            }
                        }
                        r.present();
                        break;
                    }
                    if i >= 239 && !d.busy() {
                        break;
                    }
                }
                let now = r.now_ms();
                if line != d.line {
                    last = now;
                    line = d.line;
                } else if line != 0 && now.wrapping_sub(last) > u32::from(mode.line_ms) * 3 {
                    r.audio_close();
                    continue 'listen;
                }
                if line == mode.periods {
                    r.audio_close();
                }
            } else {
                // Keep the completed frame on the LCD until M or EXIT.
                r.delay_ms(15);
            }
            match r.key() {
                Some(Key::Menu) => {}
                Some(Key::Star) => index = (index + 1) % MODES.len(),
                Some(Key::Exit) => {
                    r.audio_close();
                    return;
                }
                _ => continue,
            }
            r.audio_close();
            break;
        }
    }
}
