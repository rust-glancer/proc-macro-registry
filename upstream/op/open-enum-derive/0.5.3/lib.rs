use open_enum::open_enum;

#[open_enum]
#[repr(u16)]
#[derive(Debug, Clone, Copy)]
pub enum Code {
    Init,
    Next = 10,
    Final,
}

#[open_enum(allow_alias, inner_vis = pub(crate))]
#[repr(u8)]
#[derive(Debug)]
pub enum Alias {
    First = 1,
    AlsoFirst = 1,
}

pub fn value() -> u16 {
    Code::Final.0
}
