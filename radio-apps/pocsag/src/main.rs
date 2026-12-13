// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
use clearwave_app::pocsag as decoder;
#[path = "../../receiver.rs"]
mod receiver;
clearwave_app::entry!(main);
fn main(r: clearwave_app::Radio) {
    receiver::run(r, true);
}
