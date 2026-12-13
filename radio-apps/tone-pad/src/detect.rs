// SPDX-License-Identifier: Apache-2.0
const BANDS: [i32; 8] = [7354, 7174, 6951, 6687, 5758, 5255, 4653, 3942];
pub const KEYS: &[u8; 16] = b"123A456B789C*0#D";
/// Require a dominant bin in each group and reject badly unbalanced pairs.
pub fn pair(s: &[i16; 192]) -> Option<usize> {
    let powers = BANDS.map(|c| crate::dsp::power(s, c));
    let winner = |p: &[u32]| {
        let mut best = 0;
        let mut other = 0;
        for i in 1..4 {
            if p[i] > p[best] {
                other = p[best];
                best = i;
            } else {
                other = other.max(p[i]);
            }
        }
        (p[best] > 24 && p[best] > other * 3).then_some((best, p[best]))
    };
    let (row, a) = winner(&powers[..4])?;
    let (col, b) = winner(&powers[4..])?;
    (a.max(b) < a.min(b) * 7).then_some(row * 4 + col)
}
