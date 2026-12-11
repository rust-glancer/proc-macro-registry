#![feature(default_field_values)]
#![feature(const_trait_impl)]
#![feature(const_default)]

use auto_default::auto_default;

#[auto_default]
pub struct Record {
    pub value: i32,
    name: Option<String>,
}

pub fn record() -> Record {
    Record { .. }
}

#[auto_default(Option)]
pub struct Required {
    pub value: i32,
    pub name: Option<String>,
    pub fallback: core::option::Option<u8>,
}

pub fn required() -> Required {
    Required { value: 2, .. }
}
