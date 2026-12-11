extern crate quantifiable_derive;

use quantifiable_derive::Quantifiable;

pub mod quantify {
    pub trait Quantifiable {
        fn total_memory(&self) -> usize;
        fn print_memory_breakdown(&self);
        fn forecast_total_memory(&self) -> usize;
    }

    impl Quantifiable for u32 {
        fn total_memory(&self) -> usize {
            4
        }
        fn print_memory_breakdown(&self) {}
        fn forecast_total_memory(&self) -> usize {
            4
        }
    }
}

#[derive(Quantifiable)]
pub struct Package {
    pub value: u32,
}

#[derive(Quantifiable)]
pub struct Tuple(pub u32, pub u32);

#[derive(Quantifiable)]
pub enum State {
    Empty,
    Ready { value: u32 },
}

pub fn memory(state: &State) -> usize {
    quantify::Quantifiable::total_memory(state)
}
