use enum_repr_derive::{FromEnumToRepr, TryFromReprToEnum};

#[derive(FromEnumToRepr, TryFromReprToEnum)]
#[repr(i16)]
pub enum Level {
    Low = -2,
    High = 8,
}

#[derive(FromEnumToRepr)]
#[repr(u16)]
pub enum Position {
    Low,
    High = 2,
}
