#![deny(unused_must_use)]
#![no_main]
#![no_std]

use core::mem::discriminant;
use core::str;

use cortex_m_rt::entry;
use defmt::Debug2Format;
use dk::ieee802154::{Channel, Error, Packet};
// this imports `src/lib.rs`to retrieve our global logger + panicking-behavior
use radio_app as _;

const CHANNELS: [Channel; 16] = [
    Channel::_11,
    Channel::_12,
    Channel::_13,
    Channel::_14,
    Channel::_15,
    Channel::_16,
    Channel::_17,
    Channel::_18,
    Channel::_19,
    Channel::_20,
    Channel::_21,
    Channel::_22,
    Channel::_23,
    Channel::_24,
    Channel::_25,
    Channel::_26,
];

const SCAN_CYCLES: u32 = 100;

#[entry]
fn main() -> ! {
    // initializes the peripherals
    let board = dk::init().unwrap();
    let mut radio = board.radio;

    for channel in CHANNELS {
        defmt::println!(
            "Scanning channel {:?}",
            Debug2Format(&discriminant(&channel))
        );
        let reading = radio.energy_detection_scan(SCAN_CYCLES);
        defmt::println!("Got {}", reading);
    }
    dk::exit()
}
