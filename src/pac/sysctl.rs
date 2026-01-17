//! SYSCTL Peripheral Access for MSPM0G5187
//!
//! System control register definitions for clock and power management.

/// SYSCTL base address
pub const SYSCTL_BASE: u32 = 0x400A_F000;

/// SYSCTL register offsets
pub mod regs {
    /// Power enable register (within GPRCM block)
    pub const GPRCM_PWREN: u32 = 0x0800;
    /// Clock configuration 0
    pub const CLKCFG: u32 = 0x1008;
    /// System oscillator configuration
    pub const SYSOSC_CFG: u32 = 0x1030;
}

// Note: For the blinky demo, we'll use the default clock configuration
// which runs at 32MHz from SYSOSC. No additional SYSCTL setup needed.
