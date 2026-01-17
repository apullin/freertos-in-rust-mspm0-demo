//! GPIO HAL for MSPM0G5187
//!
//! Safe GPIO abstractions for pin control.

use crate::pac::gpio::{self, pins, pwren, regs, iomux, pincm, GPIOA_BASE, GPIOB_BASE, IOMUX_BASE, IOMUX_PINCM_OFFSET};

/// GPIO Port identifier
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Port {
    A,
    B,
}

impl Port {
    /// Get the base address for this port
    #[inline]
    pub const fn base(self) -> u32 {
        match self {
            Port::A => GPIOA_BASE,
            Port::B => GPIOB_BASE,
        }
    }
}

/// Enable power to GPIO ports
///
/// Must be called before using any GPIO functionality.
pub fn enable_power() {
    // Enable power to GPIOA
    gpio::write_reg(GPIOA_BASE, regs::GPRCM_PWREN, pwren::KEY | pwren::ENABLE);

    // Enable power to GPIOB
    gpio::write_reg(GPIOB_BASE, regs::GPRCM_PWREN, pwren::KEY | pwren::ENABLE);

    // Delay for power to stabilize
    cortex_m::asm::delay(1000);
}

/// Configure IOMUX to connect a pin to GPIO function
///
/// `pincm_index` is the PINCM register index (0-based)
#[inline]
pub fn init_digital_output(pincm_index: u32) {
    // IOMUX->SECCFG.PINCM[index] = PC_CONNECTED | GPIO_FUNC
    let offset = IOMUX_PINCM_OFFSET + (pincm_index * 4);
    gpio::write_reg(IOMUX_BASE, offset, iomux::PC_CONNECTED | iomux::GPIO_FUNC);
}

/// Configure pins as outputs (sets DOE register)
#[inline]
pub fn set_output(port: Port, pin_mask: u32) {
    gpio::write_reg(port.base(), regs::DOESET31_0, pin_mask);
}

/// Configure PA0 as digital output (convenience function)
pub fn init_pa0_output() {
    init_digital_output(pincm::PA0);
    set_output(Port::A, pins::PIN0);
}

/// Configure PA17 as digital output (RGB Green)
pub fn init_pa17_output() {
    init_digital_output(pincm::PA17);
    set_output(Port::A, pins::PIN17);
}

/// Configure PA24 as digital output (RGB Red)
pub fn init_pa24_output() {
    init_digital_output(pincm::PA24);
    set_output(Port::A, pins::PIN24);
}

/// Configure PB13 as digital output (RGB Blue)
pub fn init_pb13_output() {
    init_digital_output(pincm::PB13);
    set_output(Port::B, pins::PIN13);
}

/// Configure pins as inputs
#[inline]
pub fn set_input(port: Port, pin_mask: u32) {
    gpio::write_reg(port.base(), regs::DOECLR31_0, pin_mask);
}

/// Set pins high
#[inline]
pub fn set_high(port: Port, pin_mask: u32) {
    gpio::write_reg(port.base(), regs::DOUTSET31_0, pin_mask);
}

/// Set pins low
#[inline]
pub fn set_low(port: Port, pin_mask: u32) {
    gpio::write_reg(port.base(), regs::DOUTCLR31_0, pin_mask);
}

/// Toggle pins
#[inline]
pub fn toggle(port: Port, pin_mask: u32) {
    gpio::write_reg(port.base(), regs::DOUTTGL31_0, pin_mask);
}

/// Read pin input states
#[inline]
pub fn read(port: Port) -> u32 {
    gpio::read_reg(port.base(), regs::DIN31_0)
}

/// Read specific pins (masked)
#[inline]
pub fn read_pins(port: Port, pin_mask: u32) -> u32 {
    gpio::read_reg(port.base(), regs::DIN31_0) & pin_mask
}

// Re-export pin masks for convenience
pub use pins::*;
