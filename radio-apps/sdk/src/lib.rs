// SPDX-License-Identifier: Apache-2.0
//! SDK for installable ClearWave apps.
//!
//! An app is a `no_std`, `no_main` binary built for `thumbv6m-none-eabi` with
//! this crate's `app.x`. The radio copies it into a 4 KiB RAM window and calls
//! its entry point with the [`Api`] table; when `main` returns the radio goes
//! back to the Apps menu. Apps keep state on the stack or in the 32-byte
//! [`Radio::load`] / [`Radio::save`] store: static variables are refused by
//! the linker script.
//!
//! ```ignore
//! #![no_std]
//! #![no_main]
//! use clearwave_app::{Key, Radio};
//!
//! clearwave_app::entry!(main);
//!
//! fn main(radio: Radio) {
//!     loop {
//!         radio.clear();
//!         radio.text(0, 0, Font::Normal, b"Hello", true);
//!         radio.present();
//!         if radio.key() == Some(Key::Exit) { return; }
//!         radio.delay_ms(20);
//!     }
//! }
//! ```
//!
//! Receive only: the API can tune, read signal strength and sample received
//! audio, but it has no transmit call.
#![no_std]

/// The firmware's own definition of the app format and API table, compiled
/// into the SDK so both sides always agree.
#[path = "../../../firmware/core/src/app.rs"]
#[allow(dead_code)]
mod format;

use format::key;
pub use format::{API_LEVEL, Api, CODE_BASE, STORE_BYTES};

/// The last word of the code window holds the API pointer, for the panic
/// screen. `app.x` keeps code out of it.
const API_SLOT: usize = CODE_BASE as usize + 0x1000 - 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Menu,
    Exit,
    Up,
    Down,
    Star,
    F,
    Side1,
    Side2,
    Digit(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Font {
    Tiny = 0,
    Normal = 1,
    /// Digits, a point and a minus only.
    Big = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modulation {
    Fm = 0,
    Am = 1,
    Usb = 2,
    /// FM audio to ADC only, speaker off.
    FmAudio = 3,
    /// Wide discriminator to ADC only, speaker off.
    Discriminator = 4,
}

/// The radio, as the app sees it.
#[derive(Clone, Copy)]
pub struct Radio(&'static Api);

impl Radio {
    /// # Safety
    /// Only the entry point may call this, with the table the radio passed.
    #[doc(hidden)]
    pub unsafe fn from_api(api: &'static Api) -> Self {
        // SAFETY: API_SLOT is reserved RAM inside the app window.
        unsafe { core::ptr::write_volatile(API_SLOT as *mut usize, api as *const Api as usize) };
        Self(api)
    }

    /// The radio's API level; newer radios keep older calls working.
    pub fn level(&self) -> u16 {
        self.0.level
    }
    pub fn now_ms(&self) -> u32 {
        (self.0.now_ms)()
    }
    pub fn delay_ms(&self, ms: u32) {
        (self.0.delay_ms)(ms)
    }
    /// The next key press, debounced; Up and Down repeat while held.
    pub fn key(&self) -> Option<Key> {
        Some(match (self.0.key)() {
            key::MENU => Key::Menu,
            key::EXIT => Key::Exit,
            key::UP => Key::Up,
            key::DOWN => Key::Down,
            key::STAR => Key::Star,
            key::F => Key::F,
            key::SIDE1 => Key::Side1,
            key::SIDE2 => Key::Side2,
            d @ key::DIGIT..=19 => Key::Digit(d - key::DIGIT),
            _ => return None,
        })
    }
    /// Clear the 128×64 frame.
    pub fn clear(&self) {
        (self.0.clear)()
    }
    pub fn fill(&self, x: u8, y: u8, w: u8, h: u8, ink: bool) {
        (self.0.fill)(x, y, w, h, ink)
    }
    /// Draw ASCII text; returns the x after it.
    pub fn text(&self, x: u8, y: u8, font: Font, text: &[u8], ink: bool) -> u8 {
        let len = text.len().min(255) as u8;
        (self.0.text)(x, y, font as u8, text.as_ptr(), len, ink)
    }
    /// Send the frame to the display.
    pub fn present(&self) {
        (self.0.present)()
    }
    /// Tune the receiver (10 Hz units, 18–1300 MHz). False when refused.
    pub fn tune(&self, frequency_10hz: u32, modulation: Modulation) -> bool {
        (self.0.tune)(frequency_10hz, modulation as u8)
    }
    /// Raw received signal strength, 0–511 (about half-dB steps).
    pub fn rssi(&self) -> u16 {
        (self.0.rssi)()
    }
    pub fn speaker(&self, on: bool) {
        (self.0.speaker)(on)
    }
    /// Start sampling received audio; call [`Radio::audio_close`] when done.
    pub fn audio_open(&self) {
        (self.0.audio_open)()
    }
    /// One 12-bit sample, centred on 2048. Time your own sample rate.
    pub fn audio_sample(&self) -> u16 {
        (self.0.audio_sample)()
    }
    pub fn audio_close(&self) {
        (self.0.audio_close)()
    }
    /// Copy packaged assets from `offset`; returns the bytes read.
    pub fn asset_read(&self, offset: u16, buffer: &mut [u8]) -> usize {
        let len = buffer.len().min(u16::MAX as usize) as u16;
        usize::from((self.0.asset_read)(offset, buffer.as_mut_ptr(), len))
    }
    /// This app's settings; all 0xFF before the first save.
    pub fn load(&self) -> [u8; STORE_BYTES] {
        let mut b = [0xFF; STORE_BYTES];
        (self.0.store_load)(b.as_mut_ptr());
        b
    }
    /// Save settings. A flash write: save on exit or on request, not in a loop.
    pub fn save(&self, store: &[u8; STORE_BYTES]) -> bool {
        (self.0.store_save)(store.as_ptr())
    }
    /// Tune broadcast FM in 100 kHz steps, 875 through 1080.
    pub fn broadcast(&self, tenths: u16, audible: bool) {
        (self.0.broadcast)(tenths, audible)
    }
    pub fn broadcast_locked(&self) -> bool { (self.0.broadcast_locked)() }
    /// Recent activity in 10 Hz units, newest first. Zero ends the list.
    pub fn activity(&self, index: u8) -> u32 { (self.0.activity)(index) }
    /// Request the owner-only import consent screen after returning.
    pub fn review_import(&self) { (self.0.review_import)() }
    /// The frequency the radio was on when the app started, 10 Hz units.
    pub fn frequency(&self) -> u32 {
        (self.0.frequency)()
    }
}

/// Declare the app's `fn main(radio: Radio)`.
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        #[unsafe(no_mangle)]
        #[unsafe(link_section = ".text.cw_app_main")]
        pub extern "C" fn cw_app_main(api: &'static $crate::Api) {
            if api.level < $crate::API_LEVEL {
                return;
            }
            // SAFETY: called once by the radio with its own table.
            let radio = unsafe { $crate::Radio::from_api(api) };
            let main: fn($crate::Radio) = $main;
            main(radio)
        }
    };
}

/// A panic cannot return to the radio safely: say so and wait for a restart.
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    // SAFETY: written by `from_api` before any app code ran.
    let api = unsafe { core::ptr::read_volatile(API_SLOT as *const usize) } as *const Api;
    if let Some(api) = unsafe { api.as_ref() } {
        let radio = Radio(api);
        radio.speaker(false);
        radio.audio_close();
        radio.clear();
        radio.text(4, 16, Font::Normal, b"App stopped", true);
        radio.text(4, 32, Font::Tiny, b"TURN THE RADIO OFF AND ON", true);
        radio.present();
    }
    loop {
        core::hint::spin_loop();
    }
}

/// Sample from the 48 MHz board clock. SysTick is a free-running 24-bit
/// downcounter. Only read it, leaving the firmware timebase in charge.
pub struct Sampler<const PERIOD: u32> {
    at: u32,
}

fn ticks() -> u32 {
    // SAFETY: read-only access to the board's SysTick current-value register.
    unsafe { core::ptr::read_volatile(0xe000_e018 as *const u32) }
}

impl<const PERIOD: u32> Sampler<PERIOD> {
    pub fn start() -> Self {
        Self { at: ticks() }
    }

    /// Keep a fixed deadline across conversions. After a slow LCD or keypad
    /// operation, skip missed deadlines instead of sampling a burst.
    pub fn sample(&mut self, radio: Radio) -> i16 {
        loop {
            let now = ticks();
            let elapsed = self.at.wrapping_sub(now) & 0x00ff_ffff;
            if elapsed >= PERIOD {
                self.at = if elapsed >= 2 * PERIOD {
                    now
                } else {
                    self.at.wrapping_sub(PERIOD)
                };
                return radio.audio_sample() as i16 - 2048;
            }
        }
    }
}

impl Radio {
    /// Prefer a silent route. A host without one can feed the ADC only by
    /// opening the speaker. Require a deliberate key press before doing so.
    pub fn decoder_input(&self, frequency: u32, mode: Modulation) -> bool {
        if self.tune(frequency, mode) {
            return true;
        }
        let available = self.tune(frequency, Modulation::Fm);
        self.clear();
        self.text(2, 4, Font::Normal, b"FM audio", true);
        if available {
            self.text(2, 20, Font::Tiny, b"FILTERED AUDIO ONLY", true);
            self.text(2, 32, Font::Tiny, b"M  LISTEN WITH SPEAKER", true);
        } else {
            self.text(2, 20, Font::Tiny, b"CHECK TUNING", true);
        }
        self.text(2, 52, Font::Tiny, b"EXIT  BACK", true);
        self.present();
        self.delay_ms(100);
        loop {
            match self.key() {
                Some(Key::Menu) if available => {
                    self.speaker(true);
                    return true;
                }
                Some(Key::Exit) => return false,
                _ => self.delay_ms(10),
            }
        }
    }
}

pub mod panel;
pub mod dsp;
