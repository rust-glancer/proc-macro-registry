#[derive(rust_spec_derive::RustSpec)]
#[rust_spec(opaque)]
pub struct Buffer<T>
where
    T: Copy,
{
    pub value: T,
}
