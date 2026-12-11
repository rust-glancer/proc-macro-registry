#![no_std]

#[rtic::app(device = lm3s6965, peripherals = true)]
mod app {
    #[shared]
    struct Shared {}

    #[local]
    struct Local {}

    #[init]
    fn init(context: init::Context) -> (Shared, Local, init::Monotonics) {
        let _device: lm3s6965::Peripherals = context.device;
        let _core: rtic::export::Peripherals = context.core;
        (Shared {}, Local {}, init::Monotonics())
    }
}
