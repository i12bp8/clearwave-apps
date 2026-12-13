// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
#[path = "../../instruments.rs"]
mod decoder;

clearwave_app::entry!(main);

fn main(r: clearwave_app::Radio) {
    decoder::run(r, b"DTMF READER", decoder::Mode::Dtmf);
}
