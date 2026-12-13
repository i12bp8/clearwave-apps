// SPDX-License-Identifier: Apache-2.0
//! SDK for installable ClearWave apps.
//!
//! Classic apps have 4,092 code bytes and a separate asset area. A level 4
//! app with `big = true` in its manifest restarts into app mode and can
//! use static variables. Its code and assets share 8,093 bytes, and its
//! RAM image must fit both the 9 KiB cap and the available stack reserve.
//! Both use the same API table and 32-byte settings store.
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
//! API level 3 adds key events, drawing, raw BK4819 access, fast sweeps,
//! local tones, battery and timing, and transmission under the owner's band,
//! power and time limits. Every level 3 call checks the radio's level first,
//! so an app still runs on older firmware.
#![no_std]

/// The firmware's own definition of the app format and API table, compiled
/// into the SDK so both sides always agree.
#[path = "../../../firmware/core/src/app.rs"]
#[allow(dead_code)]
mod format;

use format::key;
pub use format::{API_LEVEL, Api, CODE_BASE, STORE_BYTES};
use format::{event as kind, tx};

unsafe extern "C" {
    /// The API pointer, for the panic screen: the code window's last word
    /// (`app.x`) or a word in a big app's zero-initialised data (`app-big.x`).
    static mut __cw_api_slot: usize;
}

fn api_slot() -> *mut usize {
    // SAFETY: only the address of the linker-provided word is taken.
    core::ptr::addr_of_mut!(__cw_api_slot)
}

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

impl Key {
    fn from_code(code: u8) -> Option<Key> {
        Some(match code {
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
}

/// A key event from [`Radio::event`] (API level 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Press(Key),
    Release(Key),
    /// Held for 600 ms. A release follows later.
    Long(Key),
    /// The PTT key. It never transmits by itself inside an app.
    PttDown,
    PttUp,
}

/// How pixels, lines and images are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ink {
    Clear = 0,
    Set = 1,
    Invert = 2,
}

/// Transmit power for [`Radio::transmit`]. Never above the owner's Power
/// setting or the band's limit, whatever the app asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    /// The owner's Power setting.
    Owner,
    /// Low 1 (about 20 mW) to High (about 5 W), as on the radio.
    Low1 = 1,
    Low2,
    Low3,
    Low4,
    Low5,
    Mid,
    High,
}

/// Why [`Radio::transmit`] did not key up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TxError {
    /// A receive-only image, or a radio older than API level 3.
    Unavailable,
    /// The owner said no on the keypad.
    Denied,
    /// The band, power, battery or transmit settings do not allow it.
    Refused,
    /// Already transmitting.
    Busy,
}

/// Battery state from [`Radio::battery`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    pub percent: u8,
    pub millivolts: u16,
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
        // SAFETY: the linker reserves this word for the API pointer.
        unsafe { core::ptr::write_volatile(api_slot(), api as *const Api as usize) };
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

/// API level 3. Each call checks the radio's level first, so an app built
/// with it still runs on older firmware: drawing does nothing, events fall
/// back to [`Radio::key`] presses and the transmitter reports `Unavailable`.
impl Radio {
    #[inline(always)]
    fn l3(&self) -> bool {
        self.0.level >= 3
    }

    /// The next key event, waiting up to `timeout_ms` (0 polls once).
    pub fn event(&self, timeout_ms: u32) -> Option<Event> {
        if !self.l3() {
            let start = self.now_ms();
            loop {
                if let Some(k) = self.key() {
                    return Some(Event::Press(k));
                }
                if self.now_ms().wrapping_sub(start) >= timeout_ms {
                    return None;
                }
                self.delay_ms(5);
            }
        }
        let raw = (self.0.event)(timeout_ms);
        if raw as u8 == key::PTT {
            return Some(if raw & kind::KIND == kind::RELEASE { Event::PttUp } else { Event::PttDown });
        }
        let key = Key::from_code(raw as u8)?;
        Some(match raw & kind::KIND {
            kind::PRESS => Event::Press(key),
            kind::RELEASE => Event::Release(key),
            _ => Event::Long(key),
        })
    }
    pub fn pixel(&self, x: u8, y: u8, ink: Ink) {
        if self.l3() {
            (self.0.pixel)(x, y, ink as u8)
        }
    }
    pub fn line(&self, x0: u8, y0: u8, x1: u8, y1: u8, ink: Ink) {
        if self.l3() {
            (self.0.line)(x0, y0, x1, y1, ink as u8)
        }
    }
    pub fn invert(&self, x: u8, y: u8, w: u8, h: u8) {
        if self.l3() {
            (self.0.invert)(x, y, w, h)
        }
    }
    /// A 1-bit image, rows top to bottom, most significant bit first, each
    /// row padded to whole bytes. Keep images in assets to save code space.
    pub fn blit(&self, x: u8, y: u8, w: u8, h: u8, bits: &[u8], ink: Ink) {
        if self.l3() && bits.len() >= usize::from(w).div_ceil(8) * usize::from(h) {
            (self.0.blit)(x, y, w, h, bits.as_ptr(), ink as u8)
        }
    }
    /// Width of `text` in pixels, for centring.
    pub fn text_width(&self, font: Font, text: &[u8]) -> u8 {
        if !self.l3() {
            return 0;
        }
        (self.0.text_width)(font as u8, text.as_ptr(), text.len().min(255) as u8)
    }
    /// The whole frame as 1024 bytes in ST7565 page layout: byte
    /// `x + 128 * (y / 8)`, bit `y % 8`. The fastest way to draw scopes and
    /// waterfalls. `None` before API level 3.
    pub fn frame(&self) -> Option<&'static mut [u8; 1024]> {
        if !self.l3() {
            return None;
        }
        // SAFETY: the radio's frame lives for the whole run; apps are single-threaded.
        Some(unsafe { &mut *(self.0.frame)().cast::<[u8; 1024]>() })
    }

    /// Raw BK4819 register access. Writes that could key the transmitter, or
    /// retune it on air, are refused and return false.
    pub fn bk_read(&self, register: u8) -> u16 {
        if self.l3() { (self.0.bk_read)(register) } else { 0 }
    }
    pub fn bk_write(&self, register: u8, value: u16) -> bool {
        self.l3() && (self.0.bk_write)(register, value)
    }
    /// Fill `out` with raw RSSI from `start` in `step` 10 Hz units, using the
    /// mode [`Radio::tune`] set, `settle_us` per channel (300–1000 is typical).
    /// Runs in firmware, far faster than tuning from the app. Returns how many
    /// were measured: fewer when a key was pressed.
    pub fn sweep(&self, start: u32, step: u32, out: &mut [u16], settle_us: u16) -> usize {
        if !self.l3() {
            return 0;
        }
        let n = out.len().min(u16::MAX as usize) as u16;
        usize::from((self.0.sweep)(start, step, out.as_mut_ptr(), n, settle_us))
    }
    /// A local tone from the speaker. Never transmitted.
    pub fn beep(&self, hz: u16, ms: u16) {
        if self.l3() {
            (self.0.beep)(hz, ms)
        }
    }
    pub fn battery(&self) -> Option<Battery> {
        if !self.l3() {
            return None;
        }
        let v = (self.0.battery)();
        Some(Battery { percent: (v >> 16) as u8, millivolts: (v as u16).saturating_mul(10) })
    }
    /// 0 off to 10 full; `None` returns to the owner's brightness.
    pub fn backlight(&self, level: Option<u8>) {
        if self.l3() {
            (self.0.backlight)(level.map_or(0xFF, |l| l.min(10)))
        }
    }
    /// A random number, never zero, mixed with receiver noise.
    pub fn random(&self) -> u32 {
        if self.l3() { (self.0.random)() } else { self.now_ms() | 1 }
    }
    /// 48 MHz CPU cycles, wrapping: compare with `wrapping_sub`.
    pub fn cycles(&self) -> u32 {
        if self.l3() { (self.0.cycles)() } else { self.now_ms().wrapping_mul(48_000) }
    }
    pub fn stack_free(&self) -> u32 {
        if self.l3() { (self.0.stack_free)() } else { 0 }
    }

    /// Key up FM on `frequency_10hz`. The radio applies the owner's band
    /// profile, power cap, battery check and time limit, and asks the owner
    /// once per run. Dropping the returned [`Transmission`] unkeys, so an
    /// early return or `?` can never leave the transmitter on.
    pub fn transmit(&self, frequency_10hz: u32, power: Power) -> Result<Transmission, TxError> {
        if !self.l3() {
            return Err(TxError::Unavailable);
        }
        match (self.0.tx_begin)(frequency_10hz, power as u8) {
            tx::OK => Ok(Transmission(*self)),
            tx::ON_AIR => Err(TxError::Busy),
            tx::DENIED => Err(TxError::Denied),
            tx::UNAVAILABLE => Err(TxError::Unavailable),
            _ => Err(TxError::Refused),
        }
    }
}

/// An active transmission. Unkeys when dropped.
pub struct Transmission(Radio);

impl Transmission {
    /// A steady tone instead of the microphone; `None` returns to the microphone.
    pub fn tone(&self, hz: Option<u16>) {
        ((self.0).0.tx_tone)(hz.unwrap_or(0))
    }
    /// A DTMF symbol: `b'0'..=b'9'`, `b'A'..=b'D'`, `b'*'` or `b'#'`. `None` stops it.
    pub fn dtmf(&self, symbol: Option<u8>) {
        let code = match symbol {
            Some(d @ b'0'..=b'9') => d - b'0',
            Some(l @ b'A'..=b'D') => l - b'A' + 10,
            Some(b'*') => 14,
            Some(b'#') => 15,
            _ => 0xFF,
        };
        ((self.0).0.tx_dtmf)(code)
    }
    /// Still on air: false once the owner's time limit ended it.
    pub fn on_air(&self) -> bool {
        ((self.0).0.tx_state)() == tx::ON_AIR
    }
    /// Unkey now. False when the time limit had already cut the transmission.
    pub fn end(self) -> bool {
        let cut = ((self.0).0.tx_end)() == tx::CUT;
        core::mem::forget(self);
        !cut
    }
}

impl Drop for Transmission {
    fn drop(&mut self) {
        ((self.0).0.tx_end)();
    }
}

/// Declare the app's `fn main(radio: Radio)`.
#[macro_export]
macro_rules! entry {
    ($main:path) => {
        #[unsafe(no_mangle)]
        #[unsafe(link_section = ".text.cw_app_main")]
        pub extern "C" fn cw_app_main(api: &'static $crate::Api) {
            // The radio refuses a package that declares a newer level than it
            // offers, so no check here: an app built with a newer SDK still runs
            // on older firmware, and level 3 calls check the level themselves.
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
    let api = unsafe { core::ptr::read_volatile(api_slot()) } as *const Api;
    if let Some(api) = unsafe { api.as_ref() } {
        let radio = Radio(api);
        if radio.level() >= 3 {
            (api.tx_end)();
        }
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

// These streaming decoders use caller-owned buffers. Only referenced
// routines are linked into an app. They require no new firmware API.
pub mod acars;
pub mod air_note;
pub mod dtmf;
pub mod pocsag;
pub mod panel;
pub mod dsp;
pub mod services;
