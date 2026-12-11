#![feature(impl_trait_in_assoc_type)]

#[async_t::async_trait]
pub trait Add {
    async fn add(value: u8) -> u8;
}

pub struct Value;

#[async_t::async_trait]
impl Add for Value {
    async fn add(value: u8) -> u8 {
        value + 1
    }
}

#[async_t::impl_trait]
pub trait Text {
    fn text() -> impl std::fmt::Display;
}

#[async_t::impl_trait]
impl Text for Value {
    fn text() -> impl std::fmt::Display {
        "witness"
    }
}
