// SPDX-License-Identifier: Apache-2.0
#[path = "script/src/engine.rs"]
mod engine;

struct Screen([[u8; 32]; 3]);
impl engine::Device for Screen {
    fn fetch(&self, offset: u16, line: &mut [u8; 32]) -> bool {
        let Some(src) = self.0.get(offset as usize / 32) else {
            return false;
        };
        *line = *src;
        true
    }
    fn clear(&mut self) {}
    fn text(&mut self, _: u8, _: u8, _: &[u8]) {}
    fn tiny(&mut self, _: u8, _: u8, _: &[u8]) {}
    fn rect(&mut self, _: u8, _: u8, _: u8, _: u8) {}
    fn tune(&mut self, _: u32) -> bool {
        true
    }
    fn strength(&self) -> u32 {
        0
    }
    fn sound(&mut self, _: bool) {}
}
#[test]
fn scripts_stop_on_bad_instruction_loop_or_tuning() {
    for bytes in [
        [3, 0, 0, 0, 0],
        [9, 0, 0, 0, 0],
        [13, 0, 0, 0, 25],
        [1, 8, 0, 0, 0],
        [17, 0, 127, 0, 2],
        [20, 0, 0, 49, 0],
        [21, 0, 0, 0, 1],
        [22, 0, 0, 0, 1],
        [255, 0, 0, 0, 0],
    ] {
        let mut device = Screen([[0; 32]; 3]);
        device.0[0][..5].copy_from_slice(&bytes);
        device.0[1][0] = 16;
        assert_eq!(engine::Machine::new(0).run(&mut device, 0), 0);
    }
}
