use nutype::nutype;

const MIN_NAME: usize = 2;

fn clean_name(value: String) -> String {
    value.trim().to_owned()
}

#[nutype(
    sanitize(with = clean_name),
    validate(not_empty, len_char_min = MIN_NAME),
    derive(Debug, AsRef, Deref),
)]
pub struct UserName(String);

#[nutype(const_fn, constructor(visibility = pub(crate)), derive(Debug))]
pub struct Count(u32);

#[derive(Debug)]
pub struct BadCode;

fn validate_code(value: &u32) -> Result<(), BadCode> {
    if *value > 0 { Ok(()) } else { Err(BadCode) }
}

#[nutype_macros::nutype(validate(with = validate_code, error = BadCode))]
pub struct Code(u32);

pub fn label() -> Result<String, UserNameError> {
    let name = UserName::try_new("  admin  ")?;
    let _: &str = name.as_ref();
    let _ = name.capacity();
    Ok(name.into_inner())
}

pub const fn count() -> u32 {
    Count::new(2).into_inner()
}

pub fn code() -> Result<Code, BadCode> {
    Code::try_new(2)
}
