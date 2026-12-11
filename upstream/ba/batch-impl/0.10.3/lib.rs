use batch_impl::{batch_impl, batch_impl_only, batch_trait};

#[batch_impl(usize, isize)]
pub trait Numeric {}

#[batch_impl([u8, u16])]
pub trait Small {}

pub mod api {
    pub trait Numeric {}
    pub trait Packet {}
    pub trait Frame {}
}

#[batch_impl_only(# api::Numeric: u32)]
trait Numeric {}

batch_trait!(api::Packet: u8, i8; api::Frame: u16;);
