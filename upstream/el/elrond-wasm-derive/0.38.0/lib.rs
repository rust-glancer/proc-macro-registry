use elrond_wasm::derive::{ManagedVecItem, TypeAbi};

#[derive(ManagedVecItem, TypeAbi)]
pub struct Coordinates {
    pub x: u32,
    pub y: u32,
}

pub mod counter {
    #[elrond_wasm::contract]
    pub trait Counter {
        #[init]
        fn init(&self) {}

        #[view(value)]
        fn value(&self) -> u64 {
            0
        }
    }
}

pub mod helpers {
    #[elrond_wasm::module]
    pub trait Helpers {
        fn value(&self) -> u64 {
            0
        }
    }
}

pub mod remote {
    #[elrond_wasm::proxy]
    pub trait Remote {
        #[endpoint]
        fn value(&self) -> u64;
    }
}

pub fn format_hex(value: u64) {
    let mut buffer = elrond_wasm::formatter::FormatBufferIgnore;
    elrond_wasm::derive::format_receiver_args!(buffer, "{:x}", value);
}
