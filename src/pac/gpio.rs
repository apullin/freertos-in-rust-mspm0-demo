//! GPIO Peripheral Access for MSPM0G5187
//!
//! Register definitions based on TI MSPM0 SDK hw_gpio.h

use core::ptr::{read_volatile, write_volatile};

/// GPIOA base address
pub const GPIOA_BASE: u32 = 0x400A_0000;
/// GPIOB base address
pub const GPIOB_BASE: u32 = 0x400A_2000;
/// IOMUX base address
pub const IOMUX_BASE: u32 = 0x4042_8000;

/// IOMUX PINCM register offset (SECCFG.PINCM array starts at offset 0x4)
pub const IOMUX_PINCM_OFFSET: u32 = 0x4;

/// IOMUX PINCM values
pub mod iomux {
    /// Pin connected to peripheral
    pub const PC_CONNECTED: u32 = 0x0000_0080;
    /// GPIO function (always 1)
    pub const GPIO_FUNC: u32 = 0x0000_0001;
}

/// PINCM index for each pin (0-based index into PINCM array)
pub mod pincm {
    pub const PA0: u32 = 0;   // PINCM1 = index 0
    pub const PA15: u32 = 36; // PINCM37 = index 36
    pub const PA17: u32 = 38; // PINCM39 = index 38
    pub const PA24: u32 = 53; // PINCM54 = index 53
    pub const PA25: u32 = 54; // PINCM55 = index 54
    pub const PB13: u32 = 29; // PINCM30 = index 29
}

/// GPIO Register offsets
pub mod regs {
    /// Power enable register (within GPRCM block)
    pub const GPRCM_PWREN: u32 = 0x0800;
    /// Reset control register
    pub const GPRCM_RSTCTL: u32 = 0x0804;
    /// Status register
    pub const GPRCM_STAT: u32 = 0x0814;

    /// Data output 31:0
    pub const DOUT31_0: u32 = 0x1280;
    /// Data output set 31:0 (write 1 to set)
    pub const DOUTSET31_0: u32 = 0x1290;
    /// Data output clear 31:0 (write 1 to clear)
    pub const DOUTCLR31_0: u32 = 0x12A0;
    /// Data output toggle 31:0 (write 1 to toggle)
    pub const DOUTTGL31_0: u32 = 0x12B0;

    /// Data output enable 31:0
    pub const DOE31_0: u32 = 0x12C0;
    /// Data output enable set 31:0
    pub const DOESET31_0: u32 = 0x12D0;
    /// Data output enable clear 31:0
    pub const DOECLR31_0: u32 = 0x12E0;

    /// Data input 31:0
    pub const DIN31_0: u32 = 0x1380;
}

/// Pin bit masks
pub mod pins {
    pub const PIN0: u32 = 1 << 0;
    pub const PIN1: u32 = 1 << 1;
    pub const PIN2: u32 = 1 << 2;
    pub const PIN3: u32 = 1 << 3;
    pub const PIN4: u32 = 1 << 4;
    pub const PIN5: u32 = 1 << 5;
    pub const PIN6: u32 = 1 << 6;
    pub const PIN7: u32 = 1 << 7;
    pub const PIN8: u32 = 1 << 8;
    pub const PIN9: u32 = 1 << 9;
    pub const PIN10: u32 = 1 << 10;
    pub const PIN11: u32 = 1 << 11;
    pub const PIN12: u32 = 1 << 12;
    pub const PIN13: u32 = 1 << 13;
    pub const PIN14: u32 = 1 << 14;
    pub const PIN15: u32 = 1 << 15;
    pub const PIN16: u32 = 1 << 16;
    pub const PIN17: u32 = 1 << 17;
    pub const PIN18: u32 = 1 << 18;
    pub const PIN19: u32 = 1 << 19;
    pub const PIN20: u32 = 1 << 20;
    pub const PIN21: u32 = 1 << 21;
    pub const PIN22: u32 = 1 << 22;
    pub const PIN23: u32 = 1 << 23;
    pub const PIN24: u32 = 1 << 24;
    pub const PIN25: u32 = 1 << 25;
    pub const PIN26: u32 = 1 << 26;
    pub const PIN27: u32 = 1 << 27;
    pub const PIN28: u32 = 1 << 28;
    pub const PIN29: u32 = 1 << 29;
    pub const PIN30: u32 = 1 << 30;
    pub const PIN31: u32 = 1 << 31;
}

/// GPRCM PWREN register bits
pub mod pwren {
    /// Power enable key (must be written to enable power)
    pub const KEY: u32 = 0x2600_0000;
    /// Enable power to peripheral
    pub const ENABLE: u32 = 0x0000_0001;
}

/// Read a 32-bit register at base + offset
#[inline(always)]
pub fn read_reg(base: u32, offset: u32) -> u32 {
    unsafe { read_volatile((base + offset) as *const u32) }
}

/// Write a 32-bit register at base + offset
#[inline(always)]
pub fn write_reg(base: u32, offset: u32, value: u32) {
    unsafe { write_volatile((base + offset) as *mut u32, value) }
}

/// Modify a 32-bit register (read-modify-write)
#[inline(always)]
pub fn modify_reg(base: u32, offset: u32, clear_mask: u32, set_mask: u32) {
    let val = read_reg(base, offset);
    write_reg(base, offset, (val & !clear_mask) | set_mask);
}
