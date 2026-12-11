extern crate alloc;

use ruspiro_interrupt::IrqHandler;

#[IrqHandler(ArmTimer)]
fn on_timer() {
    let _ = channel;
}

#[IrqHandler(Aux, Uart1)]
fn on_uart() {
    let _ = channel;
}

pub const HANDLERS: [unsafe extern "C" fn(
    Option<ruspiro_interrupt::IsrSender<alloc::boxed::Box<dyn core::any::Any>>>,
); 2] = [on_timer, on_uart];
