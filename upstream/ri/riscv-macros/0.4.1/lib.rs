use riscv::interrupt::{Exception, Interrupt};
use riscv_macros::{
    core_interrupt, entry, exception, external_interrupt, post_init, setup_interrupts,
};

#[entry]
fn start() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[post_init]
unsafe fn after_init(_hart: usize) {}

#[setup_interrupts]
fn before_main() {}

#[exception(Exception::Breakpoint)]
fn breakpoint(_trap: &mut riscv_rt::TrapFrame) {}

#[core_interrupt(Interrupt::MachineSoft)]
fn soft() {}

#[repr(usize)]
#[riscv_macros::pac_enum(unsafe ExternalInterruptNumber)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum External {
    Button = 1,
}

#[external_interrupt(External::Button)]
fn button() {}

pub fn interrupt_number(interrupt: External) -> usize {
    <External as riscv::InterruptNumber>::number(interrupt)
}

pub const LAST_INTERRUPT: usize = <External as riscv::InterruptNumber>::MAX_INTERRUPT_NUMBER;
