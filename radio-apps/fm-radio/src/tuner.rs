// SPDX-License-Identifier: Apache-2.0
//! V3 receive-only extension of ClearWave native/src/bk1080.rs.
//! API 2 owns power/cleanup. Its lock flag omits strength and its tune
//! range excludes the low bands. Use PF5/PF6 only after broadcast startup.
//! Band offsets follow Fusion v7 App/driver/bk1080.c.
use clearwave_app::Radio;
const GPIOF: usize = 0x50001400;
const MODER: usize = 0;
const IDR: usize = 16;
fn read(a: usize) -> u32 {
    // SAFETY: only GPIOF mode and input registers on the V3.
    unsafe { core::ptr::read_volatile(a as *const u32) }
}
fn store(a: usize, v: u32) {
    // SAFETY: V3 receive bus GPIO, FM bus and PA8 speaker only.
    unsafe { core::ptr::write_volatile(a as *mut u32, v) }
}
fn modify(a: usize, clear: u32, set: u32) {
    store(a, (read(a) & !clear) | set)
}
fn set(a: usize, v: u32) {
    store(a + 24, v)
}
fn clear(a: usize, v: u32) {
    store(a + 40, v)
}
#[inline(never)]
fn delay_us(us: u32) {
    for _ in 0..us * 12 {
        // SAFETY: no operands or side effects.
        unsafe { core::arch::asm!("nop", options(nomem, nostack, preserves_flags)) }
    }
}
const SCL: u32 = 1 << 5;
const SDA: u32 = 1 << 6;
const ADDRESS: u8 = 0x80;

fn sda_output(output: bool) {
    modify(
        GPIOF + MODER,
        0b11 << 12,
        if output { 0b01 << 12 } else { 0 },
    );
}

fn start() {
    set(GPIOF, SDA);
    delay_us(1);
    set(GPIOF, SCL);
    delay_us(1);
    clear(GPIOF, SDA);
    delay_us(1);
    clear(GPIOF, SCL);
    delay_us(1);
}

fn stop() {
    clear(GPIOF, SDA);
    delay_us(1);
    clear(GPIOF, SCL);
    delay_us(1);
    set(GPIOF, SCL);
    delay_us(1);
    set(GPIOF, SDA);
    delay_us(1);
}

fn byte(mut value: u8) {
    clear(GPIOF, SCL);
    delay_us(1);
    for _ in 0..8 {
        if value & 0x80 == 0 {
            clear(GPIOF, SDA);
        } else {
            set(GPIOF, SDA);
        }
        value <<= 1;
        delay_us(1);
        set(GPIOF, SCL);
        delay_us(1);
        clear(GPIOF, SCL);
        delay_us(1);
    }
    // Acknowledge clock with the data line released to the chip.
    sda_output(false);
    set(GPIOF, SDA);
    delay_us(1);
    set(GPIOF, SCL);
    delay_us(2);
    clear(GPIOF, SCL);
    delay_us(1);
    sda_output(true);
}

fn write(register: u8, value: u16) {
    start();
    byte(ADDRESS);
    byte(register << 1);
    byte((value >> 8) as u8);
    byte(value as u8);
    stop();
}

/// The BK1080 puts the direction bit in the register byte. Read MSB first,
/// acknowledge the first byte and release SDA for the final NACK.
fn status(register: u8) -> u16 {
    start();
    byte(ADDRESS);
    byte(register << 1 | 1);
    let mut value = 0;
    for last in [false, true] {
        sda_output(false);
        for _ in 0..8 {
            delay_us(1);
            set(GPIOF, SCL);
            delay_us(2);
            value = (value << 1) | u16::from(read(GPIOF + IDR) & SDA != 0);
            clear(GPIOF, SCL);
            delay_us(1);
        }
        if !last {
            clear(GPIOF, SDA);
            sda_output(true);
        }
        delay_us(1);
        set(GPIOF, SCL);
        delay_us(2);
        clear(GPIOF, SCL);
        delay_us(1);
    }
    clear(GPIOF, SDA);
    sda_output(true);
    stop();
    value
}

// API 2 shuts off both input filters on entering broadcast. Restore the
// normal VHF receive switch (Fusion FM_Start), leaving the voice DSP asleep.
pub fn init(r: Radio, f: u16) {
    r.broadcast(f.max(875), false);
    const B: usize = 0x50000400;
    clear(B, 256);
    delay_us(1);
    clear(GPIOF, 512);
    for bit in (0..24).rev() {
        if 0x339044 & (1 << bit) != 0 {
            set(B, 512)
        } else {
            clear(B, 512)
        }
        delay_us(1);
        set(B, 256);
        delay_us(1);
        clear(B, 256);
    }
    delay_us(1);
    set(GPIOF, 512);
    delay_us(1);
    set(B, 768);
    write(2, 0x2201); // Force mono for the single speaker.
}
pub fn speaker(on: bool) {
    if on {
        set(0x50000000, 256)
    } else {
        clear(0x50000000, 256)
    }
}
pub fn tune(r: Radio, f: u16) -> u16 {
    speaker(false);
    let (base, band) = if f >= 875 {
        (875, 0)
    } else if f >= 760 {
        (760, 1)
    } else {
        (640, 3)
    };
    write(5, 0x0a1c | band << 6); // 100 kHz spacing, 6 dB below full scale.
    let channel = f - base;
    write(3, channel);
    r.delay_ms(10);
    write(3, channel | 0x8000);
    channel
}
pub fn sample(channel: u16, first: bool) -> u8 {
    let v = status(10);
    if first {
        // Finish the command before playback. No lock on an incomplete tune.
        write(3, channel);
        if v & 0x4000 == 0 || v == 0xffff {
            return 255;
        }
    }
    if v == 0xffff {
        return 0;
    }
    let quality = status(7);
    let power = (v as u8).min(126);
    let centered = ((quality as i16) >> 4).unsigned_abs() < 200;
    if centered && quality != 0xffff && quality & 15 >= 4 && v & 0x1000 == 0 && power >= 16 {
        power | 128
    } else {
        power
    }
}
