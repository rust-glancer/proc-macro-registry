#![no_std]
#![allow(deprecated)]

use cortex_m_rt::{entry, exception, interrupt, pre_init};

#[entry]
fn boot() -> ! {
    static mut COUNTER: u32 = 0;
    let _count: &'static mut u32 = COUNTER;
    loop {
        core::hint::spin_loop();
    }
}

#[exception]
fn SysTick() {}

mod interrupt {
    pub const UART0: () = ();
}

#[interrupt]
fn UART0() {
    static mut READY: bool = false;
    *READY = true;
}

#[pre_init]
unsafe fn startup() {}
