use irox_enums::{EnumIterItem, EnumName, EnumTryFromRepr, EnumTryFromStr};

#[derive(EnumName, EnumIterItem)]
pub enum Record {
    First,
    #[skip]
    Other(u8),
}

#[derive(EnumTryFromStr, EnumTryFromRepr)]
#[repr(u16)]
pub enum Code {
    Ready = 1,
    Pending = 9,
}

pub fn record_names() -> &'static [&'static str] {
    Record::iter_names()
}

pub fn lookup(code: u16) -> Result<Code, ()> {
    Code::try_from(code)
}
