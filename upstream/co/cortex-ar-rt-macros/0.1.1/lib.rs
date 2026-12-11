use cortex_ar_rt_macros::{entry, exception, irq};

#[entry]
fn start() -> ! {
    loop {}
}

#[exception(SupervisorCall)]
fn supervise(_code: u32) {}

#[exception(DataAbort)]
unsafe fn abort(address: usize) -> usize {
    address
}

#[irq]
fn on_irq() {}
