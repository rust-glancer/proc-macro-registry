#[const_table::const_table]
#[repr(u8)]
pub enum Code {
    Row { name: &'static str },
    A = Row { name: "a" },
    B = Row { name: "b" },
}
