use maybe_impl::traits;
use std::fmt::Debug;

#[traits(Send, Sync)]
pub trait Service: Clone + Debug {
    fn call(&self);
}

#[traits(Send)]
pub trait TypedService<T> {
    fn get(&self) -> T;
}

pub fn service_contract<T: Service>() {
    fn bounds<T: Send + Sync + Clone + Debug>() {}
    bounds::<T>();
}
