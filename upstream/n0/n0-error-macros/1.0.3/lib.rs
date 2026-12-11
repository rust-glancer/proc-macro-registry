#![allow(dead_code)]

use n0_error::{AnyError, StackError, stack_error};

#[stack_error(derive, add_meta)]
#[error("invalid key: {key}")]
pub struct Invalid {
    key: String,
}

#[stack_error(derive, add_meta, from_sources, std_sources)]
pub enum Load {
    #[error("read failed")]
    Read { source: std::io::Error },
    #[error("invalid format")]
    Invalid(u8),
    #[error("missing")]
    Missing,
}

#[derive(StackError)]
#[error("simple")]
pub struct Simple;

fn check() {
    let invalid = Invalid::new("name".to_string());
    let _ = invalid.meta();
    let _: AnyError = invalid.into();
    let _: Load = std::io::Error::other("disk").into();
    let _: Simple = Simple::new();
}

#[derive(n0_error::StackError)]
pub struct Pair<T>(T, #[error(meta)] n0_error::Meta, u32)
where
    T: std::fmt::Debug + Send + Sync + 'static;

pub fn pair(value: u8) -> Pair<u8> {
    Pair::new(value, 4)
}
