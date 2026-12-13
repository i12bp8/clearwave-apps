// SPDX-License-Identifier: Apache-2.0
//! API 5. Declare `api = 5` in the package manifest.
use crate::{Key, Radio, format::runtime as rt};
pub use rt::{BLOCK, DATA, MAIL};

#[derive(Default, Copy, Clone, Debug)]
pub struct Profile {
    pub cycles: u32,
    pub calls: u32,
    pub min_stack_free: u32,
    pub overruns: u32,
    pub delay_cycles: u32,
}
impl Profile {
    /// Share of elapsed time outside explicit SDK delays, not hardware utilization.
    /// Sample at least once per cycle counter wrap (about 89 seconds).
    pub fn active_percent(self, previous: Self) -> u32 {
        let elapsed = self.cycles.wrapping_sub(previous.cycles);
        let delay = self.delay_cycles.wrapping_sub(previous.delay_cycles);
        if elapsed == 0 {
            return 0;
        }
        (elapsed.saturating_sub(delay) / (elapsed / 100).max(1)).min(100)
    }
}
#[derive(Default, Debug)]
pub struct Ready {
    pub key: Option<Key>,
    pub audio: bool,
    pub timer: bool,
    pub message: bool,
    pub peak: u16,
}
impl Radio {
    fn service(self, op: u32, arg: u32, buf: &mut [u8]) -> u32 {
        if self.level() < 5 {
            return 0;
        }
        (self.0.service)(op, arg, buf.as_mut_ptr(), buf.len() as u32)
    }
    fn named(self, op: u32, name: &str) -> u32 {
        if name.is_empty() || name.len() > 16 || name.as_bytes().contains(&0) {
            return 0;
        }
        let mut b = [0; 16];
        b[..name.len()].copy_from_slice(name.as_bytes());
        self.service(op, 0, &mut b)
    }
    /// Tail-load a sibling big module such as "Scope.Log" when main returns.
    pub fn next_module(self, title: &str) -> bool {
        self.named(rt::NEXT, title) != 0
    }
    /// Mount the CRC-checked, read-only assets of an installed package.
    pub fn mount(self, title: &str) -> usize {
        self.named(rt::MOUNT, title) as usize
    }
    pub fn read_mount(self, offset: u32, buf: &mut [u8]) -> usize {
        self.service(rt::ASSET, offset, buf) as usize
    }
    /// One volatile message shared by cooperating apps. No privacy or authentication.
    pub fn post(self, channel: u32, data: &[u8]) -> bool {
        if data.len() > MAIL {
            return false;
        }
        let mut b = [0; MAIL];
        b[..data.len()].copy_from_slice(data);
        self.service(rt::POST, channel, &mut b[..data.len()]) != 0
    }
    pub fn take(self, channel: u32, out: &mut [u8]) -> usize {
        self.service(rt::TAKE, channel, out) as usize
    }
    /// Periodic timer and RSSI peak latch. Zero disables each service.
    pub fn timer(self, ms: u32) -> bool {
        self.service(rt::TIMER, ms, &mut []) != 0
    }
    pub fn watch(self, raw: u16) -> bool {
        self.service(rt::WATCH, raw.into(), &mut []) != 0
    }
    /// Wait cooperatively. Timers coalesce. A zero timeout polls once.
    pub fn wait_ready(self, channel: u32, timeout_ms: u32) -> Ready {
        let start = self.now_ms();
        loop {
            let flags = self.service(rt::POLL, channel, &mut []);
            let key = self.key();
            if flags != 0 || key.is_some() || self.now_ms().wrapping_sub(start) >= timeout_ms {
                return Ready {
                    key,
                    audio: flags & rt::AUDIO_READY != 0,
                    timer: flags & rt::TIMER_READY != 0,
                    message: flags & rt::MESSAGE_READY != 0,
                    peak: (flags >> 16) as u16,
                };
            }
            self.delay_ms(1);
        }
    }
    pub fn profile(self) -> Profile {
        let mut bytes = [0; 20];
        self.service(rt::PROFILE, 0, &mut bytes);
        let word =
            |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        Profile {
            cycles: word(0),
            calls: word(4),
            min_stack_free: word(8),
            overruns: word(12),
            delay_cycles: word(16),
        }
    }
    /// Number of 120-byte indexed files private to this slot. Updates erase files.
    pub fn file_count(self) -> u32 {
        self.service(rt::CAPACITY, 0, &mut [])
    }
    pub fn read_file(self, id: u32, out: &mut [u8]) -> Option<usize> {
        self.service(rt::LOAD, id, out)
            .checked_sub(1)
            .map(|n| n as usize)
    }
    /// Explicit staged sector rewrite. Save sparingly and never repeat a failed write.
    pub fn write_file(self, id: u32, data: &[u8]) -> bool {
        if data.len() > DATA {
            return false;
        }
        let mut b = [0; DATA];
        b[..data.len()].copy_from_slice(data);
        self.service(rt::SAVE, id, &mut b[..data.len()]) != 0
    }
    pub fn remove_file(self, id: u32) -> bool {
        self.service(rt::REMOVE, id, &mut []) != 0
    }
    /// Tune first. Drop the handle to stop capture and restore battery sampling.
    pub fn stream(self, rate: u32) -> Option<Stream> {
        (self.service(rt::START, rate, &mut []) != 0).then(|| Stream(self))
    }
    /// Goertzel power of up to 192 centered ADC samples. Input remains unchanged.
    pub fn tone_power(self, pcm: &mut [i16], coefficient: i32) -> u32 {
        if pcm.len() > 192 {
            return 0;
        }
        self.service(rt::DSP, coefficient as u32, bytes(pcm))
    }
}
fn bytes(pcm: &mut [i16]) -> &mut [u8] {
    // SAFETY: every bit pattern of i16 is valid and the borrow is exclusive.
    unsafe { core::slice::from_raw_parts_mut(pcm.as_mut_ptr().cast(), core::mem::size_of_val(pcm)) }
}
pub struct Stream(Radio);
impl Stream {
    pub fn read(&mut self, out: &mut [i16; BLOCK]) -> bool {
        self.0.service(rt::READ, 0, bytes(out)) == BLOCK as u32
    }
}
impl Drop for Stream {
    fn drop(&mut self) {
        self.0.service(rt::STOP, 0, &mut []);
    }
}

/// Flat directory. Use either named files or raw indexes in a slot.
/// Names occupy the first 16 bytes, leaving 104 bytes for the payload.
impl Radio {
    fn locate(self, name: &str, buf: &mut [u8; DATA]) -> Option<(u32, Option<usize>)> {
        if name.is_empty() || name.len() > 16 || name.as_bytes().contains(&0) {
            return None;
        }
        let mut key = [0; 16];
        key[..name.len()].copy_from_slice(name.as_bytes());
        let mut free = None;
        for i in 0..self.file_count() {
            match self.read_file(i, buf) {
                Some(n) if n >= 16 && buf[..16] == key => return Some((i, Some(n - 16))),
                None if free.is_none() => free = Some(i),
                _ => {}
            }
        }
        buf[..16].copy_from_slice(&key);
        free.map(|i| (i, None))
    }

    pub fn load_named(self, name: &str, out: &mut [u8]) -> Option<usize> {
        let mut buf = [0; DATA];
        let size = self.locate(name, &mut buf)?.1?;
        out.get_mut(..size)?.copy_from_slice(&buf[16..16 + size]);
        Some(size)
    }

    pub fn save_named(self, name: &str, bytes: &[u8]) -> bool {
        if bytes.len() > DATA - 16 {
            return false;
        }
        let mut buf = [0; DATA];
        let Some((id, _)) = self.locate(name, &mut buf) else {
            return false;
        };
        let end = 16 + bytes.len();
        buf[16..end].copy_from_slice(bytes);
        self.service(rt::SAVE, id, &mut buf[..end]) != 0
    }

    pub fn delete_named(self, name: &str) -> bool {
        let mut buf = [0; DATA];
        matches!(self.locate(name,&mut buf), Some((id,Some(_))) if self.remove_file(id))
    }
}
