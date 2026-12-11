extern crate self as prest;

pub use serde;

#[derive(prest_derive::Serialize, prest_derive::Deserialize)]
pub struct Record {
    id: u32,
    label: String,
}

pub fn verify() {
    fn assert_traits<T: serde::Serialize + for<'de> serde::Deserialize<'de>>() {}
    assert_traits::<Record>();
}
