use serde_int_map::{Deserialize_int_map, Serialize_int_map};

#[derive(Serialize_int_map, Deserialize_int_map)]
pub struct Record {
    #[int_map_id(1)]
    value: u8,
}

pub fn check<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}
pub fn record_traits() {
    check::<Record>();
}
