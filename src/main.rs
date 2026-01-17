//! FreeRTOS-in-Rust Combined Demo for MSPM0G5187
//!
//! Demonstrates EventGroups (rendezvous) and Queues with all 3 RGB LEDs:
//!
//! - Manager task: pushes 3 "work items" (random delays) onto a single queue
//! - 3 Worker tasks (Red, Green, Blue): each reads from the queue,
//!   turns ON its LED, delays, turns OFF, then syncs at rendezvous
//! - When all 3 rendezvous, the cycle repeats
//!
//! Visual effect: LEDs turn on at different times, all turn off roughly
//! together at the rendezvous, then repeat with new random delays.
//!
//! Pinout:
//! - PA17 = Red
//! - PA24 = Green
//! - PB13 = Blue

#![no_std]
#![no_main]

use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicU32, Ordering};
use cortex_m_rt::entry;
use panic_halt as _;

mod pac;
mod hal;

// MSPM0G5187 runs at 32MHz (default SYSOSC)
#[no_mangle]
pub static FREERTOS_CONFIG_CPU_CLOCK_HZ: u32 = 32_000_000;

use freertos_in_rust::memory::FreeRtosAllocator;

#[global_allocator]
static ALLOCATOR: FreeRtosAllocator = FreeRtosAllocator;

use hal::gpio::{self, Port, PIN13, PIN17, PIN24};
use freertos_in_rust::{delay_ms, start_scheduler, sync::{EventGroup, Queue, TaskHandle}};
use freertos_in_rust::kernel::event_groups::EventBits_t;

const TASK_STACK_SIZE: usize = 128;

// Event bits for each worker
const WORKER_RED: EventBits_t = 1 << 0;
const WORKER_GREEN: EventBits_t = 1 << 1;
const WORKER_BLUE: EventBits_t = 1 << 2;
const ALL_WORKERS: EventBits_t = WORKER_RED | WORKER_GREEN | WORKER_BLUE;

// Shared resources
static mut EVENT_GROUP: MaybeUninit<EventGroup> = MaybeUninit::uninit();
static mut WORK_QUEUE: MaybeUninit<Queue<u32>> = MaybeUninit::uninit();

// Simple LFSR for pseudo-random numbers
static LFSR_STATE: AtomicU32 = AtomicU32::new(0xDEAD_BEEF);

fn lfsr_next() -> u32 {
    let mut state = LFSR_STATE.load(Ordering::Relaxed);
    let bit = ((state >> 0) ^ (state >> 2) ^ (state >> 22) ^ (state >> 31)) & 1;
    state = (state >> 1) | (bit << 31);
    LFSR_STATE.store(state, Ordering::Relaxed);
    state
}

/// Generate a random delay between 200-1200ms
fn random_delay_ms() -> u32 {
    200 + (lfsr_next() % 1001)
}

/// Manager task - generates work for all workers
extern "C" fn manager_task(_param: *mut core::ffi::c_void) {
    let events = unsafe { EVENT_GROUP.assume_init_ref() };
    let queue = unsafe { WORK_QUEUE.assume_init_ref() };

    loop {
        // Generate 3 random work items
        for _ in 0..3 {
            let work = random_delay_ms();
            queue.send(&work);
        }

        // Wait for all workers to complete
        events.wait_all_clear(ALL_WORKERS);

        // Small gap before next round
        delay_ms(50);
    }
}

/// Red worker - PA17
extern "C" fn red_worker(_param: *mut core::ffi::c_void) {
    let events = unsafe { EVENT_GROUP.assume_init_ref() };
    let queue = unsafe { WORK_QUEUE.assume_init_ref() };

    loop {
        if let Some(work_ms) = queue.receive() {
            gpio::set_high(Port::A, PIN17);
            delay_ms(work_ms);
            gpio::set_low(Port::A, PIN17);
        }
        events.sync(WORKER_RED, ALL_WORKERS);
    }
}

/// Green worker - PA24
extern "C" fn green_worker(_param: *mut core::ffi::c_void) {
    let events = unsafe { EVENT_GROUP.assume_init_ref() };
    let queue = unsafe { WORK_QUEUE.assume_init_ref() };

    loop {
        if let Some(work_ms) = queue.receive() {
            gpio::set_high(Port::A, PIN24);
            delay_ms(work_ms);
            gpio::set_low(Port::A, PIN24);
        }
        events.sync(WORKER_GREEN, ALL_WORKERS);
    }
}

/// Blue worker - PB13
extern "C" fn blue_worker(_param: *mut core::ffi::c_void) {
    let events = unsafe { EVENT_GROUP.assume_init_ref() };
    let queue = unsafe { WORK_QUEUE.assume_init_ref() };

    loop {
        if let Some(work_ms) = queue.receive() {
            gpio::set_high(Port::B, PIN13);
            delay_ms(work_ms);
            gpio::set_low(Port::B, PIN13);
        }
        events.sync(WORKER_BLUE, ALL_WORKERS);
    }
}

#[entry]
fn main() -> ! {
    // 1. Initialize GPIO
    gpio::enable_power();
    gpio::init_pa17_output(); // Red
    gpio::init_pa24_output(); // Green
    gpio::init_pb13_output(); // Blue

    gpio::set_low(Port::A, PIN17);
    gpio::set_low(Port::A, PIN24);
    gpio::set_low(Port::B, PIN13);

    // 2. Create shared resources
    unsafe {
        EVENT_GROUP.write(EventGroup::new().expect("Failed to create event group"));
        WORK_QUEUE.write(Queue::new(8).expect("Failed to create queue"));
    }

    // 3. Create worker tasks
    let _red = TaskHandle::spawn(b"red\0", TASK_STACK_SIZE, 1, red_worker)
        .expect("Failed to create red worker");

    let _green = TaskHandle::spawn(b"grn\0", TASK_STACK_SIZE, 1, green_worker)
        .expect("Failed to create green worker");

    let _blue = TaskHandle::spawn(b"blu\0", TASK_STACK_SIZE, 1, blue_worker)
        .expect("Failed to create blue worker");

    // 4. Create manager task (higher priority)
    let _mgr = TaskHandle::spawn(b"mgr\0", TASK_STACK_SIZE, 2, manager_task)
        .expect("Failed to create manager");

    // 5. Start scheduler
    start_scheduler();

    loop {
        cortex_m::asm::wfi();
    }
}
