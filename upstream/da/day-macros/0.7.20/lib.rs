extern crate day as registry;

use day::prelude::*;

#[derive(Observable)]
pub struct Entry {
    #[obs(key)]
    pub id: u32,
    pub label: String,
    #[obs(skip)]
    pub cache: Vec<u8>,
}

pub fn shape() {
    let _shape = build_path!("M0,0 L10,10 Z").build();
}

#[day::test(registry)]
pub fn conformance() -> day::Case {
    day::Case::new()
}
