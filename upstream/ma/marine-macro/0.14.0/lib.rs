use marine_rs_sdk::{fce, marine};

#[marine]
pub struct Point {
    pub x: i32,
}

#[marine]
pub fn value() -> i32 {
    7
}

#[allow(deprecated)]
#[fce]
pub struct Counter {
    pub index: u32,
}
