mod contract {
    numbat_wasm::imports!();

    #[numbat_wasm::contract]
    pub trait Sample {
        #[init]
        fn init(&self) {}

        fn value(&self) -> u64 {
            5
        }
    }
}

mod module {
    numbat_wasm::imports!();

    #[numbat_wasm::module]
    pub trait SampleModule {
        fn double(&self, value: u32) -> u32 {
            value * 2
        }
    }
}

pub fn format(out: &mut numbat_wasm::formatter::FormatBufferIgnore, value: u32) {
    numbat_wasm_derive::format_receiver_args!(*out, "{x}", value);
}
