// SPDX-License-Identifier: Apache-2.0
/// Match a tone to a pitch class in equal temperament with A4 = 440 Hz.
/// Work in sixteenths of a Hz and normalize to one octave.
pub fn nearest(hz: u32) -> (&'static [u8], i32) {
    let hz = hz.clamp(1, 4800);
    let mut scale = 16;
    while hz * scale < 4096 {
        scale *= 2;
    }
    while hz * scale > 8400 {
        scale /= 2;
    }
    let notes = [
        4186u32, 4435, 4699, 4978, 5274, 5588, 5920, 6272, 6645, 7040, 7459, 7902, 8372,
    ];
    let names = b"C C#D D#E F F#G G#A A#B C ";
    let (i, &n) = notes
        .iter()
        .enumerate()
        .min_by_key(|(_, n)| n.abs_diff(hz * scale))
        .unwrap();
    (&names[2 * i..2 * i + 2], ((n + scale / 2) / scale) as i32)
}
