//! FreeRTOS-in-Rust Static Allocation Demo for MSPM0G5187
//!
//! Same as the main demo but uses static allocation instead of heap.
//! Still needs heap-4 for the idle task internally.
//!
//! Demonstrates:
//! - TaskHandle::spawn_static
//! - Queue::new_static
//! - EventGroup::new_static

#![no_std]
#![no_main]

use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicU32, Ordering};
use cortex_m_rt::entry;
use panic_halt as _;

#[path = "../pac/mod.rs"]
mod pac;
#[path = "../hal/mod.rs"]
mod hal;

// MSPM0G5187 runs at 32MHz (default SYSOSC)
#[no_mangle]
pub static FREERTOS_CONFIG_CPU_CLOCK_HZ: u32 = 32_000_000;

// Need allocator for idle task even with static user tasks
use freertos_in_rust::memory::FreeRtosAllocator;
#[global_allocator]
static ALLOCATOR: FreeRtosAllocator = FreeRtosAllocator;

use hal::gpio::{self, Port, PIN13, PIN17, PIN24};
use freertos_in_rust::{delay_ms, start_scheduler, sync::{EventGroup, Queue, TaskHandle}};
use freertos_in_rust::kernel::event_groups::{EventBits_t, StaticEventGroup_t};
use freertos_in_rust::kernel::queue::StaticQueue_t;
use freertos_in_rust::kernel::tasks::StaticTask_t;
use freertos_in_rust::types::StackType_t;

const TASK_STACK_SIZE: usize = 128;

// Event bits for each worker
const WORKER_RED: EventBits_t = 1 << 0;
const WORKER_GREEN: EventBits_t = 1 << 1;
const WORKER_BLUE: EventBits_t = 1 << 2;
const ALL_WORKERS: EventBits_t = WORKER_RED | WORKER_GREEN | WORKER_BLUE;

// Static storage for tasks
static mut RED_STACK: [StackType_t; TASK_STACK_SIZE] = [0; TASK_STACK_SIZE];
static mut RED_TCB: StaticTask_t = StaticTask_t::new();

static mut GREEN_STACK: [StackType_t; TASK_STACK_SIZE] = [0; TASK_STACK_SIZE];
static mut GREEN_TCB: StaticTask_t = StaticTask_t::new();

static mut BLUE_STACK: [StackType_t; TASK_STACK_SIZE] = [0; TASK_STACK_SIZE];
static mut BLUE_TCB: StaticTask_t = StaticTask_t::new();

static mut MGR_STACK: [StackType_t; TASK_STACK_SIZE] = [0; TASK_STACK_SIZE];
static mut MGR_TCB: StaticTask_t = StaticTask_t::new();

// Static storage for queue (using MaybeUninit since no const constructor)
static mut QUEUE_STORAGE: [u32; 8] = [0; 8];
static mut QUEUE_BUF: MaybeUninit<StaticQueue_t> = MaybeUninit::uninit();

// Static storage for event group
static mut EVENT_GROUP_BUF: MaybeUninit<StaticEventGroup_t> = MaybeUninit::uninit();

// Shared resources - initialized in main
static mut EVENT_GROUP: MaybeUninit<EventGroup> = MaybeUninit::uninit();
static mut WORK_QUEUE: MaybeUninit<Queue<u32>> = MaybeUninit::uninit();

// Simple LFSR for pseudo-random numbers
static LFSR_STATE: AtomicU32 = AtomicU32::new(0xCAFE_BABE);

fn lfsr_next() -> u32 {
    let mut state = LFSR_STATE.load(Ordering::Relaxed);
    let bit = ((state >> 0) ^ (state >> 2) ^ (state >> 22) ^ (state >> 31)) & 1;
    state = (state >> 1) | (bit << 31);
    LFSR_STATE.store(state, Ordering::Relaxed);
    state
}

fn random_delay_ms() -> u32 {
    200 + (lfsr_next() % 1001)
}

extern "C" fn manager_task(_param: *mut core::ffi::c_void) {
    let events = unsafe { EVENT_GROUP.assume_init_ref() };
    let queue = unsafe { WORK_QUEUE.assume_init_ref() };

    loop {
        for _ in 0..3 {
            let work = random_delay_ms();
            queue.send(&work);
        }
        events.wait_all_clear(ALL_WORKERS);
        delay_ms(50);
    }
}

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
    gpio::init_pa17_output();
    gpio::init_pa24_output();
    gpio::init_pb13_output();

    gpio::set_low(Port::A, PIN17);
    gpio::set_low(Port::A, PIN24);
    gpio::set_low(Port::B, PIN13);

    // 2. Create shared resources using STATIC allocation
    unsafe {
        // Zero-init the static buffers first
        core::ptr::write_bytes(QUEUE_BUF.as_mut_ptr(), 0, 1);
        core::ptr::write_bytes(EVENT_GROUP_BUF.as_mut_ptr(), 0, 1);

        EVENT_GROUP.write(
            EventGroup::new_static(EVENT_GROUP_BUF.assume_init_mut())
                .expect("Failed to create event group")
        );
        WORK_QUEUE.write(
            Queue::new_static(&mut QUEUE_STORAGE, QUEUE_BUF.assume_init_mut())
                .expect("Failed to create queue")
        );
    }

    // 3. Create worker tasks using STATIC allocation
    let _red = unsafe {
        TaskHandle::spawn_static(
            b"red\0",
            &mut RED_STACK,
            &mut RED_TCB,
            1,
            red_worker,
        ).expect("Failed to create red worker")
    };

    let _green = unsafe {
        TaskHandle::spawn_static(
            b"grn\0",
            &mut GREEN_STACK,
            &mut GREEN_TCB,
            1,
            green_worker,
        ).expect("Failed to create green worker")
    };

    let _blue = unsafe {
        TaskHandle::spawn_static(
            b"blu\0",
            &mut BLUE_STACK,
            &mut BLUE_TCB,
            1,
            blue_worker,
        ).expect("Failed to create blue worker")
    };

    // 4. Create manager task
    let _mgr = unsafe {
        TaskHandle::spawn_static(
            b"mgr\0",
            &mut MGR_STACK,
            &mut MGR_TCB,
            2,
            manager_task,
        ).expect("Failed to create manager")
    };

    // 5. Start scheduler
    start_scheduler();

    loop {
        cortex_m::asm::wfi();
    }
}
