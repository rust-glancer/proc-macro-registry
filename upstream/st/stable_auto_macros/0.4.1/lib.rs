use stable_auto::{auto_leaf, auto_opaque, auto_trait, Auto};

#[auto_trait]
pub trait Marker {}

auto_leaf! {
    impl Marker for u32 {}
    impl Marker for u64 {}
}

#[derive(Auto)]
pub struct Record {
    pub value: u32,
    pub flags: u64,
}

#[auto_opaque]
pub struct Hidden<T>(pub T);

pub fn require_marker<T: Marker>(_item: &T) {}

pub fn check_record(record: &Record) {
    require_marker(record);
}
