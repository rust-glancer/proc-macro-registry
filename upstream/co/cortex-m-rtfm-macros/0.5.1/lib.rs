#![no_std]

#[rtfm::app(device = lm3s6965, peripherals = true)]
const APP: () = {
    #[init]
    fn init(context: init::Context) {
        let _core: rtfm::export::Peripherals = context.core;
        let _device: lm3s6965::Peripherals = context.device;
    }
};
