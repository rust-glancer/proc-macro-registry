#![no_std]

use qingke_rt::{entry, highcode, interrupt};

#[entry]
fn start() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[highcode]
pub fn adjust(count: u32) -> u32 {
    count + 3
}

#[interrupt(core, lowcode)]
fn SysTick() {
    let _adjusted = adjust(1);
}
