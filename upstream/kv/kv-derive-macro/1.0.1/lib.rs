use kv_derive::prelude::*;

#[derive(kv_derive::IntoVec, kv_derive::FromMapping)]
pub struct Record {
    pub value: u32,
}

#[derive(kv_derive::FromIter)]
pub struct Defaulted {
    #[kv(default())]
    pub value: u32,
}
