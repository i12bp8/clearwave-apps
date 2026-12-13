// SPDX-License-Identifier: Apache-2.0
#![no_std]
#![no_main]
#[path = "../../widget.rs"]
mod widget;

clearwave_app::entry!(main);

fn main(r: clearwave_app::Radio) {
    widget::run(
        r,
        b"Countdown",
        clearwave_sdk::countdown::Countdown::default(),
    );
}
