use cstr_enum::{AsCStr, FromCStr};

#[derive(AsCStr, FromCStr)]
pub enum Format {
    Binary,
    #[cstr(name = "plain")]
    Text = 3,
}

#[derive(AsCStr)]
pub enum Value {
    Unit,
    #[cstr(name = "payload")]
    Pair(u8, u8),
    Table {
        count: u32,
    },
}
