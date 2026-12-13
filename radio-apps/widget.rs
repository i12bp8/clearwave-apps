// SPDX-License-Identifier: Apache-2.0
use clearwave_app::{Font, Key, Radio, panel::*};
use clearwave_sdk::{App, Event};

pub fn run(r: Radio, title: &[u8], mut app: impl App) {
    let mut last = r.now_ms();
    loop {
        let now = r.now_ms();
        app.event(Event::Elapsed(now.wrapping_sub(last)));
        last = now;
        if let Some(key) = r.key() {
            app.event(match key {
                Key::Exit | Key::F => return,
                Key::Digit(n) => Event::Digit(n),
                Key::Menu => Event::Select,
                Key::Star => Event::Star,
                Key::Up => Event::Up,
                Key::Down => Event::Down,
                _ => continue,
            });
        }
        let v = app.view();
        begin(r, title, b"");
        r.text(5, 14, Font::Big, v.digits.trim_ascii(), true);
        r.text(5, 37, Font::Normal, v.caption, true);
        hint(r, v.hint);
        r.delay_ms(30);
    }
}
