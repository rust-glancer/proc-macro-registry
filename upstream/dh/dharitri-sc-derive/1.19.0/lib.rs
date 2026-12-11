mod contract {
    dharitri_sc::imports!();

    #[dharitri_sc::contract]
    pub trait Sample {
        #[init]
        fn init(&self) {}

        fn value(&self) -> u64 {
            5
        }
    }
}

mod module {
    dharitri_sc::imports!();

    #[dharitri_sc::module]
    pub trait SampleModule {
        fn double(&self, value: u32) -> u32 {
            value * 2
        }
    }
}

pub fn format(out: &mut dharitri_sc::formatter::FormatBufferIgnore, value: u32) {
    dharitri_sc_derive::format_receiver_args!(*out, "{x}", value);
}
