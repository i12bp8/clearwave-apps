// SPDX-License-Identifier: Apache-2.0
//! DTMF analysis for 20 ms blocks of 9,600 Hz centered 12-bit audio.
// Q13 Goertzel coefficients, 2*cos(2*pi*f/9600). Scale before squaring.
pub fn power(samples: &[i16; 192], k: i32) -> i32 {
    let (mut a, mut b) = (0i32, 0i32);
    for &x in samples {
        let v = (i32::from(x) >> 3) + ((a * k) >> 13) - b;
        b = a;
        a = v;
    }
    a >>= 4;
    b >>= 4;
    a * a + b * b - ((a * k) >> 13) * b
}
/// Return an ASCII keypad symbol or zero when no clear pair is present.
/// Require the same result over successive blocks for a reliable key.
pub fn digit(samples: &[i16; 192]) -> u8 {
    fn best(samples: &[i16; 192], coeff: [i32; 4]) -> Option<(usize, i32)> {
        let p = coeff.map(|k| power(samples, k));
        let i = (0..4).max_by_key(|&i| p[i])?;
        (p[i] > 150 && (0..4).all(|j| i == j || p[i] > p[j] * 3)).then_some((i, p[i]))
    }
    let Some((x, a)) = best(samples, [14709, 14347, 13902, 13374]) else {
        return 0;
    };
    let Some((y, b)) = best(samples, [11517, 10510, 9306, 7884]) else {
        return 0;
    };
    if a.max(b) > a.min(b) * 7 {
        return 0;
    }
    b"123A456B789C*0#D"[4 * x + y]
}
