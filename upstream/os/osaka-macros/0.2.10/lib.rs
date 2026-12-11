#![feature(generators, generator_trait)]

extern crate osaka;

#[osaka::osaka]
pub fn compute(value: u32, again: osaka::Again) -> u32 {
    if value == 0 {
        yield again;
    }
    value + 1
}

pub fn computes_task(again: osaka::Again) -> osaka::Task<u32> {
    compute(1, again)
}
