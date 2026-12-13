// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
mod engine;
use clearwave_app::{Font, Key, Modulation, Radio};
use engine::{Device, Machine};

clearwave_app::entry!(main);

impl Device for Radio {
    fn fetch(&self, offset: u16, line: &mut [u8; 32]) -> bool {
        self.asset_read(offset, line) == 32
    }
    fn clear(&mut self) {
        Radio::clear(self);
    }
    fn text(&mut self, x: u8, y: u8, text: &[u8]) {
        Radio::text(self, x, y, Font::Normal, text, true);
    }
    fn tiny(&mut self, x: u8, y: u8, text: &[u8]) {
        Radio::text(self, x, y, Font::Tiny, text, true);
    }
    fn rect(&mut self, x: u8, y: u8, w: u8, h: u8) {
        self.fill(x, y, w, h, true);
    }
    fn tune(&mut self, f: u32) -> bool {
        Radio::tune(self, f, Modulation::Fm)
    }
    fn strength(&self) -> u32 {
        self.rssi().into()
    }
    fn sound(&mut self, on: bool) {
        self.speaker(on);
    }
}

fn main(mut r: Radio) {
    let mut vm = Machine::new(r.frequency());
    let mut key = 0;
    loop {
        let delay = vm.run(&mut r, key);
        if delay == 0 {
            r.speaker(false);
            r.clear();
            r.text(0, 20, Font::Normal, b"Check program", true);
            r.present();
            r.delay_ms(900);
            return;
        }
        r.present();
        let start = r.now_ms();
        key = 0;
        while r.now_ms().wrapping_sub(start) < delay {
            match r.key() {
                Some(Key::Exit) => return,
                Some(Key::Menu) => key = 1,
                Some(Key::Up) => key = 2,
                Some(Key::Down) => key = 3,
                Some(Key::Star) => key = 4,
                _ => {}
            }
            r.delay_ms(5);
        }
    }
}
