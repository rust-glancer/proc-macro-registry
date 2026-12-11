use nevermore::FromNever;

#[derive(FromNever)]
pub enum Error<T>
where
    T: core::fmt::Debug,
{
    Other(T),
}

pub fn convert(value: core::convert::Infallible) -> Error<u32> {
    value.into()
}
