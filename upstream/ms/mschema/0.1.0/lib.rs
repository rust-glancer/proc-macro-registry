extern crate self as aes_externalobj;

#[repr(C)]
pub struct TaggedData {
    pub tag: i32,
}

pub mod internal {
    pub fn get_signatures() -> String {
        String::new()
    }
}

#[mschema::ext_ver]
fn version() -> i32 {
    1
}

#[mschema::ext_init]
fn init() {}

#[mschema::ext_term]
fn terminate() {}
