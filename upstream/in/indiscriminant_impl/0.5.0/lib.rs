use indiscriminant::{BitWidth, indiscriminant};

#[indiscriminant(str)]
pub enum Status {
    Running = "running",
    Idle = "idle",
}

#[indiscriminant([u8])]
#[derive(Default)]
pub enum Reply {
    Found = b"FOUND",
    #[default]
    Missing = b"",
}

#[indiscriminant(u16, From)]
pub struct Header {
    pub present: bool,
    #[width(7)]
    pub id: u8,
}

pub fn types() -> (&'static str, &'static [u8], u16, usize) {
    (
        Status::try_from("idle").unwrap().to_str(),
        Reply::from(b"other".as_slice()).to_bytes(),
        Header::from(3).to_int(),
        Header::BIT_WIDTH,
    )
}

#[indiscriminant(u8, bit_width = 3)]
#[derive(Default)]
pub enum Kind {
    Small = 1,
    #[default]
    Unknown = 7,
}

pub fn masked_value(input: u8) -> u8 {
    Kind::from(input).to_int()
}
