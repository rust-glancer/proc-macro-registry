pub trait Count {
    fn count(&self) -> u32;
}

impl Count for u32 {
    fn count(&self) -> u32 {
        *self
    }
}

pub trait Open {
    fn open() -> Self;
}

impl Open for u32 {
    fn open() -> Self {
        0
    }
}

#[derive(derive_recursive::Recursive)]
#[recursive(impl Count for Self { fn count(&self) -> u32 { aggregate = + } })]
#[recursive(impl Open for Self { fn open() -> Self { aggregate = {} } })]
pub struct Totals {
    pub left: u32,
    pub right: u32,
}

pub fn count_initial() -> u32 {
    Totals::open().count()
}
