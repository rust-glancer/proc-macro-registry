extern crate verilated_module;

use verilated_module::module;

#[module]
pub struct Counter;

pub fn build() -> Counter {
    Counter::new()
}
