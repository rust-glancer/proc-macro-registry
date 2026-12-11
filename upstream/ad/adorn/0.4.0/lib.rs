extern crate adorn;

use adorn::{adorn, adorn_static, make_decorator, make_decorator_method, make_decorator_static};

#[adorn(wrap)]
pub fn increment(value: u32) -> u32 {
    value + 1
}

#[make_decorator(callback)]
fn wrap(value: u32) -> u32 {
    callback(value)
}

pub struct Owner;

impl Owner {
    #[adorn_static(wrap_static)]
    pub fn increment(value: u32) -> u32 {
        value + 1
    }

    #[make_decorator_method(callback)]
    pub fn wrap_method(&self, value: u32) -> u32 {
        callback(self, value)
    }

    #[make_decorator_method(callback)]
    pub fn wrap_mutable(&mut self, value: u32) -> u32 {
        callback(self, value)
    }

    #[make_decorator_static(callback)]
    fn wrap_static(value: u32) -> u32 {
        callback(value)
    }
}
