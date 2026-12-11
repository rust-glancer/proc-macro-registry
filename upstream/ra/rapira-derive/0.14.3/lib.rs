use rapira::{FromU8, PrimitiveFromEnum, Rapira};

#[derive(Clone, Copy, FromU8)]
pub enum Kind {
    Number = 1,
    Empty = 2,
}

#[derive(PrimitiveFromEnum)]
#[primitive(Kind)]
pub enum Data {
    Number(u32),
    Empty,
}

#[derive(Rapira)]
pub struct Packet {
    pub count: u32,
    #[rapira(skip)]
    pub cache: bool,
}
