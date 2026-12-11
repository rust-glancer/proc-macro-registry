use enum_try_as_inner::EnumTryAsInner;

#[derive(EnumTryAsInner)]
pub enum Choice<T> {
    First(T),
    Empty,
}

#[derive(Debug, PartialEq, EnumTryAsInner)]
#[derive_err(Debug, PartialEq)]
pub enum Tagged {
    First(u16),
    Empty,
}

pub fn value(error: TaggedError) -> Option<Tagged> {
    error.into_value()
}
