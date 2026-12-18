use gluon_codegen::{Functor, Getable, Pushable, Trace, Userdata, VmType};

#[derive(Getable, Pushable, VmType)]
pub struct Record {
    pub value: u32,
}

#[derive(Debug, Trace, Userdata)]
pub struct Handle {
    pub key: String,
}

#[derive(Functor)]
pub struct Entry<T>(pub T);

pub fn witness() -> Entry<String> {
    Entry(42).map_t(&mut |value: i32| value.to_string())
}
