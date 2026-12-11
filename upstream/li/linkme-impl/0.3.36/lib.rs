#![cfg(test)]

extern crate linkme as inventory_link;

use linkme::{DistributedSlice, distributed_slice};

#[distributed_slice]
pub static HOOKS: [fn() -> u32];

#[distributed_slice(HOOKS, 20)]
fn record() -> u32 {
    7
}

#[inventory_link::distributed_slice]
#[allow(dead_code)]
#[linkme(crate = inventory_link)]
pub static NAMES: [&str];

#[inventory_link::distributed_slice(NAMES)]
#[linkme(crate = inventory_link)]
static FIRST: &str = "first";

#[test]
fn declarations_expose_distributed_slice_types() {
    let _: DistributedSlice<[fn() -> u32]> = HOOKS;
    let _: inventory_link::DistributedSlice<[&'static str]> = NAMES;
    assert!(HOOKS.iter().any(|hook| hook() == 7));
    assert!(NAMES.contains(&"first"));
}
