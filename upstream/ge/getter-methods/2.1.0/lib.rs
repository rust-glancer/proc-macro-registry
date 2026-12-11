use getter_methods::Getters;
use std::sync::Arc;

#[derive(Getters)]
#[getters(vis = pub(crate))]
pub struct Values {
    #[getters(vis = pub)]
    title: String,
    #[getters(copy)]
    count: Option<u32>,
    bytes: Vec<u8>,
    shared: Arc<String>,
    #[getters(skip)]
    internal: bool,
}

trait Access<T> {
    fn value(&self) -> Option<&T>;
}

#[derive(Getters)]
#[getters(trait_impl = Access<T>)]
struct View<T> {
    value: Option<T>,
}

pub fn read(values: &Values) -> (&str, Option<u32>, &[u8], Arc<String>) {
    (
        values.title(),
        values.count(),
        values.bytes(),
        values.shared(),
    )
}

pub fn borrowed() -> Option<u32> {
    View { value: Some(7) }.value().copied()
}
