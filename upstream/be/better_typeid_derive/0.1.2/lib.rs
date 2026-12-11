#![allow(deprecated)]

use better_any::{impl_tid, Tid, TidAble};

#[derive(Tid)]
pub enum Flag {
    On,
    Off,
}

#[derive(Tid)]
pub struct Slice<'src>(pub &'src [u8]);

#[derive(Tid)]
pub struct Item<T>(pub T);

#[derive(Tid)]
pub struct Borrowed<'src, T>(pub &'src T);

pub trait Inspect<'src> {}

#[impl_tid]
impl<'src> TidAble<'src> for Box<dyn Inspect<'src> + 'src> {}

pub fn identity<'a, T: TidAble<'a>>() -> std::any::TypeId {
    better_any::typeid_of::<T>()
}
