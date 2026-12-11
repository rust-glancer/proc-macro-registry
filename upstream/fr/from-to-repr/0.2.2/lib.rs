use from_to_repr::{from_to_other, FromToRepr};

const VALUES: u16 = 2;

#[derive(FromToRepr)]
#[repr(u16)]
pub enum KnownCode {
    First = 1,
    Second = VALUES,
}

#[from_to_other(base_type = u8, derive_compare = "as_int")]
#[derive(Clone, Copy)]
pub enum Code {
    First = 1,
    Second = 2,
    Unknown(u8),
}

#[from_to_other(base_type = bool, derive_compare = "as_enum")]
pub enum Switch {
    On = true,
    Unknown(bool),
}
