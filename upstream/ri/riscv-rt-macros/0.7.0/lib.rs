use riscv::interrupt::{Exception, Interrupt};
use riscv_rt_macros::{core_interrupt, entry, exception, external_interrupt, post_init};

#[entry]
fn boot() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[allow(deprecated)]
#[riscv_rt_macros::pre_init]
unsafe fn before() {}

#[post_init]
fn after(_hart: usize) {}

#[exception(Exception::Breakpoint)]
fn breakpoint(_frame: &mut riscv_rt::TrapFrame) {}

#[core_interrupt(Interrupt::MachineSoft)]
extern "C" fn soft() {}

#[repr(usize)]
#[riscv_macros::pac_enum(unsafe ExternalInterruptNumber)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum External {
    Button = 1,
}

#[external_interrupt(External::Button)]
fn button() {}
