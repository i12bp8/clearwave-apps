// SPDX-License-Identifier: Apache-2.0
const BANDS: [i32; 3] = [7757, 7347, 6811];
pub fn tone(s: &[i16; 96]) -> bool {
    let [low, p, high] = BANDS.map(|c| crate::dsp::power(s, c));
    p > 12 && p > 4 * low.max(high)
}
/// Binary Morse tree, with a sentinel 1 followed by dots (0) or dashes (1).
const LETTERS: &[u8] = b"  ETIANMSURWDKGOHVF?L?PJBXCYZQ??54?3???2???????16???????7???8?90";
#[derive(Default)]
pub struct Reader {
    high: bool,
    since: u32,
    code: u8,
    word: bool,
}
impl Reader {
    pub fn tick(&mut self, now: u32, high: bool, unit: u32) -> Option<u8> {
        let dt = now.wrapping_sub(self.since);
        if self.high != high {
            self.high = high;
            self.since = now;
            if !high && dt >= unit / 3 {
                self.code = (self.code.max(1).min(63) << 1) | u8::from(dt >= unit * 2);
                self.word = true;
            }
        } else if !high {
            if self.code != 0 && dt >= unit * 2 {
                let code = core::mem::take(&mut self.code);
                return Some(*LETTERS.get(code as usize).unwrap_or(&b'?'));
            }
            if self.word && dt >= unit * 5 {
                self.word = false;
                return Some(b' ');
            }
        }
        None
    }
    pub fn symbols(&self) -> [u8; 6] {
        let mut a = [b' '; 6];
        let mut n = self.code;
        for v in a.iter_mut().rev() {
            if n <= 1 {
                break;
            }
            *v = if n & 1 == 0 { b'.' } else { b'-' };
            n >>= 1;
        }
        a
    }
}
