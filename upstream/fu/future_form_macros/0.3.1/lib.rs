use future_form::{FutureForm, Local, Sendable, future_form};
use std::marker::PhantomData;

pub trait Fetch<K: FutureForm> {
    fn fetch(&self) -> K::Future<'_, u32>;
}

pub struct Worker<K>(PhantomData<K>);

#[future_form(Sendable, Local)]
impl<K: FutureForm> Fetch<K> for Worker<K> {
    fn fetch(&self) -> K::Future<'_, u32> {
        K::from_future(async { 42 })
    }
}
