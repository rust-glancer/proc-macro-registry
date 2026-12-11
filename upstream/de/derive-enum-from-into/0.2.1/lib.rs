use derive_enum_from_into::{EnumFrom, EnumTryInto};

#[derive(EnumFrom)]
pub enum Arg {
    Input(u16),
    Duplicate(u16),
    Text(String),
    #[from_ignore]
    Ignored(String),
    Pair(u8, u8),
    Named {
        value: bool,
    },
}

#[derive(EnumFrom)]
pub enum Maybe<T> {
    None,
    Some(Box<T>),
}

#[derive(EnumTryInto)]
pub enum Payload {
    Text(String),
    Number(u32),
}

#[derive(EnumTryInto)]
#[try_into_references(ref, &mut)]
pub enum RefPayload {
    Text(String),
    #[try_into_ignore]
    Unused(u32),
}
