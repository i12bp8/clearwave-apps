// SPDX-License-Identifier: Apache-2.0
//! Fixed-point analysis of 9.6 kHz received audio.
pub const RATE: u32 = 9600;
/// Goertzel power. Coefficient is round(8192 cos(2π f / rate)).
/// For 12-bit centered ADC samples, bands 100..4000 Hz, up to 192 samples.
/// Scale the input and final states to keep products in signed 32 bits.
pub fn power(samples: &[i16], coeff: i32) -> u32 {
    let (mut a, mut b) = (0, 0);
    for &s in samples {
        let v = (s as i32 >> 5) + ((a * coeff) >> 12) - b;
        b = a;
        a = v;
    }
    let (a, b) = (a >> 4, b >> 4);
    (a * a + b * b - (((a * coeff) >> 12) * b)).max(0) as u32
}
/// Estimate the pitch of a single clean tone using positive crossings with
/// hysteresis. Reject irregular periods, silence and very short bursts.
pub fn pitch(samples: &[i16; 480]) -> Option<u32> {
    let (mut lo, mut hi) = (i16::MAX, i16::MIN);
    for &v in samples {
        lo = lo.min(v);
        hi = hi.max(v);
    }
    if hi - lo < 60 {
        return None;
    }
    let gate = (hi - lo) / 4;
    let mid = (hi + lo) / 2;
    let (mut armed, mut first, mut last, mut count) = (false, 0, 0, 0);
    let (mut min, mut max) = (u32::MAX, 0);
    for (i, &v) in samples.iter().enumerate() {
        if v < mid - gate {
            armed = true
        }
        if armed && v > mid + gate {
            let t = i as u32;
            if count == 0 {
                first = t;
            } else {
                min = min.min(t - last);
                max = max.max(t - last);
            }
            last = t;
            count += 1;
            armed = false;
        }
    }
    if count < 4 || max - min > 2 {
        return None;
    }
    Some(((count - 1) * RATE + (last - first) / 2) / (last - first))
}
