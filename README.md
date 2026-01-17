# freertos-in-rust MSPM0 Demo

A minimal demonstration of building a pure-Rust RTOS firmware using the [`freertos-in-rust`](https://crates.io/crates/freertos-in-rust) crate.

This demo uses `freertos-in-rust` version `0.2.x`, which provides the safe-shim interface for FreeRTOS primitives (tasks, queues, event groups, mutexes) without requiring `unsafe` in application logic.

## Target Hardware

- **MCU:** [MSPM0G5187](https://www.ti.com/product/MSPM0G5187) (ARM Cortex-M0+, 32MHz, 128KB Flash, 32KB RAM)
- **Eval Board:** [LP-MSPM0G5187](https://www.ti.com/tool/LP-MSPM0G5187) LaunchPad

MSPM0 is somewhat interesting due to the ultra-low cost. A co-product of this example will be to measure "real" resource usage for a pure-rust FW.

## Application Architecture

While this application is just a fancy "blinky", it is written to exercise FreeRTOS features and show how they can be used directly. Eval board LEDs are used for visual feedback that code is running.

The demo runs 4 tasks: one coordinator and three workers (Red, Green, Blue), each controlling an LED.

The "coordinator" generates pseudo-random "work" durations (200–1200ms) and pushes them onto a shared queue. The three "workers" each pull a duration from the queue, turn on their LED, delay for that duration (simulating work), then turn off the LED.

After completing their work, all workers synchronize at a rendezvous, implemented as an EventGroup. Once all three arrive, the coordinator generates the next batch of work and the cycle repeats.

Since the MSPM0G5187 lacks a hardware TRNG, work durations are generated using a simple LFSR (linear feedback shift register) for pseudo-randomness included in the code.

### What You Will See

1. Start at white: the R|G|B LEDs ON at the start of a work period.
2. Each stays ON for its random "work" duration, OFF when completed
3. Faster workers wait at the rendezvous for slower ones
4. All LEDs turn off together, brief pause, then repeat

## Build Instructions

**Prerequisites:**
- Rust toolchain with `thumbv6m-none-eabi` target
- ARM GCC toolchain (for `arm-none-eabi-gdb` and `arm-none-eabi-objcopy`)

```bash
# Add the Cortex-M0 target
rustup target add thumbv6m-none-eabi

# Build
cargo build --release
```

## Flashing

### Using J-Link + GDB

```bash
# Start J-Link GDB Server (in background or separate terminal)
JLinkGDBServer -device MSPM0G5187 -if SWD -speed 4000 -port 2331 &

# Flash via GDB
arm-none-eabi-gdb target/thumbv6m-none-eabi/release/fir-mspm0-blinky -nx -batch \
  -ex "target remote localhost:2331" \
  -ex "monitor reset" \
  -ex "monitor flash erase" \
  -ex "load" \
  -ex "monitor reset" \
  -ex "c"
```

### Creating BIN and HEX Files

```bash
# Create Intel HEX (includes address information - preferred)
arm-none-eabi-objcopy -O ihex \
  target/thumbv6m-none-eabi/release/fir-mspm0-blinky \
  fir-mspm0-blinky.hex

# Create raw BIN (NOTE: must specify load address 0x00000000 when flashing)
arm-none-eabi-objcopy -O binary \
  target/thumbv6m-none-eabi/release/fir-mspm0-blinky \
  fir-mspm0-blinky.bin
```

### Using TI UniFlash / XDS110

> **TODO**: Document flashing via UniFlash CLI or TI Code Composer Studio using the onboard XDS110 debug probe on the LP-MSPM0G5187 LaunchPad.

## Minimal PAC/HAL Implementation

There does not appear to be an MSPM0G PAC crate, so a minimal one is included in-place in this repo—just enough to drive GPIO for the LED demo.

TODO: A compelling project would be to use Claude/Codex to scrape the entire product line catalog, all datasheets, all family manuals, and the whole SDK, and auto-implement a complete unified MSPM0 PAC crate...

## User-Provided Configuration

The `freertos-in-rust` crate requires the CPU clock frequency for accurate SysTick timing.
This demo uses the `user-config` feature and provides:

```rust
#[no_mangle]
pub static FREERTOS_CONFIG_CPU_CLOCK_HZ: u32 = 32_000_000;  // MSPM0 default SYSOSC
```

## License

MIT
