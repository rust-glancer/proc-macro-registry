#[derive(giftwrap::Wrap, giftwrap::Unwrap)]
pub struct Count {
    number: u64,
}

#[derive(giftwrap::Wrap)]
pub struct Wrapped(#[giftwrap(wrap_depth = 0)] Option<Box<u32>>);

#[derive(giftwrap::Wrap, giftwrap::Unwrap)]
pub enum Value {
    #[giftwrap(wrapDepth = 1)]
    Number { value: Option<u32> },
    #[giftwrap(noWrap = true, noUnwrap = true)]
    Text(String),
}

pub fn count_from(value: u64) -> Count {
    value.into()
}

pub fn wrapped_from(value: u32) -> Wrapped {
    value.into()
}

pub fn number_from(value: Value) -> Result<Option<u32>, &'static str> {
    value.try_into()
}
