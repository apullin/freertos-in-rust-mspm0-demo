//! Bare-metal RGB LED test for MSPM0G5187
//!
//! Tests the RGB LED without FreeRTOS.
//!
//! Pinout (from LP-MSPM0G5187 schematic):
//! - PB13 = Blue  (PINCM30)
//! - PA17 = Red   (PINCM39)
//! - PA24 = Green (PINCM54)

#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

#[path = "../pac/mod.rs"]
mod pac;
#[path = "../hal/mod.rs"]
mod hal;

use hal::gpio::{self, Port, PIN13, PIN17, PIN24};

#[entry]
fn main() -> ! {
    // Initialize GPIO hardware
    gpio::enable_power();

    // Configure RGB LED pins as outputs
    gpio::init_pb13_output(); // Blue
    gpio::init_pa17_output(); // Red
    gpio::init_pa24_output(); // Green

    // Turn off LEDs initially
    gpio::set_low(Port::B, PIN13);
    gpio::set_low(Port::A, PIN17);
    gpio::set_low(Port::A, PIN24);

    loop {
        // Red ON (PA17)
        gpio::set_high(Port::A, PIN17);
        cortex_m::asm::delay(8_000_000); // ~250ms at 32MHz
        gpio::set_low(Port::A, PIN17);

        // Green ON (PA24)
        gpio::set_high(Port::A, PIN24);
        cortex_m::asm::delay(8_000_000);
        gpio::set_low(Port::A, PIN24);

        // Blue ON (PB13)
        gpio::set_high(Port::B, PIN13);
        cortex_m::asm::delay(8_000_000);
        gpio::set_low(Port::B, PIN13);
    }
}
