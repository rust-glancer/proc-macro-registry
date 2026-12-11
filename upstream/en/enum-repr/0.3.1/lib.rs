use enum_repr::EnumRepr;

#[EnumRepr(type = "u16")]
pub enum Code {
    Ok = 200,
    Missing = 404,
}

#[EnumRepr(implicit = true, type = "i8")]
pub enum Flag {
    Cold = -2,
    Warm,
}

pub fn code(value: u16) -> Option<Code> {
    Code::from_repr(value)
}
