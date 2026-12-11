#![no_std]

use xtensa_lx_rt::{entry, exception, interrupt, pre_init};

#[entry]
fn app() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[exception]
fn handle_exception() {}

#[interrupt(2)]
fn run_interrupt(level: u32, frame: xtensa_lx_rt::exception::Context) {
    let _ = (level, frame);
}

#[pre_init]
unsafe fn board_setup() {}
