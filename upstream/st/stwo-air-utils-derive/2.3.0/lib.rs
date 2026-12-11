use stwo_air_utils_derive::{IterMut, ParIterMut, Uninitialized};

#[derive(IterMut, ParIterMut, Uninitialized)]
pub struct Trace {
    pub primary: Vec<u32>,
    pub secondary: [Vec<u16>; 3],
}
